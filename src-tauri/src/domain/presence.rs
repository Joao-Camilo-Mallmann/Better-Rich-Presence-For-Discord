//! Pure rules for what a Discord activity contains: its title, text lines and
//! images. The engine applies them; the Status Preview renders the result.

use serde::{Deserialize, Serialize};

use crate::domain::app_name::without_exe_suffix;

/// The data payload that describes the current Rich Presence shown on Discord.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresenceData {
    /// Bold title Discord shows: the Discord application's registered name
    /// (Discord ignores overrides). Filled in by the engine before publishing.
    #[serde(default)]
    pub activity_name: String,
    /// First line under the title; the app name for generated presences (e.g., "Firefox").
    pub details: String,
    /// Second line under the title; what the user is doing (e.g., "Browsing GitHub").
    pub state: String,
    /// Large image: an image URL, or a catalog id / asset key the engine resolves to one.
    pub large_image: String,
    /// Tooltip text for the large image.
    pub large_text: String,
    /// Asset key for the small image.
    pub small_image: String,
    /// Tooltip text for the small image.
    pub small_text: String,
    /// Unix epoch timestamp (seconds) for the elapsed timer.
    pub timestamp: i64,
}

impl PresenceData {
    /// What the preview shows while no app is published.
    pub fn default_at(now: i64) -> Self {
        Self {
            activity_name: DEFAULT_ACTIVITY_NAME.to_string(),
            details: String::from("Browsing the PC"),
            state: String::from("Just chilling..."),
            large_image: LOGO_IMAGE_URL.to_string(),
            large_text: String::from("Better Rich Presence"),
            small_image: String::new(),
            small_text: String::new(),
            timestamp: now,
        }
    }
}

/// Which app is shown instead of the focused one, for the Now view.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PriorityInfo {
    pub active: bool,
    pub prioritized_app: Option<String>,
    pub foreground_app: Option<String>,
}

/// Registered name of the shared Discord application (`BUILT_IN_CLIENT_ID`).
/// Discord always shows it as the activity's bold title.
pub const DEFAULT_ACTIVITY_NAME: &str = "Better Rich Presence";

/// The shared Discord application has no uploaded art assets, so every image
/// sent to it must be a URL. This is the fallback when no app icon is known.
/// jsDelivr base of this repository, without the git ref.
macro_rules! jsdelivr_repo {
    () => {
        "cdn.jsdelivr.net/gh/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord@"
    };
}

/// Git ref the icon URLs are pinned to. Release builds pin the tag of their own
/// version, so a released app never changes its icons.
#[cfg(not(debug_assertions))]
macro_rules! icon_ref {
    () => {
        concat!("v", env!("CARGO_PKG_VERSION"))
    };
}

/// Debug builds use `main`: the tag of the version under development does not
/// exist until the release, and Discord shows a placeholder for a missing image.
#[cfg(debug_assertions)]
macro_rules! icon_ref {
    () => {
        "main"
    };
}

pub const LOGO_IMAGE_URL: &str = concat!(
    "https://",
    jsdelivr_repo!(),
    icon_ref!(),
    "/public/logo-256.png"
);

pub const JSDELIVR_BASE: &str = concat!(jsdelivr_repo!(), icon_ref!(), "/");
const REPO_MUTABLE_BASES: [&str; 3] = [
    "raw.githubusercontent.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/refs/heads/main/",
    "raw.githubusercontent.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/main/",
    "cdn.jsdelivr.net/gh/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord@main/",
];

/// Rule details that older versions saved as "no details given".
const LEGACY_DETAIL_PLACEHOLDERS: [&str; 2] = ["Using the computer", "Usando o computador"];

/// Whether `value` is an HTTPS URL rather than a Discord asset key.
pub fn is_image_url(value: &str) -> bool {
    value.trim().starts_with("https://")
}

