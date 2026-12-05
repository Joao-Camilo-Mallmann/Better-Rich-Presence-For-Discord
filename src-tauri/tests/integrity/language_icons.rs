//! Language badge icons exist for the common languages.

use crate::support::*;
use better_rich_presence_lib::domain::language::{detect_language, language_icon_url};

#[test]
fn common_language_icons_exist() {
    for file in [
        "main.rs",
        "app.ts",
        "App.tsx",
        "index.js",
        "main.py",
        "main.go",
        "Main.java",
        "index.html",
        "style.css",
        "data.json",
        "README.md",
        "Cargo.toml",
    ] {
        let language =
            detect_language(file).unwrap_or_else(|| panic!("no language detected for {file}"));
        let url = language_icon_url(language.icon);
        let path = icon_file(&url).unwrap_or_else(|| panic!("{file}: unexpected icon URL {url}"));
        assert_png_exists(&path, file);
    }
}
