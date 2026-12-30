//! Decisions and wording of the app's own dialogs.

use std::path::Path;

/// macOS runs a freshly downloaded app from a temporary read-only copy until it is moved. The
/// browser registration would point into that copy and break at the next start.
pub fn is_translocated(exe: &Path) -> bool {
    exe.components().any(|c| c.as_os_str() == "AppTranslocation")
}

pub struct Texts {
    pub permission: &'static str,
    pub open_settings: &'static str,
    pub quit: &'static str,
    pub move_app: &'static str,
    pub browser_failed: &'static str,
}

impl Texts {
    /// `tag` is the system language, such as `vi-VN`.
    pub fn for_language(tag: &str) -> Self {
        if tag.split(['-', '_']).next() == Some("vi") {
            Self {
                permission: "Genshin Helper cần quyền Ghi màn hình để đọc minimap. Hãy bật GenshinHelper trong Cài đặt, rồi mở lại app.",
                open_settings: "Mở Cài đặt",
                quit: "Thoát",
                move_app: "Hãy kéo GenshinHelper vào thư mục Applications rồi mở lại.",
                browser_failed: "Không đăng ký được với trình duyệt, nên tiện ích trên Chrome hoặc Brave có thể không kết nối được với app.",
            }
        } else {
            Self {
                permission: "Genshin Helper needs the Screen Recording permission to read the minimap. Turn on GenshinHelper in Settings, then open the app again.",
                open_settings: "Open Settings",
                quit: "Quit",
                move_app: "Move GenshinHelper to the Applications folder, then open it again.",
                browser_failed: "The app could not register with the browser, so the Chrome or Brave extension may not be able to connect to it.",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_the_temporary_copy_macos_runs_from_downloads() {
        assert!(is_translocated(Path::new(
            "/private/var/folders/x/T/AppTranslocation/UUID/d/GenshinHelper.app/Contents/MacOS/GenshinHelper"
        )));
        assert!(!is_translocated(Path::new(
            "/Applications/GenshinHelper.app/Contents/MacOS/GenshinHelper"
        )));
        assert!(!is_translocated(Path::new("/Users/a/AppTranslocation notes/GenshinHelper")));
    }

    #[test]
    fn dialogs_follow_the_system_language() {
        assert!(Texts::for_language("vi-VN").permission.contains("quyền Ghi màn hình"));
        assert!(Texts::for_language("vi").quit.contains("Thoát"));
        for other in ["en-US", "ja-JP", "", "vie"] {
            assert!(Texts::for_language(other).permission.contains("Screen Recording"), "{other}");
        }
    }
}
