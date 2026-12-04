# Contributing

Thanks for taking the time to contribute. This is a small project, so the rules are simple.

By participating you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).

## Development setup

Requirements: Windows, Node.js 20+, Rust 1.88+ (edition 2024).

```bash
npm install
npm run tauri dev
```

`tauri dev` starts Vite for the two local pages (titlebar and the address dialog) and opens
the app window. The site itself is loaded from the address stored in `settings.json`.

## Before opening a pull request

Run the same checks as CI:

```bash
npm run build
cd src-tauri
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

## Ground rules

- **No site address in the code.** Everything goes through `settings.json` and the address
  dialog; the shell must work for any http(s) site.
- Keep the site webview isolated: it must not get Tauri permissions. Window permissions belong
  to the local `titlebar` / `setup` webviews only (`src-tauri/capabilities/`).
- Do not create windows or webviews from IPC commands or menu handlers. WebView2 deadlocks on
  Windows when a webview is created there; both windows are created in `setup()` and commands
  only navigate/show/hide them.
- Match the existing code style (rustfmt, the CSS/TS conventions in `src/`).

## Commits and issues

- Keep commits focused and use the imperative mood in the subject line.
- For bugs, include the app version, Windows version and steps to reproduce.
