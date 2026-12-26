# Better Rich Presence: Games

Discord recognizes thousands of games and shows them by itself: with their own name and artwork, and with extras such as Join when the game offers them. Better Rich Presence leaves those games to Discord. While you play one, it shows nothing, so your friends see "Playing Rocket League" once, from Discord.

---

## 1. What happens

| You… | Discord shows |
| --- | --- |
| use Firefox | Firefox, from Better Rich Presence |
| start Rocket League | Rocket League, from Discord. Better Rich Presence clears its status at once |
| switch to Firefox while the game runs | Rocket League. The game stays until you close it |
| leave the keyboard alone and play with a controller | Rocket League. No "Away" message appears |
| have two games open and close one | The other one. The pause ends when both are closed |
| close the game | the app you use now, after the usual delay before switching |

While a game runs:

- The band at the top of the window and the tray read **Paused for a game**.
- Rules, the Priority list, the away message, and Claude Code sessions wait. They come back when the game closes.
- A rule for a game has no effect. In Priority list mode the next app in the list is used.

A game that only runs in the background, without ever having been in front, does not pause anything. It is still never shown by Better Rich Presence.

## 2. Turning it off

**Settings → Discord → Let Discord show my games** is on by default. Turn it off to have Better Rich Presence show games like any other app, for example with your own text. Discord may then show the same game a second time.

## 3. What Discord needs

Better Rich Presence cannot see whether Discord really shows a game. If nothing appears while you play, check in Discord:

- **User Settings → Activity Privacy:** sharing your activity must be on. Better Rich Presence needs this too.
- **User Settings → Registered Games:** the game must be detected, and its detection must not be turned off.

The names of these pages can differ a little between Discord versions.

## 4. Which games are recognized

The list is [`src-tauri/assets/games.txt`](../src-tauri/assets/games.txt), about 11,000 executables. It is made from the list Discord's own client uses, so a game on it is one Discord can show.

```text
rocketleague.exe
repo/repo.exe
javaw.exe	net.minecraft.client.main.main
```

- **A name alone** (`rocketleague.exe`) matches that file in any folder.
- **A folder and a name** (`repo/repo.exe`) match only in that folder. 412 file names belong to more than one game; `game.exe` belongs to 192.
- **A name and an argument**, separated by a tab, match only when the program was started with it. `javaw.exe` is Minecraft only then.

An app in [`apps.json`](../apps.json) is never treated as a game. Krita is on Discord's list, for example, and is still shown as an app. Programs that Discord marks as launchers, such as Steam, the Epic Games Launcher, and the Riot Client, are not games either. Discord's list also has about 50 tools, such as GameMaker, RPG Maker, Substance Painter and VEGAS Pro. The script leaves them out by name (`TOOLS`), because people keep them open while they work. It also leaves out five games that Discord knows only by a file name a common program has too (`SHARED_FILE_NAMES`), such as `exodus.exe`: those games are shown like any other app.

### Limits

- **A game that is not on the list** is shown by Better Rich Presence like any other app. New games join the list with the next release.
- **Linux without focused-window detection:** the app cannot tell which program is in front, so it never shows a game but does not pause for one. Settings names the detection in use.
- **Modded Minecraft** can start in a way that neither Discord nor this list recognizes.
- **On Linux**, games that run through Proton or Wine are recognized by their Windows name. Few native Linux games are on Discord's list.

## 5. Privacy

- Nothing is downloaded while the app runs, and nothing about your games leaves your computer.
- To recognize a game, the app reads the path of the program in front and, in Priority list mode, of running apps in your list. It reads their launch arguments only when the list asks for them, or to find the Windows program behind Wine and Proton. None of it is stored, logged, or sent.

---

## 6. Updating the list

```bash
npm run games:generate
```

The script [`scripts/generate-game-list.mjs`](../scripts/generate-game-list.mjs) downloads Discord's list and writes `games.txt`. Run it when you prepare a release, look at the difference, and commit the file. Do not edit it by hand.

- The address it reads is not documented by Discord and can change. The committed list keeps working if it does.
- Discord's list also holds the Application ID of every game. Those are developer credentials under Discord's Developer Terms and must never be committed, so the script drops them. A test fails if a long number appears in the file.

## 7. How it works

```mermaid
flowchart TD
    poll["Every 2 seconds: which program is in front?"] --> known{"In apps.json?"}
    known -- yes --> app["An app"]
    known -- no --> list{"In games.txt?"}
    list -- no --> app
    list -- yes --> game["A game: remember its process"]
    game --> pause["Clear our status<br/>Band: Paused for a game"]
    pause --> alive{"Still running?"}
    alive -- yes --> pause
    alive -- no --> app
    app --> show["Show it on Discord as usual"]
```

| Part | File |
| --- | --- |
| Reading the list and matching a program | `src-tauri/src/domain/games.rs` |
| "Our catalog comes first" | `AppCatalog::is_game` in `src-tauri/src/domain/catalog.rs` |
| Order: game, away, Claude Code, window | `src-tauri/src/domain/decision.rs` |
| Start and end of the pause | `WindowWatcher` in `src-tauri/src/application/watcher.rs` |
| Clearing, and settling afterwards | `on_game` in `src-tauri/src/application/engine.rs` |
| Program in front, launch arguments, "still running" | `src-tauri/src/infrastructure/activity/` |

The behavior is specified in the `native-games` capability in [`openspec/`](../openspec/).
