//! The name on a task button, its window membership and what a click can start
//! are three different things. In particular, a browser profile need not be pinned.
use crate::config::{GroupMode, Grouping};
use crate::tasks::{self, Shortcut, Task};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Browser {
    Chrome,
    Edge,
    Brave,
}
impl Browser {
    pub fn name(self) -> &'static str {
        match self {
            Browser::Chrome => "Chrome",
            Browser::Edge => "Edge",
            Browser::Brave => "Brave",
        }
    }
    pub fn mode(self, settings: &Grouping) -> GroupMode {
        match self {
            Browser::Chrome => settings.chrome,
            Browser::Edge => settings.edge,
            Browser::Brave => settings.brave,
        }
    }
    pub fn set(self, settings: &mut Grouping, mode: GroupMode) {
        match self {
            Browser::Chrome => settings.chrome = mode,
            Browser::Edge => settings.edge = mode,
            Browser::Brave => settings.brave = mode,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Profile {
    browser: Browser,
    family: String,
    id: String,
    badge: String,
}

fn browser_exe(path: &str) -> Option<Browser> {
    let name = path.rsplit(['\\', '/']).next()?.to_ascii_lowercase();
    match name.as_str() {
        "chrome.exe" => Some(Browser::Chrome),
        "msedge.exe" => Some(Browser::Edge),
        "brave.exe" => Some(Browser::Brave),
        _ => None,
    }
}

/// A bare browser AppID is not evidence that Windows selected a particular profile.
/// Both the task button and window preview receive lower-case shell identities.
pub fn profile_badge(key: &str) -> Option<&str> {
    let (_, suffix) = key.split_once(".userdata.")?;
    match suffix {
        "default" => Some("D"),
        "guestprofile" | "guest" | "incognito" => Some("?"),
        _ => suffix.strip_prefix("profile").filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())),
    }
}

// Only browser IDs, never a web app hosted by the same executable.
// The profile suffix is a shell identity, not a directory to pass to Chrome.
fn profile(id: &str, exe: &str) -> Option<Profile> {
    let lower = id.to_ascii_lowercase();
    let root = lower.split_once(".userdata.").map_or(lower.as_str(), |(root, _)| root);
    let browser = match root {
        "chrome" | "chrome.beta" | "chrome.dev" | "chrome.sxs" | "chromebeta" | "chromedev" | "chromesxs" => Browser::Chrome,
        "msedge" | "msedge.beta" | "msedge.dev" | "msedge.sxs" => Browser::Edge,
        "brave" | "brave.beta" | "brave.dev" | "brave.nightly" | "bravesoftware.brave-browser" => Browser::Brave,
        _ => return None,
    };
    if !exe.is_empty() && browser_exe(exe) != Some(browser) {
        return None;
    }
    let badge = if root == lower { String::new() } else { profile_badge(&lower)?.to_owned() };
    Some(Profile { browser, family: root.to_owned(), id: lower, badge })
}

/// Returns a stable, case-independent identity for an explicitly chosen shortcut.
pub fn profile_key(aumid: &str, executable: &str) -> Option<String> {
    let p = profile(aumid, executable)?;
    (p.badge != "?").then(|| format!("profile:{}", p.id))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Button {
    pub browser: Option<Browser>,
    /// Several temporary window buttons may share this persistent id.
    pub key: String,
    pub icon: String,
    /// A user-selected .lnk, a catalog app or a plain executable. Never a virtual id.
    pub launch: Option<String>,
    pub pins: Vec<String>,
    pub badge: String,
    pub profile: bool,
}

#[derive(Default, Debug, PartialEq)]
pub struct Groups {
    pub buttons: HashMap<String, Button>,
    pub pins: Vec<String>,
    pub owners: HashMap<isize, String>,
    /// Available even when profiles are collapsed into one button.
    pub profiles: HashMap<isize, String>,
}

#[derive(Clone, Copy)]
pub struct Window<'a> {
    pub handle: isize,
    pub aumid: &'a str,
    pub exe: &'a str,
}

