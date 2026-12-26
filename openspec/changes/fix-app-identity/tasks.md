# Tasks

## 0. Phase 0: baseline (maintainer actions; blocks everything below)

- [ ] 0.1 On `dev`, fix the reconnect case: after a clear, `PresenceEngine` keeps client id `0`, and `sync_state` resends it when Discord reconnects, which makes `rpc_thread_main` shut the client down. While nothing is shown, a reconnect must send nothing. Found by reading. Fixed in its own pull request into `dev`, with a test of the decision; confirm it in the running app (focus an app with a disabled rule, restart Discord)
- [ ] 0.2 Merge `dev` into `main`, and publish the local-only Netlify commit
- [ ] 0.3 Finish the open verification tasks of `first-run-onboarding`, `stationary-mechanical-controls` and `user-owned-discord-application-id`, then archive the three changes
- [ ] 0.4 Confirm `verify.yml` is green on `main` for Windows and Ubuntu; it is the only place Linux code is compiled when working on Windows
- [x] 0.5 Get answers to D1 and D4 in `design.md`

## 1. Catalog

Each task commits its tests together with the code that makes them pass, so every commit is green.

- [x] 1.1 Apply the owner table from design decision 1 to `apps.json` and add `src-tauri/tests/integrity/catalog_executables.rs` (one owner per executable). Run the test against the old file first and confirm it reports the seven shared names; confirm 56 entries end with an empty list
- [x] 1.2 Add engine tests for Chrome and Excel without a rule, including that an Excel title stays hidden until title sharing is on
- [x] 1.3 Update "Add an app" in `CONTRIBUTING.md`: one owner per executable, and when an empty list is right
- [x] 1.4 Correct the "280+ apps" claim in `README.md`, `public/llms.txt`, the landing page and the guides where it means detected apps (238 entries keep an executable)

## 2. Names and matcher (domain)

- [x] 2.1 Add `domain/app_name.rs` with the one normalizer and a display name that is safe for any Unicode name; replace the other normalizers in the backend; test `文字`
- [x] 2.2 Move `AppEntry` and the lookups to `domain/catalog.rs`, built from parsed entries, with the executable map; the JSON parsing stays in `services/app_registry.rs`
- [x] 2.3 Add `domain/rule_match.rs` with `match_rule` and tests for the five rules in design decision 2

## 3. Use the matcher everywhere

- [x] 3.1 Engine: rule selection, disabled-rule check, window label; tests for Edge, Teams, PowerShell, Helium, Tor Browser with a Firefox rule, and an InPrivate Edge window
- [x] 3.2 Claude Code ranking: compare rule positions from the matcher instead of names
- [x] 3.3 Windows priority scan: extract the selection into a pure function (programs, rules, focused program in; chosen program with all its process ids out), then use the matcher; tests for Edge, Vim with gVim focused, and a stable choice
- [x] 3.4 Linux scan, `foreground_window` (process-scan fallback), `priority_window` and `title_for_app`: compare the selected program and its process ids instead of raw names, resolve browser forks with the executable path, use the same selection function, and pass aliases so a rule `foo` still matches `foo.bin` in the engine; needs a green Ubuntu job before the next task
- [x] 3.5 Add the repair from design decision 4 when rules load, with tests for an untouched and an edited rule

## 4. Frontend

- [x] 4.1 Add `findByExecutable` and `findByIdOrExecutable` with unit tests; use them as described in design decision 2b
- [x] 4.2 Mark an app as added in the picker, and refuse to add it, when a rule already covers it through the catalog
- [x] 4.3 Delete `src/apps/app-detector.ts` and `src/apps/app-catalog.ts`

## 5. Verification

- [ ] 5.1 `cargo fmt --all --check` and `cargo test --locked` in `src-tauri/`; `bun run build`, `bun run compiler:check`, `bun run test`
- [ ] 5.2 `verify.yml` green on Windows and Ubuntu
- [ ] 5.3 In the running app on Windows: Chrome without a rule, an Edge rule in both modes, an InPrivate Edge window, a repaired rule
- [ ] 5.4 `openspec validate fix-app-identity --strict`

## 6. Documentation

- [ ] 6.1 List the four visible effects from `proposal.md` for the next release notes
- [x] 6.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise): the one-owner rule and the new domain files
