# Security policy

## Supported versions

Only the latest release receives fixes.

## Reporting a vulnerability

Please **do not** open a public issue for security problems. Use GitHub's private vulnerability
reporting (Security → Report a vulnerability) or contact the maintainer directly. Please include
the app version, Windows version and steps to reproduce.

## What the app does with a site

- The site is loaded as a top-level document in its own webview.
- That webview has **no** Tauri permissions: it cannot call window commands, the tray, the
  filesystem or any plugin. Only the local titlebar and address-dialog pages have IPC access
  (`src-tauri/capabilities/`).
- Navigation away from the configured domain is blocked and opened in the default browser
  instead, so a malicious link cannot silently replace the app content.
- Settings are stored as plain JSON in `%APPDATA%\com.anrylab.kima\settings.json`; the app keeps
  no other data besides the WebView2 profile (cookies, local storage) of the sites you use.
