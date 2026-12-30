//! Windows and their messages. A window procedure only writes down what happened; the program
//! reads it later, so nothing is ever called back in the middle of something else.
use smooth_core::Rect;
use smooth_platform::util::{hwnd, id, WindowsVersion};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Power::*;
use windows::Win32::System::RemoteDesktop::*;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::Touch::*;
use windows::Win32::UI::Shell::{ABN_FULLSCREENAPP, ABN_POSCHANGED, ABN_STATECHANGE};
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
}

/// What happened, in the order it happened. The first number is the window, points are its pixels.
#[derive(Clone, Debug, PartialEq)]
pub enum Ev {
    Move(isize, i32, i32),
    Leave(isize),
    Press(isize, Button, i32, i32),
    Release(isize, Button, i32, i32),
    /// The mouse was taken away in the middle of a drag.
    Lost,
    Wheel(isize, i32, i32, i32),
    Pan(isize, Pan),
    StartTouch(isize, Touch, i32, i32),
    Key(u16),
    Shortcut(u8),
    Char(char),
    /// A Windows IME composition and any text it committed.
    Ime {
        composition: String,
        result: String,
    },
    Active(isize, bool),
    /// The shell hook: code and window.
    Shell(u32, isize),
    Clipboard,
    Settings(u32),
    WorkArea,
    Display,
    /// Woke up from sleep.
    Resumed,
    /// The screen went on or off, or the session was locked or unlocked.
    Visible(bool),
    Power,
    Explorer,
    /// The session ends; keep what must be kept.
    Ending,
    /// Another instance was started with this request.
    Call(Call),
    ClaudeChanged,
    /// Files or text dragged over a window; `None` when it leaves.
    Drag(isize, Option<(i32, i32)>),
    Drop(isize, Vec<String>, Option<String>),
    /// A screen reader or another tool wants something from the place with this number.
    Ask(isize, usize, crate::uia::Ask),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    Show = 1,
    Quit = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    Down,
    Move,
    Up,
    Cancel,
}

/// A native pan continues to report screen positions while coasting, even outside the list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pan {
    id: u32,
    y: i32,
    pub begin: bool,
    pub end: bool,
}

impl Pan {
    /// The previous position belongs to the list, so a new page cannot inherit an old swipe.
    pub fn delta(self, last: &mut Option<Self>, scale: f32) -> Option<f32> {
        let from = if self.begin { self.y } else { last.filter(|p| p.id == self.id)?.y };
        *last = (!self.end).then_some(self);
        Some((from - self.y) as f32 / scale)
    }
}

#[derive(Clone, Copy)]
pub struct PanArea {
    pub window: isize,
    pub bounds: Rect,
    pub inertia: bool,
}

thread_local! {
    static QUEUE: RefCell<VecDeque<Ev>> = const { RefCell::new(VecDeque::new()) };
    static CURSOR: Cell<u8> = const { Cell::new(0) };
    static HIGH: Cell<u16> = const { Cell::new(0) };
    static CALLED: Cell<bool> = const { Cell::new(false) };
    static WATCHED: Cell<isize> = const { Cell::new(0) };
    static PAN_AREA: Cell<Option<PanArea>> = const { Cell::new(None) };
    static START_AREA: Cell<Option<(isize, Rect)>> = const { Cell::new(None) };
    static START_CONTACT: Cell<Option<(isize, u32)>> = const { Cell::new(None) };
    static IDS: Cell<[u32; 3]> = const { Cell::new([0; 3]) };
}

/// Windows asks synchronously, before deciding whether a touch is a click, a drag or a pan.
pub fn set_pan_area(area: Option<PanArea>) {
    PAN_AREA.set(area);
}

pub fn set_start_area(area: Option<(isize, Rect)>) {
    START_AREA.set(area);
}

