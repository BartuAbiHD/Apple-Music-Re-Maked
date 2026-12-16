// src/ui/winamp.rs
//! The Winamp 2 mini player: the classic 275x116 main window drawn from a
//! skin's sprite sheets, scaled by whole pixels so the pixels stay sharp.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use egui::{Color32, Pos2, Rect, Sense, TextureHandle, TextureId, TextureOptions, Ui, ViewportCommand, vec2};

use crate::model::{PlaybackSnapshot, RepeatMode};
use crate::skin::layout::{self, Area};
use crate::skin::{Sheet, Skin, Sprite, font, sprites};
use crate::ui::UiAction;

pub const MAX_SCALE: u32 = 4;

pub struct WinampUi {
    pub skin: Arc<Skin>,
    pub skin_path: Option<PathBuf>,
    textures: HashMap<Sheet, (TextureHandle, [u32; 2])>,
    bars: [f32; 19],
}

impl WinampUi {
    pub fn new() -> Self {
        Self {
            skin: Skin::builtin(),
            skin_path: None,
            textures: HashMap::new(),
            bars: [0.0; 19],
        }
    }

    pub fn set_skin(&mut self, skin: Arc<Skin>, path: Option<PathBuf>) {
        self.skin = skin;
        self.skin_path = path;
        self.textures.clear();
    }

    pub fn window_size(scale: u32) -> egui::Vec2 {
        vec2((layout::WINDOW_WIDTH * scale) as f32, (layout::WINDOW_HEIGHT * scale) as f32)
    }

    fn texture(&mut self, ctx: &egui::Context, sheet: Sheet) -> (TextureId, [u32; 2]) {
        if let Some((h, sz)) = self.textures.get(&sheet) {
            return (h.id(), *sz);
        }
        let bm = self.skin.sheet(sheet);
        let img = egui::ColorImage::from_rgba_unmultiplied(
            [bm.width as usize, bm.height as usize],
            &bm.rgba,
        );
        let handle = ctx.load_texture(format!("winamp-{}", sheet.file_stem()), img, TextureOptions::NEAREST);
        let id = handle.id();
        let size = [bm.width, bm.height];
        self.textures.insert(sheet, (handle, size));
        (id, size)
    }
}

impl Default for WinampUi {
    fn default() -> Self {
        Self::new()
    }
}

struct Canvas<'a> {
    ui: &'a mut Ui,
    wa: &'a mut WinampUi,
    origin: Pos2,
    s: f32,
}

impl Canvas<'_> {
    fn rect(&self, a: Area) -> Rect {
        Rect::from_min_size(
            self.origin + vec2(a.x as f32, a.y as f32) * self.s,
            vec2(a.width as f32, a.height as f32) * self.s,
        )
    }

    /// Draws a sprite with its top-left at (x, y) in skin pixels.
    fn blit(&mut self, sp: Sprite, x: u32, y: u32) {
        let (tex, [w, h]) = self.wa.texture(self.ui.ctx(), sp.sheet);
        let Some(sp) = sp.clipped_to(w, h) else { return };
        let uv = Rect::from_min_max(
            Pos2::new(sp.x as f32 / w as f32, sp.y as f32 / h as f32),
            Pos2::new((sp.x + sp.width) as f32 / w as f32, (sp.y + sp.height) as f32 / h as f32),
        );
        let dest = Rect::from_min_size(
            self.origin + vec2(x as f32, y as f32) * self.s,
            vec2(sp.width as f32, sp.height as f32) * self.s,
        );
        self.ui.painter().image(tex, dest, uv, Color32::WHITE);
    }

    fn button(&mut self, id: &'static str, a: Area, normal: Sprite, pressed: Sprite) -> egui::Response {
        let r = self.rect(a);
        let resp = self.ui.interact(r, self.ui.id().with(id), Sense::click());
        let sp = if resp.is_pointer_button_down_on() { pressed } else { normal };
        self.blit(sp, a.x, a.y);
        resp
    }

    fn text(&mut self, text: &str, x: u32, y: u32) {
        for (i, ch) in text.chars().enumerate() {
            self.blit(font::glyph(ch), x + 5 * i as u32, y);
        }
    }

    fn rect_px(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.origin + vec2(x, y) * self.s, vec2(w, h) * self.s)
    }
}

