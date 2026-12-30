# CUSTOM_FEATURES_PRESERVATION.md

| STT | Tính năng | Trước cập nhật | Sau cập nhật | Kiểm chứng |
|---|---|---|---|---|
| 1 | Taskbar & Custom Layout | Hoạt động | Bảo toàn + 1.2.0 | `layout::tests::*`, `cargo test` PASS |
| 2 | Start Menu & Start Folders | Start Menu + Avatar | Hợp nhất Start Folders 1.2.0 + giữ Avatar/Tên Windows | `start::tests::*` PASS |
| 3 | Search | Tìm app + `Task Manager` | Hợp nhất + giữ lệnh `Task Manager` & alias tiếng Việt | `search::tests::*` PASS |
| 4 | Alt+Tab | Hoạt động | Bảo toàn | `views::switcher::tests::*` PASS |
| 5 | Home & Popup | Nút đầu danh sách, Popup Home | Bảo toàn | `state::tests::*` PASS |
| 6 | Clipboard + Nút Xóa toàn bộ | Nút Clear everything | Hợp nhất DPAPI + giữ nút Clear everything | `stash::tests::*`, `clipboard::tests::*` PASS |
| 7 | QR & Windows OCR | Chưa có | Tích hợp từ upstream 1.2.0 | `qr::tests::*` PASS |
| 8 | Notifications | Clear all + `gone` | Hợp nhất upstream 1.2.0 + `ClearNotifications` | Biên dịch & clippy PASS |
| 9 | Calendar & Timer | Lịch `.ics` + Timer | Bảo toàn + upstream 1.2.0 | `ics::tests::*` PASS |
| 10 | Quick Settings (% âm lượng) | Hiện % âm lượng | Bảo toàn | `views::quick::tests::*` PASS |
| 11 | Task Manager 7 tab (Processes, Performance, App History, Startup, Users, Details, Services) | Đầy đủ trên `What::Tasks` | Bảo toàn hoàn toàn (PDH GPU, SMBIOS RAM, Disk I/O, Multi-adapter Network, NPU, Taskbar icon, chỉ tắt khi bấm X) | `views::mod`, `stats.rs`, `acts.rs`, `app.rs` biên dịch & test PASS |
| 12 | GPU Widget (1.2.0) | Chưa có | Tích hợp song song qua `Stats::gpus` | `gpu::tests::*` PASS |
| 13 | AI Limits & Logo 9Router | Refresh 10s + `9router.png` | Bảo toàn (`Tick::Limits` 10s + `icons.rs`) | `usage::tests::*`, `antigravity::tests::*` PASS |
| 14 | Win+Space Keyboard Switcher (Telex/HKL) | `keyboard.rs` + `keys.rs` | Bảo toàn song song với `Win+X` | `keys::tests::*`, `keyboard::tests::*` PASS |
| 15 | Bắt `StartMenuExperienceHost` & `step_aside = false` | `wins.rs` + `config.rs` | Bảo toàn | `config::tests::*` PASS |
| 16 | Guard Process & Taskbar Restore | `guard.rs` + `taskbar.rs` | Bảo toàn + `TaskbarCreated` retry | `taskbar::tests::*` PASS |
| 17 | Signed MSI Updates (1.2.0) | Updater 1.0.8 | Nâng cấp lên `update/msi.rs` + `web.rs` fix | `update::msi::tests::*`, `web::tests::*` PASS |
