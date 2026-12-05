## 1. Preconditions

- [ ] 1.1 From the Claude Code changelog and docs, find the minimum version that supports exec-form command hooks (`args`). Test how an older version still in use treats an entry with `args`: ignored field, rejected settings, or shell form. Record the result in `design.md` (Risks, Open Question 2)
- [ ] 1.2 Measure the baseline added latency per hook event of the current HTTP hooks on Windows (p50 and p95 over about 200 tool calls), for comparison in 9.7
- [ ] 1.3 Get the maintainer's answers to the open questions in `design.md`, and update the artifacts with `/opsx:update` if any answer changes a decision

## 2. Domain

- [ ] 2.1 Derive `Serialize` for `ClaudeHookPayload` and `ClaudeToolInput` in `domain/claude_code.rs`, skipping `None` fields
- [ ] 2.2 Add a pure `minimize_for_relay` function: keep only the fields listed in the "Fail-closed Claude Code hook relay" requirement, and replace `prompt` with `sanitize_chat_title(prompt)`
- [ ] 2.3 Add the `--claude-code-hook` and `--remove-claude-code-hooks` argument constants and the hook `timeout` constant. Remove `DEFAULT_CLAUDE_CODE_PORT`
- [ ] 2.4 Unit-test the minimisation. It drops `tool_response`, `tool_input.command`, `tool_input.content`, `tool_input.old_string` and unknown fields. It reduces a multi-line prompt to its first line, capped at 64 bytes. It is idempotent with the tracker's own sanitisation

## 3. Lock and endpoint file

