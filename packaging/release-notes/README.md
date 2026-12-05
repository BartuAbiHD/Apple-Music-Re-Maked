# Sürüm notları

Her sürümün notu `vX.Y.Z.md` adıyla bu klasörde durur ve `v*` etiketi gönderildiğinde GitHub sürümünün gövdesi olarak yayımlanır (`.github/workflows/release.yml`). Dosya yoksa yayın başarısız olur.

## Biçim

1. **Tek paragraf özet.** Sürüm ne getiriyor.
2. **İndirme satırı.** `https://github.com/BartuAbiHD/Apple-Music-Re-Maked/releases/download/vX.Y.Z/apple-music-re-maked-vX.Y.Z-x86_64-pc-windows-msvc.zip`
3. **Bölümler** (sadece dolu olanlar): `## Added`, `## Changed`, `## Fixed`, `## Removed`. Her madde kalın bir kullanıcı odaklı başlıkla başlar ve ne değiştiğini bir iki cümleyle anlatır.
4. **Son satır:** `**Full changelog**: https://github.com/BartuAbiHD/Apple-Music-Re-Maked/compare/vÖNCEKİ...vX.Y.Z`

## Kurallar

- Notlar İngilizce yazılır, çünkü GitHub sürüm sayfasıdır.
- Uygulamanın içinden görünen davranışı anlat, dosya ve fonksiyon adı sayma.
- Ekran görüntüsü gerekiyorsa `packaging/release-notes/vX.Y.Z/` klasörüne koy ve notta bağla.
- Sürüm numarası `Cargo.toml` ile aynı olmalıdır.
