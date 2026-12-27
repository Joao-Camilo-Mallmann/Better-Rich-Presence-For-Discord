## MODIFIED Requirements

### Requirement: Console-free Windows startup and silent minimized launch
On Windows, launching the application—including at user login with `--minimized`—SHALL NOT spawn a console (`cmd`) window and SHALL NOT flash the main window before hiding it. A minimized launch SHALL show the main window only when a saved file could not be read (see `saved-files`).

#### Scenario: Launched at login with minimized flag
- **WHEN** the application starts on Windows with `--minimized`
- **THEN** no console window is opened
- **AND** the main window remains hidden while the system tray icon and presence engine run

#### Scenario: Launched normally without minimized flag
- **WHEN** the application starts without `--minimized`
- **THEN** window decorations are disabled before the main window is shown and focused

#### Scenario: Saved file could not be read
- **WHEN** the application starts with `--minimized` and the settings or the app list could not be read
- **THEN** the main window is shown with the notice about it
