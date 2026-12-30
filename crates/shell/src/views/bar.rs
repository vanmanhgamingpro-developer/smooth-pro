//! The bar: the islands and the pill at rest.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::Align;
use smooth_core::agents::Phase;
use smooth_core::bluetooth::Device;
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Ai, BluetoothIcon, Count, Detail, DiskShows, Gauge, GpuShows, HomeIdle, HomeMode, Indicator, Island, Rate, WidgetAction};
use smooth_core::date::{countdown, minutes, span, Date};
use smooth_core::feeds::Sky;
use smooth_core::i18n::{plural, tr};
use smooth_core::{rect, Rect};

#[cfg(test)]
pub const PILL_H: f32 = 46.0;
#[cfg(test)]
pub const SLOT: f32 = 42.0;
/// The sprite of the mark, among those of the apps.
const START: &str = "start:";
/// The picture of a screenshot in the pill.
const SHOT_H: f32 = 34.0;
const SHOT_GAP: f32 = 6.0;
pub const SHOT_ROUND: f32 = 10.0;
pub const CODE_SIZE: (f32, f32) = (400.0, 196.0);
const TOAST_MAX_CHARS: usize = 64;

/// Lays things out from left to right. Without a painter it only measures.
pub(super) struct Flow<'u, 'a, 'p> {
    ui: Option<&'u mut Ui<'a, 'p>>,
    pub(super) sh: &'u Shared,
    c: Palette,
    x: f32,
    h: f32,
}
impl<'a, 'p> Flow<'_, 'a, 'p> {
    pub(super) fn add(&mut self, w: f32, f: impl FnOnce(&mut Ui<'a, 'p>, Rect)) {
        let r = rect(self.x, 0.0, w, self.h);
        if let Some(ui) = &mut self.ui {
            f(ui, r);
        }
        self.x += w;
    }
    pub(super) fn gap(&mut self, w: f32) {
        self.x += w;
    }
    fn text(&mut self, s: &str, size: f32, weight: u16, col: Color) {
        self.sized(s, s, size, weight, col);
    }
    /// Text in the space `like` would take, so that the island does not twitch with every digit.
    fn sized(&mut self, s: &str, like: &str, size: f32, weight: u16, col: Color) {
        let w = self.sh.measure(s, size, weight, None).0.max(self.sh.measure(like, size, weight, None).0).ceil() + 1.0;
        self.add(w, |ui, r| ui.text(s, r, size, weight, col));
    }
    fn icon(&mut self, glyph: char, size: f32, col: Color) {
        self.add(size + 2.0, |ui, r| ui.p.icon(glyph, r, size, col));
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, i: Island) -> (f32, f32) {
    let h = if i == Island::Pill { pill_height(st) } else { st.cfg.bar.height() };
    let mut f = Flow { ui: None, sh, c: st.pal, x: 0.0, h };
    island(&mut f, st, ctx, i);
    (f.x.ceil(), h)
}
pub fn pill_height(st: &State) -> f32 {
    match st.pill() {
        Pill::Toast if st.home_popup() => st.cfg.bar.home_height().max(50.0),
        _ => st.cfg.bar.home_height(),
    }
}

fn alert_lines(r: Rect) -> (Rect, Rect) {
    let line = ((r.h - 2.0) / 2.0).min(17.0);
    (rect(r.x, r.cy() - line, r.w, line), rect(r.x, r.cy(), r.w, line))
}

fn compact(s: &str, max: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= max {
        return s.to_string();
    }
    let take = max.saturating_sub(1);
    format!("{}…", s.chars().take(take).collect::<String>())
}
pub fn draw(ui: &mut Ui, i: Island) {
    let (st, ctx, c, h) = (ui.st, ui.ctx, ui.c, ui.p.area().h);
    let sh = ui.p.shared();
    if let Some(whole) = whole(st, i) {
        let a = ui.p.area();
        let s = ui.spot(a, &whole.0, a.h / 2.0, whole.1);
        s.alt = Act::Open(What::Menu(Menu::Tile(i)));
        s.detail = detail(st, ctx.monitor, i);
        s.take = st.shot.map(|s| s.id).filter(|_| i == Island::Pill && st.pill() == Pill::Shot);
        // Include the selected model and period even when the tile only shows a percentage.
        s.tip = match i {
            Island::Ai | Island::Bluetooth => Some(s.detail.clone()),
            Island::Memory if st.cluster_ai(ctx.monitor) => Some(ai_detail(st)),
            _ => None,
        }
        .filter(|s| !s.is_empty());
        if i == Island::Pill && a.w < size(st, sh, ctx, i).0 && (st.pill() != Pill::Toast || a.w < 160.0) {
            let label = match st.pill() {
                Pill::Idle => idle_text(st),
                Pill::Volume => percent(st.sound.volume),
                Pill::Timer => st.timer.as_ref().map(|t| countdown(t.left().as_secs_f32().ceil() as i64)).unwrap_or(whole.0),
                _ => whole.0,
            };
            s.tip = Some(label.clone());
            if a.w < 80.0 {
                ui.p.circle(a.cx(), a.cy(), 4.0, c.accent);
            } else {
                ui.center(&label, a.inset(12.0, 0.0), 13.0, 600, c.text);
            }
            return;
        }
    }
    let mut x = 0.0;
    if !i.fixed() && !i.system() && (st.cfg.bar.geometry.min_width.contains_key(&i) || st.cfg.bar.geometry.max_width.contains_key(&i) || st.cfg.bar.geometry.priority.contains_key(&i)) {
        let room = ui.p.area();
        let natural = size(st, sh, ctx, i).0;
        if natural > room.w + 0.5 {
            ui.p.icon(super::settings::tile(i).0, room, 16.0, c.accent);
            if let Some(s) = ui.out.spots.last_mut() {
                s.tip = Some(format!("{}  {}", s.label, s.detail));
            }
            return;
        }
        x = (room.w - natural) / 2.0;
    }
    island(&mut Flow { ui: Some(ui), sh, c, x, h }, st, ctx, i);
}

/// What an island says, in words.
fn detail(st: &State, monitor: isize, i: Island) -> String {
    let s = &st.stats;
    match i {
        Island::Memory if st.cfg.bar.resource_cluster => resource_detail(st, monitor),
        Island::Memory if s.mem_total > 0 => format!("{}, {}", percent(s.mem_used as f32 / s.mem_total as f32), bytes(s.mem_used)),
        Island::Cpu => percent(s.cpu),
        Island::Gpu => s.gpus.first().map_or_else(
            || tr("No data").into(),
            |card| {
                let heat = card.celsius.map(|t| format!(" · {}", degrees(st, t))).unwrap_or_default();
                format!("{} · {} · {} / {}{heat}", card.name, percent(card.load), bytes(card.used), bytes(card.total))
            },
        ),
        Island::Disk => st.disk().map_or_else(
            || tr("Drive unavailable").into(),
            |d| match st.cfg.bar.disk {
                DiskShows::Free => format!("{}: {} {}", d.letter, bytes(d.free), tr("free")),
                DiskShows::Used => format!("{}: {} {}", d.letter, bytes(d.total.saturating_sub(d.free)), tr("used")),
                DiskShows::Activity => format!("{}: {} {}", d.letter, percent(d.busy), tr("active")),
            },
        ),
        Island::Network => {
            let (down, up) = st.network_rate();
            let u = st.cfg.bar.widgets.rate;
            format!("{} {}, {} {}", tr("Download"), rate(down, u), tr("Upload"), rate(up, u))
        }
        Island::Bluetooth => bluetooth_detail(st),
        Island::Media => st.track.as_ref().map(|track| track.title.clone()).unwrap_or_default(),
        Island::Ai => ai_detail(st),
        Island::ScreenTime => span(st.screen.total(Date::of(st.now))),
        _ => String::new(),
    }
}

