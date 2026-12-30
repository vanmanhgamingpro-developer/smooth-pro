//! Portable presets use a positive list of properties. Links, IDs, user names, command lines,
//! notification sources, media, and the user's private text are never part of the format.
use crate::appearance::{Finish, Paint, Surfaces};
use crate::color::Color;
use crate::config::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BuiltIn {
    #[default]
    Midnight,
    Clear,
    Focus,
    Day,
    Classic,
    Aurora,
    Edge,
    Studio,
}
impl BuiltIn {
    pub const ALL: [Self; 8] = [Self::Midnight, Self::Clear, Self::Focus, Self::Day, Self::Classic, Self::Aurora, Self::Edge, Self::Studio];

    pub fn make(self, cfg: &Config) -> Preset {
        let mut p = Preset::capture(cfg);
        let (material, hex, alpha, accent, mode, chrome) = match self {
            Self::Midnight => (Glass::Live, "#101C32", 56, "#83ABFF", HomeMode::Hidden, GroupMode::Profile),
            Self::Clear => (Glass::Wallpaper, "#112039", 38, "#8EC9FF", HomeMode::Activity, GroupMode::Profile),
            Self::Focus => (Glass::Solid, "#131820", 100, "#91DCBA", HomeMode::Hidden, GroupMode::App),
            Self::Day => (Glass::Live, "#F3F6FC", 78, "#2856B0", HomeMode::Icon, GroupMode::Profile),
            Self::Aurora => (Glass::Live, "#102A2A", 62, "#65E6C2", HomeMode::Activity, GroupMode::Profile),
            Self::Edge => (Glass::Solid, "#111318", 100, "#A9B9FF", HomeMode::Hidden, GroupMode::App),
            Self::Studio => (Glass::Wallpaper, "#20242D", 72, "#F2B880", HomeMode::Greeting, GroupMode::Window),
            Self::Classic => {
                p.theme = Theme::Auto;
                p.glass = Glass::Live;
                p.surfaces = Surfaces::default();
                p.tint = 0.62;
                p.accent.clear();
                p.buttons = AppButtons::default();
                p.home = HomeMode::Greeting;
                p.chrome = GroupMode::Legacy;
                p.resource_cluster = false;
                p.geometry = Geometry::default();
                return p;
            }
        };
        p.theme = if self == Self::Day { Theme::Light } else { Theme::Dark };
        p.glass = material;
        p.accent = accent.into();
        p.surfaces = Surfaces {
            all: Finish {
                paint: Some(Paint::Custom),
                color: Some(hex.into()),
                gradient: Some(false),
                border: Some(1),
                border_color: Some(if self == Self::Day { "#18243A" } else { "#FFFFFF" }.into()),
                border_opacity: Some(12),
                highlight: Some(0),
                ..Default::default()
            },
            taskbar: Finish { opacity: Some(alpha), wallpaper_fallback: Some(material != Glass::Solid), ..Default::default() },
            panels: Finish { opacity: Some(if self == Self::Day { 92 } else { 82 }), ..Default::default() },
            ..Default::default()
        };
        p.home = mode;
        p.chrome = chrome;
        p.geometry.shape = BarShape::Islands;
        p.geometry.stretch = false;
        p.resource_cluster = matches!(self, Self::Aurora | Self::Edge);
        if self == Self::Edge {
            p.geometry.shape = BarShape::Joined;
            p.geometry.stretch = true;
            p.geometry.edge_to_edge = true;
            p.geometry.square_corners = true;
            p.compact = true;
            p.alignment = Alignment::Center;
            p.spacing = 4;
        }
        if self == Self::Studio {
            p.geometry.shape = BarShape::Divided;
            p.geometry.stretch = true;
            p.alignment = Alignment::Left;
            p.tray_right = true;
            p.spacing = 6;
        }
        if self == Self::Midnight {
            p.spacing = 9;
            p.size = Size::Small;
            p.icon_size = 28.0;
            p.alignment = Alignment::Center;
            p.center_apps = false;
            p.tray_right = false;
            p.geometry.offset = 0;
            p.geometry.wrap_widgets = false;
            p.geometry.anchors.clear();
        }
        p
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parts {
    pub appearance: bool,
    pub layout: bool,
    pub groups: bool,
}

impl Parts {
    pub const ALL: Self = Self { appearance: true, layout: true, groups: true };
}
impl Default for Parts {
    fn default() -> Self {
        Self { appearance: true, layout: false, groups: false }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    version: u8,
    pub theme: Theme,
    pub glass: Glass,
    pub tint: f32,
    pub accent: String,
    pub surfaces: Surfaces,
    pub buttons: AppButtons,
    pub size: Size,
    pub edge: Edge,
    pub alignment: Alignment,
    pub center_apps: bool,
    pub tray_right: bool,
    pub spacing: u8,
    pub geometry: Geometry,
    pub icon_size: f32,
    pub compact: bool,
    #[serde(default)]
    pub resource_cluster: bool,
    #[serde(default)]
    pub cluster: Option<Cluster>,
    pub order: Vec<Island>,
    pub hidden: Vec<Island>,
    pub home: HomeMode,
    pub chrome: GroupMode,
    pub brave: GroupMode,
    pub edge_groups: GroupMode,
    pub separate_windows: bool,
}
impl Preset {
    pub fn capture(c: &Config) -> Self {
        let b = &c.bar;
        let g = &b.grouping;
        let l = &c.look;
        Self {
            version: 1,
            theme: l.theme,
            glass: l.glass,
            tint: l.tint,
            accent: l.accent.clone(),
            surfaces: l.surfaces.clone(),
            buttons: b.buttons.clone(),
            size: c.general.size,
            edge: b.edge,
            alignment: b.alignment,
            center_apps: b.center_apps,
            tray_right: c.tray.align_right,
            spacing: b.spacing,
            geometry: b.geometry.clone(),
            icon_size: b.icon_size,
            compact: b.compact_widgets,
            resource_cluster: b.resource_cluster,
            cluster: b.cluster.clone(),
            order: b.order.clone(),
            hidden: b.hidden_widgets.clone(),
            home: b.home_tile.mode,
            chrome: g.chrome,
            brave: g.brave,
            edge_groups: g.edge,
            separate_windows: g.separate_windows,
        }
    }
    pub fn apply(&self, c: &mut Config, parts: Parts) {
        let b = &mut c.bar;
        if parts.appearance {
            let l = &mut c.look;
            l.theme = self.theme;
            l.glass = self.glass;
            l.tint = self.tint;
            l.accent.clone_from(&self.accent);
            l.surfaces.clone_from(&self.surfaces);
            // Appearance presets never remap click, close or scroll behaviour.
            let from = &self.buttons;
            let into = &mut b.buttons;
            into.indicator = from.indicator;
            into.indicator_width = from.indicator_width;
            into.indicator_height = from.indicator_height;
            into.indicator_gap = from.indicator_gap;
            into.badges = from.badges;
            into.counts = from.counts;
            into.active_color.clone_from(&from.active_color);
            into.open_color.clone_from(&from.open_color);
            into.minimized_color.clone_from(&from.minimized_color);
            into.alert_color.clone_from(&from.alert_color);
        }
        if parts.layout {
            c.general.size = self.size;
            c.tray.align_right = self.tray_right;
            b.edge = self.edge;
            b.alignment = self.alignment;
            b.center_apps = self.center_apps;
            b.spacing = self.spacing;
            b.geometry.clone_from(&self.geometry);
            b.icon_size = self.icon_size;
            b.compact_widgets = self.compact;
            b.resource_cluster = self.resource_cluster;
            b.cluster.clone_from(&self.cluster);
            b.order.clone_from(&self.order);
            b.hidden_widgets.clone_from(&self.hidden);
            b.home_tile.select(self.home);
        }
        if parts.groups {
            let g = &mut b.grouping;
            g.chrome = self.chrome;
            g.edge = self.edge_groups;
            g.brave = self.brave;
            g.separate_windows = self.separate_windows;
        }
        c.repair();
    }
    pub fn decode(text: &str) -> Option<Self> {
        if text.len() > 256 * 1024 {
            return None;
        }
        let preset: Self = toml::from_str(text).ok()?;
        if preset.version != 1 {
            return None;
        }
        let mut bare = Config::default();
        preset.apply(&mut bare, Parts::ALL);
        Some(Self::capture(&bare))
    }
    pub fn encode(&self) -> std::io::Result<String> {
        let mut safe = self.clone();
        // Sharing a layout need not disclose which browsers or grouping rules are used.
        safe.chrome = GroupMode::Legacy;
        safe.brave = GroupMode::Legacy;
        safe.edge_groups = GroupMode::Legacy;
        safe.separate_windows = false;
        for s in [&mut safe.buttons.active_color, &mut safe.buttons.open_color, &mut safe.buttons.minimized_color, &mut safe.buttons.alert_color] {
            if Color::parse(s).is_none() {
                s.clear();
            }
        }
        safe.surfaces.repair();
        toml::to_string_pretty(&safe).map_err(std::io::Error::other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visual_only_and_full_preset_restore_user_identity() {
        let mut c = Config::default();
        c.general.name = "private".into();
        c.bar.home_tile.text = "private".into();
        c.bar.grouping.links.insert("one".into(), "private.lnk".into());
        c.bar.pins = Some(vec!["private.app".into()]);
        let bar = c.bar.clone();
        let midnight = BuiltIn::Midnight.make(&c);
        midnight.apply(&mut c, Parts::default());
        assert_eq!(c.bar, bar);
        midnight.apply(&mut c, Parts::ALL);
        assert_eq!(c.bar.home_tile.mode, HomeMode::Hidden);
        assert_eq!(c.bar.grouping.chrome, GroupMode::Profile);
        assert_eq!(c.bar.pins, bar.pins);
        assert_eq!(c.look.surfaces.taskbar.opacity, Some(56));
        assert_eq!(c.look.surfaces.panels.opacity, Some(82));
        let public = midnight.encode().unwrap();
        assert!(!public.contains("private"));
        let imported = Preset::decode(&format!("unexpected=2\n{public}")).unwrap();
        assert_eq!(imported.surfaces, midnight.surfaces);
        assert!(Preset::decode("version=1").is_none());
        c.presets.insert("My desk".into(), midnight);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
}