/// Take only a primary finger starting on the pin grid. Windows still handles
/// pen input and the native pan gesture on every other list.
unsafe fn start_touch(h: HWND, message: u32, w: WPARAM, x: i32, y: i32) -> bool {
    let window = id(h);
    let pointer = (w.0 & 0xffff) as u32;
    let flags = (w.0 >> 16) as u32;
    let contact = (window, pointer);
    if message == WM_POINTERDOWN {
        if flags & POINTER_MESSAGE_FLAG_PRIMARY == 0 || !START_AREA.get().is_some_and(|(win, r)| win == window && r.contains(x as f32, y as f32)) {
            return false;
        }
        let mut kind = POINTER_INPUT_TYPE::default();
        if windows::Win32::UI::Input::Pointer::GetPointerType(pointer, &mut kind).is_err() || kind != PT_TOUCH {
            return false;
        }
        START_CONTACT.set(Some(contact));
    }
    if START_CONTACT.get() != Some(contact) {
        return false;
    }
    let mut at = POINT { x, y };
    let phase = if message == WM_POINTERCAPTURECHANGED || flags & POINTER_MESSAGE_FLAG_CANCELED != 0 || !ScreenToClient(h, &mut at).as_bool() {
        Touch::Cancel
    } else {
        match message {
            WM_POINTERDOWN => Touch::Down,
            WM_POINTERUP => Touch::Up,
            _ => Touch::Move,
        }
    };
    if matches!(phase, Touch::Up | Touch::Cancel) {
        START_CONTACT.set(None);
    }
    push(Ev::StartTouch(window, phase, at.x, at.y));
    true
}

fn pan_config(window: isize, at: POINTS) -> GESTURECONFIG {
    use windows::Win32::System::SystemServices::{GC_PAN, GC_PAN_WITH_GUTTER, GC_PAN_WITH_INERTIA, GC_PAN_WITH_SINGLE_FINGER_HORIZONTALLY, GC_PAN_WITH_SINGLE_FINGER_VERTICALLY};
    let Some(area) = PAN_AREA.get().filter(|a| a.window == window && a.bounds.contains(at.x.into(), at.y.into())) else {
        return GESTURECONFIG { dwID: GID_PAN, dwWant: 0, dwBlock: GC_PAN.0 };
    };
    let mut want = GC_PAN | GC_PAN_WITH_SINGLE_FINGER_VERTICALLY | GC_PAN_WITH_GUTTER;
    let mut block = GC_PAN_WITH_SINGLE_FINGER_HORIZONTALLY;
    if area.inertia {
        want |= GC_PAN_WITH_INERTIA;
    } else {
        block |= GC_PAN_WITH_INERTIA;
    }
    GESTURECONFIG { dwID: GID_PAN, dwWant: want.0, dwBlock: block.0 }
}

pub const WAKE: u32 = WM_APP + 1;
/// Callback of the reserved strips.
pub const STRIP: u32 = WM_APP + 2;
const CLAUDE_CHANGED: u32 = WM_APP + 3;

pub fn push(e: Ev) {
    QUEUE.with_borrow_mut(|q| {
        if let (Ev::Move(a, ..), Some(Ev::Move(b, ..))) = (&e, q.back()) {
            if a == b {
                q.pop_back();
            }
        }
        q.push_back(e);
    });
    // Many messages are sent, not posted, and `GetMessageW` handles those without returning. A
    // posted one makes it return, so that the event is not left until something else happens.
    if !CALLED.replace(true) {
        unsafe {
            let _ = PostThreadMessageW(GetCurrentThreadId(), WM_NULL, WPARAM(0), LPARAM(0));
        }
    }
}
pub fn next() -> Option<Ev> {
    let e = QUEUE.with_borrow_mut(|q| q.pop_front());
    if e.is_none() {
        CALLED.set(false);
    }
    e
}
fn cursor_id(kind: u8) -> PCWSTR {
    match kind {
        1 => IDC_IBEAM,
        2 => IDC_SIZENS,
        3 => IDC_SIZEWE,
        4 => IDC_SIZENWSE,
        5 => IDC_SIZENESW,
        _ => IDC_ARROW,
    }
}
/// Set pointer cursor: 0 = arrow, 1 = text I-beam, 2 = NS, 3 = WE, 4 = NWSE, 5 = NESW.
pub fn set_cursor(kind: u8) {
    if CURSOR.replace(kind) != kind {
        unsafe {
            if let Ok(c) = LoadCursorW(None, cursor_id(kind)) {
                SetCursor(Some(c));
            }
        }
    }
}

