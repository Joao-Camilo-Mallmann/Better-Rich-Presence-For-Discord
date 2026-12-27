//! From a window to a presence: which app it is, which rule applies, and the
//! text and images Discord gets. Pure rules; the engine decides when to publish.

use crate::domain::activity_text::format_app_presence;
use crate::domain::app_name::{
    display_process_name, normalize_process_name, title_case_process_name,
};
use crate::domain::browser::{classify_browser_window, is_browser_process, WindowPrivacy};
use crate::domain::catalog::{AppCatalog, AppEntry};
use crate::domain::claude_code::{
    claude_code_takes_precedence, ClaudeSession, CLAUDE_CODE_CATALOG_ID,
};
use crate::domain::editor::{
    parse_editor_title, parse_vscode_title, EditorTitleContext, VsCodeWindow,
};
use crate::domain::presence::{
    activity_name, ide_details, ide_state, is_privacy_sensitive_app, meaningful_window_title,
    resolve_large_image, resolve_small_image, rule_details, rule_has_default_text, PresenceData,
};
use crate::domain::rule::AppRule;
use crate::domain::rule_match::{match_rule, Program, RuleMatch};
use crate::domain::title_privacy::{publishable_title, TitleSource};

/// A window as detection reported it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindowSnapshot {
    pub process_name: String,
    /// Full executable path when available (used to disambiguate browser forks
    /// that share an upstream binary name such as `chrome.exe`).
    pub exe_path: Option<String>,
    /// Alternative lowercase names for the same app (e.g. the Linux window class
    /// or kernel process name), tried in order. Empty on Windows.
    pub aliases: Vec<String>,
    pub window_title: String,
    /// Shown because of its rule although another app has focus.
    pub is_prioritized: bool,
    /// The app that has focus instead.
    pub foreground_app: Option<String>,
}

impl WindowSnapshot {
    /// Detection reports the process name as the title when it cannot read a
    /// real one. That placeholder is dropped here so nothing downstream parses
    /// it as window content.
    pub fn without_placeholder_title(mut self) -> Self {
        let title = meaningful_window_title(&self.process_name, &self.window_title).to_string();
        self.window_title = title;
        self
    }
}

/// Chooses the timestamp for an outgoing presence: honors explicit non-zero
/// session/workspace timestamps (e.g. Claude Code sessions, IDEs, idle),
/// otherwise preserves the current timer on the same client ID.
pub fn resolve_timestamp<Id: PartialEq>(
    current_client_id: Id,
    current_timestamp: i64,
    next_client_id: Id,
    requested_timestamp: i64,
    now: i64,
) -> i64 {
    if requested_timestamp > 0 {
        requested_timestamp
    } else if next_client_id == current_client_id && current_timestamp > 0 {
        current_timestamp
    } else {
        now
    }
}

/// Builds the presence payload for an active Claude Code session.
pub fn build_claude_code_presence(
    session: &ClaudeSession,
    active_count: usize,
    show_chat_title: bool,
) -> PresenceData {
    PresenceData {
        activity_name: String::new(),
        details: session.details_text(),
        state: session.state_text_rich(show_chat_title),
        large_image: CLAUDE_CODE_CATALOG_ID.to_string(),
        large_text: session.large_text(active_count),
        small_image: String::new(),
        small_text: String::new(),
        timestamp: session.started_at,
    }
}

/// The rule that applies to a window, enabled or not.
pub fn window_rule(
    snapshot: &WindowSnapshot,
    rules: &[AppRule],
    catalog: &AppCatalog,
) -> Option<RuleMatch> {
    let program = Program::new(
        &snapshot.process_name,
        snapshot.exe_path.as_deref(),
        &snapshot.window_title,
        &snapshot.aliases,
    );
    match_rule(rules, catalog, &program)
}

/// Resolves a window snapshot to its effective app name, applying browser
/// fork disambiguation (e.g. Helium running as `chrome.exe`) before rule and
/// catalog alias lookup.
pub fn resolve_window_effective_name(
    snapshot: &WindowSnapshot,
    rules: &[AppRule],
    catalog: &AppCatalog,
) -> String {
    if let Some(browser_id) = crate::domain::browser::disambiguate_browser(
        &snapshot.process_name,
        snapshot.exe_path.as_deref(),
        &snapshot.window_title,
    ) {
        return browser_id.to_string();
    }
    resolve_effective_name(&snapshot.process_name, &snapshot.aliases, rules, catalog)
}

