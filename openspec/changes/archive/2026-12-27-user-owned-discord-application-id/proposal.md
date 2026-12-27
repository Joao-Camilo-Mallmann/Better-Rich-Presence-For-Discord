## Why

The development branch currently expects a build-time Discord Application ID and cannot connect when a test build intentionally omits that value. The fork's main branch already has a user-owned Application ID setting, but that feature is absent from dev. Test builds therefore cannot exercise the icon path using an Application ID supplied by the tester.

The test branch needs the same user-facing setting and runtime behavior without replacing the dev branch's icon URL resolver or importing unrelated main-branch changes.

## What Changes

- Add a Settings control, in development builds only, that lets each installation choose whether to use its own Discord Application ID. "Development" means a debug build: `tauri dev` or `tauri build --debug`.
- A released build always uses the Application ID it was built with. It does not show the control, and it ignores a choice and an ID that an earlier build saved.
- Store the numeric ID in the local Tauri settings store; never commit a real ID or send it to CI logs.
- Validate IDs as 17–20 decimal digits before saving or connecting.
- In a development build, resolve the user's ID as the shared Application ID when custom mode is enabled; otherwise use the build-configured ID.
- Keep the Discord RPC worker idle when neither source provides an ID, and start or switch the client only when a valid ID is available.
- Preserve dev's existing icon URL resolution and release-pinned jsDelivr behavior.

## Capabilities

### Modified Capabilities

- `discord-connection`: define user-owned ID selection, local persistence, and lazy RPC startup for builds without an embedded ID.

## Impact

- Frontend settings contract and Settings view.
- Rust settings model, effective-ID selection, presence engine, and Discord RPC worker.
- Test-only Linux AppImage workflow, which now builds with `--debug` so that testers can enter their own ID, and OpenSpec documentation.
- No real Application ID, token, secret, or personal data is added to the repository.
