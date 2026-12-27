## MODIFIED Requirements

### Requirement: Apps view
The Apps view SHALL list the configured apps in the user's order under "Your list", including the Claude Code entry, and SHALL say that apps show on Discord without being in the list. Each row shows the icon, the name, a one-line preview of the text, a switch and an edit control; an app that is switched off reads "Hidden from Discord". The Claude Code entry has no edit or remove control. An app without an icon SHALL show the first letter of its name.

Positions, move controls and dragging SHALL be offered only where order has an effect: in "My list first", and in "App I'm using" while Claude Code and an app it can run in (a terminal or the Claude app) are both in the list. There, while the list is not filtered, the user SHALL be able to move an app by dragging its card from anywhere on the row, by the move up and down controls, by typing a new position, and by pressing Alt+Up or Alt+Down while the row has focus. The search field SHALL be shown from 8 apps on. A change that cannot be saved SHALL be reported in the view and SHALL change nothing.

#### Scenario: Add an app
- **WHEN** the user selects "Add app" and picks a running app
- **THEN** the app is added to the end of the list without text of its own, its card is brought into view with the editor open, and a note says how to hide it or move it up
- **AND** the note is gone after the next change

#### Scenario: Search
- **WHEN** the user types in the search field
- **THEN** only apps whose name or process name contains the text are listed, and reordering (including dragging) is disabled until the search is cleared

#### Scenario: No apps yet
- **WHEN** the list has only the Claude Code entry
- **THEN** the view reads "Nothing to set up", explains that apps already show, that password managers and private windows of Firefox and Edge stay hidden and other browsers show without the page, and offers "Add app"

#### Scenario: Claude Code entry
- **WHEN** the Apps view lists the Claude Code entry
- **THEN** it shows the Claude Code icon (`claude.png`), the name `Claude Code`, the switch, and no edit or remove control

#### Scenario: Claude Code entry shows live activity
- **WHEN** a Claude Code session is active
- **THEN** the entry's preview line shows the live Claude Code presence lines (for example `Editing main.rs · my-project`) and updates as hook events arrive
- **AND** with no active session it shows `Shows only while you code`

#### Scenario: Drag a card to a new position
- **WHEN** the user presses on the row of the fourth app, moves the pointer up past the second app and releases
- **THEN** the app becomes second, the apps in between move down one place, and the new order is saved

#### Scenario: Click still opens the editor
- **WHEN** the user clicks an app's row without moving the pointer
- **THEN** the editor opens, or closes and keeps what was typed, and the order does not change

#### Scenario: Editor never starts a drag
- **WHEN** the editor of an app is open and the user presses in one of its fields, its buttons or its text and moves the pointer
- **THEN** no drag starts, and text can be selected as usual

#### Scenario: Cancel a drag
- **WHEN** the user presses Escape while dragging a card
- **THEN** the card returns to its place and the order does not change

#### Scenario: Keyboard move
- **WHEN** an app's row has focus and the user presses Alt+Down
- **THEN** the app moves down one place, focus stays on its row, and the new position is announced to assistive technology

#### Scenario: Order without an effect
- **WHEN** "App I'm using" is selected and neither a terminal nor the Claude app is in the list
- **THEN** the rows have no position and no move controls

#### Scenario: Saving fails
- **WHEN** the user adds an app or saves an edit and the list cannot be written
- **THEN** the view says that nothing was changed, and the text in an open editor stays

#### Scenario: Unsaved text
- **WHEN** the user typed text in one app's editor and then picks another app in "Add app"
- **THEN** both editors are open and the typed text is still there

#### Scenario: Switched off while editing
- **WHEN** the editor of an app is open, the user switches the app off and selects Save
- **THEN** the app stays hidden

### Requirement: App editing
The editor of an app SHALL start with a preview of what friends see for the text being edited, drawn like an activity on Discord and kept up to date with every change. The backend SHALL make the preview with the same rules as the presence it publishes, from an invented window title, never from a real one. Without a preview, editing SHALL still work.

