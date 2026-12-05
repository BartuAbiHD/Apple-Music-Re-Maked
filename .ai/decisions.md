# Kararlar

- **egui + MusicKit köprüsü.** Apple'ın DRM'li akışı yalnızca MusicKit JS ile çözülür; bu yüzden gizli WebView2 alt süreci var. Tarayıcı motoru başka hiçbir yerde kullanılmaz.
- **Elle çizilmiş + Lucide ikonlar.** Yazı tipi glifleri sistemde yoksa kutu çıkardı. Apple'a özgü şekiller (çift üçgen, yıldız) elle çizilir; genel ikonlar SVG.
- **Kendi i18n tablosu.** `.po` + gettext yerine küçük bir İngilizce→Türkçe tablo: ucuz, bağımlılıksız; tabloda olmayan metin İngilizce kalır.
- **fastframe-update.** Spotifast'ta kanıtlanmış motor (imza, geri alma, yardımcı süreç); kendi güncelleyicimizi yazmak yerine kullanıldı.
- **Yalnızca Windows.** macOS/Linux paketleme, Flatpak, Cast, Soloist gibi Spotifast parçaları bilerek alınmadı.
- **Engelleme istemci tarafında.** Apple API'sini değiştiremediğimiz için gelen veri süzülür; sana özel istasyonlar süzülemez.
- **Özel anahtar depoda değil.** İmza anahtarı yerelde ve GitHub sırrında durur; genel anahtar exe'ye gömülü.
- **Ayarlar sayfası kendi tasarımı.** Apple Music'in ayar sayfası pencere içi değil; bu sayfa okunabilirlik için kartlarla yeniden tasarlandı.
