# Değişiklik günlüğü

Biçim [Keep a Changelog](https://keepachangelog.com/) ilkelerine, sürümleme [SemVer](https://semver.org/)'e dayanır. GitHub sürüm notları için `packaging/release-notes/` klasörüne bak.

## [Yayımlanmamış]

## [0.1.2]

### Düzeltildi
- Ekranda görünen şarkı ile çalan şarkının farklı olabilmesi (şarkı sonunda iki kez ileri geçme).
- Favori Şarkılar listesi: yıldızlar dolu görünür, aynı şarkı bir kez listelenir, favoriden çıkarılan şarkı anında kaybolur, başlık Türkçeye çevrilir.

## [0.1.1]

### Eklendi
- Sürüm derlemesi için `build.bat`.
- Windows kurulum dosyası (`-setup.exe`); kurulu kopya yeni sürümü sessiz kurulumla yükler.
- Sistem tepsisi menüsüne "Yeniden Başlat".
- Winamp mini oynatıcıda KBPS ve KHZ değerleri (akışta seçilen kalite ve 44 kHz, yerel dosyada dosyanın kendi değerleri).

### Değişti
- `Cargo.toml` ve README lisans bilgisi `LICENSE` ile uyumlu olarak AGPL-3.0 yapıldı.
- Güncelleme imza anahtarı değişti. 0.1.0 kurulu olanlar 0.1.1'i bir kez elle indirmelidir.

## [0.1.0]

### Eklendi
- Windows Apple Music uygulamasını taklit eden arayüz: kenar çubuğu, üst çubuk, LCD şarkı kutusu, Ana Sayfa ve büyük "Top Picks" kartları, yuvarlak kapak resimleri.
- Apple ID ile giriş, MusicKit JS v3 (gizli WebView2 köprüsü) ile çalma, kitaplık, çalma listeleri, arama, şarkı sözleri ve sıra.
- Favoriler, "···" şarkı menüsü ve kenar çubuğu eylem menüsü, klavye kısayolları.
- Discord Rich Presence.
- Winamp 2 skin'li mini oynatıcı (`Ctrl+M`), 1x–4x boyut, beş gömülü skin.
- Yerel dosya çalma ve 10 bantlı ekolayzır.
- Türkçe ve İngilizce arayüz (`src/i18n.rs`).
- Sanatçı engelleme listesi (`src/blocklist.rs`).
- İmzalı sürümlerden otomatik güncelleme (`src/updates.rs`).
- Lucide SVG ikonlar ve gömülü Noto Emoji fontu.

### Değişti
- Ayarlar sayfası yeniden tasarlandı (kartlar, hap seçenekler, ekolayzır sütunları).
- Uygulama adı "Apple Music Re-Maked" oldu; görev çubuğunda tek isim görünür.

### Düzeltildi
- Favori yıldızı, anında çalma, kapak yükleme ve kaydırma performansı.
- `Ctrl+M` mini oynatıcı pencere boyutu.

[Yayımlanmamış]: https://github.com/BartuAbiHD/Apple-Music-Re-Maked/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/BartuAbiHD/Apple-Music-Re-Maked/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/BartuAbiHD/Apple-Music-Re-Maked/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/BartuAbiHD/Apple-Music-Re-Maked/releases/tag/v0.1.0
