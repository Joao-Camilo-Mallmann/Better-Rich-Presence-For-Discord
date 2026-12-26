//! Builders shared by the engine tests.

use crate::domain::window_presence::*;
pub(super) use crate::infrastructure::catalog::load_catalog;

pub(super) fn rule(process_name: &str, enabled: bool) -> AppRule {
    let mut r = AppRule::new(process_name, process_name, "", "", "auto");
    r.enabled = enabled;
    r
}

/// The title context `resolve_window_presence` builds for this window.
pub(super) fn titles<'a>(
    registry: &'a AppCatalog,
    process_name: &str,
    window_title: &str,
    share_window_titles: bool,
) -> TitleContext<'a> {
    title_context(
        process_name,
        process_name,
        registry.find_app(process_name),
        window_title,
        share_window_titles,
    )
}

/// A rule presence with title sharing off: `{title}` does not need it.
pub(super) fn rule_presence(
    registry: &AppCatalog,
    rule: &AppRule,
    process_name: &str,
    window_title: &str,
    discord_icon: Option<String>,
    shared_client: bool,
) -> PresenceData {
    build_presence_from_rule(
        registry,
        rule,
        process_name,
        window_title,
        titles(registry, process_name, window_title, false),
        discord_icon,
        shared_client,
    )
}

/// A generated presence for a user who turned title sharing on.
pub(super) fn fallback_presence(
    registry: &AppCatalog,
    process_name: &str,
    window_title: &str,
    discord_name: Option<String>,
    discord_icon: Option<String>,
    default_app_name: Option<String>,
) -> PresenceData {
    build_fallback_presence(
        registry,
        process_name,
        window_title,
        titles(registry, process_name, window_title, true),
        discord_name,
        discord_icon,
        default_app_name,
    )
}

/// The generated presence for a catalog or unlisted app, with the catalog
/// name as `details`.
pub(super) fn generated(
    process_name: &str,
    window_title: &str,
    share_window_titles: bool,
) -> PresenceData {
    let registry = load_catalog();
    let name = registry.find_app(process_name).map(|app| app.name.clone());
    build_fallback_presence(
        &registry,
        process_name,
        window_title,
        titles(&registry, process_name, window_title, share_window_titles),
        None,
        None,
        name,
    )
}

/// The presence of a rule with the picker's default text and the given
/// per-app title choice, under the given global setting.
pub(super) fn default_rule(
    process_name: &str,
    choice: Option<bool>,
    setting: bool,
    window_title: &str,
) -> PresenceData {
    let registry = load_catalog();
    let mut rule = AppRule::new(process_name, "My App", "", "Working", "auto");
    rule.share_window_title = choice;
    let share = choice.unwrap_or(setting);
    build_presence_from_rule(
        &registry,
        &rule,
        process_name,
        window_title,
        titles(&registry, process_name, window_title, share),
        None,
        true,
    )
}

/// The presence of an enabled rule for `process_name` with the given text.
pub(super) fn ruled(
    process_name: &str,
    details: &str,
    state: &str,
    window_title: &str,
) -> PresenceData {
    let registry = load_catalog();
    let mut rule = AppRule::new(process_name, "My App", details, state, "auto");
    rule.enabled = true;
    rule_presence(&registry, &rule, process_name, window_title, None, true)
}

pub(super) fn prepared(mut data: PresenceData) -> PresenceData {
    prepare_for_discord(&load_catalog(), true, None, &mut data);
    data
}

pub(super) fn detected(
    process_name: &str,
    exe_path: Option<&str>,
    window_title: &str,
) -> WindowSnapshot {
    WindowSnapshot {
        process_name: process_name.to_string(),
        exe_path: exe_path.map(str::to_string),
        window_title: window_title.to_string(),
        ..Default::default()
    }
    .without_placeholder_title()
}

/// What Discord gets for a window without a rule.
pub(super) fn window_presence(process_name: &str, window_title: &str) -> PresenceData {
    let catalog = load_catalog();
    let window = detected(process_name, None, window_title);
    let view = window_view(&window, &[], &catalog, false).expect("the window may be shown");
    prepared(view.presence(&catalog, None, None, true, 1))
}
