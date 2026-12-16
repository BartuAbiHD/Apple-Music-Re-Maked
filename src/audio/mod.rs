// src/audio/mod.rs
pub mod eq;
pub mod library_scan;
pub mod local;

use std::collections::VecDeque;

use rand::seq::SliceRandom;
use tokio::sync::mpsc;

use crate::audio::local::LocalAudioEngine;
use crate::bridge::BridgeHandle;
use crate::bridge::protocol::{BridgeToHost, HostToBridge};
use crate::model::{PlaybackBackendKind, PlaybackSnapshot, RepeatMode, Track, TrackSource};
use crate::settings::EqSettings;

pub struct PlayerCoordinator {
    local: LocalAudioEngine,
    queue: VecDeque<Track>,
    history: Vec<Track>,
    current: Option<Track>,
    backend: PlaybackBackendKind,
    playing: bool,
    buffering: bool,
    position_ms: u64,
    duration_ms: u64,
    volume: f32,
    muted: bool,
    shuffle: bool,
    repeat: RepeatMode,
    spectrum: [f32; 24],
    status_notice: Option<String>,
    preview_tx: mpsc::UnboundedSender<(String, Vec<u8>)>,
    preview_rx: mpsc::UnboundedReceiver<(String, Vec<u8>)>,
    pending_preview_id: Option<String>,
    /// MusicKit is playing a radio station and picks the songs itself.
    station_mode: bool,
}

impl PlayerCoordinator {
    pub fn new(volume: f32, muted: bool, eq: EqSettings) -> Self {
        let (preview_tx, preview_rx) = mpsc::unbounded_channel();
        Self {
            local: LocalAudioEngine::new(volume, muted, eq),
            queue: VecDeque::new(),
            history: Vec::new(),
            current: None,
            backend: PlaybackBackendKind::Idle,
            playing: false,
            buffering: false,
            position_ms: 0,
            duration_ms: 0,
            volume: volume.clamp(0.0, 1.0),
            muted,
            shuffle: false,
            repeat: RepeatMode::Off,
            spectrum: [0.0; 24],
            status_notice: None,
            preview_tx,
            preview_rx,
            pending_preview_id: None,
            station_mode: false,
        }
    }

    pub fn play_track_list(
        &mut self,
        tracks: Vec<Track>,
        start_index: usize,
        bridge: Option<&BridgeHandle>,
        rt: &tokio::runtime::Handle,
        http: &reqwest::Client,
    ) {
        if tracks.is_empty() {
            return;
        }
        let idx = start_index.min(tracks.len() - 1);
        let chosen = tracks[idx].clone();
        let mut upcoming: Vec<Track> = tracks.into_iter().skip(idx + 1).collect();
        if self.shuffle {
            upcoming.shuffle(&mut rand::rng());
        }
        self.queue = upcoming.into();
        self.start_track(chosen, bridge, rt, http);
    }

    /// Updates the favourite flag of every copy of a track the player holds.
    pub fn set_favorite(&mut self, track_id: &str, favorite: bool) {
        let all = self
            .current
            .iter_mut()
            .chain(self.queue.iter_mut())
            .chain(self.history.iter_mut());
        for t in all {
            if t.id == track_id {
                t.is_favorite = favorite;
            }
        }
    }

    /// Starts a radio station in MusicKit; the songs it picks replace `current` as they come.
    pub fn start_station(&mut self, station_id: String, bridge: Option<&BridgeHandle>) {
        let Some(b) = bridge.filter(|b| b.is_connected()) else {
            self.status_notice = Some("Radyo için Apple Music köprüsü bağlı olmalı.".to_string());
            return;
        };
        self.local.stop();
        self.queue.clear();
        self.station_mode = true;
        self.backend = PlaybackBackendKind::MusicKitBridge;
        self.buffering = true;
        self.playing = true;
        self.position_ms = 0;
        b.send(HostToBridge::PlayStation { station_id });
    }

    pub fn enqueue_next(&mut self, track: Track) {
        self.queue.push_front(track);
    }

    pub fn enqueue_last(&mut self, track: Track) {
        self.queue.push_back(track);
    }

    pub fn remove_from_queue(&mut self, index: usize) {
        self.queue.remove(index);
    }

    pub fn clear_queue(&mut self) {
        self.queue.clear();
    }

    pub fn queue(&self) -> &VecDeque<Track> {
        &self.queue
    }

