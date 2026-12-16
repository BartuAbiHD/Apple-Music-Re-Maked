// src/ui/collection.rs
use egui::{RichText, Ui, Vec2};

use crate::model::{CollectionDetail, format_duration_ms};
use crate::ui::UiAction;
use crate::ui::widgets::{RenderCtx, accent_button, artwork_box, track_row};

pub fn show_collection(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    detail: Option<&CollectionDetail>,
    loading: bool,
    actions: &mut Vec<UiAction>,
) {
    let palette = rctx.palette;

    if loading && detail.is_none() {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.spinner();
            ui.label(RichText::new("Yükleniyor...").color(palette.text_muted));
        });
        return;
    }

    let Some(col) = detail else {
        ui.label(RichText::new("Koleksiyon yüklenemedi.").color(palette.text_muted));
        return;
    };

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                artwork_box(ui, rctx, col.artwork_url.as_deref(), Vec2::splat(190.0), 12.0, "♪");
                ui.add_space(16.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(crate::i18n::dynamic(&col.title)).size(26.0).strong());
                    if !col.subtitle.is_empty() {
                        ui.label(RichText::new(&col.subtitle).size(16.0).color(palette.accent));
                    }
                    let total_ms: u64 = col.tracks.iter().map(|t| t.duration_ms).sum();
                    let meta = match &col.release_info {
                        Some(rel) => format!(
                            "{} · {} parça · {}",
                            rel,
                            col.tracks.len(),
                            format_duration_ms(total_ms)
                        ),
                        None => format!(
                            "{} parça · {}",
                            col.tracks.len(),
                            format_duration_ms(total_ms)
                        ),
                    };
                    ui.label(RichText::new(meta).size(12.0).color(palette.text_muted));
                    if let Some(desc) = &col.description {
                        ui.add_space(6.0);
                        ui.label(RichText::new(desc).size(12.5).color(palette.text_muted));
                    }
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if accent_button(ui, palette, "▶  Çal").clicked() && !col.tracks.is_empty()
                        {
                            actions.push(UiAction::PlayTracks {
                                tracks: col.tracks.clone(),
                                start_index: 0,
                            });
                        }
                        if ui.button("🔀  Karışık Çal").clicked() && !col.tracks.is_empty() {
                            actions.push(UiAction::ToggleShuffle);
                            actions.push(UiAction::PlayTracks {
                                tracks: col.tracks.clone(),
                                start_index: 0,
                            });
                        }
                    });
                });
            });

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(8.0);

            for idx in 0..col.tracks.len() {
                track_row(ui, rctx, &col.tracks, idx, false, actions);
            }
        });
}
