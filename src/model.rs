// src/model.rs
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TrackSource {
    /// Apple Music catalog song ID (played via MusicKit DRM bridge or 30s preview fallback).
    AppleCatalog {
        catalog_id: String,
        preview_url: Option<String>,
    },
    /// User's iCloud Music Library track (played via MusicKit DRM bridge).
    AppleLibrary {
        library_id: String,
        catalog_id: Option<String>,
        preview_url: Option<String>,
    },
    /// Local audio file on disk (ALAC, AAC, M4A, FLAC, MP3, WAV, OGG).
    LocalFile { path: PathBuf },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub artist_id: Option<String>,
    pub album: String,
    pub album_id: Option<String>,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub duration_ms: u64,
    pub artwork_url: Option<String>,
    pub explicit: bool,
    pub lossless: bool,
    pub dolby_atmos: bool,
    pub is_favorite: bool,
    pub source: TrackSource,
    /// Bitrate (kbps) and sample rate (Hz) read from a local file's header.
    #[serde(default)]
    pub audio_format: Option<(u32, u32)>,
}

impl Track {
    pub fn musickit_play_id(&self) -> Option<&str> {
        match &self.source {
            TrackSource::AppleCatalog { catalog_id, .. } => Some(catalog_id.as_str()),
            TrackSource::AppleLibrary {
                catalog_id,
                library_id,
                ..
            } => catalog_id.as_deref().or(Some(library_id.as_str())),
            TrackSource::LocalFile { .. } => None,
        }
    }

    /// The id and kind (library or catalog) Apple's ratings endpoint wants.
    pub fn rating_target(&self) -> Option<(String, bool)> {
        match &self.source {
            TrackSource::AppleCatalog { catalog_id, .. } => Some((catalog_id.clone(), false)),
            TrackSource::AppleLibrary { catalog_id, library_id, .. } => match catalog_id {
                Some(c) => Some((c.clone(), false)),
                None => Some((library_id.clone(), true)),
            },
            TrackSource::LocalFile { .. } => None,
        }
    }

    pub fn preview_url(&self) -> Option<&str> {
        match &self.source {
            TrackSource::AppleCatalog { preview_url, .. }
            | TrackSource::AppleLibrary { preview_url, .. } => preview_url.as_deref(),
            TrackSource::LocalFile { .. } => None,
        }
    }

