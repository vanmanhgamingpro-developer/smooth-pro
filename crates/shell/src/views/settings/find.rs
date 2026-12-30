//! Deep links for the common settings and their Vietnamese, English and Polish names.
use super::*;
use smooth_core::search::fold;

pub(crate) fn active(st: &State) -> bool {
    !st.draft(Field::FindSetting).trim().is_empty()
}

fn results(query: &str) -> Vec<(Page, &'static str, Option<Island>)> {
    let fold_text = |s: &str| s.chars().map(fold).collect::<String>();
    let query = fold_text(query);
    let mut hits = vec![];
    let mut add = |p, name: &'static str, keywords: &str, widget: Option<Island>| {
        let section = widget.map_or(page(p).1, |i| tile(i).1);
        let words = fold_text(&format!("{} {} {} {keywords}", tr(name), name, section));
        if query.split_whitespace().all(|word| words.contains(word)) {
            hits.push((p, name, widget));
        }
    };
    use Page::*;
    for (p, name, keywords) in [
        (Updates, "Updates", "update release version phiên bản cập nhật tải về MSI GitHub aktualizacje"),
        (Updates, "Check automatically", "automatic updates tự kiểm tra cập nhật tự động"),
        (Updates, "Update notifications", "notification thông báo cập nhật"),
        (Diagnostics, "Diagnostics", "chẩn đoán kiểm tra lỗi báo cáo startup taskbar build windows dpi status diagnostyka"),
        (Look, "Background opacity", "độ mờ trong suốt transparency kính nền alpha przezroczystość"),
        (Look, "Background colour", "màu nền color HEX tint"),
        (Look, "Wallpaper blur", "blur làm mờ kính live hình nền rozmycie"),
        (Look, "Material", "kính live wallpaper solid"),
        (Look, "Corner radius", "bo góc độ tròn"),
        (Look, "Border opacity", "viền border nét"),
        (Look, "Shadow", "bóng đổ"),
        (Look, "Two-colour gradient", "chuyển sắc gradient"),
        (Look, "Custom accent", "màu nhấn accent"),
        (Look, "Presets", "preset chủ đề lưu nhập xuất import export"),
        (Look, "Theme", "sáng tối dark light"),
        (Look, "Typeface", "phông chữ font"),
        (Look, "Panel animation", "thời gian mở panel duration"),
        (Look, "Motion", "chuyển động animation"),
        (Alerts, "Home popups", "tắt popup home thông báo ngắn âm lượng chụp màn hình mã đăng nhập volume screenshots short alerts notifications"),
        (Bar, "Volume popup", "thời gian âm lượng popup"),
        (Bar, "Show Home tile", "lời chào buổi tối greeting hide ẩn ô home tên"),
        (Bar, "Taskbar alignment", "căn giữa trái phải canh giữa center left right"),
        (Bar, "Home position", "vị trí home nút home trái giữa phải home left center right"),
        (Bar, "Vertical alignment", "căn dọc trên giữa dưới top center bottom"),
        (Bar, "System tray", "khay hệ thống ghim phải"),
        (Bar, "Second row for widgets", "hai hàng 2 dòng xuống dòng wrap"),
        (Bar, "Taskbar style", "thanh liền ngăn vạch ô rời"),
        (Bar, "Touch screen edges", "sát mép màn hình không hở edge to edge"),
        (Bar, "Square corners", "góc vuông bỏ bo góc không tròn"),
        (Bar, "Space between tiles", "khoảng cách nút"),
        (Bar, "Resource cluster", "gộp cpu ram gpu disk network ai tài nguyên cluster"),
        (Bar, "Cluster contents", "ẩn hiện cpu ram gpu disk network ai metric"),
        (Bar, "Network icon", "ẩn hiện mạng network status"),
        (Bar, "Battery icon", "ẩn hiện pin sạc battery charging"),
        (Bar, "Lock dragging on the taskbar", "kéo thả thứ tự sắp xếp order drag"),
        (Bar, "Place on the screen", "cạnh trên dưới top bottom"),
        (Bar, "Edge margin", "khoảng cách mép màn hình margin vị trí"),
        (Bar, "Horizontal offset", "dịch trái phải lệch ngang position shift"),
        (Bar, "Hide by itself", "auto hide tự ẩn"),
        (Bar, "Keep space for the bar", "giữ chỗ cho taskbar cửa sổ phóng to reserve space maximized"),
        (Bar, "On every screen", "monitor màn hình"),
        (Apps, "Chrome", "google gộp tách profile cửa sổ group windows trình duyệt"),
        (Apps, "Edge", "gộp tách profile cửa sổ"),
        (Apps, "Brave", "gộp tách profile cửa sổ"),
        (Apps, "Window previews", "hover xem trước cửa sổ"),
        (Apps, "Magnify icons", "phóng đại zoom"),
        (Apps, "Active indicator", "dấu ứng dụng đang chạy"),
        (Apps, "Middle click", "bấm chuột giữa"),
        (Apps, "Icon folders", "thư mục gom nhóm icon folder"),
        (Apps, "Names and badges", "alias tên ngắn huy hiệu profile"),
        (SystemTray, "Date and time", "đồng hồ lịch giờ giây clock seconds timezone"),
        (SystemTray, "Volume", "âm lượng loa volume"),
        (SystemTray, "Bluetooth batteries", "pin chuột tai nghe bluetooth mouse headset device"),
        (SystemTray, "Bluetooth devices", "đổi icon tên thiết bị bluetooth customize mouse keyboard headphones speaker gamepad phone"),
        (SystemTray, "Tray icons", "khay hệ thống icon ẩn ghim"),
        (SystemTray, "System button order", "thứ tự nút hệ thống"),
        (Home, "Show name in Home panel", "lời chào tên"),
        (Context, "Presentation mode", "trình chiếu chia sẻ riêng tư"),
        (Context, "Screens", "màn hình monitor"),
        (Look, "Compare full presets", "so sánh mẫu giao diện màn hình preset preview"),
        (Context, "Automatic appearance", "quy tắc pin thay đổi giao diện ban đêm"),
        (Privacy, "Remember what I copy", "clipboard win v copy sao chép lưu lịch sử ảnh qr ocr"),
        (Privacy, "History size", "clipboard giới hạn số mục 50 150 500"),
        (Privacy, "Clear unpinned items", "clipboard lịch sử xóa tự động ngày retention"),
        (General, "Language", "ngôn ngữ tiếng việt"),
        (General, "Start with Windows", "khởi động cùng windows tự chạy startup autostart"),
        (Keys, "Alt+Tab", "alt tab đóng cửa sổ chuyển cửa sổ switcher close"),
        (Ai, "Panel layout", "giao diện hạn mức ai quota layout vòng tròn biểu đồ thu gọn"),
        (Ai, "Claude Code", "claude quota hạn mức /usage status line kết nối refresh làm mới"),
        (Ai, "Logo shape", "ai icon avatar hình tròn vuông claude codex chatgpt"),
        (Ai, "OpenAI colour", "logo ai màu openai gpt3 gpt4 gpt5 o1 oss platform codex"),
        (Ai, "Antigravity", "google agy gemini quota hạn mức cli"),
        (Ai, "On the bar", "logo thanh taskbar ai limits phần trăm"),
        (General, "What to call you", "tên hiển thị"),
        (General, "Step aside for games", "trò chơi game fullscreen"),
    ] {
        add(p, name, keywords, None);
    }
    if cfg!(feature = "msi") {
        add(Updates, "Download in the background", "auto download tải nền MSI cập nhật", None);
    }
    add(Widgets, "Preferred player", "spotify nhạc ưu tiên nguồn phát player", Some(Island::Media));
    for &i in widget::TILES {
        let extra = match i {
            Island::Disk => "disk drive ổ đĩa dung lượng",
            Island::Network => "network tốc độ mạng upload download mbps",
            Island::Bluetooth => "bluetooth pin chuột tai nghe battery mouse headset device",
            Island::Cpu => "cpu bộ xử lý đồ thị",
            Island::Gpu => "gpu đồ họa vram card nhiệt độ graphics temperature",
            Island::Memory => "ram bộ nhớ đồ thị",
            Island::Ai => "codex claude ai reset hạn mức",
            _ => island_name(i),
        };
        add(Widgets, "Show on the bar", &format!("widget ẩn hiện {extra}"), Some(i));
    }
    hits
}

