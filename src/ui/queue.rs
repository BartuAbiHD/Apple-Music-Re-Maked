// src/ui/queue.rs
use std::collections::VecDeque;

use egui::{Margin, RichText, Stroke, Ui, Vec2};

use crate::model::{Track, format_duration_ms};
use crate::ui::UiAction;
use crate::ui::widgets::{RenderCtx, artwork_box};

pub fn show_queue_panel(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    queue: &VecDeque<Track>,
    history: &[Track],
    actions: &mut Vec<UiAction>,
) {
    let palette = rctx.palette;
    egui::Frame::new()
        .fill(palette.sidebar_bg)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_height(ui.available_height());
            ui.horizontal(|ui| {
                ui.label(RichText::new(crate::i18n::t("Up next")).size(16.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::ui::icons::small_icon_button(ui, crate::ui::icons::Icon::Close, ui.visuals().text_color()).clicked() {
                        actions.push(UiAction::ToggleQueuePanel);
                    }
                    if !queue.is_empty() && ui.small_button(crate::i18n::t("Clear")).clicked() {
                        actions.push(UiAction::ClearQueue);
                    }
                });
            });
            ui.separator();
            ui.add_space(6.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if queue.is_empty() {
                        ui.label(RichText::new(crate::i18n::t("The queue is empty.")).color(palette.text_muted));
                    } else {
                        for (idx, track) in queue.iter().enumerate() {
                            ui.horizontal(|ui| {
                                artwork_box(
                                    ui,
                                    rctx,
                                    track.artwork_url.as_deref(),
                                    Vec2::splat(34.0),
                                    5.0,
                                    "♪",
                                );
                                ui.vertical(|ui| {
                                    ui.set_max_width((ui.available_width() - 62.0).max(80.0));
                                    ui.add(
                                        egui::Label::new(RichText::new(&track.title).size(12.5).strong())
                                            .truncate(),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&track.artist)
                                                .size(11.0)
                                                .color(palette.text_muted),
                                        )
                                        .truncate(),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if crate::ui::icons::small_icon_button(ui, crate::ui::icons::Icon::Close, ui.visuals().text_color()).clicked() {
                                            actions.push(UiAction::RemoveFromQueue(idx));
                                        }
                                        ui.label(
                                            RichText::new(format_duration_ms(track.duration_ms))
                                                .size(10.5)
                                                .color(palette.text_muted),
                                        );
                                    },
                                );
                            });
                            ui.add_space(4.0);
                        }
                    }

                    if !history.is_empty() {
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new(crate::i18n::t("Recently played"))
                                .size(13.0)
                                .strong()
                                .color(palette.text_muted),
                        );
                        ui.add_space(4.0);
                        for track in history.iter().rev().take(12) {
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!("{} — {}", track.title, track.artist))
                                            .size(11.5)
                                            .color(palette.text_muted),
                                    )
                                    .truncate(),
                                );
                            });
                        }
                    }
                });
        });
}
