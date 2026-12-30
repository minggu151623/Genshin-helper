# macOS (PlayCover) bản 1: kế hoạch triển khai

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `GenshinHelper.app` trên Mac chip Apple theo dõi Genshin iOS chạy qua PlayCover và hiện vị trí trực tiếp trên bản đồ HoYoLAB.

**Architecture:** Crate mới `gh-macos` có cùng đường dẫn module với `gh-win32`, được gắn bí danh như `gh-linux`. HUD di động là HUD bản PC phóng 1,25 lần, nên bố cục được tính trên khung hình ảo lớn hơn 1,25 lần. Luồng chính chạy `NSApplication`, phần lõi hiện có chạy ở luồng riêng.

**Tech Stack:** Rust 2024, `objc2` 0.6, `objc2-app-kit` / `objc2-foundation` / `objc2-screen-capture-kit` / `objc2-core-*` 0.3, `block2` 0.6, `dispatch2` 0.3, `libc` 0.2, GitHub Actions `macos-15`.

**Spec:** `docs/superpowers/specs/2026-12-30-macos-playcover-v1-design.md`

## Global Constraints

- Chỉ `aarch64-apple-darwin`, macOS 14.0 trở lên.
- Windows và Linux không đổi hành vi. Thư viện mới chỉ khai báo cho macOS.
- `extension/**` không được sửa.
- Không gửi phím hay chuột vào game; không sửa file của game hay PlayCover.
- Tính năng chưa có phải báo "không hỗ trợ", không báo thành công.
- Repo công khai: không commit ảnh chụp hay UID của người dùng.
- Tên file native host: `com.genshinhelper.host.json`; ID extension: `nfkijdoblmphmdljfogooajhbldkeojh`.
- Trước mỗi commit: `python3 scripts/audit_release.py --strict-ip` và `git status -s`; stage theo từng đường dẫn. Trước khi sửa một symbol, tìm mọi nơi dùng bằng `rg` (GitNexus không có trong môi trường này).

**Lệnh kiểm tra dùng chung** (chạy được trên Linux nhờ `ziglang` làm trình biên dịch C):

- `MACCHECK`: `CC_aarch64_apple_darwin=<zigcc> cargo clippy --target aarch64-apple-darwin -p gh-macos -p gh-hud -p gh-net -p gh-host -p gh-app --all-targets -- -D warnings`
- `LINUXTEST`: `cargo test -p <crate>` cho từng crate bị đụng tới.

## Review Focus

1. **App bị App Nap:** app không có cửa sổ sẽ bị macOS làm chậm khi chạy nền; vị trí vẫn phải cập nhật đều (Task 6).
2. **Mở app thẳng từ thư mục Tải về:** macOS chạy app ở đường dẫn tạm, làm đăng ký trình duyệt trỏ sai. App phải yêu cầu chuyển vào Applications và không ghi file đăng ký (Task 6, 7).
3. **Đổi kích thước cửa sổ hoặc kéo sang màn hình khác khi đang theo dõi:** không được cắt khung hình cũ bằng tọa độ mới (Task 4).
4. **Màn hình tải của game trắng hoặc đen đồng nhất:** không được làm app đoán sai có hay không có thanh tiêu đề (Task 3).
5. **Quyền Ghi màn hình bị thu hồi khi đang chạy:** app phải báo cho người dùng, không treo hay im lặng (Task 6).

## Bản đồ file

| File | Nhiệm vụ |
|---|---|
| `rust/crates/gh-core/src/ui_layout.rs` | `HudProfile`, hằng số 1,25 |
| `rust/crates/gh-cv/src/zoom_slider.rs` | nhận cột thanh zoom di động |
| `rust/crates/gh-app/src/tracking_loop.rs`, `diagnostics.rs` | dùng khung hình ảo cho HUD; theo dõi khi game mất tiêu điểm |
| `rust/crates/gh-core/src/macos_procnet.rs` | tìm PID sở hữu kết nối nội bộ |
| `rust/crates/gh-core/src/paths.rs` | thư mục dữ liệu trên Mac |
| `rust/crates/gh-macos/src/geometry.rs`, `frame_crop.rs`, `browser_hosts.rs` | logic thuần, biên dịch và test được trên mọi hệ |
| `rust/crates/gh-macos/src/capture.rs`, `sck.rs`, `permission.rs`, `app_shell.rs`, `peer_auth.rs`, `locale.rs`, `runtime.rs` | gọi API của Apple |
| `rust/crates/gh-macos/src/{audio,hotkey,hotkey_conflicts,gamepad,tray,switcher,win_ocr,wgc_hdr,wish_cache,game_settings}.rs` | bản "không hỗ trợ", đúng chữ ký của `gh-linux` |
| `rust/crates/gh-hud/src/null_presenter.rs` | HUD không vẽ ra màn hình |
| `installer/macos/{Info.plist,build_app.sh}`, `.github/workflows/macos.yml`, `docs/macos.md` | đóng gói, CI, hướng dẫn |

