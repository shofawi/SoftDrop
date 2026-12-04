# SoftDrop

SoftDrop moves files and clipboard notes between devices on the same local network. You only need to install it on one device. Everyone else on the same Wi-Fi, hotspot, USB tethering link, or Ethernet network can join from a browser by scanning a QR code or typing a 6-digit PIN.

Everything stays on your local network. There is no cloud server, no account to sign into, and no compression applied to photos or videos.

## Features

- Run Host mode on a phone or computer so other devices can upload and download files in both directions from any browser.
- Share links, code snippets, or short notes through a live clipboard, and paste screenshots directly with `Ctrl+V`.
- Upload large files in parallel chunks with automatic retries and resume if Wi-Fi drops. Desktop downloads split files of 8 MB or larger into parallel HTTP Range streams.
- Stream video and audio previews directly in the app without waiting for a full download, and preview images, PDFs, and text files.
- On Android, export installed apps as `.apk` or split `.apks` bundles with their icons, save downloads to internal storage or an SD card through Android SAF, share files or links straight from other apps into SoftDrop, and keep background transfers running with a foreground service.
- On desktop, pick a whole folder to send as a `.zip` archive, or run the standalone `softdrop` CLI binary on Linux, macOS, or Windows.
- Native apps scan the local network over UDP port `5332` so nearby SoftDrop hosts show up automatically.
- Switch between English (`EN`) and Bahasa Indonesia (`ID`), with light and dark themes.

## Build from source

### Standalone CLI

```bash
cargo build --release
./target/release/softdrop --port 5331
```

Open the printed URL or scan the QR code from another device on the same network.

### Desktop app

```bash
npm install
npx tauri build
```

### Android APK (ARM64)

```bash
npx tauri android build --apk --target aarch64
```

## Releases

Pushing a version tag (`v*`) runs `.github/workflows/release.yml` on GitHub Actions and publishes installers for Windows (NSIS `.exe`, `.msi`, and `softdrop-windows-x64.exe`), Linux (`.deb`, `.AppImage`, and `softdrop-linux-x64`), and Android (ARM64 `.apk`).

## Credits

SoftDrop is built on open-source projects that do the heavy lifting underneath:

- [Tauri](https://tauri.app/) for packaging the desktop and Android apps from a single Rust and web codebase
- [Axum](https://github.com/tokio-rs/axum) and [Tokio](https://tokio.rs/) for the local HTTP, streaming, and WebSocket server

## License

GNU General Public License v3.0 ([LICENSE](LICENSE)). Created by [shofawi](https://github.com/shofawi/SoftDrop).
