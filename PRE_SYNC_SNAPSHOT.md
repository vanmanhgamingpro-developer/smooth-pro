# PRE_SYNC_SNAPSHOT.md

**Thời điểm tạo:** 2026-12-30T14:44:00+07:00  
**Thư mục gốc:** `C:\Users\vanmanhgaming\.gemini\antigravity\scratch\smooth-pro`  
**Thư mục backup:** `C:\Users\vanmanhgaming\.gemini\antigravity\scratch\backup_smooth_pro_pre_sync`  
**Git bundle:** `C:\Users\vanmanhgaming\.gemini\antigravity\scratch\backup_smooth_pro_pre_sync\repo.bundle` (5,081,861 bytes)  
**Patch chưa commit:** `C:\Users\vanmanhgaming\.gemini\antigravity\scratch\backup_smooth_pro_pre_sync\uncommitted.patch` (56,828 bytes)

## Trạng thái Git trước khi hợp nhất
- **Branch:** `main` (tracking `backup/main`)
- **Commit HEAD:** `7ffad15` (`Dismiss native StartMenuExperienceHost on show/uncloak/foreground and strengthen focus handoff`)
- **Version hiện tại:** `1.0.8`
- **Upstream target:** `https://github.com/100dayvibecoding/smooth-pro.git` -> `main` (`485b065`, tag `v1.2.0`)
- **File đang sửa chưa commit:**
  - `AUDIT_REPORT.md`
  - `Cargo.toml`
  - `crates/platform/src/clipboard.rs`
  - `crates/platform/src/stats.rs`
  - `crates/shell/src/app.rs`
  - `crates/shell/src/state.rs`
  - `crates/shell/src/views/widgets.rs`

## Các custom module / tính năng đã phát hiện ở bản local
- Giao diện & tính năng **Task Manager** đầy đủ 7 tab (Processes, Performance, App History, Startup Apps, Users, Details, Services) với dữ liệu Windows thật (PDH GPU Engine/Adapter Memory, CPU/RAM/Disk/Network multi-adapter, NPU, Taskbar icon khi mở, giữ cửa sổ đến khi nhấn X).
- Hiển thị avatar tài khoản người dùng Windows thật & mở rộng Start/Home.
- Cải tiến nút **Xóa toàn bộ** trong Clipboard, **Popup Home** và vị trí nút xóa thông báo.
- Cơ chế bắt `StartMenuExperienceHost` khi ứng dụng elevated chặn hook bàn phím, tắt mặc định `games.step_aside = false`.
- Mở rộng cấu hình AI Limits (bao gồm custom `sources` / `9router-limits`) và lịch Việt Nam / thời tiết Vũng Tàu.
- Các bản vá bảo mật & an toàn bộ nhớ (`web.rs`, `stats.rs`, `clipboard.rs`).
