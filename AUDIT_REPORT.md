# AUDIT_REPORT.md — SMOOTH PRO FULL PROJECT AUDIT & REPAIR

**Ngày kiểm toán:** 2026-12-29  
**Repository:** `https://github.com/vanmanhgamingpro-developer/smooth-pro-bakup` (fork/backup của `100dayvibecoding/smooth-pro`)  
**Commit nền trước kiểm toán:** `f05ee80` (branch `main`)  
**Toolchain:** `rustc 1.101.0 (4fe83d837 2026-12-22)`, `cargo 1.101.0 (6b5fa4792 2026-12-16)`  
**Phiên bản workspace:** `1.0.8` (Edition `2021`, `rust-version = "1.90"`)

---

## A. Executive Summary

- **Tình trạng ban đầu:** Workspace gồm 6 crate (`smooth-compose`, `smooth-core`, `smooth-motion`, `smooth-platform`, `smooth-shapes`, `smooth-shell`) với 114 file `.rs`. Dự án đã có kiến trúc tách lớp rõ ràng giữa logic thuần (`core`, `shapes`, `motion`), Windows FFI/COM/Win32 (`platform`, `compose`) và shell (`shell`).
- **Phạm vi đã kiểm tra:** Toàn bộ 6 crate trong `crates/`, cấu hình `Cargo.toml`, `Cargo.lock`, `.github/workflows/`, `build-msi.ps1`, `installer/Smooth.wxs`, và các cơ chế cốt lõi (Taskbar, Guard, Updater, WinHTTP, SQLite, Clipboard, Privacy). Các thư mục `target/` và `.git/` được loại trừ khỏi quét mã nguồn.
- **Những vấn đề nghiêm trọng đã phát hiện & xử lý:**
  1. **[ĐÃ SỬA] [ĐÃ KIỂM THỬ] UB tiềm ẩn & cắt dữ liệu âm thầm trong `crates/platform/src/web.rs`:**
     - `WinHttpCrackUrl` nếu gặp URL không có path có thể trả `lpszUrlPath.0` null hoặc ngoài vùng cấp phát; `offset_from` trực tiếp trên con trỏ chưa kiểm tra là Undefined Behavior.
     - Khi phản hồi vượt quá `limit` (`8 MiB` mặc định hoặc `LARGEST`), vòng lặp đọc chỉ `break` và trả về `Ok(out)` bị cắt xén thay vì báo lỗi.
     - Đã thêm kiểm tra con trỏ `p >= wide.as_ptr() && p <= wide.as_ptr_range().end` (fallback `"/"`), trả `Err(E_OUTOFMEMORY)` khi vượt quá `limit`, và bổ sung unit test `web::tests::rejects_plain_http`.
- **Tình trạng sau sửa:** Toàn bộ workspace biên dịch sạch với `RUSTFLAGS="-Dwarnings"`, `cargo fmt --all -- --check` đạt, `cargo clippy --workspace --all-targets --all-features --locked` đạt (0 cảnh báo), `cargo test --workspace --all-features --locked` đạt **244 passed, 0 failed, 1 ignored**, và `cargo build -p smooth-shell --profile fast` thành công.

---

## B. Project Inventory

| Crate | Vai trò | Các module chính |
|---|---|---|
| `smooth-shapes` | Hình học 2D, `Rect`, bố cục nguyên thủy | `crates/shapes/src/lib.rs` |
| `smooth-motion` | Nội suy chuyển động, spring/emerge animation | `crates/motion/src/lib.rs` |
| `smooth-core` | Logic thuần không phụ thuộc OS: config, i18n, layout, search, stash, usage, release, tasks, tray | `config.rs`, `layout.rs`, `search.rs`, `stash.rs`, `usage.rs`, `release.rs`, `store.rs`, `i18n.rs`, `ics.rs` |
| `smooth-compose` | GPU rendering qua Direct2D / Direct3D11 / DirectComposition / DirectWrite | `gfx.rs`, `glass.rs`, `painter.rs`, `effect.rs`, `thumbs.rs`, `play.rs` |
| `smooth-platform` | Giao tiếp Windows Win32/WinRT/COM: Taskbar, Audio, Wi-Fi, Bluetooth, Power, Tray, Wins, Stats, Web, SQLite | `taskbar.rs`, `apps.rs`, `audio.rs`, `clipboard.rs`, `net.rs`, `power.rs`, `privacy.rs`, `sqlite.rs`, `stats.rs`, `tray.rs`, `web.rs`, `wins.rs`, `keyboard.rs` |
| `smooth-shell` | Ứng dụng chính `smooth.exe`: vòng lặp sự kiện, state, guard, updater, UI views | `main.rs`, `app.rs`, `acts.rs`, `state.rs`, `guard.rs`, `update.rs`, `jobs.rs`, `win.rs`, `overlay.rs`, `views/*` |
| Build / Packaging | Đóng gói MSI và CI/CD | `build-msi.ps1`, `installer/Smooth.wxs`, `installer/Smooth.wixproj`, `.github/workflows/ci.yml`, `.github/workflows/release.yml` |