---

### Task 1: Bố cục HUD di động

**Files:** Modify `gh-core/src/ui_layout.rs`, `gh-cv/src/zoom_slider.rs`, `gh-app/src/tracking_loop.rs`, `gh-app/src/diagnostics.rs`. Test: module `tests` của các file này và `gh-cv/src/minimap_tracker.rs`.

**Interfaces, Produces:**

```rust
pub const MOBILE_HUD_SCALE: f64 = 1.25;
pub enum HudProfile { Standard, Mobile }          // Copy, Eq, Debug
impl HudProfile {
    pub const fn native() -> Self;                // Mobile trên macOS, còn lại Standard
    pub fn layout_dims(self, w: u32, h: u32) -> (u32, u32); // làm tròn w*1.25, h*1.25
}
// gh-cv, riêng tư:
fn hud_scale_for_track(profile: HudProfile, x_track: f64, ccoeff: f64, w: usize, h: usize) -> f64;
```

- [ ] **Step 1: Viết test thất bại**

```rust
#[test] fn mobile_profile_matches_measured_ios_minimap() {
    let (w, h) = HudProfile::Mobile.layout_dims(1828, 1142);
    let r = compute_ui_layout(w, h, false).unwrap().minimap_rect;
    assert_eq!((r.x, r.y, r.width, r.height), (70, 18, 259, 259));
}
#[test] fn standard_profile_keeps_dims() {
    assert_eq!(HudProfile::Standard.layout_dims(1920, 1080), (1920, 1080));
}
// zoom_slider.rs
#[test] fn track_scale_per_profile() {
    let f = hud_scale_for_track;
    assert_eq!(f(HudProfile::Mobile, 56.0, 0.83, 1828, 1142), MOBILE_HUD_SCALE);
    assert_eq!(f(HudProfile::Mobile, 45.3, 0.83, 1828, 1142), 1.0);
    assert_eq!(f(HudProfile::Standard, 56.0, 0.83, 1828, 1142), 1.0);
    assert_eq!(f(HudProfile::Standard, 143.3 * 0.75, 0.83, 1920, 1080), GAMEPAD_HUD_SCALE);
}
```

- [ ] **Step 2:** `cargo test -p gh-core mobile_profile` và `cargo test -p gh-cv track_scale`. Kỳ vọng: lỗi biên dịch vì chưa có `HudProfile`.
- [ ] **Step 3:** Cài đặt. Cột di động ở `79.375` (@1440p), sai số `4.0`, `ccoeff >= 0.50`. `ZoomSliderResult::hud_scale` và `detect_in_roi` truyền `HudProfile::native()`.
- [ ] **Step 4:** Trong `tracking_loop.rs`, truyền `HudProfile::native().layout_dims(cw, ch)` cho `minimap_capture_rect_active`, `paimon_badge_visible`, `step_from_hud` và `tracker_hud_capture_size`; giới hạn vùng chụp HUD trong `(cw, ch)` thật. Vị trí thanh zoom, khung chat và bản đồ lớn vẫn dùng `cw, ch`. Làm tương tự cho các chỗ `diagnostics.rs` lấy `minimap_rect`.
- [ ] **Step 5:** Thêm test `tracker_follows_mobile_hud` trong `minimap_tracker.rs`: dựng HUD tổng hợp bằng helper sẵn có của file ở kích thước ảo của khung 1920x1080, dịch nền theo từng bước đã biết, và kiểm tra vị trí cuối lệch không quá sai số mà test tương đương của bản PC đang dùng.
- [ ] **Step 6:** `cargo test -p gh-core -p gh-cv -p gh-app`. Kỳ vọng: đạt, không test cũ nào phải sửa.
- [ ] **Step 7:** Kiểm tra trên hai ảnh thật (chỉ ở máy này): tạm đổi `native()` thành `Mobile`, chạy định vị bản đồ lớn. Kỳ vọng map 2, cách (-1035,1; 2977,3) không quá 2 đơn vị. Hoàn lại thay đổi tạm.
- [ ] **Step 8:** Commit `feat(cv): add the mobile HUD profile (desktop HUD x1.25)`.

