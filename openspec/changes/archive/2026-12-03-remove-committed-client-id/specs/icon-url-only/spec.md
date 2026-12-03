## MODIFIED Requirements

### Requirement: apps.json schema excludes icon field
The `apps.json` catalog schema SHALL NOT include an `icon` field. Each app entry SHALL have only: `id`, `name`, `executables`, `category`, and optionally `client_id` and `icon_url`. Catalog entries SHALL NOT repeat the shared Application ID.

#### Scenario: App entry structure
- **WHEN** a new app is added to `apps.json`
- **THEN** it SHALL include `id`, `name`, `executables`, `category`
- **AND** it MAY include `icon_url` pointing to a GitHub Raw PNG in `public/assets/icons/`
- **AND** it MAY include `client_id` only for a Discord application registered for that app
- **AND** it SHALL NOT include an `icon` field

#### Scenario: Entry without client_id
- **WHEN** a catalog entry has no `client_id`
- **THEN** the app SHALL use the build-time Application ID for it