/// Islands that are one big button: what they are called and what they open.
fn whole(st: &State, i: Island) -> Option<(String, Act)> {
    let w = |s: &'static str| {
        let action = match st.cfg.bar.widgets.actions.get(&i).copied().unwrap_or_default() {
            WidgetAction::Panel => Act::Toggle(What::Widget(i)),
            WidgetAction::Settings => Act::Design(crate::editor::Command::Widget(i)),
            WidgetAction::TaskManager => Act::Open(What::Tasks),
        };
        Some((tr(s).to_string(), action))
    };
    match i {
        Island::Pill => Some(match st.pill() {
            Pill::Toast => {
                let t = st.toast.as_ref()?;
                (
                    format!("{}: {}. {}", t.note.app, t.note.title, t.note.body),
                    match &t.to {
                        To::Sender => Act::NoteOpen(t.note.id),
                        To::Thread(id) => Act::Agent(id.clone()),
                        To::Update => Act::Open(What::Update),
                    },
                )
            }
            Pill::Agents => match st.busy_agents()[..] {
                [a] => (format!("{}: {}", a.title, doing(a.phase)), Act::Agent(a.id.clone())),
                _ => ("T3 Code".into(), st.t3().map_or(Act::Toggle(What::Home), |a| Act::App(a.id.clone()))),
            },
            Pill::Shot => (tr("Screenshot").into(), Act::Open(What::Shot)),
            Pill::Code => (format!("{}: {}", tr("Copy"), st.code.as_ref()?.digits), Act::CopyCode),
            Pill::Media => (st.track.as_ref().map(|t| format!("{} – {}", t.title, t.artist))?, Act::Toggle(What::Home)),
            _ => (tr("Home").to_string(), Act::Toggle(What::Home)),
        }),
        Island::Media => w("Music"),
        Island::Timer => w("Timer"),
        Island::Memory if st.cfg.bar.resource_cluster => w("Resource cluster"),
        Island::Memory => w("Memory"),
        Island::Cpu => w("Processor"),
        Island::Gpu => w("Graphics card"),
        Island::Disk => w("Disks"),
        Island::Network => w("Network"),
        Island::Bluetooth => Some((tr("Bluetooth batteries").to_string(), Act::Toggle(What::Quick(Quick::Bluetooth)))),
        Island::Ai => w("AI limits"),
        Island::Github => w("GitHub"),
        Island::ScreenTime => w("Screen time"),
        Island::Wallpaper => w("Wallpaper"),
        Island::Status | Island::Apps | Island::Tray => None,
    }
}

/// The AI accounts on the bar, each with the limit that stands for it.
pub(crate) fn on_bar(st: &State) -> impl Iterator<Item = (&smooth_core::usage::Plan, smooth_core::usage::Window)> {
    let seats = smooth_core::usage::seats(&st.cfg.ai, &st.accounts);
    let now = utc(st);
    st.accounts.iter().zip(seats).filter(|x| x.1 == smooth_core::config::Seat::Bar).filter_map(move |(p, _)| Some((p, p.on_bar(&st.cfg.ai, now)?)))
}

pub(super) fn quota_number(ai: &Ai, window: &smooth_core::usage::Window, now: i64) -> String {
    let value = percent(ai.shown(window.used / 100.0));
    if window.estimated(now) {
        format!("≈{value}")
    } else {
        value
    }
}

pub(super) fn ai_detail(st: &State) -> String {
    let all: Vec<_> = on_bar(st)
        .map(|(p, w)| {
            let name = if w.label.is_empty() { p.name.clone() } else { format!("{} ({})", p.name, w.label) };
            format!("{name} {}", quota_number(&st.cfg.ai, &w, utc(st)))
        })
        .collect();
    let what = if st.cfg.ai.count == Count::Left && !all.is_empty() { format!("{} ", tr("Left:")) } else { String::new() };
    what + &all.join(", ")
}

pub fn percent(v: f32) -> String {
    format!("{}%", (v.clamp(0.0, 1.0) * 100.0).round() as u32)
}
pub fn load_color(c: &Palette, v: f32) -> Color {
    if v > 0.92 {
        c.bad
    } else if v > 0.8 {
        c.warn
    } else {
        c.accent
    }
}
/// The empty part next to it. That is all there is to see of a limit with nothing left, so it has to say so.
pub fn load_track(c: &Palette, v: f32) -> Color {
    if v > 0.8 {
        load_color(c, v).alpha(0.3)
    } else {
        c.track
    }
}
/// How far a limit is used, in words.
pub fn limit(ai: &Ai, used: f32) -> String {
    let p = percent(ai.shown(used / 100.0));
    match ai.count {
        Count::Left => tr("{} left").replace("{}", &p),
        Count::Used => p,
    }
}
pub fn speed(v: f64) -> String {
    format!("{}/s", bytes(v as u64))
}

fn rate(bytes: f64, unit: Rate) -> String {
    match unit {
        Rate::Auto => speed(bytes),
        Rate::Kilobytes => format!("{:.0} KB/s", bytes / 1024.0),
        Rate::Megabits => format!("{:.2} Mbps", bytes / 125_000.0),
    }
}

fn traffic(f: &mut Flow, st: &State) {
    let w = &st.cfg.bar.widgets;
    let (down, up) = st.network_rate();
    let c = f.c;
    let lines = [("↓", rate(down, w.rate), Color::parse(&w.down).unwrap_or(c.accent)), ("↑", rate(up, w.rate), Color::parse(&w.up).unwrap_or(c.accent))];
    let width = if w.fixed_width { f.sh.measure("8888.88 Mbps", 12.5, 400, None).0.ceil() + 2.0 } else { 0.0 };
    if w.stacked {
        let width = lines.iter().map(|(_, s, _)| f.sh.measure(s, 11.5, 400, None).0.ceil() + 2.0).fold(width, f32::max);
        f.add(width + 14.0, |ui, r| {
            for (idx, (arrow, s, color)) in lines.iter().enumerate() {
                let y = r.cy() - 15.0 + idx as f32 * 15.0;
                ui.text(arrow, rect(r.x, y, 14.0, 15.0), 12.0, 600, *color);
                ui.text(s, rect(r.x + 14.0, y, width, 15.0), 11.5, 400, c.text);
            }
        });
    } else {
        for (arrow, s, col) in lines {
            if arrow == "↑" {
                f.gap(8.0);
            }
            f.text(arrow, 13.0, 600, col);
            f.gap(4.0);
            if w.fixed_width {
                f.add(width, |ui, r| ui.text(&s, r, 12.5, 400, c.text));
            } else {
                f.sized(&s, "88.8 MB/s", 12.5, 400, c.text);
            }
        }
    }
}

fn gauge(f: &mut Flow, v: f32, glyph: char, color: Color) {
    let c = f.c;
    f.add(24.0, |ui, r| {
        ui.p.ring(r.cx(), r.cy(), 11.0, 2.4, v, color, c.track);
        ui.p.icon(glyph, r, 10.0, c.dim);
    });
}

