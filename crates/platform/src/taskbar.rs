//! Hiding the Windows taskbar, and always being able to bring it back.
//!
//! Before anything is hidden the original state is written to a file. As long as that file
//! exists the taskbar is ours to restore: on exit, by the guard process, or on the next start.
use crate::util::data_dir;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Threading::{GetCurrentProcessId, CREATE_NO_WINDOW};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

fn note() -> PathBuf {
    data_dir().join("taskbar.txt")
}

/// Explorer's taskbars. The tray host of this app has the same class name and must not be touched.
pub fn explorer_bars() -> Vec<HWND> {
    let mut out = vec![];
    unsafe {
        for class in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
            let mut after = None;
            while let Ok(h) = FindWindowExW(None, after, class, None) {
                let mut pid = 0;
                GetWindowThreadProcessId(h, Some(&mut pid));
                if pid != GetCurrentProcessId() && crate::util::process_path(pid).is_some_and(|p| p.to_lowercase().ends_with("\\explorer.exe")) {
                    out.push(h);
                }
                after = Some(h);
            }
        }
    }
    out
}

/// Ask the real shell taskbar, even when our tray is first in the window list.
pub fn toggle_desktop() -> bool {
    // Explorer's Show Desktop command. This is the same command for restoring the windows.
    const SHOW_DESKTOP: usize = 407;
    explorer_bars().first().is_some_and(|h| unsafe { PostMessageW(Some(*h), WM_COMMAND, WPARAM(SHOW_DESKTOP), LPARAM(0)).is_ok() })
}

fn data(h: HWND) -> APPBARDATA {
    APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: h, ..Default::default() }
}
fn state() -> u32 {
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data(HWND::default())) as u32 }
}
fn set_state(state: u32) {
    if let Some(h) = explorer_bars().first() {
        let mut d = data(*h);
        d.lParam = LPARAM(state as isize);
        unsafe { SHAppBarMessage(ABM_SETSTATE, &mut d) };
    }
}

/// Whoever asks Explorer for something waits for its answer, and on some computers that takes very long. So a thread
/// of its own does the asking, one thing after the other, and the interface never stands still for it.
fn ask(what: impl FnOnce() + Send + 'static) {
    type Job = Box<dyn FnOnce() + Send>;
    static ASKER: OnceLock<Sender<Job>> = OnceLock::new();
    let asker = ASKER.get_or_init(|| {
        let (tx, rx) = channel::<Job>();
        crate::util::thread("taskbar", move || rx.into_iter().for_each(|job| job()));
        tx
    });
    let _ = asker.send(Box::new(what));
}
/// Wait until all that was asked so far is done, but not for longer than that.
pub fn finish(time: Duration) -> bool {
    let (tx, rx) = channel();
    ask(move || {
        let _ = tx.send(());
    });
    let since = Instant::now();
    loop {
        match rx.recv_timeout(Duration::from_millis(5)) {
            Ok(()) => return true,
            Err(RecvTimeoutError::Timeout) if since.elapsed() < time => unsafe {
                // Explorer may be waiting for one of our windows itself. This lets them answer, and nothing else.
                let _ = PeekMessageW(&mut MSG::default(), None, 0, 0, PM_NOREMOVE | PM_QS_SENDMESSAGE);
            },
            Err(_) => return false,
        }
    }
}

/// Kept on a taskbar that was made clear, so whoever puts it back knows, also another process. The value says what
/// it was like.
const CLEAR: PCWSTR = w!("Smooth Pro.Clear");
const WAS_PLAIN: isize = 1;
// Nonzero values from here on store the original alpha, including 0, for the guard process.
const WAS_LAYERED: isize = 2;