    pub fn history(&self) -> &[Track] {
        &self.history
    }

    pub fn start_track(
        &mut self,
        track: Track,
        bridge: Option<&BridgeHandle>,
        rt: &tokio::runtime::Handle,
        http: &reqwest::Client,
    ) {
        if let Some(prev) = self.current.take() {
            self.history.push(prev);
            if self.history.len() > 100 {
                self.history.remove(0);
            }
        }
        self.station_mode = false;
        self.local.stop();
        // MusicKit replaces its queue on `Play`, so a separate `Stop` would only add a
        // round trip before the new song can start.
        let uses_bridge = !track.is_local() && bridge.is_some_and(BridgeHandle::is_connected);
        if !uses_bridge && let Some(b) = bridge {
            b.send(HostToBridge::Stop);
        }

        self.position_ms = 0;
        self.duration_ms = track.duration_ms;
        self.status_notice = None;
        self.pending_preview_id = None;

        match &track.source {
            TrackSource::LocalFile { path } => {
                self.backend = PlaybackBackendKind::LocalAudio;
                self.buffering = false;
                self.playing = true;
                self.local.load_file(path.clone(), true);
            }
            TrackSource::AppleCatalog {
                catalog_id,
                preview_url,
            } => {
                if let Some(b) = bridge.filter(|b| b.is_connected()) {
                    self.backend = PlaybackBackendKind::MusicKitBridge;
                    self.buffering = true;
                    self.playing = true;
                    b.send(HostToBridge::SetVolume {
                        volume: if self.muted { 0.0 } else { self.volume },
                    });
                    b.send(HostToBridge::Play {
                        song_id: catalog_id.clone(),
                        is_library: false,
                        start_ms: 0,
                    });
                } else if let Some(url) = preview_url.clone() {
                    self.start_preview_download(&track.id, url, rt, http);
                } else {
                    self.backend = PlaybackBackendKind::Idle;
                    self.playing = false;
                    self.status_notice = Some(
                        "Tam parça oynatmak için Apple ID ile giriş yapın (MusicKit köprüsü bekleniyor)."
                            .to_string(),
                    );
                }
            }
            TrackSource::AppleLibrary {
                library_id,
                catalog_id,
                preview_url,
            } => {
                if let Some(b) = bridge.filter(|b| b.is_connected()) {
                    self.backend = PlaybackBackendKind::MusicKitBridge;
                    self.buffering = true;
                    self.playing = true;
                    let (id, is_lib) = match catalog_id {
                        Some(cid) => (cid.clone(), false),
                        None => (library_id.clone(), true),
                    };
                    b.send(HostToBridge::SetVolume {
                        volume: if self.muted { 0.0 } else { self.volume },
                    });
                    b.send(HostToBridge::Play {
                        song_id: id,
                        is_library: is_lib,
                        start_ms: 0,
                    });
                } else if let Some(url) = preview_url.clone() {
                    self.start_preview_download(&track.id, url, rt, http);
                } else {
                    self.backend = PlaybackBackendKind::Idle;
                    self.playing = false;
                    self.status_notice = Some(
                        "Kütüphane parçası için Apple Music köprüsü bağlı değil.".to_string(),
                    );
                }
            }
        }

        self.current = Some(track);
    }

    fn start_preview_download(
        &mut self,
        track_id: &str,
        url: String,
        rt: &tokio::runtime::Handle,
        http: &reqwest::Client,
    ) {
        self.backend = PlaybackBackendKind::PreviewStream;
        self.buffering = true;
        self.playing = true;
        self.status_notice = Some(
            "30 saniyelik önizleme çalınıyor — tam şarkı için Apple ID ile giriş yapın.".to_string(),
        );
        self.pending_preview_id = Some(track_id.to_string());
        let tx = self.preview_tx.clone();
        let client = http.clone();
        let id = track_id.to_string();
        rt.spawn(async move {
            if let Ok(resp) = client.get(&url).send().await
                && let Ok(bytes) = resp.bytes().await
            {
                let _ = tx.send((id, bytes.to_vec()));
            }
        });
    }

    pub fn toggle_play_pause(&mut self, bridge: Option<&BridgeHandle>) {
        if self.current.is_none() {
            return;
        }
        if self.playing {
            self.pause(bridge);
        } else {
            self.resume(bridge);
        }
    }

