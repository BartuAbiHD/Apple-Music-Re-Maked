// src/ui/settings.rs
use egui::{Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui, vec2};

use crate::settings::{EQ_BAND_FREQS, EqSettings, Settings, StreamBitrate, ThemeMode};
use crate::ui::UiAction;
use crate::ui::theme::Palette;
use crate::ui::widgets::accent_button;

pub fn show_settings(
    ui: &mut Ui,
    palette: Palette,
    settings: &mut Settings,
    skin_names: &[String],
    bridge_connected: bool,
    cache_bytes: u64,
    update: &crate::updates::View,
    actions: &mut Vec<UiAction>,
) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(4.0);
            ui.label(RichText::new(crate::i18n::t("Settings")).size(26.0).strong());
            ui.label(RichText::new(crate::i18n::t("Appearance, playback, Winamp mini player and equalizer")).size(13.0).color(palette.text_muted));
            ui.add_space(14.0);
            ui.spacing_mut().item_spacing = vec2(8.0, 10.0);

            // Appearance & Storefront
            section_card(ui, palette, crate::i18n::t("Appearance and store"), |ui| {
                row(ui, palette, crate::i18n::t("Theme"), |ui| {
                    for (mode, label) in [
                        (ThemeMode::Dark, crate::i18n::t("Dark")),
                        (ThemeMode::Light, crate::i18n::t("Light")),
                        (ThemeMode::System, crate::i18n::t("System")),
                    ] {
                        if choice(ui, palette, settings.theme == mode, label).clicked() {
                            actions.push(UiAction::SetTheme(mode));
                        }
                    }
                });
                row(ui, palette, crate::i18n::t("Language"), |ui| {
                    for (code, name) in [("tr", "Türkçe"), ("en", "English")] {
                        if choice(ui, palette, settings.language == code, name).clicked() {
                            actions.push(UiAction::SetLanguage(code.to_string()));
                        }
                    }
                });
                row(ui, palette, crate::i18n::t("Store (Storefront)"), |ui| {
                    let mut sf = settings.storefront.clone();
                    if ui
                        .add(egui::TextEdit::singleline(&mut sf).desired_width(44.0))
                        .changed()
                    {
                        actions.push(UiAction::SetStorefront(sf.to_lowercase()));
                    }
                    for code in ["tr", "us", "gb", "de", "jp"] {
                        if choice(ui, palette, settings.storefront == code, &code.to_uppercase())
                            .clicked()
                        {
                            actions.push(UiAction::SetStorefront(code.to_string()));
                        }
                    }
                });
                let mut close_tray = settings.close_to_tray;
                if ui
                    .checkbox(
                        &mut close_tray,
                        crate::i18n::t("Keep playing in the system tray when the window is closed"),
                    )
                    .changed()
                {
                    actions.push(UiAction::SetCloseToTray(close_tray));
                }
                let mut rpc = settings.discord_presence;
                let mut rpc_id = settings.discord_client_id.clone();
                let mut rpc_changed = ui
                    .checkbox(&mut rpc, crate::i18n::t("Discord Rich Presence: show what I'm listening to on Discord"))
                    .changed();
                row(ui, palette, crate::i18n::t("Discord application ID"), |ui| {
                    rpc_changed |= ui
                        .add(
                            egui::TextEdit::singleline(&mut rpc_id)
                                .hint_text(crate::i18n::t("Leave empty to use the default"))
                                .desired_width(280.0),
                        )
                        .lost_focus();
                });
                if rpc_changed {
                    actions.push(UiAction::SetDiscord {
                        enabled: rpc,
                        client_id: rpc_id,
                    });
                }
            });

            ui.add_space(12.0);

            // Winamp mini player
            section_card(ui, palette, crate::i18n::t("Winamp mini player (Ctrl+M)"), |ui| {
                ui.label(
                    RichText::new(
                        "Klasik Winamp 2 skinleri (.wsz). Bir skin dosyasını pencereye sürükleyip bırakarak kurabilirsin. \
                         Mini oynatıcıda: O = boyut 1x–4x, orta tuş = hep üstte, eject = geri dön.",
                    )
                    .size(12.5)
                    .color(palette.text_muted),
                );
                row(ui, palette, crate::i18n::t("Size"), |ui| {
                    for n in 1..=4u32 {
                        if choice(ui, palette, settings.winamp_scale == n, &format!("{n}x"))
                            .clicked()
                        {
                            actions.push(UiAction::SetWinampScale(n));
                        }
                    }
                    ui.add_space(8.0);
                    if ui.button(crate::i18n::t("Open skins folder")).clicked() {
                        actions.push(UiAction::OpenSkinsFolder);
                    }
                    if ui.button(crate::i18n::t("Switch to mini player")).clicked() {
                        actions.push(UiAction::ToggleMiniPlayer);
                    }
                });
                row_wrapped(ui, palette, crate::i18n::t("Skin"), |ui| {
                    if choice(ui, palette, settings.winamp_skin.is_empty(), crate::i18n::t("Built-in"))
                        .clicked()
                    {
                        actions.push(UiAction::SetWinampSkin(None));
                    }
                    for name in skin_names {
                        let shown = name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem);
                        if choice(ui, palette, &settings.winamp_skin == name, shown)
                            .clicked()
                        {
                            actions.push(UiAction::SetWinampSkin(Some(name.clone())));
                        }
                    }
                });
            });

            ui.add_space(12.0);

            // Streaming & Bridge
            section_card(ui, palette, crate::i18n::t("Playback and streaming"), |ui| {
                row(ui, palette, crate::i18n::t("Status"), |ui| {
                    let (txt, col) = if bridge_connected {
                        (crate::i18n::t("Connected (WebView2 MusicKit JS v3)"), palette.success)
                    } else {
                        (crate::i18n::t("Not connected"), palette.warning)
                    };
                    ui.label(RichText::new(txt).color(col).strong());
                    if ui.button(crate::i18n::t("Restart bridge")).clicked() {
                        actions.push(UiAction::RestartBridge);
                    }
                });
                row(ui, palette, crate::i18n::t("Streaming quality"), |ui| {
                    for br in [StreamBitrate::High, StreamBitrate::Standard] {
                        if choice(ui, palette, settings.stream_bitrate == br, br.label())
                            .clicked()
                        {
                            actions.push(UiAction::SetBitrate(br));
                        }
                    }
                });
            });

            ui.add_space(12.0);

            // 10-band EQ (Local Audio Engine)
            section_card(ui, palette, crate::i18n::t("10-band equalizer (local files and previews)"), |ui| {
                let mut changed = false;
                row(ui, palette, crate::i18n::t("Equalizer"), |ui| {
                    changed |= ui.checkbox(&mut settings.eq.enabled, crate::i18n::t("Enabled")).changed();
                    ui.add_space(16.0);
                    ui.label(RichText::new(crate::i18n::t("Preset")).color(palette.text_muted));
                    egui::ComboBox::from_id_salt("eq_preset_combo")
                        .selected_text(&settings.eq.preset_name)
                        .show_ui(ui, |ui| {
                            for (name, _) in EqSettings::presets() {
                                if ui
                                    .selectable_label(settings.eq.preset_name == *name, *name)
                                    .clicked()
                                {
                                    settings.eq.apply_preset(name);
                                    changed = true;
                                }
                            }
                        });
                });
                row(ui, palette, "Preamp", |ui| {
                    ui.spacing_mut().slider_width = 260.0;
                    changed |= ui
                        .add(egui::Slider::new(&mut settings.eq.preamp_db, -12.0..=12.0).suffix(" dB"))
                        .changed();
                });

                ui.add_space(6.0);
                let n = EQ_BAND_FREQS.len() as f32;
                let col_w = ((ui.available_width() - 8.0 * (n - 1.0)) / n).clamp(36.0, 64.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.spacing_mut().slider_width = 150.0;
                    for (idx, &freq) in EQ_BAND_FREQS.iter().enumerate() {
                        let label = if freq >= 1000.0 {
                            format!("{}k", (freq / 1000.0) as u32)
                        } else {
                            format!("{}", freq as u32)
                        };
                        ui.allocate_ui_with_layout(
                            vec2(col_w, 200.0),
                            Layout::top_down(Align::Center),
                            |ui| {
                                ui.set_width(col_w);
                                ui.label(
                                    RichText::new(format!("{:+.0}", settings.eq.bands_db[idx]))
                                        .size(11.0)
                                        .color(palette.text_muted),
                                );
                                if ui
                                    .add(
                                        egui::Slider::new(&mut settings.eq.bands_db[idx], -12.0..=12.0)
                                            .vertical()
                                            .show_value(false),
                                    )
                                    .changed()
                                {
                                    settings.eq.preset_name = "Özel".to_string();
                                    changed = true;
                                }
                                ui.label(RichText::new(label).size(11.5).color(palette.text_muted));
                            },
                        );
                    }
                });

                if changed {
                    actions.push(UiAction::EqChanged);
                }
            });

            ui.add_space(12.0);

            // Local folders
            section_card(ui, palette, crate::i18n::t("Local music folders"), |ui| {
                if settings.local_folders.is_empty() {
                    ui.label(
                        RichText::new(crate::i18n::t("No folders added yet.")).color(palette.text_muted),
                    );
                } else {
                    for (idx, path) in settings.local_folders.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(path.display().to_string());
                            if ui.small_button(crate::i18n::t("Remove")).clicked() {
                                actions.push(UiAction::RemoveLocalFolder(idx));
                            }
                        });
                    }
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if accent_button(ui, palette, crate::i18n::t("Add folder")).clicked() {
                        actions.push(UiAction::AddLocalFolder);
                    }
                    if ui.button(crate::i18n::t("Rescan")).clicked() {
                        actions.push(UiAction::RescanLocalFolders);
                    }
                });
            });

            ui.add_space(12.0);

            // Updates
            section_card(ui, palette, crate::i18n::t("Updates"), |ui| {
                row(ui, palette, crate::i18n::t("Version"), |ui| {
                    ui.label(format!("v{}", crate::updates::VERSION));
                });
                let mut auto = settings.auto_update;
                row(ui, palette, crate::i18n::t("Automatic updates"), |ui| {
                    if ui.checkbox(&mut auto, crate::i18n::t("Download and install updates on their own")).changed() {
                        actions.push(UiAction::SetAutoUpdate(auto));
                    }
                });
                row(ui, palette, crate::i18n::t("Status"), |ui| {
                    if let Some(v) = &update.ready_version {
                        ui.label(RichText::new(format!("v{v} {}", crate::i18n::t("is ready"))).color(palette.success));
                        if accent_button(ui, palette, crate::i18n::t("Restart to update")).clicked() {
                            actions.push(UiAction::RestartToUpdate);
                        }
                    } else if let Some((got, total)) = update.downloading {
                        let pct = if total > 0 { got * 100 / total } else { 0 };
                        ui.label(format!("{} {pct}%", crate::i18n::t("Downloading")));
                    } else if update.checking {
                        ui.label(crate::i18n::t("Checking..."));
                    } else if let Some(av) = &update.available {
                        ui.label(format!("v{} {}", av.version, crate::i18n::t("is available")));
                        if av.elsewhere.is_none() && ui.button(crate::i18n::t("Download")).clicked() {
                            actions.push(UiAction::CheckForUpdates);
                        }
                        if ui.button(crate::i18n::t("Release page")).clicked() {
                            actions.push(UiAction::OpenUrl(av.url.clone()));
                        }
                    } else {
                        ui.label(RichText::new(crate::i18n::t("Up to date")).color(palette.text_muted));
                        if ui.button(crate::i18n::t("Check now")).clicked() {
                            actions.push(UiAction::CheckForUpdates);
                        }
                    }
                });
                if let Some(av) = &update.available
                    && let Some(why) = &av.elsewhere
                {
                    ui.label(RichText::new(why).size(12.0).color(palette.text_muted));
                }
                if let Some(err) = &update.failed {
                    ui.label(RichText::new(err).size(12.0).color(palette.warning));
                }
            });

            // Cache & shortcuts
            section_card(ui, palette, crate::i18n::t("Cache and shortcuts"), |ui| {
                let mb = cache_bytes as f64 / (1024.0 * 1024.0);
                row(ui, palette, crate::i18n::t("Disk cache"), |ui| {
                    ui.label(format!("{mb:.1} MB (kapaklar + API)"));
                    if ui.button(crate::i18n::t("Clear cache")).clicked() {
                        actions.push(UiAction::ClearCache);
                    }
                });
                row(ui, palette, crate::i18n::t("Shortcuts"), |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        for (k, d) in [
                            ("Space", crate::i18n::t("Play / Pause")),
                            ("Ctrl + ←/→", crate::i18n::t("Previous / Next")),
                            ("Ctrl + K", crate::i18n::t("Search")),
                            ("Ctrl + L", crate::i18n::t("Lyrics")),
                            ("Ctrl + M", crate::i18n::t("Mini player")),
                        ] {
                            ui.horizontal(|ui| {
                                ui.add_sized(
                                    [96.0, 16.0],
                                    egui::Label::new(RichText::new(k).monospace().color(palette.text)),
                                );
                                ui.label(RichText::new(d).color(palette.text_muted));
                            });
                        }
                    });
                });
            });
        });
}