fn call_message() -> u32 {
    unsafe { RegisterWindowMessageW(w!("SmoothShellCall")) }
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let me = id(h);
        let (x, y) = ((l.0 & 0xffff) as i16 as i32, (l.0 >> 16 & 0xffff) as i16 as i32);
        let [shell, explorer, call] = IDS.get();
        match m {
            WM_HOTKEY if (1..=9).contains(&w.0) => push(Ev::Shortcut(w.0 as u8)),
            WM_MOUSEMOVE => {
                if WATCHED.replace(me) != me {
                    let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                    let _ = TrackMouseEvent(&mut t);
                }
                push(Ev::Move(me, x, y));
            }
            // WM_MOUSELEAVE
            0x02A3 => {
                WATCHED.set(0);
                push(Ev::Leave(me));
            }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => push(Ev::Press(me, Button::Left, x, y)),
            WM_RBUTTONDOWN => push(Ev::Press(me, Button::Right, x, y)),
            WM_MBUTTONDOWN => push(Ev::Press(me, Button::Middle, x, y)),
            WM_LBUTTONUP => push(Ev::Release(me, Button::Left, x, y)),
            WM_RBUTTONUP => push(Ev::Release(me, Button::Right, x, y)),
            WM_MBUTTONUP => push(Ev::Release(me, Button::Middle, x, y)),
            WM_CAPTURECHANGED => push(Ev::Lost),
            WM_POINTERDOWN | WM_POINTERUPDATE | WM_POINTERUP | WM_POINTERCAPTURECHANGED => {
                if !start_touch(h, m, w, x, y) {
                    return DefWindowProcW(h, m, w, l);
                }
            }
            WM_MOUSEWHEEL => {
                let mut p = POINT { x, y };
                let _ = ScreenToClient(h, &mut p);
                push(Ev::Wheel(me, (w.0 >> 16) as i16 as i32, p.x, p.y));
            }
            WM_GESTURENOTIFY => {
                if let Some(notice) = (l.0 as *const GESTURENOTIFYSTRUCT).as_ref() {
                    let config = pan_config(me, notice.ptsLocation);
                    let _ = SetGestureConfig(h, 0, &[config], size_of::<GESTURECONFIG>() as u32);
                }
                return DefWindowProcW(h, m, w, l);
            }
            WM_GESTURE => {
                let handle = HGESTUREINFO(l.0 as _);
                let mut info = GESTUREINFO { cbSize: size_of::<GESTUREINFO>() as u32, ..Default::default() };
                // DefWindowProc owns the handle for unhandled gestures, including GID_BEGIN and GID_END.
                if GetGestureInfo(handle, &mut info).is_err() || info.dwID != GID_PAN.0 {
                    return DefWindowProcW(h, m, w, l);
                }
                let _ = CloseGestureInfoHandle(handle);
                let pan = Pan { id: info.dwInstanceID, y: info.ptsLocation.y.into(), begin: info.dwFlags & GF_BEGIN != 0, end: info.dwFlags & GF_END != 0 };
                push(Ev::Pan(me, pan));
            }
            WM_SETCURSOR => {
                if let Ok(c) = LoadCursorW(None, cursor_id(CURSOR.get())) {
                    SetCursor(Some(c));
                }
                return LRESULT(1);
            }
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                push(Ev::Key(w.0 as u16));
                // Alt+F4 must reach nobody, F10 must not open a menu.
                if m == WM_KEYDOWN {
                    return LRESULT(0);
                }
            }
            // Smooth draws its own text fields. Letting DefWindowProc create the default
            // composition window produces a second, floating input box for Vietnamese Telex.
            // Read the IME strings ourselves and render the composition inline instead.
            WM_IME_STARTCOMPOSITION => {
                push(Ev::Ime { composition: String::new(), result: String::new() });
                return LRESULT(0);
            }
            WM_IME_COMPOSITION => {
                push(ime_event(h, l.0 as u32));
                return LRESULT(0);
            }
            WM_IME_ENDCOMPOSITION => {
                push(Ev::Ime { composition: String::new(), result: String::new() });
                return LRESULT(0);
            }
            WM_SYSCOMMAND | WM_CLOSE => return LRESULT(0),
            WM_CHAR => {
                let u = w.0 as u16;
                if (0xD800..0xDC00).contains(&u) {
                    HIGH.set(u);
                } else {
                    let pair = [HIGH.take(), u];
                    let s = if (0xDC00..0xE000).contains(&u) { &pair[..] } else { &pair[1..] };
                    if let Some(Ok(c)) = char::decode_utf16(s.iter().copied()).next() {
                        push(Ev::Char(c));
                    }
                }
            }
            WM_ACTIVATE => {
                push(Ev::Active(me, w.0 & 0xffff != WA_INACTIVE as usize));
                // This is what gives the window the keyboard.
                return DefWindowProcW(h, m, w, l);
            }
            WM_CLIPBOARDUPDATE => push(Ev::Clipboard),
            WM_SETTINGCHANGE if w.0 as u32 == SPI_SETWORKAREA.0 => push(Ev::WorkArea),
            WM_SETTINGCHANGE => push(Ev::Settings(w.0 as u32)),
            WM_DISPLAYCHANGE | WM_DPICHANGED => push(Ev::Display),
            WM_POWERBROADCAST => match w.0 as u32 {
                PBT_APMRESUMEAUTOMATIC => push(Ev::Resumed),
                PBT_POWERSETTINGCHANGE => {
                    let s = &*(l.0 as *const POWERBROADCAST_SETTING);
                    if s.PowerSetting == windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE {
                        push(Ev::Visible(s.Data[0] != 0));
                    }
                }
                _ => push(Ev::Power),
            },
            WM_WTSSESSION_CHANGE => match w.0 as u32 {
                WTS_SESSION_LOCK => push(Ev::Visible(false)),
                WTS_SESSION_UNLOCK => push(Ev::Visible(true)),
                _ => {}
            },
            WM_QUERYENDSESSION => {
                push(Ev::Ending);
                return LRESULT(1);
            }
            WM_ENDSESSION if w.0 != 0 => smooth_platform::taskbar::give_back(std::time::Duration::from_secs(2)),
            WM_GETOBJECT => {
                if let Some(r) = crate::uia::answer(h, w, l) {
                    return r;
                }
                return DefWindowProcW(h, m, w, l);
            }
            // Appbar notifications do not activate a window or raise the taskbar.
            STRIP => match w.0 as u32 {
                ABN_POSCHANGED | ABN_STATECHANGE => push(Ev::WorkArea),
                ABN_FULLSCREENAPP => push(Ev::Shell(0, 0)),
                _ => {}
            },
            CLAUDE_CHANGED => push(Ev::ClaudeChanged),
            _ if m == shell && shell != 0 => push(Ev::Shell(w.0 as u32, l.0)),
            _ if m == explorer && explorer != 0 => push(Ev::Explorer),
            _ if m == call && call != 0 => push(Ev::Call(if w.0 == Call::Quit as usize { Call::Quit } else { Call::Show })),
            _ => return DefWindowProcW(h, m, w, l),
        }
        LRESULT(0)
    }
}

