# UPSTREAM_MERGE_REPORT.md

- **Upstream Repository:** `https://github.com/100dayvibecoding/smooth-pro.git`
- **Upstream Baseline:** `799380e` (tag `v1.2.2`, bao gồm cả `56e5a59` `v1.2.1`)
- **Local Baseline:** `6b557e8` (trên nền `v1.2.0` + toàn bộ tính năng custom)
- **Merged Workspace Version:** `1.2.2`

## Tính năng & bản vá Upstream `v1.2.1` – `v1.2.2` đã hợp nhất
- **Windows 10 x64 Preview (`v1.2.1`):** Hỗ trợ Windows 10 từ phiên bản 1909 (build 18363) trong app và MSI (`installer/Smooth.wxs`), fallback Live glass sang Wallpaper theo từng màn hình, fallback font Segoe UI / Segoe MDL2 Assets, đọc classic tray, mở Action Center, hiển thị Windows build trong Diagnostics, giữ taskbar gốc khi chạy `--try`.
- **Browser AppID & Profile Badge (`v1.2.1`):** Nhận diện icon Edge/browser theo AppID và chỉ hiển thị badge khi có định danh profile cụ thể.
- **Home Calendar & Taskbar Alerts (`v1.2.2`):** Sửa lỗi chồng ngày trong lịch Home khi tăng tỉ lệ hiển thị (high DPI) và căn giữa thông báo (`alert_lines`) trên Taskbar nhỏ (`bar.rs`).

## Xung đột đã xử lý (3 file)
- `crates/shell/src/views/bar.rs`: Giữ nguyên nhánh `if is_tasks` (icon Task Manager trên taskbar) của bản custom và hợp nhất logic `st.profile_avatar(&t.id)` của `v1.2.1`/`v1.2.2` ở nhánh `else`.
- `crates/shell/src/views/home.rs`: Giữ nguyên 2 nút `Show everything` / `Clear everything` của custom ở đầu `Tab::Stash` (khi `range.start == 0`) đồng thời sử dụng `&st.stash.items[range]` của `v1.2.2` để giữ nguyên phân trang/cuộn.
- `README.md`: Giữ nguyên bố cục tiếng Việt và bảng so sánh tính năng custom, cập nhật thông tin phiên bản `1.2.2` (hỗ trợ Windows 10 1909+ thử nghiệm, fix lịch Home và alert Taskbar).