/// Whether an app is privacy-sensitive and should suppress default presence
/// unless explicitly enabled by a user rule.
pub fn is_privacy_sensitive_app(
    process_name: &str,
    app_id: Option<&str>,
    category: Option<&str>,
) -> bool {
    if category == Some("security") || app_id == Some("torbrowser") {
        return true;
    }
    let normalized = without_exe_suffix(process_name).to_ascii_lowercase();
    let normalized = normalized.strip_suffix(".bin").unwrap_or(&normalized);
    matches!(
        normalized,
        "1password"
            | "bitwarden"
            | "lastpass"
            | "keepass"
            | "keepass2"
            | "keepassxc"
            | "protonpass"
            | "proton-pass"
            | "dashlane"
            | "enpass"
            | "roboform"
            | "nordpass"
            | "veracrypt"
            | "kleopatra"
            | "seahorse"
            | "torbrowser"
            | "tor-browser"
    )
}

/// Rewrites an image URL for Discord: `.svg` becomes its `.png` sibling (Discord
/// cannot render SVG) and mutable GitHub Raw / `@main` URLs become the release-pinned
/// jsDelivr URL. Other strings are only trimmed.
pub fn discord_image_url(icon: &str) -> String {
    let icon = icon.trim();
    if !is_image_url(icon) {
        return icon.to_string();
    }

    let mut url = match icon.strip_suffix(".svg") {
        Some(stem) => format!("{stem}.png"),
        None => icon.to_string(),
    };
    for raw in REPO_MUTABLE_BASES {
        url = url.replace(raw, JSDELIVR_BASE);
    }
    url
}

/// Values that mean "no specific image": the app's own icon, if any, applies.
fn is_placeholder_image(value: &str) -> bool {
    value.is_empty() || value.eq_ignore_ascii_case("auto") || value.eq_ignore_ascii_case("default")
}

/// Resolves a presence's large image to something Discord can render.
///
/// URLs are kept (rewritten by [`discord_image_url`]). Any other value is looked
/// up in the catalog by app id or executable through `catalog_icon`. On the shared
/// client, which has no uploaded assets, everything else becomes [`LOGO_IMAGE_URL`].
/// An app's own Discord application may have uploaded assets, so there an
/// unknown key is passed through.
pub fn resolve_large_image(
    value: &str,
    shared_client: bool,
    catalog_icon: impl Fn(&str) -> Option<String>,
) -> String {
    let value = value.trim();
    if is_image_url(value) {
        return discord_image_url(value);
    }
    if !is_placeholder_image(value) {
        if let Some(url) = catalog_icon(value) {
            return discord_image_url(&url);
        }
        if !shared_client {
            return value.to_string();
        }
    }
    LOGO_IMAGE_URL.to_string()
}

/// Resolves a presence's small image to something Discord can render, or an
/// empty string when no small image badge should be shown.
///
/// Unlike [`resolve_large_image`], empty, placeholder, or unknown values on the
/// shared client resolve to `""` rather than [`LOGO_IMAGE_URL`]. Off the shared
/// client, an unknown non-empty, non-placeholder key passes through unchanged.
pub fn resolve_small_image(
    value: &str,
    shared_client: bool,
    catalog_icon: impl Fn(&str) -> Option<String>,
) -> String {
    let value = value.trim();
    if is_image_url(value) {
        return discord_image_url(value);
    }
    if !is_placeholder_image(value) {
        if let Some(url) = catalog_icon(value) {
            return discord_image_url(&url);
        }
        if !shared_client {
            return value.to_string();
        }
    }
    String::new()
}

/// The bold title Discord shows: the shared application's name, else the name
/// Discord reported for the app's own application, else the app name.
pub fn activity_name(
    shared_client: bool,
    discord_app_name: Option<&str>,
    app_name: &str,
) -> String {
    if shared_client {
        return DEFAULT_ACTIVITY_NAME.to_string();
    }
    match discord_app_name.map(str::trim).filter(|n| !n.is_empty()) {
        Some(name) => name.to_string(),
        None => app_name.trim().to_string(),
    }
}

/// The `details` line of a rule presence. The rule's own text wins; on the shared
/// client it is prefixed with the app name so Discord names the app. Empty text
/// and legacy placeholders become the app name.
pub fn rule_details(display_name: &str, rendered_details: &str, shared_client: bool) -> String {
    let name = display_name.trim();
    let details = rendered_details.trim();

    let is_placeholder = details.is_empty()
        || LEGACY_DETAIL_PLACEHOLDERS
            .iter()
            .any(|p| details.eq_ignore_ascii_case(p));
    if is_placeholder {
        return if name.is_empty() {
            details.to_string()
        } else {
            name.to_string()
        };
    }

    if !shared_client || name.is_empty() || details.to_lowercase().contains(&name.to_lowercase()) {
        return details.to_string();
    }
    format!("{name} - {details}")
}

