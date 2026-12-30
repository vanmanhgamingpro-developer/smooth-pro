//! Small helpers shared by the other modules.
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::Time::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn hwnd(h: isize) -> HWND {
    HWND(h as _)
}
pub fn id(h: HWND) -> isize {
    h.0 as isize
}
/// Text of a fixed-size, zero-terminated buffer.
pub fn text(buf: &[u16]) -> String {
    String::from_utf16_lossy(&buf[..buf.iter().position(|c| *c == 0).unwrap_or(buf.len())])
}
pub fn read(path: impl AsRef<Path>) -> Option<String> {
    read_up_to(path.as_ref(), 8 << 20)
}
fn read_up_to(path: &Path, most: u64) -> Option<String> {
    let mut b = vec![];
    std::fs::File::open(path).ok()?.take(most + 1).read_to_end(&mut b).ok()?;
    (b.len() as u64 <= most).then(|| String::from_utf8_lossy(&b).into_owned())
}
/// Take over a string allocated by COM.
pub fn take(p: PWSTR) -> String {
    unsafe {
        if p.is_null() {
            return String::new();
        }
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as _));
        s
    }
}

/// `%LOCALAPPDATA%\Smooth`, or `SMOOTH_HOME` for tests and portable use.
pub fn data_dir() -> PathBuf {
    if let Some(p) = std::env::var_os("SMOOTH_HOME") {
        return p.into();
    }
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join(smooth_core::APP)
}
/// Resolve Windows tools independently of the working directory and PATH.
pub fn system_dir() -> Option<PathBuf> {
    use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
    let mut dir = [0u16; 512];
    let n = unsafe { GetSystemDirectoryW(Some(&mut dir)) } as usize;
    (n > 0 && n < dir.len()).then(|| PathBuf::from(String::from_utf16_lossy(&dir[..n])))
}

pub fn system_installer() -> Option<PathBuf> {
    Some(system_dir()?.join("msiexec.exe"))
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}
const EPOCH: i64 = 11_644_473_600;
/// Seconds of local time for a moment in UTC, daylight saving included.
pub fn to_local(utc: i64) -> i64 {
    unsafe {
        let t = ((utc + EPOCH) * 10_000_000) as u64;
        let ft = FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 };
        let (mut s, mut l, mut out) = (SYSTEMTIME::default(), SYSTEMTIME::default(), FILETIME::default());
        if FileTimeToSystemTime(&ft, &mut s).is_err() || SystemTimeToTzSpecificLocalTime(None, &s, &mut l).is_err() || SystemTimeToFileTime(&l, &mut out).is_err() {
            return utc;
        }
        ((out.dwHighDateTime as u64) << 32 | out.dwLowDateTime as u64) as i64 / 10_000_000 - EPOCH
    }
}
pub fn local_now() -> i64 {
    to_local(now())
}

/// Use the Windows locale's separators, hour padding and day period on the taskbar.
pub fn local_time_label(now: i64, seconds: bool) -> Option<String> {
    use windows::Win32::Globalization::{GetTimeFormatEx, TIME_NOSECONDS};
    let time = SYSTEMTIME { wHour: (now.rem_euclid(86_400) / 3600) as u16, wMinute: (now.rem_euclid(3600) / 60) as u16, wSecond: now.rem_euclid(60) as u16, ..Default::default() };
    let mut buf = [0; 128];
    let flags = if seconds { Default::default() } else { TIME_NOSECONDS };
    let n = unsafe { GetTimeFormatEx(None, flags, Some(&time), None, Some(&mut buf)) };
    (n > 0).then(|| text(&buf))
}

/// Use the user's regional short date, including custom separators and day order.
pub fn short_date(day: smooth_core::date::Date) -> String {
    use windows::Win32::Globalization::{GetDateFormatEx, DATE_SHORTDATE};
    let date = SYSTEMTIME { wYear: day.y as u16, wMonth: day.m as u16, wDay: day.d as u16, ..Default::default() };
    let mut buf = [0; 128];
    let n = unsafe { GetDateFormatEx(None, DATE_SHORTDATE, Some(&date), None, Some(&mut buf), None) };
    if n > 0 {
        text(&buf)
    } else {
        day.key()
    }
}