/// The installed app list and the shortcuts are refreshed independently of windows.
pub struct Catalog<'a> {
    pub apps: &'a [(&'a str, &'a str)],
    pub shortcuts: &'a [Shortcut],
    pub rules: &'a Grouping,
}

impl Catalog<'_> {
    fn legacy(&self, w: Window) -> String {
        if let Some(file) = tasks::own_shortcut(w.aumid, self.shortcuts, self.apps) {
            return file.into();
        }
        if let Some(i) = tasks::match_app(w.aumid, w.exe, self.apps) {
            return self.apps[i].0.into();
        }
        if w.exe.is_empty() {
            w.aumid.into()
        } else {
            w.exe.into()
        }
    }

    fn pin_profile(&self, pin: &str) -> Option<Profile> {
        if let Some((key, _)) = self.rules.links.iter().find(|(_, path)| path.eq_ignore_ascii_case(pin)) {
            return profile(key.strip_prefix("profile:")?, "");
        }
        let aumid = self.shortcuts.iter().find(|s| s.file.eq_ignore_ascii_case(pin)).map_or(pin, |s| &s.id);
        profile(aumid, "")
    }

    fn resolve(&self, id: &str, info: Option<Profile>, exe: &str) -> (Button, GroupMode) {
        let mut button = Button { key: id.into(), icon: id.into(), launch: Some(id.into()), ..Default::default() };
        let Some(p) = info else {
            let mode = self.rules.overrides.get(id).copied().unwrap_or(if self.rules.separate_windows { GroupMode::Window } else { GroupMode::Legacy });
            return (button, mode);
        };
        let mode = p.browser.mode(self.rules);
        button.browser = Some(p.browser);
        if mode == GroupMode::Legacy {
            return (button, mode);
        }
        let generic = self.apps.iter().find(|a| a.0.eq_ignore_ascii_case(&p.family)).map(|a| a.0);
        let exact = self.apps.iter().find(|a| a.0.eq_ignore_ascii_case(&p.id)).map(|a| a.0);
        let link = self.shortcuts.iter().find(|s| s.id.eq_ignore_ascii_case(&p.id) && !s.file.is_empty()).map(|s| s.file.as_str());
        if mode == GroupMode::App {
            button.key = format!("browser:{}", p.family);
            button.icon = generic.unwrap_or(if exe.is_empty() { id } else { exe }).into();
            button.launch = generic.map(String::from).or_else(|| (!exe.is_empty()).then(|| exe.into())).or_else(|| Some(id.into()));
        } else {
            button.key = format!("profile:{}", p.id);
            button.profile = true;
            button.badge = p.badge;
            button.launch = self.rules.links.get(&button.key).cloned().or_else(|| link.or(exact).map(String::from));
            if button.badge == "?" {
                button.launch = None;
            }
            // Ask the shell for the installed browser's base icon (e.g. MSEdge).
            // The profile shortcut is still the launch target and may carry its own avatar.
            button.icon = generic.or_else(|| (!exe.is_empty()).then_some(exe)).or(button.launch.as_deref()).unwrap_or(id).into();
        }
        (button, mode)
    }

    pub fn project(&self, pins: &[String], windows: &[Window], previous: &Groups) -> Groups {
        let mut out = Groups::default();
        for pin in pins {
            let (mut b, _) = self.resolve(pin, self.pin_profile(pin), "");
            let key = b.key.clone();
            if !out.pins.contains(&key) {
                out.pins.push(key.clone());
            }
            if b.launch.is_none() && b.badge != "?" {
                b.launch = Some(pin.clone());
            }
            out.buttons.entry(key).or_insert(b).pins.push(pin.clone());
        }
        // Assign the stable slot to its existing occupant, or the oldest
        // surviving window. Activation changes z-order but never the slot.
        let mut separated = Vec::new();
        for w in windows.iter().rev().copied() {
            let old_id = self.legacy(w);
            let info = profile(w.aumid, w.exe);
            if let Some(p) = &info {
                out.profiles.insert(w.handle, format!("profile:{}", p.id));
            }
            let missing_info = info.is_none();
            let (mut b, mut mode) = self.resolve(&old_id, info, w.exe);
            // Chromium can briefly omit the AUMID while a profile window is being
            // activated. Keep the previous profile identity during that gap so the
            // taskbar slot does not jump to an unknown/executable group and back.
            if missing_info {
                if let Some(browser) = browser_exe(w.exe).filter(|b| b.mode(self.rules) == GroupMode::Profile) {
                    if let Some(previous_id) = previous.owners.get(&w.handle) {
                        if let Some(previous_button) = previous.buttons.get(previous_id).filter(|button| button.profile && button.browser == Some(browser)) {
                            b = previous_button.clone();
                            mode = GroupMode::Profile;
                        }
                    }
                }
            }
            if b.browser.is_none() {
                if let Some(browser) = browser_exe(w.exe) {
                    let pref = browser.mode(self.rules);
                    if w.aumid.is_empty() {
                        b.browser = Some(browser);
                        if pref == GroupMode::Profile || pref == GroupMode::Window {
                            b.key = format!("unknown:{}", w.exe.to_ascii_lowercase());
                            b.badge = "?".into();
                            b.launch = None;
                            mode = pref;
                        } else if pref == GroupMode::App {
                            if let Some(p) = self.pin_profile(&old_id) {
                                (b, mode) = self.resolve(&old_id, Some(p), w.exe);
                            }
                        }
                    } else if pref != GroupMode::Legacy && !w.aumid.eq_ignore_ascii_case(&old_id) && !old_id.to_ascii_lowercase().ends_with(".lnk") {
                        // A web app or non-standard identity without an app entry.
                        b.key = format!("hosted:{}", w.aumid.to_ascii_lowercase());
                        b.launch = None;
                    }
                }
            }
            let key = b.key.clone();
            if mode == GroupMode::Window {
                separated.push((w.handle, key.clone()));
            }
            out.owners.insert(w.handle, key.clone());
            out.buttons.entry(key).or_insert(b);
        }
        let mut occupants = HashMap::new();
        for (handle, key) in &separated {
            if previous.owners.get(handle) == Some(key) {
                occupants.entry(key.clone()).or_insert(*handle);
            }
        }
        for (hwnd, key) in separated {
            if *occupants.entry(key.clone()).or_insert(hwnd) == hwnd {
                continue;
            }
            let id = format!("window:{hwnd}");
            let mut b = out.buttons[&key].clone();
            b.pins.clear();
            out.buttons.insert(id.clone(), b);
            out.owners.insert(hwnd, id);
        }
        out
    }
}