/// The `details` line of an IDE presence: `<IDE> · <workspace>`, or `<IDE>`
/// when no workspace is known.
pub fn ide_details(ide_name: &str, workspace: Option<&str>) -> String {
    let ide = ide_name.trim();
    let workspace = workspace.map(str::trim).filter(|s| !s.is_empty());
    match (ide.is_empty(), workspace) {
        (false, Some(ws)) => format!("{ide} · {ws}"),
        (false, None) => ide.to_string(),
        (true, Some(ws)) => ws.to_string(),
        (true, None) => String::new(),
    }
}

/// The `state` line of an IDE presence, from the parsed file, workspace, and
/// optional detected language name.
pub fn ide_state(
    file_name: Option<&str>,
    workspace: Option<&str>,
    language_name: Option<&str>,
) -> String {
    let file = file_name.map(str::trim).filter(|s| !s.is_empty());
    let workspace = workspace.map(str::trim).filter(|s| !s.is_empty());
    let language = language_name.map(str::trim).filter(|s| !s.is_empty());
    match (file, workspace, language) {
        (Some(file), _, Some(lang)) => format!("Editing {file} ({lang})"),
        (Some(file), _, None) => format!("Editing {file}"),
        (None, Some(workspace), _) => format!("Working on {workspace}"),
        (None, None, _) => "Active".to_string(),
    }
}

/// The window title to build a presence from. Activity detection reports the
/// process name as the title when it cannot read a real one (for example
/// `code` or `code.exe`); such a title carries no window content, so it is
/// returned as `""`. Any other title is returned unchanged.
pub fn meaningful_window_title<'a>(process_name: &str, window_title: &'a str) -> &'a str {
    let process = without_exe_suffix(process_name);
    let title = without_exe_suffix(window_title);
    if !process.is_empty() && title.to_lowercase() == process.to_lowercase() {
        ""
    } else {
        window_title
    }
}

