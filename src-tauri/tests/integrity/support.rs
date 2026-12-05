//! Helpers shared by the integrity tests: repository paths, the catalog, icons.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// Mutable URL form used by `icon_url` in `apps.json` and by language icons.
pub const ICONS_URL_BASE: &str = "https://raw.githubusercontent.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/refs/heads/main/public/assets/icons/";

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("src-tauri has a parent directory")
        .to_path_buf()
}

pub fn read_json(relative: &str) -> Value {
    let text = fs::read_to_string(repo_root().join(relative))
        .unwrap_or_else(|error| panic!("cannot read {relative}: {error}"));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{relative} is not JSON: {error}"))
}

pub fn catalog() -> Vec<Value> {
    read_json("apps.json")
        .as_array()
        .expect("apps.json is an array")
        .clone()
}

pub fn catalog_icon_url(app_id: &str) -> String {
    catalog()
        .iter()
        .find(|app| app["id"] == app_id)
        .unwrap_or_else(|| panic!("apps.json has no entry `{app_id}`"))["icon_url"]
        .as_str()
        .unwrap_or_else(|| panic!("`{app_id}` has no icon_url"))
        .to_string()
}

/// The PNG in `public/assets/icons/` that a repository icon URL points to.
pub fn icon_file(url: &str) -> Option<PathBuf> {
    let name = url.strip_prefix(ICONS_URL_BASE)?;
    Some(repo_root().join("public/assets/icons").join(name))
}

pub fn assert_png_exists(path: &Path, what: &str) {
    let bytes =
        fs::read(path).unwrap_or_else(|_| panic!("{what}: missing file {}", path.display()));
    assert!(
        bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "{what}: {} is not a PNG",
        path.display()
    );
}
