# Design

## Context

Starts after `fix-app-identity` is merged. This replaces the plan archived in `2026-11-12-rust-clean-architecture`, which was never implemented. Main differences: four ports instead of six, no generic use cases for synchronous ports, dead code goes first, and engine simplification is a separate change.

Size today, without tests: 11,028 lines. Moving files saves nothing. The saving comes from deleted and merged code: about 200 lines here and about 700 to 800 in `simplify-presence-engine`. These are estimates, not acceptance criteria.

## Goals / Non-Goals

**Goals:** domain and application code compiles and is tested without Tauri, Discord, the network or a desktop; every commit builds, passes the tests and can be reverted alone; an unchanged frontend contract.

**Non-Goals:** any change a user could notice; a dependency-injection framework; a workspace with one crate per layer.

## Decisions

### 1. Layers

```mermaid
flowchart LR
  UI["React UI"] -->|commands| I["interface: commands, tray, UI notifier"]
  I --> A["application: engine, watcher, state, rule edits, updates, ports"]
  A --> D["domain: rules, catalog, presence, privacy, title parsing"]
  F["infrastructure: Discord, Windows and Linux detection, store, hook server, logger"] -->|implements ports| A
  F --> D
  I -->|simple system calls| F
  L["lib.rs"] -.->|builds and connects| I
  L -.-> A
  L -.-> F
```

### 2. Four ports

| Port | Kind | Why it exists |
|---|---|---|
| `ActivitySource` | `poll(rules, mode) -> Activity`, synchronous | Windows and Linux differ, and the watcher loop has no tests |
| `UiNotifier` | `Arc<dyn>` | Sends events and refreshes the tray; a recording fake makes the engine's output testable |
| `ConfigStore` | `Arc<dyn>` | Saves rules and settings; lets rule edits be tested without an `AppHandle` |
| `EngineLookups` | async, generic | Discord application details and Claude Code metadata; keeps engine tests off the network and disk |

`Activity` holds the detected window (or none), the idle time and whether the app's own window has focus. Each source gets the catalog when it is built and reports its detection status itself.

Synchronous ports are `Arc<dyn …>`: generics would make `interface/` name concrete adapters, as `interface/update.rs` has to do today.

Rejected: separate rule and settings repositories (one store, loaded once in `lib.rs`), a port for the Discord lookup alone (one caller), and a presence-publisher trait (next decision).

### 3. The Discord boundary is the existing channel

`DiscordHandle` is already a `std` channel plus a connection flag. It moves with `EngineCommand` to `application/`, together with a function that creates the channel. The adapter keeps the rest of `ConnectionState` (restart, outage, generation) and gets the receiving end when its thread starts; a test holds that end and reads the commands. The adapter reports back through a callback with `DiscordEvent` (`Ready(user)`, `Lost`), so `AppHandle`, `AppState` and `block_on` leave `discord.rs`.

Everything a new Discord client could break stays in `infrastructure/discord.rs`: finding the pipe, retries, handshake, reconnects, changing the application id. `discord-presence` 3.2.0 checks that the pipe exists and then opens it. The same pattern is reported to fail with Discord's new Rust client in another library. That is not proven for this app; the test is listed under "Tracked separately" in `fix-app-identity`.

### 4. State

`AppState` becomes `application/state.rs`: rules, settings, current presence, connection and Claude Code status behind a `std::sync::RwLock`. No caller holds the lock across an `await`, so most accessors stop being async.

Three things leave it, because they would pull `infrastructure/` into `application/`: the listener manager, the hook token and the inspection of Claude Code's settings file. `lib.rs` owns them, and the Claude Code and settings commands call them.

Start order: create the channel, build the state with the handle, then start the Discord thread. Today the thread starts first, so a fast "ready" event can find no state.

`UiNotifier` receives the finished data for the tray (`TraySnapshot`), never the state. With a `std` lock, a notifier that reads the state while a caller holds the lock would block forever.

### 5. Where files go

| Now | Goes to |
|---|---|
| `models/types.rs` | `domain/{rule,settings,presence,claude_code}.rs`, `application/{state,error}.rs`, `application/discord.rs` (handle and commands), `application/events.rs` (`EngineEvent`) |
| `services/app_registry.rs` | activity text to `domain/presence.rs`, reading `apps.json` to `infrastructure/catalog.rs`; `lib.rs` passes the catalog on |
| `hook_endpoint_url`, `truncate_for_log` | `domain/claude_code.rs`, `domain/text.rs` |
| `models/presets.rs` | `domain/rule.rs` |
| `services/engine.rs` | pure functions to `domain/`, loop to `application/engine.rs`, HTTP to `infrastructure/lookups.rs` |
| `services/{title_parser,ide_registry,activity_builder}.rs`, `models/ide.rs` | `domain/ide/`, unchanged |
| `services/watcher.rs` | `application/watcher.rs`, `infrastructure/activity/windows.rs` |
| `services/linux/` | `infrastructure/activity/linux/` |
| `services/{discord,claude_code_server,claude_code_config,claude_code_metadata,detection_status,logger}.rs` | `infrastructure/` |
| `commands/system.rs` | `interface/commands/system.rs`, `infrastructure/processes.rs` |
| other `commands/*.rs` | `interface/commands/` |

### 6. Changes to the layer rules (D2)

`.agents/AGENTS.md` gets three adjustments:

- `interface/` may call an `infrastructure/` function directly when there is no rule to apply: autostart, process list, platform status, Claude Code hook files and listener. Otherwise each needs a use case that only passes the call on.
- `application/` may use the `log` macros.
- The list of ports names the four above instead of a presence publisher and two repositories.

### 7. The rule is a test

`src-tauri/tests/integrity/layers.rs` reads the files in `domain/` and `application/` and fails on a forbidden path. For `domain/`: any crate except `std` and `serde`, and any other layer. For `application/`: `tauri`, `windows`, `reqwest`, `discord_presence`, `std::process`, `std::fs`, `crate::infrastructure`, `crate::interface`. Code inside `#[cfg(test)]` is skipped: domain tests may parse JSON. A test is enough at this size; crates per layer would complicate the Tauri build.

### 8. What stays although it looks unused

`PresenceState`, `last_error` and `reconnect_attempts` are part of the frontend contract and of `main-window`. Removing them needs its own change.

## Risks / Trade-offs

- [Windows never compiles the Linux code] A step that touches Linux files merges only after `verify.yml` passes on Ubuntu. The Linux parsers have no Unix imports, so they are compiled for tests on every system.
- [Log tags change silently] `component_tag` recognizes module paths such as `::services::watcher`. Moved modules would all become `[App]` while the current tests still pass, because they use fixed strings. Each tagged module gets a test with `module_path!()`, and `component_tag` changes in the same commit that moves the module. The Windows detection file keeps the tag `[Watcher]`.
- [Relative paths break on a move] `include_str!` of `apps.json`, the tray icon and `#[path]` of the engine tests depend on folder depth.
- [Status written late] The Claude Code listener writes its status while it holds its own lock. If the status were written after releasing it, two quick changes could end with the older one. The status callback therefore runs under the lock.
- [Two ways to change sharing] The tray toggle does not restart the Claude Code listener; saving settings does. Keep them separate.
- [The engine still spawns timers] It uses `tokio::spawn` in `application/` until `simplify-presence-engine` replaces the timers. The layer test does not check spawning until then.

## Migration Plan

One commit per task group. No data migration; rollback is reverting commits, newest first.

## Maintainer decisions

Accepted as recommended on 2026-12-25.

- **D2**: accept the three changes to the layer rules in decision 6 (recommended).
