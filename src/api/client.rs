// src/api/client.rs
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, anyhow, bail};
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue, ORIGIN, REFERER, USER_AGENT};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::credentials::Credentials;
use crate::model::{
    AlbumSummary, ArtistDetail, ArtistSummary, CollectionDetail, CollectionKind, HomeItem,
    HomeSection, PlaylistSummary, SearchResults, Track, TrackSource,
};

const API_BASE: &str = "https://api.music.apple.com/v1";
const WEB_ORIGIN: &str = "https://music.apple.com";

#[derive(Clone)]
pub struct AppleMusicClient {
    http: reqwest::Client,
    cache_dir: PathBuf,
}

impl AppleMusicClient {
    pub fn new(cache_dir: PathBuf) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .gzip(true)
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Safari/537.36")
            .build()
            .context("failed to build HTTP client")?;
        Ok(Self { http, cache_dir })
    }

    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    /// Discovers Apple Music's public storefront web developer JWT from music.apple.com
    /// so catalog browsing, charts, and 30s previews work immediately without a Developer account.
    pub async fn fetch_public_developer_token(&self) -> Result<String> {
        let html = self
            .http
            .get("https://music.apple.com/us/browse")
            .send()
            .await
            .context("failed to reach music.apple.com")?
            .text()
            .await?;

        // Check meta tag first if present.
        if let Some(jwt) = extract_jwt_from_text(&html) {
            return Ok(jwt);
        }

        // Otherwise locate the main ES module bundle `<script type="module" ... src="/assets/index~....js">`.
        let mut bundle_paths = Vec::new();
        for marker in ["/assets/index~", "/assets/index-", "/assets/index."] {
            let mut rest = html.as_str();
            while let Some(pos) = rest.find(marker) {
                let tail = &rest[pos..];
                if let Some(end) = tail.find(".js") {
                    let path = &tail[..end + 3];
                    if path.len() < 140 && !bundle_paths.contains(&path.to_string()) {
                        bundle_paths.push(path.to_string());
                    }
                }
                rest = &tail[marker.len()..];
            }
        }

        for path in bundle_paths.into_iter().take(4) {
            let url = format!("https://music.apple.com{path}");
            if let Ok(resp) = self.http.get(&url).send().await
                && let Ok(js) = resp.text().await
                && let Some(jwt) = extract_jwt_from_text(&js)
            {
                return Ok(jwt);
            }
        }

        bail!("could not locate public Apple Music web token")
    }

    fn build_headers(&self, creds: &Credentials, require_user: bool) -> Result<HeaderMap> {
        let dev = creds
            .developer_token
            .as_deref()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| anyhow!("missing Apple Music developer token"))?;

        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {dev}"))
                .context("invalid developer token characters")?,
        );
        headers.insert(ORIGIN, HeaderValue::from_static(WEB_ORIGIN));
        headers.insert(REFERER, HeaderValue::from_static("https://music.apple.com/"));
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/134.0.0.0 Safari/537.36",
            ),
        );

        if let Some(user) = creds.media_user_token.as_deref().filter(|s| !s.is_empty()) {
            headers.insert(
                "Music-User-Token",
                HeaderValue::from_str(user).context("invalid Music-User-Token characters")?,
            );
        } else if require_user {
            bail!("Apple Music sign-in required for library endpoints");
        }

        Ok(headers)
    }

    async fn get_json(
        &self,
        url: &str,
        creds: &Credentials,
        require_user: bool,
        cache_ttl_secs: u64,
    ) -> Result<Value> {
        let cache_key = if cache_ttl_secs > 0 {
            let mut h = Sha256::new();
            h.update(url.as_bytes());
            if require_user {
                h.update(b":user");
            }
            let path = self.cache_dir.join(format!("{:x}.json", h.finalize()));
            if let Ok(meta) = std::fs::metadata(&path)
                && let Ok(modified) = meta.modified()
                && SystemTime::now()
                    .duration_since(modified)
                    .unwrap_or(Duration::MAX)
                    < Duration::from_secs(cache_ttl_secs)
                && let Ok(raw) = std::fs::read_to_string(&path)
                && let Ok(parsed) = serde_json::from_str::<Value>(&raw)
            {
                return Ok(parsed);
            }
            Some(path)
        } else {
            None
        };

        let headers = self.build_headers(creds, require_user)?;
        let resp = self.http.get(url).headers(headers).send().await?;
        let status = resp.status();
        let body = resp.text().await?;
        if !status.is_success() {
            bail!("Apple Music API {status}: {}", truncate_str(&body, 220));
        }
        let val: Value = serde_json::from_str(&body).context("invalid JSON from Apple Music API")?;
        if let Some(path) = cache_key {
            let _ = std::fs::write(path, &body);
        }
        Ok(val)
    }

    pub async fn detect_storefront(&self, creds: &Credentials) -> Result<String> {
        let url = format!("{API_BASE}/me/storefront");
        let val = self.get_json(&url, creds, true, 3600).await?;
        val.pointer("/data/0/id")
            .and_then(Value::as_str)
            .map(|s| s.to_lowercase())
            .ok_or_else(|| anyhow!("storefront missing in /me/storefront"))
    }

    pub async fn fetch_home(&self, creds: &Credentials) -> Result<Vec<HomeSection>> {
        let sf = storefront_of(creds);
        let mut sections = Vec::new();

        if creds.is_signed_in() {
            if let Ok(val) = self
                .get_json(&format!("{API_BASE}/me/recent/played?limit=12"), creds, true, 120)
                .await
            {
                let items = parse_mixed_items(val.get("data"));
                if !items.is_empty() {
                    sections.push(HomeSection {
                        title: "Son Çalınanlar".to_string(),
                        items,
                    });
                }
            }

            if let Ok(val) = self
                .get_json(&format!("{API_BASE}/me/recommendations?limit=8"), creds, true, 300)
                .await
                && let Some(arr) = val.get("data").and_then(Value::as_array)
            {
                for group in arr {
                    let title = group
                        .pointer("/attributes/title/stringForDisplay")
                        .and_then(Value::as_str)
                        .unwrap_or("Sizin İçin")
                        .to_string();
                    let items = parse_mixed_items(group.pointer("/relationships/contents/data"));
                    if !items.is_empty() {
                        sections.push(HomeSection { title, items });
                    }
                }
            }
        }

        // Always load storefront charts (works signed-in or signed-out with public token).
        let charts_url = format!(
            "{API_BASE}/catalog/{sf}/charts?types=songs,albums,playlists&limit=15"
        );
        if let Ok(val) = self.get_json(&charts_url, creds, false, 600).await {
            if let Some(songs) = val
                .pointer("/results/songs/0/data")
                .and_then(Value::as_array)
            {
                let items: Vec<HomeItem> = songs
                    .iter()
                    .filter_map(parse_catalog_song)
                    .map(HomeItem::Track)
                    .collect();
                if !items.is_empty() {
                    sections.push(HomeSection {
                        title: format!("Popüler Şarkılar ({})", sf.to_uppercase()),
                        items,
                    });
                }
            }
            if let Some(albums) = val
                .pointer("/results/albums/0/data")
                .and_then(Value::as_array)
            {
                let items: Vec<HomeItem> = albums
                    .iter()
                    .filter_map(|v| parse_album(v, false))
                    .map(HomeItem::Album)
                    .collect();
                if !items.is_empty() {
                    sections.push(HomeSection {
                        title: "Popüler Albümler".to_string(),
                        items,
                    });
                }
            }
            if let Some(pls) = val
                .pointer("/results/playlists/0/data")
                .and_then(Value::as_array)
            {
                let items: Vec<HomeItem> = pls
                    .iter()
                    .filter_map(|v| parse_playlist(v, false))
                    .map(HomeItem::Playlist)
                    .collect();
                if !items.is_empty() {
                    sections.push(HomeSection {
                        title: "Öne Çıkan Çalma Listeleri".to_string(),
                        items,
                    });
                }
            }
        }

        Ok(sections)
    }

    pub async fn search(&self, creds: &Credentials, query: &str) -> Result<SearchResults> {
        let sf = storefront_of(creds);
        let encoded = urlencoding::encode(query.trim());
        let url = format!(
            "{API_BASE}/catalog/{sf}/search?term={encoded}&types=songs,albums,artists,playlists&limit=20"
        );
        let val = self.get_json(&url, creds, false, 180).await?;

        let songs = val
            .pointer("/results/songs/data")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(parse_catalog_song).collect())
            .unwrap_or_default();
        let albums = val
            .pointer("/results/albums/data")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(|v| parse_album(v, false)).collect())
            .unwrap_or_default();
        let artists = val
            .pointer("/results/artists/data")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(parse_artist).collect())
            .unwrap_or_default();
        let playlists = val
            .pointer("/results/playlists/data")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(|v| parse_playlist(v, false)).collect())
            .unwrap_or_default();

        Ok(SearchResults {
            query: query.to_string(),
            songs,
            albums,
            artists,
            playlists,
        })
    }

    pub async fn fetch_library_playlists(&self, creds: &Credentials) -> Result<Vec<PlaylistSummary>> {
        let url = format!("{API_BASE}/me/library/playlists?limit=50");
        let val = self.get_json(&url, creds, true, 120).await?;
        let list = val
            .get("data")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(|v| parse_playlist(v, true)).collect())
            .unwrap_or_default();
        Ok(list)
    }

    pub async fn fetch_library_albums(&self, creds: &Credentials) -> Result<Vec<AlbumSummary>> {
        let url = format!("{API_BASE}/me/library/albums?limit=50");
        let val = self.get_json(&url, creds, true, 120).await?;
        let list = val
            .get("data")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(|v| parse_album(v, true)).collect())
            .unwrap_or_default();
        Ok(list)
    }

    pub async fn fetch_library_songs(&self, creds: &Credentials) -> Result<Vec<Track>> {
        let url = format!("{API_BASE}/me/library/songs?limit=100");
        let val = self.get_json(&url, creds, true, 120).await?;
        let list = val
            .get("data")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(parse_library_song).collect())
            .unwrap_or_default();
        Ok(list)
    }

    pub async fn fetch_collection(
        &self,
        creds: &Credentials,
        id: &str,
        kind: CollectionKind,
    ) -> Result<CollectionDetail> {
        let sf = storefront_of(creds);
        let (url, require_user) = match kind {
            CollectionKind::CatalogAlbum => (
                format!("{API_BASE}/catalog/{sf}/albums/{id}?include=tracks"),
                false,
            ),
            CollectionKind::LibraryAlbum => (
                format!("{API_BASE}/me/library/albums/{id}?include=tracks"),
                true,
            ),
            CollectionKind::CatalogPlaylist => (
                format!("{API_BASE}/catalog/{sf}/playlists/{id}?include=tracks"),
                false,
            ),
            CollectionKind::LibraryPlaylist => (
                format!("{API_BASE}/me/library/playlists/{id}?include=tracks"),
                true,
            ),
        };
        let val = self.get_json(&url, creds, require_user, 180).await?;
        let item = val
            .pointer("/data/0")
            .ok_or_else(|| anyhow!("empty collection response"))?;
        let attrs = item.get("attributes").unwrap_or(&Value::Null);

        let title = str_field(attrs, "name").unwrap_or_else(|| "Untitled".to_string());
        let subtitle = str_field(attrs, "artistName")
            .or_else(|| str_field(attrs, "curatorName"))
            .unwrap_or_default();
        let description = attrs
            .pointer("/editorialNotes/standard")
            .or_else(|| attrs.pointer("/description/standard"))
            .and_then(Value::as_str)
            .map(ToString::to_string);
        let artwork_url = attrs
            .pointer("/artwork/url")
            .and_then(Value::as_str)
            .map(ToString::to_string);
        let release_info = str_field(attrs, "releaseDate");

        let is_lib = matches!(
            kind,
            CollectionKind::LibraryAlbum | CollectionKind::LibraryPlaylist
        );
        let tracks = item
            .pointer("/relationships/tracks/data")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| {
                        if is_lib {
                            parse_library_song(v).or_else(|| parse_catalog_song(v))
                        } else {
                            parse_catalog_song(v)
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();

        Ok(CollectionDetail {
            id: id.to_string(),
            kind,
            title,
            subtitle,
            description,
            artwork_url,
            release_info,
            tracks,
        })
    }

    pub async fn fetch_artist(&self, creds: &Credentials, id: &str) -> Result<ArtistDetail> {
        let sf = storefront_of(creds);
        let url = format!("{API_BASE}/catalog/{sf}/artists/{id}?views=top-songs&include=albums");
        let val = self.get_json(&url, creds, false, 300).await?;
        let item = val
            .pointer("/data/0")
            .ok_or_else(|| anyhow!("empty artist response"))?;
        let attrs = item.get("attributes").unwrap_or(&Value::Null);

        let name = str_field(attrs, "name").unwrap_or_else(|| "Artist".to_string());
        let artwork_url = attrs
            .pointer("/artwork/url")
            .and_then(Value::as_str)
            .map(ToString::to_string);
        let genres = attrs
            .get("genreNames")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(ToString::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let top_songs = item
            .pointer("/views/top-songs/data")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(parse_catalog_song).collect())
            .unwrap_or_default();
        let albums = item
            .pointer("/relationships/albums/data")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|v| parse_album(v, false)).collect())
            .unwrap_or_default();

        Ok(ArtistDetail {
            id: id.to_string(),
            name,
            artwork_url,
            genres,
            top_songs,
            albums,
        })
    }

    pub async fn set_song_favorite(
        &self,
        creds: &Credentials,
        song_id: &str,
        is_library: bool,
        favorite: bool,
    ) -> Result<()> {
        let headers = self.build_headers(creds, true)?;
        let kind = if is_library { "library-songs" } else { "songs" };
        let url = format!("{API_BASE}/me/ratings/{kind}/{song_id}");
        let resp = if favorite {
            let body = serde_json::json!({
                "type": "rating",
                "attributes": { "value": 1 }
            });
            self.http.put(&url).headers(headers).json(&body).send().await?
        } else {
            self.http.delete(&url).headers(headers).send().await?
        };
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            bail!("favorite update failed: {status} {}", truncate_str(&text, 160));
        }
        Ok(())
    }

    /// Sets Apple's rating of a song: 1 = favourite, -1 = "suggest less".
    pub async fn set_song_rating(
        &self,
        creds: &Credentials,
        song_id: &str,
        is_library: bool,
        value: i8,
    ) -> Result<()> {
        let headers = self.build_headers(creds, true)?;
        let kind = if is_library { "library-songs" } else { "songs" };
        let url = format!("{API_BASE}/me/ratings/{kind}/{song_id}");
        let body = serde_json::json!({ "type": "rating", "attributes": { "value": value } });
        let resp = self.http.put(&url).headers(headers).json(&body).send().await?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            bail!("rating failed: {status} {}", truncate_str(&text, 160));
        }
        Ok(())
    }

    pub async fn add_song_to_library(&self, creds: &Credentials, catalog_id: &str) -> Result<()> {
        let headers = self.build_headers(creds, true)?;
        let url = format!("{API_BASE}/me/library?ids[songs]={catalog_id}");
        let resp = self.http.post(&url).headers(headers).send().await?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            bail!("add to library failed: {status} {}", truncate_str(&text, 160));
        }
        Ok(())
    }

    pub async fn add_song_to_playlist(
        &self,
        creds: &Credentials,
        playlist_id: &str,
        song_id: &str,
        is_library: bool,
    ) -> Result<()> {
        let headers = self.build_headers(creds, true)?;
        let url = format!("{API_BASE}/me/library/playlists/{playlist_id}/tracks");
        let kind = if is_library { "library-songs" } else { "songs" };
        let body = serde_json::json!({ "data": [{ "id": song_id, "type": kind }] });
        let resp = self.http.post(&url).headers(headers).json(&body).send().await?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            bail!("add to playlist failed: {status} {}", truncate_str(&text, 160));
        }
        Ok(())
    }

    /// The radio station Apple builds from a catalog song.
    pub async fn fetch_song_station(&self, creds: &Credentials, song_id: &str) -> Result<String> {
        let sf = storefront_of(creds);
        let url = format!("{API_BASE}/catalog/{sf}/songs/{song_id}?include=station");
        let val = self.get_json(&url, creds, false, 3600).await?;
        val.pointer("/data/0/relationships/station/data/0/id")
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .ok_or_else(|| anyhow!("Apple has no station for this song"))
    }

    /// Whether the signed-in user has "loved" this song.
    pub async fn is_song_favorite(
        &self,
        creds: &Credentials,
        song_id: &str,
        is_library: bool,
    ) -> Result<bool> {
        let kind = if is_library { "library-songs" } else { "songs" };
        let url = format!("{API_BASE}/me/ratings/{kind}?ids={song_id}");
        let val = self.get_json(&url, creds, true, 0).await?;
        Ok(val
            .pointer("/data/0/attributes/value")
            .and_then(Value::as_i64)
            == Some(1))
    }

    pub async fn fetch_apple_ttml_lyrics(
        &self,
        creds: &Credentials,
        song_id: &str,
    ) -> Result<Option<String>> {
        if !creds.is_signed_in() {
            return Ok(None);
        }
        let sf = storefront_of(creds);
        let url = format!("{API_BASE}/catalog/{sf}/songs/{song_id}/lyrics");
        let val = self.get_json(&url, creds, true, 3600).await?;
        let ttml = val
            .pointer("/data/0/attributes/ttml")
            .and_then(Value::as_str)
            .map(ToString::to_string);
        Ok(ttml)
    }
}