/// Picks the name the engine uses for a window: the first candidate
/// (`process_name`, then `aliases`) that matches an enabled rule, else the
/// first that matches the app catalog, else `process_name` unchanged.
pub fn resolve_effective_name(
    process_name: &str,
    aliases: &[String],
    rules: &[AppRule],
    catalog: &AppCatalog,
) -> String {
    if aliases.is_empty() {
        return process_name.to_string();
    }

    let candidates: Vec<&str> = std::iter::once(process_name)
        .chain(aliases.iter().map(String::as_str))
        .filter(|c| !c.trim().is_empty())
        .collect();

    if let Some(c) = candidates.iter().find(|c| {
        let name = normalize_process_name(c);
        rules
            .iter()
            .any(|r| r.enabled && normalize_process_name(&r.process_name) == name)
    }) {
        return c.to_string();
    }

    if let Some(c) = candidates.iter().find(|c| catalog.find_app(c).is_some()) {
        return c.to_string();
    }

    process_name.to_string()
}

/// An editor window, with the file and workspace its title names.
pub enum EditorWindow<'a> {
    VsCode(VsCodeWindow),
    Other(&'a AppEntry, EditorTitleContext),
}

impl EditorWindow<'_> {
    pub fn context(&self) -> &EditorTitleContext {
        match self {
            Self::VsCode(window) => &window.context,
            Self::Other(_, context) => context,
        }
    }
}

/// Reads an editor window's title. VS Code is recognized by its title, also when
/// the process is not in the catalog; a known app of another kind (a browser on a
/// page about VS Code) is never taken for an editor.
pub fn editor_window<'a>(app: Option<&'a AppEntry>, title: &str) -> Option<EditorWindow<'a>> {
    if app.is_some_and(|app| app.category != "editor") {
        return None;
    }
    if let Some(window) = parse_vscode_title(title) {
        return Some(EditorWindow::VsCode(VsCodeWindow {
            context: window.context.without_private_names(),
            ..window
        }));
    }
    let app = app?;
    let context = parse_editor_title(&app.id, &app.name, title).without_private_names();
    Some(EditorWindow::Other(app, context))
}

/// `name` and `large_image` (a URL or catalog id) describe the editor.
pub fn build_editor_presence(
    name: String,
    large_image: String,
    context: &EditorTitleContext,
    timestamp: i64,
) -> PresenceData {
    let workspace = context.workspace_name.as_deref();
    let (small_image, small_text) = context.language_badge();
    PresenceData {
        activity_name: String::new(),
        details: ide_details(&name, workspace),
        state: ide_state(
            context.file_name.as_deref(),
            workspace,
            context.language.map(|language| language.name),
        ),
        large_image,
        large_text: name,
        small_image,
        small_text,
        timestamp,
    }
}

/// What the title rules need to know about the window being shown. Built once
/// per window by [`title_context`] and used for every piece of title text.
#[derive(Debug, Clone, Copy)]
pub struct TitleContext<'a> {
    /// Catalog category the title rules apply: the app's own, `security` for
    /// any privacy-sensitive app, `generic` for an app outside the catalog.
    category: &'a str,
    /// Whether the app is privacy-sensitive (password managers, Tor Browser).
    sensitive_app: bool,
    /// Classification of the window when it belongs to a browser.
    browser_privacy: Option<WindowPrivacy>,
    /// The user's `share_window_titles` setting.
    share_window_titles: bool,
}

impl TitleContext<'_> {
    /// The title text a generated activity line may use.
    pub fn generated<'t>(&self, window_title: &'t str) -> &'t str {
        publishable_title(
            window_title,
            self.category,
            self.browser_privacy,
            TitleSource::Generated {
                share_window_titles: self.share_window_titles,
            },
        )
    }

    /// Whether the window shows no presence at all when no rule matches it: a
    /// privacy-sensitive app or a private browser window. A browser that cannot
    /// signal a private window is not suppressed; it is shown without its
    /// page title.
    pub fn suppresses_presence(&self) -> bool {
        self.sensitive_app || self.browser_privacy == Some(WindowPrivacy::Private)
    }

    /// The title text a rule's `{title}` placeholder may render.
    pub fn placeholder<'t>(&self, window_title: &'t str) -> &'t str {
        publishable_title(
            window_title,
            self.category,
            self.browser_privacy,
            TitleSource::RulePlaceholder,
        )
    }
}

