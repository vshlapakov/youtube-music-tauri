# YouTube Music Tauri

A lightweight desktop wrapper for [YouTube Music](https://music.youtube.com) built with [Tauri v2](https://v2.tauri.app/). Provides a native desktop experience with media key support, system tray integration, and window state persistence.

## Features

- **Native Desktop Window** — YouTube Music in a dedicated app window (no browser tab clutter)
- **Global Media Keys** — Play/Pause, Next Track, Previous Track via keyboard media keys
- **System Tray** — Minimize to tray with playback controls in the context menu
- **Window State Persistence** — Remembers window size and position across sessions
- **Loading Screen** — Dark-themed splash screen while YouTube Music loads

## Tech Stack

| Component | Technology |
|-----------|-----------|
| Framework | Tauri 2.x |
| Backend | Rust (2021 edition) |
| Frontend | Plain HTML/CSS (loading screen only) |
| Build | Node.js + npm |
| Installers | NSIS (.exe) and MSI (.msi) |

### Tauri Plugins

- `tauri-plugin-global-shortcut` — Media key registration
- `tauri-plugin-window-state` — Window position/size persistence

## Prerequisites

- [Node.js](https://nodejs.org/) v20+
- [Rust](https://www.rust-lang.org/tools/install) (stable)
- [Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/)

## Development

```bash
npm install
npm run dev
```

## Building

```bash
npm run build
```

Produces Windows installers in `src-tauri/target/release/bundle/`:
- `nsis/*.exe` — NSIS installer (per-user)
- `msi/*.msi` — MSI installer

## Architecture

```
src/                    # Frontend — minimal loading screen
  index.html
  style.css
src-tauri/              # Rust backend
  src/
    main.rs             # Entry point
    lib.rs              # Window creation, navigation, JS bridge
    media.rs            # Global media key handlers
    tray.rs             # System tray menu and actions
  tauri.conf.json       # Tauri app configuration
  capabilities/         # Permission definitions
```

The app loads `https://music.youtube.com` in a webview and injects a JavaScript bridge (`window.__YTM_CONTROL__`) to expose playback controls. Native media keys and tray menu items call into this bridge via `webview.eval()`.

Navigation is restricted to YouTube and Google domains. The window minimizes to the system tray on close rather than quitting.

## CI/CD

GitHub Actions builds Windows artifacts on push/PR to `master`/`main`. See [.github/workflows/build.yml](.github/workflows/build.yml).

## License

Private — internal tool.