fn storefront_of(creds: &Credentials) -> &str {
    if creds.storefront.is_empty() {
        "us"
    } else {
        creds.storefront.as_str()
    }
}

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(ToString::to_string)
}

fn parse_mixed_items(data: Option<&Value>) -> Vec<HomeItem> {
    let Some(arr) = data.and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for v in arr {
        let ty = v.get("type").and_then(Value::as_str).unwrap_or("");
        match ty {
            "albums" => {
                if let Some(a) = parse_album(v, false) {
                    out.push(HomeItem::Album(a));
                }
            }
            "library-albums" => {
                if let Some(a) = parse_album(v, true) {
                    out.push(HomeItem::Album(a));
                }
            }
            "playlists" => {
                if let Some(p) = parse_playlist(v, false) {
                    out.push(HomeItem::Playlist(p));
                }
            }
            "library-playlists" => {
                if let Some(p) = parse_playlist(v, true) {
                    out.push(HomeItem::Playlist(p));
                }
            }
            "songs" => {
                if let Some(s) = parse_catalog_song(v) {
                    out.push(HomeItem::Track(s));
                }
            }
            "library-songs" => {
                if let Some(s) = parse_library_song(v) {
                    out.push(HomeItem::Track(s));
                }
            }
            "artists" => {
                if let Some(ar) = parse_artist(v) {
                    out.push(HomeItem::Artist(ar));
                }
            }
            _ => {}
        }
    }
    out
}

