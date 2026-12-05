// src/ui/login.rs
use egui::{CornerRadius, Margin, RichText, Stroke, Ui};

use crate::credentials::{AuthSource, Credentials};
use crate::ui::UiAction;
use crate::ui::theme::Palette;
use crate::ui::widgets::accent_button;

#[derive(Default)]
pub struct LoginFormState {
    pub manual_dev_token: String,
    pub manual_user_token: String,
    pub storefront: String,
    pub team_id: String,
    pub key_id: String,
    pub p8_pem: String,
    pub dev_user_token: String,
}

pub fn show_login(
    ui: &mut Ui,
    palette: Palette,
    creds: &Credentials,
    bridge_connected: bool,
    status_msg: Option<&str>,
    form: &mut LoginFormState,
    actions: &mut Vec<UiAction>,
) {
    if form.storefront.is_empty() {
        form.storefront = creds.storefront.clone();
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.heading(RichText::new("Apple Music Hesabı & MusicKit Köprüsü").size(24.0).strong());
            ui.add_space(8.0);

            // Current session card
            egui::Frame::new()
                .fill(palette.card_bg)
                .stroke(Stroke::new(1.0, palette.border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let status = if creds.is_signed_in() {
                            ("Oturum Açık", palette.success)
                        } else {
                            ("Oturum Açılmadı", palette.warning)
                        };
                        ui.label(RichText::new(format!("● {}", status.0)).strong().color(status.1));
                        ui.separator();
                        let bridge_lbl = if bridge_connected {
                            "MusicKit WebView2 Köprüsü: Bağlı (DRM Hazır)"
                        } else {
                            "MusicKit WebView2 Köprüsü: Beklemede"
                        };
                        ui.label(RichText::new(bridge_lbl).color(palette.text_muted));
                    });
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!(
                            "Mağaza: {}  ·  Kimlik Kaynağı: {:?}",
                            creds.storefront.to_uppercase(),
                            creds.source
                        ))
                        .size(12.0)
                        .color(palette.text_muted),
                    );
                    if let Some(msg) = status_msg {
                        ui.add_space(6.0);
                        ui.label(RichText::new(msg).color(palette.accent));
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if accent_button(ui, palette, "🍎  Apple ID ile Giriş Yap (Önerilen)").clicked() {
                            actions.push(UiAction::StartWebLogin);
                        }
                        if bridge_connected && ui.button("Köprü Penceresini Gizle").clicked() {
                            actions.push(UiAction::HideBridgeWindow);
                        }
                        if creds.source != AuthSource::None && ui.button("Çıkış Yap").clicked() {
                            actions.push(UiAction::SignOut);
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            "WebView2 penceresinde resmi music.apple.com açılır. Apple ID'nizle giriş yaptığınızda oturum anahtarları otomatik yakalanıp Windows Credential Manager'a kaydedilir, ardından pencere gizlenerek DRM oynatma arka planda çalışır.",
                        )
                        .size(11.5)
                        .color(palette.text_muted),
                    );
                });

            ui.add_space(16.0);

            // Manual Web Session Token section
            egui::CollapsingHeader::new(RichText::new("Gelişmiş: Manuel Token Girişi").strong())
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("Developer / Web Bearer JWT:");
                    ui.add(
                        egui::TextEdit::singleline(&mut form.manual_dev_token)
                            .password(true)
                            .desired_width(ui.available_width()),
                    );
                    ui.label("Music-User-Token (media-user-token):");
                    ui.add(
                        egui::TextEdit::singleline(&mut form.manual_user_token)
                            .password(true)
                            .desired_width(ui.available_width()),
                    );
                    ui.horizontal(|ui| {
                        ui.label("Storefront (ör. tr, us):");
                        ui.add(egui::TextEdit::singleline(&mut form.storefront).desired_width(70.0));
                    });
                    ui.add_space(6.0);
                    if accent_button(ui, palette, "Token'ları Kaydet").clicked() {
                        actions.push(UiAction::SaveManualTokens {
                            developer_token: form.manual_dev_token.trim().to_string(),
                            media_user_token: form.manual_user_token.trim().to_string(),
                            storefront: form.storefront.trim().to_lowercase(),
                        });
                    }
                });

            ui.add_space(10.0);

            // Official Apple Developer .p8 MusicKit Key section
            egui::CollapsingHeader::new(
                RichText::new("Gelişmiş: Apple Developer MusicKit .p8 Anahtarı (ES256)").strong(),
            )
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Team ID (10 karakter):");
                    ui.add(egui::TextEdit::singleline(&mut form.team_id).desired_width(140.0));
                    ui.label("Key ID (10 karakter):");
                    ui.add(egui::TextEdit::singleline(&mut form.key_id).desired_width(140.0));
                });
                ui.label("AuthKey_XXXXXX.p8 (PEM içeriği):");
                ui.add(
                    egui::TextEdit::multiline(&mut form.p8_pem)
                        .desired_rows(4)
                        .desired_width(ui.available_width()),
                );
                ui.label("Music-User-Token (opsiyonel, kütüphane için):");
                ui.add(
                    egui::TextEdit::singleline(&mut form.dev_user_token)
                        .password(true)
                        .desired_width(ui.available_width()),
                );
                ui.add_space(6.0);
                if accent_button(ui, palette, "ES256 JWT Üret ve Kaydet").clicked() {
                    actions.push(UiAction::GenerateDeveloperJwt {
                        team_id: form.team_id.clone(),
                        key_id: form.key_id.clone(),
                        p8_pem: form.p8_pem.clone(),
                        media_user_token: form.dev_user_token.trim().to_string(),
                        storefront: form.storefront.trim().to_lowercase(),
                    });
                }
            });
        });
}
