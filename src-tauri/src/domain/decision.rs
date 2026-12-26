//! What is shown right now.

/// Where the shown presence comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The user is away: their idle message.
    Idle,
    ClaudeCode,
    Window,
    /// The current window must not be shown, or no app has one.
    Nothing,
    /// No window has been reported yet.
    Default,
}

/// What may be said about the current window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowState {
    Unknown,
    Hidden,
    Shown,
}

pub fn decide(idle: bool, claude_code_outranks: bool, window: WindowState) -> Source {
    match window {
        _ if idle => Source::Idle,
        _ if claude_code_outranks => Source::ClaudeCode,
        WindowState::Shown => Source::Window,
        WindowState::Hidden => Source::Nothing,
        WindowState::Unknown => Source::Default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_then_claude_code_then_the_window() {
        use WindowState::{Hidden, Shown, Unknown};
        for window in [Unknown, Hidden, Shown] {
            assert_eq!(decide(true, true, window), Source::Idle);
            assert_eq!(decide(true, false, window), Source::Idle);
            assert_eq!(decide(false, true, window), Source::ClaudeCode);
        }
        assert_eq!(decide(false, false, Shown), Source::Window);
        assert_eq!(decide(false, false, Hidden), Source::Nothing);
        assert_eq!(decide(false, false, Unknown), Source::Default);
    }
}
