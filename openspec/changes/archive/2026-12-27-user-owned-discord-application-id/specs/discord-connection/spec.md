## ADDED Requirements

### Requirement: Application ID selection

Only a development build, which is a debug build (`tauri dev` or `tauri build --debug`), SHALL offer and use a user-owned Application ID: there the shared Discord Application ID SHALL be resolved from the user's local setting when custom mode is enabled, and otherwise from the build environment. A released build SHALL always resolve it from the build environment and SHALL ignore a custom-mode selection and ID that an earlier build saved. An app/rule without its own Application ID SHALL use that resolved shared ID before the presence payload is constructed. A zero sentinel SHALL mean that no shared ID is currently available. The activity builder SHALL classify an activity as using the built-in app only when its resolved ID equals a non-zero build-configured ID.

#### Scenario: Build with a built-in ID and custom mode disabled

- **WHEN** the app is built with a valid `DISCORD_CLIENT_ID` and the user has custom mode disabled
- **THEN** activities without a per-app ID use the build-configured ID

#### Scenario: User-owned ID overrides the build ID

- **WHEN** the user of a development build enables custom mode and saves a valid 17–20 digit Application ID
- **THEN** activities without a per-app ID use the locally saved user-owned ID instead of the build-configured ID

#### Scenario: Released build with a saved custom ID

- **WHEN** a released build starts with settings in which an earlier build saved custom mode enabled and an Application ID, valid or not
- **THEN** activities without a per-app ID use the build-configured ID
- **AND** the Settings view shows neither the option nor the ID
- **AND** saving other settings succeeds and keeps both saved values

#### Scenario: Build without a built-in ID and no custom ID configured

- **WHEN** a development build is made without `DISCORD_CLIENT_ID` and custom mode is disabled or no valid custom ID is available
- **THEN** the build succeeds
- **AND** the app does not start a Discord IPC client until a valid ID is selected

#### Scenario: Invalid custom ID

- **WHEN** custom mode is enabled in a development build with an empty, non-decimal, or out-of-range ID
- **THEN** the Settings view prevents saving
- **AND** the backend rejects the invalid value
- **AND** no Discord IPC client is started with that value

#### Scenario: Switching the selected shared ID

- **WHEN** the effective shared ID changes while the current activity uses the shared ID
- **THEN** the previous RPC client is stopped before the new client starts
- **AND** the current activity is republished using the new ID

### Requirement: Reconnecting keeps the connection while nothing is shown

When Discord reconnects while the presence is cleared, the app SHALL stay connected and SHALL NOT send an activity.

#### Scenario: Discord restarts while an app with a disabled rule is in focus

- **WHEN** an app whose rule is disabled is in focus and Discord restarts
- **THEN** the app reconnects and stays connected
- **AND** no activity is published until an app that can be shown is in focus

### Requirement: Local persistence of a user-owned Application ID

The user's Application ID and custom-mode selection SHALL be stored only in the app's local settings store. They SHALL NOT be committed to source control, added to the build workflow, or printed in application logs.

#### Scenario: Restart after selecting a user-owned ID

- **WHEN** a development build restarts after a user-owned ID has been saved
- **THEN** the custom-mode selection and ID are restored from local settings
- **AND** the app can connect without a build-time ID

#### Scenario: Privacy of Application ID values

- **WHEN** the app reports connection state or restarts the RPC client
- **THEN** logs do not include the Application ID or the connected Discord username
