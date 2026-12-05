// src/ui/sidebar.rs
use egui::{Color32, CornerRadius, Margin, RichText, Sense, Stroke, Ui, Vec2};

use crate::model::{CollectionKind, PlaylistSummary};
use crate::ui::icons::Icon;
use crate::ui::theme::Palette;
use crate::ui::widgets::RenderCtx;
use crate::ui::{Route, UiAction};

pub fn show_sidebar(
    ui: &mut Ui,
    rctx: &mut RenderCtx<'_>,
    current_route: &Route,
    search_query: &mut String,
    playlists: &[PlaylistSummary],
    signed_in: bool,
    _bridge_connected: bool,
    actions: &mut Vec<UiAction>,
) {
    let palette = rctx.palette;
    egui::Frame::new()
        .fill(palette.sidebar_bg)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(Margin::symmetric(4, 8))
        .show(ui, |ui| {
            ui.set_min_height(ui.available_height());
            ui.spacing_mut().item_spacing.y = 0.0;

            // App header
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    crate::ui::icons::paint(ui.painter(), Icon::Note, r.center(), palette.accent, palette.sidebar_bg);
                }
                ui.label(RichText::new("Apple Music").size(12.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(6.0);
                    let menu_id = egui::Id::new("apple_music_app_menu_open");
                    let open = ui.data(|d| d.get_temp::<bool>(menu_id).unwrap_or(false));
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(28.0, 20.0), Sense::click());
                    if open || resp.hovered() {
                        ui.painter().rect_filled(r, CornerRadius::same(4), palette.card_hover);
                    }
                    crate::ui::icons::paint(ui.painter(), Icon::Dots, r.center(), palette.text, palette.sidebar_bg);
                    let resp = resp.on_hover_text(crate::i18n::t("Sidebar Actions"));
                    if resp.clicked() {
                        ui.data_mut(|d| d.insert_temp(menu_id, !open));
                    }
                    if open && !resp.clicked() {
                        let ctx = ui.ctx().clone();
                        let anchor = egui::pos2(r.left() - 250.0, r.bottom() + 4.0).max(egui::pos2(6.0, 0.0));
                        if crate::ui::app_menu::show(
                            &ctx,
                            palette,
                            anchor,
                            r,
                            rctx.is_playing,
                            rctx.current_track_id.is_some(),
                            actions,
                        ) {
                            ui.data_mut(|d| d.insert_temp(menu_id, false));
                        }
                    }
                });
            });
            ui.add_space(8.0);

            // Search box
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                let resp = ui.add(
                    egui::TextEdit::singleline(search_query)
                        .hint_text(crate::i18n::t("Search"))
                        .desired_width(ui.available_width() - 8.0)
                        .margin(Margin::symmetric(8, 5)),
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    actions.push(UiAction::SubmitSearch(search_query.clone()));
                }
            });
            ui.add_space(6.0);

            let footer_h = 40.0;
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height((ui.available_height() - footer_h).max(120.0))
                .show(ui, |ui| {
                    let nav = |ui: &mut Ui, active: bool, icon: Icon, label: &str, indent: bool| {
                        nav_item(ui, palette, active, Lead::Icon(icon), label, indent)
                    };
                    if nav(ui, current_route == &Route::Home, Icon::Home, crate::i18n::t("Home"), false) {
                        actions.push(UiAction::Navigate(Route::Home));
                    }
                    if nav(ui, current_route == &Route::Search, Icon::NewGrid, crate::i18n::t("New"), false) {
                        actions.push(UiAction::Navigate(Route::Search));
                    }
                    if nav(ui, false, Icon::Radio, crate::i18n::t("Radio"), false) {
                        actions.push(UiAction::Navigate(Route::Home));
                    }

                    nav(ui, false, Icon::Library, crate::i18n::t("Library"), false);
                    if nav(ui, false, Icon::Recent, crate::i18n::t("Recently Added"), true) {
                        actions.push(UiAction::Navigate(Route::LibrarySongs));
                    }
                    if nav(ui, false, Icon::Mic, crate::i18n::t("Artists"), true) {
                        actions.push(UiAction::Navigate(Route::LibraryAlbums));
                    }
                    if nav(ui, current_route == &Route::LibraryAlbums, Icon::Albums, crate::i18n::t("Albums"), true) {
                        actions.push(UiAction::Navigate(Route::LibraryAlbums));
                    }
                    if nav(ui, current_route == &Route::LibrarySongs, Icon::Note, crate::i18n::t("Songs"), true) {
                        actions.push(UiAction::Navigate(Route::LibrarySongs));
                    }
                    if nav(ui, current_route == &Route::LocalFiles, Icon::Folder, crate::i18n::t("Local Files"), true) {
                        actions.push(UiAction::Navigate(Route::LocalFiles));
                    }
                    if nav(ui, false, Icon::Star, "iTunes Store", false) {
                        actions.push(UiAction::Navigate(Route::Search));
                    }

                    nav(ui, false, Icon::Playlists, crate::i18n::t("Playlists"), false);
                    if nav(ui, false, Icon::AllPlaylists, crate::i18n::t("All Playlists"), true) {
                        actions.push(UiAction::Navigate(Route::Home));
                    }
                    if !signed_in && playlists.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add_space(36.0);
                            ui.label(
                                RichText::new(crate::i18n::t("Sign in to see playlists"))
                                    .size(11.0)
                                    .color(palette.text_muted),
                            );
                        });
                    }
                    for pl in playlists {
                        let is_active = matches!(
                            current_route,
                            Route::Collection { id, .. } if id == &pl.id
                        );
                        let lead = Lead::Thumb(
                            pl.artwork_url.clone(),
                            if pl.name == "Favourite Songs" { Icon::FavBox } else { Icon::Playlists },
                        );
                        if nav_item_thumb(ui, rctx, is_active, lead, &crate::i18n::dynamic(&pl.name)) {
                            actions.push(UiAction::Navigate(Route::Collection {
                                id: pl.id.clone(),
                                kind: if pl.is_library {
                                    CollectionKind::LibraryPlaylist
                                } else {
                                    CollectionKind::CatalogPlaylist
                                },
                            }));
                        }
                    }
                });

            // Footer: user row (opens account / settings)
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.add_space(2.0);
                let active = matches!(current_route, Route::Settings | Route::Login);
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
                if active || resp.hovered() {
                    ui.painter()
                        .rect_filled(rect.shrink2(Vec2::new(4.0, 0.0)), CornerRadius::same(4), palette.card_hover);
                }
                let badge = egui::Rect::from_center_size(
                    egui::pos2(rect.left() + 18.0, rect.center().y),
                    Vec2::splat(16.0),
                );
                ui.painter()
                    .rect_filled(badge, CornerRadius::same(8), palette.badge_bg);
                ui.painter().text(
                    badge.center(),
                    egui::Align2::CENTER_CENTER,
                    "BC",
                    egui::FontId::proportional(7.0),
                    palette.text,
                );
                ui.painter().text(
                    egui::pos2(rect.left() + 36.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    if signed_in { crate::i18n::t("Account") } else { crate::i18n::t("Sign in") },
                    egui::FontId::proportional(12.0),
                    palette.text,
                );
                let menu_id = egui::Id::new("apple_music_account_menu");
                let open = ui.data(|d| d.get_temp::<bool>(menu_id).unwrap_or(false));
                if resp.clicked() {
                    ui.data_mut(|d| d.insert_temp(menu_id, !open));
                }
                if open {
                    account_menu(ui, palette, rect, menu_id, signed_in, actions);
                }
            });
        });
}

