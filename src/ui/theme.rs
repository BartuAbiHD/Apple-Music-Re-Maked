// src/ui/theme.rs
use egui::{Color32, Context, CornerRadius, Margin, Stroke, Style, Visuals};

use crate::settings::ThemeMode;

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub sidebar_bg: Color32,
    pub topbar_bg: Color32,
    pub lcd_bg: Color32,
    pub card_bg: Color32,
    pub card_hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub badge_bg: Color32,
    pub success: Color32,
    pub warning: Color32,
}

impl Palette {
    pub fn for_mode(mode: ThemeMode, ctx: &Context) -> Self {
        let dark = match mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => ctx.theme() == egui::Theme::Dark,
        };
        if dark { Self::dark() } else { Self::light() }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            bg: Color32::from_rgb(27, 27, 27),
            sidebar_bg: Color32::from_rgb(32, 32, 32),
            topbar_bg: Color32::from_rgb(32, 32, 32),
            lcd_bg: Color32::from_rgb(42, 42, 42),
            card_bg: Color32::from_rgb(38, 38, 38),
            card_hover: Color32::from_rgb(52, 52, 52),
            border: Color32::from_rgb(48, 48, 48),
            text: Color32::from_rgb(255, 255, 255),
            text_muted: Color32::from_rgb(154, 154, 162),
            accent: Color32::from_rgb(250, 36, 60),
            accent_soft: Color32::from_rgba_unmultiplied(250, 36, 60, 38),
            badge_bg: Color32::from_rgb(66, 66, 72),
            success: Color32::from_rgb(48, 209, 88),
            warning: Color32::from_rgb(255, 159, 10),
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            bg: Color32::from_rgb(255, 255, 255),
            sidebar_bg: Color32::from_rgb(245, 245, 247),
            topbar_bg: Color32::from_rgb(250, 250, 252),
            lcd_bg: Color32::from_rgb(236, 236, 240),
            card_bg: Color32::from_rgb(246, 246, 249),
            card_hover: Color32::from_rgb(233, 233, 238),
            border: Color32::from_rgb(220, 220, 226),
            text: Color32::from_rgb(24, 24, 27),
            text_muted: Color32::from_rgb(112, 112, 120),
            accent: Color32::from_rgb(214, 0, 23),
            accent_soft: Color32::from_rgba_unmultiplied(214, 0, 23, 26),
            badge_bg: Color32::from_rgb(228, 228, 234),
            success: Color32::from_rgb(36, 138, 61),
            warning: Color32::from_rgb(178, 80, 0),
        }
    }
}

pub fn apply_theme(ctx: &Context, palette: Palette) {
    let egui_theme = if palette.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(egui_theme);
    let mut style: Style = (*ctx.style_of(egui_theme)).clone();
    let mut visuals = if palette.dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.window_fill = palette.bg;
    visuals.panel_fill = palette.bg;
    visuals.extreme_bg_color = palette.lcd_bg;
    visuals.faint_bg_color = palette.card_bg;
    visuals.selection.bg_fill = palette.accent;
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.hyperlink_color = palette.accent;
    visuals.widgets.noninteractive.bg_fill = palette.card_bg;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.inactive.bg_fill = palette.card_bg;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(7);
    visuals.widgets.hovered.bg_fill = palette.card_hover;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(7);
    visuals.widgets.active.bg_fill = palette.accent;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(7);

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.window_margin = Margin::same(12);

    ctx.set_style_of(egui_theme, style);
}

/// Adds the monochrome Noto Emoji face behind egui's defaults, so emoji and symbols
/// in track names render as glyphs instead of boxes.
pub fn install_fonts(ctx: &Context) {
    use egui::{FontData, FontDefinitions, FontFamily};
    use std::sync::Arc;
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "noto_emoji".to_owned(),
        Arc::new(FontData::from_static(include_bytes!("../../assets/fonts/NotoEmoji.ttf"))),
    );
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.entry(family).or_default().push("noto_emoji".to_owned());
    }
    ctx.set_fonts(fonts);
}
