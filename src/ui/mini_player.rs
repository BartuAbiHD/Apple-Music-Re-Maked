// src/ui/mini_player.rs
use egui::{CornerRadius, RichText, Sense, Ui, Vec2};

use crate::model::{PlaybackSnapshot, format_duration_ms};
use crate::ui::UiAction;
use crate::ui::widgets::{RenderCtx, artwork_box, spectrum_bars};

pub fn show_mini_player(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    snap: &PlaybackSnapshot,
    actions: &mut Vec<UiAction>,
) {
    let palette = rctx.palette;

    ui.horizontal(|ui| {
        ui.label(RichText::new("♫ Apple Music Mini").strong().color(palette.accent));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Tam Görünüm (Ctrl+M)").clicked() {
                actions.push(UiAction::ToggleMiniPlayer);
            }
        });
    });
    ui.add_space(8.0);

    ui.vertical_centered(|ui| {
        let art_url = snap.current.as_ref().and_then(|t| t.artwork_url.as_deref());
        artwork_box(ui, rctx, art_url, Vec2::splat(220.0), 14.0, "");
        ui.add_space(10.0);

        if let Some(track) = &snap.current {
            ui.label(RichText::new(&track.title).size(16.0).strong());
            ui.label(
                RichText::new(format!("{} — {}", track.artist, track.album))
                    .size(12.5)
                    .color(palette.text_muted),
            );
        } else {
            ui.label(RichText::new("Çalan parça yok").size(15.0).color(palette.text_muted));
        }

        ui.add_space(8.0);
        spectrum_bars(ui, palette, &snap.spectrum, Vec2::new(220.0, 28.0));
        ui.add_space(8.0);

        let dur = snap.duration_ms.max(1);
        let pos = snap.position_ms.min(dur) as f32 / dur as f32;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format_duration_ms(snap.position_ms))
                    .size(11.0)
                    .color(palette.text_muted),
            );
            let w = (ui.available_width() - 48.0).max(120.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 12.0), Sense::click_and_drag());
            let bar = egui::Rect::from_center_size(rect.center(), Vec2::new(rect.width(), 5.0));
            ui.painter()
                .rect_filled(bar, CornerRadius::same(3), palette.border);
            let fill = egui::Rect::from_min_max(
                bar.min,
                egui::pos2(bar.left() + bar.width() * pos, bar.max.y),
            );
            ui.painter()
                .rect_filled(fill, CornerRadius::same(3), palette.accent);
            if (resp.clicked() || resp.dragged())
                && let Some(ptr) = resp.interact_pointer_pos()
            {
                let frac = ((ptr.x - bar.left()) / bar.width()).clamp(0.0, 1.0);
                actions.push(UiAction::SeekMs((frac as f64 * dur as f64) as u64));
            }
            ui.label(
                RichText::new(format_duration_ms(snap.duration_ms))
                    .size(11.0)
                    .color(palette.text_muted),
            );
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(RichText::new("⏮").size(20.0)).clicked() {
                actions.push(UiAction::PreviousTrack);
            }
            let icon = if snap.playing { "⏸" } else { "▶" };
            if ui.button(RichText::new(icon).size(24.0).strong()).clicked() {
                actions.push(UiAction::TogglePlayPause);
            }
            if ui.button(RichText::new("⏭").size(20.0)).clicked() {
                actions.push(UiAction::NextTrack);
            }
        });
    });
}
