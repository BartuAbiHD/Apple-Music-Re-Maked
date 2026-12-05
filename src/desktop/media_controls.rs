// src/desktop/media_controls.rs
use std::sync::mpsc;
use std::time::Duration;

use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig};

use crate::model::{PlaybackSnapshot, resolve_artwork_url};

#[derive(Clone, Debug)]
pub enum MediaAction {
    Play,
    Pause,
    Toggle,
    Next,
    Previous,
    Stop,
    SeekMs(u64),
}

pub struct DesktopMediaControls {
    controls: Option<MediaControls>,
    rx: mpsc::Receiver<MediaAction>,
    last_track_id: Option<String>,
    last_playing: Option<bool>,
}

impl DesktopMediaControls {
    pub fn new(hwnd: Option<*mut std::ffi::c_void>) -> Self {
        let (tx, rx) = mpsc::channel();
        let config = PlatformConfig {
            dbus_name: "apple_music_re_maked",
            display_name: "Apple Music Re-Maked",
            hwnd,
        };

        let controls = match MediaControls::new(config) {
            Ok(mut mc) => {
                let attach_res = mc.attach(move |event: MediaControlEvent| {
                    let mapped = match event {
                        MediaControlEvent::Play => Some(MediaAction::Play),
                        MediaControlEvent::Pause => Some(MediaAction::Pause),
                        MediaControlEvent::Toggle => Some(MediaAction::Toggle),
                        MediaControlEvent::Next => Some(MediaAction::Next),
                        MediaControlEvent::Previous => Some(MediaAction::Previous),
                        MediaControlEvent::Stop => Some(MediaAction::Stop),
                        MediaControlEvent::SetPosition(pos) => {
                            Some(MediaAction::SeekMs(pos.0.as_millis() as u64))
                        }
                        _ => None,
                    };
                    if let Some(act) = mapped {
                        let _ = tx.send(act);
                    }
                });
                if attach_res.is_ok() {
                    Some(mc)
                } else {
                    log::warn!("could not attach OS media controls");
                    None
                }
            }
            Err(e) => {
                log::warn!("OS media controls unavailable: {e:?}");
                None
            }
        };

        Self {
            controls,
            rx,
            last_track_id: None,
            last_playing: None,
        }
    }

    pub fn poll_actions(&self) -> Vec<MediaAction> {
        let mut out = Vec::new();
        while let Ok(a) = self.rx.try_recv() {
            out.push(a);
        }
        out
    }

    pub fn sync(&mut self, snap: &PlaybackSnapshot) {
        let Some(mc) = self.controls.as_mut() else {
            return;
        };

        let cur_id = snap.current.as_ref().map(|t| t.id.clone());
        if cur_id != self.last_track_id {
            self.last_track_id = cur_id;
            if let Some(track) = &snap.current {
                let cover = track
                    .artwork_url
                    .as_deref()
                    .filter(|u| !u.starts_with("file://"))
                    .map(|u| resolve_artwork_url(u, 300));
                let _ = mc.set_metadata(MediaMetadata {
                    title: Some(track.title.as_str()),
                    artist: Some(track.artist.as_str()),
                    album: Some(track.album.as_str()),
                    cover_url: cover.as_deref(),
                    duration: if track.duration_ms > 0 {
                        Some(Duration::from_millis(track.duration_ms))
                    } else {
                        None
                    },
                });
            }
        }

        if self.last_playing != Some(snap.playing) {
            self.last_playing = Some(snap.playing);
            let progress = Some(MediaPosition(Duration::from_millis(snap.position_ms)));
            let state = if snap.current.is_none() {
                MediaPlayback::Stopped
            } else if snap.playing {
                MediaPlayback::Playing { progress }
            } else {
                MediaPlayback::Paused { progress }
            };
            let _ = mc.set_playback(state);
        }
    }
}