enum Lead {
    Icon(Icon),
    Thumb(Option<String>, Icon),
}

/// One sidebar row; returns true when clicked.
fn nav_item(ui: &mut Ui, palette: Palette, active: bool, lead: Lead, label: &str, indent: bool) -> bool {
    row(ui, palette, active, label, indent, |ui, c| {
        if let Lead::Icon(i) = &lead {
            crate::ui::icons::paint(ui.painter(), *i, c, palette.text, palette.sidebar_bg);
        }
    })
}

fn nav_item_thumb(ui: &mut Ui, rctx: &mut RenderCtx<'_>, active: bool, lead: Lead, label: &str) -> bool {
    let palette = rctx.palette;
    let Lead::Thumb(url, fallback) = lead else { return false };
    let (rt, http) = (rctx.rt, rctx.http);
    let ctx = ui.ctx().clone();
    let tex = url
        .as_deref()
        .and_then(|u| rctx.artwork.get_or_fetch(u, 64, rt, http, &ctx));
    row(ui, palette, active, label, true, |ui, c| {
        let r = egui::Rect::from_center_size(c, Vec2::splat(22.0));
        if let Some(t) = &tex {
            ui.painter().image(
                t.id(),
                r,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            crate::ui::icons::paint(ui.painter(), fallback, c, palette.text, palette.sidebar_bg);
        }
    })
}

fn row(
    ui: &mut Ui,
    palette: Palette,
    active: bool,
    label: &str,
    indent: bool,
    draw_lead: impl FnOnce(&mut Ui, egui::Pos2),
) -> bool {
    let h = 34.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
    let row = rect.shrink2(Vec2::new(4.0, 1.0));
    if active {
        ui.painter()
            .rect_filled(row, CornerRadius::same(4), Color32::from_rgb(45, 45, 45));
        let bar = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 3.0, rect.center().y),
            Vec2::new(3.0, 16.0),
        );
        ui.painter()
            .rect_filled(bar, CornerRadius::same(2), Color32::from_rgb(0, 120, 215));
    } else if resp.hovered() {
        ui.painter()
            .rect_filled(row, CornerRadius::same(4), palette.card_bg);
    }
    let x0 = rect.left() + if indent { 30.0 } else { 14.0 };
    draw_lead(ui, egui::pos2(x0 + 8.0, rect.center().y));
    let font = egui::FontId::proportional(12.5);
    let max_w = rect.right() - (x0 + 26.0) - 8.0;
    let width = |t: &str| {
        ui.painter()
            .layout_no_wrap(t.to_owned(), font.clone(), palette.text)
            .size()
            .x
    };
    let mut text = label.to_owned();
    if width(&text) > max_w {
        while text.chars().count() > 3 && width(&format!("{text}…")) > max_w {
            text.pop();
        }
        text.push('…');
    }
    ui.painter().text(
        egui::pos2(x0 + 26.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        font,
        palette.text,
    );
    resp.clicked()
}

