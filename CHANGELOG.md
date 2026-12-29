# Changes

## 1.0.8 — AI limits, touch scrolling, startup, Taskbar space and Home popups

### English

- Preview four AI limits panels in **Settings → AI limits**. Choose Bars, Rings, Tiles or Compact and set the Taskbar style separately. The AI card in Resources now opens the full panel.
- Choose circular or square avatars for OpenAI, Claude and Antigravity, with seven OpenAI colour options. The Taskbar, panel and Resource cluster use the same logos.
- Fixed Claude Code showing as connected before any limits arrived. The Taskbar updates when the status line reports usage. To load a recent local reading, run `/usage` in Claude Code and click **Refresh** in AI limits.
- Turn on **Antigravity** to check quotas through your signed-in Antigravity CLI. See reset times for each model group and pin Gemini or Claude & GPT to the Taskbar. Automatic picks the group closest to its limit.
- Swipe up or down with one finger to scroll lists in Start, Settings, Home and Quick Settings. Tap to select an item or drag a slider horizontally to adjust it.
- Hover over a window in Alt+Tab and click × to close it. Keyboard navigation and selection follow the remaining windows, including filtered results.
- Turn off **Settings → Notifications → Home popups** to silence volume, notification, screenshot and login code popups. Turning them back on restores the previous position.
- Smooth Pro now verifies its Windows Startup shortcut, upgrades older shortcuts and waits for Explorer at sign-in. The MSI build remembers the user's startup choice and respects Windows Startup Apps.
- Fixed a startup race that could leave maximised windows under the Taskbar. Smooth Pro checks each screen after Explorer restarts, after waking and when the work area changes.
- Cancelling a theme preview now preserves changes to **Keep space for the bar**, auto-hide and Home popups.

### Tiếng Việt

- Vào **Cài đặt → Hạn mức AI** để xem trước bốn kiểu panel gồm Thanh ngang, Vòng tròn, Thẻ và Thu gọn. Bạn có thể chọn riêng kiểu hiển thị trên Taskbar và bấm vào ô AI trong cụm Tài nguyên để mở panel.
- Chọn logo tròn hoặc vuông cho OpenAI, Claude và Antigravity, cùng bảy màu cho OpenAI. Logo đồng bộ trên Taskbar, panel và cụm Tài nguyên.
- Sửa lỗi Claude Code báo đã kết nối khi chưa nhận được hạn mức. Taskbar cập nhật khi status line gửi số liệu. Bạn cũng có thể chạy `/usage` trong Claude Code rồi bấm **Làm mới** ở mục Hạn mức AI.
- Bật **Antigravity** để xem hạn mức qua Antigravity CLI đã đăng nhập. Panel hiển thị thời gian reset của từng nhóm model. Bạn có thể ghim Gemini, Claude & GPT hoặc chọn Tự động để ưu tiên nhóm còn ít hạn mức nhất trên Taskbar.
- Vuốt dọc bằng một ngón tay để cuộn danh sách trong Start, Cài đặt, Home và Quick Settings. Chạm để chọn mục hoặc kéo ngang thanh trượt để điều chỉnh.
- Rê chuột lên cửa sổ trong Alt+Tab rồi bấm × để đóng. Khi đang lọc, bạn vẫn có thể dùng phím mũi tên để chọn các cửa sổ còn lại.
- Tắt **Cài đặt → Thông báo → Popup Home** để ẩn popup âm lượng, thông báo, ảnh chụp màn hình và mã đăng nhập. Khi bật lại, popup trở về vị trí đã chọn.
- Smooth Pro kiểm tra shortcut trong Startup, cập nhật shortcut cũ và chờ Explorer khi đăng nhập. Bản MSI ghi nhớ lựa chọn **Mở cùng Windows** và tôn trọng cài đặt Startup Apps của Windows.
- Sửa lỗi cửa sổ phóng to bị Taskbar che khi mới mở app. Smooth Pro kiểm tra lại vùng làm việc trên từng màn hình khi Explorer khởi động lại, máy thức dậy hoặc vùng làm việc thay đổi.
- Khi hủy hoặc hết thời gian preview giao diện, app giữ lại thay đổi ở **Giữ chỗ cho Taskbar**, **Tự động ẩn** và **Popup Home**.

## 1.0.7 — Bluetooth device icons

### English

- Added a reorderable Bluetooth battery tile for the Taskbar with automatic refresh and low-battery highlighting.
- Added recognizable Taskbar and Quick Bluetooth icons for mice, keyboards, headphones, speakers, gamepads and phones.
- Kept Bluetooth battery percentages and low-battery highlighting beside each device icon.
- Added Bluetooth device customization in Settings so each paired device can have a manual icon and display name, with Auto detection kept as the default.
- Tightened the Compact widgets Resource cluster so CPU, RAM, Network and AI readings use less horizontal space.

### Tiếng Việt

