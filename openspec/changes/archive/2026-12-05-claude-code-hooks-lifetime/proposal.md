## Why

A security review found that the Claude Code hooks outlive the app. Connect writes 11 HTTP hooks into `~/.claude/settings.json` that POST every hook payload (full prompts, tool input and tool output) to the fixed port `127.0.0.1:47892`, with the per-install token in the URL query. The hooks are removed only by Disconnect. Quitting the app, a crash, an OS shutdown, turning the integration off, or uninstalling the app all leave them in place, so Claude Code keeps posting prompts, tool I/O and the token to that port. Nothing checks who is listening there.

Any local process that binds the port receives the payloads. On a shared machine that is another OS user, because loopback ports are machine-wide. It can also be a WSL or container port forward, or an unrelated dev server that logs requests. Two users running the app on the same machine already collide: the second user's Claude Code posts to the first user's app.

## What Changes

- **BREAKING**: the Claude Code hooks become command hooks that run the app's own executable in a short-lived relay mode (`<app executable> --claude-code-hook`, exec form, no shell), replacing the `type: "http"` hooks. The relay forwards an event only when this user's Better Rich Presence is running and its listener is on. In every other case it discards the event and exits. Existing HTTP hooks are replaced automatically the first time the updated app starts.
- The relay strips each payload down to the fields the presence uses before it leaves the Claude Code process tree. Tool output and the full prompt text never reach the app.
- The listener binds a random loopback port on each run instead of the fixed `47892`. Port, token and liveness are published through a per-user runtime file and a lock that the OS releases if the app dies.
- The token stops travelling in a URL and stops being stored in `settings.json`. A fresh token is created on each run and sent in an `Authorization` header by the relay. The persisted `claude_code_hook_token` is deleted.
- Turning the integration off neutralises the hooks without rewriting `~/.claude/settings.json`. Quitting or crashing the app neutralises them too. Disconnect still removes them.
- The Windows uninstaller removes the hooks before it deletes the app. It skips this step when it runs as part of an in-app update. On Linux, a removed executable makes the hook fail to start, which Claude Code treats as a non-blocking error, so nothing is sent.
- If the app executable moves (for example a renamed AppImage), the app repoints the hook entries on its next start.
- **BREAKING** (frontend contract): `claude_code_port` is removed from the `Settings` payload. The Settings UI never exposed it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `claude-code-integration`: the hook receiver binds a per-run port and takes its token from a header. Hook configuration writes command hooks in exec form. New requirements cover the fail-closed relay, the hook lifetime across exit, disable, crash, update and uninstall, and the start-up repair of hook entries.

## Impact

- **Backend (Rust)**: `services/claude_code_config.rs` (command-hook entries, detection of legacy HTTP entries, repair), `services/claude_code_server.rs` (ephemeral port, header token), `domain/claude_code.rs` (payload minimisation), new `infrastructure/claude_code_endpoint.rs` (lock and runtime file) and `infrastructure/claude_code_relay.rs` (relay mode), `lib.rs` (argument dispatch before Tauri starts, start-up repair, removal of the stored token, runtime-file cleanup on exit), `models/types.rs` (`Settings`, `AppState`), `commands/claude_code.rs`.
- **Frontend contract**: the `Settings` payload loses `claude_code_port`. `ClaudeCodeStatus.endpoint_url` shows the current per-run address. No command or event names change.
- **Frontend (React)**: `src/types.ts`. `src/components/ClaudeCodeSection.tsx` only if the endpoint row needs new wording.
- **Installer**: new NSIS hooks file (`src-tauri/windows/hooks.nsh`) registered in `bundle.windows.nsis.installerHooks` of `src-tauri/tauri.conf.json`.
- **Dependencies**: none added. File locking uses `std::fs::File::lock`, stable since Rust 1.89 (the toolchain is 1.96).
- **Network**: still loopback only. The listener moves from a fixed port to a random one, and the relay makes one loopback connection per hook event while the app is listening. Nothing new leaves the machine.
- **Permissions**: no Tauri capability changes. Uninstalling on Windows now runs the app executable once with `--remove-claude-code-hooks`.
- **Claude Code**: each hook event now starts a short-lived process instead of an HTTP request. The added latency is measured in the Verification tasks. Exec-form hooks (`args`) need a Claude Code version that supports them. The minimum version is checked in task 1.1.
- **Docs**: `README.md`, `public/llms.txt`, `public/guides/claude-code-discord-status/index.html` and `CHANGELOG.md` currently describe `127.0.0.1:47892` and HTTP hooks.
