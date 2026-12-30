//! In-memory design changes. Applying is the only path from a preview to config.toml.
use crate::app::{App, Tick};
use crate::state::{Act, Field, Page, State, What};
use crate::views::topic;
use smooth_core::appearance::{Paint, Scope};
use smooth_core::color::Color;
use smooth_core::config::{Bar, Config, Hide, Island, Look, Size, SystemTray};
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::preset::{BuiltIn, Parts, Preset};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Glass,
    Presets,
    Motion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Swatch {
    Fill,
    End,
    Border,
    Secondary,
    Accent,
    Active,
    Open,
    Minimized,
    Alert,
    Upload,
    Download,
}
impl Swatch {
    pub fn value(self, c: &Config, scope: Scope) -> &str {
        let f = c.look.surfaces.layer(scope);
        let b = &c.bar.buttons;
        match self {
            Self::Fill => f.color.as_deref().unwrap_or_default(),
            Self::End => f.end.as_deref().unwrap_or_default(),
            Self::Border => f.border_color.as_deref().unwrap_or_default(),
            Self::Secondary => f.secondary.as_deref().unwrap_or_default(),
            Self::Accent => &c.look.accent,
            Self::Active => &b.active_color,
            Self::Open => &b.open_color,
            Self::Minimized => &b.minimized_color,
            Self::Alert => &b.alert_color,
            Self::Upload => &c.bar.widgets.up,
            Self::Download => &c.bar.widgets.down,
        }
    }

