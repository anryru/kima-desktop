# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [1.2.0] - 2026-12-04

### Added

- Linux support (experimental): the window uses the system titlebar and a single webview, and
  the release workflow packages `.deb` and `.AppImage`.
- Linux build and clippy job in CI.
- `image-png` feature so the window/tray icon is available on non-Windows builds.

### Changed

- Navigation policy moved into a shared `NavigationGuard`; the Windows and Linux window paths
  use the same rules for external links and popups.
- The address dialog hides its in-page chrome when the window is decorated.

### Documentation

- `NOTICE.md`: the Kima Hub name and logo are third-party branding of the Kima Hub project and
  are not covered by the MIT license; instructions for replacing the artwork on a fork.
- READMEs: link to the original Kima Hub repository and a note that this project is a client,
  not the service; clarified the WebView2 requirement (ships with Windows 10 1803+/11, the
  installer downloads it when missing).
- Added a Code of Conduct, Dependabot updates and CI/release/license badges in the READMEs.
- READMEs: state explicitly that the shell opens any http(s) site, not only Kima Hub, and
  describe what the single-domain navigation policy means in practice.

## [1.1.0] - 2026-12-04

### Added

- First launch address dialog: the site address is entered by the user and stored in
  `settings.json`, nothing is hardcoded in the app.
- "Изменить адрес сайта…" tray item to change the address later; the site keeps playing while
  the dialog is open.
- Kima Hub icon set (exe, taskbar, tray, installer) and a transparent logo mark for the UI.
- MSI and NSIS installers built in GitHub Actions on every tag.

### Changed

- Both windows (`main`, `setup`) are created once at startup; IPC commands only navigate the
  site webview and toggle window visibility. Fixes a WebView2 deadlock when creating a webview
  from a command.
- External links are matched against the configured address domain instead of a fixed one.
- Closing the main window quits the app explicitly; closing the address dialog hides it (or
  quits on the very first launch).

## [1.0.0] - 2026-12-04

### Added

- Frameless window with a custom titlebar (drag, minimize to tray, maximize/restore, close).
- Site loaded as a top-level document in a child webview (no iframe).
- System tray with show/hide/quit menu, single instance, external links in the default browser.
- Capability scoping: Tauri permissions only for the local titlebar webview.
