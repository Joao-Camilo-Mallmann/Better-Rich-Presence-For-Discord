//! Image URLs sent to Discord: the pinned git ref and the fallback logo.

use crate::support::*;
use better_rich_presence_lib::domain::presence::{
    discord_image_url, JSDELIVR_BASE, LOGO_IMAGE_URL,
};

#[test]
fn icons_are_sent_to_discord_from_the_expected_git_ref() {
    // Release builds pin their own tag; debug builds use `main`, because the
    // tag of the version under development does not exist yet.
    let expected_ref = if cfg!(debug_assertions) {
        "@main/".to_string()
    } else {
        format!("@v{}/", env!("CARGO_PKG_VERSION"))
    };
    assert!(JSDELIVR_BASE.ends_with(&expected_ref), "{JSDELIVR_BASE}");
    assert!(LOGO_IMAGE_URL.contains(&expected_ref), "{LOGO_IMAGE_URL}");

    for id in ["vscode", "claude_code"] {
        let sent = discord_image_url(&catalog_icon_url(id));
        let prefix = format!("https://{JSDELIVR_BASE}public/assets/icons/");
        assert!(sent.starts_with(&prefix), "`{id}` is sent as {sent}");
        assert!(sent.ends_with(".png"), "`{id}` is sent as {sent}");
    }
}

#[test]
fn logo_sent_as_the_fallback_image_exists() {
    assert!(LOGO_IMAGE_URL.ends_with("/public/logo-256.png"));
    assert_png_exists(&repo_root().join("public/logo-256.png"), "logo");
}