    pub fn set(self, c: &mut Config, scope: Scope, hex: &str) {
        let parsed = Color::parse(hex).map(|v| v.hex());
        if let Some(v) = &parsed {
            c.look.remember(v);
        }
        let f = c.look.surfaces.edit(scope);
        let b = &mut c.bar.buttons;
        match self {
            Self::Fill => {
                f.paint = parsed.as_ref().map(|_| Paint::Custom);
                f.color = parsed;
            }
            Self::End => {
                f.gradient = parsed.as_ref().map(|_| true);
                f.end = parsed;
            }
            Self::Border => f.border_color = parsed,
            Self::Secondary => f.secondary = parsed,
            Self::Accent => c.look.accent = parsed.unwrap_or_default(),
            Self::Active => b.active_color = parsed.unwrap_or_default(),
            Self::Open => b.open_color = parsed.unwrap_or_default(),
            Self::Minimized => b.minimized_color = parsed.unwrap_or_default(),
            Self::Alert => b.alert_color = parsed.unwrap_or_default(),
            Self::Upload => c.bar.widgets.up = parsed.unwrap_or_default(),
            Self::Download => c.bar.widgets.down = parsed.unwrap_or_default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Control {
    Opacity,
    Blur,
    Radius,
    Border,
    BorderOpacity,
    Highlight,
    Saturation,
    Shadow,
    Reach,
    Offset,
    Height,
    Margin,
    Padding,
    IconGap,
    StartSize,
    Shift,
    Width,
    Minimum(Island),
    Maximum(Island),
    Average,
    Quiet,
    Interval,
    CpuLimit,
    MemoryLimit,
    Space(bool),
    Zoom,
    ReachIcons,
    IndicatorGap,
    MaxOpacity,
    Day,
    Night,
    ScreenMargin(isize),
    ScreenGap(isize),
    ScreenOpacity(isize),
    TraySize,
    TrayGap,
    TrayRows,
    TrayLimit,
    VolumeStep,
    VolumeTime,
    PanelTime,
    Corner,
    Zone,
    AlertSeconds,
}
impl Control {
    pub fn bounds(self) -> (i32, i32) {
        match self {
            Self::Blur => (0, 24),
            Self::Radius => (0, 64),
            Self::Border => (0, 3),
            Self::Saturation => (0, 200),
            Self::Reach => (4, 56),
            Self::Offset => (-16, 16),
            Self::Height => (32, 72),
            Self::Margin => (0, 40),
            Self::Padding => (0, 24),
            Self::IconGap => (2, 32),
            Self::StartSize => (14, 40),
            Self::Shift => (-500, 500),
            Self::Width => (35, 100),
            Self::Minimum(_) | Self::Maximum(_) => (0, 600),
            Self::Average => (1, 15),
            Self::Quiet => (0, 1024),
            Self::CpuLimit | Self::MemoryLimit => (10, 100),
            Self::Interval | Self::VolumeStep => (1, 10),
            Self::Space(true) => (0, 500),
            Self::Day | Self::Night => (0, 23),
            Self::ScreenMargin(_) => (0, 40),
            Self::ScreenGap(_) => (2, 20),
            Self::Zoom => (5, 90),
            Self::ReachIcons => (30, 200),
            Self::IndicatorGap => (0, 10),
            Self::VolumeTime => (500, 8000),
            Self::PanelTime => (0, 800),
            Self::TraySize => (12, 28),
            Self::TrayGap => (4, 22),
            Self::TrayRows => (1, 12),
            Self::AlertSeconds => (3, 60),
            Self::TrayLimit => (0, 24),
            Self::Corner => (3, 24),
            Self::Zone => (-12, 14),
            _ => (0, 100),
        }
    }

    pub fn assign(self, st: &State, value: Option<i32>) -> impl FnOnce(&mut Config) + use<> {
        let scope = st.editor.scope;
        let display = match self {
            Self::ScreenMargin(id) | Self::ScreenGap(id) | Self::ScreenOpacity(id) => st.displays.iter().find(|m| m.screen.id == id).map(|m| m.key.clone()),
            _ => None,
        };
        move |c| {
            if let Some(key) = display {
                let d = c.context.screens.entry(key).or_default();
                let (low, high) = self.bounds();
                let n = value.map(|v| v.clamp(low, high) as u8);
                match self {
                    Self::ScreenMargin(_) => d.margin = n,
                    Self::ScreenGap(_) => d.gap = n,
                    Self::ScreenOpacity(_) => d.finish.opacity = n,
                    _ => unreachable!(),
                }
            } else {
                self.set(c, scope, value);
            }
        }
    }
    fn set(self, c: &mut Config, scope: Scope, value: Option<i32>) {
        let (low, high) = self.bounds();
        let value = value.map(|x| x.clamp(low, high));
        let f = c.look.surfaces.edit(scope);
        let g = &mut c.bar.geometry;
        let d = smooth_core::config::Geometry::default();
        let n = value.map(|x| x as u8);
        match self {
            Self::Opacity => f.opacity = n,
            Self::Blur => f.blur = n,
            Self::Radius => f.radius = n,
            Self::Border => f.border = n,
            Self::BorderOpacity => f.border_opacity = n,
            Self::Highlight => f.highlight = n,
            Self::Saturation => f.saturation = value.map(|v| v as u16),
            Self::Shadow => f.shadow = n,
            Self::Reach => f.reach = n,
            Self::Offset => f.offset = value.map(|v| v as i8),
            Self::Height => g.height = n.unwrap_or(d.height),
            Self::Margin => g.margin = n.unwrap_or(d.margin),
            Self::Padding => g.padding = n.unwrap_or(d.padding),
            Self::IconGap => g.icon_gap = n.unwrap_or(d.icon_gap),
            Self::StartSize => g.start_size = n.unwrap_or(d.start_size),
            Self::Shift => g.offset = value.unwrap_or_default() as i16,
            Self::Width => g.width = n.unwrap_or(d.width),
            Self::Minimum(i) | Self::Maximum(i) => {
                let map = if matches!(self, Self::Minimum(_)) { &mut g.min_width } else { &mut g.max_width };
                if let Some(px) = value.filter(|&px| px > 0) {
                    map.insert(i, px.max(34) as u16);
                } else {
                    map.remove(&i);
                }
            }
            Self::Average => c.bar.widgets.average = n.unwrap_or(1),
            Self::Quiet => c.bar.widgets.quiet_kb = value.unwrap_or_default() as u16,
            Self::Interval => c.bar.widgets.interval = n.unwrap_or(2),
            Self::CpuLimit => c.bar.widgets.cpu_threshold = n.unwrap_or(80),
            Self::MemoryLimit => c.bar.widgets.memory_threshold = n.unwrap_or(80),
            Self::Space(_) => c.bar.widgets.low_space = value.unwrap_or(10) as u16,
            Self::Day => c.context.day = n.unwrap_or(7),
            Self::Night => c.context.night = n.unwrap_or(19),
            Self::MaxOpacity => c.context.max_opacity = n.unwrap_or(78),
            Self::ScreenMargin(_) | Self::ScreenGap(_) | Self::ScreenOpacity(_) => {}
            Self::Zoom => c.bar.buttons.zoom = n.unwrap_or(40),
            Self::ReachIcons => c.bar.buttons.reach = value.unwrap_or(92) as u16,
            Self::IndicatorGap => c.bar.buttons.indicator_gap = n.unwrap_or(2),
            Self::TraySize => c.tray.icon_size = n.unwrap_or(16),
            Self::TrayGap => c.tray.icon_gap = n.unwrap_or(16),
            Self::TrayRows => c.tray.rows = n.unwrap_or(6),
            Self::AlertSeconds => c.tray.attention_seconds = n.unwrap_or(15),
            Self::TrayLimit => c.tray.max_pins = n.unwrap_or_default(),
            Self::VolumeTime => c.bar.home_tile.volume_ms = value.unwrap_or(1500) as u16,
            Self::PanelTime => c.look.panel_ms = value.unwrap_or_default() as u16,
            Self::VolumeStep => c.tray.volume_step = n.unwrap_or(2),
            Self::Corner => c.tray.corner = n.unwrap_or(8),
            Self::Zone => c.tray.utc_offset = value.unwrap_or_default() as i8,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub enum Choice {
    BuiltIn(BuiltIn),
    Saved(String),
}
impl Choice {
    pub fn preset(&self, cfg: &Config) -> Option<Preset> {
        match self {
            Self::BuiltIn(id) => Some(id.make(cfg)),
            Self::Saved(key) => cfg.presets.get(key).cloned(),
        }
    }
}
pub fn default_pair() -> [Choice; 2] {
    [Choice::BuiltIn(BuiltIn::Midnight), Choice::BuiltIn(BuiltIn::Edge)]
}

#[derive(Clone)]
pub enum Command {
    Widget(Island),
    Display(isize),
    TestPresentation,
    Find(Page, &'static str, Option<Island>),
    Scope(Scope),
    Tab(Tab),
    Advanced,
    Reset(Scope),
    Color(Swatch, String),
    ResetValue(Control),
    Try(BuiltIn, bool),
    Compare(Option<[Choice; 2]>),
    TryFull(Choice),
    Custom(String),
    Save,
    Remove(String),
    Parts(Parts),
    Import,
    Export,
    Apply,
    Cancel,
    Undo,
    Retry,
}

#[derive(Clone, PartialEq)]
struct Snapshot {
    look: Look,
    bar: Bar,
    tray: SystemTray,
    context: smooth_core::context::Rules,
    size: Size,
}
impl Snapshot {
    fn of(c: &Config) -> Self {
        let mut bar = c.bar.clone();
        bar.start_pins = None;
        bar.start_targets.clear();
        Self { look: c.look.clone(), bar, tray: c.tray.clone(), context: c.context.clone(), size: c.general.size }
    }
    fn restore(&self, c: &mut Config) {
        c.look.clone_from(&self.look);
        let start = (c.bar.start_pins.take(), std::mem::take(&mut c.bar.start_targets));
        c.bar.clone_from(&self.bar);
        (c.bar.start_pins, c.bar.start_targets) = start;
        c.tray.clone_from(&self.tray);
        c.context.clone_from(&self.context);
        c.general.size = self.size;
    }
}

#[derive(Default)]
pub struct Editor {
    pub widget: Option<Island>,
    pub display: Option<isize>,
    pub highlight: Option<(Page, &'static str)>,
    pub scope: Scope,
    pub tab: Tab,
    pub advanced: bool,
    pub parts: Parts,
    pub compare: Option<[Choice; 2]>,
    pub deadline: Option<Instant>,
    pub failed: bool,
    pub message: String,
    pub confirm_delete: Option<String>,
    baseline: Option<Snapshot>,
    undo: VecDeque<Snapshot>,
    saved_history: VecDeque<Snapshot>,
    replaying: bool,
    pub sliding: bool,
}

impl Editor {
    pub fn previewing(&self) -> bool {
        self.baseline.is_some()
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    fn begin(&mut self, c: &Config) {
        if !self.previewing() {
            self.baseline = Some(Snapshot::of(c));
            self.saved_history = std::mem::take(&mut self.undo);
            self.message.clear();
        }
    }

    pub fn record(&mut self, was: &Config, now: &Config, appearance: bool) {
        if self.replaying || self.sliding {
            return;
        }
        if was.context == now.context && was.bar == now.bar && was.tray == now.tray && was.look == now.look && was.general.size == now.general.size {
            return;
        }
        if (was.bar.start_pins != now.bar.start_pins || was.bar.start_targets != now.bar.start_targets) && Snapshot::of(was) == Snapshot::of(now) {
            return;
        }
        if appearance && was.look != now.look {
            self.begin(was);
        }
        if self.undo.len() == 32 {
            self.undo.pop_front();
        }
        self.undo.push_back(Snapshot::of(was));
    }

    /// A visual preview can stay open while the user visits Taskbar or Notifications.
    /// These preferences belong to the saved configuration even if the preview expires.
    pub fn save_bar_settings(&mut self, now: &Bar) -> bool {
        let Some(saved) = &mut self.baseline else { return true };
        let b = &mut saved.bar;
        let h = &now.home_tile;
        let same_popups = b.home_tile.transient == h.transient && b.home_tile.previous_popup == h.previous_popup && b.home_tile.volume_ms == h.volume_ms;
        if b.reserve_space == now.reserve_space && b.hide == now.hide && same_popups {
            return false;
        }
        b.reserve_space = now.reserve_space;
        b.hide = now.hide;
        b.home_tile.transient = h.transient;
        b.home_tile.previous_popup = h.previous_popup;
        b.home_tile.volume_ms = h.volume_ms;
        true
    }

    /// A pending autosave of an unrelated setting must not commit the preview.
    pub fn for_disk<'a>(&self, c: &'a Config) -> std::borrow::Cow<'a, Config> {
        if let Some(b) = &self.baseline {
            let mut saved = c.clone();
            b.restore(&mut saved);
            std::borrow::Cow::Owned(saved)
        } else {
            std::borrow::Cow::Borrowed(c)
        }
    }
}

impl State {
    pub fn color_fields(&mut self) {
        use Swatch::*;
        for sw in [Fill, End, Border, Secondary, Accent, Active, Open, Minimized, Alert, Upload, Download] {
            let text = sw.value(&self.cfg, self.editor.scope);
            self.drafts.insert(Field::Hex(sw), TextBox::new(if text == "windows" { "" } else { text }));
        }
    }
}

impl App {
    fn restore_design(&mut self, was: Snapshot) {
        self.st.editor.replaying = true;
        self.set(|c| was.restore(c));
        self.st.editor.replaying = false;
        self.st.color_fields();
        self.dirty |= topic::VIEW;
    }
    pub fn cancel_design(&mut self) {
        let Some(was) = self.st.editor.baseline.clone() else {
            return;
        };
        self.st.field = None;
        self.st.editor.deadline = None;
        self.cancel(Tick::Preview);
        self.st.editor.undo = std::mem::take(&mut self.st.editor.saved_history);
        // Keep the baseline visible to autosave until restoration is complete.
        self.restore_design(was);
        self.st.editor.baseline = None;
        self.look();
        self.after(Tick::Restyle, 0);
        self.later(Tick::Blur, 120);
    }
    pub fn preview(&mut self, preset: &Preset, parts: Parts) {
        if !parts.appearance && !parts.layout && !parts.groups {
            return;
        }
        self.st.editor.begin(&self.st.cfg);
        self.st.editor.deadline = Some(Instant::now() + Duration::from_secs(15));
        self.set(|c| preset.apply(c, parts));
        // Even an identical preset can start a preview over an active rule.
        self.look();
        self.after(Tick::Restyle, 0);
        self.later(Tick::Blur, 120);
        self.st.color_fields();
        self.later(Tick::Preview, 250);
        self.dirty |= topic::VIEW;
    }
    pub fn preview_tick(&mut self) {
        let Some(due) = self.st.editor.deadline else { return };
        if Instant::now() >= due {
            self.cancel_design();
            self.st.editor.message = tr("Preview reverted").into();
        } else {
            self.after(Tick::Preview, 500);
        }
        self.dirty |= topic::VIEW;
    }
    pub fn design(&mut self, cmd: Command, monitor: isize) {
        use Command::*;
        if matches!(cmd, Cancel | Undo) {
            self.st.field = None;
        } else {
            self.set_field(None);
        }
        let scope = self.st.editor.scope;
        self.dirty |= topic::VIEW;
        self.st.editor.message.clear();
        if !matches!(cmd, Remove(_)) {
            self.st.editor.confirm_delete = None;
        }
        match cmd {
            Find(page, label, widget) => {
                self.st.drafts.remove(&Field::FindSetting);
                if page == Page::Look {
                    self.st.editor.tab = match label {
                        "Presets" | "Compare full presets" => crate::editor::Tab::Presets,
                        "Theme" | "Motion" | "Panel animation" | "Typeface" => crate::editor::Tab::Motion,
                        _ => crate::editor::Tab::Glass,
                    };
                    self.st.editor.scope = smooth_core::appearance::Scope::Taskbar;
                    if label == "Compare full presets" {
                        self.st.editor.compare.get_or_insert_with(default_pair);
                    }
                    self.st.editor.advanced = true;
                }
                if let Some(i) = widget {
                    self.st.editor.widget = Some(i);
                }
                let mut focus = match (page, label) {
                    (Page::Bar, "Keep space for the bar") if self.st.cfg.bar.hide != Hide::Never => "Hide by itself",
                    (Page::Bar, "Volume popup") if !self.st.cfg.bar.home_tile.popups_enabled() => "Home popups",
                    _ => label,
                };
                if page == Page::Look {
                    let f = self.st.finish(self.st.editor.scope, monitor);
                    let material = self.st.material(&f, monitor);
                    if label == "Wallpaper blur" && material != smooth_core::config::Glass::Wallpaper || label == "Background opacity" && material == smooth_core::config::Glass::Solid {
                        focus = "Material";
                    }
                }
                self.open(What::Settings(page), Some(monitor), None);
                self.st.editor.highlight = Some((page, focus));
                self.reveal = true;
                self.later(Tick::Found, 2200);
            }
            Display(id) => self.st.editor.display = Some(id),
            TestPresentation => {
                self.st.editor.begin(&self.st.cfg);
                self.st.editor.deadline = Some(Instant::now() + Duration::from_secs(15));
                self.set(|c| c.context.presentation = true);
                self.later(Tick::Preview, 250);
            }
            Widget(i) => {
                self.st.editor.widget = Some(i);
                self.open(What::Settings(Page::Widgets), Some(monitor), None);
            }
            Tab(tab) => {
                self.st.editor.tab = tab;
                self.open(What::Settings(Page::Look), Some(monitor), None);
            }
            Scope(target) => {
                self.st.editor.scope = target;
                self.st.editor.tab = crate::editor::Tab::Glass;
                self.open(What::Settings(Page::Look), Some(monitor), None);
            }
            Advanced => self.st.editor.advanced ^= true,
            Reset(scope) => self.set(|c| *c.look.surfaces.edit(scope) = Default::default()),
            Color(sw, value) => self.set(|c| sw.set(c, scope, &value)),
            ResetValue(k) => self.set(k.assign(&self.st, None)),
            Try(id, full) => {
                let parts = if full { smooth_core::preset::Parts::ALL } else { self.st.editor.parts };
                self.preview(&id.make(&self.st.cfg), parts);
            }
            Compare(pair) => self.st.editor.compare = pair,
            TryFull(choice) => {
                if let Some(preset) = choice.preset(&self.st.cfg) {
                    self.preview(&preset, smooth_core::preset::Parts::ALL);
                }
            }
            Custom(key) => {
                if let Some(p) = self.st.cfg.presets.get(&key).cloned() {
                    self.preview(&p, self.st.editor.parts);
                }
            }
            Parts(parts) => self.st.editor.parts = parts,
            Save => {
                let name: String = self.st.draft(Field::PresetName).trim().chars().filter(|c| !c.is_control()).take(44).collect();
                if name.is_empty() {
                    self.st.editor.message = tr("Name your preset").into();
                    return;
                }
                let mut key = name.clone();
                let mut n = 2;
                while self.st.cfg.presets.contains_key(&key) {
                    key = format!("{name} ({n})");
                    n += 1;
                }
                self.set(|c| {
                    c.presets.insert(key, Preset::capture(c));
                });
                self.st.drafts.insert(Field::PresetName, TextBox::default());
                self.st.editor.message = tr("Preset saved").into();
            }
            Remove(key) => {
                if self.st.editor.confirm_delete.take().as_ref() == Some(&key) {
                    if self.st.editor.compare.as_ref().is_some_and(|pair| pair.contains(&Choice::Saved(key.clone()))) {
                        self.st.editor.compare = Some(default_pair());
                    }
                    self.set(|c| {
                        c.presets.remove(&key);
                        c.context.shortcuts.remove(&key);
                        if c.context.light == key {
                            c.context.light.clear();
                        }
                        if c.context.dark == key {
                            c.context.dark.clear();
                        }
                    });
                } else {
                    self.st.editor.confirm_delete = Some(key);
                }
            }
            Export => crate::jobs::preset_dialog(&self.link, Some(Preset::capture(&self.st.cfg))),
            Import => crate::jobs::preset_dialog(&self.link, None),
            Apply => {
                self.cancel(Tick::Preview);
                self.st.editor.deadline = None;
                if let Some(b) = self.st.editor.baseline.take() {
                    self.st.editor.undo = std::mem::take(&mut self.st.editor.saved_history);
                    let changed = b != Snapshot::of(&self.st.cfg);
                    if changed {
                        if self.st.editor.undo.len() == 32 {
                            self.st.editor.undo.pop_front();
                        }
                        self.st.editor.undo.push_back(b);
                    }
                    self.look();
                    self.restyle();
                    self.wallpaper();
                    if changed {
                        self.unsaved.config = true;
                        self.save();
                    }
                }
            }
            Cancel => self.cancel_design(),
            Undo => {
                if let Some(b) = self.st.editor.undo.pop_back() {
                    self.restore_design(b);
                }
            }
            Retry => self.save(),
        }
        self.st.color_fields();
    }
}
impl From<Command> for Act {
    fn from(c: Command) -> Self {
        Act::Design(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn undo_and_cancel_restore_the_grouped_order_and_selection() {
        use Island::*;
        let mut c = Config::first_run();
        c.bar.resource_cluster = true;
        let before = c.clone();
        let mut editor = Editor::default();
        c.move_tile(Memory, Media);
        editor.record(&before, &c, false);
        let moved = c.clone();
        let preset = Preset::decode(&Preset::capture(&c).encode().unwrap()).unwrap();
        editor.undo.pop_back().unwrap().restore(&mut c);
        assert_eq!(c, before);
        editor.begin(&c);
        preset.apply(&mut c, Parts::ALL);
        assert_eq!(c.bar.arranged(true), moved.bar.arranged(true));
        c.bar.toggle_widget(Memory);
        assert_eq!(editor.for_disk(&c).bar, before.bar);
        editor.baseline.take().unwrap().restore(&mut c);
        assert_eq!(c, before);
    }

    #[test]
    fn autosave_excludes_preview_but_keeps_unrelated_changes() {
        let mut c = Config::default();
        let saved = c.clone();
        let mut e = Editor::default();
        e.begin(&c);
        BuiltIn::Midnight.make(&c).apply(&mut c, Parts::ALL);
        assert!(!e.save_bar_settings(&c.bar));
        c.general.name = "keep".into();
        c.home.media_source = "Spotify".into();
        let disk = e.for_disk(&c);
        assert_eq!((&disk.bar, &disk.look), (&saved.bar, &saved.look));
        assert_eq!(disk.general.name, "keep");
        assert_eq!(disk.home.media_source, "Spotify");
        assert_ne!(c.bar, disk.bar);
        e.baseline.take().unwrap().restore(&mut c);
        assert_eq!(c.home.media_source, "Spotify");
    }

    #[test]
    fn start_edits_survive_preview_cancel_and_bar_undo() {
        let mut c = Config::first_run();
        let mut editor = Editor::default();
        let original = c.clone();
        c.bar.start_pins = Some(smooth_core::start::Pins::from_taskbar(&["one".into(), "two".into()]));
        editor.record(&original, &c, false);
        assert!(!editor.can_undo());
        let before = Snapshot::of(&c);
        editor.begin(&c);
        BuiltIn::Studio.make(&c).apply(&mut c, Parts::ALL);
        c.bar.start_pins.as_mut().unwrap().create("one", Some("two"), "Công việc").unwrap();
        c.bar.start_targets.insert("two".into(), r"C:\Two.exe".into());
        let edited = c.clone();
        assert_eq!(editor.for_disk(&c).bar.start_pins, edited.bar.start_pins);
        editor.baseline.take().unwrap().restore(&mut c);
        before.restore(&mut c);
        assert_eq!(c.bar.start_pins, edited.bar.start_pins);
        assert_eq!(c.bar.start_targets, edited.bar.start_targets);
        assert_eq!(c.bar.pins, original.bar.pins);
    }

    #[test]
    fn preview_timeout_and_autosave_preserve_space_and_popup_choices() {
        for keep_space in [false, true] {
            let mut c = Config::default();
            c.bar.reserve_space = !keep_space;
            c.bar.home_tile.transient = smooth_core::config::Popups::Center;
            let mut e = Editor::default();
            e.begin(&c);
            BuiltIn::Midnight.make(&c).apply(&mut c, Parts::ALL);
            c.bar.reserve_space = keep_space;
            c.bar.home_tile.toggle_popups();
            c.bar.home_tile.volume_ms = 2250;
            assert!(e.save_bar_settings(&c.bar));
            let disk = e.for_disk(&c).into_owned();
            e.baseline.take().unwrap().restore(&mut c);
            assert_eq!(disk, c);
            assert_eq!(c.bar.reserve_space, keep_space);
            assert!(!c.bar.home_tile.popups_enabled());
            assert_eq!(c.bar.home_tile.volume_ms, 2250);
            c.bar.home_tile.toggle_popups();
            assert_eq!(c.bar.home_tile.transient, smooth_core::config::Popups::Center);
        }
    }
}
