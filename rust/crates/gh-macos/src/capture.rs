//! Game window discovery and frame capture.
//!
//! Window handles are Core Graphics window numbers. All coordinates are physical pixels: macOS
//! points times the pixel density of the display that holds the window.

use crate::frame_crop::crop_into;
use crate::game_window::{GamePicture, is_game_app, main_window};
use crate::geometry::{PointRect, TitleBar, detect_title_bar};
use crate::sck::WindowStream;
use crate::wgc_hdr::{MonitorHdrInfo, WgcWindowCaptureOutcome};
use gh_core::frame::{FrameBuf, PixelFormat, RectI32};
use objc2::rc::autoreleasepool;
use objc2_app_kit::NSRunningApplication;
use objc2_core_foundation::{CFArray, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGRect};
use objc2_core_graphics::{
    CGDisplayBounds, CGDisplayCopyDisplayMode, CGDisplayMode, CGGetActiveDisplayList,
    CGMainDisplayID, CGRectMakeWithDictionaryRepresentation, CGWindowListCopyWindowInfo,
    CGWindowListOption, kCGWindowBounds, kCGWindowLayer, kCGWindowName, kCGWindowNumber,
    kCGWindowOwnerPID,
};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub const BITBLT_ROP_SRCCOPY: u32 = 0x00CC_0020;
pub const DIB_POOL_SLOTS: usize = 4;

/// The window list is asked for several times per tick and changes rarely.
const WINDOW_LIST_TTL: Duration = Duration::from_millis(100);
const RESTART_DELAY: Duration = Duration::from_secs(1);
/// Same minimum size as Windows, which skips launcher and splash windows.
const MIN_CLIENT: (i32, i32) = (1000, 600);

pub fn ensure_dpi_awareness() {}

pub fn ensure_default_desktop() {}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// A display in physical pixels; rects are `(left, top, right, bottom)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Monitor {
    pub name: String,
    pub primary: bool,
    pub bounds: (i32, i32, i32, i32),
    pub work_area: (i32, i32, i32, i32),
}

struct Display {
    id: u32,
    points: PointRect,
    scale: f64,
}

fn point_rect(r: CGRect) -> PointRect {
    PointRect { x: r.origin.x, y: r.origin.y, w: r.size.width, h: r.size.height }
}

fn displays() -> Vec<Display> {
    let mut ids = [0u32; 16];
    let mut count = 0u32;
    // SAFETY: the array holds `ids.len()` entries and `count` is a valid out pointer.
    let err = unsafe { CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut count) };
    if err.0 != 0 {
        return Vec::new();
    }
    ids.iter()
        .take(count as usize)
        .map(|&id| {
            let mode = CGDisplayCopyDisplayMode(id);
            let (px, pt) =
                (CGDisplayMode::pixel_width(mode.as_deref()), CGDisplayMode::width(mode.as_deref()));
            let scale = if px > 0 && pt > 0 { px as f64 / pt as f64 } else { 1.0 };
            Display { id, points: point_rect(CGDisplayBounds(id)), scale }
        })
        .collect()
}

pub fn monitors() -> Vec<Monitor> {
    let main = CGMainDisplayID();
    displays()
        .iter()
        .map(|d| {
            let r = crate::geometry::client_rect_px(d.points, d.scale, false);
            let bounds = (r.x, r.y, r.x + r.width, r.y + r.height);
            Monitor { name: d.id.to_string(), primary: d.id == main, bounds, work_area: bounds }
        })
        .collect()
}

/// The monitor containing the point, else the main one.
pub fn monitor_at(x: i32, y: i32) -> Option<Monitor> {
    let all = monitors();
    all.iter()
        .find(|m| x >= m.bounds.0 && x < m.bounds.2 && y >= m.bounds.1 && y < m.bounds.3)
        .or_else(|| all.iter().find(|m| m.primary))
        .cloned()
}

/// A visible ordinary window, front to back.
#[derive(Debug, Clone)]
struct WindowInfo {
    id: u32,
    pid: i32,
    title: String,
    points: PointRect,
}

type InfoDict = CFDictionary<CFString, CFType>;

fn number(dict: &InfoDict, key: &CFString) -> Option<i64> {
    dict.get(key)?.downcast::<CFNumber>().ok()?.as_i64()
}

