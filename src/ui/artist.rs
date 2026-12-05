// src/ui/artist.rs
use egui::{RichText, Ui, Vec2};

use crate::model::ArtistDetail;
use crate::ui::UiAction;
use crate::ui::widgets::{RenderCtx, accent_button, album_card, artwork_box, track_row};

pub fn show_artist(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    artist: Option<&ArtistDetail>,
    loading: bool,
    actions: &mut Vec<UiAction>,
) {
    let palette = rctx.palette;

    if loading && artist.is_none() {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.spinner();
            ui.label(RichText::new("Sanatçı bilgileri yükleniyor...").color(palette.text_muted));
        });
        return;
    }

    let Some(ar) = artist else {
        ui.label(RichText::new("Sanatçı bulunamadı.").color(palette.text_muted));
        return;
    };

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                artwork_box(ui, rctx, ar.artwork_url.as_deref(), Vec2::splat(140.0), 70.0, "◉");
                ui.add_space(16.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(&ar.name).size(28.0).strong());
                    if !ar.genres.is_empty() {
                        ui.label(
                            RichText::new(ar.genres.join(" · "))
                                .size(13.0)
                                .color(palette.text_muted),
                        );
                    }
                    ui.add_space(10.0);
                    if !ar.top_songs.is_empty()
                        && accent_button(ui, palette, "▶  Popüler Parçaları Çal").clicked()
                    {
                        actions.push(UiAction::PlayTracks {
                            tracks: ar.top_songs.clone(),
                            start_index: 0,
                        });
                    }
                });
            });

            ui.add_space(18.0);
            if !ar.top_songs.is_empty() {
                ui.label(RichText::new(crate::i18n::t("Popular Songs")).size(18.0).strong());
                ui.add_space(6.0);
                for idx in 0..ar.top_songs.len().min(10) {
                    track_row(ui, rctx, &ar.top_songs, idx, true, actions);
                }
                ui.add_space(18.0);
            }

            if !ar.albums.is_empty() {
                ui.label(RichText::new(crate::i18n::t("Albums")).size(18.0).strong());
                ui.add_space(6.0);
                egui::ScrollArea::horizontal()
                    .id_salt("artist_albums")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            for alb in &ar.albums {
                                album_card(ui, rctx, alb, actions);
                            }
                        });
                    });
            }
        });
}
