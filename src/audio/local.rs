// src/audio/local.rs
use std::collections::VecDeque;
use std::fs::File;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{CODEC_TYPE_NULL, DecoderOptions};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatOptions, SeekMode, SeekTo};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units::Time;

use crate::audio::eq::{SpectrumAnalyzer, StereoEq};
use crate::settings::EqSettings;

pub enum LocalAudioInput {
    File(PathBuf),
    Memory {
        bytes: Vec<u8>,
        extension_hint: Option<String>,
    },
}

enum EngineCmd {
    Load { input: LocalAudioInput, auto_play: bool },
    Play,
    Pause,
    Stop,
    SeekMs(u64),
    SetEq(EqSettings),
}

#[derive(Clone, Debug, Default)]
pub struct LocalAudioState {
    pub playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub finished: bool,
    pub spectrum: [f32; 24],
    pub last_error: Option<String>,
}

struct SharedControl {
    playing: AtomicBool,
    volume_bits: AtomicU32,
    muted: AtomicBool,
    position_ms: AtomicU64,
    duration_ms: AtomicU64,
    finished: AtomicBool,
    ring: Mutex<VecDeque<f32>>,
    spectrum: Mutex<[f32; 24]>,
    last_error: Mutex<Option<String>>,
    eq_settings: Mutex<EqSettings>,
    eq_dirty: AtomicBool,
}

impl SharedControl {
    fn new(volume: f32, muted: bool, eq: EqSettings) -> Self {
        Self {
            playing: AtomicBool::new(false),
            volume_bits: AtomicU32::new(volume.clamp(0.0, 1.0).to_bits()),
            muted: AtomicBool::new(muted),
            position_ms: AtomicU64::new(0),
            duration_ms: AtomicU64::new(0),
            finished: AtomicBool::new(false),
            ring: Mutex::new(VecDeque::with_capacity(48_000 * 4)),
            spectrum: Mutex::new([0.0; 24]),
            last_error: Mutex::new(None),
            eq_settings: Mutex::new(eq),
            eq_dirty: AtomicBool::new(false),
        }
    }

    fn effective_volume(&self) -> f32 {
        if self.muted.load(Ordering::Relaxed) {
            0.0
        } else {
            f32::from_bits(self.volume_bits.load(Ordering::Relaxed)).clamp(0.0, 1.0)
        }
    }
}

pub struct LocalAudioEngine {
    cmd_tx: mpsc::Sender<EngineCmd>,
    shared: Arc<SharedControl>,
}

impl LocalAudioEngine {
    pub fn new(volume: f32, muted: bool, eq: EqSettings) -> Self {
        let shared = Arc::new(SharedControl::new(volume, muted, eq));
        let (cmd_tx, cmd_rx) = mpsc::channel::<EngineCmd>();
        let worker_shared = Arc::clone(&shared);

        thread::Builder::new()
            .name("apple-music-audio".to_string())
            .spawn(move || audio_worker(cmd_rx, worker_shared))
            .expect("failed to spawn audio worker thread");

        Self { cmd_tx, shared }
    }

    pub fn load_file(&self, path: PathBuf, auto_play: bool) {
        self.shared.finished.store(false, Ordering::Relaxed);
        let _ = self.cmd_tx.send(EngineCmd::Load {
            input: LocalAudioInput::File(path),
            auto_play,
        });
    }

    pub fn load_memory(&self, bytes: Vec<u8>, extension_hint: Option<String>, auto_play: bool) {
        self.shared.finished.store(false, Ordering::Relaxed);
        let _ = self.cmd_tx.send(EngineCmd::Load {
            input: LocalAudioInput::Memory {
                bytes,
                extension_hint,
            },
            auto_play,
        });
    }

    pub fn play(&self) {
        let _ = self.cmd_tx.send(EngineCmd::Play);
    }

    pub fn pause(&self) {
        let _ = self.cmd_tx.send(EngineCmd::Pause);
    }

    pub fn stop(&self) {
        let _ = self.cmd_tx.send(EngineCmd::Stop);
    }

