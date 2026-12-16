# Paketleme

Proje yalnızca Windows'u hedefler; macOS, Linux, Flatpak ve benzeri paketler kapsam dışıdır.

## Sürüm numarası

`Cargo.toml` içindeki `version` alanından okunur; `v<sürüm>` etiketi bununla aynı olmalıdır.

## Güncellemeler için sürüm paketi

Uygulama kendini GitHub sürümlerinden günceller (fastframe-update, Spotifast'taki motorun aynısı). Bir sürüm şunları yayımlamalıdır:

| Dosya | İçerik |
|---|---|
| `apple-music-re-maked-v<sürüm>-x86_64-pc-windows-msvc.zip` | İçinde aynı adlı bir klasör: `apple-music-re-maked.exe`, `apple-music-re-maked-portable.txt`, `README.md`, `LICENSE`, `docs\` |
| `apple-music-re-maked-v<sürüm>-x86_64-pc-windows-msvc-setup.exe` | Kullanıcı bazlı kurulum dosyası (`packaging/windows/installer.iss`); exe'nin yanına `apple-music-re-maked-installer.txt` bırakır |
| `checksums.txt` | `sha256sum` biçimi: `<64 hane>  <dosya adı>`, zip ve setup için birer satır |
| `checksums.txt.sig` | `checksums.txt` baytlarının ham 64 baytlık Ed25519 imzası |

`apple-music-re-maked-portable.txt` (içeriği `apple-music-re-maked-portable-v1`) exe'nin yanında durmalıdır; yoksa kopya kendini güncellemez, yalnızca yeni sürümü haber verir.

Kurulum dosyasıyla kurulan kopya (`apple-music-re-maked-installer.txt`) ise yeni sürümün `-setup.exe` dosyasını indirip `/VERYSILENT` ile bulunduğu klasöre kurar. Paketi oluşturmak için Inno Setup 6 gerekir (`winget install JRSoftware.InnoSetup`).

```powershell
.\packaging\windows\build-windows.ps1 -SigningKey "$HOME\.apple-music-re-maked-update-signing-key.pem"
```

Çıktılar `dist\` altına yazılır. `v*` etiketi gönderilince `.github/workflows/release.yml` aynı işi yapıp sürümü yayımlar; bunun için `UPDATE_SIGNING_KEY` repo sırrına özel anahtarın PEM metni konmalıdır.

### Sürüm notları

`packaging/release-notes/v<sürüm>.md` dosyası sürümün gövdesi olur; biçim için `packaging/release-notes/README.md`. Dosya yoksa yayın akışı durur.

### İmza anahtarı

Genel anahtar `assets/update-public-key.hex` içindedir ve exe'ye gömülür. Özel anahtar depoda **durmaz**; yerelde `~/.apple-music-re-maked-update-signing-key.pem` olarak saklanır. Kaybolursa eski kurulumlar yeni sürümleri doğrulayamaz, bu yüzden yedekle ve kimseyle paylaşma.

### Güncelleme akışı

Günde en fazla bir kez denetler. Aynı ana sürümdeki yeni sürüm arka planda indirilir ve bir sonraki açılışta pencere açılmadan kurulur; Ayarlar > Güncellemeler'den "Yeniden başlat" hemen kurar. Kurulum başarısız olursa önceki sürüm geri yüklenir. `--version` çıktısı `apple-music-re-maked <sürüm>` olmalıdır, çünkü yardımcı program indirilen exe'yi bununla sınar.

## Derleme ayarları

- `build.rs` simgeyi (`assets/apple-music.ico`) ve sürüm bilgisini (`ProductName`, `FileDescription` = "Apple Music Re-Maked") exe'ye gömer. Görev çubuğunda tek isim görünmesi için pencere başlığı ile dosya açıklaması aynı kalmalıdır.
- Release profili `lto = "thin"`, `codegen-units = 1` ve `strip = "symbols"` kullanır.

## Gereksinimler

Hedef makinede WebView2 Runtime kurulu olmalıdır. Gömülü skinler ve fontlar exe içindedir; ek dosya gerekmez.
