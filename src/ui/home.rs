// src/ui/home.rs
use egui::{RichText, Ui};

use crate::model::{HomeItem, HomeSection, Track};
use crate::model::{CollectionKind};
use crate::ui::widgets::{RenderCtx, accent_button, album_card, artist_card, big_card, playlist_card, set_card_width, track_row};
use crate::ui::{Route, UiAction};

pub fn show_home(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    sections: &[HomeSection],
    loading: bool,
    signed_in: bool,
    error: Option<&str>,
    actions: &mut Vec<UiAction>,
) {
    let palette = rctx.palette;

    ui.horizontal(|ui| {
        ui.heading(RichText::new(crate::i18n::t("Home")).size(26.0).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(crate::i18n::t("Refresh")).clicked() {
                actions.push(UiAction::RefreshHome);
            }
            if !signed_in && accent_button(ui, palette, crate::i18n::t("Sign in with Apple ID")).clicked() {
                actions.push(UiAction::Navigate(Route::Login));
            }
        });
    });
    ui.add_space(8.0);

    if let Some(err) = error {
        egui::Frame::new()
            .fill(palette.accent_soft)
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.label(RichText::new(err).color(palette.text));
            });
        ui.add_space(8.0);
    }

    if loading && sections.is_empty() {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.spinner();
            ui.add_space(8.0);
            ui.label(RichText::new(crate::i18n::t("Loading the Apple Music catalog...")).color(palette.text_muted));
        });
        return;
    }

    if sections.is_empty() {
        ui.add_space(32.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(crate::i18n::t("Nothing here yet")).size(18.0).strong());
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "Apple ID ile giriş yapabilir, katalogda arama yapabilir veya Yerel Dosyalar klasörü ekleyebilirsiniz.",
                )
                .color(palette.text_muted),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if accent_button(ui, palette, crate::i18n::t("Sign in with Apple ID")).clicked() {
                    actions.push(UiAction::Navigate(Route::Login));
                }
                if ui.button(crate::i18n::t("Local Files")).clicked() {
                    actions.push(UiAction::Navigate(Route::LocalFiles));
                }
            });
        });
        return;
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut featured_done = false;
            for (s_idx, section) in sections.iter().enumerate() {
                if section.title.to_lowercase().contains("kurdish") {
                    continue;
                }
                ui.label(RichText::new(crate::i18n::dynamic(&section.title)).size(13.0).strong());
                ui.add_space(6.0);

                // Check if section is primarily tracks
                let tracks: Vec<Track> = section
                    .items
                    .iter()
                    .filter_map(|i| match i {
                        HomeItem::Track(t) => Some(t.clone()),
                        _ => None,
                    })
                    .collect();

                if tracks.len() == section.items.len() && !tracks.is_empty() {
                    for idx in 0..tracks.len().min(10) {
                        track_row(ui, rctx, &tracks, idx, true, actions);
                    }
                } else {
                    let gap = 14.0;
                    let cw = ((ui.available_width() - gap * 4.0 - 14.0) / 5.0).clamp(120.0, 300.0);
                    set_card_width(ui, cw);
                    let featured = !featured_done;
                    featured_done = true;
                    egui::ScrollArea::horizontal()
                        .id_salt(("home_shelf", s_idx))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                if featured {
                                    let fw = cw * 1.21;
                                    for item in &section.items {
                                        match item {
                                            HomeItem::Album(a) => {
                                                if big_card(ui, rctx, fw, a.artwork_url.as_deref(), crate::i18n::t("Album"), &a.name, &a.artist).clicked() {
                                                    actions.push(UiAction::Navigate(Route::Collection {
                                                        id: a.id.clone(),
                                                        kind: if a.is_library { CollectionKind::LibraryAlbum } else { CollectionKind::CatalogAlbum },
                                                    }));
                                                }
                                            }
                                            HomeItem::Playlist(p) => {
                                                if big_card(ui, rctx, fw, p.artwork_url.as_deref(), crate::i18n::t("Playlist"), &crate::i18n::dynamic(&p.name), &crate::i18n::dynamic(&p.curator)).clicked() {
                                                    actions.push(UiAction::Navigate(Route::Collection {
                                                        id: p.id.clone(),
                                                        kind: if p.is_library { CollectionKind::LibraryPlaylist } else { CollectionKind::CatalogPlaylist },
                                                    }));
                                                }
                                            }
                                            HomeItem::Artist(ar) => {
                                                if big_card(ui, rctx, fw, ar.artwork_url.as_deref(), crate::i18n::t("Artist"), &ar.name, ar.genre.as_deref().unwrap_or("")).clicked() {
                                                    actions.push(UiAction::Navigate(Route::Artist { id: ar.id.clone() }));
                                                }
                                            }
                                            HomeItem::Track(t) => {
                                                if big_card(ui, rctx, fw, t.artwork_url.as_deref(), crate::i18n::t("Song"), &t.title, &t.artist).clicked() {
                                                    actions.push(UiAction::PlayTracks { tracks: vec![t.clone()], start_index: 0 });
                                                }
                                            }
                                        }
                                    }
                                    return;
                                }
                                for item in &section.items {
                                    match item {
                                        HomeItem::Album(a) => album_card(ui, rctx, a, actions),
                                        HomeItem::Playlist(p) => playlist_card(ui, rctx, p, actions),
                                        HomeItem::Artist(ar) => artist_card(ui, rctx, ar, actions),
                                        HomeItem::Track(t) => {
                                            // Render track as mini card inside mixed shelves
                                            let w = crate::ui::widgets::card_width(ui);
                                            ui.vertical(|ui| {
                                                ui.set_width(w);
                                                let resp = crate::ui::widgets::artwork_box(
                                                    ui,
                                                    rctx,
                                                    t.artwork_url.as_deref(),
                                                    egui::Vec2::splat(w),
                                                    6.0,
                                                    "♪",
                                                );
                                                ui.add_space(4.0);
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&t.title).strong().size(13.0),
                                                    )
                                                    .truncate(),
                                                );
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&t.artist)
                                                            .size(11.5)
                                                            .color(palette.text_muted),
                                                    )
                                                    .truncate(),
                                                );
                                                if resp.clicked() {
                                                    actions.push(UiAction::PlayTracks {
                                                        tracks: vec![t.clone()],
                                                        start_index: 0,
                                                    });
                                                }
                                            });
                                        }
                                    }
                                }
                            });
                        });
                }
                ui.add_space(20.0);
            }
        });
}
