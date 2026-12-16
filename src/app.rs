// src/app.rs
use std::path::PathBuf;
use std::time::Duration;

use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tokio::sync::mpsc;

use crate::api::AppleMusicClient;
use crate::api::lyrics::fetch_lyrics;
use crate::audio::PlayerCoordinator;
use crate::audio::library_scan::scan_local_folders;
use crate::bridge::BridgeHandle;
use crate::bridge::protocol::{BridgeToHost, HostToBridge};
use crate::credentials::{AuthSource, Credentials, generate_developer_jwt, save_p8_pem};
use crate::desktop::discord::DiscordPresence;
use crate::desktop::media_controls::{DesktopMediaControls, MediaAction};
use crate::desktop::tray::{DesktopTray, TrayAction};
use crate::images::ArtworkCache;
use crate::model::{
    AlbumSummary, ArtistDetail, CollectionDetail, CollectionKind, HomeSection, Lyrics,
    PlaylistSummary, SearchResults, Track,
};
use crate::paths::AppDirs;
use crate::settings::Settings;
use crate::ui::login::LoginFormState;
use crate::ui::theme::{Palette, apply_theme};
use crate::ui::widgets::RenderCtx;
use crate::ui::{Route, UiAction};

enum BackendEvent {
    PublicTokenReady(Result<String, String>),
    StorefrontDetected(String),
    HomeLoaded(Result<Vec<HomeSection>, String>),
    SearchLoaded(Result<SearchResults, String>),
    LibraryPlaylistsLoaded(Result<Vec<PlaylistSummary>, String>),
    LibraryAlbumsLoaded(Result<Vec<AlbumSummary>, String>),
    LibrarySongsLoaded(Result<Vec<Track>, String>),
    CollectionLoaded(Result<CollectionDetail, String>),
    ArtistLoaded(Result<ArtistDetail, String>),
    LyricsLoaded(Lyrics),
    LocalScanDone(Vec<Track>),
    FavoriteUpdated { track_id: String, favorite: bool },
    StationReady(String),
    BannerError(String),
}

pub struct AppleMusicApp {
    rt: tokio::runtime::Runtime,
    dirs: AppDirs,
    settings: Settings,
    creds: Credentials,
    api: AppleMusicClient,
    player: PlayerCoordinator,
    bridge: Option<BridgeHandle>,
    bridge_tx: mpsc::UnboundedSender<BridgeToHost>,
    bridge_rx: mpsc::UnboundedReceiver<BridgeToHost>,
    event_tx: mpsc::UnboundedSender<BackendEvent>,
    event_rx: mpsc::UnboundedReceiver<BackendEvent>,
    artwork: ArtworkCache,
    media_controls: DesktopMediaControls,
    discord: DiscordPresence,
    fav_checked: Option<String>,
    winamp: crate::ui::winamp::WinampUi,
    tray: DesktopTray,

    route: Route,
    search_query: String,
    home_sections: Vec<HomeSection>,
    home_loading: bool,
    home_error: Option<String>,
    search_results: Option<SearchResults>,
    search_loading: bool,
    library_playlists: Vec<PlaylistSummary>,
    library_albums: Vec<AlbumSummary>,
    library_songs: Vec<Track>,
    library_loading: bool,
    local_tracks: Vec<Track>,
    local_scanning: bool,
    current_collection: Option<CollectionDetail>,
    collection_loading: bool,
    current_artist: Option<ArtistDetail>,
    artist_loading: bool,
    current_lyrics: Option<Lyrics>,
    lyrics_loading: bool,
    last_lyrics_track_id: Option<String>,
    login_form: LoginFormState,
    login_status: Option<String>,
    banner_message: Option<String>,
    update: crate::updates::SharedState,
    launch_receipt: Option<crate::updates::Receipt>,
    update_banner_shown: bool,
    cache_bytes: u64,
    quitting: bool,
    /// Songs unfavorited in this session.
    unfavorited: Vec<Track>,
    /// Start a fresh instance once this one has shut down (tray "Restart").
    restart_on_exit: bool,
}

impl AppleMusicApp {
    pub fn new(cc: &eframe::CreationContext<'_>, dirs: AppDirs, launch: crate::updates::Launch) -> Self {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .worker_threads(4)
            .build()
            .expect("failed to start tokio runtime");

        egui_extras::install_image_loaders(&cc.egui_ctx);
        crate::ui::theme::install_fonts(&cc.egui_ctx);
        crate::skin::install_bundled(&dirs.skins_dir());
        let settings = Settings::load(&dirs);
        crate::i18n::set_language(&settings.language);
        let creds = Credentials::load(&dirs, &settings.storefront);
        let api = AppleMusicClient::new(dirs.api_cache_dir()).expect("HTTP client");
        let player = PlayerCoordinator::new(settings.volume, settings.muted, settings.eq.clone());
        let artwork = ArtworkCache::new(dirs.artwork_cache_dir());

        let hwnd = extract_hwnd(cc);
        let media_controls = DesktopMediaControls::new(hwnd);
        let discord = DiscordPresence::new(settings.discord_presence, &settings.discord_client_id);
        let tray = DesktopTray::new();

        let (bridge_tx, bridge_rx) = mpsc::unbounded_channel();
        let (event_tx, event_rx) = mpsc::unbounded_channel();
        let cache_bytes = dirs.disk_cache_bytes();

        let mut app = Self {
            rt,
            dirs,
            settings,
            creds,
            api,
            player,
            bridge: None,
            bridge_tx,
            bridge_rx,
            event_tx,
            event_rx,
            artwork,
            media_controls,
            discord,
            fav_checked: None,
            winamp: crate::ui::winamp::WinampUi::new(),
            tray,
            route: Route::Home,
            search_query: String::new(),
            home_sections: Vec::new(),
            home_loading: false,
            home_error: None,
            search_results: None,
            search_loading: false,
            library_playlists: Vec::new(),
            library_albums: Vec::new(),
            library_songs: Vec::new(),
            library_loading: false,
            local_tracks: Vec::new(),
            local_scanning: false,
            current_collection: None,
            collection_loading: false,
            current_artist: None,
            artist_loading: false,
            current_lyrics: None,
            lyrics_loading: false,
            last_lyrics_track_id: None,
            login_form: LoginFormState::default(),
            login_status: None,
            banner_message: None,
            update: Default::default(),
            launch_receipt: launch.receipt,
            update_banner_shown: false,
            cache_bytes,
            quitting: false,
            unfavorited: Vec::new(),
            restart_on_exit: false,
        };

        // The update helper restored the previous version: say so.
        if let Some(error) = launch.error {
            log::warn!("update failed: {error} ({})", launch.failure.unwrap_or_default());
            app.banner_message = Some(if error == crate::updates::Launch::RESTORED {
                crate::i18n::t("The update could not be installed; the previous version was restored.").to_string()
            } else {
                error
            });
        }
        // Remember the newest version that ever ran here (going back is never silent).
        let newest = crate::updates::policy::newest_run(crate::updates::VERSION, app.settings.newest_run.as_deref());
        if app.settings.newest_run.as_deref() != Some(newest.as_str()) {
            app.settings.newest_run = Some(newest);
            let _ = app.settings.save(&app.dirs);
        }
        app.maybe_check_updates(&cc.egui_ctx, false);

        // Start local folder scan if folders are configured.
        if !app.settings.local_folders.is_empty() {
            app.trigger_local_scan();
        }

        // If already signed in, spin up the hidden MusicKit DRM bridge and load Home + Library.
        if app.creds.is_signed_in() {
            app.ensure_bridge(false);
            app.trigger_home_load();
            app.trigger_library_load();
        } else if app.creds.has_developer_token() {
            app.trigger_home_load();
        } else {
            // Fetch Apple Music's public web storefront token so charts & search work out of the box.
            app.home_loading = true;
            let api = app.api.clone();
            let tx = app.event_tx.clone();
            app.rt.spawn(async move {
                let res = api
                    .fetch_public_developer_token()
                    .await
                    .map_err(|e| e.to_string());
                let _ = tx.send(BackendEvent::PublicTokenReady(res));
            });
        }

        app.load_winamp_skin();
        if app.settings.mini_player {
            app.apply_window_mode(&cc.egui_ctx);
        }
        app
    }

