//! macOS platform integration for Genshin iOS running through PlayCover. Mirrors the module paths
//! of `gh-win32` so consumer crates can alias it (`extern crate gh_macos as gh_win32;`).
//!
//! Version 1 provides window capture, permissions, process identity and browser registration.
//! HUD drawing, hotkeys, tray, sounds, controllers, OCR and wish import are not available yet:
//! those modules keep the shared API and report "not supported", never success.

pub mod app_text;
pub mod browser_hosts;
pub mod frame_crop;
pub mod game_window;
pub mod geometry;

#[cfg(target_os = "macos")]
pub mod app_shell;
#[cfg(target_os = "macos")]
pub mod audio;
#[cfg(target_os = "macos")]
pub mod capture;
#[cfg(target_os = "macos")]
pub mod game_settings;
#[cfg(target_os = "macos")]
pub mod gamepad;
#[cfg(target_os = "macos")]
pub mod hotkey;
#[cfg(target_os = "macos")]
pub mod hotkey_conflicts;
#[cfg(target_os = "macos")]
pub mod locale;
#[cfg(target_os = "macos")]
pub mod peer_auth;
#[cfg(target_os = "macos")]
pub mod permission;
#[cfg(target_os = "macos")]
pub mod runtime;
#[cfg(target_os = "macos")]
mod sck;
#[cfg(target_os = "macos")]
pub mod switcher;
#[cfg(target_os = "macos")]
pub mod sys_info;
#[cfg(target_os = "macos")]
pub mod tray;
#[cfg(target_os = "macos")]
pub mod wgc_hdr;
#[cfg(target_os = "macos")]
pub mod win_ocr;
#[cfg(target_os = "macos")]
pub mod wish_cache;

pub use gh_core::traits::{ConflictAdvisor, LocaleProvider, OcrProvider};
