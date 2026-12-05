// src/ui/mod.rs
pub mod app_menu;
pub mod artist;
pub mod collection;
pub mod home;
pub mod icons;
pub mod library;
pub mod login;
pub mod lyrics;
pub mod mini_player;
pub mod queue;
pub mod search;
pub mod settings;
pub mod sidebar;
pub mod theme;
pub mod topbar;
pub mod track_menu;
pub mod widgets;
pub mod winamp;

use crate::model::{CollectionKind, Track};
use crate::settings::{StreamBitrate, ThemeMode};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    Home,
    Search,
    LibrarySongs,
    LibraryAlbums,
    LocalFiles,
    Collection { id: String, kind: CollectionKind },
    Artist { id: String },
    Login,
    Settings,
}

#[derive(Clone, Debug)]
pub enum UiAction {
    Navigate(Route),
    SubmitSearch(String),
    PlayTracks { tracks: Vec<Track>, start_index: usize },
    PlayNext(Track),
    AddToQueue(Track),
    RemoveFromQueue(usize),
    ClearQueue,
    TogglePlayPause,
    NextTrack,
    PreviousTrack,
    SeekMs(u64),
    SetVolume(f32),
    ToggleMute,
    ToggleShuffle,
    CycleRepeat,
    ToggleLyricsPanel,
    ToggleQueuePanel,
    ToggleMiniPlayer,
    SetWinampScale(u32),
    ToggleWinampOnTop,
    SetWinampSkin(Option<String>),
    OpenSkinsFolder,
    ToggleFavorite(Track),
    AddToLibrary(Track),
    AddToPlaylist { track: Track, playlist_id: String },
    CreateStation(Track),
    SuggestLess(Track),
    ShowInAppleMusic(Track),
    CopyLink(Track),
    ShareEmail(Track),
    CopyEmbed(Track),
    CopyText(Track),
    StartWebLogin,
    HideBridgeWindow,
    SaveManualTokens {
        developer_token: String,
        media_user_token: String,
        storefront: String,
    },
    GenerateDeveloperJwt {
        team_id: String,
        key_id: String,
        p8_pem: String,
        media_user_token: String,
        storefront: String,
    },
    SignOut,
    RefreshHome,
    RefreshLibrary,
    AddLocalFolder,
    RemoveLocalFolder(usize),
    RescanLocalFolders,
    SetTheme(ThemeMode),
    SetLanguage(String),
    StopPlayback,
    CheckForUpdates,
    RestartToUpdate,
    SetAutoUpdate(bool),
    OpenUrl(String),
    VolumeStep(f32),
    GoToCurrentSong,
    ToggleFullscreen,
    OpenHelp,
    SetStorefront(String),
    SetBitrate(StreamBitrate),
    SetCloseToTray(bool),
    SetDiscord { enabled: bool, client_id: String },
    EqChanged,
    ClearCache,
    RestartBridge,
}