fn usage(f: &mut Flow, st: &State, cpu: bool) {
    let c = f.c;
    let w = &st.cfg.bar.widgets;
    let s = &st.stats;
    let (mode, icon, v, hot, history) = if cpu { (w.cpu, g::CPU, s.cpu, st.cpu_hot, &st.cpu) } else { (w.memory, g::MEMORY, s.mem_used as f32 / s.mem_total.max(1) as f32, st.ram_hot, &st.ram) };
    let color = if hot {
        if v > 0.92 {
            c.bad
        } else {
            c.warn
        }
    } else {
        c.accent
    };
    let auto = mode == Gauge::Auto;
    if mode == Gauge::Ring || mode == Gauge::Combined || auto && !cpu {
        gauge(f, v, icon, color);
    } else {
        f.icon(icon, 15.0, c.dim);
    }
    f.gap(7.0);
    if mode != Gauge::Chart {
        f.sized(&percent(v), "88%", 13.0, 600, if hot { color } else { c.text });
    }
    if mode == Gauge::Chart || mode == Gauge::Combined || auto && cpu && !st.cfg.bar.compact_widgets {
        if mode != Gauge::Chart {
            f.gap(8.0);
        }
        history_chart(f, history, color);
    } else if auto && !cpu && !st.cfg.bar.compact_widgets {
        f.gap(6.0);
        f.sized(&bytes(s.mem_used), &bytes(s.mem_total), 12.5, 400, c.dim);
    }
}

fn history_chart(f: &mut Flow, history: &std::collections::VecDeque<f32>, color: Color) {
    f.add(52.0, |ui, r| {
        let mut data = [0.0; 30];
        for (slot, &value) in data.iter_mut().rev().zip(history.iter().rev()) {
            *slot = value;
        }
        ui.p.chart(rect(r.x, r.cy() - 10.0, r.w, 20.0), &data, 1.6, color, true);
    });
}

pub(super) fn gpu_value(st: &State) -> (String, Option<f32>) {
    let Some(card) = st.stats.gpus.first() else { return ("—".into(), None) };
    match st.cfg.bar.widgets.gpu {
        GpuShows::Memory if card.total > 0 => {
            let load = (card.used as f32 / card.total as f32).min(1.0);
            (percent(load), Some(load))
        }
        GpuShows::Temperature => (card.celsius.map_or_else(|| percent(card.load), |t| degrees(st, t)), Some(card.load)),
        _ => (percent(card.load), Some(card.load)),
    }
}

fn player(f: &mut Flow, st: &State) {
    let w = &st.cfg.bar.widgets;
    let Some(t) = &st.track else {
        return;
    };
    let c = f.c;
    if w.cover {
        f.add(27.0, |ui, r| {
            let r = r.center(26.0, 26.0);
            if let Some((_, image, _)) = &st.cover {
                ui.p.image(image, r, 7.0, 1.0);
            } else {
                ui.picture(&IconRef::App(t.app.clone()), r);
            }
        });
        f.gap(7.0);
    }
    f.add(128.0, |ui, r| {
        let progress = w.progress && t.duration > 0.0;
        ui.text(&t.title, r.offset(0.0, if progress { -3.0 } else { 0.0 }), 12.0, 600, c.text);
        if progress {
            let y = r.cy() + 9.0;
            ui.p.fill(rect(r.x, y, r.w, 2.5), 1.25, c.track);
            ui.p.fill(rect(r.x, y, r.w * (t.now() / t.duration) as f32, 2.5), 1.25, c.accent);
        }
    });
    if w.remaining && t.duration > 0.0 {
        f.gap(6.0);
        f.sized(&countdown((t.duration - t.now()).ceil() as i64), "88:88", 12.0, 500, c.dim);
    }
    if w.transport {
        f.gap(4.0);
        f.add(28.0, |ui, r| {
            let (icon, label) = if t.playing { (g::PAUSE, tr("Pause")) } else { (g::PLAY, tr("Play")) };
            ui.icon_button(r.center(28.0, 28.0), icon, label, Act::Media(smooth_platform::media::Cmd::Toggle));
        });
    }
}

fn timer_tile(f: &mut Flow, st: &State) {
    let c = f.c;
    let Some(t) = &st.timer else {
        f.icon(g::TIMER, 15.0, c.accent);
        f.gap(6.0);
        f.text(tr("Timer"), 13.0, 500, c.text);
        return;
    };
    let left = t.left().as_secs_f32();
    gauge(f, left / t.total.max(1) as f32, g::TIMER, c.accent);
    f.gap(6.0);
    f.sized(&countdown(left.ceil() as i64), &countdown(t.total), 13.5, 600, c.text);
    f.gap(4.0);
    f.add(28.0, |ui, r| {
        let (icon, label) = if t.paused.is_none() { (g::PAUSE, tr("Pause")) } else { (g::PLAY, tr("Resume")) };
        ui.icon_button(r.center(28.0, 28.0), icon, label, Act::TimerPause);
    });
}

fn storage(f: &mut Flow, st: &State) {
    let c = f.c;
    let w = &st.cfg.bar.widgets;
    let Some(d) = st.disk() else {
        f.icon(g::DISK, 15.0, c.dim);
        f.gap(6.0);
        f.text("—", 13.0, 600, c.text);
        return;
    };
    let used = d.total.saturating_sub(d.free);
    let fraction = used as f32 / d.total.max(1) as f32;
    let low = w.low_space > 0 && if w.space_gb { d.free <= (w.low_space as u64) << 30 } else { d.free as f64 * 100.0 <= d.total as f64 * w.low_space as f64 };
    let (v, amount, label) = match st.cfg.bar.disk {
        DiskShows::Free => (fraction, bytes(d.free), tr("free")),
        DiskShows::Used => (fraction, bytes(used), tr("used")),
        DiskShows::Activity => (d.busy, percent(d.busy), ""),
    };
    gauge(
        f,
        v,
        g::DISK,
        if low {
            c.bad
        } else if st.cfg.bar.disk == DiskShows::Activity {
            load_color(&c, v)
        } else {
            c.accent
        },
    );
    f.gap(7.0);
    if w.drive_letter {
        f.text(&format!("{}:", d.letter), 12.5, 600, c.dim);
        f.gap(5.0);
    }
    f.sized(&amount, "88%", 13.0, 600, if low { c.bad } else { c.text });
    if !label.is_empty() && !st.cfg.bar.compact_widgets {
        f.gap(5.0);
        f.text(label, 12.5, 400, c.dim);
    }
}

pub fn sky_glyph(s: Sky, day: bool) -> &'static str {
    match s {
        Sky::Clear if day => "☀️",
        Sky::Clear => "🌙",
        Sky::Partly if day => "⛅",
        Sky::Partly | Sky::Cloudy => "☁️",
        Sky::Fog => "🌫️",
        Sky::Rain => "🌧️",
        Sky::Snow => "🌨️",
        Sky::Storm => "⛈️",
    }
}
pub fn degrees(st: &State, t: f32) -> String {
    let t = if st.cfg.weather.units == smooth_core::config::Units::Fahrenheit { t * 1.8 + 32.0 } else { t };
    format!("{}°", t.round() as i32)
}
pub fn net_glyph(st: &State) -> char {
    let n = &st.net;
    if n.name.is_empty() {
        g::OFFLINE
    } else if n.wireless {
        g::WIFI[n.bars.min(4) as usize]
    } else {
        g::ETHERNET
    }
}
pub fn volume_glyph(st: &State) -> char {
    let s = &st.sound;
    match (s.volume * 100.0) as u32 {
        _ if s.muted => g::MUTE,
        0 => g::VOLUME[0],
        1..=33 => g::VOLUME[1],
        34..=66 => g::VOLUME[2],
        _ => g::VOLUME[3],
    }
}
pub fn battery_glyph(b: &smooth_platform::power::Battery) -> char {
    let i = (b.percent as usize + 5) / 10;
    if b.plugged {
        g::CHARGING[i.min(10)]
    } else {
        g::BATTERY[i.min(10)]
    }
}

