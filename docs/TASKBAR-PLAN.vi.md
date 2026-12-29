# Smooth Tray · Kế hoạch tùy chỉnh Taskbar

Bản thiết kế dựa trên Smooth Tray 0.5.1 x64 và hai ảnh chụp ngày 26/12/2026. Các đường dẫn có nhãn **Đề xuất** mô tả giao diện dự kiến. Các con số về kích thước dùng đơn vị giao diện, trừ khi ghi rõ pixel màn hình.

## 1. Bản đầu tiên nên đem lại điều gì?

| Việc muốn làm | Thao tác đề xuất | Kết quả nhìn thấy |
|---|---|---|
| Bỏ hẳn ô chào bên trái | Chuột phải ô Home → **Ẩn ô Home** | Start trở thành ô đầu trong bố cục ở ảnh. Cả hàng tự căn giữa lại. |
| Chỉ bỏ dòng chào | Chuột phải ô Home → **Ẩn khi trống** | Nhạc, hẹn giờ và những trạng thái đã chọn vẫn hiện khi cần. |
| Giữ lời chào và giấu tên | Cài đặt → Taskbar → Ô Home → **Hiện tên** | Dòng chữ còn “Chào buổi tối”. |
| Chỉnh kính theo hình nền xanh | Cài đặt → Giao diện → Taskbar → **Màu nền**, **Độ đục nền**, **Blur** | Thấy ngay kết quả trên Taskbar. Chữ và icon giữ độ rõ. |
| Tách Chrome | Chuột phải icon Chrome → **Tách theo profile** | Mỗi nhóm profile nhận diện được có icon riêng, có thể đặt tên và màu. |
| Gom Chrome cho gọn | Tắt **Tách theo profile** | Các cửa sổ trình duyệt Chrome thông thường nằm dưới một icon. Menu vẫn liệt kê từng nhóm. |
| Chọn thẳng từng cửa sổ | Cài đặt → Taskbar → Ứng dụng → Chrome → **Từng cửa sổ** | Một lần bấm chọn đúng cửa sổ. Khi hết chỗ, các nút còn lại vào **Thêm app**. |

**Preset đề xuất cho ảnh này là Gọn & xanh đêm.** Bắt đầu với ô rời, Home ẩn hoàn toàn, Chrome theo profile, màu nền `#101C32`, độ đục lớp màu 56%, viền trắng 12%, Accent `#83ABFF`, Blur mặc định của Live. Giữ căn giữa cả hàng, System tray cùng hàng, size Small, icon 28, khoảng cách 9. Panel dùng nền đậm hơn ở mức 82%. Đây là các giá trị để thử trước khi lưu.

### Hiện trạng đã kiểm tra