### Task 2: Khung crate `gh-macos`, cả app biên dịch được cho Mac

**Files:** Create `gh-macos/Cargo.toml`, `gh-macos/src/lib.rs`, các file "không hỗ trợ" ở bản đồ file, `gh-hud/src/null_presenter.rs`. Modify `rust/Cargo.toml`, `gh-hud/{Cargo.toml,src/lib.rs}`, `gh-app/{Cargo.toml,src/lib.rs,src/app_main.rs}`, `gh-core/src/paths.rs`.

**Interfaces, Produces:** mọi mục công khai mà `gh-app` và `gh-hud` đang dùng qua `gh_win32::…`, cùng chữ ký với `gh-linux`. `extern crate gh_macos as gh_win32;` trong hai crate đó. `null_presenter` có cùng API với `wayland_presenter::{FrameRef, Presenter}`, và `Presenter::connect` trả về `None`.

- [ ] **Step 1: Viết test thất bại** trong `paths.rs` (`#[cfg(target_os = "macos")]`): với `home = /Users/a`, `data_dir == /Users/a/Library/Application Support/GenshinHelper/data`; config và cache cũng nằm dưới `GenshinHelper`.
- [ ] **Step 2: Viết test trong `gh-macos`** (chỉ macOS): `UnifiedHotkeyManager::start()`, `SystemTrayApp::start()` trả `false`; `WindowsOcrService::try_new()` trả `Err`; `launch_genshin_borderless(..).ok == false`; `GamepadManager::start_recording` trả `Err`.
- [ ] **Step 3:** Cài đặt. Module thuần (`geometry`, `frame_crop`, `browser_hosts`) không gắn `cfg`; phần còn lại gắn `cfg(target_os = "macos")`. `audio` không phát tiếng. `open_shell_target` và việc mở liên kết của updater dùng `/usr/bin/open`. `locale` lấy từ `NSLocale::preferredLanguages`.
- [ ] **Step 4:** Chạy `MACCHECK`. Kỳ vọng: không lỗi, không cảnh báo.
- [ ] **Step 5:** `cargo clippy --workspace --all-targets -- -D warnings` trên Linux. Kỳ vọng: đạt.
- [ ] **Step 6:** Commit `feat(macos): add the gh-macos platform crate`.

### Task 3: Tọa độ, thanh tiêu đề, cắt khung hình

**Files:** Create `gh-macos/src/geometry.rs`, `gh-macos/src/frame_crop.rs`.

**Interfaces, Produces:**

```rust
pub const TITLE_BAR_PT: f64 = 28.0;
pub struct PointRect { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }
pub fn client_rect_px(win: PointRect, scale: f64, title_bar: bool) -> RectI32;
pub struct BgraView<'a> { pub data: &'a [u8], pub width: usize, pub height: usize, pub stride: usize }
/// None = chưa đủ căn cứ, giữ kết quả trước.
pub fn detect_title_bar(frame: &BgraView<'_>, scale: f64) -> Option<bool>;
pub fn crop_into(src: &BgraView<'_>, rect: RectI32, format: PixelFormat, dst: &mut FrameBuf) -> bool;
```

- [ ] **Step 1: Viết test thất bại**

