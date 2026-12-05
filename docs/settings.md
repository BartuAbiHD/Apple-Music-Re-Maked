# Ayarlar

| Bölüm | Seçenekler |
|---|---|
| Görünüm ve mağaza | Tema (Koyu / Açık / Sistem), dil (Türkçe / English), Apple Music mağazası, tepsiye küçültme |
| Discord | Rich Presence açma/kapama. Application ID boşsa varsayılan uygulama kullanılır |
| Winamp | Boyut, skin seçimi, skin klasörü |
| Oynatma ve akış | MusicKit köprüsü durumu, akış kalitesi (256 kbps AAC / 64 kbps HE-AAC) |
| Ekolayzır | 10 bant, preamp, hazır ayarlar. Yerel dosyalar ve önizlemeler için geçerlidir |
| Yerel müzik | Taranacak klasörler (ALAC, M4A, AAC, FLAC, MP3) |
| Güncellemeler | Sürüm, otomatik güncelleme, "Şimdi denetle" ve "Yeniden başlat" |
| Önbellek | Disk önbelleği boyutu ve temizleme |

> Apple Music'ten gelen DRM'li içerik MusicKit tarafından çözülür ve ekolayzırdan geçmez.

## Dil

Arayüz metinleri `src/i18n.rs` içindeki tabloyla çevrilir. Eksik bir çeviri varsa metin İngilizce kalır; tabloya `("English", "Türkçe")` satırı eklemek yeterlidir.
