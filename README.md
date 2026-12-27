# RustiPlay

RustiPlay is a fast, dark-themed app for Windows that opens many file types in one place.

It is a desktop app built with Tauri (Rust + web UI).

## What it can open

- **PDF** files (built-in PDF.js viewer)
- **Word** documents (`.docx`), **Excel** sheets (`.xlsx`), **CSV** and **text** files
- **Photos** (PNG, JPG, GIF, WebP, BMP, SVG and more)
- **Video and audio** files, with a built-in player and Next / Previous media buttons
- **YouTube** links and videos (powered by yt-dlp and ffmpeg)

RustiPlay can also set itself as the default app for the file types it supports.
A small prompt on the first start asks you to do this.

## Download

Get the latest setup from the [Releases page](../../releases/latest):

1. Download **RustiPlay Setup.exe**.
2. Run it. No other tool is needed on the PC; the setup carries everything.
3. Start RustiPlay from the Start menu or the desktop shortcut.

To remove RustiPlay, run `uninstall.exe` in the install folder
(`%LOCALAPPDATA%\Programs\RustiPlay`).

## Build from source

You need Windows, Rust (stable MSVC toolchain) and PowerShell.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File installer\build-installer.ps1
```

The script:

1. Builds the app (`Cargo.toml`, code in `src/` and `ui/`).
2. Builds the setup app (`installer/`).
3. Downloads the tools that ship inside the setup (yt-dlp, ffmpeg, QuickJS) into `installer/vendor/` if they are missing.
4. Packs everything into `dist\RustiPlay-Setup-1.0.0.exe`.

To run the app during development without the setup:

```powershell
cargo run --release
```

## Project layout

| Path | What it is |
| --- | --- |
| `src/` | Rust backend: window, file info, PDF/DOCX/XLSX/CSV conversion, media, YouTube, file associations |
| `ui/` | Web UI: HTML, CSS, JS, bundled PDF.js and Inter font |
| `installer/` | Setup and uninstaller app, plus `build-installer.ps1` |
| `icons/` | App icons |
| `capabilities/`, `tauri.conf.json` | Tauri config |

## License

MIT. See [LICENSE](LICENSE).

## Credits

RustiPlay bundles or uses these open-source tools:

- [yt-dlp](https://github.com/yt-dlp/yt-dlp) - YouTube and video downloads
- [ffmpeg](https://ffmpeg.org/) (static build from [eugeneware/ffmpeg-static](https://github.com/eugeneware/ffmpeg-static)) - media conversion
- [QuickJS](https://github.com/quickjs-ng/quickjs) - JavaScript runtime used by yt-dlp
- [PDF.js](https://mozilla.github.io/pdf.js/) - PDF rendering
- [Inter](https://rsms.me/inter/) - UI font
- [PS-SFTA](https://github.com/DanysysTeam/PS-SFTA) and [UserChoiceLatestHash](https://github.com/cssxn/UserChoiceLatestHash) - default app handling