fn island(f: &mut Flow, st: &State, ctx: Ctx, i: Island) {
    let c = f.c;
    let day = Date::of(st.now);
    match i {
        Island::Pill => return pill(f, st),
        Island::Apps => return apps(f, st, ctx),
        Island::Tray => return super::tray::bar(f, st, ctx),
        Island::Status => return super::system_tray::bar(f, st, ctx),
        _ => {}
    }
    let (left, right) = match i {
        Island::Memory if st.cfg.bar.resource_cluster && st.cfg.bar.compact_widgets => (7.0, 10.0),
        Island::Ai if st.cfg.ai.detail == Detail::Rings => {
            let pad = (f.h - 24.0) / 2.0;
            (pad, pad)
        }
        Island::Ai => (10.0, 10.0),
        _ => (10.0, 14.0),
    };
    f.gap(left);
    match i {
        Island::Memory if st.cfg.bar.resource_cluster => resource_cluster(f, st, ctx.monitor),
        Island::Memory | Island::Cpu => usage(f, st, i == Island::Cpu),
        Island::Gpu => {
            let (value, load) = gpu_value(st);
            let c = f.c;
            compact_metric(f, &value, g::GPU, load.unwrap_or_default(), load_color(&c, load.unwrap_or_default()), st.cfg.bar.compact_widgets);
            if !st.cfg.bar.compact_widgets && st.cfg.bar.widgets.gpu == GpuShows::Load {
                if let Some(card) = st.stats.gpus.first() {
                    f.gap(8.0);
                    history_chart(f, st.gpu.of(card.id), c.accent);
                }
            }
        }
        Island::Media => player(f, st),
        Island::Timer => timer_tile(f, st),
        Island::Disk => storage(f, st),
        Island::Network => traffic(f, st),
        Island::Bluetooth => bluetooth(f, st, ctx, false),
        Island::Ai => ai_limits(f, st, false),
        Island::Github => {
            let today = st.github.iter().find(|d| d.0 == day).map_or(0, |d| d.2);
            f.icon(g::CODE, 14.0, c.dim);
            f.gap(8.0);
            f.text(&today.to_string(), 13.0, 600, c.text);
            f.gap(5.0);
            f.text(tr("today"), 12.5, 400, c.dim);
            f.gap(9.0);
            for i in (0..7).rev() {
                let level = st.github.iter().find(|d| d.0 == day.add(-i)).map_or(0, |d| d.1);
                f.add(10.0, |ui, r| ui.p.fill(r.center(10.0, 10.0), 3.0, level_color(&c, level)));
                f.gap(if i > 0 { 3.0 } else { 0.0 });
            }
        }
        Island::ScreenTime => {
            for (id, _) in st.screen.top(day, 3) {
                f.add(20.0, |ui, r| ui.picture(&IconRef::App(id), r.center(20.0, 20.0)));
                f.gap(3.0);
            }
            f.gap(5.0);
            f.text(&span(st.screen.total(day)), 13.0, 600, c.text);
        }
        Island::Wallpaper => {
            f.x = 5.0;
            f.add(74.0, |ui, r| {
                let r = r.inset(0.0, 5.0);
                match &st.wallpaper {
                    Some(b) => ui.p.image(b, r, r.h / 2.0, 1.0),
                    None => ui.p.fill(r, r.h / 2.0, c.track),
                }
            });
            f.gap(5.0);
            return;
        }
        _ => {}
    }
    f.gap(right);
}

fn divider(f: &mut Flow, dense: bool) {
    let c = f.c;
    let width = if dense { 7.0 } else { 9.0 };
    f.add(width, |ui, r| ui.p.fill(rect(r.cx(), r.y + 9.0, 1.0, r.h - 18.0), 0.5, c.line.alpha(0.7)));
}

fn automatic_bluetooth_glyph(name: &str) -> char {
    let name = name.to_lowercase();
    if ["mouse", "chuột", "trackball", "mx master", "m720", "m185", "arc touch"].iter().any(|word| name.contains(word)) {
        g::MOUSE
    } else if ["keyboard", "bàn phím", "keychron", "mx keys", "k380", "k480", "k580"].iter().any(|word| name.contains(word)) {
        g::KEYBOARD
    } else if ["headphones", "headset", "earbud", "airpods", "buds", "tai nghe", "beats", "wh-"].iter().any(|word| name.contains(word)) {
        g::HEADPHONES
    } else if ["speaker", "loa", "soundbar", "homepod", "nest audio"].iter().any(|word| name.contains(word)) {
        g::SPEAKER
    } else if ["gamepad", "controller", "xbox", "playstation", "dualsense", "dualshock", "joy-con", "8bitdo"].iter().any(|word| name.contains(word)) {
        g::GAMEPAD
    } else if ["iphone", "android", "pixel", "galaxy", "phone", "điện thoại"].iter().any(|word| name.contains(word)) {
        g::PHONE
    } else {
        g::BLUETOOTH
    }
}

pub(crate) fn bluetooth_glyph_for(st: &State, device: &Device) -> char {
    let icon = st.cfg.bluetooth.devices.get(&device.id).map_or(BluetoothIcon::Auto, |v| v.icon);
    bluetooth_glyph_with(&device.name, icon)
}

fn bluetooth_glyph_with(name: &str, icon: BluetoothIcon) -> char {
    match icon {
        BluetoothIcon::Auto => automatic_bluetooth_glyph(name),
        BluetoothIcon::Mouse => g::MOUSE,
        BluetoothIcon::Keyboard => g::KEYBOARD,
        BluetoothIcon::Headphones => g::HEADPHONES,
        BluetoothIcon::Speaker => g::SPEAKER,
        BluetoothIcon::Gamepad => g::GAMEPAD,
        BluetoothIcon::Phone => g::PHONE,
        BluetoothIcon::Bluetooth => g::BLUETOOTH,
    }
}

pub(crate) fn bluetooth_label<'a>(st: &'a State, device: &'a Device) -> &'a str {
    st.cfg.bluetooth.devices.get(&device.id).filter(|v| !v.label.is_empty()).map_or(&device.name, |v| &v.label)
}

fn bluetooth_detail(st: &State) -> String {
    st.cfg.bluetooth.readings(&st.net.devices).iter().filter_map(|d| d.battery.map(|b| format!("{} {}%", bluetooth_label(st, d), b))).collect::<Vec<_>>().join(", ")
}

pub(super) fn bluetooth(f: &mut Flow, st: &State, ctx: Ctx, tray: bool) {
    let devices = st.cfg.bluetooth.readings(&st.net.devices);
    let limit = if ctx.w < 900.0 {
        1
    } else if ctx.w < 1250.0 {
        2
    } else {
        3
    };
    let width = f.sh.measure("100%", 12.0, 600, None).0.ceil() + 23.0;
    let open = || Act::Toggle(What::Quick(Quick::Bluetooth));
    for (index, device) in devices.iter().take(limit).enumerate() {
        let Some(level) = device.battery else { continue };
        if index > 0 {
            f.gap(4.0);
        }
        f.add(width, |ui, mut r| {
            let text = format!("{level}%");
            if tray {
                super::system_tray::button(ui, r, bluetooth_label(st, device), &text, open(), Menu::Network);
            }
            let color = if device.low() { ui.c.bad } else { ui.c.text };
            ui.p.icon(bluetooth_glyph_for(st, device), r.cut_left(19.0), 15.0, if device.low() { color } else { ui.c.dim });
            ui.center(&text, r, 12.0, 600, color);
        });
    }
    if devices.len() > limit {
        let count = format!("+{}", devices.len() - limit);
        f.add(f.sh.measure(&count, 12.0, 600, None).0.ceil() + 12.0, |ui, r| {
            if tray {
                super::system_tray::button(ui, r, tr("Bluetooth batteries"), &bluetooth_detail(st), open(), Menu::Network);
            }
            ui.center(&count, r, 12.0, 600, ui.c.dim);
        });
    }
}