pub(crate) fn first(query: &str) -> Option<Command> {
    results(query).into_iter().next().map(|(p, label, i)| Command::Find(p, label, i))
}

pub(super) fn rows(l: &mut List) {
    let hits = results(l.ui.st.draft(Field::FindSetting));
    if hits.is_empty() {
        l.note(tr("No matching settings"));
    }
    for (p, label, widget) in hits {
        let (title, section) = widget.map_or((tr(label), page(p).1), |i| (tile(i).1, tr("Widgets")));
        l.button(title, section, tr("Open"), Command::Find(p, label, widget).into());
    }
}

#[test]
fn common_queries_reach_their_controls() {
    for (q, expected) in [
        ("độ mờ", "Background opacity"),
        ("trong suot", "Background opacity"),
        ("mau nen", "Background colour"),
        ("Blur", "Wallpaper blur"),
        ("loi chao", "Show Home tile"),
        ("tắt popup", "Home popups"),
        ("giu cho", "Keep space for the bar"),
        ("tu chay", "Start with Windows"),
        ("cập nhật", "Updates"),
        ("automatic updates", "Check automatically"),
        ("alt tab", "Alt+Tab"),
        ("agy", "Antigravity"),
        ("claude", "Claude Code"),
        ("gpt5", "OpenAI colour"),
        ("giao diện hạn mức", "Panel layout"),
        ("Chrome", "Chrome"),
        ("tach profile", "Chrome"),
        ("căn giữa", "Taskbar alignment"),
    ] {
        assert_eq!(results(q)[0].1, expected);
    }
}
