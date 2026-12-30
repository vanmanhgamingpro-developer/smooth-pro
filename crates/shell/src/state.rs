//! Everything the interface can show, and everything it can ask for.
use smooth_compose::Bitmap;
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Agents, AppsOn, Config, HomeMode, Island};
use smooth_core::date::Date;
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::ics::Event;
use smooth_core::release::{Memory, Release, Version};
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::Plan;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    Start,
    Code,
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    /// A new version, and what is new in it.
    Update,
    Switcher,
    Quick(Quick),
    Overflow,
    Keyboard,
    Calendar,
    Widget(Island),
    Tasks,
    ResourceDetail(Island),
    Weather,
    /// The windows of one app.
    Windows(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    Welcome(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Tray,
    Wifi,
    Bluetooth,
    Sound,
    Power,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    App(String),
    Group(String),
    Folder(String),
    PutInFolder(String),
    StartApp(String),
    StartFolder(u64),
    StartDestinations(String, usize),
    MediaSources,
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    Recent(String),
    Bar,
    Tile(Island),
    Network,
    Volume,
    Battery,
    Clock,
    Tools,
    Power,
    Stash(u64),
    /// A program that may have nothing but its icon in the notification area.
    Tray(Option<u32>, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    General,
    Look,
    Bar,
    Apps,
    Widgets,
    Context,
    SystemTray,
    Home,
    Search,
    Alerts,
    Keys,
    Ai,
    Feeds,
    Privacy,
    Diagnostics,
    Updates,
    About,
}
impl Page {
    pub const ALL: [Page; 17] = [
        Page::General,
        Page::Look,
        Page::Bar,
        Page::Apps,
        Page::Widgets,
        Page::SystemTray,
        Page::Context,
        Page::Home,
        Page::Search,
        Page::Alerts,
        Page::Keys,
        Page::Ai,
        Page::Feeds,
        Page::Privacy,
        Page::Diagnostics,
        Page::Updates,
        Page::About,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Stash,
    Todo,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Hex(crate::editor::Swatch),
    Number(crate::editor::Control),
    PresetName,
    FindSetting,
    FindApp,
    FindTasks,
    Search,
    StartFolder,
    Todo,
    Agenda,
    Timer,
    WifiPassword,
    Town,
    Github,
    Calendar,
    /// A file or address with limits.
    Limits,
    Name,
    HomeText,
    Alias,
    BadgeColor,
    FolderName,
    GamePaths,
    DisplayColor(isize),
    Font,
    Filter,
    BluetoothName(u64),
    /// The search in what was copied.
    Clips,
}

/// A stable, local key for a Bluetooth device name while a settings field is open.
pub(crate) fn bluetooth_key(name: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in name.to_lowercase().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    Adjust(crate::editor::Control),
    HoverDelay,
    IndicatorWidth,
    IndicatorHeight,
    Thumbnail,
    IconSize,
    Spacing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    SignOut,
    Restart,
    ShutDown,
}

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// What happens when something is clicked.
#[derive(Clone)]
pub enum Act {
    Design(crate::editor::Command),
    None,
    Open(What),
    Toggle(What),
    Close,
    App(String),
    Windows(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    Start(crate::start::Command),
    Uninstall(String),
    HideApp(String),
    ChooseIcon(String),
    EditButton(String),
    LinkProfile(String),
    ResetIcon(String),
    CloseApp(String),
    EndTask(String),
    EndProcess(u32),
    SortTasks(bool),
    TasksTab(u8),
    TasksPerf(u8),
    SelectTask(u32),
    ClearTasksSearch,
    RunNewTask,
    SelectStartup(String),
    ToggleStartup(String, bool),
    SelectService(String),
    ServiceAction(String, &'static str),
    Window(isize),
    CloseWindow(isize),
    Media(os::media::Cmd),
    Timer(i64),
    Focus,
    TimerPause,
    TimerStop,
    Tab(Tab),
    HomePage(usize),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    ReadImage(u64),
    ShowQr(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    RecentRemove(String),
    RecentClear,
    TasksMinimize,
    TasksMaximize,
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    NoteOpen(u32),
    /// Show a thread of T3 Code.
    Agent(String),
    NoteDismiss(u32),
    NotesClear,
    CopyCode,
    Day(Date),
    Month,
    EventDelete(usize),
    Field(Field),
    Submit(Field),
    Slide(Slide),
    Result(usize),
    Session(Session),
    Wifi(bool),
    RefreshWifi,
    Bluetooth(bool),
    Connect(String, bool),
    Disconnect,
    Output(String),
    Mixer,
    Mute,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Keyboard(os::keyboard::Profile),
    TouchKeyboard,
    Desktop,
    WindowsNotifications,
    Tray(usize),
    TrayMenu(usize),
    Wallpaper(String),
    ScreenDay(i64),
    Url(String),
    Reveal(String),
    Copy(String),
    Town(Town),
    /// Pick up a row in the taskbar settings or choose its destination.
    Arrange(Island),
    BalanceApps,
    Set(Change),
    Autostart(bool),
    RefreshDiagnostics,
    ClaudeSetup,
    RefreshClaude,
    RefreshAi,
    RefreshPlan(String),
    RefreshAntigravity,
    /// Ask for a new version now.
    LookForUpdate,
    SkipUpdate,
    Update,
    ColorPicker,
    Quit,
    RestartExplorer,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconRef {
    Glyph(char),
    App(String),
    File(String),
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
}

/// One occurrence in the selected day's calendar. Local events can be deleted by index.
pub struct AgendaItem<'a> {
    pub start: i64,
    pub end: i64,
    pub title: &'a str,
    pub place: &'a str,
    pub own: Option<usize>,
    pub link: Option<&'a str>,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
}
impl Timer {
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
    /// Where a click leads.
    pub to: To,
}
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// A thread of T3 Code.
    Thread(String),
    Update,
}

/// What is known about new versions.
#[derive(Clone, Debug, Default)]
pub struct Update {
    /// The newest one, which may be the one that is running.
    pub release: Option<Release>,
    pub stage: Stage,
    /// When GitHub answered last, in local time.
    pub looked: Option<i64>,
    pub memory: Memory,
    /// A matching, signed MSI is already on disk.
    pub cached: bool,
    pub installable: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Rest,
    Looking {
        manual: bool,
    },
    Fetching {
        progress: f32,
        install: bool,
    },
    /// In place; this copy is about to end.
    Ready,
    Failed(String),
}
impl Update {
    /// A version newer than this one.
    pub fn available(&self) -> Option<&Release> {
        self.release.as_ref().filter(|r| r.version > Version::own())
    }
    pub fn newer(&self) -> Option<&Release> {
        self.available().filter(|r| Some(r.version) != Version::parse(&self.memory.skipped))
    }
    pub fn busy(&self) -> bool {
        matches!(self.stage, Stage::Looking { .. } | Stage::Fetching { .. } | Stage::Ready)
    }
    /// Reopening the panel must not reinstate an earlier click on Update now.
    pub fn defer_install(&mut self) {
        if let Stage::Fetching { install, .. } = &mut self.stage {
            *install = false;
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

#[derive(Clone, Debug, Default)]
pub struct GpuHist {
    pub eng_3d: VecDeque<f32>,
    pub eng_copy: VecDeque<f32>,
    pub eng_decode: VecDeque<f32>,
    pub eng_encode: VecDeque<f32>,
    pub eng_vproc: VecDeque<f32>,
    pub ded_mem: VecDeque<f32>,
    pub shared_mem: VecDeque<f32>,
}

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    /// Agents that wait or work, when there is nothing else to tell.
    Agents,
    Volume,
    Toast,
    Shot,
    Code,
    Timer,
    Media,
    Next(usize),
    Idle,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Reservation {
    NoBar,
    Off,
    AutoHide,
    WindowsBar,
    WaitingExplorer,
    Pending,
    Overlap,
    Reserved,
}

#[derive(Default)]
pub struct Diagnostics {
    pub startup_blocked: bool,
    pub screens: Vec<(u32, bool, Reservation)>,
    pub demand: smooth_core::sampling::Demand,
    pub watches_devices: bool,
    pub game: bool,
}

pub struct State {
    pub editor: crate::editor::Editor,
    pub displays: Vec<crate::context::DisplayInfo>,
    pub maximized: HashSet<isize>,
    pub pending_max: HashSet<isize>,
    pub scheduled: Option<bool>,
    pub missed_keys: Vec<u8>,
    pub cfg: Config,
    pub look: os::util::SystemLook,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,
    pub user_avatar: Option<Rc<Bitmap>>,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    pub groups: smooth_core::groups::Groups,
    pub editing_button: Option<String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    pub wanted: RefCell<HashSet<String>>,

    pub track: Option<os::media::Track>,
    pub players: Vec<os::media::Player>,
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    pub levels: [f32; os::audio::BANDS],
    pub sound: os::audio::Sound,
    pub mixer: bool,
    pub net: os::net::Net,
    pub battery: Option<os::power::Battery>,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,
    pub keyboards: os::keyboard::Keyboards,

    pub stats: os::stats::Stats,
    pub sampled: BTreeMap<Island, i64>,
    pub cpu: VecDeque<f32>,
    pub gpu: smooth_core::gpu::Past,
    pub ram: VecDeque<f32>,
    pub cpu_hot: bool,
    pub ram_hot: bool,
    pub adapters: Vec<(u32, String)>,
    pub traffic: VecDeque<(f32, f32)>,
    pub net_hist: Vec<VecDeque<(f32, f32)>>,
    pub disk_hist: Vec<VecDeque<f32>>,
    pub gpu_hist: Vec<GpuHist>,
    pub top: Vec<os::stats::Process>,
    pub tasks_by_memory: bool,
    pub tasks_tab: u8,
    pub tasks_perf: u8,
    pub tasks_selected: u32,
    pub tasks_open: bool,
    pub tasks_offset: (f32, f32),
    pub tasks_size: Option<(f32, f32)>,
    pub tasks_maximized: bool,
    pub tasks_dragging: bool,
    pub tasks_minimizing: bool,
    pub settings_offset: (f32, f32),
    pub settings_dragging: bool,
    pub sys_info: os::stats::SystemInfo,
    pub startup: Vec<os::stats::StartupItem>,
    pub tasks_startup_sel: Option<String>,
    pub services: Vec<os::stats::Service>,
    pub tasks_service_sel: Option<String>,

    pub notes: Vec<os::notify::Note>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub volume_until: Option<Instant>,
    pub tray: Vec<os::tray::Icon>,
    pub tray_alerts: HashMap<String, Instant>,

    pub weather: Option<Weather>,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub stash: Stash,
    pub screen: ScreenTime,
    pub accounts: Vec<Plan>,
    pub claude: crate::install::Claude,
    pub antigravity: crate::antigravity::Source,
    pub readings: crate::quota::Readings,
    pub github: Vec<(Date, u8, u32)>,
    pub update: Update,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<String>,
    pub recent: Vec<(String, String)>,
    pub timer: Option<Timer>,

    // The interface itself.
    pub tab: Tab,
    pub home_page: usize,
    pub day: Date,
    pub month: bool,
    pub calendar_month: bool,
    pub drafts: BTreeMap<Field, TextBox>,
    /// Text that the active Windows IME is still composing.
    pub ime: String,
    pub field: Option<Field>,
    /// The source and current destination of a move in Settings. Only a drop changes the file.
    pub arranging: Option<(Island, Island)>,
    pub start: crate::start::Panel,
    pub results: Vec<Hit>,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub qr: Option<(u64, smooth_core::qr::Code)>,
    pub reading_image: bool,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    pub wifi_ask: Option<String>,
    pub switch: Vec<isize>,
    /// The pointer can stay on one window while the keyboard selects another.
    pub switch_hover: Option<isize>,
    pub monitor: isize,
    /// The main one of the screens with a bar.
    pub main: isize,
    pub autostart: bool,
    pub diagnostics: Diagnostics,
}

impl State {
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let now = os::util::local_now();
        State {
            editor: Default::default(),
            displays: vec![],
            maximized: HashSet::new(),
            pending_max: HashSet::new(),
            scheduled: None,
            missed_keys: vec![],
            pal: Palette::new(true, accent, cfg.look.tint),
            cfg,
            look,
            accent,
            now,
            user: String::new(),
            user_avatar: None,
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            groups: Default::default(),
            editing_button: None,
            names: Default::default(),
            active: 0,
            attention: Default::default(),
            agents: None,
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            wanted: Default::default(),
            track: None,
            players: vec![],
            cover: None,
            levels: Default::default(),
            sound: Default::default(),
            mixer: false,
            net: Default::default(),
            battery: None,
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            keyboards: Default::default(),
            stats: Default::default(),
            sampled: BTreeMap::new(),
            cpu: Default::default(),
            gpu: Default::default(),
            ram: Default::default(),
            cpu_hot: false,
            ram_hot: false,
            adapters: vec![],
            traffic: Default::default(),
            net_hist: vec![],
            disk_hist: vec![],
            gpu_hist: vec![],
            top: vec![],
            tasks_by_memory: false,
            tasks_tab: 0,
            tasks_perf: 0,
            tasks_selected: 0,
            tasks_open: false,
            tasks_offset: (0.0, 0.0),
            tasks_size: None,
            tasks_maximized: false,
            tasks_dragging: false,
            tasks_minimizing: false,
            settings_offset: (0.0, 0.0),
            settings_dragging: false,
            sys_info: Default::default(),
            startup: vec![],
            tasks_startup_sel: None,
            services: vec![],
            tasks_service_sel: None,
            notes: vec![],
            notes_denied: false,
            toast: None,
            code: None,
            shot: None,
            volume_until: None,
            tray: vec![],
            tray_alerts: HashMap::new(),
            weather: None,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            stash: Default::default(),
            screen: Default::default(),
            accounts: vec![],
            claude: Default::default(),
            antigravity: Default::default(),
            readings: Default::default(),
            github: vec![],
            update: Update::default(),
            wallpaper: None,
            wallpapers: vec![],
            recent: vec![],
            timer: None,
            tab: Tab::Stash,
            home_page: 0,
            day: Date::of(now),
            month: false,
            calendar_month: true,
            drafts: Default::default(),
            ime: String::new(),
            field: None,
            arranging: None,
            start: Default::default(),
            results: vec![],
            clips: vec![],
            qr: None,
            reading_image: false,
            sort: Sort::All,
            selected: 0,
            screen_day: 0,
            wifi_ask: None,
            switch: vec![],
            switch_hover: None,
            monitor: 0,
            main: 0,
            autostart: false,
            diagnostics: Default::default(),
        }
    }
    pub fn tray_icons(&self, width: f32) -> smooth_core::tray::Icons {
        // The arrow always has its own slot. A narrower screen must still reach every pin.
        let cell = self.cfg.tray.cell();
        let limit = self.cfg.tray.max_pins;
        let capacity = ((width * 0.18 / cell) as usize).saturating_sub(1).min(((width - 620.0) / cell) as usize);
        let capacity = if limit > 0 { capacity.min(limit as usize) } else { capacity };
        let live = self.tray.iter().enumerate().filter(|(_, i)| i.available()).map(|(n, i)| (n, i.pin_key.as_str()));
        let now = Instant::now();
        smooth_core::tray::Icons::with_attention(&self.cfg, live, capacity, |k| self.tray_alerts.get(k).is_some_and(|&t| t > now))
    }
    pub fn quiet(&self) -> bool {
        self.cfg.alerts.do_not_disturb || self.timer.as_ref().is_some_and(|t| t.focus && t.paused.is_none())
    }
    pub fn low_power(&self) -> bool {
        self.battery.is_some_and(|b| !b.plugged && (b.saver || b.percent <= 20))
    }
    pub fn update_notifications(&self) -> bool {
        self.cfg.general.update_notifications && self.cfg.bar.home_tile.popups_enabled() && !self.cfg.context.presentation && !self.quiet()
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    pub fn draft(&self, f: Field) -> &str {
        self.drafts.get(&f).map_or("", |t| t.text.as_str())
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for.
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        let key = self.groups.buttons.get(key).map_or(key, |button| {
            if self.cfg.context.presentation {
                if let Some(browser) = button.browser {
                    // Keep profile avatars out of the taskbar and the window switcher.
                    return match browser {
                        smooth_core::groups::Browser::Chrome => "Chrome",
                        smooth_core::groups::Browser::Edge => "MSEdge",
                        smooth_core::groups::Browser::Brave => "Brave",
                    };
                }
            }
            if let Some(custom) = self.cfg.bar.icons.get(&button.key) {
                custom
            } else {
                &button.icon
            }
        });
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The local avatar belonging to a browser profile, if it has been loaded.
    pub fn profile_avatar(&self, id: &str) -> Option<Rc<Bitmap>> {
        if self.cfg.context.presentation || !self.cfg.bar.buttons.badges {
            return None;
        }
        let button = self.groups.buttons.get(id).filter(|b| b.profile && !b.badge.is_empty() && b.badge != "?")?;
        let key = format!("profile-avatar:{}", button.key);
        match self.icons.borrow().get(&key) {
            Some(image) => image.clone(),
            None => {
                self.wanted.borrow_mut().insert(key);
                None
            }
        }
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        let (id, name) = (&n.aumid, &n.app);
        if !id.is_empty() {
            let mut matches = self.wins.iter().filter(|w| w.aumid.eq_ignore_ascii_case(id)).filter_map(|w| self.owner.get(&w.hwnd));
            if let Some(first) = matches.next() {
                if matches.all(|other| other == first) {
                    return first.clone();
                }
            }
        }
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).clone()
    }
    pub fn button_key<'a>(&'a self, id: &'a str) -> &'a str {
        self.groups.buttons.get(id).map_or(id, |b| &b.key)
    }
    pub fn can_end(&self, id: &str, monitor: isize) -> bool {
        let local = self.own_only(monitor);
        let owns = |w: &os::wins::Win| (!local || w.monitor == monitor) && self.owner.get(&w.hwnd).is_some_and(|o| o == id);
        !self.wins.iter().filter(|w| owns(w)).any(|w| self.wins.iter().any(|other| other.pid == w.pid && !owns(other)))
            && !self.groups.buttons.get(id).is_some_and(|b| b.browser.is_some() || b.profile)
    }
    pub fn target(&self, id: &str) -> Option<String> {
        if let Some(b) = self.groups.buttons.get(id) {
            return b.launch.clone();
        }
        if ["window:", "hosted:", "unknown:", "browser:", "profile:", "folder:"].iter().any(|p| id.starts_with(p)) {
            return None;
        }
        Some(id.to_string())
    }
    pub fn app_name(&self, id: &str) -> String {
        if id == "smooth:tasks" {
            return smooth_core::i18n::tr("Task Manager").into();
        }
        if let Some(name) = id.strip_prefix("folder:") {
            return if self.cfg.context.presentation { smooth_core::i18n::tr("Icon folder").into() } else { name.into() };
        }
        let key = self.button_key(id);
        if self.cfg.context.presentation {
            if let Some(browser) = self.groups.buttons.get(id).and_then(|b| b.browser) {
                return browser.name().into();
            }
        } else if let Some(name) = self.cfg.bar.grouping.aliases.get(key) {
            return name.clone();
        }
        let mut id = id;
        if let Some(button) = self.groups.buttons.get(id) {
            if let Some(browser) = button.browser {
                if !button.badge.is_empty() {
                    return format!("{} · {} {}", browser.name(), smooth_core::i18n::tr("Profile"), button.badge);
                }
                if button.key.starts_with("browser:") {
                    return browser.name().into();
                }
            }
            id = &button.icon;
        }
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    pub fn project(&self, rules: &smooth_core::config::Grouping) -> (smooth_core::groups::Groups, Vec<smooth_core::groups::Window<'_>>) {
        let apps: Vec<_> = self.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
        let catalog = smooth_core::groups::Catalog { apps: &apps, shortcuts: &self.shortcuts, rules };
        let windows: Vec<_> = self.wins.iter().map(|w| smooth_core::groups::Window { handle: w.hwnd, aumid: &w.aumid, exe: &w.exe }).collect();
        let groups = catalog.project(self.pins(), &windows, &self.groups);
        (groups, windows)
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let b = &self.cfg.bar;
        b.all_screens && self.display(monitor).and_then(|d| d.local_apps).unwrap_or(b.apps_on == AppsOn::Own || b.apps_on == AppsOn::MainAndOwn && monitor != self.main)
    }
    /// The app buttons of one screen, before collapsing user-created folders.
    pub fn members_on(&self, monitor: isize) -> Vec<Task> {
        if !self.own_only(monitor) {
            return self.tasks.clone();
        }
        smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && w.monitor == monitor))
    }
    pub fn folder_on(&self, name: &str, monitor: isize) -> Vec<Task> {
        let folders = &self.cfg.bar.grouping.folders;
        self.members_on(monitor).into_iter().filter(|t| folders.get(self.button_key(&t.id)).is_some_and(|v| v == name)).collect()
    }
    /// A folder occupies the first member's position without changing the pin order.
    pub fn tasks_on(&self, monitor: isize) -> Vec<Task> {
        let mut tasks = self.members_on(monitor);
        if self.tasks_open {
            tasks.push(Task { id: "smooth:tasks".into(), windows: vec![-1], pinned: false });
        }
        let folders = &self.cfg.bar.grouping.folders;
        if folders.is_empty() {
            return tasks;
        }
        let mut result: Vec<Task> = Vec::with_capacity(tasks.len());
        for mut task in tasks {
            if let Some(name) = folders.get(self.button_key(&task.id)) {
                task.id = format!("folder:{name}");
                if let Some(folder) = result.iter_mut().find(|b| b.id == task.id) {
                    folder.windows.append(&mut task.windows);
                    folder.pinned |= task.pinned;
                    continue;
                }
            }
            result.push(task);
        }
        result
    }
    /// The same membership as members_on, in front-to-back order. A local pin with no
    /// windows must never close or minimize an instance on another monitor.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let local = self.own_only(monitor);
        self.wins.iter().filter(|w| (!local || w.monitor == monitor) && self.owner.get(&w.hwnd).is_some_and(|o| o == id)).collect()
    }
    pub fn apply_sample(&mut self, sample: crate::jobs::Sample) {
        let crate::jobs::Sample { read, stats, top, adapters, .. } = sample;
        let now = os::util::now();
        let widgets = &self.cfg.bar.widgets;
        let trigger = |active: bool, load: f32, limit: u8| load * 100.0 >= limit as f32 - if active { 3.0 } else { 0.0 };
        fn push<T>(history: &mut VecDeque<T>, value: T) {
            history.push_back(value);
            if history.len() > 60 {
                history.pop_front();
            }
        }
        if read.cpu {
            self.sampled.insert(Island::Cpu, now);
            self.stats.cpu = stats.cpu;
            push(&mut self.cpu, stats.cpu);
            self.cpu_hot = trigger(self.cpu_hot, stats.cpu, widgets.cpu_threshold);
        }
        if read.gpu {
            self.gpu.next(stats.gpus.iter().map(|card| (card.id, card.load)), 60);
            if stats.gpus.is_empty() {
                self.sampled.remove(&Island::Gpu);
            } else {
                self.sampled.insert(Island::Gpu, now);
            }
            self.stats.gpus = stats.gpus;
        }
        if read.gpu || read.activity {
            if self.gpu_hist.len() != self.sys_info.gpus.len() {
                self.gpu_hist.resize_with(self.sys_info.gpus.len(), Default::default);
            }
            for (i, gpu) in self.sys_info.gpus.iter().enumerate() {
                let live = stats.gpu_live.iter().find(|g| g.name == gpu.name);
                let gh = &mut self.gpu_hist[i];
                push(&mut gh.eng_3d, live.map_or(0.0, |g| g.eng_3d.clamp(0.0, 1.0)));
                push(&mut gh.eng_copy, live.map_or(0.0, |g| g.eng_copy.clamp(0.0, 1.0)));
                push(&mut gh.eng_decode, live.map_or(0.0, |g| g.eng_decode.clamp(0.0, 1.0)));
                push(&mut gh.eng_encode, live.map_or(0.0, |g| g.eng_encode.clamp(0.0, 1.0)));
                push(&mut gh.eng_vproc, live.map_or(0.0, |g| g.eng_vproc.clamp(0.0, 1.0)));
                let ded_f = if gpu.dedicated_vram > 0 { live.map_or(0, |g| g.dedicated_used) as f32 / gpu.dedicated_vram as f32 } else { 0.0 };
                let sh_f = if gpu.shared_mem > 0 { live.map_or(0, |g| g.shared_used) as f32 / gpu.shared_mem as f32 } else { 0.0 };
                push(&mut gh.ded_mem, ded_f.clamp(0.0, 1.0));
                push(&mut gh.shared_mem, sh_f.clamp(0.0, 1.0));
            }
            self.stats.gpu_live = stats.gpu_live;
        }
        if read.memory {
            self.sampled.insert(Island::Memory, now);
            self.stats.mem_used = stats.mem_used;
            self.stats.mem_total = stats.mem_total;
            self.stats.perf = stats.perf;
            let load = stats.mem_used as f32 / stats.mem_total.max(1) as f32;
            push(&mut self.ram, load);
            self.ram_hot = trigger(self.ram_hot, load, widgets.memory_threshold);
        }
        if read.network {
            self.sampled.insert(Island::Network, now);
            self.stats.down = stats.down;
            self.stats.up = stats.up;
            push(&mut self.traffic, (stats.down as f32, stats.up as f32));
            if self.net_hist.len() != stats.nets.len() {
                self.net_hist.resize_with(stats.nets.len(), std::collections::VecDeque::new);
            }
            for (i, n) in stats.nets.iter().enumerate() {
                push(&mut self.net_hist[i], (n.down as f32, n.up as f32));
            }
            self.stats.nets = stats.nets;
        }
        if read.capacity {
            self.sampled.insert(Island::Disk, now);
        }
        if read.capacity || read.activity {
            if self.disk_hist.len() != stats.disks.len() {
                self.disk_hist.resize_with(stats.disks.len(), std::collections::VecDeque::new);
            }
            for (i, d) in stats.disks.iter().enumerate() {
                push(&mut self.disk_hist[i], d.busy.clamp(0.0, 1.0));
            }
            self.stats.disks = stats.disks;
        }
        if let Some(processes) = top {
            self.top = processes;
        }
        if let Some(interfaces) = adapters {
            self.adapters = interfaces;
        }
    }

    pub fn disk(&self) -> Option<&os::stats::Disk> {
        match self.cfg.bar.widgets.drive.chars().next() {
            None => self.stats.disks.first(),
            Some(letter) => self.stats.disks.iter().find(|d| d.letter == letter),
        }
    }

    pub fn network_rate(&self) -> (f64, f64) {
        let samples = (self.cfg.bar.widgets.average as usize).min(self.traffic.len());
        if samples < 2 {
            return (self.stats.down, self.stats.up);
        }
        let down = self.traffic.iter().rev().take(samples).map(|v| v.0 as f64).sum::<f64>();
        let up = self.traffic.iter().rev().take(samples).map(|v| v.1 as f64).sum::<f64>();
        (down / samples as f64, up / samples as f64)
    }

    pub fn metric_on(&self, monitor: isize, i: Island) -> bool {
        self.cfg.bar.metric_on(i, self.display(monitor))
    }

    pub fn cluster_ai(&self, monitor: isize) -> bool {
        self.cfg.bar.resource_cluster && self.metric_on(monitor, Island::Ai) && self.widget_ready(monitor, Island::Ai)
    }
    pub fn widget_ready(&self, monitor: isize, i: Island) -> bool {
        let prefs = &self.cfg.bar.widgets;
        match i {
            Island::Memory if self.cfg.bar.resource_cluster => {
                [Island::Cpu, Island::Memory, Island::Gpu, Island::Disk, Island::Network].iter().any(|&i| self.metric_on(monitor, i)) || self.cluster_ai(monitor)
            }
            Island::Media => !self.cfg.context.presentation && self.track.as_ref().is_some_and(|t| t.playing || prefs.keep_paused),
            Island::Timer => self.timer.is_some() || prefs.keep_timer,
            Island::Disk => !prefs.hide_absent || self.disk().is_some(),
            Island::Bluetooth => self.net.devices.iter().any(|d| d.connected && d.battery.is_some()),
            Island::Ai => !prefs.hide_ai || crate::views::bar::on_bar(self).next().is_some(),
            Island::Network if prefs.quiet_kb > 0 => self.traffic.len() < 3 || self.traffic.iter().rev().take(3).any(|(a, b)| a + b >= prefs.quiet_kb as f32 * 1024.0),
            _ => true,
        }
    }
    pub fn home_in_row(&self) -> bool {
        match self.cfg.bar.home_tile.mode {
            HomeMode::Greeting | HomeMode::Icon => true,
            HomeMode::Activity => !matches!(self.pill(), Pill::Idle | Pill::Toast | Pill::Volume | Pill::Shot | Pill::Code),
            HomeMode::Hidden => false,
        }
    }
    pub fn home_popup(&self) -> bool {
        matches!(self.cfg.bar.home_tile.mode, HomeMode::Hidden | HomeMode::Activity) && self.transient_pill().is_some()
    }
    /// Inline and detached alerts obey the same switch, independently of ongoing activities.
    fn transient_pill(&self) -> Option<Pill> {
        if !self.cfg.bar.home_tile.popups_enabled() {
            return None;
        }
        let now = Instant::now();
        if self.volume_until.is_some_and(|t| t > now) {
            return Some(Pill::Volume);
        }
        if self.cfg.context.presentation {
            return None;
        }
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if shot > toast {
            Some(Pill::Shot)
        } else if toast.is_some() {
            Some(Pill::Toast)
        } else {
            self.code.as_ref().filter(|c| c.until > now).map(|_| Pill::Code)
        }
    }
    pub fn pill(&self) -> Pill {
        let tile = &self.cfg.bar.home_tile;
        if let Some(alert) = self.transient_pill() {
            alert
        } else if tile.timer && !self.cfg.bar.shows(Island::Timer) && self.timer.is_some() {
            Pill::Timer
        } else if self.cfg.context.presentation {
            Pill::Idle
        } else if tile.player && !self.cfg.bar.shows(Island::Media) && self.track.as_ref().is_some_and(|t| t.playing) {
            Pill::Media
        } else if let Some(i) = self.next_event().filter(|_| tile.events) {
            Pill::Next(i)
        } else if tile.agents && !self.busy_agents().is_empty() {
            Pill::Agents
        } else if tile.player && !self.cfg.bar.shows(Island::Media) && tile.paused && self.track.is_some() {
            Pill::Media
        } else {
            Pill::Idle
        }
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.name.starts_with("T3 Code"))
    }
    /// The agents that wait for the user, or else those at work, if that is of interest.
    pub fn busy_agents(&self) -> Vec<&Agent> {
        let all = || self.agents.iter().flatten();
        let waiting: Vec<_> = all().filter(|a| a.phase.waits()).collect();
        if waiting.is_empty() && self.cfg.alerts.agents == Agents::All {
            all().filter(|a| a.phase == Phase::Working).collect()
        } else {
            waiting
        }
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        t.windows.iter().any(|w| self.attention.contains(w)) || !t.windows.is_empty() && self.t3().is_some_and(|a| a.id == t.id) && self.agents.iter().flatten().any(|a| a.phase.waits())
    }
    /// An event starting within the hour.
    fn next_event(&self) -> Option<usize> {
        self.events.iter().position(|e| !e.all_day && e.start >= self.now - 300 && e.start <= self.now + 3600)
    }
    /// The calendar grid only needs a count, so it can skip allocating and sorting the day's list.
    pub fn appointments(&self, day: Date) -> impl Iterator<Item = AgendaItem<'_>> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let calendars = self.events.iter().filter(move |e| e.start < b && (e.start >= a || e.end > a)).map(move |e| AgendaItem {
            start: if e.all_day { a } else { e.start },
            end: if e.all_day { b } else { e.end },
            title: &e.title,
            place: &e.place,
            own: None,
            link: e.link.as_deref(),
        });
        let own =
            self.own.iter().enumerate().filter(move |(_, e)| (a..b).contains(&e.start)).map(|(i, e)| AgendaItem { start: e.start, end: e.start, title: &e.title, place: "", own: Some(i), link: None });
        calendars.chain(own)
    }
    pub fn agenda(&self, day: Date) -> Vec<AgendaItem<'_>> {
        let mut items: Vec<_> = self.appointments(day).collect();
        items.sort_by(|a, b| a.start.cmp(&b.start).then(a.title.cmp(b.title)));
        items
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taskbar_requests_the_edge_app_id_and_respects_profile_visibility() {
        let mut st = State::new(Config::default(), os::util::system_look());
        st.cfg.bar.grouping.edge = smooth_core::config::GroupMode::Profile;
        st.cfg.bar.pins = Some(vec!["MSEdge".into(), "MSEdge.UserData.Profile3".into()]);
        st.groups = st.project(&st.cfg.bar.grouping).0;
        let edge = st.groups.pins[0].clone();
        let profile = st.groups.pins[1].clone();
        let _ = st.icon(&edge);
        assert_eq!(*st.wanted.borrow(), HashSet::from(["MSEdge".to_string()]));
        assert!(!st.app_name(&edge).contains(" · "));
        st.cfg.bar.icons.insert(profile.clone(), "chosen.ico".into());
        let _ = st.icon(&profile);
        assert!(st.wanted.borrow_mut().remove("chosen.ico"));
        st.cfg.context.presentation = true;
        let _ = st.icon(&profile);
        let _ = st.profile_avatar(&profile);
        st.cfg.context.presentation = false;
        st.cfg.bar.buttons.badges = false;
        let _ = st.profile_avatar(&profile);
        assert_eq!(*st.wanted.borrow(), HashSet::from(["MSEdge".to_string()]));
        st.cfg.bar.buttons.badges = true;
        let _ = st.profile_avatar(&profile);
        assert!(st.wanted.borrow().contains(&format!("profile-avatar:{profile}")));
    }

    #[test]
    fn update_download_can_be_deferred_and_skipping_only_hides_one_version() {
        let mut update = Update::default();
        let version = Version(Version::own().0 + 1, 0, 0);
        update.release = Some(Release { version, notes: vec![], url: String::new(), api: String::new(), size: 1, sum: String::new(), page: String::new() });
        assert!(update.newer().is_some());
        update.memory.skipped = version.to_string();
        assert!(update.available().is_some() && update.newer().is_none());
        update.release.as_mut().unwrap().version.2 += 1;
        assert!(update.newer().is_some());
        update.stage = Stage::Fetching { progress: 0.3, install: true };
        update.defer_install();
        assert!(update.busy());
        assert_eq!(update.stage, Stage::Fetching { progress: 0.3, install: false });
    }

    #[test]
    fn low_battery_saver_and_muted_notifications_are_respected() {
        let mut st = State::new(Config::default(), os::util::system_look());
        let b = os::power::Battery { percent: 20, plugged: false, charging: false, saver: false, minutes: None };
        st.battery = Some(b);
        assert!(st.low_power());
        st.battery = Some(os::power::Battery { percent: 62, saver: true, ..b });
        assert!(st.low_power());
        st.battery = Some(os::power::Battery { plugged: true, ..b });
        assert!(!st.low_power());
        assert!(st.update_notifications());
        st.cfg.general.update_notifications = false;
        assert!(!st.update_notifications());
        st.cfg.general.update_notifications = true;
        st.cfg.alerts.do_not_disturb = true;
        assert!(!st.update_notifications());
        st.cfg.alerts.do_not_disturb = false;
        st.cfg.context.presentation = true;
        assert!(!st.update_notifications());
    }

    #[test]
    fn a_partial_sample_preserves_inactive_graphs_and_thresholds() {
        use smooth_core::sampling::Demand;
        let mut st = State::new(Config::default(), os::util::system_look());
        let sample = |read: Demand, stats| crate::jobs::Sample { epoch: 0, read, stats, top: None, adapters: None };
        let stats = os::stats::Stats { cpu: 1.0, mem_used: 99, mem_total: 100, ..Default::default() };
        st.apply_sample(sample(Demand { cpu: true, memory: true, ..Default::default() }, stats));
        for i in 1..=65 {
            st.apply_sample(sample(Demand { network: true, ..Default::default() }, os::stats::Stats { down: f64::from(i), ..Default::default() }));
        }
        assert_eq!(st.cpu.len(), 1);
        assert_eq!(st.ram.len(), 1);
        assert!(st.cpu_hot && st.ram_hot);
        assert_eq!((st.stats.cpu, st.stats.mem_used), (1.0, 99));
        assert_eq!(st.traffic.len(), 60);
        assert_eq!(st.traffic.front(), Some(&(6.0, 0.0)));
        assert!(!st.sampled.contains_key(&Island::Disk));
    }

    #[test]
    fn popups_off_keeps_home_stable_in_every_display_mode() {
        let mut st = State::new(Config::default(), os::util::system_look());
        let until = Instant::now() + Duration::from_secs(30);
        for &mode in HomeMode::ALL {
            st.cfg.bar.home_tile.select(mode);
            let in_row = st.home_in_row();
            st.cfg.bar.home_tile.toggle_popups();
            st.volume_until = Some(until);
            st.shot = Some(Shot { id: 1, until, away: false });
            st.toast = Some(Toast {
                note: os::notify::Note { id: 2, app: "Mail".into(), aumid: String::new(), title: "Test".into(), body: String::new(), at: 0, ..Default::default() },
                until: until - Duration::from_secs(1),
                to: To::Sender,
            });
            st.code = Some(Code { digits: "123456".into(), from: String::new(), copied: false, until });
            assert_eq!(st.pill(), Pill::Idle);
            assert_eq!(st.home_in_row(), in_row);
            assert!(!st.home_popup());
            st.cfg.bar.home_tile.toggle_popups();
            assert_eq!(st.pill(), Pill::Volume);
            assert_eq!(st.home_popup(), !in_row);
            st.volume_until = None;
            assert_eq!(st.pill(), Pill::Shot);
            st.shot = None;
            assert_eq!(st.pill(), Pill::Toast);
            st.toast = None;
            assert_eq!(st.pill(), Pill::Code);
            st.code = None;
        }
    }
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None });
        st.main = 1;
        for (hwnd, id, monitor) in [(10, "a", 1), (11, "a", 2), (12, "b", 1)] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: false, monitor });
            st.owner.insert(hwnd, id.into());
        }
        let task = |id: &str, windows: &[isize], pinned| Task { id: id.into(), windows: windows.to_vec(), pinned };
        st.tasks = vec![task("pin", &[], true), task("a", &[10, 11], false), task("b", &[12], false)];
        let shown = |st: &State, m| st.tasks_on(m).iter().map(|t| format!("{}{}", t.id, t.windows.len())).collect::<Vec<_>>().join(" ");
        let windows = |st: &State, id, m| st.windows_on(id, m).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "pin0 a2 b1".into()));
        st.cfg.bar.apps_on = AppsOn::MainAndOwn;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "a1".into()));
        assert_eq!((windows(&st, "a", 1), windows(&st, "a", 2)), (vec![10, 11], vec![11]));
        assert!(windows(&st, "b", 2).is_empty(), "a screen-local action cannot affect a different monitor");
        st.cfg.bar.apps_on = AppsOn::Own;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a1 b1".into(), "a1".into()));
        st.cfg.bar.grouping.folders.insert("a".into(), "Desk".into());
        st.cfg.bar.grouping.folders.insert("b".into(), "Desk".into());
        assert_eq!(shown(&st, 1), "pin0 folder:Desk2");
        assert_eq!(shown(&st, 2), "folder:Desk1");
        assert_eq!(st.folder_on("Desk", 1).len(), 2);
        assert_eq!(st.folder_on("Desk", 2)[0].windows, [11]);
        assert!(st.target("folder:Desk").is_none());
        assert_eq!(windows(&st, "a", 1), [10]);
        st.cfg.bar.grouping.folders.clear();
        // With a single bar nothing may go missing.
        st.cfg.bar.all_screens = false;
        assert_eq!(shown(&st, 1), "pin0 a2 b1");
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true, link: None }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].start, v[0].end), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
        st.own.push(OwnEvent { title: "Dentist".into(), start: d.at(540) });
        st.events[0].link = Some("https://meet.google.com/abc".into());
        let items = st.agenda(d);
        assert_eq!(items[0].link, Some("https://meet.google.com/abc"));
        assert_eq!((items[1].own, items[1].link), (Some(0), None));
    }
}
