//! Per-screen lookup and transient appearance choices.
use crate::app::App;
use crate::state::What;
impl App {
    pub fn bind_keys(&mut self) {
        self.st.missed_keys.clear();
        for k in 1..=9 {
            let r = &self.st.cfg.context;
            let enabled = !self.run.trial && (r.home_key == k || r.shortcuts.values().any(|v| *v == k));
            if !crate::win::bind(self.link_host(), k, enabled) {
                self.st.missed_keys.push(k);
            }
        }
    }
    pub fn shortcut(&mut self, k: u8) {
        if self.game {
            return;
        }
        let r = &self.st.cfg.context;
        if r.home_key == k {
            if self.panel() == Some(&What::Home) {
                self.close(true);
            } else {
                self.open(What::Home, None, None);
            }
        } else if let Some(p) = r.shortcuts.iter().find(|(_, v)| **v == k).and_then(|(name, _)| self.st.cfg.presets.get(name)).cloned() {
            self.cancel_design();
            self.set(|c| {
                if c.context.schedule != smooth_core::context::Schedule::Manual {
                    c.context.paused = true;
                }
                p.apply(c, smooth_core::preset::Parts::ALL);
            });
        }
    }
}
use crate::state::State;
use smooth_core::config::{Alignment, Edge, Island, Size};
use smooth_core::context::Display;
use smooth_platform::util::{monitor_identity, Monitor};

#[derive(Clone)]
pub struct DisplayInfo {
    pub screen: Monitor,
    pub key: String,
    pub name: String,
    /// Capability of this overlay, probed again whenever its window is rebuilt.
    pub live_glass: bool,
}
impl DisplayInfo {
    pub fn new(screen: Monitor) -> Self {
        let (key, name) = monitor_identity(&screen);
        Self { screen, key, name, live_glass: false }
    }
}

impl State {
    pub fn display(&self, id: isize) -> Option<&Display> {
        let monitor = self.displays.iter().find(|m| m.screen.id == id)?;
        self.cfg.context.screens.get(&monitor.key)
    }
    pub fn edge(&self, id: isize) -> Edge {
        self.display(id).and_then(|d| d.edge).unwrap_or(self.cfg.bar.edge)
    }
    pub fn size_on(&self, id: isize) -> Size {
        self.display(id).and_then(|d| d.size).unwrap_or(self.cfg.general.size)
    }
    pub fn margin(&self, id: isize) -> f32 {
        self.display(id).and_then(|d| d.margin).unwrap_or(self.cfg.bar.geometry.margin) as f32
    }
    pub fn gap(&self, id: isize) -> f32 {
        self.display(id).and_then(|d| d.gap).unwrap_or(self.cfg.bar.spacing) as f32
    }
    pub fn alignment(&self, id: isize) -> Alignment {
        self.display(id).and_then(|d| d.alignment).unwrap_or(self.cfg.bar.alignment)
    }
    pub fn tray_right(&self, id: isize) -> bool {
        self.display(id).and_then(|d| d.tray_right).unwrap_or(self.cfg.tray.align_right)
    }
    pub fn shows_on(&self, id: isize, i: Island) -> bool {
        self.cfg.bar.shows_on(i, self.display(id))
    }
    pub fn on_battery(&self) -> bool {
        self.battery.as_ref().is_some_and(|b| !b.plugged)
    }
    pub fn zoom_on(&self) -> bool {
        let r = &self.cfg.context;
        self.cfg.bar.magnify && (r.paused || !r.battery_calm || !self.on_battery())
    }
}
