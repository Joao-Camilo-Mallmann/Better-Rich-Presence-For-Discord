## 1. Backend

- [x] 1.1 Read `DISCORD_CLIENT_ID` in `src-tauri/build.rs`, validate it, and emit `BRP_DISCORD_CLIENT_ID`
- [x] 1.2 Derive `DEFAULT_CLIENT_ID` from `BRP_DISCORD_CLIENT_ID` with a `const fn` and unit tests
- [x] 1.3 Skip the Discord IPC client and log an error when no ID is configured
- [x] 1.4 Make `AppEntry.client_id` optional and fall back to `DEFAULT_CLIENT_ID`

## 2. Catalog and frontend

- [x] 2.1 Remove `client_id` from every `apps.json` entry
- [x] 2.2 Make `client_id` optional in `src/apps/app-types.ts`

## 3. CI

- [x] 3.1 Pass the `DISCORD_CLIENT_ID` secret in `release.yml` and fail when it is empty

## 4. Verification

- [x] 4.1 `cargo test` in `src-tauri/` with and without `DISCORD_CLIENT_ID`
- [x] 4.2 `bun run build`
- [x] 4.3 `git grep` finds no Application ID in the tree

## 5. Documentation

- [x] 5.1 Update `CONTRIBUTING.md`, `docs/Releasing.md`, `README.md`, the custom-app guide, and the landing page example
- [x] 5.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise)
