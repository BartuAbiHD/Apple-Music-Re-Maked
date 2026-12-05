// src/updates.rs
//! Self-update from GitHub releases, through fastframe-update (the same engine
//! Apple Music Re-Maked uses).
//!
//! A release publishes `apple-music-v<version>-x86_64-pc-windows-msvc.zip`, a
//! `checksums.txt` and an Ed25519 signature of it (`checksums.txt.sig`). A copy
//! that sits next to `apple-music-portable.txt` checks once a day, downloads a newer
//! release on the same major version in the background and installs it at the
//! next start, before the window opens. "Restart to update" installs it at once.
//! A copy that can't replace itself is only told that a release is out.
use std::sync::{Arc, Mutex};

pub use fastframe_update::policy::{self, Ask, Offer};
pub use fastframe_update::{
    DownloadState, Launch, Prepared, Receipt, Release, Unsupported, Updater, intercept,
};
use fastframe_update::{ReqwestTransport, UpdateConfig};

/// The version this build is.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Checks at most this often (seconds): one day.
pub const CHECK_INTERVAL_SECS: u64 = 24 * 60 * 60;

pub const CONFIG: UpdateConfig = UpdateConfig {
    // Releases publish an Ed25519 signature for checksums.txt; it is required
    // before anything is downloaded.
    publisher_key: Some(include_str!("../assets/update-public-key.hex")),
    appimage: false,
    ..UpdateConfig::new("BartuAbiHD/Apple-Music-Re-Maked", "Apple Music Re-Maked", "apple-music-re-maked", VERSION)
};

/// An updater on a plain reqwest client (system proxy settings apply).
pub fn updater() -> anyhow::Result<Updater> {
    let builder = reqwest::blocking::Client::builder().user_agent(concat!("apple-music-re-maked/", env!("CARGO_PKG_VERSION")));
    Ok(Updater::new(CONFIG, ReqwestTransport::new(builder)?))
}

/// What the interface shows about updates.
#[derive(Default)]
pub struct Shared {
    pub state: DownloadState,
    /// A newer release exists but this copy doesn't install it by itself yet
    /// (the person must ask), or can't install it at all.
    pub available: Option<Available>,
    pub checking: bool,
    pub last_error: Option<String>,
    /// Set when a check finished, so the app can remember the time.
    pub checked: bool,
}

#[derive(Clone)]
pub struct Available {
    pub version: String,
    pub url: String,
    /// Why this copy can't install it, when it can't.
    pub elsewhere: Option<String>,
}

pub type SharedState = Arc<Mutex<Shared>>;

fn lock(shared: &SharedState) -> std::sync::MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

/// How `release` reaches this copy.
pub fn offer(release: &str, automatic: bool, newest_run: Option<&str>) -> Offer {
    policy::offer(VERSION, release, automatic, Ok(()), newest_run)
}

/// At a start, before anything opens: installs an update an earlier run
/// downloaded. `true` when the helper took over and this process must quit.
pub fn install_kept(automatic: bool, newest_run: Option<&str>, arguments: Vec<String>) -> bool {
    let Ok(updater) = updater() else { return false };
    let prepared = match updater.kept() {
        Ok(Some(prepared)) => prepared,
        Ok(None) => return false,
        Err(error) => {
            log::warn!("the update downloaded earlier failed its checks: {error:#}");
            return false;
        }
    };
    let version = prepared.version().to_owned();
    if !policy::installs_at_start(VERSION, &version, automatic, newest_run, true) {
        log::info!("keeping the downloaded update {version} for when it is asked for");
        return false;
    }
    log::info!("installing the update {version} downloaded earlier");
    match updater.handoff(prepared, arguments) {
        Ok(()) => true,
        Err(error) => {
            log::warn!("could not install the update {version} at start: {error:#}");
            false
        }
    }
}

