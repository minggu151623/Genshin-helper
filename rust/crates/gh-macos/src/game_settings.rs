//! Elevation, launch and in-game preference helpers. macOS has no UIPI, the game is started from
//! PlayCover, and the app never opens the game's own files.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UipiStatus {
    pub self_elevated: bool,
    pub game_elevated: Option<bool>,
    pub uipi_blocked: bool,
    pub needs_elevation: bool,
    pub mismatch: bool,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BorderlessLaunchResult {
    pub ok: bool,
    pub dry_run: bool,
    pub exe_path: Option<String>,
    pub cmd: Vec<String>,
    pub pid: Option<u32>,
    pub error: Option<String>,
}

/// The game's display preferences; never read on macOS (see `read_genshin_display_prefs`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GenshinDisplayPrefs {
    pub device_language_type: Option<i32>,
    pub minimap_config: Option<i32>,
    pub gamma_value: Option<f32>,
    pub map_open_vk: Option<u32>,
}

impl GenshinDisplayPrefs {
    pub fn bcp47_ocr_tag(&self) -> Option<&'static str> {
        None
    }
    /// `0` = Follow-View (minimap rotates with camera), `1` = Lock-North.
    pub fn minimap_is_follow_view(&self) -> Option<bool> {
        match self.minimap_config {
            Some(0) => Some(true),
            Some(1) => Some(false),
            _ => None,
        }
    }
    pub fn gamma_is_non_default(&self) -> bool {
        self.gamma_value.is_some_and(|g| g.is_finite() && (g - 2.2).abs() > 0.08)
    }
}

pub fn is_process_elevated() -> bool {
    // SAFETY: `geteuid` has no preconditions and cannot fail.
    unsafe { libc::geteuid() == 0 }
}

pub fn check_uipi_status(_game_hwnd: Option<isize>) -> UipiStatus {
    UipiStatus {
        self_elevated: is_process_elevated(),
        game_elevated: None,
        uipi_blocked: false,
        needs_elevation: false,
        mismatch: false,
        reason: String::new(),
    }
}

/// Never relaunch elevated: the app must run as the desktop user.
pub fn relaunch_current_exe_elevated(_extra_args: &[&str]) -> bool {
    false
}

/// A Windows process mitigation; nothing to enable here.
pub fn enable_redirection_trust_policy() -> bool {
    true
}

pub fn launch_genshin_borderless(
    _width: Option<u32>,
    _height: Option<u32>,
    _exe_path: Option<&str>,
    dry_run: bool,
) -> BorderlessLaunchResult {
    BorderlessLaunchResult {
        ok: false,
        dry_run,
        exe_path: None,
        cmd: Vec::new(),
        pid: None,
        error: Some("Start the game from PlayCover on macOS.".to_owned()),
    }
}

/// Not needed: capture reads the game window only, never the app's own windows.
pub fn refresh_exclude_from_capture(_hwnd: isize, _exclude: bool) -> bool {
    true
}

pub fn get_window_display_affinity(_hwnd: isize) -> Option<u32> {
    None
}

/// The preferences live in the game's sandbox container, which this app does not read.
pub fn read_genshin_display_prefs() -> Option<GenshinDisplayPrefs> {
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn launch_reports_unsupported() {
        let r = super::launch_genshin_borderless(None, None, None, false);
        assert!(!r.ok && r.error.is_some());
    }
}