fn parse_catalog_song(v: &Value) -> Option<Track> {
    let id = v.get("id")?.as_str()?.to_string();
    let attrs = v.get("attributes")?;
    let title = str_field(attrs, "name")?;
    let artist = str_field(attrs, "artistName").unwrap_or_default();
    let album = str_field(attrs, "albumName").unwrap_or_default();
    let duration_ms = attrs
        .get("durationInMillis")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let artwork_url = attrs
        .pointer("/artwork/url")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let preview_url = attrs
        .pointer("/previews/0/url")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let explicit = attrs
        .get("contentRating")
        .and_then(Value::as_str)
        .is_some_and(|r| r == "explicit");
    let audio_traits: Vec<&str> = attrs
        .get("audioTraits")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let lossless = audio_traits
        .iter()
        .any(|t| *t == "lossless" || *t == "hi-res-lossless");
    let dolby_atmos = audio_traits.iter().any(|t| *t == "atmos");

    Some(Track {
        id: id.clone(),
        title,
        artist,
        artist_id: v
            .pointer("/relationships/artists/data/0/id")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        album,
        album_id: v
            .pointer("/relationships/albums/data/0/id")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        track_number: attrs
            .get("trackNumber")
            .and_then(Value::as_u64)
            .map(|n| n as u32),
        disc_number: attrs
            .get("discNumber")
            .and_then(Value::as_u64)
            .map(|n| n as u32),
        duration_ms,
        artwork_url,
        explicit,
        lossless,
        dolby_atmos,
        is_favorite: false,
        source: TrackSource::AppleCatalog {
            catalog_id: id,
            preview_url,
        },
        audio_format: None,
    })
}

