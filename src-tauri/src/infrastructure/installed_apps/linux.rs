//! Installed apps on Linux: the `.desktop` files menus are built from.

use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use super::desktop_entry::{has_options, is_app_image, parse_exec, DesktopEntry, Launch};
use crate::domain::catalog::AppCatalog;
use crate::domain::discovery::FoundApp;

/// Folders with `applications/`, most important first.
fn data_folders() -> Vec<PathBuf> {
    let var = |key: &str| std::env::var(key).ok().filter(|v| !v.trim().is_empty());
    let home = var("HOME").map(PathBuf::from);
    let user = var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| home.as_ref().map(|home| home.join(".local/share")));
    let system = var("XDG_DATA_DIRS").unwrap_or("/usr/local/share:/usr/share".to_string());

    let mut folders: Vec<PathBuf> = user.iter().cloned().collect();
    folders.extend(
        system
            .split(':')
            .filter(|d| !d.is_empty())
            .map(PathBuf::from),
    );
    // Not every session lists the exports of sandboxed apps.
    folders.extend(user.map(|user| user.join("flatpak/exports/share")));
    folders.push(PathBuf::from("/var/lib/flatpak/exports/share"));
    folders.push(PathBuf::from("/var/lib/snapd/desktop"));
    let mut seen = HashSet::new();
    folders.retain(|folder| seen.insert(folder.clone()));
    folders
}

/// `.desktop` files below `folder`, each with its desktop id.
fn desktop_files(folder: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let id = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if path.is_dir() {
            desktop_files(&path, &format!("{id}-"), out);
        } else if id.ends_with(".desktop") {
            out.push((id, path));
        }
    }
}

/// The file a command runs, with links followed.
fn resolve(program: &str) -> Option<PathBuf> {
    if program.starts_with('/') {
        return fs::canonicalize(program).ok();
    }
    std::env::var("PATH")
        .ok()?
        .split(':')
        .filter(|folder| folder.starts_with('/'))
        .find_map(|folder| fs::canonicalize(Path::new(folder).join(program)).ok())
        .filter(|path| path.is_file())
}

fn is_script(path: &Path) -> bool {
    let mut start = [0; 2];
    fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut start))
        .is_ok()
        && start == *b"#!"
}

/// The process name an entry's app will have, with the path it was read from.
fn started_process(exec: &str, catalog: &AppCatalog) -> Option<(String, Option<PathBuf>)> {
    let base = |path: &Path| Some(path.file_name()?.to_string_lossy().into_owned());
    match parse_exec(exec)? {
        // Inside a sandbox only the catalog can say what the process is.
        Launch::Sandboxed(command) => catalog.find_app(&command).map(|_| (command, None)),
        Launch::Snap(command) => Some((command, None)),
        Launch::Program(program) => {
            let path = resolve(&program)?;
            let command = base(Path::new(&program))?;
            if catalog.find_app(&command).is_some() {
                return Some((command, Some(path)));
            }
            let process_name = base(&path)?;
            let is_program = !is_app_image(&process_name) && !is_script(&path);
            is_program.then_some((process_name, Some(path)))
        }
    }
}

pub fn find(catalog: &AppCatalog) -> Result<Vec<FoundApp>, String> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let mut seen = HashSet::new();
    let mut apps = Vec::new();
    for folder in data_folders() {
        let mut files = Vec::new();
        desktop_files(&folder.join("applications"), "", &mut files);
        for (id, path) in files {
            // The first file with an id counts, also when it hides the entry.
            if !seen.insert(id) {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let entry = DesktopEntry::parse(&text);
            let is_missing = entry
                .try_exec
                .as_deref()
                .is_some_and(|program| resolve(program).is_none());
            if is_missing || !entry.is_shown_on(&desktop) {
                continue;
            }
            if let Some((process_name, path)) = started_process(&entry.exec, catalog) {
                let path = path.map(|path| path.to_string_lossy().into_owned());
                let name = Some(entry.name).filter(|name| !name.is_empty());
                apps.push(FoundApp {
                    is_variant: has_options(&entry.exec),
                    ..FoundApp::new(&process_name, path.as_deref(), name, catalog)
                });
            }
        }
    }
    Ok(apps)
}
