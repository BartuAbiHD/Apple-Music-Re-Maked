# Mimari

```
src/
  main.rs          ikili dosya: pencere, --musickit-bridge alt süreci
  app.rs           ana uygulama durumu, olaylar ve UiAction işleyicileri
  api/             Apple Music REST istemcisi (api.music.apple.com/v1)
  audio/           oynatma koordinatörü, yerel ses motoru, ekolayzır
  bridge/          gizli WebView2 + MusicKit JS v3 köprüsü
  desktop/         medya tuşları (SMTC), tepsi, Discord Rich Presence
  skin/            Winamp 2 skin çözümleyici ve sprite tabloları
  ui/              egui ekranları (sidebar, topbar, home, ayarlar, winamp...)
  blocklist.rs     engellenen sanatçı süzgeci
  i18n.rs          İngilizce → Türkçe çeviri tablosu
```

## MusicKit köprüsü

Apple'ın DRM'li akışı yalnızca MusicKit JS ile çözülebildiği için uygulama kendini `--musickit-bridge` argümanıyla ikinci kez başlatır. Bu alt süreç gizli bir WebView2 penceresi açar ve ana süreçle yerel bir WebSocket üzerinden `HostToBridge` / `BridgeToHost` mesajlarıyla konuşur. Ana süreç arayüzü, kuyruğu ve yerel sesi yönetir; şarkı çözme ve çalma köprüdedir.

## Arayüz akışı

Her kare, ekranlar `UiAction` listesi üretir; `App::process_actions` bu listeyi tek noktada işler. Ağ çağrıları Tokio çalışma zamanında yapılır ve sonuçlar `BackendEvent` olarak ana iş parçacığına döner. Gelen veri `blocklist` süzgecinden geçtikten sonra durumda saklanır.

## Testler

```powershell
cargo test
```

`tests/assets.rs` gömülü varlıkları (SVG ikonlar, font, skinler) doğrular; birim testleri skin, engelleme listesi, ekolayzır ve API ayrıştırıcılarını kapsar.
