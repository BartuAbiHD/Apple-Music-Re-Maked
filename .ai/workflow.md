# İş akışı

## Komutlar

```powershell
cargo check
cargo test --lib
cargo test
cargo clippy --all-targets
cargo run
.\packaging\windows\build-windows.ps1 -SigningKey "$HOME\.apple-music-re-maked-update-signing-key.pem"
```

## Sık hatalar

- **"failed to remove apple-music-re-maked.exe / Access is denied":** uygulama açık. `cargo check` ve `cargo test --lib` çalışır; `cargo build/run` için kullanıcıdan kapatmasını iste.
- **İlk derleme çok uzun:** `crt-static` ve bağımlılıklar için; sonrakiler hızlı. Dev profilinde bağımlılıklar `opt-level = 3` (egui/görüntü yoksa kullanılamayacak kadar yavaş).
- **zip 9.x:** `f.name()` `Result` döner.
- **egui 0.36:** `ctx.data_mut` kolunda `insert_temp` değer döndürür; kolları blok içine al.
- **Python düzenlemesi sessizce başarısız olabilir:** değiştirdikten sonra `grep` ile doğrula.

## Sürüm

`Cargo.toml` sürümü, `v<ver>` etiketi ve `packaging/release-notes/v<ver>.md` aynı olmalı. Etiket gönderilince `release.yml` imzalı paketi yayımlar (`UPDATE_SIGNING_KEY` sırrı gerekir). `CHANGELOG.md`'yi güncelle.

## Raporlama

Görsel veya çalışma zamanı davranışını görmediysen "derlendi, görmedim" de; doğrulanmamış şeyi doğrulanmış gibi anlatma.
