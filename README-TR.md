# Apple Music Re-Maked

[English](README.md) · **Türkçe**

Windows Apple Music uygulamasının görünümünü ve davranışını taklit eden, Rust ile yazılmış yerel bir Apple Music istemcisi. Arayüz egui ile çizilir; DRM'li çalma gizli bir WebView2 içindeki MusicKit JS v3 köprüsüyle yapılır.

## İndirme

[Son sürümü](https://github.com/BartuAbiHD/Apple-Music-Re-Maked/releases/latest) indir:

- **Kurulum** (`-setup.exe`): yönetici izni istemeden kullanıcı hesabına kurar. Kendini sessizce günceller.
- **Portatif** (`.zip`): istediğin yere çıkart ve `apple-music-re-maked.exe` dosyasını çalıştır. Kendini güncelleyebilmesi için `apple-music-re-maked-portable.txt` yanında kalmalı.

Gereksinimler: Windows 10/11, WebView2 Runtime (Windows 11'de hazır gelir) ve aktif bir Apple Music aboneliği.

## Özellikler

- Apple Music'e benzeyen kenar çubuğu, üst çubuk, Ana Sayfa ve büyük "Top Picks" kartları
- Apple ID ile giriş, kitaplık, çalma listeleri, arama, şarkı sözleri ve çalma sırası
- Favoriler, "···" şarkı menüsü, kenar çubuğu menüsü ve klavye kısayolları
- Skin destekli ve beş gömülü skinli Winamp 2 mini oynatıcı (`Ctrl+M`)
- Yerel dosya çalma (ALAC, AAC, FLAC, MP3) ve 10 bantlı ekolayzır
- Discord Rich Presence
- Oynatma komutları ve yeniden başlatma içeren sistem tepsisi menüsü
- Türkçe ve İngilizce arayüz
- Engellenen sanatçı listesi
- İmzalı sürümlerden otomatik güncelleme

## Kaynaktan derleme

Rust 1.95 veya üstü gerekir.

```powershell
cargo run
```

Sürüm derlemesi için `build.bat` dosyasını çalıştır. Sürüm paketlerinin nasıl hazırlandığı [PACKAGING.md](PACKAGING.md) içindedir.

## Belgeler

- [Başlangıç](docs/getting-started.md) · [Kullanım](docs/using.md) · [Winamp](docs/winamp.md) · [Ayarlar](docs/settings.md)
- [Mimari](docs/architecture.md) · [Sorun giderme](docs/troubleshooting.md)
- [Katkıda bulunma](CONTRIBUTING.md) · [Güvenlik](SECURITY.md) · [Değişiklik günlüğü](CHANGELOG.md)

## Not

Bu bağımsız bir hayran projesidir; Apple Inc. ile bağlantısı yoktur. "Apple Music" ve ilgili adlar Apple Inc.'e aittir.

## Lisans

[AGPL-3.0](LICENSE)
