# Kima Desktop

[![CI](https://github.com/anryru/kima-desktop/actions/workflows/ci.yml/badge.svg)](https://github.com/anryru/kima-desktop/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/anryru/kima-desktop?sort=semver)](https://github.com/anryru/kima-desktop/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux-lightgrey)](#install)

[Русская версия →](README.ru.md)

**A desktop client for [Kima Hub](https://github.com/Chevron7Locked/kima-hub), not the service
itself.** Kima Hub is the web app / self-hosted music server; this repository is only the
Windows/Linux shell that opens it in its own window. If you are looking for the server, start
here: <https://github.com/Chevron7Locked/kima-hub>.

The shell turns a web app into a proper window: custom or native titlebar, system tray, single
instance and installers. The site address is **not** baked into the app — on the first launch you
type it in and it is stored locally, so the same binary works for any self-hosted web app.

Windows is the primary platform (custom titlebar). Linux is supported as experimental: the
window keeps its native frame there, because WebKitGTK child webviews only work on X11.

![Kima Desktop](docs/window.png)

## Features

- **Any http(s) site, not only Kima Hub** — the address is entered on first run, stored in
  `settings.json` and changeable from the tray menu. The shell is tuned for Kima Hub (branding,
  single-domain navigation), but it opens any web app.
- **Custom chrome on Windows** — frameless 36 px titlebar with a drag region, double-click to
  maximize, minimize to tray, close.
- **Native chrome on Linux** — the system titlebar, with the same tray and address dialog.
- **Tray** — show/hide, change address, quit.
- **Single instance** — launching the app again just brings the running window back.
- **The real site, not an iframe** — cookies, login, media playback and `window.open` behave
  exactly like in a browser.
- **Locked down** — the site webview gets no Tauri IPC access at all, and links that leave the
  configured domain open in the default browser.
- **Installers** — MSI/NSIS on Windows, deb/AppImage on Linux, also built by GitHub Actions on
  every tag.

## Install

**Windows 10 (version 1803 or newer) and Windows 11** — download the `.msi` or `-setup.exe` from
the latest release. The WebView2 runtime ships with these Windows versions; if it is missing
(older or stripped-down systems) the installer downloads and installs it automatically, which
requires an internet connection. For offline machines, install the Evergreen WebView2 Runtime
first: <https://developer.microsoft.com/microsoft-edge/webview2/>.

**Linux (experimental)** — download the `.deb` or `.AppImage` and run it. WebKitGTK 4.1 and
`libayatana-appindicator3` are required (usually `libwebkit2gtk-4.1-0` and
`libayatana-appindicator3-1` in your distribution).

The first launch asks for the site address; nothing else is needed.

![First launch](docs/setup-window.png)

## Change the address

Tray icon → **Изменить адрес сайта…**. The current address is prefilled. Saving navigates the
window; cookies and local storage per site are kept.

## Build from source

Requirements: Node.js 20+, Rust 1.88+ (edition 2024).

Windows:

```bash
npm install
npm run tauri dev     # dev build, local pages served by Vite with HMR
npm run tauri build   # installers in src-tauri/target/release/bundle
```

Linux (Ubuntu/Debian, a fresh CI image is a good reference):

```bash
sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
npm install
npm run tauri build -- --bundles deb,appimage
```

## How it works

Two windows are created once, at startup:

| Window | Contents | When shown |
| --- | --- | --- |
| `main` | the site, plus the local titlebar webview on Windows | when an address is stored |
| `setup` | local page with the address form | first launch, "change address" |

Creating a webview from an IPC command or a menu handler deadlocks WebView2 on Windows, so the
commands only navigate the site webview and toggle window visibility.

The site is loaded as a top-level document (not in an iframe) and runs on a plain web origin:
`capabilities/` grants window permissions to the local titlebar and address-dialog webviews
only.

Settings live in `%APPDATA%\com.anrylab.kima\settings.json` on Windows and in
`~/.config/com.anrylab.kima/settings.json` on Linux.

### Forks and rebranding

`com.anrylab.kima` is the original author's reverse-DNS application identifier. It is not a
URL and carries no legal weight, but if you rebrand, change it in
[`src-tauri/tauri.conf.json`](src-tauri/tauri.conf.json) before publishing. Changing it resets
the WebView2/WebKit profile (saved logins) and moves `settings.json`, so do it before your first
public release. The Kima Hub artwork is third-party branding — replace it as described in
[NOTICE.md](NOTICE.md).

## Limitations

- The window stays on the configured site: links that leave it open in the default browser. Enter
  the exact host you use — if you enter a bare domain (`example.com`), its subdomains count as
  external. Sites that authenticate through a separate domain, or that refuse to run inside an
  embedded browser, may not work end to end; DRM video playback is not guaranteed.
- The custom titlebar exists on Windows only; on Linux the system titlebar is used.
- Linux support is experimental: it is compiled in CI and packaged, but Wayland and non-Ubuntu
  distributions are not tested.
- The UI strings are Russian.
- No auto-update and no autostart yet.

## FAQ

**Do I need to update the app when Kima Hub updates?**

Usually no. The app does not bundle the site: it opens the configured address from the network, so
server-side updates show up on the next load. Nothing is pinned to a site version, and there is no
API contract to keep in sync. An app update is only needed for the shell itself — Tauri or runtime
security fixes, a sign-in flow that moves to another domain, or new shell features.

**Does the app talk to the Kima Hub API?**

No. It knows nothing about Kima Hub; it just opens a URL in a webview. Sessions and cookies live in
the WebView2/WebKit profile of the system.

**Where are my settings and my session?**

The address is in `settings.json` (path above). Logins and local storage of the site are kept by the
system webview profile, so they survive app updates.

## License

The source code of this shell is MIT — see [LICENSE](LICENSE).

The **Kima Hub** name and logo (the app/tray/installer icons, the titlebar mark and the
screenshots) are the property of the Kima Hub project and are **not** covered by that license —
see [NOTICE.md](NOTICE.md). If you fork this project for another site, or do not have permission
to use the Kima Hub branding, replace the artwork.
