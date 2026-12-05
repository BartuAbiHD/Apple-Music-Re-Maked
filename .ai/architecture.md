# Mimari

Tek crate (`apple-music-re-maked`): kütüphane (`src/lib.rs`) + ikili (`src/main.rs`). Arayüz eframe/egui 0.36 (glow).

## Süreçler

1. **Ana süreç:** arayüz, kuyruk, yerel ses, Apple Music REST istemcisi, Tokio çalışma zamanı.
2. **Köprü süreci:** aynı exe `--musickit-bridge` ile ikinci kez başlar, gizli WebView2 içinde MusicKit JS v3 çalıştırır (DRM çözme ve çalma). Ana süreçle yerel WebSocket üzerinden `HostToBridge` / `BridgeToHost` mesajlaşır (`src/bridge/`).
3. **Güncelleme yardımcısı:** `--apply-update` ile başlar; `fastframe_update::intercept` her şeyden önce çalışır.

## Modüller

- `app.rs`: durum, `BackendEvent` işleme, `process_actions`, kısayollar, çerçeve döngüsü.
- `ui/`: ekranlar. Çizer ve `UiAction` üretir; durum değiştirmez. `widgets.rs` kartlar, `icons.rs` ikonlar, `track_menu.rs` ve `app_menu.rs` açılır menüler.
- `api/`: `api.music.apple.com/v1` istemcisi, şarkı sözü ayrıştırıcıları.
- `audio/`: oynatma koordinatörü (`PlayerCoordinator`), yerel ses motoru, ekolayzır.
- `desktop/`: SMTC medya tuşları, tepsi, Discord Rich Presence.
- `skin/`: Winamp 2 skin çözümleyici ve sprite tabloları; `ui/winamp.rs` çizer.
- `blocklist.rs`, `i18n.rs`, `updates.rs`: bkz. `features.md`.

## Akış

çerçeve → ekranlar `Vec<UiAction>` doldurur → `process_actions` uygular → ağ işleri Tokio'da çalışır → sonuç `BackendEvent` olarak döner → `app.rs` durumu günceller (veri önce `blocklist` süzgecinden geçer) → bir sonraki çerçeve çizer.

## Veri konumları

`paths.rs` (`directories`, `Apple Music Re-Maked`): ayarlar (`settings.json`), önbellek, kapaklar, WebView2 profili, `skins/`. Kimlik bilgileri anahtarlıkta (`credentials.rs`).
