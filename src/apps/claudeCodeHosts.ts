import { normalizeProcessName } from "./catalog";

/** Apps whose window can be running Claude Code. Must match `CLAUDE_CODE_HOSTS` in
 *  `domain/claude_code.rs`; `cargo test` compares the two. */
const CLAUDE_CODE_HOSTS = [
  "claude",
  "claude-code",
  "claude-desktop",
  // Windows
  "bash",
  "cmd",
  "cmder",
  "conemu",
  "conemu64",
  "conhost",
  "mintty",
  "openconsole",
  "powershell",
  "pwsh",
  "windowsterminal",
  // macOS and cross-platform
  "alacritty",
  "ghostty",
  "hyper",
  "iterm",
  "iterm2",
  "kitty",
  "rio",
  "tabby",
  "terminal",
  "warp",
  "wezterm",
  "wezterm-gui",
  // Linux (`gnome-terminal-` is the kernel's 15-byte truncation)
  "deepin-terminal",
  "foot",
  "footclient",
  "gnome-terminal",
  "gnome-terminal-",
  "gnome-terminal-server",
  "kgx",
  "konsole",
  "lxterminal",
  "mate-terminal",
  "ptyxis",
  "st",
  "terminator",
  "tilix",
  "urxvt",
  "xfce4-terminal",
  "xterm",
];

/** Whether Claude Code may run in this app's window. */
export function hostsClaudeCode(processName: string): boolean {
  return CLAUDE_CODE_HOSTS.includes(normalizeProcessName(processName));
}
