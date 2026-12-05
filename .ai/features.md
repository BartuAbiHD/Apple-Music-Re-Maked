# Özellikler

## i18n (`src/i18n.rs`)
`t(key)` İngilizce anahtarı Türkçeye çevirir (`TABLE`); dil `Settings::language` ("tr" varsayılan, "en"). Tabloda olmayan anahtar olduğu gibi döner. `dynamic(s)` Apple'dan gelen başlıkları (Playlists Made for You, "Apple Music for X") çevirir. Dil değişimi `UiAction::SetLanguage`.

## Engelleme (`src/blocklist.rs`)
`BLOCKED_ARTISTS` listesi. `is_blocked` sanatçı alanına, `text_blocked` başlık/albüm/çalma listesi adına bakar (feat. yakalar). `COMMON_WORDS` (Ceza, Tepki, Cakal, Mero) sıradan kelime olduğu için sadece sanatçı alanında aranır. Metin normalize edilir (Türkçe harfler, ayraçlar). Her gelen liste `app.rs` olay işleyicisinde süzülür; istasyonlar MusicKit'ten geldiği için süzülemez.

## Güncelleme (`src/updates.rs`)
fastframe-update (v0.17.2). Slug `apple-music-re-maked`; varlık `apple-music-re-maked-v<ver>-x86_64-pc-windows-msvc.zip` + `checksums.txt` + `.sig` (Ed25519, anahtar `assets/update-public-key.hex`). `main` önce `intercept`, sonra `install_kept`. Günde bir denetim, `Shared` durumu arayüze `snapshot` ile gider. `--version` "apple-music-re-maked <ver>" yazmalı. Exe yanında `apple-music-re-maked-portable.txt` yoksa kopya kendini güncellemez.

## Winamp (`src/skin`, `src/ui/winamp.rs`)
`Skin::from_path/from_archive/builtin`; sprite tabloları Webamp'tan; 1x–4x tam sayı ölçek. Gömülü skinler ilk açılışta `skins_dir`'e kopyalanır (`install_bundled`), kullanıcının dosyası ezilmez. `Ctrl+M` pencereyi min=max boyuta sabitler.

## Discord (`src/desktop/discord.rs`)
`DEFAULT_CLIENT_ID` varsayılan uygulama; ayarlarda boşsa o kullanılır. Etkinlik türü Listening, kapak yalnızca http(s).

## Menüler
`track_menu.rs` (LCD "···": kitaplığa ekle, favori, paylaş...) ve `app_menu.rs` (kenar çubuğu "···": oynatma, ses, pencere, yardım). İkisi `row_w`/`sep_w`/`frame` yardımcılarını paylaşır.
