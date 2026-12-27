# main-window Specification

## Purpose
Defines how the main window is organized so a user can tell at a glance whether Discord shows their activity, manage which apps are shown and how, and change the app's behavior.
## Requirements
### Requirement: Single-row title bar
The main window SHALL show a title bar on one row at every window width from the minimum width up. It shows the app logo, the name "Better RPC", and the minimize, maximize/restore and close buttons. The title bar is a drag region for moving the window.

#### Scenario: Smallest window size
- **WHEN** the window is 360 px wide
- **THEN** the logo, name and the three window buttons appear on a single row

#### Scenario: Name does not follow the detected app
- **WHEN** the detected app changes from one app to another
- **THEN** the title bar still reads "Better RPC"

### Requirement: Maximize button reflects window state
The maximize button SHALL show a maximize icon and the label "Maximize" while the window is not maximized, and a restore icon and the label "Restore" while it is maximized, whichever way the window state changed.

#### Scenario: Maximized from the window manager
- **WHEN** the user maximizes the window with a window-manager shortcut or by double-clicking the title bar
- **THEN** the button shows the restore icon and its label reads "Restore"

### Requirement: Status band
Below the title bar the window SHALL show a full-width status band whose color and label state whether Discord shows the user's activity. The labels are "Live on Discord", "Sharing off", "Connecting to Discord", "Not connected to Discord" and "Paused for a game".

#### Scenario: Live
- **WHEN** sharing is on and the app is connected to Discord
- **THEN** the band uses the primary (Blurple) color and reads "Live on Discord"

#### Scenario: Sharing off
- **WHEN** the user has turned sharing off
- **THEN** the band uses the yellow color and reads "Sharing off", whatever the connection state

#### Scenario: Discord not reachable
- **WHEN** sharing is on and the app is not connected to Discord
- **THEN** the band uses a dark color with a red indicator and reads "Not connected to Discord"

#### Scenario: Waiting for Discord
- **WHEN** sharing is on and the connection is waiting for Discord to become ready
- **THEN** the band reads "Connecting to Discord"

#### Scenario: Paused for a game
- **WHEN** sharing is on and presence is paused because a game shows its own status
- **THEN** the band reads "Paused for a game"

### Requirement: Global share switch
The status band SHALL hold a switch labelled "Share" that turns sharing on and off, and the change SHALL be saved immediately.

#### Scenario: Turn sharing off
- **WHEN** the user turns the Share switch off
- **THEN** the setting is saved and the band changes to "Sharing off"

### Requirement: Sharing off keeps the window editable
When sharing is off, the Apps and Settings views SHALL stay fully usable. Only the Now preview is dimmed, with a note that Discord shows nothing until sharing is turned on.

#### Scenario: Edit an app while sharing is off
- **WHEN** sharing is off and the user opens the Apps view
- **THEN** the user can add, edit, reorder, enable and disable apps

### Requirement: Three views
The window SHALL organize its content into three views, "Now", "Apps" and "Settings". In a window narrower than 840 px, tabs below the status band select one of the three, one view is shown at a time, and "Now" is shown when the window opens. In a wider window, "Now" SHALL always be shown on the left without a tab, and the tabs select "Apps" or "Settings" on the right, starting with "Apps".

#### Scenario: Switch views in a small window
- **WHEN** the window is 420 px wide and the user selects the "Settings" tab
- **THEN** the Settings view is shown, the tab is marked as selected, and the other views are hidden

#### Scenario: Wide window
- **WHEN** the window is 1000 px wide and the user selects the "Settings" tab
- **THEN** the Now view is on the left, the Settings view on the right, and there is no "Now" tab

#### Scenario: Change of size while editing
- **WHEN** the user types in an app's editor and makes the window narrower or wider than 840 px
- **THEN** the Apps view stays selected, and the editor is open with the typed text

#### Scenario: Change of size with a dialog open
- **WHEN** "Add app" is open in a wide window and the window becomes narrower than 840 px
- **THEN** the dialog stays visible and the window keeps answering

#### Scenario: Return to a view
- **WHEN** the user scrolls a view, selects another tab and comes back
- **THEN** the view opens at its top

#### Scenario: Keyboard use
- **WHEN** a tab has keyboard focus and the user presses the left or right arrow key
- **THEN** focus and selection move to the previous or next tab

### Requirement: Now view
The Now view SHALL show a preview of the Discord profile card with the current activity, labelled "What friends see". When Priority list mode shows an app other than the one in focus, it SHALL also show which app is shown and which app is in focus. When one or more Claude Code sessions are active, the Now view SHALL display a live Claude Code chats list showing each chat's title, project, git branch, model, and current activity, allowing the user to pin a chat or return to auto-follow.

