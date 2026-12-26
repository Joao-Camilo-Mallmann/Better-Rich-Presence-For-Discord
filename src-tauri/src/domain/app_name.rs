//! Process names: the one way to compare them and the one way to show them.

/// The form process and rule names are compared in: trimmed, lowercase, without
/// one trailing `.exe`.
pub fn normalize_process_name(name: &str) -> String {
    without_exe_suffix(name).to_lowercase()
}

/// `name` trimmed and without a trailing `.exe`, keeping its case.
pub fn without_exe_suffix(name: &str) -> &str {
    let name = name.trim();
    match name.len().checked_sub(4) {
        Some(idx) if name.is_char_boundary(idx) && name[idx..].eq_ignore_ascii_case(".exe") => {
            &name[..idx]
        }
        _ => name,
    }
}

/// Whether a process is this app itself.
pub fn is_own_process(name: &str) -> bool {
    matches!(
        normalize_process_name(name).as_str(),
        "better-rich-presence" | "better_rich_presence" | "better rich presence"
    )
}

/// A process name as shown to people.
pub fn display_process_name(process_name: &str) -> String {
    match without_exe_suffix(process_name) {
        "" => "Unknown app".to_string(),
        name => name.to_string(),
    }
}

/// A process name made readable for an app nobody named: `my-tool.exe` becomes
/// `My Tool`.
pub fn title_case_process_name(process_name: &str) -> String {
    let words: Vec<String> = without_exe_suffix(process_name)
        .split(['-', '_', ' '])
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or(String::new(), |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        })
        .collect();
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparison_ignores_case_spaces_and_one_exe_suffix() {
        assert_eq!(normalize_process_name(" Code.EXE "), "code");
        assert_eq!(normalize_process_name("code"), "code");
        assert_eq!(normalize_process_name("setup.exe.exe"), "setup.exe");
        assert_eq!(normalize_process_name(""), "");
    }

    #[test]
    fn display_keeps_the_case() {
        assert_eq!(display_process_name("my-tool"), "my-tool");
        assert_eq!(display_process_name(" My-Tool.EXE "), "My-Tool");
        assert_eq!(display_process_name(""), "Unknown app");
    }

    #[test]
    fn short_non_ascii_names_are_safe() {
        for name in ["文字", "é", "微信", "日本語アプリ"] {
            assert_eq!(display_process_name(name), name);
            assert_eq!(normalize_process_name(name), name);
        }
        assert_eq!(display_process_name("微信.exe"), "微信");
    }

    #[test]
    fn unnamed_apps_get_a_readable_name() {
        assert_eq!(title_case_process_name("my-tool.exe"), "My Tool");
        assert_eq!(
            title_case_process_name("gnome_text editor"),
            "Gnome Text Editor"
        );
        assert_eq!(title_case_process_name("文字"), "文字");
    }
}
