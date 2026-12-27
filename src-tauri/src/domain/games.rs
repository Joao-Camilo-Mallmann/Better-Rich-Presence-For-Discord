//! Programs that Discord recognizes as games and shows by itself.

use std::collections::HashMap;

/// A running game. The start time tells it from a later process that got the
/// same id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameProcess {
    pub pid: u32,
    pub started_at: u64,
}

/// One line of `assets/games.txt`.
#[derive(Debug)]
struct Executable {
    /// `file.exe`, or `folder/file.exe` for a name several games use.
    path: &'static str,
    /// What the program must be started with (`javaw.exe` is not always
    /// Minecraft).
    argument: Option<&'static str>,
}

/// The executables of games, by file name.
#[derive(Debug, Default)]
pub struct GameList {
    by_file: HashMap<&'static str, Vec<Executable>>,
}

impl GameList {
    /// Reads `assets/games.txt`, without the file names `is_known_app` says are
    /// no games.
    pub fn parse(text: &'static str, is_known_app: impl Fn(&str) -> bool) -> Self {
        let mut by_file: HashMap<&str, Vec<Executable>> = HashMap::new();
        for line in text.lines().filter(|line| !line.starts_with('#')) {
            let (path, argument) = match line.split_once('\t') {
                Some((path, argument)) => (path, Some(argument)),
                None => (line, None),
            };
            let file = file_name(path);
            if !file.is_empty() && !is_known_app(file) {
                let games = by_file.entry(file).or_default();
                games.push(Executable { path, argument });
            }
        }
        Self { by_file }
    }

    /// Whether a program is a game. `arguments` is asked for only when an entry
    /// depends on them.
    pub fn contains(
        &self,
        process_name: &str,
        exe_path: Option<&str>,
        arguments: impl FnOnce() -> Vec<String>,
    ) -> bool {
        let path = exe_path.filter(|path| !path.is_empty());
        let path = path.map(|path| path.to_lowercase().replace('\\', "/"));
        let process_name = process_name.to_lowercase();
        let file = path.as_deref().map_or(process_name.as_str(), file_name);
        let Some(games) = self.by_file.get(file) else {
            return false;
        };
        let matching = games.iter().filter(|game| match &path {
            Some(path) => ends_with_path(path, game.path),
            // Without a path, a name that several games use says nothing.
            None => game.path == file || games.len() == 1,
        });
        let mut needed = Vec::new();
        for game in matching {
            match game.argument {
                Some(argument) => needed.push(argument),
                None => return true,
            }
        }
        if needed.is_empty() {
            return false;
        }
        let started_with = arguments().join(" ").to_lowercase();
        needed.iter().any(|needed| started_with.contains(needed))
    }

    /// What the file name alone says: `Some(true)` for a game's own name,
    /// `Some(false)` when it takes a folder or an argument too, `None` otherwise.
    pub fn is_game_by_name(&self, process_name: &str) -> Option<bool> {
        let name = process_name.to_lowercase();
        let games = self.by_file.get(name.as_str())?;
        let is_own_name = |game: &Executable| game.path == name && game.argument.is_none();
        Some(games.iter().any(is_own_name))
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Whether `path` ends with `end` in whole folders.
fn ends_with_path(path: &str, end: &str) -> bool {
    path.strip_suffix(end)
        .is_some_and(|start| start.is_empty() || start.ends_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = "# comment\n\
        rocketleague.exe\n\
        repo/repo.exe\n\
        elden ring/game.exe\n\
        other/game.exe\n\
        terraria.exe\n\
        terraria/terraria.exe\n\
        bin/krita.exe\n\
        hl2.exe\t-game tf\n\
        javaw.exe\tnet.minecraft.client.main.main\n";

    fn is_game(path: &str, arguments: &[&str]) -> bool {
        let list = GameList::parse(LIST, |file| file == "krita.exe");
        let name = path.rsplit(['/', '\\']).next().unwrap();
        let arguments = arguments.iter().map(|a| a.to_string()).collect();
        list.contains(name, Some(path), || arguments)
    }

    #[test]
    fn a_unique_name_is_enough() {
        assert!(is_game(r"D:\Epic\rocketleague\Win64\RocketLeague.exe", &[]));
        assert!(!is_game(r"C:\Tools\MyRocketLeague.exe", &[]));
        assert!(!is_game("/usr/bin/rocketleague", &[]));
    }

    #[test]
    fn a_shared_name_needs_its_whole_folder() {
        assert!(is_game(r"S:\common\REPO\REPO.exe", &[]));
        assert!(is_game("repo/repo.exe", &[]));
        assert!(!is_game(r"C:\my-repo\repo.exe", &[]));
        assert!(is_game(r"C:\ELDEN RING\game.exe", &[]));
        assert!(!is_game(r"C:\Tools\MyEditor\game.exe", &[]));
    }

    #[test]
    fn some_games_are_told_by_an_argument() {
        let java = r"C:\Java\bin\javaw.exe";
        assert!(is_game(java, &["-Xmx2G", "net.minecraft.client.main.Main"]));
        assert!(!is_game(java, &["-jar", "editor.jar"]));
        // An argument can be split into two words.
        assert!(is_game(r"C:\tf\hl2.exe", &["-steam", "-game", "tf"]));
        assert!(!is_game(r"C:\tf\hl2.exe", &[]));
    }

    #[test]
    fn arguments_are_read_only_when_they_matter() {
        let list = GameList::parse(LIST, |_| false);
        let unread = || -> Vec<String> { panic!("arguments were read") };
        assert!(list.contains("rocketleague.exe", None, unread));
        assert!(!list.contains("notepad.exe", None, unread));
    }

    #[test]
    fn without_a_path_a_name_must_not_be_ambiguous() {
        let list = GameList::parse(LIST, |_| false);
        assert!(list.contains("RocketLeague.exe", None, Vec::new));
        assert!(list.contains("repo.exe", None, Vec::new));
        assert!(list.contains("terraria.exe", None, Vec::new));
        assert!(!list.contains("game.exe", None, Vec::new));
        // Some systems report an unreadable path as an empty one.
        assert!(list.contains("rocketleague.exe", Some(""), Vec::new));
    }

    #[test]
    fn a_name_alone_is_certain_only_when_nothing_else_is_needed() {
        let list = GameList::parse(LIST, |_| false);
        for (name, expected) in [
            ("RocketLeague.exe", Some(true)),
            ("terraria.exe", Some(true)),
            ("repo.exe", Some(false)),
            ("game.exe", Some(false)),
            ("javaw.exe", Some(false)),
            ("notepad.exe", None),
        ] {
            assert_eq!(list.is_game_by_name(name), expected, "{name}");
        }
    }

    #[test]
    fn a_known_app_is_not_a_game() {
        assert!(!is_game(r"C:\Program Files\Krita\bin\krita.exe", &[]));
        assert!(GameList::parse(LIST, |_| false).contains("krita.exe", None, Vec::new));
    }
}