impl Groups {
    pub fn arrange(&self, order: &mut Vec<String>, windows: &[Window], hidden: &[String], preferred: &[String]) -> Vec<Task> {
        let previous: HashSet<_> = order.iter().cloned().collect();
        let pairs: Vec<_> = windows.iter().map(|w| (w.handle, self.owners[&w.handle].clone())).collect();
        let mut list = tasks::arrange(order, &self.pins, &pairs, &[]);
        if order.iter().any(|k| !previous.contains(k)) {
            // Insert a returning pin beside its saved neighbour, without
            // shuffling windows that the user has just dragged.
            for (n, k) in preferred.iter().enumerate() {
                if previous.contains(k) {
                    continue;
                }
                let Some(from) = order.iter().position(|id| id == k) else { continue };
                let before = preferred[..n].iter().rev().find_map(|p| order.iter().position(|id| id == p));
                let after = preferred[n + 1..].iter().find_map(|p| order.iter().position(|id| id == p));
                if let Some(to) = before.map(|b| b + 1).or(after) {
                    let id = order.remove(from);
                    order.insert(if from < to { to - 1 } else { to }, id);
                }
            }
            let fresh: Vec<_> = order.iter().filter(|k| k.starts_with("window:") && !previous.contains(*k)).cloned().collect();
            for k in fresh {
                let key = &self.buttons[&k].key;
                order.retain(|id| id != &k);
                let at = order.iter().rposition(|id| &self.buttons[id].key == key).map_or(order.len(), |i| i + 1);
                order.insert(at, k);
            }
            list.sort_by_key(|t| order.iter().position(|id| id == &t.id));
        }
        list.retain(|t| {
            let b = &self.buttons[&t.id];
            !hidden.contains(&b.key) && !b.pins.iter().any(|pin| hidden.contains(pin))
        });
        list
    }