#### Scenario: Activity detected
- **WHEN** an app with a rule is detected
- **THEN** the preview shows the app's icon, name, both presence lines and the elapsed time

#### Scenario: Priority override
- **WHEN** Priority list mode shows Visual Studio Code while Firefox is in focus
- **THEN** the Now view names Visual Studio Code as shown and Firefox as in focus

#### Scenario: Active Claude Code chats shown in Now view
- **WHEN** two Claude Code sessions are active
- **THEN** the Now view displays both chats with their metadata and activity below the preview card
- **AND** clicking a chat pins it as the active Discord presence, with an "Auto-follow" control to unpin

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

### Requirement: Settings view

The Settings view SHALL group settings under Startup, Claude Code, When you're away, Timing, Updates, Help and Activity detection, with a plain-language label and help text for each setting. Idle time and idle message are shown only while idle detection is on. The presence mode is not set here.

#### Scenario: Idle detection off

- **WHEN** idle detection is off
- **THEN** the idle time and idle message fields are hidden

#### Scenario: Updates group

- **WHEN** the user opens the Updates group
- **THEN** it shows the running version, the update state, a "Check now" or "Update now" button, and the "Check for updates" switch

#### Scenario: Reopen the first-run guide

- **WHEN** the user opens the Help group and selects "Open guide"
- **THEN** the first-run guide is shown again regardless of its saved completion state

### Requirement: Saving settings
The Settings view SHALL keep a "Save changes" button visible at the bottom. The button is enabled only when a setting differs from the saved value, and saving SHALL NOT change the Share switch or the presence mode.

#### Scenario: Nothing changed
- **WHEN** the user opens Settings without changing anything
- **THEN** the "Save changes" button is disabled

#### Scenario: Save after a change
- **WHEN** the user changes the idle time and selects "Save changes"
- **THEN** the settings are saved, the Share state is left as it is, and the button is disabled again

#### Scenario: Presence mode changed while Settings has unsaved edits
- **WHEN** the user edits the idle time, switches the presence mode in the Apps view, then selects "Save changes"
- **THEN** the idle time is saved and the presence mode chosen in the Apps view is kept

### Requirement: Keyboard-operable switches
Every on/off control in the window SHALL be a switch that can be focused with the keyboard, toggled with Space or Enter, and announces its on/off state to assistive technology.

#### Scenario: Toggle an app with the keyboard
- **WHEN** an app's enable switch has focus and the user presses Space
- **THEN** the app is enabled or disabled

### Requirement: Readable width when maximized
When the window is wider than the content needs, the views SHALL keep a centered column with a fixed maximum width instead of stretching to the window edges. Settings SHALL use two columns when each of them has at least the width of the smallest window.

#### Scenario: Maximized on a wide screen
- **WHEN** the window is maximized on a 1920 px wide screen
- **THEN** each side is centered in its part of the window and no wider than its maximum width
- **AND** the settings are in two columns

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

### Requirement: Native OS window title stays Better Rich Presence
The native OS window title (`document.title`) SHALL remain `"Better Rich Presence"` regardless of which third-party application is currently detected on Discord, while the custom in-app title bar continues to display `"Better RPC"`.

#### Scenario: Detected app changes
- **WHEN** the detected app changes to Visual Studio Code or Firefox
- **THEN** the native OS window title remains `"Better Rich Presence"`
- **AND** the custom in-app header continues to display `"Better RPC"`

### Requirement: Privacy group in the Settings view
The Settings view SHALL include a Privacy group with one switch, "Show window titles on Discord", bound to `share_window_titles`. The switch SHALL be off until the user turns it on. Its help text SHALL say that page, document and media titles become visible to everyone who can see the user's Discord status, and that browsers which cannot signal a private window never show page titles. The switch SHALL be saved with "Save changes" like the other settings.

#### Scenario: First time the group is shown
- **WHEN** the user opens Settings on a fresh install or after updating from a version without the setting
- **THEN** the "Show window titles on Discord" switch is off

#### Scenario: Turning the switch on
- **WHEN** the user turns the switch on and selects "Save changes"
- **THEN** `share_window_titles` is saved as `true` and the Status Preview shows the title text that Discord now receives

#### Scenario: Turning the switch off again
- **WHEN** the user turns the switch off and selects "Save changes"
- **THEN** the next presence contains no window-title text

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

### Requirement: Anchored utility controls

The title-bar minimize, maximize/restore and close buttons, the update-check action, and the first-run guide action SHALL remain visually anchored at their layout positions during hover and press interactions. Hover SHALL provide feedback without translating the control. Press SHALL simulate mechanical compression without moving the control's outer box.

#### Scenario: Hover over an anchored control

- **WHEN** the pointer enters a title-bar control, the update-check action, or the first-run guide action
- **THEN** the control remains at its original position and retains its dimensions
- **AND** hover feedback is shown without a positional transform

