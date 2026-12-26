# Proposal

## Why

The engine loop decides what Discord shows, and nothing tests it. The block "show Claude Code or go back to the window" appears at least six times with small differences, the shared application id is worked out in several places, and two timers are passed through the code as task handles. Recent fixes had to be repeated in each copy. Some copies also disagree, which causes visible errors such as "Browsing the PC" appearing after a private app.

This is the third of four changes (roadmap in `fix-app-identity`) and the one that removes most code.

## What Changes

- Write tests for the loop as it behaves today, before changing it.
- Replace the repeated blocks with one decision ("what should be shown now?") and one place that publishes it.
- Replace the timer tasks and their channels with two deadlines in the loop.
- Work out the application id in one place.
- Merge the VS Code title parser into the editor parser, with the same results for every title.
- Correct seven inconsistencies, listed one by one in `design.md`, and keep the other oddities as they are.

## Capabilities

### New Capabilities
- `presence-engine`: When the engine publishes, waits, clears and restores a presence.

### Modified Capabilities
- `linux-activity-detection`: Coming back from idle shows the current state instead of the previous presence.

## Impact

- **Backend**: `application/{engine,state,discord}.rs`, `infrastructure/discord.rs`, `domain/ide/`, `domain/editor.rs`, new `domain/engine_decision.rs`. Expected size of the engine and its helpers: about 2,500 lines to about 1,800, an estimate.
- **Dependencies**: Tokio's `test-util` feature, for tests only.
- **Frontend and saved data**: none.
- **Visible to users**: the seven corrections.
