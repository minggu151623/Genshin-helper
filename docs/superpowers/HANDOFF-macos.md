# Bàn giao: Genshin Helper trên macOS (PlayCover), bản 1

Cập nhật: 2026-12-30. File này dành cho session Claude Code (hoặc người) làm tiếp trên máy Mac.
Mọi thứ trước đó được làm trong một session cloud chạy Linux, không có máy Mac.

## Mục tiêu và phạm vi

Người dùng chơi **Genshin bản iOS qua PlayCover trên Mac**, thường ở **chế độ cửa sổ**, và muốn dùng
Genshin Helper như trên Windows. Người dùng đã chọn làm bản 1 trước và đã duyệt thiết kế.

- **Bản 1 (đang làm):** app đọc minimap, chấm vị trí trên bản đồ web HoYoLAB trong Chrome hoặc Brave
  đi theo nhân vật.
- **Bản 2 (chưa bắt đầu):** HUD, radar, thông báo nổi, phím tắt, âm thanh, icon trên thanh menu.

Bản 1 xong khi: mở app trên Mac thật, mở bản đồ lớn trong game một lần, chạy ngoài thế giới và chấm
trên web đi theo đúng; các bộ kiểm tra Windows và Linux vẫn đạt.

Tài liệu gốc:

- Thiết kế: `docs/superpowers/specs/2026-12-30-macos-playcover-v1-design.md`
- Kế hoạch 8 phần: `docs/superpowers/plans/2026-12-30-macos-playcover-v1.md` (các ô `[ ]` không được
  đánh dấu; trạng thái thật nằm ở file này)
- Hướng dẫn cài cho người dùng: `docs/macos.md`
- Quy tắc của dự án: `CLAUDE.md`

## Đang ở đâu

Nhánh `claude/bold-dirac-vcij5a`, chưa mở pull request, chưa gộp vào `main`. Code của cả 8 phần đã
viết và đã commit. Commit code cuối là `59914af`.