fn parse_library_song(v: &Value) -> Option<Track> {
    let id = v.get("id")?.as_str()?.to_string();
    let attrs = v.get("attributes")?;
    let title = str_field(attrs, "name")?;
    let artist = str_field(attrs, "artistName").unwrap_or_default();
    let album = str_field(attrs, "albumName").unwrap_or_default();
    let duration_ms = attrs
        .get("durationInMillis")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let artwork_url = attrs
        .pointer("/artwork/url")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let catalog_id = attrs
        .pointer("/playParams/catalogId")
        .and_then(Value::as_str)
        .map(ToString::to_string);

    Some(Track {
        id: id.clone(),
        title,
        artist,
        artist_id: None,
        album,
        album_id: None,
        track_number: attrs
            .get("trackNumber")
            .and_then(Value::as_u64)
            .map(|n| n as u32),
        disc_number: attrs
            .get("discNumber")
            .and_then(Value::as_u64)
            .map(|n| n as u32),
        duration_ms,
        artwork_url,
        explicit: attrs
            .get("contentRating")
            .and_then(Value::as_str)
            .is_some_and(|r| r == "explicit"),
        lossless: false,
        dolby_atmos: false,
        is_favorite: false,
        source: TrackSource::AppleLibrary {
            library_id: id,
            catalog_id,
            preview_url: None,
        },
        audio_format: None,
    })
}