fn read_window(dict: &InfoDict) -> Option<WindowInfo> {
    // SAFETY: the keys are constants of Core Graphics.
    let (k_layer, k_id, k_pid, k_name, k_bounds) = unsafe {
        (kCGWindowLayer, kCGWindowNumber, kCGWindowOwnerPID, kCGWindowName, kCGWindowBounds)
    };
    if number(dict, k_layer)? != 0 {
        return None;
    }
    let bounds = dict.get(k_bounds)?.downcast::<CFDictionary>().ok()?;
    let mut rect = CGRect::default();
    // SAFETY: `kCGWindowBounds` is documented to be such a dictionary; `rect` is a valid target.
    if !unsafe { CGRectMakeWithDictionaryRepresentation(Some(&bounds), &mut rect) } {
        return None;
    }
    let title = dict.get(k_name).and_then(|v| v.downcast::<CFString>().ok());
    Some(WindowInfo {
        id: u32::try_from(number(dict, k_id)?).ok()?,
        pid: i32::try_from(number(dict, k_pid)?).ok()?,
        title: title.map(|t| t.to_string()).unwrap_or_default(),
        points: point_rect(rect),
    })
}

/// Windows on the current desktops, front to back; minimised and hidden ones are not listed.
fn windows() -> Vec<WindowInfo> {
    static CACHE: Mutex<Option<(Instant, Vec<WindowInfo>)>> = Mutex::new(None);
    let mut cache = lock(&CACHE);
    if let Some((at, list)) = cache.as_ref()
        && at.elapsed() < WINDOW_LIST_TTL
    {
        return list.clone();
    }
    let options = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
    let list = CGWindowListCopyWindowInfo(options, 0)
        // SAFETY: documented to be an array of dictionaries with string keys.
        .map(|a| unsafe { CFRetained::cast_unchecked::<CFArray<InfoDict>>(a) })
        .map(|a| a.iter().filter_map(|d| read_window(&d)).collect::<Vec<_>>())
        .unwrap_or_default();
    *cache = Some((Instant::now(), list.clone()));
    list
}

fn bundle_id(pid: i32) -> Option<String> {
    let app = NSRunningApplication::runningApplicationWithProcessIdentifier(pid)?;
    Some(app.bundleIdentifier()?.to_string())
}

#[derive(Clone, Copy)]
struct Game {
    id: u32,
    pid: i32,
    picture: GamePicture,
}

/// Last game window found by `get_game_window`; screen regions are read from it.
static GAME: Mutex<Option<Game>> = Mutex::new(None);
static STREAM: Mutex<StreamSlot> = Mutex::new(StreamSlot { stream: None, started: None });

struct StreamSlot {
    stream: Option<WindowStream>,
    started: Option<Instant>,
}

impl StreamSlot {
    /// The stream of `game`, started, restarted or resized as needed.
    fn stream_for(&mut self, game: &Game) -> Option<&WindowStream> {
        let usable = self.stream.as_ref().is_some_and(|s| s.window_id == game.id && !s.has_ended());
        if !usable {
            self.stream = None;
            if self.started.is_some_and(|t| t.elapsed() < RESTART_DELAY) {
                return None;
            }
            self.started = Some(Instant::now());
            self.stream = Some(autoreleasepool(|_| WindowStream::start(game.id, game.picture.frame_size())));
        }
        let stream = self.stream.as_ref()?;
        autoreleasepool(|_| stream.resize(game.picture.frame_size()));
        Some(stream)
    }
}

/// Whether the window has a title bar, learnt from its pictures.
fn title_bar(id: u32, picture: &GamePicture, display_width: f64) -> bool {
    static KNOWN: Mutex<Option<TitleBar>> = Mutex::new(None);
    let size = picture.frame_size();
    let seen = lock(&STREAM)
        .stream
        .as_ref()
        .filter(|s| s.window_id == id)
        .and_then(|s| {
            s.with_latest(|v| {
                ((v.width, v.height) == size).then(|| detect_title_bar(v, picture.scale)).flatten()
            })
        })
        .flatten();
    // Before any picture: only a window as wide as the display can be full screen.
    let guess = picture.window.w < display_width;
    lock(&KNOWN).get_or_insert_default().update(id, size, seen, guess)
}

fn locate(w: &WindowInfo, displays: &[Display]) -> Option<Game> {
    let (cx, cy) = (w.points.x + w.points.w / 2.0, w.points.y + w.points.h / 2.0);
    let on = |d: &&Display| {
        let p = d.points;
        cx >= p.x && cx < p.x + p.w && cy >= p.y && cy < p.y + p.h
    };
    let display = displays.iter().find(on).or(displays.first())?;
    let mut picture = GamePicture { window: w.points, scale: display.scale, title_bar: false };
    picture.title_bar = title_bar(w.id, &picture, display.points.w);
    let c = picture.client();
    (c.width >= MIN_CLIENT.0 && c.height >= MIN_CLIENT.1).then_some(Game { id: w.id, pid: w.pid, picture })
}

