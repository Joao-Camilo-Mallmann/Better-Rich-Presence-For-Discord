## MODIFIED Requirements

### Requirement: Single-row title bar
The main window SHALL show a title bar on one row at every window width from the minimum width up. It shows the app logo, the name "Better RPC", and the minimize, maximize/restore and close buttons. The title bar is a drag region for moving the window.

#### Scenario: Smallest window size
- **WHEN** the window is 360 px wide
- **THEN** the logo, name and the three window buttons appear on a single row

#### Scenario: Name does not follow the detected app
- **WHEN** the detected app changes from one app to another
- **THEN** the title bar still reads "Better RPC"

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

### Requirement: Readable width when maximized
When the window is wider than the content needs, the views SHALL keep a centered column with a fixed maximum width instead of stretching to the window edges. Settings SHALL use two columns when each of them has at least the width of the smallest window.

#### Scenario: Maximized on a wide screen
- **WHEN** the window is maximized on a 1920 px wide screen
- **THEN** each side is centered in its part of the window and no wider than its maximum width
- **AND** the settings are in two columns

## ADDED Requirements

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