/// Out of sight: a window that is entirely see-through also lets the mouse through. To Windows it stays a window that is shown, and it has to.
/// Programs that change the keyboard layout stop working without a taskbar, and Explorer has nothing to show again.
/// Waits for Explorer.
fn clear(h: HWND) {
    unsafe {
        let style = GetWindowLongPtrW(h, GWL_EXSTYLE);
        let layered = style & WS_EX_LAYERED.0 as isize != 0;
        if GetPropW(h, CLEAR).is_invalid() {
            let was = if layered {
                // If another program uses a colour key or per-pixel alpha, leave its attributes alone.
                let Some(original) = alpha(h) else { return };
                WAS_LAYERED + isize::from(original)
            } else {
                WAS_PLAIN
            };
            // Without the note nobody would make it solid again.
            if SetPropW(h, CLEAR, Some(HANDLE(was as _))).is_err() {
                return;
            }
        } else if layered && alpha(h) == Some(0) {
            return;
        }
        if !layered {
            SetWindowLongPtrW(h, GWL_EXSTYLE, style | WS_EX_LAYERED.0 as isize);
        }
        if SetLayeredWindowAttributes(h, COLORREF(0), 0, LWA_ALPHA).is_err() {
            solid(h);
        }
    }
}
fn is_clear(h: HWND) -> bool {
    alpha(h) == Some(0)
}
/// Every taskbar that can be seen goes: at once, and see-through as soon as Explorer has answered. One that cannot be made so stays hidden.
fn clear_all() {
    for h in explorer_bars() {
        cover_one(h);
        clear(h);
        if is_clear(h) && !unsafe { IsWindowVisible(h) }.as_bool() {
            let _ = unsafe { ShowWindowAsync(h, SW_SHOWNA) };
        }
    }
}
/// Not waiting: if Explorer hangs, the bar must not hang with it.
fn cover_one(h: HWND) -> bool {
    let seen = !is_clear(h) && unsafe { IsWindowVisible(h) }.as_bool();
    if seen {
        let _ = unsafe { ShowWindowAsync(h, SW_HIDE) };
    }
    seen
}
fn alpha(h: HWND) -> Option<u8> {
    let (mut a, mut how) = (255, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
    unsafe { GetLayeredWindowAttributes(h, None, Some(&mut a), Some(&mut how)) }.ok()?;
    (how == LWA_ALPHA).then_some(a)
}
/// Undo `clear`. What can be seen comes first and needs no answer.
fn solid(h: HWND) {
    unsafe {
        let was = GetPropW(h, CLEAR).0 as isize;
        if was == 0 {
            return;
        }
        let original = if was == WAS_PLAIN { 255 } else { (was - WAS_LAYERED) as u8 };
        let _ = SetLayeredWindowAttributes(h, COLORREF(0), original, LWA_ALPHA);
        if was == WAS_PLAIN {
            SetWindowLongPtrW(h, GWL_EXSTYLE, GetWindowLongPtrW(h, GWL_EXSTYLE) & !(WS_EX_LAYERED.0 as isize));
        }
        let _ = RemovePropW(h, CLEAR);
    }
}

/// It is not ours, or is being given back, so nobody may hide it again. A copy that never took it leaves it alone, even
/// if there is a note of another one.
static RETURNED: AtomicBool = AtomicBool::new(true);

pub fn hidden() -> bool {
    note().exists()
}
pub fn hide() {
    ask(|| {
        // At sign-in Explorer can appear after us. Do not save a guessed state.
        if explorer_bars().is_empty() {
            return;
        }
        let state = (!hidden()).then(state);
        if state.is_some_and(|s| smooth_core::store::write_atomic(&note(), s.to_string().as_bytes()).is_err()) {
            return;
        }
        RETURNED.store(false, SeqCst);
        // Out of sight first: that needs no answer.
        for h in explorer_bars() {
            cover_one(h);
        }
        clear_all();
        set_state(ABS_AUTOHIDE);
        clear_all();
    });
}
/// Hide what Explorer has made anew, such as the taskbar of another screen.
pub fn cover() {
    if RETURNED.load(SeqCst) || !hidden() {
        return;
    }
    if explorer_bars().into_iter().filter(|h| cover_one(*h)).count() > 0 {
        ask(|| {
            if !RETURNED.load(SeqCst) && hidden() {
                clear_all();
            }
        });
    }
}
/// After Explorer restarted: its new taskbar knows nothing of the old one.
pub fn cover_again() {
    cover();
    ask(|| {
        if !RETURNED.load(SeqCst) && hidden() {
            clear_all();
            // Being told makes Explorer arrange its taskbars anew, and it may show one of them again over that.
            if state() & ABS_AUTOHIDE == 0 {
                set_state(ABS_AUTOHIDE);
                clear_all();
            }
        }
    });
}
/// Put everything back, without waiting for Explorer longer than that. The guard does what is not done by then.
pub fn give_back(time: Duration) {
    ask(restore);
    if !time.is_zero() {
        finish(time);
    }
}
/// Put everything back. Safe to call at any time, from any process, but it waits for Explorer.
pub fn restore() {
    let Ok(t) = std::fs::read_to_string(note()) else { return };
    let bars = explorer_bars();
    if bars.is_empty() {
        // Explorer is not running; it will start with a visible taskbar and the note stays for later.
        return;
    }
    RETURNED.store(true, SeqCst);
    let show = || {
        for h in &bars {
            unsafe {
                let _ = ShowWindowAsync(*h, SW_SHOWNA);
            }
        }
    };
    show();
    bars.iter().for_each(|h| solid(*h));
    set_state(t.trim().parse().unwrap_or(ABS_ALWAYSONTOP));
    // Not before Explorer has answered. If it never does, there still is something for the guard to go by.
    let _ = std::fs::remove_file(note());
    // Another copy that is still running may have hidden it in the meantime.
    show();
}

/// A taskbar that hides itself can come back stuck in view, until the pointer passes over it.
/// Called once things have calmed down after `restore`.
pub fn settle() {
    let stuck = || unsafe {
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        explorer_bars().into_iter().any(|h| {
            let mut r = RECT::default();
            let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let ok = IsWindowVisible(h).as_bool() && GetWindowRect(h, &mut r).is_ok() && GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m).as_bool();
            let s = m.rcMonitor;
            let inside = (r.right.min(s.right) - r.left.max(s.left)).max(0) * (r.bottom.min(s.bottom) - r.top.max(s.top)).max(0);
            // In use, or meant to be there: not stuck.
            ok && inside * 2 > (r.right - r.left) * (r.bottom - r.top) && !PtInRect(&r, p).as_bool()
        })
    };
    let state = state();
    if state & ABS_AUTOHIDE != 0 && !hidden() && stuck() {
        set_state(ABS_ALWAYSONTOP);
        set_state(state);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
    edge: u32,
    rect: RECT,
}
impl Bounds {
    fn new(m: &crate::util::Monitor, top: bool, height: i32) -> Self {
        let y = if top { m.y } else { m.y + m.h - height };
        let rect = RECT { left: m.x, top: y, right: m.x + m.w, bottom: y + height };
        Self { edge: if top { ABE_TOP } else { ABE_BOTTOM }, rect }
    }

    fn reserved(self, work: RECT) -> bool {
        if self.edge == ABE_TOP {
            work.top >= self.rect.bottom
        } else {
            work.bottom <= self.rect.top
        }
    }

    /// The overlay is fixed to the monitor edge. Another appbar may already
    /// reserve part of that space, so only request the part still needed.
    fn fit(self, mut approved: RECT) -> Option<RECT> {
        if self.edge == ABE_TOP {
            approved.bottom = self.rect.bottom;
        } else {
            approved.top = self.rect.top;
        }
        (approved.right > approved.left && approved.bottom > approved.top).then_some(approved)
    }
}

/// Reserves a strip along the screen edge, so maximised windows do not go under the bar.
pub struct Strip {
    hwnd: isize,
    message: u32,
    wanted: Option<Bounds>,
    pending: Arc<AtomicBool>,
    check_at: Option<Instant>,
    retries: usize,
}
impl Strip {
    pub fn new(hwnd: isize, message: u32) -> Strip {
        Strip { hwnd, message, wanted: None, pending: Arc::default(), check_at: None, retries: 0 }
    }
    pub fn set(&mut self, m: &crate::util::Monitor, top: bool, height: i32) {
        let wanted = Bounds::new(m, top, height);
        if self.wanted == Some(wanted) {
            return;
        }
        self.retries = 0;
        let first = self.wanted.replace(wanted).is_none();
        self.place(wanted, first);
    }

    /// Check the actual work area, independently of whether the request succeeded.
    pub fn reserved(&self, m: &crate::util::Monitor) -> Option<bool> {
        let wanted = self.wanted?;
        let screen = RECT { left: m.x, top: m.y, right: m.x + m.w, bottom: m.y + m.h };
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !unsafe { GetMonitorInfoW(HMONITOR(m.id as _), &mut info) }.as_bool() || info.rcMonitor != screen {
            return None;
        }
        Some(wanted.reserved(info.rcWork))
    }

    /// Explorer can forget an appbar or reset rcWork after accepting ABM_SETPOS.
    /// Returns true just once when a new reservation has settled.
    pub fn check(&mut self, m: &crate::util::Monitor) -> bool {
        let Some(wanted) = self.wanted else { return false };
        if self.pending.load(SeqCst) || self.check_at.is_some_and(|t| t > Instant::now()) {
            return false;
        }
        let Some(reserved) = self.reserved(m) else { return false };
        if reserved {
            self.retries = 0;
            return self.check_at.take().is_some();
        }
        self.retries = (self.retries + 1).min(3);
        self.place(wanted, true);
        false
    }

    fn place(&mut self, wanted: Bounds, register: bool) {
        // Slider changes can queue many sizes while Explorer is busy. The newest wins.
        self.pending.store(false, SeqCst);
        self.pending = Arc::new(AtomicBool::new(true));
        let pending = self.pending.clone();
        let (hwnd, message) = (self.hwnd, self.message);
        self.check_at = Some(Instant::now() + Duration::from_millis([300, 1000, 4000, 15000][self.retries]));
        ask(move || {
            // The next size still needs this registration if it supersedes the first placement.
            if register {
                let mut d = data(crate::util::hwnd(hwnd));
                d.uCallbackMessage = message;
                unsafe { SHAppBarMessage(ABM_NEW, &mut d) };
            }
            if pending.load(SeqCst) {
                let r = wanted.rect;
                send_out([hwnd as i64, wanted.edge as i64, r.left as i64, r.top as i64, r.right as i64, r.bottom as i64]);
                pending.store(false, SeqCst);
            }
        });
    }
}
impl Drop for Strip {
    fn drop(&mut self) {
        self.pending.store(false, SeqCst);
        let h = self.hwnd;
        ask(move || {
            unsafe { SHAppBarMessage(ABM_REMOVE, &mut data(crate::util::hwnd(h))) };
        });
    }
}

/// How a second copy of the program is told to place a strip, see `place`.
pub const PLACE: &str = "--strip";

/// Windows gives the rectangle of a strip to the process that owns `Shell_TrayWnd`, in shared memory. But where our tray
/// host is in front that is ourselves, and to its own process it gives a mere address, which means nothing to Explorer when
/// the host passes it on. So another process has to ask.
fn send_out(strip: [i64; 6]) {
    let Ok(exe) = std::env::current_exe() else { return };
    let Ok(mut child) = Command::new(exe).arg(PLACE).args(strip.map(|n| n.to_string())).creation_flags(CREATE_NO_WINDOW.0).spawn() else { return };
    // If Explorer hangs, so does whoever asks it, and the next request must not wait for that.
    let since = Instant::now();
    while matches!(child.try_wait(), Ok(None)) {
        if since.elapsed() > Duration::from_secs(3) {
            let _ = child.kill();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
/// The other process: window, edge, left, top, right, bottom. The window must have its `Strip` already.
pub fn place(args: &[String]) {
    let [h, edge, left, top, right, bottom] = args else { return };
    let (Ok(h), Ok(edge)) = (h.parse(), edge.parse()) else { return };
    let (Ok(left), Ok(top), Ok(right), Ok(bottom)) = (left.parse(), top.parse(), right.parse(), bottom.parse()) else { return };
    if h == 0 || !matches!(edge, ABE_TOP | ABE_BOTTOM) || left >= right || top >= bottom {
        return;
    }
    let wanted = Bounds { edge, rect: RECT { left, top, right, bottom } };
    let mut d = data(crate::util::hwnd(h));
    d.uEdge = edge;
    d.rc = wanted.rect;
    if unsafe { SHAppBarMessage(ABM_QUERYPOS, &mut d) } == 0 {
        return;
    }
    let Some(rect) = wanted.fit(d.rc) else { return };
    d.rc = rect;
    unsafe { SHAppBarMessage(ABM_SETPOS, &mut d) };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn covering_a_window_twice_and_restoring_preserves_its_layered_style() {
        // Test against our own invisible windows, never Explorer.
        unsafe {
            for original in [None, Some(0), Some(149), Some(255)] {
                let ex = if original.is_some() { WS_EX_LAYERED } else { WINDOW_EX_STYLE::default() };
                let h = CreateWindowExW(ex, w!("STATIC"), None, WS_POPUP, 0, 0, 10, 10, None, None, None, None).unwrap();
                if let Some(value) = original {
                    SetLayeredWindowAttributes(h, COLORREF(0), value, LWA_ALPHA).unwrap();
                }
                let style = GetWindowLongPtrW(h, GWL_EXSTYLE);
                clear(h);
                clear(h);
                assert!(is_clear(h));
                solid(h);
                solid(h);
                assert_eq!(GetWindowLongPtrW(h, GWL_EXSTYLE), style);
                assert_eq!(alpha(h), original);
                assert!(GetPropW(h, CLEAR).is_invalid());
                DestroyWindow(h).unwrap();
            }
        }
    }

    #[test]
    fn strip_uses_physical_bounds_on_each_monitor_and_detects_lost_space() {
        let m = crate::util::Monitor { id: 1, x: -1920, y: -360, w: 1920, h: 1080, scale: 1.5, name: String::new(), primary: false };
        let screen = RECT { left: -1920, top: -360, right: 0, bottom: 720 };
        let top = Bounds::new(&m, true, 68);
        let bottom = Bounds::new(&m, false, 68);
        assert_eq!(top.rect, RECT { bottom: -292, ..screen });
        assert_eq!(bottom.rect, RECT { top: 652, ..screen });
        for bounds in [top, bottom] {
            assert!(!bounds.reserved(screen));
            assert_eq!(bounds.fit(screen), Some(bounds.rect));
        }
        let work = RECT { top: -292, bottom: 652, ..screen };
        assert!(top.reserved(work) && bottom.reserved(work));
        assert!(!top.reserved(RECT { top: -293, ..work }));
        assert!(!bottom.reserved(RECT { bottom: 653, ..work }));
        assert!(bottom.reserved(RECT { bottom: 640, ..work }));
        assert_eq!(top.fit(work), None);
        assert_eq!(bottom.fit(work), None);
        let partial = RECT { top: -358, bottom: 718, ..screen };
        assert_eq!(top.fit(partial), Some(RECT { bottom: -292, ..partial }));
        assert_eq!(bottom.fit(partial), Some(RECT { top: 652, ..partial }));
    }

    #[test]
    fn nobody_waits_for_an_explorer_that_does_not_answer() {
        let (tx, rx) = channel::<()>();
        let (done, order) = channel();
        let first = done.clone();
        ask(move || {
            let _ = rx.recv();
            let _ = first.send(1);
        });
        ask(move || {
            let _ = done.send(2);
        });
        assert!(!finish(Duration::from_millis(30)), "it is still busy, and we go on");
        drop(tx);
        assert!(finish(Duration::from_secs(5)));
        assert_eq!(order.iter().collect::<Vec<_>>(), [1, 2]);
    }
}