fn find_game() -> Option<Game> {
    // The threads calling this live as long as the app and have no pool of their own.
    autoreleasepool(|_| {
        let displays = displays();
        let mut all = windows();
        let is_game = |w: &&WindowInfo| bundle_id(w.pid).is_some_and(|b| is_game_app(&b));
        let game_pid = all.iter().find(is_game)?.pid;
        all.retain(|w| w.pid == game_pid);
        let candidates: Vec<_> = all.iter().map(|w| (w.title.as_str(), w.points)).collect();
        locate(&all[main_window(&candidates)?], &displays)
    })
}

/// Process that owns the frontmost ordinary window.
fn front_pid() -> Option<i32> {
    windows().first().map(|w| w.pid)
}

pub struct WindowFinder;

impl WindowFinder {
    /// The game's picture as `(window, x, y, width, height)`. `titles` is not used: the owning
    /// app decides (see `game_window::is_game_app`).
    pub fn get_game_window(
        _titles: &[&str],
        _allow_screen_fallback: bool,
    ) -> Option<(isize, i32, i32, i32, i32)> {
        let found = find_game();
        *lock(&GAME) = found;
        let game = found?;
        let c = game.picture.client();
        Some((game.id as isize, c.x, c.y, c.width, c.height))
    }
    pub fn cursor_screen_pos() -> Option<(i32, i32)> {
        None
    }
    pub fn is_window_foreground(hwnd: isize) -> bool {
        let all = windows();
        let owner = all.iter().find(|w| w.id as isize == hwnd).map(|w| w.pid);
        owner.is_some() && owner == all.first().map(|w| w.pid)
    }
    /// The window is on screen, so it can be captured even when covered or unfocused.
    pub fn is_window_capturable(hwnd: isize) -> bool {
        windows().iter().any(|w| w.id as isize == hwnd)
    }
    pub fn is_foreground_game_or_own(_titles: &[&str], _own_hwnds: &[isize]) -> bool {
        front_pid().is_some_and(|p| lock(&GAME).is_some_and(|g| g.pid == p))
    }
    pub fn is_foreground_map_browser(_preferred_provider: Option<&str>) -> bool {
        false
    }
    pub fn is_game_visible_unfocused(
        hwnd: isize,
        _game_rect: (i32, i32, i32, i32),
        _own_hwnds: &[isize],
        _keep_when_unfocused: bool,
    ) -> bool {
        Self::is_window_foreground(hwnd)
    }
    /// Size of the main display, 1920x1080 without one.
    pub fn get_screen_dimensions() -> (i32, i32) {
        monitors()
            .iter()
            .find(|m| m.primary)
            .map_or((1920, 1080), |m| (m.bounds.2 - m.bounds.0, m.bounds.3 - m.bounds.1))
    }
    pub fn get_monitor_count() -> usize {
        displays().len().max(1)
    }
    pub fn get_browser_window() -> Option<(isize, i32, i32, i32, i32)> {
        None
    }
    pub fn find_game_window_any_state(titles: &[&str]) -> Option<isize> {
        Self::get_game_window(titles, false).map(|w| w.0)
    }
    pub fn find_browser_window_any_state(_specific_only: bool) -> Option<isize> {
        None
    }
    pub fn find_browser_window_for_provider(
        _preferred_provider: Option<&str>,
        _specific_only: bool,
    ) -> Option<isize> {
        None
    }
    pub fn focus_window(_hwnd: isize) -> bool {
        false
    }
}

enum Read {
    Done,
    /// The stream runs but has no picture of the current window size yet.
    Waiting,
    Failed,
}

/// Reads a screen region of the game into `dst`.
fn read(region: RectI32, format: PixelFormat, dst: &mut FrameBuf) -> Read {
    let Some(game) = *lock(&GAME) else { return Read::Failed };
    let mut slot = lock(&STREAM);
    let Some(stream) = slot.stream_for(&game) else { return Read::Failed };
    let copied = stream.with_latest(|v| {
        let crop = game.picture.crop_for(region, (v.width, v.height))?;
        crop_into(v, crop, format, dst).then_some(())
    });
    match copied {
        Some(Some(())) => Read::Done,
        // A region outside the game can never be read; any other miss is a picture still to come.
        _ if game.picture.crop_for(region, game.picture.frame_size()).is_none() => Read::Failed,
        _ => Read::Waiting,
    }
}

fn read_new(l: i32, t: i32, w: i32, h: i32, format: PixelFormat) -> Option<FrameBuf> {
    let mut out = FrameBuf::new_zeroed(0, 0, format);
    let region = RectI32 { x: l, y: t, width: w, height: h };
    matches!(read(region, format, &mut out), Read::Done).then_some(out)
}