- Thêm tile pin Bluetooth có thể sắp xếp trên Taskbar, tự cập nhật và cảnh báo pin thấp.
- Thêm icon dễ nhận biết trên Taskbar và Quick Bluetooth cho chuột, bàn phím, tai nghe, loa, gamepad và điện thoại.
- Giữ phần trăm pin Bluetooth và cảnh báo pin thấp cạnh icon của từng thiết bị.
- Thêm Bluetooth devices trong Settings để tự chọn icon và tên hiển thị cho từng thiết bị đã ghép nối, mặc định vẫn dùng Auto detection.
- Thu gọn Resource cluster khi bật Compact widgets để CPU, RAM, Network và AI chiếm ít chiều ngang hơn.

## 1.0.6 — Smooth Pro resource and IME search update

### English

- Improved the compact Resource panel layout with aligned cards, progress tracks and clearer Network download/upload values.
- Rendered Windows IME composition inline in custom text fields so Vietnamese input no longer opens a separate floating composition box.
- Kept committed IME text connected to Start Search and added Escape handling for unfinished composition.
- Added a Wi-Fi Refresh action that waits for Windows to finish scanning before updating the network list.
- Kept Chrome and Chromium profile slots stable during temporary Windows identity gaps and displayed local profile avatars.

### Tiếng Việt

- Tối ưu layout của Resource panel với các card gọn hơn, thanh tiến trình thẳng hàng và giá trị download/upload của Network rõ hơn.
- Hiển thị phần chữ đang ghép của Windows IME trực tiếp trong text field để bộ gõ tiếng Việt không mở thêm ô tạm nổi.
- Giữ kết nối ký tự IME đã commit với Start Search và thêm xử lý Esc cho phần chữ đang ghép.
- Thêm nút Refresh Wi-Fi và chờ Windows quét xong trước khi cập nhật danh sách mạng.
- Giữ ổn định vị trí profile Chrome và Chromium khi Windows tạm thiếu identity, đồng thời hiển thị avatar profile cục bộ.

## 1.0.5 — Smooth Pro Taskbar shape hotfix

### English

- Apply Taskbar geometry changes immediately, including `Square corners` and `Touch screen edges`.

### Tiếng Việt

- Áp dụng ngay thay đổi hình dáng Taskbar, bao gồm `Square corners` và `Touch screen edges`.

## 1.0.4 — Smooth Pro Taskbar shape update

### English

- Added **Touch screen edges** for joined and divider bars to remove the visible gap around the Taskbar background.
- Added **Square corners** to remove rounded corners from joined and divider bars.
- Kept the existing Edge margin behaviour as the default for older configurations.

### Tiếng Việt

- Thêm **Touch screen edges** cho `Thanh liền` và `Có vạch` để bỏ khoảng hở quanh nền Taskbar.
- Thêm **Square corners** để bỏ bo góc cho `Thanh liền` và `Có vạch`.
- Giữ nguyên cách hoạt động của `Edge margin` làm mặc định để tương thích cấu hình cũ.

## 1.0.3 — Smooth Pro notification update

### English

- Reduced the notification Toast height and width so it stays aligned with the Taskbar.
- Compact long notification titles and bodies with a Unicode-safe ellipsis.
- Re-read notification payloads when Windows updates an existing notification ID.
- Synchronize the visible Toast when its notification changes or is dismissed.

### Tiếng Việt

- Giảm chiều cao và chiều rộng Toast để đồng bộ với Taskbar.
- Rút gọn title và body dài bằng dấu ba chấm an toàn với Unicode.
- Đọc lại nội dung khi Windows cập nhật notification cùng ID.
- Đồng bộ Toast đang hiển thị khi notification thay đổi hoặc bị dismiss.

## 1.0.2 — Smooth Pro Spotify media update

### English

- Added Spotify launch and search shortcuts. Type `Spotify` to open the app or `spotify <query>` to search music from Start.
- Added a direct **Open Spotify** action to the empty Music widget.
- Added a **Switch to Spotify** action when Spotify and another media player have active Windows media sessions.
- Kept Play, Pause, Previous, Next and seek controls connected through Windows Media Session.

### Tiếng Việt

- Thêm shortcut mở và tìm kiếm Spotify. Nhập `Spotify` để mở app hoặc `spotify <nội dung>` để tìm nhạc từ Start.
- Thêm nút **Open Spotify** trong Music widget khi chưa có bài đang phát.
- Thêm nút **Switch to Spotify** khi Spotify và player khác cùng có Windows media session.
- Giữ các nút Play, Pause, Previous, Next và tua nhạc qua Windows Media Session.

## 1.0.1 — Smooth Pro Game mode update

### English

- Improved Game mode detection for common Steam, Epic Games, GOG, Ubisoft, Riot, EA, Rockstar, Xbox Games, Minecraft Launcher and Battle.net paths.
- Added a short transition debounce to prevent Taskbar flicker during fullscreen changes and Alt+Tab.
- Paused unnecessary background work while a game owns the fullscreen display and resumed it when the desktop returns.
- Added **Settings → General → Game mode → Extra game executables** for custom `.exe` names or paths.

### Tiếng Việt

