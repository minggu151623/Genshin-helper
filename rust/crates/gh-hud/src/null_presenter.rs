//! Presenter used where HUD windows are not drawn yet (macOS): it never connects, so the HUD host
//! keeps its frames in memory. Same interface as `wayland_presenter`.

/// One frame to show: premultiplied RGBA rows, top-left screen position and global alpha.
#[allow(dead_code, reason = "fields are read only by presenters that draw")]
pub(crate) struct FrameRef<'a> {
    pub width: i32,
    pub height: i32,
    pub pm_rgba: &'a [u8],
    pub position: (i32, i32),
    pub alpha: u8,
}

/// Never constructed: `connect` always returns `None`.
pub(crate) enum Presenter {}

impl Presenter {
    pub fn connect(_namespace: &str) -> Option<Self> {
        None
    }
    pub fn dispatch(&mut self) {
        match *self {}
    }
    pub fn hide(&mut self) {
        match *self {}
    }
    pub fn show(&mut self, _frame: &FrameRef<'_>) {
        match *self {}
    }
}
