## 1. Menu

- [x] 1.1 `format_tray_snapshot` returns the state and the lines of the presence
- [x] 1.2 The menu in three groups, with rows added and removed as the status changes
- [x] 1.3 The Share check mark goes back when the change cannot be saved
- [x] 1.4 Only an activity that was sent has rows, cut where Discord cuts it; a row that could not be removed is tried again

## 2. Verification

- [x] 2.1 Unit tests: live, nothing shown, no app, own application, long line
- [x] 2.2 The real menu on Windows: live, sharing off, on again, and a change that cannot be saved
- [ ] 2.3 The menu on a Linux desktop
- [x] 2.4 `cargo fmt --all --check`, `cargo clippy`, `cargo test --locked`, `openspec validate cleaner-tray-menu --strict`

## 3. Documentation

- [x] 3.1 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed: N/A
