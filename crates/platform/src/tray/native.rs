//! Some owners do not register again after TaskbarCreated. Use the live buttons that
//! Explorer still exposes. Its settings supply pictures and order only for live entries.
use super::{Click, Icon};
use crate::{image, taskbar, util, wins};
use windows::core::{w, Interface, Result};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, FindWindowW};

const SETTINGS: &str = r"Control Panel\NotifyIconSettings";

struct Button {
    window: HWND,
    name: String,
    element: IUIAutomationElement,
}

fn tray_control(classic: bool, kind: UIA_CONTROLTYPE_ID) -> bool {
    // The Win32 toolbar provider can report ordinary push buttons as menu items.
    kind == UIA_ButtonControlTypeId || classic && kind == UIA_MenuItemControlTypeId
}

fn buttons() -> Result<Vec<Button>> {
    unsafe {
        let client: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
        let bar = taskbar::explorer_bars().into_iter().next();
        let classic = util::WindowsVersion::current() == util::WindowsVersion::Win10;
        let (hosts, class, scope, condition) = if classic {
            // The classic tray exposes its button order on two toolbars. Restrict the search to
            // the pager so Start, the clock and task buttons never become notification icons.
            let overflow = FindWindowW(w!("NotifyIconOverflowWindow"), None).ok();
            let tray = bar.and_then(|h| FindWindowExW(Some(h), None, w!("TrayNotifyWnd"), None).ok());
            let pager = tray.and_then(|h| FindWindowExW(Some(h), None, w!("SysPager"), None).ok());
            ([overflow, pager], w!("ToolbarWindow32"), TreeScope_Children, client.CreateTrueCondition()?)
        } else {
            // The popup can be collapsed. Its XAML content bridge still exposes the live list.
            let overflow = FindWindowW(w!("TopLevelWindowForOverflowXamlIsland"), None).ok();
            let icons = client.CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from("NotifyItemIcon"))?;
            ([overflow, bar], w!("Windows.UI.Composition.DesktopWindowContentBridge"), TreeScope_Descendants, icons)
        };
        let mut buttons = Vec::new();
        for host in hosts.into_iter().flatten().filter(|h| wins::is_shell(wins::pid(*h))) {
            let Ok(window) = FindWindowExW(Some(host), None, class, None) else { continue };
            if !wins::is_shell(wins::pid(window)) {
                continue;
            }
            let Ok(root) = client.ElementFromHandle(window) else { continue };
            let Ok(list) = root.FindAll(scope, &condition) else { continue };
            for n in 0..list.Length()? {
                let Ok(element) = list.GetElement(n) else { continue };
                if !element.CurrentControlType().is_ok_and(|kind| tray_control(classic, kind)) {
                    continue;
                }
                let Ok(name) = element.CurrentName() else { continue };
                buttons.push(Button { window, name: name.to_string(), element });
            }
        }
        Ok(buttons)
    }
}

#[derive(Default, PartialEq)]
pub(super) struct Snapshot {
    order: Vec<String>,
    extra: Vec<Icon>,
}

impl Snapshot {
    /// A direct registration wins, even if it arrived while Explorer was being queried.
    pub(super) fn merge(&self, registered: &[Icon]) -> Vec<Icon> {
        let mut icons = registered.to_vec();
        icons.extend(self.extra.iter().filter(|e| !registered.iter().any(|i| same_label(&i.tip, &e.tip))).cloned());
        if !self.order.is_empty() {
            icons.sort_by_key(|i| self.order.iter().position(|k| k == &i.pin_key).unwrap_or(usize::MAX));
        }
        icons
    }
}

pub(super) fn snapshot(registered: &[Icon]) -> Result<Snapshot> {
    let live = buttons()?;
    let missing: Vec<_> =
        live.iter().filter(|button| !button.name.is_empty() && !registered.iter().any(|i| same_label(&i.tip, &button.name)) && live.iter().filter(|b| b.name == button.name).count() == 1).collect();
    let extra = pictures(missing);
    let mut anonymous = unnamed_order(registered).into_iter();
    let order = live
        .iter()
        .filter_map(|b| {
            if b.name.is_empty() {
                return anonymous.next();
            }
            registered.iter().chain(&extra).find(|i| same_label(&i.tip, &b.name)).map(|i| i.pin_key.clone())
        })
        .collect();
    Ok(Snapshot { order, extra })
}

// Explorer can turn a line feed in the tooltip into a CRLF pair.
fn same_label(tip: &str, name: &str) -> bool {
    tip.split_whitespace().eq(name.split_whitespace())
}