fn compact_metric(f: &mut Flow, value: &str, glyph: char, fraction: f32, color: Color, dense: bool) {
    let c = f.c;
    f.add(if dense { 20.0 } else { 22.0 }, |ui, r| {
        ui.p.ring(r.cx(), r.cy(), 9.5, 2.3, fraction, color, c.track);
        ui.p.icon(glyph, r, 8.0, c.dim);
    });
    f.gap(if dense { 2.0 } else { 4.0 });
    f.sized(value, "88%", 12.5, 600, c.text);
}

fn ai_limits(f: &mut Flow, st: &State, cluster: bool) {
    let (cfg, c) = (&st.cfg.ai, f.c);
    let mut plans = on_bar(st).peekable();
    if plans.peek().is_none() {
        f.icon(g::BOLT, 14.0, c.dim);
        f.gap(if cluster { 4.0 } else { 7.0 });
        f.text(if cluster { "AI" } else { tr("AI limits") }, 12.5, 400, c.dim);
        return;
    }
    if cfg.detail == Detail::Rings {
        f.add(24.0, |ui, r| {
            for (i, (_, w)) in plans.take(3).enumerate() {
                let v = w.used / 100.0;
                ui.p.ring(r.cx(), r.cy(), 10.6 - 3.7 * i as f32, 2.3, cfg.shown(v), if v > 0.8 { load_color(&c, v) } else { c.dim }, load_track(&c, v));
            }
        });
        return;
    }
    let compact = cluster && st.cfg.bar.compact_widgets;
    let gap = if compact { 3.0 } else { 5.0 };
    for (index, (p, w)) in plans.enumerate() {
        if index > 0 {
            f.gap(if cfg.detail == Detail::Logos { gap } else { gap * 2.0 });
        }
        let v = w.used / 100.0;
        let shown = cfg.shown(v);
        let colour = load_color(&c, v);
        if cfg.detail == Detail::Logos {
            f.add(27.0, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), 12.0, 2.0, shown, colour, load_track(&c, v));
                super::ai::logo(ui, r.center(18.0, 18.0), p);
            });
            continue;
        }
        let size = if compact { 18.0 } else { 21.0 };
        f.add(size, |ui, r| super::ai::logo(ui, r.center(size, size), p));
        f.gap(gap);
        if cfg.detail == Detail::Names {
            f.text(&p.name, 12.5, 400, c.dim);
            f.gap(gap);
        }
        let value = quota_number(cfg, &w, utc(st));
        f.sized(&value, if w.estimated(utc(st)) { "≈100%" } else { "100%" }, 12.5, 600, if v > 0.8 { colour } else { c.text });
        let left = w.resets_at - utc(st);
        if st.cfg.bar.widgets.reset_time && left > 0 {
            f.gap(gap);
            f.text(&format!("↻ {}", span(left)), 11.5, 400, c.dim);
        }
    }
}

fn resource_cluster(f: &mut Flow, st: &State, monitor: isize) {
    let c = f.c;
    let dense = st.cfg.bar.compact_widgets;
    let metric_gap = if dense { 2.0 } else { 4.0 };
    let ram = st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32;
    let mut has_previous = false;
    if st.metric_on(monitor, Island::Cpu) {
        compact_metric(f, &percent(st.stats.cpu), g::CPU, st.stats.cpu, load_color(&c, st.stats.cpu), dense);
        has_previous = true;
    }
    if st.metric_on(monitor, Island::Memory) {
        if has_previous {
            divider(f, dense);
        }
        compact_metric(f, &percent(ram), g::MEMORY, ram, load_color(&c, ram), dense);
        has_previous = true;
    }
    if st.metric_on(monitor, Island::Gpu) {
        if has_previous {
            divider(f, dense);
        }
        let (value, load) = gpu_value(st);
        let load = load.unwrap_or_default();
        compact_metric(f, &value, g::GPU, load, load_color(&c, load), dense);
        has_previous = true;
    }
    if st.metric_on(monitor, Island::Disk) {
        if has_previous {
            divider(f, dense);
        }
        if let Some(d) = st.disk() {
            f.icon(g::DISK, 15.0, c.dim);
            f.gap(metric_gap);
            f.sized(&bytes(d.free), "88.8 GB", 12.5, 600, c.text);
        } else {
            f.icon(g::DISK, 15.0, c.dim);
            f.gap(metric_gap);
            f.text("—", 12.5, 600, c.text);
        }
        has_previous = true;
    }
    if st.metric_on(monitor, Island::Network) {
        if has_previous {
            divider(f, dense);
        }
        let (down, up) = st.network_rate();
        f.text("↓", 12.0, 600, c.accent);
        f.gap(if dense { 1.0 } else { 2.0 });
        f.sized(&speed(down), "888 KB/s", 11.5, 400, c.text);
        f.gap(if dense { 2.0 } else { 4.0 });
        f.text("↑", 12.0, 600, c.good);
        f.gap(if dense { 1.0 } else { 2.0 });
        f.sized(&speed(up), "888 KB/s", 11.5, 400, c.text);
        has_previous = true;
    }
    if st.cluster_ai(monitor) {
        if has_previous {
            divider(f, dense);
        }
        ai_limits(f, st, true);
    }
}

fn resource_detail(st: &State, monitor: isize) -> String {
    let ram = st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32;
    let (down, up) = st.network_rate();
    let mut parts = Vec::new();
    if st.metric_on(monitor, Island::Cpu) {
        parts.push(format!("CPU {}", percent(st.stats.cpu)));
    }
    if st.metric_on(monitor, Island::Memory) {
        parts.push(format!("RAM {}", percent(ram)));
    }
    if st.metric_on(monitor, Island::Gpu) {
        parts.push(format!("GPU {}", gpu_value(st).0));
    }
    if st.metric_on(monitor, Island::Disk) {
        let disk = st.disk().map_or_else(|| "—".into(), |d| bytes(d.free));
        parts.push(format!("Disk {disk}"));
    }
    if st.metric_on(monitor, Island::Network) {
        parts.push(format!("↓ {}, ↑ {}", speed(down), speed(up)));
    }
    if st.cluster_ai(monitor) {
        let ai = ai_detail(st);
        if !ai.is_empty() {
            parts.push(ai);
        }
    }
    parts.join(", ")
}

/// Seconds since 1970 in UTC; the state keeps local time.
pub fn utc(_: &State) -> i64 {
    smooth_platform::util::now()
}
pub fn level_color(c: &Palette, level: u8) -> Color {
    match level {
        0 => c.track,
        n => c.accent.alpha([0.35, 0.55, 0.78, 1.0][(n as usize - 1).min(3)]),
    }
}

