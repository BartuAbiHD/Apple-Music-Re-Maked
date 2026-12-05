// src/bridge/runner.rs
use std::path::PathBuf;
use std::thread;

use anyhow::Result;
use futures_util::{SinkExt, StreamExt};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;
use wry::{WebContext, WebViewBuilder};
#[cfg(windows)]
use wry::WebViewBuilderExtWindows;

use crate::bridge::protocol::{BridgeToHost, HostToBridge};

const BRIDGE_JS: &str = include_str!("script.js");
/// A hidden WebView is otherwise throttled by Chromium, which delays playback commands.
#[cfg(windows)]
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
--disable-background-timer-throttling --disable-renderer-backgrounding \
--disable-backgrounding-occluded-windows --autoplay-policy=no-user-gesture-required";

const APP_ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");

#[derive(Debug)]
enum UiAction {
    ShowWindow,
    HideWindow,
    DispatchCommand(HostToBridge),
    Shutdown,
}

pub fn run_bridge_process(
    port: u16,
    secret: String,
    profile_dir: PathBuf,
    start_visible: bool,
) -> Result<()> {
    let event_loop = EventLoopBuilder::<UiAction>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let (ipc_tx, mut ipc_rx) = mpsc::unbounded_channel::<BridgeToHost>();

    // Background tokio runtime managing the loopback WebSocket link back to the main process.
    let ws_proxy = proxy.clone();
    thread::Builder::new()
        .name("apple-music-bridge-ws".to_string())
        .spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("bridge tokio runtime");
            rt.block_on(async move {
                let url = format!("ws://127.0.0.1:{port}/?token={secret}");
                let Ok((ws_stream, _)) = tokio_tungstenite::connect_async(&url).await else {
                    let _ = ws_proxy.send_event(UiAction::Shutdown);
                    return;
                };
                let (mut ws_sink, mut ws_stream) = ws_stream.split();

                let send_task = tokio::spawn(async move {
                    while let Some(msg) = ipc_rx.recv().await {
                        if let Ok(text) = serde_json::to_string(&msg)
                            && ws_sink.send(Message::Text(text.into())).await.is_err()
                        {
                            break;
                        }
                    }
                });

                while let Some(frame) = ws_stream.next().await {
                    let Ok(Message::Text(text)) = frame else {
                        if frame.is_err() {
                            break;
                        }
                        continue;
                    };
                    if let Ok(cmd) = serde_json::from_str::<HostToBridge>(&text) {
                        match cmd {
                            HostToBridge::ShowLogin => {
                                let _ = ws_proxy.send_event(UiAction::ShowWindow);
                            }
                            HostToBridge::HideWindow => {
                                let _ = ws_proxy.send_event(UiAction::HideWindow);
                            }
                            HostToBridge::Shutdown => {
                                let _ = ws_proxy.send_event(UiAction::Shutdown);
                                break;
                            }
                            other => {
                                let _ = ws_proxy.send_event(UiAction::DispatchCommand(other));
                            }
                        }
                    }
                }

                send_task.abort();
                let _ = ws_proxy.send_event(UiAction::Shutdown);
            });
        })?;

    let mut wb = WindowBuilder::new()
        .with_title("Apple Music Re-Maked — Sign In")
        .with_inner_size(LogicalSize::new(980.0, 720.0))
        .with_visible(start_visible);
    if let Ok(img) = image::load_from_memory(APP_ICON_PNG) {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        if let Ok(icon) = tao::window::Icon::from_rgba(rgba.into_raw(), w, h) {
            wb = wb.with_window_icon(Some(icon));
        }
    }
    let window = wb.build(&event_loop)?;

    let mut web_context = WebContext::new(Some(profile_dir));
    let ipc_forward = ipc_tx.clone();
    let webview = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_url("https://music.apple.com")
        .with_initialization_script(BRIDGE_JS)
        .with_autoplay(true)
        .with_additional_browser_args(BROWSER_ARGS)
        .with_ipc_handler(move |req| {
            let body = req.body();
            if let Ok(event) = serde_json::from_str::<BridgeToHost>(body) {
                let _ = ipc_forward.send(event);
            }
        })
        .build(&window)?;

    let _ = ipc_tx.send(BridgeToHost::Ready);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                // Closing the sign-in window hides it instead of killing DRM playback.
                window.set_visible(false);
            }
            Event::UserEvent(action) => match action {
                UiAction::ShowWindow => {
                    window.set_visible(true);
                    window.set_focus();
                }
                UiAction::HideWindow => {
                    window.set_visible(false);
                }
                UiAction::DispatchCommand(cmd) => {
                    if let Ok(json) = serde_json::to_string(&cmd) {
                        let js = format!(
                            "window.__appleMusicHandleCommand && window.__appleMusicHandleCommand({json});"
                        );
                        let _ = webview.evaluate_script(&js);
                    }
                }
                UiAction::Shutdown => {
                    *control_flow = ControlFlow::Exit;
                }
            },
            _ => {}
        }
    });
}
