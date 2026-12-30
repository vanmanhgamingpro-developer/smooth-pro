# LOCAL_PROJECT_INVENTORY.md

## 1. Kiến trúc Workspace Local (`v1.0.8` + Custom)

| Crate | Vai trò | Số file `.rs` | Tính năng / Sửa đổi custom |
|---|---|---:|---|
| `smooth-shapes` | Hình học 2D, `Rect`, màu sắc, bố cục cơ bản | 3 | Giữ nguyên upstream 1.0.8 |
| `smooth-motion` | Hiệu ứng chuyển động spring/emerge | 1 | Giữ nguyên upstream 1.0.8 |
| `smooth-core` | Logic thuần: config, i18n (`vi.txt`, `pl.txt`), layout, search, stash, usage, release, ics, tasks | 27 | Bổ sung bản dịch `vi.txt`/`pl.txt` cho Task Manager & Win+Space; `Games::step_aside = false` mặc định |
| `smooth-compose` | GPU rendering Direct2D / D3D11 / DirectComposition / DirectWrite | 8 | Giữ nguyên upstream 1.0.8 |
| `smooth-platform` | Win32 / WinRT / COM: Taskbar, Keyboard/TSF, Keys, Tray, Wins, Stats, Clipboard, Web, Notify | 25 | `stats.rs` (PDH GPU, D3DKMT, SMBIOS RAM, Disk I/O, multi-adapter Network, NPU, Services, Startup); `keyboard.rs` (TSF/HKL/Telex); `keys.rs` (`escape()`, `Win+Space`); `wins.rs` (`foreground_start_menu`, `StartMenu`); `tray.rs`/`native.rs` (TaskbarCreated retry); `power.rs`; `web.rs` & `clipboard.rs` (audit fixes) |
| `smooth-shell` | Ứng dụng `smooth.exe`: vòng lặp chính, state, UI views, guard, updater | 49 | `views/widgets.rs` & `state.rs` (Task Manager 7 tab đầy đủ, nút `9Router`, AI refresh); `views/clips.rs` (nút Xóa toàn bộ); `views/home.rs` (nút đầu danh sách); `views/quick.rs` (% âm lượng); `acts.rs`/`app.rs`/`input.rs` (Task Manager taskbar icon, không tự tắt khi click ngoài, bắt StartMenuExperienceHost); `res/9router.png` |

## 2. Cấu hình & Build
- `Cargo.toml` / `Cargo.lock`: bật `Win32_Networking_WinSock`, version workspace `1.0.8`.
- `build-msi.ps1`, `installer/Smooth.wixproj`, `installer/Smooth.wxs`: đóng gói WiX MSI x64.
- `.github/workflows/ci.yml`, `.github/workflows/release.yml`: CI & release workflow.