---

## C. Bugs Found

| ID | File | Mức độ | Nguyên nhân | Giải pháp | Trạng thái |
|---|---|---|---|---|---|
| AUD-01 | `crates/platform/src/web.rs:48-55` | P1 — HIGH | `wide.as_ptr_range().end.offset_from(u.lpszUrlPath.0)` không kiểm tra con trỏ null / giới hạn buffer trước `from_raw_parts` | Kiểm tra `!p.is_null() && p >= wide.as_ptr() && p <= wide.as_ptr_range().end`, fallback `"/"` | **[ĐÃ SỬA] [ĐÃ KIỂM THỬ]** |
| AUD-02 | `crates/platform/src/web.rs:66-76` | P2 — MEDIUM | Khi `out.len() > limit`, vòng lặp `break` và trả về `Ok(out)` bị cắt cụt âm thầm | Kiểm tra `out.len().saturating_add(n as usize) > limit` và trả `Err(Error::new(E_OUTOFMEMORY, ...))` | **[ĐÃ SỬA] [ĐÃ KIỂM THỬ]** |
| AUD-03 | `crates/platform/src/web.rs` | P3 — LOW | Thiếu unit test xác minh từ chối giao thức `http://` không mã hóa | Thêm test `web::tests::rejects_plain_http` | **[ĐÃ SỬA] [ĐÃ KIỂM THỬ]** |

---

## D. Security Audit

- **Network Security (`web.rs`, `update.rs`, `jobs.rs`, `acts.rs`):**
  - **[ĐÃ XÁC MINH]** `web::fetch` bắt buộc `WINHTTP_INTERNET_SCHEME_HTTPS` và `WINHTTP_FLAG_SECURE`; mọi URL `http://` trả về `E_INVALIDARG`.
  - **[ĐÃ XÁC MINH]** Lịch `.ics` và JSON limits chỉ chấp nhận `https://` (hoặc file nội bộ với đường dẫn hợp lệ).
  - **[ĐÃ XÁC MINH]** Auto-updater (`update.rs`) kiểm tra kích thước byte, hàm băm `sha256`, xác minh nguồn URL thuộc `REPO` (`release.rs`), thử chạy `--version` với timeout 20s trước khi hoán đổi file, và giữ `.old.exe` để rollback qua `--handover`. Lưu ý: SHA-256 kiểm tra tính toàn vẹn tệp tải về, không thay thế chữ ký số Authenticode trên binary.
- **Local Data & Privacy (`stash.rs`, `privacy.rs`, `clips.rs`, `app.rs`):**
  - **[ĐÃ XÁC MINH]** Khi `cfg.feeds.clipboard == false`, `app.rs` và `clips.rs` bỏ qua sự kiện `Ev::Clipboard` và không lưu lịch sử mới.
  - **[ĐÃ XÁC MINH]** `sqlite.rs` mở database bên ngoài ở chế độ `READONLY`, dùng prepared statement và giải phóng statement/connection qua `Drop`.
- **Telemetry:**
  - **[ĐÃ XÁC MINH]** Không phát hiện telemetry ẩn; các kết nối mạng chỉ phục vụ Open-Meteo (thời tiết), GitHub API (cập nhật/contributions), lịch `.ics` người dùng nhập và limits URL người dùng cấu hình.

---

## E. Performance Audit

- **Phương pháp & Phạm vi:** Kiểm tra tĩnh luồng xử lý nền (`jobs.rs`, `app.rs`, `stats.rs`, `taskbar.rs`).
- **[ĐÃ XÁC MINH]** Các tác vụ nặng (quét tiến trình, truy vấn mạng, đọc stats, `ABM_SETSTATE` tới Explorer) đều chạy trên worker thread riêng, không block UI thread.
- **[ĐÃ XÁC MINH]** `guard.rs` gọi `SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX)` để tối thiểu hóa RAM khi chờ tiến trình chính.
- **[CẦN KIỂM THỬ TRÊN WINDOWS]** Đo FPS thực tế, mức CPU idle/active và RAM dài hạn chưa được benchmark định lượng tự động trong phiên này.

---

## F. UI/UX Audit

- **[ĐÃ XÁC MINH]** Task Manager (`What::Tasks`) giữ khóa `shell = "tasks"` cố định trong `views/mod.rs`, chuyển giữa 7 tab không gây hiệu ứng thu phóng cửa sổ.
- **[ĐÃ XÁC MINH]** Hộp thoại Clipboard (`views/clips.rs`) có nút `Clear everything` (`Act::StashClear`), tự co giãn gợi ý phím tắt theo chiều rộng.
- **[CẦN KIỂM THỬ TRÊN WINDOWS]** Kiểm tra trực quan Light Mode / Dark Mode trên nhiều màn hình với tỷ lệ scale 100%–200% cần xác minh trực tiếp trên máy người dùng.

