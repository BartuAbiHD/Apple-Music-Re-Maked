// src/audio/library_scan.rs
use std::path::{Path, PathBuf};

use lofty::file::{AudioFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::Accessor;
use sha2::{Digest, Sha256};

use crate::model::{Track, TrackSource};

const SUPPORTED_EXTS: &[&str] = &["m4a", "mp4", "alac", "aac", "flac", "mp3", "wav", "ogg"];

pub fn scan_local_folders(folders: &[PathBuf], artwork_cache_dir: &Path) -> Vec<Track> {
    let mut files = Vec::new();
    for folder in folders {
        collect_audio_files(folder, &mut files, 0);
    }
    files.sort();

    let mut tracks = Vec::with_capacity(files.len());
    for path in files {
        if let Some(track) = read_local_track(&path, artwork_cache_dir) {
            tracks.push(track);
        }
    }
    tracks
}

fn collect_audio_files(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 8 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_audio_files(&path, out, depth + 1);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| SUPPORTED_EXTS.contains(&ext.to_ascii_lowercase().as_str()))
        {
            out.push(path);
        }
    }
}

fn read_local_track(path: &Path, artwork_cache_dir: &Path) -> Option<Track> {
    let fallback_title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown Track")
        .to_string();

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let lossless = matches!(ext.as_str(), "flac" | "alac" | "wav");

    let mut title = fallback_title;
    let mut artist = "Unknown Artist".to_string();
    let mut album = "Local Library".to_string();
    let mut track_number = None;
    let mut disc_number = None;
    let mut duration_ms = 0u64;
    let mut artwork_url = None;
    let mut audio_format = None;

    if let Ok(tagged) = Probe::open(path).and_then(|p| p.read()) {
        let props = tagged.properties();
        duration_ms = props.duration().as_millis() as u64;
        audio_format = props.audio_bitrate().or(props.overall_bitrate()).zip(props.sample_rate());
        if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
            if let Some(t) = tag.title()
                && !t.trim().is_empty()
            {
                title = t.into_owned();
            }
            if let Some(a) = tag.artist()
                && !a.trim().is_empty()
            {
                artist = a.into_owned();
            }
            if let Some(al) = tag.album()
                && !al.trim().is_empty()
            {
                album = al.into_owned();
            }
            track_number = tag.track();
            disc_number = tag.disk();

            if let Some(pic) = tag.pictures().first() {
                let mut hasher = Sha256::new();
                hasher.update(album.as_bytes());
                hasher.update(artist.as_bytes());
                let key = format!("local-{:x}.img", hasher.finalize());
                let cover_path = artwork_cache_dir.join(key);
                if !cover_path.exists() {
                    let _ = std::fs::write(&cover_path, pic.data());
                }
                if cover_path.exists() {
                    artwork_url = Some(format!("file://{}", cover_path.display()));
                }
            }
        }
    }

    let mut id_hasher = Sha256::new();
    id_hasher.update(path.to_string_lossy().as_bytes());
    let id = format!("local:{:x}", id_hasher.finalize());

    Some(Track {
        id,
        title,
        artist,
        artist_id: None,
        album,
        album_id: None,
        track_number,
        disc_number,
        duration_ms,
        artwork_url,
        explicit: false,
        lossless,
        dolby_atmos: false,
        is_favorite: false,
        source: TrackSource::LocalFile {
            path: path.to_path_buf(),
        },
        audio_format,
    })
}
