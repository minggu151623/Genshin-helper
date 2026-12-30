//! Menu-bar icon. Not available on macOS in version 1: `start` returns `false`. The app is quit
//! from its Dock icon or with Cmd+Q (`app_shell`).

use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrayState {
    Connected,
    Idle,
    Paused,
    Offline,
}

impl TrayState {
    pub fn from_str_lossy(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "connected" => Self::Connected,
            "paused" => Self::Paused,
            "offline" => Self::Offline,
            _ => Self::Idle,
        }
    }
}

pub type TrayCallback = Arc<dyn Fn() + Send + Sync>;
pub type TrayLangCallback = Arc<dyn Fn(&'static str) + Send + Sync>;

#[derive(Default, Clone)]
pub struct TrayCallbacks {
    pub on_toggle_engine: Option<TrayCallback>,
    pub on_open_map: Option<TrayCallback>,
    pub on_toggle_mini_hud: Option<TrayCallback>,
    pub on_toggle_radar: Option<TrayCallback>,
    pub on_set_language: Option<TrayLangCallback>,
    pub on_open_diagnostics: Option<TrayCallback>,
    pub on_open_config_dir: Option<TrayCallback>,
    pub on_quit: Option<TrayCallback>,
    pub on_launch_borderless: Option<TrayCallback>,
    pub on_open_support: Option<TrayCallback>,
    pub on_check_update: Option<TrayCallback>,
    pub on_stop_session_rec: Option<TrayCallback>,
}

pub struct SystemTrayApp {
    _private: (),
}

impl SystemTrayApp {
    pub fn new(_callbacks: TrayCallbacks, _initial_active: bool, _lang: Option<String>) -> Self {
        Self { _private: () }
    }
    pub fn start(&self) -> bool {
        false
    }
    pub fn set_state(&self, _state: TrayState, _tooltip: &str, _engine_active: Option<bool>) {}
    pub fn set_state_str(&self, _state: &str, _tooltip: &str, _engine_active: Option<bool>) {}
    pub fn set_uipi_warning(&self, _mismatch: bool) {}
    pub fn set_available_update(&self, _version: Option<&str>) {}
    pub fn set_update_status(&self, _version: Option<&str>, _ready_to_restart: bool) {}
    pub fn set_update_progress(
        &self,
        _version: Option<&str>,
        _progress_pct: Option<u8>,
        _verifying: bool,
        _ready_to_restart: bool,
    ) {
    }
    pub fn set_overlay_toggles(&self, _mini_hud: bool, _radar: bool) {}
    pub fn set_session_recording(&self, _active: bool) {}
    pub fn set_language(&self, _lang: Option<&str>) {}
    pub fn close(&self) {}
}

#[cfg(test)]
mod tests {
    #[test]
    fn tray_reports_unsupported() {
        assert!(!super::SystemTrayApp::new(super::TrayCallbacks::default(), true, None).start());
    }
}
