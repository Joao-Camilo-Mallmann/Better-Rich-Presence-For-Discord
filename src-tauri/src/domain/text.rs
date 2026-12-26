//! Text limits shared by everything that reaches Discord or the log.

/// Longest text line Discord accepts, in bytes.
pub const MAX_DISCORD_TEXT_BYTES: usize = 128;

/// `text` cut to `max_bytes` at a character boundary, ending in `...` when cut.
pub fn truncate_discord_text(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_string();
    }
    let mut end = max_bytes.saturating_sub(3);
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &text[..end])
}

/// Strips ASCII/Unicode control characters (including ESC `\x1b`, BEL `\x07`,
/// and C1 controls) while flattening `\r`, `\n`, and `\t` to spaces.
pub fn sanitize_log_text(text: &str) -> String {
    text.chars()
        .filter_map(|c| match c {
            '\r' | '\n' | '\t' => Some(' '),
            _ if c.is_control() => None,
            _ => Some(c),
        })
        .collect()
}

/// Trims whitespace, strips control characters, and truncates safely at a
/// UTF-8 character boundary.
pub fn truncate_for_log(text: &str, max_chars: usize) -> String {
    let normalized = sanitize_log_text(text);
    let trimmed = normalized.trim();
    if max_chars == 0 {
        return String::new();
    }
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    if max_chars == 1 {
        return "…".to_string();
    }
    let mut out: String = trimmed.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_text_is_cut_on_a_utf8_boundary() {
        let cut = truncate_discord_text(&"é".repeat(100), MAX_DISCORD_TEXT_BYTES);
        assert!(cut.len() <= MAX_DISCORD_TEXT_BYTES);
        assert!(cut.ends_with("..."));
        assert_eq!(truncate_discord_text("short", 128), "short");
    }

    #[test]
    fn truncate_for_log_preserves_utf8_and_flattens_newlines() {
        assert_eq!(truncate_for_log("  hello\nworld\r\n", 20), "hello world");
        assert_eq!(truncate_for_log("#🌍│geral-do-geral", 6), "#🌍│ge…");
        assert_eq!(truncate_for_log("abc", 1), "…");
        assert_eq!(truncate_for_log("abc", 0), "");
    }

    #[test]
    fn sanitize_log_text_strips_ansi_and_osc_escape_sequences() {
        let evil = "\x1b]52;c;cHduZWQ=\x07Evil\x1b[31mTitle\x00\u{009b}X";
        assert_eq!(sanitize_log_text(evil), "]52;c;cHduZWQ=Evil[31mTitleX");
        assert!(!sanitize_log_text(evil).contains('\x1b'));
        assert!(!sanitize_log_text(evil).contains('\x07'));

        let truncated = truncate_for_log(evil, 12);
        assert!(!truncated.contains('\x1b'));
    }
}