pub fn reg_u32(root: HKEY, path: &str, name: &str) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { RegGetValueW(root, &HSTRING::from(path), &HSTRING::from(name), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)) }.is_ok().then_some(v)
}
pub fn reg_bytes(root: HKEY, path: &str, name: &str) -> Option<Vec<u8>> {
    let (path, name) = (HSTRING::from(path), HSTRING::from(name));
    unsafe {
        let mut n = 0u32;
        RegGetValueW(root, &path, &name, RRF_RT_ANY, None, None, Some(&mut n)).ok().ok()?;
        let mut v = vec![0u8; n as usize];
        RegGetValueW(root, &path, &name, RRF_RT_ANY, None, Some(v.as_mut_ptr() as _), Some(&mut n)).ok().ok()?;
        v.truncate(n as usize);
        Some(v)
    }
}
/// The names of the keys under a key.
pub fn reg_keys(root: HKEY, path: &str) -> Vec<String> {
    let mut out = vec![];
    unsafe {
        let mut k = HKEY::default();
        if RegOpenKeyExW(root, &HSTRING::from(path), None, KEY_READ, &mut k).is_ok() {
            // No key has a longer name.
            let (mut b, mut n) = ([0u16; 256], 256);
            while RegEnumKeyExW(k, out.len() as u32, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None).is_ok() {
                out.push(String::from_utf16_lossy(&b[..n as usize]));
                n = 256;
            }
            let _ = RegCloseKey(k);
        }
    }
    out
}
pub fn reg_text(root: HKEY, path: &str, name: &str) -> Option<String> {
    let b = reg_bytes(root, path, name)?;
    Some(text(&b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>()))
}
pub fn windows_build() -> Option<u32> {
    static BUILD: std::sync::LazyLock<Option<u32>> =
        std::sync::LazyLock::new(|| reg_text(HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuildNumber").and_then(|s| s.parse().ok()));
    *BUILD
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowsVersion {
    Unknown,
    Unsupported,
    Win10,
    Win11,
}

impl WindowsVersion {
    fn from_build(build: Option<u32>) -> Self {
        match build {
            Some(22000..) => Self::Win11,
            Some(18363..) => Self::Win10,
            Some(_) => Self::Unsupported,
            None => Self::Unknown,
        }
    }

    pub fn current() -> Self {
        Self::from_build(windows_build())
    }
}

pub fn win11() -> bool {
    WindowsVersion::current() == WindowsVersion::Win11
}
pub fn reg_set_text(root: HKEY, path: &str, name: &str, value: &str) -> Result<()> {
    let v: Vec<u16> = value.encode_utf16().chain([0]).collect();
    unsafe { RegSetKeyValueW(root, &HSTRING::from(path), &HSTRING::from(name), REG_SZ.0, Some(v.as_ptr() as _), v.len() as u32 * 2).ok() }
}
pub fn reg_set_u32(root: HKEY, path: &str, name: &str, value: u32) -> Result<()> {
    unsafe { RegSetKeyValueW(root, &HSTRING::from(path), &HSTRING::from(name), REG_DWORD.0, Some(&value as *const _ as _), 4).ok() }
}
pub fn reg_delete(root: HKEY, path: &str, name: &str) {
    unsafe {
        let _ = RegDeleteKeyValueW(root, &HSTRING::from(path), &HSTRING::from(name));
    }
}

/// Removes a key and everything in it.
pub fn reg_delete_tree(root: HKEY, path: &str) {
    unsafe {
        let _ = RegDeleteTreeW(root, &HSTRING::from(path));
    }
}
/// The old eight-letter form of a path, which has no spaces; the path itself where there is none.
pub fn short_path(p: &std::path::Path) -> String {
    let mut b = [0u16; 1024];
    let n = unsafe { windows::Win32::Storage::FileSystem::GetShortPathNameW(&HSTRING::from(p.as_os_str()), Some(&mut b)) } as usize;
    let long = p.to_string_lossy();
    if n == 0 || n >= b.len() || !long.contains(' ') {
        long.into_owned()
    } else {
        text(&b[..n])
    }
}

/// Whether decimals are written with a comma, as the region settings of Windows have it.
pub fn decimal_comma() -> bool {
    reg_text(HKEY_CURRENT_USER, r"Control Panel\International", "sDecimal").is_some_and(|d| d == ",")
}
/// Whether points part the thousands of a number there.
pub fn thousand_points() -> bool {
    reg_text(HKEY_CURRENT_USER, r"Control Panel\International", "sThousand").is_some_and(|d| d == ".")
}

/// Choices the user made in Windows that the shell follows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemLook {
    pub dark: bool,
    pub transparency: bool,
    pub animations: bool,
    pub h24: bool,
    pub language: smooth_core::config::Lang,
    /// The accent colour of Windows as `0xrrggbb`. Programs with moving wallpapers can keep it in step with the picture.
    pub accent: Option<u32>,
}
pub fn system_look() -> SystemLook {
    const P: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    unsafe {
        let mut anim = BOOL(1);
        let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut anim as *mut _ as _), Default::default());
        let mut lang = [0u16; 85];
        windows::Win32::Globalization::GetUserDefaultLocaleName(&mut lang);
        use smooth_core::config::Lang;
        let language = match windows::Win32::Globalization::GetUserDefaultUILanguage() & 0x3ff {
            0x2a => Lang::Vi,
            0x15 => Lang::Pl,
            _ => match text(&lang).split('-').next() {
                Some("vi") => Lang::Vi,
                Some("pl") => Lang::Pl,
                _ => Lang::En,
            },
        };
        let h24 = reg_text(HKEY_CURRENT_USER, r"Control Panel\International", "sShortTime").is_none_or(|f| f.contains('H'));
        SystemLook {
            dark: reg_u32(HKEY_CURRENT_USER, P, "SystemUsesLightTheme") != Some(1),
            transparency: reg_u32(HKEY_CURRENT_USER, P, "EnableTransparency") != Some(0),
            animations: anim.as_bool(),
            h24,
            language,
            // Kept as 0xaabbggrr.
            accent: reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\DWM", "AccentColor").map(|c| c.swap_bytes() >> 8),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub id: isize,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub scale: f32,
    pub primary: bool,
}

impl Monitor {
    /// A display change can invalidate a monitor handle between enumeration and use.
    pub(crate) fn work_area(&self) -> Option<RECT> {
        let screen = RECT { left: self.x, top: self.y, right: self.x + self.w, bottom: self.y + self.h };
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !unsafe { GetMonitorInfoW(HMONITOR(self.id as _), &mut info) }.as_bool() || info.rcMonitor != screen {
            return None;
        }
        Some(info.rcWork)
    }

    /// Keep the visual and input windows inside the desktop available beside Explorer.
    pub fn within_work_area(&self) -> Self {
        self.clipped(self.work_area())
    }

    fn clipped(&self, area: Option<RECT>) -> Self {
        let Some(r) = area else { return self.clone() };
        let (x, y) = (r.left.max(self.x), r.top.max(self.y));
        let (right, bottom) = (r.right.min(self.x + self.w), r.bottom.min(self.y + self.h));
        if right <= x || bottom <= y {
            return self.clone();
        }
        Self { x, y, w: right - x, h: bottom - y, ..self.clone() }
    }
}

/// The monitor interface path survives a change of display number or desktop position.
pub fn monitor_identity(m: &Monitor) -> (String, String) {
    let mut device = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
    let ok = unsafe { EnumDisplayDevicesW(&HSTRING::from(&m.name), 0, &mut device, 1).as_bool() };
    let key = text(&device.DeviceID);
    let label = text(&device.DeviceString);
    if !ok || key.is_empty() {
        (m.name.clone(), m.name.clone())
    } else {
        (key, label)
    }
}
pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn add(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
        unsafe {
            let out = &mut *(l.0 as *mut Vec<Monitor>);
            let mut i = MONITORINFOEXW::default();
            i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if GetMonitorInfoW(m, &mut i as *mut _ as _).as_bool() {
                let (mut dx, mut dy) = (96, 96);
                let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
                let r = i.monitorInfo.rcMonitor;
                out.push(Monitor {
                    id: m.0 as isize,
                    name: text(&i.szDevice),
                    x: r.left,
                    y: r.top,
                    w: r.right - r.left,
                    h: r.bottom - r.top,
                    scale: dx as f32 / 96.0,
                    primary: i.monitorInfo.dwFlags & 1 != 0,
                });
            }
            true.into()
        }
    }
    let mut v: Vec<Monitor> = vec![];
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(add), LPARAM(&mut v as *mut _ as isize));
    }
    v.sort_by_key(|m| (!m.primary, m.x, m.y));
    v
}
pub fn cursor() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x, p.y)
}
/// Whether a key was pressed since this was last asked, whoever has the keyboard.
pub fn pressed(k: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(k.0 as i32) != 0 }
}
pub fn monitor_at(x: i32, y: i32) -> isize {
    unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST).0 as isize }
}