fn apps(f: &mut Flow, st: &State, ctx: Ctx) {
    let c = f.c;
    let bar = &st.cfg.bar;
    let icon = bar.icon_size;
    let padding = bar.geometry.padding as f32;
    f.gap(padding);
    f.add(bar.start_slot(), |ui, r| {
        let icon = bar.geometry.start_size as f32;
        let a = r.center((r.w - 2.0).min(42.0), r.h - 4.0);
        ui.out.sprites.push(Sprite { key: START.into(), r: a.center(icon, icon), draw: Drawn::Mark, magnify: true });
        let s = ui.spot(a, tr("Start"), 11.0, Act::Toggle(What::Start));
        s.alt = Act::Open(What::Menu(Menu::Tools));
        s.pic = Some(START.into());
    });
    let tasks = st.tasks_on(ctx.monitor);
    let n = tasks.len().min(ctx.apps);
    for t in &tasks[..n] {
        f.add(bar.app_slot(), |ui, r| {
            let name = st.app_name(&t.id);
            let is_tasks = t.id == "smooth:tasks";
            let on = is_tasks || t.windows.contains(&st.active);
            let alert = !is_tasks && st.alert(t);
            let open = if t.windows.is_empty() || is_tasks { String::new() } else { format!(", {}", plural(t.windows.len() as u64, "window", "windows", ["okno", "okna", "okien"])) };
            let folder = t.id.strip_prefix("folder:");
            let s = ui.spot(r.center(r.w - 2.0, r.h - 4.0), &format!("{name}{open}"), 11.0, Act::App(t.id.clone()));
            s.tip = Some(name.clone());
            if is_tasks {
                s.alt = Act::Close;
            } else if let Some(folder) = folder {
                s.alt = Act::Open(What::Menu(Menu::Folder(folder.into())));
            } else {
                s.alt = Act::Open(What::Menu(Menu::App(t.id.clone())));
                s.drag = Some(t.id.clone());
                s.pic = s.drag.clone();
            }
            let icon = rect(r.cx() - icon / 2.0, r.cy() - icon / 2.0 - 1.0, icon, icon);
            let cfg = &st.cfg.bar.buttons;
            let info = st.groups.buttons.get(&t.id);
            let key = st.button_key(&t.id);
            let badge = info
                .filter(|b| !st.cfg.context.presentation && cfg.badges && !b.badge.is_empty())
                .map(|b| b.badge.clone())
                .or_else(|| (cfg.counts && t.windows.len() > 1).then(|| t.windows.len().min(99).to_string()));
            if is_tasks {
                if let Some(b) = st.icon(r"C:\Windows\System32\taskmgr.exe") {
                    ui.out.sprites.push(Sprite { key: t.id.clone(), r: icon, draw: Drawn::Icon(b, 1.0), magnify: true });
                } else {
                    ui.p.icon(g::SPEED, icon, bar.icon_size * 0.8, c.accent);
                }
            } else {
                let draw = if let Some(folder) = folder {
                    let icons = st.folder_on(folder, ctx.monitor).iter().take(4).filter_map(|m| st.icon(&m.id)).collect();
                    Drawn::Folder(icons)
                } else {
                    match ui.st.icon(&t.id) {
                        Some(b) => match (st.profile_avatar(&t.id), badge) {
                            (Some(avatar), _) => Drawn::Avatar(b, avatar),
                            (None, Some(label)) => {
                                let color = st.cfg.bar.grouping.colors.get(key).and_then(|v| Color::parse(v)).unwrap_or_else(|| {
                                    let colors = [0x8ebaff, 0xf8b06c, 0x88e4c0, 0xd0a2ff, 0xf698b9, 0x8ad7f8];
                                    let i = label.bytes().map(|b| b as usize).sum::<usize>() % colors.len();
                                    smooth_core::color::rgb(colors[i])
                                });
                                let left = info.is_some_and(|b| b.icon.to_ascii_lowercase().ends_with(".lnk"));
                                Drawn::Badged(b, label, color, left)
                            }
                            (None, None) => Drawn::Icon(b, 1.0),
                        },
                        None => Drawn::Letter(name),
                    }
                };
                ui.out.sprites.push(Sprite { key: t.id.clone(), r: icon, draw, magnify: true });
            }
            if t.windows.is_empty() || cfg.indicator == Indicator::Off {
                return;
            }
            let minimized = t.windows.iter().all(|h| st.wins.iter().any(|w| w.hwnd == *h && w.minimized));
            let (custom, fallback) = if alert {
                (&cfg.alert_color, c.warn)
            } else if on {
                (&cfg.active_color, c.accent)
            } else if minimized {
                (&cfg.minimized_color, c.faint)
            } else {
                (&cfg.open_color, c.faint)
            };
            let col = Color::parse(custom).unwrap_or(fallback);
            if on || alert {
                match cfg.indicator {
                    Indicator::Highlight => ui.p.fill(r.inset(2.0, 2.0), 10.0, col.alpha(0.26)),
                    Indicator::Outline => ui.p.stroke(r.inset(2.0, 2.0), 10.0, 1.5, col),
                    _ => {}
                }
            }
            if !on || matches!(cfg.indicator, Indicator::Line | Indicator::Dot) {
                let width = if cfg.indicator == Indicator::Dot {
                    if on {
                        6.0
                    } else {
                        4.0
                    }
                } else if on {
                    cfg.indicator_width as f32
                } else if t.windows.len() > 1 {
                    9.0
                } else {
                    4.0
                };
                let height = if cfg.indicator == Indicator::Dot { width } else { cfg.indicator_height as f32 };
                let dot = rect(r.cx() - width / 2.0, r.bottom() - height - cfg.indicator_gap as f32, width, height);
                ui.out.sprites.push(Sprite { key: format!("dot:{}", t.id), r: dot, draw: Drawn::Dot(col), magnify: false });
            }
        });
    }
    if n < tasks.len() || ctx.extra != 0 {
        f.add(bar.app_slot(), |ui, r| {
            let alert = tasks[n..].iter().any(|t| st.alert(t));
            ui.p.icon(g::MORE, r, 16.0, if alert { c.warn } else { c.dim });
            ui.spot(r.center(r.w - 2.0, r.h - 4.0), tr("More apps"), 11.0, Act::Toggle(What::Widget(Island::Apps)));
        });
    }
    f.gap(padding);
}

/// What an agent is up to.
pub fn doing(p: Phase) -> &'static str {
    match p {
        Phase::Question => tr("Waiting for your answer"),
        Phase::Approval => tr("Waiting for your permission"),
        Phase::Failed => tr("Stopped by an error"),
        Phase::Done => tr("Finished"),
        Phase::Working | Phase::Idle => tr("At work"),
    }
}
fn idle_text(st: &State) -> String {
    let tile = &st.cfg.bar.home_tile;
    if st.cfg.context.presentation {
        return greeting(st, false);
    }
    match tile.idle {
        HomeIdle::Date => smooth_core::i18n::long_date(st.today()),
        HomeIdle::Clock => st.clock(minutes(st.now)),
        HomeIdle::Custom if !tile.text.is_empty() => tile.text.clone(),
        _ => greeting(st, tile.show_name),
    }
}

pub fn greeting(st: &State, show_name: bool) -> String {
    let hello = match minutes(st.now) / 60 {
        5..=11 => tr("Good morning"),
        12..=17 => tr("Good afternoon"),
        18..=22 => tr("Good evening"),
        _ => tr("Good night"),
    };
    let name = if st.cfg.general.name.is_empty() { st.user.split(' ').next().unwrap_or("") } else { &st.cfg.general.name };
    if st.cfg.context.presentation || !show_name || name.is_empty() {
        hello.into()
    } else {
        format!("{hello}, {name}")
    }
}
/// The colour of the album cover, if that is wanted and there is one.
pub fn music_color(st: &State) -> Color {
    st.cover.as_ref().and_then(|c| c.2).filter(|_| st.cfg.look.album_colour).unwrap_or(st.pal.accent)
}