/// Three cells, right aligned; like Winamp, four digits become hundreds ("14H").
fn kbps_label(kbps: u32) -> String {
    if kbps > 999 {
        format!("{:>2}H", (kbps / 100).min(99))
    } else {
        format!("{kbps:>3}")
    }
}

pub fn show(
    ui: &mut Ui,
    wa: &mut WinampUi,
    snap: &PlaybackSnapshot,
    scale: u32,
    stream_kbps: u32,
    actions: &mut Vec<UiAction>,
) {
    let ctx = ui.ctx().clone();
    let s = scale.clamp(1, MAX_SCALE) as f32;
    let origin = ui.max_rect().min;
    ui.painter().rect_filled(ui.max_rect(), 0.0, Color32::BLACK);

    // Smooth the analyser bars toward the spectrum
    for (i, bar) in wa.bars.iter_mut().enumerate() {
        let src = snap.spectrum[(i * snap.spectrum.len() / 19).min(snap.spectrum.len() - 1)];
        let target = if snap.playing { src.clamp(0.0, 1.0) } else { 0.0 };
        *bar = if target > *bar { target } else { (*bar - 0.06).max(target) };
    }
    let vis_colors = wa.skin.vis_colors;
    let bars = wa.bars;

    let mut c = Canvas { ui, wa, origin, s };
    c.blit(sprites::MAIN_BACKGROUND, 0, 0);
    c.blit(sprites::TITLE_BAR_ACTIVE, 0, 0);

    // ---- Title bar: drag area + O / minimize / shade / close ----
    let bar = c.rect(Area::new(14, 0, 228, 14));
    let drag = c.ui.interact(bar, c.ui.id().with("wa_title"), Sense::click_and_drag());
    if drag.drag_started() {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if c.button("wa_o", layout::OPTIONS_BUTTON, sprites::OPTIONS_BUTTON, sprites::OPTIONS_BUTTON_PRESSED)
        .on_hover_text("Window size 1x–4x")
        .clicked()
    {
        actions.push(UiAction::SetWinampScale(scale % MAX_SCALE + 1));
    }
    if c.button("wa_min", layout::MINIMIZE_BUTTON, sprites::MINIMIZE_BUTTON, sprites::MINIMIZE_BUTTON_PRESSED)
        .on_hover_text("Minimize")
        .clicked()
    {
        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
    }
    if c.button("wa_shade", layout::SHADE_BUTTON, sprites::SHADE_BUTTON, sprites::SHADE_BUTTON_PRESSED)
        .on_hover_text("Always on top")
        .clicked()
    {
        actions.push(UiAction::ToggleWinampOnTop);
    }
    if c.button("wa_close", layout::CLOSE_BUTTON, sprites::CLOSE_BUTTON, sprites::CLOSE_BUTTON_PRESSED)
        .on_hover_text("Close")
        .clicked()
    {
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    // ---- Status glyph, time digits ----
    let status = if snap.current.is_none() {
        sprites::STATUS_STOPPED
    } else if snap.playing {
        sprites::STATUS_PLAYING
    } else {
        sprites::STATUS_PAUSED
    };
    c.blit(status, layout::STATUS.x, layout::STATUS.y);

    let secs = (snap.position_ms / 1000) as u32;
    let (m, sec) = ((secs / 60).min(99), secs % 60);
    let digits = [m / 10, m % 10, sec / 10, sec % 10];
    for (d, area) in digits.iter().zip(layout::TIME_DIGITS) {
        c.blit(sprites::digit(*d), area.x, area.y);
    }

    // ---- Marquee ----
    let title = match &snap.current {
        Some(t) => format!("{} - {}", t.artist, t.title),
        None => "Apple Music".to_string(),
    };
    marquee(&mut c, &title);

    // ---- Bitrate and sample rate ----
    if let Some(t) = &snap.current {
        // Streams report no format: show the chosen quality at Apple's 44.1 kHz.
        let format = if t.is_local() { t.audio_format } else { Some((stream_kbps, 44_100)) };
        if let Some((kbps, hz)) = format {
            c.text(&kbps_label(kbps), layout::KBPS.x, layout::KBPS.y);
            c.text(&format!("{:>2}", (hz / 1000).min(99)), layout::KHZ.x, layout::KHZ.y);
        }
    }

    // ---- Lamps ----
    c.blit(sprites::MONO_OFF, layout::MONO.x, layout::MONO.y);
    c.blit(sprites::STEREO_ON, layout::STEREO.x, layout::STEREO.y);

    // ---- Spectrum analyser ----
    for (i, v) in bars.iter().enumerate() {
        let h = (v * 16.0).round() as u32;
        for row in 0..h {
            let from_top = 15 - row;
            let col = vis_colors[(2 + from_top as usize).min(17)];
            let r = c.rect_px(
                (layout::VISUALIZER.x + i as u32 * 4) as f32,
                (layout::VISUALIZER.y + from_top) as f32,
                3.0,
                1.0,
            );
            c.ui.painter().rect_filled(r, 0.0, Color32::from_rgb(col[0], col[1], col[2]));
        }
    }

    // ---- Volume ----
    let vol = if snap.muted { 0.0 } else { snap.volume.clamp(0.0, 1.0) };
    let frame = (vol * 27.0).round() as u32;
    c.blit(sprites::volume_frame(frame), layout::VOLUME.x, layout::VOLUME.y);
    let thumb_x = layout::VOLUME.x + (vol * layout::VOLUME_TRAVEL as f32).round() as u32;
    let vr = c.rect(layout::VOLUME);
    let vresp = c.ui.interact(vr, c.ui.id().with("wa_vol"), Sense::click_and_drag());
    let pressed = vresp.is_pointer_button_down_on();
    c.blit(
        if pressed { sprites::VOLUME_THUMB_PRESSED } else { sprites::VOLUME_THUMB },
        thumb_x,
        layout::VOLUME.y + 1,
    );
    if (vresp.clicked() || vresp.dragged())
        && let Some(p) = vresp.interact_pointer_pos()
    {
        let v = ((p.x - vr.left()) / s - 7.0) / layout::VOLUME_TRAVEL as f32;
        actions.push(UiAction::SetVolume(v.clamp(0.0, 1.0)));
    }

    // ---- Balance (display only: output is always centred) ----
    c.blit(sprites::balance_frame(0), layout::BALANCE.x, layout::BALANCE.y);
    c.blit(
        sprites::BALANCE_THUMB,
        layout::BALANCE.x + layout::BALANCE_TRAVEL / 2,
        layout::BALANCE.y + 1,
    );

    // ---- EQ / PL toggle lamps ----
    c.blit(sprites::EQ_OFF, layout::EQ_BUTTON.x, layout::EQ_BUTTON.y);
    c.blit(sprites::PLAYLIST_OFF, layout::PLAYLIST_BUTTON.x, layout::PLAYLIST_BUTTON.y);

    // ---- Seek bar ----
    c.blit(sprites::POSITION_TRACK, layout::POSITION.x, layout::POSITION.y);
    let dur = snap.duration_ms.max(1);
    if snap.current.is_some() {
        let frac = (snap.position_ms.min(dur) as f32 / dur as f32).clamp(0.0, 1.0);
        let tx = layout::POSITION.x + (frac * layout::POSITION_TRAVEL as f32).round() as u32;
        let pr = c.rect(layout::POSITION);
        let presp = c.ui.interact(pr, c.ui.id().with("wa_pos"), Sense::click_and_drag());
        c.blit(
            if presp.is_pointer_button_down_on() {
                sprites::POSITION_THUMB_PRESSED
            } else {
                sprites::POSITION_THUMB
            },
            tx,
            layout::POSITION.y,
        );
        if (presp.clicked() || presp.dragged())
            && let Some(p) = presp.interact_pointer_pos()
        {
            let f = ((p.x - pr.left()) / s - 14.5) / layout::POSITION_TRAVEL as f32;
            actions.push(UiAction::SeekMs((f.clamp(0.0, 1.0) as f64 * dur as f64) as u64));
        }
    }

    // ---- Transport ----
    if c.button("wa_prev", layout::PREVIOUS, sprites::PREVIOUS, sprites::PREVIOUS_PRESSED).clicked() {
        actions.push(UiAction::PreviousTrack);
    }
    if c.button("wa_play", layout::PLAY, sprites::PLAY, sprites::PLAY_PRESSED).clicked() && !snap.playing {
        actions.push(UiAction::TogglePlayPause);
    }
    if c.button("wa_pause", layout::PAUSE, sprites::PAUSE, sprites::PAUSE_PRESSED).clicked() {
        actions.push(UiAction::TogglePlayPause);
    }
    if c.button("wa_stop", layout::STOP, sprites::STOP, sprites::STOP_PRESSED).clicked() {
        if snap.playing {
            actions.push(UiAction::TogglePlayPause);
        }
        actions.push(UiAction::SeekMs(0));
    }
    if c.button("wa_next", layout::NEXT, sprites::NEXT, sprites::NEXT_PRESSED).clicked() {
        actions.push(UiAction::NextTrack);
    }
    if c.button("wa_eject", layout::EJECT, sprites::EJECT, sprites::EJECT_PRESSED)
        .on_hover_text("Back to the main player (Ctrl+M)")
        .clicked()
    {
        actions.push(UiAction::ToggleMiniPlayer);
    }
    let (sh, shp) = if snap.shuffle {
        (sprites::SHUFFLE_ON, sprites::SHUFFLE_ON_PRESSED)
    } else {
        (sprites::SHUFFLE_OFF, sprites::SHUFFLE_OFF_PRESSED)
    };
    if c.button("wa_shuffle", layout::SHUFFLE, sh, shp).clicked() {
        actions.push(UiAction::ToggleShuffle);
    }
    let (rp, rpp) = if snap.repeat == RepeatMode::Off {
        (sprites::REPEAT_OFF, sprites::REPEAT_OFF_PRESSED)
    } else {
        (sprites::REPEAT_ON, sprites::REPEAT_ON_PRESSED)
    };
    if c.button("wa_repeat", layout::REPEAT, rp, rpp).clicked() {
        actions.push(UiAction::CycleRepeat);
    }

    if snap.playing || wa_animating(&c.wa.bars) {
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    }
}

fn wa_animating(bars: &[f32; 19]) -> bool {
    bars.iter().any(|b| *b > 0.0)
}

/// Song title in the skin's bitmap font, scrolling when it is wider than the window.
fn marquee(c: &mut Canvas<'_>, text: &str) {
    let visible = (layout::MARQUEE.width / 5) as usize; // 30 cells
    let chars: Vec<char> = text.chars().collect();
    let area = c.rect(layout::MARQUEE);
    // Clip so partially scrolled glyphs never spill outside the marquee
    let old = c.ui.painter().clip_rect();
    c.ui.set_clip_rect(area.intersect(old));
    if chars.len() <= visible {
        c.text(text, layout::MARQUEE.x, layout::MARQUEE.y);
    } else {
        let mut padded = chars.clone();
        padded.extend("   ***   ".chars());
        let t = c.ui.input(|i| i.time);
        let offset_px = ((t * 10.0) as usize) % (padded.len() * 5);
        let first = offset_px / 5;
        let sub = (offset_px % 5) as u32;
        for i in 0..=visible {
            let ch = padded[(first + i) % padded.len()];
            c.blit(
                font::glyph(ch),
                layout::MARQUEE.x + 5 * i as u32 - sub,
                layout::MARQUEE.y,
            );
        }
    }
    c.ui.set_clip_rect(old);
}
