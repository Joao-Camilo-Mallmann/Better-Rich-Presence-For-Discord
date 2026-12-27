## MODIFIED Requirements

### Requirement: Start minimized
When launched with the minimized flag, the system SHALL start with its main window hidden and keep running in the tray, unless a saved file could not be read (see `saved-files`).

#### Scenario: Launched at login
- **WHEN** the app starts with `--minimized`
- **THEN** the main window is not shown and presence detection runs

#### Scenario: Saved file could not be read
- **WHEN** the app starts with `--minimized` and the settings or the app list could not be read
- **THEN** the main window is shown with the notice about it