/// Whether an Apps rule has no text of its own: `details` is empty or the app's
/// name, `state` is empty or `Working`, which earlier versions of the "Add app"
/// picker filled in. Such a rule shows generated text (what the app is for, or
/// file, workspace and language in an IDE); a rule with custom text keeps it.
/// Must match `hasDefaultRuleText` in `AppRuleCard.tsx`.
pub fn rule_has_default_text(display_name: &str, details: &str, state: &str) -> bool {
    let details = details.trim();
    let state = state.trim();
    (details.is_empty() || details.eq_ignore_ascii_case(display_name.trim()))
        && (state.is_empty() || state.eq_ignore_ascii_case("Working"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_repeating_the_process_name_is_dropped() {
        assert_eq!(meaningful_window_title("code", "code"), "");
        assert_eq!(meaningful_window_title("Code.exe", "code.exe"), "");
        assert_eq!(meaningful_window_title("code.exe", " Code "), "");
        assert_eq!(meaningful_window_title("code", "code.EXE"), "");
        // Case folding and the `.exe` check also work on non-ASCII names.
        assert_eq!(meaningful_window_title("Códe", "códe"), "");
        assert_eq!(meaningful_window_title("CÓDE.exe", "códe"), "");
        assert_eq!(meaningful_window_title("日本", "日本"), "");
    }

    #[test]
    fn real_titles_are_kept_unchanged() {
        let title = "main.rs - code - Visual Studio Code";
        assert_eq!(meaningful_window_title("code", title), title);
        assert_eq!(meaningful_window_title("code", "codex"), "codex");
        assert_eq!(meaningful_window_title("code", " main.rs "), " main.rs ");
        assert_eq!(meaningful_window_title("code", ""), "");
        // Only one trailing `.exe` is ignored, and nothing inside the name.
        assert_eq!(
            meaningful_window_title("code.exe", "code.exe.exe"),
            "code.exe.exe"
        );
        assert_eq!(meaningful_window_title("code", "code .exe"), "code .exe");
        // A process name that normalizes to nothing never hides a title.
        assert_eq!(meaningful_window_title("", "Report Q3"), "Report Q3");
        assert_eq!(meaningful_window_title("", ".exe"), ".exe");
        assert_eq!(meaningful_window_title(".exe", ".exe"), ".exe");
        assert_eq!(meaningful_window_title(".exe", "Report Q3"), "Report Q3");
        // Non-ASCII input must not panic on the `.exe` check.
        assert_eq!(meaningful_window_title("日本", "Report"), "Report");
        assert_eq!(meaningful_window_title("code", "日本"), "日本");
    }

    #[test]
    fn default_rule_text_is_detected() {
        assert!(rule_has_default_text("Code", "Code", "Working"));
        assert!(rule_has_default_text("Code", "", ""));
        assert!(!rule_has_default_text("Code", "Hacking {file}", "Working"));
        assert!(!rule_has_default_text("Code", "Code", "In the zone"));
    }

    fn catalog(id: &str) -> Option<String> {
        match id {
            "firefox" => Some("https://example.com/firefox.png".to_string()),
            "cursor" => Some(
                "https://raw.githubusercontent.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/refs/heads/main/public/assets/icons/cursor.png"
                    .to_string(),
            ),
            _ => None,
        }
    }

    #[test]
    fn image_url_rewrites_raw_github_to_jsdelivr() {
        let input = "https://raw.githubusercontent.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/main/public/assets/icons/simple-icons-zenbrowser.png";
        let expected =
            format!("https://{JSDELIVR_BASE}public/assets/icons/simple-icons-zenbrowser.png");
        assert_eq!(discord_image_url(input), expected);
    }

    #[test]
    fn cleartext_http_image_url_is_rejected_on_shared_client() {
        assert!(!is_image_url("http://example.com/icon.png"));
        assert_eq!(
            resolve_large_image("http://example.com/icon.png", true, catalog),
            LOGO_IMAGE_URL
        );
    }

    #[test]
    fn privacy_sensitive_apps_are_identified() {
        assert!(is_privacy_sensitive_app(
            "1password.exe",
            Some("1password"),
            Some("security")
        ));
        assert!(is_privacy_sensitive_app("keepassxc", None, None));
        assert!(is_privacy_sensitive_app(
            "firefox",
            Some("torbrowser"),
            Some("browser")
        ));
        assert!(!is_privacy_sensitive_app(
            "code.exe",
            Some("vscode"),
            Some("editor")
        ));
    }

    #[test]
    fn image_url_turns_svg_into_png() {
        assert_eq!(
            discord_image_url("https://example.com/a.svg"),
            "https://example.com/a.png"
        );
    }

    #[test]
    fn image_url_passes_plain_strings_through() {
        assert_eq!(discord_image_url(" default "), "default");
        assert_eq!(
            discord_image_url("simple-icons:zenbrowser"),
            "simple-icons:zenbrowser"
        );
    }

    #[test]
    fn large_image_keeps_urls() {
        assert_eq!(
            resolve_large_image("https://example.com/x.png", true, catalog),
            "https://example.com/x.png"
        );
    }

    #[test]
    fn large_image_placeholders_become_logo() {
        for value in ["", "auto", "default", "DEFAULT", "  "] {
            assert_eq!(resolve_large_image(value, true, catalog), LOGO_IMAGE_URL);
            assert_eq!(resolve_large_image(value, false, catalog), LOGO_IMAGE_URL);
        }
    }

    #[test]
    fn large_image_catalog_id_becomes_its_icon_url() {
        assert_eq!(
            resolve_large_image("firefox", true, catalog),
            "https://example.com/firefox.png"
        );
        assert_eq!(
            resolve_large_image("cursor", true, catalog),
            format!("https://{JSDELIVR_BASE}public/assets/icons/cursor.png")
        );
    }

    #[test]
    fn large_image_unknown_key_becomes_logo_on_shared_client() {
        for key in [
            "idle",
            "rust-logo",
            "file-icon",
            "simple-icons:vscode",
            "vscodium",
        ] {
            assert_eq!(resolve_large_image(key, true, catalog), LOGO_IMAGE_URL);
        }
    }

    #[test]
    fn large_image_unknown_key_passes_through_on_own_client() {
        assert_eq!(
            resolve_large_image("my-uploaded-asset", false, catalog),
            "my-uploaded-asset"
        );
    }

    #[test]
    fn activity_name_on_shared_client_is_the_shared_app_name() {
        assert_eq!(
            activity_name(true, Some("Other"), "Firefox"),
            DEFAULT_ACTIVITY_NAME
        );
    }

    #[test]
    fn activity_name_on_own_client_prefers_the_discord_name() {
        assert_eq!(
            activity_name(false, Some("Spotify Premium"), "Spotify"),
            "Spotify Premium"
        );
        assert_eq!(activity_name(false, Some("  "), "Spotify"), "Spotify");
        assert_eq!(activity_name(false, None, "Spotify"), "Spotify");
    }

    #[test]
    fn rule_details_prefixes_the_app_name_on_shared_client() {
        assert_eq!(
            rule_details("Notes", "Writing Plan", true),
            "Notes - Writing Plan"
        );
    }

    #[test]
    fn rule_details_keeps_text_that_names_the_app() {
        assert_eq!(rule_details("Notes", "Taking notes", true), "Taking notes");
    }

    #[test]
    fn rule_details_keeps_text_on_own_client() {
        assert_eq!(rule_details("Notes", "Writing Plan", false), "Writing Plan");
    }

    #[test]
    fn rule_details_empty_or_legacy_becomes_the_app_name() {
        assert_eq!(rule_details("Notes", "", true), "Notes");
        assert_eq!(rule_details("Notes", "Using the computer", true), "Notes");
        assert_eq!(rule_details("Notes", "usando o computador", false), "Notes");
    }

    #[test]
    fn small_image_rewrites_urls_and_resolves_catalog_ids() {
        let raw_rust = "https://raw.githubusercontent.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/refs/heads/main/public/assets/icons/rust.png";
        assert_eq!(
            resolve_small_image(raw_rust, true, catalog),
            format!("https://{JSDELIVR_BASE}public/assets/icons/rust.png")
        );
        assert_eq!(
            resolve_small_image("firefox", true, catalog),
            "https://example.com/firefox.png"
        );
        assert_eq!(
            resolve_small_image("cursor", true, catalog),
            format!("https://{JSDELIVR_BASE}public/assets/icons/cursor.png")
        );
    }

    #[test]
    fn small_image_placeholders_and_unknown_on_shared_client_become_empty() {
        for value in ["", "  ", "auto", "default", "DEFAULT"] {
            assert_eq!(resolve_small_image(value, true, catalog), "");
            assert_eq!(resolve_small_image(value, false, catalog), "");
        }
        assert_eq!(resolve_small_image("unknown-key", true, catalog), "");
    }

    #[test]
    fn small_image_unknown_key_passes_through_on_own_client() {
        assert_eq!(
            resolve_small_image("my-uploaded-badge", false, catalog),
            "my-uploaded-badge"
        );
    }

    #[test]
    fn ide_details_formats_with_and_without_workspace() {
        assert_eq!(
            ide_details("Visual Studio Code", Some("my-project")),
            "Visual Studio Code · my-project"
        );
        assert_eq!(
            ide_details("Visual Studio Code", None),
            "Visual Studio Code"
        );
        assert_eq!(
            ide_details("Visual Studio Code", Some("  ")),
            "Visual Studio Code"
        );
    }

    #[test]
    fn ide_state_sentences() {
        assert_eq!(
            ide_state(Some("main.rs"), Some("my-project"), Some("Rust")),
            "Editing main.rs (Rust)"
        );
        assert_eq!(
            ide_state(Some("test.unknown"), Some("my-project"), None),
            "Editing test.unknown"
        );
        assert_eq!(
            ide_state(Some("test.unknown"), None, Some("  ")),
            "Editing test.unknown"
        );
        assert_eq!(ide_state(None, Some("my-app"), None), "Working on my-app");
        assert_eq!(
            ide_state(Some(" "), Some("my-app"), Some("Rust")),
            "Working on my-app"
        );
        assert_eq!(ide_state(None, None, None), "Active");
        assert_eq!(ide_state(None, Some(" "), None), "Active");
    }
}