/// Where the picture of a screenshot sits in the pill.
pub fn shot_place(st: &State) -> Option<Rect> {
    let p = st.stash.get(st.shot?.id)?.picture?;
    let h = SHOT_H.min(st.cfg.bar.home_height() - 4.0);
    let w = (h * p.w as f32 / p.h.max(1) as f32).clamp(h, 64.0).round();
    Some(rect(SHOT_GAP, (st.cfg.bar.home_height() - h) / 2.0, w, h))
}

fn pill(f: &mut Flow, st: &State) {
    let c = f.c;
    if st.cfg.bar.home_tile.mode == HomeMode::Icon && !matches!(st.pill(), Pill::Shot | Pill::Toast | Pill::Volume | Pill::Code) {
        f.add(st.cfg.bar.home_height(), |ui, r| {
            ui.p.icon(g::HOME, r, 19.0, c.text);
            if st.pill() != Pill::Idle {
                ui.p.circle(r.right() - 11.0, r.y + 11.0, 3.0, c.accent);
            }
        });
        return;
    }
    match st.pill() {
        Pill::Idle => {
            f.gap(18.0);
            f.add(8.0, |ui, r| ui.p.circle(r.cx(), r.cy(), 3.5, c.accent));
            f.gap(9.0);
            f.text(&idle_text(st), 13.5, 600, c.text);
            f.gap(20.0);
        }
        Pill::Agents => {
            let list = st.busy_agents();
            let Some(a) = list.first() else { return };
            let waits = a.phase.waits();
            f.gap(11.0);
            f.add(26.0, |ui, r| match st.t3() {
                Some(a) => ui.picture(&IconRef::App(a.id.clone()), r.center(26.0, 26.0)),
                None => ui.p.icon(g::CODE, r, 16.0, c.dim),
            });
            f.gap(10.0);
            let n = list.len() as u64;
            let title = match n {
                1 => a.title.clone(),
                _ if waits => plural(n, "agent waits for you", "agents wait for you", ["agent czeka na Ciebie", "agenci czekają na Ciebie", "agentów czeka na Ciebie"]),
                _ => plural(n, "agent at work", "agents at work", ["agent pracuje", "agenci pracują", "agentów pracuje"]),
            };
            let w = f.sh.measure(&title, 13.0, 600, None).0.ceil() + 2.0;
            f.add(w.clamp(60.0, 230.0), |ui, r| {
                if n > 1 {
                    return ui.text(&title, r, 13.0, 600, if waits { c.warn } else { c.text });
                }
                ui.text(&title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(doing(a.phase), rect(r.x, 23.0, r.w, 16.0), 11.5, 400, if waits { c.warn } else { c.dim });
            });
            f.gap(18.0);
        }
        Pill::Media => {
            let Some(t) = &st.track else { return };
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                match &st.cover {
                    Some(k) => ui.p.image(&k.1, r, 9.0, 1.0),
                    None => ui.picture(&IconRef::App(t.app.clone()), r),
                }
            });
            f.gap(10.0);
            let w = f.sh.measure(&t.title, 13.0, 600, None).0.max(f.sh.measure(&t.artist, 11.5, 400, None).0).ceil() + 2.0;
            let shown = w.clamp(60.0, 210.0);
            f.add(shown, |ui, r| {
                let full = ui.p.measure(&t.title, 13.0, 600);
                let (title, artist) = if t.artist.is_empty() { (r, None) } else { (rect(r.x, 6.0, r.w, 18.0), Some(rect(r.x, 23.0, r.w, 16.0))) };
                let style = Ui::style(13.0, 600, c.text, Align::Left);
                if full > r.w && st.cfg.look.marquee && st.look.animations {
                    ui.out.marquee = Some((title, t.title.clone(), style));
                } else {
                    ui.p.text(&t.title, title, style);
                }
                if let Some(a) = artist {
                    ui.text(&t.artist, a, 11.5, 400, c.dim);
                }
            });
            f.gap(14.0);
            f.add(26.0, |ui, r| ui.out.wave = Some((r.center(26.0, 20.0), music_color(st))));
            f.gap(16.0);
        }
        Pill::Timer => {
            let Some(t) = &st.timer else { return };
            let left = t.left().as_secs_f32();
            f.gap(10.0);
            f.add(28.0, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), 12.0, 3.0, left / t.total.max(1) as f32, c.accent, c.track);
                ui.p.icon(if t.focus { g::FOCUS } else { g::TIMER }, r, 11.0, c.dim);
            });
            f.gap(10.0);
            f.sized(&countdown(left.ceil() as i64), &countdown(t.total), 15.0, 600, c.text);
            f.gap(8.0);
            f.text(
                if t.paused.is_some() {
                    tr("Paused")
                } else if t.focus {
                    tr("Focus")
                } else {
                    tr("Timer")
                },
                12.5,
                400,
                c.dim,
            );
            f.gap(10.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
                ui.icon_button(r, gl, l, Act::TimerPause);
            });
            f.gap(8.0);
        }
        Pill::Toast => {
            let Some(Toast { note: n, .. }) = &st.toast else { return };
            f.gap(10.0);
            f.add(28.0, |ui, r| match smooth_core::color::Color::parse(&n.body) {
                _ if !n.aumid.is_empty() || n.face.is_some() => ui.sender(n, r.center(28.0, 28.0)),
                Some(picked) => ui.p.fill(r.center(26.0, 26.0), 8.0, picked),
                None if n.app == smooth_core::APP => super::welcome::mark(ui, r.center(24.0, 24.0)),
                None => ui.p.icon(g::BELL, r, 18.0, c.dim),
            });
            f.gap(10.0);
            let title = compact(if n.title.is_empty() { &n.app } else { &n.title }, TOAST_MAX_CHARS);
            let body_text = if n.body.is_empty() { n.app.clone() } else { n.body.replace('\n', " · ") };
            let body = compact(&body_text, TOAST_MAX_CHARS);
            let w = f.sh.measure(&title, 12.5, 600, None).0.max(f.sh.measure(&body, 11.5, 400, None).0).clamp(112.0, 230.0).ceil() + 2.0;
            let w = f.ui.as_ref().map_or(w, |ui| w.min((ui.p.area().w - f.x - 42.0).max(0.0)));
            f.add(w, |ui, r| {
                let (top, bottom) = alert_lines(r);
                ui.text(&title, top, 12.5, 600, c.text);
                ui.text(&body, bottom, 11.5, 400, c.dim);
            });
            f.gap(6.0);
            f.add(26.0, |ui, r| {
                ui.icon_button(r.center(26.0, 26.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
            });
            f.gap(8.0);
        }
        Pill::Shot => {
            let Some((shot, item, place)) = st.shot.and_then(|s| Some((s, st.stash.get(s.id)?, shot_place(st)?))) else { return };
            f.gap(SHOT_GAP);
            f.add(place.w, |ui, r| {
                let r = r.center(place.w, place.h);
                match item.face().and_then(|p| st.icon(&format!("{}{p}", crate::icons::BIG))) {
                    Some(b) if !shot.away => {
                        ui.p.image(&b, r, SHOT_ROUND, 1.0);
                        ui.p.stroke(r, SHOT_ROUND, 1.0, c.line);
                    }
                    // Its place, until it is there.
                    _ => ui.p.fill(r, SHOT_ROUND, c.track),
                }
            });
            f.gap(11.0);
            let (title, sub) = (tr("Screenshot"), tr("Drag it anywhere"));
            let w = f.sh.measure(title, 13.0, 600, None).0.max(f.sh.measure(sub, 11.5, 400, None).0).ceil() + 2.0;
            f.add(w, |ui, r| {
                let (top, bottom) = alert_lines(r);
                ui.text(title, top, 13.0, 600, c.text);
                ui.text(sub, bottom, 11.5, 400, c.dim);
            });
            f.gap(20.0);
        }
        Pill::Code => {
            let Some(k) = &st.code else { return };
            f.gap(18.0);
            f.icon(g::KEY, 14.0, c.dim);
            f.gap(9.0);
            f.text(&spaced(&k.digits), 16.0, 600, c.text);
            f.gap(10.0);
            f.icon(if k.copied { g::CHECK } else { g::COPY }, 14.0, if k.copied { c.good } else { c.dim });
            f.gap(18.0);
        }
        Pill::Volume => {
            let v = if st.sound.muted { 0.0 } else { st.sound.volume };
            f.gap(16.0);
            f.icon(volume_glyph(st), 16.0, c.text);
            f.gap(12.0);
            f.add(130.0, |ui, r| {
                let b = rect(r.x, r.cy() - 3.0, r.w, 6.0);
                ui.p.fill(b, 3.0, c.track);
                ui.p.fill(rect(b.x, b.y, (b.w * v).max(if v > 0.0 { 6.0 } else { 0.0 }), b.h), 3.0, c.accent);
            });
            f.gap(12.0);
            f.sized(&percent(v), "100%", 13.0, 600, c.text);
            f.gap(16.0);
        }
        Pill::Next(i) => {
            let e = &st.events[i];
            let min = (e.start - st.now + 59) / 60;
            f.gap(16.0);
            f.icon(g::CALENDAR, 15.0, c.accent);
            f.gap(10.0);
            let w = f.sh.measure(&e.title, 13.0, 600, None).0.min(210.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(&e.title, r, 13.0, 600, c.text));
            f.gap(8.0);
            f.text(&if min > 0 { format!("{} {min} min", tr("in")) } else { tr("now").to_string() }, 12.5, 400, c.dim);
            f.gap(18.0);
        }
    }
}

