## 1. Backport the setting

- [x] 1.1 Add the custom Application ID fields to the frontend and Rust Settings models with backward-compatible defaults
- [x] 1.2 Add the Settings control, digit filtering, and 17–20 digit validation
- [x] 1.3 Resolve the effective shared ID in the presence engine and local settings persistence
- [x] 1.4 Keep the RPC worker idle without an ID and start/switch it after a valid ID is selected
- [x] 1.5 Preserve dev's release-pinned icon URL resolver and use the built-in ID—not the sentinel—to identify the built-in app
- [x] 1.6 Resolve the shared ID before constructing rule presence so a user-owned application is never treated as the built-in app
- [x] 1.7 Send nothing when Discord reconnects while the presence is cleared, so the sentinel does not stop the new connection

## 2. Test build and verification

- [x] 2.1 Add a dedicated no-secret AppImage workflow on the test branch
- [x] 2.2 Run the frontend production build and unit tests
- [x] 2.3 Run `bun run compiler:check`
- [x] 2.4 Run `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`
- [x] 2.5 Run `cargo test --manifest-path src-tauri/Cargo.toml --locked`
- [ ] 2.6 Build and upload the Linux AppImage artifact
- [ ] 2.7 Manually verify that Discord displays the expected activity image using a user-owned Application ID

## 3. Verification

- [ ] 3.1 Confirm changing the custom ID while an activity is active switches the RPC client and republishes the activity
- [ ] 3.2 Confirm builds without a built-in ID stay idle until a valid custom ID is saved
- [ ] 3.3 Confirm the test artifact contains no embedded Application ID and no Application ID appears in logs
- [ ] 3.4 Review the complete branch diff for accidental changes, credentials, personal data, and unrelated main-branch code
- [ ] 3.5 Restart Discord while an app with a disabled rule is in focus and confirm the app stays connected

## 4. Documentation

- [x] 4.1 Record the behavior in this OpenSpec change
- [x] 4.2 Document the isolated no-secret test workflow and its security constraints in `.agents/AGENTS.md`
