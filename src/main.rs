// src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use eframe::egui;

use apple_music_re_maked::app::AppleMusicApp;
use apple_music_re_maked::bridge::runner::run_bridge_process;
use apple_music_re_maked::paths::AppDirs;

const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

#[derive(Parser, Debug)]
// `--version` must print "apple-music-re-maked <version>": the update helper of the previous
// release runs the downloaded executable with it before installing.
#[command(name = "apple-music-re-maked", version, about = "Native Apple Music desktop client in Rust")]
struct Cli {
    /// Internal mode: runs the hidden WebView2 / MusicKit JS v3 DRM bridge child process.
    #[arg(long, hide = true)]
    musickit_bridge: bool,

    #[arg(long, hide = true)]
    bridge_port: Option<u16>,

    #[arg(long, hide = true)]
    bridge_secret: Option<String>,

    #[arg(long, hide = true)]
    bridge_profile: Option<PathBuf>,

    #[arg(long, hide = true)]
    bridge_visible: bool,
}

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    // First: run the update helper if asked, and strip the update flags.
    let launch = apple_music_re_maked::updates::intercept(&apple_music_re_maked::updates::CONFIG);
    let cli = Cli::parse_from(&launch.arguments);

    if cli.musickit_bridge {
        let port = cli
            .bridge_port
            .ok_or_else(|| anyhow::anyhow!("--bridge-port is required in bridge mode"))?;
        let secret = cli
            .bridge_secret
            .ok_or_else(|| anyhow::anyhow!("--bridge-secret is required in bridge mode"))?;
        let profile = cli.bridge_profile.unwrap_or_else(|| {
            AppDirs::discover()
                .map(|d| d.webview_profile_dir())
                .unwrap_or_else(|_| std::env::temp_dir().join("apple-music-re-maked-webview2"))
        });
        return run_bridge_process(port, secret, profile, cli.bridge_visible);
    }

    let dirs = AppDirs::discover()?;
    {
        // Install an update an earlier run downloaded, before any window opens.
        let settings = apple_music_re_maked::settings::Settings::load(&dirs);
        let args: Vec<String> = launch
            .arguments
            .iter()
            .skip(1)
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        if launch.receipt.is_none()
            && apple_music_re_maked::updates::install_kept(settings.auto_update, settings.newest_run.as_deref(), args)
        {
            return Ok(());
        }
    }
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Apple Music Re-Maked")
        .with_inner_size([1240.0, 820.0])
        .with_min_inner_size([300.0, 400.0]);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Apple Music Re-Maked",
        native_options,
        Box::new(move |cc| Ok(Box::new(AppleMusicApp::new(cc, dirs, launch)))),
    )
    .map_err(|e| anyhow::anyhow!("eframe failed: {e}"))?;

    Ok(())
}
