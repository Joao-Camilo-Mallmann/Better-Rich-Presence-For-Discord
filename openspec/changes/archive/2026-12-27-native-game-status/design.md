## Context

The app publishes one Discord activity over local IPC. Discord also detects games on its own by comparing running programs with a list of executables. Both can be active at once, so the same game appears twice.

`PresenceState::PausedByGame` exists since the first version and is handled by the tray and the window, but no code sets it.

```mermaid
flowchart LR
    F["Focused window<br/>(every 2 s)"] --> G{"Is it a game?<br/>catalog, then games.txt"}
    G -- yes --> P["Playing<br/>until its process ends"]
    G -- no --> W["Window or Priority list"]
    P --> D{"decide()"}
    W --> D
    I["Away"] --> D
    C["Claude Code"] --> D
    D -- "1. playing" --> X["Clear our activity<br/>band: Paused for a game"]
    D -- "2. away" --> A["Away message"]
    D -- "3. session" --> S["Claude Code"]
    D -- "4. window" --> R["App presence"]
    X -.-> N["Discord shows the game itself"]
```

## Goals / Non-Goals

**Goals**

- Better Rich Presence never publishes a game that Discord shows itself.
- Working without a network request and without knowing anything about the user's library.
- One switch to go back.

**Non-Goals**

- Detecting whether Discord really shows the game. Discord offers no way to ask.
- Showing details of the game (map, score). That is the game's own Rich Presence.
- Recognizing games that are not on Discord's list.

## Decisions

### 1. The list Discord uses, shipped with the app

Discord serves the games it detects at `GET /applications/detectable` (13.5 MB, about 26,000 entries, 11,000 with executables). It needs no sign-in but is not documented.

A script reduces it to executable names (330 KB) and the result is committed. Updating it is part of preparing a release.

- **Downloading it while the app runs** was rejected: a large request to an undocumented address on every computer, and a failure mode the user cannot see.
- **Treating everything in a Steam library as a game** was rejected: when Discord does not know the game either, nobody would show it. It would also catch tools such as Wallpaper Engine.

The entries hold Discord Application IDs. The project never commits those, so the script drops them, together with the game names.

### 2. Names are compared with their folders

412 executable names belong to more than one game (`game.exe` to 192). Discord writes such entries with a folder: `repo/repo.exe`. A program matches when the end of its path equals an entry, whole folders only.

- An entry without a folder matches by file name. That is how Discord lists games with a unique name.
- When the path cannot be read, a file name counts only if it is an entry without a folder or if exactly one entry has it.
- Some entries also need a launch argument: `javaw.exe` is Minecraft only with `net.minecraft.client.main.Main`. The arguments are compared on this computer and never logged, stored or sent.
- Entries Discord marks as launchers are left out, so the Riot Client or Epic Games Launcher does not pause anything.
- About 50 entries are tools that stay open all day (GameMaker, RPG Maker, Substance Painter, VEGAS Pro). One of them would silence everything, so the script leaves them out by the name Discord gives them. Tools have no theme in Discord's data, which is how they were found, but many real games have none either, so the theme alone cannot decide.
- Five games are known only by a file name that a common program has too (`exodus.exe`, `jasp.exe`). They are left out as well: pausing for the program would be worse than showing the game.
- Windows games on Linux run under Wine or Proton, where the first argument holds the Windows path. It is compared too.

### 3. The app catalog comes first

Krita is on Discord's list and is not a game. A program that `apps.json` knows is never treated as one.

### 4. The pause lasts until the game closes

The window already promises "steps aside until it closes". Ending the pause with every Alt+Tab would add and remove a second activity all the time, and hide the game behind a browser in the profile.

Only a game that had focus starts a pause. A game that runs in the background, or a wrong match there, silences nothing. `WindowWatcher` remembers every game that had focus, also while the setting is off so that it takes effect at once, and asks the activity source each poll whether they still run. This costs one lookup per game.

### 5. A game is never a window

The watcher drops a focused game instead of reporting it as the current window. The engine therefore cannot publish it later, for example when the user opens Better Rich Presence and closes the game from there. In Priority list mode games are removed before the highest app is chosen.

When a game starts, the pause is reported before any window. When it ends, the new window is reported first, so nothing outdated is shown in between.

### 6. Playing comes before being away

Controllers do not count as input for the system, so someone who plays with one looks idle after five minutes. `decide()` checks for a game first, otherwise "Away" would replace nothing and appear beside the game.

### 7. A setting, on by default

Detection of a single game can be turned off in Discord, and some people prefer their own text for a game. They need a way back.

## Risks / Trade-offs

- **Another ordinary program on the list** pauses presence until it closes. The band says so, the setting turns it off, and the script has a list of exceptions.
- **Linux without focused-window detection** cannot tell that a game is in front. The game is never shown, but other apps still are.
- **Discord does not show the game although it is on the list** (detection is turned off for it, or fails): nothing is shown while playing. The Now view names the setting that brings the old behavior back, and `docs/Games.md` says what to check in Discord.
- **The list ages.** New games are missing until the next release and are shown by Better Rich Presence as before.
- **Modded Minecraft** may start another main class. Neither Discord nor this list recognizes it then.
- **Minecraft in the app picker** cannot be marked: its executable is `javaw.exe`, and the picker does not read launch arguments. A rule for it has no effect while the setting is on.
- **The address is undocumented** and may change. Only the script depends on it; the committed list keeps working.

## Migration Plan

`let_discord_show_games` defaults to `true` for settings saved by older versions. Rules for games stay in the list and apply again when the setting is turned off.

## Open Questions

- How Discord orders its own game status and ours when both are active could not be confirmed from its documentation. It has to be checked once in the running app (task 5.2).
