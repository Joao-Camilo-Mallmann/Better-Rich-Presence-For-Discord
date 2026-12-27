//! Repository integrity tests: the files a release is built from agree with
//! each other. Discord draws a "?" placeholder for a missing image, so a broken
//! icon is only visible on Discord unless a test catches it here.
//!
//! One module per feature, all in one test binary. A new feature gets its own
//! file, registered below; shared helpers go in `support.rs`. These tests read
//! repository files only: no Tauri, Discord, or network.

mod support;

mod catalog_executables;
mod catalog_icons;
mod discord_images;
mod frontend_contract;
mod game_list;
mod language_icons;
mod layers;
mod release_version;
mod window_files;
