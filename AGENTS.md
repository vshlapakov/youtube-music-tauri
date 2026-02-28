# Agents Guide

Context for AI coding assistants working on this project.

## Project Overview

Tauri v2 desktop wrapper for YouTube Music. The app is a thin native shell — there is no custom frontend logic beyond a loading screen. All interactivity comes from YouTube Music's own web UI loaded in the webview.

## Key Architecture Decisions

- **JavaScript Bridge**: Playback is controlled via `window.__YTM_CONTROL__` injected into the webview at initialization (`lib.rs`). Native code calls `webview.eval()` to invoke these functions.
- **Navigation Whitelist**: Only YouTube (`youtube.com`, `music.youtube.com`) and Google auth domains are allowed. See the URL check in `lib.rs`.
- **Close-to-Tray**: The window hides on close instead of quitting. The app runs in the system tray.
- **No CSP**: Content Security Policy is disabled (`"csp": null` in `tauri.conf.json`) because the app loads external YouTube content.
- **User Agent Override**: A Chrome user agent string is set to prevent YouTube from serving a mobile/degraded experience.

## File Layout

| File | Purpose |
|------|---------|
| `src-tauri/src/lib.rs` | Core app setup: window creation, JS injection, navigation handling, plugin registration |
| `src-tauri/src/media.rs` | Registers global media key shortcuts (Play/Pause, Next, Previous) |
| `src-tauri/src/tray.rs` | System tray icon and context menu with playback controls |
| `src-tauri/src/main.rs` | Minimal entry point, delegates to `lib.rs` |
| `src-tauri/tauri.conf.json` | Tauri configuration (window settings, bundling, identifiers) |
| `src-tauri/capabilities/default.json` | Permission grants for plugins |
| `src/index.html` + `src/style.css` | Loading screen shown while YouTube Music loads |

## Development Commands

```bash
npm run dev    # Dev mode with hot reload
npm run build  # Production build (Windows NSIS + MSI)
```

## Common Modification Patterns

- **Adding a new tray menu item**: Edit `tray.rs` — add a `MenuItemBuilder`, handle it in the match block
- **Adding a new media key**: Edit `media.rs` — register the shortcut and add the JS eval callback
- **Changing injected JS**: Edit the `initialization_script` string in `lib.rs`
- **Allowing new navigation domains**: Update the URL host check in `lib.rs` `on_navigation`
- **Changing window defaults**: Update `WebviewWindowBuilder` chain in `lib.rs`