/// Builds the [`TitleContext`] for a window. `detected_process` is the name
/// detection reported and `process_name` the effective name after browser
/// disambiguation and alias lookup; a window counts as a browser window when
/// either one is a browser.
pub fn title_context<'a>(
    detected_process: &str,
    process_name: &str,
    app: Option<&'a AppEntry>,
    window_title: &str,
    share_window_titles: bool,
) -> TitleContext<'a> {
    let sensitive_app = is_privacy_sensitive_app(
        process_name,
        app.map(|a| a.id.as_str()),
        app.map(|a| a.category.as_str()),
    );
    let browser_id = match app {
        Some(app) if app.category == "browser" => Some(app.id.as_str()),
        _ if is_browser_process(process_name) => Some(process_name),
        _ if is_browser_process(detected_process) => Some(detected_process),
        _ => None,
    };
    TitleContext {
        category: if sensitive_app {
            "security"
        } else {
            app.map_or("generic", |a| a.category.as_str())
        },
        sensitive_app,
        browser_privacy: browser_id.map(|id| classify_browser_window(id, window_title)),
        share_window_titles,
    }
}

pub fn build_presence_from_rule(
    catalog: &AppCatalog,
    rule: &AppRule,
    process_name: &str,
    window_title: &str,
    titles: TitleContext,
    discord_icon: Option<String>,
    shared_client: bool,
) -> PresenceData {
    let app = catalog.find_app(process_name);
    // `{file}` falls back to this line, so it follows the same title rules as
    // a generated presence.
    let activity_title = titles.generated(window_title);
    let activity = match app {
        Some(app) => format_app_presence(&app.category, &app.id, &app.name, activity_title),
        None => format_app_presence("generic", "", &rule.display_name, activity_title),
    };
    let editor = editor_window(app, window_title);
    let context = editor.as_ref().map(EditorWindow::context);
    let editor_file = context.and_then(|context| context.file_name.as_deref());
    let fallback_file = activity.strip_prefix("Editing ").unwrap_or(&activity);
    let file_name = editor_file.unwrap_or(fallback_file);

    // The placeholder is the user's opt-in for this app, but a private window,
    // a title-free app or sensitive text still renders as nothing.
    let title_text = titles.placeholder(window_title);
    let rendered_details = rule
        .details
        .replace("{file}", file_name)
        .replace("{title}", title_text);
    let state = rule
        .state
        .replace("{file}", file_name)
        .replace("{title}", title_text)
        .trim()
        .to_string();
    // A rule without text of its own shows the generated activity (`Playing
    // media`, or `Browsing GitHub` with title sharing on), like an app without
    // a rule. Custom text always stays.
    let is_editor = app.is_some_and(|app| app.category == "editor");
    let state =
        if !is_editor && rule_has_default_text(&rule.display_name, &rule.details, &rule.state) {
            activity.clone()
        } else {
            state
        };

    let image = rule.large_image.trim();
    let large_image = if image.is_empty() || image == "auto" || image == "default" {
        app.and_then(|app| app.icon_url.clone())
            .or(discord_icon)
            .unwrap_or_default()
    } else {
        // Resolved to a URL by `prepare_for_discord`.
        image.to_string()
    };

    let (small_image, small_text) = context
        .map(EditorTitleContext::language_badge)
        .unwrap_or_default();

    PresenceData {
        activity_name: String::new(),
        details: rule_details(&rule.display_name, &rendered_details, shared_client),
        state,
        large_image,
        large_text: rule.display_name.clone(),
        small_image,
        small_text,
        timestamp: 0,
    }
}

/// Presence for an app no rule matches: the catalog (or Discord) name as
/// `details`, the category's activity line as `state`.
pub fn build_fallback_presence(
    catalog: &AppCatalog,
    process_name: &str,
    window_title: &str,
    titles: TitleContext,
    discord_name: Option<String>,
    discord_icon: Option<String>,
    default_app_name: Option<String>,
) -> PresenceData {
    let app = catalog.find_app(process_name);
    let app_name = discord_name
        .or(default_app_name)
        .unwrap_or_else(|| display_process_name(process_name));
    let category = app.map_or("generic", |app| app.category.as_str());
    let app_id = app.map_or("", |app| app.id.as_str());

    PresenceData {
        activity_name: String::new(),
        details: app_name.clone(),
        state: format_app_presence(category, app_id, &app_name, titles.generated(window_title)),
        large_image: app
            .and_then(|app| app.icon_url.clone())
            .or(discord_icon)
            .unwrap_or_default(),
        large_text: app_name,
        small_image: String::new(),
        small_text: String::new(),
        timestamp: 0,
    }
}

