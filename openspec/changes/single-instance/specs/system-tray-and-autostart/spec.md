## ADDED Requirements

### Requirement: One running copy per user session
The application SHALL run at most once per user session for each application identifier. A second start SHALL hand over to the running copy and end before it creates a window, a tray icon, a Discord connection or the Claude Code hook listener. The running copy SHALL show and focus its main window, unless the second start had the `--minimized` argument. On Linux without a reachable D-Bus session bus the application SHALL start normally, without this protection.

#### Scenario: Started again while hidden in the tray
- **WHEN** the window was closed to the tray and the user starts the application again
- **THEN** the existing window is shown and focused
- **AND** the second process ends and no second tray icon appears

#### Scenario: Started again while minimized or behind other windows
- **WHEN** the window is minimized or covered and the user starts the application again
- **THEN** the existing window is restored and brought to the front

#### Scenario: Started again by the login entry
- **WHEN** the application runs with its window hidden and is started again with `--minimized`
- **THEN** the second process ends and the window stays hidden

#### Scenario: Restart after an in-app update
- **WHEN** an in-app update restarts the application
- **THEN** the new copy starts and keeps running, also while the old process is still ending

#### Scenario: Linux without a session bus
- **WHEN** the application starts on Linux and no D-Bus session bus can be reached
- **THEN** the application starts and works as usual

#### Scenario: Builds with different identifiers
- **WHEN** a build with another application identifier is started while the application runs
- **THEN** both run side by side