```rust
assert_eq!(client_rect_px(PointRect{x:58.,y:33.,w:1382.,h:892.}, 2.0, true),  RectI32{x:116,y:122,width:2764,height:1728});
assert_eq!(client_rect_px(PointRect{x:0.,y:0.,w:1512.,h:982.}, 2.0, false),   RectI32{x:0,y:0,width:3024,height:1964});
```

  Với `detect_title_bar`: dải trên xám đồng nhất và nội dung bên dưới khác màu trả `Some(true)`; nội dung game tràn lên mép trên trả `Some(false)`; cả khung một màu (trắng hoặc đen) trả `None`. Với `crop_into`: cắt đúng khi `stride > width*4`, ra đúng `Bgr8` và `Bgra8` (alpha 255), trả `false` và không đổi `dst` khi vùng cắt vượt khung hoặc rỗng.
- [ ] **Step 2:** `cargo test -p gh-macos`. Kỳ vọng: thất bại.
- [ ] **Step 3:** Cài đặt. Lấy mẫu dải 4..24 pt, từ 35% đến 45% chiều ngang (tránh nút và chữ tiêu đề); "đồng nhất" là chênh lệch mỗi kênh không quá 6.
- [ ] **Step 4:** Chạy lại. Kỳ vọng: đạt. Commit `feat(macos): window geometry and frame cropping`.

### Task 4: Chụp cửa sổ game bằng ScreenCaptureKit

**Files:** Create `gh-macos/src/sck.rs`; Modify `gh-macos/src/capture.rs`.

**Interfaces:** Consumes Task 3. Produces `WindowFinder` và `ScreenCapturer` cùng chữ ký với `gh-linux::capture`; thêm `WindowFinder::is_window_capturable(hwnd: isize) -> bool` và hàm thuần `is_game_window(title: &str, owner_bundle_id: &str, titles: &[&str]) -> bool`.

- [ ] **Step 1: Viết test thất bại** cho `is_game_window`: ("Genshin Impact", "com.miHoYo.GenshinImpact") đúng; ("原神", "com.miHoYo.Yuanshen") đúng; ("Genshin Impact", "com.google.Chrome") sai; cùng tiêu đề với `com.brave.Browser`, `com.apple.Safari`, `org.mozilla.firefox` đều sai; ("", "com.miHoYo.GenshinImpact") sai.
- [ ] **Step 2: Viết test thất bại** cho kho khung hình: khung 100x100 kèm vùng cửa sổ A; đọc bằng tọa độ của vùng B (đã đổi kích thước) trả `false`.
- [ ] **Step 3:** Cài đặt. Một `SCStream` cho mỗi cửa sổ (`desktopIndependentWindow`), BGRA, không con trỏ, không bóng, tối đa 30 hình/giây, kích thước ra bằng điểm nhân hệ số màn hình. Giữ khung hoàn chỉnh mới nhất cùng vùng cửa sổ lúc chụp; bỏ khung không có ảnh. Đổi kích thước hay hệ số thì cập nhật cấu hình và bỏ khung cũ. Luồng dừng vì lỗi thì lần chụp sau tạo lại, cách nhau ít nhất 1 giây. `capture_window_client_outcome` trả `WarmingUp` khi chưa có khung đầu.
- [ ] **Step 4:** `is_window_foreground` so PID của app đang ở trước với PID sở hữu cửa sổ. Kích thước tối thiểu 1000x600 pixel như Linux.
- [ ] **Step 5:** `cargo test -p gh-macos` và `MACCHECK`. Kỳ vọng: đạt. Commit `feat(macos): capture the game window with ScreenCaptureKit`.

### Task 5: Kiểm tra danh tính tiến trình nội bộ

**Files:** Create `gh-core/src/macos_procnet.rs`; Modify `gh-core/{Cargo.toml,src/lib.rs}`, `gh-net/src/sync_server.rs`, `gh-host/src/main.rs`, `gh-macos/src/peer_auth.rs`.

**Interfaces, Produces:** cùng tên và nghĩa với `linux_procnet`: `loopback_listener_pid(port: u16) -> Option<u32>`, `resolve_loopback_peer_pid(peer: SocketAddr, server_port: u16) -> Option<u32>`; thêm `process_exe_path(pid: u32) -> Option<PathBuf>`.