#### Scenario: Press an anchored control

- **WHEN** the user presses an anchored control
- **THEN** the control's outer box remains at its original position
- **AND** its shadow compresses inward while its icon or label shifts slightly within the box

#### Scenario: Disabled update action

- **WHEN** the update action is disabled while an update check or installation is in progress
- **THEN** it remains stationary and does not show hover or pressed feedback

### Requirement: Bounded numeric setting steppers

Numeric fields in Settings SHALL provide integrated increment and decrement controls that respect the field's configured minimum and maximum. The fields SHALL remain editable as number inputs. The displayed value SHALL be centered in a dedicated region that does not overlap the stepper rail, and its width SHALL adapt to the largest value permitted by the configured bounds. The adjacent stepper rail SHALL have a distinct background, a visible dividing border, and two equal vertically stacked button cells separated by a horizontal border. Hover SHALL NOT move or resize either button. Press SHALL provide mechanical feedback by compressing the button visually and moving only the inner chevron wrapper downward. Reduced-motion preferences SHALL suppress the inner movement. Directly entered values SHALL be normalized to the configured bounds when editing is committed, and Up/Down keyboard stepping SHALL obey the same bounds.

#### Scenario: Increment and decrement within bounds

- **WHEN** the user activates an increment or decrement control
- **THEN** the value changes by one without exceeding the configured minimum or maximum

#### Scenario: Stepper reaches a bound

- **WHEN** the current value equals the configured minimum or maximum
- **THEN** the corresponding decrement or increment control is disabled

#### Scenario: Direct entry is committed within bounds

- **WHEN** the user enters a value below the minimum or above the maximum and leaves the field
- **THEN** the committed value is clamped to the configured minimum or maximum

#### Scenario: Keyboard stepping stays within bounds

- **WHEN** a numeric field has focus and the user presses the Up or Down arrow key
- **THEN** the value changes by one where possible
- **AND** the value never moves beyond the configured minimum or maximum

#### Scenario: Direct numeric editing

- **WHEN** the user types a value, including a multi-digit value or a temporary empty draft
- **THEN** the input preserves the draft during editing
- **AND** a valid value is committed when editing ends

#### Scenario: Numeric value stays centered in its own region

- **WHEN** a user views or edits a numeric Settings field
- **THEN** the value is centered in a dedicated input region
- **AND** a visible border separates that region from the stepper rail
- **AND** the value never overlaps the stepper buttons

#### Scenario: Numeric display width follows the configured bounds

- **WHEN** a numeric field has a minimum or maximum that requires more digits
- **THEN** the value region is sized to fit the widest permitted value, including a sign when negative values are allowed
- **AND** changing the current value does not shift the stepper rail

#### Scenario: Stepper rail has distinct stacked buttons

- **WHEN** a numeric field is rendered
- **THEN** the stepper rail uses a distinct theme-aware background
- **AND** it contains two equal vertically stacked button cells with a visible horizontal separator

#### Scenario: Hover and press preserve the control anchor

- **WHEN** the pointer hovers over or presses either stepper button
- **THEN** the button's outer bounds and position remain unchanged
- **AND** hover changes only its visual treatment
- **AND** active press compresses the button and moves only the inner chevron wrapper downward

#### Scenario: Reduced motion disables the chevron movement

- **WHEN** the operating system requests reduced motion
- **THEN** pressing a stepper button does not translate its inner chevron wrapper

### Requirement: A double click acts once
When the Apps view changes after a click, the second click of a double click SHALL NOT act on the control that is under the pointer by then. A quick second click on the same control SHALL still work.

#### Scenario: Double click on Done
- **WHEN** the user double-clicks Done in an app's editor and another app's switch moves under the pointer
- **THEN** the editor closes and no app is switched on or off

#### Scenario: Double click on the arrow
- **WHEN** the user double-clicks an app's "Move up"
- **THEN** the app moves up and does not move back

#### Scenario: Double click in "Add app"
- **WHEN** the user double-clicks an app in "Add app" and a switch of the list is under the pointer when it closes
- **THEN** the app is added and no app is switched on or off

### Requirement: Unsaved text of an app is kept
Text typed in an app's editor SHALL stay until the user selects Save, Cancel or Remove, or closes the app. Closing the row or searching the list SHALL NOT discard it. A closed row with unsaved text SHALL say so.

#### Scenario: Row closed while editing
- **WHEN** the user types in an app's editor, clicks its row to close it and clicks it again
- **THEN** the closed row says that changes are not saved, and the typed text is there when it opens

#### Scenario: Searching while editing
- **WHEN** the user types in an app's editor, searches the list for another app and clears the search
- **THEN** the editor is open with the typed text

