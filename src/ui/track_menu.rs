// src/ui/track_menu.rs
//! The "···" menu of the now-playing box (Add to Library, Favorite, Share, ...).
use egui::{Color32, CornerRadius, Id, Margin, Order, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};

use crate::model::{PlaylistSummary, Track};
use crate::ui::UiAction;
use crate::ui::theme::Palette;

const W: f32 = 232.0;
const H: f32 = 28.0;
const PANEL: Color32 = Color32::from_rgb(38, 38, 38);
const BORDER: Color32 = Color32::from_rgb(70, 70, 70);
const HOT: Color32 = Color32::from_rgb(64, 64, 64);

pub struct Row {
    pub rect: Rect,
    pub clicked: bool,
    pub hovered: bool,
}

fn row(ui: &mut Ui, p: Palette, label: &str, right: Option<&str>, arrow: bool, enabled: bool, hot: bool) -> Row {
    row_w(ui, p, label, right, arrow, enabled, hot, W)
}

#[allow(clippy::too_many_arguments)]
pub fn row_w(ui: &mut Ui, p: Palette, label: &str, right: Option<&str>, arrow: bool, enabled: bool, hot: bool, w: f32) -> Row {
    let (r, resp) = ui.allocate_exact_size(vec2(w, H), Sense::click());
    let hovered = resp.hovered();
    if (hovered && enabled) || hot {
        ui.painter().rect_filled(r.shrink2(vec2(4.0, 1.0)), CornerRadius::same(4), HOT);
    }
    let col = if enabled { p.text } else { p.text_muted.gamma_multiply(0.6) };
    ui.painter().text(
        pos2(r.left() + 16.0, r.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.5),
        col,
    );
    if let Some(t) = right {
        ui.painter().text(
            pos2(r.right() - 16.0, r.center().y),
            egui::Align2::RIGHT_CENTER,
            t,
            egui::FontId::proportional(12.0),
            p.text_muted,
        );
    }
    if arrow {
        let c = pos2(r.right() - 16.0, r.center().y);
        let st = Stroke::new(1.4, col);
        ui.painter().line_segment([c + vec2(-2.0, -4.0), c + vec2(2.0, 0.0)], st);
        ui.painter().line_segment([c + vec2(2.0, 0.0), c + vec2(-2.0, 4.0)], st);
    }
    Row { rect: r, clicked: resp.clicked() && enabled, hovered }
}

fn sep(ui: &mut Ui) {
    sep_w(ui, W);
}

pub fn sep_w(ui: &mut Ui, w: f32) {
    ui.add_space(3.0);
    let (r, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
    ui.painter().rect_filled(r.shrink2(vec2(2.0, 0.0)), CornerRadius::ZERO, Color32::from_rgb(64, 64, 64));
    ui.add_space(3.0);
}

pub fn frame() -> egui::Frame {
    egui::Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(4, 6))
        .shadow(egui::epaint::Shadow {
            offset: [0, 4],
            blur: 14,
            spread: 0,
            color: Color32::from_black_alpha(110),
        })
}

