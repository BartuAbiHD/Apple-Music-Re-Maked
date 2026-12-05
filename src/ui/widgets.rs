// src/ui/widgets.rs
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Response, RichText, Sense, Stroke, Ui, Vec2};

use crate::images::ArtworkCache;
use crate::model::{AlbumSummary, ArtistSummary, CollectionKind, PlaylistSummary, Track, format_duration_ms};
use crate::ui::theme::Palette;
use crate::ui::{Route, UiAction};

pub struct RenderCtx<'a> {
    pub palette: Palette,
    pub artwork: &'a mut ArtworkCache,
    pub rt: &'a tokio::runtime::Handle,
    pub http: &'a reqwest::Client,
    pub current_track_id: Option<&'a str>,
    pub is_playing: bool,
}

pub fn artwork_box(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    url: Option<&str>,
    size: Vec2,
    rounding: f32,
    fallback_glyph: &str,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let painter = ui.painter();
    let radius = CornerRadius::same(rounding as u8);

    if let Some(u) = url
        && let Some(tex) = rctx.artwork.get_or_fetch(
            u,
            (size.x.max(size.y) * 2.0) as u32,
            rctx.rt,
            rctx.http,
            ui.ctx(),
        )
    {
        painter.image(
            tex.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        round_corners(painter, rect, rounding.min(size.x.min(size.y) * 0.5), rctx.palette.bg);
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(0.5, rctx.palette.border),
            egui::StrokeKind::Inside,
        );
    } else {
        painter.rect_filled(rect, radius, rctx.palette.lcd_bg);
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(0.5, rctx.palette.border),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            fallback_glyph,
            FontId::proportional((size.y * 0.36).clamp(12.0, 42.0)),
            rctx.palette.text_muted,
        );
    }
    resp
}

pub fn accent_button(ui: &mut Ui, palette: Palette, label: &str) -> Response {
    let btn = egui::Button::new(RichText::new(label).color(Color32::WHITE).strong())
        .fill(palette.accent)
        .corner_radius(CornerRadius::same(7));
    ui.add(btn)
}

pub fn badge(ui: &mut Ui, palette: Palette, text: &str) {
    egui::Frame::new()
        .fill(palette.badge_bg)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .size(9.5)
                    .strong()
                    .color(palette.text_muted),
            );
        });
}

pub fn album_card(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    album: &AlbumSummary,
    actions: &mut Vec<UiAction>,
) {
    let card_w = card_width(ui);
    ui.vertical(|ui| {
        ui.set_width(card_w);
        let img_resp = artwork_box(
            ui,
            rctx,
            album.artwork_url.as_deref(),
            Vec2::splat(card_w),
            6.0,
            "♪",
        );
        ui.add_space(4.0);
        let title_resp = ui.add(
            egui::Label::new(RichText::new(&album.name).strong().size(13.0))
                .truncate()
                .sense(Sense::click()),
        );
        ui.add(
            egui::Label::new(
                RichText::new(&album.artist)
                    .size(11.5)
                    .color(rctx.palette.text_muted),
            )
            .truncate(),
        );
        if img_resp.clicked() || title_resp.clicked() {
            actions.push(UiAction::Navigate(Route::Collection {
                id: album.id.clone(),
                kind: if album.is_library {
                    CollectionKind::LibraryAlbum
                } else {
                    CollectionKind::CatalogAlbum
                },
            }));
        }
    });
}

pub fn playlist_card(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    playlist: &PlaylistSummary,
    actions: &mut Vec<UiAction>,
) {
    let card_w = card_width(ui);
    ui.vertical(|ui| {
        ui.set_width(card_w);
        let img_resp = artwork_box(
            ui,
            rctx,
            playlist.artwork_url.as_deref(),
            Vec2::splat(card_w),
            6.0,
            "♫",
        );
        ui.add_space(4.0);
        let title_resp = ui.add(
            egui::Label::new(RichText::new(crate::i18n::dynamic(&playlist.name)).strong().size(13.0))
                .truncate()
                .sense(Sense::click()),
        );
        ui.add(
            egui::Label::new(
                RichText::new(crate::i18n::dynamic(&playlist.curator))
                    .size(11.5)
                    .color(rctx.palette.text_muted),
            )
            .truncate(),
        );
        if img_resp.clicked() || title_resp.clicked() {
            actions.push(UiAction::Navigate(Route::Collection {
                id: playlist.id.clone(),
                kind: if playlist.is_library {
                    CollectionKind::LibraryPlaylist
                } else {
                    CollectionKind::CatalogPlaylist
                },
            }));
        }
    });
}

pub fn artist_card(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    artist: &ArtistSummary,
    actions: &mut Vec<UiAction>,
) {
    let card_w = card_width(ui);
    ui.vertical_centered(|ui| {
        ui.set_width(card_w);
        let img_resp = artwork_box(
            ui,
            rctx,
            artist.artwork_url.as_deref(),
            Vec2::splat(card_w),
            card_w * 0.5,
            "◉",
        );
        ui.add_space(4.0);
        let name_resp = ui.add(
            egui::Label::new(RichText::new(&artist.name).strong().size(13.0))
                .truncate()
                .sense(Sense::click()),
        );
        if let Some(g) = &artist.genre {
            ui.label(
                RichText::new(g)
                    .size(11.0)
                    .color(rctx.palette.text_muted),
            );
        }
        if img_resp.clicked() || name_resp.clicked() {
            actions.push(UiAction::Navigate(Route::Artist {
                id: artist.id.clone(),
            }));
        }
    });
}