unsafe fn ime_event(h: HWND, flags: u32) -> Ev {
    use windows::Win32::UI::Input::Ime::*;

    let c = ImmGetContext(h);
    if c.is_invalid() {
        return Ev::Ime { composition: String::new(), result: String::new() };
    }
    let read = |what| {
        let bytes = ImmGetCompositionStringW(c, what, None, 0);
        if bytes <= 0 {
            return String::new();
        }
        let words = (bytes as usize).div_ceil(2);
        let mut buf = vec![0u16; words];
        let got = ImmGetCompositionStringW(c, what, Some(buf.as_mut_ptr().cast()), bytes as u32);
        let words = (got.max(0) as usize / 2).min(buf.len());
        String::from_utf16_lossy(&buf[..words])
    };
    let composition = if flags & GCS_COMPSTR.0 != 0 { read(GCS_COMPSTR) } else { String::new() };
    let result = if flags & GCS_RESULTSTR.0 != 0 { read(GCS_RESULTSTR) } else { String::new() };
    let _ = ImmReleaseContext(h, c);
    Ev::Ime { composition, result }
}

pub const CLASS: PCWSTR = w!("SmoothShell");
const HOST: PCWSTR = w!("SmoothShellHost");

pub fn bind(host: isize, key: u8, on: bool) -> bool {
    unsafe {
        let _ = UnregisterHotKey(Some(hwnd(host)), key as i32);
        !on || RegisterHotKey(Some(hwnd(host)), key as i32, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, u32::from(b'0' + key)).is_ok()
    }
}