const MAX_WIDTH: f32 = 880.0;
const LABEL_W: f32 = 170.0;

fn section_card(ui: &mut Ui, palette: Palette, title: &str, body: impl FnOnce(&mut Ui)) {
    let w = ui.available_width().min(MAX_WIDTH);
    ui.allocate_ui_with_layout(vec2(w, 0.0), Layout::top_down(Align::Min), |ui| {
        egui::Frame::new()
            .fill(palette.card_bg)
            .stroke(Stroke::new(1.0, palette.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(18, 16))
            .show(ui, |ui| {
                ui.set_width(w - 36.0 - 2.0);
                ui.label(RichText::new(title).size(16.0).strong());
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(2.0);
                body(ui);
            });
    });
    ui.add_space(14.0);
}

/// One settings line: a muted label column on the left, the controls on the right.
fn row(ui: &mut Ui, palette: Palette, label: &str, controls: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [LABEL_W, 24.0],
            egui::Label::new(RichText::new(label).color(palette.text_muted)),
        );
        controls(ui);
    });
}

/// Like `row`, but the controls wrap onto further lines under the controls column.
fn row_wrapped(ui: &mut Ui, palette: Palette, label: &str, controls: impl FnOnce(&mut Ui)) {
    ui.horizontal_top(|ui| {
        ui.add_sized(
            [LABEL_W, 24.0],
            egui::Label::new(RichText::new(label).color(palette.text_muted)),
        );
        ui.horizontal_wrapped(controls);
    });
}

/// A pill-shaped option button; the selected one is filled with the accent colour.
fn choice(ui: &mut Ui, palette: Palette, selected: bool, label: &str) -> egui::Response {
    let (fill, text) = if selected {
        (palette.accent, egui::Color32::WHITE)
    } else {
        (palette.card_hover, palette.text)
    };
    ui.add(
        egui::Button::new(RichText::new(label).color(text))
            .fill(fill)
            .corner_radius(CornerRadius::same(12))
            .min_size(vec2(0.0, 24.0)),
    )
}
