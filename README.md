<p align="center"><img src="docs/images/banner.webp" width="100%" alt="Thanh Smooth Pro nổi trên hình nền với hiệu ứng kính mờ và pill hiển thị nhạc, thông báo và âm lượng"></p>
<h1 align="center">Smooth Pro (Bản Backup & Tùy Chỉnh)</h1>
<p align="center">Shell thay thế Taskbar & Start Menu cho Windows 11: thanh kính nổi dạng đảo và pill trung tâm mở rộng theo nhu cầu.</p>

![Giao diện tối: Cài đặt nhanh, bảng Home và Start Menu phía trên thanh bar](docs/images/dark.jpg)

**Smooth Pro** thay thế thanh Taskbar, Start Menu, Alt+Tab và Cài đặt nhanh (Quick Settings) mặc định của Windows 11. Ứng dụng được viết hoàn toàn bằng Rust, vẽ trực tiếp bằng compositor gốc của Windows — không dùng trình duyệt nhúng, không chạy dịch vụ nền nặng nề.

> **Trạng thái:** Bản backup `1.0.8` đã được tùy chỉnh thêm và đồng bộ đầy đủ mã nguồn + file cài đặt tại [Releases](https://github.com/vanmanhgamingpro-developer/smooth-pro-bakup/releases).

## Tải về & Cài đặt nhanh

Truy cập trang **[Releases](https://github.com/vanmanhgamingpro-developer/smooth-pro-bakup/releases)** để tải bản build sẵn:
- **`Smooth-Pro-1.0.8-x64.zip`**: Giải nén và chạy **`Install-Smooth-Pro.bat`** để tự động cài/cập nhật `smooth.exe` vào `%LOCALAPPDATA%\Programs\Smooth Pro\smooth.exe`, tạo shortcut Start Menu và khởi động Smooth Pro.
- **`smooth.exe`**: File thực thi đã biên dịch sẵn (có thể chạy trực tiếp hoặc chép đè vào `%LOCALAPPDATA%\Programs\Smooth Pro\smooth.exe`).

## Điểm mới trong bản backup này

- **Tự động nhận tài khoản & ảnh đại diện Windows:** Start Menu tự động đọc tên hiển thị (`GetUserNameExW` / `USERNAME`, lọc ký tự ẩn) và ảnh đại diện tài khoản Windows từ Registry (`AccountPicture\Users\<SID>`).
- **Logo 9Router:** Tích hợp sẵn biểu tượng `9Router` (`crates/shell/res/9router.png`) cho thẻ thống kê hạn mức AI khi dùng `limits.json`.
- **Chạy thử an toàn:** Có thể chạy song song với Taskbar mặc định bằng lệnh `smooth --try`.

## Tính năng chính

- **Thanh Bar dạng đảo:** Hiển thị ứng dụng đang mở/ghim, ngày giờ, thời tiết (Open-Meteo), CPU, RAM, ổ đĩa, mạng, hạn mức AI (Codex, Claude Code, Antigravity, T3 Code, nguồn JSON tùy chỉnh như 9Router), hoạt động GitHub, thời gian sử dụng và hình nền. Hỗ trợ kéo thả sắp xếp vị trí, phóng to icon khi rê chuột và xem trước cửa sổ trực tiếp.
- **Pill trung tâm & bảng Home:** Hiển thị sóng nhạc đang phát, bộ đếm giờ, sự kiện sắp tới, thông báo, thay đổi âm lượng, micro/camera đang dùng và mã đăng nhập. Bấm vào để mở bảng Home gồm trình phát nhạc, hẹn giờ tập trung, Stash (lưu nhanh file/clipboard), To-do, thông báo và lịch (hỗ trợ link `.ics` từ Google, Outlook, Apple).
- **Clipboard (<kbd>Win</kbd>+<kbd>V</kbd>) & Chụp ảnh màn hình:** Xem lại văn bản, link, màu sắc, file và ảnh đã sao chép; ảnh chụp màn hình bay vào pill để kéo thả trực tiếp vào ứng dụng khác.
- **Start Menu & Tìm kiếm (<kbd>Win</kbd>):** Tìm nhanh ứng dụng, game Steam, cài đặt Windows, tệp tin, tính toán và các lệnh nhanh (`timer 10`, `yt ...`, `gh ...`).
- **Alt+Tab trực quan:** Xem toàn bộ cửa sổ đang mở, gõ để lọc, bấm số để chuyển nhanh hoặc bấm **×** / <kbd>Delete</kbd> để đóng.
- **Cài đặt nhanh (<kbd>Win</kbd>+<kbd>A</kbd>):** Bật/tắt Wi-Fi, Bluetooth, chọn đầu ra âm thanh, chỉnh âm lượng từng ứng dụng, độ sáng (kể cả màn hình rời), chế độ nguồn, lấy màu và Night Light.

![Giao diện sáng: thời tiết, bảng Home và Start Menu](docs/images/light.jpg)

## Phím tắt mặc định

| Phím tắt | Chức năng |
|---|---|
| <kbd>Win</kbd> | Mở Start Menu & Tìm kiếm |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | Mở/chuyển ứng dụng trên thanh bar (giữ <kbd>Shift</kbd> để mở cửa sổ mới) |
| <kbd>Win</kbd>+<kbd>A</kbd> | Mở Cài đặt nhanh |
| <kbd>Win</kbd>+<kbd>V</kbd> | Mở lịch sử Clipboard |
| <kbd>Win</kbd>+<kbd>B</kbd> | Chuyển tiêu điểm vào khay ứng dụng nền |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | Chuyển đổi cửa sổ |

## Tự build từ mã nguồn

Yêu cầu: Rust MSVC (`x86_64-pc-windows-msvc`).

```powershell
# Chạy test toàn bộ workspace
cargo test --workspace

# Build bản release
cargo build --release -p smooth-shell
```

File thực thi sau khi build nằm tại `target\release\smooth.exe`.

## Ghi công & Giấy phép

- **Dự án gốc Smooth Pro:** [100dayvibecoding/smooth-pro](https://github.com/100dayvibecoding/smooth-pro)
- **Nguồn upstream:** [fursonek/smooth](https://github.com/fursonek/smooth)
- **Giấy phép:** GPL-3.0 (xem [LICENSE](LICENSE))