/// Checks for a release on a worker thread; downloads it when it installs on its
/// own (or when `force_download` says the person asked for it).
pub fn spawn_check(
    shared: &SharedState,
    ctx: &egui::Context,
    automatic: bool,
    newest_run: Option<String>,
    force_download: bool,
) {
    {
        let mut s = lock(shared);
        if s.checking || matches!(s.state, DownloadState::Downloading { .. } | DownloadState::Installing) {
            return;
        }
        s.checking = true;
        s.last_error = None;
    }
    let shared = shared.clone();
    let ctx = ctx.clone();
    let _ = std::thread::Builder::new().name("apple-music-update".into()).spawn(move || {
        let result = run_check(&shared, &ctx, automatic, newest_run.as_deref(), force_download);
        let mut s = lock(&shared);
        s.checking = false;
        s.checked = true;
        if let Err(e) = result {
            log::warn!("update check failed: {e:#}");
            s.last_error = Some(format!("{e:#}"));
        }
        ctx.request_repaint();
    });
}

fn run_check(
    shared: &SharedState,
    ctx: &egui::Context,
    automatic: bool,
    newest_run: Option<&str>,
    force_download: bool,
) -> anyhow::Result<()> {
    let updater = updater()?;
    let Some(release) = updater.check()? else {
        lock(shared).available = None;
        return Ok(());
    };
    // Only a release whose checksums.txt carries the publisher's signature counts.
    let verified = updater.verify(&release)?;
    let installable = updater.installable(&verified);
    let offer = match &installable {
        Ok(_) => offer(&release.version, automatic, newest_run),
        Err(reason) => Offer::Elsewhere(reason.clone()),
    };
    let mut available = Available { version: release.version.clone(), url: release.url.clone(), elsewhere: None };
    match offer {
        Offer::Elsewhere(reason) => {
            available.elsewhere = Some(reason.to_string());
            lock(shared).available = Some(available);
            return Ok(());
        }
        Offer::Ask(_) if !force_download => {
            lock(shared).available = Some(available);
            return Ok(());
        }
        _ => {}
    }
    lock(shared).available = Some(available);
    let progress_shared = shared.clone();
    let progress_ctx = ctx.clone();
    let prepared = updater.download(&release, move |received, total| {
        lock(&progress_shared).state = DownloadState::Downloading { received, total };
        progress_ctx.request_repaint();
    })?;
    lock(shared).state = DownloadState::Ready(Box::new(prepared));
    Ok(())
}

/// Hands the downloaded update to the helper. `true` when the app must quit now.
pub fn restart_to_update(shared: &SharedState, arguments: Vec<String>) -> bool {
    let prepared = {
        let mut s = lock(shared);
        match std::mem::take(&mut s.state) {
            DownloadState::Ready(prepared) => *prepared,
            other => {
                s.state = other;
                return false;
            }
        }
    };
    let result = updater().and_then(|u| u.handoff(prepared, arguments));
    let mut s = lock(shared);
    match result {
        Ok(()) => {
            s.state = DownloadState::Installing;
            true
        }
        Err(e) => {
            s.state = DownloadState::Failed(format!("{e:#}"));
            false
        }
    }
}

pub fn snapshot(shared: &SharedState) -> View {
    let s = lock(shared);
    View {
        checking: s.checking,
        downloading: match s.state {
            DownloadState::Downloading { received, total } => Some((received, total)),
            _ => None,
        },
        ready_version: match &s.state {
            DownloadState::Ready(p) => Some(p.version().to_owned()),
            _ => None,
        },
        failed: match &s.state {
            DownloadState::Failed(m) => Some(m.clone()),
            _ => s.last_error.clone(),
        },
        available: s.available.clone(),
    }
}

/// A copy of the state for drawing.
#[derive(Clone, Default)]
pub struct View {
    pub checking: bool,
    pub downloading: Option<(u64, u64)>,
    pub ready_version: Option<String>,
    pub failed: Option<String>,
    pub available: Option<Available>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_is_valid() {
        CONFIG.validate().unwrap();
    }

    #[test]
    fn publisher_key_is_a_32_byte_hex_key() {
        let key = CONFIG.publisher_key.unwrap().trim();
        assert_eq!(key.len(), 64);
        assert!(key.bytes().all(|b| b.is_ascii_hexdigit()));
    }

    #[test]
    fn same_major_releases_install_on_their_own_when_enabled() {
        assert_eq!(offer("0.2.0", true, None), Offer::Automatic);
        assert_eq!(offer("0.2.0", false, None), Offer::Ask(Ask::SwitchedOff));
        assert_eq!(offer("1.0.0", true, None), Offer::Ask(Ask::NewMajor));
    }
}
