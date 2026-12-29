//! Context overrides are applied at render time and never written into the base layout.
use crate::appearance::Finish;
use crate::config::{Alignment, Edge, Glass, Island, Size};
use crate::preset::Preset;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Schedule {
    #[default]
    Manual,
    Windows,
    Hours,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Display {
    pub size: Option<Size>,
    pub edge: Option<Edge>,
    pub margin: Option<u8>,
    pub gap: Option<u8>,
    pub alignment: Option<Alignment>,
    pub enabled: BTreeMap<Island, bool>,
    pub local_apps: Option<bool>,
    pub tray_right: Option<bool>,
    pub finish: Finish,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    pub paused: bool,
    pub presentation: bool,
    pub battery_wallpaper: bool,
    pub battery_calm: bool,
    pub maximized: bool,
    pub max_opacity: u8,
    pub schedule: Schedule,
    pub day: u8,
    pub night: u8,
    pub light: String,
    pub dark: String,
    pub screens: BTreeMap<String, Display>,
    pub home_key: u8,
    pub shortcuts: BTreeMap<String, u8>,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            paused: false,
            presentation: false,
            battery_wallpaper: false,
            battery_calm: false,
            maximized: false,
            max_opacity: 78,
            schedule: Schedule::Manual,
            day: 7,
            night: 19,
            light: String::new(),
            dark: String::new(),
            screens: BTreeMap::new(),
            home_key: 0,
            shortcuts: BTreeMap::new(),
        }
    }
}

impl Rules {
    pub fn repair(&mut self) {
        self.day = self.day.min(23);
        self.night = self.night.min(23);
        self.max_opacity = self.max_opacity.min(100);
        self.home_key = self.home_key.min(9);
        let mut used = [false; 10];
        self.shortcuts.retain(|_, k| *k > 0 && *k <= 9 && *k != self.home_key && !std::mem::replace(&mut used[*k as usize], true));
        for d in self.screens.values_mut() {
            d.finish.repair();
            d.enabled.retain(|k, _| !k.fixed());
            d.gap = d.gap.map(|v| v.clamp(2, 20));
            d.margin = d.margin.map(|v| v.min(40));
        }
        self.screens.retain(|_, v| *v != Display::default());
    }
    pub fn dark_at(&self, hour: u8, windows_dark: bool) -> Option<bool> {
        if self.paused {
            return None;
        }
        match self.schedule {
            Schedule::Manual => None,
            Schedule::Windows => Some(windows_dark),
            Schedule::Hours => {
                if self.day == self.night {
                    return None;
                }
                let light = if self.day < self.night { hour >= self.day && hour < self.night } else { hour >= self.day || hour < self.night };
                Some(!light)
            }
        }
    }
    pub fn automatic<'a>(&self, night: Option<bool>, presets: &'a BTreeMap<String, Preset>) -> Option<&'a Preset> {
        let key = if night? { &self.dark } else { &self.light };
        presets.get(key)
    }
    pub fn overlay(&self, f: &mut Finish, maximized: bool, on_battery: bool) {
        if self.paused {
            return;
        }
        if maximized && self.maximized {
            f.opacity = Some(self.max_opacity);
        }
        if on_battery && self.battery_wallpaper {
            f.material = Some(Glass::Wallpaper);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn screen_overrides_and_hotkeys_survive_a_reload() {
        use crate::config::Config;
        let mut c = Config::default();
        let name = "Work · 1".to_string();
        c.presets.insert(name.clone(), Preset::capture(&c));
        let key = r"\\?\DISPLAY#TEST#1";
        let d = c.context.screens.entry(key.to_string()).or_default();
        d.enabled.insert(Island::Network, true);
        d.enabled.insert(Island::Tray, false);
        d.finish.opacity = Some(58);
        d.alignment = Some(Alignment::Left);
        d.local_apps = Some(true);
        c.context.home_key = 3;
        c.context.shortcuts.insert(name.clone(), 5);
        c.context.light = name;
        c.context.schedule = Schedule::Hours;
        c.repair();
        let restored = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(c, restored);
        assert!(c.context.automatic(c.context.dark_at(15, false), &c.presets).is_some());
        let r = &mut c.context;
        r.home_key = 5;
        r.repair();
        assert!(r.shortcuts.is_empty());
        assert!(!r.screens[key].enabled[&Island::Tray]);
    }
    #[test]
    fn night_and_day_wrap_and_pause_without_touching_the_original() {
        let mut r = Rules { schedule: Schedule::Hours, maximized: true, battery_wallpaper: true, ..Default::default() };
        assert_eq!(r.dark_at(7, true), Some(false));
        assert_eq!(r.dark_at(19, false), Some(true));
        (r.day, r.night) = (19, 7);
        assert_eq!(r.dark_at(0, true), Some(false));
        assert_eq!(r.dark_at(12, false), Some(true));
        let base = Finish { opacity: Some(20), ..Default::default() };
        let mut effective = base.clone();
        r.overlay(&mut effective, true, true);
        assert_eq!(effective.material, Some(Glass::Wallpaper));
        assert_eq!(effective.opacity, Some(78));
        r.paused = true;
        assert_eq!(r.dark_at(7, true), None);
        let mut reset = base.clone();
        r.overlay(&mut reset, true, true);
        assert_eq!(base, reset);
    }
}