### Requirement: Focus stays in the list
After an app is removed, moved to either end, or given a typed position, keyboard focus SHALL stay on that app or go to its neighbor, or to "Add app" when the list is empty.

#### Scenario: Remove
- **WHEN** the user removes an app with the keyboard
- **THEN** focus is on the app that took its place, or on the one before it

#### Scenario: Move to the top
- **WHEN** the user presses "Move up" on the second app
- **THEN** the app is first and its row has focus

#### Scenario: Typed position
- **WHEN** the user types a position and presses Enter, or presses Escape
- **THEN** focus is on that app's position button

#### Scenario: Searching while an app is removed
- **WHEN** the user types in the search before the removal is done
- **THEN** focus stays in the search

### Requirement: Placeholders by keyboard
The placeholder button SHALL add to the line the user last typed in or clicked. Passing over a line with Tab SHALL NOT change that.

#### Scenario: First line
- **WHEN** the user types in First line, presses Tab until the placeholder button has focus and presses Enter
- **THEN** the placeholder is added to First line

#### Scenario: Row closed in between
- **WHEN** the user types in First line, closes the row, opens it again and adds a placeholder
- **THEN** the placeholder is added to First line

### Requirement: The window uses its own fonts
The window SHALL use the fonts of the design system from files that ship with the app, without a network request.

#### Scenario: No internet
- **WHEN** the installed app opens without a network connection
- **THEN** its text is in Space Grotesk and Inter

### Requirement: Failed saves of settings change nothing
When a setting cannot be saved, the system SHALL keep the previous settings, and the window SHALL say so. This includes the Share switch and the presence mode.

#### Scenario: Share cannot be saved as off
- **WHEN** the user turns Share off and the settings file cannot be written
- **THEN** the switch is on again, the window says that sharing is still on, and turning it off later clears the status on Discord

#### Scenario: Settings cannot be saved
- **WHEN** the user selects "Save changes" and the settings file cannot be written
- **THEN** the view says that nothing was changed, without naming a setting as the cause, and "Start on login" is as before in the system too

#### Scenario: Another change while a save is still running
- **WHEN** a save that turns on Start on login fails after the user already changed another setting
- **THEN** Start on login in the system is the same as in the saved settings

#### Scenario: Message out of date
- **WHEN** the window says that Share could not be saved as off and sharing is then turned off from the tray
- **THEN** the message goes away

### Requirement: Focused settings are visible
A control in the Settings view that gets keyboard focus SHALL NOT be covered by the save bar.

#### Scenario: Tab through the view
- **WHEN** the user presses Tab through all settings at 420x720
- **THEN** each control with focus is in view above the bar

### Requirement: The Now view shows nothing invented
The Now view SHALL NOT show a name or status text that is not the user's. While Discord is not connected or sharing is off, the card SHALL be dimmed and a note SHALL say that friends see nothing.

#### Scenario: Discord is closed
- **WHEN** Discord is not running
- **THEN** the card is dimmed, has no custom status, and the note says that friends see nothing until Discord is open

#### Scenario: Nothing is shown on Discord
- **WHEN** Discord is connected and sharing is on, and the app in front is hidden or no app has been seen yet
- **THEN** the Now view says that friends see nothing right now in place of the card, and shows no status text

### Requirement: The first state of the window is complete
The window SHALL listen for changes before it asks for the current state, so that a change in between is not lost.

#### Scenario: Discord connects while the window loads
- **WHEN** Discord connects after the window asked for the state and before it has the answer
- **THEN** the window shows that Discord is connected

### Requirement: File names that games share
The editor SHALL say that Discord shows a game by itself only when the file name alone identifies the game. When games use the name together with a folder or an argument, the editor SHALL keep the preview and say that some games use this file name.

#### Scenario: Java
- **WHEN** "Let Discord show my games" is on and the user opens the editor of `java.exe`
- **THEN** the preview and the text choice are shown, with a note that some games use this file name

#### Scenario: Rocket League
- **WHEN** "Let Discord show my games" is on and the user opens the editor of `rocketleague.exe`
- **THEN** the editor says that Discord shows the game by itself

### Requirement: Window size
The window SHALL open at 1000×720 and never larger than the free area of the screen. It SHALL be usable down to 360×550 without horizontal scrolling.

#### Scenario: Small screen
- **WHEN** the app opens on a screen of 1280×720 with a taskbar
- **THEN** the whole window is visible, with its title bar and the save bar of Settings

### Requirement: Separate scrolling
In a wide window the Now view and the view on the right SHALL scroll separately. The title bar, the status band and the tabs SHALL stay in place.

#### Scenario: Long list
- **WHEN** the user scrolls the list of apps in a wide window
- **THEN** the preview of what friends see stays where it is