| Việc | Trạng thái |
| --- | --- |
| Test toàn workspace trên Linux | Đạt, 1012 test. Các test `#[ignore]` (cần dữ liệu riêng hoặc màn hình) không chạy |
| Clippy trên Linux và cho `aarch64-apple-darwin` | Đạt |
| `smoke_test.sh` với bản build Linux | Đạt. Nhánh riêng cho macOS trong script chưa từng chạy |
| Định vị trên ảnh bản đồ lớn thật của người dùng | Đúng vị trí, với bố cục di động |
| Rà soát độc lập cả nhánh | Xong, 4 điểm quan trọng đã sửa |
| GitHub Actions `macOS` (clippy, test, đóng gói) | [Lượt chạy](https://github.com/minggu151623/genshin-helper/actions/runs/52735625918) vẫn trong hàng chờ lúc viết file này |
| Test dành riêng cho macOS, `build_app.sh` | **Chưa từng chạy** |
| Chạy trên Mac thật với game | **Chưa từng thử** |
| Windows | Không chạy được ở session cloud. Chỉ đọc code thấy không đổi hành vi |

## Việc tiếp theo

1. Lấy nhánh về máy Mac:

   ```bash
   git clone -b claude/bold-dirac-vcij5a https://github.com/minggu151623/genshin-helper.git
   ```

2. Chạy clippy và test (lệnh ở dưới). Lần đầu chạy trên macOS nên có thể có test hỏng. Sửa mà không
   làm yếu test của Windows và Linux. Nghi ngờ trước nhất:
   `assert!(state.hotkey_mgr.start())` trong `gh-app/src/state.rs`, vì trên Mac hàm này trả `false`.
3. Build bằng `installer/macos/build_app.sh`, chạy `installer/macos/smoke_test.sh`.
4. Cài theo `docs/macos.md` rồi thử với game theo danh sách ở mục "Cần thử trên máy thật".
5. Mỗi lỗi tìm được: viết test tái hiện trước, rồi sửa.
6. Khi bản 1 chạy đúng, hỏi người dùng muốn gộp nhánh thế nào và có làm bản 2 không.

## Lệnh hay dùng

Cần Rust stable (tối thiểu 1.92), Xcode command line tools, Python 3 và `cargo-nextest`.

Thư mục build phải nằm ngoài `rust/target` (quy tắc của dự án):

```bash
export CARGO_TARGET_DIR="$HOME/Library/Caches/genshin-helper-cargo"
```

Clippy:

```bash
cargo clippy --manifest-path rust/Cargo.toml --workspace --exclude gh-win32 --exclude gh-linux --exclude gh-sim --all-targets -- -D warnings
```

Test. `/tmp` và `/var` trên macOS là symlink, mà app từ chối ghi qua symlink, nên phải đổi `TMPDIR`:

```bash
mkdir -p "$HOME/gh-test-tmp" && TMPDIR="$HOME/gh-test-tmp" cargo nextest run --manifest-path rust/Cargo.toml --no-fail-fast --workspace --exclude gh-win32 --exclude gh-linux --exclude gh-sim
```

Đóng gói, kết quả là `dist/macos/GenshinHelper-macOS-arm64.zip`:

```bash
installer/macos/build_app.sh
```

Chạy thử app đã đóng gói mà không cần game (thư mục dữ liệu phải trống và không nằm sau symlink):

```bash
mkdir -p "$HOME/gh-smoke" && installer/macos/smoke_test.sh dist/macos/GenshinHelper/GenshinHelper.app/Contents/MacOS/GenshinHelper "$HOME/gh-smoke"
```

Kiểm tra trước khi commit:

```bash
python3 scripts/audit_release.py --strict-ip
```

### Xem log khi chạy với game

App mở từ Finder không ghi log ra file. Mở bằng `open` để vừa có log vừa giữ đúng quyền Ghi màn hình
của app. Nếu chạy thẳng file trong `Contents/MacOS` từ Terminal, macOS sẽ tính quyền cho Terminal.

```bash
open --env RUST_LOG=debug --stdout "$HOME/gh.log" --stderr "$HOME/gh.log" /Applications/GenshinHelper.app
```

Trạng thái của app:

```bash
curl -s http://127.0.0.1:8765/status
```

App ký ad-hoc, nên sau mỗi lần build lại macOS có thể đòi cấp lại quyền dù công tắc vẫn bật. Xóa
quyền cũ rồi mở lại app:

```bash
tccutil reset ScreenCapture com.genshinhelper.app
```

## Bản đồ code

| Chỗ | Nhiệm vụ |
| --- | --- |
| `rust/crates/gh-macos/` | Phần riêng cho Mac. Cùng đường dẫn module với `gh-win32`; nơi dùng đặt bí danh `extern crate gh_macos as gh_win32` |
| `gh-macos/src/capture.rs` | Tìm cửa sổ game, đổi tọa độ, API chụp. Mọi `ScreenCapturer` dùng chung một luồng hình |
| `gh-macos/src/sck.rs` | Luồng ScreenCaptureKit cho đúng một cửa sổ |
| `gh-macos/src/{geometry,frame_crop,game_window,browser_hosts,app_text}.rs` | Logic thuần, test được trên mọi hệ điều hành |
| `gh-macos/src/{app_shell,permission}.rs` | Icon Dock, Cmd+Q, hộp thoại, quyền Ghi màn hình, chống App Nap |
| `gh-core/src/macos_procnet.rs`, `gh-macos/src/peer_auth.rs` | Biết chương trình nào đang gọi vào server nội bộ. Khi không chắc thì từ chối |
| `gh-core/src/ui_layout.rs` (`HudProfile::Mobile`) | HUD bản iOS bằng HUD PC nhân 1,25 |
| `gh-cv/src/zoom_slider.rs` | Nhận thanh zoom bản đồ của bản iOS |
| `gh-app/src/main.rs`, `tracking_loop.rs` | Khởi động trên Mac; vẫn theo dõi khi game không ở phía trước |
| `gh-host/src/main.rs` | Mở app qua `/usr/bin/open` khi bấm kết nối trong popup |
| `installer/macos/`, `.github/workflows/macos.yml` | Đóng gói và CI |

## Quyết định đã chọn và lý do

- **Nhận ra game bằng bundle ID** (`mihoyo`/`hoyoverse`/`cognosphere` kèm `genshin`/`yuanshen`), không
  bằng tiêu đề. Tiêu đề đổi theo ngôn ngữ, và macOS giấu tiêu đề khi chưa có quyền. Nếu PlayCover đổi
  bundle ID thì app sẽ không thấy game.
- **Thanh tiêu đề cao 28 pt.** App lấy mẫu dải ngang ở 28–38% chiều rộng, cần 3 hình liên tiếp cho cùng
  kết quả. Một khi đã loại trừ thì giữ nguyên cho đến khi cửa sổ đổi kích thước. Sai ở đây làm lệch
  vùng cắt minimap.
- **Hình có kích thước khác cửa sổ hiện tại thì bỏ**, để không cắt hình cũ bằng tọa độ mới.
- **App được mở qua `/usr/bin/open`.** Nếu Chrome mở trực tiếp, macOS sẽ hỏi quyền cho Chrome.
- **Cmd+Q trả lời "thoát sau"** rồi gửi `SIGINT` cho lõi. Trả lời "hủy" sẽ chặn cả đăng xuất và tắt máy.
- **HUD, radar, âm thanh bị ép tắt trong cấu hình trên Mac** (`mark_overlays_and_sound_unavailable`),
  để popup không báo sai là đang bật. Khi làm bản 2 phải gỡ chỗ này; người dùng cũ sẽ phải tự bật lại.
- **Không thêm chặn cập nhật riêng cho Mac**, vì code sẵn có đã tắt tự cập nhật trên mọi bản không phải
  Windows.
- **Smoke test chờ mã 200** khi một chương trình cùng tài khoản đọc `/internal/firefox_token`, và 403 khi
  yêu cầu đến từ trang web. Đó là quy tắc sẵn có của server; mã 200 còn chứng tỏ việc nhận diện tiến
  trình trên Mac hoạt động.

## Cần thử trên máy thật

- [ ] Lần mở đầu: "Vẫn mở", cấp quyền Ghi màn hình, mở lại app.
- [ ] Mở app ngay trong thư mục Tải về: app phải yêu cầu kéo vào Applications.
- [ ] Extension kết nối được; bấm kết nối trong popup khi app đang tắt thì app mở lên. macOS có thể chặn
      riêng `GenshinHelperHost` với file tải từ mạng.
- [ ] Mở bản đồ lớn, chạy bộ, dịch chuyển: chấm đi theo đúng.
- [ ] Chrome che một phần game, rồi che **toàn bộ**. Có thể macOS ngừng vẽ game khi bị che hết, làm chấm
      đứng im. Nếu vậy phải sửa cả câu trong `docs/macos.md`.
- [ ] Đổi kích thước cửa sổ, kéo sang màn hình khác.
- [ ] Toàn màn hình: PlayCover có thêm viền đen không? Nếu có thì vị trí minimap sẽ lệch.
- [ ] Thanh tiêu đề có đúng 28 pt trên phiên bản macOS đang dùng không.
- [ ] Tắt quyền Ghi màn hình khi app đang chạy: phải hiện hộp thoại.
- [ ] Chơi lâu: bộ nhớ không tăng mãi.
- [ ] Cmd+Q thoát trong vài giây; đăng xuất không bị app chặn.

## Lỗi nhỏ đã biết, chưa sửa

- Dừng chia sẻ màn hình từ thanh menu của macOS thì app tự chụp lại sau 1 giây.
- Nếu macOS không bao giờ trả lời yêu cầu danh sách cửa sổ, app không thử lại.
- Bấm chức năng chẩn đoán trong lúc kéo cửa sổ có thể làm lệch một lần cắt hình.
- Tối đa khoảng 350 ms sau khi đổi kích thước, hình còn bị co giãn theo cỡ cũ.

## Lưu ý

- Repo này **công khai**. Ảnh chụp game của người dùng có UID, nên không commit ảnh chụp, UID, cookie
  hay token HoYoLAB.
- Không gửi phím hay chuột vào game, không sửa file của game hay PlayCover.
- Windows và Linux không được đổi hành vi. Tính năng chưa có trên Mac phải báo là không hỗ trợ.
- Repo không theo chuẩn `rustfmt`: đừng chạy `cargo fmt` cho cả dự án.
- `CLAUDE.md` yêu cầu `gitnexus`. Session cloud không có công cụ này nên đã dùng `rg` để tìm nơi gọi.
- Người dùng muốn trao đổi bằng tiếng Việt, dễ hiểu, ít thuật ngữ.
