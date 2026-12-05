# Güvenlik

## Açık bildirme

Bir güvenlik açığı bulursan herkese açık issue açma. Depo sahibine GitHub üzerinden (`BartuAbiHD`) özel mesajla ya da Security > Report a vulnerability ile bildir.

## Gizli bilgiler

- Apple Music oturum anahtarları ve geliştirici token'ları Windows Kimlik Bilgileri Yöneticisi'nde saklanır; depoya, loglara ve sürüm notlarına yazılmaz.
- Güncelleme imzası için özel anahtar (`~/.apple-music-re-maked-update-signing-key.pem`) depoda durmaz. Genel anahtar `assets/update-public-key.hex` içindedir.
- Yanlışlıkla bir sır depoya girerse önce sırrı iptal et/yenile, sonra geçmişten temizle.

## Güncellemeler

Güncelleme paketleri yalnızca `checksums.txt` dosyasının Ed25519 imzası doğrulanırsa indirilir. İmza anahtarını değiştirmek eski kurulumların yeni sürümleri doğrulamasını engeller; yenilemeden önce `fastframe-update`'in anahtar döndürme belgesine bak.
