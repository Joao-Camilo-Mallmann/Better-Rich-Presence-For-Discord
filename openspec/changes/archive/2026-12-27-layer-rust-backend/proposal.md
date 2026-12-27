# Proposal

## Why

The backend is hard to change safely. `models/types.rs` holds plain data next to `AppState`, which calls Tauri, the store plugin, the Discord thread, the tray and the Claude Code files. The Discord thread reaches back into `AppState`. The engine emits Tauri events, does HTTP and reads files. As a result neither the engine loop, the watcher loop nor the rule commands have a test. The migration to the layers in `.agents/AGENTS.md` has started; this change finishes it.

It is the second of four changes (roadmap in `fix-app-identity`) and changes no behavior.

## What Changes

- Delete code that nothing uses, before moving anything.
- Move all code into `domain/`, `application/`, `infrastructure/` and `interface/`; remove `models/`, `services/` and `commands/`.
- Add four ports, only where an operating system split or a needed test requires one.
- Keep everything about the Discord connection in one adapter that knows neither Tauri nor the app state.
- Add a test that fails when `domain/` or `application/` import something they must not.
- Adjust the layer rules in `.agents/AGENTS.md` where they would force pass-through code.

Not in this change: a simpler engine loop, a merged title parser, new features, new crates.

## Capabilities

### New Capabilities
- `backend-architecture`: The layer rules the backend keeps, and the parts that must stay replaceable.

### Modified Capabilities
<!-- None: no user-visible requirement changes. -->

## Impact

- **Backend**: every file under `src-tauri/src/` except the finished update slice moves, splits or shrinks.
- **Frontend**: none. Commands, arguments, payloads and event names stay the same.
- **Persisted data**: none.
- **Dependencies**: none added. `sysinfo` becomes a non-Linux dependency because Linux code does not use it.
