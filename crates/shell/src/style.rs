//! One set of compositor resources per monitor. Only a change of bitmap replaces a wallpaper
//! layer. Dragging opacity and tint reuses the existing nine-grid shadow texture.
use crate::state::{State, What};
use smooth_compose::{Backdrop, Bitmap, Gfx, GlassStyle, Layer};
use smooth_core::appearance::{Finish, Scope};
use smooth_core::color::Palette;
use smooth_core::config::Glass;
use std::collections::HashMap;
use std::rc::Rc;
use windows::core::*;

pub type Wallpapers = HashMap<(isize, u8), Rc<Bitmap>>;

impl What {
    pub fn scope(&self) -> Scope {
        match self {
            Self::Island(i) => Scope::Tile(*i),
            Self::Home => Scope::Home,
            Self::Start => Scope::Start,
            Self::Settings(_) => Scope::Settings,
            Self::Menu(_) | Self::Tip(_) => Scope::Menu,
            _ => Scope::Panels,
        }
    }
}
impl State {
    pub fn scheduled_preset(&self) -> Option<&smooth_core::preset::Preset> {
        if self.editor.previewing() || self.cfg.context.paused {
            return None;
        }
        self.cfg.context.automatic(self.scheduled, &self.cfg.presets)
    }
    pub fn surfaces(&self) -> &smooth_core::appearance::Surfaces {
        self.scheduled_preset().map_or(&self.cfg.look.surfaces, |p| &p.surfaces)
    }
    pub fn finish(&self, scope: Scope, monitor: isize) -> Finish {
        let display = self.display(monitor);
        let mut f = self.surfaces().resolve(scope, display.map(|d| &d.finish));
        if !self.editor.previewing() && matches!(scope, Scope::Taskbar | Scope::Tile(_)) {
            self.cfg.context.overlay(&mut f, self.maximized.contains(&monitor), self.on_battery());
        }
        f
    }

    pub fn live_glass(&self, monitor: isize) -> bool {
        self.displays.iter().find(|d| d.screen.id == monitor).is_some_and(|d| d.live_glass)
    }

    pub fn material(&self, f: &Finish, monitor: isize) -> Glass {
        f.effective(self.scheduled_preset().map_or(self.cfg.look.glass, |p| p.glass), self.look.transparency, self.live_glass(monitor))
    }

    pub fn palette(&self, w: &What, monitor: isize) -> Palette {
        let f = self.finish(w.scope(), monitor);
        f.palette(self.pal, self.accent, self.look.accent, self.material(&f, monitor) == Glass::Solid)
    }
}

#[derive(Default)]
pub struct Styles {
    table: HashMap<Scope, GlassStyle>,
    walls: HashMap<u8, (Rc<Bitmap>, Layer)>,
    shadows: HashMap<(u8, u8), GlassStyle>,
}

impl Styles {
    pub fn bar(&self) -> &GlassStyle {
        &self.table[&Scope::Taskbar]
    }
    pub fn get(&self, w: &What) -> &GlassStyle {
        self.table.get(&w.scope()).unwrap_or_else(|| &self.table[&if matches!(w, What::Island(_)) { Scope::Taskbar } else { Scope::Panels }])
    }
    pub fn refresh(&mut self, gfx: &Rc<Gfx>, st: &State, id: isize, scale: f32, wallpapers: &Wallpapers) -> Result<()> {
        self.walls.retain(|level, (bitmap, _)| wallpapers.get(&(id, *level)).is_some_and(|b| Rc::ptr_eq(b, bitmap)));
        let mut table = HashMap::new();
        let mut used = Vec::new();
        for scope in [Scope::Taskbar, Scope::Panels, Scope::Start, Scope::Home, Scope::Settings, Scope::Menu].into_iter().chain(st.surfaces().tiles.keys().copied().map(Scope::Tile)) {
            let f = st.finish(scope, id);
            let material = st.material(&f, id);
            let dark = f.palette(st.pal, st.accent, st.look.accent, material == Glass::Solid).dark;
            let key = (f.reach.unwrap_or(34), f.radius.unwrap_or(22).min(if matches!(scope, Scope::Taskbar | Scope::Tile(_)) { 24 } else { 48 }));
            used.push(key);
            if let std::collections::hash_map::Entry::Vacant(slot) = self.shadows.entry(key) {
                slot.insert(GlassStyle::new(gfx, scale, key.0, key.1)?);
            }
            let mut s = self.shadows[&key].clone();
            s.backdrop = match material {
                Glass::Solid => Backdrop::Solid,
                Glass::Live => Backdrop::Live,
                Glass::Wallpaper => {
                    let level = f.blur.unwrap_or(9);
                    if let Some(b) = wallpapers.get(&(id, level)) {
                        if let std::collections::hash_map::Entry::Vacant(slot) = self.walls.entry(level) {
                            let layer = gfx.layer()?;
                            layer.paint(b.w as f32, b.h as f32, 1.0, |p| p.image(b, p.area(), 0.0, 1.0))?;
                            layer.stretch()?;
                            slot.insert((b.clone(), layer));
                        }
                        Backdrop::Wallpaper(self.walls[&level].1.brush().cast()?)
                    } else {
                        Backdrop::Solid
                    }
                }
            };
            s.saturation = f.saturation.map_or(
                match material {
                    Glass::Live if dark => 1.55,
                    Glass::Live => 1.35,
                    _ => 1.0,
                },
                |v| v as f32 / 100.0,
            );
            s.shadow_opacity = f.shadow.map_or(if dark { 1.0 } else { 0.55 }, |v| v as f32 / 100.0);
            if let Some(offset) = f.offset {
                s.shadow_offset = (offset as f32 * scale).round();
            }
            s.border = f.border.unwrap_or(1) as f32;
            s.highlight = f.highlight.unwrap_or(70) as f32 / 100.0;
            table.insert(scope, s);
        }
        self.shadows.retain(|key, _| used.contains(key));
        self.table = table;
        Ok(())
    }
}

#[test]
fn live_glass_falls_back_per_display_without_changing_preferences() {
    use crate::context::DisplayInfo;
    use smooth_platform::util::Monitor;

    let mut st = State::new(Default::default(), smooth_platform::util::system_look());
    st.look.transparency = true;
    st.cfg.look.glass = Glass::Live;
    for id in [1, 2] {
        let screen = Monitor { id, name: String::new(), x: 0, y: 0, w: 1920, h: 1080, scale: 1.0, primary: id == 1 };
        st.displays.push(DisplayInfo { screen, key: id.to_string(), name: String::new(), live_glass: id == 1 });
    }
    let mut finish = Finish::default();
    assert_eq!(st.material(&finish, 1), Glass::Live);
    assert_eq!(st.material(&finish, 2), Glass::Wallpaper);
    st.displays[1].live_glass = true;
    assert_eq!(st.material(&finish, 2), Glass::Live);
    st.look.transparency = false;
    assert_eq!(st.material(&finish, 1), Glass::Solid);
    finish.wallpaper_fallback = Some(true);
    assert_eq!(st.material(&finish, 1), Glass::Wallpaper);
    finish.material = Some(Glass::Solid);
    assert_eq!(st.material(&finish, 2), Glass::Solid);
    assert_eq!(st.cfg.look.glass, Glass::Live);
}