/// Empty labels cannot identify a button. Use Windows' saved order for the unnamed registrations.
fn unnamed_order(registered: &[Icon]) -> Vec<String> {
    let mut unnamed: Vec<_> = registered.iter().filter(|i| i.available() && i.tip.is_empty()).collect();
    let mut keys = Vec::new();
    let order = util::reg_bytes(HKEY_CURRENT_USER, SETTINGS, "UIOrderList").unwrap_or_default();
    for bytes in order.as_chunks::<8>().0 {
        if unnamed.is_empty() {
            break;
        }
        let path = format!(r"{SETTINGS}\{}", u64::from_le_bytes(*bytes));
        let Some(uid) = util::reg_u32(HKEY_CURRENT_USER, &path, "UID") else { continue };
        if !unnamed.iter().any(|i| i.uid == uid) {
            continue;
        }
        let Some(exe) = util::reg_text(HKEY_CURRENT_USER, &path, "ExecutablePath") else { continue };
        let pin_key = format!("app:{}:{uid}", util::file_stem(&exe).to_lowercase());
        if let Some(index) = unnamed.iter().position(|i| i.pin_key == pin_key) {
            keys.push(unnamed.remove(index).pin_key.clone());
        }
    }
    keys.extend(unnamed.iter().map(|i| i.pin_key.clone()));
    keys
}

fn pictures(mut missing: Vec<&Button>) -> Vec<Icon> {
    let mut icons = vec![];
    if missing.is_empty() {
        return icons;
    }
    let keys = util::reg_keys(HKEY_CURRENT_USER, SETTINGS);
    for exact in [true, false] {
        for id in &keys {
            let path = format!(r"{SETTINGS}\{id}");
            let tip = util::reg_text(HKEY_CURRENT_USER, &path, "InitialTooltip").unwrap_or_default();
            let exe_stem = util::reg_text(HKEY_CURRENT_USER, &path, "ExecutablePath").map(|p| util::file_stem(&p)).unwrap_or_default();
            let index = if exact {
                if tip.is_empty() {
                    None
                } else {
                    missing.iter().position(|b| same_label(&tip, &b.name))
                }
            } else if !exe_stem.is_empty() {
                let stem_lower = exe_stem.to_ascii_lowercase();
                missing.iter().position(|b| b.name.to_ascii_lowercase().contains(&stem_lower))
            } else {
                None
            };
            let Some(index) = index else { continue };
            let Some(data) = util::reg_bytes(HKEY_CURRENT_USER, &path, "IconSnapshot") else { continue };
            let Ok(picture) = image::decode(&data, 64) else { continue };
            let button = missing.remove(index);
            icons.push(Icon {
                hwnd: util::id(button.window),
                uid: id.parse::<u64>().unwrap_or_default() as u32,
                pin_key: format!("shell:{id}"),
                tip: button.name.clone(),
                image: Some(picture.into()),
                ..Default::default()
            });
            if missing.is_empty() {
                return icons;
            }
        }
    }
    icons
}

#[test]
fn only_classic_toolbars_expose_tray_buttons_as_menu_items() {
    assert!(tray_control(true, UIA_MenuItemControlTypeId));
    assert!(!tray_control(false, UIA_MenuItemControlTypeId));
    for classic in [true, false] {
        assert!(tray_control(classic, UIA_ButtonControlTypeId));
        assert!(!tray_control(classic, UIA_SeparatorControlTypeId));
    }
}

#[test]
fn late_registrations_replace_explorer_buttons_and_keep_their_actions() {
    let fallback = Icon { tip: "Chat\r\n2 messages".into(), pin_key: "shell:1".into(), ..Default::default() };
    let direct = Icon { tip: "Chat\n2 messages".into(), pin_key: "app:chat:1".into(), callback: 1000, ..Default::default() };
    let other = Icon { tip: "Other".into(), pin_key: "app:other:1".into(), ..Default::default() };
    let snap = Snapshot { order: vec![fallback.pin_key.clone(), other.pin_key.clone()], extra: vec![fallback.clone()] };
    assert_eq!(snap.merge(std::slice::from_ref(&other)), [fallback, other]);
    assert_eq!(snap.merge(std::slice::from_ref(&direct)), [direct]);
}

/// Resolve again on the calling worker. A UI Automation object must stay in its own apartment.
pub(super) fn activate(name: &str, click: Click) -> Result<()> {
    if name.is_empty() {
        return Ok(());
    }
    let mut matches = buttons()?.into_iter().filter(|b| b.name == name);
    let Some(button) = matches.next() else { return Ok(()) };
    if matches.next().is_some() {
        return Ok(());
    }
    unsafe {
        match click {
            Click::Right => button.element.cast::<IUIAutomationElement3>()?.ShowContextMenu(),
            Click::Left => button.element.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)?.Invoke(),
            // Invoke already requests the default action. UI Automation has no middle click.
            Click::Double | Click::Middle => Ok(()),
        }
    }
}
