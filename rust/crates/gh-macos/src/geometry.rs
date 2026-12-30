//! Window geometry: from macOS points to the physical pixels of the game's own picture.

use gh_core::frame::RectI32;

/// Height of a standard window title bar, in points.
pub const TITLE_BAR_PT: f64 = 28.0;
/// Largest per-channel difference within one flat colour (title bars have a slight gradient).
const FLAT_TOLERANCE: u8 = 6;

/// A window's frame in points, top-left origin (`kCGWindowBounds`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// The game picture inside `win`, in physical pixels of a display with `scale` pixels per point.
pub fn client_rect_px(win: PointRect, scale: f64, title_bar: bool) -> RectI32 {
    let px = |v: f64| (v * scale).round() as i32;
    let top = if title_bar { TITLE_BAR_PT } else { 0.0 };
    RectI32 { x: px(win.x), y: px(win.y + top), width: px(win.w), height: px(win.h - top) }
}

/// A captured window picture: 4 bytes per pixel, rows `stride` bytes apart.
#[derive(Clone, Copy)]
pub struct BgraView<'a> {
    pub data: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub stride: usize,
}

/// Whether the window picture starts with a title bar: a flat strip that ends in a colour edge at
/// exactly [`TITLE_BAR_PT`]. A strip with detail is game picture. A flat strip that simply goes on
/// (loading screen, black cutscene border) decides nothing: `None` means keep the previous answer.
pub fn detect_title_bar(frame: &BgraView<'_>, scale: f64) -> Option<bool> {
    let row = |pt: f64| (pt * scale).round() as usize;
    let (strip, below) = (row(4.0)..row(24.0), row(TITLE_BAR_PT + 1.0)..row(TITLE_BAR_PT + 5.0));
    // Between the window buttons on the left and the centred title.
    let cols = frame.width * 28 / 100..frame.width * 38 / 100;
    if strip.is_empty()
        || cols.is_empty()
        || below.end > frame.height
        || frame.stride < frame.width * 4
        || frame.data.len() < below.end * frame.stride
    {
        return None;
    }
    let range = |rows: std::ops::Range<usize>| {
        let (mut lo, mut hi) = ([255u8; 3], [0u8; 3]);
        for y in rows {
            let line = &frame.data[y * frame.stride..][cols.start * 4..cols.end * 4];
            for px in line.as_chunks::<4>().0 {
                for c in 0..3 {
                    lo[c] = lo[c].min(px[c]);
                    hi[c] = hi[c].max(px[c]);
                }
            }
        }
        (lo, hi)
    };
    let (lo, hi) = range(strip);
    if (0..3).any(|c| hi[c] - lo[c] > FLAT_TOLERANCE) {
        return Some(false);
    }
    let (below_lo, below_hi) = range(below);
    let edge = (0..3).any(|c| {
        below_lo[c] > hi[c].saturating_add(FLAT_TOLERANCE)
            || below_hi[c] < lo[c].saturating_sub(FLAT_TOLERANCE)
            || below_hi[c] - below_lo[c] > 4 * FLAT_TOLERANCE
    });
    edge.then_some(true)
}

/// Whether a window has a title bar, believed only after several pictures agree. Detail inside the
/// strip rules a bar out for good (at this window size); a flat strip is weaker, because sky or
/// water can look the same.
#[derive(Default)]
pub struct TitleBar {
    window: u32,
    size: (usize, usize),
    present: bool,
    ruled_out: bool,
    streak: Option<(bool, usize)>,
}

impl TitleBar {
    const AGREEING: usize = 3;

