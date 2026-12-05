# Apple Music görünüm uyumu

Hedef: Windows Apple Music uygulaması. Şüphede orijinalin ekran görüntüsüne bak (kullanıcı verir).

## Düzen

- Sol kenar çubuğu: üstte "Apple Music" + "···" eylem menüsü, arama kutusu, gezinme (Home, New, Radio, Library ve alt öğeler, Playlists), altta hesap.
- Üst çubuk: karıştır, önceki, oynat/duraklat, sonraki, tekrar; ortada LCD kutusu (kapak, ad, sanatçı, süre çubuğu); sağda ses, şarkı sözleri, sıra.
- Ana alan: sayfa başlığı 26 pt kalın, bölüm başlığı 13 pt kalın, kartlar.

## Kurallar

- Kartlar yuvarlak köşeli: büyük kart 10, albüm/çalma listesi 6, sanatçı tam daire. Köşeler `widgets::round_corners` ile arka plan renginde kapatılır.
- Büyük "Top Picks" kapağı karta gerilir, kırpılmaz (resmin içinde "music" yazısı olabilir); sadece oran %30'dan fazla farklıysa ortadan kırpılır. Karta ayrıca "music" yazısı ya da logo çizme.
- Vurgu rengi Apple kırmızısı (`Palette::accent`, koyu temada ~`#FA243C`).
- Menüler: koyu panel (38,38,38), 8 px köşe, 28 px satır, sağda kısayol, alt menü için ok. Bkz. `track_menu.rs`.
- İkon seti: Play/Pause/Shuffle/Repeat/Ses/Sıra/Home/Radio/Library Lucide SVG; ileri/geri, yıldız, noktalar vb. `icons.rs` içinde elle çizilir. Font glifi (□ çıkaran) kullanma.
- Ayarlar sayfası Apple'ın değil bu projenin kendi tasarımıdır: kartlar, solda soluk etiket, sağda kontrol, hap seçenekler.

## Doğrulama

Görsel değişikliği çalıştırıp görmeden "doğru" deme; yapamadıysan söyle.
