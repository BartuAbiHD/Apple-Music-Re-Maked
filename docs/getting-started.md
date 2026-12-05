# Başlangıç

## Gereksinimler

- Windows 10/11 ve **WebView2 Runtime** (Windows 11'de hazır gelir)
- Rust 1.95 veya üstü
- Aktif bir Apple Music aboneliği

## Derleme ve çalıştırma

```powershell
cargo run
```

İlk derleme uzun sürebilir. Bağımlılıklar `opt-level = 3` ile derlenir, çünkü optimize edilmemiş egui ve görüntü çözümleme kullanılamayacak kadar yavaştır.

> Uygulama açıkken `cargo build` "Access is denied" hatası verir. Önce uygulamayı kapat.

## İlk giriş

1. Sol alttaki **Sign in / Giriş yap** düğmesine bas.
2. Açılan WebView2 penceresinde resmî music.apple.com üzerinden Apple ID'nle giriş yap.
3. Oturum anahtarları Windows Kimlik Bilgileri Yöneticisi'nde saklanır; uygulama bir sonraki açılışta tekrar sormaz.

Gelişmiş kullanıcılar için Giriş sayfasında elle token girme ve `.p8` anahtarıyla JWT üretme seçenekleri de vardır.

## Veri konumları

Ayarlar, önbellek ve skinler `directories` kütüphanesinin verdiği kullanıcı klasörlerindedir (`Apple Music Re-Maked`). Skin klasörünü Ayarlar > Winamp bölümündeki **Skin klasörünü aç** düğmesiyle açabilirsin.