- [ ] **Step 1: Viết test thất bại** (macOS, dùng socket thật): mở `TcpListener` ở cổng ngẫu nhiên thì `loopback_listener_pid` trả PID của mình; kết nối vào đó thì `resolve_loopback_peer_pid(client.local_addr(), port)` trả PID của mình; cổng không ai mở trả `None`; cổng đúng nhưng địa chỉ client bịa trả `None`.
- [ ] **Step 2: Viết test thất bại** trong `gh-host`: trên macOS, tiến trình lắng nghe không phải `GenshinHelper` thì `verify_local_listener_peer` trả `false`.
- [ ] **Step 3:** Cài đặt bằng `libc::{proc_listpids, proc_pidinfo, proc_pidfdinfo, proc_pidpath}`; tự khai báo `socket_fdinfo` dạng `repr(C)` theo `sys/proc_info.h`. Chỉ xét tiến trình cùng uid. Mọi lỗi trả `None`, tức là từ chối.
- [ ] **Step 4:** Thu hẹp nhánh "hệ khác" luôn trả `true` trong `gh-host` để macOS không còn đi vào đó.
- [ ] **Step 5:** `MACCHECK` và `cargo test -p gh-core -p gh-host -p gh-net` trên Linux. Kỳ vọng: đạt. Test macOS chạy ở Task 8. Commit `feat(macos): verify loopback peers with libproc`.

### Task 6: Vòng đời app, quyền, chạy nền

**Files:** Create `gh-macos/src/{app_shell.rs,permission.rs}`; Modify `gh-app/src/{main.rs,tracking_loop.rs,updater.rs}`.

**Interfaces, Produces:**

```rust
pub fn app_shell::run(start_core: impl FnOnce() + Send + 'static) -> !;
pub fn app_shell::is_translocated(exe: &Path) -> bool;   // đường dẫn có thành phần "AppTranslocation"
pub enum Access { Granted, Missing }
pub fn permission::screen_capture_access() -> Access;
```

- [ ] **Step 1: Viết test thất bại**: `is_translocated` đúng với `/private/var/folders/x/T/AppTranslocation/UUID/d/GenshinHelper.app/Contents/MacOS/GenshinHelper`, sai với `/Applications/GenshinHelper.app/Contents/MacOS/GenshinHelper`. Trên macOS, updater không tải bộ cài dù `auto_update_mode = "auto_download"`.
- [ ] **Step 2:** Cài đặt `app_shell`. Thứ tự: kiểm tra đường dẫn tạm, kiểm tra quyền, rồi chạy lõi ở luồng riêng. Cmd+Q gửi `SIGINT` cho chính tiến trình (đường tắt máy sẵn có) và trả "hủy" cho AppKit; lõi tự thoát, watchdog sẵn có giới hạn 8 giây. Giữ một `NSProcessInfo` activity (`userInitiated`) suốt thời gian chạy để không bị App Nap.
- [ ] **Step 3:** Hộp thoại, tiếng Việt khi hệ thống dùng tiếng Việt, còn lại tiếng Anh:
  - Thiếu quyền: "Genshin Helper cần quyền Ghi màn hình để đọc minimap. Hãy bật GenshinHelper trong Cài đặt, rồi mở lại app." Nút: "Mở Cài đặt", "Thoát". Nút đầu mở `x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture`.
  - Đường dẫn tạm: "Hãy kéo GenshinHelper vào thư mục Applications rồi mở lại." Nút: "Thoát".
  - Quyền mất khi đang chạy: kiểm tra mỗi 10 giây khi việc chụp thất bại, hiện hộp thoại thiếu quyền đúng một lần.
- [ ] **Step 4:** `main.rs`: trên macOS đi qua `app_shell::run`, trừ khi có `--sync-data`, `--no-tray`, hoặc `GH_DESKTOP_SANDBOX=1` (CI và dòng lệnh), khi đó chạy lõi trực tiếp.
- [ ] **Step 5:** `tracking_loop.rs`, chỉ macOS: coi game là đang ở trước nếu `is_window_foreground(hwnd) || is_window_capturable(hwnd)`, để bấm vào Chrome không ngắt theo dõi. Windows và Linux giữ nguyên biểu thức.
- [ ] **Step 6:** `MACCHECK`; `cargo test -p gh-app` trên Linux. Kỳ vọng: đạt. Commit `feat(macos): app lifecycle, screen recording permission, background tracking`.

### Task 7: Đăng ký với Chrome và Brave

