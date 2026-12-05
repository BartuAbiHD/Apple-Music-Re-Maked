// src/bridge/protocol.rs
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HostToBridge {
    Configure {
        developer_token: String,
        media_user_token: String,
        storefront: String,
        bitrate: String,
    },
    Play {
        song_id: String,
        is_library: bool,
        start_ms: u64,
    },
    PlayStation {
        station_id: String,
    },
    SkipNext,
    Pause,
    Resume,
    Stop,
    Seek {
        position_ms: u64,
    },
    SetVolume {
        volume: f32,
    },
    ShowLogin,
    HideWindow,
    Shutdown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BridgeToHost {
    Ready,
    TokensCaptured {
        developer_token: Option<String>,
        media_user_token: Option<String>,
        storefront: Option<String>,
    },
    State {
        playing: bool,
        buffering: bool,
        position_ms: u64,
        duration_ms: u64,
        volume: f32,
        current_id: Option<String>,
    },
    /// The item MusicKit moved to by itself (radio stations choose their own songs).
    NowPlaying {
        id: String,
        title: String,
        artist: String,
        album: String,
        artwork_url: Option<String>,
        duration_ms: u64,
    },
    Ended,
    Error {
        message: String,
    },
    Log {
        message: String,
    },
}
