//! One ordered list for Start. An application occurs exactly once, either at
//! the top level or inside a folder. The taskbar has its own grouping rules.
use crate::tasks::Shortcut;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Key {
    App(String),
    Folder(u64),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub id: u64,
    pub name: String,
    pub apps: Vec<String>,
}

/// A string is also the format of every pin in pre-folder configurations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Entry {
    App(String),
    Folder(Folder),
}

impl Entry {
    pub fn key(&self) -> Key {
        match self {
            Self::App(id) => Key::App(id.clone()),
            Self::Folder(f) => Key::Folder(f.id),
        }
    }

    fn apps(&self) -> &[String] {
        match self {
            Self::App(id) => std::slice::from_ref(id),
            Self::Folder(f) => &f.apps,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Pins(pub Vec<Entry>);

fn title(name: &str) -> String {
    name.trim().chars().filter(|c| !c.is_control()).take(128).collect()
}

impl Pins {
    pub fn from_taskbar(ids: &[String]) -> Self {
        Self(ids.iter().cloned().map(Entry::App).collect())
    }

    pub fn apps(&self) -> impl Iterator<Item = &String> {
        self.0.iter().flat_map(Entry::apps)
    }

    pub fn contains(&self, id: &str) -> bool {
        self.apps().any(|a| a == id)
    }

    pub fn folders(&self) -> impl Iterator<Item = &Folder> {
        self.0.iter().filter_map(|p| match p {
            Entry::Folder(f) => Some(f),
            _ => None,
        })
    }

    pub fn folder(&self, id: u64) -> Option<&Folder> {
        self.folders().find(|f| f.id == id)
    }

    fn folder_mut(&mut self, id: u64) -> Option<&mut Folder> {
        self.0.iter_mut().find_map(|p| match p {
            Entry::Folder(f) if f.id == id => Some(f),
            _ => None,
        })
    }

    pub fn parent(&self, app: &str) -> Option<u64> {
        self.folders().find(|f| f.apps.iter().any(|a| a == app)).map(|f| f.id)
    }

    pub fn keys(&self, parent: Option<u64>) -> Vec<Key> {
        match parent {
            None => self.0.iter().map(Entry::key).collect(),
            Some(id) => self.folder(id).into_iter().flat_map(|f| f.apps.iter().cloned().map(Key::App)).collect(),
        }
    }

    fn next_id(&self) -> u64 {
        let max = self.folders().map(|f| f.id).max().unwrap_or(0);
        if max < i64::MAX as u64 {
            return max + 1;
        }
        (1..).find(|id| self.folder(*id).is_none()).unwrap()
    }

    pub fn repair(&mut self) {
        let mut seen = HashSet::new();
        let mut ids = HashSet::new();
        let reserved: HashSet<_> = self.folders().map(|f| f.id).collect();
        let mut free = (1..).filter(|id| !reserved.contains(id));
        let mut keep = |a: &String| !a.trim().is_empty() && seen.insert(a.clone());
        self.0.retain_mut(|entry| match entry {
            Entry::App(a) => keep(a),
            Entry::Folder(f) => {
                f.apps.retain(&mut keep);
                if f.apps.is_empty() {
                    return false;
                }
                if f.id == 0 || f.id > i64::MAX as u64 || !ids.insert(f.id) {
                    f.id = free.next().unwrap();
                }
                f.name = title(&f.name);
                true
            }
        });
    }

    pub fn pin(&mut self, id: &str, on: bool) {
        if on {
            if !id.trim().is_empty() && !self.contains(id) {
                self.0.push(Entry::App(id.to_string()));
            }
        } else {
            self.0.retain_mut(|entry| match entry {
                Entry::App(a) => a != id,
                Entry::Folder(f) => {
                    f.apps.retain(|a| a != id);
                    !f.apps.is_empty()
                }
            });
        }
    }

    /// The new index is the item's position after removal from the list.
    pub fn reorder(&mut self, parent: Option<u64>, item: &Key, index: usize) {
        let Some(from) = self.keys(parent).iter().position(|k| k == item) else { return };
        if let Some(id) = parent {
            if let Some(f) = self.folder_mut(id) {
                let app = f.apps.remove(from);
                f.apps.insert(index.min(f.apps.len()), app);
            }
        } else {
            let entry = self.0.remove(from);
            self.0.insert(index.min(self.0.len()), entry);
        }
    }

    /// Wrap the target at its current position. An optional second app is the
    /// one dropped on the target. A stale drop must never remove either item.
    pub fn create(&mut self, target: &str, other: Option<&str>, name: &str) -> Option<u64> {
        let root_app = |id: &str| self.0.iter().any(|p| matches!(p, Entry::App(a) if a == id));
        if !root_app(target) || other.is_some_and(|a| a == target || !root_app(a)) {
            return None;
        }
        let id = self.next_id();
        let mut apps = vec![target.to_string()];
        if let Some(a) = other {
            self.pin(a, false);
            apps.push(a.to_string());
        }
        let pos = self.0.iter().position(|p| matches!(p, Entry::App(a) if a == target))?;
        self.0[pos] = Entry::Folder(Folder { id, name: title(name), apps });
        Some(id)
    }

    pub fn rename(&mut self, id: u64, name: &str) {
        let name = title(name);
        if let Some(f) = self.folder_mut(id).filter(|_| !name.is_empty()) {
            f.name = name;
        }
    }

    pub fn move_into(&mut self, app: &str, dest: u64) {
        if !self.contains(app) || self.parent(app) == Some(dest) || self.folder(dest).is_none() {
            return;
        }
        self.pin(app, false);
        if let Some(f) = self.folder_mut(dest) {
            f.apps.push(app.to_string());
        }
    }

    /// Place a member immediately after its folder, or in the folder's slot
    /// if it was the last member.
    pub fn move_out(&mut self, app: &str) {
        let Some(id) = self.parent(app) else { return };
        let Some(pos) = self.0.iter().position(|p| matches!(p, Entry::Folder(f) if f.id == id)) else { return };
        self.pin(app, false);
        self.0.insert(pos + usize::from(self.folder(id).is_some()), Entry::App(app.to_string()));
    }

    pub fn dissolve(&mut self, id: u64) {
        let Some(pos) = self.0.iter().position(|p| matches!(p, Entry::Folder(f) if f.id == id)) else { return };
        if let Entry::Folder(f) = self.0.remove(pos) {
            self.0.splice(pos..pos, f.apps.into_iter().map(Entry::App));
        }
    }

    /// Keep a unique executable as a hint, including while the program is absent.
    /// Shared executables (such as multiple browser profiles) cannot establish identity.
    pub fn relink(&mut self, hints: &mut BTreeMap<String, String>, shortcuts: &[Shortcut], apps: &[(&str, &str)]) {
        if apps.is_empty() {
            return;
        }
        let pinned: HashSet<_> = self.apps().cloned().collect();
        let mut claimed = BTreeMap::new();
        let mut replacements = BTreeMap::new();
        for id in &pinned {
            let live = apps.iter().find(|(key, _)| key == id);
            let mut links = shortcuts.iter().filter(|s| s.id.eq_ignore_ascii_case(id));
            let shortcut = links.next().filter(|_| links.next().is_none());
            // A shortcut with arguments may stand for a specific profile.
            // Its exact .lnk is the launch target, never the shared browser.
            if live.is_none() {
                if let Some(link) = shortcut.filter(|s| s.program.is_empty() && !s.file.is_empty()) {
                    if !pinned.contains(&link.file) {
                        claimed.entry(link.file.as_str()).and_modify(|candidate| *candidate = None).or_insert(Some((id, "")));
                    }
                    continue;
                }
            }
            if crate::groups::profile_key(id, "").is_some() {
                hints.remove(id);
                continue;
            }
            let path = match live {
                Some((_, target)) => *target,
                None if hints.contains_key(id) => &hints[id],
                None if id.contains(":\\") => id.as_str(),
                None => shortcut.map_or("", |s| s.program.as_str()),
            };
            if path.is_empty() {
                continue;
            }
            let mut matches = apps.iter().filter(|(_, target)| path.eq_ignore_ascii_case(target));
            let Some(&(key, target)) = matches.next() else { continue };
            if matches.next().is_some() {
                if live.is_some() {
                    hints.remove(id);
                }
                continue;
            }
            if key == id {
                if target.contains(":\\") {
                    hints.insert(id.clone(), target.to_string());
                }
            } else if !pinned.contains(key) {
                claimed.entry(key).and_modify(|candidate| *candidate = None).or_insert(Some((id, target)));
            }
        }
        for (new, candidate) in claimed {
            // Two older shortcuts may have pointed at the same program.
            if let Some((old, path)) = candidate {
                replacements.insert(old.clone(), new.to_string());
                hints.remove(old);
                if !path.is_empty() {
                    hints.insert(new.to_string(), path.to_string());
                }
            }
        }
        for entry in &mut self.0 {
            let ids = match entry {
                Entry::App(id) => std::slice::from_mut(id),
                Entry::Folder(f) => f.apps.as_mut_slice(),
            };
            for id in ids {
                if let Some(new) = replacements.remove(id) {
                    *id = new;
                }
            }
        }
        hints.retain(|id, _| self.contains(id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn apps(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("app {i}")).collect()
    }

    fn restart(c: &Config) -> Config {
        let text = toml::to_string_pretty(c).unwrap();
        let saved = Config::parse(&text);
        assert_eq!(saved.bar.start_pins, c.bar.start_pins);
        assert_eq!(saved.bar.start_targets, c.bar.start_targets);
        assert_eq!(saved.bar.pins, c.bar.pins);
        saved
    }

    #[test]
    fn legacy_arrays_inherit_until_edited_and_empty_stays_empty() {
        let mut c = Config::parse("[bar]\npins = ['a', 'b']");
        assert!(c.bar.start_pins.is_none());
        let mut pins = Pins::from_taskbar(c.bar.pins.as_deref().unwrap());
        pins.reorder(None, &Key::App("a".into()), 1);
        c.bar.start_pins = Some(pins);
        let c = restart(&c);
        assert_eq!(c.bar.pins.unwrap(), ["a", "b"]);
        assert_eq!(c.bar.start_pins.unwrap().apps().collect::<Vec<_>>(), ["b", "a"]);
        let mut c = Config::parse("[bar]\nstart_pins = ['a', 'b']");
        let pins = c.bar.start_pins.as_mut().unwrap();
        pins.pin("a", false);
        pins.pin("b", false);
        assert_eq!(restart(&c).bar.start_pins, Some(Pins::default()));
    }

    #[test]
    fn rows_and_folders_round_trip_without_changing_bar_pins() {
        for n in [0, 1, 6, 7, 18, 40] {
            let ids = apps(n);
            let mut c = Config::default();
            c.bar.pins = Some(ids.clone());
            let mut pins = Pins::from_taskbar(&ids);
            if n > 0 {
                let first = pins.create(&ids[0], ids.get(1).map(String::as_str), "Làm việc").unwrap();
                pins.reorder(None, &Key::Folder(first), n);
                if n >= 6 {
                    let second = pins.create(&ids[3], Some(&ids[2]), "Làm việc").unwrap();
                    assert_ne!(first, second);
                    pins.move_into(&ids[4], first);
                    pins.move_into(&ids[0], second);
                    pins.reorder(Some(second), &Key::App(ids[0].clone()), 0);
                    pins.rename(second, &format!("  {}  ", "Thiết kế và đồ họa ".repeat(12)));
                    assert_eq!(pins.folder(first).unwrap().name, "Làm việc");
                    assert_eq!(pins.folder(second).unwrap().name.chars().count(), 128);
                    assert_eq!(pins.folder(second).unwrap().apps, ["app 0", "app 3", "app 2"]);
                    pins.move_out(&ids[1]);
                    assert_eq!(pins.0.last(), Some(&Entry::App(ids[1].clone())));
                }
            }
            c.bar.start_pins = Some(pins);
            let mut pins = restart(&c).bar.start_pins.unwrap();
            let groups: Vec<_> = pins.folders().map(|f| f.id).collect();
            let flat: Vec<_> = pins.apps().cloned().collect();
            for id in groups {
                pins.dissolve(id);
            }
            assert_eq!(pins, Pins::from_taskbar(&flat));
            assert_eq!(flat.len(), n);
            assert_eq!(flat.iter().collect::<HashSet<_>>(), ids.iter().collect::<HashSet<_>>());
            assert_eq!(c.bar.pins.unwrap(), ids);
        }
    }

    #[test]
    fn stale_drops_are_noops_and_invalid_duplicates_are_repaired() {
        let mut pins = Pins::from_taskbar(&apps(5));
        let id = pins.create("app 1", Some("app 3"), "Game").unwrap();
        let before = pins.clone();
        assert_eq!(pins.create("app 4", Some("missing"), ""), None);
        assert_eq!(pins.create("app 1", Some("app 0"), ""), None);
        pins.move_into("app 4", 99);
        pins.move_into("app 1", id);
        pins.rename(id, "  ");
        pins.reorder(Some(id), &Key::Folder(id), 1);
        assert_eq!(pins, before);
        pins.0.push(Entry::Folder(Folder { id, name: "Game".into(), apps: vec!["app 1".into(), "extra".into()] }));
        pins.repair();
        assert_ne!(pins.parent("extra"), Some(id));
        assert_eq!(pins.apps().count(), 6);
        pins.pin("app 1", false);
        pins.move_out("app 3");
        assert!(pins.folder(id).is_none());
        assert_eq!(pins.apps().collect::<Vec<_>>(), ["app 0", "app 3", "app 2", "app 4", "extra"]);
    }

    #[test]
    fn repair_keeps_existing_folder_ids_and_stays_in_toml_integer_range() {
        let maximum = i64::MAX as u64;
        let entries =
            [maximum - 1, 0, 1, 0, maximum - 1, u64::MAX].into_iter().enumerate().map(|(index, id)| Entry::Folder(Folder { id, name: "Same".into(), apps: vec![format!("app {index}")] })).collect();
        let mut pins = Pins(entries);
        pins.repair();
        assert_eq!(pins.parent("app 2"), Some(1));
        assert_eq!(pins.parent("app 0"), Some(maximum - 1));
        assert_eq!(pins.folders().map(|f| f.id).collect::<HashSet<_>>().len(), 6);
        let mut cfg = Config::default();
        cfg.bar.start_pins = Some(pins);
        restart(&cfg);
    }

    #[test]
    fn browser_profiles_only_relink_to_their_own_unique_shortcut() {
        let id = "Chrome.UserData.Profile1";
        let link = Shortcut { id: id.into(), program: String::new(), file: r"C:\Pins\Work.lnk".into() };
        let mut hints = BTreeMap::new();
        let mut pins = Pins::from_taskbar(&[id.into()]);
        let folder = pins.create(id, None, "Work").unwrap();
        let exe = r"C:\Apps\chrome.exe";
        pins.relink(&mut hints, &[], &[(id, exe)]);
        pins.relink(&mut hints, &[], &[("Chrome", exe)]);
        assert_eq!(pins.parent(id), Some(folder));
        let other = Shortcut { file: r"C:\Pins\Private.lnk".into(), ..link.clone() };
        pins.relink(&mut hints, &[link.clone(), other], &[("Chrome", exe)]);
        assert_eq!(pins.parent(id), Some(folder));
        pins.relink(&mut hints, std::slice::from_ref(&link), &[("Chrome", exe)]);
        assert_eq!(pins.parent(&link.file), Some(folder));
        assert!(hints.is_empty());
    }

    #[test]
    #[cfg(windows)]
    fn failed_save_keeps_the_previous_pins_and_can_be_retried() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("smooth-start-save-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("config.toml");
        let mut cfg = Config::parse("[bar]\nstart_pins = ['one', 'two', 'three']");
        cfg.save(&file).unwrap();
        let old = std::fs::read(&file).unwrap();
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&file).unwrap();
        cfg.bar.start_pins.as_mut().unwrap().create("three", Some("one"), "Tiện ích").unwrap();
        assert!(cfg.save(&file).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), old);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        drop(held);
        cfg.save(&file).unwrap();
        assert_eq!(Config::load(&file).bar.start_pins, cfg.bar.start_pins);
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn missing_app_keeps_its_place_and_only_unique_paths_relink_after_restart() {
        let mut c = Config::default();
        let mut pins = Pins::from_taskbar(&apps(4));
        let id = pins.create("app 0", Some("app 2"), "Ghim").unwrap();
        let path = r"C:\Notes.exe";
        pins.relink(&mut c.bar.start_targets, &[], &[("app 2", path)]);
        pins.relink(&mut c.bar.start_targets, &[], &[("other", r"C:\Other.exe")]);
        c.bar.start_pins = Some(pins);
        let mut c = restart(&c);
        let pins = c.bar.start_pins.as_mut().unwrap();
        assert_eq!(pins.parent("app 2"), Some(id));
        pins.relink(&mut c.bar.start_targets, &[], &[("new", path), ("profile", path)]);
        assert_eq!(pins.parent("app 2"), Some(id));
        pins.relink(&mut c.bar.start_targets, &[], &[("new", r"c:\NOTES.exe")]);
        assert_eq!(pins.folder(id).unwrap().apps, ["app 0", "new"]);
        assert_eq!(pins.apps().count(), 4);
        assert_eq!(c.bar.start_targets.len(), 1);
        restart(&c);
    }
}
