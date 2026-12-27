# How It Works

Two diagrams explain the app: how the window you use becomes a Discord status, and how the code is divided. Click a diagram to open it at full size.

## 1. From your window to Discord

[![Presence flow: the activity source is polled every 2 seconds, the watcher reports changes, the engine decides what to show, waits for the settle delay and the 15-second limit, and the Discord thread sends it.](diagrams/presence-flow.png)](diagrams/presence-flow.svg)

**Example: you switch from Chrome to VS Code** (**App I'm using**, default timing)

1. Within 2 seconds, the next poll sees VS Code and the watcher reports a new window.
2. The engine picks what to show. The first match wins: a game you play (Discord shows it, so nothing is sent), your away message, a Claude Code session, the window's app, or nothing.
3. VS Code has to stay the current window for 3 seconds, so quick switches do not flicker.
4. The engine decides again and writes the card: app, project, file, and icon.
5. If Share is on, the card goes to Discord. Discord takes one update every 15 seconds, so a newer card may have to wait, and only the newest one does.

With **My list first**, which is the default, the app shows the highest app in your list that is running. Changing the focused window may then change nothing.

A hidden app, a private window without a rule, or no app at all clears the status at once, without waiting.

## 2. The layers and the app picker

[![Layers: interface and infrastructure use application and domain, application uses domain, and domain uses nothing. Below, how the app picker merges running and installed apps and how a chosen app is saved as a rule.](diagrams/layers-and-app-picker.png)](diagrams/layers-and-app-picker.svg)

The layer rules are in [.agents/AGENTS.md](../.agents/AGENTS.md), and `cargo test` checks what `domain/` and `application/` may import.

## Where to change what

Paths are relative to `src-tauri/src/`.

| To change | Look in |
| --- | --- |
| How the current window is detected | `infrastructure/activity/` |
| What wins: a game, away, Claude Code, or the window | `domain/decision.rs` |
| Which rule applies to an app | `domain/rule_match.rs` |
| When a window title may be shown | `domain/title_privacy.rs` |
| The preview while an app is edited | `domain/rule_preview.rs` |
| The text and images of the card | `domain/window_presence.rs` |
| Waiting and the 15-second limit | `application/engine.rs` |
| The connection to Discord | `infrastructure/discord.rs` |
| Which apps the picker offers | `domain/discovery.rs`, `infrastructure/installed_apps/`, `infrastructure/processes.rs` |

## Keeping the diagrams up to date

When a change alters this flow, update the diagram in the same pull request. The SVG files in `docs/diagrams/` are the source: edit the SVG, then export it again to the PNG with the same name.
