//! System language from the user's preferred languages in System Settings.

use gh_core::traits::LocaleProvider;
use objc2_foundation::NSLocale;

/// Named for parity with `gh-win32`; the first preferred language as a BCP-47 tag (`vi-VN`).
pub fn detect_windows_locale_name() -> Option<String> {
    let first = NSLocale::preferredLanguages().firstObject()?;
    Some(first.to_string()).filter(|s| !s.is_empty())
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Win32LocaleProvider;

impl Win32LocaleProvider {
    pub const fn new() -> Self {
        Self
    }
}

impl LocaleProvider for Win32LocaleProvider {
    fn system_language_tag(&self) -> String {
        detect_windows_locale_name().unwrap_or_default()
    }
}
