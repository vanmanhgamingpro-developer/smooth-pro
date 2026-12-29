//! Layered glass settings. An absent field inherits its parent's value. Old installations
//! have no layers and keep the original palette, including the unequal gradient stops.
use crate::color::{rgb, Color, Palette};
use crate::config::{Glass, Island, Look};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub enum Scope {
    All,
    #[default]
    Taskbar,
    Panels,
    Home,
    Start,
    Settings,
    Menu,
    Tile(Island),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ink {
    #[default]
    Auto,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Paint {
    #[default]
    Theme,
    Windows,
    Wallpaper,
    Custom,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Finish {
    pub material: Option<Glass>,
    /// Locally render a tinted, blurred wallpaper if the OS disables Live glass.
    pub wallpaper_fallback: Option<bool>,
    pub paint: Option<Paint>,
    pub color: Option<String>,
    pub gradient: Option<bool>,
    pub end: Option<String>,
    pub opacity: Option<u8>,
    pub blur: Option<u8>,
    pub radius: Option<u8>,
    pub border: Option<u8>,
    pub border_color: Option<String>,
    pub border_opacity: Option<u8>,
    pub highlight: Option<u8>,
    pub saturation: Option<u16>,
    pub shadow: Option<u8>,
    pub reach: Option<u8>,
    pub offset: Option<i8>,
    pub ink: Option<Ink>,
    pub secondary: Option<String>,
    pub legible: Option<bool>,
}

impl Finish {
    pub fn overlay(&mut self, layer: &Self) {
        macro_rules! inherit {
            ($($key:ident),+) => {
                $(if layer.$key.is_some() { self.$key.clone_from(&layer.$key); })+
            };
        }
        inherit!(
            material,
            wallpaper_fallback,
            paint,
            color,
            gradient,
            end,
            opacity,
            blur,
            radius,
            border,
            border_color,
            border_opacity,
            highlight,
            saturation,
            shadow,
            reach,
            offset,
            ink,
            secondary,
            legible
        );
    }

    pub fn repair(&mut self) {
        for hex in [&mut self.color, &mut self.end, &mut self.secondary, &mut self.border_color] {
            if hex.as_deref().is_some_and(|s| Color::parse(s).is_none()) {
                *hex = None;
            }
        }
        for value in [&mut self.opacity, &mut self.border_opacity, &mut self.highlight, &mut self.shadow].into_iter().flatten() {
            *value = (*value).min(100);
        }
        self.radius = self.radius.map(|v| v.min(64));
        self.blur = self.blur.map(|v| v.min(24));
        self.saturation = self.saturation.map(|v| v.min(200));
        self.offset = self.offset.map(|v| v.clamp(-16, 16));
        self.border = self.border.map(|v| v.min(3));
        self.reach = self.reach.map(|v| v.clamp(4, 56));
    }

    pub fn effective(&self, default: Glass, transparency: bool, live: bool) -> Glass {
        let requested = self.material.unwrap_or(default);
        if !transparency {
            return if self.wallpaper_fallback == Some(true) && requested != Glass::Solid { Glass::Wallpaper } else { Glass::Solid };
        }
        match requested {
            Glass::Live if !live => Glass::Wallpaper,
            glass => glass,
        }
    }

    /// Change the paint, never the opacity of content, icons or the hit-testing layer.
    pub fn palette(&self, base: Palette, wallpaper: Color, windows: Option<u32>, solid: bool) -> Palette {
        let source = self.paint.unwrap_or_default();
        let custom = match source {
            Paint::Theme => None,
            Paint::Windows => Some(windows.map(rgb).unwrap_or(wallpaper)),
            Paint::Wallpaper => Some(wallpaper),
            Paint::Custom => self.color.as_deref().and_then(Color::parse),
        };
        let top = custom.unwrap_or(base.tint.0);
        let bottom = match self.gradient {
            Some(false) => top,
            Some(true) => self.end.as_deref().and_then(Color::parse).unwrap_or_else(|| top.mix(base.accent, 0.22)),
            None => custom.unwrap_or(base.tint.1),
        };
        let middle = top.mix(bottom, 0.5);
        let dark = match self.ink.unwrap_or_default() {
            Ink::Auto if custom.is_none() && self.gradient != Some(true) => base.dark,
            Ink::Auto => middle.contrast(Color::WHITE) >= middle.contrast(Color::BLACK),
            Ink::Light => true,
            Ink::Dark => false,
        };
        let mut p = if dark == base.dark { base } else { Palette::new(dark, base.accent, base.tint.0.a) };
        let legible = self.legible == Some(true);
        let alpha = |legacy: f32| {
            let opacity = self.opacity.map_or(legacy, |v| v as f32 / 100.0);
            if solid {
                1.0
            } else if legible {
                opacity.max(0.9)
            } else {
                opacity
            }
        };
        let ink = if dark { Color::WHITE } else { Color::BLACK };
        let ground = if dark { Color::BLACK } else { Color::WHITE };
        let protect = |mut c: Color| {
            if legible {
                for _ in 0..16 {
                    if c.contrast(ink) >= 7.0 {
                        break;
                    }
                    c = c.mix(ground, 0.14);
                }
            }
            c
        };
        let new_fill = custom.is_some() || self.gradient.is_some() || self.opacity.is_some() || legible;
        if new_fill {
            p.tint = (protect(top).alpha(alpha(base.tint.0.a)), protect(bottom).alpha(alpha(base.tint.1.a)));
            p.solid = protect(middle).alpha(1.0);
            if p.text.contrast(p.solid) < 4.5 {
                p.text = ink;
            }
        }
        if let Some(color) = self.secondary.as_deref().and_then(Color::parse) {
            p.dim = color;
            p.faint = color.alpha(0.77);
        }
        if legible {
            p.text = ink;
            p.dim = ink.alpha(0.94);
            p.faint = ink.alpha(0.88);
        }
        let rim = self.border_color.as_deref().and_then(Color::parse).unwrap_or(p.rim);
        p.rim = rim.alpha(self.border_opacity.map_or(p.rim.a, |n| n as f32 / 100.0));
        p
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Surfaces {
    pub all: Finish,
    pub taskbar: Finish,
    pub panels: Finish,
    pub start: Finish,
    pub home: Finish,
    pub menu: Finish,
    pub settings: Finish,
    pub tiles: BTreeMap<Island, Finish>,
}

impl Surfaces {
    pub fn edit(&mut self, scope: Scope) -> &mut Finish {
        match scope {
            Scope::All => &mut self.all,
            Scope::Taskbar => &mut self.taskbar,
            Scope::Panels => &mut self.panels,
            Scope::Home => &mut self.home,
            Scope::Start => &mut self.start,
            Scope::Menu => &mut self.menu,
            Scope::Settings => &mut self.settings,
            Scope::Tile(i) => self.tiles.entry(i).or_default(),
        }
    }

    pub fn layer(&self, scope: Scope) -> &Finish {
        static EMPTY: std::sync::LazyLock<Finish> = std::sync::LazyLock::new(Finish::default);
        match scope {
            Scope::All => &self.all,
            Scope::Taskbar => &self.taskbar,
            Scope::Panels => &self.panels,
            Scope::Home => &self.home,
            Scope::Start => &self.start,
            Scope::Menu => &self.menu,
            Scope::Settings => &self.settings,
            Scope::Tile(i) => self.tiles.get(&i).unwrap_or(&EMPTY),
        }
    }

    pub fn resolve(&self, scope: Scope, monitor: Option<&Finish>) -> Finish {
        let mut result = self.all.clone();
        match scope {
            Scope::All => return result,
            Scope::Taskbar | Scope::Tile(_) => {
                result.overlay(&self.taskbar);
                if let Some(f) = monitor {
                    result.overlay(f);
                }
            }
            _ => result.overlay(&self.panels),
        }
        if !matches!(scope, Scope::Taskbar | Scope::Panels) {
            result.overlay(self.layer(scope));
        }
        result
    }

    pub fn repair(&mut self) {
        for f in [&mut self.all, &mut self.taskbar, &mut self.panels, &mut self.start, &mut self.home, &mut self.menu, &mut self.settings].into_iter().chain(self.tiles.values_mut()) {
            f.repair();
        }
        self.tiles.retain(|_, f| *f != Finish::default());
    }
}

impl Look {
    pub fn blur_levels(&self, transparency: bool, live: bool) -> BTreeSet<u8> {
        let mut levels = BTreeSet::new();
        for scope in [Scope::Taskbar, Scope::Panels, Scope::Start, Scope::Home, Scope::Settings, Scope::Menu].into_iter().chain(self.surfaces.tiles.keys().copied().map(Scope::Tile)) {
            let finish = self.surfaces.resolve(scope, None);
            if finish.effective(self.glass, transparency, live) == Glass::Wallpaper {
                levels.insert(finish.blur.unwrap_or(9));
            }
        }
        levels
    }

    pub fn remember(&mut self, value: &str) {
        if let Some(color) = Color::parse(value) {
            let hex = color.hex();
            self.recent.retain(|h| *h != hex);
            self.recent.insert(0, hex);
            self.recent.truncate(8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_is_legacy_and_alpha_does_not_fade_content() {
        for dark in [false, true] {
            let p = Palette::new(dark, rgb(0x83abff), 0.7901435);
            let mut f = Finish::default();
            assert_eq!(p, f.palette(p, p.accent, None, false));
            for opacity in [0, 25, 56, 79, 100] {
                f.opacity = Some(opacity);
                let next = f.palette(p, p.accent, None, false);
                assert_eq!((next.text, next.dim, next.accent), (p.text, p.dim, p.accent));
                assert_eq!((next.tint.0.a, next.tint.1.a), (opacity as f32 / 100.0, opacity as f32 / 100.0));
                assert_eq!(f.palette(p, p.accent, None, true).tint.1.a, 1.0);
            }
        }
    }
    #[test]
    fn tile_reset_inherits_only_overridden_properties() {
        let mut look = Look::default();
        let f = &mut look.surfaces;
        f.all.opacity = Some(79);
        f.taskbar.opacity = Some(56);
        f.panels.opacity = Some(82);
        f.start.paint = Some(Paint::Custom);
        let tile = Scope::Tile(Island::Network);
        f.edit(tile).color = Some("#123456".into());
        f.edit(tile).border = Some(8);
        f.edit(tile).secondary = Some("error".into());
        f.repair();
        let net = f.resolve(tile, None);
        assert_eq!((net.opacity, net.border, net.secondary), (Some(56), Some(3), None));
        assert_eq!(f.resolve(Scope::Start, None).opacity, Some(82));
        *f.edit(tile) = Finish::default();
        assert_eq!(f.resolve(tile, None), f.taskbar);
        f.taskbar.material = Some(Glass::Wallpaper);
        f.home.blur = Some(4);
        assert_eq!(look.blur_levels(true, false), BTreeSet::from([4, 9]));
        assert_eq!(look.blur_levels(true, true), BTreeSet::from([9]));
        assert!(look.blur_levels(false, true).is_empty());
        look.surfaces.taskbar.wallpaper_fallback = Some(true);
        assert_eq!(look.blur_levels(false, true), BTreeSet::from([9]));
        let live = Finish { wallpaper_fallback: Some(true), ..Default::default() };
        assert_eq!(live.effective(Glass::Live, false, true), Glass::Wallpaper);
        assert_eq!(live.effective(Glass::Live, true, true), Glass::Live);
        assert_eq!(live.effective(Glass::Solid, false, true), Glass::Solid);
    }
}
