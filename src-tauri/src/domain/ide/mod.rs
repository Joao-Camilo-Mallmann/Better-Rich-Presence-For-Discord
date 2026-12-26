//! VS Code and its forks: recognized by their window title.

pub mod activity_builder;
pub mod registry;
pub mod title_parser;
mod types;

pub use types::{Ide, IdeContext};
