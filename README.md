<p align="center"><img src="docs/images/banner.webp" width="100%" alt="Thanh Smooth Pro nổi trên hình nền với hiệu ứng kính mờ và pill hiển thị nhạc, thông báo và âm lượng"></p>
<h1 align="center">Smooth Pro (Bản Backup & Tùy Chỉnh)</h1>
<p align="center">Shell thay thế Taskbar & Start Menu cho Windows 11: thanh kính nổi dạng đảo và pill trung tâm mở rộng theo nhu cầu.</p>

![Giao diện tối: Cài đặt nhanh, bảng Home và Start Menu phía trên thanh bar](docs/images/dark.jpg)

**Smooth Pro** thay thế thanh Taskbar, Start Menu, Alt+Tab và Cài đặt nhanh (Quick Settings) mặc định của Windows 11. Ứng dụng được viết hoàn toàn bằng Rust, vẽ trực tiếp bằng compositor gốc của Windows — không dùng trình duyệt nhúng, không chạy dịch vụ nền nặng nề.

> **Trạng thái:** Đã đồng bộ lên **Smooth Pro 1.2.0** (tích hợp thông báo nhanh hơn, GPU widget, công cụ Windows với Win+X, mã hóa clipboard bằng Windows DPAPI, QR & OCR) và bảo toàn toàn bộ tính năng tùy chỉnh (Task Manager 7 tab đầy đủ, card mạng chi tiết, Win+Space, tài khoản & avatar Windows, logo 9Router). [Ghi chú cập nhật](CHANGELOG.md)

## Tải về & Cài đặt nhanh

