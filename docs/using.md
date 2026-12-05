# Kullanım

## Genel yerleşim

- **Sol kenar çubuğu:** arama, Ana Sayfa, Yeni, Radyo, Kitaplık ve çalma listeleri. Üstteki "···" düğmesi oynatma, ses ve pencere komutlarının menüsünü açar.
- **Üst çubuk:** oynatma düğmeleri, LCD şarkı kutusu (üzerine gelince süreler çıkar), ses, şarkı sözleri ve sıra.
- **Ana alan:** Ana Sayfa (büyük "Top Picks" kartları), arama sonuçları, albüm/çalma listesi/sanatçı sayfaları, Kitaplık, Yerel Dosyalar ve Ayarlar.

## Klavye kısayolları

| Kısayol | İşlev |
|---|---|
| `Space` | Oynat / Duraklat |
| `Ctrl+←` / `Ctrl+→` | Önceki / Sonraki |
| `Ctrl+↑` / `Ctrl+↓` | Sesi artır / azalt |
| `Ctrl+.` | Durdur |
| `Ctrl+K` | Arama |
| `Ctrl+L` | Şarkı sözleri paneli |
| `Ctrl+Shift+L` | Sıra paneli |
| `Ctrl+M` | Winamp mini oynatıcı |
| `Ctrl+Shift+F` | Tam ekran |
| `Ctrl+,` / `Ctrl+Shift+E` | Ayarlar / Ekolayzır |
| `F1` | Yardım |

## Şarkı menüsü

LCD kutusundaki "···" menüsü: Kitaplığa Ekle, Çalma Listesine Ekle, İstasyon Oluştur, Favori, Daha Az Öner, Apple Music'te Göster, Paylaş ve Kopyala.

## Engellenen sanatçılar

`src/blocklist.rs` içindeki `BLOCKED_ARTISTS` listesindeki sanatçılar, düetleri ve "feat." ile geçtikleri şarkı, albüm ve çalma listeleri Ana Sayfa, Arama ve Kitaplık'tan süzülür. Sana özel istasyonlar MusicKit tarafından oluşturulduğu için süzülemez.
