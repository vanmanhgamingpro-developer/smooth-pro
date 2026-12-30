# PRE_SYNC_SNAPSHOT.md

**Thời điểm kiểm tra:** 2026-12-30T16:10:00+07:00  
**Thư mục gốc:** `C:\Users\vanmanhgaming\.gemini\antigravity\scratch\smooth-pro`  
**Thư mục backup:** `C:\Users\vanmanhgaming\.gemini\antigravity\scratch\backup_smooth_pro_pre_sync`  
**Git bundle:** `C:\Users\vanmanhgaming\.gemini\antigravity\scratch\backup_smooth_pro_pre_sync\smooth-pro.bundle`

## Trạng thái Git
- **Branch:** `main` (tracking `backup/main`)
- **Commit HEAD:** `8dd417a` (`Span Task Manager across monitors, yield when covered by foreground apps, and show resize cursors`)
- **Version workspace:** `1.2.0`
- **Upstream target:** `https://github.com/100dayvibecoding/smooth-pro.git` -> `main` (`485b065`, tag `v1.2.0`)
- **Tình trạng đồng bộ:** `git log main..upstream/main --oneline` rỗng — toàn bộ commit từ upstream đến `485b065` (`v1.2.0`) đã nằm trong nhánh `main` hiện tại.

## Các custom module / tính năng đã bảo toàn
- Giao diện & tính năng **Task Manager** đầy đủ 7 tab (`Processes`, `Performance`, `App History`, `Startup Apps`, `Users`, `Details`, `Services`) với dữ liệu Windows thật (PDH GPU Engine/Adapter Memory, CPU/RAM/Disk/Network multi-adapter, NPU, hiển thị xuyên 2 màn hình, tự thu nhỏ khi bị cửa sổ khác đè lên, đổi con trỏ chuột khi resize cạnh/góc, Taskbar icon khi mở, giữ cửa sổ đến khi nhấn `X`).
- Hiển thị avatar tài khoản người dùng Windows thật & mở rộng Start/Home.
- Nút **Xóa toàn bộ** trong Clipboard, **Popup Home** và vị trí nút xóa thông báo.
- Cơ chế bắt `StartMenuExperienceHost` khi ứng dụng elevated chặn hook bàn phím, tắt mặc định `games.step_aside = false`.
- Mở rộng cấu hình AI Limits (bao gồm custom `sources` / `9router-limits`) và lịch Việt Nam / thời tiết Vũng Tàu.
- Các bản vá bảo mật & an toàn bộ nhớ (`web.rs`, `stats.rs`, `clipboard.rs`).