Below it, the choice "Text" SHALL offer "Automatic" and "My own". "My own" SHALL show the fields First line and Second line, empty where the text is still the default. Switching to "Automatic" SHALL keep what was typed until the user saves or cancels, and saving it SHALL save both lines empty. With "My own", one button SHALL add the placeholder that is useful for the app at the cursor of the line last edited (Second line when neither was edited): "Add file name" (`{file}`) for editors, "Add window title" (`{title}`) for other apps, and none where the title would always be left out.

Name, Image, Discord application ID and the process the app matches SHALL be under "More options", and the application ID SHALL be marked optional. "More options" SHALL start open when Image or the application ID is in use. An empty Image SHALL mean the app's icon. An image address SHALL not be loaded before the user has left its field. Remove SHALL always be available; Save and Cancel SHALL take the place of Done once something was changed. Opening an editor SHALL bring its card into view. All labels SHALL be in English.

#### Scenario: Nothing to fill in
- **WHEN** the user opens the editor of an app that was added and never edited
- **THEN** the preview shows the app's name and its automatic text, "Automatic" is selected, no text field is shown and the buttons are Remove and Done

#### Scenario: The preview follows the text
- **WHEN** the user selects "My own" for Spotify and types `Friday mix` in First line
- **THEN** the preview shows the line `Spotify - Friday mix` before anything is saved

#### Scenario: Save an edit
- **WHEN** the user changes the first line and selects Save, or presses Enter in the field
- **THEN** the change is saved and the row's preview line shows the new text

#### Scenario: Cancel an edit
- **WHEN** the user changes a field and selects Cancel
- **THEN** the change is discarded and the edit form closes

#### Scenario: Back to automatic text
- **WHEN** an app has text of its own and the user selects "Automatic" and Save
- **THEN** both lines are saved empty and Discord shows the automatic text

#### Scenario: Insert a placeholder
- **WHEN** the user types `Reading ` in Second line and selects "Add window title"
- **THEN** Second line reads `Reading {title}` and the cursor is after the placeholder

#### Scenario: No placeholder that does nothing
- **WHEN** the user selects "My own" for Windows Terminal or Google Chrome
- **THEN** no button to add a window title is shown

#### Scenario: Advanced fields are folded away
- **WHEN** the user opens the editor of an app that uses the automatic image and no application ID
- **THEN** Name, Image, Discord application ID and the matched process are hidden until the user opens "More options"

#### Scenario: Switched off app
- **WHEN** the user switches an app off while its editor is open and nothing was typed
- **THEN** the editor says the app is hidden and still offers Done, not Save

#### Scenario: Game that Discord shows by itself
- **WHEN** "Let Discord show my games" is on and the user opens the editor of a program whose file name alone tells that it is a game
- **THEN** the editor says that Discord shows the game by itself and names the setting, and offers only Remove and Done

#### Scenario: Picked app with advanced fields in use
- **WHEN** the user picks an app in "Add app" that is in the list with its own image or application ID
- **THEN** its editor opens with "More options" open

### Requirement: Window-title choice on the app card
With "Automatic" text, the editor of an app card SHALL offer a switch that decides whether the text names what is open: "Show the page you're on" for browsers, "Show what's playing" for media and "Show what's open" for other apps, with a sentence saying who can read it. It SHALL show the rule's `share_window_title`, or the setting "Show window titles on Discord" when the rule has none, and save `true` or `false` with the card's Save button. A rule whose switch was never used SHALL keep following the setting. The switch SHALL be offered only for catalog apps in the categories `browser`, `productivity`, `design`, `developer` and `media`, and among browsers only for `firefox`, `librewolf`, `zen` and `edge`. For any other browser the card SHALL say why the page is never shown.

#### Scenario: App that can show its title
- **WHEN** the user opens the editor of the Firefox card, whose rule never set a choice, and the setting is off
- **THEN** the switch "Show the page you're on" is shown and is off

#### Scenario: Choosing to show the title for one app
- **WHEN** the user turns the switch on for Firefox and saves
- **THEN** the preview has shown an example with a page title and the rule is saved with `share_window_title: true`