- [ ] 3.1 Add `infrastructure/claude_code_endpoint.rs`, with per-OS runtime directory resolution in `#[cfg(target_os = …)]` submodules (Windows `%LOCALAPPDATA%\better-rich-presence\`; Linux `XDG_RUNTIME_DIR`, then `XDG_STATE_HOME`, then `~/.local/state`). On Linux, create the directory `0700`
- [ ] 3.2 Implement the app-side lock: create `claude-code.lock`, take an exclusive `File::try_lock`, retry for up to 1 second, and hold the handle for the app's lifetime. Implement the relay-side check: open without creating, `try_lock_shared`, release
- [ ] 3.3 Implement the endpoint file: atomic write (`0600` on Unix), read and delete, plus a pure `parse_endpoint` that rejects port `0` and tokens that are not 32 to 128 hex characters
- [ ] 3.4 Tests: parser samples (valid, missing field, bad token, extra fields); a lock held through one handle is reported as held through a second, independent handle; endpoint write, read and delete in a temporary directory; Unix file modes

## 4. Listener

- [ ] 4.1 In `services/claude_code_server.rs`, bind `127.0.0.1:0` and use the port from `local_addr()` for the `Host` check, `endpoint_url` and the endpoint file
- [ ] 4.2 Create a new token on every listener start. Authenticate with `Authorization: Bearer <token>`: scheme case-insensitive, constant-time comparison. Stop reading the `token` query parameter
- [ ] 4.3 Publish the endpoint file after binding and delete it when the listener stops or is aborted. Start the listener only when this instance holds the lock
- [ ] 4.4 Remove `hook_token` from `AppState` and the `claude_code_hook_token` read in `lib.rs`. Delete that key from the settings store at start
- [ ] 4.5 Update the server tests: a valid header returns 200; a token only in the query returns 401; the previous token after a restart returns 401; a `Host` with the wrong port returns 403

## 5. Relay mode

- [ ] 5.1 Add `interface/cli.rs`, a pure parser from process arguments to `App`, `ClaudeCodeHook` or `RemoveClaudeCodeHooks`, with unit tests
- [ ] 5.2 Dispatch on it in `lib.rs` before `tauri::Builder`, so the relay and cleanup modes never start Tauri, a window, the logger or a Tokio runtime
- [ ] 5.3 Add `infrastructure/claude_code_relay.rs`: read stdin (keep at most 8 MiB, drain the rest), check the lock, read the endpoint file, minimise the payload, and POST with `std::net::TcpStream` within 1 second in total. Wrap the relay in `catch_unwind`, write nothing to stdout or stderr, and always exit with code 0
- [ ] 5.4 Unit-test the pure request builder: request line without a query, `Host` with the port, `Authorization`, `Content-Type`, `Content-Length`
- [ ] 5.5 Test the relay against `serve_listener` on an ephemeral port with a temporary runtime directory. It forwards when the lock is held and the endpoint file exists. It opens no connection when the lock is free or the endpoint file is absent. It gives up within 1 second against a listener that never answers. It discards malformed stdin

## 6. Hook configuration

- [ ] 6.1 Add an executable-path resolver in `infrastructure/`: `std::env::current_exe()`, or `$APPIMAGE` when running from an AppImage on Linux
- [ ] 6.2 In `services/claude_code_config.rs`:
  - build exec-form command entries
  - recognise command entries by the `--claude-code-hook` argument and legacy HTTP entries by their loopback URL
  - make `inspect` follow the spec (legacy entries and entries for another path are `Outdated`)
  - make install and remove handle both kinds of entry
- [ ] 6.3 Add the install record `claude-code-installs.json` in the app's local data directory: add the path on Connect and on repair, remove it on Disconnect, and read it during cleanup
- [ ] 6.4 Add the start-up repair: a pure function on `serde_json::Value` plus a file wrapper that reuses `write_json_atomic`. It writes nothing when no Better RPC entry exists or when every entry is already current
- [ ] 6.5 Tests:
  - user hooks and settings are preserved
  - legacy HTTP entries and entries for another path are `Outdated`
  - the repair migrates legacy entries and repoints moved paths
  - no write without Better RPC entries
  - malformed JSON is left untouched
  - no entry contains a URL, port or token

## 7. App wiring and contract

- [ ] 7.1 Order the start-up steps in `lib.rs`: take the lock, delete a stale endpoint file, delete the stored token, run the repair, then sync the listener. When the lock is not acquired, skip the listener and set a status message
- [ ] 7.2 On `RunEvent::Exit`, delete the endpoint file (best effort). Write nothing to Claude Code's settings
- [ ] 7.3 Make switching `claude_code_enabled` off stop the listener and delete the endpoint file without writing Claude Code's `settings.json`, and test that it does not write it
- [ ] 7.4 Make `disconnect_claude_code` remove both kinds of entry, delete the endpoint file and update the install record
- [ ] 7.5 Remove `claude_code_port` from `Settings` in `models/types.rs` and from `src/types.ts`. Add a legacy-settings test: stored JSON that still contains `claude_code_port` loads
- [ ] 7.6 Check that `src/components/ClaudeCodeSection.tsx` shows the per-run address, or "not listening", and the second-instance message

## 8. Windows uninstaller

- [ ] 8.1 Implement `--remove-claude-code-hooks` mode. It removes both kinds of entry from the recorded paths and from the resolved path, skips malformed files, opens no window, and always exits with code 0
- [ ] 8.2 Add `src-tauri/windows/hooks.nsh` with `NSIS_HOOK_PREUNINSTALL`. When `$UpdateMode <> 1`, it runs `ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --remove-claude-code-hooks'`
- [ ] 8.3 Register the file as `bundle.windows.nsis.installerHooks` in `src-tauri/tauri.conf.json`. Edit only that block, and only after the 1.1.1 release preparation in that file is committed
- [ ] 8.4 Build the installer and read the generated `installer.nsi` to confirm where the hook sits and how `$UpdateMode` is set for the pinned Tauri CLI. If an update cannot be told apart from an uninstall, update `design.md` and the spec first, then switch to the persisted-intent contingency in design decision 9

## 9. Verification

- [ ] 9.1 `cargo test` in `src-tauri/`
- [ ] 9.2 `bun run compiler:check` and `bun run build`
- [ ] 9.3 `openspec validate claude-code-hooks-lifetime --strict`
- [ ] 9.4 Manual check on Windows. Keep a test listener on `127.0.0.1:47892`, and one on the last published port after the app stops, and confirm that neither receives anything:
  - running with the integration on: the presence updates
  - integration off
  - quit from the tray
  - killed from Task Manager
  - second instance
  - Disconnect
  - in-app update from a build with this change: the hooks are kept
  - uninstall: entries removed, user hooks intact
- [ ] 9.5 Manual check on Linux:
  - `.deb`: Connect, the presence updates; after the package is removed, Claude Code reports a non-blocking hook error and nothing is sent
  - AppImage: rename the file, and the entries are repointed on the next start
- [ ] 9.6 Migration check: connect with 1.1.x, then update. The entries become command entries, a Claude Code session that is already running keeps updating the presence without a restart, and nothing is posted to `47892`
- [ ] 9.7 Measure the added latency per hook event on Windows with the app running and with it closed, and compare with 1.2. If p95 exceeds 100 ms, update `design.md` and apply the fallback in design decision 2
- [ ] 9.8 Run the executable with scrubbed sample payloads in relay mode, in every state from the lifetime table, and confirm that stdout and stderr are empty and the exit code is 0
- [ ] 9.9 Review the full diff for credentials and personal data: `git diff --cached`, and `git grep` for token-like strings and user paths in test samples

## 10. Documentation

- [ ] 10.1 Update the `README.md` Claude Code section and FAQ:
  - hooks run the app executable, and nothing uses a fixed port
  - which fields are forwarded
  - the minimum Claude Code version
  - on Linux, Disconnect before uninstalling, and how to remove the entries by hand
- [ ] 10.2 Update `public/llms.txt`, `public/LandingPage.html` and `public/guides/claude-code-discord-status/index.html`, including its FAQ JSON-LD, where they mention `127.0.0.1:47892` or HTTP hooks. Do not overwrite the uncommitted release edits in those files
- [ ] 10.3 Add a `CHANGELOG.md` entry: the security fix, the automatic hook migration, hand-edited Better RPC entries being overwritten, and the downgrade note
- [ ] 10.4 Check `CONTRIBUTING.md` for a description of the Claude Code hook setup and update it if there is one
- [ ] 10.5 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise)
