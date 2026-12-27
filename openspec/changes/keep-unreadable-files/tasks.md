## 1. Tests first

- [x] 1.1 A mock app with the real store plugin and a temporary data folder (`tests/unit/store/`)
- [x] 1.2 Damaged, cut off, empty and locked, for both files; they fail before the fix
- [x] 1.3 New installation and normal start; they pass before and after

## 2. Backend

- [x] 2.1 `TauriConfigStore::open` tries both files again and keeps a damaged one under a free name
- [x] 2.2 Every write to a file without a copy is refused, also on exit
- [x] 2.3 No first-run guide when either file is unreadable, and sharing off while settings cannot be saved
- [x] 2.4 `get_startup_notices`, and the window opens on a minimized start when there is one

## 3. Frontend

- [x] 3.1 The notice below the status band, with a button to close it

## 4. Verification

- [x] 4.1 `cargo fmt --all --check`, `cargo clippy`, `cargo test --locked`
- [x] 4.2 `bun run test`, `bun run build`, `bun run compiler:check`
- [x] 4.3 The notice at the smallest and a wide window size, in a browser with sample data
- [x] 4.4 `openspec validate --changes --strict`
- [ ] 4.5 In the installed app, with a damaged file: the notice, also on a minimized start

## 5. Documentation

- [x] 5.1 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise)
