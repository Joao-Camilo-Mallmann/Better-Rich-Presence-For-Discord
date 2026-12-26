pub mod claude_code_config;
pub mod claude_code_metadata;
pub mod claude_code_server;
pub mod detection_status;
pub mod discord;
pub mod engine;
#[cfg(target_os = "linux")]
pub mod linux;
// Pure parsers: their tests run on every system.
#[cfg(all(test, not(target_os = "linux")))]
#[allow(dead_code)]
#[path = "linux/parsers.rs"]
mod linux_parsers;
pub mod logger;
pub mod watcher;