/// Draws the menu. Returns true when it should close.
pub fn show(
    ui: &mut Ui,
    p: Palette,
    anchor: Pos2,
    keep_open_rect: Rect,
    track: &Track,
    playlists: &[PlaylistSummary],
    actions: &mut Vec<UiAction>,
) -> bool {
    let ctx = ui.ctx().clone();
    let target = track.rating_target();
    let has_catalog = matches!(target, Some((_, false)));
    let can_rate = target.is_some();
    let sub_id = Id::new("apple_music_track_menu_sub");
    let prev: Option<(u8, Rect)> = ctx.data(|d| d.get_temp(sub_id));
    let pointer = ctx.input(|i| i.pointer.hover_pos());

    let mut close = false;
    let mut want_sub: Option<(u8, Rect)> = None;
    let mut any_plain_hover = false;
    let push = |a: UiAction, close: &mut bool, actions: &mut Vec<UiAction>| {
        actions.push(a);
        *close = true;
    };

    let main = egui::Area::new(Id::new("apple_music_track_menu_area"))
        .order(Order::Foreground)
        .fixed_pos(anchor)
        .show(&ctx, |ui| {
            frame().show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if row(ui, p, crate::i18n::t("Add to Library"), None, false, has_catalog, false).clicked {
                    push(UiAction::AddToLibrary(track.clone()), &mut close, actions);
                }
                let hot = prev.is_some_and(|(k, _)| k == 1);
                let r = row(ui, p, crate::i18n::t("Add to Playlist"), None, true, can_rate, hot);
                if r.hovered && can_rate {
                    want_sub = Some((1, r.rect));
                } else if r.hovered {
                    any_plain_hover = true;
                }
                sep(ui);
                if row(ui, p, crate::i18n::t("Create Station"), None, false, has_catalog, false).clicked {
                    push(UiAction::CreateStation(track.clone()), &mut close, actions);
                }
                sep(ui);
                let fav = if track.is_favorite { crate::i18n::t("Unfavorite") } else { crate::i18n::t("Favorite") };
                if row(ui, p, fav, None, false, can_rate, false).clicked {
                    push(UiAction::ToggleFavorite(track.clone()), &mut close, actions);
                }
                if row(ui, p, crate::i18n::t("Suggest Less"), None, false, can_rate, false).clicked {
                    push(UiAction::SuggestLess(track.clone()), &mut close, actions);
                }
                sep(ui);
                if row(ui, p, crate::i18n::t("Show in Apple Music"), None, false, has_catalog, false).clicked {
                    push(UiAction::ShowInAppleMusic(track.clone()), &mut close, actions);
                }
                let hot = prev.is_some_and(|(k, _)| k == 2);
                let r = row(ui, p, crate::i18n::t("Share"), None, true, has_catalog, hot);
                if r.hovered && has_catalog {
                    want_sub = Some((2, r.rect));
                } else if r.hovered {
                    any_plain_hover = true;
                }
                sep(ui);
                if row(ui, p, crate::i18n::t("Copy"), Some("Ctrl+C"), false, true, false).clicked {
                    push(UiAction::CopyText(track.clone()), &mut close, actions);
                }
            });
        });
    let main_rect = main.response.rect;

    // Which submenu is open: the hovered parent row, or the previous one while the
    // pointer travels into it.
    let hovering_other_row = pointer.is_some_and(|ptr| main_rect.contains(ptr)) && want_sub.is_none();
    let open_sub: Option<(u8, Rect)> = if let Some(w) = want_sub {
        Some(w)
    } else if hovering_other_row || any_plain_hover {
        None
    } else if let (Some((k, row_rect)), Some(ptr)) = (prev, pointer) {
        // keep while inside the submenu area (checked below via stored rect)
        let sub_rect: Option<Rect> = ctx.data(|d| d.get_temp(sub_id.with("rect")));
        if sub_rect.is_some_and(|r| r.expand(6.0).contains(ptr)) || row_rect.contains(ptr) {
            Some((k, row_rect))
        } else {
            None
        }
    } else {
        None
    };
    ctx.data_mut(|d| match open_sub {
        Some(v) => {
            d.insert_temp(sub_id, v);
        }
        None => d.remove::<(u8, Rect)>(sub_id),
    });

    let mut sub_rect_now = None;
    if let Some((k, row_rect)) = open_sub {
        let pos = pos2(main_rect.right() - 6.0, row_rect.top() - 7.0);
        let sub = egui::Area::new(Id::new("apple_music_track_menu_sub_area"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .show(&ctx, |ui| {
                frame().show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    if k == 1 {
                        let mut any = false;
                        for pl in playlists.iter().filter(|pl| pl.is_library && pl.can_edit).take(14) {
                            any = true;
                            if row(ui, p, &pl.name, None, false, true, false).clicked {
                                push(
                                    UiAction::AddToPlaylist {
                                        track: track.clone(),
                                        playlist_id: pl.id.clone(),
                                    },
                                    &mut close,
                                    actions,
                                );
                            }
                        }
                        if !any {
                            row(ui, p, crate::i18n::t("No playlists"), None, false, false, false);
                        }
                    } else {
                        if row(ui, p, crate::i18n::t("Copy Link"), None, false, true, false).clicked {
                            push(UiAction::CopyLink(track.clone()), &mut close, actions);
                        }
                        if row(ui, p, crate::i18n::t("Share in Email"), None, false, true, false).clicked {
                            push(UiAction::ShareEmail(track.clone()), &mut close, actions);
                        }
                        if row(ui, p, crate::i18n::t("Copy Embed Code"), None, false, true, false).clicked {
                            push(UiAction::CopyEmbed(track.clone()), &mut close, actions);
                        }
                    }
                });
            });
        sub_rect_now = Some(sub.response.rect);
    }
    ctx.data_mut(|d| match sub_rect_now {
        Some(r) => {
            d.insert_temp(sub_id.with("rect"), r);
        }
        None => d.remove::<Rect>(sub_id.with("rect")),
    });

    // Close on Escape or a press outside the menu
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    }
    let outside = ctx.input(|i| {
        i.pointer.any_pressed()
            && i.pointer.interact_pos().is_some_and(|ptr| {
                !main_rect.contains(ptr)
                    && !sub_rect_now.is_some_and(|r| r.contains(ptr))
                    && !keep_open_rect.contains(ptr)
            })
    });
    let _ = Vec2::ZERO;
    close || outside
}
