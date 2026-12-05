# Apple Music Rust Client (`apple-music-re-maked`) — Teknik Plan

## 1. Hedef ve Mimari Özet

`spotifast` mimarisinden ilham alan, Electron/Chromium arayüz ağırlığı olmayan, **%100 native Rust (`eframe`/`egui`) arayüzlü** ve **hibrit oynatma motorlu** bir Apple Music masaüstü istemcisi.

- **Ana süreç (UI + API + Yerel Ses):** `eframe` / `egui` (`glow` OpenGL 2D), `tokio` async runtime, `reqwest` (`rustls`), `symphonia` + `rodio` yerel ses motoru.
- **Yardımcı süreç (MusicKit DRM Köprüsü):** Aynı binary'nin `--musickit-bridge` alt modu. `tao` + `wry` (Windows'ta kurulu Edge WebView2) üzerinden `music.apple.com` / MusicKit JS v3 bağlamında çalışır; yalnızca Apple ID giriş ekranında görünür olur, oturum açıldıktan sonra gizlenir ve ana süreçle kimlik doğrulamalı `127.0.0.1` WebSocket üzerinden haberleşir. Windows Job Object ile ana süreç kapandığında otomatik sonlanır.
- **Bağımsızlık:** Harici git bağımlılığı (`fastframe`) yerine standart, kararlı `crates.io` paketleri ile sıfırdan kendi temiz çatımızı kurarız.

---

## 2. Çekirdek Teknoloji Yığını (`Cargo.toml`)

| Katman | Crate'ler | Görev |
|---|---|---|
| Arayüz | `eframe`, `egui`, `egui_extras` (`image`, `svg`) | Native Apple Music UI, koyu/açık/sistem teması, mini player |
| Async & Ağ | `tokio`, `reqwest` (`rustls-tls-native-roots`, `json`, `gzip`), `tokio-tungstenite` | Apple Music API, kapak indirme, bridge WebSocket IPC |
| DRM Oynatma Köprüsü | `tao`, `wry` (child-process `--musickit-bridge`) | Apple ID girişi + Widevine EME / MusicKit JS v3 tam parça oynatma |
| Yerel Ses & DSP | `symphonia` (alac, aac, mp4, flac, mp3, wav), `rodio`, `lofty` | Yerel müzik arşivi + 30sn katalog önizleme + 10-band EQ + limiter |
| Kimlik & Depolama | `keyring`, `directories`, `serde`, `serde_json`, `jsonwebtoken` (opsiyonel `.p8`) | Windows Credential Manager token saklama, disk önbelleği, ayarlar |
| Masaüstü | `souvlaki`, `tray-icon`, `rfd`, `windows-sys` | Windows SMTC medya tuşları, sistem tepsisi, Job Object, klasör seçici |
| Görsel | `image` (`jpeg`, `png`, `webp`) | Asenkron kapak görseli çözme, LRU + disk önbellek |

---

## 3. Dizin Yapısı

```text
h:\Belgelerim\Rust Projects\AppleMusic\
├── Cargo.toml
├── src/
│   ├── main.rs                  # CLI ayrıştırma: normal UI vs `--musickit-bridge`
│   ├── lib.rs                   # Modül dışa aktarımları
│   ├── paths.rs                 # Config, cache, state dizinleri (%APPDATA% / %LOCALAPPDATA%)
│   ├── settings.rs              # Kalıcı kullanıcı ayarları (tema, kalite, ses, kısayollar, yerel klasörler)
│   ├── credentials.rs           # Windows Credential Manager (developer JWT, media-user-token, storefront)
│   ├── model.rs                 # Ortak veri modelleri (Track, Album, Artist, Playlist, QueueItem, Lyrics)
│   ├── api/
│   │   ├── mod.rs
│   │   ├── client.rs            # Apple Music REST API v1 (`api.music.apple.com/v1`) istemcisi
│   │   ├── catalog.rs           # Arama, albüm, sanatçı, çalma listesi, listeler (charts)
│   │   ├── library.rs           # Kullanıcı kütüphanesi, çalma listeleri, son çalınanlar, favoriler
│   │   └── lyrics.rs            # Apple Music TTML zamanlı söz ayrıştırıcı + LRCLIB yedeği
│   ├── bridge/
│   │   ├── mod.rs               # Köprü süreç yaşam döngüsü, otomatik yeniden başlatma, Job Object
│   │   ├── protocol.rs          # JSON WebSocket komut/olay protokolü
│   │   ├── runner.rs            # `--musickit-bridge` child-process (`tao` + `wry` + JS köprüsü)
│   │   └── script.js            # MusicKit JS v3 / Web Player kontrol ve token yakalama betiği
│   ├── audio/
│   │   ├── mod.rs               # Birleşik PlayerCoordinator (MusicKit Bridge <-> Local Engine)
│   │   ├── local.rs             # `symphonia` + `rodio` yerel dosya ve 30sn önizleme çalıcı
│   │   ├── eq.rs                # 10-band biquad ekolayzır + yumuşak limiter
│   │   └── library_scan.rs      # Yerel klasör tarayıcı (`lofty` ile etiket + gömülü kapak okuma)
│   ├── images.rs                # Asenkron kapak yükleyici (RAM LRU + disk cache)
│   ├── desktop/
│   │   ├── mod.rs
│   │   ├── media_controls.rs    # Windows SMTC / medya tuşları (`souvlaki`)
│   │   └── tray.rs              # Sistem tepsisi menüsü (`tray-icon`)
│   ├── app.rs                   # Uygulama durumu, arka plan görev kanalları, klavye kısayolları
│   └── ui/
│       ├── mod.rs
│       ├── theme.rs             # Apple Music görsel dili (#FA243C vurgu, koyu/açık/sistem renkleri)
│       ├── topbar.rs            # Üst Apple Music çubuğu (kontroller, merkezde kapak+scrubber, ses, butonlar)
│       ├── sidebar.rs           # Sol menü (Arama, Ana Sayfa, Keşfet, Kütüphane, Yerel, Çalma Listeleri)
│       ├── home.rs              # Ana Sayfa / Öneriler / Son Çalınanlar / Listeler
│       ├── search.rs            # Anlık katalog + kütüphane + yerel dosya araması
│       ├── collection.rs        # Albüm / Çalma Listesi detay görünümü ve parça tablosu
│       ├── artist.rs            # Sanatçı sayfası (popüler parçalar, albümler, benzer sanatçılar)
│       ├── library.rs           # Şarkılar, Albümler, Sanatçılar, Yerel Dosyalar görünümleri
│       ├── lyrics.rs            # Zaman senkronlu (karaoke/satır) şarkı sözü yan paneli
│       ├── queue.rs             # Sıradaki parçalar (Up Next) ve geçmiş yan paneli
│       ├── mini_player.rs       # Kompakt Apple Music Mini Player modu (`Ctrl+M`)
│       ├── login.rs             # Giriş ekranı (WebView2 Apple ID girişi + opsiyonel token/Dev Key girişi)
│       ├── settings.rs          # Ayarlar görünümü (hesap, ses/EQ, önbellek, yerel klasörler, tema)
│       └── widgets.rs           # Yeniden kullanılabilir kartlar, satırlar, kapak çerçeveleri, ikonlar
```

