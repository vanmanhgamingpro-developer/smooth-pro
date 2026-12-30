# Smooth Pro · Kế hoạch sau 1.0.8

Ngày rà soát 29/12/2026 · Windows 11 x64 · Bản phát hành mốc [v1.0.8](https://github.com/100dayvibecoding/smooth-pro/releases/tag/v1.0.8) · commit `d678993`

**Ưu tiên sửa thao tác sắp xếp và ẩn Cụm tài nguyên.** Đây là hai lỗi đã tái hiện được bằng mã của 1.0.8. Tính năng lớn tiếp theo là tạo thư mục trong Start theo [yêu cầu #2](https://github.com/100dayvibecoding/smooth-pro/issues/2). Các số phiên bản bên dưới là mốc đề xuất.

| Mốc | Người dùng nhận được gì | Điều kiện chuyển bước |
|---|---|---|
| **1.0.9 · Sửa lỗi** | Di chuyển cả cụm, nhớ đúng các chỉ số, phân biệt pin từng thiết bị | Đúng toàn bộ ca sắp xếp, vượt qua kiểm tra cài mới, nâng cấp và giữ chỗ Taskbar |
| **1.0.10 · Hiệu năng** | Giảm lấy mẫu thừa, phản hồi nhanh sau khi thoát game, thấy lý do một tính năng đang tạm dừng | Đo lại cùng cấu hình với 1.0.8, xác nhận dữ liệu cập nhật khi cần |
| **1.1.0 · Start** | Tạo, đặt tên, di chuyển thư mục và sắp xếp từng app đã ghim | Nâng cấp giữ đủ pin, dùng được với chuột, cảm ứng, bàn phím và IME tiếng Việt |
| **Sau 1.1.0** | Mở chi tiết tài nguyên, xem thời điểm cập nhật quota, chọn nguồn nhạc, chia sẻ preset | Chọn từng tính năng theo phản hồi và chi phí đã đo |

## 1. Bằng chứng ở bản hiện tại

Đã chạy cùng bài thử trên hai bản mã nguồn độc lập. Một bản lấy từ tag 1.0.8. Bản còn lại chứa các thay đổi cục bộ cho lần cài đầu và thao tác kéo qua vùng căn lề. Hai bản cho cùng kết quả ở cả 31 tổ hợp.

| Thao tác trong mô hình sắp xếp | Ca sai / tổng số | Mục tiêu |
|---|---:|---:|
| Dịch Cụm tài nguyên sang phải qua Media | 30 / 31 | 0 / 31 |
| Dịch Media sang trái qua cụm | 16 / 31 | 0 / 31 |
| Ẩn rồi hiện cả cụm trong danh sách thứ tự | 30 / 31 | 0 / 31 |
| Đổi chỗ hai ô kề nhau khi đã tách các chỉ số | 0 / 160 | 0 / 160 |

**Cách lặp lại.** Bắt đầu với thứ tự Home, Apps, CPU, RAM, Disk, Mạng, AI, Media, Tray, Status. Ô Media có tên **Nhạc** trong giao diện tiếng Việt. Ghim tray bên phải. Chọn lần lượt mọi tập có ít nhất một trong năm chỉ số. Mỗi thao tác bắt đầu từ cấu hình gốc của ca đó. Gọi thao tác dịch ô như Settings, chạy `Config::repair`, rồi so thứ tự hiển thị với phép đổi hai ô kề nhau. Với thao tác ẩn và hiện, so lại từng lựa chọn bằng `resource_shows`. Đây là số ca kiểm thử logic. Tần suất người dùng gặp lỗi cần được đo riêng.

**Cách tạm dùng trên 1.0.8.** Trong **Cài đặt → Taskbar**, tắt **Cụm tài nguyên**. Ở **Thứ tự từ trái sang phải**, kéo **Nhạc** lên trước chỉ số đầu tiên của cụm rồi bật gộp lại. Kết quả đúng ở 31/31 tổ hợp với bố cục trên.

**Nguyên nhân.** Khi vẽ, `Bar::arranged` lấy vị trí của chỉ số đầu tiên đang hiển thị và dùng `Memory` làm đại diện. Vì vậy, dòng đại diện trong Settings ghi **RAM** kể cả khi người dùng chỉ chọn CPU. Khi dịch ô, chương trình chỉ di chuyển mục RAM trong danh sách gốc. CPU hoặc Disk còn đứng trước Media có thể kéo cả cụm về chỗ cũ. Khi hiện lại cụm, `toggle_widget(Memory)` bỏ cờ ẩn của mọi thành phần có trong danh sách. Ví dụ, Disk đang ẩn lại xuất hiện. [Cấu hình và thứ tự](../crates/core/src/config.rs) · [Danh sách trong Settings](../crates/shell/src/views/settings.rs) · [Bố cục theo màn hình](../crates/shell/src/layout.rs)

## 2. Đợt 1.0.9

### Sửa thứ tự và lựa chọn trong cụm

1. Chuyển các ca đã tái hiện thành test hồi quy ở `smooth-core`. Thêm cấu hình cũ chỉ có CPU, thiếu RAM, cụm chỉ có AI và cấu hình có đủ năm chỉ số nhưng ẩn hết.
2. Cho cụm một vị trí và trạng thái hiển thị riêng. Khi đọc cấu hình cũ, lấy vị trí chỉ số đầu tiên đang hiện. Lưu riêng danh sách chỉ số đã chọn. Khi tách cụm, khôi phục thứ tự và vị trí của từng ô trước khi gộp.
3. Dùng cùng một quy tắc cho kéo trực tiếp, kéo trong Settings, mũi tên, menu chuột phải và preview. Dòng đại diện mang tên **Cụm tài nguyên**. Mục **Thành phần trong cụm** điều khiển từng chỉ số.
4. Sau khi kéo, lưu vị trí theo vùng trái, giữa hoặc phải. Tôn trọng ô bị khóa, tray ghim phải, widget bị ẩn trên từng màn hình và hàng thứ hai. Khi hết chỗ, giữ đường mở menu tràn.

**Nghiệm thu.** 62/62 ca dịch cụm và 31/31 ca ẩn hiện đúng. 160 ca ô rời vẫn đạt. Lặp lại sau lưu, mở lại, Undo và hủy preview. Đối chiếu thanh thật với Settings khi Media tạm biến mất và khi AI có dữ liệu trở lại. [Đường xử lý thao tác](../crates/shell/src/input.rs) · [Menu chuột phải](../crates/shell/src/views/menu.rs) · [Preview và Undo](../crates/shell/src/editor.rs)

### Hiển thị đúng pin Bluetooth

- Trong System tray, mã hiện tại ghép các phần trăm sau icon của thiết bị đầu tiên. Tile riêng đã vẽ từng icon nhưng lại tô cảnh báo cả hàng nếu một thiết bị còn tối đa 15%. Dùng chung cách hiển thị **icon + %** cho từng thiết bị. Chỉ đánh dấu thiết bị sắp hết pin. Khi hẹp, ưu tiên thiết bị được ghim và đưa phần còn lại vào **+N**.
- Khi tắt Bluetooth, xóa số pin cũ ngay. Khi kết nối lại, cập nhật một lần và loại kết quả trả muộn từ lượt trước. Đối chiếu thiết bị theo định danh ổn định nếu Windows cung cấp. Chỉ chuyển tên và icon cũ khi ghép được duy nhất một thiết bị.
- Thử chuột 12%, bàn phím 80%, tai nghe 90%, hai thiết bị trùng tên, thiết bị chưa báo pin, tắt Bluetooth từ Windows và từ Smooth Pro. Kiểm tra cả tile riêng lẫn tray ở 125% và 150% DPI. [Dữ liệu Bluetooth](../crates/platform/src/net.rs) · [Tile riêng](../crates/shell/src/views/bar.rs) · [System tray](../crates/shell/src/views/system_tray.rs)

### Kiểm tra trước khi phát hành

Mã cục bộ hiện có bố cục mới cho lần cài đầu. Home chỉ hiện icon, Apps căn trái, các chỉ số và Nhạc nằm về bên phải, Disk ban đầu ẩn. Dùng `Config::first_run` khi chưa có tệp cấu hình. Mặc định bật **Giữ chỗ cho Taskbar** và đặt **Tự động ẩn** ở **Không**. **Mở cùng Windows** mặc định tắt, người dùng có thể bật ở màn chào. [Màn chào](../crates/shell/src/views/welcome.rs)

| Tình huống | Kết quả cần thấy |
|---|---|
| Cài mới, máy đã có config cũ, nâng cấp từ MSI 1.0.7 và 1.0.8 khi app đang mở | Chỉ hồ sơ mới nhận bố cục lần đầu. Giữ lựa chọn của người nâng cấp, bao gồm Startup, pin, Home, avatar và vị trí |
| Bật hoặc tắt Mở cùng Windows, tắt trong Windows Startup Apps, Explorer khởi động chậm | Sau 10 lượt đăng nhập, chỉ có một Taskbar Smooth Pro khi được phép. Khi Windows đã tắt Startup, app tôn trọng lựa chọn đó |
| Giữ chỗ bật, **Thay Taskbar của Windows** bật, **Tự động ẩn** đặt ở **Không** | Sau đăng nhập, restart Explorer, sleep/wake hoặc tháo màn hình, cửa sổ maximized chừa đúng chiều cao trên mỗi màn hình |
| Game fullscreen, video F11 và cửa sổ maximized | Fullscreen được nhường chỗ. Khi thoát, vùng làm việc và phím tắt trở lại. Thử thêm Alt+Tab 20 lần trên hai màn hình |
| Home và thông báo, Alt+Tab, Hiện desktop, Chrome nhiều profile | Popup tắt đúng lựa chọn, nút × đóng đúng cửa sổ, lần bấm **Hiện desktop** tiếp theo khôi phục cửa sổ, avatar và thứ tự ổn định khi mở lại |
| Cảm ứng và tiếng Việt | Vuốt dọc trong Start, Home, Settings và Quick Settings cuộn được. Nhấn nhanh vẫn chọn, kéo ngang vẫn chỉnh slider. Gõ Telex, Backspace, Enter và Esc đúng trong Search |

Chạy thử MSI trong máy ảo hoặc tài khoản thử. Dùng máy thật cho cảm ứng, Bluetooth, game và nhiều màn hình. Thử thanh trên và dưới, kiểu ô rời và thanh liền sát mép, 1366×768 đến 4K ở mức DPI phù hợp. Kiểm tra riêng hai màn hình lệch DPI. [Startup](../crates/shell/src/install.rs) · [Vùng làm việc](../crates/platform/src/taskbar.rs) · [Luồng app](../crates/shell/src/app.rs) · [MSI](../installer/Smooth.wxs)

## 3. Đợt 1.0.10 · Hiệu năng và khả năng tự kiểm tra

**Quan sát trên máy đang dùng.** Trong 591 giây, hai tiến trình Smooth Pro 1.0.8 dùng tổng 20,09 giây CPU, tương đương 0,28% công suất của 12 bộ xử lý logic. Private memory cộng gộp ở đầu và cuối lần lượt là 82,14 và 83,96 MiB. Máy vẫn làm việc trong lúc đo. Cần đo lại trong điều kiện kiểm soát để kết luận về mức dùng khi nghỉ và xu hướng bộ nhớ.

| Ưu tiên | Phát hiện trong mã | Thay đổi và cách đo |
|---|---|---|
| P1 · Disk | `Sampler::sample_on` đọc cả đĩa và mạng ở mỗi lần lấy mẫu. Cụm chỉ có AI cũng có thể được tính như có RAM. | Tính danh sách dữ liệu cần dùng theo màn hình, panel và cảnh báo. Đếm số lần đọc đĩa trong 5 phút. Mục tiêu là 0 lượt đọc định kỳ của bộ lấy mẫu nếu cả widget, panel và cảnh báo Disk đều tắt. Đo lại ngay khi mở Disk. |
| P1 · CPU/RAM | Mở cụm dùng chung mã `Memory` với panel RAM. Worker có thể liệt kê sáu tiến trình dù cụm chỉ hiện số tổng. | Chỉ đọc danh sách tiến trình khi đang xem chi tiết CPU/RAM. Tách nhịp dung lượng đĩa khỏi tốc độ mạng và hoạt động ổ đĩa. |
| P1 · Bluetooth và game | Lịch mỗi phút có thể gửi yêu cầu đọc thiết bị trong game. Khi mở Bluetooth còn có lịch 10 giây. | Gộp yêu cầu cùng thời điểm. Khi Taskbar nhường toàn bộ màn hình cho game, tạm dừng lượt đọc nền. Cập nhật một lượt khi trở về desktop, giữ hẹn giờ Focus hoạt động. |
| P1 · AI | Worker đọc danh sách tệp T3 trước khi kiểm tra tùy chọn T3. Nguồn tùy chỉnh chậm có thể làm chậm cả lượt làm mới. | Chỉ dò nguồn tắt khi cần thiết lập. Tách kết quả theo nguồn, bỏ kết quả cũ đến muộn. Thử một nguồn mất mạng trong lúc hai nguồn khác có dữ liệu. |

[Điều phối tác vụ](../crates/shell/src/app.rs) · [Worker](../crates/shell/src/jobs.rs) · [Lấy mẫu Windows](../crates/platform/src/stats.rs) · [Panel tài nguyên](../crates/shell/src/views/widgets.rs)

**Đo trước và sau.** Dùng cùng máy, cấu hình, số màn hình và tần số quét. Chạy ba lượt 5 phút cho mỗi tình huống gồm desktop nghỉ, phát Spotify, chỉ bật AI, dùng pin và game fullscreen. Ghi CPU, private memory, handles, số lần đọc từng nguồn và thời gian mở panel. So sánh trung vị ba lượt. Mục tiêu ban đầu là giảm ít nhất 20% CPU trong tình huống đã xác nhận có công việc thừa. Nếu CPU nền quá thấp để so sánh ổn định, dùng số lần đọc thừa làm tiêu chí chính. Sau 50 lần mở đóng Start và Settings, kiểm tra bộ nhớ và handles có ổn định sau khi cache nóng.

**Tự kiểm tra.** Thêm mục **Cài đặt → Chẩn đoán** cho biết Startup có đang bị Windows tắt, màn hình nào đã giữ được chỗ và lần cập nhật gần nhất của từng nguồn. Cho xem bản tóm tắt trước khi sao chép. Chỉ đưa vào phiên bản, build Windows, DPI, trạng thái tính năng và mã lỗi. Thêm nút mở GitHub Releases trong **Giới thiệu** của bản MSI để người dùng chủ động cập nhật. [Giới thiệu](../crates/shell/src/views/settings.rs) · [Trang tải](https://github.com/100dayvibecoding/smooth-pro/releases/latest)

## 4. Đợt 1.1.0 · Thư mục trong Start

Người dùng muốn gom app đã ghim, tự đặt tên và di chuyển cả thư mục lẫn ứng dụng. Hiện Start dùng danh sách phẳng `start_pins`. Khi chưa tạo danh sách riêng, Start lấy pin từ Taskbar. [Issue #2](https://github.com/100dayvibecoding/smooth-pro/issues/2) · [Start](../crates/shell/src/views/start.rs) · [Điều khiển pin](../crates/shell/src/acts.rs)

1. **Sắp xếp trước.** Kéo app vào khoảng giữa hai ô để đổi chỗ. Hiện vạch chèn và tự cuộn khi kéo sát mép. Lần chỉnh đầu tạo bản riêng cho Start từ danh sách đang thấy. Phân biệt danh sách chưa thiết lập với danh sách đã cố ý bỏ ghim hết.
2. **Gom và đặt tên.** Giữ app trên tâm một app khác để hiện preview thư mục. Thả để tạo, dùng F2 hoặc menu để đổi tên. Hỗ trợ tiếng Việt có dấu, nhập bằng IME, tên dài. Cho đưa app ra ngoài hoặc giải tán thư mục và trả các app về đúng thứ tự.
3. **Thao tác tương đương.** Thêm menu **Chuyển vào thư mục**, lệnh di chuyển bằng phím, Enter để mở và Esc để quay lại. Trên cảm ứng, nhấn giữ để bắt đầu kéo, vuốt dọc để cuộn. Giữ vị trí focus khi đóng thư mục. Search tìm thấy cả app nằm trong thư mục.
4. **Dữ liệu.** Dùng ID ổn định cho thư mục, tách tên hiển thị khỏi ID. Vẫn đọc được pin cũ, hỗ trợ một cấp thư mục. Ghi thay đổi theo cơ chế lưu nguyên tử hiện có. Khi shortcut đổi ID, cập nhật tham chiếu trong thư mục. Khi app tạm biến mất, giữ vị trí để có thể liên kết lại. [Khôi phục pin](../crates/shell/src/app.rs) · [Tìm kiếm](../crates/shell/src/search.rs) · [Lưu tệp](../crates/core/src/store.rs)

**Nghiệm thu.** Thử 0, 1, 6, 7, 18 và 40 pin. Tạo hai thư mục cùng tên, đổi tên một thư mục, chuyển app qua lại rồi khởi động lại. Mỗi app giữ đúng vị trí, số lượng pin khớp và thứ tự Taskbar độc lập. Thử Esc giữa lúc kéo, lỗi ghi tệp, gỡ và cài lại app, dùng màn cảm ứng ở 150% DPI.

## 5. Tính năng kế tiếp

| Thứ tự đề xuất | Thao tác người dùng | Điều kiện đạt |
|---|---|---|
| 1 · Chi tiết tài nguyên | Bấm CPU, RAM, Disk hay Mạng ngay trong cụm, rồi Back về bảng tổng | Đúng biểu đồ và nguồn đã chọn, dùng được bằng phím. Với RAM, mở thẳng chi tiết thay vì quay vòng về cụm. |
| 2 · Hạn mức AI | Đưa thời điểm đọc thành công và nút làm mới vào từng thẻ Claude, Codex, Antigravity. Hiện nguồn dữ liệu kể cả khi vừa cập nhật. | Khi qua mốc reset mà chưa có bản đọc mới, ghi rõ giá trị ước tính. Tránh cảnh báo trùng giữa panel và Taskbar. |
| 3 · Media | Ghi nhớ nguồn ưu tiên như Spotify qua các lần khởi động, cho chọn lại khi trình duyệt cũng phát âm thanh | Khi nguồn ưu tiên tắt, chuyển về tự động và hiện tên nguồn. Khi nguồn trở lại, Play/Pause điều khiển đúng phiên. |
| 4 · Giao diện | So hai preset với số app và chiều rộng thật của mỗi màn hình | Preview thể hiện ô bị thu gọn, hoàn tác được và giữ lựa chọn Startup, vùng làm việc, tên thiết bị. |
| 5 · Windows 10 | Thử MSI 1.2.1 x64 trên Windows 10 1909, 2004 và 22H2 | Kiểm tra đủ các tình huống bên dưới trước khi công bố hỗ trợ ổn định. |

### Kế hoạch kiểm thử Windows 10 từ bản 1.2.1

Phạm vi thử nghiệm gồm Windows 10 x64 từ 1909 (build 18363) đến 22H2 (build 19045). Dùng chung MSI với Windows 11 x64. Ghi lại build bằng `winver`, mức DPI và trạng thái Transparency effects cho từng lần thử. [Issue #1](https://github.com/100dayvibecoding/smooth-pro/issues/1) · [Điều kiện cài](../installer/Smooth.wxs) · [Nền Live](../crates/shell/src/win.rs)

**Kết quả trên Windows 11 build 26300.** Bản 1.2.1 đã qua 390 bài test ở mỗi cấu hình mặc định và MSI, cùng 3 bài test phần cứng chạy riêng. Windows Installer đã đánh giá đúng 17 trường hợp mô phỏng điều kiện cài đặt và bảo trì. Trình cập nhật 1.2.0 đã xác minh được chữ ký rời của MSI và đọc đúng ghi chú tiếng Anh, tiếng Việt trong bài thử cục bộ.

**Windows 10 Pro 1909 x64, build 18363.657.** Thử trực tiếp trên VPS ngày 30/12/2026, một màn hình 1280 × 960, DPI 100%, bật Transparency effects. MSI 1.2.1 cài mới thành công với mã thoát 0. SHA-256 của bộ cài và tệp thực thi sau cài đều khớp bản build.

- Chế độ `--try` mở được trình thiết lập, tìm và chạy Notepad từ Start. Bản thử đầu che các nút trên Taskbar Windows. Edge ghim hiện chữ E và nhãn “Profile D” dù Windows chỉ trả về AppID `MSEdge`.
- Ở chế độ thay Taskbar, cả cửa sổ đã phóng to trước khi mở Smooth Pro và cửa sổ phóng to sau đó đều chừa chỗ đúng. Đã chuyển ứng dụng, xem thumbnail, mở khay icon ẩn, mở Action Center từ menu đồng hồ và dùng Hiện desktop để thu nhỏ rồi khôi phục cửa sổ. Chẩn đoán báo đúng build, trạng thái giữ chỗ, CPU, RAM và mạng. Thoát bằng `--quit` trả lại Taskbar Windows.
- Bản sửa 1.2.1 dùng vùng làm việc của Windows khi chạy song song với Explorer, tra icon theo AppID và chỉ gắn nhãn cho profile có định danh cụ thể. Đã đối chiếu SHA-256 của MSI mới trên VPS. Sau khi cập nhật, Edge ghim trên Taskbar hiển thị đúng logo và tooltip “Microsoft Edge”. Đã kiểm tra cách tính vùng làm việc bằng test tự động. Còn bước kiểm tra trực tiếp hai thanh cùng lúc với `--try` trên bản sửa.

**Kiểm thử trực tiếp.** Kiểm tra mức tối thiểu trên 1909 (18363), sau đó đối chiếu với 2004 (19041) và 22H2 (19045). Khi gặp lỗi, lưu bước tái hiện và bản tóm tắt từ **Cài đặt → Chẩn đoán**. Nếu Taskbar gốc chưa trở lại sau khi thoát, chạy `& "$env:LOCALAPPDATA\Programs\Smooth Pro\smooth.exe" --restore` trong PowerShell.

| Bước | Cách thử trên máy riêng | Điều kiện đạt |
|---|---|---|
| 1. Cài và mở thử | Cài mới trên build 18363, 19041 và 19045. Trước khi mở từ Start, chạy `& "$env:LOCALAPPDATA\Programs\Smooth Pro\smooth.exe" --try` trong PowerShell. | Taskbar gốc và phím Windows vẫn hoạt động. MSI từ chối cài mới trên build 18362. |
| 2. Giao diện | Thử Live, Wallpaper và Solid, bật tắt hiệu ứng trong suốt, đổi DPI 100–150% và kết nối thêm màn hình. | Nền đọc được, RAM và nút Ẩn hiển thị đủ. Mỗi màn hình chọn được nền phù hợp và giữ tùy chỉnh khi kết nối lại. |
| 3. Thay Taskbar | Thoát chế độ thử, mở bình thường. Phóng to cửa sổ, bật F11, mở Start, tìm bằng Telex, chuyển app bằng Alt+Tab, thử menu chuột phải của đồng hồ và tray. | Giữ chỗ đúng khi phóng to, nhường chỗ khi fullscreen. Action Center mở được. Kiểm tra cả icon đang chạy trước khi mở Smooth Pro và icon mở sau. |
| 4. Khởi động và phục hồi | Thử Start with Windows bật và tắt, đăng nhập lại, restart Explorer, sleep/wake, thoát và chạy `smooth.exe --restore`. | Khi bật, Smooth Pro mở đúng một lần lúc đăng nhập. Khi tắt, app không tự mở. Taskbar và vùng làm việc của Explorer phục hồi được. |
| 5. Nâng cấp và gỡ | Nâng cấp từ 1.2.0 trên Windows 11. Trên Windows 10 thử cài lại 1.2.1 và kiểm tra cập nhật. Sau đó gỡ MSI. | Cài đặt cá nhân được giữ khi nâng cấp. Sau khi gỡ, shortcut Startup và Taskbar của Smooth Pro được dọn, Explorer hoạt động bình thường. |

## 6. Kiểm tra từng bản

- **Đã chạy trên mã cục bộ** với Rust 1.99.1, ngày 29/12/2026. Kiểm tra định dạng, Clippy với cảnh báo tính là lỗi và `git diff --check` đều đạt. Mỗi cấu hình test đạt 246 ca và bỏ qua một ca cần máy từng chạy game. Chạy riêng ca đó trên máy này cũng đạt. Hai lỗi cụm được tìm bằng bài thử bổ sung bên ngoài bộ test hiện có.
- **Trước khi phát hành** chạy lại CI, test hồi quy mới, so ảnh render sáng/tối bằng English, tiếng Việt và Polish, sau đó thử cài, nâng cấp, gỡ MSI và phục hồi Taskbar Windows. Lưu kết quả theo phiên bản, DPI và loại thiết bị. [Quy ước dự án](../CONTRIBUTING.md) · [CI](../.github/workflows/ci.yml) · [Release](../.github/workflows/release.yml)

```powershell
$env:RUSTFLAGS = '-Dwarnings'
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked --keep-going
cargo test --workspace --locked
cargo test --workspace --locked --features smooth-shell/msi
```

## 7. Kết quả triển khai cục bộ đến 1.1.0

Ngày 30/12/2026 theo giờ Việt Nam. Bản 1.1.0 tích hợp cả ba đợt và bốn mục đầu của phần 5. Các số liệu trong phần 1 và phần 3 ở trên là mốc ban đầu. Các bước kiểm tra cài đặt và thiết bị thật còn chờ ở cuối phần này.

| Mốc | Phạm vi đã triển khai | Kết quả kiểm tra |
|---|---|---|
| 1.0.9 | Bố cục lần đầu, vị trí và trạng thái riêng của Cụm tài nguyên, pin Bluetooth theo thiết bị | Đạt 62/62 ca di chuyển cụm và Media, 31/31 ca ẩn rồi hiện, 160/160 ca đổi ô rời sau khi lưu và đọc lại TOML. Kiểm tra thêm khóa, căn lề và lựa chọn theo màn hình. |
| 1.0.10 | Lấy mẫu theo nhu cầu, chi tiết CPU/RAM/Disk/Mạng, hạn mức AI theo nguồn, Chẩn đoán | Kiểm tra 32 tổ hợp chỉ số, kết quả trả muộn, nguồn chậm, giữ lần đọc gần nhất khi gặp lỗi và nội dung tóm tắt trước khi sao chép. |
| 1.1.0 | Thư mục Start, ưu tiên nguồn nhạc, so sánh preset | Kiểm tra 0, 1, 6, 7, 18 và 40 pin, thư mục trùng tên, shortcut đổi ID, tệp đang bị khóa và lưu lại. Kiểm tra chuyển nguồn khi Spotify vắng mặt và trở lại. Mô phỏng 40 app trên hai màn hình và đối chiếu số mục tràn với menu thật trong mã. |

### Kiểm tra mã và giao diện

- Trên 1.1.0, `cargo fmt`, Clippy với `-Dwarnings` và `git diff --check` đều đạt. Hai lượt test workspace mặc định và `smooth-shell/msi` mỗi lượt đạt 279 ca, 0 lỗi và bỏ qua 1 ca. Ca `games_windows_has_seen_are_listed` chạy riêng với `--ignored` cũng đạt.
- Đã kiểm tra ảnh render bằng bản release với dữ liệu mẫu, gồm Start, đổi tên có IME, chọn nguồn nhạc, so sánh preset, tooltip, Chẩn đoán, Taskbar, Bluetooth, Cụm tài nguyên và hạn mức AI. Các ảnh bao gồm giao diện sáng và tối, tiếng Việt, English và Polish, ở 125% và 150% DPI.
- Lần đọc Bluetooth trên máy mất 89 ms, thấy 2 thiết bị đã ghép đôi, trong đó 1 thiết bị đang kết nối có số pin. Ảnh kiểm tra 4 thiết bị dùng dữ liệu mẫu với chuột 12%, bàn phím 80%, tai nghe 90% và gamepad 35%. Chỉ chuột hiện màu cảnh báo.

### Hiệu năng

Đo riêng bộ lấy mẫu ở bản debug, mỗi cấu hình chạy 3 lượt × 5 phút với nhịp 2 giây. Thời gian trong bảng là trung vị tổng thời gian chạy bộ lấy mẫu trong 5 phút. Số lần đọc đếm theo lượt gọi hàm lấy dữ liệu.

| Cấu hình | 1.0.8 | 1.0.10 |
|---|---|---|
| Bố cục mặc định mới, Disk ẩn | 150 lượt đọc dung lượng và 150 lượt đọc hoạt động ổ đĩa, 97,302 ms | 0 lượt cho cả hai, 35,997 ms |
| Hiện dung lượng Disk | 150 lượt đọc dung lượng, 121,925 ms | 10, 9 và 10 lượt đọc dung lượng qua ba lần đo, 0 lượt đọc hoạt động, 31,216 ms |
| Cụm chỉ bật AI | 150 lượt cho mỗi nhóm CPU, RAM, Disk và Mạng | 0 lượt cho cả bốn nhóm |

Đo render ngoài màn hình bằng bản debug, tiếng Việt, 125% DPI. Sau 20 lượt làm nóng, lấy trung vị 50 lượt trong cùng tiến trình. Start và Settings lần lượt mất 6,222 và 8,501 ms ở 1.0.8, 6,218 và 8,380 ms ở 1.1.0. Trên 1.1.0, Start có thư mục mất 6,271 ms và so sánh preset với 40 app mất 9,839 ms. Số handle ở đầu và cuối mỗi đợt đều là 246. Mức CPU toàn ứng dụng và thời gian mở cửa sổ thật cần đo riêng.

### Bộ cài Windows 11 x64

Đã build MSI cài theo tài khoản người dùng, yêu cầu Windows 11 x64 build 22000 trở lên. Đã đối chiếu payload trích từ MSI 1.1.0 với bản release. Cả `SmoothExe` và `SmoothMaintenance` trùng SHA-256 với `target/release/smooth.exe`. WiX báo 0 lỗi và 2 cảnh báo về cho phép nâng cấp cùng phiên bản (ICE61) và thư mục cài theo người dùng (ICE91).

Các mã SHA-256 bên dưới dành cho bản build cục bộ. GitHub Actions build lại MSI khi nhận tag. Khi tải từ GitHub, hãy đối chiếu với mã SHA-256 của tệp trên [Release 1.1.0](https://github.com/100dayvibecoding/smooth-pro/releases/tag/v1.1.0).

| Tệp cục bộ trong `out/` | SHA-256 |
|---|---|
| `Smooth-Pro-1.0.9-x64.msi` | `59C6B105DFFF980144FC4A96D2BE2A5DAFBFBFEFC0AB861E40640638D7385001` |
| `Smooth-Pro-1.0.10-x64.msi` | `0970F0B2E7B6E981D209756B6444B6ED7322DC7249E08827F51D7988AD244B17` |
| `Smooth-Pro-1.1.0-x64.msi` | `68BDEC985E2F0C7706F558AC5A81FB3A88A422F527653867CCAFAEB52182847B` |

### Các ca còn chờ trước khi phát hành

- **Máy ảo hoặc tài khoản thử.** Cài mới, nâng cấp từ 1.0.7 và 1.0.8 khi đang chạy, gỡ MSI và kiểm tra khôi phục Taskbar Windows. Lặp 10 lần đăng nhập, thử restart Explorer, sleep/wake và kiểm tra giữ chỗ sau mỗi lượt. Phiên kiểm tra hiện tại thiếu môi trường Windows cô lập.
- **Thiết bị thật.** Đối chiếu vuốt, nhấn giữ và gõ Telex trên màn hình cảm ứng, kết nối lại Bluetooth, nhiều màn hình lệch DPI, game fullscreen, F11, Alt+Tab và điều khiển Spotify khi trình duyệt cùng phát. Đo CPU, bộ nhớ và thời gian mở panel trong các tình huống ở phần 3, gồm máy dùng pin.
- **Windows 10.** Đã thử cài mới và sử dụng các chức năng chính trên build 18363.657. Còn các ca đăng nhập lại, fullscreen, nhiều màn hình, gỡ cài đặt và thử trực tiếp trên build 19041, 19045 theo phần 5. Trạng thái hiện tại là hỗ trợ thử nghiệm.