/// Makes a presence match what Discord will show: images become URLs Discord can
/// render and `activity_name` the title it prints. `shared_client` is the
/// application this build ships with; `discord_name` is the name Discord reported
/// for any other one, if it was looked up.
pub fn prepare_for_discord(
    catalog: &AppCatalog,
    shared_client: bool,
    discord_name: Option<&str>,
    data: &mut PresenceData,
) {
    let lookup = |key: &str| {
        catalog
            .find_by_id_or_executable(key)
            .and_then(|app| app.icon_url.clone())
    };
    data.large_image = resolve_large_image(&data.large_image, shared_client, lookup);
    data.small_image = resolve_small_image(&data.small_image, shared_client, lookup);
    data.activity_name = activity_name(shared_client, discord_name, &data.large_text);
}

/// Whether an active Claude Code session is shown instead of `window` (see
/// [`claude_code_takes_precedence`]).
pub fn session_outranks_window(
    window: Option<&WindowSnapshot>,
    rules: &[AppRule],
    catalog: &AppCatalog,
    priority_mode: bool,
) -> bool {
    let app = window.map(|window| resolve_window_effective_name(window, rules, catalog));
    let rule = window
        .and_then(|window| window_rule(window, rules, catalog))
        .filter(|rule| rule.enabled);
    claude_code_takes_precedence(
        rules,
        app.as_deref(),
        rule.map(|rule| rule.index),
        priority_mode,
    )
}

/// A window that may be shown, with what the rules and the catalog say about it.
pub struct WindowView<'a> {
    window: &'a WindowSnapshot,
    process_name: String,
    rule: Option<&'a AppRule>,
    app: Option<&'a AppEntry>,
    titles: TitleContext<'a>,
}

/// `None` when the window must not be shown: no app has focus, its rule is
/// disabled, or it is a sensitive app or private window without a rule.
pub fn window_view<'a>(
    window: &'a WindowSnapshot,
    rules: &'a [AppRule],
    catalog: &'a AppCatalog,
    share_window_titles: bool,
) -> Option<WindowView<'a>> {
    let process_name = resolve_window_effective_name(window, rules, catalog);
    if process_name.is_empty() {
        return None;
    }
    let rule = match window_rule(window, rules, catalog) {
        Some(rule) if !rule.enabled => return None,
        matched => matched.map(|rule| &rules[rule.index]),
    };
    let app = catalog.find_app(&process_name);
    let titles = title_context(
        &window.process_name,
        &process_name,
        app,
        &window.window_title,
        // The app's own choice wins; without one the setting decides.
        rule.and_then(|rule| rule.share_window_title)
            .unwrap_or(share_window_titles),
    );
    if rule.is_none() && titles.suppresses_presence() {
        return None;
    }
    Some(WindowView {
        window,
        process_name,
        rule,
        app,
        titles,
    })
}

