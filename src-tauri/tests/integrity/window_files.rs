//! What the window loads: the security rules in `tauri.conf.json` block styles and
//! fonts from other servers, without an error the user would see.

use std::fs;

use crate::support::repo_root;

#[test]
fn styles_and_fonts_ship_with_the_app() {
    for file in ["index.html", "src/globals.css"] {
        let text = fs::read_to_string(repo_root().join(file)).unwrap();
        // Also without a scheme, as in `//fonts.example.com`.
        assert!(!text.contains("//"), "{file} loads something remote");
    }
}