/// Open anything the shell can open: a path, a link, `ms-settings:` pages.
pub fn open(target: &str) -> bool {
    run(target, "", false)
}
/// Prefer the Spotify desktop URI and keep the web player as a fallback.
pub fn open_spotify(uri: &str) -> bool {
    if open(uri) {
        return true;
    }
    let fallback = uri.strip_prefix("spotify:search:").map_or_else(|| "https://open.spotify.com/".to_string(), |query| format!("https://open.spotify.com/search/{query}"));
    open(&fallback)
}
pub fn run(target: &str, args: &str, admin: bool) -> bool {
    let dir = std::path::Path::new(target).parent().filter(|p| p.is_dir()).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    unsafe {
        let r = ShellExecuteW(None, if admin { w!("runas") } else { w!("open") }, &HSTRING::from(target), &HSTRING::from(args), &HSTRING::from(dir), SW_SHOWNORMAL);
        r.0 as isize > 32
    }
}
/// Open a file with the program that changes such files.
pub fn edit(path: &str) -> bool {
    unsafe { ShellExecuteW(None, w!("edit"), &HSTRING::from(path), None, None, SW_SHOWNORMAL).0 as isize > 32 }
}
/// Show a file selected in its folder.
pub fn reveal(path: &str) {
    run("explorer.exe", &format!("/select,\"{path}\""), false);
}

