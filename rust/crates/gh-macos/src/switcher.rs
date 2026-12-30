//! Game <-> browser focus toggle. Not available on macOS in version 1 (Cmd+Tab does the same).

pub struct WindowSwitcher;

impl WindowSwitcher {
    pub fn toggle_game_and_browser(titles: &[&str], on_focus_browser_tab: Option<&dyn Fn()>) -> &'static str {
        Self::toggle_game_and_browser_for_provider(titles, None, on_focus_browser_tab)
    }

    /// Always `"none"`: no window was focused.
    pub fn toggle_game_and_browser_for_provider(
        _titles: &[&str],
        _preferred_provider: Option<&str>,
        _on_focus_browser_tab: Option<&dyn Fn()>,
    ) -> &'static str {
        "none"
    }
}
