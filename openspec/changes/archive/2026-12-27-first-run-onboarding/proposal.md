# Proposal

## Why

A first-time user currently has to infer how Better Rich Presence connects to Discord, which settings control activity sharing, and where window-title privacy is configured. The app opens directly on the Now view without a guided explanation. That creates avoidable setup confusion and makes privacy behavior less discoverable.

## What Changes

- Show a short first-run guide on a fresh installation after settings load.
- Explain the local Discord Desktop connection and state clearly that the app does not ask for a Discord password, OAuth sign-in, Bot Token, or Client Secret.
- Explain the Share switch and that window-title sharing is off by default.
- Let users skip or complete the guide, persist that choice, and reopen it later from Settings → Help.
- Preserve existing installations by treating a missing onboarding field in stored settings as already completed.

## Capabilities

### New Capabilities

- `first-run-onboarding`: first-run guidance, completion persistence, privacy explanation, and manual reopening.

### Modified Capabilities

- `main-window`: Settings includes a Help entry for reopening the guide; the guide is presented above the main window during first-run setup.

## Impact

- Frontend: `src/App.tsx`, `src/pages/Settings.tsx`, `src/components/FirstRunGuide.tsx`, and `src/types.ts`.
- Backend settings model: `src-tauri/src/models/types.rs`.
- Documentation: manual verification checklist.
- No new dependencies, permissions, network requests, or Tauri commands.
- No changes to Browser Mode or custom Application ID support from the fork.