impl WindowView<'_> {
    /// The Discord application the rule or the catalog names for this app.
    pub fn own_client_id(&self) -> Option<u64> {
        let parse = |id: &str| id.trim().parse::<u64>().ok().filter(|&id| id > 0);
        self.rule
            .and_then(|rule| rule.client_id.as_deref())
            .and_then(parse)
            .or_else(|| {
                self.app
                    .and_then(|app| app.client_id.as_deref())
                    .and_then(parse)
            })
    }

    /// Editors show file, workspace and language, unless their rule has custom
    /// text.
    fn editor(&self) -> Option<EditorWindow<'_>> {
        let custom_text = self.rule.is_some_and(|rule| {
            !rule_has_default_text(&rule.display_name, &rule.details, &rule.state)
        });
        if custom_text {
            return None;
        }
        editor_window(self.app, &self.window.window_title)
    }

    /// The name the user gave the app; `None` when it is the one it came with.
    fn own_name(&self) -> Option<&str> {
        let rule = self.rule?;
        let name = rule.display_name.trim();
        let came_with_it = name.is_empty()
            || self.app.is_some_and(|app| app.name == name)
            || display_process_name(&rule.process_name).eq_ignore_ascii_case(name)
            || title_case_process_name(&rule.process_name).eq_ignore_ascii_case(name);
        (!came_with_it).then_some(name)
    }

    /// What an editor's timer belongs to; `None` when this is not an editor.
    pub fn editor_workspace(&self) -> Option<String> {
        let editor = self.editor()?;
        let id = match &editor {
            EditorWindow::VsCode(window) => window.catalog_id,
            EditorWindow::Other(app, _) => &app.id,
        };
        let workspace = editor.context().workspace_name.as_deref();
        Some(format!("{id}:{}", workspace.unwrap_or_default()))
    }

    /// The presence for this window. `discord_name` and `discord_icon` describe
    /// the application it is published with; `editor_since` is when the editor
    /// workspace was opened.
    pub fn presence(
        &self,
        catalog: &AppCatalog,
        discord_name: Option<String>,
        discord_icon: Option<String>,
        shared_client: bool,
        editor_since: i64,
    ) -> PresenceData {
        // The name of a shared application says nothing about the app.
        let discord_name =
            discord_name.filter(|_| !shared_client && self.own_client_id().is_some());
        let title = &self.window.window_title;
        match (self.editor(), self.rule) {
            (Some(EditorWindow::VsCode(window)), _) => build_editor_presence(
                self.own_name().unwrap_or(window.name).to_string(),
                window.catalog_id.to_string(),
                &window.context,
                editor_since,
            ),
            (Some(EditorWindow::Other(app, context)), rule) => build_editor_presence(
                self.own_name()
                    .map(str::to_string)
                    .or(discord_name)
                    .unwrap_or_else(|| app.name.clone()),
                rule.map(|rule| rule.large_image.trim())
                    .filter(|image| !is_automatic_image(image))
                    .map(str::to_string)
                    .or_else(|| app.icon_url.clone())
                    .or(discord_icon)
                    .unwrap_or_default(),
                &context,
                editor_since,
            ),
            (None, Some(rule)) => build_presence_from_rule(
                catalog,
                rule,
                &self.process_name,
                title,
                self.titles,
                discord_icon,
                shared_client,
            ),
            (None, None) => build_fallback_presence(
                catalog,
                &self.process_name,
                title,
                self.titles,
                discord_name,
                discord_icon,
                self.app.map(|app| app.name.clone()),
            ),
        }
    }
}

/// Whether a rule leaves its image to the app.
fn is_automatic_image(image: &str) -> bool {
    image.is_empty() || image.eq_ignore_ascii_case("auto") || image.eq_ignore_ascii_case("default")
}

/// Whether two presences show the same thing (everything but the timer start).
pub fn same_visible_content(a: &PresenceData, b: &PresenceData) -> bool {
    PresenceData {
        timestamp: 0,
        ..a.clone()
    } == PresenceData {
        timestamp: 0,
        ..b.clone()
    }
}

/// Presence shown while the user is idle; `message` is the user's idle message.
pub fn idle_presence(message: &str, now: i64) -> PresenceData {
    PresenceData {
        activity_name: String::new(),
        details: message.to_string(),
        state: "Idle".to_string(),
        large_image: String::new(),
        large_text: "Idle".to_string(),
        small_image: String::new(),
        small_text: String::new(),
        timestamp: now,
    }
}

pub fn presence_app_label(data: &PresenceData) -> &str {
    let details = data.details.trim();
    if details.starts_with("Claude Code") {
        return "Claude Code";
    }
    let large_text = data.large_text.trim();
    if !large_text.is_empty() {
        return large_text;
    }
    if !details.is_empty() {
        return details;
    }
    "Unknown"
}

pub fn format_presence_summary(data: &PresenceData) -> String {
    let details = data.details.trim();
    let state = data.state.trim();
    match (details.is_empty(), state.is_empty()) {
        (false, false) => format!("\"{details}\" · \"{state}\""),
        (false, true) => format!("\"{details}\""),
        (true, false) => format!("\"{state}\""),
        (true, true) => "No details".to_string(),
    }
}

pub fn resolve_window_label(
    snapshot: &WindowSnapshot,
    rules: &[AppRule],
    catalog: &AppCatalog,
) -> String {
    let effective = resolve_window_effective_name(snapshot, rules, catalog);
    if effective.is_empty() {
        return "Unknown".to_string();
    }
    if let Some(rule) = window_rule(snapshot, rules, catalog)
        .filter(|rule| rule.enabled)
        .map(|rule| &rules[rule.index])
    {
        if !rule.display_name.trim().is_empty() {
            return rule.display_name.trim().to_string();
        }
    }
    if let Some(app) = catalog.find_app(&effective) {
        return app.name.clone();
    }
    display_process_name(&effective)
}

#[cfg(test)]
#[path = "../../tests/unit/window/mod.rs"]
mod tests;
