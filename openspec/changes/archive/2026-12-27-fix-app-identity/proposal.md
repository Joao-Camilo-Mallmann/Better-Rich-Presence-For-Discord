# Proposal

## Why

The app often resolves a program to the wrong identity. Seven executables in `apps.json` are claimed by several entries and the lookup returns the first one, so Google Chrome without a rule is published as "Looker Studio (web)" and Excel as "Excel (Data Analysis)". Rules are compared by raw name, so a rule the picker saves as `msedge.exe` never matches Edge, which detection reports as `edge`; `firefox-esr` fails the same way. These bugs must be fixed before the backend is restructured, or the new structure will be built around them.

This is the first of four changes. The roadmap is in `design.md`.

## What Changes

- Give every executable in `apps.json` exactly one owner, enforced by an integrity test. Entries that only name a shared host program (web apps in Chrome, frameworks on Node.js) keep their id, name and icon and get an empty `executables` list.
- Add one matcher in `domain/` that decides which rule applies to a program: exact name first, then "same catalog entry". Use it in the engine, the disabled-rule check, the Windows priority scan, the Linux scan and the Claude Code ranking.
- One rule then covers all executables of its catalog entry (`teams.exe` and `ms-teams.exe`, `powershell.exe` and `pwsh.exe`). Nothing new is stored in a rule.
- Fix the crash on short non-ASCII process names.
- Repair rules that the picker saved with a wrong catalog name, only while their text is still the default.
- Share the catalog lookups in the frontend and delete the unused detector.

## Capabilities

### New Capabilities
- `app-identity`: How a running program is matched to a catalog entry and to a rule.

### Modified Capabilities
<!-- None: existing requirements stay true; this change makes the code meet them. -->

## Impact

- **Catalog**: `apps.json` (56 entries end with an empty `executables` list), `CONTRIBUTING.md`, the app count in `README.md`.
- **Backend**: new `domain/app_name.rs`, `domain/catalog.rs`, `domain/rule_match.rs`; callers in the engine, watcher, Linux detection and Claude Code ranking.
- **Frontend**: two shared catalog lookups, one by executable for `ProcessPicker` and `AppRuleCard`, one by id or executable for `AppIcon`.
- **Persisted data**: no format change. Going back to v1.1.1 loses nothing.
- **Visible to users** (all in the release notes):
  - Rules that were ignored start working: Edge, and names such as `firefox-esr`, `google-chrome-stable` or `brave-browser`. This includes a saved "Show" window-title choice.
  - With such a rule, a private window shows the app's name, never its title. Today it shows nothing, because the rule is ignored. Accepted as decision D4 in `design.md`.
  - Excel moves from `data` to `productivity`, so its document titles can be shown to users who turned title sharing on.
  - The picker names `soffice.exe` "LibreOffice Writer" instead of "Apache OpenOffice".