Truy cập trang **[Releases](https://github.com/vanmanhgamingpro-developer/smooth-pro-bakup/releases)** để tải bộ cài chuẩn Windows 11 x64:
- **`Smooth-Pro-1.2.0-x64.msi`**: Nhấn cài đặt trực tiếp để cài `smooth.exe` vào `%LOCALAPPDATA%\Programs\Smooth Pro\smooth.exe`, tạo shortcut Start Menu và **tự động nạp sẵn toàn bộ cấu hình cá nhân (`config.toml`)** của bạn nếu cài trên máy mới (và giữ nguyên cấu hình đang có khi nâng cấp).
- **`smooth.exe`**: File thực thi đã biên dịch sẵn (có thể chạy trực tiếp hoặc chép đè vào `%LOCALAPPDATA%\Programs\Smooth Pro\smooth.exe`).

## So sánh bản mới (`1.2.0 + Custom`) với bản cũ (`1.0.8`)

### 1. Tính năng mới được bổ sung (từ Upstream `1.1.0` – `1.2.0`)
- **Start Folders:** Tạo, đổi tên (`F2`), kéo thả sắp xếp, giải tán thư mục ứng dụng ngay trong Start Menu; tìm kiếm được app nằm trong thư mục.
- **Clipboard nâng cao (`Win+V`):** Mã hóa lịch sử và ảnh mới bằng **Windows DPAPI** theo tài khoản Windows; hỗ trợ tạo **mã QR** cho link và **Windows OCR** đọc chữ trong ảnh; tùy chỉnh giới hạn lưu trữ & tự xóa mục chưa ghim.
- **GPU Widget:** Theo dõi tải GPU, VRAM và nhiệt độ trực tiếp trên Taskbar hoặc Cụm tài nguyên (**Cài đặt → Widget → GPU**).
- **Bluetooth Battery:** Hiển thị % pin từng thiết bị Bluetooth (chuột, tai nghe, tay cầm), cảnh báo pin yếu và ưu tiên hiển thị.
- **Công cụ Windows (`Win+X`) & Thông báo nhanh hơn:** Nhấn `Win+X` mở nhanh Device Manager, Disk Management, Services, Terminal...; thông báo đến nhanh hơn, bấm vào thông báo Discord/Electron mở đúng hội thoại.
- **Diagnostics, Preset Compare & Signed MSI Updates:** Xem chẩn đoán hệ thống, so sánh preset giao diện, và kiểm tra cập nhật MSI có chữ ký số.

### 2. Các lỗi đã khắc phục
- **Task Manager tích hợp:**
  - Sửa lỗi mất icon Task Manager dưới thanh tác vụ khi đang mở; sửa lỗi tự tắt khi click ra ngoài/chuột phải taskbar (chỉ đóng khi bấm `X`).
  - Bổ sung nút **`-` (Thu nhỏ xuống taskbar)**, **`□` / `❐` (Phóng to vừa khít màn hình / Thu về)** kế bên nút `X`, kéo viền/góc để phóng to thu nhỏ, đổi con trỏ chuột thành mũi tên kích thước khi rê vào cạnh/góc, và kéo chuyển qua lại giữa nhiều màn hình tự căn vừa khít màn hình lớn/nhỏ.
  - Sửa lỗi hiển thị xuyên 2 màn hình khi kéo cửa sổ Task Manager qua giữa hai màn hình, và tự động thu nhỏ ẩn đi khi có cửa sổ ứng dụng khác được chọn đè lên.
  - Sửa hiển thị **đầy đủ card mạng** (bao gồm `Ethernet` vật lý và `VMware VMnet1`, `VMnet8`) và loại bỏ các adapter ảo ẩn `Local Area Connection*`.
  - Bố cục cột trái Hiệu năng gọn gàng không cắt số `%` / nhiệt độ / tốc độ `↑ ↓`, bôi xanh dòng mô tả chi tiết đồng bộ với số `%`.
- **Phím Windows & Game/App quyền Administrator:** Tắt mặc định `games.step_aside = false` và bổ sung bắt `StartMenuExperienceHost` khi ứng dụng elevated chặn hook bàn phím, tránh nhảy ra Start Menu gốc.
- **An toàn bộ nhớ & Tài nguyên Win32:** Sửa lỗi căn chỉnh bộ nhớ (`Vec<u64>` / `Vec<u32>`) và kiểm tra giới hạn slice trong `stats.rs`, kiểm tra con trỏ & giới hạn kích thước tải trong `web.rs`, giải phóng `HBITMAP` / `HGLOBAL` ở nhánh lỗi trong `clipboard.rs`, và xử lý trùng lặp khóa dịch `vi.txt` / `pl.txt`.

### 3. Tính năng Custom được bảo toàn hoàn toàn
- **Task Manager 7 tab đầy đủ:** `Apps`, `Performance` (CPU, RAM SMBIOS, Disk I/O, đa card mạng, NPU, GPU 2x2 engine PDH/D3DKMT), `App history`, `Startup apps`, `Users`, `Details`, `Services`.
- **Chuyển bàn phím `Win+Space`** (Telex/HKL), **tự động nhận tài khoản & ảnh đại diện Windows**, **logo 9Router**, **làm mới hạn mức AI mỗi 10 giây**, **nút Xóa toàn bộ Clipboard**, **hiển thị % âm lượng**, và **bộ cấu hình cá nhân (`config.toml`) đóng gói sẵn trong MSI**.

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
| <kbd>Win</kbd>+<kbd>X</kbd> | Mở công cụ Windows |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | Chuyển đổi cửa sổ |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> | Mở Task Manager tích hợp |

**The bar** has one island per thing: apps, date and weather, memory, processor, GPU, disks, network, AI plan limits, GitHub
activity, screen time, wallpaper. Drag islands and apps to reorder them. Icons grow under the pointer, windows show live
previews that can be dragged to where the window should go, a program that wants you turns amber. It appears on every
screen, at the bottom or at the top, with the system tray on the right. It can hide by itself, always or only
while a window reaches it: touch the edge of the screen and it comes out from under the pointer, spreading to both
sides.

Enable *Settings → Widgets → GPU* to show load, graphics memory or temperature on the bar or in Resources.
Choose a graphics card or follow the busiest one. If the driver has no temperature reading, the bar shows load.

To keep maximised windows clear of Smooth Pro, enable *General → Replace the taskbar*, set
*Taskbar → Hide by itself* to *Never* and turn on *Keep space for the bar*.

Hover over a player on the bar to play, pause or skip tracks from its window preview. Smooth shows the controls the
player offers to Windows when it can match the app to a single media session. Turn off *Settings → Home panel → Music*
to hide these controls.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use, a login code to copy. Click it and it becomes the home panel:

- player with seeking, timer and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program;
- to-do list, notifications, calendar. “Dentist at 3 pm tomorrow” is enough to add an event.

Turn off *Settings → Notifications → Home popups* to keep Home steady when changing volume, receiving
notifications or login codes, or taking screenshots. You can still open Home and adjust the volume.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.
Select a link to show its QR code or a picture to extract text using Windows OCR. Set the history size and automatic expiry of unpinned items in *Settings → Privacy*.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, settings, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it.

**Alt+Tab** shows live windows. Type to filter or press a number to jump. Hover over a window and click **×**
to close it, or press <kbd>Delete</kbd> to close the selected window.

**AI plan limits** show remaining or used percentages and reset times for Codex, Claude Code, Antigravity,
[T3 Code](https://github.com/pingdotgg/t3code) and [custom sources](#limits-from-anywhere). Click the AI tile or the AI
card in Resources to see each limit. In *Settings → AI limits*, preview Bars, Rings, Tiles and Compact. Choose Rings,
Logos, Logo + % or Name + % for the Taskbar independently. Circular or square avatars and seven OpenAI colours carry
through to the Taskbar, Resources and the panel.

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Off until you switch it on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth, sound output, a volume for every app, brightness (external monitors too), power
mode, colour picker and night light. Click the network, volume or battery icon to open it. Right-click an icon for its
own menu. Scroll over the status area to change the volume or middle-click the speaker to toggle mute.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

Colours follow the wallpaper. There are dark and light themes, English, Polish and Vietnamese, keyboard control everywhere, names
and values for screen readers, and no movement when Windows is told to show no animations.

| Keys | |
|---|---|
| <kbd>Win</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus background apps. Use arrows to choose an icon, <kbd>Enter</kbd> to activate it, <kbd>Shift</kbd>+<kbd>F10</kbd> for its menu and <kbd>Esc</kbd> to close |
| <kbd>Win</kbd>+<kbd>N</kbd> | calendar, agenda and notifications |
| <kbd>Win</kbd>+<kbd>X</kbd> | Windows tools and power options, also available by right-clicking Start |
| <kbd>Win</kbd>+<kbd>Space</kbd> | switch keyboard layouts in Windows |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | new window by default. Turn on *Settings → Taskbar → Apps → Middle-click to close an app* to close all its windows instead |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |

Each of these can be handed back to Windows in the settings.

**Arrange the taskbar.** Right-click CPU or Disk and choose *Taskbar layout*, or search for `taskbar` in Start.
Align the row to the left, centre or right.
*Whole row* centres everything together. *Start + apps* centres the app buttons when space permits.
If one side runs out of room, use *Balance sides* to move the app group between tiles while keeping the other tiles in order.
Choose *Right edge* to keep the system tray and clock on the right.

Drag a tile on the bar, or use *Move left* and *Move right* in its menu. In *Settings → Taskbar*, drag a row, select
a row and then its destination, or use the arrows. Press <kbd>Esc</kbd> to cancel. The same page lets you lock dragging
on the bar, adjust spacing, switch to compact readings and bring back hidden widgets.

To use Vietnamese, select *Settings → General → Language → Tiếng Việt*.

Turn on *Settings → Taskbar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Taskbar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen.

**System tray.** Click the arrow to see hidden icons. Drag icons between this panel and the bar to pin or unpin them.
Drag within either area to change their order. On narrow monitors extra pins move into the panel until there is room again.
*Settings → System tray* controls the position, grid size, status buttons, privacy indicators and clock.
The language indicator follows the focused window. Select it to pick a keyboard layout. During initial setup Smooth
pins a running EVKey or UniKey switch if the tray has no pins yet.

Click the clock or bell to see the month, agenda and notifications. The moon button quiets Smooth alerts.
Right-click the clock for the Windows notification centre. Select the far right corner to show or restore the desktop.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Smooth quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Smooth again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `smooth --restore`.

## Getting it

Run the `Smooth-Pro-<version>-x64.msi` installer on Windows 11 x64. It installs for the current user in
`%LOCALAPPDATA%\Programs\Smooth Pro`. Open **Smooth Pro** from Start. The package is unsigned and Windows may show
a warning on first use.
>>>>>>> upstream-v1.2.0

## Tự build từ mã nguồn

Yêu cầu: Rust MSVC (`x86_64-pc-windows-msvc`).

```powershell
# Chạy test toàn bộ workspace
cargo test --workspace

# Build bản release
cargo build --release -p smooth-shell
```

File thực thi sau khi build nằm tại `target\release\smooth.exe`. Để đóng gói bộ cài Windows MSI x64, chạy `.\build-msi.ps1` (yêu cầu .NET SDK và WiX Toolset).

| | |
|---|---|
| Program file | 3.6 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account. Smooth Pro checks GitHub for stable releases after startup and every six hours by default.
Turn off automatic checks under *Settings → Updates*. GitHub receives your network address and the app name and version.
Other network features depend on what you enable.

| | |
|---|---|
| New versions | A public request for the latest release and, when downloading, its assets on [GitHub](https://github.com/100dayvibecoding/smooth-pro/releases) |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the HTTPS calendar addresses you add. Local `.ics` files are read on the PC |
| AI plan limits | the `https://` addresses you add, plus Google quota checks through `agy` if you enable Antigravity |

Login codes are found in local notifications. Clipboard history can be switched off and skips items marked private by password managers.
Smooth Pro uses Windows DPAPI for the current Windows account to encrypt the history list and new clipboard pictures on disk.
Existing history is migrated automatically. Older PNGs stay readable. Opening, editing, revealing or dragging a picture as a file
leaves a regular PNG on disk so other apps can keep using it.

Smooth Pro reads T3 Code and Codex limits from local files. After you connect Claude Code, it reads the status line
and checks for a recent local `/usage` report for the signed-in account. For optional Antigravity checks, the CLI
handles sign-in and Smooth Pro keeps the latest quota reading in memory.
The pictures of people in notifications come from the list of notifications Windows keeps.

## Limits from anywhere

For **Claude Code**, choose *Settings → AI limits → Claude Code → Connect*. The status line can supply the five-hour
and seven-day limits after your first response. To check sooner, run `/usage` inside Claude Code in a terminal, then
choose *Refresh* in Smooth Pro. This rereads local data. Claude Code needs to report percentages for your plan.
If Smooth Pro moved, choose *Reconnect* to update the command. An existing custom status line still receives its
original input. [Claude Code status line](https://code.claude.com/docs/en/statusline)

For **Antigravity**, sign in to the Antigravity CLI (`agy` 1.4.8 or later) and enable *Settings → AI limits → Antigravity*.
This starts off disabled. The panel shows each window with a percentage or both a remaining count and a total in the
[CLI usage report](https://antigravity.google/docs/cli/commands/usage/). When several groups are available, choose
*Automatic*, *Gemini* or *Claude & GPT* under *Antigravity on Taskbar*. Automatic shows the tightest limit for the
selected period. Use the refresh button for an immediate check. You can also add a UTF-8 JSON usage report as a file
under *Other sources*.

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light and casting have no public interface, so those tiles open the page Windows has for them.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, so the Windows key and
  Alt+Tab behave as usual there.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, input method editors, games in exclusive full screen, ARM64.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Licence
>>>>>>> upstream-v1.2.0

## Ghi công & Giấy phép

- **Dự án gốc Smooth Pro:** [100dayvibecoding/smooth-pro](https://github.com/100dayvibecoding/smooth-pro)
- **Nguồn upstream:** [fursonek/smooth](https://github.com/fursonek/smooth)
- **Giấy phép:** GPL-3.0 (xem [LICENSE](LICENSE))
