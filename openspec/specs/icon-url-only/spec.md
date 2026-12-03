# icon-url-only Spec

## Purpose
Standardize icon resolution across the application to rely exclusively on direct icon URLs (`icon_url`) pointing to hosted asset repositories, eliminating external Iconify API dependencies and removing legacy icon key fields from application catalog definitions.

## Requirements

### Requirement: Single-source icon resolution via icon_url
The system SHALL resolve app icons exclusively through the `icon_url` field in `apps.json`. The `icon` field (Iconify key format) SHALL NOT exist in the app catalog schema. In the React UI, `AppIcon` SHALL prefer bundled local `/assets/icons/<name>.png` and `/logo-256.png` paths first before falling back to `https://` URLs, and SHALL reject cleartext `http://` URLs.

#### Scenario: App with icon_url set
- **WHEN** the system resolves an icon for an app that has `icon_url` defined in `apps.json`
- **THEN** the Rust backend SHALL use that URL with the jsDelivr CDN rewrite pinned to `@v<version>` for Discord consumption
- **AND** the React `AppIcon` component SHALL render the bundled local `/assets/icons/<name>.png` asset first without making remote requests

#### Scenario: App without icon_url
- **WHEN** the system resolves an icon for an app that does NOT have `icon_url` defined
- **THEN** the Rust backend SHALL use the Better Rich Presence logo URL (`public/logo-256.png` through jsDelivr pinned to `@v<version>`) as the Discord large image, because the shared Discord application has no uploaded art assets
- **AND** the Status Preview SHALL render the bundled local `/logo-256.png` first, while other React icon lists keep the generic `<Monitor/>` fallback

#### Scenario: icon_url points to non-existent file
- **WHEN** the system resolves an icon whose `icon_url` points to a file that does not exist (HTTP 404)
- **THEN** the React frontend SHALL render the generic `<Monitor/>` fallback icon via `onError`

### Requirement: No external icon API dependencies
The system SHALL NOT make requests to any external icon API (including Iconify) for icon resolution. All icon URLs MUST point to the project's own hosted assets (GitHub Raw / jsDelivr CDN).

#### Scenario: Colon-formatted icon string received
- **WHEN** `get_discord_asset_key()` receives a non-URL string containing a colon (e.g. `simple-icons:vscode`)
- **THEN** the function SHALL treat it as a plain string passthrough (no Iconify URL construction)

#### Scenario: React AppIcon with non-URL non-catalog name
- **WHEN** the `AppIcon` component receives a name that is not a URL and does not match any app in the catalog
- **THEN** the component SHALL render the generic `<Monitor/>` fallback icon
- **AND** SHALL NOT construct an Iconify API URL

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
