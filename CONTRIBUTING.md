# Katkıda bulunma

Apple Music Re-Maked, Windows Apple Music uygulamasını birebir taklit etmeyi hedefleyen küçük, yerel bir Rust istemcisidir.

## Ürün sınırları

- Küçük ve yerel kalır: tarayıcı motoru yok (MusicKit için gizli WebView2 köprüsü dışında), telemetri yok, barındırılan bir arka uç yok.
- DRM'li içerik yalnızca Apple'ın MusicKit JS'i üzerinden çalınır. DRM'yi aşmaya ya da sesi başka kaynaktan almaya çalışan değişiklikler kabul edilmez.
- Görünüm hedefi Windows Apple Music uygulamasıdır. Yeni bir ekran eklerken önce orijinalinin nasıl göründüğüne bak.

## Geliştirme

```powershell
cargo run
cargo test
cargo clippy --all-targets
```

Uygulama açıkken `cargo build` "Access is denied" verir; önce kapat.

## Kod kuralları

- `src/ui/` ekranları çizer ve `UiAction` üretir. Durum değişikliği `App::process_actions` içinde, çizimden sonra yapılır.
- Ağ ve disk işleri Tokio çalışma zamanında yapılır, arayüz iş parçacığında asla beklemez.
- Kullanıcıya görünen her metin `crate::i18n::t("English text")` ile yazılır ve çevirisi `src/i18n.rs` tablosuna eklenir. API'den gelen metinler için `crate::i18n::dynamic` kullanılır.
- İkonlar `assets/icons` altındaki Lucide SVG'leridir (beyaz, boyanabilir) ya da `src/ui/icons.rs` içinde çizilir.
- Gizli bilgi (token, `.p8`, `media-user-token`) asla depoya girmez.
- Yeni bir ayar eklemeden önce bir issue açıp tartış; iyi bir varsayılan çoğu zaman daha iyidir.

## Pull request

Küçük ve tek amaçlı tut. Yaptığın değişikliği ve nasıl denediğini açıkla; ekran görüntüsü varsa PR açıklamasına koy, depoya ekleme. Testler geçmeli.