pub fn track_row(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    tracks: &[Track],
    index: usize,
    show_artwork: bool,
    actions: &mut Vec<UiAction>,
) {
    let track = &tracks[index];
    let is_current = rctx.current_track_id == Some(track.id.as_str());
    let bg = if is_current {
        rctx.palette.accent_soft
    } else if index % 2 == 1 {
        Color32::from_rgba_unmultiplied(128, 128, 136, if rctx.palette.dark { 10 } else { 14 })
    } else {
        Color32::TRANSPARENT
    };

    let row_frame = egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(8, 5));

    let resp = row_frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                // Index or playing indicator
                let num_text = if is_current && rctx.is_playing {
                    "♪".to_string()
                } else {
                    format!("{}", track.track_number.unwrap_or((index + 1) as u32))
                };
                ui.add_sized(
                    [26.0, 28.0],
                    egui::Label::new(
                        RichText::new(num_text)
                            .size(12.0)
                            .color(if is_current {
                                rctx.palette.accent
                            } else {
                                rctx.palette.text_muted
                            }),
                    ),
                );

                if show_artwork {
                    let art_resp = artwork_box(
                        ui,
                        rctx,
                        track.artwork_url.as_deref(),
                        Vec2::splat(36.0),
                        5.0,
                        "♪",
                    );
                    if art_resp.clicked() {
                        actions.push(UiAction::PlayTracks {
                            tracks: tracks.to_vec(),
                            start_index: index,
                        });
                    }
                    ui.add_space(4.0);
                }

                // Title + artist
                ui.vertical(|ui| {
                    ui.set_max_width((ui.available_width() - 250.0).max(120.0));
                    ui.horizontal(|ui| {
                        let title_color = if is_current {
                            rctx.palette.accent
                        } else {
                            rctx.palette.text
                        };
                        let title_lbl = ui.add(
                            egui::Label::new(
                                RichText::new(&track.title)
                                    .size(13.5)
                                    .strong()
                                    .color(title_color),
                            )
                            .truncate()
                            .sense(Sense::click()),
                        );
                        if title_lbl.clicked() || title_lbl.double_clicked() {
                            actions.push(UiAction::PlayTracks {
                                tracks: tracks.to_vec(),
                                start_index: index,
                            });
                        }
                        if track.explicit {
                            badge(ui, rctx.palette, "E");
                        }
                        if track.lossless {
                            badge(ui, rctx.palette, "LOSSLESS");
                        }
                        if track.dolby_atmos {
                            badge(ui, rctx.palette, "ATMOS");
                        }
                        if track.is_local() {
                            badge(ui, rctx.palette, crate::i18n::t("LOCAL"));
                        }
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("{} — {}", track.artist, track.album))
                                .size(11.5)
                                .color(rctx.palette.text_muted),
                        )
                        .truncate(),
                    );
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format_duration_ms(track.duration_ms))
                            .size(12.0)
                            .color(rctx.palette.text_muted),
                    );
                    use crate::ui::icons::{Icon, small_icon_button};
                    let muted = rctx.palette.text_muted;
                    if small_icon_button(ui, Icon::Plus, muted)
                        .on_hover_text(crate::i18n::t("Add to Queue"))
                        .clicked()
                    {
                        actions.push(UiAction::AddToQueue(track.clone()));
                    }
                    if small_icon_button(ui, Icon::Next, muted)
                        .on_hover_text("Sonraki Olarak Çal")
                        .clicked()
                    {
                        actions.push(UiAction::PlayNext(track.clone()));
                    }
                    if !track.is_local() {
                        let (star, col) = if track.is_favorite {
                            (Icon::StarFilled, rctx.palette.accent)
                        } else {
                            (Icon::Star, muted)
                        };
                        if small_icon_button(ui, star, col)
                            .on_hover_text(crate::i18n::t("Add to / Remove from Favorites"))
                            .clicked()
                        {
                            actions.push(UiAction::ToggleFavorite(track.clone()));
                        }
                    }
                    if small_icon_button(ui, Icon::Play, muted)
                        .on_hover_text("Çal")
                        .clicked()
                    {
                        actions.push(UiAction::PlayTracks {
                            tracks: tracks.to_vec(),
                            start_index: index,
                        });
                    }
                });
            });
        })
        .response;

    if resp.double_clicked() {
        actions.push(UiAction::PlayTracks {
            tracks: tracks.to_vec(),
            start_index: index,
        });
    }
}

