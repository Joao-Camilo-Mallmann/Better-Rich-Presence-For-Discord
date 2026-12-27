# Design

## Context

The upstream application loads one persisted `Settings` value through `useSettings`. New installations are initialized from Rust's `Settings::default()`; existing installations deserialize their saved JSON through Serde. The React app already owns the main-window shell and can present a modal overlay without adding a route or backend command.

The upstream project uses React Compiler, so the implementation should follow its existing component and hook patterns and be checked with `bun run compiler:check`.

## Goals / Non-Goals

**Goals:**

- Explain the first-run setup without requiring credentials or an external sign-in flow.
- Keep Desktop Mode as the normal starting path.
- Explain the current privacy defaults accurately.
- Persist completion and skip so the guide is not shown on every launch.
- Allow users to reopen the guide from Settings.
- Avoid showing onboarding to existing installations after an update.

**Non-Goals:**

- Adding or changing Discord OAuth, account login, Bot Tokens, Client Secrets, or Application ID settings.
- Implementing Browser Mode or installing a browser extension.
- Adding new Tauri commands, network calls, dependencies, or system permissions.
- Changing the existing activity-sharing or window-title privacy defaults.

## Decisions

### Persist completion in the existing Settings model

Add `onboarding_completed` to the frontend and Rust `Settings` types. A fresh `Settings::default()` sets it to `false`, which triggers the guide. Serde assigns `true` when the field is missing from previously saved settings, so an existing installation is not mistaken for a fresh installation.

Version 1.1.1 saved its settings only after one was changed, but saved the app list at its first start. When no settings are saved, an app list therefore means an existing installation. A new installation saves its settings at once, before the first app list, so a guide that was left halfway opens again.

The guide's completion and skip actions both save `onboarding_completed: true` through the existing `updateSettings` path. The guide closes at once and does not wait for the save: a guide that stayed open until saving worked would lock out a user whose settings file cannot be written. After a failed save it is shown again at the next start.

### Keep the guide in the main-window layer

The app shell decides whether the guide is visible. It opens after settings load when the completion flag is false. Settings receives a callback that reopens the same guide on demand. This avoids duplicating guide state or adding navigation.

### Explain current behavior, not fork-only features

The guide describes the upstream desktop connection and the upstream privacy controls. It does not mention custom Application ID settings or Browser Mode activation from the fork, because those features are not part of this upstream baseline.

### Use the existing visual language

The guide uses the established neo-brutalist surfaces, button classes, typography, and Lucide icon set already used by the application. Step changes are announced politely to assistive technology, focus returns to the control that opened the guide, and the dialog does not introduce a new design system, animation, or dependencies.

### Keyboard operation

The dialog receives initial focus, traps Tab navigation inside the dialog, and treats Escape as skip/complete. The skip and continue actions are disabled while a save is in progress. A failed save is exposed with an alert message.

## Risks / Trade-offs

- **A missing setting could be interpreted as a new installation.** Serde explicitly defaults missing values to completed; a Rust regression test covers legacy settings.
- **A failed save could cause the guide to reappear on restart.** The guide stays open and reports the failure rather than closing optimistically.
- **Guide content could drift from the UI.** The manual verification checklist asks reviewers to check the current Settings labels and privacy behavior.
- **Keyboard focus could escape the dialog.** The dialog handles initial focus, Tab wrapping, and Escape; runtime accessibility testing remains part of manual verification.
