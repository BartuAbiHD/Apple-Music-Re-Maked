# Apple Music Re-Maked — ajan rehberi

Kurallar için önce `CONTRIBUTING.md`'ye bak; bu dosya kodlayan ajanlar için ek kısıtlar içerir.

## Ürün sınırları

- Küçük, yerel bir Windows Apple Music istemcisi olarak kalsın. Telemetri, barındırılan arka uç ya da DRM'yi aşan yol ekleme.
- Görsel hedef Windows Apple Music uygulamasıdır; renkler, boşluklar ve ikonlar buna göre ayarlanır.
- Görev dışına taşma, genel yeniden düzenleme yapma, mevcut kullanıcı davranışını bozma.

## Mimari

- `src/ui/` çizer ve `UiAction` üretir; `src/app.rs` içinde `process_actions` uygular.
- Ağ ve oynatma işi Tokio çalışma zamanında ya da `src/audio/` içinde yapılır, arayüz iş parçacığında bloklama yapma.
- MusicKit köprüsü (`src/bridge/`) ayrı bir süreçtir; protokol `HostToBridge` / `BridgeToHost` mesajlarıyla genişletilir.
- Platforma özel kod `cfg` bloklarının arkasında kalır.
- Dışarıdan gelen veri (arama, Ana Sayfa, kitaplık, koleksiyon) `src/blocklist.rs` süzgecinden geçmeden duruma yazılmaz.

## Metinler ve çeviri

- Kullanıcıya görünen metin `crate::i18n::t("English")` ile yazılır; Türkçesi `src/i18n.rs` tablosuna eklenir.
- Kaynak metinler İngilizcedir.

## Doğrulama

- Değişiklikten sonra `cargo check` ve `cargo test` çalıştır. Uygulama çalışıyorsa `cargo build` başarısız olur; kullanıcıdan kapatmasını iste.
- Görsel değişikliği doğrulamadıysan bunu açıkça söyle.
- Gizli bilgi (token, `.p8`, kimlik bilgisi) yazdırma ya da kaydetme.