fn account_menu(
    ui: &mut Ui,
    palette: Palette,
    anchor: egui::Rect,
    menu_id: egui::Id,
    signed_in: bool,
    actions: &mut Vec<UiAction>,
) {
    let panel = Color32::from_rgb(38, 38, 38);
    let mut close = false;
    let area = egui::Area::new(menu_id.with("area"))
        .order(egui::Order::Foreground)
        .pivot(egui::Align2::LEFT_BOTTOM)
        .fixed_pos(egui::pos2(anchor.left() + 4.0, anchor.top() - 4.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(panel)
                .stroke(Stroke::new(1.0, Color32::from_rgb(70, 70, 70)))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(8, 8))
                .show(ui, |ui| {
                    ui.set_width(200.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    // Header: gear (top right), avatar, name, View Profile
                    let (head, _) = ui.allocate_exact_size(Vec2::new(200.0, 112.0), Sense::hover());
                    let gear = crate::ui::icons::icon_button(
                        ui,
                        "acc_gear",
                        egui::pos2(head.right() - 12.0, head.top() + 10.0),
                        Vec2::splat(22.0),
                        crate::ui::icons::Icon::Gear,
                        palette.text_muted,
                        Color32::from_rgb(62, 62, 62),
                        panel,
                    )
                    .on_hover_text("Settings");
                    if gear.clicked() {
                        actions.push(UiAction::Navigate(Route::Settings));
                        close = true;
                    }
                    let c = egui::pos2(head.center().x, head.top() + 28.0);
                    ui.painter().circle_filled(c, 22.0, Color32::from_rgb(58, 58, 58));
                    ui.painter().text(c, egui::Align2::CENTER_CENTER, "BC", egui::FontId::proportional(17.0), palette.text);
                    ui.painter().text(
                        egui::pos2(c.x, head.top() + 62.0),
                        egui::Align2::CENTER_CENTER,
                        if signed_in { "Apple Music" } else { crate::i18n::t("Not signed in") },
                        egui::FontId::proportional(12.0),
                        palette.text,
                    );
                    let vp = egui::Rect::from_center_size(egui::pos2(c.x, head.top() + 92.0), Vec2::new(86.0, 22.0));
                    let vpr = ui.interact(vp, ui.id().with("view_profile"), Sense::click());
                    ui.painter().rect_filled(
                        vp,
                        CornerRadius::same(4),
                        if vpr.hovered() { Color32::from_rgb(70, 70, 70) } else { Color32::from_rgb(55, 55, 55) },
                    );
                    ui.painter().text(vp.center(), egui::Align2::CENTER_CENTER, crate::i18n::t("View Profile"), egui::FontId::proportional(11.0), palette.text);
                    if vpr.clicked() {
                        actions.push(UiAction::Navigate(Route::Login));
                        close = true;
                    }
                    ui.add_space(8.0);

                    let item = |ui: &mut Ui, label: &str, sep_after: bool| -> bool {
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(200.0, 24.0), Sense::click());
                        if resp.hovered() {
                            ui.painter().rect_filled(r, CornerRadius::same(3), Color32::from_rgb(58, 58, 58));
                        }
                        ui.painter().text(
                            egui::pos2(r.left() + 6.0, r.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::proportional(11.5),
                            palette.text,
                        );
                        if sep_after {
                            ui.add_space(4.0);
                            let (sr, _) = ui.allocate_exact_size(Vec2::new(200.0, 1.0), Sense::hover());
                            ui.painter().rect_filled(sr, CornerRadius::ZERO, Color32::from_rgb(64, 64, 64));
                            ui.add_space(4.0);
                        }
                        resp.clicked()
                    };
                    if item(ui, crate::i18n::t("View My Account"), false) {
                        actions.push(UiAction::Navigate(Route::Login));
                        close = true;
                    }
                    if item(ui, crate::i18n::t("Sign Out"), false) {
                        actions.push(UiAction::SignOut);
                        close = true;
                    }
                    if item(ui, crate::i18n::t("Authorize Machine"), false) {
                        close = true;
                    }
                    if item(ui, crate::i18n::t("Deauthorize Machine"), true) {
                        close = true;
                    }
                    if item(ui, crate::i18n::t("Notifications…"), true) {
                        close = true;
                    }
                    if item(ui, crate::i18n::t("Wish List"), false) {
                        close = true;
                    }
                    if item(ui, crate::i18n::t("Purchased"), false) {
                        close = true;
                    }
                    if item(ui, crate::i18n::t("Redeem"), false) {
                        close = true;
                    }
                });
        });
    let rect = area.response.rect.expand(2.0);
    let outside = ui.input(|i| {
        i.pointer.any_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !rect.contains(p) && !anchor.contains(p))
    });
    if close || outside {
        ui.data_mut(|d| d.insert_temp(menu_id, false));
    }
}
