//! The list of games that Discord shows by itself (`assets/games.txt`).

use std::fs;

use crate::support::*;

fn lines() -> Vec<String> {
    let text = fs::read_to_string(repo_root().join("src-tauri/assets/games.txt"))
        .expect("the game list exists");
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .map(str::to_string)
        .collect()
}

#[test]
fn every_line_is_an_executable() {
    let lines = lines();
    assert!(lines.len() > 5000, "only {} lines", lines.len());
    for line in &lines {
        let (path, argument) = line.split_once('\t').unwrap_or((line, "-"));
        assert!(!path.is_empty() && !argument.is_empty(), "{line:?}");
        assert!(!path.contains('\\') && !path.ends_with('/'), "{line:?}");
        assert_eq!(line, &line.to_lowercase());
    }
}

/// Discord Application IDs are developer credentials and are never committed.
#[test]
fn the_list_holds_no_application_id() {
    for line in lines() {
        let longest = line
            .split(|c: char| !c.is_ascii_digit())
            .map(str::len)
            .max()
            .unwrap_or(0);
        assert!(longest < 15, "{line:?} may hold an ID");
    }
}
