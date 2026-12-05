//! Every icon in `apps.json` exists in `public/assets/icons/`.

use crate::support::*;

#[test]
fn every_catalog_icon_exists_in_the_repository() {
    let mut checked = 0;
    for app in catalog() {
        let id = app["id"].as_str().expect("every app has an id");
        let Some(url) = app["icon_url"].as_str() else {
            continue;
        };
        let path = icon_file(url).unwrap_or_else(|| {
            panic!("`{id}`: icon_url must point to public/assets/icons/ on main, got {url}")
        });
        assert_png_exists(&path, id);
        checked += 1;
    }
    assert!(checked > 0, "no catalog icon was checked");
}

#[test]
fn vscode_and_claude_icons_exist() {
    for id in ["vscode", "claude_code", "claude_desktop"] {
        let url = catalog_icon_url(id);
        let path = icon_file(&url).unwrap_or_else(|| panic!("`{id}`: unexpected icon_url {url}"));
        assert_png_exists(&path, id);
    }
}
