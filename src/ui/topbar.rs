// src/ui/topbar.rs
use egui::{Color32, CornerRadius, Id, Margin, Order, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::model::{PlaybackSnapshot, PlaylistSummary, RepeatMode};
use crate::ui::UiAction;
use crate::ui::icons::{Icon, apple_logo, icon_button, paint};
use crate::ui::widgets::{RenderCtx, artwork_box};

const BAR_H: f32 = 58.0;
const BLUE: Color32 = Color32::from_rgb(0, 120, 215);

/// Shortens `text` with an ellipsis until it fits `max_w`.
fn fit_text(ui: &Ui, text: &str, font: &egui::FontId, max_w: f32) -> String {
    let width = |t: &str| {
        ui.painter()
            .layout_no_wrap(t.to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x
    };
    if width(text) <= max_w {
        return text.to_owned();
    }
    let mut t = text.to_owned();
    while t.chars().count() > 3 && width(&format!("{t}…")) > max_w {
        t.pop();
    }
    format!("{t}…")
}

pub fn show_topbar(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    snap: &PlaybackSnapshot,
    lyrics_open: bool,
    queue_open: bool,
    playlists: &[PlaylistSummary],
    actions: &mut Vec<UiAction>,
) {
    let palette = rctx.palette;
    egui::Frame::new()
        .fill(palette.topbar_bg)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(Margin::ZERO)
        .show(ui, |ui| {
            let w = ui.available_width();
            let (bar, _) = ui.allocate_exact_size(vec2(w, BAR_H), Sense::hover());
            let hover = palette.card_hover;
            let cy = bar.center().y + 2.0;
            let bg = palette.topbar_bg;

            // LCD centered at ~49% of the bar, like the original
            let lcd_w = (w * 0.345).clamp(300.0, 780.0);
            let lcd = Rect::from_center_size(pos2(bar.left() + w * 0.49, cy), vec2(lcd_w, 42.0));

            // Transport group centered between the left edge and the LCD
            let gx = bar.left() + (lcd.left() - bar.left()) * 0.5;
            let sz = vec2(34.0, 34.0);
            let on = palette.text;
            let dim = palette.text_muted;
            let shuffle_col = if snap.shuffle { palette.accent } else { on };
            if icon_button(ui, "shuffle", pos2(gx - 76.0, cy), sz, Icon::Shuffle, shuffle_col, hover, bg)
                .on_hover_text(crate::i18n::t("Shuffle"))
                .clicked()
            {
                actions.push(UiAction::ToggleShuffle);
            }
            let skip_col = if snap.current.is_some() { on } else { dim };
            if icon_button(ui, "prev", pos2(gx - 38.0, cy), sz, Icon::Prev, skip_col, hover, bg)
                .on_hover_text(crate::i18n::t("Previous"))
                .clicked()
            {
                actions.push(UiAction::PreviousTrack);
            }
            let play_icon = if snap.playing && !snap.buffering { Icon::Pause } else { Icon::Play };
            if icon_button(ui, "play", pos2(gx, cy), sz, play_icon, on, hover, bg)
                .on_hover_text(if snap.playing { crate::i18n::t("Pause") } else { crate::i18n::t("Play") })
                .clicked()
            {
                actions.push(UiAction::TogglePlayPause);
            }
            if icon_button(ui, "next", pos2(gx + 38.0, cy), sz, Icon::Next, skip_col, hover, bg)
                .on_hover_text(crate::i18n::t("Next"))
                .clicked()
            {
                actions.push(UiAction::NextTrack);
            }
            let (rep_icon, rep_col) = match snap.repeat {
                RepeatMode::Off => (Icon::Repeat, on),
                RepeatMode::All => (Icon::Repeat, palette.accent),
                RepeatMode::One => (Icon::RepeatOne, palette.accent),
            };
            if icon_button(ui, "repeat", pos2(gx + 76.0, cy), sz, rep_icon, rep_col, hover, bg)
                .on_hover_text(crate::i18n::t("Repeat"))
                .clicked()
            {
                actions.push(UiAction::CycleRepeat);
            }

            // LCD body
            ui.painter().rect_filled(lcd, CornerRadius::same(4), palette.lcd_bg);
            ui.painter().rect_stroke(
                lcd,
                CornerRadius::same(4),
                Stroke::new(1.0, palette.border),
                StrokeKind::Inside,
            );
            if let Some(track) = &snap.current {
                let art = Rect::from_min_size(lcd.min, vec2(lcd.height(), lcd.height()));
                let mut art_ui = ui.new_child(egui::UiBuilder::new().max_rect(art));
                artwork_box(&mut art_ui, rctx, track.artwork_url.as_deref(), art.size(), 4.0, "♪");

                let text_left = art.right();
                let text_cx = (text_left + lcd.right()) * 0.5;
                let title_font = egui::FontId::proportional(12.0);
                let title = fit_text(ui, &track.title, &title_font, (lcd.right() - text_left - 90.0).max(60.0));
                let tg = ui.painter().layout_no_wrap(title, title_font, palette.text);
                let tw = tg.size().x;
                let ty = lcd.top() + 12.0;
                ui.painter()
                    .galley(pos2(text_cx - tw * 0.5, ty - tg.size().y * 0.5), tg, palette.text);
                let dots_c = pos2(text_cx + tw * 0.5 + 16.0, ty + 1.0);
                let dots_rect = Rect::from_center_size(dots_c, vec2(26.0, 18.0));
                let menu_id = Id::new("apple_music_track_menu_open");
                let menu_open = ui.data(|d| d.get_temp::<bool>(menu_id).unwrap_or(false));
                let dots_resp = ui.interact(dots_rect, ui.id().with("lcd_dots"), Sense::click());
                if menu_open || dots_resp.hovered() {
                    ui.painter().rect_filled(dots_rect, CornerRadius::same(4), hover);
                }
                paint(ui.painter(), Icon::Dots, dots_c, if menu_open { on } else { dim }, palette.lcd_bg);
                if dots_resp.clicked() {
                    ui.data_mut(|d| d.insert_temp(menu_id, !menu_open));
                }
                if menu_open {
                    let anchor = pos2(dots_c.x - 100.0, lcd.bottom() + 6.0);
                    if crate::ui::track_menu::show(ui, palette, anchor, dots_rect, track, playlists, actions) {
                        ui.data_mut(|d| d.insert_temp(menu_id, false));
                    }
                }
                let sub_font = egui::FontId::proportional(11.0);
                let sub = fit_text(
                    ui,
                    &format!("{} — {}", track.artist, track.album),
                    &sub_font,
                    (lcd.right() - text_left - 60.0).max(60.0),
                );
                ui.painter().text(
                    pos2(text_cx, lcd.top() + 27.0),
                    egui::Align2::CENTER_CENTER,
                    sub,
                    sub_font,
                    dim,
                );

                let star = if track.is_favorite { Icon::StarFilled } else { Icon::Star };
                if !track.is_local()
                    && icon_button(
                        ui,
                        "lcd_star",
                        pos2(lcd.right() - 14.0, lcd.top() + 12.0),
                        vec2(20.0, 20.0),
                        star,
                        if track.is_favorite { palette.accent } else { dim },
                        hover,
                        palette.lcd_bg,
                    )
                    .on_hover_text(crate::i18n::t("Favourite"))
                    .clicked()
                {
                    actions.push(UiAction::ToggleFavorite(track.clone()));
                }

                // Progress strip along the bottom edge
                let strip = Rect::from_min_max(pos2(text_left, lcd.bottom() - 6.0), pos2(lcd.right(), lcd.bottom()));
                let resp = ui.interact(strip, ui.id().with("lcd_scrub"), Sense::click_and_drag());
                let dur = snap.duration_ms.max(1);
                let frac = (snap.position_ms.min(dur) as f32 / dur as f32).clamp(0.0, 1.0);
                let line_y = lcd.bottom() - 1.5;
                ui.painter().line_segment(
                    [pos2(strip.left(), line_y), pos2(strip.right(), line_y)],
                    Stroke::new(1.5, palette.border),
                );
                ui.painter().line_segment(
                    [pos2(strip.left(), line_y), pos2(strip.left() + strip.width() * frac, line_y)],
                    Stroke::new(1.5, Color32::from_gray(190)),
                );
                if (resp.clicked() || resp.dragged())
                    && let Some(ptr) = resp.interact_pointer_pos()
                {
                    let f = ((ptr.x - strip.left()) / strip.width()).clamp(0.0, 1.0);
                    actions.push(UiAction::SeekMs((f as f64 * dur as f64) as u64));
                }

                // On hover: elapsed / remaining time and the scrub marker, as in Apple Music
                let over_lcd = ui.input(|i| i.pointer.hover_pos()).is_some_and(|ptr| lcd.contains(ptr));
                if over_lcd || resp.dragged() {
                    let fmt = |ms: u64| crate::model::format_duration_ms(ms);
                    let font = egui::FontId::proportional(11.0);
                    let y = lcd.bottom() - 14.0;
                    ui.painter().text(
                        pos2(text_left + 6.0, y),
                        egui::Align2::LEFT_CENTER,
                        fmt(snap.position_ms.min(dur)),
                        font.clone(),
                        palette.text,
                    );
                    ui.painter().text(
                        pos2(lcd.right() - 8.0, y),
                        egui::Align2::RIGHT_CENTER,
                        format!("-{}", fmt(dur.saturating_sub(snap.position_ms))),
                        font,
                        palette.text,
                    );
                    let mx = strip.left() + strip.width() * frac;
                    ui.painter().rect_filled(
                        Rect::from_center_size(pos2(mx, line_y), vec2(4.0, 7.0)),
                        CornerRadius::same(1),
                        Color32::WHITE,
                    );
                }
            } else {
                let art = Rect::from_min_size(lcd.min, vec2(lcd.height(), lcd.height()));
                ui.painter()
                    .rect_filled(art, CornerRadius::same(4), Color32::from_rgb(52, 52, 52));
                ui.painter().text(
                    art.center(),
                    egui::Align2::CENTER_CENTER,
                    "♫",
                    egui::FontId::proportional(18.0),
                    dim,
                );
                apple_logo(ui.painter(), lcd.center() + vec2(art.width() * 0.5, 0.0), dim);
            }

            // Right group: Volume, Lyrics, Queue
            let right_mid = (lcd.right() + bar.right()) * 0.5 - 30.0;
            let level = if snap.muted || snap.volume <= 0.01 {
                0
            } else if snap.volume < 0.34 {
                1
            } else if snap.volume < 0.67 {
                2
            } else {
                3
            };
            let vol_center = pos2(right_mid - 40.0, cy);
            let vol_resp = icon_button(ui, "vol", vol_center, sz, Icon::Speaker(level.max(1)), on, hover, bg);
            let popup_id = Id::new("apple_music_volume_popup");
            let was_open = ui.data(|d| d.get_temp::<bool>(popup_id).unwrap_or(false));
            if vol_resp.clicked() {
                ui.data_mut(|d| d.insert_temp(popup_id, !was_open));
            } else if !was_open {
                vol_resp.on_hover_text(crate::i18n::t("Volume"));
            }
            if icon_button(
                ui,
                "lyrics",
                pos2(right_mid, cy),
                sz,
                Icon::Lyrics,
                if lyrics_open { palette.accent } else { on },
                hover,
                bg,
            )
            .on_hover_text(crate::i18n::t("Lyrics"))
            .clicked()
            {
                actions.push(UiAction::ToggleLyricsPanel);
            }
            if icon_button(
                ui,
                "queue",
                pos2(right_mid + 40.0, cy),
                sz,
                Icon::Queue,
                if queue_open { palette.accent } else { on },
                hover,
                bg,
            )
            .on_hover_text(crate::i18n::t("Queue"))
            .clicked()
            {
                actions.push(UiAction::ToggleQueuePanel);
            }

            // Volume popup (mute button, blue slider, loud icon)
            if ui.data(|d| d.get_temp::<bool>(popup_id).unwrap_or(false)) {
                let panel = Color32::from_rgb(38, 38, 38);
                let area = egui::Area::new(popup_id.with("area"))
                    .order(Order::Foreground)
                    .fixed_pos(pos2(vol_center.x - 20.0, bar.bottom() - 4.0))
                    .show(ui.ctx(), |ui| {
                        egui::Frame::new()
                            .fill(panel)
                            .stroke(Stroke::new(1.0, Color32::from_rgb(70, 70, 70)))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(6, 6))
                            .show(ui, |ui| {
                                let (rect, _) = ui.allocate_exact_size(vec2(236.0, 34.0), Sense::hover());
                                let mute = icon_button(
                                    ui,
                                    "mute",
                                    pos2(rect.left() + 17.0, rect.center().y),
                                    vec2(34.0, 30.0),
                                    Icon::Speaker(if snap.muted { 0 } else { 1 }),
                                    palette.text,
                                    Color32::from_rgb(62, 62, 62),
                                    panel,
                                )
                                .on_hover_text(crate::i18n::t("Mute"));
                                if mute.clicked() {
                                    actions.push(UiAction::ToggleMute);
                                }
                                paint(
                                    ui.painter(),
                                    Icon::Speaker(3),
                                    pos2(rect.right() - 17.0, rect.center().y),
                                    palette.text,
                                    panel,
                                );
                                let track = Rect::from_min_max(
                                    pos2(rect.left() + 48.0, rect.center().y - 10.0),
                                    pos2(rect.right() - 46.0, rect.center().y + 10.0),
                                );
                                let resp = ui.interact(track, ui.id().with("vol_slider"), Sense::click_and_drag());
                                let vol = if snap.muted { 0.0 } else { snap.volume };
                                if (resp.clicked() || resp.dragged())
                                    && let Some(ptr) = resp.interact_pointer_pos()
                                {
                                    let v = ((ptr.x - track.left()) / track.width()).clamp(0.0, 1.0);
                                    actions.push(UiAction::SetVolume(v));
                                }
                                let y = track.center().y;
                                ui.painter().line_segment(
                                    [pos2(track.left(), y), pos2(track.right(), y)],
                                    Stroke::new(3.0, Color32::from_gray(110)),
                                );
                                let tx = track.left() + track.width() * vol;
                                ui.painter()
                                    .line_segment([pos2(track.left(), y), pos2(tx, y)], Stroke::new(3.0, BLUE));
                                ui.painter().circle_filled(pos2(tx, y), 7.0, BLUE);
                                ui.painter()
                                    .circle_stroke(pos2(tx, y), 7.0, Stroke::new(1.0, Color32::from_gray(210)));
                            });
                    });
                let over_area = area.response.rect.expand(2.0);
                let vol_rect = Rect::from_center_size(vol_center, sz);
                let outside_press = ui.input(|i| {
                    i.pointer.any_pressed()
                        && i.pointer
                            .interact_pos()
                            .is_some_and(|p| !over_area.contains(p) && !vol_rect.contains(p))
                });
                if outside_press {
                    ui.data_mut(|d| d.insert_temp(popup_id, false));
                }
            }
        });
}