    pub fn saved_pins(&self, order: &[String]) -> Vec<String> {
        order.iter().filter_map(|k| self.buttons.get(k)).flat_map(|b| b.pins.iter().cloned()).collect()
    }

    pub fn saved_order(&self, order: &[String], old: &[String]) -> Vec<String> {
        let mut ordered: Vec<_> = order.iter().filter(|k| self.buttons.get(*k).is_some_and(|b| b.key == **k && b.badge != "?") && !k.starts_with("hosted:")).cloned().collect();
        // Preserve the relative positions of collapsed profile groups.
        for (i, id) in old.iter().enumerate() {
            if !ordered.contains(id) && id.starts_with("profile:") {
                ordered.insert(i.min(ordered.len()), id.clone());
            }
        }
        ordered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXE: &str = r"C:\\Chrome\chrome.exe";
    const SHORTCUT: &str = r"C:\\Pins\Work.lnk";
    fn window(handle: isize, aumid: &str) -> Window<'_> {
        Window { handle, aumid, exe: EXE }
    }

    #[test]
    fn edge_pin_and_profiles_use_the_installed_browser_icon_and_keep_their_targets() {
        let exe = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";
        let apps = [("Microsoft.MicrosoftEdge_8wekyb3d8bbwe!MicrosoftEdge", ""), ("MSEdge", exe)];
        let rules = Grouping { edge: GroupMode::Profile, ..Default::default() };
        let shortcuts = [Shortcut { id: "MSEdge.UserData.Profile3".into(), file: SHORTCUT.into(), program: exe.into() }];
        let catalog = Catalog { apps: &apps, shortcuts: &shortcuts, rules: &rules };
        let pins = ["MSEdge".into(), SHORTCUT.into()];
        let windows = [Window { handle: 1, aumid: "MSEdge", exe }, Window { handle: 2, aumid: "MSEdge.UserData.Profile3", exe }, Window { handle: 3, aumid: "MSEdge.UserData.Default", exe }];
        let groups = catalog.project(&pins, &windows, &Groups::default());
        assert_eq!(groups.buttons.len(), 3);
        for (handle, badge) in [(1, ""), (2, "3"), (3, "D")] {
            let button = &groups.buttons[&groups.owners[&handle]];
            assert_eq!(button.icon, "MSEdge");
            assert_eq!(button.badge, badge);
            assert_eq!(profile_badge(&groups.profiles[&handle]).unwrap_or_default(), badge);
        }
        assert_eq!(groups.buttons[&groups.pins[0]].launch.as_deref(), Some("MSEdge"));
        assert_eq!(groups.buttons[&groups.pins[1]].launch.as_deref(), Some(SHORTCUT));
    }

    #[test]
    fn two_unpinned_profiles_do_not_follow_the_browser_exe() {
        let apps = [("Chrome", EXE)];
        let shortcuts = [Shortcut { id: "Chrome.UserData.Profile3".into(), file: SHORTCUT.into(), program: String::new() }];
        let pins = vec!["Chrome".to_string(), SHORTCUT.to_string()];
        let mut windows = [window(1, "Chrome"), window(2, "Chrome"), window(3, "Chrome.UserData.Profile1"), window(4, "Chrome.UserData.Profile2"), window(5, "Chrome.UserData.Profile3")];
        let mut state = Groups::default();
        let mut order = Vec::new();
        for _ in 0..20 {
            for (mode, expected) in [(GroupMode::Legacy, vec![1, 4]), (GroupMode::App, vec![5]), (GroupMode::Profile, vec![1, 1, 1, 2]), (GroupMode::Window, vec![1; 5])] {
                let rules = Grouping { chrome: mode, ..Default::default() };
                let catalog = Catalog { apps: &apps, shortcuts: &shortcuts, rules: &rules };
                state = catalog.project(&pins, &windows, &state);
                let tasks = state.arrange(&mut order, &windows, &[], &[]);
                let mut lens: Vec<_> = tasks.iter().map(|t| t.windows.len()).collect();
                lens.sort();
                assert_eq!(lens, expected);
                assert_eq!(state.saved_pins(&order), pins);
                assert_eq!(state.owners.len(), 5);
                if mode == GroupMode::Profile {
                    assert_eq!(state.buttons[&state.owners[&3]].launch, None);
                    assert_eq!(state.buttons[&state.owners[&5]].launch.as_deref(), Some(SHORTCUT));
                }
                windows.rotate_right(1);
                assert_eq!(catalog.project(&pins, &windows, &state).owners, state.owners);
            }
        }
    }

