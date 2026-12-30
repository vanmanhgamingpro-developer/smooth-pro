# Changes

## 1.2.2 — Home calendar and Taskbar notifications

### English

**[Download Smooth Pro 1.2.2 for Windows 10 and 11 x64 (MSI)](https://github.com/100dayvibecoding/smooth-pro/releases/download/v1.2.2/Smooth-Pro-1.2.2-x64.msi)**

Smooth Pro 1.2.2 fixes overlapping dates and restores the event field in Home on smaller displays and at high display scaling.

- **Home calendar.** Open a month to see each week on its own row. When space is tight, scroll below the fixed header to reach every date and the full event field. This works in both floating and expanded Home panels.
- **Long lists.** When Home scrolls as a whole, use the arrows beside the tabs to page through the clipboard, tasks and notifications. The calendar stays within easy reach.
- **Keyboard and typing.** Tab and Shift+Tab move in both directions from the event field. Home keeps the active input in view when the music player appears or disappears.
- **Taskbar alerts.** Notifications and screenshot previews centre their text at the selected row height. A narrow notification leaves room for its dismiss button.

### Tiếng Việt

**[Tải Smooth Pro 1.2.2 cho Windows 10 và 11 x64 (MSI)](https://github.com/100dayvibecoding/smooth-pro/releases/download/v1.2.2/Smooth-Pro-1.2.2-x64.msi)**

Smooth Pro 1.2.2 sửa lỗi các ngày chồng lên nhau và mất ô thêm sự kiện trong Home khi màn hình nhỏ hoặc Windows đặt tỉ lệ hiển thị cao.

- **Lịch Home.** Khi mở cả tháng, mỗi tuần có một hàng riêng. Nếu thiếu chỗ, bạn có thể cuộn bên dưới tiêu đề để chọn ngày và nhập sự kiện. Cách này áp dụng cho cả Home nổi và Home mở rộng từ Taskbar.
- **Danh sách dài.** Khi toàn bộ nội dung Home cuộn cùng nhau, dùng mũi tên cạnh các tab để chuyển trang trong Khay tạm, Việc cần làm và Thông báo. Bạn vẫn có thể đến lịch sau vài thao tác cuộn.
- **Bàn phím và nhập liệu.** Dùng Tab và Shift+Tab để đi tới hoặc quay lại từ ô nhập sự kiện. Home giữ ô đang nhập trong tầm nhìn khi trình phát nhạc xuất hiện hoặc ẩn đi.
- **Thông báo Taskbar.** Chữ trong thông báo và bản xem trước ảnh chụp màn hình được căn giữa theo chiều cao Taskbar. Thông báo hẹp vẫn chừa chỗ cho nút đóng.

## 1.2.1 — Windows 10 compatibility preview

### English

**[Download Smooth Pro 1.2.1 for Windows 10 and 11 x64 (MSI)](https://github.com/100dayvibecoding/smooth-pro/releases/download/v1.2.1/Smooth-Pro-1.2.1-x64.msi)**

Smooth Pro 1.2.1 adds a Windows 10 compatibility preview. It includes Live glass and icon improvements adapted from [Smooth 0.7.1 by fursonek](https://github.com/fursonek/smooth/tree/v0.7.1).

- **Windows 10.** The same x64 MSI works on Windows 11 and Windows 10 version 1909 (build 18363) or later. We tested the preview on Windows 10 Pro 1909 (18363.657). Run `smooth.exe --try` to try Smooth Pro alongside the Windows taskbar. Both bars now have their own space.
- **Live glass.** Each display checks whether Live works when its Taskbar opens. If it is unavailable, the bar uses Wallpaper and keeps your choice for the next attempt. Windows transparency settings still apply.
- **Fonts and icons.** Smooth Pro falls back to Segoe UI and Segoe MDL2 Assets, centres classic icons and replaces missing RAM and Hide symbols. Pinned Edge uses its Windows icon. Generic browser shortcuts omit the “Profile D” label.
- **System tray and notifications.** Smooth Pro reads the classic Explorer toolbar order on Windows 10. Right-click the clock and choose Windows notification center to open Action Center. Diagnostics shows the Windows version and build.

### Tiếng Việt

**[Tải Smooth Pro 1.2.1 cho Windows 10 và 11 x64 (MSI)](https://github.com/100dayvibecoding/smooth-pro/releases/download/v1.2.1/Smooth-Pro-1.2.1-x64.msi)**

Smooth Pro 1.2.1 hỗ trợ thử nghiệm Windows 10 và tích hợp các cải tiến về hiệu ứng Live và icon từ [Smooth 0.7.1 của fursonek](https://github.com/fursonek/smooth/tree/v0.7.1).

- **Windows 10.** Windows 11 và Windows 10 từ phiên bản 1909 (build 18363) dùng chung bộ cài MSI x64. Bản này đã được thử trực tiếp trên Windows 10 Pro 1909 (18363.657). Khi chạy `smooth.exe --try`, Smooth Pro chừa chỗ cho Taskbar gốc để bạn dùng cả hai thanh cùng lúc.
- **Hiệu ứng Live.** Khi mở Taskbar, Smooth Pro kiểm tra Live trên từng màn hình. Nếu Live chưa khả dụng, app dùng nền Wallpaper và giữ tùy chọn của bạn cho lần thử sau. App vẫn áp dụng cài đặt trong suốt của Windows.
- **Font và icon.** Khi máy thiếu font mới, app dùng Segoe UI và Segoe MDL2 Assets, căn giữa icon và thay các ký hiệu RAM, Ẩn bị thiếu. Edge ghim trên Taskbar dùng icon của Windows. App chỉ hiện nhãn “Profile D” khi Windows xác định rõ profile mặc định.
- **System tray và thông báo.** Trên Windows 10, app đọc thứ tự icon từ thanh công cụ của Explorer. Bấm chuột phải vào đồng hồ và chọn Trung tâm thông báo Windows để mở Action Center. Mục Chẩn đoán hiển thị phiên bản và build Windows.

## 1.2.0 — Notifications, GPU and clipboard tools

### English

Smooth Pro 1.2.0 for Windows 11 x64 incorporates selected changes from fursonek’s [Smooth 0.7.0](https://github.com/fursonek/smooth/releases/tag/v0.7.0) and [0.7.1](https://github.com/fursonek/smooth/releases/tag/v0.7.1).

- **Notifications.** Home picks up new alerts sooner. Clicking a supported Discord or Electron notification opens the relevant conversation. Dismissed alerts stay dismissed.
- **GPU.** Enable **Settings → Widgets → GPU** to see load, VRAM or temperature on the Taskbar or in Resources. Choose a card or follow the busiest one. The widget shows load when the driver lacks temperature data. Open details to see which apps use the GPU.
- **Clipboard.** In **Win+V**, show a QR code for a copied link or extract text from a picture with Windows OCR. Set history size and expiry for unpinned items under **Privacy**.
- **Local storage.** Windows DPAPI encrypts the history list and new clipboard pictures for your Windows account. The list migrates automatically. Older PNGs stay readable. Opening, editing, revealing or dragging a picture as a file leaves it as a regular PNG.
- **Start.** Press **Win+X** or right-click Start for Windows tools. Search includes Desktop shortcuts and executable names and tolerates typos and missing accents.
- **Calendar and timers.** Add a local `.ics` file or an HTTPS calendar, view recurring meetings across time zones and open supported meeting links. Active timers and focus sessions resume after a restart.
- **Taskbar and startup.** Improve the handoff to Explorer and the Show desktop button. Recognize short Windows paths and refresh outdated Startup shortcuts after MSI upgrades while respecting Windows startup preferences.

### Tiếng Việt

Smooth Pro 1.2.0 cho Windows 11 x64 tích hợp các thay đổi chọn lọc từ [Smooth 0.7.0](https://github.com/fursonek/smooth/releases/tag/v0.7.0) và [0.7.1](https://github.com/fursonek/smooth/releases/tag/v0.7.1) của fursonek.

- **Thông báo.** Home nhận thông báo sớm hơn. Bấm vào thông báo Discord hoặc ứng dụng Electron có hỗ trợ để mở đúng cuộc trò chuyện. Thông báo đã đóng sẽ không hiện lại.
- **GPU.** Bật **Cài đặt → Widget → GPU** để xem tải GPU, VRAM hoặc nhiệt độ trên Taskbar hoặc trong Cụm tài nguyên. Bạn có thể chọn một card hoặc theo dõi card bận nhất. Nếu driver thiếu dữ liệu nhiệt độ, widget hiển thị tải GPU. Mở chi tiết để xem app nào đang dùng GPU.
- **Clipboard.** Trong **Win+V**, tạo mã QR từ link đã copy hoặc dùng Windows OCR để lấy chữ từ ảnh. Vào **Quyền riêng tư** để chọn số mục lưu và thời gian tự xóa các mục chưa ghim.
- **Lưu trữ.** Windows DPAPI mã hóa danh sách lịch sử và ảnh clipboard mới theo tài khoản Windows. App tự chuyển đổi danh sách cũ. Ảnh PNG cũ vẫn đọc được. Khi bạn mở, sửa, hiện ảnh trong Explorer hoặc kéo ảnh ra dưới dạng file, ảnh đó được lưu thành PNG thông thường.
- **Start.** Nhấn **Win+X** hoặc bấm chuột phải vào Start để mở công cụ Windows. Tìm kiếm hỗ trợ shortcut trên Desktop, tên file chạy, từ gõ sai và tiếng Việt không dấu.
- **Lịch và hẹn giờ.** Thêm file `.ics` trên máy hoặc lịch HTTPS, xem cuộc họp lặp lại theo múi giờ và mở link họp được hỗ trợ. Bộ đếm giờ và phiên tập trung đang chạy sẽ tiếp tục sau khi khởi động lại.
- **Taskbar và Startup.** Cải thiện cách Smooth Pro phối hợp với Explorer và nút Hiện desktop. App nhận diện đường dẫn rút gọn của Windows, làm mới shortcut Startup đã cũ sau khi nâng cấp MSI và tôn trọng lựa chọn khởi động trong Windows.

## 1.1.1 — In-app MSI updates

### English

**[Download Smooth Pro 1.1.1 for Windows 11 x64 (MSI)](https://github.com/100dayvibecoding/smooth-pro/releases/download/v1.1.1/Smooth-Pro-1.1.1-x64.msi)**

If you use 1.1.0 or earlier, install this MSI once to enable future updates inside Smooth Pro.

- Open **Settings → Updates** to check for a stable release, review changes and see the download size. Skip a version or bring it back with **Show again**.
- Smooth Pro checks GitHub after startup and every six hours by default. Automatic checks pause during games, presentations and low battery. You can turn off checks or Home notifications.
- Background downloads are optional and off by default. Choose **Update now** to download and install, or **Install now** if the package is already verified. Close the panel during download to defer installation.
- Smooth Pro checks the MSI size, SHA-256 and detached update signature. It backs up your settings, hands the desktop back to Windows and reopens after Windows Installer finishes.

### Tiếng Việt

**[Tải Smooth Pro 1.1.1 cho Windows 11 x64 (MSI)](https://github.com/100dayvibecoding/smooth-pro/releases/download/v1.1.1/Smooth-Pro-1.1.1-x64.msi)**

Nếu đang dùng 1.1.0 hoặc cũ hơn, bạn cần cài MSI này một lần để nhận các bản cập nhật tiếp theo ngay trong app.

- Vào **Cài đặt → Cập nhật** để kiểm tra bản ổn định, xem điểm mới và dung lượng tải. Bạn có thể bỏ qua một phiên bản rồi chọn **Hiện lại** khi cần.
- Mặc định Smooth Pro kiểm tra GitHub sau khi mở app và mỗi 6 giờ. App tạm dừng tự kiểm tra khi chơi game, trình chiếu hoặc pin yếu. Bạn có thể tắt kiểm tra tự động hoặc thông báo trên ô Home.
- Tải nền mặc định tắt. Chọn **Cập nhật ngay** để tải và cài, hoặc **Cài ngay** nếu gói đã được xác minh. Đóng bảng khi đang tải để cài sau.
- Smooth Pro kiểm tra dung lượng MSI, SHA-256 và chữ ký riêng của bản cập nhật. App sao lưu cài đặt, trả lại Taskbar cho Windows và tự mở lại khi Windows Installer hoàn tất.

## 1.1.0 — Start folders, Taskbar controls and resource monitoring

### English

**[Download Smooth Pro 1.1.0 for Windows 11 x64 (MSI)](https://github.com/100dayvibecoding/smooth-pro/releases/download/v1.1.0/Smooth-Pro-1.1.0-x64.msi)**

#### Start folders

- Drag a pinned app between tiles to reorder it, or hold it over another app to create a folder. Rename with **F2**, move with **Ctrl + arrow keys**, open with **Enter** and return with **Esc**. On touchscreens, swipe to scroll and hold a pin before dragging.
- Right-click a pin to move it into a folder, move it out or dissolve the folder. Search includes apps inside folders. Start follows Taskbar pins until your first edit and remembers an intentionally empty list.

#### Taskbar and Bluetooth

- Move, lock or hide the Resource cluster as one tile. It remembers your selected metrics and its position when you switch layouts or open a saved preset.
- Taskbar dragging, arrow buttons and the right-click menu follow the same alignment rules. Per-screen selections now apply inside the cluster.
- Each Bluetooth battery has its own icon and low-battery colour. In **Settings → System tray**, choose **Show first** for devices you want to keep visible. Click **+N** to see the others.
- New profiles place Home and apps on the left, with CPU, RAM, Network, AI and music on the right when available. Taskbar space is reserved from the first run. You can enable startup on the welcome screen.

#### Resources, AI limits and Diagnostics

- Open a card in Resources for CPU, RAM, Disk, Network or AI details. Return with Back or Esc. Bluetooth in overflow opens the device list.
- Sample only requested metrics, refresh disk space separately and list the busiest processes only in CPU and RAM details. Resume with fresh measurements after games.
- Refresh an AI source directly on its card. See the source, age and estimated values after a reset. A slow custom source can finish independently.
- Check Startup, screen scaling, Taskbar work areas and last readings under Settings → Diagnostics. Preview the summary before copying. The MSI edition links to GitHub Releases from About.

#### Music and appearance

- Choose Spotify or another player under **Settings → Widgets → Music** or below the album cover. Smooth Pro remembers the preference, follows Windows while the player is away and switches back when it returns.
- Compare two built-in or saved presets in **Settings → Appearance → Presets**. Each screen shows how many app buttons fit, which widgets shrink and how many items move into the menu. Try either layout for 15 seconds and press **Esc** to revert.

### Tiếng Việt

**[Tải Smooth Pro 1.1.0 cho Windows 11 x64 (MSI)](https://github.com/100dayvibecoding/smooth-pro/releases/download/v1.1.0/Smooth-Pro-1.1.0-x64.msi)**

#### Thư mục trong Start

- Kéo app đã ghim vào giữa hai ô để đổi thứ tự hoặc giữ trên một app khác để tạo thư mục. Dùng **F2** để đổi tên, **Ctrl + phím mũi tên** để di chuyển, **Enter** để mở và **Esc** để quay lại. Trên màn hình cảm ứng, vuốt để cuộn và nhấn giữ trước khi kéo.
- Nhấp chuột phải để chuyển app vào hoặc ra khỏi thư mục, hoặc giải tán thư mục. Search tìm được app bên trong thư mục. Start dùng danh sách ghim của Taskbar đến lần chỉnh đầu tiên và nhớ cả khi bạn bỏ ghim hết.

#### Taskbar và Bluetooth

- Di chuyển, khóa hoặc ẩn **Cụm tài nguyên** như một ô. Ứng dụng nhớ các chỉ số đã chọn và vị trí của cụm khi đổi bố cục hoặc mở preset đã lưu.
- Kéo trên Taskbar, dùng mũi tên và menu chuột phải đều áp dụng cùng quy tắc căn lề. Tùy chọn từng màn hình áp dụng cho cả chỉ số trong cụm.
- Mỗi thiết bị Bluetooth có icon riêng. Chỉ thiết bị sắp hết pin hiện màu đỏ. Vào **Cài đặt → System tray → Ưu tiên hiển thị** để ghim thiết bị, bấm **+N** để xem các thiết bị còn lại.
- Với hồ sơ mới, Home và app nằm bên trái. CPU, RAM, Mạng, AI và Nhạc nằm bên phải khi có dữ liệu. **Giữ chỗ cho Taskbar** bật sẵn. Bạn có thể bật **Mở cùng Windows** trên màn chào.

#### Tài nguyên, hạn mức AI và Chẩn đoán

- Bấm từng thẻ trong Tài nguyên để xem chi tiết CPU, RAM, Disk, Mạng hoặc hạn mức AI. Dùng nút quay lại hoặc Esc để về bảng tổng. Bluetooth trong menu tràn mở danh sách thiết bị.
- Chỉ lấy mẫu các chỉ số cần dùng, đọc dung lượng Disk theo lịch riêng và chỉ liệt kê tiến trình khi mở chi tiết CPU hoặc RAM. Lấy mẫu mới khi thoát game.
- Làm mới từng nguồn ngay trên thẻ hạn mức AI. Xem nguồn, thời điểm đọc và giá trị ước tính sau khi reset. Nguồn tùy chỉnh chậm cập nhật độc lập.
- Vào Cài đặt → Chẩn đoán để kiểm tra Startup, DPI, vùng giữ chỗ Taskbar và lần cập nhật gần nhất. Xem trước tóm tắt rồi sao chép. Bản MSI có nút mở GitHub Releases trong Giới thiệu.

#### Nhạc và giao diện

- Chọn Spotify hoặc trình phát khác tại **Cài đặt → Widget → Nhạc** hoặc ngay dưới ảnh bìa. Smooth Pro nhớ nguồn ưu tiên, tạm theo Windows khi nguồn đó đóng rồi tự chuyển lại khi nguồn xuất hiện.
- So sánh hai preset có sẵn hoặc đã lưu trong **Cài đặt → Giao diện → Preset**. Xem số app vừa khung, widget bị thu gọn và số mục chuyển vào menu trên từng màn hình. Thử từng bố cục trong 15 giây và nhấn **Esc** để hoàn tác.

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
