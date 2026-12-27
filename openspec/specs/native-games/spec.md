# native-games Specification

## Purpose
Defines how games that Discord shows by itself are recognized, that nothing is published while one runs, and how the user turns this off.
## Requirements
### Requirement: Discord shows games itself
While "Let Discord show my games" is on, the system SHALL NOT publish an activity for a game. When a game gets focus, it SHALL clear its own activity at once and publish nothing until that game's process ends, whichever window has focus meanwhile. With several games, the pause SHALL last until all of them have ended. Where the system does not report the focused window, games are not published but do not start a pause. The pause SHALL come before rules, Priority list, Claude Code sessions and the away message.

#### Scenario: A game gets focus
- **WHEN** Firefox is shown and the user starts Rocket League
- **THEN** the activity of Better Rich Presence is cleared and Rocket League is not published

#### Scenario: Looking at another window while playing
- **WHEN** a game had focus, is still running, and the user switches to Firefox
- **THEN** nothing is published

#### Scenario: The game closes
- **WHEN** the game's process ends and Firefox has focus
- **THEN** Firefox is published after the usual delay before switching, and the game is not

#### Scenario: Two games
- **WHEN** two games had focus and one of them closes
- **THEN** nothing is published until the other one closes too

#### Scenario: Playing with a controller
- **WHEN** a game is running after it had focus and no keyboard or mouse input arrives for longer than the time before away
- **THEN** the away message is not published

#### Scenario: A Claude Code session during a game
- **WHEN** a Claude Code session sends activity while the pause is active
- **THEN** nothing is published until the game closes

#### Scenario: A game with a rule
- **WHEN** Priority list is selected, a running game stands at the top of the list without having had focus, and Visual Studio Code is below it and running
- **THEN** Visual Studio Code is published

#### Scenario: Better Rich Presence is opened during a game
- **WHEN** the user opens the app's own window while a game runs and the game closes meanwhile
- **THEN** the game is not published

### Requirement: Games are recognized without a network request
The system SHALL recognize games with a list of executables shipped with the app. An entry SHALL match when the end of the program's path equals it in whole folders, ignoring case and the kind of slash. An entry that names a launch argument SHALL match only when the program was started with it. When the path is unknown, a file name SHALL match an entry without a folder, or an entry that is the only one with that name.

#### Scenario: A name several games share
- **WHEN** a program runs as `C:\Tools\MyEditor\game.exe` and the list has `elden ring/game.exe`
- **THEN** it is not a game

#### Scenario: A folder that ends like an entry
- **WHEN** the list has `repo/repo.exe` and a program runs as `C:\my-repo\repo.exe`
- **THEN** it is not a game

#### Scenario: Minecraft
- **WHEN** `javaw.exe` runs with the argument `net.minecraft.client.main.Main`
- **THEN** it is a game, and any other `javaw.exe` is not

#### Scenario: A Windows game on Linux
- **WHEN** a game runs under Proton and its first argument is `S:\common\REPO\REPO.exe`
- **THEN** it is a game

### Requirement: Known apps are not games
A program that the app catalog knows SHALL NOT be treated as a game.

#### Scenario: Krita
- **WHEN** Krita has focus, which Discord's list also contains
- **THEN** it is published like any other app

### Requirement: The window says that presence is paused
While presence is paused for a game and sharing is on, the status band and the tray SHALL read "Paused for a game", whether or not Discord is connected. The Now view SHALL explain that Discord shows the game instead of showing the preview.

#### Scenario: Reconnecting while paused
- **WHEN** Discord restarts while presence is paused
- **THEN** nothing is published and the band reads "Paused for a game" again

### Requirement: Setting for games
The Settings view SHALL offer "Let Discord show my games", on by default and for settings saved by earlier versions. With it off, games SHALL be treated like any other app.

#### Scenario: Turned off during a game
- **WHEN** the user turns the setting off while a game has focus
- **THEN** the pause ends and the game is published like any other app

#### Scenario: Turned on during a game
- **WHEN** the user turns the setting on while a game runs that had focus
- **THEN** the pause starts at once, also while the app's own window has focus

### Requirement: Games in the app picker
The app picker SHALL mark games and SHALL NOT add them while the setting is on.

#### Scenario: A running game
- **WHEN** the picker is open and a game is running
- **THEN** the game is listed as a game, with the information that Discord shows it, and cannot be added

### Requirement: The game list holds nothing private
The committed list SHALL contain executable names and launch arguments only, without Discord Application IDs. Paths and launch arguments of the user's programs SHALL NOT be logged, stored or sent.

#### Scenario: Generated list
- **WHEN** the list is generated
- **THEN** it has no long numeric ID

