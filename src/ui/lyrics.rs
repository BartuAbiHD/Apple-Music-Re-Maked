// src/ui/lyrics.rs
use egui::{CornerRadius, Margin, RichText, Sense, Stroke, Ui};

use crate::model::{Lyrics, PlaybackSnapshot};
use crate::ui::UiAction;
use crate::ui::theme::Palette;

pub fn show_lyrics_panel(
    ui: &mut Ui,
    palette: Palette,
    snap: &PlaybackSnapshot,
    lyrics: Option<&Lyrics>,
    loading: bool,
    actions: &mut Vec<UiAction>,
) {
    egui::Frame::new()
        .fill(palette.sidebar_bg)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_height(ui.available_height());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Şarkı Sözleri").size(16.0).strong());
                if let Some(l) = lyrics
                    && !l.source.is_empty()
                {
                    ui.label(
                        RichText::new(format!("({})", l.source))
                            .size(11.0)
                            .color(palette.text_muted),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::ui::icons::small_icon_button(ui, crate::ui::icons::Icon::Close, ui.visuals().text_color()).clicked() {
                        actions.push(UiAction::ToggleLyricsPanel);
                    }
                });
            });
            ui.separator();
            ui.add_space(6.0);

            if snap.current.is_none() {
                ui.label(RichText::new("Çalan parça yok.").color(palette.text_muted));
                return;
            }
            if loading {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Şarkı sözleri aranıyor...").color(palette.text_muted));
                });
                return;
            }

            let Some(l) = lyrics else {
                ui.label(RichText::new(crate::i18n::t("No lyrics found for this track.")).color(palette.text_muted));
                return;
            };
            if l.lines.is_empty() {
                ui.label(RichText::new(crate::i18n::t("No lyrics found for this track.")).color(palette.text_muted));
                return;
            }

            let active_idx = l.active_line_index(snap.position_ms);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (idx, line) in l.lines.iter().enumerate() {
                        let is_active = active_idx == Some(idx);
                        let is_past = active_idx.is_some_and(|a| idx < a);
                        let color = if is_active {
                            palette.text
                        } else if is_past {
                            palette.text_muted
                        } else if l.synced {
                            palette.text_muted
                        } else {
                            palette.text
                        };
                        let size = if is_active { 17.5 } else { 14.5 };

                        let resp = egui::Frame::new()
                            .fill(if is_active {
                                palette.accent_soft
                            } else {
                                egui::Color32::TRANSPARENT
                            })
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&line.text)
                                            .size(size)
                                            .strong()
                                            .color(color),
                                    )
                                    .wrap()
                                    .sense(Sense::click()),
                                )
                            })
                            .inner;

                        if l.synced && resp.clicked() {
                            actions.push(UiAction::SeekMs(line.start_ms));
                        }
                        if is_active {
                            resp.scroll_to_me(Some(egui::Align::Center));
                        }
                        ui.add_space(4.0);
                    }
                });
        });
}
