# Tasks

## 1. Make the loop testable

- [x] 1.1 Confirm `layer-rust-backend` is merged and archived
- [x] 1.2 Get the answer to D3 in `design.md`
- [x] 1.3 Pass the wall clock into the engine; add Tokio's `test-util` for tests
- [x] 1.4 Build a test harness: fake lookups, recording notifier, the receiving end of the Discord channel, paused time

## 2. Tests for today's behavior (own commits, no logic change)

- [x] 2.1 Settle delay and rate limit: replace, coalesce, flush, no-op for equal content, sharing off
- [x] 2.2 One test per row of the timing table in design decision 2
- [x] 2.3 Claude Code: already shown, pin, disconnect, expiry on tick, integration turned off
- [x] 2.4 Idle: threshold, coming back to an editor and to another app, session ended while idle, window changed while idle, idle detection turned off
- [x] 2.5 Clear: disabled rule, private window, no window; a reconnect while cleared sends nothing (fixed in phase 0); sharing off and on
- [x] 2.6 Timestamps and the editor clock; application id from rule, catalog and settings, and a change that skips the rate limit
- [x] 2.7 Mark each expectation that decision 4 will change with its letter

## 3. One decision point

- [x] 3.1 Replace the settle and rate-limit tasks with two deadlines, without changing any expectation
- [x] 3.2 Work out the application id in one place, remove the placeholder `0` from the engine and state, and add `StopClient`
- [x] 3.3 Correct E, G and K on the old structure, one commit each; for E, move sending on "sharing on" from the state to the engine, remember whether the current presence was sent, and test it for a window, the idle message and a cleared presence
- [x] 3.4 Add `decide` in `domain/` with unit tests for every combination of idle, session and window
- [x] 3.5 Replace the repeated Claude Code and restore blocks with `decide` and one publish function. B, C, D and P follow from it; change only the expectations with those letters

## 4. One title parser

- [x] 4.1 Collect the titles from both parsers' tests, the three in design decision 5 and a VS Code title without suffix in one list, and record what the old code gives for each
- [x] 4.2 Add the VS Code mode and the shared builder until the list gives the same results
- [x] 4.3 Delete `domain/ide/`. 34 titles, recorded with the old parsers, give the same result (`tests/unit/window/vscode_titles.rs`)

## 5. Verification

- [x] 5.1 `cargo fmt --all --check`, `cargo test --locked`; `verify.yml` green on both systems
- [x] 5.2 Add `tokio::spawn` to the forbidden list for `application/` in `tests/integrity/layers.rs`
- [ ] 5.3 In the running app: quick switches, idle and back from an editor and from a disabled app, Claude Code start and end, Discord restart with a private window, sharing off and on
- [x] 5.4 `openspec validate simplify-presence-engine --strict`

## 6. Documentation

- [x] 6.1 List the seven corrections for the next release notes
- [x] 6.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise): where engine tests live and that loop changes need one
