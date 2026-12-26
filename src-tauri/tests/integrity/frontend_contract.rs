//! Every command the frontend calls and every event it listens to exists in the
//! backend. Both sides name them with strings, so nothing else would notice.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::support::*;

/// Frontend functions whose first argument is a command name.
const COMMAND_CALLS: [&str; 3] = ["invoke", "withRefresh", "run"];

fn sources(relative: &str, extensions: &[&str]) -> String {
    fn collect(dir: &Path, extensions: &[&str], out: &mut String) {
        for entry in fs::read_dir(dir).expect("source folder is readable") {
            let path = entry.expect("source entry is readable").path();
            if path.is_dir() {
                collect(&path, extensions, out);
            } else if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| extensions.contains(&e))
            {
                out.push_str(&fs::read_to_string(&path).expect("source file is readable"));
                out.push('\n');
            }
        }
    }
    let mut out = String::new();
    collect(&repo_root().join(relative), extensions, &mut out);
    out
}

/// The text before a trailing `<…>` type argument, if there is one.
fn without_type_argument(text: &str) -> &str {
    let text = text.trim_end();
    if !text.ends_with('>') {
        return text;
    }
    let mut depth = 0;
    for (index, c) in text.char_indices().rev() {
        match c {
            '>' => depth += 1,
            '<' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return text[..index].trim_end();
        }
    }
    text
}

/// String literals passed as the first argument to one of `functions`.
fn first_arguments(source: &str, functions: &[&str]) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for (open, _) in source.match_indices('(') {
        let argument = source[open + 1..].trim_start();
        let Some(literal) = argument.strip_prefix('"').and_then(|a| a.split('"').next()) else {
            continue;
        };
        let callee = without_type_argument(&source[..open]);
        let name = callee
            .rsplit(|c: char| !c.is_alphanumeric() && c != '_')
            .next()
            .unwrap_or("");
        if functions.contains(&name) {
            found.insert(literal.to_string());
        }
    }
    found
}

#[test]
fn every_command_the_frontend_calls_is_registered() {
    let backend = sources("src-tauri/src", &["rs"]);
    let handler = backend
        .split("generate_handler![")
        .nth(1)
        .and_then(|rest| rest.split(']').next())
        .expect("lib.rs registers the commands");
    let registered: BTreeSet<&str> = handler
        .split(',')
        .filter_map(|path| path.trim().rsplit("::").next())
        .filter(|name| !name.is_empty())
        .collect();

    let called = first_arguments(&sources("src", &["ts", "tsx"]), &COMMAND_CALLS);
    assert!(called.len() >= 15, "only found {called:?}");
    for command in &called {
        assert!(
            registered.contains(command.as_str()),
            "the frontend calls `{command}`, which lib.rs does not register"
        );
    }
}

#[test]
fn every_event_the_frontend_listens_to_is_sent() {
    let backend = sources("src-tauri/src", &["rs"]);
    let events = first_arguments(&sources("src", &["ts", "tsx"]), &["listen"]);
    assert!(events.len() >= 7, "only found {events:?}");
    for event in &events {
        assert!(
            backend.contains(&format!("\"{event}\"")),
            "the frontend listens to `{event}`, which the backend never sends"
        );
    }
}