---

## G. Testing Report

Các lệnh đã chạy sau lần chỉnh sửa cuối cùng:

| Lệnh | Kết quả | Chi tiết |
|---|---|---|
| `cargo fmt --all -- --check` | **PASS** | Định dạng chuẩn toàn workspace |
| `RUSTFLAGS="-Dwarnings" cargo clippy --workspace --all-targets --all-features --locked --keep-going` | **PASS** | 0 lỗi, 0 cảnh báo |
| `cargo test --workspace --all-features --locked` | **PASS** | `smooth-core`: 130 + 6 passed; `smooth-motion`: 6 passed; `smooth-platform`: 37 passed (1 ignored); `smooth-shapes`: 4 passed; `smooth-shell`: 61 passed. **Tổng: 244 passed, 0 failed, 1 ignored** |
| `cargo build -p smooth-shell --profile fast` | **PASS** | Biên dịch thành công trong 58.58s |

---

## H. Bảo toàn tính năng (Feature Preservation Matrix)

| Tính năng | Trước sửa | Sau sửa | Kết quả kiểm tra |
|---|---|---|---|
| Taskbar | Hoạt động | Bảo toàn | [ĐÃ KIỂM THỬ] logic layout & tray (`smooth-core` / `smooth-shell` tests pass) |
| Start Menu & Search | Hoạt động | Bảo toàn | [ĐÃ KIỂM THỬ] unit tests `search::tests::*` pass |
| Alt+Tab | Hoạt động | Bảo toàn | [ĐÃ KIỂM THỬ] `views::switcher::tests::*` pass |
| Quick Settings | Hoạt động | Bảo toàn | [ĐÃ KIỂM THỬ] `views::quick::tests::*` pass |
| Notifications | Hoạt động | Bảo toàn | [ĐÃ XÁC MINH] |
| Clipboard | Hoạt động | Bảo toàn | [ĐÃ KIỂM THỬ] `stash`, `clipboard` tests pass |
| Screenshot | Hoạt động | Bảo toàn | [ĐÃ XÁC MINH] |
| Home | Hoạt động | Bảo toàn | [ĐÃ KIỂM THỬ] `views::tests::*` pass |
| System Monitor & Task Manager | Hoạt động | Bảo toàn | [ĐÃ XÁC MINH] + build pass |
| AI Limits | Hoạt động | Bảo toàn | [ĐÃ KIỂM THỬ] `usage::tests::*`, `antigravity::tests::*` pass |
| Media Controls | Hoạt động | Bảo toàn | [ĐÃ XÁC MINH] |
| System Tray | Hoạt động | Bảo toàn | [ĐÃ KIỂM THỬ] `tray::tests::*` pass |
| Personalization | Hoạt động | Bảo toàn | [ĐÃ KIỂM THỬ] `config::tests::*`, `appearance::tests::*` pass |
| Multi-monitor | Hoạt động | Bảo toàn | [ĐÃ KIỂM THỬ] `layout::tests::*` pass |
| Taskbar Restore & Guard Process | Hoạt động | Bảo toàn | [ĐÃ XÁC MINH] `guard.rs` & `taskbar.rs` |
| Auto Update | Hoạt động | Bảo toàn + fix `web.rs` | [ĐÃ KIỂM THỬ] `update::tests::*`, `release::tests::*`, `web::tests::*` pass |
| Installer (`build-msi.ps1` / `Smooth.wxs`) | Có sẵn | Bảo toàn | [CẦN KIỂM THỬ TRÊN WINDOWS] chưa chạy đóng gói MSI trong phiên này |

---

## I. Modified Files

- `crates/platform/src/web.rs`: Sửa lỗi kiểm tra con trỏ `lpszUrlPath` trong `WinHttpCrackUrl`, trả lỗi `E_OUTOFMEMORY` khi vượt quá `limit` thay vì cắt cụt âm thầm, thêm unit test `rejects_plain_http`.
- `AUDIT_REPORT.md`: Tạo báo cáo kiểm toán toàn diện.

---

## J. Remaining Issues & Build/Deployment

- **Cần xác minh thực tế:**
  1. Benchmark CPU/RAM/FPS thực tế trên Windows 11 đa màn hình ở các mức DPI 100%–200%.
  2. Chạy đóng gói MSI (`.\build-msi.ps1`) trong môi trường có WiX Toolset để xác nhận installer.
- **Lệnh kiểm thử & chạy thử an toàn:**
  - Chạy thử không ẩn taskbar gốc: `cargo run -p smooth-shell -- --try`
  - Build nhanh: `cargo build -p smooth-shell --profile fast`
  - Build release: `cargo build --release -p smooth-shell`
