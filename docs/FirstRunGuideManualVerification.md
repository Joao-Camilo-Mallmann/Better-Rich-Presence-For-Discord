# First-Run Guide Manual Verification

## Fresh installation

1. Start the app with no saved settings.
2. Confirm the guide opens after settings load.
3. Move forward and backward through all four steps.
4. Confirm Discord Desktop and privacy guidance matches the current Settings labels.
5. Choose **Skip guide**, then restart the app. The guide should not reopen.
6. Open Settings → Help → **Open guide**. Confirm it can be reviewed again.
7. Finish the guide and confirm it closes only after the settings save succeeds.

## Existing installation compatibility

1. Use a settings store created before `onboarding_completed` existed.
2. Start the updated app.
3. Confirm the guide does not appear automatically.
4. Confirm opening the guide manually still works.

The Rust settings tests cover the two defaults: older stored settings deserialize as completed, while a new `Settings::default()` starts incomplete.

## Privacy and accessibility

1. Confirm window-title sharing remains off by default.
2. Confirm the guide says private browser windows are not included in page-title sharing.
3. Confirm the guide can be completed with the keyboard, including Escape to skip, focus wrapping, focus restoration, and step announcements.
4. Simulate a settings-save failure and confirm the guide stays open with an error.