    pub fn seek_ms(&self, ms: u64) {
        let _ = self.cmd_tx.send(EngineCmd::SeekMs(ms));
    }

    pub fn set_volume(&self, volume: f32) {
        self.shared
            .volume_bits
            .store(volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn set_muted(&self, muted: bool) {
        self.shared.muted.store(muted, Ordering::Relaxed);
    }

    pub fn set_eq(&self, eq: EqSettings) {
        let _ = self.cmd_tx.send(EngineCmd::SetEq(eq));
    }

    pub fn state(&self) -> LocalAudioState {
        let spectrum = self
            .shared
            .spectrum
            .lock()
            .map(|g| *g)
            .unwrap_or([0.0; 24]);
        let last_error = self
            .shared
            .last_error
            .lock()
            .ok()
            .and_then(|g| g.clone());
        LocalAudioState {
            playing: self.shared.playing.load(Ordering::Relaxed),
            position_ms: self.shared.position_ms.load(Ordering::Relaxed),
            duration_ms: self.shared.duration_ms.load(Ordering::Relaxed),
            finished: self.shared.finished.load(Ordering::Relaxed),
            spectrum,
            last_error,
        }
    }

    pub fn take_finished(&self) -> bool {
        self.shared.finished.swap(false, Ordering::Relaxed)
    }
}

struct ActiveDecoder {
    format: Box<dyn symphonia::core::formats::FormatReader>,
    decoder: Box<dyn symphonia::core::codecs::Decoder>,
    track_id: u32,
    src_rate: u32,
    src_channels: usize,
    eof: bool,
    decoded_frames: u64,
    out_rate: u32,
}

fn open_decoder(input: LocalAudioInput, out_rate: u32) -> Result<ActiveDecoder> {
    let mut hint = Hint::new();
    let mss = match input {
        LocalAudioInput::File(path) => {
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                hint.with_extension(ext);
            }
            let file = File::open(&path)
                .with_context(|| format!("cannot open audio file {}", path.display()))?;
            MediaSourceStream::new(Box::new(file), Default::default())
        }
        LocalAudioInput::Memory {
            bytes,
            extension_hint,
        } => {
            if let Some(ext) = extension_hint.as_deref() {
                hint.with_extension(ext);
            }
            MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default())
        }
    };

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .context("unsupported audio container")?;

    let format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| anyhow!("no supported audio track found"))?;

    let track_id = track.id;
    let src_rate = track.codec_params.sample_rate.unwrap_or(44_100);
    let src_channels = track
        .codec_params
        .channels
        .map(|c| c.count())
        .unwrap_or(2)
        .max(1);

    let decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .context("unsupported audio codec")?;

    Ok(ActiveDecoder {
        format,
        decoder,
        track_id,
        src_rate,
        src_channels,
        eof: false,
        decoded_frames: 0,
        out_rate,
    })
}