fn parse_album(v: &Value, is_library: bool) -> Option<AlbumSummary> {
    let id = v.get("id")?.as_str()?.to_string();
    let attrs = v.get("attributes")?;
    let name = str_field(attrs, "name")?;
    let artist = str_field(attrs, "artistName").unwrap_or_default();
    let artwork_url = attrs
        .pointer("/artwork/url")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let release_year = str_field(attrs, "releaseDate").map(|d| d.chars().take(4).collect());
    let track_count = attrs
        .get("trackCount")
        .and_then(Value::as_u64)
        .map(|n| n as u32);
    let lossless = attrs
        .get("audioTraits")
        .and_then(Value::as_array)
        .is_some_and(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .any(|t| t == "lossless" || t == "hi-res-lossless")
        });

    Some(AlbumSummary {
        id,
        is_library,
        name,
        artist,
        artwork_url,
        release_year,
        track_count,
        lossless,
    })
}

fn parse_artist(v: &Value) -> Option<ArtistSummary> {
    let id = v.get("id")?.as_str()?.to_string();
    let attrs = v.get("attributes")?;
    let name = str_field(attrs, "name")?;
    let artwork_url = attrs
        .pointer("/artwork/url")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let genre = attrs
        .pointer("/genreNames/0")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    Some(ArtistSummary {
        id,
        name,
        artwork_url,
        genre,
    })
}

