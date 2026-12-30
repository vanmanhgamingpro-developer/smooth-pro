//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(Alignment { Center, Left, Right });
choice!(BarShape { Islands, Joined, Divided });
choice!(Priority { Normal, Keep, Fold, Overflow });
choice!(Vertical { Center, Top, Bottom });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(Detail { Rings, Logos, Numbers, Names });
choice!(LimitLayout { Bars, Rings, Tiles, Compact });
choice!(AvatarShape { Circle, Square });
choice!(OpenAiStyle { Normal, Gpt3, Gpt4, Gpt5, O1, Oss, Platform });
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity, Used }
);
choice!(GpuShows { Load, Memory, Temperature });
choice!(Gauge { Auto, Text, Ring, Chart, Combined });
choice!(Rate { Auto, Kilobytes, Megabits });
choice!(DayLabel { System, Short, Weekday, Iso, None });
choice!(StatusItem { Weather, Privacy, Keyboard, Language, Network, Volume, Battery, Bluetooth, Clock, Bell, Desktop });
choice!(BluetoothIcon { Auto, Mouse, Keyboard, Headphones, Speaker, Gamepad, Phone, Bluetooth });
choice!(WidgetAction { Panel, Settings, TaskManager });
choice!(GroupMode { Legacy, App, Profile, Window });
choice!(ClickAction { Cycle, Recent, List });
choice!(Indicator { Line, Dot, Highlight, Outline, Off });
choice!(HomeMode { Greeting, Icon, Activity, Hidden });
choice!(HomeIdle { Greeting, Date, Clock, Custom });
choice!(Popups { Tray, Center, Off });
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Lang { Auto, En, Pl, Vi });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Gpu,
    Disk,
    Network,
    Bluetooth,
    Ai,
    Github,
    ScreenTime,
    Media,
    Timer,
    Wallpaper,
    Tray,
}

impl Island {
    pub const RESOURCES: [Self; 6] = [Self::Cpu, Self::Memory, Self::Gpu, Self::Disk, Self::Network, Self::Ai];

