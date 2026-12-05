// src/ui/search.rs
use egui::{RichText, Ui};

use crate::model::{SearchResults, Track};
use crate::ui::UiAction;
use crate::ui::widgets::{RenderCtx, accent_button, album_card, artist_card, playlist_card, track_row};

pub fn show_search(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    query: &mut String,
    results: Option<&SearchResults>,
    local_tracks: &[Track],
    loading: bool,
    actions: &mut Vec<UiAction>,
) {
    let palette = rctx.palette;

    ui.heading(RichText::new(crate::i18n::t("Search")).size(26.0).strong());
    ui.add_space(8.0);

    ui.horizontal(|ui| {
        let edit = ui.add(
            egui::TextEdit::singleline(query)
                .hint_text(crate::i18n::t("Search for artists, songs, albums or playlists..."))
                .desired_width((ui.available_width() - 90.0).max(200.0)),
        );
        let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if enter || accent_button(ui, palette, crate::i18n::t("Go")).clicked() {
            actions.push(UiAction::SubmitSearch(query.clone()));
        }
    });
    ui.add_space(12.0);

    if loading {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new(crate::i18n::t("Searching Apple Music...")).color(palette.text_muted));
        });
        ui.add_space(8.0);
    }

    let q_lower = query.trim().to_lowercase();
    let local_matches: Vec<Track> = if q_lower.is_empty() {
        Vec::new()
    } else {
        local_tracks
            .iter()
            .filter(|t| {
                t.title.to_lowercase().contains(&q_lower)
                    || t.artist.to_lowercase().contains(&q_lower)
                    || t.album.to_lowercase().contains(&q_lower)
            })
            .cloned()
            .collect()
    };

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if !local_matches.is_empty() {
                ui.label(RichText::new(crate::i18n::t("Local library matches")).size(17.0).strong());
                ui.add_space(6.0);
                for idx in 0..local_matches.len().min(10) {
                    track_row(ui, rctx, &local_matches, idx, true, actions);
                }
                ui.add_space(16.0);
            }

            let Some(res) = results else {
                if local_matches.is_empty() && !loading {
                    ui.label(
                        RichText::new("Aramak istediğiniz şarkı, albüm veya sanatçıyı yazıp Enter'a basın.")
                            .color(palette.text_muted),
                    );
                }
                return;
            };

            if !res.songs.is_empty() {
                ui.label(RichText::new("Şarkılar").size(17.0).strong());
                ui.add_space(6.0);
                for idx in 0..res.songs.len() {
                    track_row(ui, rctx, &res.songs, idx, true, actions);
                }
                ui.add_space(18.0);
            }

            if !res.albums.is_empty() {
                ui.label(RichText::new("Albümler").size(17.0).strong());
                ui.add_space(6.0);
                egui::ScrollArea::horizontal()
                    .id_salt("search_albums")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            for a in &res.albums {
                                album_card(ui, rctx, a, actions);
                            }
                        });
                    });
                ui.add_space(18.0);
            }

            if !res.artists.is_empty() {
                ui.label(RichText::new("Sanatçılar").size(17.0).strong());
                ui.add_space(6.0);
                egui::ScrollArea::horizontal()
                    .id_salt("search_artists")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            for ar in &res.artists {
                                artist_card(ui, rctx, ar, actions);
                            }
                        });
                    });
                ui.add_space(18.0);
            }

            if !res.playlists.is_empty() {
                ui.label(RichText::new("Çalma Listeleri").size(17.0).strong());
                ui.add_space(6.0);
                egui::ScrollArea::horizontal()
                    .id_salt("search_playlists")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            for pl in &res.playlists {
                                playlist_card(ui, rctx, pl, actions);
                            }
                        });
                    });
            }
        });
}
