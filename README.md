# Kima Desktop

[Русская версия →](README.ru.md)

A small Windows shell that turns a web app into a proper desktop window: frameless custom
titlebar, system tray, single instance, MSI/NSIS installers.

The site address is **not** baked into the app. On the first launch you type it in and it is
stored locally, so the same executable works for any self-hosted web app.

![First launch](docs/setup-window.png)

## Features

- **Any http(s) site** — entered on first run, stored in `settings.json`, changeable later
  from the tray menu.
- **Native-feeling chrome** — frameless 36 px titlebar with a drag region, double-click to
  maximize, minimize to tray, close.
- **Tray** — left click toggles the window, right click opens the menu (show, hide, change
  address, quit).
- **Single instance** — launching the app again just brings the running window back.
- **The real site, not an iframe** — cookies, login, media playback and `window.open` behave
  exactly like in a browser.
- **Locked down** — the site webview gets no Tauri IPC access at all, and links that leave the
  configured domain open in the default browser.
- **Installers** — MSI and NSIS packages, also built by GitHub Actions on every tag.

## Install

Download the installer for the latest release and run it. Windows 10/11 with the WebView2
runtime (preinstalled on Windows 11) is required.

The first launch asks for the site address; nothing else is needed.

## Change the address

Right-click the tray icon → **Изменить адрес сайта…**. The current address is prefilled.
Saving navigates the window; cookies and local storage per site are kept.

## Build from source

Requirements: Windows, Node.js 20+, Rust 1.88+ (edition 2024).

```bash
npm install
npm run tauri dev     # dev build, titlebar served by Vite with HMR
npm run tauri build   # installers in src-tauri/target/release/bundle
```

## How it works

Two windows are created once, at startup:

| Window | Contents | When shown |
| --- | --- | --- |
| `main` | two webviews: local `titlebar` and the site as `app` | when an address is stored |
| `setup` | local page with the address form | first launch, "change address" |

Creating a webview from an IPC command or a menu handler deadlocks WebView2 on Windows, so the
commands only navigate the site webview and toggle window visibility.

The site webview loads the address as a top-level document (not in an iframe) and runs on a
plain web origin: `capabilities/titlebar.json` grants window permissions to the local titlebar
webview only.

Settings live in `%APPDATA%\com.anrylab.kima\settings.json`.

### Forks and rebranding

`com.anrylab.kima` is the original author's reverse-DNS application identifier. It is not a
URL and carries no legal weight, but if you rebrand, change it in
[`src-tauri/tauri.conf.json`](src-tauri/tauri.conf.json) before publishing. Changing it resets
the WebView2 profile (saved logins) and moves `settings.json`, so do it before your first
public release.

## Limitations

- Windows only; other platforms are not tested.
- The UI strings are Russian.
- No auto-update and no autostart yet.

## License

MIT — see [LICENSE](LICENSE). The Kima name and logo are trademarks of the project owner;
forks are expected to replace the branding.
