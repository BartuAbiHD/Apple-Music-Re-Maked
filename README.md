# Apple Music Re-Maked

**English** · [Türkçe](README-TR.md)

A native Apple Music client for Windows, written in Rust, that looks and behaves like the Windows Apple Music app. The interface is drawn with egui; DRM-protected playback goes through a MusicKit JS v3 bridge inside a hidden WebView2.

## Download

Get the [latest release](https://github.com/BartuAbiHD/Apple-Music-Re-Maked/releases/latest):

- **Setup** (`-setup.exe`): installs for the current user, no administrator rights needed. Updates itself silently.
- **Portable** (`.zip`): unzip anywhere and run `apple-music-re-maked.exe`. Keep `apple-music-re-maked-portable.txt` next to it so it can update itself.

You need Windows 10/11, the WebView2 Runtime (already part of Windows 11) and an active Apple Music subscription.

## Features

- Apple Music style sidebar, top bar, Home page and large "Top Picks" cards
- Apple ID sign-in, library, playlists, search, lyrics and play queue
- Favorites, the "···" track menu, the sidebar menu and keyboard shortcuts
- Winamp 2 mini player (`Ctrl+M`) with skin support and five bundled skins
- Playback of local files (ALAC, AAC, FLAC, MP3) with a 10-band equalizer
- Discord Rich Presence
- Tray menu with playback controls and restart
- Turkish and English interface
- Artist blocklist
- Automatic updates from signed releases

## Building from source

Requires Rust 1.95 or newer.

```powershell
cargo run
```

For a release build, run `build.bat`. Building the release packages is described in [PACKAGING.md](PACKAGING.md).

## Documentation

The documents below are written in Turkish.

- [Getting started](docs/getting-started.md) · [Using the app](docs/using.md) · [Winamp](docs/winamp.md) · [Settings](docs/settings.md)
- [Architecture](docs/architecture.md) · [Troubleshooting](docs/troubleshooting.md)
- [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Changelog](CHANGELOG.md)

## Disclaimer

This is an independent fan project and is not affiliated with Apple Inc. "Apple Music" and related names belong to Apple Inc.

## License

[AGPL-3.0](LICENSE)
