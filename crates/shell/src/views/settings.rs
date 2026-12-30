//! Settings pages use a measured list and a fixed header for preview and undo.
use crate::editor::{Command, Control, Swatch};
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::i18n::tr;
use smooth_core::release::Version;
use smooth_core::usage::Brand;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

mod appearance;
mod apps;
mod compare;
mod context;
mod diagnostics;
pub(crate) mod find;
mod geometry;
mod tray;
mod updates;
mod widget;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::APPS, tr("Taskbar")),
        Page::Context => (g::SCREEN, tr("Screens and rules")),
        Page::Widgets => (g::SPEED, tr("Widgets")),
        Page::Apps => (g::WINDOW, tr("Apps and profiles")),
        Page::SystemTray => (g::BELL, tr("System tray")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, tr("AI limits")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::Diagnostics => (g::SPEED, tr("Diagnostics")),
        Page::Updates => (g::DOWNLOAD, tr("Updates")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let top = nav.cut_top(44.0).inset(0.0, 4.0);
    ui.field(top, Field::FindSetting, tr("Find settings"), Some(g::SEARCH), 13.0);
    if let Some(s) = ui.out.spots.last_mut() {
        s.detail = "Ctrl + F".into();
    }
    nav.cut_top(6.0);
    let row = (nav.h / Page::ALL.len() as f32).min(40.0);
    for x in Page::ALL {
        let r = nav.cut_top(row).inset(0.0, 1.5);
        let on = x == p;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
        if x == Page::Updates && ui.st.update.newer().is_some() {
            ui.p.circle(r.right() - 14.0, r.cy(), 3.5, c.accent);
        }
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(42.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    let e = &ui.st.editor;
    let mut action = |label: &str, kind, cmd: Command| {
        let width = ui.p.measure(label, 12.5, 600) + 26.0;
        ui.button(head.cut_right(width).center(width, 30.0), None, label, kind, cmd.into());
        head.cut_right(6.0);
    };
    if e.failed {
        action(tr("Not saved · Retry"), Kind::Primary, Command::Retry);
    } else if e.previewing() {
        action(if e.deadline.is_some() { tr("Keep changes") } else { tr("Apply") }, Kind::Primary, Command::Apply);
        action(tr("Cancel"), Kind::Normal, Command::Cancel);
    }
    if e.can_undo() && (e.previewing() || matches!(p, Page::Look | Page::Apps | Page::Bar | Page::Widgets | Page::Context | Page::SystemTray)) {
        action(tr("Undo"), Kind::Quiet, Command::Undo);
    }
    if let Some(due) = e.deadline {
        let sec = due.saturating_duration_since(std::time::Instant::now()).as_secs_f32().ceil();
        ui.right(&format!("{sec:.0} s"), head.cut_right(42.0), 12.0, 600, c.dim);
    }
    ui.text(if find::active(ui.st) { tr("Search results") } else { page(p).1 }, head, 20.0, 600, c.text);
    a.cut_top(8.0);
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    rows(&mut List { ui, a, dry: false }, p);
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn highlight(&mut self, label: &str, r: Rect) {
        if self.ui.st.editor.highlight.is_some_and(|(_, target)| tr(target) == label) {
            self.ui.out.ring = Some((r.inset(1.0, 1.0), ROW_RADIUS));
        }
    }
    fn section(&mut self, s: &str) {
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.highlight(s, r);
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl, None).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32, brand: Option<Brand>) -> Option<Rect> {
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.highlight(title, r);
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let mut q = r.inset(ROW_PAD, 0.0);
        if let Some(brand) = brand {
            super::ai::avatar(self.ui, q.cut_left(28.0).center(28.0, 28.0), brand, self.ui.st.cfg.ai.openai);
            q.cut_left(11.0);
        }
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0, None) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        self.pick_with_logo(title, sub, items, None);
    }
    fn pick_with_logo(&mut self, title: &str, sub: &str, items: &[Pick], brand: Option<Brand>) {
        let w = items.iter().map(|i| self.ui.p.measure(i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.card(title, sub, w, brand).map(|r| r.inset(ROW_PAD, 0.0)) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let v: Vec<_> = items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect();
        let from = self.ui.out.spots.len();
        self.ui.segments(r, &v);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn pixels(&mut self, title: &str, value: f32, min: f32, max: f32, slide: Slide) {
        self.range(title, value, min, max, slide, "px");
    }
    fn range(&mut self, title: &str, value: f32, min: f32, max: f32, slide: Slide, unit: &str) {
        if let Some(q) = self.row(title, "", 212.0) {
            let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
            self.ui.slider(slider, (value - min) / (max - min), None, title, slide);
            self.ui.right(&format!("{} {unit}", value.round() as i32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, self.ui.c.text);
        }
    }
    fn adjust(&mut self, title: &str, sub: &str, value: i32, knob: Control, unit: &str) {
        let (min, max) = knob.bounds();
        let w = (self.a.w * 0.49).clamp(182.0, 280.0);
        let Some(mut q) = self.row(title, sub, w) else { return };
        let reset = q.cut_right(28.0).center(26.0, 26.0);
        self.ui.icon_button(reset, g::RESTART, tr("Reset"), Command::ResetValue(knob).into()).detail = title.to_owned();
        let label = format!("{value}{unit}");
        let input = q.cut_right(74.0).center(68.0, 32.0);
        let field = Field::Number(knob);
        if self.ui.st.field == Some(field) {
            self.ui.field(input, field, &label, None, 12.5);
        } else {
            self.ui.button(input, None, &label, Kind::Normal, Act::Field(field)).role = Role::Field;
        }
        if let Some(s) = self.ui.out.spots.last_mut() {
            s.detail = title.into();
        }
        let track = q.cut_right(w - 102.0).inset(6.0, 0.0);
        self.ui.slider(track.center(track.w, 28.0), (value - min) as f32 / (max - min) as f32, None, title, Slide::Adjust(knob));
        if let Some(s) = self.ui.out.spots.last_mut() {
            s.detail = label;
        }
    }
    fn swatch(&mut self, title: &str, sw: Swatch, hint: &str) {
        use smooth_core::color::{rgb, Color};
        let st = self.ui.st;
        let scope = st.editor.scope;
        let cur = sw.value(&st.cfg, scope);
        let Some(mut q) = self.row(title, "", 286.0) else {
            return;
        };
        self.ui.icon_button(q.cut_right(28.0).center(26.0, 26.0), g::RESTART, tr("Reset"), Command::Color(sw, String::new()).into()).detail = title.to_owned();
        self.ui.field(q.cut_right(121.0).center(116.0, 34.0), Field::Hex(sw), hint, None, 13.0);
        if let Some(s) = self.ui.out.spots.last_mut() {
            s.detail = title.into();
        }
        let color = Color::parse(cur).or_else(|| Color::parse(hint)).unwrap_or(self.ui.c.accent);
        let r = q.cut_right(32.0);
        self.ui.p.circle(r.cx(), r.cy(), 10.0, color);
        self.ui.p.ring(r.cx(), r.cy(), 10.5, 1.0, 1.0, self.ui.c.dim, self.ui.c.dim);
        for hex in ["#83ABFF", "#B78CF3", "#46C9B2", "#FFB55F"] {
            let r = q.cut_right(26.0).center(24.0, 24.0);
            let color = Color::parse(hex).unwrap_or(rgb(0x83abff));
            self.ui.p.circle(r.cx(), r.cy(), 8.5, color);
            self.ui.spot(r, hex, 12.0, Command::Color(sw, hex.into()).into()).detail = title.to_owned();
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

mod limits;

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Gpu => tr("Graphics card"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Bluetooth => tr("Bluetooth batteries"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Media => tr("Music"),
        Island::Timer => tr("Timer"),
        Island::Wallpaper => tr("Wallpaper"),
    }
}

pub(super) fn tile(i: Island) -> (char, &'static str) {
    match i {
        Island::Pill => (g::HOME, tr("Home")),
        Island::Apps => (g::APPS, tr("Start + apps")),
        Island::Cpu => (g::CPU, "CPU"),
        Island::Gpu => (g::GPU, "GPU"),
        Island::Memory => (g::MEMORY, "RAM"),
        Island::Disk => (g::DISK, tr("Disk")),
        Island::Network => (g::NETWORK, island_name(i)),
        Island::Bluetooth => (g::BLUETOOTH, island_name(i)),
        Island::Ai => (g::BOLT, island_name(i)),
        Island::Github => (g::CODE, island_name(i)),
        Island::ScreenTime => (g::TIMER, island_name(i)),
        Island::Media => (g::PLAY, tr("Music")),
        Island::Timer => (g::TIMER, tr("Timer")),
        Island::Wallpaper => (g::PICTURE, island_name(i)),
        Island::Tray => (g::UP, island_name(i)),
        Island::Status => (g::CLOCK, island_name(i)),
    }
}

pub(super) fn row_tile(bar: &Bar, i: Island) -> (char, &'static str) {
    if bar.is_cluster(i) {
        (g::CPU, tr("Resource cluster"))
    } else {
        tile(i)
    }
}

pub(super) fn move_tile(item: Island, target: Island) -> Act {
    Act::Set(Rc::new(move |c| c.move_tile(item, target)))
}

fn order_rows(l: &mut List) {
    let cfg = &l.ui.st.cfg;
    let pinned = cfg.tray.align_right;
    let mut order = cfg.bar.arranged(pinned);
    cfg.bar.sort_by_anchor(&mut order, cfg.bar.alignment, pinned);
    let movable = order.iter().take_while(|i| !pinned || !i.system()).count();
    let mut head = l.a.cut_top(46.0).inset(4.0, 0.0);
    if !l.dry {
        let reset = tr("Reset order");
        let w = l.ui.p.measure(reset, 13.0, 600) + 28.0;
        l.ui.button(head.cut_right(w).center(w, 30.0), None, reset, Kind::Normal, Act::Set(Rc::new(|c| c.bar.reset_order())));
        l.ui.text(tr("Order from left to right"), head, 13.0, 600, l.ui.c.text);
    }
    let selected = l.ui.st.arranging;
    let hint;
    l.note(if let Some((item, _)) = selected {
        hint = tr("Move {} to another row. Esc cancels.").replace("{}", row_tile(&cfg.bar, item).1);
        &hint
    } else if cfg.bar.lock_order {
        tr("Taskbar dragging is locked. You can still drag rows or use the arrows here.")
    } else {
        tr("Drag tiles on the taskbar, drag rows here or use the arrows.")
    });
    for (index, &i) in order.iter().enumerate() {
        let row = l.a.cut_top(44.0).inset(0.0, 2.0);
        if l.dry {
            continue;
        }
        let (glyph, name) = row_tile(&cfg.bar, i);
        let ui = &mut *l.ui;
        let c = ui.c;
        let picked = selected.is_some_and(|(source, _)| source == i);
        ui.p.fill(row, 12.0, if picked { c.accent.alpha(0.22) } else { c.card });
        let mut q = row.inset(ROW_PAD, 0.0);
        let grip = q.cut_left(22.0);
        if index < movable && !cfg.bar.locked(i) {
            for y in [-5.0, 0.0, 5.0] {
                for x in [0.0, 5.0] {
                    ui.p.circle(grip.x + x + 1.5, grip.cy() + y, 1.25, c.faint);
                }
            }
            let action = tr("Move {}").replace("{}", name);
            ui.spot(rect(row.x, row.y - 2.0, row.w - 235.0, row.h + 4.0), &action, 12.0, Act::Arrange(i)).detail = tr("Select a row to move it").into();
            if let Some((source, target)) = selected.filter(|(source, target)| source != target && *target == i) {
                let before = order.iter().position(|v| *v == source) > order.iter().position(|v| *v == target);
                let y = if before { row.y - 3.0 } else { row.bottom() + 1.0 };
                ui.p.fill(rect(row.x + 10.0, y, row.w - 20.0, 2.0), 1.0, c.accent);
            }
        }
        ui.p.icon(glyph, q.cut_left(18.0), 15.0, c.accent);
        q.cut_left(12.0);
        ui.icon_button(q.cut_right(36.0).center(30.0, 30.0), g::BRUSH, tr("Tile appearance"), Command::Scope(smooth_core::appearance::Scope::Tile(i)).into()).detail = name.into();
        if index < movable {
            let locked = cfg.bar.locked(i);
            let act = Act::Set(Rc::new(move |c| c.bar.toggle_lock(i)));
            let title = if locked { tr("Unlock position") } else { tr("Lock position") };
            let r = q.cut_right(36.0).center(30.0, 30.0);
            ui.icon_button(r, if locked { g::LOCK } else { g::PIN }, title, act).detail = name.into();
        }
        let toggle = q.cut_right(58.0);
        if !i.fixed() && !i.system() {
            ui.toggle(toggle, 0.0, 11.0, true, name, Act::Set(Rc::new(move |c| c.bar.toggle_widget(i))));
        }
        if index < movable && !cfg.bar.locked(i) {
            let down = q.cut_right(38.0).center(32.0, 32.0);
            let up = q.cut_right(38.0).center(32.0, 32.0);
            let before = (0..index).rev().find(|&k| !cfg.bar.locked(order[k]));
            let after = (index + 1..movable).find(|&k| !cfg.bar.locked(order[k]));
            for (r, glyph, next, title) in [(up, g::UP, before, tr("Move left")), (down, g::DOWN, after, tr("Move right"))] {
                if let Some(to) = next {
                    let s = ui.icon_button(r, glyph, &format!("{name} · {title}"), move_tile(i, order[to]));
                    s.tip = Some(title.into());
                } else {
                    ui.p.icon(glyph, r, 15.0, c.faint.alpha(0.35));
                }
            }
        } else {
            ui.right(if cfg.bar.locked(i) { tr("Locked") } else { tr("Right edge") }, q.cut_right(110.0), 12.0, 400, c.faint);
            if index >= movable {
                ui.p.icon(g::PIN, toggle, 14.0, c.dim);
            }
        }
        let name = if i == Island::Pill && cfg.bar.home_tile.mode == HomeMode::Hidden { tr("Home (hidden)") } else { name };
        ui.text(name, q, 13.5, 400, c.text);
    }
    l.toggle(tr("Lock dragging on the taskbar"), "", cfg.bar.lock_order, |c| c.bar.lock_order ^= true);
    let hidden = Island::ALL.iter().copied().filter(|&i| {
        if cfg.bar.resource_cluster && i.resource() {
            return cfg.bar.is_cluster(i) && cfg.bar.cluster_hidden();
        }
        !i.fixed() && !i.system() && !cfg.bar.shows(i)
    });
    for (n, i) in hidden.enumerate() {
        if n == 0 {
            l.section(tr("Hidden widgets"));
        }
        l.switch(row_tile(&cfg.bar, i).1, "", false, Act::Set(Rc::new(move |c| c.bar.toggle_widget(i))));
    }
}

fn home_popups(l: &mut List) {
    l.toggle(tr("Home popups"), tr("Volume, notifications, screenshots and login codes"), l.ui.st.cfg.bar.home_tile.popups_enabled(), |c| c.bar.home_tile.toggle_popups());
}

fn rows(l: &mut List, p: Page) {
    if find::active(l.ui.st) {
        return find::rows(l);
    }
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::General => {
            l.toggle(tr("Presentation mode"), tr("Hide names, previews, alerts and codes"), cfg.context.presentation, |c| c.context.presentation ^= true);
            l.section(tr("Basics"));
            l.pick(tr("Language"), "", picks!(cfg.general.language, general.language; tr("Automatic") => Lang::Auto, "English" => Lang::En, "Tiếng Việt" => Lang::Vi, "Polski" => Lang::Pl));
            if !cfg.context.presentation {
                l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            }
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, "24 h" => Clock::H24, "12 h" => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.section("Windows");
            l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.section(tr("Game mode"));
            l.toggle(tr("Step aside for games"), tr("Hides everything and lets go of the keyboard while a game is full screen"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
            l.field(tr("Extra game executables"), tr("Full paths or .exe names separated by semicolons"), Field::GamePaths, &cfg.games.exes.join("; "));
        }
        Page::Look => {
            if appearance::rows(l) {
                return;
            }
            l.section(tr("Theme"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.adjust(tr("Panel animation"), tr("Set to 0 to follow motion speed"), cfg.look.panel_ms.into(), Control::PanelTime, " ms");
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Bar => {
            geometry::preview(l);
            l.section(tr("Position"));
            l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
            l.pick(tr("Taskbar alignment"), "", picks!(cfg.bar.alignment, bar.alignment; tr("Left") => Alignment::Left, tr("Center") => Alignment::Center, tr("Right") => Alignment::Right));
            if cfg.bar.geometry.shape == BarShape::Islands {
                let vertical = |v| Rc::new(move |c: &mut Config| c.bar.geometry.vertical = v) as Change;
                l.pick(
                    tr("Vertical alignment"),
                    tr("Align tiles within the taskbar row"),
                    &[
                        (tr("Top"), cfg.bar.geometry.vertical == Vertical::Top, vertical(Vertical::Top)),
                        (tr("Center"), cfg.bar.geometry.vertical == Vertical::Center, vertical(Vertical::Center)),
                        (tr("Bottom"), cfg.bar.geometry.vertical == Vertical::Bottom, vertical(Vertical::Bottom)),
                    ],
                );
            }
            if cfg.bar.alignment == Alignment::Center {
                let row = if cfg.tray.align_right { tr("Main group") } else { tr("Whole row") };
                l.pick(tr("Center on"), "", picks!(cfg.bar.center_apps, bar.center_apps; row => false, tr("Start + apps") => true));
                if cfg.bar.center_apps {
                    l.button(tr("Start + apps position"), tr("Move the app group and keep the other tiles in order"), tr("Balance sides"), Act::BalanceApps);
                }
            }
            l.section(tr("Home position"));
            widget::anchor(l, Island::Pill);
            l.pick(tr("System tray"), "", picks!(cfg.tray.align_right, tray.align_right; tr("With taskbar") => false, tr("Right edge") => true));
            l.adjust(tr("Edge margin"), tr("Distance from the screen edge"), cfg.bar.geometry.margin.into(), Control::Margin, " px");
            l.adjust(tr("Horizontal offset"), tr("Shift the taskbar left or right"), cfg.bar.geometry.offset.into(), Control::Shift, " px");
            l.button(tr("Group Chrome windows"), tr("One icon per app, profile or window"), tr("Configure"), Act::Open(What::Settings(Page::Apps)));
            let home_tile = &cfg.bar.home_tile;
            l.section(tr("Home"));
            l.switch(tr("Show Home tile"), "", home_tile.mode != HomeMode::Hidden, Act::Set(Rc::new(|c| c.bar.home_tile.toggle())));
            home_popups(l);
            if home_tile.mode != HomeMode::Hidden {
                l.pick(
                    tr("Home display"),
                    "",
                    &[
                        (tr("Greeting"), home_tile.mode == HomeMode::Greeting, Rc::new(|c| c.bar.home_tile.select(HomeMode::Greeting))),
                        (tr("Icon only"), home_tile.mode == HomeMode::Icon, Rc::new(|c| c.bar.home_tile.select(HomeMode::Icon))),
                        (tr("Hide when idle"), home_tile.mode == HomeMode::Activity, Rc::new(|c| c.bar.home_tile.select(HomeMode::Activity))),
                    ],
                );
                if home_tile.mode == HomeMode::Greeting {
                    l.pick(
                        tr("When idle"),
                        "",
                        &[
                            (tr("Greeting"), home_tile.idle == HomeIdle::Greeting, Rc::new(|c| c.bar.home_tile.idle = HomeIdle::Greeting)),
                            (tr("Date"), home_tile.idle == HomeIdle::Date, Rc::new(|c| c.bar.home_tile.idle = HomeIdle::Date)),
                            (tr("Clock"), home_tile.idle == HomeIdle::Clock, Rc::new(|c| c.bar.home_tile.idle = HomeIdle::Clock)),
                            (tr("Text"), home_tile.idle == HomeIdle::Custom, Rc::new(|c| c.bar.home_tile.idle = HomeIdle::Custom)),
                        ],
                    );
                    if home_tile.idle == HomeIdle::Custom {
                        l.field(tr("Custom text"), "", Field::HomeText, tr("Home"));
                    }
                    l.toggle(tr("Show name in greeting"), "", home_tile.show_name, |c| c.bar.home_tile.show_name ^= true);
                }
            } else {
                l.note(tr("Right-click Start to open Home. The row uses the space of the hidden tile."));
            }
            if home_tile.popups_enabled() && matches!(home_tile.mode, HomeMode::Hidden | HomeMode::Activity) {
                l.pick(
                    tr("Popup position"),
                    "",
                    &[
                        (tr("System tray"), home_tile.transient == Popups::Tray, Rc::new(|c| c.bar.home_tile.transient = Popups::Tray)),
                        (tr("Center"), home_tile.transient == Popups::Center, Rc::new(|c| c.bar.home_tile.transient = Popups::Center)),
                    ],
                );
            }
            if home_tile.popups_enabled() {
                l.adjust(tr("Volume popup"), "", home_tile.volume_ms.into(), Control::VolumeTime, " ms");
            }
            l.button(tr("Home panel"), "", tr("Configure"), Act::Open(What::Settings(Page::Home)));
            order_rows(l);
            geometry::rows(l);
            l.section(tr("Spacing and details"));
            l.pixels(tr("Space between tiles"), cfg.bar.spacing as f32, Bar::SPACING_MIN as f32, Bar::SPACING_MAX as f32, Slide::Spacing);
            l.toggle(tr("Compact widgets"), tr("Shorter CPU, RAM and disk readings"), cfg.bar.compact_widgets, |c| c.bar.compact_widgets ^= true);
            l.toggle(tr("Resource cluster"), tr("Group CPU, RAM, GPU, Disk, Network and AI limits in one tile"), cfg.bar.resource_cluster, |c| c.bar.resource_cluster ^= true);
            if cfg.bar.resource_cluster {
                l.section(tr("Cluster contents"));
                l.note(tr("Choose which metrics appear inside the resource cluster."));
                widget::anchor(l, Island::Memory);
                for i in Island::RESOURCES {
                    let shown = cfg.bar.resource_shows(i);
                    let name = tile(i).1;
                    l.switch(name, tr("Show in the resource cluster"), shown, Act::Set(Rc::new(move |c| c.bar.toggle_resource(i))));
                }
            }
            l.section(tr("Status icons"));
            l.switch(tr("Network icon"), tr("Show the network status in the system tray"), cfg.tray.network, Act::Set(Rc::new(|c| c.tray.network ^= true)));
            l.switch(tr("Battery icon"), tr("Show battery and charging status in the system tray"), cfg.tray.battery, Act::Set(Rc::new(|c| c.tray.battery ^= true)));
            l.button(tr("More status icons"), tr("Volume, language, clock, notifications and desktop"), tr("Configure"), Act::Open(What::Settings(Page::SystemTray)));
            if cfg.bar.shows(Island::Disk) {
                l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Used space")=>DiskShows::Used, tr("Activity") => DiskShows::Activity));
            }
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            l.section(tr("Multi-display and visibility"));
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            l.pick(
                tr("Hide by itself"),
                tr("Touch the edge of the screen to bring it back"),
                picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
            );
            if cfg.bar.hide == Hide::Never {
                let help = if cfg.general.replace_taskbar { tr("Maximised windows leave room for the taskbar") } else { tr("Requires Replace the taskbar in General") };
                l.toggle(tr("Keep space for the bar"), help, cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true);
            } else {
                l.note(tr("Set Hide by itself to Never to reserve space for the taskbar."));
                if home_tile.popups_enabled() {
                    l.note(tr("The pill still comes out for notifications, codes and the volume."));
                }
            }
            l.section(tr("Apps"));
            l.button(tr("Apps and profiles"), tr("Chrome, window groups and click actions"), tr("Configure"), Act::Open(What::Settings(Page::Apps)));
            l.pixels(tr("App icon size"), cfg.bar.icon_size, Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX, Slide::IconSize);
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Apps => apps::rows(l),
        Page::Widgets => widget::rows(l),
        Page::Context => context::rows(l),
        Page::SystemTray => {
            let t = &cfg.tray;
            l.section(tr("Tray icons"));
            l.pick(tr("Position"), "", picks!(t.align_right, tray.align_right; tr("With taskbar") => false, tr("Right edge") => true));
            l.toggle(tr("Show hidden icons button"), "Win + B", t.chevron, |c| c.tray.chevron ^= true);
            l.pick(tr("Columns"), "", picks!(t.columns, tray.columns; "3" => 3, "4" => 4, "5" => 5, "6" => 6, "7" => 7, "8" => 8));
            l.button(tr("Show on the bar"), tr("Drag icons between the panel and the bar"), tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            tray::icons(l);
            l.section(tr("Quick settings"));
            l.toggle(tr("Keyboard layout"), "Win + Space", t.language, |c| c.tray.language ^= true);
            l.toggle(tr("Touch keyboard"), "", t.touch_keyboard, |c| c.tray.touch_keyboard ^= true);
            l.toggle(tr("Network"), "", t.network, |c| c.tray.network ^= true);
            l.toggle(tr("Volume"), tr("Middle-click to mute"), t.volume, |c| c.tray.volume ^= true);
            if t.volume {
                l.adjust(tr("Volume per scroll"), "", t.volume_step.into(), Control::VolumeStep, "%");
            }
            l.toggle(tr("Battery"), "", t.battery, |c| c.tray.battery ^= true);
            if t.battery {
                l.toggle(tr("Battery percentage"), "", t.battery_percent, |c| c.tray.battery_percent ^= true);
            }
            l.toggle(tr("Bluetooth batteries"), tr("Show mouse and headset battery levels"), t.bluetooth, |c| c.tray.bluetooth ^= true);
            l.section(tr("Bluetooth devices"));
            if st.net.devices.is_empty() {
                l.note(tr("Pair a Bluetooth device in Windows to customize its icon and display name here."));
            }
            for device in &st.net.devices {
                let saved = cfg.bluetooth.devices.get(&device.id);
                let label = saved.filter(|v| !v.label.is_empty()).map_or_else(|| device.name.clone(), |v| v.label.clone());
                let status = if device.connected { tr("Connected") } else { tr("Paired") };
                let sub = device.battery.map_or_else(|| format!("{} · {}", device.name, status), |b| format!("{} · {} · {}%", device.name, status, b));
                l.field(&label, &sub, Field::BluetoothName(bluetooth_key(&device.id)), &label);
                let icon = saved.map_or(BluetoothIcon::Auto, |v| v.icon);
                let id = device.id.clone();
                let pinned = saved.is_some_and(|v| v.pinned);
                l.switch(tr("Show first"), tr("Keep this battery visible when space is limited"), pinned, Act::Set(Rc::new(move |c| c.bluetooth.edit(&id, |v| v.pinned ^= true))));
                let choices = [
                    (tr("Auto"), BluetoothIcon::Auto),
                    (tr("Mouse"), BluetoothIcon::Mouse),
                    (tr("Keyboard"), BluetoothIcon::Keyboard),
                    (tr("Headphones"), BluetoothIcon::Headphones),
                    (tr("Speaker"), BluetoothIcon::Speaker),
                    (tr("Gamepad"), BluetoothIcon::Gamepad),
                    (tr("Phone"), BluetoothIcon::Phone),
                    (tr("Bluetooth"), BluetoothIcon::Bluetooth),
                ];
                let items = choices.map(|(title, choice)| {
                    let id = device.id.clone();
                    let act: Change = Rc::new(move |c| c.bluetooth.edit(&id, |v| v.icon = choice));
                    (title, icon == choice, act)
                });
                l.pick(tr("Icon"), tr("Choose the icon shown for this device on the Taskbar and in Quick settings."), &items);
            }
            l.toggle(tr("Privacy indicators"), tr("Microphone, camera and location"), t.privacy, |c| c.tray.privacy ^= true);
            l.section(tr("Calendar and notifications"));
            l.toggle(tr("Date and time"), "", t.clock, |c| c.tray.clock ^= true);
            if t.clock {
                l.pick(tr("Clock layout"), "", picks!(t.two_rows, tray.two_rows; tr("One row") => false, tr("Two rows") => true));
                l.toggle(tr("Show seconds"), "", t.seconds, |c| c.tray.seconds ^= true);
                tray::clock(l);
            }
            l.toggle(tr("Notification bell"), "Win + N", t.bell, |c| c.tray.bell ^= true);
            l.toggle(tr("Show desktop"), tr("Select the far corner of the bar"), t.show_desktop, |c| c.tray.show_desktop ^= true);
            if t.show_desktop {
                l.adjust(tr("Desktop corner width"), "", t.corner.into(), Control::Corner, " px");
            }
            tray::order(l);
        }
        Page::Home => {
            let tile = &cfg.bar.home_tile;
            l.button(tr("Home"), tr("Greeting, icon or hide completely"), tr("Taskbar"), Act::Open(What::Settings(Page::Bar)));
            home_popups(l);
            l.toggle(tr("Show name in Home panel"), "", tile.panel_name, |c| c.bar.home_tile.panel_name ^= true);
            l.section(tr("Home activity on the bar"));
            l.toggle(tr("Music"), "", tile.player, |c| c.bar.home_tile.player ^= true);
            if tile.player && tile.mode != HomeMode::Activity {
                l.toggle(tr("Keep paused music"), "", tile.paused, |c| c.bar.home_tile.paused ^= true);
            }
            l.toggle(tr("Timer and focus"), "", tile.timer, |c| c.bar.home_tile.timer ^= true);
            l.toggle(tr("Upcoming events"), "", tile.events, |c| c.bar.home_tile.events ^= true);
            l.toggle("T3 Code", "", tile.agents, |c| c.bar.home_tile.agents ^= true);
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            home_popups(l);
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            if cfg.bar.home_tile.popups_enabled() {
                l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
                l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; "4 s" => 4, "6 s" => 6, "10 s" => 10, "20 s" => 20));
                l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            }
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.readings.get(&crate::quota::Source::T3).is_some_and(|r| r.plans.is_some()) { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+B, Win+N, Win+S, Win+X"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Type to filter. Hover for × or press Del to close a window."), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            let volume = if cfg.bar.home_tile.popups_enabled() { tr("The pill shows the volume instead of the Windows bubble") } else { tr("Adjust volume with Home popups off") };
            l.toggle(tr("Volume keys"), volume, cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + B", tr("Apps in the background")),
                ("Win + X", tr("Windows tools")),
                ("Win + N", tr("Calendar and notifications")),
                ("Win + Space", tr("Keyboard layout")),
                ("Win + V", tr("What you copied")),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Ai => limits::rows(l),
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Use an HTTPS address or a local .ics file"), Field::Calendar, "https://…");
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, codes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            if cfg.feeds.clipboard {
                l.pick(tr("History size"), tr("Texts and file lists"), picks!(cfg.feeds.remember, feeds.remember; "50" => 50, "150" => 150, "500" => 500));
                l.pick(tr("Clear unpinned items"), "", picks!(cfg.feeds.forget_days, feeds.forget_days; tr("Never") => 0, tr("1 day") => 1, tr("7 days") => 7, tr("30 days") => 30));
                l.note(tr("Windows encrypts your history and new pictures for this account. Opening, editing, showing or dragging a picture as a file makes it a regular PNG."));
            }
            l.section(tr("What goes online"));
            if cfg!(feature = "msi") {
                l.note(tr("Automatic checks ask GitHub for the latest stable release. You can turn them off in Updates."));
                l.note(tr("Optional online features include weather, calendars, GitHub activity, web searches and custom usage limits."));
            } else {
                l.note(tr("GitHub is asked for new versions, unless you switch that off. The rest only if you switch it on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub. Web searches open in your browser."));
            }
            l.note(tr("When enabled, Antigravity checks your quotas online using the account signed in to the agy CLI."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::Diagnostics => diagnostics::rows(l),
        Page::Updates => updates::rows(l),
        Page::About => {
            l.section(smooth_core::APP);
            let title = format!("{} {}", tr("Version"), Version::own());
            let detail = st.update.newer().map_or_else(|| tr("Stable releases").into(), |r| tr("Smooth Pro {} is available").replace("{}", &r.version.to_string()));
            l.button(&title, &detail, tr("Updates"), Act::Open(What::Settings(Page::Updates)));
            if cfg!(feature = "msi") {
                l.button("MSI x64", tr("Managed by Windows Installer"), tr("Open Installed apps"), Act::Url("ms-settings:appsfeatures".into()));
            }
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button("Lobe Icons", "© 2023 LobeHub · MIT", tr("Copy licence"), Act::Copy(include_str!("../../res/LobeIcons.LICENSE.txt").into()));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 321.0) else { return };
    let c = l.ui.c;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    if let Some(name) = crate::jobs::local_calendar(u).and_then(std::path::Path::file_name) {
        return name.to_string_lossy().into_owned();
    }
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
