## 1. Rules

- [x] 1.1 Windows: pure rule from name, path, window and catalog, with tests for every scenario
- [x] 1.2 Linux: pure rule from the text of `/proc/<pid>/cgroup`, with tests for every scenario

## 2. Adapters

- [x] 2.1 Windows: collect the processes that have an app window, without reading titles; use the rule and remove the list of names
- [x] 2.2 Linux: read the cgroup of programs the catalog does not know; use the rule

## 3. Verification

- [x] 3.1 `cargo fmt --all --check`, `cargo clippy`, `cargo test --locked`
- [ ] 3.2 Type check of the Linux code (done); `verify.yml` green on both systems
- [x] 3.3 Windows: open "Add app" in the running app and compare the running programs with the ones on the screen
- [x] 3.4 Windows: Explorer and Remote Desktop are listed while open and not after, a Store app outside the catalog is listed on screen and minimized
- [ ] 3.5 Linux: the same on a GNOME or KDE desktop
- [x] 3.6 `openspec validate hide-background-programs --strict`

## 4. Documentation

- [x] 4.1 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise): N/A, no convention, workflow or reference doc changed
