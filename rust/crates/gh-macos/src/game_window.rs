//! Which window is the game, and how a captured picture of it maps to screen pixels.

use crate::geometry::{PointRect, client_rect_px};
use gh_core::frame::RectI32;

/// The iOS game keeps its own bundle identifier under PlayCover (`com.miHoYo.GenshinImpact`,
/// `com.miHoYo.Yuanshen`). The title varies with the game's language, so any title will do.
pub fn is_game_window(title: &str, owner_bundle_id: &str) -> bool {
    let id = owner_bundle_id.to_ascii_lowercase();
    !title.trim().is_empty()
        && ["mihoyo", "hoyoverse", "cognosphere"].iter().any(|v| id.contains(v))
        && ["genshin", "yuanshen"].iter().any(|v| id.contains(v))
}

/// Where the game window is, in enough detail to find screen pixels in a picture of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GamePicture {
    pub window: PointRect,
    pub scale: f64,
    pub title_bar: bool,
}

impl GamePicture {
    /// Pixel size of a picture of the whole window.
    pub fn frame_size(&self) -> (usize, usize) {
        let whole = client_rect_px(self.window, self.scale, false);
        (whole.width.max(0) as usize, whole.height.max(0) as usize)
    }

    /// The game's own picture in screen pixels, without the title bar.
    pub fn client(&self) -> RectI32 {
        client_rect_px(self.window, self.scale, self.title_bar)
    }

    /// Where the screen `region` lies in a captured picture of `frame_size` pixels. `None` when the
    /// picture was taken at another window size, or the region is not fully inside the game.
    pub fn crop_for(&self, region: RectI32, frame_size: (usize, usize)) -> Option<RectI32> {
        let whole = client_rect_px(self.window, self.scale, false);
        let client = self.client();
        let inside = region.width > 0
            && region.height > 0
            && region.x >= client.x
            && region.y >= client.y
            && region.x + region.width <= client.x + client.width
            && region.y + region.height <= client.y + client.height;
        (inside && frame_size == self.frame_size())
            .then(|| RectI32 { x: region.x - whole.x, y: region.y - whole.y, ..region })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_is_known_by_its_app_not_only_its_title() {
        assert!(is_game_window("Genshin Impact", "com.miHoYo.GenshinImpact"));
        assert!(is_game_window("原神", "com.miHoYo.Yuanshen"));
        // A browser tab or a folder with the same title is not the game.
        for bundle in [
            "com.google.Chrome",
            "com.brave.Browser",
            "com.apple.Safari",
            "org.mozilla.firefox",
            "com.apple.finder",
            "io.playcover.PlayCover",
            "com.genshinhelper.app",
            "",
        ] {
            assert!(!is_game_window("Genshin Impact", bundle), "{bundle}");
        }
        // The game's untitled helper windows are not the picture.
        assert!(!is_game_window("", "com.miHoYo.GenshinImpact"));
    }

    const PICTURE: GamePicture = GamePicture {
        window: PointRect { x: 58.0, y: 33.0, w: 1382.0, h: 892.0 },
        scale: 2.0,
        title_bar: true,
    };

    fn rect(x: i32, y: i32, width: i32, height: i32) -> RectI32 {
        RectI32 { x, y, width, height }
    }

    #[test]
    fn screen_regions_map_into_the_captured_window() {
        assert_eq!(PICTURE.frame_size(), (2764, 1784));
        let client = PICTURE.client();
        assert_eq!(PICTURE.crop_for(client, (2764, 1784)), Some(rect(0, 56, 2764, 1728)));
        let minimap = rect(client.x + 100, client.y + 20, 300, 300);
        assert_eq!(PICTURE.crop_for(minimap, (2764, 1784)), Some(rect(100, 76, 300, 300)));
    }

    /// After a resize the last picture still has the old size: reading it with the new
    /// coordinates would crop the wrong place.
    #[test]
    fn a_picture_of_another_size_is_never_used() {
        let client = PICTURE.client();
        assert_eq!(PICTURE.crop_for(client, (2000, 1784)), None);
        assert_eq!(PICTURE.crop_for(client, (1382, 892)), None);
        let moved = GamePicture { scale: 1.0, ..PICTURE };
        assert_eq!(moved.crop_for(moved.client(), (2764, 1784)), None);
    }

    #[test]
    fn regions_outside_the_game_picture_are_refused() {
        let c = PICTURE.client();
        for r in [
            rect(c.x - 1, c.y, 10, 10),
            rect(c.x, c.y - 1, 10, 10),
            rect(c.x + c.width - 5, c.y, 10, 10),
            rect(c.x, c.y + c.height - 5, 10, 10),
            rect(c.x, c.y, 0, 10),
        ] {
            assert_eq!(PICTURE.crop_for(r, (2764, 1784)), None, "{r:?}");
        }
    }
}