    pub fn is_local(&self) -> bool {
        matches!(self.source, TrackSource::LocalFile { .. })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AlbumSummary {
    pub id: String,
    pub is_library: bool,
    pub name: String,
    pub artist: String,
    pub artwork_url: Option<String>,
    pub release_year: Option<String>,
    pub track_count: Option<u32>,
    pub lossless: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArtistSummary {
    pub id: String,
    pub name: String,
    pub artwork_url: Option<String>,
    pub genre: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlaylistSummary {
    pub id: String,
    pub is_library: bool,
    pub name: String,
    pub curator: String,
    pub description: Option<String>,
    pub artwork_url: Option<String>,
    pub can_edit: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CollectionKind {
    CatalogAlbum,
    LibraryAlbum,
    CatalogPlaylist,
    LibraryPlaylist,
}

impl Track {
    /// Whether both entries are the same song, even as separate library copies.
    pub fn same_song(&self, other: &Track) -> bool {
        self.id == other.id
            || matches!((self.rating_target(), other.rating_target()), (Some(a), Some(b)) if a == b)
    }
}

impl CollectionDetail {
    /// Apple's own "Favorite Songs" library playlist.
    pub fn is_favorite_songs(&self) -> bool {
        self.kind == CollectionKind::LibraryPlaylist
            && matches!(self.title.as_str(), "Favorite Songs" | "Favourite Songs" | "Favori Şarkılar")
    }

    /// Everything in Favorite Songs is a favorite: fills the stars, lists each song
    /// once and drops the ones removed since (Apple's playlist lags behind).
    pub fn tidy_favorites(&mut self, removed: &[Track]) {
        if !self.is_favorite_songs() {
            return;
        }
        let mut kept: Vec<Track> = Vec::with_capacity(self.tracks.len());
        for mut track in std::mem::take(&mut self.tracks) {
            if !removed.iter().chain(&kept).any(|other| other.same_song(&track)) {
                track.is_favorite = true;
                kept.push(track);
            }
        }
        self.tracks = kept;
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CollectionDetail {
    pub id: String,
    pub kind: CollectionKind,
    pub title: String,
    pub subtitle: String,
    pub description: Option<String>,
    pub artwork_url: Option<String>,
    pub release_info: Option<String>,
    pub tracks: Vec<Track>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArtistDetail {
    pub id: String,
    pub name: String,
    pub artwork_url: Option<String>,
    pub genres: Vec<String>,
    pub top_songs: Vec<Track>,
    pub albums: Vec<AlbumSummary>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum HomeItem {
    Album(AlbumSummary),
    Playlist(PlaylistSummary),
    Track(Track),
    Artist(ArtistSummary),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HomeSection {
    pub title: String,
    pub items: Vec<HomeItem>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchResults {
    pub query: String,
    pub songs: Vec<Track>,
    pub albums: Vec<AlbumSummary>,
    pub artists: Vec<ArtistSummary>,
    pub playlists: Vec<PlaylistSummary>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LyricLine {
    pub start_ms: u64,
    pub end_ms: Option<u64>,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lyrics {
    pub track_id: String,
    pub synced: bool,
    pub source: String,
    pub lines: Vec<LyricLine>,
}

impl Lyrics {
    pub fn active_line_index(&self, position_ms: u64) -> Option<usize> {
        if !self.synced || self.lines.is_empty() {
            return None;
        }
        let mut active = None;
        for (idx, line) in self.lines.iter().enumerate() {
            if position_ms >= line.start_ms {
                active = Some(idx);
            } else {
                break;
            }
        }
        active
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn cycle(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PlaybackBackendKind {
    #[default]
    Idle,
    LocalAudio,
    PreviewStream,
    MusicKitBridge,
}

#[derive(Clone, Debug, Default)]
pub struct PlaybackSnapshot {
    pub current: Option<Track>,
    pub playing: bool,
    pub buffering: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub volume: f32,
    pub muted: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub backend: PlaybackBackendKind,
    pub spectrum: [f32; 24],
    pub status_notice: Option<String>,
}

pub fn format_duration_ms(ms: u64) -> String {
    let total_secs = ms / 1000;
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{mins}:{secs:02}")
}

/// Replaces Apple Music artwork URL templates `{w}` and `{h}` with concrete pixel dimensions.
pub fn resolve_artwork_url(template: &str, size: u32) -> String {
    template
        .replace("{w}", &size.to_string())
        .replace("{h}", &size.to_string())
        .replace("{f}", "jpg")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_durations() {
        assert_eq!(format_duration_ms(0), "0:00");
        assert_eq!(format_duration_ms(65_000), "1:05");
        assert_eq!(format_duration_ms(243_900), "4:03");
    }

    #[test]
    fn resolves_apple_artwork_templates() {
        let u = resolve_artwork_url("https://is1-ssl.mzstatic.com/image/{w}x{h}bb.{f}", 300);
        assert_eq!(u, "https://is1-ssl.mzstatic.com/image/300x300bb.jpg");
    }

    #[test]
    fn finds_active_synced_lyric_line() {
        let lyrics = Lyrics {
            track_id: "1".into(),
            synced: true,
            source: "test".into(),
            lines: vec![
                LyricLine { start_ms: 1000, end_ms: Some(3000), text: "Line 1".into() },
                LyricLine { start_ms: 3500, end_ms: Some(6000), text: "Line 2".into() },
            ],
        };
        assert_eq!(lyrics.active_line_index(500), None);
        assert_eq!(lyrics.active_line_index(1200), Some(0));
        assert_eq!(lyrics.active_line_index(4000), Some(1));
    }
    #[test]
    fn favorite_songs_lists_each_favorite_once() {
        let song = |id: &str, catalog: &str| Track {
            id: id.into(),
            title: id.into(),
            artist: String::new(),
            artist_id: None,
            album: String::new(),
            album_id: None,
            track_number: None,
            disc_number: None,
            duration_ms: 0,
            artwork_url: None,
            explicit: false,
            lossless: false,
            dolby_atmos: false,
            is_favorite: false,
            source: TrackSource::AppleLibrary {
                library_id: id.into(),
                catalog_id: Some(catalog.into()),
                preview_url: None,
            },
            audio_format: None,
        };
        let mut col = CollectionDetail {
            id: "p".into(),
            kind: CollectionKind::LibraryPlaylist,
            title: "Favorite Songs".into(),
            subtitle: String::new(),
            description: None,
            artwork_url: None,
            release_info: None,
            tracks: vec![song("a", "1"), song("b", "1"), song("c", "2")],
        };
        col.tidy_favorites(&[song("c", "2")]);
        assert_eq!(col.tracks.len(), 1);
        assert!(col.tracks[0].is_favorite);
    }
}
