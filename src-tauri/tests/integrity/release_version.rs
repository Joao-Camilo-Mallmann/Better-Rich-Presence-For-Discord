//! The version is the same in every file a release is built from.

use crate::support::*;

#[test]
fn version_is_the_same_in_every_file() {
    let cargo = env!("CARGO_PKG_VERSION");
    assert_eq!(
        read_json("package.json")["version"],
        cargo,
        "package.json and src-tauri/Cargo.toml disagree"
    );
    assert_eq!(
        read_json("src-tauri/tauri.conf.json")["version"],
        cargo,
        "src-tauri/tauri.conf.json and src-tauri/Cargo.toml disagree"
    );
}