    /// Takes the answer for the newest picture; `guess` is used until something is known.
    pub fn update(&mut self, window: u32, size: (usize, usize), seen: Option<bool>, guess: bool) -> bool {
        if (self.window, self.size) != (window, size) {
            *self = Self { window, size, present: guess, ..Self::default() };
        }
        if let Some(seen) = seen
            && !self.ruled_out
        {
            let count = self.streak.filter(|s| s.0 == seen).map_or(1, |s| s.1 + 1);
            self.streak = Some((seen, count));
            if count >= Self::AGREEING {
                self.present = seen;
                self.ruled_out = !seen;
            }
        }
        self.present
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads the same answer `n` times and returns what is believed at the end.
    fn read(bar: &mut TitleBar, window: u32, size: (usize, usize), seen: Option<bool>, n: usize) -> bool {
        (0..n).map(|_| bar.update(window, size, seen, false)).last().unwrap()
    }

    /// Clear sky above a ridge looks like a title bar for as long as the player looks at it.
    #[test]
    fn scenery_cannot_undo_a_picture_without_title_bar() {
        let (mut bar, size) = (TitleBar::default(), (3024, 1964));
        assert!(!read(&mut bar, 7, size, Some(false), 3));
        assert!(!read(&mut bar, 7, size, Some(true), 50));
        // Another size, such as after leaving full screen, starts over.
        assert!(read(&mut bar, 7, (2764, 1784), Some(true), 3));
        assert!(!read(&mut bar, 8, (2764, 1784), Some(false), 3));
    }

    #[test]
    fn one_odd_picture_changes_nothing() {
        let (mut bar, size) = (TitleBar::default(), (2764, 1784));
        assert!(read(&mut bar, 7, size, Some(true), 3));
        // While resizing, a picture can still show the old layout for a moment.
        assert!(read(&mut bar, 7, size, Some(false), 2));
        assert!(read(&mut bar, 7, size, Some(true), 1));
        assert!(read(&mut bar, 7, size, Some(false), 2));
        assert!(!read(&mut bar, 7, size, Some(false), 1));
    }

    #[test]
    fn undecided_pictures_keep_the_first_guess() {
        let mut bar = TitleBar::default();
        assert!(bar.update(7, (2764, 1784), None, true));
        assert!(bar.update(7, (2764, 1784), None, true));
        assert!(!bar.update(7, (3024, 1964), None, false));
    }

    const WIN: PointRect = PointRect { x: 58.0, y: 33.0, w: 1382.0, h: 892.0 };

    #[test]
    fn windowed_client_rect_excludes_the_title_bar() {
        let r = client_rect_px(WIN, 2.0, true);
        assert_eq!(r, RectI32 { x: 116, y: 122, width: 2764, height: 1728 });
    }

    #[test]
    fn full_screen_client_rect_is_the_whole_window() {
        let win = PointRect { x: 0.0, y: 0.0, w: 1512.0, h: 982.0 };
        let r = client_rect_px(win, 2.0, false);
        assert_eq!(r, RectI32 { x: 0, y: 0, width: 3024, height: 1964 });
    }

    #[test]
    fn non_retina_display_keeps_points() {
        let r = client_rect_px(WIN, 1.0, true);
        assert_eq!(r, RectI32 { x: 58, y: 61, width: 1382, height: 864 });
    }

    /// 400x300 pt window at scale 2; `paint(x, y)` gives the BGR of a pixel.
    fn title_bar_of(paint: impl Fn(usize, usize) -> [u8; 3]) -> Option<bool> {
        let (w, h) = (800, 600);
        let mut data = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                data.extend_from_slice(&paint(x, y));
                data.push(255);
            }
        }
        detect_title_bar(&BgraView { data: &data, width: w, height: h, stride: w * 4 }, 2.0)
    }

    fn scenery(x: usize, y: usize) -> [u8; 3] {
        [(x * 7 % 251) as u8, (y * 5 % 241) as u8, ((x + y) * 3 % 239) as u8]
    }

    #[test]
    fn uniform_strip_above_the_game_is_a_title_bar() {
        assert_eq!(title_bar_of(|x, y| if y < 56 { [58, 57, 56] } else { scenery(x, y) }), Some(true));
        // Light mode, with the slight gradient macOS draws.
        let light = |x: usize, y: usize| if y < 56 { [246 - (y / 20) as u8; 3] } else { scenery(x, y) };
        assert_eq!(title_bar_of(light), Some(true));
    }

    #[test]
    fn game_picture_up_to_the_top_edge_has_no_title_bar() {
        assert_eq!(title_bar_of(scenery), Some(false));
    }

    /// Genshin's loading screens fill the window with one colour: that says nothing about the bar.
    #[test]
    fn single_colour_frames_are_undecided() {
        for c in [0, 128, 255] {
            assert_eq!(title_bar_of(|_, _| [c; 3]), None, "{c}");
        }
        // Loading screen with its element icons near the middle, still plain below the strip.
        let icons = |x, y| if (280..320).contains(&y) { scenery(x, y) } else { [255; 3] };
        assert_eq!(title_bar_of(icons), None);
    }

    #[test]
    fn title_bar_over_a_loading_screen_is_found() {
        assert_eq!(title_bar_of(|_, y| if y < 56 { [58; 3] } else { [255; 3] }), Some(true));
    }

    #[test]
    fn tiny_or_truncated_frames_are_undecided() {
        let v = BgraView { data: &[0; 16], width: 2, height: 2, stride: 8 };
        assert_eq!(detect_title_bar(&v, 2.0), None);
        let v = BgraView { data: &[0; 16], width: 800, height: 600, stride: 3200 };
        assert_eq!(detect_title_bar(&v, 2.0), None);
    }
}
