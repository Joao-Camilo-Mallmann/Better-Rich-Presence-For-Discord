## ADDED Requirements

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