pub fn register() -> Result<()> {
    unsafe {
        let hi = GetModuleHandleW(None)?;
        IDS.set([RegisterWindowMessageW(w!("SHELLHOOK")), RegisterWindowMessageW(w!("TaskbarCreated")), call_message()]);
        for name in [CLASS, HOST] {
            let wc = WNDCLASSW { style: CS_DBLCLKS, lpfnWndProc: Some(proc), hInstance: hi.into(), lpszClassName: name, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() };
            if RegisterClassW(&wc) == 0 {
                return Err(Error::from_thread());
            }
        }
        Ok(())
    }
}

/// Instances with different data are different programs.
fn home() -> HSTRING {
    smooth_platform::util::data_dir().as_os_str().into()
}
/// The window that hears about the system. Never shown.
pub fn host() -> Result<isize> {
    unsafe {
        let hi = GetModuleHandleW(None)?;
        let h = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, HOST, &home(), WS_POPUP, 0, 0, 0, 0, None, None, Some(hi.into()), None)?;
        let _ = RegisterShellHookWindow(h);
        let _ = RegisterPowerSettingNotification(h.into(), &windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);
        let _ = WTSRegisterSessionNotification(h, NOTIFY_FOR_THIS_SESSION);
        // Another instance may run without our rights, or with more.
        let _ = ChangeWindowMessageFilterEx(h, call_message(), MSGFLT_ALLOW, None);
        smooth_platform::clipboard::watch(id(h));
        Ok(id(h))
    }
}

/// Windows 10 has a host brush but lacks DWMWA_USE_HOSTBACKDROPBRUSH. As in Smooth 0.7.1,
/// opt in before attaching a composition target. The accent policy is an optional shell extension.
fn win10_backdrop(window: HWND) -> bool {
    #[repr(C)]
    struct AccentPolicy {
        state: u32,
        flags: u32,
        colour: u32,
        animation: u32,
    }
    #[repr(C)]
    struct AttributeData {
        attribute: u32,
        data: *mut AccentPolicy,
        size: usize,
    }
    const WCA_ACCENT_POLICY: u32 = 19;
    const ACCENT_ENABLE_HOSTBACKDROP: u32 = 5;
    type SetAttribute = unsafe extern "system" fn(HWND, *mut AttributeData) -> BOOL;

    let mut policy = AccentPolicy { state: ACCENT_ENABLE_HOSTBACKDROP, flags: 0, colour: 0, animation: 0 };
    let mut data = AttributeData { attribute: WCA_ACCENT_POLICY, data: &mut policy, size: size_of::<AccentPolicy>() };
    unsafe {
        let Ok(user32) = GetModuleHandleW(w!("user32.dll")) else { return false };
        let Some(address) = GetProcAddress(user32, s!("SetWindowCompositionAttribute")) else { return false };
        let set = std::mem::transmute::<unsafe extern "system" fn() -> isize, SetAttribute>(address);
        set(window, &mut data).as_bool()
    }
}

fn prepare_backdrop(show: HWND, version: WindowsVersion) -> bool {
    use windows::Win32::Graphics::Dwm::*;
    // Setting the layered alpha after a successful accent policy removes the backdrop on Windows 10.
    if version == WindowsVersion::Win10 && win10_backdrop(show) {
        return true;
    }
    unsafe {
        let _ = SetLayeredWindowAttributes(show, COLORREF(0), 255, LWA_ALPHA);
        let on = BOOL(1);
        version == WindowsVersion::Win11 && DwmSetWindowAttribute(show, DWMWA_USE_HOSTBACKDROPBRUSH, &on as *const _ as _, size_of::<BOOL>() as u32).is_ok()
    }
}

