# Windows paketleme

Proje yalnızca Windows'u hedefler. Güncellemeyle uyumlu sürüm paketi üretmek için depo kökünden:

```powershell
.\packaging\windows\build-windows.ps1 -SigningKey "$HOME\.apple-music-re-maked-update-signing-key.pem"
```

`dist\` altına `apple-music-re-maked-v<sürüm>-x86_64-pc-windows-msvc.zip`, `checksums.txt` ve `checksums.txt.sig` yazılır. Ayrıntılar için `PACKAGING.md`.

Hedef makinede **WebView2 Runtime** kurulu olmalıdır (Windows 11'de hazır gelir). `apple-music-re-maked-portable.txt` exe'nin yanında kalmalıdır; kopya kendini güncellemek için onu arar.
