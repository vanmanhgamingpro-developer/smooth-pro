# UPSTREAM_MERGE_REPORT.md

- **Upstream Repository:** `https://github.com/100dayvibecoding/smooth-pro.git`
- **Upstream Baseline:** `485b065` (tag `v1.2.0`)
- **Common Ancestor:** `2550b78` (Upstream `v1.0.8` = Local `7dcb63f`)
- **Local Baseline:** `7ffad15` + working tree
- **Merged Workspace Version:** `1.2.0`

## Tính năng Upstream `v1.1.0` – `v1.2.0` đã hợp nhất
- **Start Menu & Start Folders (`v1.1.0`):** Tạo/đổi tên (`F2`)/kéo thả/sắp xếp/giải tán thư mục ứng dụng trong Start Menu, điều hướng `Ctrl + mũi tên`, tìm kiếm bên trong thư mục.
- **Taskbar & Resource Cluster (`v1.1.0`):** Di chuyển/khóa/ẩn cụm tài nguyên, lưu bố cục từng màn hình, quy tắc giữ chỗ Taskbar.
- **Bluetooth Battery (`v1.1.0`):** Icon theo loại thiết bị, hiển thị % pin, cảnh báo pin thấp, ưu tiên hiển thị.
- **Diagnostics & Appearance Compare (`v1.1.0`):** Trang chẩn đoán (`Settings → Diagnostics`) với kiểm soát thông tin nhạy cảm; so sánh preset.
- **Signed In-App MSI Updates (`v1.1.1`):** Kiểm tra release, kiểm tra kích thước + SHA-256 + detached update signature (`installer/update-public-key.bin`), sao lưu cấu hình trước cập nhật.
- **Notifications (`v1.2.0`):** Đọc thông báo nhanh hơn (`wpndatabase.db` + `Looks`), hỗ trợ Discord/Electron, giữ danh sách đã xóa (`gone`).
- **GPU Widget (`v1.2.0`):** Theo dõi GPU load, VRAM, nhiệt độ, top app dùng GPU (`crates/platform/src/gpu.rs`).
- **Clipboard DPAPI Encryption, QR & Windows OCR (`v1.2.0`):** Mã hóa lịch sử và ảnh clipboard mới bằng Windows DPAPI (`crates/platform/src/vault.rs`), đọc chữ trong ảnh qua Windows OCR, tạo mã QR cho link.
- **Win+X Windows Tools & Startup Path Fix (`v1.2.0`):** Mở công cụ Windows với `Win+X`, nhận diện đường dẫn ngắn Windows trong Startup shortcut.

## Giải quyết xung đột (15/34 file giao nhau)
- `crates/platform/src/stats.rs` & `crates/platform/src/gpu.rs`: Giữ cả `Stats::gpus: Vec<gpu::Gpu>` (GPU widget upstream) lẫn `Stats::gpu_live: Vec<GpuLive>` (Task Manager 2x2 engine), `NetAdapterLive`, `PerfCounters`, và `Process { exe, pid, count, cpu, gpu, memory }`.
- `crates/platform/src/keys.rs`: Giữ cả `Win+Space` (`Key::Keyboard`) lẫn `Win+X` (`Key::Tools`).
- `crates/platform/src/notify.rs`: Giữ cơ chế `Looks` + `gone` của upstream 1.2.0 kết hợp `ClearNotifications()` + xóa từng item.
- `crates/core/src/vi.txt` & `pl.txt`: Hợp nhất toàn bộ bản dịch mới của 1.2.0 và bản dịch Task Manager custom, loại bỏ 2 khóa trùng (`Services`, `Temperature`).
- `crates/shell/src/jobs.rs`, `app.rs`, `state.rs`, `views/mod.rs`, `views/widgets.rs`, `acts.rs`, `icons.rs`, `render.rs`, `search.rs`: Giữ song song `What::Tasks` (Task Manager 7 tab + taskbar icon + giữ cửa sổ đến khi nhấn `X`) và `What::ResourceDetail` của upstream, giữ chu kỳ làm mới AI 10s, `logo:9router`, `Field::FindTasks` & `Field::StartFolder`.
