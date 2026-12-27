## 1. Game list

- [x] 1.1 `scripts/generate-game-list.mjs` and `npm run games:generate`: read Discord's list, keep Windows and Linux executables that are not launchers, drop IDs and names, write `src-tauri/assets/games.txt`
- [x] 1.2 `domain/games.rs`: whole-folder matching, launch arguments, unknown paths, with tests
- [x] 1.3 Integrity test for the committed list: format, no IDs, known games present

## 2. Pause

- [x] 2.1 Setting `let_discord_show_games`, on by default and for older settings files
- [x] 2.2 `decide()` puts a game first; engine clears, stays quiet, and settles afterwards, with engine tests for every scenario
- [x] 2.3 `WindowWatcher` starts, holds and ends the pause and never reports a game as a window
- [x] 2.4 Windows and Linux activity sources: focused game, "is it still running", games left out of the Priority list
- [x] 2.5 `AppState`: `PausedByGame` while connected, also after a reconnect

## 3. Window

- [x] 3.1 The setting in the Discord group of Settings
- [x] 3.2 Now view while paused
- [x] 3.3 `game` flag for the picker; games are marked and cannot be added

## 4. Verification

- [x] 4.1 `cargo fmt --all --check`, `cargo clippy`, `cargo test --locked`, `bun run build`, `bun run compiler:check`, `bun run test`
- [x] 4.2 Type check of the Linux code; `verify.yml` green on both systems
- [x] 4.3 `openspec validate native-game-status --strict`

## 5. Checks in the running app

- [ ] 5.1 Windows: start a game, switch windows, close it; band, tray and Now view
- [ ] 5.2 Discord profile during a game: the game's own status shows and nothing from Better Rich Presence
- [ ] 5.3 Linux: a native game and one under Proton

## 6. Documentation

- [x] 6.1 `docs/Games.md`: what happens, which games are recognized, what Discord needs, limits, how to update the list
- [x] 6.2 `README.md` (feature and question), `CONTRIBUTING.md` and `docs/Releasing.md` (updating the list)
- [x] 6.3 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise)