fn open_output_stream(
    shared: Arc<SharedControl>,
) -> Result<(cpal::Stream, u32)> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| anyhow!("no default audio output device available"))?;
    let config = device
        .default_output_config()
        .context("failed to query default output config")?;
    let sample_rate = config.sample_rate().0;
    let out_channels = config.channels() as usize;
    let initial_eq = shared
        .eq_settings
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();

    let mut eq = StereoEq::new(sample_rate as f32, &initial_eq);
    let mut analyzer = SpectrumAnalyzer::default();
    let mut mono_scratch = Vec::<f32>::with_capacity(512);
    let sr_f = sample_rate as f32;

    let err_shared = Arc::clone(&shared);
    let err_fn = move |err| {
        log::error!("audio output stream error: {err}");
        if let Ok(mut guard) = err_shared.last_error.lock() {
            *guard = Some(format!("Audio device error: {err}"));
        }
    };

    let cb_shared = Arc::clone(&shared);
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_output_stream(
            &config.into(),
            move |data: &mut [f32], _| {
                fill_f32_buffer(
                    data,
                    out_channels,
                    sr_f,
                    &cb_shared,
                    &mut eq,
                    &mut analyzer,
                    &mut mono_scratch,
                );
            },
            err_fn,
            None,
        )?,
        cpal::SampleFormat::I16 => device.build_output_stream(
            &config.into(),
            move |data: &mut [i16], _| {
                let mut tmp = vec![0.0_f32; data.len()];
                fill_f32_buffer(
                    &mut tmp,
                    out_channels,
                    sr_f,
                    &cb_shared,
                    &mut eq,
                    &mut analyzer,
                    &mut mono_scratch,
                );
                for (dst, src) in data.iter_mut().zip(tmp.iter()) {
                    *dst = (src.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                }
            },
            err_fn,
            None,
        )?,
        cpal::SampleFormat::U16 => device.build_output_stream(
            &config.into(),
            move |data: &mut [u16], _| {
                let mut tmp = vec![0.0_f32; data.len()];
                fill_f32_buffer(
                    &mut tmp,
                    out_channels,
                    sr_f,
                    &cb_shared,
                    &mut eq,
                    &mut analyzer,
                    &mut mono_scratch,
                );
                for (dst, src) in data.iter_mut().zip(tmp.iter()) {
                    *dst = (((src.clamp(-1.0, 1.0) + 1.0) * 0.5) * u16::MAX as f32) as u16;
                }
            },
            err_fn,
            None,
        )?,
        other => return Err(anyhow!("unsupported output sample format: {other:?}")),
    };

    Ok((stream, sample_rate))
}

fn fill_f32_buffer(
    data: &mut [f32],
    out_channels: usize,
    sample_rate: f32,
    shared: &SharedControl,
    eq: &mut StereoEq,
    analyzer: &mut SpectrumAnalyzer,
    mono_scratch: &mut Vec<f32>,
) {
    if shared.eq_dirty.swap(false, Ordering::Relaxed)
        && let Ok(settings) = shared.eq_settings.lock()
    {
        eq.update(sample_rate, &settings);
    }

    let playing = shared.playing.load(Ordering::Relaxed);
    let vol = shared.effective_volume();

    if !playing {
        data.fill(0.0);
        let decayed = analyzer.decay();
        if let Ok(mut spec) = shared.spectrum.try_lock() {
            *spec = decayed;
        }
        return;
    }

    mono_scratch.clear();
    let frames = data.len() / out_channels.max(1);
    let mut ring = match shared.ring.lock() {
        Ok(g) => g,
        Err(_) => {
            data.fill(0.0);
            return;
        }
    };

    let mut consumed_frames: u64 = 0;
    for frame in 0..frames {
        let (raw_l, raw_r) = match (ring.pop_front(), ring.pop_front()) {
            (Some(l), Some(r)) => {
                consumed_frames += 1;
                (l, r)
            }
            _ => (0.0, 0.0),
        };
        let (eq_l, eq_r) = eq.process_stereo(raw_l, raw_r);
        let out_l = eq_l * vol;
        let out_r = eq_r * vol;
        mono_scratch.push(0.5 * (out_l + out_r));

        let base = frame * out_channels;
        if out_channels == 1 {
            data[base] = 0.5 * (out_l + out_r);
        } else {
            data[base] = out_l;
            data[base + 1] = out_r;
            for ch in 2..out_channels {
                data[base + ch] = 0.0;
            }
        }
    }
    drop(ring);

    if consumed_frames > 0 && sample_rate > 0.0 {
        let delta_ms = (consumed_frames as f64 * 1000.0 / sample_rate as f64) as u64;
        if delta_ms > 0 {
            shared.position_ms.fetch_add(delta_ms, Ordering::Relaxed);
        }
    }

    let bins = analyzer.push_mono(mono_scratch, sample_rate);
    if let Ok(mut spec) = shared.spectrum.try_lock() {
        *spec = bins;
    }
}

