## 1. Catalog and icons

- [x] 1.1 Add the apps to `apps.json` with verified executable names; no games, the Antigravity entry unchanged
- [x] 1.2 Add the missing logos through `scripts/icon-sources.json` and look at each on both dark backgrounds

## 2. Rules

- [x] 2.1 "Browsing games" for `gaming`, with a test
- [x] 2.2 `gaming` never publishes a title, with tests

## 3. Verification

- [x] 3.1 `cargo fmt --all --check`, `cargo test --locked`, `bun run test`, `bun run build`
- [x] 3.2 `openspec validate add-common-apps --strict`
- [ ] 3.3 `verify.yml` green on both systems

## 4. Documentation

- [x] 4.1 Update the counts and `CONTRIBUTING.md`
- [x] 4.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise): N/A, the title rule there already covers new categories
