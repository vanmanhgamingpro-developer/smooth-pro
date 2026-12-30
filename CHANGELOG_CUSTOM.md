# CHANGELOG_CUSTOM.md

## 1.2.0 + Custom (2026-12-30)

### Hợp nhất từ Upstream (`v1.1.0` – `v1.2.0`)
- Thêm **Start Folders** (tạo, đổi tên `F2`, kéo thả, giải tán thư mục ứng dụng trong Start Menu).
- Thêm **Bluetooth Battery** hiển thị pin từng thiết bị, cảnh báo pin thấp và ưu tiên hiển thị.
- Thêm **Diagnostics**, **Appearance Preset Compare** và **Signed In-App MSI Updates**.
- Thêm **GPU Widget**, **Windows OCR**, **QR code cho link**, mã hóa lịch sử clipboard bằng **Windows DPAPI** và phím tắt **Win+X** mở công cụ Windows.

### Bảo toàn & Sửa lỗi Custom
- Giữ nguyên **Task Manager 7 tab** đầy đủ (`Processes`, `Performance` với đa card mạng + PDH GPU + SMBIOS RAM + Disk I/O + NPU, `App History`, `Startup`, `Users`, `Details`, `Services`), hiển thị icon trên taskbar khi mở và không tự tắt khi click ngoài.
- Giữ nguyên bộ chuyển bàn phím **Win+Space** (Telex/HKL), nhận diện tài khoản & avatar Windows, logo **9Router**, chu kỳ làm mới AI 10s, nút Xóa toàn bộ Clipboard, và cơ chế bắt `StartMenuExperienceHost`.
- Sửa các lỗi an toàn bộ nhớ & tài nguyên Win32 trong `web.rs`, `stats.rs` (`Vec<u64>` / `Vec<u32>` alignment & bounds check) và `clipboard.rs` (giải phóng `HBITMAP` & `HGLOBAL` ở nhánh lỗi).
