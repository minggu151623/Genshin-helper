# Genshin Helper trên macOS / on macOS

[Tiếng Việt](#tiếng-việt) | [English](#english)

## Tiếng Việt

> **Bản thử nghiệm.** Dành cho Genshin bản iOS chạy bằng PlayCover trên máy Mac chip Apple.

### Bản này làm được gì

- Theo dõi vị trí và hướng nhân vật từ minimap, hiện trên bản đồ HoYoLAB trong Chrome hoặc Brave.
- Đồng bộ khi bạn mở bản đồ lớn trong game.
- Vẫn theo dõi khi trình duyệt che game hoặc đang ở phía trước.

App chỉ đọc hình cửa sổ game. App không gửi phím hay chuột vào game, không sửa file của game hay
PlayCover.

**Chưa có trên macOS:** HUD và radar vẽ trên game, dẫn đường vẽ trên bản đồ trong game, phím tắt,
tay cầm, âm thanh, biểu tượng trên thanh menu, lấy link lịch sử ước nguyện, tự cập nhật. Các nút của
những phần này vẫn hiện trong popup, nhưng bấm vào không có tác dụng hoặc tự tắt lại.

### Cần có

- Máy Mac chip Apple (M1 trở lên), macOS 14 trở lên.
- Genshin cài qua PlayCover. Cửa sổ game cần rộng ít nhất 1000 × 600 điểm ảnh thật.
- Google Chrome hoặc Brave, đã mở ít nhất một lần.

### Cài đặt

1. Giải nén `GenshinHelper-macOS-arm64.zip`. Kéo **GenshinHelper** (app) vào thư mục
   **Applications**. Để thư mục `extension` ở nơi cố định, ví dụ `Documents/GenshinHelper`.
2. Mở app. Vì app không có chữ ký của Apple, macOS sẽ chặn lần đầu. Vào **Cài đặt hệ thống >
   Quyền riêng tư & Bảo mật**, kéo xuống dưới, bấm **Vẫn mở**.
3. App hỏi quyền Ghi màn hình. Bấm **Mở Cài đặt**, bật **GenshinHelper**, rồi mở lại app.
   Lần chạy đầu app tải dữ liệu bản đồ, thường dưới một phút. Trong lúc đó popup báo chưa kết nối.
4. Trong Chrome hoặc Brave, mở `chrome://extensions`, bật **Developer mode**, bấm **Load unpacked**
   và chọn thư mục `extension` ở bước 1. Bấm biểu tượng ghim để giữ extension trên thanh công cụ.
5. Mở bản đồ tương tác HoYoLAB. Trong game, mở bản đồ lớn một lần rồi đóng lại. Khi bạn chạy ngoài
   thế giới, chấm vị trí trên web sẽ đi theo.

Từ lần sau chỉ cần mở app, game và trang bản đồ. Thoát app bằng **Cmd+Q**.

### Khi cập nhật

Thay app trong Applications và thư mục `extension` bằng bản mới. macOS coi mỗi bản là một app khác
nên cần cấp lại quyền: trong mục **Ghi màn hình**, chọn GenshinHelper, bấm **−** để xóa, mở app rồi
bật lại quyền.

### Lỗi thường gặp

| Hiện tượng | Cách xử lý |
| --- | --- |
| Đã bật quyền nhưng app vẫn hỏi | Xóa GenshinHelper khỏi danh sách bằng nút **−**, mở lại app rồi bật quyền |
| App báo kéo vào Applications | Kéo app vào thư mục Applications rồi mở từ đó |
| Popup báo chưa kết nối | Mở app trước, rồi tải lại trang bản đồ. Nếu mới cài trình duyệt sau app, mở lại app |
| Chấm không chạy | Mở bản đồ lớn trong game một lần. Đừng thu nhỏ (minimize) cửa sổ game |
| Chơi toàn màn hình rồi chuyển sang màn hình khác | macOS tạm ẩn game nên app dừng theo dõi, và chạy lại khi bạn quay về game |

Dữ liệu và cài đặt nằm ở `~/Library/Application Support/GenshinHelper`. Khi gỡ, xóa thư mục này,
app, và file `com.genshinhelper.host.json` trong
`~/Library/Application Support/Google/Chrome/NativeMessagingHosts` (với Brave là
`BraveSoftware/Brave-Browser/NativeMessagingHosts`).

## English

> **Experimental.** For the iOS version of Genshin running through PlayCover on Apple silicon.

### What works

- Position and facing read from the minimap, shown on the HoYoLAB map in Chrome or Brave.
- Sync when you open the big map in the game.
- Tracking continues while the browser covers the game or is in front.

The app only reads the picture of the game window. It sends no keys or mouse input to the game and
changes no game or PlayCover files.

**Not on macOS yet:** HUD and radar over the game, guidance drawn on the in-game map, hotkeys,
controllers, sounds, a menu bar icon, reading the wish history link, and automatic updates. Their
buttons still appear in the popup, but do nothing or switch themselves off again.

### Requirements

- An Apple silicon Mac (M1 or later) with macOS 14 or later.
- Genshin installed through PlayCover, in a window of at least 1000 × 600 physical pixels.
- Google Chrome or Brave, opened at least once.

### Install

1. Unzip `GenshinHelper-macOS-arm64.zip`. Move the **GenshinHelper** app to **Applications**. Keep
   the `extension` folder somewhere permanent, such as `Documents/GenshinHelper`.
2. Open the app. It has no Apple signature, so macOS blocks the first start. Go to **System Settings
   > Privacy & Security**, scroll down and click **Open Anyway**.
3. The app asks for Screen Recording. Click **Open Settings**, turn on **GenshinHelper**, then open
   the app again. The first run downloads the map data, usually in under a minute. Until then the
   popup says it is not connected.
4. In Chrome or Brave open `chrome://extensions`, turn on **Developer mode**, click **Load
   unpacked** and pick the `extension` folder from step 1. Pin the extension to the toolbar.
5. Open the HoYoLAB interactive map. In the game, open the big map once and close it. The dot on the
   web map follows you as you move.

After that, just open the app, the game and the map page. Quit the app with **Cmd+Q**.

### Updating

Replace the app in Applications and the `extension` folder. macOS treats every build as a new app, so
it needs the permission again: under **Screen Recording** select GenshinHelper, remove it with **−**,
open the app and turn the permission back on.

### Troubleshooting

| Problem | What to do |
| --- | --- |
| Permission is on but the app still asks | Remove GenshinHelper from the list with **−**, open the app and turn it on again |
| The app asks to be moved | Move it to Applications and open it from there |
| The popup is not connected | Open the app first, then reload the map page. If you installed the browser after the app, open the app again |
| The dot does not move | Open the big map in the game once. Do not minimise the game window |
| Full screen game, then another space | macOS hides the game, so tracking pauses until you return to it |

Data and settings are in `~/Library/Application Support/GenshinHelper`. To uninstall, delete that folder,
the app, and `com.genshinhelper.host.json` in
`~/Library/Application Support/Google/Chrome/NativeMessagingHosts` (for Brave,
`BraveSoftware/Brave-Browser/NativeMessagingHosts`).

### Building

On an Apple silicon Mac with Rust and the Xcode command line tools:

```bash
installer/macos/build_app.sh
```

The result is `dist/macos/GenshinHelper-macOS-arm64.zip`. The `macOS` workflow in GitHub Actions
builds the same file.
