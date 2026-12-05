// src/i18n.rs
//! Tiny English → Turkish string table. Source strings are English; `t` returns the
//! Turkish text when that language is selected and the key itself otherwise.
use std::sync::atomic::{AtomicBool, Ordering};

static TURKISH: AtomicBool = AtomicBool::new(true);

pub fn set_language(code: &str) {
    TURKISH.store(code != "en", Ordering::Relaxed);
}

pub fn is_turkish() -> bool {
    TURKISH.load(Ordering::Relaxed)
}

pub fn t(key: &'static str) -> &'static str {
    if !is_turkish() {
        return key;
    }
    TABLE.iter().find(|(en, _)| *en == key).map_or(key, |(_, tr)| *tr)
}

const TABLE: &[(&str, &str)] = &[
    ("Settings", "Ayarlar"),
    ("Appearance, playback, Winamp mini player and equalizer", "Görünüm, oynatma, Winamp mini oynatıcı ve ekolayzır"),
    ("Appearance and store", "Görünüm ve mağaza"),
    ("Theme", "Tema"),
    ("Dark", "Koyu"),
    ("Light", "Açık"),
    ("System", "Sistem"),
    ("Store (Storefront)", "Mağaza (Storefront)"),
    ("Keep playing in the system tray when the window is closed", "Pencere kapatıldığında sistem tepsisinde çalmaya devam et"),
    ("Discord Rich Presence: show what I'm listening to on Discord", "Discord Rich Presence: dinlediğim şarkıyı Discord'da göster"),
    ("Discord application ID", "Discord uygulama ID"),
    ("Leave empty to use the default", "Boş bırakılırsa varsayılan kullanılır"),
    ("Winamp mini player (Ctrl+M)", "Winamp mini oynatıcı (Ctrl+M)"),
    ("Size", "Boyut"),
    ("Skin", "Skin"),
    ("Built-in", "Yerleşik"),
    ("Open skins folder", "Skin klasörünü aç"),
    ("Switch to mini player", "Mini oynatıcıya geç"),
    ("Playback and streaming", "Oynatma ve akış"),
    ("Status", "Durum"),
    ("Connected (WebView2 MusicKit JS v3)", "Bağlı (WebView2 MusicKit JS v3)"),
    ("Not connected", "Bağlı değil"),
    ("Restart bridge", "Köprüyü yeniden başlat"),
    ("Streaming quality", "Akış kalitesi"),
    ("10-band equalizer (local files and previews)", "10 bantlı ekolayzır (yerel dosyalar ve önizlemeler)"),
    ("Equalizer", "Ekolayzır"),
    ("Enabled", "Etkin"),
    ("Preset", "Ön ayar"),
    ("Local music folders", "Yerel müzik klasörleri"),
    ("No folders added yet.", "Henüz klasör eklenmedi."),
    ("Remove", "Kaldır"),
    ("Add folder", "Klasör ekle"),
    ("Rescan", "Yeniden tara"),
    ("Cache and shortcuts", "Önbellek ve kısayollar"),
    ("Disk cache", "Disk önbelleği"),
    ("Clear cache", "Önbelleği temizle"),
    ("Shortcuts", "Kısayollar"),
    ("Play / Pause", "Oynat / Duraklat"),
    ("Previous / Next", "Önceki / Sonraki"),
    ("Search", "Ara"),
    ("Lyrics", "Şarkı sözleri"),
    ("Mini player", "Mini oynatıcı"),
    ("Home", "Ana Sayfa"),
    ("New", "Yeni"),
    ("Radio", "Radyo"),
    ("Library", "Kitaplık"),
    ("Recently Added", "Son Eklenenler"),
    ("Artists", "Sanatçılar"),
    ("Albums", "Albümler"),
    ("Songs", "Şarkılar"),
    ("Local Files", "Yerel Dosyalar"),
    ("Playlists", "Çalma Listeleri"),
    ("All Playlists", "Tüm Çalma Listeleri"),
    ("Sign in to see playlists", "Çalma listelerini görmek için giriş yap"),
    ("Account", "Hesap"),
    ("Sign in", "Giriş yap"),
    ("Not signed in", "Giriş yapılmadı"),
    ("View Profile", "Profili Görüntüle"),
    ("View My Account", "Hesabımı Görüntüle"),
    ("Sign Out", "Çıkış Yap"),
    ("Authorize Machine", "Bilgisayarı Yetkilendir"),
    ("Deauthorize Machine", "Bilgisayarın Yetkisini Kaldır"),
    ("Notifications…", "Bildirimler…"),
    ("Wish List", "İstek Listesi"),
    ("Purchased", "Satın Alınanlar"),
    ("Redeem", "Kod Kullan"),
    ("Add to Library", "Kitaplığa Ekle"),
    ("Add to Playlist", "Çalma Listesine Ekle"),
    ("Create Station", "İstasyon Oluştur"),
    ("Unfavorite", "Favorilerden Çıkar"),
    ("Favorite", "Favorilere Ekle"),
    ("Suggest Less", "Daha Az Öner"),
    ("Show in Apple Music", "Apple Music'te Göster"),
    ("Share", "Paylaş"),
    ("Copy", "Kopyala"),
    ("No playlists", "Çalma listesi yok"),
    ("Copy Link", "Bağlantıyı Kopyala"),
    ("Share in Email", "E-postayla Paylaş"),
    ("Copy Embed Code", "Gömme Kodunu Kopyala"),
    ("Refresh", "Yenile"),
    ("Sign in with Apple ID", "Apple ID ile Giriş Yap"),
    ("Loading the Apple Music catalog...", "Apple Music kataloğu yükleniyor..."),
    ("Nothing here yet", "Henüz içerik yok"),
    ("Album", "Albüm"),
    ("Playlist", "Çalma Listesi"),
    ("Artist", "Sanatçı"),
    ("Song", "Şarkı"),
    ("Library — Songs", "Kütüphane — Şarkılar"),
    ("Library — Albums", "Kütüphane — Albümler"),
    ("Scan", "Tara"),
    ("Scanning local audio files...", "Yerel ses dosyaları taranıyor..."),
    ("Search for artists, songs, albums or playlists...", "Sanatçı, şarkı, albüm veya çalma listesi ara..."),
    ("Searching Apple Music...", "Apple Music'te aranıyor..."),
    ("Local library matches", "Yerel Kütüphane Eşleşmeleri"),
    ("Up next", "Sıradaki Parçalar"),
    ("Clear", "Temizle"),
    ("The queue is empty.", "Sıra boş."),
    ("Recently played", "Son Çalınanlar"),
    ("No lyrics found for this track.", "Bu parça için şarkı sözü bulunamadı."),
    ("Language", "Dil"),
    ("Go", "Ara"),
    ("Shuffle", "Karıştır"),
    ("Previous", "Önceki"),
    ("Pause", "Duraklat"),
    ("Play", "Oynat"),
    ("Next", "Sonraki"),
    ("Repeat", "Tekrarla"),
    ("Favourite", "Favori"),
    ("Volume", "Ses"),
    ("Queue", "Sıra"),
    ("Mute", "Sessiz"),
    ("Loading artist...", "Sanatçı bilgileri yükleniyor..."),
    ("Artist not found.", "Sanatçı bulunamadı."),
    ("Popular Songs", "Popüler Şarkılar"),
    ("Loading...", "Yükleniyor..."),
    ("Couldn't load the collection.", "Koleksiyon yüklenemedi."),
    ("LOCAL", "YEREL"),
    ("Add to Queue", "Sıraya Ekle"),
    ("Play Next", "Sonraki Olarak Çal"),
    ("Add to / Remove from Favorites", "Favorilere Ekle / Çıkar"),
    ("Full view (Ctrl+M)", "Tam Görünüm (Ctrl+M)"),
    ("Sidebar Actions", "Kenar Çubuğu İşlemleri"),
    ("Stop", "Durdur"),
    ("Go to Current Song", "Çalan Şarkıya Git"),
    ("Increase Volume", "Sesi Artır"),
    ("Decrease Volume", "Sesi Azalt"),
    ("Switch to MiniPlayer", "Mini Oynatıcıya Geç"),
    ("Full Screen Player", "Tam Ekran Oynatıcı"),
    ("Activity", "Etkinlik"),
    ("Help", "Yardım"),
    ("Updates", "Güncellemeler"),
    ("Version", "Sürüm"),
    ("Automatic updates", "Otomatik güncelleme"),
    ("Download and install updates on their own", "Güncellemeleri kendiliğinden indir ve kur"),
    ("is ready", "hazır"),
    ("Restart to update", "Güncellemek için yeniden başlat"),
    ("Downloading", "İndiriliyor"),
    ("Checking...", "Denetleniyor..."),
    ("is available", "çıktı"),
    ("Download", "İndir"),
    ("Release page", "Sürüm sayfası"),
    ("Up to date", "Güncel"),
    ("Check now", "Şimdi denetle"),
    ("Update ready", "Güncelleme hazır"),
    ("restart from Settings to install it", "kurmak için Ayarlar'dan yeniden başlat"),
    ("The update could not be installed; the previous version was restored.", "Güncelleme kurulamadı; önceki sürüm geri yüklendi."),
    ("Show Window", "Pencereyi Göster"),
    ("Next Track", "Sonraki Parça"),
    ("Previous Track", "Önceki Parça"),
    ("Quit", "Çıkış"),
];

/// Translates text that comes from the Apple Music API (shelf titles, curator lines,
/// the Favorite Songs playlist). Unknown text is returned unchanged.
pub fn dynamic(s: &str) -> String {
    if !is_turkish() {
        return s.to_string();
    }
    const EXACT: &[(&str, &str)] = &[
        ("Playlists Made for You", "Senin İçin Hazırlanan Çalma Listeleri"),
        ("Made for You", "Senin İçin"),
        ("Recently Played", "Son Çalınanlar"),
        ("Top Picks for You", "Senin İçin En İyi Seçimler"),
        ("Top Picks", "En İyi Seçimler"),
        ("Favorite Songs", "Favori Şarkılar"),
        ("Favourite Songs", "Favori Şarkılar"),
        ("Recently Added", "Son Eklenenler"),
        ("New Releases", "Yeni Çıkanlar"),
        ("New Release", "Yeni Çıkan"),
        ("Heavy Rotation", "Sık Dinlenenler"),
        ("Recommended", "Önerilenler"),
        ("Featuring", "Öne Çıkan"),
    ];
    if let Some((_, tr)) = EXACT.iter().find(|(en, _)| *en == s) {
        return (*tr).to_string();
    }
    if let Some(name) = s.strip_prefix("Apple Music for ") {
        return format!("{name} için Apple Music");
    }
    s.to_string()
}