    pub fn pause(&mut self, bridge: Option<&BridgeHandle>) {
        self.playing = false;
        match self.backend {
            PlaybackBackendKind::LocalAudio | PlaybackBackendKind::PreviewStream => {
                self.local.pause();
            }
            PlaybackBackendKind::MusicKitBridge => {
                if let Some(b) = bridge {
                    b.send(HostToBridge::Pause);
                }
            }
            PlaybackBackendKind::Idle => {}
        }
    }

    pub fn resume(&mut self, bridge: Option<&BridgeHandle>) {
        if self.current.is_none() {
            return;
        }
        self.playing = true;
        match self.backend {
            PlaybackBackendKind::LocalAudio | PlaybackBackendKind::PreviewStream => {
                self.local.play();
            }
            PlaybackBackendKind::MusicKitBridge => {
                if let Some(b) = bridge {
                    b.send(HostToBridge::Resume);
                }
            }
            PlaybackBackendKind::Idle => {}
        }
    }

    pub fn seek_ms(&mut self, position_ms: u64, bridge: Option<&BridgeHandle>) {
        let clamped = position_ms.min(self.duration_ms.max(position_ms));
        self.position_ms = clamped;
        match self.backend {
            PlaybackBackendKind::LocalAudio | PlaybackBackendKind::PreviewStream => {
                self.local.seek_ms(clamped);
            }
            PlaybackBackendKind::MusicKitBridge => {
                if let Some(b) = bridge {
                    b.send(HostToBridge::Seek {
                        position_ms: clamped,
                    });
                }
            }
            PlaybackBackendKind::Idle => {}
        }
    }

    pub fn next_track(
        &mut self,
        bridge: Option<&BridgeHandle>,
        rt: &tokio::runtime::Handle,
        http: &reqwest::Client,
    ) {
        if self.station_mode {
            if let Some(b) = bridge {
                b.send(HostToBridge::SkipNext);
            }
            return;
        }
        if self.repeat == RepeatMode::One
            && let Some(cur) = self.current.clone()
        {
            self.start_track(cur, bridge, rt, http);
            return;
        }
        if let Some(next) = self.queue.pop_front() {
            self.start_track(next, bridge, rt, http);
        } else if self.repeat == RepeatMode::All && !self.history.is_empty() {
            let mut all = std::mem::take(&mut self.history);
            if let Some(cur) = self.current.take() {
                all.push(cur);
            }
            if self.shuffle {
                all.shuffle(&mut rand::rng());
            }
            self.play_track_list(all, 0, bridge, rt, http);
        } else {
            self.pause(bridge);
        }
    }

    pub fn previous_track(
        &mut self,
        bridge: Option<&BridgeHandle>,
        rt: &tokio::runtime::Handle,
        http: &reqwest::Client,
    ) {
        if self.position_ms > 3500 {
            self.seek_ms(0, bridge);
            return;
        }
        if let Some(prev) = self.history.pop() {
            if let Some(cur) = self.current.take() {
                self.queue.push_front(cur);
            }
            self.start_track(prev, bridge, rt, http);
        } else {
            self.seek_ms(0, bridge);
        }
    }

    pub fn set_volume(&mut self, volume: f32, bridge: Option<&BridgeHandle>) {
        self.volume = volume.clamp(0.0, 1.0);
        if self.volume > 0.0 {
            self.muted = false;
        }
        self.local.set_volume(self.volume);
        self.local.set_muted(self.muted);
        if let Some(b) = bridge {
            b.send(HostToBridge::SetVolume {
                volume: if self.muted { 0.0 } else { self.volume },
            });
        }
    }

    pub fn toggle_mute(&mut self, bridge: Option<&BridgeHandle>) {
        self.muted = !self.muted;
        self.local.set_muted(self.muted);
        if let Some(b) = bridge {
            b.send(HostToBridge::SetVolume {
                volume: if self.muted { 0.0 } else { self.volume },
            });
        }
    }

    pub fn toggle_shuffle(&mut self) {
        self.shuffle = !self.shuffle;
        if self.shuffle {
            let mut vec: Vec<Track> = self.queue.drain(..).collect();
            vec.shuffle(&mut rand::rng());
            self.queue = vec.into();
        }
    }

    pub fn cycle_repeat(&mut self) {
        self.repeat = self.repeat.cycle();
    }

    pub fn set_eq(&mut self, eq: EqSettings) {
        self.local.set_eq(eq);
    }