- Cải thiện nhận diện Game mode cho các đường dẫn phổ biến của Steam, Epic Games, GOG, Ubisoft, Riot, EA, Rockstar, Xbox Games, Minecraft Launcher và Battle.net.
- Thêm khoảng ổn định ngắn để tránh Taskbar nhấp nháy khi đổi fullscreen hoặc Alt+Tab.
- Tạm dừng tác vụ nền không cần thiết khi game chiếm fullscreen và khôi phục khi quay lại desktop.
- Thêm **Settings → General → Game mode → Extra game executables** để nhập tên hoặc đường dẫn `.exe` tùy chọn.

## 1.0.0 — Smooth Pro

### English

- Rebranded the modified project as **Smooth Pro** and moved the release version to `1.0.0`.
- Documented the upstream source at [fursonek/smooth](https://github.com/fursonek/smooth).
- Added maintainer attribution for **100dayvibecoding** and [@100dayvibecoding](https://www.tiktok.com/@100dayvibecoding).

### Tiếng Việt

- Đổi thương hiệu bản mod thành **Smooth Pro** và chuyển phiên bản sang `1.0.0`.
- Ghi rõ nguồn upstream là [fursonek/smooth](https://github.com/fursonek/smooth).
- Thêm thông tin maintainer **100dayvibecoding** và kênh [@100dayvibecoding](https://www.tiktok.com/@100dayvibecoding).

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use Smooth: what they will notice, in plain words.

## 0.5.1

### Taskbar

- Right-click CPU or Disk and choose **Taskbar layout** to align the bar to the left, centre or right.
  By default the whole row is centred, including the clock and tray. You can centre Start and your apps, or pin the tray to the right.
  Use **Balance sides** to place the app group between widgets while keeping the other tiles in order.
- Drag a tile along the bar, use **Move left** or **Move right** in its menu, or move the rows in Settings.
  Press Esc to cancel a drag. Hiding a widget and showing it again keeps its place.
- Adjust the gap between tiles, use compact readings for CPU, RAM and Disk, or lock the layout against accidental drags.
- Open hidden icons from the arrow, drag icons to pin them, switch keyboards and open the calendar and notifications from the clock.
  Choose the controls to show under **Settings → System tray**.

### Language and installation

- Choose **Tiếng Việt** in **Settings → General → Language**. Search understands Vietnamese with or without accents.
- Install or upgrade Smooth Pro with the Windows Installer package for Windows 11 x64. Quit Smooth Pro before running the MSI.

## 0.5.0

### New

- Icons of programs in the background can be pinned to the bar. Choose "Pin icons" in quick settings, or go to Settings → Bar → Tray
  icons.
- With a bar on every screen, each can show only the apps that have a window there. It is "Open apps" under Settings → Bar.
- Panels can float beside the bar, so nothing on it moves when they open. Turn on "Floating panels" under Settings → Bar.
- The preview of a player has buttons for previous, pause and next, and they reach that player and no other.
- The volume of each app is one click away: the arrow next to the volume in quick settings.
- The size of the app icons on the bar can be chosen, from 16 to 32 pixels.
- A middle click can close an app instead of opening a new window. There is a switch for it under Settings → Bar.
- The disk island can show how busy the disk is instead of the free space.
- The accent can be the one of Windows. That also follows programs with moving wallpapers when they set it.
- The brightness of a screen that shows HDR can be changed.

### Better

- Search finds files on all disks when Windows is set to index them.
- New programs show up in Start within seconds, and uninstalled ones leave it.
- A click on a notification opens what it is about when the program says where that is.
- The bar steps aside for more games, not only those from Steam.
- Another tab or another page of the settings changes only what is new, and the rest no longer blinks. Changing a colour or a size no
  longer takes you back to the top of the page.
- Icons in the notification area are sharp.
- A picture of the wallpaper stands in for the glass on Windows 10, and the icons there are no longer empty boxes. Smooth is still made
  for Windows 11.

### Fixed

- SourceTree and other programs that show their progress on the taskbar no longer crash at their start.
- Menus of icons in the background stay open, and the bar no longer covers their last entries.
- Pinned profiles of Chrome and Brave have their own icon, open, and keep their windows to themselves.
- The bar comes back over maximized windows that draw their own title bar.
- Programs that dim the screen or draw on it no longer make the bar go away.
- Alt+Tab goes to the previous window even when the pointer lies over another one.
- Turning off the bar on other screens no longer crashes Smooth when the settings are open on one of them.
- A laptop beside a bigger screen has its brightness back, and a screen that cannot be dimmed no longer dims another one.
- Events made in other time zones show at the right time. Events on weekdays stay away from the weekend, and those that give their length
  have one.
- "timer 1.5h" runs for an hour and a half, not for fifteen hours.
- A screenshot flies into the pill once, not twice.
- The preview of a colour stays in sight while you pick it.

Most of this was made by people who joined in since the last version. Thank you @yanexx01, @W4L0KI, @marotherwise, @ardakrt, @till-tus,
@AetherLapse, @usopp-sama, @VitorAf0nso, @desmonub, @juminai, @MihCWats, @samu-el, @Kukzze, @yrCodem, @uqruu8, @arex6240,
@Jnyananjan, @dlndaii, @n3vzery, @electr0x0 and everyone who wrote down what went wrong!

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- Smooth no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings → Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- Smooth looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.
