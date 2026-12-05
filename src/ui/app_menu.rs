// src/ui/app_menu.rs
//! The sidebar "···" menu of the Windows Apple Music app (playback, volume, windows, help).
use egui::{Id, Order, Pos2, Rect, pos2};

use crate::ui::theme::Palette;
use crate::ui::track_menu::{frame, row_w, sep_w};
use crate::ui::{Route, UiAction};

const W: f32 = 290.0;
const SUB_W: f32 = 180.0;

/// Draws the menu below `anchor`. Returns true when it should close.
pub fn show(
    ctx: &egui::Context,
    p: Palette,
    anchor: Pos2,
    button_rect: Rect,
    playing: bool,
    has_current: bool,
    actions: &mut Vec<UiAction>,
) -> bool {
    use crate::i18n::t;
    let mut close = false;
    let sub_id = Id::new("apple_music_app_menu_sub_rect");
    let prev_sub: Option<Rect> = ctx.data(|d| d.get_temp(sub_id));
    let pointer = ctx.input(|i| i.pointer.hover_pos());
    let mut keep_open = false;
    let mut lib_hover = false;
    let mut lib_row = Rect::NOTHING;
    let mut push = |a: UiAction, close: &mut bool| {
        actions.push(a);
        *close = true;
    };

    let main = egui::Area::new(Id::new("apple_music_app_menu_area"))
        .order(Order::Foreground)
        .fixed_pos(anchor)
        .show(ctx, |ui| {
            frame().show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let r = row_w(ui, p, t("Library"), None, true, true, prev_sub.is_some(), W);
                lib_hover = r.hovered;
                lib_row = r.rect;
                sep_w(ui, W);
                if row_w(ui, p, t("Play"), Some("Space"), false, !playing, false, W).clicked {
                    push(UiAction::TogglePlayPause, &mut close);
                }
                if row_w(ui, p, t("Pause"), Some("Space"), false, playing, false, W).clicked {
                    push(UiAction::TogglePlayPause, &mut close);
                }
                if row_w(ui, p, t("Stop"), Some("Ctrl+."), false, has_current, false, W).clicked {
                    push(UiAction::StopPlayback, &mut close);
                }
                if row_w(ui, p, t("Next"), Some("Ctrl+\u{2192}"), false, has_current, false, W).clicked {
                    push(UiAction::NextTrack, &mut close);
                }
                if row_w(ui, p, t("Previous"), Some("Ctrl+\u{2190}"), false, has_current, false, W).clicked {
                    push(UiAction::PreviousTrack, &mut close);
                }
                if row_w(ui, p, t("Shuffle"), None, false, true, false, W).clicked {
                    push(UiAction::ToggleShuffle, &mut close);
                }
                if row_w(ui, p, t("Repeat"), None, false, true, false, W).clicked {
                    push(UiAction::CycleRepeat, &mut close);
                }
                if row_w(ui, p, t("Go to Current Song"), None, false, has_current, false, W).clicked {
                    push(UiAction::GoToCurrentSong, &mut close);
                }
                sep_w(ui, W);
                if row_w(ui, p, t("Increase Volume"), Some("Ctrl+\u{2191}"), false, true, false, W).clicked {
                    push(UiAction::VolumeStep(0.05), &mut keep_open);
                }
                if row_w(ui, p, t("Decrease Volume"), Some("Ctrl+\u{2193}"), false, true, false, W).clicked {
                    push(UiAction::VolumeStep(-0.05), &mut keep_open);
                }
                sep_w(ui, W);
                if row_w(ui, p, t("Equalizer"), Some("Ctrl+Shift+E"), false, true, false, W).clicked {
                    push(UiAction::Navigate(Route::Settings), &mut close);
                }
                if row_w(ui, p, t("Switch to MiniPlayer"), Some("Ctrl+Shift+M"), false, true, false, W).clicked {
                    push(UiAction::ToggleMiniPlayer, &mut close);
                }
                if row_w(ui, p, t("Full Screen Player"), Some("Ctrl+Shift+F"), false, true, false, W).clicked {
                    push(UiAction::ToggleFullscreen, &mut close);
                }
                if row_w(ui, p, t("Activity"), Some("Ctrl+Shift+L"), false, true, false, W).clicked {
                    push(UiAction::ToggleQueuePanel, &mut close);
                }
                sep_w(ui, W);
                if row_w(ui, p, t("Settings"), Some("Ctrl+,"), false, true, false, W).clicked {
                    push(UiAction::Navigate(Route::Settings), &mut close);
                }
                if row_w(ui, p, t("Help"), Some("F1"), false, true, false, W).clicked {
                    push(UiAction::OpenHelp, &mut close);
                }
            });
        });
    let main_rect = main.response.rect;

    // Library flyout: open while the row or the flyout itself is hovered.
    let in_prev_sub = prev_sub.zip(pointer).is_some_and(|(r, ptr)| r.expand(6.0).contains(ptr));
    let mut sub_rect_now = None;
    if lib_hover || in_prev_sub {
        let sub = egui::Area::new(Id::new("apple_music_app_menu_sub"))
            .order(Order::Foreground)
            .fixed_pos(pos2(main_rect.right() - 6.0, lib_row.top() - 7.0))
            .show(ctx, |ui| {
                frame().show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (label, route) in [
                        ("Songs", Route::LibrarySongs),
                        ("Albums", Route::LibraryAlbums),
                        ("Local Files", Route::LocalFiles),
                    ] {
                        if row_w(ui, p, t(label), None, false, true, false, SUB_W).clicked {
                            push(UiAction::Navigate(route), &mut close);
                        }
                    }
                });
            });
        sub_rect_now = Some(sub.response.rect);
    }
    ctx.data_mut(|d| match sub_rect_now {
        Some(r) => {
            d.insert_temp(sub_id, r);
        }
        None => {
            d.remove::<Rect>(sub_id);
        }
    });

    // Click outside closes.
    let clicked_outside = ctx.input(|i| i.pointer.any_click())
        && pointer.is_some_and(|ptr| {
            !main_rect.contains(ptr)
                && !sub_rect_now.is_some_and(|r| r.contains(ptr))
                && !button_rect.contains(ptr)
        });
    if close || clicked_outside {
        ctx.data_mut(|d| d.remove::<Rect>(sub_id));
        return true;
    }
    false
}
