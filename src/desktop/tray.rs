// src/desktop/tray.rs
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAction {
    ShowWindow,
    PlayPause,
    Next,
    Previous,
    Restart,
    Quit,
}

pub struct DesktopTray {
    _tray: Option<TrayIcon>,
    id_show: MenuId,
    id_play_pause: MenuId,
    id_next: MenuId,
    id_prev: MenuId,
    id_restart: MenuId,
    id_quit: MenuId,
    items: [MenuItem; 6],
}

impl DesktopTray {
    pub fn new() -> Self {
        let menu = Menu::new();
        let show = MenuItem::new(crate::i18n::t("Show Window"), true, None);
        let play_pause = MenuItem::new(crate::i18n::t("Play / Pause"), true, None);
        let next = MenuItem::new(crate::i18n::t("Next Track"), true, None);
        let prev = MenuItem::new(crate::i18n::t("Previous Track"), true, None);
        let restart = MenuItem::new(crate::i18n::t("Restart"), true, None);
        let quit = MenuItem::new(crate::i18n::t("Quit"), true, None);

        let id_show = show.id().clone();
        let id_play_pause = play_pause.id().clone();
        let id_next = next.id().clone();
        let id_prev = prev.id().clone();
        let id_restart = restart.id().clone();
        let id_quit = quit.id().clone();

        let _ = menu.append(&show);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&play_pause);
        let _ = menu.append(&next);
        let _ = menu.append(&prev);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&restart);
        let _ = menu.append(&quit);

        let tray = make_crimson_icon().and_then(|icon| {
            TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_tooltip("Apple Music Re-Maked")
                .with_icon(icon)
                .build()
                .ok()
        });

        Self {
            _tray: tray,
            id_show,
            id_play_pause,
            id_next,
            id_prev,
            id_restart,
            id_quit,
            items: [show, play_pause, next, prev, restart, quit],
        }
    }

    /// Re-applies the menu texts after the interface language changed.
    pub fn relabel(&self) {
        use crate::i18n::t;
        let labels = [t("Show Window"), t("Play / Pause"), t("Next Track"), t("Previous Track"), t("Restart"), t("Quit")];
        for (item, label) in self.items.iter().zip(labels) {
            item.set_text(label);
        }
    }

    pub fn poll_actions(&self) -> Vec<TrayAction> {
        let mut actions = Vec::new();
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == self.id_show {
                actions.push(TrayAction::ShowWindow);
            } else if ev.id == self.id_play_pause {
                actions.push(TrayAction::PlayPause);
            } else if ev.id == self.id_next {
                actions.push(TrayAction::Next);
            } else if ev.id == self.id_prev {
                actions.push(TrayAction::Previous);
            } else if ev.id == self.id_restart {
                actions.push(TrayAction::Restart);
            } else if ev.id == self.id_quit {
                actions.push(TrayAction::Quit);
            }
        }
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if matches!(ev, TrayIconEvent::DoubleClick { .. }) {
                actions.push(TrayAction::ShowWindow);
            }
        }
        actions
    }
}

impl Default for DesktopTray {
    fn default() -> Self {
        Self::new()
    }
}

const APP_ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");

/// Loads the extracted Apple Music app icon for the system tray, falling back to a procedural icon.
pub fn make_crimson_icon() -> Option<Icon> {
    if let Ok(img) = image::load_from_memory(APP_ICON_PNG) {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        if let Ok(icon) = Icon::from_rgba(rgba.into_raw(), w, h) {
            return Some(icon);
        }
    }
    let (w, h) = (32usize, 32usize);
    let mut rgba = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 4;
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            // Rounded square SDF (radius 7)
            let dx = (fx - 16.0).abs() - 9.0;
            let dy = (fy - 16.0).abs() - 9.0;
            let dist = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0) - 7.0;
            if dist > 0.5 {
                continue;
            }
            let alpha = ((0.5 - dist).clamp(0.0, 1.0) * 255.0) as u8;
            // Gradient from #FC3C44 (top) to #E0163B (bottom)
            let t = y as f32 / h as f32;
            let mut r = (252.0 * (1.0 - t) + 224.0 * t) as u8;
            let mut g = (60.0 * (1.0 - t) + 22.0 * t) as u8;
            let mut b = (68.0 * (1.0 - t) + 59.0 * t) as u8;

            // Simple double-stem music note glyph in white
            let in_note = ((fx - 11.5).powi(2) / 9.0 + (fy - 22.5).powi(2) / 5.5 <= 1.0)
                || ((fx - 21.5).powi(2) / 9.0 + (fy - 20.5).powi(2) / 5.5 <= 1.0)
                || ((13.0..=15.0).contains(&fx) && (9.5..=22.0).contains(&fy))
                || ((23.0..=25.0).contains(&fx) && (7.5..=20.0).contains(&fy))
                || ((13.0..=25.0).contains(&fx)
                    && fy >= 9.5 - (fx - 13.0) * 0.16
                    && fy <= 13.0 - (fx - 13.0) * 0.16);
            if in_note {
                r = 255;
                g = 255;
                b = 255;
            }
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = alpha;
        }
    }
    Icon::from_rgba(rgba, w as u32, h as u32).ok()
}