    pub fn resource(self) -> bool {
        Self::RESOURCES.contains(&self)
    }

    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Gpu,
        Island::Disk,
        Island::Network,
        Island::Bluetooth,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Media,
        Island::Timer,
        Island::Tray,
    ];
    pub fn system(self) -> bool {
        matches!(self, Island::Tray | Island::Status)
    }
    /// The bar itself and the status controls are always present.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub context: crate::context::Rules,
    pub presets: BTreeMap<String, crate::preset::Preset>,
    pub look: Look,
    pub bar: Bar,
    pub tray: SystemTray,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
    /// Per-device overrides. Names from older files migrate when a unique device is found.
    pub bluetooth: BluetoothCfg,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BluetoothCfg {
    pub devices: BTreeMap<String, BluetoothOverride>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BluetoothOverride {
    pub icon: BluetoothIcon,
    pub label: String,
    pub pinned: bool,
}

impl Default for BluetoothOverride {
    fn default() -> Self {
        Self { icon: BluetoothIcon::Auto, label: String::new(), pinned: false }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub language: Lang,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    /// A user-enabled MSI startup shortcut may need to be restored after an upgrade.
    pub start_with_windows: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
    pub update_notifications: bool,
    /// Cache a verified MSI. Installing always needs a separate user action.
    pub download_updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    pub surfaces: crate::appearance::Surfaces,
    pub recent: Vec<String>,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    /// Zero follows the motion speed preset.
    pub panel_ms: u16,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub alignment: Alignment,
    /// Use the centre of Start and the app buttons as the anchor when there is room.
    pub center_apps: bool,
    pub spacing: u8,
    pub geometry: Geometry,
    pub widgets: Widgets,
    pub home_tile: HomeTile,
    pub grouping: Grouping,
    pub buttons: AppButtons,
    pub compact_widgets: bool,
    /// Show CPU, RAM, GPU, Disk, Network and AI usage together in one compact tile.
    pub resource_cluster: bool,
    /// The grouped layout has its own slot. The flat order still holds each metric's
    /// position and hidden_widgets records the user's selection in both modes.
    pub cluster: Option<Cluster>,
    pub lock_order: bool,
    /// Includes widgets switched off after arranging them, so they return to their slots.
    pub order: Vec<Island>,
    pub hidden_widgets: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    /// None follows the taskbar. An empty layout is an explicit choice.
    pub start_pins: Option<crate::start::Pins>,
    /// Executable paths let a returning shortcut recover its place after its id changes.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub start_targets: BTreeMap<String, String>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cluster {
    order: Vec<Island>,
    anchor: Option<Alignment>,
    locked: bool,
    hidden: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Geometry {
    pub shape: BarShape,
    pub stretch: bool,
    /// Make a joined bar background reach all four screen edges.
    pub edge_to_edge: bool,
    /// Remove the rounded ends from a joined bar background.
    pub square_corners: bool,
    pub wrap_widgets: bool,
    pub height: u8,
    pub margin: u8,
    pub padding: u8,
    pub icon_gap: u8,
    pub start_size: u8,
    pub vertical: Vertical,
    pub offset: i16,
    pub width: u8,
    pub locked: Vec<Island>,
    pub priority: BTreeMap<Island, Priority>,
    pub anchors: BTreeMap<Island, Alignment>,
    pub min_width: BTreeMap<Island, u16>,
    pub max_width: BTreeMap<Island, u16>,
}

impl Default for Geometry {
    fn default() -> Self {
        Self {
            shape: BarShape::Islands,
            stretch: false,
            edge_to_edge: false,
            square_corners: false,
            wrap_widgets: false,
            height: 40,
            margin: 8,
            padding: 5,
            icon_gap: 14,
            start_size: 26,
            vertical: Vertical::Center,
            offset: 0,
            width: 100,
            locked: vec![],
            priority: BTreeMap::new(),
            anchors: BTreeMap::new(),
            min_width: BTreeMap::new(),
            max_width: BTreeMap::new(),
        }
    }
}

fn anchor_rank(side: Alignment, pinned: bool) -> u8 {
    match (pinned, side) {
        (true, _) => 3,
        (_, Alignment::Left) => 0,
        (_, Alignment::Center) => 1,
        (_, Alignment::Right) => 2,
    }
}

impl Geometry {
    /// Stable within each side, with pinned Windows controls after the right-hand widgets.
    pub fn sort_by_anchor(&self, order: &mut [Island], alignment: Alignment, pin_tray: bool) {
        if self.anchors.is_empty() {
            return;
        }
        order.sort_by_key(|i| anchor_rank(self.anchors.get(i).copied().unwrap_or(alignment), pin_tray && i.system()));
    }

    pub fn repair(&mut self) {
        self.height = self.height.clamp(32, 72);
        self.margin = self.margin.min(40);
        self.padding = self.padding.min(24);
        self.icon_gap = self.icon_gap.clamp(2, 32);
        self.start_size = self.start_size.clamp(14, 40);
        self.offset = self.offset.clamp(-500, 500);
        self.width = self.width.clamp(35, 100);
        for w in self.min_width.values_mut().chain(self.max_width.values_mut()) {
            *w = (*w).min(600);
        }
        self.locked.sort_unstable();
        self.locked.dedup();
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Widgets {
    pub rate: Rate,
    pub adapter: String,
    pub up: String,
    pub down: String,
    pub stacked: bool,
    pub fixed_width: bool,
    pub average: u8,
    pub quiet_kb: u16,
    pub interval: u8,
    pub cpu: Gauge,
    pub gpu: GpuShows,
    pub graphics_card: String,
    pub memory: Gauge,
    pub cpu_threshold: u8,
    pub memory_threshold: u8,
    pub drive: String,
    pub drive_letter: bool,
    pub hide_absent: bool,
    pub low_space: u16,
    pub space_gb: bool,
    pub hide_ai: bool,
    pub reset_time: bool,
    pub cover: bool,
    pub progress: bool,
    pub transport: bool,
    pub remaining: bool,
    pub keep_timer: bool,
    pub keep_paused: bool,
    pub actions: BTreeMap<Island, WidgetAction>,
}
impl Default for Widgets {
    fn default() -> Self {
        Self {
            rate: Rate::Auto,
            adapter: String::new(),
            up: String::new(),
            down: String::new(),
            stacked: false,
            fixed_width: false,
            average: 1,
            quiet_kb: 0,
            interval: 2,
            cpu: Gauge::Auto,
            gpu: GpuShows::Load,
            graphics_card: String::new(),
            memory: Gauge::Auto,
            cpu_threshold: 80,
            memory_threshold: 80,
            drive: String::new(),
            drive_letter: false,
            hide_absent: false,
            low_space: 10,
            space_gb: false,
            hide_ai: false,
            reset_time: false,
            cover: true,
            progress: true,
            transport: true,
            remaining: false,
            keep_timer: false,
            keep_paused: true,
            actions: BTreeMap::new(),
        }
    }
}

/// Shell shortcuts are launch targets. Presentation choices are keyed by persistent group ids.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Grouping {
    pub chrome: GroupMode,
    pub edge: GroupMode,
    pub brave: GroupMode,
    pub separate_windows: bool,
    pub overrides: BTreeMap<String, GroupMode>,
    pub aliases: BTreeMap<String, String>,
    /// Persistent app or profile key to the user's local icon folder.
    pub folders: BTreeMap<String, String>,
    pub colors: BTreeMap<String, String>,
    pub links: BTreeMap<String, String>,
    pub order: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppButtons {
    pub badges: bool,
    pub counts: bool,
    pub click: ClickAction,
    pub minimize_active: bool,
    pub wheel: bool,
    pub middle_disabled: bool,
    pub middle_current: bool,
    pub indicator: Indicator,
    pub active_color: String,
    pub open_color: String,
    pub minimized_color: String,
    pub alert_color: String,
    pub indicator_width: u8,
    pub indicator_height: u8,
    pub hover_ms: u16,
    pub zoom: u8,
    pub reach: u16,
    pub indicator_gap: u8,
    pub previews: bool,
    pub thumbnail_size: u16,
}

impl Default for AppButtons {
    fn default() -> Self {
        Self {
            badges: true,
            counts: false,
            click: ClickAction::Cycle,
            minimize_active: true,
            wheel: false,
            middle_disabled: false,
            middle_current: false,
            indicator: Indicator::Line,
            active_color: String::new(),
            open_color: String::new(),
            minimized_color: String::new(),
            alert_color: String::new(),
            indicator_width: 16,
            indicator_height: 3,
            hover_ms: 450,
            zoom: 40,
            reach: 92,
            indicator_gap: 2,
            previews: true,
            thumbnail_size: 230,
        }
    }
}

/// Home stays in the saved order even when its button is absent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeTile {
    pub mode: HomeMode,
    pub previous: HomeMode,
    pub idle: HomeIdle,
    pub text: String,
    pub show_name: bool,
    pub panel_name: bool,
    pub transient: Popups,
    /// Restore the chosen location when Home popups are enabled again.
    pub previous_popup: Popups,
    pub volume_ms: u16,
    pub player: bool,
    pub paused: bool,
    pub timer: bool,
    pub events: bool,
    pub agents: bool,
}
impl Default for HomeTile {
    fn default() -> Self {
        Self {
            mode: HomeMode::Greeting,
            previous: HomeMode::Greeting,
            idle: HomeIdle::Greeting,
            text: String::new(),
            show_name: true,
            panel_name: true,
            transient: Popups::Tray,
            previous_popup: Popups::Tray,
            volume_ms: 1500,
            player: true,
            paused: true,
            timer: true,
            events: true,
            agents: true,
        }
    }
}
impl HomeTile {
    pub fn popups_enabled(&self) -> bool {
        self.transient != Popups::Off
    }
    pub fn toggle_popups(&mut self) {
        if self.popups_enabled() {
            self.previous_popup = self.transient;
            self.transient = Popups::Off;
        } else {
            self.transient = match self.previous_popup {
                Popups::Off => Popups::Tray,
                location => location,
            };
        }
    }
    pub fn select(&mut self, mode: HomeMode) {
        if self.mode != HomeMode::Hidden {
            self.previous = self.mode;
        }
        self.mode = mode;
    }
    pub fn toggle(&mut self) {
        self.select(if self.mode != HomeMode::Hidden {
            HomeMode::Hidden
        } else if self.previous == HomeMode::Hidden {
            HomeMode::Greeting
        } else {
            self.previous
        });
    }
}

impl Bar {
    pub const SPACING_MIN: u8 = 2;
    pub const SPACING_MAX: u8 = 20;

    pub fn height(&self) -> f32 {
        (self.geometry.height as f32).max(self.icon_size + 8.0).max(self.geometry.start_size as f32 + 6.0)
    }
    pub fn home_height(&self) -> f32 {
        self.height() + if self.geometry.shape == BarShape::Islands { 6.0 } else { 0.0 }
    }
    pub fn app_slot(&self) -> f32 {
        (self.icon_size.max(28.0) + self.geometry.icon_gap as f32).max(32.0)
    }
    pub fn start_slot(&self) -> f32 {
        self.app_slot().max(self.geometry.start_size as f32 + 6.0)
    }
    pub fn app_pad(&self) -> f32 {
        2.0 * self.geometry.padding as f32 + self.start_slot()
    }
    // Memory is the existing surface used to draw the grouped tile. Resolve it
    // before touching the user's separate RAM slot or its individual switch.
    pub fn is_cluster(&self, i: Island) -> bool {
        self.resource_cluster && i == Island::Memory
    }

    fn first_resource(&self) -> Island {
        self.order.iter().copied().find(|&i| self.resource_shows(i)).or_else(|| self.order.iter().copied().find(|i| i.resource())).unwrap_or(Island::Memory)
    }

    fn active_order(&self) -> Vec<Island> {
        let mut order = self.order.clone();
        Self::ensure_tray(&mut order);
        if !self.resource_cluster {
            return order;
        }
        let first = self.first_resource();
        order.retain(|&i| !i.resource() || i == first);
        if let Some(slot) = order.iter_mut().find(|i| i.resource()) {
            *slot = Island::Memory;
        } else {
            Self::insert_widget(&mut order, Island::Memory);
        }
        let Some(cluster) = &self.cluster else { return order };
        let mut grouped = Vec::with_capacity(order.len());
        for &i in &cluster.order {
            if order.contains(&i) && !grouped.contains(&i) {
                grouped.push(i);
            }
        }
        // Newly enabled widgets may have no grouped slot yet.
        for i in order {
            if !grouped.contains(&i) {
                Self::insert_widget(&mut grouped, i);
            }
        }
        grouped
    }

    fn edit_cluster(&mut self) -> &mut Cluster {
        if self.cluster.is_none() {
            self.cluster =
                Some(Cluster { order: self.active_order(), anchor: self.geometry.anchors.get(&self.first_resource()).copied(), locked: self.geometry.locked.contains(&Island::Memory), hidden: false });
        }
        self.cluster.as_mut().unwrap()
    }

    pub fn locked(&self, i: Island) -> bool {
        if self.is_cluster(i) {
            if let Some(cluster) = &self.cluster {
                return cluster.locked;
            }
        }
        self.geometry.locked.contains(&i)
    }

    pub fn toggle_lock(&mut self, i: Island) {
        if self.is_cluster(i) {
            self.edit_cluster().locked ^= true;
        } else if self.locked(i) {
            self.geometry.locked.retain(|&v| v != i);
        } else {
            self.geometry.locked.push(i);
        }
    }

    pub fn anchor(&self, i: Island) -> Option<Alignment> {
        if self.is_cluster(i) {
            return self.cluster.as_ref().map_or_else(|| self.geometry.anchors.get(&self.first_resource()).copied(), |c| c.anchor);
        }
        self.geometry.anchors.get(&i).copied()
    }

    pub fn set_anchor(&mut self, i: Island, side: Option<Alignment>) {
        if self.is_cluster(i) {
            self.edit_cluster().anchor = side;
        } else if let Some(side) = side {
            self.geometry.anchors.insert(i, side);
        } else {
            self.geometry.anchors.remove(&i);
        }
    }

    pub fn reset_anchors(&mut self) {
        self.geometry.anchors.clear();
        if let Some(cluster) = &mut self.cluster {
            cluster.anchor = None;
        }
    }

    pub fn has_anchors(&self) -> bool {
        !self.geometry.anchors.is_empty() || self.resource_cluster && self.anchor(Island::Memory).is_some()
    }

    pub fn sort_by_anchor(&self, order: &mut [Island], alignment: Alignment, pin_tray: bool) {
        if !self.resource_cluster {
            self.geometry.sort_by_anchor(order, alignment, pin_tray);
        } else if self.has_anchors() {
            order.sort_by_key(|&i| anchor_rank(self.anchor(i).unwrap_or(alignment), pin_tray && i.system()));
        }
    }

    pub fn shows(&self, i: Island) -> bool {
        self.shows_on(i, None)
    }

    pub fn cluster_hidden(&self) -> bool {
        self.resource_cluster && self.cluster.as_ref().is_some_and(|c| c.hidden)
    }

    pub fn shows_on(&self, i: Island, display: Option<&crate::context::Display>) -> bool {
        if self.is_cluster(i) {
            return Island::RESOURCES.into_iter().any(|m| self.metric_on(m, display));
        }
        if self.resource_cluster && i.resource() {
            return self.metric_on(i, display);
        }
        display.and_then(|d| d.enabled.get(&i)).copied().unwrap_or_else(|| i == Island::Tray || self.selected(i))
    }

    fn selected(&self, i: Island) -> bool {
        self.order.contains(&i) && !self.hidden_widgets.contains(&i)
    }

    /// Member switches remain editable even while the entire tile is hidden.
    pub fn resource_shows(&self, i: Island) -> bool {
        i.resource() && self.selected(i)
    }

    pub fn metric_on(&self, i: Island, display: Option<&crate::context::Display>) -> bool {
        !self.cluster_hidden() && display.and_then(|d| d.enabled.get(&i)).copied().unwrap_or_else(|| self.resource_shows(i))
    }

    fn insert_widget(order: &mut Vec<Island>, i: Island) {
        let at = order.iter().rposition(|w| !w.system()).map_or(0, |p| p + 1);
        order.insert(at, i);
    }

    fn toggle_selection(&mut self, i: Island) {
        if self.selected(i) {
            self.hidden_widgets.push(i);
        } else if self.order.contains(&i) {
            self.hidden_widgets.retain(|w| *w != i);
        } else {
            Self::insert_widget(&mut self.order, i);
        }
    }

    pub fn toggle_resource(&mut self, i: Island) {
        if i.resource() {
            if self.resource_cluster {
                self.edit_cluster();
            }
            self.toggle_selection(i);
        }
    }

    pub fn toggle_widget(&mut self, i: Island) {
        if i.fixed() || i.system() {
            return;
        }
        if self.is_cluster(i) {
            self.edit_cluster().hidden ^= true;
        } else if i.resource() {
            self.toggle_resource(i);
        } else {
            self.toggle_selection(i);
        }
    }

    pub fn arranged(&self, pin_tray: bool) -> Vec<Island> {
        self.arranged_on(pin_tray, None)
    }

    /// Apply per-screen overrides to the members before deciding whether to
    /// create the grouped tile. The same sequence feeds the bar and its preview.
    pub fn arranged_on(&self, pin_tray: bool, display: Option<&crate::context::Display>) -> Vec<Island> {
        let mut order = self.active_order();
        if let Some(display) = display {
            for (&i, &enabled) in &display.enabled {
                if enabled && !order.contains(&i) && !(self.resource_cluster && i.resource()) {
                    Self::insert_widget(&mut order, i);
                }
            }
        }
        order.retain(|&i| self.shows_on(i, display));
        if pin_tray {
            order.retain(|i| !i.system());
            order.extend([Island::Tray, Island::Status].into_iter().filter(|&i| self.shows_on(i, display)));
        }
        order
    }

    /// Move by identity, even if a smaller monitor has omitted some widgets.
    pub fn move_to(&mut self, item: Island, target: Island) {
        self.move_on(item, target, false, self.alignment);
    }

    pub fn move_on(&mut self, item: Island, target: Island, pinned: bool, alignment: Alignment) {
        let Some(destination) = self.move_slot(item, target, pinned, alignment) else { return };
        let side = self.anchor(destination);
        if self.anchor(item).unwrap_or(alignment) != side.unwrap_or(alignment) {
            self.set_anchor(item, side);
        }
    }

    /// Return the tile whose slot was actually reached, which can be past a locked target.
    fn move_slot(&mut self, item: Island, target: Island, pin_tray: bool, alignment: Alignment) -> Option<Island> {
        if item == target || self.locked(item) || pin_tray && (item.system() || target.system()) {
            return None;
        }
        let mut order = self.active_order();
        self.sort_by_anchor(&mut order, alignment, pin_tray);
        let index = |i| order.iter().position(|o| *o == i);
        let (from, to) = (index(item)?, index(target)?);
        // A locked tile stays in its slot. Moving across it swaps the nearest
        // movable slots, in either direction, including moves via the keyboard.
        let slots: Vec<_> = order.iter().enumerate().filter_map(|(n, &i)| (!self.locked(i) && !(pin_tray && i.system())).then_some(n)).collect();
        let start = slots.iter().position(|&n| n == from)?;
        let end = if from < to { slots.iter().position(|&n| n >= to) } else { slots.iter().rposition(|&n| n <= to) }?;
        let destination = order[slots[end]];
        if start < end {
            for i in start..end {
                order.swap(slots[i], slots[i + 1]);
            }
        } else {
            for i in (end..start).rev() {
                order.swap(slots[i], slots[i + 1]);
            }
        }
        if self.resource_cluster {
            self.edit_cluster().order = order;
        } else {
            self.order = order;
        }
        Some(destination)
    }

    /// Restore relative positions without changing which widgets the user enabled.
    pub fn reset_order(&mut self) {
        use Island::*;
        let default = if self.geometry.anchors.is_empty() {
            [Disk, Network, Bluetooth, Memory, Cpu, Gpu, Github, ScreenTime, Wallpaper, Media, Timer, Pill, Apps, Ai, Tray, Status]
        } else {
            [Pill, Apps, Cpu, Memory, Gpu, Disk, Network, Bluetooth, Ai, Media, Github, ScreenTime, Wallpaper, Timer, Tray, Status]
        };
        let rank = |i: &Island| default.iter().position(|d| d == i);
        if self.resource_cluster {
            let mut order = self.active_order();
            order.sort_by_key(rank);
            self.edit_cluster().order = order;
        } else {
            self.order.sort_by_key(rank);
        }
    }

    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            Self::ensure_tray(&mut self.order);
        }
    }
    fn ensure_tray(order: &mut Vec<Island>) {
        if !order.contains(&Island::Tray) {
            let at = order.iter().position(|i| *i == Island::Status).unwrap_or(0);
            order.insert(at, Island::Tray);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SystemTray {
    pub icon_size: u8,
    pub icon_gap: u8,
    pub rows: u8,
    pub arrow_last: bool,
    pub attention: Vec<String>,
    pub attention_seconds: u8,
    pub max_pins: u8,
    pub volume_step: u8,
    pub corner: u8,
    pub date: DayLabel,
    pub second_zone: bool,
    pub utc_offset: i8,
    pub buttons: Vec<StatusItem>,
    pub align_right: bool,
    pub chevron: bool,
    pub columns: usize,
    /// Saved order in the overflow, including apps which are temporarily closed.
    pub order: Vec<String>,
    pub language: bool,
    pub touch_keyboard: bool,
    pub network: bool,
    pub volume: bool,
    pub battery: bool,
    pub battery_percent: bool,
    /// Show battery levels reported by connected Bluetooth devices.
    pub bluetooth: bool,
    pub privacy: bool,
    pub clock: bool,
    pub two_rows: bool,
    pub seconds: bool,
    pub bell: bool,
    pub show_desktop: bool,
}

impl SystemTray {
    pub fn cell(&self) -> f32 {
        (self.icon_size + self.icon_gap).max(24) as f32
    }
}
impl Default for SystemTray {
    fn default() -> Self {
        Self {
            icon_size: 16,
            icon_gap: 16,
            rows: 6,
            arrow_last: false,
            attention: vec![],
            attention_seconds: 15,
            max_pins: 0,
            volume_step: 2,
            corner: 8,
            date: DayLabel::System,
            second_zone: false,
            utc_offset: 0,
            buttons: StatusItem::ALL.to_vec(),
            align_right: false,
            chevron: true,
            columns: 5,
            order: vec![],
            language: true,
            touch_keyboard: false,
            network: true,
            volume: true,
            battery: true,
            battery_percent: true,
            bluetooth: false,
            privacy: true,
            clock: true,
            two_rows: true,
            seconds: false,
            bell: true,
            show_desktop: true,
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    /// Empty follows the Windows media session. Session numbers are temporary.
    pub media_source: String,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
    /// Maximum number of unpinned text and file entries. Images have a separate allowance.
    pub remember: usize,
    /// Zero keeps entries until the history fills up.
    pub forget_days: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    pub codex: bool,
    /// Allow the signed-in Antigravity CLI to request quota updates.
    pub antigravity: bool,
    /// Empty picks the most constrained group. The panel always shows every group.
    pub antigravity_group: String,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub layout: LimitLayout,
    pub avatar: AvatarShape,
    pub openai: OpenAiStyle,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: Lang::Auto,
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            start_with_windows: false,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: true,
            update_notifications: true,
            download_updates: false,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            surfaces: Default::default(),
            recent: vec![],
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            panel_ms: 0,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            alignment: Alignment::Center,
            center_apps: false,
            spacing: 8,
            geometry: Geometry::default(),
            widgets: Default::default(),
            home_tile: HomeTile::default(),
            grouping: Grouping::default(),
            buttons: AppButtons::default(),
            compact_widgets: false,
            resource_cluster: false,
            cluster: None,
            lock_order: false,
            order: vec![Disk, Memory, Cpu, Pill, Apps, Ai, Status],
            hidden_widgets: vec![],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            start_targets: BTreeMap::new(),
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, media_source: String::new(), timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true, remember: crate::stash::Stash::OTHERS, forget_days: 0 }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self {
            t3: true,
            codex: true,
            antigravity: false,
            antigravity_group: String::new(),
            sources: vec![],
            number: Number::Fullest,
            count: Count::Left,
            detail: Detail::Rings,
            layout: LimitLayout::Bars,
            avatar: AvatarShape::Circle,
            openai: OpenAiStyle::Normal,
            warn: true,
            accounts: BTreeMap::new(),
        }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// Seed a new profile once. The section defaults also fill missing keys in older
    /// config files, so changing them would rearrange existing taskbars on upgrade.
    pub fn first_run() -> Self {
        use Island::*;
        let mut cfg = Self::default();
        let bar = &mut cfg.bar;
        bar.alignment = Alignment::Left;
        bar.home_tile.select(HomeMode::Icon);
        bar.floating_panels = true;
        bar.spacing = Bar::SPACING_MIN;
        bar.geometry.height = 35;
        bar.geometry.margin = 6;
        bar.geometry.padding = 10;
        bar.geometry.icon_gap = 12;
        bar.geometry.start_size = 27;
        bar.order = vec![Pill, Apps, Cpu, Memory, Disk, Network, Ai, Media, Tray, Status];
        bar.hidden_widgets = vec![Disk];
        for tile in [Cpu, Memory, Disk, Network, Ai, Media] {
            bar.geometry.anchors.insert(tile, Alignment::Right);
        }
        bar.geometry.priority.insert(Media, Priority::Fold);
        bar.widgets.cpu = Gauge::Ring;
        bar.widgets.memory = Gauge::Ring;
        bar.widgets.remaining = true;
        bar.widgets.hide_ai = true;
        bar.grouping.chrome = GroupMode::Profile;
        bar.grouping.edge = GroupMode::Profile;
        bar.grouping.brave = GroupMode::Profile;
        cfg.ai.detail = Detail::Logos;
        cfg.tray.align_right = true;
        cfg.tray.bluetooth = true;
        cfg.tray.buttons.sort_by_key(|button| *button != StatusItem::Bluetooth);
        cfg.context.battery_calm = true;
        cfg
    }

    pub fn shows_bluetooth_batteries(&self) -> bool {
        self.tray.bluetooth || self.bar.shows(Island::Bluetooth)
    }

    /// Dropping across the gap joins the destination group. Changing only the
    /// saved order would leave the tile on its original side of the taskbar.
    pub fn move_tile(&mut self, item: Island, target: Island) {
        self.move_tile_on(item, target, self.tray.align_right, self.bar.alignment);
    }

    pub fn move_tile_on(&mut self, item: Island, target: Island, pinned: bool, alignment: Alignment) {
        self.bar.move_on(item, target, pinned, alignment);
    }

    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Validate smaller subtrees when a single nested setting is broken.
            fn recover<T: for<'a> Deserialize<'a>>(root: &mut toml::Value, path: &mut Vec<String>, source: &toml::Table) {
                for (key, value) in source {
                    let destination = path.iter().fold(&mut *root, |v, k| v.get_mut(k).unwrap());
                    destination.as_table_mut().unwrap().insert(key.clone(), value.clone());
                    if root.clone().try_into::<T>().is_ok() {
                        continue;
                    }
                    let destination = path.iter().fold(&mut *root, |v, k| v.get_mut(k).unwrap()).as_table_mut().unwrap();
                    destination.remove(key);
                    if let Some(children) = value.as_table().filter(|_| path.len() < 8) {
                        destination.insert(key.clone(), toml::Value::Table(toml::Table::new()));
                        if root.clone().try_into::<T>().is_ok() {
                            path.push(key.clone());
                            recover::<T>(root, path, children);
                            path.pop();
                        } else {
                            path.iter().fold(&mut *root, |v, k| v.get_mut(k).unwrap()).as_table_mut().unwrap().remove(key);
                        }
                    }
                }
            }
            let mut good = toml::Value::Table(toml::Table::new());
            if let Some(table) = v.as_table() {
                recover::<T>(&mut good, &mut Vec::new(), table);
            }
            good.try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            context: section(&t, "context"),
            presets: section(&t, "presets"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            tray: section(&t, "tray"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
            bluetooth: section(&t, "bluetooth"),
        };
        c.repair();
        // 0.5.0 pinned the tray by default, overriding its (often first) saved position.
        // Centre that same visible sequence as a unit on the first load of an older bar.
        if c.tray.align_right && t.get("bar").is_some_and(|b| b.get("order").is_some() && b.get("alignment").is_none()) {
            c.bar.order.retain(|i| !i.system());
            c.bar.order.extend([Island::Tray, Island::Status]);
            c.tray.align_right = false;
        }
        c
    }
    pub fn repair(&mut self) {
        if let Some(pins) = &mut self.bar.start_pins {
            pins.repair();
            self.bar.start_targets.retain(|id, target| !target.is_empty() && pins.contains(id));
        } else {
            self.bar.start_targets.clear();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        seen.clear();
        self.bar.hidden_widgets.retain(|i| !i.fixed() && !i.system() && self.bar.order.contains(i) && seen.insert(*i));
        self.bar.geometry.repair();
        if !matches!(self.feeds.remember, 50 | 150 | 500) {
            self.feeds.remember = crate::stash::Stash::OTHERS;
        }
        if !matches!(self.feeds.forget_days, 0 | 1 | 7 | 30) {
            self.feeds.forget_days = 0;
        }
        self.bar.home_tile.volume_ms = self.bar.home_tile.volume_ms.clamp(500, 8000);
        self.look.panel_ms = self.look.panel_ms.min(800);
        self.context.repair();
        // A widget enabled on just one display needs a persistent, movable slot
        // without becoming visible on the other displays.
        for display in self.context.screens.values() {
            for (&i, &on) in &display.enabled {
                if on && !i.system() && !self.bar.order.contains(&i) {
                    Bar::insert_widget(&mut self.bar.order, i);
                    self.bar.hidden_widgets.push(i);
                }
            }
        }
        let w = &mut self.bar.widgets;
        w.interval = w.interval.clamp(1, 10);
        w.average = w.average.clamp(1, 15);
        w.quiet_kb = w.quiet_kb.min(1024);
        w.cpu_threshold = w.cpu_threshold.clamp(10, 100);
        w.memory_threshold = w.memory_threshold.clamp(10, 100);
        w.low_space = w.low_space.min(if w.space_gb { 500 } else { 100 });
        w.drive = w.drive.chars().filter(char::is_ascii_alphabetic).take(1).collect::<String>().to_ascii_uppercase();
        let buttons = &mut self.bar.buttons;
        buttons.indicator_width = buttons.indicator_width.clamp(4, 28);
        buttons.indicator_height = buttons.indicator_height.clamp(1, 6);
        buttons.hover_ms = buttons.hover_ms.clamp(80, 1500);
        buttons.zoom = buttons.zoom.clamp(5, 90);
        buttons.reach = buttons.reach.clamp(30, 200);
        buttons.indicator_gap = buttons.indicator_gap.min(10);
        buttons.thumbnail_size = buttons.thumbnail_size.clamp(144, 320);
        self.bar.grouping.folders.retain(|key, name| !name.trim().is_empty() && !key.starts_with("window:") && !key.starts_with("unknown:"));
        self.bar.grouping.order.retain(|id| !id.is_empty() && !id.starts_with("window:"));
        self.bar.spacing = self.bar.spacing.clamp(Bar::SPACING_MIN, Bar::SPACING_MAX);
        self.tray.columns = self.tray.columns.clamp(3, 8);
        let tray = &mut self.tray;
        tray.attention_seconds = tray.attention_seconds.clamp(3, 60);
        tray.attention.retain(|key| !key.is_empty() && !self.bar.tray_pins.contains(key));
        tray.attention.sort_unstable();
        tray.attention.dedup();
        tray.max_pins = tray.max_pins.min(24);
        tray.icon_size = tray.icon_size.clamp(12, 28);
        tray.icon_gap = tray.icon_gap.clamp(4, 22);
        tray.rows = tray.rows.clamp(1, 12);
        tray.volume_step = tray.volume_step.clamp(1, 10);
        tray.corner = tray.corner.clamp(3, 24);
        tray.utc_offset = tray.utc_offset.clamp(-12, 14);
        let mut buttons = vec![];
        for &button in tray.buttons.iter().chain(StatusItem::ALL) {
            if !buttons.contains(&button) {
                buttons.push(button);
            }
        }
        tray.buttons = buttons;
        for list in [&mut self.bar.tray_pins, &mut self.tray.order] {
            let mut seen = std::collections::HashSet::new();
            list.retain(|key| !key.is_empty() && seen.insert(key.clone()));
        }
        if !self.bar.tray_pins.is_empty() {
            Bar::ensure_tray(&mut self.bar.order);
        }
        self.look.surfaces.repair();
        self.look.recent.retain(|h| Color::parse(h).is_some());
        self.look.recent.truncate(8);
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
        self.bluetooth.devices.retain(|key, value| {
            let keep = !key.trim().is_empty();
            value.label = value.label.chars().filter(|c| !c.is_control()).take(40).collect();
            keep
        });
    }
    pub fn load(path: &Path) -> Config {
        if matches!(path.try_exists(), Ok(false)) {
            return Self::first_run();
        }
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        // Make a one-time rollback copy before replacing a pre-0.6 configuration.
        if path.file_name() == Some(std::ffi::OsStr::new("config.toml")) && path.exists() {
            let backup = path.with_file_name("backups").join("config-before-0.6.toml");
            if !backup.exists() {
                let original = std::fs::read(path)?;
                let legacy = std::str::from_utf8(&original)
                    .ok()
                    .and_then(|v| v.trim_start_matches('\u{feff}').parse::<toml::Table>().ok())
                    .is_some_and(|t| t.get("bar").is_some_and(|b| b.get("home_tile").is_none()));
                if legacy {
                    crate::store::write_atomic(&backup, &original)?;
                }
            }
        }
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_clipboard_settings_keep_history_until_a_limit_is_chosen() {
        let mut c = Config::parse("[feeds]\nclipboard = false");
        assert!(!c.feeds.clipboard);
        assert_eq!((c.feeds.remember, c.feeds.forget_days), (150, 0));
        c.feeds.remember = 500;
        c.feeds.forget_days = 7;
        assert_eq!(Config::parse(&toml::to_string(&c).unwrap()).feeds, c.feeds);
        let bad = Config::parse("[feeds]\nremember = 0\nforget_days = 4");
        assert_eq!((bad.feeds.remember, bad.feeds.forget_days), (150, 0));
    }

    #[test]
    fn only_a_missing_config_gets_the_first_run_layout() {
        use Island::*;
        let path = std::env::temp_dir().join(format!("smooth-first-run-{}.toml", std::process::id()));
        let mut cfg = Config::load(&path);
        assert!(cfg.general.replace_taskbar && cfg.bar.reserve_space && cfg.bar.hide == Hide::Never);
        assert!(!cfg.general.welcomed && !cfg.general.start_with_windows && !cfg.ai.antigravity);
        assert_eq!(cfg.bar.home_tile.mode, HomeMode::Icon);
        assert_eq!(cfg.bar.arranged(cfg.tray.align_right), [Pill, Apps, Cpu, Memory, Network, Ai, Media, Tray, Status]);
        assert!(cfg.bar.floating_panels && cfg.tray.align_right);
        assert!(cfg.tray.bluetooth && !cfg.bar.shows(Bluetooth));
        assert!(cfg.bar.widgets.hide_ai && cfg.ai.detail == Detail::Logos);
        cfg.save(&path).unwrap();
        assert_eq!(Config::load(&path), cfg);

        // A user can customise the bar before finishing the welcome screens.
        cfg.bar.reserve_space = false;
        cfg.bar.geometry.anchors.clear();
        cfg.bar.toggle_widget(Disk);
        cfg.bar.toggle_widget(Network);
        cfg.tray.bluetooth = false;
        cfg.save(&path).unwrap();
        assert_eq!(Config::load(&path), cfg);

        std::fs::write(&path, "[bar]\nspacing = 12\nreserve_space = false").unwrap();
        let old = Config::load(&path);
        std::fs::remove_file(path).unwrap();
        assert_eq!(old.bar.spacing, 12);
        assert!(!old.bar.reserve_space && !old.bar.floating_panels);
        assert!(old.bar.shows(Disk) && !old.bar.shows(Network));
        assert_eq!(old.bar.home_tile.mode, HomeMode::Greeting);
    }

    #[test]
    fn moving_between_sides_persists_the_destination_and_respects_locked_slots() {
        use Island::*;
        let mut c = Config::first_run();
        let initial = c.clone();
        c.move_tile(Cpu, Apps);
        assert_eq!(c.bar.order[..3], [Pill, Cpu, Apps]);
        assert!(!c.bar.geometry.anchors.contains_key(&Cpu));
        let mut c = Config::parse(&toml::to_string(&c).unwrap());
        c.move_tile(Cpu, Memory);
        assert_eq!(c.bar.order[..4], [Pill, Apps, Memory, Cpu]);
        assert_eq!(c.bar.geometry.anchors[&Cpu], Alignment::Right);
        c.bar.reset_order();
        assert_eq!(c, initial);

        c.bar.geometry.locked = vec![Pill, Media];
        let locked = c.clone();
        for (from, to) in [(Pill, Apps), (Cpu, Pill), (Apps, Media), (Cpu, Status), (Tray, Apps), (Cpu, Timer), (Bluetooth, Apps)] {
            c.move_tile(from, to);
            assert_eq!(c, locked);
        }
    }

    #[test]
    fn moving_over_a_locked_tile_works_in_both_directions() {
        use Island::*;
        let mut c = Config::default();
        c.bar.order = vec![Pill, Apps, Disk, Network, Cpu, Tray, Status];
        c.bar.geometry.locked = vec![Network];
        c.bar.move_to(Cpu, Network);
        assert_eq!(c.bar.order, [Pill, Apps, Cpu, Network, Disk, Tray, Status]);
        c.bar.move_to(Cpu, Network);
        assert_eq!(c.bar.order, [Pill, Apps, Disk, Network, Cpu, Tray, Status]);
        c.bar.move_to(Disk, Cpu);
        c.bar.home_tile.select(HomeMode::Hidden);
        c.bar.grouping.folders.insert("Code".into(), "Dev".into());
        c.bar.geometry.wrap_widgets = true;
        c.repair();
        let restored = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(restored, c);
        assert_eq!(restored.bar.order, [Pill, Apps, Cpu, Network, Disk, Tray, Status]);
    }
    #[test]
    fn bad_nested_values_are_repaired_in_isolation() {
        let cfg = Config::parse(
            r#"
        [bar.home_tile]
        mode="hidden"
        show_name="oops"
        [bar.widgets]
        cpu="chart"
        average=true
        [look.surfaces.taskbar]
        opacity=56
        color=77
        "#,
        );
        assert_eq!(cfg.bar.home_tile.mode, HomeMode::Hidden);
        assert_eq!(cfg.bar.widgets.cpu, Gauge::Chart);
        assert_eq!(cfg.bar.widgets.average, 1);
        assert_eq!(cfg.look.surfaces.taskbar.opacity, Some(56));
    }

    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn updates_respect_an_existing_opt_out_and_default_to_notifications_only() {
        let defaults = Config::default().general;
        assert!(defaults.updates && defaults.update_notifications && !defaults.download_updates);
        let mut old = Config::parse("[general]\nupdates = false");
        assert!(!old.general.updates && old.general.update_notifications && !old.general.download_updates);
        old.general.download_updates = true;
        old.general.update_notifications = false;
        assert_eq!(Config::parse(&toml::to_string_pretty(&old).unwrap()).general, old.general);
    }

    #[test]
    fn startup_and_work_area_preferences_round_trip_across_versions() {
        let mut c = Config::parse("[general]\nreplace_taskbar=true\n[bar]\nhide='never'\nreserve_space=false");
        assert!(!c.general.start_with_windows);
        assert!(!c.bar.reserve_space);
        for on in [true, false] {
            c.general.start_with_windows = on;
            c.bar.reserve_space = on;
            c.repair();
            let restored = Config::parse(&toml::to_string_pretty(&c).unwrap());
            assert_eq!(restored.general.start_with_windows, on);
            assert_eq!(restored.bar.reserve_space, on);
            assert_eq!(restored.bar.hide, Hide::Never);
        }
    }

    #[test]
    fn preferred_player_is_automatic_on_upgrade_and_survives_a_restart() {
        let mut cfg = Config::parse("[home]\nmedia = false");
        assert!(!cfg.home.media);
        assert!(cfg.home.media_source.is_empty());
        for app in ["Spotify", "Microsoft.MicrosoftEdge_8wekyb3d8bbwe!MicrosoftEdge", ""] {
            cfg.home.media_source = app.to_owned();
            let restored = Config::parse(&toml::to_string_pretty(&cfg).unwrap());
            assert_eq!(restored.home.media_source, app);
            assert!(!restored.home.media);
        }
    }

    #[test]
    fn home_popup_switch_keeps_its_location_and_reads_existing_settings() {
        let mut cfg = Config::parse("[bar.home_tile]\nmode='hidden'\ntransient='off'");
        assert!(!cfg.bar.home_tile.popups_enabled());
        cfg.bar.home_tile.toggle_popups();
        assert_eq!(cfg.bar.home_tile.transient, Popups::Tray);
        cfg.bar.home_tile.transient = Popups::Center;
        cfg.bar.home_tile.toggle_popups();
        let mut read = Config::parse(&toml::to_string(&cfg).unwrap());
        read.bar.home_tile.select(HomeMode::Icon);
        assert!(!read.bar.home_tile.popups_enabled());
        read.bar.home_tile.toggle_popups();
        assert_eq!(read.bar.home_tile.transient, Popups::Center);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn every_resource_selection_survives_moving_hiding_and_reloading() {
        use Island::*;
        let resources = [Cpu, Memory, Disk, Network, Ai];
        let mut counts = [0; 3];
        for selected in 1..32 {
            let mut cfg = Config::first_run();
            cfg.bar.hidden_widgets = resources.iter().enumerate().filter_map(|(n, &i)| (selected & (1 << n) == 0).then_some(i)).collect();
            let individual = cfg.bar.arranged(true);
            let movable: Vec<_> = individual.iter().copied().filter(|i| resources.contains(i) || *i == Media).collect();
            for pair in movable.windows(2) {
                for (from, to) in [(pair[0], pair[1]), (pair[1], pair[0])] {
                    let mut moved = cfg.clone();
                    moved.move_tile(from, to);
                    moved.repair();
                    let mut expected = individual.clone();
                    let at = expected.iter().position(|&i| i == pair[0]).unwrap();
                    expected.swap(at, at + 1);
                    assert_eq!(moved.bar.arranged(true), expected);
                    counts[0] += 1;
                }
            }
            cfg.bar.resource_cluster = true;
            for (from, to) in [(Memory, Media), (Media, Memory)] {
                let mut moved = cfg.clone();
                moved.move_tile(from, to);
                moved.repair();
                let mut read = Config::parse(&toml::to_string(&moved).unwrap());
                assert_eq!(read.bar.arranged(true), [Pill, Apps, Media, Memory, Tray, Status], "selection {selected}, {from:?} to {to:?}");
                read.bar.resource_cluster = false;
                assert_eq!(read.bar.arranged(true), individual);
                counts[1] += 1;
            }
            let chosen = resources.map(|i| cfg.bar.resource_shows(i));
            cfg.bar.toggle_widget(Memory);
            cfg.repair();
            assert_eq!(cfg.bar.arranged(true), [Pill, Apps, Media, Tray, Status]);
            let mut read = Config::parse(&toml::to_string(&cfg).unwrap());
            read.bar.toggle_widget(Memory);
            read.repair();
            assert_eq!(resources.map(|i| read.bar.resource_shows(i)), chosen);
            counts[2] += 1;
        }
        assert_eq!(counts, [160, 62, 31]);
    }

    #[test]
    fn cluster_without_a_ram_entry_moves_and_locks_as_one_tile() {
        use Island::*;
        let mut cfg = Config::parse("[bar]\nresource_cluster = true\norder = ['pill', 'apps', 'cpu', 'media', 'status']");
        assert_eq!(cfg.bar.arranged(false), [Pill, Apps, Memory, Media, Tray, Status]);
        cfg.move_tile(Memory, Media);
        assert_eq!(cfg.bar.arranged(false), [Pill, Apps, Media, Memory, Tray, Status]);
        cfg.bar.toggle_resource(Cpu);
        assert!(!cfg.bar.shows(Memory));
        cfg.bar.toggle_resource(Ai);
        assert_eq!(cfg.bar.arranged(false), [Pill, Apps, Media, Memory, Tray, Status]);
        assert!(!cfg.bar.resource_shows(Memory));
        cfg.bar.toggle_lock(Memory);
        let locked = cfg.clone();
        cfg.move_tile(Memory, Apps);
        assert_eq!(cfg, locked);
        cfg.bar.resource_cluster = false;
        assert!(!cfg.bar.locked(Memory));
    }

    #[test]
    fn cluster_uses_the_first_selected_anchor_and_display_specific_members() {
        use Island::*;
        let mut cfg = Config::first_run();
        cfg.bar.resource_cluster = true;
        cfg.bar.geometry.anchors.insert(Cpu, Alignment::Center);
        assert_eq!(cfg.bar.anchor(Memory), Some(Alignment::Center));
        cfg.bar.toggle_resource(Cpu);
        assert_eq!(cfg.bar.anchor(Memory), Some(Alignment::Center));
        cfg.move_tile(Memory, Apps);
        assert_eq!(cfg.bar.anchor(Memory), None);
        let display = cfg.context.screens.entry("side".into()).or_default();
        display.enabled = [(Disk, true), (Network, false), (Memory, false), (Ai, false), (Bluetooth, true), (Tray, false)].into_iter().collect();
        cfg.repair();
        let screen = cfg.context.screens.get("side");
        assert!(cfg.bar.metric_on(Disk, screen));
        assert!(!cfg.bar.metric_on(Memory, screen));
        assert_eq!(cfg.bar.arranged_on(true, screen), [Pill, Memory, Apps, Media, Bluetooth, Status]);
        assert_eq!(cfg.bar.arranged(true), [Pill, Memory, Apps, Media, Tray, Status]);
        cfg.bar.toggle_widget(Memory);
        assert!(!cfg.bar.arranged_on(true, screen).contains(&Memory));
        cfg.bar.resource_cluster = false;
        assert_eq!(cfg.bar.anchor(Memory), Some(Alignment::Right));
        assert_eq!(cfg.bar.anchor(Cpu), Some(Alignment::Center));
        assert!(!cfg.bar.resource_shows(Cpu));
    }

    #[test]
    fn resource_cluster_keeps_the_resource_block_in_one_slot() {
        use Island::*;
        let mut c = Config::default();
        c.bar.resource_cluster = true;
        c.bar.order.push(Network);
        c.bar.hidden_widgets = vec![Memory, Cpu, Disk, Network];
        assert_eq!(c.bar.arranged(false), [Pill, Apps, Memory, Tray, Status]);
        assert!(c.bar.shows(Memory));
        c.bar.hidden_widgets.push(Ai);
        assert_eq!(c.bar.arranged(false), [Pill, Apps, Tray, Status]);
        assert!(!c.bar.shows(Memory));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn resource_cluster_can_toggle_each_metric_without_hiding_the_group() {
        use Island::*;
        let mut c = Config::default();
        c.bar.resource_cluster = true;
        c.bar.order = vec![Pill, Apps, Cpu, Memory, Disk, Network, Ai, Status];
        assert!(c.bar.shows(Memory));
        c.bar.toggle_resource(Network);
        assert!(!c.bar.resource_shows(Network));
        assert!(c.bar.shows(Memory));
        assert_eq!(c.bar.arranged(false), [Pill, Apps, Memory, Tray, Status]);
        c.bar.toggle_widget(Memory);
        assert!(!c.bar.shows(Memory));
        assert_eq!(c.bar.arranged(false), [Pill, Apps, Tray, Status]);
    }

    #[test]
    fn bluetooth_battery_tile_uses_the_normal_order_controls() {
        use Island::*;
        let mut c = Config::default();
        c.bar.toggle_widget(Bluetooth);
        assert!(c.bar.shows(Bluetooth));
        assert!(c.bar.arranged(false).contains(&Bluetooth));
        c.bar.move_to(Bluetooth, Disk);
        let order = c.bar.arranged(false);
        assert!(order.windows(2).any(|pair| pair == [Bluetooth, Disk]));
        c.bar.toggle_widget(Bluetooth);
        assert!(!c.bar.shows(Bluetooth));
    }

    #[test]
    fn bluetooth_device_overrides_round_trip_and_repair() {
        let mut c = Config::default();
        c.bluetooth.devices.insert("MX Master 3S".into(), BluetoothOverride { icon: BluetoothIcon::Mouse, label: "Desk mouse".into(), pinned: true });
        let saved = toml::to_string_pretty(&c).unwrap();
        let read = Config::parse(&saved);
        assert_eq!(read.bluetooth.devices["MX Master 3S"].icon, BluetoothIcon::Mouse);
        assert_eq!(read.bluetooth.devices["MX Master 3S"].label, "Desk mouse");
        let repaired = Config::parse("[bluetooth.devices.\"\"]\nicon = \"mouse\"\n[bluetooth.devices.\"Keyboard\"]\nlabel = \"A\\nB\"");
        assert!(!repaired.bluetooth.devices.contains_key(""));
        assert_eq!(repaired.bluetooth.devices["Keyboard"].label, "AB");
    }

    #[test]
    fn the_legacy_pinned_row_stays_in_visual_order_when_centred() {
        use Island::*;
        let mut c = Config::parse(
            r#"
            [general]
            language = "en"
            size = "small"
            [bar]
            order = ["tray", "status", "pill", "apps", "disk", "network", "cpu", "memory", "ai"]
            icon_size = 24.0
            [tray]
            align_right = true
        "#,
        );
        assert_eq!(c.bar.alignment, Alignment::Center);
        assert!(!c.tray.align_right);
        assert_eq!(c.bar.arranged(false), [Pill, Apps, Disk, Network, Cpu, Memory, Ai, Tray, Status]);
        assert_eq!((c.general.language, c.general.size, c.bar.icon_size), (Lang::En, Size::Small, 24.0));
        c.bar.move_to(Cpu, Disk);
        c.bar.toggle_widget(Network);
        c.tray.align_right = true;
        c.general.language = Lang::Vi;
        c.bar.spacing = 16;
        c.bar.alignment = Alignment::Right;
        let mut read = Config::parse(&toml::to_string(&c).unwrap());
        assert_eq!(read, c);
        assert_eq!(read.bar.arranged(true), [Pill, Apps, Cpu, Disk, Memory, Ai, Tray, Status]);
        read.bar.toggle_widget(Network);
        assert_eq!(read.bar.arranged(false), [Pill, Apps, Cpu, Disk, Network, Memory, Ai, Tray, Status]);
    }

    #[test]
    fn hidden_tiles_and_a_docked_tray_restore_their_places() {
        use Island::*;
        let mut c = Config::parse(
            r#"
            [bar]
            alignment = "left"
            spacing = 88
            order = ["status", "pill", "apps", "disk", "cpu"]
            hidden_widgets = ["status", "apps", "cpu", "cpu", "network"]
            [tray]
            align_right = true
        "#,
        );
        assert_eq!(c.bar.spacing, Bar::SPACING_MAX);
        assert_eq!(c.bar.hidden_widgets, [Cpu]);
        assert_eq!(c.bar.arranged(true), [Pill, Apps, Disk, Tray, Status]);
        c.bar.move_to(Disk, Pill);
        assert_eq!(c.bar.arranged(false), [Tray, Status, Disk, Pill, Apps]);
        c.bar.move_to(Tray, Apps);
        assert_eq!(c.bar.arranged(false), [Status, Disk, Pill, Apps, Tray]);
        c.bar.reset_order();
        assert_eq!(c.bar.arranged(false), [Disk, Pill, Apps, Tray, Status]);
        c.bar.toggle_widget(Cpu);
        c.bar.toggle_widget(Network);
        assert_eq!(c.bar.arranged(false), [Disk, Cpu, Pill, Apps, Network, Tray, Status]);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn ai_appearance_round_trips_without_enabling_external_sources_on_upgrade() {
        let mut cfg = Config::parse("[ai]\ndetail = 'names'\ncount = 'used'\n[ai.accounts]\ncodex = 'panel'");
        assert_eq!((cfg.ai.detail, cfg.ai.layout, cfg.ai.count), (Detail::Names, LimitLayout::Bars, Count::Used));
        assert!(!cfg.ai.antigravity);
        assert_eq!(cfg.ai.accounts["codex"], Seat::Panel);
        cfg.ai.antigravity = true;
        cfg.ai.antigravity_group = "Gemini".into();
        cfg.ai.layout = LimitLayout::Tiles;
        cfg.ai.avatar = AvatarShape::Square;
        cfg.ai.openai = OpenAiStyle::Gpt5;
        cfg.ai.detail = Detail::Logos;
        assert_eq!(Config::parse(&toml::to_string(&cfg).unwrap()).ai, cfg.ai);
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
