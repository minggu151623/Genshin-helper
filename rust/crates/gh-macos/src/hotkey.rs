//! Global hotkeys. Not available on macOS in version 1: bindings are kept so settings can be shown,
//! `start` returns `false`, and no callback ever runs.

use gh_core::protocol::format_hotkey_display_name;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

pub type HotkeyCallback = Arc<dyn Fn() + Send + Sync>;
pub type ShouldSuppressFn = Arc<dyn Fn(&str) -> bool + Send + Sync>;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookHealthSnapshot {
    pub is_running: bool,
    pub install_os_hooks: bool,
    pub kb_hook_active: bool,
    pub mouse_hook_active: bool,
    pub kb_events_seen: u64,
    pub last_kb_event_age_ms: Option<u64>,
    pub kb_rearm_count: u64,
    pub kb_try_read_skips: u64,
    pub dispatch_count: u64,
    pub dispatch_fallback_count: u64,
    pub suppress_triggers: bool,
    pub active_bindings_count: usize,
    pub lock_busy: bool,
}

struct Binding {
    hotkey_str: String,
    enabled: bool,
    suppress: Option<bool>,
}

pub struct UnifiedHotkeyManager {
    bindings: Mutex<BTreeMap<String, Binding>>,
    suppress_triggers: AtomicBool,
    chat_open: AtomicBool,
    chat_guard: AtomicBool,
}

impl UnifiedHotkeyManager {
    pub fn new(suppress_triggers: bool, should_suppress: Option<ShouldSuppressFn>) -> Self {
        Self::with_os_hooks(suppress_triggers, should_suppress, false)
    }

    pub fn with_os_hooks(
        suppress_triggers: bool,
        _should_suppress: Option<ShouldSuppressFn>,
        _install_os_hooks: bool,
    ) -> Self {
        Self {
            bindings: Mutex::default(),
            suppress_triggers: AtomicBool::new(suppress_triggers),
            chat_open: AtomicBool::new(false),
            chat_guard: AtomicBool::new(true),
        }
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<String, Binding>> {
        self.bindings.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn register(
        &self,
        name: &str,
        hotkey_str: &str,
        _callback: HotkeyCallback,
        enabled: bool,
        suppress_override: Option<bool>,
    ) {
        let hotkey_str = hotkey_str.trim().to_ascii_lowercase();
        self.lock().insert(name.to_owned(), Binding { hotkey_str, enabled, suppress: suppress_override });
    }

    /// `false`: no hotkey backend on macOS yet.
    pub fn start(&self) -> bool {
        false
    }
    pub fn stop(&self) {}
    pub fn rearm_kb_hook_if_stale(&self, _max_idle: Duration) -> bool {
        false
    }
    pub fn health_snapshot(&self) -> HookHealthSnapshot {
        HookHealthSnapshot {
            suppress_triggers: self.suppress_triggers.load(Ordering::Acquire),
            ..HookHealthSnapshot::default()
        }
    }
    pub fn set_enabled(&self, name: &str, enabled: bool) -> bool {
        self.lock().get_mut(name).map(|b| b.enabled = enabled).is_some()
    }
    pub fn set_suppress_triggers(&self, enabled: bool) {
        self.suppress_triggers.store(enabled, Ordering::Release);
    }
    pub fn set_should_suppress(&self, _callback: Option<ShouldSuppressFn>) {}
    pub fn set_chat_ui_open(&self, open: bool) {
        self.chat_open.store(open, Ordering::Release);
    }
    pub fn is_chat_ui_open(&self) -> bool {
        self.chat_open.load(Ordering::Acquire)
    }
    pub fn set_chat_guard_enabled(&self, enabled: bool) {
        self.chat_guard.store(enabled, Ordering::Release);
    }
    pub fn is_chat_guard_enabled(&self) -> bool {
        self.chat_guard.load(Ordering::Acquire)
    }
    pub fn is_chat_guard_active(&self) -> bool {
        self.is_chat_guard_enabled() && self.is_chat_ui_open()
    }
    /// `false`: a new hotkey cannot take effect, so the caller reports it as refused.
    pub fn update_binding(&self, _name: &str, _new_hotkey_str: &str) -> bool {
        false
    }
    pub fn update_hotkey(&self, new_hotkey_str: &str) -> bool {
        self.update_binding("nav_mark", new_hotkey_str)
    }
    pub fn get_display_name(&self, name: &str) -> String {
        self.lock()
            .get(name)
            .map_or_else(|| "NONE".to_owned(), |b| format_hotkey_display_name(&b.hotkey_str))
    }
    pub fn get_hotkey_str(&self, name: &str) -> String {
        self.lock().get(name).map(|b| b.hotkey_str.clone()).unwrap_or_default()
    }
    pub fn is_kb_hook_active(&self) -> bool {
        false
    }
    pub fn is_mouse_hook_active(&self) -> bool {
        false
    }
    pub fn binding_enabled(&self, name: &str) -> Option<bool> {
        self.lock().get(name).map(|b| b.enabled)
    }
    pub fn binding_suppress(&self, name: &str) -> Option<bool> {
        let default = self.suppress_triggers.load(Ordering::Acquire);
        self.lock().get(name).map(|b| b.suppress.unwrap_or(default))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkeys_report_unsupported() {
        let mgr = UnifiedHotkeyManager::new(true, None);
        mgr.register("nav_mark", "Alt+F", Arc::new(|| {}), true, None);
        assert!(!mgr.start());
        assert!(!mgr.update_binding("nav_mark", "alt+g"));
        assert_eq!(mgr.get_hotkey_str("nav_mark"), "alt+f");
        assert!(!mgr.health_snapshot().is_running);
    }
}