- **Nền.** Trong 0.5.1, chuột phải ô lời chào → **Cài đặt → Giao diện → Hiệu ứng kính**. Có Theme, Nền (Live, Hình nền, Màu đặc), Độ đậm và Màu nhấn. Máy đang dùng Dark, Live và `tint ≈ 0,79`. Thanh Độ đậm chạy từ 0,30 đến 0,95. Giá trị 0,79 là mức pha màu ở đầu dải chuyển sắc, còn đầu kia xấp xỉ 0,87 trong Dark. Kéo sang trái để kính bớt đậm. Mức 0,56 nằm khoảng 40% chiều dài thanh trượt tính từ trái. Màu nhấn ảnh hưởng sắc kính, còn màu nền HEX độc lập và mức Blur nằm trong phần đề xuất. [Settings](../crates/shell/src/views/settings.rs#L314) · [Slider](../crates/shell/src/input.rs#L727) · [Palette](../crates/shapes/src/color.rs#L169)
- **Home.** Ô đầu vừa hiển thị lời chào lúc rảnh, vừa hiển thị trạng thái và làm điểm mở một số panel. Mục **Bảng Home** hiện điều khiển nội dung bên trong. Để trống **Chung → Tên hiển thị** sẽ lấy lại tên tài khoản Windows. Mã hiện tại bắt buộc giữ Home trong thứ tự, nên menu ẩn widget bỏ qua ô này. [Lời chào](../crates/shell/src/views/bar.rs#L469) · [Cấu hình](../crates/core/src/config.rs#L118) · [Menu](../crates/shell/src/views/menu.rs#L90)
- **Bố cục.** Máy đang căn **Cả hàng** dưới màn hình, System tray ở cùng hàng, widget dạng gọn. Disk, CPU và RAM đang ẩn theo cấu hình. Thứ tự đã lưu vẫn có vị trí cho cả ba. Mọi preview phải đọc cấu hình đang sử dụng, kể cả trạng thái ẩn.
- **Chrome.** Ảnh có hai logo Chrome liền nhau giữa VS Code và Brave. Dùng thư viện của bản hiện tại để đọc danh sách cửa sổ, app và pin của Windows rồi chạy lại đúng chuỗi ghép nhóm. Tại thời điểm đo, 5 cửa sổ trả về 4 AppUserModelID (AUMID), cuối cùng thành 2 nút. A–D dưới đây là ký hiệu ẩn danh để tái hiện tình huống. [Nhận diện cửa sổ](../crates/platform/src/wins.rs#L98) · [Ghép nhóm](../crates/shell/src/app.rs#L1307) · [Quy tắc đối chiếu](../crates/core/src/tasks.rs#L53)

| Nhóm thử | Cửa sổ | Cách 0.5.1 tìm app | Nút đang nhận |
|---|---:|---|---|
| A | 2 | Mã trùng app trong danh sách Windows | Chrome chung |
| B | 1 | Có mã riêng, rơi về so khớp theo file chạy | Chrome chung |
| C | 1 | Có mã riêng, rơi về so khớp theo file chạy | Chrome chung |
| D | 1 | Mã khớp shortcut đã ghim | Chrome có shortcut riêng |

**Một icon đang chứa 4 cửa sổ thuộc 3 nhóm. Icon có shortcut riêng chứa 1 cửa sổ.** AUMID cho biết cách Windows nhận diện nhóm. Chromium có thể thêm thông tin profile vào mã và có trường hợp profile mặc định dùng mã cơ sở. Số mã chỉ dùng làm căn cứ phân nhóm cửa sổ, tên và số tài khoản đăng nhập nằm ngoài phép đo này. [Microsoft về AppUserModelID](https://learn.microsoft.com/en-us/windows/win32/shell/appids) · [Cách Chromium tạo mã trên Windows](https://chromium.googlesource.com/chromium/src.git/+/main/chrome/browser/shell_integration_win.cc#83)

### So sánh trực tiếp với bố cục trong ảnh

```text
0.5.1       [Lời chào] [Start · … · Chrome A+B+C · D · …]       [Mạng] [Codex] [Tray] [Giờ]
Gộp chung              [Start · … · Chrome A+B+C+D · …]         [Mạng] [Codex] [Tray] [Giờ]
Theo profile           [Start · … · A×2 · B · C · D · …]         [Mạng] [Codex] [Tray] [Giờ]
Từng cửa sổ            [Start · … · A1 · A2 · B · C · D · …]    [Mạng] [Codex] [Tray] [Giờ]
```

Trong ảnh, ô chào chiếm khoảng 154 px và khoảng hở kế bên xấp xỉ 8 px. Mỗi vị trí app rộng 42 đơn vị × 0,88 ở Small, xấp xỉ 37 px với tỉ lệ màn hình trong ảnh. Ẩn Home và tăng từ 2 lên 4 icon có thể **tiết kiệm khoảng 88 px chiều ngang**, tương đương mỗi bên rộng thêm 44 px khi căn giữa. Đo lại sau khi render thật vì DPI, bề rộng số và nội dung đang chạy có thể đổi. [Kích thước ô app](../crates/shell/src/views/bar.rs#L16) · [Hệ số Small](../crates/core/src/config.rs#L66)

## 2. Tổ chức Cài đặt để tìm đúng tùy chọn

Giữ các trang hiện có. Trên mỗi trang đặt nhóm **Thường dùng** trước và mở chi tiết theo nhu cầu. Bấm chuột phải vào thành phần nào thì menu ưu tiên thao tác của thành phần đó.

| Đường dẫn đề xuất | Các điều khiển chính |
|---|---|
| **Giao diện → Taskbar** | Preset, màu nền, độ đục, Blur, bo góc, viền, bóng, màu nhấn |
| **Giao diện → Panel** | Dùng chung với Taskbar hoặc chọn nền riêng cho Start, Home, menu, Settings |
| **Taskbar → Bố cục** | Căn hàng, căn Start + app, kéo thứ tự, khoảng cách, giới hạn chiều rộng, cách xử lý thiếu chỗ |
| **Taskbar → Ô Home** | Cách hiển thị, tên, nội dung khi rảnh, trạng thái ưu tiên, vị trí thông báo |
| **Taskbar → Ứng dụng** | Quy tắc nhóm chung, ngoại lệ từng app, Chrome, dấu active, click, hover, pin |
| **Taskbar → Widget** | Ẩn/hiện, thứ tự, kiểu số, ngưỡng màu, mức ưu tiên, giao diện riêng |
| **System tray** | Ghim icon, thứ tự, tràn, đồng hồ, âm lượng, mạng, ngôn ngữ, lịch |
| **Bảng Home** | Nội dung khi mở bảng và lựa chọn hiện tên trong tiêu đề |
| **Giao diện → Preset** | Lưu bản riêng, khôi phục, nhập/xuất, quy tắc theo màn hình và ngữ cảnh |

- **Tìm nhanh.** Gõ “độ mờ”, “trong suốt”, “opacity”, “blur”, “mau nen”, “lời chào”, “Home”, “Chrome”, “profile”, “gộp”, “tách” hoặc “căn giữa”. Kết quả mở đúng trang, cuộn tới dòng và đánh dấu tạm thời. Hỗ trợ tìm tiếng Việt có dấu và bỏ dấu.
- **Tìm lại phần đã ẩn.** Đặt **Hiện lại ô Home**, **Widget đã ẩn** và **Ứng dụng đã ẩn** trong Bố cục. Mở Smooth từ Start lần nữa cũng dẫn vào Cài đặt khi app đang chạy. Dùng cùng một giá trị cho nút tắt nhanh và trang chi tiết. [Điểm vào hiện tại](../crates/shell/src/main.rs#L31)
- **Điều chỉnh.** Slider có giá trị trực tiếp, nhập số bằng bàn phím, mũi tên từng bước và nút khôi phục ở từng dòng. Đặt tên **Độ đục nền** cùng chú thích “Kéo sang trái để thấy nền rõ hơn”. Hiển thị giá trị đang có hiệu lực nếu Windows hoặc một quy tắc đang can thiệp.
- **Xem trước.** Khi mở editor, giữ một bản trạng thái đã lưu. Thay đổi hiển thị ngay trên Taskbar cùng bản xem nhỏ trong Cài đặt. **Áp dụng** ghi một lần, **Hủy** trả về trạng thái cũ, **Hoàn tác** lùi từng thao tác, mỗi lần kéo slider tính một thao tác. Với ẩn phần điều khiển, thay toàn bộ preset hoặc đổi màn hình, có nút **Giữ thay đổi** trong 15 giây rồi tự hoàn nguyên. Hủy bằng Esc. Thao tác nhanh ẩn Home có nút **Hoàn tác** và lối mở lại cố định.
- **Ngôn ngữ.** Dùng tiếng Việt cho hành động và mô tả. Giữ Home, Taskbar, Blur, Preset, System tray, Chrome, profile, widget, icon, Start. Thử chuỗi dài trong khung Cài đặt 880 × 620 và ở DPI cao. Cùng nhãn cho menu chuột phải, Settings, tooltip và trình đọc màn hình.

## 3. P0 — Ô Home và lời chào

| Chế độ | Khi rảnh | Khi có nhạc, timer hoặc sự kiện |
|---|---|---|
| **Lời chào** | “Chào buổi tối, {tên}” hoặc “Chào buổi tối” | Hiện trạng thái được chọn |
| **Chỉ icon** | Nút Home nhỏ, có tooltip | Icon kèm dấu trạng thái, bấm mở chi tiết |
| **Ẩn khi trống** | Thu hồi cả ô và khoảng hở | Trạng thái dài hiện tại vị trí đã lưu. Sự kiện ngắn hiện nổi |
| **Ẩn hoàn toàn** | Bỏ ô khỏi hàng | Các cảnh báo được phép có thể hiện nổi. Nhạc và timer truy cập trong bảng Home |

**Hai công tắc độc lập.** “Hiện tên trên Taskbar” áp dụng cả khi dòng chào bị rút gọn hoặc hiện trong tooltip. “Hiện tên trong bảng Home” điều khiển tiêu đề riêng. Khi tắt tên, bỏ luôn dấu phẩy và khoảng trắng. Sau đó có thể thêm nội dung khi rảnh như ngày ngắn, đồng hồ, dòng chữ tự chọn hoặc chỉ icon.

**Quy tắc hiển thị.** Khi nâng cấp, chế độ Lời chào tái hiện giao diện cũ. Mỗi lần tắt và bật Home nhớ chế độ trước đó, thứ tự, màu, nguồn hiển thị. Với Ẩn khi trống, chỉ hiện nhạc khi phát, tùy chọn giữ khi tạm dừng. Timer, lịch sắp đến và trạng thái app có thể bật riêng. Gom các lần đổi volume liên tiếp vào một popup. Nếu bài hát đổi đúng lúc người dùng đang kéo hoặc bấm, đợi thả tay rồi mới tính lại hàng.

| Tác vụ khi đã ẩn Home | Điểm mở và hành vi dự kiến |
|---|---|
| Mở Home thủ công | Chuột phải Start → Mở bảng Home, thêm mục trong menu Taskbar và shortcut do người dùng chọn |
| Start, tìm kiếm | Mở từ nút Start của đúng màn hình |
| Clipboard, ảnh chụp, mã, cập nhật | Từ nơi gọi hoặc panel nổi sát cạnh Taskbar. Giữ hành động kéo ảnh và bấm sao chép khi đã bật |
| Volume, thông báo ngắn | Nổi cạnh System tray, có vị trí và thời lượng riêng. Khi chọn chỉ báo trong panel thì hàng giữ nguyên vị trí |
| Auto-hide, game toàn màn hình | Áp dụng quy tắc hiển thị hiện tại trước khi xét popup, tôn trọng chế độ yên lặng |

**Điều kiện hoàn tất.** Home tắt thì chiều rộng, khoảng cách, vùng nhận chuột, tooltip và điểm focus của ô đều biến mất. Với căn Cả hàng và đủ chỗ, hai lề chênh tối đa 1 pixel vật lý sau khi animation kết thúc. Mở được Start, bảng Home, Cài đặt và những chức năng đã bật ở cả cạnh trên và dưới. Bật lại sau khi mở lại Smooth phải khôi phục đúng vị trí.

## 4. P0 — Nền, màu và hiệu ứng kính

Tách lớp nền, lớp viền và lớp nội dung. **Độ đục nền** tác động lên màu phủ. **Blur** quy định độ nhòe của cảnh phía sau. **Màu nhấn** dùng cho trạng thái chọn, tiến trình và dấu active. Hạ độ đục chỉ ảnh hưởng lớp màu, các số nhỏ như tốc độ mạng và ngày tháng vẫn giữ độ rõ.

### Điều khiển dự kiến

| Thuộc tính | Lựa chọn | Hành vi |
|---|---|---|
| Phạm vi | Toàn bộ, Taskbar, Panel, từng ô | Có chỉ dẫn giá trị kế thừa và nút “Dùng chung” |
| Chất liệu | Live, Hình nền, Màu đặc | Hiện tên chế độ thực tế và lý do khi phải chuyển |
| Màu nền | Theo Theme, theo Windows, lấy từ hình nền, màu tùy chọn | Bộ chọn màu, mã HEX `#RRGGBB`, bảng màu gần đây, preview sáng/tối |
| Độ đục lớp màu | 0–100%, bước 1% | 0% bỏ lớp phủ, kính vẫn có thể làm nhòe. 100% che cảnh phía sau. Màu đặc luôn kín |
| Blur | Mặc định, thấp, vừa, cao, tùy chỉnh theo khả năng render | Đo trước trên Live. Cho chỉnh độ nhòe ảnh ở chế độ Hình nền |
| Màu nhấn | Tự động, Windows, màu đặt trước, HEX | Dấu active, thanh tiến trình và vòng chọn. Có nút lấy lại màu tự động |
| Viền và bóng | Bật/tắt riêng, độ dày 0–3, màu, độ đục, độ lan, độ lệch | Viền 1 pixel sắc ở mỗi DPI. Bóng ngoài tách khỏi vùng nhận click |
| Bo góc | 0 đến nửa chiều cao, tối đa dạng viên thuốc | Chặn bán kính vượt chiều cao thực tế. Có thể đặt riêng cho các panel |
| Chuyển sắc, sắc độ | Một màu, hai màu từ trên xuống, độ bão hòa, điểm sáng mép trên | Thu vào mục Nâng cao. Preset cũ dùng đúng dải màu của 0.5.1 |
| Chữ và icon | Tự tương phản, sáng, tối, tùy chọn màu chữ phụ | Luôn có mẫu đồng hồ, tốc độ mạng, icon đang mở và icon active để kiểm tra |

**Nguyên tắc theo chế độ.** Live hiện lấy cảnh qua host backdrop của Windows. Hệ điều hành có thể điều chỉnh transparency. Thử các mức Blur trên máy thật và chỉ bật điều khiển có tác dụng đo được. Nếu chỉ có mức hệ thống, hiển thị **Blur do Windows quản lý** và đưa lựa chọn Hình nền gần đó. Chế độ Hình nền đang xử lý ảnh thu nhỏ trong worker, phù hợp cho thanh chỉnh riêng. Nếu Windows tắt transparency hoặc quá trình tạo hiệu ứng thất bại, dùng nền đặc dễ đọc. Ghi nhớ cấu hình mong muốn để áp dụng lại khi điều kiện cho phép. [Microsoft về host backdrop](https://learn.microsoft.com/en-us/uwp/api/windows.ui.composition.compositor.createhostbackdropbrush?view=winrt-26100) · [Glass](../crates/compose/src/glass.rs#L204) · [Worker hình nền](../crates/shell/src/jobs.rs#L461) · [Chọn chế độ](../crates/shell/src/app.rs#L1145)

**Chống chữ chìm.** Đặt mục tiêu tương phản chữ nhỏ từ 4,5∶1 trên các nền mẫu kiểm soát được. Ưu tiên tự chọn màu chữ, cho phép tăng lớp nền cục bộ dưới chữ nếu người dùng bật chế độ dễ đọc. Với Live, kiểm tra thủ công lần lượt trên trình soạn thảo trắng, cửa sổ tối, ảnh nhiều chi tiết và video. Mỗi mức phải phân biệt được bằng số và tên trạng thái, bên cạnh màu.

### Preset khởi đầu

| Preset | Nền Taskbar | Home | Chrome | Phù hợp |
|---|---|---|---|---|
| Đang dùng | Sao chép cấu hình thực trước khi chỉnh | Theo cấu hình | Theo cấu hình | So sánh và hoàn tác |
| Gọn & xanh đêm | Live · `#101C32` · 56% | Ẩn hoàn toàn | Theo profile | Bố cục ở ảnh người dùng |
| Kính nhẹ | Hình nền · `#112039` · 38% | Ẩn khi trống | Theo profile | Muốn nhìn rõ hình nền |
| Tập trung | Màu đặc · `#131820` · 100% | Ẩn hoàn toàn | Gộp chung | Nhiều cửa sổ, ưu tiên chữ rõ |
| Sáng dịu | Live · `#F3F6FC` · 78% | Chỉ icon | Theo profile | Làm việc ban ngày |

Khi chọn preset, có ba ô chọn **Giao diện**, **Bố cục & Home**, **Cách nhóm app**. Mặc định chỉ áp dụng giao diện. Nút **Thử trọn bộ** áp dụng cả ba trong bản xem trước. Liệt kê riêng các mục sắp thay đổi. Preset lưu bởi người dùng có thể đặt tên, nhân bản và đặt phím chuyển.

## 5. P0 — Gộp hoặc tách Chrome

### Trải nghiệm trực tiếp

**Chuột phải Chrome → Tách theo profile** là công tắc nhanh. Bật chọn Theo profile, tắt chọn Gộp chung. **Cách nhóm → Từng cửa sổ** là lựa chọn chi tiết. Khi đang dùng Từng cửa sổ hoặc Theo bản cũ, menu ghi rõ tên chế độ và mở danh sách chọn để tránh hiện công tắc sai trạng thái.

| Chế độ | Với dữ liệu đã đo | Khi bấm hoặc rê chuột |
|---|---|---|
| Theo bản cũ | 2 nút · 4 + 1 | Giữ cách ghép của 0.5.1 cho cấu hình cũ, có nút chuyển nhanh |
| Gộp chung | 1 nút · 5 | Mở cửa sổ gần nhất hoặc danh sách phân đoạn theo profile, tùy lựa chọn |
| Theo profile | 4 nút · 2 + 1 + 1 + 1 | A chỉ liệt kê hai cửa sổ A. B, C, D mở trực tiếp đúng cửa sổ |
| Từng cửa sổ | 5 nút · 1 + 1 + 1 + 1 + 1 | Một nút ứng với một cửa sổ. Ghim theo đích mở bền vững của app hoặc profile |

Số nút trên áp dụng cho mẫu này khi đủ chỗ, kể cả hai pin trùng nhóm đang chạy. Tab trong cùng một cửa sổ đi cùng cửa sổ đó. Cửa sổ PWA có định danh ứng dụng riêng được giữ riêng. Phân biệt Chrome, Chrome Beta và các trình duyệt khác theo họ ứng dụng đã nhận diện.

**Phân biệt nhanh.** Cho chọn icon có sẵn từ shortcut, huy hiệu tròn A/B/C, màu riêng, tên gợi nhớ như “Cá nhân” và “Công việc”, số cửa sổ hoặc biểu tượng mặc định. Tùy chọn bỏ tên thật khi trình chiếu. Nếu icon gốc đã có avatar thì tránh chồng huy hiệu lên đúng góc đó. Trong menu có **Vì sao gộp?** hiện số cửa sổ, nguồn nhận diện và chế độ hiện tại. Ví dụ “3 nhóm đang dùng chung một icon vì đang ghép theo ứng dụng”.

### Từ cửa sổ đến nút bấm

1. **Thu thập.** Giữ riêng AUMID do từng cửa sổ cung cấp, mã cấp process khi thiếu, đường dẫn app, đích shortcut, màn hình và cửa sổ đang active. Khi cửa sổ vừa xuất hiện, thử đọc lại định danh nếu còn trống hoặc chỉ có mức process. Giới hạn số lần thử. Làm mới cache khi cửa sổ biến mất, khi đổi định danh hoặc khi Windows dùng lại handle.
2. **Nhận diện.** Xét PWA và ứng dụng độc lập trước. Tách nhận diện trình duyệt, nhóm profile và khả năng mở lại. Dùng mã cửa sổ cụ thể đã xác định thuộc họ Chrome để giữ riêng B và C ngay cả khi chưa ghim. Một shortcut khớp là bằng chứng để mở lại hoặc chọn icon. Dùng quy tắc theo file chạy cho việc tìm app cha. [Thu thập pin](../crates/platform/src/apps.rs#L320) · [Kiểm thử shortcut hiện có](../crates/core/src/tasks.rs#L211)
3. **Phân nhóm.** Tính khóa hiển thị từ chế độ người dùng. Chế độ Gộp chung dùng mã app. Theo profile dùng cả mã app và định danh nhóm. Từng cửa sổ gắn với phiên hiện tại của cửa sổ. Tách khóa giao diện khỏi đích khởi chạy. Cấu hình lưu lựa chọn bền vững, còn handle chỉ dùng trong phiên.
4. **Khi tín hiệu thiếu.** Với cửa sổ chưa xác định, hiển thị nhóm trung tính và tùy chọn tách từng cửa sổ. Nếu nhiều cửa sổ chỉ có cùng mã chung, ghi “Chưa phân biệt được profile” và đề xuất Từng cửa sổ. Chỉ dùng thông tin Windows Shell, shortcut đã tồn tại hoặc do người dùng chọn. Tiêu đề tab, tên tài khoản, lịch sử và PID chung đều không đủ để suy ra profile.
5. **Ghim và mở lại.** Với shortcut chính xác, nút Ghim profile dùng lại đúng đích. Khi chưa có đích đáng tin cậy, vẫn cho chuyển cửa sổ, đồng thời hiện **Liên kết shortcut…** để người dùng chọn. Chỉ bật Mở cửa sổ mới cho profile khi có đích khớp. Nếu shortcut đổi hoặc mất, cho liên kết lại. Shortcut Chrome chung có nhãn riêng.
6. **Thứ tự.** Khi gộp, lấy vị trí đầu tiên của các pin liên quan, giữ danh sách con. Khi tách lại, phục hồi thứ tự profile đã kéo. Trong Từng cửa sổ, cửa sổ đầu dùng vị trí đã ghim, cửa sổ bổ sung xuất hiện cạnh nó. Chuyển focus chỉ thay dấu active. Khi metadata đến chậm, thay nút tại chỗ và tránh nhân đôi pin.
7. **Thao tác.** Click, hover, cuộn, menu, Win+1…9, Win+Shift+1…9, click giữa và nút tràn dùng chung danh sách đã lọc theo màn hình. Đóng nhóm chỉ gửi yêu cầu đóng tới cửa sổ trong nhóm đó. Ẩn thao tác kết thúc process trên nhóm con khi process được chia sẻ. Thông báo hoặc media chỉ tự chuyển tới một profile khi liên kết duy nhất, còn lại mở bộ chọn.
8. **Riêng tư.** Dùng nhãn trung tính cho Guest và Incognito khi nhận diện được. Tránh tự ghi nhớ alias, avatar hoặc liên kết mở lại cho cửa sổ tạm. Chẩn đoán chỉ cần số nhóm, số cửa sổ và nguồn ghép. Người dùng quyết định tên nào được hiển thị.

**Điều kiện hoàn tất.** Chuyển qua lại cả bốn chế độ ngay khi Chrome đang chạy. Số cửa sổ được đại diện luôn bằng 5 trên bộ mẫu. Đổi thứ tự B và D, gộp, tách, khởi động lại Smooth, sau đó đóng và mở lại D qua pin. Vị trí đã lưu và đích của D phải đúng. Kịch bản chỉ có A và B với ba cửa sổ phải lần lượt cho 1, 2 và 3 nút ở ba chế độ mới.

## 6. P1 — Mở rộng các thao tác dùng hằng ngày

### Bố cục và kích thước

| Nhu cầu | Cách triển khai | Tiêu chí kiểm tra |
|---|---|---|
| Chọn hình dáng tổng thể | Ô rời như hiện tại, một thanh liền, nhóm có vạch phân cách. Chọn vừa nội dung hoặc kéo dài theo bề rộng màn hình | Đổi kiểu vẫn bấm đúng từng icon, nhấc thả đúng vị trí, panel có điểm mở hợp lý |
| Tinh chỉnh bề ngang và chiều cao | Chỉnh riêng lề cạnh màn hình, chiều cao thanh, đệm trong ô, khoảng cách icon, khoảng cách các ô, căn dọc và kích thước Start | Icon lớn kéo theo chiều cao tối thiểu phù hợp. Thay đổi cập nhật vùng Windows dành cho Taskbar |
| Căn rõ ràng | Hình xem trước đánh dấu tâm màn hình và tâm nhóm chọn. Thêm offset ngang có nút về 0, vị trí riêng trái/giữa/phải cho từng nhóm | Khi không đủ chỗ, hiển thị nguyên nhân lệch và ưu tiên chống đè lên tray |
| Giữ bố cục ổn định | Ghim trái/phải, khóa từng ô, khoảng trống co giãn, chiều rộng tối thiểu và tối đa, giữ chỗ tùy chọn cho số thay đổi | Tốc độ mạng đổi từ KB/s sang MB/s vẫn giữ tâm hàng ổn định |
| Khi thiếu chỗ | Mỗi widget có ba mức Giữ, Thu gọn, Chuyển vào menu. Thu nhãn phụ, rút ngắn số, gom widget ít dùng, sau đó đưa app vượt chỗ vào menu | Đổi DPI hoặc cắm lại màn hình tự trả đúng thứ tự. Widget tạm tràn vẫn xuất hiện trong danh sách quản lý |
| Sắp xếp | Mở rộng kéo thả, mũi tên và khóa hiện có bằng vạch báo vị trí thả, hoàn tác, nút đưa về vị trí trước và lưu nhóm | Phân biệt kéo cả ô Ứng dụng với kéo một icon. Có thao tác tương đương bằng bàn phím |

### Ứng dụng và cửa sổ

- **Dấu đang chạy.** Chọn chấm, gạch, nền sáng nhẹ, viền hoặc tắt. Màu riêng cho active, đã mở, thu nhỏ và cần chú ý. Có độ dài, độ dày, khoảng cách đến icon và lựa chọn hiển thị số cửa sổ.
- **Hover.** Tùy độ phóng đại, bán kính ảnh hưởng tới icon bên cạnh, độ trễ hiện preview, kích thước ảnh thu nhỏ và tên bên dưới. Có tùy chọn chỉ hiện icon và tên app trong lúc chia sẻ màn hình.
- **Click và cuộn.** Bấm nhóm để chuyển tới cửa sổ gần nhất, mở danh sách hoặc lần lượt chuyển qua từng cửa sổ. Click giữa để mở cửa sổ mới, đóng cửa sổ đang chọn hoặc tắt. Cuộn trên icon đổi cửa sổ cùng nhóm. Chọn riêng hành vi khi bấm app đang active.
- **Pin.** Đặt tên ngắn, icon riêng, màu riêng, vị trí cố định và mở đúng shortcut. Cho chọn cách xử lý pin chung khi có nhiều pin profile. Chọn lấy thứ tự ghim từ Windows hoặc lưu thứ tự riêng trong Smooth. Mọi sắp xếp của Smooth chỉ ghi vào cấu hình Smooth.
- **Theo từng app.** Sau Chrome, thử Edge và Brave với cùng bộ kiểm tra nhận diện. Thêm chế độ gộp/tách theo cửa sổ cho Explorer, VS Code, Terminal và các app khác. Chỉ hiện lựa chọn profile khi có thông tin phù hợp.
- **Nhiều cửa sổ.** Cho dùng danh sách có ảnh nhỏ, lọc theo màn hình và đánh dấu cửa sổ hiện hành. Menu tràn có tìm kiếm, hỗ trợ phím và kéo app ra Taskbar.

### Widget và System tray

| Thành phần | Tùy chỉnh mở rộng |
|---|---|
| Network | Chọn card mạng, KB/s hoặc Mbps, một hoặc hai dòng, màu lên/xuống, ẩn khi thấp liên tục, lấy trung bình, chiều rộng cố định |
| CPU, RAM | Số, vòng tròn, đồ thị hoặc kết hợp. Chọn chu kỳ đo, ngưỡng đổi màu và mức cảnh báo. Tránh chớp liên tục sát ngưỡng |
| Disk | Chọn ổ, dung lượng trống/đã dùng/hoạt động, tên rút gọn, ẩn khi tháo ổ rời, cảnh báo theo GB hoặc phần trăm |
| Codex và AI | Chọn nguồn hiển thị, phần trăm còn lại hoặc đã dùng, thời gian reset, màu theo mức, kiểu rút gọn và ẩn khi chưa có dữ liệu |
| Media và hẹn giờ | Giữ trong Home hoặc tách thành ô riêng. Chọn ảnh bìa, tiến trình, play/pause, thời gian còn lại và tình trạng khi dừng |
| System tray | Luôn hiện, trong menu hoặc chỉ khi cần chú ý cho từng icon. Cỡ icon, khoảng cách, số hàng, thứ tự, tự thu gọn và vị trí dấu mũi tên |
| Đồng hồ và lịch | Mẫu ngày giờ xem trực tiếp, thứ bằng tiếng Việt, 24h, giây, múi giờ phụ, kiểu một hoặc hai dòng, ngày tháng ngắn |
| Nút hệ thống | Sắp thứ tự ngôn ngữ, mạng, volume, pin, chuông, Show desktop. Điều chỉnh chiều rộng góc desktop và bước cuộn volume |
| Tương tác widget | Chuột phải để chỉnh riêng ô này, sao chép kiểu sang ô khác, thay thao tác bấm, khôi phục kiểu chung và mở ứng dụng liên quan |

Ưu tiên theo ảnh hiện tại là giữ Network, Codex, tray và đồng hồ gọn trên một hàng. Đưa các widget đã ẩn vào danh sách có thể bật lại từng ô. Bộ đo dùng chung cho mọi màn hình, nghỉ khi hết nơi sử dụng, tách nhịp cập nhật số liệu khỏi animation.

## 7. P2 — Cá nhân hóa theo ngữ cảnh

1. **Mỗi màn hình một cấu hình.** Chọn màn hình theo tên và ảnh sơ đồ, vị trí cạnh, khoảng cách, size, widget, app và tray. Với màn hình vừa kết nối, kế thừa cấu hình chung đến khi lưu cấu hình riêng. Nhớ màn hình bằng mã thiết bị bền vững.
2. **Chuyển theo tình huống.** Ví dụ, desktop dùng Live 50%, cửa sổ phóng to dùng 78%, chạy pin dùng Hình nền, toàn màn hình áp dụng Ẩn khi chơi game. Có khoảng trễ ngắn để tránh nhấp nháy khi Alt+Tab. Có dòng “Đang theo quy tắc …” và nút tạm dừng.
3. **Chế độ trình chiếu.** Một thao tác bỏ tên trong Home, đổi tên profile thành nhãn trung tính, tắt ảnh xem trước cửa sổ, tên bài hát, nội dung thông báo và mã. Có thể xem thử trước khi bật. Thoát chế độ để dùng lại cấu hình cá nhân.
4. **Giao diện theo giờ.** Tách preset sáng/tối, theo Theme Windows hoặc khung giờ tùy chọn. Có mức làm dịu chuyển động, thời lượng mở panel và tùy chọn dừng phóng đại khi tiết kiệm pin.
5. **Preset di động.** Xuất mặc định chỉ các trường giao diện và bố cục có thể chia sẻ. Tên Windows, tên profile, shortcut cục bộ, dữ liệu tài khoản, danh sách thông báo và đường dẫn cá nhân được giữ trên máy. Khi nhập, xem các mục sẽ thay đổi và bỏ qua trường lạ. Dùng ảnh mẫu để minh họa các preset.
6. **Tùy biến nâng cao.** Nhiều hàng khi thiếu chiều ngang, nhóm icon thành thư mục, đường phân cách và phím gọi preset. Mỗi tính năng vào bản thử riêng sau khi đo bố cục, điều hướng bàn phím và vùng Windows dành cho thanh.

## 8. Trình tự triển khai và điểm sửa trong repo

| Đợt | Đầu việc chính | Phụ thuộc và mốc bàn giao |
|---|---|---|
| 0 · Đóng băng ca mẫu | Ghi layout, cấu hình đã lược bỏ dữ liệu riêng, test 5 cửa sổ và pin, đo hiệu năng 0.5.1 | Có phép so sánh lặp lại được và bộ dữ liệu giả lập A–D |
| 1 · P0 Home | Thêm 4 chế độ, ẩn tên, thu hồi khoảng trống, thay điểm mở panel, menu bật lại | Qua các ca Home, căn hàng, Auto-hide và shortcut |
| 2 · P0 Chrome | Giữ mã cửa sổ, tách khóa giao diện và đích mở, sửa pin và thao tác theo nhóm | 1/4/5 nút trên ca mẫu, 2 nút khi chọn tương thích. Đúng cửa sổ sau khi đổi thứ tự |
| 3 · P0 Giao diện | Màu nền, độ đục, Accent, viền, bóng, bo góc, preview và các mức Blur đã xác minh | Có thể tái tạo preset đề xuất và trở về giao diện trước đó bằng một thao tác |
| 4 · Bản MSI đầu tiên | Tích hợp ba nhóm P0, dịch UI, kiểm thử và nâng cấp từ 0.5.1 | Đạt toàn bộ điều kiện P0 ở mục 10. Đây là mốc dùng hằng ngày đầu tiên |
| 5 · P1 Bố cục và app | Thanh liền, nhóm, kích cỡ, overflow, chỉ báo, hover, mouse, keyboard | Qua màn hình hẹp, DPI hỗn hợp, app nhiều cửa sổ và kéo thả |
| 6 · P1 Widget, tray và preset | Từng widget, định dạng dữ liệu, đồng hồ, kiểu riêng, tìm Settings, lưu nhiều preset | Đo mức sử dụng tài nguyên và thử hành vi lưu, reset, hoàn tác |
| 7 · P2 Ngữ cảnh | Theo màn hình, pin, fullscreen, chia sẻ, trình duyệt khác và nhập/xuất | Từng quy tắc có test xung đột, tắt được độc lập và có cách quay về cấu hình chung |

### Hướng kỹ thuật

| Vùng mã | Thay đổi dự kiến |
|---|---|
| [Cấu hình](../crates/core/src/config.rs#L514) và [lưu file](../crates/core/src/store.rs#L47) | Bổ sung các trường tùy chọn, kiểm tra miền giá trị, chuyển đổi cấu hình cũ, dùng lại ghi nguyên tử |
| [Layout lõi](../crates/core/src/layout.rs#L44) và [đo kích thước](../crates/shell/src/layout.rs#L17) | Tách danh sách đã lưu khỏi các ô đang hiện. Thay giả định luôn có Pill trong tính khoảng cách, cắt widget, căn hàng và đo panel |
| [Trạng thái](../crates/shell/src/state.rs#L614), [điểm mở panel](../crates/shell/src/overlay.rs#L57), [mở menu](../crates/shell/src/app.rs#L1513) | Một hàm quyết định trạng thái nào lên hàng, trạng thái nào nổi và panel neo ở đâu. Ưu tiên nơi gọi, Start hoặc Status còn hiện trên đúng màn hình |
| [Ô Home](../crates/shell/src/views/bar.rs#L469), [tiêu đề Home](../crates/shell/src/views/home.rs#L78), [menu ô](../crates/shell/src/views/menu.rs#L90) | Chia sẻ logic tên và lời chào cho đo, vẽ, tooltip và accessibility. Thêm đường tắt ẩn và khôi phục |
| [Nhóm app](../crates/core/src/tasks.rs#L15), [cửa sổ](../crates/platform/src/wins.rs#L98), [shortcut](../crates/platform/src/apps.rs#L320) | Lưu nguồn của định danh, giải quyết quan hệ app – profile – cửa sổ trong core, giữ việc đọc Windows trong platform |
| [Dựng nút](../crates/shell/src/views/bar.rs#L410), [lọc theo màn hình](../crates/shell/src/state.rs#L598), [hành động](../crates/shell/src/acts.rs#L81), [input](../crates/shell/src/input.rs#L603) | Mọi hành động truy cập tập cửa sổ và đích mở đã phân giải. Dùng khóa ổn định cho kéo thả, icon và cache |
| [Palette](../crates/shapes/src/color.rs#L138), [kính](../crates/compose/src/glass.rs#L204), [ảnh nền](../crates/shell/src/jobs.rs#L461), [cập nhật giao diện](../crates/shell/src/app.rs#L1118) | Tính style theo bề mặt, cache vật liệu có cùng thông số. Đổi màu cập nhật brush, đổi Blur Hình nền mới yêu cầu worker xử lý ảnh |
| [Settings](../crates/shell/src/views/settings.rs#L314), [tiếng Việt](../crates/core/src/vi.txt#L199), [i18n](../crates/core/src/i18n.rs) | Dùng lại slider, switch, chọn theo hàng và kéo thả. Đồng bộ nhãn tiếng Việt, English, Polish, kiểm tra độ dài và đường dẫn bằng phím |
| [Đóng gói](../build-msi.ps1) và [WiX](../installer/Smooth.wxs) | Giữ quy trình MSI x64 theo người dùng, kiểm tra nâng cấp và xử lý khi app cũ đang chạy |

## 9. Cấu hình, ưu tiên và phục hồi

Ví dụ minh họa cấu trúc **dự kiến** sau khi chọn preset Gọn & xanh đêm. Tên khóa còn ở bước thiết kế. Bản 0.5.1 đang dùng bộ khóa cũ.

```toml
[bar.home_tile]
mode = "hidden"
show_name = false
transient = "near_tray"

[bar.grouping]
default = "legacy"
chrome = "profile"

[look.taskbar]
material = "live"
color = "#101C32"
opacity = 0.56
blur = "system"
border_opacity = 0.12
accent = "#83ABFF"

[look.panels]
opacity = 0.82
```

- **Lần đầu nâng cấp.** Sao lưu cấu hình hợp lệ trước lần ghi đầu. Thiếu khóa mới thì dùng logic 0.5.1 cho Home, nhóm app và gradient kính. Giữ các lựa chọn cá nhân về tên, ngôn ngữ, căn hàng, pin, icon tùy chỉnh và widget ẩn. Tách giá trị `look.tint` cũ khỏi `opacity` mới để tránh đổi giao diện khi mở bản nâng cấp.
- **Thứ tự ưu tiên màu.** Theme → preset cơ sở → Taskbar hoặc Panel → màn hình → từng ô → quy tắc đang hoạt động → bản xem thử. Mỗi tầng chỉ ghi đè thuộc tính đã chọn. Điều kiện Windows và yêu cầu dễ đọc áp dụng ở bước render cuối. Có nút xóa ghi đè ở từng tầng.
- **Thứ tự ưu tiên chức năng.** Quy tắc riêng của Chrome ưu tiên hơn mặc định cho mọi app. Lựa chọn ẩn Home ưu tiên hơn nguồn nội dung. Chính sách khi toàn màn hình và Auto-hide quyết định có hiển thị popup. Quy tắc theo ngữ cảnh chỉ tác động tạm thời.
- **Lưu ổn định.** Giữ vị trí Home trong `bar.order` cả khi tắt. Ánh xạ pin cũ sang đích app hoặc shortcut còn hiệu lực. Đổi cách nhóm chỉ dựng lại danh sách nút. Đổi thứ tự chỉ ghi khi thả thành công. Khi nhiều thay đổi tới cùng lúc, hợp nhất theo trường trên cấu hình mới nhất để tránh mất thay đổi khác.
- **Phục hồi.** Preview giữ trong bộ nhớ. Khi mất màn hình, thoát bất thường hoặc hết thời gian xác nhận, dùng lại bản đã lưu. Nếu file cấu hình có một màu sai, chỉ đặt lại trường đó. Nếu lưu thất bại, báo “Chưa lưu” và cho thử lại. Khôi phục riêng giao diện, bố cục hoặc quy tắc nhóm trước khi đề nghị đặt lại toàn bộ.
- **Hiệu năng.** Chỉ cập nhật khi có thay đổi. Khi kéo slider, cập nhật lớp màu ngay, gộp yêu cầu xử lý ảnh và loại kết quả đã cũ. Dùng lại tài nguyên theo màn hình và vật liệu. Không truy vấn lại toàn bộ shortcut hoặc ứng dụng ở mỗi khung hình.

## 10. Điều kiện kiểm thử trước khi bàn giao

| Mã | Kịch bản | Kết quả cần đạt |
|---|---|---|
| H1 | Tắt tên, chuyển sáng → chiều → tối, để trống Tên hiển thị | Đúng lời chào, dấu câu và tooltip. Tên đã ẩn vẫn ẩn sau restart |
| H2 | Ẩn Home, căn trái/giữa/phải, tray cùng hàng hoặc ghim phải, cạnh trên/dưới | Ô biến mất cả phần vẽ lẫn vùng click. Tâm nhóm đúng quy tắc đã chọn |
| H3 | Tắt Home rồi mở Start, bảng Home, Win+V khi bật, timer, volume, thông báo, ảnh | Đúng điểm mở, đúng màn hình, trạng thái tạm không đẩy nút dưới con trỏ |
| H4 | Đang kéo icon, phát nhạc rồi pause, bật Auto-hide và vào fullscreen | Kéo xong đúng vị trí. Có thể gọi lại thanh và mở Cài đặt |
| C1 | Dữ liệu A×2, B, C, D. Chuyển liên tục 20 lượt qua 4 chế độ | 2 / 1 / 4 / 5 nút, tổng cộng 5 cửa sổ. Mỗi cửa sổ thuộc đúng một nhóm khi tính cả phần tràn trên cùng màn hình |
| C2 | Chỉ A×2 và B, thiếu shortcut B, cùng file chạy | Theo profile hiện 2 nút khi có định danh riêng. B vẫn chọn được khi chưa ghim |
| C3 | Pin chung, pin profile và shortcut vừa bị xóa. Đổi tên, đổi thứ tự, khởi động lại | Giữ đúng pin, alias và thứ tự. Đích hỏng được đề nghị liên kết lại |
| C4 | AUMID đến chậm, trống, giống nhau, tái sử dụng handle, PWA, Guest, Incognito | Nhóm chưa rõ được ghi nhãn trung tính. Có thể chọn từng cửa sổ, PWA riêng khi định danh đủ |
| C5 | Hai profile chung process. Kiểm tra hover, Windows key, click giữa và đóng trong môi trường thử | Mọi thao tác chỉ tác động nhóm được chọn. Thử đóng trên cửa sổ dữ liệu mẫu |
| C6 | Nhiều màn hình với app chỉ trên màn hình của nó, chuyển cửa sổ giữa hai màn | Danh sách, số lượng, active và phím tắt dùng cùng kết quả lọc |
| G1 | Các mức 0%, 25%, 56%, 79%, 100% trên nền sáng, tối và video | Màu thay đổi đều. Chữ, icon, dấu active và volume vẫn đọc được |
| G2 | Live, Hình nền, Màu đặc, transparency tắt/bật, đổi hình nền giữa lúc kéo | Đúng vật liệu có hiệu lực. Kết quả xử lý chậm không ghi đè lựa chọn mới |
| G3 | Đổi riêng Taskbar, Start, Home và một widget rồi xóa tùy chỉnh riêng | Thuộc tính kế thừa đúng. Hủy trả lại toàn bộ trạng thái ban đầu |
| L1 | 1280×720, 1366×768, 1920×1080, 2560×1440, 4K, DPI 100/125/150/200% | Căn giữa đủ chỗ sai tối đa 1 px. Khi hẹp vẫn gọi được menu tràn và Cài đặt |
| L2 | Hiện lại Disk, CPU, RAM, kéo đổi thứ tự, tắt Home, đóng và mở Smooth | Các ô giữ đúng thứ tự, trạng thái ẩn và vị trí đã chọn |
| L3 | Tiếng Việt, English, Polish, bàn phím, trình đọc màn hình, giảm chuyển động | Nhãn đọc được, thông báo đúng trạng thái và mọi hành động chính làm được bằng phím |
| R1 | Nâng cấp cấu hình 0.5.0, 0.5.1, thiếu khóa, sai kiểu, tệp bận, hủy preview | Giữ được cấu hình hợp lệ, tự hoàn nguyên an toàn, có thông báo khi ghi lỗi |
| R2 | Cài mới và nâng cấp MSI khi Smooth đang chạy, thử giữ file và mở trình cài lần hai | Thoát đúng phiên cũ, tránh cài chồng, thông báo rõ nếu còn khóa. Startup và Start Menu đúng sau nâng cấp |
| R3 | Thoát ứng dụng, crash có kiểm soát trong môi trường thử, kiểm tra watchdog | Taskbar gốc trở lại, kích thước vùng làm việc của Windows được phục hồi |

### Mốc hiệu năng và phát hành

- **Đo cùng điều kiện trên 0.5.1 và bản mới.** Lấy ba lượt nghỉ 5 phút, chạy thêm một lượt có 20 cửa sổ, mở/đóng Settings và đổi preset 50 lần. Mục tiêu CPU trung bình khi nghỉ tăng tối đa 0,2 điểm phần trăm, số handle và bộ nhớ ổn định sau khi cache nóng. So sánh GPU của Smooth và DWM với cùng nền và tần số quét.
- **Độ trễ.** Mục tiêu phản hồi lần đầu khi kéo màu dưới 50 ms ở phân vị 95 trên máy thử. Đổi chế độ nhóm dưới 100 ms với 20 cửa sổ đã có metadata. Theo dõi khung hình khi kéo và hover ở 60 Hz. Nếu Blur Live vượt chi phí, giữ mức hệ thống và ưu tiên Blur của Hình nền.
- **Kiểm thử tự động.** Thêm ca hồi quy cho nhóm thiếu shortcut, ghép pin, Home tùy chọn, layout và cấu hình. Chạy `cargo clippy --workspace --all-targets --all-features --locked --keep-going`, `cargo test --workspace --locked` và `cargo test --workspace --locked --features smooth-shell/msi`. [Quy trình CI](../.github/workflows/ci.yml#L31)
- **Thử trên Windows.** Dùng dữ liệu mẫu biệt lập để thử đóng cửa sổ và đổi profile. Kiểm tra thêm trên máy thực với bộ nhóm đã đo. Đối chiếu vùng click và hai lề ở cùng DPI. Chụp trước/sau cho ba mục P0. Ghi rõ cấu hình Windows đã thử và những tổ hợp còn thiếu thiết bị.
- **MSI x64.** Tăng version, build bằng `build-msi.ps1`. Khi nâng cấp, yêu cầu bản cũ thoát qua cơ chế `--quit`, đợi cả app và tiến trình giám sát nhả file, kiểm tra trạng thái installer trước khi bắt đầu. Nếu còn khóa, hiển thị app đang giữ file và cho thử lại. Kiểm tra version đã cài, hash binary, config, shortcut Start/Startup, khởi chạy và đường phục hồi. [Lệnh thoát](../crates/shell/src/main.rs#L69) · [Watchdog](../crates/shell/src/guard.rs#L30)
- **Đủ điều kiện dùng hằng ngày.** Hoàn thành H1–H4, C1–C6, G1–G3, L1–L3 và R1–R3 cho các tính năng của đợt phát hành. Lưu kết quả đo cùng MSI trong thư mục build cục bộ. Bản đầu có ba thao tác chính ngay từ menu chuột phải, cùng nút khôi phục rõ ràng.
