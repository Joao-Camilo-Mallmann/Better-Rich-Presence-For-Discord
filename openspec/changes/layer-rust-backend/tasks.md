# Tasks

One commit per numbered task unless noted. Every commit passes `cargo fmt --all --check` and `cargo test --locked`. **[Ubuntu]** marks tasks that need a green Ubuntu job before the next one starts.

## 1. Safety net

- [ ] 1.1 Confirm `fix-app-identity` is merged and archived and `openspec list` shows no other work in progress
- [x] 1.2 Get the answer to D2 in `design.md`
- [ ] 1.3 Add an integrity test that every command called and event listened to in `src/` exists in the backend. It must understand the helpers that wrap `invoke` (`useAppRules.ts`, `useUpdate.ts`) and calls that span lines
- [ ] 1.4 Add `component_tag` tests that use `module_path!()` in each module with its own log tag
- [ ] 1.5 Compile `linux/parsers.rs` for tests on every system **[Ubuntu]**

## 2. Delete before moving

- [ ] 2.1 Remove events nobody sends (`ClearPresence`, `Shutdown`) and state nobody reads (`current_state`, `set_presence_state`, `permission_mode`)
- [ ] 2.2 Remove functions only tests call (`state_text`, `format_claude_activity`, `detect_from_title`, `file_extension`), moving any useful test to the function that is used
- [ ] 2.3 Remove the default-rule merge loop in `lib.rs`: the step before it already guarantees the only default rule
- [ ] 2.4 Derive the hand-written `Default` implementations; merge the duplicate text cut into `domain/text.rs` and the five lists of the app's own process names into one

## 3. Domain

- [ ] 3.1 Move the rule, settings, presence and Claude Code data types, `presets.rs` and `hook_endpoint_url` to `domain/`, with temporary `pub use` lines at the old paths; pass the time into the default presence instead of reading the clock **[Ubuntu]**
- [ ] 3.2 Move the title parser files to `domain/ide/` and the activity text of `app_registry.rs` to `domain/presence.rs`, unchanged
- [ ] 3.3 Move the engine's pure functions (name resolution, title context, presence builders, `prepare_for_discord`, timestamps) to `domain/`, with their tests; `idle_presence` gets the time as an argument
- [ ] 3.4 Move reading `apps.json` to `infrastructure/catalog.rs` and pass the catalog to the engine and the detection from `lib.rs` **[Ubuntu]**

## 4. State and ports

- [ ] 4.1 Add `UiNotifier`; remove event and tray calls from the state, the engine, `commands/claude_code.rs` and `claude_code_server.rs`; pass `TraySnapshot`, not the state
- [ ] 4.2 Move `DiscordHandle` and `EngineCommand` to `application/discord.rs` and separate creating the channel from starting the thread; report `Ready` and `Lost` through a callback; test the effect of both as a function over the connection data
- [ ] 4.3 Add `ConfigStore`, move `AppError` to `application/error.rs`, move the rule and settings edits to `application/` as functions over the plain data, and test add, update, delete, reorder, reset and settings
- [ ] 4.4 Change the lock inside `AppState` to `std::sync::RwLock`. Task 4.2 removed the last `block_on` that used it, and the next task needs to write the status without `await`
- [ ] 4.5 Take the listener manager, the hook token and the settings-file inspection out of `AppState`; `lib.rs` owns them, the commands call them, and the listener reports its status through a callback while it holds its lock
- [ ] 4.6 Replace `AppState` with `application/state.rs`, built before the Discord thread starts. Possible only now, when nothing in it needs Tauri. Add the tests that need the whole state: rule edits are saved to an in-memory store, and `Ready` and `Lost` reach the UI notifier

## 5. Detection

- [ ] 5.1 Replace the four shapes of a detected window with one `DetectedWindow`; keep comparing process name, path and title for changes, and keep dropping titles that repeat the process name; move `EngineEvent` to `application/` **[Ubuntu]**
- [ ] 5.2 Add `ActivitySource`, implement it for Windows and Linux in `infrastructure/activity/`, move the loop to `application/watcher.rs`, start it from `lib.rs`, update `component_tag`, and point `commands/system.rs` to the new Linux path **[Ubuntu]**
- [ ] 5.3 Test the loop with a scripted source: change detection, idle minutes, own window focused, no window

## 6. Adapters and commands

- [ ] 6.1 Move the remaining adapters to `infrastructure/` with `component_tag` in the same commit, and make `sysinfo` a non-Linux dependency **[Ubuntu]**
- [ ] 6.2 Move the commands to `interface/commands/` and split `system.rs` **[Ubuntu]**
- [ ] 6.3 Add `EngineLookups` and move the engine loop to `application/engine.rs` with `component_tag`, without changing its logic. `lib.rs` starts it with `tauri::async_runtime::spawn`; only the timers inside the loop change to `tokio::spawn`. Start the app once before committing: a `tokio::spawn` in Tauri's setup compiles and passes the tests, then crashes at launch

## 7. Close

- [ ] 7.1 Delete the temporary `pub use` lines and the `models/`, `services/` and `commands/` folders **[Ubuntu]**
- [ ] 7.2 Add `tests/integrity/layers.rs`, and confirm it fails when a forbidden import is added on purpose
- [ ] 7.3 Reduce `lib.rs` to building and connecting the parts

## 8. Verification

- [ ] 8.1 `cargo test --locked`, `bun run build`, `bun run compiler:check`, `bun run test`; `verify.yml` green on both systems
- [ ] 8.2 In the running app on Windows and Linux: presence for a rule app and an editor, idle and back, both presence modes, rule edits, settings, sharing on and off from the window and the tray, Claude Code connect and disconnect, Discord restart, start with `--minimized`
- [ ] 8.3 Compare the terminal log of one short session before and after: same tags and transitions
- [ ] 8.4 `openspec validate layer-rust-backend --strict`

## 9. Documentation

- [ ] 9.1 Update the module path in the `RUST_LOG` example of the `backend-logging` spec when archiving
- [ ] 9.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise): apply design decision 6 and remove the "Migration status" note
- [ ] 9.3 Update the architecture lines in `openspec/config.yaml` and `CONTRIBUTING.md`
