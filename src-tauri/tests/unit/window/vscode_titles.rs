//! What VS Code, its forks and other editors show for real window titles.

use super::support::*;
use crate::domain::window_presence::*;

/// `details | state | language | icon` for a window without a rule.
fn shown(process_name: &str, title: &str) -> String {
    let catalog = load_catalog();
    let window = detected(process_name, None, title);
    let view = window_view(&window, &[], &catalog, false).expect("the window may be shown");
    let mut data = view.presence(&catalog, None, None, true, 1);
    prepare_for_discord(&catalog, true, None, &mut data);
    let icon = data.large_image.rsplit('/').next().unwrap_or("");
    format!(
        "{} | {} | {} | {icon}",
        data.details, data.state, data.small_text
    )
}

#[test]
fn titles_of_vs_code_and_its_forks() {
    for (process, title, expected) in [
        ("code.exe", "main.rs - my-project - Visual Studio Code", "Visual Studio Code · my-project | Editing main.rs (Rust) | Rust | visualstudiocode.png"),
        ("code.exe", "AppIcon.tsx - web - Visual Studio Code - Modified", "Visual Studio Code · web | Editing AppIcon.tsx (TypeScript) | TypeScript | visualstudiocode.png"),
        ("code.exe", "my-file - test.rs - workspace - Visual Studio Code", "Visual Studio Code · workspace | Editing my-file - test.rs (Rust) | Rust | visualstudiocode.png"),
        ("code.exe", "Makefile - project - Visual Studio Code", "Visual Studio Code · project | Editing Makefile (Makefile) | Makefile | visualstudiocode.png"),
        ("code.exe", "● main.rs - my-app [WSL: Ubuntu] - Visual Studio Code", "Visual Studio Code · my-app | Editing main.rs (Rust) | Rust | visualstudiocode.png"),
        ("code.exe", "• app.ts - api [SSH: box] - Visual Studio Code", "Visual Studio Code · api | Editing app.ts (TypeScript) | TypeScript | visualstudiocode.png"),
        ("code.exe", "lib.rs - crate [Dev Container: Rust - 1.80] - Visual Studio Code", "Visual Studio Code · crate | Editing lib.rs (Rust) | Rust | visualstudiocode.png"),
        ("code.exe", "index.ts - web [Codespaces: octo-space] - Visual Studio Code", "Visual Studio Code · web | Editing index.ts (TypeScript) | TypeScript | visualstudiocode.png"),
        ("code.exe", "main.py - ml (Workspace) [WSL: Debian] - Visual Studio Code", "Visual Studio Code · ml | Editing main.py (Python) | Python | visualstudiocode.png"),
        ("code.exe", "main.py - [WSL: Debian] - Visual Studio Code", "Visual Studio Code | Editing main.py (Python) | Python | visualstudiocode.png"),
        ("code.exe", "my-app - Visual Studio Code", "Visual Studio Code · my-app | Working on my-app |  | visualstudiocode.png"),
        ("code.exe", "my-app [WSL: Ubuntu] - Visual Studio Code", "Visual Studio Code · my-app | Working on my-app |  | visualstudiocode.png"),
        ("code.exe", "main.rs - Visual Studio Code", "Visual Studio Code | Editing main.rs (Rust) | Rust | visualstudiocode.png"),
        ("code.exe", "● notes.txt - Visual Studio Code", "Visual Studio Code | Editing notes.txt |  | visualstudiocode.png"),
        ("code.exe", "notes.txt - Visual Studio Code", "Visual Studio Code · notes.txt | Working on notes.txt |  | visualstudiocode.png"),
        ("code.exe", "Settings - next.js - Visual Studio Code", "Visual Studio Code · next.js | Editing Settings |  | visualstudiocode.png"),
        ("code.exe", "schema.prisma - next.js - Visual Studio Code", "Visual Studio Code · next.js | Editing schema.prisma |  | visualstudiocode.png"),
        ("code.exe", "notes — draft.md - docs - Visual Studio Code", "Visual Studio Code · docs | Editing notes — draft.md (Markdown) | Markdown | visualstudiocode.png"),
        ("code.exe", "src/main.rs - app - Visual Studio Code", "Visual Studio Code · app | Editing src/main.rs (Rust) | Rust | visualstudiocode.png"),
        ("code.exe", "main.rs (Working Tree) - Visual Studio Code", "Visual Studio Code · main.rs (Working Tree) | Working on main.rs (Working Tree) |  | visualstudiocode.png"),
        ("code.exe", "Visual Studio Code", "Visual Studio Code | Active |  | visualstudiocode.png"),
        ("code.exe", "", "Visual Studio Code | Active |  | visualstudiocode.png"),
        (
            "code.exe",
            "notes - draft.md - [SSH: box] - Visual Studio Code",
            "Visual Studio Code | Editing notes - draft.md (Markdown) | Markdown | visualstudiocode.png",
        ),
        // Without the suffix the general rules apply.
        ("code.exe", "Better-RPC — App.tsx", "Visual Studio Code · Better-RPC | Editing App.tsx (TypeScript) | TypeScript | visualstudiocode.png"),
        ("code.exe", "main.rs - my-project", "Visual Studio Code · my-project | Editing main.rs (Rust) | Rust | visualstudiocode.png"),
        ("code - insiders.exe", "main.rs - app - Visual Studio Code - Insiders", "Visual Studio Code · app | Editing main.rs (Rust) | Rust | visualstudiocode.png"),
        ("code - insiders.exe", "app - Visual Studio Code - Insiders", "Visual Studio Code · app | Working on app |  | visualstudiocode.png"),
        ("cursor.exe", "app.ts - ui - Cursor", "Cursor · ui | Editing app.ts (TypeScript) | TypeScript | cursor.png"),
        ("cursor.exe", "cursor - Cursor", "Cursor · cursor | Working on cursor |  | cursor.png"),
        ("codium.exe", "test.rs - workspace - VSCodium", "VSCodium · workspace | Editing test.rs (Rust) | Rust | vscodium.png"),
        ("windsurf.exe", "Makefile - project - Windsurf", "Windsurf · project | Editing Makefile (Makefile) | Makefile | codeium.png"),
        ("antigravity.exe", "main.go - api - Antigravity", "Antigravity · api | Editing main.go (Go) | Go | antigravity.png"),
        // Recognized by its title although the process is not in the catalog.
        ("electron", "main.rs - app - Visual Studio Code", "Visual Studio Code · app | Editing main.rs (Rust) | Rust | visualstudiocode.png"),
        // Not an editor, whatever its title says.
        ("vlc.exe", "main.rs - app - Visual Studio Code", "VLC media player | Playing media |  | vlcmediaplayer.png"),
        ("zed.exe", "Better-RPC — main.rs", "Zed · Better-RPC | Editing main.rs (Rust) | Rust | zedindustries.png"),
    ] {
        assert_eq!(shown(process, title), expected, "{process}: {title}");
    }
}
