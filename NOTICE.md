# Third-party notices

## Kima Hub name and logo

The Kima Hub name, the “waveform” logo and the artwork derived from it are the property of the
**Kima Hub** project (<https://github.com/Chevron7Locked/kima-hub>). They are **not** covered by
this repository's MIT license. This repository is a desktop client for that web app, not the
service itself.

Included here (for branding a desktop client for the Kima Hub web app):

- `src-tauri/icons/` — the application, tray and installer icons generated from the Kima Hub
  artwork with `tauri icon`;
- `public/kima-mark.png` — the transparent logo mark used by the local titlebar and the address
  dialog;
- `docs/setup-window.png` — a screenshot of the app, which shows that artwork.

The source code of this shell is original work and is licensed under MIT (see `LICENSE`).

If you fork this project for a different site, or if you do not have permission to use the
Kima Hub branding, replace the artwork:

```bash
# regenerate every app/tray/installer icon from your own 1024x1024 PNG
npx tauri icon path/to/your-icon.png

# replace the in-app mark and the wordmark
#   public/kima-mark.png
#   "KIMA" in src/App.tsx and src/setup.tsx
```

## Dependencies

Rust and JavaScript dependencies keep their own licenses; see `src-tauri/Cargo.lock` and
`package-lock.json`.
