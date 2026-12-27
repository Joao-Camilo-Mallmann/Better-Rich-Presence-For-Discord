## ADDED Requirements

### Requirement: First-run setup guide

The application SHALL show a first-run setup guide on a new installation after settings have loaded and before the user can continue interacting with the main window. The guide SHALL have three steps: what friends see, the connection to the Discord app on this computer, and what is and is not shown with the ways to stop it. It SHALL show the thing each step is about (an example of the card friends see, the real state of the connection, and a list of what friends see and do not see) in words that need no technical knowledge, and SHALL NOT imply that other activity data is private. It SHALL NOT ask for a Discord password, OAuth sign-in, Bot Token, or Client Secret.

#### Scenario: Fresh installation

- **WHEN** the application starts with newly created default settings and no first-run guide completion has been saved
- **THEN** the first-run guide is shown

#### Scenario: Existing installation

- **WHEN** the application loads settings saved by a version that predates the onboarding setting
- **THEN** the guide is treated as already completed and is not shown automatically

#### Scenario: Explain local Discord connection

- **WHEN** the user reads the Discord step
- **THEN** the guide says that the Discord app on this computer must be open and signed in, and that the app never asks for a password
- **AND** it shows whether Discord is connected right now, and changes when that changes
- **AND** the user can continue without a connection

#### Scenario: Explain privacy defaults

- **WHEN** the user reads the privacy step
- **THEN** the guide lists what friends see, says that titles are not shown unless the user turns them on, and that the Share switch stops everything

#### Scenario: Keyboard

- **WHEN** the user goes through the guide with the keyboard, also back to the first step
- **THEN** focus stays inside the guide and is never lost, and returns to where it was when the guide closes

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
