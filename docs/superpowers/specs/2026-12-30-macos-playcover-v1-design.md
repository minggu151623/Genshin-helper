# Genshin Helper cho macOS (game iOS chạy qua PlayCover): bản 1

Ngày: 2026-12-30. Trạng thái: chờ duyệt.

## Mục đích

Người dùng chơi Genshin bản iOS trên Mac chip Apple qua PlayCover, thường ở chế độ cửa sổ. Họ đã
dùng Genshin Helper trên Windows và muốn có trải nghiệm đó trên Mac. Bản 1 đưa phần cốt lõi lên
trước: vị trí nhân vật chạy trực tiếp trên bản đồ HoYoLAB.

## Bản 1 làm được gì

Người dùng sẽ gặp theo thứ tự này:

1. Tải file zip, giải nén, kéo `GenshinHelper.app` vào Applications rồi mở. App hiện ở Dock như
   mọi app Mac và thoát được bằng Cmd+Q.
2. macOS hỏi quyền Ghi màn hình. Nếu chưa có quyền, app hiện một hộp thoại nói rõ cần bật gì và có
   nút mở đúng trang Cài đặt. App không được im lặng chạy mà không hoạt động.
3. Lần đầu mở, app tải dữ liệu bản đồ và tự đăng ký kết nối với trình duyệt.
4. Người dùng cài extension như trên Windows (extension giữ nguyên, không sửa).
5. Mở game, mở bản đồ lớn trong game một lần: vị trí hiện trên bản đồ HoYoLAB. Đóng bản đồ lớn rồi
   di chuyển: vị trí chạy theo minimap.

Việc theo dõi vẫn chạy khi cửa sổ game bị Chrome che một phần, hoặc khi đang bấm vào Chrome.

## Ngoài phạm vi bản 1

- HUD, radar, toast, phím tắt, âm thanh, icon trên thanh menu: để bản 2.
- Tự cập nhật, phím tắt tay cầm, nhập lịch sử ước nguyện, đọc chữ trên màn hình (OCR).
- Bố cục tay cầm của bản iOS (chưa có ảnh để đo), Mac chip Intel, bản Windows chạy qua CrossOver.

Các nút trong popup thuộc phần chưa có sẽ không có tác dụng. Tài liệu cài đặt phải ghi rõ điều này.

## Điều không được xảy ra

- Bản Windows và Linux đổi hành vi.
- App gửi phím, chuột hay thao tác nào vào game, hoặc sửa file của game hay của PlayCover.
- App báo "thành công" cho một tính năng chưa có trên Mac.
- Ảnh chụp có UID của người dùng lọt vào repo (repo công khai).

## Đã kiểm chứng

Đo trên hai ảnh chụp thật (vùng game 1828x1142, tỉ lệ 16:10):

| Phép thử | Kết quả |
|---|---|
| Vòng minimap iOS so với bố cục PC | lớn hơn 1,2497 lần; tâm khớp bố cục PC nhân 1,25 |
| Cột thanh zoom trên bản đồ lớn | x = 79,3 so với 63,5 của PC (1,249 lần) |
| Nhận ra bản đồ lớn đang mở, code hiện tại | đạt |
| Tính vị trí trên bản đồ lớn, code hiện tại | thất bại: không thấy mũi tên nhân vật |
| Tính vị trí trên bản đồ lớn, tỉ lệ 1,25 | đạt: Liyue (-1035,1; 2977,3), khớp 9 mốc |
| So minimap (tỉ lệ 1,25) với nền bản đồ | khớp 0,852 ở tầm nhìn 120, đúng hằng số khu thành phố của app; cách kết quả trên 0,7 đơn vị |
| Tải dữ liệu bản đồ bằng `--sync-data` (chạy trên Linux) | đạt |
| Biên dịch `gh-core`, `gh-cv` cho `aarch64-apple-darwin` | đạt |

Chưa kiểm chứng: bộ theo dõi minimap chạy liên tục trên bản iOS, độ phân giải khác, và mọi thứ cần
máy Mac thật.

## Các cách đã cân nhắc

- **A. App Mac gốc, chia hai bản (đã chọn):** định vị trước, HUD sau. Có bản dùng được sớm và lỗi
  định vị lộ ra trước khi làm HUD. Đổi lại, bản 1 chưa có gì hiện trên màn hình game.
- **B. App Mac gốc, làm đủ một lần:** giống bản Windows ngay, nhưng chờ lâu và khó khoanh vùng lỗi.
- **Chạy file .exe Windows qua lớp giả lập trên Mac:** loại, vì cơ chế chụp màn hình Windows không
  thấy cửa sổ của app Mac.

## Thiết kế

### 1. Bố cục HUD cho di động

