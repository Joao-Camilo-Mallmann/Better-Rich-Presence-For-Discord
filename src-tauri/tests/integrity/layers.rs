//! Dependencies point inward: `domain/` knows only the standard library and
//! serde, `application/` knows no operating system, network, Tauri or adapter.

use std::fs;
use std::path::{Path, PathBuf};

use crate::support::*;

const OUTSIDE: [&str; 11] = [
    "tauri",
    "windows",
    "winreg",
    "sysinfo",
    "reqwest",
    "discord_presence",
    "getrandom",
    "std::fs",
    "std::process",
    "crate::infrastructure",
    "crate::interface",
];

const NOT_IN_DOMAIN: [&str; 5] = ["crate::application", "tokio", "chrono", "log", "serde_json"];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("layer folder is readable") {
        let path = entry.expect("layer entry is readable").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Lines that name a path starting with one of `forbidden`. Comments and the
/// tests at the end of a file do not count.
fn violations(source: &str, forbidden: &[&str]) -> Vec<String> {
    let code = source.split("#[cfg(test)]").next().unwrap_or(source);
    code.lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .filter(|line| {
            forbidden.iter().any(|path| {
                line.match_indices(path).any(|(at, _)| {
                    let ends = !line[at + path.len()..]
                        .starts_with(|c: char| c.is_alphanumeric() || c == '_');
                    let is_path = path.contains("::") || line[at + path.len()..].starts_with("::");
                    ends && is_path
                        && !line[..at]
                            .ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == ':')
                })
            })
        })
        .map(|line| line.trim().to_string())
        .collect()
}

fn check(layer: &str, forbidden: &[&str]) {
    let root = repo_root().join("src-tauri/src").join(layer);
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    assert!(!files.is_empty(), "no files in {layer}/");
    let found: Vec<String> = files
        .iter()
        .flat_map(|path| {
            let source = fs::read_to_string(path).expect("source file is readable");
            let name = path
                .strip_prefix(&root)
                .unwrap_or(path)
                .display()
                .to_string();
            violations(&source, forbidden)
                .into_iter()
                .map(move |line| format!("{layer}/{name}: {line}"))
        })
        .collect();
    assert!(
        found.is_empty(),
        "these lines break the layer rules in .agents/AGENTS.md:\n{}",
        found.join("\n")
    );
}

#[test]
fn domain_knows_only_std_and_serde() {
    check("domain", &[&OUTSIDE[..], &NOT_IN_DOMAIN[..]].concat());
}

/// `infrastructure/` and `lib.rs` start tasks; a use case is one future.
#[test]
fn application_knows_no_adapter_and_starts_no_task() {
    check("application", &[&OUTSIDE[..], &["tokio::spawn"]].concat());
}

#[test]
fn a_forbidden_import_is_found() {
    let source = "use tauri::Emitter;\n// tauri::ok\nlet x = my_tauri::y();\n\
                  #[cfg(test)]\nuse std::fs::read;\n";
    assert_eq!(violations(source, &OUTSIDE), ["use tauri::Emitter;"]);
}