    /// Checks for an update when the last check is over a day old (or `force`).
    fn maybe_check_updates(&mut self, ctx: &egui::Context, force: bool) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if !force && now.saturating_sub(self.settings.last_update_check) < crate::updates::CHECK_INTERVAL_SECS {
            return;
        }
        crate::updates::spawn_check(
            &self.update,
            ctx,
            self.settings.auto_update,
            self.settings.newest_run.clone(),
            force,
        );
    }

    /// Per-frame bookkeeping for the updater: acknowledge a fresh install, remember
    /// finished checks and announce a downloaded update once.
    fn poll_updates(&mut self, ctx: &egui::Context) {
        if let Some(receipt) = self.launch_receipt.take() {
            // The window is up: tell the helper the new version started.
            let _ = std::thread::Builder::new().name("apple-music-update-ack".into()).spawn(move || {
                if let Err(e) = receipt.acknowledge() {
                    log::warn!("could not acknowledge the update: {e:#}");
                }
            });
        }
        let (checked, ready) = {
            let mut s = self.update.lock().unwrap_or_else(|e| e.into_inner());
            let checked = std::mem::take(&mut s.checked);
            let ready = match &s.state {
                crate::updates::DownloadState::Ready(p) => Some(p.version().to_owned()),
                _ => None,
            };
            (checked, ready)
        };
        if checked {
            self.settings.last_update_check = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let _ = self.settings.save(&self.dirs);
        }
        if let Some(version) = ready
            && !self.update_banner_shown
        {
            self.update_banner_shown = true;
            self.banner_message = Some(format!(
                "{} v{version} — {}",
                crate::i18n::t("Update ready"),
                crate::i18n::t("restart from Settings to install it")
            ));
        }
        let _ = ctx;
    }

    /// Loads the skin named in settings, falling back to the built-in one.
    fn load_winamp_skin(&mut self) {
        let name = self.settings.winamp_skin.clone();
        if !name.is_empty() {
            let path = self.dirs.skins_dir().join(&name);
            match crate::skin::Skin::from_path(&path) {
                Ok(skin) => {
                    self.winamp.set_skin(std::sync::Arc::new(skin), Some(path));
                    return;
                }
                Err(e) => {
                    self.banner_message = Some(format!("Skin '{name}': {e}"));
                    self.settings.winamp_skin.clear();
                }
            }
        }
        self.winamp.set_skin(crate::skin::Skin::builtin(), None);
    }

    /// Drop a `.wsz` on the window to install it and wear it.
    fn install_dropped_skins(&mut self, ctx: &egui::Context) {
        let dropped: Vec<std::path::PathBuf> =
            ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        for path in dropped {
            let is_skin = path
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("wsz") || x.eq_ignore_ascii_case("zip"));
            let Some(file_name) = path.file_name().filter(|_| is_skin) else {
                continue;
            };
            let dest = self.dirs.skins_dir().join(file_name);
            if std::fs::copy(&path, &dest).is_ok() {
                self.settings.winamp_skin = file_name.to_string_lossy().into_owned();
                self.load_winamp_skin();
                let _ = self.settings.save(&self.dirs);
            }
        }
    }

    /// Sets a track's favourite flag everywhere the app keeps a copy of it.
    fn apply_favorite(&mut self, track_id: &str, favorite: bool) {
        self.player.set_favorite(track_id, favorite);
        for t in &mut self.library_songs {
            if t.id == track_id {
                t.is_favorite = favorite;
            }
        }
        if let Some(col) = &mut self.current_collection {
            for t in &mut col.tracks {
                if t.id == track_id {
                    t.is_favorite = favorite;
                }
            }
        }
    }

    /// Looks up, once per track, whether the song that just started is a favourite.
    fn check_current_favorite(&mut self, current: Option<&Track>) {
        let Some(track) = current else { return };
        if self.fav_checked.as_deref() == Some(track.id.as_str()) {
            return;
        }
        self.fav_checked = Some(track.id.clone());
        let Some((song_id, is_library)) = track.rating_target() else { return };
        if !self.creds.is_signed_in() {
            return;
        }
        let (api, creds, tx, tid) = (self.api.clone(), self.creds.clone(), self.event_tx.clone(), track.id.clone());
        self.rt.spawn(async move {
            if let Ok(fav) = api.is_song_favorite(&creds, &song_id, is_library).await {
                let _ = tx.send(BackendEvent::FavoriteUpdated { track_id: tid, favorite: fav });
            }
        });
    }

    fn storefront_code(&self) -> String {
        let sf = if self.creds.storefront.is_empty() {
            self.settings.storefront.as_str()
        } else {
            self.creds.storefront.as_str()
        };
        if sf.is_empty() { "us".to_string() } else { sf.to_string() }
    }

    /// The music.apple.com page of a catalog song.
    fn song_url(&self, track: &Track) -> Option<String> {
        match track.rating_target()? {
            (id, false) => Some(format!("https://music.apple.com/{}/song/{id}", self.storefront_code())),
            _ => None,
        }
    }

    fn skin_names(&self) -> Vec<String> {
        crate::skin::list_skins(&self.dirs.skins_dir())
            .iter()
            .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .collect()
    }

    /// Switches the OS window between the full player and the Winamp mini player.
    fn apply_window_mode(&self, ctx: &egui::Context) {
        use egui::ViewportCommand as V;
        if self.settings.mini_player {
            let scale = self.settings.winamp_scale.clamp(1, crate::ui::winamp::MAX_SCALE);
            let size = crate::ui::winamp::WinampUi::window_size(scale);
            // Pin the size with min = max: a plain resize is ignored on a maximized
            // or resizable window, and this works on both.
            ctx.send_viewport_cmd(V::Maximized(false));
            ctx.send_viewport_cmd(V::Fullscreen(false));
            ctx.send_viewport_cmd(V::MinInnerSize(egui::vec2(100.0, 50.0)));
            ctx.send_viewport_cmd(V::MaxInnerSize(egui::vec2(10_000.0, 10_000.0)));
            ctx.send_viewport_cmd(V::Decorations(false));
            ctx.send_viewport_cmd(V::InnerSize(size));
            ctx.send_viewport_cmd(V::MinInnerSize(size));
            ctx.send_viewport_cmd(V::MaxInnerSize(size));
            ctx.send_viewport_cmd(V::WindowLevel(if self.settings.winamp_on_top {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            }));
        } else {
            ctx.send_viewport_cmd(V::WindowLevel(egui::WindowLevel::Normal));
            ctx.send_viewport_cmd(V::Decorations(true));
            ctx.send_viewport_cmd(V::MaxInnerSize(egui::vec2(10_000.0, 10_000.0)));
            ctx.send_viewport_cmd(V::MinInnerSize(egui::vec2(300.0, 400.0)));
            ctx.send_viewport_cmd(V::InnerSize(egui::vec2(1240.0, 820.0)));
        }
    }

    fn ensure_bridge(&mut self, visible: bool) {
        let needs_spawn = match &self.bridge {
            Some(b) => !b.is_running(),
            None => true,
        };
        if needs_spawn {
            match BridgeHandle::spawn(
                self.rt.handle(),
                self.dirs.webview_profile_dir(),
                visible,
                self.bridge_tx.clone(),
            ) {
                Ok(handle) => {
                    self.bridge = Some(handle);
                }
                Err(err) => {
                    self.login_status = Some(format!("MusicKit köprüsü başlatılamadı: {err}"));
                }
            }
        } else if visible
            && let Some(b) = &self.bridge
        {
            b.send(HostToBridge::ShowLogin);
        }
    }

    fn send_bridge_config(&self) {
        if let Some(b) = &self.bridge
            && let (Some(dev), Some(user)) = (
                self.creds.developer_token.clone(),
                self.creds.media_user_token.clone(),
            )
        {
            b.send(HostToBridge::Configure {
                developer_token: dev,
                media_user_token: user,
                storefront: self.creds.storefront.clone(),
                bitrate: self.settings.stream_bitrate.as_musickit_str().to_string(),
            });
            b.send(HostToBridge::SetVolume {
                volume: if self.settings.muted {
                    0.0
                } else {
                    self.settings.volume
                },
            });
        }
    }

    fn trigger_home_load(&mut self) {
        if !self.creds.has_developer_token() {
            return;
        }
        self.home_loading = true;
        self.home_error = None;
        let api = self.api.clone();
        let creds = self.creds.clone();
        let tx = self.event_tx.clone();
        self.rt.spawn(async move {
            let res = api.fetch_home(&creds).await.map_err(|e| e.to_string());
            let _ = tx.send(BackendEvent::HomeLoaded(res));
        });
    }

    fn trigger_library_load(&mut self) {
        if !self.creds.is_signed_in() {
            return;
        }
        self.library_loading = true;
        let api = self.api.clone();
        let creds = self.creds.clone();
        let tx = self.event_tx.clone();
        self.rt.spawn(async move {
            if let Ok(sf) = api.detect_storefront(&creds).await {
                let _ = tx.send(BackendEvent::StorefrontDetected(sf));
            }
            let pl = api
                .fetch_library_playlists(&creds)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(BackendEvent::LibraryPlaylistsLoaded(pl));

            let alb = api
                .fetch_library_albums(&creds)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(BackendEvent::LibraryAlbumsLoaded(alb));

            let songs = api
                .fetch_library_songs(&creds)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(BackendEvent::LibrarySongsLoaded(songs));
        });
    }

    fn trigger_search(&mut self, query: String) {
        let q = query.trim().to_string();
        self.search_query = q.clone();
        self.route = Route::Search;
        if q.is_empty() || !self.creds.has_developer_token() {
            return;
        }
        self.search_loading = true;
        let api = self.api.clone();
        let creds = self.creds.clone();
        let tx = self.event_tx.clone();
        self.rt.spawn(async move {
            let res = api.search(&creds, &q).await.map_err(|e| e.to_string());
            let _ = tx.send(BackendEvent::SearchLoaded(res));
        });
    }

    fn trigger_collection_load(&mut self, id: String, kind: CollectionKind) {
        self.current_collection = None;
        self.collection_loading = true;
        let api = self.api.clone();
        let creds = self.creds.clone();
        let tx = self.event_tx.clone();
        self.rt.spawn(async move {
            let res = api
                .fetch_collection(&creds, &id, kind)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(BackendEvent::CollectionLoaded(res));
        });
    }

    fn trigger_artist_load(&mut self, id: String) {
        self.current_artist = None;
        self.artist_loading = true;
        let api = self.api.clone();
        let creds = self.creds.clone();
        let tx = self.event_tx.clone();
        self.rt.spawn(async move {
            let res = api.fetch_artist(&creds, &id).await.map_err(|e| e.to_string());
            let _ = tx.send(BackendEvent::ArtistLoaded(res));
        });
    }

    fn trigger_local_scan(&mut self) {
        self.local_scanning = true;
        let folders: Vec<PathBuf> = self.settings.local_folders.clone();
        let art_dir = self.dirs.artwork_cache_dir();
        let tx = self.event_tx.clone();
        self.rt.spawn_blocking(move || {
            let tracks = scan_local_folders(&folders, &art_dir);
            let _ = tx.send(BackendEvent::LocalScanDone(tracks));
        });
    }

    fn maybe_fetch_lyrics(&mut self, track: &Track) {
        if self.last_lyrics_track_id.as_deref() == Some(track.id.as_str()) {
            return;
        }
        self.last_lyrics_track_id = Some(track.id.clone());
        self.current_lyrics = None;
        self.lyrics_loading = true;
        let api = self.api.clone();
        let creds = self.creds.clone();
        let track_clone = track.clone();
        let tx = self.event_tx.clone();
        self.rt.spawn(async move {
            if let Ok(lyrics) = fetch_lyrics(&api, &creds, &track_clone).await {
                let _ = tx.send(BackendEvent::LyricsLoaded(lyrics));
            }
        });
    }

    fn drain_bridge_events(&mut self) {
        while let Ok(ev) = self.bridge_rx.try_recv() {
            match &ev {
                BridgeToHost::Ready => {
                    self.send_bridge_config();
                }
                BridgeToHost::TokensCaptured {
                    developer_token,
                    media_user_token,
                    storefront,
                } => {
                    let was_signed_in = self.creds.is_signed_in();
                    let mut updated = false;
                    if let Some(dev) = developer_token
                        && self.creds.developer_token.as_deref() != Some(dev.as_str())
                    {
                        self.creds.developer_token = Some(dev.clone());
                        updated = true;
                    }
                    if let Some(user) = media_user_token
                        && self.creds.media_user_token.as_deref() != Some(user.as_str())
                    {
                        self.creds.media_user_token = Some(user.clone());
                        self.creds.source = AuthSource::WebSession;
                        updated = true;
                    }
                    if let Some(sf) = storefront
                        && !sf.is_empty()
                        && !self.settings.storefront_locked
                    {
                        self.creds.storefront = sf.clone();
                        self.settings.storefront = sf.clone();
                    }
                    if updated {
                        let _ = self.creds.save(&self.dirs);
                        let _ = self.settings.save(&self.dirs);
                        if self.creds.is_signed_in() {
                            self.login_status = Some(
                                "Apple Music oturumu yakalandı ve Windows Credential Manager'a kaydedildi!"
                                    .to_string(),
                            );
                            if let Some(b) = &self.bridge {
                                b.send(HostToBridge::HideWindow);
                            }
                            self.send_bridge_config();
                            if !was_signed_in {
                                self.trigger_home_load();
                                self.trigger_library_load();
                            }
                        }
                    }
                }
                BridgeToHost::Error { message } => {
                    self.banner_message = Some(format!("MusicKit Köprüsü: {message}"));
                }
                _ => {}
            }
            self.player.handle_bridge_event(
                &ev,
                self.bridge.as_ref(),
                self.rt.handle(),
                self.api.http(),
            );
        }
    }

    fn drain_backend_events(&mut self) {
        while let Ok(ev) = self.event_rx.try_recv() {
            match ev {
                BackendEvent::PublicTokenReady(Ok(tok)) => {
                    if !self.creds.has_developer_token() {
                        self.creds.developer_token = Some(tok);
                    }
                    self.trigger_home_load();
                }
                BackendEvent::PublicTokenReady(Err(err)) => {
                    self.home_loading = false;
                    self.home_error = Some(format!(
                        "Katalog ön yüklenemedi ({err}). Apple ID ile giriş yapabilir veya yerel dosyalarınızı dinleyebilirsiniz."
                    ));
                }
                BackendEvent::StorefrontDetected(sf) => {
                    if !sf.is_empty() && sf != self.creds.storefront && !self.settings.storefront_locked {
                        self.creds.storefront = sf.clone();
                        self.settings.storefront = sf;
                        let _ = self.creds.save(&self.dirs);
                        let _ = self.settings.save(&self.dirs);
                    }
                }
                BackendEvent::HomeLoaded(res) => {
                    self.home_loading = false;
                    match res {
                        Ok(mut sections) => {
                            crate::blocklist::home(&mut sections);
                            self.home_sections = sections;
                            self.home_error = None;
                        }
                        Err(e) => self.home_error = Some(e),
                    }
                    self.cache_bytes = self.dirs.disk_cache_bytes();
                }
                BackendEvent::SearchLoaded(res) => {
                    self.search_loading = false;
                    match res {
                        Ok(mut sr) => {
                            crate::blocklist::search(&mut sr);
                            self.search_results = Some(sr);
                        }
                        Err(e) => self.banner_message = Some(format!("Arama hatası: {e}")),
                    }
                }
                BackendEvent::LibraryPlaylistsLoaded(res) => {
                    self.library_loading = false;
                    if let Ok(mut list) = res {
                        crate::blocklist::playlists(&mut list);
                        self.library_playlists = list;
                    }
                }
                BackendEvent::LibraryAlbumsLoaded(res) => {
                    if let Ok(mut list) = res {
                        crate::blocklist::albums(&mut list);
                        self.library_albums = list;
                    }
                }
                BackendEvent::LibrarySongsLoaded(res) => {
                    if let Ok(mut list) = res {
                        crate::blocklist::tracks(&mut list);
                        self.library_songs = list;
                    }
                }
                BackendEvent::CollectionLoaded(res) => {
                    self.collection_loading = false;
                    match res {
                        Ok(mut col) => {
                            crate::blocklist::collection(&mut col);
                            col.tidy_favorites(&self.unfavorited);
                            self.current_collection = Some(col);
                        }
                        Err(e) => self.banner_message = Some(format!("Yükleme hatası: {e}")),
                    }
                }
                BackendEvent::ArtistLoaded(res) => {
                    self.artist_loading = false;
                    match res {
                        Ok(mut ar) => {
                            crate::blocklist::artist(&mut ar);
                            self.current_artist = Some(ar);
                        }
                        Err(e) => self.banner_message = Some(format!("Sanatçı hatası: {e}")),
                    }
                }
                BackendEvent::LyricsLoaded(lyrics) => {
                    self.lyrics_loading = false;
                    self.current_lyrics = Some(lyrics);
                }
                BackendEvent::LocalScanDone(tracks) => {
                    self.local_scanning = false;
                    let mut tracks = tracks;
                    crate::blocklist::tracks(&mut tracks);
                    self.local_tracks = tracks;
                }
                BackendEvent::FavoriteUpdated { track_id, favorite } => {
                    self.player.set_favorite(&track_id, favorite);
                    for t in &mut self.library_songs {
                        if t.id == track_id {
                            t.is_favorite = favorite;
                        }
                    }
                    if let Some(col) = &mut self.current_collection {
                        for t in &mut col.tracks {
                            if t.id == track_id {
                                t.is_favorite = favorite;
                            }
                        }
                    }
                }
                BackendEvent::StationReady(station_id) => {
                    self.banner_message = None;
                    self.player.start_station(station_id, self.bridge.as_ref());
                }
                BackendEvent::BannerError(msg) => {
                    self.banner_message = Some(msg);
                }
            }
        }
    }

    fn process_actions(&mut self, ctx: &egui::Context, actions: Vec<UiAction>) {
        for action in actions {
            match action {
                UiAction::Navigate(route) => {
                    match &route {
                        Route::Collection { id, kind } => {
                            self.trigger_collection_load(id.clone(), kind.clone());
                        }
                        Route::Artist { id } => {
                            self.trigger_artist_load(id.clone());
                        }
                        Route::LibrarySongs | Route::LibraryAlbums => {
                            if self.library_songs.is_empty() && self.creds.is_signed_in() {
                                self.trigger_library_load();
                            }
                        }
                        _ => {}
                    }
                    self.route = route;
                }
                UiAction::SubmitSearch(q) => self.trigger_search(q),
                UiAction::PlayTracks {
                    tracks,
                    start_index,
                } => {
                    self.player.play_track_list(
                        tracks,
                        start_index,
                        self.bridge.as_ref(),
                        self.rt.handle(),
                        self.api.http(),
                    );
                }
                UiAction::PlayNext(t) => self.player.enqueue_next(t),
                UiAction::AddToQueue(t) => self.player.enqueue_last(t),
                UiAction::RemoveFromQueue(idx) => self.player.remove_from_queue(idx),
                UiAction::ClearQueue => self.player.clear_queue(),
                UiAction::TogglePlayPause => self.player.toggle_play_pause(self.bridge.as_ref()),
                UiAction::NextTrack => {
                    self.player
                        .next_track(self.bridge.as_ref(), self.rt.handle(), self.api.http());
                }
                UiAction::PreviousTrack => {
                    self.player.previous_track(
                        self.bridge.as_ref(),
                        self.rt.handle(),
                        self.api.http(),
                    );
                }
                UiAction::SeekMs(ms) => self.player.seek_ms(ms, self.bridge.as_ref()),
                UiAction::SetVolume(vol) => {
                    self.settings.volume = vol;
                    self.settings.muted = false;
                    self.player.set_volume(vol, self.bridge.as_ref());
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::ToggleMute => {
                    self.settings.muted = !self.settings.muted;
                    self.player.toggle_mute(self.bridge.as_ref());
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::ToggleShuffle => self.player.toggle_shuffle(),
                UiAction::CycleRepeat => self.player.cycle_repeat(),
                UiAction::ToggleLyricsPanel => {
                    self.settings.show_lyrics_panel = !self.settings.show_lyrics_panel;
                    if self.settings.show_lyrics_panel {
                        self.settings.show_queue_panel = false;
                    }
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::ToggleQueuePanel => {
                    self.settings.show_queue_panel = !self.settings.show_queue_panel;
                    if self.settings.show_queue_panel {
                        self.settings.show_lyrics_panel = false;
                    }
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::ToggleMiniPlayer => {
                    self.settings.mini_player = !self.settings.mini_player;
                    self.apply_window_mode(&ctx);
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::SetWinampScale(n) => {
                    self.settings.winamp_scale = n.clamp(1, crate::ui::winamp::MAX_SCALE);
                    if self.settings.mini_player {
                        self.apply_window_mode(&ctx);
                    }
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::ToggleWinampOnTop => {
                    self.settings.winamp_on_top = !self.settings.winamp_on_top;
                    if self.settings.mini_player {
                        self.apply_window_mode(&ctx);
                    }
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::SetWinampSkin(name) => {
                    self.settings.winamp_skin = name.unwrap_or_default();
                    self.load_winamp_skin();
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::OpenSkinsFolder => {
                    let dir = self.dirs.skins_dir();
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = std::process::Command::new("explorer").arg(&dir).spawn();
                }
                UiAction::ToggleFavorite(track) => {
                    if let Some((song_id, is_library)) = track.rating_target() {
                        let next_fav = !track.is_favorite;
                        // Optimistic: the star flips at once, and flips back on failure.
                        self.apply_favorite(&track.id, next_fav);
                        self.unfavorited.retain(|t| !t.same_song(&track));
                        if !next_fav {
                            self.unfavorited.push(track.clone());
                            if let Some(col) = &mut self.current_collection {
                                col.tidy_favorites(&self.unfavorited);
                            }
                        }
                        let api = self.api.clone();
                        let creds = self.creds.clone();
                        let tx = self.event_tx.clone();
                        let tid = track.id.clone();
                        self.rt.spawn(async move {
                            if let Err(e) = api
                                .set_song_favorite(&creds, &song_id, is_library, next_fav)
                                .await
                            {
                                let _ = tx.send(BackendEvent::FavoriteUpdated {
                                    track_id: tid,
                                    favorite: !next_fav,
                                });
                                let _ = tx.send(BackendEvent::BannerError(e.to_string()));
                            }
                        });
                    }
                }
                UiAction::AddToLibrary(track) => {
                    if let Some((id, false)) = track.rating_target() {
                        let (api, creds, tx) = (self.api.clone(), self.creds.clone(), self.event_tx.clone());
                        self.rt.spawn(async move {
                            let msg = match api.add_song_to_library(&creds, &id).await {
                                Ok(()) => "Added to Library".to_string(),
                                Err(e) => e.to_string(),
                            };
                            let _ = tx.send(BackendEvent::BannerError(msg));
                        });
                    }
                }
                UiAction::AddToPlaylist { track, playlist_id } => {
                    if let Some((id, is_library)) = track.rating_target() {
                        let (api, creds, tx) = (self.api.clone(), self.creds.clone(), self.event_tx.clone());
                        self.rt.spawn(async move {
                            let msg = match api.add_song_to_playlist(&creds, &playlist_id, &id, is_library).await {
                                Ok(()) => "Added to playlist".to_string(),
                                Err(e) => e.to_string(),
                            };
                            let _ = tx.send(BackendEvent::BannerError(msg));
                        });
                    }
                }
                UiAction::CreateStation(track) => {
                    if let Some((id, false)) = track.rating_target() {
                        let (api, creds, tx) = (self.api.clone(), self.creds.clone(), self.event_tx.clone());
                        self.banner_message = Some("Creating station…".to_string());
                        self.rt.spawn(async move {
                            let ev = match api.fetch_song_station(&creds, &id).await {
                                Ok(station_id) => BackendEvent::StationReady(station_id),
                                Err(e) => BackendEvent::BannerError(e.to_string()),
                            };
                            let _ = tx.send(ev);
                        });
                    }
                }
                UiAction::SuggestLess(track) => {
                    if let Some((id, is_library)) = track.rating_target() {
                        let (api, creds, tx) = (self.api.clone(), self.creds.clone(), self.event_tx.clone());
                        self.rt.spawn(async move {
                            let msg = match api.set_song_rating(&creds, &id, is_library, -1).await {
                                Ok(()) => "You'll get fewer suggestions like this".to_string(),
                                Err(e) => e.to_string(),
                            };
                            let _ = tx.send(BackendEvent::BannerError(msg));
                        });
                    }
                }
                UiAction::ShowInAppleMusic(track) => {
                    if let Some(url) = self.song_url(&track) {
                        let _ = std::process::Command::new("cmd")
                            .args(["/C", "start", "", &url])
                            .spawn();
                    }
                }
                UiAction::CopyLink(track) => {
                    if let Some(url) = self.song_url(&track) {
                        ctx.copy_text(url);
                        self.banner_message = Some("Link copied".to_string());
                    }
                }
                UiAction::ShareEmail(track) => {
                    if let Some(url) = self.song_url(&track) {
                        let subject = urlencoding::encode(&format!("{} — {}", track.title, track.artist)).into_owned();
                        let body = urlencoding::encode(&url).into_owned();
                        let mailto = format!("mailto:?subject={subject}&body={body}");
                        let _ = std::process::Command::new("cmd")
                            .args(["/C", "start", "", &mailto.replace('&', "^&")])
                            .spawn();
                    }
                }
                UiAction::CopyEmbed(track) => {
                    if let Some((id, false)) = track.rating_target() {
                        let sf = self.storefront_code();
                        ctx.copy_text(format!(
                            "<iframe allow=\"autoplay *; encrypted-media *; fullscreen *; clipboard-write\" frameborder=\"0\" height=\"175\" style=\"width:100%;max-width:660px;overflow:hidden;border-radius:10px;\" sandbox=\"allow-forms allow-popups allow-same-origin allow-scripts allow-storage-access-by-user-activation allow-top-navigation-by-user-activation\" src=\"https://embed.music.apple.com/{sf}/song/{id}\"></iframe>"
                        ));
                        self.banner_message = Some("Embed code copied".to_string());
                    }
                }
                UiAction::CopyText(track) => {
                    ctx.copy_text(format!("{} — {}", track.title, track.artist));
                }
                UiAction::StartWebLogin => {
                    self.login_status = Some(
                        "Apple Music giriş penceresi açılıyor. Apple ID ile giriş yaptığınızda otomatik bağlanacak."
                            .to_string(),
                    );
                    self.ensure_bridge(true);
                }
                UiAction::HideBridgeWindow => {
                    if let Some(b) = &self.bridge {
                        b.send(HostToBridge::HideWindow);
                    }
                }
                UiAction::SaveManualTokens {
                    developer_token,
                    media_user_token,
                    storefront,
                } => {
                    if !developer_token.is_empty() {
                        self.creds.developer_token = Some(developer_token);
                    }
                    if !media_user_token.is_empty() {
                        self.creds.media_user_token = Some(media_user_token);
                        self.creds.source = AuthSource::WebSession;
                    }
                    if !storefront.is_empty() {
                        self.creds.storefront = storefront.clone();
                        self.settings.storefront = storefront;
                    }
                    match self.creds.save(&self.dirs) {
                        Ok(()) => {
                            self.login_status = Some("Token'lar kaydedildi.".to_string());
                            let _ = self.settings.save(&self.dirs);
                            if self.creds.is_signed_in() {
                                self.ensure_bridge(false);
                                self.send_bridge_config();
                                self.trigger_library_load();
                            }
                            self.trigger_home_load();
                        }
                        Err(e) => self.login_status = Some(format!("Kaydetme hatası: {e}")),
                    }
                }
                UiAction::GenerateDeveloperJwt {
                    team_id,
                    key_id,
                    p8_pem,
                    media_user_token,
                    storefront,
                } => match generate_developer_jwt(&team_id, &key_id, &p8_pem, 180) {
                    Ok(jwt) => {
                        let _ = save_p8_pem(&p8_pem);
                        self.settings.developer_team_id = team_id;
                        self.settings.developer_key_id = key_id;
                        self.creds.developer_token = Some(jwt);
                        if !media_user_token.is_empty() {
                            self.creds.media_user_token = Some(media_user_token);
                        }
                        if !storefront.is_empty() {
                            self.creds.storefront = storefront.clone();
                            self.settings.storefront = storefront;
                        }
                        self.creds.source = AuthSource::DeveloperKey;
                        let _ = self.creds.save(&self.dirs);
                        let _ = self.settings.save(&self.dirs);
                        self.login_status =
                            Some("ES256 MusicKit Developer JWT oluşturuldu ve kaydedildi.".to_string());
                        if self.creds.is_signed_in() {
                            self.ensure_bridge(false);
                            self.send_bridge_config();
                            self.trigger_library_load();
                        }
                        self.trigger_home_load();
                    }
                    Err(e) => self.login_status = Some(format!("JWT hatası: {e}")),
                },
                UiAction::SignOut => {
                    let _ = Credentials::clear(&self.dirs);
                    self.creds = Credentials {
                        storefront: self.settings.storefront.clone(),
                        ..Default::default()
                    };
                    self.library_playlists.clear();
                    self.library_albums.clear();
                    self.library_songs.clear();
                    if let Some(b) = self.bridge.take() {
                        b.shutdown();
                    }
                    self.login_status = Some("Oturum kapatıldı.".to_string());
                }
                UiAction::RefreshHome => self.trigger_home_load(),
                UiAction::RefreshLibrary => self.trigger_library_load(),
                UiAction::AddLocalFolder => {
                    if let Some(folder) = rfd::FileDialog::new().pick_folder()
                        && !self.settings.local_folders.contains(&folder)
                    {
                        self.settings.local_folders.push(folder);
                        let _ = self.settings.save(&self.dirs);
                        self.trigger_local_scan();
                    }
                }
                UiAction::RemoveLocalFolder(idx) => {
                    if idx < self.settings.local_folders.len() {
                        self.settings.local_folders.remove(idx);
                        let _ = self.settings.save(&self.dirs);
                        self.trigger_local_scan();
                    }
                }
                UiAction::RescanLocalFolders => self.trigger_local_scan(),
                UiAction::CheckForUpdates => self.maybe_check_updates(ctx, true),
                UiAction::SetAutoUpdate(on) => {
                    self.settings.auto_update = on;
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::OpenUrl(url) => ctx.open_url(egui::OpenUrl::new_tab(url)),
                UiAction::RestartToUpdate => {
                    let args: Vec<String> = std::env::args().skip(1).collect();
                    if crate::updates::restart_to_update(&self.update, args) {
                        self.quitting = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                UiAction::StopPlayback => {
                    self.player.pause(self.bridge.as_ref());
                    self.player.seek_ms(0, self.bridge.as_ref());
                }
                UiAction::VolumeStep(d) => {
                    let v = (self.settings.volume + d).clamp(0.0, 1.0);
                    self.settings.volume = v;
                    self.settings.muted = false;
                    self.player.set_volume(v, self.bridge.as_ref());
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::GoToCurrentSong => {
                    if let Some(t) = self.player.snapshot().current
                        && let Some(id) = t.album_id.clone()
                    {
                        let kind = if t.rating_target().is_some_and(|(_, lib)| lib) {
                            crate::model::CollectionKind::LibraryAlbum
                        } else {
                            crate::model::CollectionKind::CatalogAlbum
                        };
                        self.process_actions(ctx, vec![UiAction::Navigate(Route::Collection { id, kind })]);
                    }
                }
                UiAction::ToggleFullscreen => {
                    let fs = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fs));
                }
                UiAction::OpenHelp => {
                    ctx.open_url(egui::OpenUrl::new_tab("https://support.apple.com/guide/music-web/welcome/web"));
                }
                UiAction::SetLanguage(code) => {
                    crate::i18n::set_language(&code);
                    self.tray.relabel();
                    self.settings.language = code;
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::SetTheme(mode) => {
                    self.settings.theme = mode;
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::SetStorefront(sf) => {
                    // A hand-picked store sticks: account auto-detection stops overriding it.
                    self.settings.storefront_locked = true;
                    self.settings.storefront = sf.clone();
                    self.creds.storefront = sf;
                    let _ = self.settings.save(&self.dirs);
                    let _ = self.creds.save(&self.dirs);
                    self.trigger_home_load();
                }
                UiAction::SetBitrate(br) => {
                    self.settings.stream_bitrate = br;
                    let _ = self.settings.save(&self.dirs);
                    self.send_bridge_config();
                }
                UiAction::SetCloseToTray(v) => {
                    self.settings.close_to_tray = v;
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::SetDiscord { enabled, client_id } => {
                    self.settings.discord_presence = enabled;
                    self.settings.discord_client_id = client_id;
                    self.discord
                        .configure(enabled, &self.settings.discord_client_id);
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::EqChanged => {
                    self.player.set_eq(self.settings.eq.clone());
                    let _ = self.settings.save(&self.dirs);
                }
                UiAction::ClearCache => {
                    let _ = self.dirs.clear_cache();
                    self.artwork.clear_memory();
                    self.cache_bytes = self.dirs.disk_cache_bytes();
                }
                UiAction::RestartBridge => {
                    if let Some(b) = self.bridge.take() {
                        b.shutdown();
                    }
                    self.ensure_bridge(false);
                }
            }
        }
    }

    fn handle_shortcuts(&self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Space) {
                actions.push(UiAction::TogglePlayPause);
            }
            if i.modifiers.command && i.key_pressed(egui::Key::ArrowRight) {
                actions.push(UiAction::NextTrack);
            }
            if i.modifiers.command && i.key_pressed(egui::Key::ArrowLeft) {
                actions.push(UiAction::PreviousTrack);
            }
            if i.modifiers.command && i.key_pressed(egui::Key::K) {
                actions.push(UiAction::Navigate(Route::Search));
            }
            if i.modifiers.command && i.key_pressed(egui::Key::L) {
                actions.push(UiAction::ToggleLyricsPanel);
            }
            if i.modifiers.command && i.key_pressed(egui::Key::M) {
                actions.push(UiAction::ToggleMiniPlayer);
            }
            if i.modifiers.command && i.key_pressed(egui::Key::ArrowUp) {
                actions.push(UiAction::VolumeStep(0.05));
            }
            if i.modifiers.command && i.key_pressed(egui::Key::ArrowDown) {
                actions.push(UiAction::VolumeStep(-0.05));
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Period) {
                actions.push(UiAction::StopPlayback);
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Comma) {
                actions.push(UiAction::Navigate(Route::Settings));
            }
            if i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::E) {
                actions.push(UiAction::Navigate(Route::Settings));
            }
            if i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::F) {
                actions.push(UiAction::ToggleFullscreen);
            }
            if i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::L) {
                actions.push(UiAction::ToggleQueuePanel);
            }
            if i.key_pressed(egui::Key::F1) {
                actions.push(UiAction::OpenHelp);
            }
        });
    }

    fn poll_desktop_integrations(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        for media_act in self.media_controls.poll_actions() {
            match media_act {
                MediaAction::Play => self.player.resume(self.bridge.as_ref()),
                MediaAction::Pause => self.player.pause(self.bridge.as_ref()),
                MediaAction::Toggle => actions.push(UiAction::TogglePlayPause),
                MediaAction::Next => actions.push(UiAction::NextTrack),
                MediaAction::Previous => actions.push(UiAction::PreviousTrack),
                MediaAction::Stop => self.player.pause(self.bridge.as_ref()),
                MediaAction::SeekMs(ms) => actions.push(UiAction::SeekMs(ms)),
            }
        }

        for tray_act in self.tray.poll_actions() {
            match tray_act {
                TrayAction::ShowWindow => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                TrayAction::PlayPause => actions.push(UiAction::TogglePlayPause),
                TrayAction::Next => actions.push(UiAction::NextTrack),
                TrayAction::Previous => actions.push(UiAction::PreviousTrack),
                action @ (TrayAction::Restart | TrayAction::Quit) => {
                    self.restart_on_exit = action == TrayAction::Restart;
                    self.quitting = true;
                    if let Some(b) = self.bridge.take() {
                        b.shutdown();
                    }
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }
}

impl eframe::App for AppleMusicApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Close-to-tray handling
        if ctx.input(|i| i.viewport().close_requested()) && self.settings.close_to_tray && !self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        let palette = Palette::for_mode(self.settings.theme, &ctx);
        apply_theme(&ctx, palette);
        self.poll_updates(&ctx);

        self.artwork.poll(&ctx);
        self.drain_bridge_events();
        self.drain_backend_events();
        self.player
            .poll(self.bridge.as_ref(), self.rt.handle(), self.api.http());

        let snap = self.player.snapshot();
        self.check_current_favorite(snap.current.as_ref());
        self.media_controls.sync(&snap);
        self.discord.sync(&snap);

        if let Some(cur) = &snap.current
            && self.settings.show_lyrics_panel
        {
            self.maybe_fetch_lyrics(cur);
        }

        let mut actions = Vec::new();
        self.install_dropped_skins(&ctx);
        self.handle_shortcuts(&ctx, &mut actions);
        self.poll_desktop_integrations(&ctx, &mut actions);

        let skin_names = if self.route == Route::Settings { self.skin_names() } else { Vec::new() };
        let bridge_connected = self.bridge.as_ref().is_some_and(BridgeHandle::is_connected);
        let signed_in = self.creds.is_signed_in();

        if self.settings.mini_player {
            let scale = self.settings.winamp_scale;
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(egui::Color32::BLACK))
                .show(ui, |ui| {
                    let kbps = self.settings.stream_bitrate.kbps();
                    crate::ui::winamp::show(ui, &mut self.winamp, &snap, scale, kbps, &mut actions);
                });
        } else {
            // Left sidebar
            egui::Panel::left("apple_music_sidebar")
                .resizable(true)
                .default_size(227.0)
                .size_range(200.0..=300.0)
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    let mut rctx = RenderCtx {
                        palette,
                        artwork: &mut self.artwork,
                        rt: self.rt.handle(),
                        http: self.api.http(),
                        current_track_id: snap.current.as_ref().map(|t| t.id.as_str()),
                        is_playing: snap.playing,
                    };
                    crate::ui::sidebar::show_sidebar(
                        ui,
                        &mut rctx,
                        &self.route,
                        &mut self.search_query,
                        &self.library_playlists,
                        signed_in,
                        bridge_connected,
                        &mut actions,
                    );
                });

            // Top Apple Music transport bar
            egui::Panel::top("apple_music_topbar")
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    let mut rctx = RenderCtx {
                        palette,
                        artwork: &mut self.artwork,
                        rt: self.rt.handle(),
                        http: self.api.http(),
                        current_track_id: snap.current.as_ref().map(|t| t.id.as_str()),
                        is_playing: snap.playing,
                    };
                    crate::ui::topbar::show_topbar(
                        ui,
                        &mut rctx,
                        &snap,
                        self.settings.show_lyrics_panel,
                        self.settings.show_queue_panel,
                        &self.library_playlists,
                        &mut actions,
                    );
                });

            // Optional right drawer (Lyrics or Queue)
            if self.settings.show_lyrics_panel {
                egui::Panel::right("apple_music_lyrics")
                    .resizable(true)
                    .default_size(310.0)
                    .size_range(240.0..=440.0)
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| {
                        crate::ui::lyrics::show_lyrics_panel(
                            ui,
                            palette,
                            &snap,
                            self.current_lyrics.as_ref(),
                            self.lyrics_loading,
                            &mut actions,
                        );
                    });
            } else if self.settings.show_queue_panel {
                egui::Panel::right("apple_music_queue")
                    .resizable(true)
                    .default_size(300.0)
                    .size_range(230.0..=420.0)
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| {
                        let mut rctx = RenderCtx {
                            palette,
                            artwork: &mut self.artwork,
                            rt: self.rt.handle(),
                            http: self.api.http(),
                            current_track_id: snap.current.as_ref().map(|t| t.id.as_str()),
                            is_playing: snap.playing,
                        };
                        crate::ui::queue::show_queue_panel(
                            ui,
                            &mut rctx,
                            self.player.queue(),
                            self.player.history(),
                            &mut actions,
                        );
                    });
            }

            // Main content area
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(palette.bg).inner_margin(egui::Margin::symmetric(30, 18)))
                .show(ui, |ui| {
                    // Status/notice banner
                    let notice = snap
                        .status_notice
                        .clone()
                        .or_else(|| self.banner_message.clone());
                    if let Some(msg) = notice {
                        let mut dismiss = false;
                        egui::Frame::new()
                            .fill(palette.accent_soft)
                            .corner_radius(egui::CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(10, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(&msg).size(12.0));
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if crate::ui::icons::small_icon_button(ui, crate::ui::icons::Icon::Close, ui.visuals().text_color()).clicked() {
                                                dismiss = true;
                                            }
                                        },
                                    );
                                });
                            });
                        if dismiss {
                            self.banner_message = None;
                        }
                        ui.add_space(10.0);
                    }

                    let mut rctx = RenderCtx {
                        palette,
                        artwork: &mut self.artwork,
                        rt: self.rt.handle(),
                        http: self.api.http(),
                        current_track_id: snap.current.as_ref().map(|t| t.id.as_str()),
                        is_playing: snap.playing,
                    };

                    match &self.route {
                        Route::Home => crate::ui::home::show_home(
                            ui,
                            &mut rctx,
                            &self.home_sections,
                            self.home_loading,
                            signed_in,
                            self.home_error.as_deref(),
                            &mut actions,
                        ),
                        Route::Search => crate::ui::search::show_search(
                            ui,
                            &mut rctx,
                            &mut self.search_query,
                            self.search_results.as_ref(),
                            &self.local_tracks,
                            self.search_loading,
                            &mut actions,
                        ),
                        Route::LibrarySongs => crate::ui::library::show_library_songs(
                            ui,
                            &mut rctx,
                            &self.library_songs,
                            signed_in,
                            self.library_loading,
                            &mut actions,
                        ),
                        Route::LibraryAlbums => crate::ui::library::show_library_albums(
                            ui,
                            &mut rctx,
                            &self.library_albums,
                            signed_in,
                            self.library_loading,
                            &mut actions,
                        ),
                        Route::LocalFiles => crate::ui::library::show_local_files(
                            ui,
                            &mut rctx,
                            &self.local_tracks,
                            self.local_scanning,
                            &mut actions,
                        ),
                        Route::Collection { .. } => crate::ui::collection::show_collection(
                            ui,
                            &mut rctx,
                            self.current_collection.as_ref(),
                            self.collection_loading,
                            &mut actions,
                        ),
                        Route::Artist { .. } => crate::ui::artist::show_artist(
                            ui,
                            &mut rctx,
                            self.current_artist.as_ref(),
                            self.artist_loading,
                            &mut actions,
                        ),
                        Route::Login => crate::ui::login::show_login(
                            ui,
                            palette,
                            &self.creds,
                            bridge_connected,
                            self.login_status.as_deref(),
                            &mut self.login_form,
                            &mut actions,
                        ),
                        Route::Settings => crate::ui::settings::show_settings(
                            ui,
                            palette,
                            &mut self.settings,
                            &skin_names,
                            bridge_connected,
                            self.cache_bytes,
                            &crate::updates::snapshot(&self.update),
                            &mut actions,
                        ),
                    }
                });
        }

        self.process_actions(&ctx, actions);

        // Adaptive repaint cadence: 30 FPS when playing/buffering, 4 FPS when idle to keep CPU ~0%.
        if snap.playing || snap.buffering {
            ctx.request_repaint_after(Duration::from_millis(33));
        } else {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = self.settings.save(&self.dirs);
        if let Some(b) = self.bridge.take() {
            b.shutdown();
        }
        if self.restart_on_exit
            && let Err(e) = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).spawn())
        {
            log::error!("restart failed: {e}");
        }
    }
}

fn extract_hwnd(cc: &eframe::CreationContext<'_>) -> Option<*mut std::ffi::c_void> {
    let handle = cc.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(w) => Some(w.hwnd.get() as *mut std::ffi::c_void),
        _ => None,
    }
}