#### Scenario: Switched off again
- **WHEN** the user turns the switch on and off again and saves
- **THEN** the rule is saved with `share_window_title: false`, so turning the setting on later does not show the title of this app

#### Scenario: Locked app
- **WHEN** the user opens the editor of the Windows Terminal, Outlook or Google Chrome card
- **THEN** no switch is offered, and the Google Chrome card says that Chrome does not tell which windows are private

### Requirement: App picker
The app picker SHALL list running and installed apps that can be added, show running apps without waiting for installed ones, and close when the user presses Escape or clicks outside it. It SHALL offer a search by app name or process name and SHALL show every app in exactly one group: "Already in your list", "Games" (which cannot be added), "Open now", "On this computer" for installed apps the catalog knows, and "Other programs" for the rest. "Other programs" SHALL be folded, show how many there are, and be unfolded while there is a search text. File names SHALL be shown only for apps that share a name. An app counts as configured when an existing rule already covers it.

#### Scenario: Close with Escape
- **WHEN** the picker is open and the user presses Escape
- **THEN** the picker closes without adding an app, and "Add app" has the keyboard focus again

#### Scenario: Add an app that is not running
- **WHEN** the user searches for an installed app that is not running and selects it
- **THEN** a rule with its executable name and without text of its own is added to the end of the list

#### Scenario: Installed apps still loading
- **WHEN** the picker opens and installed apps are not ready
- **THEN** the running apps can already be searched and added, and the picker says it is still looking

#### Scenario: Unknown programs
- **WHEN** a driver tool that is not in the catalog is installed and not running
- **THEN** it is counted under "Other programs" and listed when the user opens that group or searches for its name

#### Scenario: Unknown program that is open
- **WHEN** a program that is not in the catalog has a window open
- **THEN** it is listed under "Open now"

#### Scenario: Pick an app that is in the list
- **WHEN** the user selects an app under "Already in your list"
- **THEN** the picker closes and that app's card is shown with its editor open

#### Scenario: App covered by another executable
- **WHEN** a rule for `teams.exe` exists and `ms-teams.exe` is installed
- **THEN** Microsoft Teams is under "Already in your list"

### Requirement: Presence mode selector
The Apps view SHALL offer the selector "What Discord shows" above the app list with exactly two options, "App I'm using" and "My list first", of which one is always selected. These are the names in the interface; the specs call the modes Dynamic and Priority list. Dynamic means Discord shows the app in focus and follows the user when they switch windows; a Claude Code session is shown only while the Claude desktop app or a terminal is in focus. Priority list means Discord shows the highest running app in the Apps list even when another app is in focus. One or two plain sentences below the selector SHALL always say what the selected mode does. Selecting an option SHALL save it immediately.

#### Scenario: Dynamic mode follows focus
- **WHEN** Dynamic is selected, Visual Studio Code and Firefox both have enabled rules, and the user switches from Visual Studio Code to Firefox
- **THEN** the presence changes to Firefox

#### Scenario: Dynamic mode during a Claude Code session
- **WHEN** Dynamic is selected, a Claude Code session is active, and the user switches from the Claude desktop app to Firefox
- **THEN** the presence changes to Firefox

#### Scenario: Priority list mode keeps the highest app
- **WHEN** Priority list is selected, Visual Studio Code is ranked above Firefox and both are running, and the user focuses Firefox
- **THEN** the presence keeps showing Visual Studio Code

#### Scenario: Selection is saved immediately
- **WHEN** the user selects Dynamic while Priority list was selected
- **THEN** the setting is saved without any further action and Dynamic is still selected after the app restarts

#### Scenario: Existing installation
- **WHEN** a user who had Max priority mode on opens the Apps view after updating
- **THEN** Priority list is selected

#### Scenario: The selected mode is explained
- **WHEN** "My list first" is selected
- **THEN** the text below says that Discord shows the top open app in the list even while another one is used, and the app in use when none is open

#### Scenario: Keyboard operation
- **WHEN** the selector has focus and the user presses the Left or Right arrow key
- **THEN** the other option becomes selected and focused