fn handle_engine_cmd(
    cmd: EngineCmd,
    shared: &Arc<SharedControl>,
    output: &mut Option<(cpal::Stream, u32)>,
    active: &mut Option<ActiveDecoder>,
) {
    match cmd {
        EngineCmd::Load { input, auto_play } => {
            if let Ok(mut err) = shared.last_error.lock() {
                *err = None;
            }
            if output.is_none() {
                match open_output_stream(Arc::clone(shared)) {
                    Ok(pair) => *output = Some(pair),
                    Err(e) => {
                        log::error!("failed to open audio output: {e:#}");
                        if let Ok(mut err) = shared.last_error.lock() {
                            *err = Some(format!("Audio output error: {e}"));
                        }
                        return;
                    }
                }
            }
            let out_rate = output.as_ref().map(|(_, sr)| *sr).unwrap_or(48_000);
            if let Ok(mut ring) = shared.ring.lock() {
                ring.clear();
            }
            match open_decoder(input, out_rate) {
                Ok(dec) => {
                    let dur_ms = dec
                        .format
                        .tracks()
                        .iter()
                        .find(|t| t.id == dec.track_id)
                        .and_then(|t| {
                            let n = t.codec_params.n_frames?;
                            let sr = t.codec_params.sample_rate?;
                            Some((n as u128 * 1000 / sr as u128) as u64)
                        })
                        .unwrap_or(0);
                    shared.duration_ms.store(dur_ms, Ordering::Relaxed);
                    shared.position_ms.store(0, Ordering::Relaxed);
                    shared.finished.store(false, Ordering::Relaxed);
                    *active = Some(dec);
                    shared.playing.store(auto_play, Ordering::Relaxed);
                    if let Some((stream, _)) = output.as_ref() {
                        if auto_play {
                            let _ = stream.play();
                        } else {
                            let _ = stream.pause();
                        }
                    }
                }
                Err(e) => {
                    log::error!("failed to decode audio: {e:#}");
                    shared.playing.store(false, Ordering::Relaxed);
                    if let Ok(mut err) = shared.last_error.lock() {
                        *err = Some(format!("Decode error: {e}"));
                    }
                }
            }
        }
        EngineCmd::Play => {
            if active.is_some() {
                shared.playing.store(true, Ordering::Relaxed);
                if let Some((stream, _)) = output.as_ref() {
                    let _ = stream.play();
                }
            }
        }
        EngineCmd::Pause => {
            shared.playing.store(false, Ordering::Relaxed);
            if let Some((stream, _)) = output.as_ref() {
                let _ = stream.pause();
            }
        }
        EngineCmd::Stop => {
            shared.playing.store(false, Ordering::Relaxed);
            shared.position_ms.store(0, Ordering::Relaxed);
            *active = None;
            if let Ok(mut ring) = shared.ring.lock() {
                ring.clear();
            }
            if let Some((stream, _)) = output.as_ref() {
                let _ = stream.pause();
            }
        }
        EngineCmd::SeekMs(ms) => {
            if let Some(dec) = active.as_mut() {
                let secs = ms / 1000;
                let frac = (ms % 1000) as f64 / 1000.0;
                let target = SeekTo::Time {
                    time: Time::new(secs, frac),
                    track_id: Some(dec.track_id),
                };
                if dec.format.seek(SeekMode::Coarse, target).is_ok() {
                    dec.decoder.reset();
                    dec.eof = false;
                    if let Ok(mut ring) = shared.ring.lock() {
                        ring.clear();
                    }
                    shared.position_ms.store(ms, Ordering::Relaxed);
                }
            }
        }
        EngineCmd::SetEq(eq) => {
            if let Ok(mut guard) = shared.eq_settings.lock() {
                *guard = eq;
            }
            shared.eq_dirty.store(true, Ordering::Relaxed);
        }
    }
}