/// All instances share the one stream of the game window.
#[derive(Default)]
pub struct ScreenCapturer;

impl ScreenCapturer {
    pub const BITBLT_ROP: u32 = BITBLT_ROP_SRCCOPY;

    pub fn new(_max_dib_slots: usize) -> Self {
        Self
    }
    pub fn with_hdr_wgc(self, _enabled: bool) -> Self {
        self
    }
    pub fn active_hdr_monitor_info(&self, _l: i32, _t: i32, _w: i32, _h: i32) -> Option<MonitorHdrInfo> {
        None
    }
    pub fn is_region_hdr(&self, _l: i32, _t: i32, _w: i32, _h: i32) -> bool {
        false
    }
    pub fn capture_region(&self, l: i32, t: i32, w: i32, h: i32) -> Option<FrameBuf> {
        read_new(l, t, w, h, PixelFormat::Bgr8)
    }
    pub fn capture_region_into(&self, l: i32, t: i32, w: i32, h: i32, dst: &mut FrameBuf) -> bool {
        matches!(read(RectI32 { x: l, y: t, width: w, height: h }, PixelFormat::Bgr8, dst), Read::Done)
    }
    pub fn capture_region_bgra(&self, l: i32, t: i32, w: i32, h: i32) -> Option<FrameBuf> {
        read_new(l, t, w, h, PixelFormat::Bgra8)
    }
    pub fn capture_region_bgra_into(&self, l: i32, t: i32, w: i32, h: i32, dst: &mut FrameBuf) -> bool {
        matches!(read(RectI32 { x: l, y: t, width: w, height: h }, PixelFormat::Bgra8, dst), Read::Done)
    }
    pub fn capture_window_client_outcome(&self, hwnd: isize, l: i32, t: i32, w: i32, h: i32) -> WgcWindowCaptureOutcome {
        if lock(&GAME).is_none_or(|g| g.id as isize != hwnd) {
            return WgcWindowCaptureOutcome::Failed;
        }
        let mut out = FrameBuf::new_zeroed(0, 0, PixelFormat::Bgra8);
        let region = RectI32 { x: l, y: t, width: w, height: h };
        match read(region, PixelFormat::Bgra8, &mut out) {
            Read::Done => WgcWindowCaptureOutcome::Frame(out),
            Read::Waiting => WgcWindowCaptureOutcome::WarmingUp,
            Read::Failed => WgcWindowCaptureOutcome::Failed,
        }
    }
    pub fn capture_window_client_outcome_into(
        &self,
        hwnd: isize,
        l: i32,
        t: i32,
        w: i32,
        h: i32,
        _dst: &mut FrameBuf,
    ) -> WgcWindowCaptureOutcome {
        self.capture_window_client_outcome(hwnd, l, t, w, h)
    }
    pub fn capture_window_client(&self, hwnd: isize, l: i32, t: i32, w: i32, h: i32) -> Option<FrameBuf> {
        match self.capture_window_client_outcome(hwnd, l, t, w, h) {
            WgcWindowCaptureOutcome::Frame(frame) => Some(frame),
            _ => None,
        }
    }
    pub fn window_capture_status(&self) -> String {
        let state = match lock(&STREAM).stream.as_ref() {
            None => "idle",
            Some(s) if s.has_ended() => "ended",
            Some(s) if s.with_latest(|_| ()).is_some() => "active",
            Some(_) => "starting",
        };
        format!("screencapturekit:{state}")
    }
    /// The stream also feeds the minimap, so only `release_idle_captures` stops it.
    pub fn release_window_capture(&self) {}
    pub fn release_idle_captures(&self) {
        lock(&STREAM).stream = None;
    }
    pub fn session_count(&self) -> usize {
        usize::from(lock(&STREAM).stream.is_some())
    }
    pub fn active_thread_dib_alloc_count(&self) -> usize {
        0
    }
    pub fn active_thread_slot_sizes(&self) -> Vec<(i32, i32)> {
        Vec::new()
    }
    pub fn close(&self) {
        self.release_idle_captures();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_and_display_queries_work_without_a_game() {
        assert!(WindowFinder::get_game_window(&["Genshin Impact"], false).is_none());
        assert!(!WindowFinder::is_window_capturable(-1));
        assert!(!WindowFinder::is_window_foreground(0));
        let (w, h) = WindowFinder::get_screen_dimensions();
        assert!(w > 0 && h > 0);
        let cap = ScreenCapturer::new(4);
        assert!(cap.capture_region(0, 0, 10, 10).is_none());
        assert_eq!(cap.window_capture_status(), "screencapturekit:idle");
    }
}
