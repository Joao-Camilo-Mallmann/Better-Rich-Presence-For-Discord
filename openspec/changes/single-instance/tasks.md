## 1. One running copy

- [x] 1.1 Add `tauri-plugin-single-instance`, pinned to `=2.5.5`
- [x] 1.2 Register it as the first plugin; a second start shows the window unless it has `--minimized`

## 2. Verification

- [x] 2.1 In the real app on Windows, with a separate identifier: second start with the window hidden, minimized, covered, and with `--minimized`; one process left each time
- [x] 2.2 On Windows: a new copy stays alive while the old one is still ending, and `request_restart` leaves one new process (temporary probe, not committed; one restart of 107 was lost, see Risks in `design.md`)
- [ ] 2.3 On a Linux desktop: the same second starts, the restart after an update, and a start without a D-Bus session
- [x] 2.4 `cargo fmt --all --check`, `cargo clippy`, `cargo test --locked`, `bun run test`, `bun run build`, `openspec validate --changes --strict`

## 3. Documentation

- [x] 3.1 `CONTRIBUTING.md`: a development build next to an installed copy
- [x] 3.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed: N/A
