//! Reads `.desktop` files (freedesktop.org Desktop Entry Specification).

/// The parts of a desktop entry that decide whether and how it is offered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DesktopEntry {
    pub name: String,
    pub exec: String,
    pub try_exec: Option<String>,
    /// Hidden, not for menus, not an application, or running in a terminal.
    pub skipped: bool,
    only_show_in: Vec<String>,
    not_show_in: Vec<String>,
}

impl DesktopEntry {
    pub fn parse(text: &str) -> Self {
        let list = |value: &str| -> Vec<String> {
            let items = value.split(';').map(|item| item.trim().to_lowercase());
            items.filter(|item| !item.is_empty()).collect()
        };
        let mut entry = Self::default();
        let mut is_application = false;
        let lines = text
            .lines()
            .map(str::trim)
            .skip_while(|line| *line != "[Desktop Entry]")
            .skip(1)
            .take_while(|line| !line.starts_with('['));
        for line in lines {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "Type" => is_application = value == "Application",
                "Name" => entry.name = value.to_string(),
                "Exec" => entry.exec = value.to_string(),
                "TryExec" => entry.try_exec = Some(value.to_string()),
                "Hidden" | "NoDisplay" | "Terminal" => entry.skipped |= value == "true",
                "OnlyShowIn" => entry.only_show_in = list(value),
                "NotShowIn" => entry.not_show_in = list(value),
                _ => {}
            }
        }
        entry.skipped |= !is_application || entry.exec.is_empty();
        entry
    }

    /// Whether menus show the entry on this desktop (`XDG_CURRENT_DESKTOP`, for
    /// example `ubuntu:GNOME`).
    pub fn is_shown_on(&self, current_desktop: &str) -> bool {
        let current = current_desktop.to_lowercase();
        let names_current =
            |list: &[String]| current.split(':').any(|d| list.iter().any(|l| l == d));
        !self.skipped
            && (self.only_show_in.is_empty() || names_current(&self.only_show_in))
            && !names_current(&self.not_show_in)
    }
}

/// What an `Exec` line starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    /// A program on this system: a name to look up, or a path.
    Program(String),
    /// A command inside a sandbox. Its process may have another name.
    Sandboxed(String),
    /// A Snap app's command.
    Snap(String),
}

/// Programs that run another app when they get arguments.
const HOSTS: [&str; 16] = [
    "sh", "bash", "dash", "zsh", "fish", "java", "node", "bun", "deno", "perl", "ruby", "php",
    "gjs", "electron", "wine", "xdg-open",
];

fn runs_another_app(program: &str, has_arguments: bool) -> bool {
    // `python3.12` and `electron39` are the same programs.
    let name = program.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    has_arguments && (HOSTS.contains(&name) || name == "python")
}

/// Splits an `Exec` value into arguments: double quotes group, a backslash
/// inside them escapes.
fn arguments(exec: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut current: Option<String> = None;
    let mut quoted = false;
    let mut chars = exec.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                quoted = !quoted;
                current.get_or_insert_default();
            }
            '\\' if quoted => {
                if let Some(escaped) = chars.next() {
                    current.get_or_insert_default().push(escaped);
                }
            }
            c if c.is_whitespace() && !quoted => found.extend(current.take()),
            c => current.get_or_insert_default().push(c),
        }
    }
    found.extend(current);
    found
}

/// Whether an `Exec` line passes options or an address, as a launcher's entry for
/// one game does (`steam steam://rungameid/1`).
pub fn has_options(exec: &str) -> bool {
    arguments(exec)
        .iter()
        .any(|word| word.starts_with('-') || word.contains("://"))
}

/// Whether a file is an AppImage. The program inside has its own process name,
/// which the file does not tell.
pub fn is_app_image(file_name: &str) -> bool {
    file_name.to_lowercase().ends_with(".appimage")
}

