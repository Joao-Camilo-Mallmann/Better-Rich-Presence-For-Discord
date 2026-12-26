//! Every executable in `apps.json` belongs to one entry. The lookup returns a
//! single entry per name, so a shared name would show one app as another.

use std::collections::BTreeMap;

use crate::support::*;

#[test]
fn every_executable_has_one_owner() {
    let mut owners: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for app in catalog() {
        let id = app["id"].as_str().expect("every app has an id").to_string();
        let executables = app["executables"]
            .as_array()
            .unwrap_or_else(|| panic!("`{id}` has no executables list"));
        for executable in executables {
            let name = executable.as_str().expect("an executable is a string");
            let name = name.trim().to_lowercase();
            let name = name.strip_suffix(".exe").unwrap_or(&name).to_string();
            let ids = owners.entry(name).or_default();
            if !ids.contains(&id) {
                ids.push(id.clone());
            }
        }
    }

    let shared: Vec<String> = owners
        .iter()
        .filter(|(_, ids)| ids.len() > 1)
        .map(|(name, ids)| format!("{name}: {}", ids.join(", ")))
        .collect();
    assert!(
        shared.is_empty(),
        "executables claimed by several entries (keep one owner, see CONTRIBUTING.md):\n{}",
        shared.join("\n")
    );
}