fn audio_worker(cmd_rx: mpsc::Receiver<EngineCmd>, shared: Arc<SharedControl>) {
    let mut output: Option<(cpal::Stream, u32)> = None;
    let mut active: Option<ActiveDecoder> = None;

    loop {
        let is_playing = shared.playing.load(Ordering::Relaxed) && active.is_some();
        if !is_playing {
            match cmd_rx.recv_timeout(Duration::from_millis(80)) {
                Ok(cmd) => handle_engine_cmd(cmd, &shared, &mut output, &mut active),
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
            continue;
        }

        while let Ok(cmd) = cmd_rx.try_recv() {
            handle_engine_cmd(cmd, &shared, &mut output, &mut active);
        }

        let ring_len = shared.ring.lock().map(|g| g.len()).unwrap_or(0);
        let out_rate = output.as_ref().map(|(_, sr)| *sr).unwrap_or(48_000) as usize;
        // Keep ~0.6s of interleaved stereo buffered ahead.
        let target_samples = out_rate * 2 * 3 / 5;

        if let Some(dec) = active.as_mut() {
            if dec.eof {
                if ring_len == 0 && shared.playing.load(Ordering::Relaxed) {
                    shared.playing.store(false, Ordering::Relaxed);
                    shared.finished.store(true, Ordering::Relaxed);
                    if let Some((stream, _)) = &output {
                        let _ = stream.pause();
                    }
                } else {
                    thread::sleep(Duration::from_millis(12));
                }
                continue;
            }

            if ring_len < target_samples {
                match decode_next_packet(dec) {
                    Ok(Some(stereo)) => {
                        if let Ok(mut ring) = shared.ring.lock() {
                            ring.extend(stereo);
                        }
                    }
                    Ok(None) => {
                        dec.eof = true;
                    }
                    Err(e) => {
                        log::warn!("packet decode warning: {e}");
                    }
                }
            } else {
                thread::sleep(Duration::from_millis(8));
            }
        }
    }
}

fn decode_next_packet(dec: &mut ActiveDecoder) -> Result<Option<Vec<f32>>> {
    loop {
        let packet = match dec.format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(err))
                if err.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                return Ok(None);
            }
            Err(SymphoniaError::ResetRequired) => {
                dec.decoder.reset();
                continue;
            }
            Err(err) => return Err(err.into()),
        };

        if packet.track_id() != dec.track_id {
            continue;
        }

        match dec.decoder.decode(&packet) {
            Ok(audio_buf) => {
                let spec = *audio_buf.spec();
                let frames = audio_buf.frames();
                if frames == 0 {
                    continue;
                }
                let mut sample_buf = SampleBuffer::<f32>::new(frames as u64, spec);
                sample_buf.copy_interleaved_ref(audio_buf);
                let src = sample_buf.samples();
                let channels = spec.channels.count().max(1);
                let src_rate = spec.rate.max(8000);
                dec.src_rate = src_rate;
                dec.src_channels = channels;
                dec.decoded_frames += frames as u64;

                let stereo = to_stereo_resampled(src, channels, src_rate, dec.out_rate);
                return Ok(Some(stereo));
            }
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(err) => return Err(err.into()),
        }
    }
}

fn to_stereo_resampled(src: &[f32], channels: usize, src_rate: u32, dst_rate: u32) -> Vec<f32> {
    let in_frames = src.len() / channels;
    if in_frames == 0 {
        return Vec::new();
    }

    if src_rate == dst_rate {
        let mut out = Vec::with_capacity(in_frames * 2);
        for f in 0..in_frames {
            let base = f * channels;
            let l = src[base];
            let r = if channels >= 2 { src[base + 1] } else { l };
            out.push(l);
            out.push(r);
        }
        return out;
    }

    let ratio = src_rate as f64 / dst_rate as f64;
    let out_frames = ((in_frames as f64) / ratio).ceil().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_frames * 2);

    for i in 0..out_frames {
        let pos = i as f64 * ratio;
        let idx0 = (pos.floor() as usize).min(in_frames - 1);
        let idx1 = (idx0 + 1).min(in_frames - 1);
        let frac = (pos - idx0 as f64) as f32;

        let l0 = src[idx0 * channels];
        let l1 = src[idx1 * channels];
        let r0 = if channels >= 2 {
            src[idx0 * channels + 1]
        } else {
            l0
        };
        let r1 = if channels >= 2 {
            src[idx1 * channels + 1]
        } else {
            l1
        };

        out.push(l0 + (l1 - l0) * frac);
        out.push(r0 + (r1 - r0) * frac);
    }
    out
}
