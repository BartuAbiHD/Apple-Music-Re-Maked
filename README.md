# Apple Music Re-Maked

Windows Apple Music uygulamasının görünümünü ve davranışını taklit eden, Rust ile yazılmış yerel bir Apple Music istemcisi. Arayüz egui ile çizilir; DRM'li çalma gizli bir WebView2 içindeki MusicKit JS v3 köprüsüyle yapılır.

## Özellikler

- Apple Music'e benzeyen kenar çubuğu, üst çubuk, Ana Sayfa ve büyük "Top Picks" kartları
- Apple ID ile giriş, kitaplık, çalma listeleri, arama, şarkı sözleri ve çalma sırası
- Favoriler, "···" şarkı menüsü, kenar çubuğu menüsü ve klavye kısayolları
- Discord Rich Presence
- Winamp 2 skin'leriyle mini oynatıcı (`Ctrl+M`) ve gömülü kırmızı/mavi/mor/amber/nane skinleri
- Yerel dosya çalma (ALAC, AAC, FLAC, MP3) ve 10 bantlı ekolayzır
- Türkçe ve İngilizce arayüz
- Engellenen sanatçı listesi

## Çalıştırma

```powershell
cargo run
```

Gereksinimler: Windows 10/11, WebView2 Runtime, Rust 1.95+ ve aktif bir Apple Music aboneliği. Ayrıntılar için [docs](docs/README.md).

## Belgeler

- [Başlangıç](docs/getting-started.md) · [Kullanım](docs/using.md) · [Winamp](docs/winamp.md) · [Ayarlar](docs/settings.md)
- [Mimari](docs/architecture.md) · [Sorun giderme](docs/troubleshooting.md)
- [Katkıda bulunma](CONTRIBUTING.md) · [Paketleme](PACKAGING.md)

## Not

Bu bağımsız bir hayran projesidir; Apple Inc. ile bağlantısı yoktur. "Apple Music" ve ilgili adlar Apple Inc.'e aittir.

## Lisans

[AGPL-3.0](LICENSE)
