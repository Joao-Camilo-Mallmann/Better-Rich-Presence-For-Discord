# Design

## Context

Starts after `layer-rust-backend` is merged: the loop is then in `application/engine.rs`, behind ports, with its old logic.

## Goals / Non-Goals

**Goals:** every loop behavior has a test; one decision point; less code; every behavior change is listed here and has a scenario.

**Non-Goals:** changing the 15-second limit, the settle delay or the title-privacy rules; supporting custom images for VS Code windows.

## Decisions

### 1. Tests before changes

The loop cannot be tested with a controlled clock today: the timers use Tauri's runtime and timestamps come from the system clock. After `layer-rust-backend` the timers use Tokio. This change passes the wall clock in as a function and turns on Tokio's paused time in tests. The tests are written against the old logic and committed first. A later commit may change an expected result only for a row in decision 4.

### 2. One decision, one publisher

```mermaid
flowchart TD
  E["Event: window, idle, Claude hook, pin, settings, application id, tick"] --> S["Update state"]
  S --> D{"decide(state)"}
  D -->|"idle"| P1["Idle"]
  D -->|"Claude outranks the window"| P2["Claude Code"]
  D -->|"window can be shown"| P3["Window"]
  D -->|"hidden app or no app"| P4["Clear"]
  D -->|"no window seen yet"| P5["Default"]
  P1 --> W{"When?"}
  P2 --> W
  P3 --> W
  P5 --> W
  P4 --> N["Clear now"]
  W -->|"new window"| T["Settle delay, then rate limit"]
  W -->|"other events"| R["Rate limit"]
```

`decide` is a pure function in `domain/`. It returns the source, not the finished text, because the Discord name lookup happens in between and is asynchronous.

Its input is small: `idle`, the active Claude Code session and whether it outranks the window, and the window as `None`, `Hidden` or `Shown`. Finding out whether a window is hidden is also pure. Advancing the editor clock stays in the loop, next to the window event. `priority-info` is sent by the publish step: cleared when Claude Code is shown, the window's own note when a window is shown.

The timing depends on the event **and** on what changes:

| Event | Result | Timing |
|---|---|---|
| New window, Claude Code does not outrank it | Window | Drop a waiting Claude Code update, restart the settle delay |
| New window, Claude Code outranks it | Claude Code | Cancel the settle delay; at once, within the rate limit |
| Hook event, pin, settings or rules, Claude Code outranks | Claude Code | The same |
| Claude Code was shown and ended, expired, or is outranked after a rules or settings change | Window | At once, within the rate limit |
| Hook event, pin, disconnect or expiry while Claude Code is not shown | Unchanged | A running settle delay continues |
| Settings or rules change, Claude Code does not outrank | Window | At once, within the rate limit |
| Application id changes | Current source | At once; the rate limit starts again, because it is a new Discord client |
| User goes idle | Idle | Cancel the settle delay; within the rate limit |
| Input resumes, or idle detection is turned off while idle | Current source | At once, within the rate limit; restart the elapsed time |
| Window is hidden, or no app, while not idle | Clear | At once, outside both; drop anything waiting |
| Discord reconnects | Current source | At once, outside the rate limit; nothing when cleared |
| Sharing is turned on | Current source, also the idle message | At once, outside the rate limit; nothing when cleared |
| Any event while idle that has no row of its own above | Unchanged | Only the state is updated; the idle message is not sent again |

The check that skips a presence equal to the current one must not apply to a reconnect or to sharing being turned on: while sharing is off the engine keeps updating its current presence, so it would find nothing new and send nothing. The engine therefore remembers whether the current presence was sent, and an unsent one always goes out.

State kept between events: whether the current presence was sent, the last window, the last source, one settling presence with its deadline, one waiting presence with its deadline, the editor clock, and "cleared" as its own value instead of a default presence.

The two deadlines are `sleep_until` branches of the loop. This removes both timer tasks, their channels and the generation counter.

### 3. One application id

`effective_application_id(rule, catalog, settings)` runs once, when a presence is prepared. After that every part of the engine and the state holds a real id or "none", never the placeholder `0`. Today the Discord thread reads `0` as "stop the client but keep running"; that becomes its own command, `StopClient`, for a build without an id when the user removes theirs.

### 4. Behavior: what changes and what stays (D3)

| | Today | Decision |
|---|---|---|
| B | After a hidden app, going idle and coming back publishes "Browsing the PC" | **Correct**: decide again from the current window |
| C | A hidden app that appears while idle removes the idle message, and coming back restores the older app | **Correct**: idle stays until input resumes, then decide again |
| D | Going idle drops a window that was still settling; coming back shows the one before it | **Correct**: same rule |
| E | Turning sharing on while the presence is cleared sends the default presence, because the state resends its last data | **Correct**: stays cleared. Sending also reveals that the user is active in a hidden app. The engine, not the state, sends when sharing turns on, from the window and from the tray |
| G | After idle the editor timer restarts, then jumps back at the next file change | **Correct**: coming back restarts the editor clock too. Other apps must not inherit the start time of the idle message, which a plain recalculation would do |
| K | If idle detection is turned off before the return from idle was reported, the return is ignored and the engine stays idle until the setting is turned on again | **Correct**: a return from idle always counts, and turning the setting off while idle decides again at once |
| P | The "shown instead of" note in the Now view can stay after Claude Code takes over on a window change; only three of the takeover paths clear it | **Correct**: every takeover clears it |
| F | A title that changes at every poll is never published with the default settle delay | Keep; changing it affects flicker |
| H, I | The editor clock resets on any other window; a normal app can inherit a running timer | Keep |
| L | A Discord name lookup can hold the loop for 3 seconds, and a failure is remembered | Keep |
| N | A rule's own image is ignored for VS Code windows but not for other editors | Keep; it is a feature request |

### 5. One title parser

`domain/editor.rs` gets a VS Code mode. It is chosen by the **title suffix** (` - Visual Studio Code`, ` - Cursor`, …), not by the program. A VS Code title without the suffix keeps using the general rules, as today. The mode removes remote suffixes before splitting, splits only at ` - `, keeps paths and dirty markers as the old parser does, and never swaps file and workspace. Calling the general parser for VS Code titles would break these real titles:

| Title before ` - Visual Studio Code` | Must stay (file, workspace) |
|---|---|
| `lib.rs - crate [Dev Container: Rust - 1.80]` | `lib.rs`, `crate` |
| `Settings - next.js` | `Settings`, `next.js` |
| `notes — draft.md - docs` | `notes — draft.md`, `docs` |

One builder makes the presence for both modes. In VS Code mode it takes the editor's name and icon from the suffix, so a program outside the catalog still works, Insiders still shows "Visual Studio Code", and a rule's own image is still ignored (row N). The old parser is deleted only after both parsers give the same results for a shared list of titles.

### 6. What the window shows while cleared

The `presence-updated` event keeps sending the default presence when nothing is shown, as today, so the preview in the Now view does not change.

## Risks / Trade-offs

- [A behavior nobody listed changes] Tests come first and are reviewed as their own commit; a changed expectation without a row in decision 4 blocks the merge.
- [Paused time hides real timing] The manual check covers settle, rate limit and idle with real clocks.

## Maintainer decisions

Accepted as recommended on 2026-12-25.

- **D3**: accept the seven corrections (B, C, D, E, G, K, P) in decision 4 (recommended). Any row can be switched to "Keep" at the cost of an extra branch.
