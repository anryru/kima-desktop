## Summary

<!-- What does this change and why? -->

## Checklist

- [ ] `npm run build` passes
- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --all-targets -- -D warnings` passes
- [ ] No site address is hardcoded; the shell still works with any address
- [ ] The site webview still has no Tauri permissions
- [ ] No windows or webviews are created from IPC commands or menu handlers
