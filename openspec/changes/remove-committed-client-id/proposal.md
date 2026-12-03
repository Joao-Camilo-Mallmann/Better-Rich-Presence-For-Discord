## Why

The shared Discord Application ID is committed in `src-tauri/src/models/types.rs` (`DEFAULT_CLIENT_ID`) and repeated in every `apps.json` entry. Discord's Developer Terms, section 2(d), treat an Application ID as a developer credential that must not be embedded in open-source projects (reported in issue #5).

## What Changes

- The shared Application ID is read at build time from the `DISCORD_CLIENT_ID` environment variable instead of being committed. `build.rs` validates it and passes it to the crate.
- Builds without `DISCORD_CLIENT_ID` still compile and run; the app logs that no Application ID is configured and does not connect to Discord.
- `client_id` becomes optional in `apps.json`. All catalog entries drop it and use the build-time ID; an entry may still set its own.
- The release workflow passes the `DISCORD_CLIENT_ID` repository secret to the build and fails early when it is missing.
- The docs explain that forks and contributors register their own Discord application and set `DISCORD_CLIENT_ID`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `discord-connection`: the shared Application ID comes from the build environment.
- `icon-url-only`: `client_id` is optional in the `apps.json` schema.

## Impact

- Rust: `src-tauri/build.rs`, `models/types.rs`, `services/app_registry.rs`, `services/engine.rs`, `services/discord.rs`.
- Frontend: `src/apps/app-types.ts` (`client_id` optional).
- Catalog: `apps.json` (294 `client_id` lines removed).
- CI: `.github/workflows/release.yml`. The maintainer must add the `DISCORD_CLIENT_ID` secret before the next release.
- Docs: `CONTRIBUTING.md`, `docs/Releasing.md`, `README.md`, the custom-app guide, and the landing page example.
- The ID stays in git history and in published binaries; this change stops publishing it in the source tree.
