//! Screen Recording permission: macOS hides other apps' window titles and pictures without it.

use objc2_core_graphics::{CGPreflightScreenCaptureAccess, CGRequestScreenCaptureAccess};
use std::sync::atomic::{AtomicBool, Ordering};

/// `SCStreamErrorUserDeclined`.
const USER_DECLINED: isize = -3801;
static DECLINED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Granted,
    Missing,
}

/// Current permission. Also `Missing` once a capture was refused, because the system's own answer
/// can stay "granted" in a process whose permission was taken away.
pub fn screen_capture_access() -> Access {
    if CGPreflightScreenCaptureAccess() && !DECLINED.load(Ordering::Acquire) {
        Access::Granted
    } else {
        Access::Missing
    }
}

/// Adds the app to the list in System Settings and shows the system's own prompt the first time.
pub fn request() {
    CGRequestScreenCaptureAccess();
}

pub(crate) fn note_capture_error(code: isize) {
    if code == USER_DECLINED {
        DECLINED.store(true, Ordering::Release);
    }
}