/// Ask Windows for the right to bring a window forward. It is granted to whoever sent the last input.
pub fn earn_foreground() {
    unsafe {
        SendInput(&[INPUT { r#type: INPUT_MOUSE, ..Default::default() }], size_of::<INPUT>() as i32);
    }
}

pub fn thread(name: &str, f: impl FnOnce() + Send + 'static) {
    let r = std::thread::Builder::new().name(name.into()).stack_size(512 * 1024).spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        f();
    });
    if let Err(e) = r {
        eprintln!("cannot start a thread: {e}");
    }
}

pub fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut b, mut n) = ([0u16; 1024], 1024u32);
        let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        r.ok()?;
        Some(String::from_utf16_lossy(&b[..n as usize]))
    }
}
/// SHA-256 in small hexadecimal letters; empty if Windows cannot say.
pub fn sha256(b: &[u8]) -> String {
    use windows::Win32::Security::Cryptography::*;
    let mut sum = [0u8; 32];
    let ok = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut sum) }.is_ok();
    sum.iter().filter(|_| ok).map(|b| format!("{b:02x}")).collect()
}
/// Verify an IEEE P1363 signature with a Windows ECDSA P-256 public key blob.
pub fn verify_p256(public: &[u8; 72], message: &[u8], signature: &[u8]) -> bool {
    use windows::Win32::Security::Cryptography::*;
    let mut digest = [0u8; 32];
    let mut key = BCRYPT_KEY_HANDLE::default();
    unsafe {
        if signature.len() != 64 || BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, message, &mut digest).is_err() {
            return false;
        }
        if BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, None, BCRYPT_ECCPUBLIC_BLOB, &mut key, public, 0).is_err() {
            return false;
        }
        let valid = BCryptVerifySignature(key, None, &digest, signature, BCRYPT_FLAGS(0)).is_ok();
        let _ = BCryptDestroyKey(key);
        valid
    }
}
pub fn file_stem(path: &str) -> String {
    std::path::Path::new(path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Seconds since the last key press or mouse move.
pub fn idle_seconds() -> u32 {
    unsafe {
        let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        let _ = GetLastInputInfo(&mut i);
        windows::Win32::System::SystemInformation::GetTickCount().wrapping_sub(i.dwTime) / 1000
    }
}

pub fn user_name() -> String {
    use windows::Win32::Security::Authentication::Identity::*;
    let clean = |s: String| s.trim_matches(|c: char| c.is_whitespace() || matches!(c, '\u{200B}'..='\u{200D}' | '\u{3164}' | '\u{FEFF}')).to_string();
    unsafe {
        let (mut b, mut n) = ([0u16; 256], 256u32);
        if GetUserNameExW(NameDisplay, Some(PWSTR(b.as_mut_ptr())), &mut n) && n > 0 {
            let name = clean(text(&b[..(n as usize).min(b.len())]));
            if !name.is_empty() {
                return name;
            }
        }
    }
    clean(std::env::var("USERNAME").unwrap_or_default())
}

fn user_sid() -> Option<String> {
    use std::fmt::Write;
    use windows::Win32::Security::{GetTokenInformation, TokenUser, SID, TOKEN_QUERY, TOKEN_USER};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let mut len = 0u32;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut len);
        if len == 0 {
            let _ = CloseHandle(token);
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        let info = GetTokenInformation(token, TokenUser, Some(buf.as_mut_ptr() as _), len, &mut len);
        let _ = CloseHandle(token);
        info.ok()?;
        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let sid = &*(user.User.Sid.0 as *const SID);
        let auth = sid.IdentifierAuthority.Value;
        let authority = u64::from_be_bytes([0, 0, auth[0], auth[1], auth[2], auth[3], auth[4], auth[5]]);
        let mut out = format!("S-{}-{authority}", sid.Revision);
        let subs = std::slice::from_raw_parts(sid.SubAuthority.as_ptr(), sid.SubAuthorityCount as usize);
        for sub in subs {
            let _ = write!(out, "-{sub}");
        }
        Some(out)
    }
}

/// Path to the current Windows user's account picture, if one is set.
pub fn user_picture() -> Option<String> {
    if let Some(sid) = user_sid() {
        let key = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\AccountPicture\Users\{sid}");
        for value in ["Image192", "Image96", "Image240", "Image448", "Image48", "Image40", "Image32"] {
            if let Some(path) = reg_text(HKEY_LOCAL_MACHINE, &key, value) {
                if !path.is_empty() && std::path::Path::new(&path).is_file() {
                    return Some(path);
                }
            }
        }
    }
    None
}

pub mod session {
    //! Lock, sleep, sign out, restart, shut down.
    use windows::core::*;
    use windows::Win32::Foundation::*;
    use windows::Win32::Security::*;
    use windows::Win32::System::Power::*;
    use windows::Win32::System::Shutdown::*;
    use windows::Win32::System::Threading::*;

    pub fn lock() {
        unsafe {
            let _ = LockWorkStation();
        }
    }
    pub fn sign_out() {
        unsafe {
            let _ = ExitWindowsEx(EWX_LOGOFF, SHTDN_REASON_FLAG_PLANNED);
        }
    }
    fn allow() -> Result<()> {
        unsafe {
            let mut t = HANDLE::default();
            OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut t)?;
            let mut p = TOKEN_PRIVILEGES { PrivilegeCount: 1, ..Default::default() };
            LookupPrivilegeValueW(None, SE_SHUTDOWN_NAME, &mut p.Privileges[0].Luid)?;
            p.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
            let r = AdjustTokenPrivileges(t, false, Some(&p), 0, None, None);
            let _ = CloseHandle(t);
            r
        }
    }
    pub fn sleep() {
        let _ = allow();
        std::thread::spawn(|| unsafe { SetSuspendState(false, false, false) });
    }
    pub fn restart() {
        let _ = allow();
        unsafe {
            let _ = ExitWindowsEx(EWX_REBOOT | EWX_RESTARTAPPS, SHTDN_REASON_FLAG_PLANNED);
        }
    }
    pub fn shut_down() {
        let _ = allow();
        unsafe {
            let _ = ExitWindowsEx(EWX_POWEROFF | EWX_HYBRID_SHUTDOWN, SHTDN_REASON_FLAG_PLANNED);
        }
    }
}

