## ADDED Requirements

### Requirement: First-run setup guide

The application SHALL show a first-run setup guide on a new installation after settings have loaded and before the user can continue interacting with the main window. The guide SHALL explain the purpose of Better Rich Presence, the local Discord Desktop connection, and the current activity-sharing privacy controls without implying that non-title activity data is private. It SHALL NOT ask for a Discord password, OAuth sign-in, Bot Token, or Client Secret.

#### Scenario: Fresh installation

- **WHEN** the application starts with newly created default settings and no first-run guide completion has been saved
- **THEN** the first-run guide is shown

#### Scenario: Existing installation

- **WHEN** the application loads settings saved by a version that predates the onboarding setting
- **THEN** the guide is treated as already completed and is not shown automatically

#### Scenario: Explain local Discord connection

- **WHEN** the user reads the Discord step
- **THEN** the guide explains that Discord Desktop must be running and signed in and that the app communicates with it locally
- **AND** it states that the user does not need to provide a Discord password, OAuth sign-in, Bot Token, or Client Secret

#### Scenario: Explain privacy defaults

- **WHEN** the user reads the privacy step
- **THEN** the guide explains that window-title sharing is not enabled by default and that the user can pause activity sharing with the Share switch

#### Scenario: Skip the guide

- **WHEN** the user chooses Skip guide or presses Escape
- **THEN** the completion state is saved
- **AND** the guide closes only after the save succeeds

#### Scenario: Complete the guide

- **WHEN** the user reaches the final step and chooses Get started
- **THEN** the completion state is saved
- **AND** the guide closes only after the save succeeds

#### Scenario: Saving completion fails

- **WHEN** saving the completion state fails
- **THEN** the guide remains open and displays an error
- **AND** the user can retry

#### Scenario: Reopen the guide

- **WHEN** the user opens Settings → Help and chooses Open guide
- **THEN** the guide is shown again regardless of its saved completion state
