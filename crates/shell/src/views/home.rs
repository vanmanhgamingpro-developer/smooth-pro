//! The pill's main panel: music, timer, things kept, the day.
use super::bar::{greeting, music_color};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::date::{clock, countdown, minutes};
use smooth_core::i18n::{capital, long_date, month, tr, weekday_short};
use smooth_core::stash::StashKind;
use smooth_core::{rect, Rect};

const W: f32 = 456.0;
const PAD: f32 = 18.0;
const HEADER: f32 = 50.0;
const HEADER_GAP: f32 = 12.0;
const FRAME: f32 = PAD * 2.0 + HEADER + HEADER_GAP;
const MEDIA: f32 = 116.0;
const TIMER: f32 = 52.0;
const TABS: f32 = 36.0;
const LIST: f32 = 186.0;
const GAP: f32 = 10.0;
const TODO_INPUT: f32 = 36.0;
const TODO_GAP: f32 = 6.0;
const DAY_ROW: f32 = 40.0;
const EVENT_ROW: f32 = 40.0;
const EVENT_LIMIT: usize = 4;

fn tabs(st: &State) -> impl Iterator<Item = Tab> {
    let h = &st.cfg.home;
    [(h.stash, Tab::Stash), (h.todo, Tab::Todo), (h.notifications, Tab::Notes)].into_iter().filter_map(|(enabled, t)| enabled.then_some(t))
}
/// The tab on show; the chosen one may have been switched off.
fn tab(st: &State) -> Option<Tab> {
    tabs(st).find(|&t| t == st.tab).or_else(|| tabs(st).next())
}
fn weeks(st: &State, full: bool) -> usize {
    if !full {
        return 1;
    }
    let first = smooth_core::date::Date::new(st.day.y, st.day.m, 1);
    let start = first.week_start(st.cfg.general.week_starts_monday);
    ((first.days() - start.days()) as usize + first.month_len() as usize).div_ceil(7)
}
pub(super) fn calendar_height(st: &State, full: bool) -> f32 {
    let events = st.appointments(st.day).take(EVENT_LIMIT).count().max(1);
    34.0 + 22.0 + weeks(st, full) as f32 * DAY_ROW + 8.0 + events as f32 * EVENT_ROW + 8.0 + EVENT_ROW
}

fn has_media(st: &State) -> bool {
    st.cfg.home.media && !st.cfg.context.presentation && st.track.is_some()
}

fn content_height(st: &State) -> f32 {
    let mut height = 0.0;
    if has_media(st) {
        height += MEDIA + GAP;
    }
    if st.cfg.home.timer {
        height += TIMER + GAP;
    }
    if tabs(st).next().is_some() {
        height += TABS + GAP + LIST + GAP;
    }
    if st.cfg.home.calendar {
        height += calendar_height(st, st.month);
    }
    height
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let limit = ctx.h - (st.margin(ctx.monitor) + crate::layout::MARGIN).max(24.0);
    (W, (FRAME + content_height(st)).min(limit.max(1.0)))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(HEADER);
    a.cut_top(HEADER_GAP);
    let set = head.cut_right(36.0);
    ui.icon_button(set.center(34.0, 34.0), g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General)));
    if let Some(r) = st.update.newer() {
        let b = head.cut_right(36.0).center(30.0, 30.0);
        ui.p.fill(b, 15.0, c.accent.alpha(0.18));
        ui.p.icon(g::DOWNLOAD, b, 14.0, c.accent);
        ui.spot(b, &tr("Update to {}").replace("{}", &r.version.to_string()), 15.0, Act::Open(What::Update));
        head.cut_right(8.0);
    }
    let time = st.clock(minutes(st.now));
    let w = ui.p.measure(&time, 30.0, 600) + 6.0;
    ui.right(&time, head.cut_right(w), 30.0, 600, c.text);
    head.cut_right(10.0);
    ui.text(&greeting(st, st.cfg.bar.home_tile.panel_name), rect(head.x, head.y + 2.0, head.w, 26.0), 19.0, 600, c.text);
    ui.text(&capital(&long_date(st.today())), rect(head.x, head.y + 28.0, head.w, 18.0), 12.5, 400, c.dim);

    // A floating panel may be shorter than the requested size after the bar is placed.
    if let Some(height) = scroll_height(st, a.h) {
        ui.out.body = Some((a, height));
        ui.out.scroll_panel = true;
    } else {
        content(ui, a, false);
    }
}