/// Hand memory that was freed, but kept at hand by the heaps, back to the system.
pub fn give_back() {
    use windows::Win32::System::Memory::*;
    use windows::Win32::System::SystemServices::*;
    let how = HEAP_OPTIMIZE_RESOURCES_INFORMATION { Version: HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION, Flags: 0 };
    unsafe {
        let _ = HeapSetInformation(None, HeapOptimizeResources, Some(&how as *const _ as _), size_of_val(&how));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn preview_follows_the_work_area_on_each_display_in_physical_pixels() {
        use super::{Monitor, RECT};
        let screen = Monitor { id: 1, name: String::new(), x: 0, y: 0, w: 1280, h: 960, scale: 1.0, primary: true };
        let work = RECT { left: 0, top: 0, right: 1280, bottom: 920 };
        assert_eq!(screen.clipped(Some(work)), Monitor { h: 920, ..screen.clone() });
        let other = Monitor { id: 2, name: "Second".into(), x: -1920, y: -360, w: 1920, h: 1080, scale: 1.5, primary: false };
        let top = RECT { left: -1920, top: -300, right: 0, bottom: 720 };
        assert_eq!(other.clipped(Some(top)), Monitor { y: -300, h: 1020, ..other.clone() });
        let side = RECT { left: -1850, top: -360, right: 0, bottom: 720 };
        assert_eq!(other.clipped(Some(side)), Monitor { x: -1850, w: 1850, ..other.clone() });
        assert_eq!(other.clipped(Some(work)), other);
        assert_eq!(screen.clipped(None), screen);
    }

    #[test]
    fn windows_build_boundaries() {
        use super::WindowsVersion::*;
        for (build, version) in [
            (None, Unknown),
            (Some(17763), Unsupported),
            (Some(18362), Unsupported),
            (Some(18363), Win10),
            (Some(19041), Win10),
            (Some(19045), Win10),
            (Some(21999), Win10),
            (Some(22000), Win11),
            (Some(26100), Win11),
        ] {
            assert_eq!(super::WindowsVersion::from_build(build), version);
        }
    }

    #[test]
    fn sums() {
        assert_eq!(super::sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
