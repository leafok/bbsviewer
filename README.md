# BBSViewer

[![CI](https://github.com/leafok/bbsviewer/actions/workflows/ci.yml/badge.svg)](https://github.com/leafok/bbsviewer/actions/workflows/ci.yml)

Chinese version: [README.zh_CN.md](README.zh_CN.md)

A cross-platform desktop client for LeafOK BBS, rewritten with Tauri 2 + Vue 3 based on the business functionality of the legacy Windows .NET BBSViewer (1.3.x). Versioning starts from 2.0.

- Frontend: Vue 3 + TypeScript + Vite + Pinia + Naive UI
- Backend: Rust (Tauri 2, reqwest, zip, sha2)
- Default server: `https://www.fenglin.info/bbs`

## Features

- Login, CAPTCHA, temporary-password change, user agreement confirmation; login session persisted via cookie file
- Section category tree, discussion / excerpt area switching
- Article list: sort by publish time, last reply, or popularity; title search; pagination and page size; nickname / username toggle; topic / normal (including replies) display mode
- Multi-tab article reading; clicking a reply in the list scrolls to and highlights the corresponding post
- Attachment links, open original article in external browser
- In-app new topic / reply (LML content, supports transship marking and reply notification; attachment upload is not supported yet)
- Offline excerpt library:
  - Click a section name to open; downloads automatically if not present
  - Shared "Download/Update" button: compares server manifests, downloads missing packages and updates changed ones
  - All packages are extracted into a shared tree and browsed locally through the custom `bbsviewer://` scheme, allowing cross-section navigation; after sync, the site-wide `gen_ex/index.html` is fetched once more
- Settings: server URL, HTTP proxy; About dialog shows version and copyright

## Development

Requirements:

- Node.js 20+
- Rust stable
- Linux (Debian/Ubuntu) also needs: `libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev patchelf build-essential libssl-dev libayatana-appindicator3-dev`
- Windows needs the MSVC toolchain (Visual Studio Build Tools with "Desktop development with C++") and WebView2 Runtime
- macOS needs Xcode Command Line Tools

```bash
npm ci
npm run tauri dev
```

If crates.io is slow locally, you can configure a crates mirror in `.cargo/config.toml` (already ignored by `.gitignore`); neither the repository nor CI includes mirror configuration.

## Build and Release

```bash
npm run tauri build
```

Artifacts are under `src-tauri/target/release/`:

- Executable: `src-tauri/target/release/bbsviewer`
- Bundles: `src-tauri/target/release/bundle/` (deb / AppImage / rpm / msi / nsis / dmg, depending on platform)

Build only a specific bundle or just the executable:

```bash
npm run tauri build -- --bundles deb
npx tauri build --no-bundle
```

Keep the version number consistent in these three places before releasing:

- `version` in `package.json` (the About dialog reads it from here)
- `version` in `src-tauri/tauri.conf.json`
- `version` in `src-tauri/Cargo.toml`

Pushing a `v*` tag triggers the Release workflow, which builds on Linux, Windows and macOS (universal binary) and creates a GitHub Release:

```bash
git tag v2.0.0
git push origin v2.0.0
```

## Server Requirements

The client requires a server ([leafok_bbs](https://github.com/leafok/leafok_bbs)) providing:

- JSON views with `tn=bbsviewer`: `section_tree.php`, `list.php`, `view_article.php`
- Posting endpoint `article_service_post.php`
- Offline excerpt packages: `/gen_ex/pack/<sid>.zip`, `/gen_ex/pack/<sid>.manifest.json`, and the site-wide index `/gen_ex/index.html`

## Configuration and Data

The application identifier is `com.leafok.bbsviewer`; files are stored in the standard OS application config/data directories:

- Settings: `settings.json` (server URL, proxy)
- Session: `cookies.json` (login cookies isolated per host)
- Offline excerpt packages: `excerption/` (shared tree: `gen_ex/`, `bbs/`, `node_modules/`, `.manifests/`)

On Linux:

```text
~/.config/com.leafok.bbsviewer/settings.json
~/.config/com.leafok.bbsviewer/cookies.json
~/.local/share/com.leafok.bbsviewer/excerption/
```

## License

Copyright (C) 2003-2005, 2026 Leaflet <leaflet@leafok.com>

This program is free software; see [LICENSE](LICENSE) for the full license terms.
