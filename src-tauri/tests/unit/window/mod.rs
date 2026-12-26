//! Tests of the window-to-presence rules, one file per feature. Shared builders
//! live in `support.rs`. A new feature gets its own file, registered below.

mod app_matching;
mod claude_code;
mod editor_presence;
mod presence_layout;
mod rule_presence;
mod support;
mod title_privacy;
mod vscode_titles;
mod window_snapshot;
