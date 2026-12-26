//! Infrastructure layer: adapters for the operating system, Discord, Claude
//! Code, files and the network.

pub mod activity;
pub mod autostart;
pub mod catalog;
pub mod claude_code_config;
pub mod claude_code_hooks;
pub mod claude_code_metadata;
pub mod claude_code_server;
pub mod detection_status;
pub mod discord;
pub mod installed_apps;
pub mod logger;
pub mod lookups;
pub mod processes;
pub mod store;
pub mod updater;