- Thêm khái niệm "bố cục di động": HUD bản PC phóng 1,25 lần, neo góc trên trái.
- Minimap: `compute_ui_layout` với kích thước khung hình nhân 1,25 cho ra đúng vùng minimap trên cùng
  tọa độ pixel. Vùng chụp HUD không được vượt quá khung hình thật.
- Bản đồ lớn: `hud_scale_for_track` trả về 1,25 khi thanh zoom nằm ở x = 79,4 (sai số 4). Tỉ lệ này
  áp cho mũi tên, biểu tượng và thanh zoom. Tỉ lệ nền bản đồ vẫn tính theo chiều cao khung hình.
- Chỉ bật trên macOS. Trên Windows và Linux, mọi hàm trên cho ra kết quả y như cũ.

### 2. Lớp nền tảng `gh-macos`

Một crate mới, cùng tên module với `gh-win32` và được gắn bí danh giống cách `gh-linux` đang làm.
Trên hệ điều hành khác, crate này rỗng.

- **Tìm cửa sổ game:** theo tiêu đề và app sở hữu cửa sổ, để một tab trình duyệt tên "Genshin Impact"
  không bị nhận nhầm.
- **Chụp:** ScreenCaptureKit, chụp riêng cửa sổ game nên cửa sổ khác che lên không ảnh hưởng. Giữ
  khung hình mới nhất và cắt vùng cần dùng từ đó. Yêu cầu macOS 14 trở lên.
- **Tọa độ:** app dùng pixel thật của màn hình Retina. Thanh tiêu đề bị loại ở chế độ cửa sổ, và
  không bị trừ ở chế độ toàn màn hình.
- **Quyền:** kiểm tra và xin quyền Ghi màn hình; phát hiện quyền bị thu hồi khi đang chạy.
- **Kiểm tra danh tính tiến trình:** xác định tiến trình đang gọi cổng nội bộ bằng `libproc`. Không
  xác định được thì từ chối. `gh-host` phải kiểm tra app thật trên macOS; hiện nhánh này luôn trả về
  `true`.
- **Chưa hỗ trợ ở bản 1:** phím tắt, âm thanh, khay, tay cầm, OCR trả về trạng thái "không hỗ trợ".

### 3. App và HUD

- Luồng chính chạy vòng lặp app của macOS (Dock, Cmd+Q); phần lõi chạy ở luồng riêng. Cmd+Q phải
  tắt lõi gọn gàng.
- HUD dùng bản không vẽ gì ra màn hình, để phần logic phía trên không phải sửa.
- Dữ liệu, cấu hình và log nằm trong `~/Library/Application Support/GenshinHelper`.
- Trình cập nhật không được tải hay chạy bộ cài Windows.

### 4. Kết nối trình duyệt

Khi khởi động, app ghi file đăng ký native host cho Chrome và Brave (chỉ khi trình duyệt đó đã cài),
trỏ vào `GenshinHelperHost` nằm trong `.app`. ID extension giữ nguyên.

### 5. Đóng gói và kiểm tra tự động

- Một workflow GitHub Actions trên máy macOS chip Apple: clippy, test, build, đóng `.app`, xuất zip.
  Workflow phát hành Windows không đổi.
- App ký ad-hoc vì không có tài khoản Apple Developer. Lần mở đầu phải chọn "Vẫn mở" trong Cài đặt,
  và sau mỗi lần cập nhật có thể phải cấp lại quyền Ghi màn hình.
- Thêm `docs/macos.md`: cài đặt, cấp quyền, giới hạn, xử lý lỗi.

## Kiểm thử

- Bố cục: test với số đo ở bảng trên, kèm test chứng minh kết quả của PC và tay cầm không đổi.
- Theo dõi liên tục: dựng minimap giả ở tỉ lệ 1,25 từ nền bản đồ, cho chạy qua bộ theo dõi thật.
- Phần cắt khung hình, tọa độ, thanh tiêu đề, file đăng ký trình duyệt: test đơn vị, không cần game.
- Máy ảo macOS của GitHub: chạy app, tải dữ liệu, trả lời `/status`, từ chối tiến trình lạ.
- Người dùng thử trên máy thật: cấp quyền, mở bản đồ lớn, chạy bộ, dịch chuyển, để Chrome che game,
  đổi kích thước cửa sổ, chế độ toàn màn hình.

## Xong khi nào

Người dùng mở app trên Mac của mình, mở bản đồ lớn một lần rồi chạy ngoài thế giới, và chấm vị trí
trên HoYoLAB đi theo đúng. Các bộ kiểm tra Windows và Linux vẫn đạt.

## Để người làm tự quyết

Thư viện gọi API của Apple, tốc độ khung hình, cách phát hiện thanh tiêu đề, cấu trúc file trong
`gh-macos`.
