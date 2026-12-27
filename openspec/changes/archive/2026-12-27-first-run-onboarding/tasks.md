# Tasks

## 1. Settings and Migration

- [x] 1.1 Add `onboarding_completed` to the frontend and Rust settings contracts.
- [x] 1.2 Make new default settings incomplete and make missing values in existing settings deserialize as completed.
- [x] 1.3 Add Rust tests for legacy settings and fresh-install defaults.

## 2. First-Run Guide

- [x] 2.1 Add the four-step guide using the existing application design system.
- [x] 2.2 Explain the local Discord Desktop connection without requesting credentials.
- [x] 2.3 Explain the existing activity-sharing and window-title privacy defaults.
- [x] 2.4 Persist skip and completion through the existing settings update path; a failed save shows the guide again at the next start.
- [x] 2.5 Add a Settings → Help action to reopen the guide.
- [x] 2.6 Add keyboard focus, Tab wrapping, Escape handling, and save-error feedback.
- [x] 2.7 Add the main-window delta requirement for the new Help group and guide reopening behavior.

## 3. Verification

- [x] 3.1 Run `cargo test --manifest-path src-tauri/Cargo.toml`.
- [x] 3.2 Run `cargo clippy --manifest-path src-tauri/Cargo.toml`.
- [x] 3.3 Run `npm run build`.
- [x] 3.4 Run `bun run compiler:check`.
- [x] 3.5 Run `openspec validate "first-run-onboarding"`.
- [ ] 3.6 Manually verify fresh-install onboarding, legacy-settings behavior, skip/restart, manual reopening, save failure, and keyboard operation in the running app.
- [x] 3.7 Redesign: three steps that show the card, the connection and what friends see; browser checks for focus, Back, Escape, a failed save and reopening at 360, 420 and 1000 px.

## 4. Documentation

- [x] 4.1 Add a manual verification checklist.
- [x] 4.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise) — N/A: no conventions, workflows, or reference documents changed.
