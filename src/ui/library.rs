// src/ui/library.rs
use egui::{RichText, Ui};

use crate::model::{AlbumSummary, Track};
use crate::ui::widgets::{RenderCtx, accent_button, album_card, track_row};
use crate::ui::{Route, UiAction};

pub fn show_library_songs(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    songs: &[Track],
    signed_in: bool,
    loading: bool,
    actions: &mut Vec<UiAction>,
) {
    let palette = rctx.palette;
    ui.horizontal(|ui| {
        ui.heading(RichText::new(crate::i18n::t("Library — Songs")).size(24.0).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(crate::i18n::t("Refresh")).clicked() {
                actions.push(UiAction::RefreshLibrary);
            }
            if !songs.is_empty() && accent_button(ui, palette, "▶  Tümünü Çal").clicked() {
                actions.push(UiAction::PlayTracks {
                    tracks: songs.to_vec(),
                    start_index: 0,
                });
            }
        });
    });
    ui.add_space(10.0);

    if !signed_in {
        ui.label(
            RichText::new("iCloud Müzik Arşivinizi görmek için Apple ID ile giriş yapın.")
                .color(palette.text_muted),
        );
        ui.add_space(8.0);
        if accent_button(ui, palette, crate::i18n::t("Sign in with Apple ID")).clicked() {
            actions.push(UiAction::Navigate(Route::Login));
        }
        return;
    }

    if loading && songs.is_empty() {
        ui.spinner();
        return;
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for idx in 0..songs.len() {
                track_row(ui, rctx, songs, idx, true, actions);
            }
        });
}

pub fn show_library_albums(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    albums: &[AlbumSummary],
    signed_in: bool,
    loading: bool,
    actions: &mut Vec<UiAction>,
) {
    let palette = rctx.palette;
    ui.horizontal(|ui| {
        ui.heading(RichText::new(crate::i18n::t("Library — Albums")).size(24.0).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(crate::i18n::t("Refresh")).clicked() {
                actions.push(UiAction::RefreshLibrary);
            }
        });
    });
    ui.add_space(10.0);

    if !signed_in {
        ui.label(
            RichText::new("Kütüphane albümleriniz için Apple ID ile giriş yapın.")
                .color(palette.text_muted),
        );
        ui.add_space(8.0);
        if accent_button(ui, palette, crate::i18n::t("Sign in with Apple ID")).clicked() {
            actions.push(UiAction::Navigate(Route::Login));
        }
        return;
    }

    if loading && albums.is_empty() {
        ui.spinner();
        return;
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let avail = ui.available_width().max(180.0);
            let cols = (avail / 172.0).floor().max(1.0) as usize;
            for chunk in albums.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    for alb in chunk {
                        album_card(ui, rctx, alb, actions);
                    }
                });
                ui.add_space(14.0);
            }
        });
}

pub fn show_local_files(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    tracks: &[Track],
    scanning: bool,
    actions: &mut Vec<UiAction>,
) {
    let palette = rctx.palette;
    ui.horizontal(|ui| {
        ui.heading(RichText::new("Yerel Dosyalar (ALAC / AAC / FLAC / MP3)").size(22.0).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(crate::i18n::t("Scan")).clicked() {
                actions.push(UiAction::RescanLocalFolders);
            }
            if accent_button(ui, palette, "＋ Klasör Ekle").clicked() {
                actions.push(UiAction::AddLocalFolder);
            }
            if !tracks.is_empty() && ui.button("▶ Tümünü Çal").clicked() {
                actions.push(UiAction::PlayTracks {
                    tracks: tracks.to_vec(),
                    start_index: 0,
                });
            }
        });
    });
    ui.add_space(10.0);

    if scanning {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new(crate::i18n::t("Scanning local audio files...")).color(palette.text_muted));
        });
        ui.add_space(8.0);
    }

    if tracks.is_empty() {
        ui.add_space(24.0);
        ui.label(
            RichText::new(
                "Henüz yerel dosya bulunamadı. '＋ Klasör Ekle' butonuyla müzik klasörünüzü seçin; ALAC, M4A, AAC, FLAC, MP3, WAV ve OGG dosyaları 10-band EQ ile native olarak çalınır.",
            )
            .color(palette.text_muted),
        );
        return;
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for idx in 0..tracks.len() {
                track_row(ui, rctx, tracks, idx, true, actions);
            }
        });
}
