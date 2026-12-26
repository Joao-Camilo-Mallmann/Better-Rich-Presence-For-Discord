//! Which process a Windows shortcut starts.

use crate::domain::app_name::normalize_process_name;
use crate::domain::catalog::AppCatalog;

/// Programs that run something else when they get arguments.
const HOSTS: [&str; 12] = [
    "cmd",
    "powershell",
    "pwsh",
    "python",
    "pythonw",
    "java",
    "javaw",
    "node",
    "wscript",
    "cscript",
    "rundll32",
    "explorer",
];

fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// The executable that will run for a shortcut to `target`, or `None` when that
/// cannot be told or is not an app: uninstallers, installers, scripts, web apps
/// in a browser, and tools of Windows or its SDK that the catalog does not know.
pub fn started_process(target: &str, arguments: &str, catalog: &AppCatalog) -> Option<String> {
    let target = target.trim().trim_matches('"');
    let executable = file_name(target).to_lowercase();
    if !executable.ends_with(".exe") {
        return None;
    }
    let name = normalize_process_name(&executable);

    // Squirrel starts the app through its updater.
    if name == "update" {
        let started = arguments
            .split_once("--processStart")?
            .1
            .trim_start_matches(['=', ' '])
            .trim_start_matches('"');
        let end = started.to_ascii_lowercase().find(".exe")? + ".exe".len();
        return Some(file_name(&started[..end]).to_lowercase());
    }
    let is_setup = name.starts_with("unins")
        || name.contains("uninstall")
        || name.ends_with("setup")
        || name.ends_with("installer");
    let runs_something_else = HOSTS.contains(&name.as_str()) && !arguments.trim().is_empty();
    if is_setup || runs_something_else || name.ends_with("_proxy") {
        return None;
    }
    let path = target.to_lowercase();
    let is_system_tool = path.contains("\\windows kits\\")
        || path
            .split_once(":\\")
            .is_some_and(|(_, path)| path.starts_with("windows\\"));
    if is_system_tool && catalog.find_app(&name).is_none() {
        return None;
    }
    Some(executable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::catalog::tests::catalog;

    fn started(target: &str, arguments: &str) -> Option<String> {
        started_process(target, arguments, &catalog())
    }

    #[test]
    fn a_shortcut_to_a_program_gives_its_file_name() {
        assert_eq!(
            started(r"C:\Program Files\GIMP 3\bin\GIMP-3.exe", "").as_deref(),
            Some("gimp-3.exe")
        );
        assert_eq!(started(r"C:\Docs\manual.pdf", ""), None);
        assert_eq!(started("", ""), None);
    }

    #[test]
    fn tools_of_the_windows_sdk_are_no_apps() {
        let kit = r"C:\Program Files (x86)\Windows Kits\10\Tools\x64";
        assert_eq!(started(&format!(r"{kit}\tracer.exe"), ""), None);
        assert_eq!(started(r"D:\Windows Kits\10\bin\tracer.exe", ""), None);
        assert!(started(r"C:\My Windows Kits App\app.exe", "").is_some());
    }

    #[test]
    fn an_updater_gives_the_app_it_starts() {
        let updater = r"C:\Users\alice\AppData\Local\Foo\Update.exe";
        for arguments in [
            "--processStart Foo.exe",
            r#"--processStart "Foo.exe" --process-start-args "--x""#,
            "--processStart=Foo.exe",
        ] {
            assert_eq!(
                started(updater, arguments).as_deref(),
                Some("foo.exe"),
                "{arguments}"
            );
        }
        assert_eq!(started(updater, ""), None);
        // Lowercasing this letter makes the text longer.
        assert!(started(updater, "--processStart İ.exe").is_some());
    }

    #[test]
    fn what_is_not_an_app_is_left_out() {
        for (target, arguments) in [
            (r"C:\Program Files\Foo\unins000.exe", ""),
            (r"C:\Program Files\Foo\Uninstall Foo.exe", ""),
            (r"C:\Program Files\Foo\FooSetup.exe", ""),
            (
                r"C:\Program Files\Google\Chrome\Application\chrome_proxy.exe",
                "--app-id=x",
            ),
            (r"C:\Program Files\nodejs\node.exe", "server.js"),
            (r"C:\Windows\System32\cmd.exe", "/k vars.bat"),
            (r"C:\Windows\System32\charmap.exe", ""),
        ] {
            assert_eq!(started(target, arguments), None, "{target}");
        }
    }

    #[test]
    fn a_windows_tool_the_catalog_knows_is_kept() {
        let powershell = r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe";
        assert_eq!(started(powershell, "").as_deref(), Some("powershell.exe"));
    }
}
