//! Keyboard and text service profiles. An app's own V/E switch remains its notification icon.
use crate::util::{hwnd, reg_text, text};
use windows::core::{factory, Interface, Result, GUID};
use windows::Win32::Globalization::*;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::Win32::System::WinRT::IInputPaneInterop;
use windows::Win32::UI::Input::KeyboardAndMouse::{ActivateKeyboardLayout, GetKeyboardLayout, GetKeyboardLayoutList, HKL, KLF_ACTIVATE};
use windows::Win32::UI::TextServices::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::UI::ViewManagement::InputPane;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    handle: isize,
    language: u16,
    class: GUID,
    id: GUID,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub profile: Profile,
    pub code: String,
    pub region: String,
    pub language: String,
    pub name: String,
}

fn locale(language: u16, field: u32) -> String {
    let mut buf = [0; 128];
    unsafe { GetLocaleInfoW(language as u32, field, Some(&mut buf)) };
    text(&buf)
}

fn describe(profile: Profile, name: String) -> Layout {
    let lang = profile.language;
    let code = locale(lang, LOCALE_SISO639LANGNAME2).to_uppercase();
    let mut region = locale(lang, LOCALE_SISO3166CTRYNAME);
    let language = locale(lang, LOCALE_SLOCALIZEDDISPLAYNAME);
    let code = if code.is_empty() { format!("{lang:04X}") } else { code };
    if profile.class != GUID::zeroed() {
        if let Some(last) = name.split_whitespace().last().filter(|w| w.is_ascii() && w.len() <= 6) {
            region = last.to_uppercase();
        }
    }
    Layout { profile, code, region, language, name }
}

/// The input language belongs to the thread with keyboard focus, which may be a child window.
fn thread(window: isize) -> u32 {
    unsafe {
        let tid = GetWindowThreadProcessId(hwnd(window), None);
        let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        if tid != 0 && GetGUIThreadInfo(tid, &mut info).is_ok() && !info.hwndFocus.is_invalid() {
            return GetWindowThreadProcessId(info.hwndFocus, None);
        }
        tid
    }
}

pub fn current(window: isize) -> isize {
    unsafe { GetKeyboardLayout(thread(window)).0 as isize }
}

fn manager() -> Result<ITfInputProcessorProfileMgr> {
    unsafe { CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER) }
}

fn layout(handle: isize) -> Layout {
    let language = handle as u16;
    let device = (handle as u32 >> 16) as u16;
    let key = format!(r"SYSTEM\CurrentControlSet\Control\Keyboard Layouts\{device:08X}");
    let name = reg_text(HKEY_LOCAL_MACHINE, &key, "Layout Text").unwrap_or_else(|| format!("{device:04X}"));
    let mut item = describe(Profile { handle, language, ..Default::default() }, name);
    // English (United Kingdom) can use a US keyboard. The second line identifies the keyboard.
    if device != language && device != 0 && device < 0xe000 {
        let country = locale(device, LOCALE_SISO3166CTRYNAME);
        if !country.is_empty() {
            item.region = country;
        }
    }
    item
}

fn active_profile() -> Option<TF_INPUTPROCESSORPROFILE> {
    let mut p = TF_INPUTPROCESSORPROFILE::default();
    unsafe { manager().ok()?.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut p).ok()? };
    Some(p)
}

fn has_user_keyboard_layout(lang: u16) -> bool {
    use windows::Win32::System::Registry::{RegCloseKey, RegEnumValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_READ};
    let prefix = format!("{lang:04X}:0000");
    let root = r"Control Panel\International\User Profile";
    for sub in crate::util::reg_keys(HKEY_CURRENT_USER, root) {
        let path = format!(r"{root}\{sub}");
        unsafe {
            let mut k = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, &windows::core::HSTRING::from(path), None, KEY_READ, &mut k).is_ok() {
                let mut i = 0u32;
                let (mut name, mut n) = ([0u16; 128], 128u32);
                while RegEnumValueW(k, i, Some(windows::core::PWSTR(name.as_mut_ptr())), &mut n, None, None, None, None).is_ok() {
                    let s = String::from_utf16_lossy(&name[..n as usize]);
                    if s.to_ascii_uppercase().starts_with(&prefix) {
                        let _ = RegCloseKey(k);
                        return true;
                    }
                    i += 1;
                    n = 128;
                }
                let _ = RegCloseKey(k);
            }
        }
    }
    false
}

#[derive(Default)]
pub struct Keyboards {
    pub layouts: Vec<Layout>,
    pub active: usize,
    handle: isize,
    tip: (u16, GUID, GUID),
}
impl Keyboards {
    pub fn selected(&self) -> Option<&Layout> {
        self.layouts.get(self.active)
    }

