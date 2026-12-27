## 1. Backport the setting

- [x] 1.1 Add the custom Application ID fields to the frontend and Rust Settings models with backward-compatible defaults
- [x] 1.2 Add the Settings control, digit filtering, and 17–20 digit validation
- [x] 1.3 Resolve the effective shared ID in the presence engine and local settings persistence
- [x] 1.4 Keep the RPC worker idle without an ID and start/switch it after a valid ID is selected
- [x] 1.5 Preserve dev's release-pinned icon URL resolver and use the built-in ID—not the sentinel—to identify the built-in app
- [x] 1.6 Resolve the shared ID before constructing rule presence so a user-owned application is never treated as the built-in app
- [x] 1.7 Send nothing when Discord reconnects while the presence is cleared, so the sentinel does not stop the new connection
- [x] 1.8 Use the user-owned ID only in development builds: one domain rule for the presence engine and for the validation of saved settings, unit-tested for both kinds of build
- [x] 1.9 Show the option in Settings only in development builds (`TAURI_ENV_DEBUG`), and never let a hidden ID block saving

## 2. Test build and verification

- [x] 2.1 Add a dedicated no-secret AppImage workflow on the test branch
- [x] 2.2 Run the frontend production build and unit tests
- [x] 2.3 Run `bun run compiler:check`
- [x] 2.4 Run `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`
- [x] 2.5 Run `cargo test --manifest-path src-tauri/Cargo.toml --locked`
- [x] 2.6 Build and upload the Linux AppImage artifact
- [ ] 2.7 Manually verify that Discord displays the expected activity image using a user-owned Application ID
- [x] 2.8 Build the test AppImage with `--debug`, so that testers can enter their own ID

## 3. Verification

- [ ] 3.1 Confirm changing the custom ID while an activity is active switches the RPC client and republishes the activity
- [ ] 3.2 Confirm development builds without a built-in ID stay idle until a valid custom ID is saved
- [ ] 3.3 Confirm the test artifact contains no embedded Application ID and no Application ID appears in logs
- [x] 3.4 Review the complete branch diff for accidental changes, credentials, personal data, and unrelated main-branch code
- [ ] 3.5 Restart Discord while an app with a disabled rule is in focus and confirm the app stays connected
- [x] 3.6 Build the frontend with and without `TAURI_ENV_DEBUG` and confirm that only the first one offers the option
- [ ] 3.7 In a released build with a saved custom ID, confirm that Settings does not show the option, that other settings can be saved, and that Discord shows the activity with the build's ID

## 4. Documentation

- [x] 4.1 Record the behavior in this OpenSpec change
- [x] 4.2 Document the isolated no-secret test workflow and its security constraints in `.agents/AGENTS.md`
- [x] 4.3 Update `.agents/AGENTS.md` and `CONTRIBUTING.md` for the development-only option