fn scroll_height(st: &State, available: f32) -> Option<f32> {
    let height = content_height(st);
    (height > available).then_some(height)
}

fn content(ui: &mut Ui, mut a: Rect, scrolling: bool) {
    let st = ui.st;
    if has_media(st) {
        media(ui, a.cut_top(MEDIA));
        a.cut_top(GAP);
    }
    if st.cfg.home.timer {
        timer(ui, a.cut_top(TIMER));
        a.cut_top(GAP);
    }
    if let Some(on) = tab(st) {
        let count = rows(st, on);
        let range = if scrolling { page(st.home_page, count, on) } else { 0..count };
        tab_strip(ui, a.cut_top(TABS), on, &range, count);
        a.cut_top(GAP);
        let mut list = a.cut_top(LIST);
        a.cut_top(GAP);
        let input = (on == Tab::Todo).then(|| {
            let field = list.cut_bottom(TODO_INPUT);
            list.cut_bottom(TODO_GAP);
            field
        });
        if count == 0 {
            match on {
                Tab::Stash => ui.empty(list, g::STASH, tr("Nothing here yet"), tr("What you copy waits here for you")),
                Tab::Todo => ui.empty(list, g::TODO, tr("All done"), tr("Write down what you must not forget")),
                Tab::Notes if st.notes_denied => {
                    ui.empty(rect(list.x, list.y, list.w, list.h - 40.0), g::BELL, tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"));
                    let b = rect(list.cx() - 80.0, list.bottom() - 44.0, 160.0, 32.0);
                    ui.button(b, None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-notifications".into()));
                }
                Tab::Notes => ui.empty(list, g::BELL, tr("No notifications"), tr("Enjoy the quiet")),
            }
        } else {
            let height = range.len() as f32 * row_height(on) + footer(on);
            if scrolling {
                draw_rows(ui, list.cut_top(height), on, range);
            } else {
                ui.out.body = Some((list, height));
            }
        }
        if let Some(r) = input {
            ui.field(r, Field::Todo, tr("Add a to-do"), Some(g::ADD), 13.0);
        }
    }
    if st.cfg.home.calendar {
        calendar(ui, a, st.month);
    }
}

fn tab_strip(ui: &mut Ui, mut strip: Rect, on: Tab, range: &std::ops::Range<usize>, count: usize) {
    let (st, c) = (ui.st, ui.c);
    let navigation = (range.len() < count).then(|| {
        let nav = strip.cut_right(102.0);
        strip.cut_right(6.0);
        nav
    });
    let width = (strip.w - 3.0) / tabs(st).count() as f32 - 11.0;
    let items: Vec<_> = tabs(st)
        .map(|t| {
            let (name, short, n) = match t {
                Tab::Stash => (tr("Stash"), tr("Stash"), 0),
                Tab::Todo => (tr("To do"), tr("Tasks"), st.todos.iter().filter(|t| !t.done).count()),
                Tab::Notes => (tr("Notifications"), tr("Alerts"), st.unread()),
            };
            let label = |text: &str| if n > 0 { format!("{text}  {n}") } else { text.to_string() };
            let mut title = label(name);
            if name != short && ui.p.measure(&title, 12.5, 600) > width {
                title = label(short);
            }
            (title, t == on, Act::Tab(t))
        })
        .collect();
    ui.segments(strip, &items);
    let Some(mut nav) = navigation else { return };
    let back = nav.cut_left(30.0);
    let next = nav.cut_right(30.0);
    let index = range.start / page_size(on);
    if range.start > 0 {
        ui.icon_button(back, g::LEFT, tr("Previous page"), Act::HomePage(index - 1));
    }
    if range.end < count {
        ui.icon_button(next, g::RIGHT, tr("Next page"), Act::HomePage(index + 1));
    }
    ui.center(&format!("{}/{}", index + 1, count.div_ceil(page_size(on))), nav, 11.5, 500, c.dim);
}

pub(crate) fn player_name(st: &State, app: &str) -> String {
    if app.is_empty() {
        return tr("Automatic").into();
    }
    if smooth_platform::media::is_spotify(app) {
        return "Spotify".into();
    }
    if let Some(a) = st.app(app) {
        return a.name.clone();
    }
    let name = smooth_platform::util::file_stem(app);
    match name.to_ascii_lowercase().as_str() {
        "msedge" => "Edge".into(),
        "chrome" => "Chrome".into(),
        "firefox" => "Firefox".into(),
        "brave" => "Brave".into(),
        _ => name,
    }
}

pub(super) fn media(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let tint = music_color(st);
    ui.p.fill_gradient(r, 18.0, &[(0.0, tint.alpha(0.26)), (1.0, tint.alpha(0.07))], true);
    let mut a = r.inset(12.0, 12.0);
    let mut left = a.cut_left(100.0);
    let mut source = left.cut_bottom(26.0);
    let cover = left.center(64.0, 64.0);
    match &st.cover {
        Some(k) => ui.p.image(&k.1, cover, 13.0, 1.0),
        None => {
            ui.p.fill(cover, 13.0, c.track);
            ui.picture(&IconRef::App(t.app.clone()), cover.center(44.0, 44.0));
        }
    }
    let preferred = smooth_platform::media::source_id(&st.cfg.home.media_source);
    let current = player_name(st, &t.app);
    let automatic = !smooth_platform::media::source_id(&t.app).eq_ignore_ascii_case(preferred);
    let label = if automatic { format!("{current} · {}", tr("Automatic")) } else { current.clone() };
    let name = player_name(st, preferred);
    let tip = format!("{label}\n{} · {name}", tr("Preferred player"));
    let spot = ui.spot(source, &label, 10.0, Act::Open(What::Menu(Menu::MediaSources)));
    spot.tip = Some(tip);
    spot.detail = tr("Preferred player").into();
    let short = if current == "Microsoft Edge" { "Edge" } else { &current };
    let w = (ui.p.measure(short, 12.0, 600) + 22.0).min(source.w);
    source = source.center(w, 26.0);
    ui.p.icon(g::DOWN, source.cut_right(16.0), 11.0, c.dim);
    ui.center(short, source, 12.0, 600, if automatic { c.dim } else { c.accent });
    a.cut_left(8.0);
    let mut top = a.cut_top(EVENT_ROW);
    if smooth_platform::media::is_spotify(&t.app) || st.players.iter().any(|p| smooth_platform::media::is_spotify(&p.app)) {
        let b = top.cut_right(30.0);
        let spotify = smooth_platform::media::is_spotify(&t.app);
        ui.icon_button(
            rect(b.x, b.y, 28.0, 28.0),
            if spotify { g::LINK } else { g::CAST },
            if spotify { tr("Open Spotify") } else { tr("Switch to Spotify") },
            if spotify { Act::Url("spotify:".into()) } else { Act::Set(std::rc::Rc::new(|c| c.home.media_source = "Spotify".into())) },
        )
        .tip = Some(if spotify { tr("Open Spotify") } else { tr("Switch to Spotify") }.into());
    }
    ui.text(&t.title, rect(top.x, top.y, top.w, 21.0), 14.5, 600, c.text);
    ui.text(if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist }, rect(top.x, top.y + 20.0, top.w, 18.0), 12.5, 400, c.dim);
    let mut keys = a.cut_bottom(32.0);
    let now = t.now();
    if t.duration > 0.0 {
        let line = rect(a.x, a.y + 3.0, a.w, 14.0);
        let bar = rect(line.x, line.cy() - 2.0, line.w, 4.0);
        let v = (now / t.duration) as f32;
        ui.p.fill(bar, 2.0, c.track);
        ui.p.fill(rect(bar.x, bar.y, (bar.w * v).max(4.0), 4.0), 2.0, tint);
        if t.can_seek {
            ui.p.circle(bar.x + bar.w * v, bar.cy(), 5.0, tint.mix(c.text, 0.3));
            let s = ui.spot(line, tr("Position"), 0.0, Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.glow = None;
            s.value = v;
        }
        let w = 56.0;
        ui.text(&countdown(now as i64), keys.cut_left(w), 11.5, 400, c.dim);
        ui.right(&countdown(t.duration as i64), keys.cut_right(w), 11.5, 400, c.dim);
    }
    use smooth_platform::media::Cmd;
    transport_keys(ui, keys, t.playing, t.can_prev.then_some(Cmd::Prev), Some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
}

pub(super) fn transport_keys(
    ui: &mut Ui,
    keys: Rect,
    playing: bool,
    prev: Option<smooth_platform::media::Cmd>,
    toggle: Option<smooth_platform::media::Cmd>,
    next: Option<smooth_platform::media::Cmd>,
) {
    let c = ui.c;
    let m = keys.center(128.0, 32.0);
    let [p, k, n] = [0.0, 48.0, 96.0].map(|x| rect(m.x + x, m.y, 32.0, 32.0));
    if let Some(cmd) = prev {
        ui.icon_button(p, g::PREV, tr("Previous"), Act::Media(cmd));
    }
    if let Some(cmd) = toggle {
        ui.p.circle(k.cx(), k.cy(), 16.0, c.text);
        let ink = if c.dark { smooth_core::color::rgb(0x111114) } else { smooth_core::color::Color::WHITE };
        ui.p.icon(if playing { g::PAUSE } else { g::PLAY }, k, 14.0, ink);
        ui.spot(k, if playing { tr("Pause") } else { tr("Play") }, 16.0, Act::Media(cmd));
    }
    if let Some(cmd) = next {
        ui.icon_button(n, g::NEXT, tr("Next"), Act::Media(cmd));
    }
}

pub(super) fn timer(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mut a = r.inset(10.0, 9.0);
    if let Some(t) = &st.timer {
        let left = t.left().as_secs_f32();
        let ring = a.cut_left(34.0);
        ui.p.ring(ring.cx(), ring.cy(), 13.0, 3.2, left / t.total.max(1) as f32, c.accent, c.track);
        a.cut_left(10.0);
        ui.text(&countdown(left.ceil() as i64), a.cut_left(86.0), 20.0, 600, c.text);
        ui.icon_button(a.cut_right(34.0), g::CLOSE, tr("End"), Act::TimerStop);
        a.cut_right(4.0);
        let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
        ui.icon_button(a.cut_right(34.0), gl, l, Act::TimerPause);
        ui.text(if t.focus { tr("Focus: alerts are quiet") } else { tr("Timer") }, a, 12.5, 400, c.dim);
        return;
    }
    let focus = a.cut_right(118.0);
    let m = st.cfg.home.focus_minutes;
    ui.button(focus, Some(g::FOCUS), &format!("{} {m}", tr("Focus")), Kind::Primary, Act::Focus);
    a.cut_right(8.0);
    for n in [15, 5] {
        ui.button(a.cut_right(if n > 9 { 62.0 } else { 55.0 }), None, &format!("{n} min"), Kind::Normal, Act::Timer(n * 60)).label = format!("{} {n} min", tr("Timer"));
        a.cut_right(6.0);
    }
    ui.spot(a, tr("Set a timer"), 10.0, Act::Field(Field::Timer)).role = Role::Field;
    ui.p.icon(g::TIMER, a.cut_left(20.0), 15.0, c.dim);
    a.cut_left(6.0);
    ui.edit(a, Field::Timer, tr("Timer: 1h 30…"), 13.0);
}

fn rows(st: &State, t: Tab) -> usize {
    match t {
        Tab::Stash => st.stash.items.len(),
        Tab::Todo => st.todos.len(),
        Tab::Notes => st.notes.len(),
    }
}
fn row_height(t: Tab) -> f32 {
    match t {
        Tab::Stash => 46.0,
        Tab::Todo => 36.0,
        Tab::Notes => 62.0,
    }
}
pub fn ago(st: &State, utc: i64) -> String {
    let s = (super::bar::utc(st) - utc).max(0);
    match s {
        0..=59 => tr("now").into(),
        60..=3599 => format!("{} min", s / 60),
        3600..=86399 => format!("{} h", s / 3600),
        _ => smooth_core::i18n::plural((s / 86400) as u64, "day", "days", ["dzień", "dni", "dni"]),
    }
}

fn footer(t: Tab) -> f32 {
    if t == Tab::Todo {
        0.0
    } else {
        34.0
    }
}

// A long clipboard must not put the calendar hundreds of rows below the fold.
// Use pages only when the whole panel needs the single scroll region.
fn page_size(t: Tab) -> usize {
    let available = if t == Tab::Todo { LIST - TODO_INPUT - TODO_GAP } else { LIST - footer(t) };
    (available / row_height(t)) as usize
}

fn page(index: usize, count: usize, t: Tab) -> std::ops::Range<usize> {
    let size = page_size(t);
    let start = index.min(count.saturating_sub(1) / size) * size;
    start..(start + size).min(count)
}

pub fn body(ui: &mut Ui, scroll_panel: bool) {
    let a = ui.p.area();
    if scroll_panel {
        content(ui, a, true);
    } else if let Some(on) = tab(ui.st) {
        draw_rows(ui, a, on, 0..rows(ui.st, on));
    }
}

fn draw_rows(ui: &mut Ui, mut a: Rect, t: Tab, range: std::ops::Range<usize>) {
    let (st, c) = (ui.st, ui.c);
    let h = row_height(t);
    match t {
        Tab::Stash => {
            if range.start == 0 {
                if let [more, clear] = a.cut_top(34.0).center(a.w.min(340.0), 28.0).columns(2, 8.0)[..] {
                    ui.button(more, None, tr("Show everything"), Kind::Quiet, Act::Open(What::Clips));
                    ui.button(clear, None, tr("Clear everything"), Kind::Quiet, Act::StashClear);
                }
            }
            for i in &st.stash.items[range] {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let title = super::clips::title(i);
                let sub = if matches!(i.kind, StashKind::Code { .. }) { super::clips::about(i) } else { String::new() };
                let s = ui.spot(hit, &format!("{}: {title}", tr("Copy")), 12.0, Act::StashCopy(i.id));
                s.alt = Act::Open(What::Menu(Menu::Stash(i.id)));
                s.take = Some(i.id);
                r.cut_left(6.0);
                super::clips::tile(ui, i, r.cut_left(34.0).center(34.0, 34.0), 9.0);
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Delete"), Act::StashDelete(i.id));
                if i.pinned {
                    ui.p.icon(g::PIN, r.cut_right(20.0), 12.0, c.accent);
                }
                ui.right(&ago(st, i.at), r.cut_right(58.0), 11.5, 400, c.faint);
                r.cut_right(8.0);
                if sub.is_empty() {
                    ui.text(&title, r, 13.0, 400, c.text);
                } else {
                    ui.text(&title, rect(r.x, r.y + 5.0, r.w, 20.0), 14.0, 600, c.text);
                    ui.text(&sub, rect(r.x, r.y + 24.0, r.w, 16.0), 11.5, 400, c.dim);
                }
            }
        }
        Tab::Todo => {
            for i in range {
                let t = &st.todos[i];
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let s = ui.spot(hit, &t.text, 10.0, Act::TodoDone(i));
                s.role = Role::Toggle(t.done);
                r.cut_left(8.0);
                let b = r.cut_left(20.0).center(18.0, 18.0);
                if t.done {
                    ui.p.fill(b, 6.0, c.accent);
                    ui.p.icon(g::CHECK, b, 11.0, c.on_accent);
                } else {
                    ui.p.stroke(b, 6.0, 1.6, c.faint);
                }
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::TodoDelete(i));
                ui.text(&t.text, r, 13.0, 400, if t.done { c.faint } else { c.text });
            }
        }
        Tab::Notes => notifications(ui, a, range),
    }
}

pub(super) fn notifications(ui: &mut Ui, mut a: Rect, range: std::ops::Range<usize>) {
    if ui.st.cfg.context.presentation {
        ui.center(tr("Presentation mode"), a.cut_top(42.0), 13.0, 500, ui.c.dim);
        return;
    }
    let (st, c) = (ui.st, ui.c);
    if !st.notes.is_empty() {
        ui.button(a.cut_top(34.0).center(170.0, 28.0), None, tr("Clear everything"), Kind::Quiet, Act::NotesClear);
    }
    let h = row_height(Tab::Notes);
    for n in &st.notes[range] {
        let mut r = a.cut_top(h);
        let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
        ui.spot(hit, &format!("{}: {}. {}", n.whole_sender(), n.title, n.body), 12.0, Act::NoteOpen(n.id));
        r.cut_left(8.0);
        ui.sender(n, r.cut_left(34.0).center(32.0, 32.0));
        r.cut_left(10.0);
        ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
        ui.right(&ago(st, n.at), rect(r.right() - 60.0, r.y + 8.0, 56.0, 16.0), 11.5, 400, c.faint);
        ui.text(&n.title, rect(r.x, r.y + 6.0, r.w - 64.0, 20.0), 13.0, 600, c.text);
        let body = if n.body.is_empty() {
            n.whole_sender()
        } else if let Some(source) = &n.source {
            format!("{source} · {}", n.body.replace('\n', " "))
        } else {
            n.body.replace('\n', " ")
        };
        ui.p.text(&body, rect(r.x, r.y + 25.0, r.w, 32.0), smooth_compose::TextStyle { size: 12.0, weight: 400, align: Align::Left, color: c.dim, wrap: true });
    }
}

/// Prefer the entire agenda. On a short screen, keep at least the month or
/// the selected day visible without pushing the date buttons out of reach.
pub fn calendar_target(out: &Out, height: f32, viewport: f32) -> Option<Rect> {
    let heading = out.spots.iter().find(|s| matches!(s.act, Act::Month))?.r;
    let mut target = rect(heading.x, heading.y, heading.w, height - heading.y);
    if target.h + 48.0 > viewport {
        let day = |s: &&Spot| matches!((&s.act, &s.role), (Act::Day(_), Role::Radio(_)));
        let last = out.spots.iter().rfind(day)?;
        target.h = last.r.bottom() - heading.y;
        if target.h + 48.0 > viewport {
            return out.spots.iter().filter(day).find(|s| matches!(s.role, Role::Radio(true))).map(|s| s.r);
        }
    }
    Some(target)
}

pub(super) fn calendar(ui: &mut Ui, mut a: Rect, full: bool) {
    let (st, c) = (ui.st, ui.c);
    let monday = st.cfg.general.week_starts_monday;
    let today = st.today();
    let mut head = a.cut_top(34.0);
    let step = |n: i64| Act::Day(if full { st.day.add_months(n as i32) } else { st.day.add(n * 7) });
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::RIGHT, tr("Later"), step(1));
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::LEFT, tr("Earlier"), step(-1));
    if st.day != today {
        ui.button(head.cut_right(68.0).inset(2.0, 3.0), None, tr("Today"), Kind::Normal, Act::Day(today));
    }
    let title = format!("{} {}", month(st.day.m), st.day.y);
    let w = ui.p.measure(&title, 14.0, 600) + 34.0;
    let mut t = head.cut_left(w);
    ui.spot(t.inset(-4.0, 3.0), tr("Whole month"), 9.0, Act::Month).role = Role::Toggle(full);
    ui.p.icon(g::DOWN, t.cut_right(20.0), 10.0, c.dim);
    ui.text(&title, t, 14.0, 600, c.text);

    let first = if full { smooth_core::date::Date::new(st.day.y, st.day.m, 1) } else { st.day }.week_start(monday);
    let names = a.cut_top(22.0).columns(7, 4.0);
    for (i, r) in names.into_iter().enumerate() {
        ui.center(weekday_short(first.add(i as i64).weekday()).trim_end_matches('.'), r, 11.5, 400, c.faint);
    }
    for week in 0..weeks(st, full) {
        for (i, r) in a.cut_top(DAY_ROW).inset(0.0, 1.0).columns(7, 4.0).into_iter().enumerate() {
            let d = first.add((week * 7 + i) as i64);
            let on = d == st.day;
            let q = r.center(36.0, 36.0);
            if on {
                ui.p.fill(q, 12.0, c.accent);
            } else if d == today {
                ui.p.stroke(q, 12.0, 1.5, c.accent);
            }
            let col = if on {
                c.on_accent
            } else if full && d.m != st.day.m {
                c.faint
            } else {
                c.text
            };
            ui.center(&d.d.to_string(), rect(q.x, q.y - 1.0, q.w, q.h - 4.0), 13.5, 600, col);
            let n = st.appointments(d).take(3).count();
            for k in 0..n {
                ui.p.circle(q.cx() + (k as f32 - (n as f32 - 1.0) / 2.0) * 5.0, q.bottom() - 6.5, 1.7, if on { c.on_accent } else { c.accent });
            }
            ui.spot(q, &long_date(d), 12.0, Act::Day(d)).role = Role::Radio(on);
        }
    }
    a.cut_top(8.0);
    let list = st.agenda(st.day);
    if list.is_empty() {
        ui.text(tr("Nothing planned"), a.cut_top(EVENT_ROW).inset(4.0, 0.0), 13.0, 400, c.dim);
    }
    for (i, AgendaItem { start, end, title, place, own, link }) in list.iter().take(EVENT_LIMIT).enumerate() {
        let mut r = a.cut_top(EVENT_ROW).inset(0.0, 2.0);
        ui.p.fill(r, 11.0, c.card);
        let all_day = end - start >= 86400 || minutes(*start) == 0 && (own.is_some() || end > start && minutes(*end) == 0);
        let past = if all_day { st.day < today } else { *end.max(start) < st.now };
        ui.p.fill(rect(r.x + 7.0, r.y + 8.0, 3.0, r.h - 16.0), 1.5, if past { c.faint } else { c.accent });
        r.cut_left(18.0);
        let when = if all_day { tr("All day").to_string() } else { clock(minutes(*start), st.h24()) };
        ui.text(&when, r.cut_left(62.0), 12.5, 600, c.dim);
        if let Some(k) = own {
            ui.icon_button(r.cut_right(32.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::EventDelete(*k));
        }
        if let Some(url) = link {
            let label = tr("Join meeting");
            ui.icon_button(r.cut_right(32.0).center(26.0, 26.0), g::LINK, label, Act::Url((*url).into())).tip = Some(label.into());
        }
        if i + 1 == EVENT_LIMIT && list.len() > EVENT_LIMIT {
            ui.right(&format!("+{}", list.len() - EVENT_LIMIT), r.cut_right(34.0).inset(6.0, 0.0), 12.0, 600, c.dim);
        }
        let w = ui.p.measure(title, 13.0, 400).min(r.w);
        ui.text(title, r, 13.0, 400, if past { c.dim } else { c.text });
        if !place.is_empty() && r.w - w > 60.0 {
            ui.text(place, rect(r.x + w + 10.0, r.y, r.w - w - 18.0, r.h), 12.0, 400, c.faint);
        }
    }
    a.cut_top(8.0);
    let hint = if st.day == today { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
    ui.field(a.cut_top(EVENT_ROW), Field::Agenda, hint, Some(g::ADD), 13.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::config::{Config, Lang};
    use smooth_core::date::Date;
    use smooth_platform::util::SystemLook;

    fn home() -> (State, Ctx) {
        let look = SystemLook { dark: true, transparency: true, animations: true, h24: true, language: Lang::Vi, accent: None };
        let mut st = State::new(Config::first_run(), look);
        st.cfg.general.week_starts_monday = true;
        st.cfg.home.calendar = true;
        st.cfg.home.timer = true;
        st.cfg.home.todo = true;
        st.tab = Tab::Todo;
        st.month = true;
        st.day = Date::new(2026, 12, 29);
        (st, Ctx { monitor: 1, w: 1920.0, h: 1080.0, wrapped: 0, extra: 0, apps: 10 })
    }

    #[test]
    fn home_reserves_the_full_add_event_field() {
        let (st, ctx) = home();
        let before_calendar = PAD + 50.0 + 12.0 + 52.0 + 10.0 + 36.0 + 10.0 + LIST + 10.0;
        let day_grid = 34.0 + 22.0 + 5.0 * 40.0;
        let field = size(&st, ctx).1 - before_calendar - day_grid - 8.0 - 40.0 - 8.0 - PAD;
        assert_eq!(field, 40.0);
    }

    #[test]
    fn clipped_home_scrolls_the_complete_month_after_placement() {
        let (mut st, mut ctx) = home();
        ctx.w = 1280.0;
        ctx.h = 720.0;
        st.cfg.home.media = true;
        st.track = Some(smooth_platform::media::Track {
            app: "Player".into(),
            title: "Track".into(),
            artist: String::new(),
            cover: None,
            playing: true,
            position: 0.0,
            duration: 90.0,
            at: std::time::Instant::now(),
            can_next: false,
            can_prev: false,
            can_seek: false,
            sources: 1,
        });
        let requested = size(&st, ctx);
        let placed = crate::layout::popover(&st, ctx, rect(30.0, 0.0, 40.0, 40.0), requested);
        assert!(placed.h < requested.1);
        for height in [requested.1, placed.h] {
            let total = scroll_height(&st, height - FRAME).unwrap();
            let before_calendar = MEDIA + GAP + TIMER + GAP + TABS + GAP + LIST + GAP;
            assert_eq!(total - before_calendar, 352.0);
        }
        // Even a panel that would fit before placement may need to scroll afterwards.
        st.cfg.home.media = false;
        ctx.h = 810.0;
        let requested = size(&st, ctx);
        let placed = crate::layout::popover(&st, ctx, rect(30.0, 0.0, 40.0, 40.0), requested);
        assert_eq!(scroll_height(&st, requested.1 - FRAME), None);
        assert_eq!(scroll_height(&st, placed.h - FRAME), Some(requested.1 - FRAME));
        st.month = false;
        assert_eq!(scroll_height(&st, placed.h - FRAME), None);
    }

    #[test]
    fn calendar_height_keeps_every_week_and_the_visible_events() {
        let (mut st, _) = home();
        for (monday, month, rows) in [(true, (2021, 2), 4), (false, (2021, 2), 5), (true, (2026, 12), 5), (false, (2026, 8), 6)] {
            st.cfg.general.week_starts_monday = monday;
            st.day = Date::new(month.0, month.1, 15);
            for events in 0..=6 {
                st.own = (0..events).map(|i| smooth_core::store::OwnEvent { title: format!("Event {i}"), start: st.day.at(600 + i) }).collect();
                let fixed = 112.0 + events.clamp(1, 4) as f32 * 40.0;
                assert_eq!(calendar_height(&st, true), fixed + rows as f32 * 40.0);
                assert_eq!(calendar_height(&st, false), fixed + 40.0);
            }
        }
    }

    #[test]
    fn long_lists_keep_every_item_reachable_and_clamp_after_deletion() {
        for t in [Tab::Stash, Tab::Todo, Tab::Notes] {
            let slots = page_size(t);
            let count = 155usize;
            let mut seen = Vec::new();
            for i in 0..count.div_ceil(slots) {
                let range = page(i, count, t);
                let input = if t == Tab::Todo { TODO_INPUT + TODO_GAP } else { 0.0 };
                assert!(range.len() as f32 * row_height(t) + footer(t) + input <= LIST);
                seen.extend(range);
            }
            assert_eq!(seen, (0..count).collect::<Vec<_>>());
            assert_eq!(page(55, slots + 1, t), slots..slots + 1);
            assert_eq!(page(55, slots, t), 0..slots);
            assert_eq!(page(55, 0, t), 0..0);
        }
    }
}