pub fn spectrum_bars(ui: &mut Ui, palette: Palette, spectrum: &[f32; 24], size: Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    let count = spectrum.len();
    let gap = 2.0;
    let bar_w = ((rect.width() - gap * (count as f32 - 1.0)) / count as f32).max(2.0);
    for (i, &v) in spectrum.iter().enumerate() {
        let h = (v.clamp(0.04, 1.0) * rect.height()).max(2.0);
        let x0 = rect.left() + i as f32 * (bar_w + gap);
        let bar_rect = Rect::from_min_max(
            Pos2::new(x0, rect.bottom() - h),
            Pos2::new(x0 + bar_w, rect.bottom()),
        );
        painter.rect_filled(bar_rect, CornerRadius::same(2), palette.accent);
    }
}

pub fn set_card_width(ui: &mut Ui, w: f32) {
    ui.data_mut(|d| d.insert_temp(egui::Id::new("apple_music_card_w"), w));
}

pub fn card_width(ui: &Ui) -> f32 {
    ui.data(|d| d.get_temp::<f32>(egui::Id::new("apple_music_card_w")))
        .unwrap_or(136.0)
}

const CARD_RADIUS: u8 = 10;

/// Paints the four corner gaps between a square `rect` and its rounded outline in `bg`,
/// so square-edged content (images, gradients) looks rounded.
fn round_corners(p: &egui::Painter, rect: Rect, r: f32, bg: Color32) {
    use std::f32::consts::FRAC_PI_2;
    let corners = [
        (rect.left_top(), Pos2::new(rect.left() + r, rect.top() + r), 2.0),
        (rect.right_top(), Pos2::new(rect.right() - r, rect.top() + r), 3.0),
        (rect.right_bottom(), Pos2::new(rect.right() - r, rect.bottom() - r), 0.0),
        (rect.left_bottom(), Pos2::new(rect.left() + r, rect.bottom() - r), 1.0),
    ];
    for (corner, center, q) in corners {
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(corner, bg);
        let n = 10;
        for i in 0..=n {
            let a = (q + i as f32 / n as f32) * FRAC_PI_2;
            mesh.colored_vertex(center + Vec2::new(a.cos(), a.sin()) * r, bg);
        }
        for i in 0..n {
            mesh.add_triangle(0, 1 + i, 2 + i);
        }
        p.add(egui::Shape::mesh(mesh));
    }
}

/// Portrait "Top Picks" card: cover-cropped artwork with a gradient and text overlay.
pub fn big_card(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    w: f32,
    art_url: Option<&str>,
    caption: &str,
    title: &str,
    sub: &str,
) -> Response {
    let size = Vec2::new(w, w * 1.34);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let radius = CornerRadius::same(CARD_RADIUS);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, rctx.palette.card_bg);
    if let Some(u) = art_url
        && let Some(tex) = rctx.artwork.get_or_fetch(u, (size.y * 2.0) as u32, rctx.rt, rctx.http, ui.ctx())
    {
        // Artwork is already portrait; stretch it over the whole card so nothing
        // (e.g. the "music" wordmark in the corner) is cropped. Only crop when the
        // image is clearly a different shape.
        let ts = tex.size_vec2();
        let target = size.x / size.y;
        let src = ts.x / ts.y.max(1.0);
        let uv = if (src / target - 1.0).abs() < 0.3 {
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))
        } else if src > target {
            let f = target / src;
            Rect::from_min_max(Pos2::new((1.0 - f) * 0.5, 0.0), Pos2::new((1.0 + f) * 0.5, 1.0))
        } else {
            let f = src / target;
            Rect::from_min_max(Pos2::new(0.0, (1.0 - f) * 0.5), Pos2::new(1.0, (1.0 + f) * 0.5))
        };
        let mut mesh = egui::Mesh::with_texture(tex.id());
        mesh.add_rect_with_uv(rect, uv, Color32::WHITE);
        painter.add(egui::Shape::mesh(mesh));
    }
    // Bottom gradient for legible text
    let steps = 8;
    let grad_h = rect.height() * 0.28;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        let r = Rect::from_min_max(
            Pos2::new(rect.left(), rect.bottom() - grad_h * (1.0 - t)),
            Pos2::new(rect.right(), rect.bottom() - grad_h * (1.0 - (i + 1) as f32 / steps as f32)),
        );
        painter.rect_filled(r, CornerRadius::ZERO, Color32::from_black_alpha((t * 150.0) as u8));
    }
    round_corners(&painter, rect, CARD_RADIUS as f32, rctx.palette.bg);
    let x = rect.left() + 12.0;
    painter.text(Pos2::new(x, rect.bottom() - 50.0), Align2::LEFT_CENTER, caption, FontId::proportional(9.5), Color32::from_gray(210));
    painter.text(Pos2::new(x, rect.bottom() - 36.0), Align2::LEFT_CENTER, title, FontId::proportional(12.0), Color32::WHITE);
    painter.text(Pos2::new(x, rect.bottom() - 21.0), Align2::LEFT_CENTER, sub, FontId::proportional(9.5), Color32::from_gray(210));
    if resp.hovered() {
        painter.rect_stroke(rect, radius, Stroke::new(1.0, Color32::from_white_alpha(60)), egui::StrokeKind::Inside);
    }
    painter.rect_stroke(rect, radius, Stroke::new(0.5, rctx.palette.border), egui::StrokeKind::Inside);
    resp
}
