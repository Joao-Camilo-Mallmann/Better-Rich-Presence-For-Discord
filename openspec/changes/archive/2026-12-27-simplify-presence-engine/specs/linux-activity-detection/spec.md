## MODIFIED Requirements

### Requirement: Idle threshold reporting
The system SHALL report idle time to the engine at least once per idle minute, so any configured idle threshold can trigger the idle presence, and SHALL report activity as soon as input resumes.

#### Scenario: Threshold above one minute
- **WHEN** the idle threshold is 5 minutes and the user stays idle for 5 minutes
- **THEN** the idle presence is shown

#### Scenario: User returns
- **WHEN** the idle presence is shown and the user moves the mouse
- **THEN** the presence for the current window or Claude Code session is shown within one polling interval, subject to Discord's rate limit