    #[test]
    fn browser_applications_temporary_and_unknown_windows_have_separate_identities() {
        let rules = Grouping { chrome: GroupMode::Profile, ..Default::default() };
        let catalog = Catalog { apps: &[("Chrome", EXE)], shortcuts: &[], rules: &rules };
        let windows = [window(1, "Chrome"), window(2, "Chrome._crx_abc"), window(3, "Chrome.UserData.GuestProfile"), window(4, ""), window(5, "Chrome.Beta.UserData.Profile1")];
        let g = catalog.project(&[], &windows, &Groups::default());
        assert_eq!(g.buttons.len(), 5);
        for h in [2, 3, 4] {
            assert!(g.buttons[&g.owners[&h]].launch.is_none());
        }
        assert_eq!(profile_key("Chrome.UserData.Profile5", EXE).as_deref(), Some("profile:chrome.userdata.profile5"));
        assert!(profile_key("Chrome.UserData.Profile5", r"C:\\Apps\other.exe").is_none());
        assert!(profile_key("Chrome.UserData.Incognito", EXE).is_none());
    }
    #[test]
    fn manual_order_returns_after_collapsing_and_late_identity() {
        let rules = Grouping { chrome: GroupMode::Profile, ..Default::default() };
        let catalog = Catalog { apps: &[("Chrome", EXE)], shortcuts: &[], rules: &rules };
        let mut windows = [window(3, "Chrome.UserData.Profile3"), window(2, "Chrome.UserData.Profile2"), window(1, "Chrome")];
        let groups = catalog.project(&[], &windows, &Groups::default());
        let preferred = vec![groups.owners[&2].clone(), groups.owners[&1].clone(), groups.owners[&3].clone()];
        let mut order = vec!["browser:chrome".into()];
        groups.arrange(&mut order, &windows, &[], &preferred);
        assert_eq!(order, preferred);
        windows[1] = window(2, "");
        let unknown = catalog.project(&[], &windows, &groups);
        unknown.arrange(&mut order, &windows, &[], &preferred);
        windows[1] = window(2, "Chrome.UserData.Profile2");
        groups.arrange(&mut order, &windows, &[], &preferred);
        assert_eq!(order, preferred);
    }

    #[test]
    fn a_temporary_missing_aumid_keeps_the_profile_slot() {
        let rules = Grouping { chrome: GroupMode::Profile, ..Default::default() };
        let catalog = Catalog { apps: &[("Chrome", EXE)], shortcuts: &[], rules: &rules };
        let stable = [window(1, "Chrome.UserData.Profile1"), window(2, "Chrome.UserData.Profile2")];
        let mut groups = catalog.project(&[], &stable, &Groups::default());
        let mut order = vec![];
        let first = groups.arrange(&mut order, &stable, &[], &[]);
        let expected = order.clone();
        let profile_one = groups.owners[&1].clone();
        let profile_two = groups.owners[&2].clone();
        assert_eq!(first.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), expected.iter().map(String::as_str).collect::<Vec<_>>());

        let transient = [window(2, ""), window(1, "Chrome.UserData.Profile1")];
        groups = catalog.project(&[], &transient, &groups);
        let second = groups.arrange(&mut order, &transient, &[], &[]);
        assert_eq!(order, expected);
        assert_eq!(groups.owners[&1], profile_one);
        assert_eq!(groups.owners[&2], profile_two);
        assert_eq!(second.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), expected.iter().map(String::as_str).collect::<Vec<_>>());
    }
}
