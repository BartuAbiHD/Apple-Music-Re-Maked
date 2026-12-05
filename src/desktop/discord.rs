// src/desktop/discord.rs
//! Discord Rich Presence: shows the current track on the user's Discord profile.
//! All IPC runs on a worker thread so the UI never blocks when Discord is closed.
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use discord_rich_presence::activity::{Activity, ActivityType, Assets, StatusDisplayType, Timestamps};
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};

use crate::model::{PlaybackSnapshot, resolve_artwork_url};

/// Default Discord application (client) ID. Can be overridden in Settings.
pub const DEFAULT_CLIENT_ID: &str = "842112189618978897";

enum Msg {
    Set(Box<Presence>),
    Clear,
    Configure { enabled: bool, client_id: String },
}

struct Presence {
    title: String,
    artist: String,
    album: String,
    cover: Option<String>,
    start_ms: i64,
    end_ms: Option<i64>,
}

pub struct DiscordPresence {
    tx: mpsc::Sender<Msg>,
    last_track: Option<String>,
    last_playing: bool,
    last_start_ms: i64,
    enabled: bool,
}

impl DiscordPresence {
    pub fn new(enabled: bool, client_id: &str) -> Self {
        let (tx, rx) = mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("discord-rpc".into())
            .spawn(move || worker(rx));
        let _ = tx.send(Msg::Configure {
            enabled,
            client_id: effective_id(client_id),
        });
        Self {
            tx,
            last_track: None,
            last_playing: false,
            last_start_ms: 0,
            enabled,
        }
    }

    pub fn configure(&mut self, enabled: bool, client_id: &str) {
        self.enabled = enabled;
        self.last_track = None;
        let _ = self.tx.send(Msg::Configure {
            enabled,
            client_id: effective_id(client_id),
        });
    }

    pub fn sync(&mut self, snap: &PlaybackSnapshot) {
        if !self.enabled {
            return;
        }
        let Some(track) = snap.current.as_ref().filter(|_| snap.playing) else {
            if self.last_track.is_some() {
                self.last_track = None;
                self.last_playing = false;
                let _ = self.tx.send(Msg::Clear);
            }
            return;
        };

        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_millis() as i64;
        let start_ms = now_ms - snap.position_ms as i64;
        let changed = self.last_track.as_deref() != Some(track.id.as_str())
            || !self.last_playing
            || (start_ms - self.last_start_ms).abs() > 2500; // seek detected
        if !changed {
            return;
        }
        self.last_track = Some(track.id.clone());
        self.last_playing = true;
        self.last_start_ms = start_ms;

        let dur = snap.duration_ms.max(track.duration_ms);
        let cover = track
            .artwork_url
            .as_deref()
            .filter(|u| u.starts_with("http"))
            .map(|u| resolve_artwork_url(u, 512));
        let _ = self.tx.send(Msg::Set(Box::new(Presence {
            title: track.title.clone(),
            artist: track.artist.clone(),
            album: track.album.clone(),
            cover,
            start_ms,
            end_ms: (dur > 0).then(|| start_ms + dur as i64),
        })));
    }
}

fn effective_id(id: &str) -> String {
    let id = id.trim();
    if id.is_empty() { DEFAULT_CLIENT_ID.to_string() } else { id.to_string() }
}

/// Discord requires string fields to be 2..=128 chars.
fn clamp(s: &str) -> String {
    let mut t: String = s.chars().take(128).collect();
    if t.chars().count() < 2 {
        t.push(' ');
        t.push(' ');
    }
    t
}

fn worker(rx: mpsc::Receiver<Msg>) {
    let mut client: Option<DiscordIpcClient> = None;
    let mut enabled = false;
    let mut pending: Option<Box<Presence>> = None;
    let mut connected = false;

    loop {
        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Msg::Configure { enabled: en, client_id: id }) => {
                if let Some(c) = client.as_mut() {
                    let _ = c.clear_activity();
                    let _ = c.close();
                }
                client = None;
                connected = false;
                enabled = en && !id.is_empty();
                if enabled {
                    client = Some(DiscordIpcClient::new(&id));
                }
            }
            Ok(Msg::Set(p)) => pending = Some(p),
            Ok(Msg::Clear) => {
                pending = None;
                if connected && let Some(c) = client.as_mut() {
                    let _ = c.clear_activity();
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                if let Some(c) = client.as_mut() {
                    let _ = c.clear_activity();
                    let _ = c.close();
                }
                return;
            }
        }

        let (true, Some(c)) = (enabled, client.as_mut()) else {
            continue;
        };
        let Some(p) = pending.as_ref() else {
            continue;
        };

        if !connected {
            if c.connect().is_err() {
                continue; // Discord not running; retry on next tick
            }
            connected = true;
        }

        let mut assets = Assets::new().large_text(clamp(&p.album));
        if let Some(cover) = &p.cover {
            assets = assets.large_image(cover.as_str());
        }
        let mut ts = Timestamps::new().start(p.start_ms);
        if let Some(end) = p.end_ms {
            ts = ts.end(end);
        }
        let activity = Activity::new()
            .activity_type(ActivityType::Listening)
            .status_display_type(StatusDisplayType::State)
            .details(clamp(&p.title))
            .state(clamp(&p.artist))
            .assets(assets)
            .timestamps(ts);

        if c.set_activity(activity).is_ok() {
            pending = None;
        } else {
            // Pipe broke (Discord restarted): reconnect and retry on next tick.
            connected = false;
            let _ = c.close();
        }
    }
}
