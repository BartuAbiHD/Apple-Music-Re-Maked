// src/paths.rs
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use directories::ProjectDirs;

#[derive(Clone, Debug)]
pub struct AppDirs {
    pub config: PathBuf,
    pub cache: PathBuf,
    pub data: PathBuf,
}

impl AppDirs {
    pub fn discover() -> Result<Self> {
        let proj = ProjectDirs::from("", "", "Apple Music Re-Maked")
            .context("could not resolve platform application directories")?;
        let dirs = Self {
            config: proj.config_dir().to_path_buf(),
            cache: proj.cache_dir().to_path_buf(),
            data: proj.data_local_dir().to_path_buf(),
        };
        // Builds before the rename kept everything under the old "amfast" folders.
        if let Some(old) = ProjectDirs::from("app", "amfast", "amfast") {
            move_legacy_dir(old.config_dir(), &dirs.config);
            move_legacy_dir(old.cache_dir(), &dirs.cache);
            move_legacy_dir(old.data_local_dir(), &dirs.data);
        }
        dirs.ensure_all()?;
        Ok(dirs)
    }

    pub fn from_root(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref();
        let dirs = Self {
            config: root.join("config"),
            cache: root.join("cache"),
            data: root.join("data"),
        };
        dirs.ensure_all()?;
        Ok(dirs)
    }

    pub fn ensure_all(&self) -> Result<()> {
        for dir in [
            &self.config,
            &self.cache,
            &self.data,
            &self.artwork_cache_dir(),
            &self.api_cache_dir(),
            &self.webview_profile_dir(),
            &self.skins_dir(),
        ] {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("failed to create directory {}", dir.display()))?;
        }
        Ok(())
    }

    pub fn skins_dir(&self) -> PathBuf {
        self.config.join("skins")
    }

    pub fn settings_path(&self) -> PathBuf {
        self.config.join("settings.json")
    }

    pub fn session_meta_path(&self) -> PathBuf {
        self.config.join("session.json")
    }

    pub fn artwork_cache_dir(&self) -> PathBuf {
        self.cache.join("artwork")
    }

    pub fn api_cache_dir(&self) -> PathBuf {
        self.cache.join("api")
    }

    pub fn webview_profile_dir(&self) -> PathBuf {
        self.data.join("webview2-profile")
    }

    pub fn disk_cache_bytes(&self) -> u64 {
        dir_size(&self.cache)
    }

    pub fn clear_cache(&self) -> Result<()> {
        for dir in [self.artwork_cache_dir(), self.api_cache_dir()] {
            if dir.exists() {
                let _ = std::fs::remove_dir_all(&dir);
            }
            std::fs::create_dir_all(&dir)?;
        }
        Ok(())
    }
}

fn dir_size(path: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| {
            let p = entry.path();
            if p.is_dir() {
                dir_size(&p)
            } else {
                entry.metadata().map(|m| m.len()).unwrap_or(0)
            }
        })
        .sum()
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Moves a folder from the old app name to the new one, once: only when the old
/// folder exists and the new one does not. A failed move leaves both untouched.
fn move_legacy_dir(old: &Path, new: &Path) {
    if old == new || !old.is_dir() || new.exists() {
        return;
    }
    if let Some(parent) = new.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Err(e) = std::fs::rename(old, new) {
        log::warn!("could not move {} to {}: {e}", old.display(), new.display());
    }
}
