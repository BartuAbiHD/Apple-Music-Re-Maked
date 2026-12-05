// src/bridge/mod.rs
pub mod protocol;
pub mod runner;

use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result};
use base64::Engine;
use futures_util::{SinkExt, StreamExt};
use rand::RngCore;
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;

use crate::bridge::protocol::{BridgeToHost, HostToBridge};

pub struct BridgeHandle {
    cmd_tx: mpsc::UnboundedSender<HostToBridge>,
    connected: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
}

impl BridgeHandle {
    pub fn spawn(
        rt: &tokio::runtime::Handle,
        profile_dir: PathBuf,
        start_visible: bool,
        event_tx: mpsc::UnboundedSender<BridgeToHost>,
    ) -> Result<Self> {
        let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<HostToBridge>();
        let connected = Arc::new(AtomicBool::new(false));
        let running = Arc::new(AtomicBool::new(true));

        let mut secret_bytes = [0u8; 24];
        rand::rng().fill_bytes(&mut secret_bytes);
        let secret = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(secret_bytes);

        let std_listener = std::net::TcpListener::bind("127.0.0.1:0")
            .context("failed to bind bridge loopback listener")?;
        std_listener.set_nonblocking(true)?;
        let port = std_listener.local_addr()?.port();

        let exe = std::env::current_exe().context("failed to resolve current executable")?;
        let mut command = Command::new(exe);
        command
            .arg("--musickit-bridge")
            .arg("--bridge-port")
            .arg(port.to_string())
            .arg("--bridge-secret")
            .arg(&secret)
            .arg("--bridge-profile")
            .arg(&profile_dir);
        if start_visible {
            command.arg("--bridge-visible");
        }

        let child = command
            .spawn()
            .context("failed to launch MusicKit WebView2 bridge child process")?;

        #[cfg(windows)]
        let job_guard = attach_kill_on_close_job(&child).ok();
        #[cfg(not(windows))]
        let job_guard: Option<()> = None;

        let conn_flag = Arc::clone(&connected);
        let run_flag = Arc::clone(&running);

        rt.spawn(async move {
            let _job = job_guard;
            let mut child_proc = child;
            let listener = match TcpListener::from_std(std_listener) {
                Ok(l) => l,
                Err(e) => {
                    let _ = event_tx.send(BridgeToHost::Error {
                        message: format!("Bridge listener error: {e}"),
                    });
                    run_flag.store(false, Ordering::Relaxed);
                    return;
                }
            };

            let accept_res = tokio::time::timeout(
                std::time::Duration::from_secs(20),
                listener.accept(),
            )
            .await;

            let Ok(Ok((tcp_stream, _))) = accept_res else {
                let _ = event_tx.send(BridgeToHost::Error {
                    message: "MusicKit bridge timed out before connecting.".to_string(),
                });
                let _ = child_proc.kill();
                run_flag.store(false, Ordering::Relaxed);
                return;
            };

            let expected_query = format!("token={secret}");
            let mut authorized = false;
            let ws_stream = match tokio_tungstenite::accept_hdr_async(
                tcp_stream,
                |req: &tokio_tungstenite::tungstenite::handshake::server::Request,
                 resp: tokio_tungstenite::tungstenite::handshake::server::Response| {
                    if req.uri().query() == Some(expected_query.as_str()) {
                        authorized = true;
                        Ok(resp)
                    } else {
                        Err(
                            tokio_tungstenite::tungstenite::handshake::server::ErrorResponse::new(
                                Some("unauthorized".to_string()),
                            ),
                        )
                    }
                },
            )
            .await
            {
                Ok(ws) if authorized => ws,
                _ => {
                    let _ = child_proc.kill();
                    run_flag.store(false, Ordering::Relaxed);
                    return;
                }
            };

            conn_flag.store(true, Ordering::Relaxed);
            let (mut ws_sink, mut ws_reader) = ws_stream.split();

            let send_loop = tokio::spawn(async move {
                while let Some(cmd) = cmd_rx.recv().await {
                    let is_shutdown = matches!(cmd, HostToBridge::Shutdown);
                    if let Ok(text) = serde_json::to_string(&cmd)
                        && ws_sink.send(Message::Text(text.into())).await.is_err()
                    {
                        break;
                    }
                    if is_shutdown {
                        break;
                    }
                }
            });

            while let Some(frame) = ws_reader.next().await {
                let Ok(Message::Text(text)) = frame else {
                    if frame.is_err() {
                        break;
                    }
                    continue;
                };
                if let Ok(ev) = serde_json::from_str::<BridgeToHost>(&text) {
                    let _ = event_tx.send(ev);
                }
            }

            send_loop.abort();
            conn_flag.store(false, Ordering::Relaxed);
            run_flag.store(false, Ordering::Relaxed);
            let _ = child_proc.kill();
            let _ = child_proc.wait();
        });

        Ok(Self {
            cmd_tx,
            connected,
            running,
        })
    }

    pub fn send(&self, cmd: HostToBridge) {
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    pub fn shutdown(&self) {
        let _ = self.cmd_tx.send(HostToBridge::Shutdown);
    }
}

#[cfg(windows)]
struct JobHandle(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
unsafe impl Send for JobHandle {}

#[cfg(windows)]
impl Drop for JobHandle {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

#[cfg(windows)]
fn attach_kill_on_close_job(child: &Child) -> Result<JobHandle> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };

    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            anyhow::bail!("CreateJobObjectW failed");
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let ok = SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        if ok == 0 {
            windows_sys::Win32::Foundation::CloseHandle(job);
            anyhow::bail!("SetInformationJobObject failed");
        }
        let proc_handle = child.as_raw_handle() as windows_sys::Win32::Foundation::HANDLE;
        if AssignProcessToJobObject(job, proc_handle) == 0 {
            windows_sys::Win32::Foundation::CloseHandle(job);
            anyhow::bail!("AssignProcessToJobObject failed");
        }
        Ok(JobHandle(job))
    }
}
