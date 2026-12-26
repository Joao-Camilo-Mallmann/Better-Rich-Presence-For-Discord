//! Tests of the presence engine, one file per feature. Shared builders live in
//! `support.rs`. A new feature gets its own file, registered below.

mod app_matching;
mod claude_code;
mod editor_presence;
mod presence_layout;
mod reconnect;
mod rule_presence;
mod support;
mod title_privacy;
mod window_snapshot;

mod settle;
