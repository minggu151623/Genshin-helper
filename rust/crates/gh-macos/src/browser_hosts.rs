//! Registers the app's native messaging host with the installed Chromium browsers.

use gh_core::PINNED_EXTENSION_ID;
use gh_core::atomic_io::{create_dir_all_no_reparse, write_bytes_atomic};
use std::io;
use std::path::{Path, PathBuf};

pub const HOST_NAME: &str = "com.genshinhelper.host";
/// Profile folders under `~/Library/Application Support`; each exists once the browser has run.
const BROWSERS: [&str; 2] = ["Google/Chrome", "BraveSoftware/Brave-Browser"];

/// Writes the native messaging manifest of `host_exe` for every installed browser and returns the
/// files that changed. Every browser is tried; the first error, if any, is returned at the end.
pub fn register(home: &Path, host_exe: &Path) -> io::Result<Vec<PathBuf>> {
    let host_path = host_exe
        .to_str()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "host path is not UTF-8"))?;
    let manifest = serde_json::json!({
        "name": HOST_NAME,
        "description": "Genshin Helper Native Messaging Host",
        "path": host_path,
        "type": "stdio",
        "allowed_origins": [format!("chrome-extension://{PINNED_EXTENSION_ID}/")],
    });
    let text = format!("{manifest:#}\n");
    let mut written = Vec::new();
    let mut first_error = None;
    for browser in BROWSERS {
        let profile = home.join("Library/Application Support").join(browser);
        if !profile.is_dir() {
            continue;
        }
        let dir = profile.join("NativeMessagingHosts");
        let file = dir.join(format!("{HOST_NAME}.json"));
        if std::fs::read(&file).is_ok_and(|old| old == text.as_bytes()) {
            continue;
        }
        match create_dir_all_no_reparse(&dir).and_then(|()| write_bytes_atomic(&file, text.as_bytes())) {
            Ok(()) => written.push(file),
            Err(e) => first_error = first_error.or(Some(io::Error::other(e.to_string()))),
        }
    }
    first_error.map_or(Ok(written), Err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    const HOST: &str = "/Applications/GenshinHelper.app/Contents/MacOS/GenshinHelperHost";

    struct Home(PathBuf);
    impl Home {
        fn new(browsers: &[&str]) -> Self {
            static SEQ: AtomicU32 = AtomicU32::new(0);
            let seq = SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("gh_browser_hosts_{}_{seq}", std::process::id()));
            for b in browsers {
                std::fs::create_dir_all(dir.join("Library/Application Support").join(b)).unwrap();
            }
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn manifest(&self, browser: &str) -> PathBuf {
            self.0
                .join("Library/Application Support")
                .join(browser)
                .join("NativeMessagingHosts/com.genshinhelper.host.json")
        }
    }
    impl Drop for Home {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn registers_only_installed_browsers() {
        let home = Home::new(&["Google/Chrome"]);
        let written = register(&home.0, Path::new(HOST)).unwrap();
        assert_eq!(written, [home.manifest("Google/Chrome")]);
        assert!(!home.0.join("Library/Application Support/BraveSoftware").exists());
        let v: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&written[0]).unwrap()).unwrap();
        assert_eq!(v["name"], "com.genshinhelper.host");
        assert_eq!(v["path"], HOST);
        assert_eq!(v["type"], "stdio");
        assert_eq!(
            v["allowed_origins"],
            serde_json::json!(["chrome-extension://nfkijdoblmphmdljfogooajhbldkeojh/"])
        );
    }

    #[test]
    fn registers_chrome_and_brave() {
        let home = Home::new(&["Google/Chrome", "BraveSoftware/Brave-Browser"]);
        let written = register(&home.0, Path::new(HOST)).unwrap();
        assert_eq!(
            written,
            [home.manifest("Google/Chrome"), home.manifest("BraveSoftware/Brave-Browser")]
        );
    }

    #[test]
    fn rewrites_only_when_the_app_moved() {
        let home = Home::new(&["Google/Chrome"]);
        register(&home.0, Path::new(HOST)).unwrap();
        assert!(register(&home.0, Path::new(HOST)).unwrap().is_empty());
        let moved = "/Users/a/Applications/GenshinHelper.app/Contents/MacOS/GenshinHelperHost";
        assert_eq!(register(&home.0, Path::new(moved)).unwrap().len(), 1);
        let text = std::fs::read_to_string(home.manifest("Google/Chrome")).unwrap();
        assert!(text.contains(moved));
    }

    #[test]
    fn no_browser_means_nothing_is_created() {
        let home = Home::new(&[]);
        assert!(register(&home.0, Path::new(HOST)).unwrap().is_empty());
        assert!(!home.0.join("Library").exists());
    }

    /// One browser that cannot be written must not stop the others.
    #[test]
    fn one_failing_browser_does_not_block_the_next() {
        let home = Home::new(&["Google/Chrome", "BraveSoftware/Brave-Browser"]);
        // A file where Chrome's host folder belongs.
        std::fs::write(
            home.0.join("Library/Application Support/Google/Chrome/NativeMessagingHosts"),
            "x",
        )
        .unwrap();
        assert!(register(&home.0, Path::new(HOST)).is_err());
        assert!(home.manifest("BraveSoftware/Brave-Browser").is_file());
    }
}