**Files:** Create `gh-macos/src/browser_hosts.rs`; Modify `gh-macos/src/app_shell.rs`.

**Interfaces, Produces:** `pub fn register(home: &Path, host_exe: &Path) -> std::io::Result<Vec<PathBuf>>`, trả về các file đã ghi.

- [ ] **Step 1: Viết test thất bại** với thư mục tạm:
  - Có `Library/Application Support/Google/Chrome`, không có Brave: chỉ ghi `…/Google/Chrome/NativeMessagingHosts/com.genshinhelper.host.json`; `path` là đường dẫn tuyệt đối của host, `type` là `stdio`, `allowed_origins == ["chrome-extension://nfkijdoblmphmdljfogooajhbldkeojh/"]`.
  - Có `Library/Application Support/BraveSoftware/Brave-Browser`: ghi file tương ứng.
  - Chạy lần hai không đổi gì: trả danh sách rỗng. `host_exe` đổi chỗ: ghi lại.
  - Không có trình duyệt nào: danh sách rỗng, không tạo thư mục.
- [ ] **Step 2:** Cài đặt; lấy ID từ `gh_core::PINNED_EXTENSION_ID`, ghi kiểu nguyên tử. `app_shell` gọi trước khi chạy lõi; lỗi chỉ ghi log. Không gọi khi `is_translocated`.
- [ ] **Step 3:** `cargo test -p gh-macos`, `MACCHECK`. Kỳ vọng: đạt. Commit `feat(macos): register the native host with Chrome and Brave`.

### Task 8: Đóng gói, CI, tài liệu

**Files:** Create `installer/macos/Info.plist`, `installer/macos/build_app.sh`, `.github/workflows/macos.yml`, `docs/macos.md`; Modify `README.md`, `README.vi.md`, `THIRD_PARTY_NOTICES.md`, `CLAUDE.md` (nêu `gh-macos` là phần thử nghiệm).

- [ ] **Step 1:** `build_app.sh`: build `gh-app` và `gh-host` bản release, dựng `GenshinHelper.app` (`Contents/MacOS/{GenshinHelper,GenshinHelperHost}`, icon từ `assets/icons/app_compass_origin.png` bằng `sips` và `iconutil`, `LSMinimumSystemVersion` 14.0, `CFBundleIdentifier` `com.genshinhelper.app`, phiên bản lấy từ `rust/Cargo.toml`), ký ad-hoc, kiểm tra bằng `codesign --verify --deep --strict`, nén bằng `ditto` thành `GenshinHelper-macOS-arm64.zip`.
- [ ] **Step 2:** `macos.yml`, chạy khi push vào nhánh này hoặc `main` và khi bấm tay; `permissions: contents: read`; action ghim theo SHA như `ci.yml`. Ba job song song: clippy; test (`--workspace --exclude gh-win32 --exclude gh-linux --exclude gh-sim`); build và xuất zip.
- [ ] **Step 3:** Kiểm tra nhanh trong job build, trên app đã đóng gói: `--sync-data` thoát 0 và có `multimap_v4.json`; chạy với `GH_DESKTOP_SANDBOX=1 --no-tray`, `/status` trả đúng phiên bản trong 60 giây; `curl` tới `/internal/firefox_token` bị từ chối; `SIGINT` làm app thoát trong 10 giây.
- [ ] **Step 4:** `docs/macos.md`, tiếng Việt và tiếng Anh: cài đặt, "Vẫn mở", cấp quyền và cấp lại sau cập nhật, cài extension, danh sách nút popup chưa có tác dụng, xử lý lỗi thường gặp.
- [ ] **Step 5:** `python3 scripts/collect_licenses.py --cargo-manifest rust/Cargo.toml --target aarch64-apple-darwin --strict`, `python3 scripts/audit_release.py --strict-ip`. Kỳ vọng: đạt.
- [ ] **Step 6:** Commit, push. Người dùng bật Actions cho fork (tab Actions, "I understand my workflows, go ahead and enable them"). Kỳ vọng: ba job đều xanh; sửa đến khi xanh.
- [ ] **Step 7:** Người dùng thử trên Mac theo mục "Người dùng thử trên máy thật" của spec. Mỗi lỗi báo về thành một test trước khi sửa.
