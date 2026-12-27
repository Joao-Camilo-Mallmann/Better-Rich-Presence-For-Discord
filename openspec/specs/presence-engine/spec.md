# presence-engine Specification

## Purpose
Defines when a presence is shown, replaced, delayed or cleared: one source at a time, the settle delay, Discord's rate limit, idle, and sharing.
## Requirements
### Requirement: One source is shown at a time
The engine SHALL choose what to show in this order: the idle message while the user is idle, the Claude Code session when it outranks the current window, the current window, nothing when the current window must not be shown, and the default presence before any window was reported. Every event SHALL lead to the same choice for the same state.

#### Scenario: Claude Code ends
- **WHEN** the last Claude Code session ends while it is shown and Firefox is the current window
- **THEN** the Firefox presence is applied without a settle delay

#### Scenario: Claude Code does not outrank the window
- **WHEN** a Claude Code event arrives while a window that outranks it is still settling
- **THEN** the window's settle delay is not restarted or skipped

### Requirement: Window changes settle before they are published
A new window SHALL be published only after it stayed current for the configured settle delay. A newer window SHALL replace a settling one.

#### Scenario: Quick switch
- **WHEN** the settle delay is 3 seconds and the user passes through an app for 1 second
- **THEN** that app is never published

### Requirement: Updates respect Discord's rate limit
While sharing is on, the engine SHALL send at most one update per 15 seconds, or per configured interval when that is longer. During the wait only the latest presence SHALL be kept. Clearing SHALL NOT wait. A change of the Discord application id SHALL start the interval again, because it opens a new client.

#### Scenario: Several updates during the wait
- **WHEN** three presences are ready within 5 seconds of the last update
- **THEN** only the third is sent, when the interval ends

#### Scenario: Application id changes
- **WHEN** the user saves a different application id 3 seconds after an update
- **THEN** the current presence is sent to the new application without waiting

#### Scenario: Hidden app during the wait
- **WHEN** an app with a disabled rule becomes current while an update is waiting
- **THEN** the activity is cleared at once and the waiting update is dropped

### Requirement: Coming back from idle shows the current state
When input resumes, the engine SHALL choose again from the current window and sessions instead of restoring a saved copy, and SHALL restart the elapsed time, including the time shown for an editor workspace. A Claude Code session keeps its own start time.

#### Scenario: Hidden app before idle
- **WHEN** an app with a disabled rule is current, the user goes idle and comes back
- **THEN** no activity is shown

#### Scenario: Elapsed time after idle
- **WHEN** a browser is current, the user is idle for 20 minutes and comes back
- **THEN** the browser's elapsed time starts at the moment the user came back

#### Scenario: Window changed just before idle
- **WHEN** the user switches from Firefox to an editor and goes idle before the settle delay ends
- **THEN** coming back shows the editor

#### Scenario: App with its own Discord application
- **WHEN** an app whose rule has its own application id was shown before idle
- **THEN** coming back publishes it with that application id

#### Scenario: Hidden app appears while idle
- **WHEN** the user is idle and a window with a disabled rule becomes current
- **THEN** the idle message stays until input resumes, and then no activity is shown

#### Scenario: Idle detection turned off while idle
- **WHEN** the idle message is shown and idle detection is turned off
- **THEN** the current window's presence is applied

### Requirement: A cleared presence stays cleared
While nothing may be shown, a Discord reconnect or turning sharing on SHALL NOT publish anything and SHALL NOT close the connection.

#### Scenario: Discord restarts while a private window is current
- **WHEN** a private browser window without a rule is current and Discord restarts
- **THEN** the app reconnects and no activity is published

#### Scenario: Sharing turned on while cleared
- **WHEN** sharing is turned on, from the window or the tray, while an app with a disabled rule is current
- **THEN** no activity is published

### Requirement: The priority note follows what is shown
When Claude Code takes over from a window, the engine SHALL report that no app is prioritized over another, whichever event caused the takeover.

#### Scenario: Takeover on a window change
- **WHEN** the Now view says an app is shown instead of the focused one and a window change lets Claude Code take over
- **THEN** the note disappears

### Requirement: Sharing off keeps tracking
While sharing is off, the engine SHALL keep choosing and previewing the presence without sending it, and SHALL send the current one when sharing is turned on.

#### Scenario: Sharing turned on
- **WHEN** sharing is turned on while Firefox is current
- **THEN** the Firefox presence is sent

