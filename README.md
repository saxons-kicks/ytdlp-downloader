<div align="center">

# PulseDL

### Transparent Desktop Media Studio powered by `yt-dlp`, `FFmpeg`, and `Tauri v2`

[![Release](https://img.shields.io/github/v/release/saxons-kicks/ytdlp-downloader?style=for-the-badge&color=06b6d4)](https://github.com/saxons-kicks/ytdlp-downloader/releases/latest)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-6366f1?style=for-the-badge&logo=tauri&logoColor=white)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-Core-f97316?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![TypeScript](https://img.shields.io/badge/TypeScript-Vite-3178c6?style=for-the-badge&logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![Platforms](https://img.shields.io/badge/OS-Windows%20%7C%20Linux%20%7C%20macOS-22c55e?style=for-the-badge)](#quick-start)

<p>
  <strong>🇺🇸 English</strong> &nbsp;•&nbsp;
  <a href="./README.pt-BR.md">🇧🇷 Português (Brasil)</a>
</p>

<p>
  <a href="https://github.com/saxons-kicks/ytdlp-downloader/releases/latest"><strong>⬇️ Download Latest Release</strong></a> &nbsp;·&nbsp;
  <a href="#features">Features</a> &nbsp;·&nbsp;
  <a href="#smart-presets">Smart Presets</a> &nbsp;·&nbsp;
  <a href="#architecture">Architecture</a> &nbsp;·&nbsp;
  <a href="#development--testing">Development</a> &nbsp;·&nbsp;
  <a href="./CHANGELOG.md">Changelog</a>
</p>

</div>

---

## Why PulseDL?

Most `yt-dlp` wrappers either hide everything behind a black box or force you to memorize dozens of CLI flags. **PulseDL** combines a lean, native **Tauri v2** desktop studio (~8 MB standalone release binary) with **full transparency**:

- **Zero black-box magic:** open **Command X-Ray** before downloading or toggle the **Live Log Drawer (`Ctrl+L`)** at any time to see the exact `yt-dlp` / `FFmpeg` commands and output in real time.
- **Built for real workflows:** 1-click presets for WhatsApp, Premiere/DaVinci editing, Music/Car audio, and 4K Archival masters — plus your own saved custom presets.
- **Native YouTube EJS readiness:** automatically passes `--remote-components ejs:github` and detects local JS runtimes (`Deno` / `Node` / `Bun`) via `--js-runtimes` to solve modern YouTube JS challenges and avoid `HTTP 403 Forbidden`.
- **Truly bilingual:** switch between **English** and **Português (Brasil)** in 1 click directly inside the app (`EN / PT`) and in the docs.
- **Still ships the classic CLI:** includes the hardened cross-platform polyglot launcher (`downloader.cmd` for Windows Batch & Linux/macOS Bash) for headless or terminal-only workflows.

---

## Quick Start

### Option 1 — Portable Desktop Release (Windows x64)
1. Download `PulseDL-v2.1.1-windows-x64-portable.zip` (or standalone `PulseDL.exe`) from [**GitHub Releases**](https://github.com/saxons-kicks/ytdlp-downloader/releases/latest).
2. Extract and run `PulseDL.exe`.
3. Open **Doctor & Deps** if you want 1-click installation/update of `yt-dlp` and `FFmpeg`.

### Option 2 — Build from Source (Windows / Linux / macOS)
```bash
git clone https://github.com/saxons-kicks/ytdlp-downloader.git
cd ytdlp-downloader
npm install
npm run tauri dev
```

### Option 3 — Legacy Polyglot CLI (`downloader.cmd`)
- **Windows:** double-click `downloader.cmd` or run `cmd /c downloader.cmd`.
- **Linux / macOS:** run `bash downloader.cmd` (its polyglot trampoline strips `\r` automatically at runtime).

---

## Features

| Area | Capabilities |
| :--- | :--- |
| **Download Studio** | Link-first input, clipboard URL detection, drag-and-drop URLs or `.txt` batch lists, CLI URL launch (`PulseDL.exe <url>`), multi-platform badges (YouTube, Instagram, TikTok, X, Twitch, SoundCloud, Vimeo, Reddit & more) |
| **Preview & Inspector** | Fast metadata probe (`--flat-playlist --playlist-end 25`), thumbnail, duration, **Real Stream Inspector** (`format_id`, codecs, FPS, size), 1-click **Thumbnail JPG Only**, interactive **Chapter Timeline** |
| **Clipping & GIFs** | Time-range downloads (`--download-sections`) with `+15s / +30s / +60s` quick buttons, `--split-chapters`, and palette-optimized GIF export via FFmpeg |
| **Persistent Queue** | Survives restarts (`queue.json`), individual & global **Pause / Resume (`--continue`)**, **Retry Failed**, status filters, and full Windows process-tree kill on cancel (`yt-dlp` + `ffmpeg`) |
| **Local FFmpeg Studio** | Transform local files offline: WhatsApp/Discord H.264 compression, Audio extraction (`MP3/M4A/OPUS/FLAC/WAV`), Trim clip, Palette GIF export, and lossless instant MP4 remux (`-c copy`) |
| **Automation & Safety** | Opt-in **Clipboard Radar** (detect or auto-queue), Browser Cookies (`Chrome/Edge/Firefox/Brave/Opera/Vivaldi`), granular SponsorBlock categories, external `.srt` subtitles, `--limit-rate`, HTTP/SOCKS5 `--proxy`, filename templates & Platform/Channel subfolders |
| **Safe Cleanup & History** | Searchable History with **Stats Dashboard**, Safe Cleanup preview (including broken `.part`, `.ytdl`, and orphan `.f401.mp4` fragments) moving files to the **OS Recycle Bin / Trash** with path-traversal protection |
| **Desktop Polish** | Responsive layout down to `640×480`, **3 Themes** (*Dark*, *Midnight OLED*, *Light*), **EN / PT-BR** live language switch, System Tray (`closeToTray`), completion chime, **JSON Backup/Restore**, and Live Log filtering |

---

## Smart Presets

| Preset | Output | Best For | Key Flags / Post-Processing |
| :--- | :--- | :--- | :--- |
| **WhatsApp / Mobile** | MP4 (`H.264 + AAC`, `<= 720p`) | Sharing on phones, WhatsApp, Telegram | Compatible MP4 container, embedded metadata & JPG cover |
| **Video Editing** | MP4 (`H.264 + AAC`, `<= 1080p`) | Premiere Pro, DaVinci Resolve, CapCut | Avoids AV1/Opus incompatibilities in NLE timelines |
| **Music / Podcast / Car** | MP3 (V0 best) | Car stereos, music libraries, podcasts | Square cropped JPG cover art, ID3 tags, chapters, `-af loudnorm` |
| **Archival Master (4K)** | MKV (Original Max) | Preserving full 4K/AV1/VP9 quality | Original streams, embedded subtitles, cover, `--download-archive` dedup |
| **Custom + User Presets** | Any | Power users & custom workflows | Full container/resolution/audio control + save your own 1-click preset cards |

---

## Architecture

PulseDL cleanly separates its pure, unit-tested **Rust core** from the **Tauri v2 IPC layer** and the zero-framework **TypeScript + Vite** desktop UI:

```mermaid
flowchart LR
    UI["Frontend UI (TypeScript + Vite)\n7 Views · i18n EN/PT-BR · Live Log"]
    IPC["Tauri v2 IPC & Desktop Shell\nSystem Tray · Radar · Native Dialogs · Backup"]
    Core["Decoupled Rust Core (src-tauri/src/core)\nurl · presets · args · config · probe · queue · media_tools · cleanup · doctor"]
    Tools["External Media Engines\nyt-dlp (+ EJS/Node/Deno) · FFmpeg / FFprobe"]
    Storage["OS App-Data\nconfig.json · queue.json · history.json · download-archive.txt"]

    UI <-->|"invoke() & events"| IPC
    IPC --> Core
    Core --> Tools
    Core <--> Storage
```

<details>
<summary><strong>Explore repository structure</strong></summary>

```text
ytdlp-downloader/
├── src/
│   ├── main.ts                 # 7 responsive views, incremental DOM updates, Live Log, modals
│   ├── i18n.ts                 # Full EN / PT-BR translation dictionary
│   ├── i18n.test.ts            # Automated 100% EN/PT-BR key-parity tests
│   ├── api.ts / types.ts       # Strongly typed Tauri v2 IPC contracts
│   ├── utils.ts / utils.test.ts# Formatting, XSS escaping, timestamp/range validators
│   └── styles.css              # Dark / Midnight / Light themes & responsive layout
├── src-tauri/
│   ├── Cargo.toml              # Release profile: opt-level=3, thin LTO, strip
│   ├── tauri.conf.json         # Tauri v2 window, bundle & strict CSP configuration
│   └── src/
│       ├── main.rs / lib.rs    # IPC commands, tray icon, closeToTray, Clipboard Radar
│       └── core/
│           ├── args.rs         # Zero-shell-injection yt-dlp/FFmpeg arg builder & progress parser
│           ├── cleanup.rs      # Safe scanner + OS Trash + verbatim path & traversal guards
│           ├── config.rs       # Persistent OS app-data settings & sanitization
│           ├── deps.rs         # Cross-platform yt-dlp & FFmpeg resolver/installer
│           ├── doctor.rs       # Tool versions, JS runtime, permissions & disk space checks
│           ├── errors.rs       # Actionable diagnostics (403/EJS, cookies, FFmpeg, network)
│           ├── history.rs      # Persistent JSON download history
│           ├── media_tools.rs  # Local FFmpeg Studio (5 operations + real FFmpeg E2E test)
│           ├── presets.rs      # Built-in presets, filename templates & folder organization
│           ├── probe.rs        # Metadata, chapters & real stream inspector
│           ├── queue.rs        # Async Tokio queue with pause/resume & tree-kill cancel
│           ├── queue_store.rs  # Persistent queue snapshot (`queue.json`)
│           └── url.rs          # Multi-platform URL & playlist detector + batch extractor
├── downloader.cmd              # Hardened legacy polyglot CLI (Windows Batch + Bash)
├── README.md                   # English documentation (default)
├── README.pt-BR.md             # Portuguese (Brazil) documentation
├── CHANGELOG.md                # Version history
└── RELEASE_NOTES.md            # Release checklist & SHA-256 verification
```

</details>

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + 1` .. `Ctrl + 7` | Switch between all 7 views |
| `Ctrl + K` | Focus the URL input bar immediately |
| `Ctrl + L` | Toggle the Live Log Drawer |
| `Shift + ?` | Open the Keyboard Shortcuts guide |
| `Esc` | Close any active modal |

---

## Development & Testing

### Prerequisites
- **Node.js** 18+ and `npm`
- **Rust** (`rustc` / `cargo`) + native OS build tools (Windows: Visual Studio C++ Build Tools + WebView2)
- `yt-dlp` and `FFmpeg` (or install directly from **Doctor & Deps**)

### Commands
```bash
# Install frontend dependencies
npm install

# Start desktop dev mode
npm run tauri dev

# Frontend unit tests (Vitest: utils + EN/PT-BR i18n parity)
npm test

# TypeScript check + production Vite bundle
npm run build

# Rust unit tests + real local FFmpeg Studio E2E test
cargo test --manifest-path src-tauri/Cargo.toml

# Strict Rust linting
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings

# Build standalone optimized release executable (LTO + strip)
npx tauri build --no-bundle

# Build full release with OS installers (NSIS / MSI / DMG / AppImage)
npm run tauri build
```

---

## Troubleshooting

<details>
<summary><strong>YouTube returns <code>HTTP Error 403: Forbidden</code> or JS challenge warnings</strong></summary>

1. Open **Doctor & Deps** and verify that `yt-dlp` is up to date and a **JS Runtime** (`Deno`, `Node`, or `Bun`) is detected.
2. PulseDL automatically passes `--remote-components ejs:github --js-runtimes <runtime>:<path>`.
3. If YouTube requests login/age verification, enable **Browser Cookies** under **Settings → Cookies** (`Chrome`, `Edge`, `Firefox`, `Brave`, etc.).

</details>

<details>
<summary><strong>Audio extraction, MP4 merging, or GIF export fails</strong></summary>

Make sure **FFmpeg** is installed and detected in **Doctor & Deps**. On Windows, you can click **Install FFmpeg** directly inside the app (uses WinGet).

</details>

<details>
<summary><strong>A previously downloaded video is skipped immediately</strong></summary>

If **Anti-Duplicate Archive** (or the *Archival Master* preset) is enabled, `yt-dlp` skips IDs already recorded in `download-archive.txt`. Go to **Settings → Clear Dedup Archive** if you want to re-download it.

</details>