/// `482913` → `482 913`.
pub fn spaced(d: &str) -> String {
    let n = d.chars().count();
    if n < 5 || d.contains(['-', ' ']) {
        return d.into();
    }
    d.chars().take(n / 2).chain([' ']).chain(d.chars().skip(n / 2)).collect()
}

/// A one-time code from a notification.
pub fn code(ui: &mut Ui) {
    let Some(k) = &ui.st.code else { return };
    let c = ui.c;
    let mut a = ui.p.area().inset(22.0, 20.0);
    let mut head = a.cut_top(22.0);
    ui.icon_button(head.cut_right(24.0), g::CLOSE, tr("Close"), Act::Close);
    ui.p.icon(g::KEY, head.cut_left(18.0), 14.0, c.dim);
    head.cut_left(8.0);
    ui.text(&format!("{} {}", tr("Code from"), k.from), head, 13.0, 400, c.dim);
    a.cut_top(16.0);
    let row = a.cut_top(60.0);
    let n = k.digits.chars().count();
    let half = if n >= 5 { n / 2 } else { n };
    let (w, gap, mid) = (((row.w - 16.0) / n as f32 - 6.0).min(48.0), 6.0, 14.0);
    let total = n as f32 * w + (n as f32 - 1.0) * gap + if half < n { mid - gap } else { 0.0 };
    let mut x = row.cx() - total / 2.0;
    for (i, ch) in k.digits.chars().enumerate() {
        let r = rect(x, row.y, w, row.h);
        ui.p.fill(r, 13.0, if k.copied { c.good.alpha(0.22) } else { c.card });
        ui.center(&ch.to_string(), r, 28.0, 600, if k.copied { c.good } else { c.text });
        x += w + if i + 1 == half { mid } else { gap };
    }
    let b = a.cut_bottom(38.0);
    let (gl, l) = if k.copied { (g::CHECK, tr("Copied")) } else { (g::COPY, tr("Copy")) };
    ui.button(b, Some(gl), l, if k.copied { Kind::Normal } else { Kind::Primary }, Act::CopyCode);
}

#[cfg(test)]
mod tests {
    #[test]
    fn greeting_does_not_leak_the_system_name_when_turned_off() {
        use super::*;
        let mut st = State::new(Default::default(), smooth_platform::util::system_look());
        st.user = "Example User".into();
        for hour in [2, 5, 11, 12, 17, 18, 22, 23] {
            st.now = hour * 3600;
            let plain = greeting(&st, false);
            assert!(!plain.contains(','));
            assert_eq!(greeting(&st, true), format!("{plain}, Example"));
            st.cfg.context.presentation = true;
            assert_eq!(greeting(&st, true), plain);
            st.cfg.context.presentation = false;
        }
        st.cfg.general.name = "Desk".into();
        st.cfg.bar.home_tile.show_name = false;
        assert!(!idle_text(&st).contains("Desk"));
        assert!(greeting(&st, st.cfg.bar.home_tile.panel_name).ends_with(", Desk"));
    }
    #[test]
    fn codes_are_split_in_half() {
        assert_eq!(super::spaced("482913"), "482 913");
        assert_eq!(super::spaced("1234"), "1234");
        assert_eq!(super::spaced("AB-12-CD"), "AB-12-CD");
    }
    #[test]
    fn toast_text_is_compact_and_unicode_safe() {
        assert_eq!(super::compact("short", 10), "short");
        assert_eq!(super::compact("0123456789ABC", 10), "012345678…");
        assert_eq!(super::compact("Tiếng Việt rất dài", 10), "Tiếng Việ…");
    }
    #[test]
    fn alert_lines_fit_short_and_tall_rows() {
        for height in [32.0, 35.0, 40.0, 46.0, 50.0, 64.0] {
            let area = smooth_core::rect(48.0, 0.0, 80.0, height);
            let (title, body) = super::alert_lines(area);
            assert!(title.y >= area.y && body.bottom() <= area.bottom());
            assert_eq!(title.bottom(), area.cy());
            assert_eq!(body.y, area.cy());
        }
    }
    #[test]
    fn bluetooth_devices_get_useful_icons_from_their_names() {
        assert_eq!(super::automatic_bluetooth_glyph("MX Master 3S"), crate::ui::g::MOUSE);
        assert_eq!(super::automatic_bluetooth_glyph("Keychron K2"), crate::ui::g::KEYBOARD);
        assert_eq!(super::automatic_bluetooth_glyph("AirPods Pro"), crate::ui::g::HEADPHONES);
        assert_eq!(super::automatic_bluetooth_glyph("Xbox Wireless Controller"), crate::ui::g::GAMEPAD);
        assert_eq!(super::automatic_bluetooth_glyph("Pixel 9"), crate::ui::g::PHONE);
        assert_eq!(super::automatic_bluetooth_glyph("L80"), crate::ui::g::BLUETOOTH);
    }
    #[test]
    fn bluetooth_device_icon_override_wins_over_name_detection() {
        use smooth_core::config::BluetoothIcon;
        assert_eq!(super::bluetooth_glyph_with("AirPods Pro", BluetoothIcon::Mouse), crate::ui::g::MOUSE);
        assert_eq!(super::bluetooth_glyph_with("Desk mouse", BluetoothIcon::Headphones), crate::ui::g::HEADPHONES);
        assert_eq!(super::bluetooth_glyph_with("Unknown", BluetoothIcon::Auto), crate::ui::g::BLUETOOTH);
    }
}
