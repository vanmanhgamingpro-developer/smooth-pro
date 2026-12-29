# TASK_MANAGER_IMPLEMENTATION_REPORT

## 1. Source files đã đọc
- `crates/platform/src/stats.rs`, `crates/platform/src/wins.rs`, `crates/platform/src/keys.rs`
- `crates/shell/src/state.rs`, `crates/shell/src/app.rs`, `crates/shell/src/acts.rs`, `crates/shell/src/input.rs`, `crates/shell/src/overlay.rs`, `crates/shell/src/jobs.rs`, `crates/shell/src/search.rs`
- `crates/shell/src/views/mod.rs`, `crates/shell/src/views/widgets.rs`, `crates/shell/src/views/bar.rs`, `crates/shell/src/views/menu.rs`

## 2. Architecture đã sử dụng
- **Thu thập dữ liệu hệ thống (`smooth-platform`)**: `Sampler` trong `crates/platform/src/stats.rs` lấy dữ liệu CPU, RAM, Disk, Network và danh sách tiến trình gộp theo executable (`Process { exe, pid, count, cpu, memory }`) qua Win32 API trên worker thread `stats` (`crates/shell/src/jobs.rs`), không block UI thread.
- **Quản lý trạng thái (`smooth-shell`)**: `State` trong `crates/shell/src/state.rs` lưu `top`, `tasks_by_memory`, `tasks_tab`, `tasks_perf`, `tasks_selected`, `tasks_offset` cùng `What::Tasks` và `Field::FindTasks`.
- **Render & bố cục (`Direct2D` / `Windows Composition`)**: `tasks_size` (`859 × 640`), `tasks_draw` và `tasks_body` trong `crates/shell/src/views/widgets.rs` dựng giao diện theo chuẩn Windows 11 Task Manager.

## 3. Các component đã xây dựng
- **Topbar (`tasks_draw`)**: Icon, tiêu đề `Task Manager`, thanh tìm kiếm dạng pill (`Tìm kiếm` + nút xóa nhanh khi có từ khóa), nút đóng `×`, và hỗ trợ **kéo thả thanh tiêu đề để di chuyển cửa sổ** (`Grab::Sheet` trong `input.rs` + `tasks_offset` trong `overlay.rs`).
- **Sidebar (`52px`)**: Điều hướng giữa **Ứng dụng (Processes)**, **Hiệu năng (Performance)**, **App khởi động (Startup apps)** và **Cài đặt (Settings)** ở cuối thanh bên.
- **Bảng Quy trình (`tasks_draw` / `tasks_body`)**: Header cột `Ứng dụng`, `CPU (xx%)`, `RAM (xx%)`, phân nhóm `Ứng dụng (N)` & `App chạy nền (M)`, ô heatmap CPU/RAM, nút `Kết thúc tác vụ` ở thanh công cụ và nút `×` trên từng dòng.
- **Trang Hiệu năng (`tasks_perf_draw`)** & **App khởi động (`tasks_startup_draw`)**: Biểu đồ CPU/RAM/Disk/Network trực tiếp và danh sách ứng dụng khởi động đọc từ Registry.

## 4. Các Windows API đã tích hợp
- `CreateToolhelp32Snapshot`, `Process32FirstW`, `Process32NextW`, `OpenProcess`, `QueryFullProcessImageNameW`, `GetProcessTimes`, `GetSystemTimes`
- `GetProcessMemoryInfo` (`PROCESS_MEMORY_COUNTERS_EX`), `GlobalMemoryStatusEx`
- `GetIfTable2`, `GetIfEntry2`, `GetBestInterface`
- `RegOpenKeyExW`, `RegEnumValueW`, `RegCloseKey` (đọc `HKCU\...\Run` và `HKLM\...\Run`)
- `TerminateProcess` kèm kiểm tra an toàn `is_critical_process` (chặn tự đóng Smooth Pro và các tiến trình hệ thống quan trọng như `csrss`, `smss`, `lsass`, `wininit`, `winlogon`, `services`, `svchost`, `dwm`, `sihost`).

## 5. Các thay đổi UI & Logic
- Thêm khả năng **kéo di chuyển cửa sổ Task Manager** bằng thanh tiêu đề (`Grab::Sheet`, giữ giới hạn trong màn hình).
- Chuẩn hóa kích thước tham chiếu `859 × 640`, hỗ trợ tìm kiếm theo tên ứng dụng, đường dẫn `.exe` và `PID`, thêm nút xóa từ khóa tìm kiếm và tab `App khởi động`.
- Bảo vệ hàm `wins::end_task(pid)` không kết thúc Smooth Pro và các tiến trình Windows trọng yếu.

## 6. Kết quả build & kiểm thử
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --all-features --locked --keep-going` (với `RUSTFLAGS=-Dwarnings`)
- `cargo test --workspace --locked`
- `cargo build --release -p smooth-shell`

*(Chi tiết log chạy được xác minh trong phiên làm việc trước khi tạo báo cáo tổng kết cuối cùng.)*
