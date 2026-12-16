// src/settings.rs
use std::path::PathBuf;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::paths::{AppDirs, write_atomic};

pub const EQ_BAND_FREQS: [f32; 10] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StreamBitrate {
    Standard,
    #[default]
    High,
}

impl StreamBitrate {
    pub fn kbps(self) -> u32 {
        match self {
            Self::Standard => 64,
            Self::High => 256,
        }
    }

    pub fn as_musickit_str(self) -> &'static str {
        match self {
            Self::Standard => "STANDARD",
            Self::High => "HIGH",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard (64 kbps HE-AAC)",
            Self::High => "High Quality (256 kbps AAC)",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EqSettings {
    pub enabled: bool,
    pub preamp_db: f32,
    pub bands_db: [f32; 10],
    pub preset_name: String,
}

impl Default for EqSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            preamp_db: 0.0,
            bands_db: [0.0; 10],
            preset_name: "Flat".to_string(),
        }
    }
}

impl EqSettings {
    pub fn presets() -> &'static [(&'static str, [f32; 10])] {
        &[
            ("Flat", [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            ("Bass Boost", [6.0, 5.0, 4.0, 2.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0]),
            ("Acoustic", [3.0, 2.5, 1.5, 0.5, 1.5, 1.5, 2.5, 3.0, 2.5, 1.5]),
            ("Electronic", [4.5, 3.5, 1.0, 0.0, -1.5, 1.5, 0.5, 1.5, 3.5, 4.5]),
            ("Vocal Boost", [-2.0, -1.5, 0.0, 2.5, 4.0, 4.0, 2.5, 0.5, -0.5, -1.0]),
            ("Late Night", [3.5, 2.5, 1.5, 0.5, 0.0, 0.0, 0.5, 1.5, 2.5, 3.5]),
            ("Rock", [4.0, 3.0, 1.5, -0.5, -1.5, 0.5, 2.0, 3.5, 4.0, 3.5]),
        ]
    }

    pub fn apply_preset(&mut self, name: &str) {
        if let Some((preset, gains)) = Self::presets().iter().find(|(n, _)| *n == name) {
            self.preset_name = (*preset).to_string();
            self.bands_db = *gains;
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemeMode,
    pub storefront: String,
    pub volume: f32,
    pub muted: bool,
    pub stream_bitrate: StreamBitrate,
    pub close_to_tray: bool,
    pub discord_presence: bool,
    pub discord_client_id: String,
    pub show_lyrics_panel: bool,
    pub show_queue_panel: bool,
    pub mini_player: bool,
    pub winamp_scale: u32,
    pub winamp_on_top: bool,
    pub winamp_skin: String,
    pub language: String,
    /// The person picked a store by hand; automatic detection no longer overrides it.
    pub storefront_locked: bool,
    /// Download and install updates on their own.
    pub auto_update: bool,
    /// The newest version that ever ran here, so going back to an older one is never silent.
    pub newest_run: Option<String>,
    /// Unix time of the last update check.
    pub last_update_check: u64,
    pub local_folders: Vec<PathBuf>,
    pub eq: EqSettings,
    pub developer_team_id: String,
    pub developer_key_id: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            storefront: "tr".to_string(),
            volume: 0.85,
            muted: false,
            stream_bitrate: StreamBitrate::High,
            close_to_tray: true,
            discord_presence: true,
            discord_client_id: String::new(),
            show_lyrics_panel: false,
            show_queue_panel: false,
            mini_player: false,
            winamp_scale: 2,
            winamp_on_top: false,
            winamp_skin: String::new(),
            language: "tr".to_string(),
            storefront_locked: false,
            auto_update: true,
            newest_run: None,
            last_update_check: 0,
            local_folders: Vec::new(),
            eq: EqSettings::default(),
            developer_team_id: String::new(),
            developer_key_id: String::new(),
        }
    }
}

impl Settings {
    pub fn load(dirs: &AppDirs) -> Self {
        let path = dirs.settings_path();
        match std::fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, dirs: &AppDirs) -> Result<()> {
        let json = serde_json::to_vec_pretty(self)?;
        write_atomic(&dirs.settings_path(), &json)
    }
}