    /// Refresh labels only on a layout change, or when the picker opens.
    pub fn refresh(&mut self, window: isize, force: bool) -> bool {
        let handle = current(window);
        let ap = active_profile();
        let tip = ap.filter(|p| p.dwProfileType == TF_PROFILETYPE_INPUTPROCESSOR).map(|p| (p.langid, p.clsid, p.guidProfile)).unwrap_or_default();
        if !force && self.handle == handle && self.tip == tip && !self.layouts.is_empty() {
            return false;
        }
        self.handle = handle;
        self.tip = tip;
        let mut layouts = profiles().unwrap_or_default();
        let mut handles = vec![HKL::default(); unsafe { GetKeyboardLayoutList(None) }.max(0) as usize];
        let count = unsafe { GetKeyboardLayoutList(Some(&mut handles)) };
        for h in handles.into_iter().take(count.max(0) as usize) {
            let raw = h.0 as isize;
            if raw == 0 || layouts.iter().any(|l| l.profile.handle == raw) {
                continue;
            }
            let lang = raw as u16;
            if layouts.iter().any(|l| l.profile.language == lang) && !has_user_keyboard_layout(lang) {
                continue;
            }
            layouts.push(layout(raw));
        }
        let lang = handle as u16;
        let active = layouts
            .iter()
            .position(|l| l.profile.handle == handle)
            .or_else(|| (tip.0 != 0 && (handle == 0 || tip.0 == lang)).then(|| layouts.iter().position(|l| l.profile.language == tip.0 && l.profile.class == tip.1 && l.profile.id == tip.2)).flatten())
            .or_else(|| (lang != 0).then(|| layouts.iter().position(|l| l.profile.language == lang)).flatten())
            .unwrap_or_else(|| {
                layouts.push(layout(handle));
                layouts.len() - 1
            });
        let changed = self.active != active || self.layouts != layouts;
        self.layouts = layouts;
        self.active = active;
        changed
    }
}

/// Text Services also exposes input methods with the same language as another layout.
fn profiles() -> Result<Vec<Layout>> {
    unsafe {
        let mgr = manager()?;
        let names: ITfInputProcessorProfiles = mgr.cast()?;
        let list = mgr.EnumProfiles(0)?;
        let mut result = vec![];
        let mut record = [TF_INPUTPROCESSORPROFILE::default()];
        let mut count = 0;
        while list.Next(&mut record, &mut count).is_ok() && count == 1 {
            let p = record[0];
            if p.dwFlags & TF_IPP_FLAG_ENABLED == 0 || p.catid != GUID_TFCAT_TIP_KEYBOARD || p.dwProfileType != TF_PROFILETYPE_INPUTPROCESSOR {
                continue;
            }
            let handle = p.hklSubstitute.0 as isize;
            let profile = Profile { handle, language: p.langid, class: p.clsid, id: p.guidProfile };
            let name = names.GetLanguageProfileDescription(&p.clsid, p.langid, &p.guidProfile).map(|s| s.to_string()).unwrap_or_default();
            let item = describe(profile, name);
            if p.dwFlags & TF_IPP_FLAG_ACTIVE != 0 {
                result.insert(0, item);
            } else {
                result.push(item);
            }
        }
        Ok(result)
    }
}

pub fn select(p: Profile) -> Result<()> {
    let kind = if p.class == GUID::zeroed() { TF_PROFILETYPE_KEYBOARDLAYOUT } else { TF_PROFILETYPE_INPUTPROCESSOR };
    let hkl = if kind == TF_PROFILETYPE_KEYBOARDLAYOUT { HKL(p.handle as _) } else { HKL::default() };
    unsafe {
        let mgr = manager()?;
        let res = mgr.ActivateProfile(kind, p.language, &p.class, &p.id, hkl, TF_IPPMF_FORSESSION | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE);
        if res.is_err() && kind == TF_PROFILETYPE_KEYBOARDLAYOUT && p.handle != 0 {
            let _ = ActivateKeyboardLayout(hkl, KLF_ACTIVATE);
            return mgr.ActivateProfile(kind, p.language, &p.class, &p.id, hkl, TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE);
        }
        res
    }
}

/// Switch the keyboard layout for a target window as well as the current session.
pub fn select_for(window: isize, p: Profile) -> Result<()> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    let res = select(p);
    let mut target_hkl = p.handle;
    if target_hkl == 0 {
        unsafe {
            let mut handles = vec![HKL::default(); GetKeyboardLayoutList(None).max(0) as usize];
            let count = GetKeyboardLayoutList(Some(&mut handles));
            if let Some(found) = handles.into_iter().take(count.max(0) as usize).find(|h| (h.0 as usize as u16) == p.language) {
                target_hkl = found.0 as isize;
            }
        }
    }
    let mut posted = false;
    if target_hkl != 0 && window != 0 {
        unsafe {
            let top = hwnd(window);
            let tid = GetWindowThreadProcessId(top, None);
            let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
            let focus = if tid != 0 && GetGUIThreadInfo(tid, &mut info).is_ok() && !info.hwndFocus.is_invalid() { info.hwndFocus } else { top };
            posted |= PostMessageW(Some(focus), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(target_hkl)).is_ok();
            if focus != top {
                posted |= PostMessageW(Some(top), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(target_hkl)).is_ok();
            }
        }
    }
    if posted {
        Ok(())
    } else {
        res
    }
}

pub fn show_touch(window: isize) -> Result<bool> {
    let interop = factory::<InputPane, IInputPaneInterop>()?;
    let pane: InputPane = unsafe { interop.GetForWindow(hwnd(window))? };
    pane.TryShow()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_input_language_is_independent_of_the_shell_translation() {
        assert_eq!(layout(0x04090409).code, "ENG");
        assert_eq!(layout(0x04090409).region, "US");
        assert_eq!(layout(0x04090809).region, "US");
        assert_ne!(layout(0x04090809).language, layout(0x04090409).language);
        assert_eq!(layout(0x042a042a).code, "VIE");
        let mut k = Keyboards::default();
        assert!(k.refresh(crate::wins::foreground(), true));
        assert!(k.selected().is_some());
    }
}
