# Kurallar

## Kod

- Rust 2024, rust-version 1.95. `cargo clippy` temiz olmalı.
- Arayüz iş parçacığında bloklama yapma; ağ/disk işi Tokio'da ya da ayrı thread'de.
- Durumu çizim sırasında değiştirme; `UiAction` üret.
- `egui::Id` dizgeleri `apple_music_` ile başlar; bunları ve `SERVICE_NAME`, `ProjectDirs` değerlerini değiştirme; değiştirirsen eski klasör/anahtarlık kaydını taşıyan göçü de ekle (kayıtlı ayar/oturum kaybolur).
- Ürün adı ve iç kimlik: "Apple Music Re-Maked" / `apple-music-re-maked`.

## Metin

- Görünen her metin `crate::i18n::t("English")`; Türkçesi `src/i18n.rs` tablosunda. API'den gelen başlıklar `i18n::dynamic`.
- Kaynak metin İngilizce. Aynı İngilizce anahtar iki farklı Türkçe istiyorsa ayrı anahtar kullan.

## İkon ve varlıklar

- SVG'ler `assets/icons/` altında, `#ffffff` çizimli (boyanabilir), `currentColor` yok. Lisans: Lucide ISC.
- Font: `assets/fonts/NotoEmoji.ttf` yedek yüz olarak.
- Skinler `assets/skins/*.wsz`; yeni skin eklenirse `src/skin/mod.rs` içindeki `BUNDLED` listesine yaz.

## Testler

- Birim testleri modül içinde; gömülü varlık kontrolleri `tests/assets.rs`.
- Yeni davranış (süzgeç, çeviri, ayrıştırıcı) için test ekle.
