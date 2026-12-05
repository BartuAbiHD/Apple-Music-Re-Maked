// src/images.rs
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use sha2::{Digest, Sha256};
use tokio::sync::mpsc;

use crate::model::resolve_artwork_url;

struct DecodedImage {
    key: String,
    image: ColorImage,
}

pub struct ArtworkCache {
    cache_dir: PathBuf,
    textures: HashMap<String, TextureHandle>,
    in_flight: HashSet<String>,
    failed: HashSet<String>,
    tx: mpsc::UnboundedSender<DecodedImage>,
    rx: mpsc::UnboundedReceiver<DecodedImage>,
    max_entries: usize,
}

impl ArtworkCache {
    pub fn new(cache_dir: PathBuf) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        Self {
            cache_dir,
            textures: HashMap::new(),
            in_flight: HashSet::new(),
            failed: HashSet::new(),
            tx,
            rx,
            max_entries: 700,
        }
    }

    pub fn poll(&mut self, ctx: &Context) {
        let mut updated = false;
        let mut budget = 6;
        while budget > 0
            && let Ok(decoded) = self.rx.try_recv()
        {
            budget -= 1;
            self.in_flight.remove(&decoded.key);
            if self.textures.len() >= self.max_entries {
                // Evict ~25% of entries when full.
                let drop_keys: Vec<String> = self
                    .textures
                    .keys()
                    .take(self.max_entries / 4)
                    .cloned()
                    .collect();
                for k in drop_keys {
                    self.textures.remove(&k);
                }
            }
            let handle = ctx.load_texture(
                &decoded.key,
                decoded.image,
                TextureOptions::LINEAR,
            );
            self.textures.insert(decoded.key, handle);
            updated = true;
        }
        if updated || budget == 0 {
            ctx.request_repaint();
        }
    }

    pub fn get_or_fetch(
        &mut self,
        raw_url: &str,
        size: u32,
        rt: &tokio::runtime::Handle,
        http: &reqwest::Client,
        ctx: &Context,
    ) -> Option<TextureHandle> {
        // Round the wanted size up to a bucket so every card showing the same cover
        // shares one download / one texture instead of one per pixel size.
        let bucket = match size {
            0..=96 => 96,
            97..=192 => 192,
            193..=384 => 384,
            385..=640 => 640,
            _ => 1024,
        };
        let resolved = if raw_url.starts_with("file://") {
            raw_url.to_string()
        } else {
            resolve_artwork_url(raw_url, bucket)
        };

        if let Some(tex) = self.textures.get(&resolved) {
            return Some(tex.clone());
        }
        if self.failed.contains(&resolved) || self.in_flight.contains(&resolved) {
            return None;
        }

        self.in_flight.insert(resolved.clone());
        let tx = self.tx.clone();
        let cache_dir = self.cache_dir.clone();
        let client = http.clone();
        let key = resolved.clone();
        let repaint_ctx = ctx.clone();

        rt.spawn(async move {
            let bytes = if let Some(path_str) = key.strip_prefix("file://") {
                tokio::fs::read(path_str).await.ok()
            } else {
                load_or_download(&client, &cache_dir, &key).await
            };

            let Some(data) = bytes else { return };
            // Decoding is CPU work: keep it off the async worker threads.
            let decoded = tokio::task::spawn_blocking(move || {
                let img = image::load_from_memory(&data).ok()?;
                let rgba = img.to_rgba8();
                let dims = [rgba.width() as usize, rgba.height() as usize];
                Some(ColorImage::from_rgba_unmultiplied(dims, rgba.as_raw()))
            })
            .await
            .ok()
            .flatten();
            if let Some(color_image) = decoded {
                let _ = tx.send(DecodedImage {
                    key,
                    image: color_image,
                });
                repaint_ctx.request_repaint();
            }
        });

        None
    }

    pub fn clear_memory(&mut self) {
        self.textures.clear();
        self.failed.clear();
    }
}

async fn load_or_download(
    client: &reqwest::Client,
    cache_dir: &PathBuf,
    url: &str,
) -> Option<Vec<u8>> {
    let mut h = Sha256::new();
    h.update(url.as_bytes());
    let path = cache_dir.join(format!("{:x}.img", h.finalize()));

    if let Ok(cached) = tokio::fs::read(&path).await
        && !cached.is_empty()
    {
        return Some(cached);
    }

    let resp = client.get(url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let bytes = resp.bytes().await.ok()?.to_vec();
    let _ = tokio::fs::write(&path, &bytes).await;
    Some(bytes)
}