/// `None` when the line starts something whose process name it does not tell.
pub fn parse_exec(exec: &str) -> Option<Launch> {
    let arguments = arguments(exec);
    let mut words = arguments.iter().map(String::as_str).peekable();
    let base = |path: &str| path.rsplit('/').next().unwrap_or(path).to_string();

    // `env NAME=value … program`
    if words.peek().is_some_and(|word| base(word) == "env") {
        words.next();
        while words.next_if(|word| word.contains('=')).is_some() {}
        if words.peek().is_some_and(|word| word.starts_with('-')) {
            return None;
        }
    }
    let program = words.next()?;
    if base(program) == "flatpak" {
        let command = words.find_map(|word| word.strip_prefix("--command="))?;
        return Some(Launch::Sandboxed(base(command)));
    }
    if let Some(command) = program.strip_prefix("/snap/bin/") {
        return Some(match command.rsplit_once('.') {
            // One of several commands of an app, such as `libreoffice.writer`.
            Some((_, command)) => Launch::Sandboxed(command.to_string()),
            None => Launch::Snap(command.to_string()),
        });
    }
    // `%U` and the like stand for files and addresses to open.
    let has_arguments = words.any(|word| !word.starts_with('%'));
    if runs_another_app(&base(program), has_arguments) {
        return None;
    }
    Some(Launch::Program(program.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(name: &str) -> Option<Launch> {
        Some(Launch::Program(name.to_string()))
    }

    #[test]
    fn reads_the_main_group_only() {
        let entry = DesktopEntry::parse(
            "# comment\n[Desktop Entry]\nType=Application\nName=GIMP\nName[pt]=Outro\n\
             Exec=gimp-3 %U\nTryExec=gimp-3\n\n[Desktop Action new]\nName=New\nExec=other\n",
        );
        assert_eq!(entry.name, "GIMP");
        assert_eq!(entry.exec, "gimp-3 %U");
        assert_eq!(entry.try_exec.as_deref(), Some("gimp-3"));
        assert!(entry.is_shown_on("ubuntu:GNOME"));
    }

    #[test]
    fn hidden_terminal_and_other_entries_are_skipped() {
        for extra in [
            "NoDisplay=true",
            "Hidden=true",
            "Terminal=true",
            "Type=Link",
        ] {
            let text = format!("[Desktop Entry]\nType=Application\nName=A\nExec=a\n{extra}\n");
            assert!(!DesktopEntry::parse(&text).is_shown_on("GNOME"), "{extra}");
        }
        assert!(DesktopEntry::parse("[Desktop Entry]\nType=Application\nName=A\n").skipped);
        assert!(DesktopEntry::parse("not a desktop file").skipped);
    }

    #[test]
    fn entries_for_another_desktop_are_not_shown() {
        let entry = |line: &str| {
            DesktopEntry::parse(&format!(
                "[Desktop Entry]\nType=Application\nName=A\nExec=a\n{line}\n"
            ))
        };
        assert!(entry("OnlyShowIn=GNOME;Unity;").is_shown_on("ubuntu:GNOME"));
        assert!(!entry("OnlyShowIn=KDE;").is_shown_on("ubuntu:GNOME"));
        assert!(!entry("NotShowIn=GNOME;").is_shown_on("ubuntu:GNOME"));
        assert!(entry("NotShowIn=KDE;").is_shown_on(""));
    }

    #[test]
    fn options_and_addresses_are_told_apart_from_files_to_open() {
        for exec in ["steam steam://rungameid/1", "foo --new-window", "foo -a %U"] {
            assert!(has_options(exec), "{exec}");
        }
        for exec in ["steam %U", "/usr/bin/foo", "env A=b foo %f"] {
            assert!(!has_options(exec), "{exec}");
        }
    }

    #[test]
    fn an_app_image_is_recognized_by_its_file_name() {
        assert!(is_app_image("Foo-1.2.AppImage"));
        assert!(!is_app_image("foo"));
        assert!(!is_app_image("appimagelauncher"));
    }

    #[test]
    fn exec_lines_name_the_program() {
        assert_eq!(parse_exec("gimp-3 %U"), program("gimp-3"));
        assert_eq!(
            parse_exec(r#""/opt/My App/my \"app\"" --x"#),
            program(r#"/opt/My App/my "app""#)
        );
        assert_eq!(
            parse_exec("env GDK_BACKEND=x11 A=b /usr/bin/foo %f"),
            program("/usr/bin/foo")
        );
        assert_eq!(parse_exec("env -i foo"), None);
        assert_eq!(parse_exec(""), None);
    }

    #[test]
    fn sandboxed_apps_name_their_command() {
        assert_eq!(
            parse_exec(
                "/usr/bin/flatpak run --branch=stable --command=foo --file-forwarding \
                 org.example.Foo @@u %U @@"
            ),
            Some(Launch::Sandboxed("foo".to_string()))
        );
        assert_eq!(parse_exec("flatpak run org.example.Foo"), None);
        assert_eq!(
            parse_exec("env BAMF_DESKTOP_FILE_HINT=/x.desktop /snap/bin/spotify %U"),
            Some(Launch::Snap("spotify".to_string()))
        );
    }

    #[test]
    fn a_program_that_runs_something_else_is_not_the_app() {
        for exec in [
            "java -jar /opt/foo.jar",
            "/usr/bin/python3.12 -m foo",
            r#"sh -c "foo --bar""#,
            "electron /usr/lib/foo/app.asar %U",
            "env WINEPREFIX=/home/alice/.wine wine foo.exe",
        ] {
            assert_eq!(parse_exec(exec), None, "{exec}");
        }
        // On their own they are apps; `%F` only stands for files to open.
        assert_eq!(parse_exec("electron %F"), program("electron"));
        assert_eq!(parse_exec("nodeeditor --new"), program("nodeeditor"));
    }

    #[test]
    fn one_of_several_snap_commands_does_not_name_its_process() {
        assert_eq!(
            parse_exec("/snap/bin/libreoffice.writer %U"),
            Some(Launch::Sandboxed("writer".to_string()))
        );
    }
}
