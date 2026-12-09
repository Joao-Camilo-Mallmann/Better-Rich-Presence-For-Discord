## Context

The current dev branch uses the build-time `DEFAULT_CLIENT_ID` as both the shared ID and the sentinel used by app rules with no per-app ID. Its RPC thread exits early when the build has no ID, so a user-entered ID cannot wake the connection. The main branch's user setting changes these semantics, but main and dev have diverged and must not be merged wholesale.

The dev branch already contains the intended icon URL resolver: mutable GitHub Raw URLs are rewritten to the upstream jsDelivr release ref, and SVG image URLs are rewritten to PNG. That resolver and its tests remain the source of truth for this test branch.

## Decisions

### 1. Separate the no-explicit-ID sentinel from the built-in ID

Use `DEFAULT_CLIENT_ID = 0` only as the sentinel meaning “use the selected shared ID.” Introduce `BUILT_IN_CLIENT_ID` for the value injected by the build environment. Resolve the effective shared ID from the local Settings toggle and text field, falling back to the built-in ID when custom mode is off.

The resolver accepts only 17–20 decimal digits. The UI validates the same range, and the backend validates again before persisting a custom selection.

### 2. Store user-owned IDs locally

Persist `discord_application_id` and `use_custom_discord_application_id` through the existing Tauri settings store. Add serde defaults so existing installations load without migration or data loss. Do not commit real IDs, print IDs in logs, or pass them through CI.

### 3. Start Discord IPC lazily

The RPC worker remains alive when the test build has no built-in ID, but does not create a Discord client until it receives a non-zero effective ID. When the ID changes, stop the previous client before creating the replacement. A sentinel command stops the active client.

### 4. Resolve the effective ID before preparing and publishing presence

The presence engine maps the no-explicit-ID sentinel to the locally selected shared ID before building the activity. This ordering is required because rule-presence construction must know whether the resolved ID belongs to the built-in application; otherwise a user-owned ID could be treated as the shared application and replace an external app icon with the default logo. The icon resolver independently confirms the built-in app by comparing against a non-zero `BUILT_IN_CLIENT_ID`; URL rewriting remains enabled for both built-in and user-owned applications.

### 5. Keep the scope isolated

Only backport the Application ID setting and the minimum runtime support needed on the existing test branch. Do not merge main into dev, replace `domain/presence.rs`, or open an upstream pull request before the maintainer manually verifies the resulting Discord image.

## Risks / Trade-offs

- Switching IDs while a presence is active must clear/replace the previous RPC client and republish the current activity.
- Builds with no built-in ID remain disconnected until a valid custom ID is saved.
- Runtime image rendering must still be checked in Discord; successful unit tests and an AppImage build do not prove that Discord displays the external image.