---

## 4. Giriş ve Oynatma Akışı (Seçenek A)

1. **İlk açılış / Oturum:**
   - Kullanıcı **"Apple ID ile Giriş Yap"** butonuna bastığında ana süreç `--musickit-bridge --visible` köprüsünü açar.
   - Köprü penceresi `https://music.apple.com` sayfasını gösterir; kullanıcı kendi Apple ID + 2FA/Passkey ile doğrudan Apple'ın resmi sayfasından giriş yapar.
   - Köprü, aktif oturumun `media-user-token` ve web bearer token bilgilerini yakalayıp loopback WebSocket üzerinden ana sürece iletir; ana süreç bunları Windows Credential Manager'a kaydeder ve köprü penceresini gizler.
   - *Alternatif:* İleri kullanıcılar için Ayarlar/Giriş ekranında manuel token veya Apple Developer `.p8` MusicKit anahtarı girme seçeneği de bulunur.
   - *Oturumsuz kullanım:* Giriş yapmadan yerel müzik klasörü tarama + tam oynatma ve (public token ile / yerel modda) uygulama arayüzü çalışır.
2. **Katalog & Kütüphane:**
   - Tüm gezinme, arama, albüm/sanatçı/playlist çekme ve kapak görselleri doğrudan Rust `reqwest` istemcisiyle `api.music.apple.com/v1` üzerinden (hızlı, paralel ve önbellekli) yapılır.
3. **Oynatma:**
   - **Apple Music parçaları:** Ana süreç WebSocket üzerinden gizli köprüye `{ cmd: "play", id, start_ms }` gönderir; köprü MusicKit JS v3 / Web Player üzerinden Widevine DRM akışını çalar ve 250ms aralıklarla `{ state, position_ms, duration_ms, volume }` durumunu geri bildirir.
   - **Yerel dosyalar & 30sn önizlemeler:** Doğrudan Rust `symphonia` + `rodio` + 10-band EQ hattından sıfır gecikmeyle çalınır.

---

## 5. Uygulama Fazları

- **Faz 1 — İskelet, UI ve Yerel Oynatma (Çalışan İlk Sürüm):**
  - `Cargo.toml` ve modül iskeleti.
  - Apple Music temalı native `eframe`/`egui` arayüzü (üst transport bar, sol sidebar, ana görünüm, kuyruk/sözler paneli, mini player, koyu/açık tema).
  - Yerel müzik klasörü tarama (`lofty`) + `symphonia`/`rodio` oynatma + 10-band EQ + kapak önbelleği.
  - Derleme (`cargo build`) ve çalıştırma doğrulaması.
- **Faz 2 — Apple Music REST API + Kimlik Yönetimi:**
  - `keyring` tabanlı güvenli kimlik saklama.
  - `api.music.apple.com/v1` istemcisi: storefront algılama, arama, Ana Sayfa/öneriler, kütüphane (şarkılar, albümler, sanatçılar, çalma listeleri), favori/playlist işlemleri, TTML + LRCLIB zamanlı şarkı sözleri.
- **Faz 3 — Gizli WebView2 / MusicKit DRM Köprüsü:**
  - `--musickit-bridge` child-process (`tao` + `wry`), Windows Job Object yönetimi.
  - Görünür Apple ID giriş penceresi → otomatik token yakalama → gizli arka plan oynatma moduna geçiş.
  - Loopback WebSocket protokolü, otomatik yeniden başlatma, oynatma durumu/seek/ses/kuyruk senkronizasyonu.
- **Faz 4 — Masaüstü Entegrasyonu ve Cilalama:**
  - Windows SMTC medya tuşları (`souvlaki`), sistem tepsisi (`tray-icon`), klavye kısayolları, disk önbellek yönetimi, hata/yeniden deneme banner'ları ve testler.
