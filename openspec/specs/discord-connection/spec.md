# discord-connection Specification

## Purpose
Defines how the app connects to the local Discord client over IPC, waits while Discord is closed, recovers after a connection loss, and reports connection state without repeating logs or events.
## Requirements
### Requirement: Single connection attempt loop
The app SHALL keep at most one connection attempt loop to Discord alive at any time, however long Discord stays unavailable and however many times the connection is restarted.

#### Scenario: Discord closed for a long time
- **WHEN** the app runs for ten minutes while Discord is not running
- **THEN** the number of connection attempts per minute stays constant instead of growing

#### Scenario: Client ID switch
- **WHEN** a presence needs a different Discord application ID
- **THEN** the previous connection is fully stopped before the new one starts

### Requirement: Waiting for Discord
While Discord is not running, the app SHALL keep checking for it at a fixed interval of at most 5 seconds and connect without user action once Discord starts.

#### Scenario: Discord starts after the app
- **WHEN** the app is running without Discord and the user then opens Discord
- **THEN** the app connects within a few seconds and the current presence is published

### Requirement: Recovery after connection loss
When an established connection is lost, the app SHALL return to waiting for Discord and, once reconnected, SHALL report the connected Discord user again and publish the current presence.

#### Scenario: Discord restarts
- **WHEN** Discord is closed and reopened while the app is running
- **THEN** the app reconnects, shows the Discord user again, and republishes the current presence

#### Scenario: Stalled attempt loop
- **WHEN** the app has been disconnected for 60 seconds
- **THEN** the app restarts the connection once, stopping the previous one first, and repeats this every 60 seconds until connected

### Requirement: Activity commands while offline
While not connected, the app SHALL skip activity updates and clears instead of attempting them, and SHALL NOT report them as errors.

#### Scenario: Window changes while Discord is closed
- **WHEN** the active app changes while Discord is not running
- **THEN** no activity is sent and no error is logged for that update

### Requirement: Transition-only connection logging
The app SHALL log a connection state change once per transition: one line when Discord becomes unavailable and one when the connection is ready. Repeated failed attempts SHALL NOT produce log lines at the default log level.

#### Scenario: Discord not running at startup
- **WHEN** the app starts while Discord is not running
- **THEN** the log contains a single line stating that Discord is unavailable and that the app is waiting for it

#### Scenario: Verbose diagnostics
- **WHEN** the app is started with a `RUST_LOG` directive that enables the Discord IPC library's connection target
- **THEN** every failed attempt is logged

### Requirement: Connection state updates on transitions only
The app SHALL update the shared connection state and notify the frontend about the Discord user only when the connection state changes, not on every failed attempt.

#### Scenario: Repeated failed attempts
- **WHEN** ten consecutive connection attempts fail
- **THEN** the frontend receives at most one notification that the Discord user is gone

### Requirement: Application ID from the build environment
The shared Discord Application ID SHALL NOT be committed to the repository. It SHALL be read at build time from the `DISCORD_CLIENT_ID` environment variable.

#### Scenario: Build with the variable set
- **WHEN** the app is built with `DISCORD_CLIENT_ID` set to a positive integer
- **THEN** the app SHALL use that ID for every presence whose catalog entry sets no `client_id`

#### Scenario: Build with a malformed value
- **WHEN** `DISCORD_CLIENT_ID` is set but is not a positive integer
- **THEN** the build SHALL fail with a message naming the variable and SHALL NOT print the value

#### Scenario: Build without the variable
- **WHEN** the app is built without `DISCORD_CLIENT_ID`
- **THEN** the build SHALL succeed
- **AND** at runtime the app SHALL log that no Application ID is configured and SHALL NOT start the Discord IPC client

#### Scenario: Release build
- **WHEN** the release workflow runs
- **THEN** it SHALL pass the `DISCORD_CLIENT_ID` repository secret to the build
- **AND** it SHALL fail before building when the secret is missing or not a positive integer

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

### Requirement: A request without an answer does not stop the connection
Waiting for Discord to confirm an activity SHALL end after a few seconds. A refused or unanswered activity SHALL NOT keep later activities, or a clear, from being sent. Text of one character SHALL be made longer, and an image link that is too long for Discord SHALL be left out, because Discord refuses an activity that has them.

#### Scenario: Discord refuses an activity
- **WHEN** Discord answers an activity with an error and the user then opens a hidden app
- **THEN** the activity is cleared on Discord

#### Scenario: Idle message of one character
- **WHEN** the idle message is a single character such as an emoji
- **THEN** Discord accepts the activity

