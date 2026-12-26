# Tasks

## 1. Check the assumptions

- [ ] 1.1 Confirm `simplify-presence-engine` is merged and archived
- [ ] 1.2 On a Linux desktop, compare the picker's installed apps with the system's app menu; update design decision 2 if the result contradicts it
- [ ] 1.3 On a second Windows computer, repeat the AppsFolder count and time, and count `Update.exe`, `--processStart` and `*_proxy.exe` targets

## 2. Merge (domain)

- [x] 2.1 Add `domain/discovery.rs` with the app model and `merge(installed, running, catalog)`, tested with the scenarios in `app-discovery`
- [x] 2.2 Add the pure `Exec` line parser with samples for native, `env`, Flatpak, Snap and script entries
- [x] 2.3 Add the pure rules for Windows targets (updater, web app, uninstaller, installer, host), with tests

## 3. Sources (infrastructure)

- [x] 3.1 Add the two `windows` features; confirm no new package appears in the lock file
- [x] 3.2 Windows: list AppsFolder on its own thread with COM; resolve browser forks from the path; return names only
- [x] 3.3 Linux: read `.desktop` files as described in design decision 2; resolve browser forks; return names only **[Ubuntu job]**
- [x] 3.4 Running processes: read executable paths on both systems (neither list keeps them today), resolve browser forks and build `get_running_processes` with `merge`; paths stay inside the module **[Ubuntu job]**

## 4. Command

- [x] 4.1 Add and register `discover_applications` with one search at a time, a 10-second limit, `installed_error` with a fixed text, and count-only logging
- [x] 4.2 Keep paths out by type: the adapters' output has no field for a path, argument or platform id

## 5. Picker

- [x] 5.1 Rename `ProcessPicker` to `AppPicker`; show running apps first, then the full list; keep the search text and the selection when the list grows
- [x] 5.2 Add the filters with the existing `SegmentedControl`, the "Running" mark, the loading line and the failure notice
- [x] 5.3 Remove the name lookup the backend now does; keep the "already covered by a rule" check from `fix-app-identity`
- [x] 5.4 Check keyboard use, focus and labels against `docs/DESIGN.md`

## 6. Verification

- [ ] 6.1 `cargo fmt --all --check`, `cargo test --locked`, `bun run build`, `bun run compiler:check`, `bun run test`; `verify.yml` green on both systems
- [ ] 6.2 On Windows and Linux: add an app that is not running, start it, and see its rule applied
- [ ] 6.3 Read the log of a discovery run and confirm it holds no paths or app names
- [ ] 6.4 `openspec validate add-app-discovery --strict`

## 7. Documentation

- [x] 7.1 Update the "Add app" steps in `README.md` and the guides that describe them
- [x] 7.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise)