    pub fn handle_bridge_event(
        &mut self,
        ev: &BridgeToHost,
        bridge: Option<&BridgeHandle>,
        rt: &tokio::runtime::Handle,
        http: &reqwest::Client,
    ) {
        match ev {
            BridgeToHost::State {
                playing,
                buffering,
                position_ms,
                duration_ms,
                ..
            } => {
                if self.backend == PlaybackBackendKind::MusicKitBridge {
                    self.playing = *playing;
                    self.buffering = *buffering;
                    self.position_ms = *position_ms;
                    if *duration_ms > 0 {
                        self.duration_ms = *duration_ms;
                    }
                    if *playing {
                        self.status_notice = None;
                    }
                }
            }
            BridgeToHost::NowPlaying {
                id,
                title,
                artist,
                album,
                artwork_url,
                duration_ms,
            } if self.station_mode => {
                if let Some(prev) = self.current.take() {
                    self.history.push(prev);
                }
                self.duration_ms = *duration_ms;
                self.position_ms = 0;
                self.current = Some(Track {
                    id: id.clone(),
                    title: title.clone(),
                    artist: artist.clone(),
                    artist_id: None,
                    album: album.clone(),
                    album_id: None,
                    track_number: None,
                    disc_number: None,
                    duration_ms: *duration_ms,
                    artwork_url: artwork_url.clone(),
                    explicit: false,
                    lossless: false,
                    dolby_atmos: false,
                    is_favorite: false,
                    source: TrackSource::AppleCatalog {
                        catalog_id: id.clone(),
                        preview_url: None,
                    },
                    audio_format: None,
                });
            }
            BridgeToHost::Ended => {
                if self.backend == PlaybackBackendKind::MusicKitBridge && !self.station_mode {
                    self.next_track(bridge, rt, http);
                }
            }
            BridgeToHost::Error { message } => {
                if self.backend == PlaybackBackendKind::MusicKitBridge {
                    self.buffering = false;
                    self.playing = false;
                    self.status_notice = Some(message.clone());
                }
            }
            _ => {}
        }
    }

    pub fn poll(
        &mut self,
        bridge: Option<&BridgeHandle>,
        rt: &tokio::runtime::Handle,
        http: &reqwest::Client,
    ) {
        // Receive completed 30s preview downloads.
        while let Ok((id, bytes)) = self.preview_rx.try_recv() {
            if self.pending_preview_id.as_deref() == Some(id.as_str()) {
                self.pending_preview_id = None;
                self.buffering = false;
                self.local
                    .load_memory(bytes, Some("m4a".to_string()), true);
            }
        }

        if matches!(
            self.backend,
            PlaybackBackendKind::LocalAudio | PlaybackBackendKind::PreviewStream
        ) {
            let st = self.local.state();
            if !self.buffering {
                self.playing = st.playing;
                self.position_ms = st.position_ms;
                if st.duration_ms > 0 {
                    self.duration_ms = st.duration_ms;
                }
            }
            self.spectrum = st.spectrum;
            if let Some(err) = st.last_error {
                self.status_notice = Some(err);
            }
            if self.local.take_finished() {
                self.next_track(bridge, rt, http);
            }
        } else if self.backend == PlaybackBackendKind::MusicKitBridge && self.playing {
            // Subtle synthetic pulse for bridge playback since Widevine audio stays inside WebView2.
            let t = self.position_ms as f32 * 0.005;
            for (i, bin) in self.spectrum.iter_mut().enumerate() {
                let target = (0.28 + 0.35 * ((t + i as f32 * 0.55).sin().abs())
                    * ((t * 0.37 + i as f32 * 0.21).cos().abs()))
                .clamp(0.08, 0.85);
                *bin = *bin * 0.72 + target * 0.28;
            }
        } else {
            for bin in &mut self.spectrum {
                *bin *= 0.82;
            }
        }
    }

    pub fn snapshot(&self) -> PlaybackSnapshot {
        PlaybackSnapshot {
            current: self.current.clone(),
            playing: self.playing,
            buffering: self.buffering,
            position_ms: self.position_ms,
            duration_ms: self.duration_ms,
            volume: self.volume,
            muted: self.muted,
            shuffle: self.shuffle,
            repeat: self.repeat,
            backend: self.backend,
            spectrum: self.spectrum,
            status_notice: self.status_notice.clone(),
        }
    }
}