fn parse_playlist(v: &Value, is_library: bool) -> Option<PlaylistSummary> {
    let id = v.get("id")?.as_str()?.to_string();
    let attrs = v.get("attributes")?;
    let name = str_field(attrs, "name")?;
    let curator = str_field(attrs, "curatorName").unwrap_or_else(|| {
        if is_library {
            "Kütüphanem".to_string()
        } else {
            "Apple Music".to_string()
        }
    });
    let description = attrs
        .pointer("/description/standard")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let artwork_url = attrs
        .pointer("/artwork/url")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let can_edit = attrs
        .get("canEdit")
        .and_then(Value::as_bool)
        .unwrap_or(is_library);
    Some(PlaylistSummary {
        id,
        is_library,
        name,
        curator,
        description,
        artwork_url,
        can_edit,
    })
}

fn extract_jwt_from_text(text: &str) -> Option<String> {
    // Apple Music developer JWTs are ES256 tokens starting with "eyJhbGciOiJFUzI1NiI"
    let prefix = "eyJhbGciOiJFUzI1NiI";
    let start = text.find(prefix)?;
    let bytes = text.as_bytes();
    let mut end = start;
    while end < bytes.len() {
        let c = bytes[end];
        if c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_') {
            end += 1;
        } else {
            break;
        }
    }
    let token = &text[start..end];
    if token.matches('.').count() == 2 && token.len() > 80 {
        Some(token.to_string())
    } else {
        None
    }
}

fn truncate_str(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}...", &s[..max])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_es256_jwt_from_bundle() {
        let sample = r#"const token="eyJhbGciOiJFUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6IjEyMzQ1Njc4OTAifQ.eyJpc3MiOiJBQkNERUZHSElKIiwiaWF0IjoxNzAwMDAwMDAwLCJleHAiOjE3MTAwMDAwMDB9.signature_payload_bytes_here_123456";"#;
        let tok = extract_jwt_from_text(sample).expect("jwt extracted");
        assert!(tok.starts_with("eyJhbGciOiJFUzI1NiI"));
        assert_eq!(tok.matches('.').count(), 2);
    }
}