/// A pair of windows covering one screen: one that shows things and lets every click through,
/// and one that is invisible and takes the clicks, but only where something is shown.
pub fn pair(x: i32, y: i32, w: i32, h: i32) -> Result<(isize, isize, bool)> {
    unsafe {
        let hi = GetModuleHandleW(None)?;
        let common = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
        let show = CreateWindowExW(common | WS_EX_TRANSPARENT | WS_EX_LAYERED, CLASS, w!(""), WS_POPUP, x, y, w, h, None, None, Some(hi.into()), None)?;
        let live = prepare_backdrop(show, WindowsVersion::current());
        let input = CreateWindowExW(common, CLASS, &HSTRING::from(smooth_core::APP), WS_POPUP, x, y, w, h, None, None, Some(hi.into()), None).inspect_err(|_| destroy(id(show)))?;
        SetWindowRgn(input, Some(CreateRectRgn(0, 0, 0, 0)), false);
        for h in [show, input] {
            let on = BOOL(1);
            use windows::Win32::Graphics::Dwm::*;
            // Neither shows up in Win+Tab, and "show desktop" leaves them alone.
            let _ = DwmSetWindowAttribute(h, DWMWA_EXCLUDED_FROM_PEEK, &on as *const _ as _, 4);
        }
        Ok((id(show), id(input), live))
    }
}
/// Let the window take clicks in these rounded boxes (`left, top, right, bottom, radius`) only.
pub fn region(input: isize, boxes: &[(i32, i32, i32, i32, i32)]) {
    unsafe {
        let all = CreateRectRgn(0, 0, 0, 0);
        for (l, t, r, b, q) in boxes {
            let one = CreateRoundRectRgn(*l, *t, *r + 1, *b + 1, *q * 2, *q * 2);
            CombineRgn(Some(all), Some(all), Some(one), RGN_OR);
            let _ = DeleteObject(one.into());
        }
        SetWindowRgn(hwnd(input), Some(all), false);
    }
}
pub fn visible(h: isize, on: bool) {
    unsafe {
        let _ = ShowWindow(hwnd(h), if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
    }
}
pub fn raise(h: isize) {
    unsafe {
        let _ = SetWindowPos(hwnd(h), Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
    }
}
pub fn destroy(h: isize) {
    unsafe {
        let _ = DestroyWindow(hwnd(h));
    }
}
/// Make the thread that owns a window look at the list of events.
pub fn nudge(h: isize) {
    unsafe {
        let _ = PostMessageW(Some(hwnd(h)), WM_NULL, WPARAM(0), LPARAM(0));
    }
}
/// Does one of our windows hold the mouse?
pub fn captured() -> bool {
    unsafe { !GetCapture().is_invalid() }
}
pub fn capture(h: Option<isize>) {
    unsafe {
        match h {
            Some(h) => {
                SetCapture(hwnd(h));
            }
            None => {
                let _ = ReleaseCapture();
            }
        }
    }
}
/// Take the keyboard.
pub fn focus(h: isize) {
    unsafe {
        let w = hwnd(h);
        smooth_platform::util::earn_foreground();
        if !SetForegroundWindow(w).as_bool() {
            let fg = GetForegroundWindow();
            let cur = GetCurrentThreadId();
            let other = if fg.is_invalid() { 0 } else { GetWindowThreadProcessId(fg, None) };
            let attached = other != 0 && other != cur && windows::Win32::System::Threading::AttachThreadInput(cur, other, true).as_bool();
            let _ = BringWindowToTop(w);
            let _ = SetForegroundWindow(w);
            if attached {
                let _ = windows::Win32::System::Threading::AttachThreadInput(cur, other, false);
            }
        }
        let _ = SetFocus(Some(w));
    }
}
/// Unlike GetKeyState this also sees releases that went to another window.
pub fn primary_down() -> bool {
    unsafe {
        let button = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
        GetAsyncKeyState(button.0 as i32) < 0
    }
}

pub fn held(k: VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(k.0 as i32) < 0 }
}
/// Tell the input method where the caret is, so its window opens next to it.
pub fn caret(h: isize, x: i32, y: i32, height: i32) {
    use windows::Win32::UI::Input::Ime::*;
    unsafe {
        let c = ImmGetContext(hwnd(h));
        if !c.is_invalid() {
            let p = POINT { x, y };
            let _ = ImmSetCompositionWindow(c, &COMPOSITIONFORM { dwStyle: CFS_POINT, ptCurrentPos: p, rcArea: Default::default() });
            let _ = ImmSetCandidateWindow(c, &CANDIDATEFORM { dwIndex: 0, dwStyle: CFS_EXCLUDE, ptCurrentPos: p, rcArea: RECT { left: x, top: y, right: x + 1, bottom: y + height } });
            let _ = ImmReleaseContext(hwnd(h), c);
        }
    }
}

/// Whether an instance is running and has come far enough to be spoken to.
pub fn there() -> bool {
    unsafe { FindWindowW(HOST, &home()).is_ok() }
}
/// Notify only the shell sharing this data directory, without taking foreground focus.
pub fn claude_changed() {
    unsafe {
        if let Ok(h) = FindWindowW(HOST, &home()) {
            let _ = PostMessageW(Some(h), CLAUDE_CHANGED, WPARAM(0), LPARAM(0));
        }
    }
}
/// Send a request to the instance that is already running.
pub fn call(c: Call) -> Option<u32> {
    unsafe {
        let h = FindWindowW(HOST, &home()).ok()?;
        let _ = AllowSetForegroundWindow(ASFW_ANY);
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        PostMessageW(Some(h), call_message(), WPARAM(c as usize), LPARAM(0)).ok().map(|_| pid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_finger_pan_is_limited_to_the_scrollable_viewport() {
        use windows::Win32::System::SystemServices::{GC_PAN, GC_PAN_WITH_INERTIA, GC_PAN_WITH_SINGLE_FINGER_HORIZONTALLY, GC_PAN_WITH_SINGLE_FINGER_VERTICALLY};
        let area = PanArea { window: 35, bounds: smooth_core::rect(-900.0, -200.0, 500.0, 400.0), inertia: true };
        let touch = POINTS { x: -755, y: -25 };
        set_pan_area(Some(area));
        let active = pan_config(35, touch);
        assert_eq!(active.dwID, GID_PAN);
        assert_ne!(active.dwWant & GC_PAN_WITH_SINGLE_FINGER_VERTICALLY.0, 0);
        assert_ne!(active.dwWant & GC_PAN_WITH_INERTIA.0, 0);
        assert_ne!(active.dwBlock & GC_PAN_WITH_SINGLE_FINGER_HORIZONTALLY.0, 0);
        assert_eq!(pan_config(36, touch).dwBlock, GC_PAN.0);
        assert_eq!(pan_config(35, POINTS { x: -755, y: -201 }).dwBlock, GC_PAN.0);
        assert_eq!(pan_config(35, POINTS { x: -400, y: 10 }).dwBlock, GC_PAN.0);
        set_pan_area(Some(PanArea { inertia: false, ..area }));
        let reduced = pan_config(35, touch);
        assert_ne!(reduced.dwBlock & GC_PAN_WITH_INERTIA.0, 0);
        assert_eq!(reduced.dwWant & reduced.dwBlock, 0);
        set_pan_area(None);
        assert_eq!(pan_config(35, touch).dwBlock, GC_PAN.0);
    }

    #[test]
    fn pan_follows_the_finger_and_ignores_late_events_from_previous_lists() {
        let mut last = None;
        let start = Pan { id: 8, y: 90, begin: true, end: false };
        let up = Pan { y: -60, begin: false, ..start };
        let down = Pan { y: 15, end: true, ..up };
        assert_eq!(up.delta(&mut last, 1.5), None);
        assert_eq!(start.delta(&mut last, 1.5), Some(0.0));
        assert_eq!(up.delta(&mut last, 1.5), Some(100.0));
        assert_eq!(down.delta(&mut last, 1.5), Some(-50.0));
        assert!(last.is_none());
        let next = Pan { id: 9, ..start };
        assert_eq!(next.delta(&mut last, 2.0), Some(0.0));
        assert_eq!(down.delta(&mut last, 2.0), None);
        assert_eq!(Pan { id: 9, ..up }.delta(&mut last, 2.0), Some(75.0));
    }

    #[test]
    fn work_area_messages_never_activate_the_taskbar() {
        for (message, value, expected) in [
            (STRIP, ABN_POSCHANGED, Ev::WorkArea),
            (STRIP, ABN_STATECHANGE, Ev::WorkArea),
            (STRIP, ABN_FULLSCREENAPP, Ev::Shell(0, 0)),
            (WM_SETTINGCHANGE, SPI_SETWORKAREA.0, Ev::WorkArea),
            (WM_SETTINGCHANGE, SPI_SETDESKWALLPAPER.0, Ev::Settings(SPI_SETDESKWALLPAPER.0)),
        ] {
            unsafe { proc(HWND::default(), message, WPARAM(value as usize), LPARAM(0)) };
            assert_eq!(next(), Some(expected));
            assert_eq!(next(), None);
        }
    }
}
