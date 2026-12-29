//! The panels that open above the smaller islands.
use super::bar::*;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::Island;
use smooth_core::date::{span, Date};
use smooth_core::i18n::{capital, tr, weekday, weekday_short};
use smooth_core::{rect, Rect};
use smooth_platform::media::{Button, Cmd, Player};
use smooth_platform::wins::Win;

const PAD: f32 = 18.0;
const TOP: usize = 6;
const TRANSPORT: f32 = 44.0;
const RESOURCE_CARD_H: f32 = 60.0;
const RESOURCE_CARD_GAP: f32 = 6.0;
/// One window among those of an app.
pub const PREVIEW: (f32, f32) = (230.0, 170.0);

fn preview_grid(st: &State, ctx: Ctx, n: usize) -> (usize, f32, f32) {
    let width = (st.cfg.bar.buttons.thumbnail_size as f32 + 6.0).min((ctx.w - 44.0).max(64.0));
    let cols = (n.min(4)).min(((ctx.w - 44.0) / width).floor() as usize).max(1);
    (cols, width, (width - 6.0) * PREVIEW.1 / PREVIEW.0 + 6.0)
}
pub fn size(st: &State, ctx: Ctx, w: &What) -> (f32, f32) {
    let max = ctx.h - 90.0;
    match w {
        What::Weather => (400.0, 376.0),
        What::Windows(id) => {
            let n = st.windows_on(id, ctx.monitor).len().max(1);
            let (cols, width, height) = preview_grid(st, ctx, n);
            let keys = if preview_player(st, id).is_some() { TRANSPORT } else { 0.0 };
            (cols as f32 * width + 20.0, (n.div_ceil(cols) as f32 * height + 20.0 + keys).min(max))
        }
        What::Widget(i) => match i {
            Island::Memory if st.cfg.bar.resource_cluster => {
                let rows = resource_cards(st).len().max(1).div_ceil(2);
                let gaps = rows.saturating_sub(1) as f32 * RESOURCE_CARD_GAP;
                (500.0, PAD * 2.0 + 34.0 + rows as f32 * RESOURCE_CARD_H + gaps + 54.0)
            }
            Island::Memory | Island::Cpu => (340.0, PAD * 2.0 + 30.0 + 92.0 + 34.0 + TOP as f32 * 38.0),
            Island::Network => (340.0, PAD * 2.0 + 30.0 + 150.0 + 66.0),
            Island::Disk => (330.0, PAD * 2.0 + 34.0 + st.stats.disks.len().max(1) as f32 * 72.0 + 40.0),
            Island::Ai => (414.0, (PAD * 2.0 + super::ai::height(st)).min(max).min(620.0)),
            Island::Media => (420.0, 152.0),
            Island::Timer => (410.0, 94.0),
            Island::Github => (400.0, 260.0),
            Island::ScreenTime => (350.0, PAD * 2.0 + 40.0 + 60.0 + 118.0 + 8.0 + 6.0 * 38.0),
            Island::Wallpaper => (440.0, 460.0f32.min(max)),
            Island::Apps => {
                let n = more(st, ctx).len().max(1);
                let cols = ((ctx.w - 44.0) / 84.0).floor().clamp(1.0, 5.0) as usize;
                (cols as f32 * 84.0 + 24.0, (n.div_ceil(cols) as f32 * 86.0 + 70.0).min(max))
            }
            _ => (300.0, 200.0),
        },
        _ => (300.0, 200.0),
    }
}

fn title(ui: &mut Ui, a: &mut Rect, s: &str, right: &str) {
    let mut h = a.cut_top(24.0);
    a.cut_top(6.0);
    let w = ui.p.measure(right, 12.5, 400) + 4.0;
    ui.right(right, h.cut_right(w), 12.5, 400, ui.c.dim);
    ui.text(s, h, 15.0, 600, ui.c.text);
}

pub fn draw(ui: &mut Ui, w: &What) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let i = match w {
        What::Weather => return weather(ui, a),
        What::Windows(id) => return app_windows(ui, id),
        What::Carried(h) => {
            if let Some(w) = st.wins.iter().find(|w| w.hwnd == *h) {
                preview(ui, w, ui.p.area(), false, None);
            }
            return;
        }
        What::Widget(i) => *i,
        _ => return,
    };
    match i {
        Island::Memory if st.cfg.bar.resource_cluster => resource_panel(ui, a),
        Island::Memory => {
            let s = &st.stats;
            let v = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 } else { 0.0 };
            title(ui, &mut a, tr("Memory"), &format!("{} / {}", bytes(s.mem_used), bytes(s.mem_total)));
            big(ui, &mut a, v, tr("in use"));
            top(ui, a, true);
        }
        Island::Cpu => {
            title(ui, &mut a, tr("Processor"), "");
            let mut r = a.cut_top(80.0);
            a.cut_top(12.0);
            ui.card(r);
            r = r.inset(14.0, 12.0);
            ui.text(&percent(st.stats.cpu), r.cut_left(86.0), 26.0, 600, c.text);
            let mut h: Vec<f32> = st.cpu.iter().copied().collect();
            while h.len() < 60 {
                h.insert(0, 0.0);
            }
            ui.p.chart(r, &h, 2.0, load_color(&c, st.stats.cpu), true);
            top(ui, a, false);
        }
        Island::Network => {
            title(ui, &mut a, tr("Network"), if st.net.name.is_empty() { tr("Not connected") } else { &st.net.name });
            let r = a.cut_top(138.0);
            a.cut_top(12.0);
            ui.card(r);
            let peak = st.traffic.iter().flat_map(|t| [t.0, t.1]).fold(64.0 * 1024.0, f32::max);
            for (k, col) in [(0, c.accent), (1, c.good)] {
                let mut h: Vec<f32> = st.traffic.iter().map(|t| if k == 0 { t.0 } else { t.1 } / peak).collect();
                while h.len() < 60 {
                    h.insert(0, 0.0);
                }
                ui.p.chart(r.inset(12.0, 16.0), &h, 2.0, col, k == 0);
            }
            ui.right(&speed(peak as f64), rect(r.x, r.y + 5.0, r.w - 10.0, 14.0), 10.5, 400, c.faint);
            for (r, (l, v, col)) in a.columns(2, 10.0).into_iter().zip([(tr("Download"), st.stats.down, c.accent), (tr("Upload"), st.stats.up, c.good)]) {
                ui.card(r);
                ui.p.circle(r.x + 17.0, r.y + 21.0, 4.0, col);
                ui.text(l, rect(r.x + 28.0, r.y + 11.0, r.w - 34.0, 18.0), 12.0, 400, c.dim);
                ui.text(&speed(v), rect(r.x + 14.0, r.y + 31.0, r.w - 20.0, 22.0), 15.0, 600, c.text);
            }
        }
        Island::Disk => {
            title(ui, &mut a, tr("Disks"), "");
            a.cut_top(4.0);
            for d in &st.stats.disks {
                let r = a.cut_top(72.0).inset(0.0, 4.0);
                ui.card(r);
                let mut q = r.inset(14.0, 11.0);
                let name = if d.label.is_empty() { format!("{} {}:", tr("Disk"), d.letter) } else { format!("{} ({}:)", d.label, d.letter) };
                let mut t = q.cut_top(20.0);
                ui.right(&format!("{} {} · {} {}", percent(d.busy), tr("active"), bytes(d.free), tr("free")), t.cut_right(180.0), 12.0, 400, c.dim);
                ui.text(&name, t, 13.0, 600, c.text);
                let b = rect(q.x, q.bottom() - 10.0, q.w, 7.0);
                let v = 1.0 - d.free as f32 / d.total.max(1) as f32;
                ui.p.fill(b, 3.5, c.track);
                ui.p.fill(rect(b.x, b.y, (b.w * v).max(7.0), b.h), 3.5, load_color(&c, v));
                ui.spot(r, &name, 16.0, Act::Url(format!("{}:\\", d.letter)));
            }
            a.cut_top(6.0);
            ui.button(a.cut_top(34.0), None, tr("Free up space"), Kind::Normal, Act::Url("ms-settings:storagesense".into()));
        }
        Island::Ai => super::ai::panel(ui, a),
        Island::Github => github(ui, a),
        Island::Timer => super::home::timer(ui, a),
        Island::Media if st.track.is_some() && !st.cfg.context.presentation => super::home::media(ui, a),
        Island::Media => {
            let foot = a.cut_bottom(36.0);
            a.cut_bottom(10.0);
            ui.center(tr("Nothing playing"), a, 13.0, 400, c.dim);
            ui.button(foot, Some(g::PLAY), tr("Open Spotify"), Kind::Normal, Act::Url("spotify:".into()));
        }
        Island::ScreenTime => screen(ui, a),
        Island::Wallpaper => {
            title(ui, &mut a, tr("Wallpaper"), "");
            a.cut_top(4.0);
            let foot = a.cut_bottom(34.0);
            a.cut_bottom(10.0);
            ui.button(foot, None, tr("Personalisation"), Kind::Normal, Act::Url("ms-settings:personalization-background".into()));
            ui.out.body = Some((a, st.wallpapers.len().div_ceil(3) as f32 * 88.0));
        }
        Island::Apps => {
            let mut inner = ui.p.area().inset(12.0, 12.0);
            let input = inner.cut_top(36.0);
            ui.field(input, Field::FindApp, tr("Find apps and widgets"), Some(g::SEARCH), 13.0);
            inner.cut_top(10.0);
            let items = more(st, ui.ctx);
            let cols = (inner.w / 84.0).floor().max(1.0) as usize;
            if items.is_empty() {
                ui.center(tr("No results"), inner, 13.0, 400, c.dim);
            } else {
                ui.out.body = Some((inner, items.len().div_ceil(cols) as f32 * 86.0));
            }
        }
        _ => {}
    }
}

fn resource_panel(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let c = ui.c;
    title(ui, &mut a, tr("Resources"), tr("Live"));
    a.cut_top(8.0);
    let cards = resource_cards(st);
    if cards.is_empty() {
        ui.center(tr("No resources selected"), a.cut_top(66.0), 13.0, 400, c.dim);
        return;
    }
    let rows = cards.len().div_ceil(2);
    let grid = a.cut_top(rows as f32 * RESOURCE_CARD_H + rows.saturating_sub(1) as f32 * RESOURCE_CARD_GAP);
    let cells = grid.columns(2, 8.0);
    for (index, card) in cards.into_iter().enumerate() {
        let column = index % 2;
        let row = index / 2;
        let r = rect(cells[column].x, grid.y + row as f32 * (RESOURCE_CARD_H + RESOURCE_CARD_GAP), cells[column].w, RESOURCE_CARD_H);
        ui.p.fill(r, 14.0, c.card);
        ui.p.icon(card.glyph, rect(r.x + 12.0, r.y + 10.0, 24.0, 20.0), 14.0, c.accent);
        ui.text(&card.label, rect(r.x + 44.0, r.y + 7.0, r.w - 56.0, 18.0), 12.0, 600, c.dim);
        match card.value {
            ResourceCardValue::Ai => resource_limits(ui, r),
            ResourceCardValue::Text(value) => {
                ui.right(&value, rect(r.x + 12.0, r.y + 28.0, r.w - 24.0, 20.0), 15.0, 600, load_color(&c, card.fraction.unwrap_or(0.0)));
            }
            ResourceCardValue::Network { down, up } => {
                let y = r.y + 29.0;
                let half = r.w * 0.5;
                ui.text("↓", rect(r.x + 12.0, y, 14.0, 18.0), 11.5, 600, c.accent);
                ui.right(&down, rect(r.x + 27.0, y, half - 31.0, 18.0), 11.5, 500, c.text);
                ui.text("↑", rect(r.x + half + 1.0, y, 14.0, 18.0), 11.5, 600, c.good);
                ui.right(&up, rect(r.x + half + 16.0, y, half - 28.0, 18.0), 11.5, 500, c.text);
            }
        }
        if let Some(fraction) = card.fraction {
            let track = rect(r.x + 12.0, r.bottom() - 5.0, r.w - 24.0, 2.0);
            ui.p.fill(track, 1.0, c.track);
            ui.p.fill(rect(track.x, track.y, track.w * fraction.clamp(0.0, 1.0), track.h), 1.0, load_color(&c, fraction));
        }
    }
    a.cut_top(10.0);
    ui.button(a.cut_top(34.0), Some(g::SPEED), tr("Task Manager"), Kind::Normal, Act::Open(What::Tasks));
}

pub fn tasks_size(ctx: Ctx) -> (f32, f32) {
    (700.0_f32.min(ctx.w - 24.0), 580.0_f32.min(ctx.h - 90.0))
}

fn filtered_tasks(st: &State) -> Vec<&smooth_platform::stats::Process> {
    let q = st.draft(Field::FindTasks).trim().to_ascii_lowercase();
    st.top
        .iter()
        .filter(|p| {
            if q.is_empty() {
                return true;
            }
            let name = st.app_name(&p.exe).to_ascii_lowercase();
            let exe = p.exe.to_ascii_lowercase();
            name.contains(&q) || exe.contains(&q)
        })
        .collect()
}

pub fn tasks_draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(34.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    head.cut_right(6.0);
    ui.button(head.cut_right(116.0).center(116.0, 30.0), None, "taskmgr.exe", Kind::Quiet, Act::Url("taskmgr.exe".into()));
    ui.text(tr("Task Manager"), head, 17.0, 600, c.text);
    a.cut_top(10.0);

    let ram = st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32;
    let disk = st.stats.disks.iter().map(|d| d.busy).fold(0.0_f32, f32::max);
    let (down, up) = st.network_rate();
    let stats_row = a.cut_top(48.0).columns(4, 8.0);
    let cards = [
        ("CPU", percent(st.stats.cpu), Some(st.stats.cpu)),
        (tr("Memory"), percent(ram), Some(ram)),
        (tr("Disk"), percent(disk), Some(disk)),
        (tr("Network"), format!("↓{} ↑{}", speed(down), speed(up)), None),
    ];
    for (r, (label, val, frac)) in stats_row.into_iter().zip(cards) {
        ui.p.fill(r, 12.0, c.card);
        ui.text(label, rect(r.x + 12.0, r.y + 6.0, r.w - 24.0, 16.0), 11.5, 600, c.dim);
        let col = frac.map_or(c.text, |f| load_color(&c, f));
        ui.text(&val, rect(r.x + 12.0, r.y + 22.0, r.w - 24.0, 20.0), 13.0, 600, col);
    }
    a.cut_top(10.0);

    let mut tools = a.cut_top(36.0);
    let sort_box = tools.cut_right(160.0);
    tools.cut_right(8.0);
    ui.field(tools, Field::FindTasks, tr("Find apps and widgets"), Some(g::SEARCH), 13.0);
    ui.segments(sort_box, &[("CPU".into(), !st.tasks_by_memory, Act::SortTasks(false)), (tr("Memory").into(), st.tasks_by_memory, Act::SortTasks(true))]);
    a.cut_top(10.0);

    let mut cols = a.cut_top(22.0).inset(10.0, 0.0);
    cols.cut_right(32.0);
    ui.right(tr("Memory"), cols.cut_right(88.0), 11.5, 600, c.dim);
    ui.right("CPU", cols.cut_right(72.0), 11.5, 600, c.dim);
    ui.text(tr("Apps"), cols, 11.5, 600, c.dim);
    a.cut_top(4.0);

    let count = filtered_tasks(st).len();
    if count == 0 {
        ui.center(tr("No results"), a, 13.0, 400, c.dim);
    } else {
        ui.out.body = Some((a, count as f32 * 44.0));
    }
}

pub fn tasks_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for p in filtered_tasks(st) {
        let r = a.cut_top(44.0).inset(0.0, 2.0);
        ui.p.fill(r, 11.0, c.card);
        let mut row = r.inset(10.0, 0.0);
        ui.picture(&IconRef::App(p.exe.clone()), row.cut_left(22.0).center(20.0, 20.0));
        row.cut_left(10.0);
        let end = row.cut_right(30.0).center(26.0, 26.0);
        ui.icon_button(end, g::CLOSE, tr("End task"), Act::EndProcess(p.pid));
        ui.right(&bytes(p.memory), row.cut_right(88.0), 12.5, 500, c.text);
        ui.right(&share(p.cpu), row.cut_right(72.0), 12.5, 600, load_color(&c, p.cpu));
        let name = if p.count > 1 { format!("{} ({})", st.app_name(&p.exe), p.count) } else { st.app_name(&p.exe) };
        ui.text(&name, row, 13.0, 500, c.text);
    }
}

fn resource_limits(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut content = r.inset(12.0, 7.0);
    let mut head = content.cut_top(19.0);
    ui.p.icon(g::RIGHT, head.cut_right(12.0), 10.0, c.dim);
    let plans: Vec<_> = on_bar(st).take(3).collect();
    if plans.is_empty() {
        ui.text(tr("Open panel"), content, 12.5, 400, c.dim);
    } else {
        for ((p, w), mut cell) in plans.iter().zip(content.columns(plans.len(), 6.0)) {
            super::ai::logo(ui, cell.cut_left(19.0).center(19.0, 19.0), p);
            cell.cut_left(4.0);
            let used = w.used / 100.0;
            if plans.len() == 1 {
                ui.text(&p.name, cell.cut_left(cell.w - 52.0), 12.5, 500, c.text);
            }
            ui.text(&percent(st.cfg.ai.shown(used)), cell, 12.5, 600, if used > 0.8 { load_color(&c, used) } else { c.text });
        }
    }
    let spot = ui.spot(r, tr("AI limits"), 14.0, Act::Open(What::Widget(Island::Ai)));
    spot.detail = ai_detail(st);
    spot.tip = (!spot.detail.is_empty()).then(|| spot.detail.clone());
}

struct ResourceCard {
    label: String,
    value: ResourceCardValue,
    glyph: char,
    fraction: Option<f32>,
}

enum ResourceCardValue {
    Text(String),
    Network { down: String, up: String },
    Ai,
}

fn resource_cards(st: &State) -> Vec<ResourceCard> {
    let mut cards = Vec::new();
    let ram = st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32;
    if st.cfg.bar.resource_shows(Island::Cpu) {
        cards.push(ResourceCard { label: "CPU".into(), value: ResourceCardValue::Text(percent(st.stats.cpu)), glyph: g::CPU, fraction: Some(st.stats.cpu) });
    }
    if st.cfg.bar.resource_shows(Island::Memory) {
        cards.push(ResourceCard { label: "RAM".into(), value: ResourceCardValue::Text(percent(ram)), glyph: g::MEMORY, fraction: Some(ram) });
    }
    if st.cfg.bar.resource_shows(Island::Disk) {
        let disk = st.disk().map_or_else(|| "—".into(), |d| bytes(d.free));
        let used = st.disk().map_or(0.0, |d| 1.0 - d.free as f32 / d.total.max(1) as f32);
        cards.push(ResourceCard { label: tr("Disk").into(), value: ResourceCardValue::Text(disk), glyph: g::DISK, fraction: Some(used) });
    }
    if st.cfg.bar.resource_shows(Island::Network) {
        let (down, up) = st.network_rate();
        cards.push(ResourceCard { label: tr("Network").into(), value: ResourceCardValue::Network { down: speed(down), up: speed(up) }, glyph: g::NETWORK, fraction: None });
    }
    if st.cluster_ai() {
        cards.push(ResourceCard { label: tr("AI limits").into(), value: ResourceCardValue::Ai, glyph: g::BOLT, fraction: None });
    }
    cards
}

fn big(ui: &mut Ui, a: &mut Rect, v: f32, what: &str) {
    let c = ui.c;
    let r = a.cut_top(80.0);
    a.cut_top(12.0);
    ui.card(r);
    let mut q = r.inset(16.0, 0.0);
    let ring = q.cut_left(56.0);
    ui.p.ring(ring.cx(), ring.cy(), 24.0, 6.0, v, load_color(&c, v), c.track);
    q.cut_left(16.0);
    ui.text(&percent(v), rect(q.x, q.cy() - 25.0, q.w, 32.0), 26.0, 600, c.text);
    ui.text(what, rect(q.x, q.cy() + 7.0, q.w, 18.0), 12.5, 400, c.dim);
}

/// Small loads with a digit after the point, or everything would be 0%.
fn share(v: f32) -> String {
    let p = v * 100.0;
    let s = if p < 9.95 { format!("{p:.1}%") } else { format!("{p:.0}%") };
    if smooth_core::i18n::decimal_comma() {
        s.replace('.', ",")
    } else {
        s
    }
}
fn top(ui: &mut Ui, mut a: Rect, memory: bool) {
    let (st, c) = (ui.st, ui.c);
    ui.text(if memory { tr("Takes the most memory") } else { tr("Works the hardest") }, a.cut_top(28.0), 12.5, 600, c.dim);
    a.cut_top(6.0);
    for p in st.top.iter().take(TOP) {
        let mut r = a.cut_top(38.0);
        ui.picture(&IconRef::App(p.exe.clone()), r.cut_left(26.0).center(24.0, 24.0));
        r.cut_left(10.0);
        ui.right(&if memory { bytes(p.memory) } else { share(p.cpu) }, r.cut_right(74.0), 12.5, 600, c.text);
        ui.text(&st.app_name(&p.exe), r, 13.0, 400, c.text);
    }
}

fn weather(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(w) = &st.weather else { return };
    let town = st.cfg.weather.town.as_ref().map_or("", |t| t.name.as_str());
    let mut h = a.cut_top(64.0);
    ui.p.text(sky_glyph(w.sky, w.day), h.cut_left(60.0), Ui::style(42.0, 400, c.text, smooth_compose::Align::Left));
    h.cut_left(8.0);
    ui.text(&degrees(st, w.temp), h.cut_left(84.0), 38.0, 600, c.text);
    ui.right(town, rect(h.x, h.y + 10.0, h.w, 22.0), 15.0, 600, c.text);
    ui.right(sky_name(w.sky), rect(h.x, h.y + 32.0, h.w, 18.0), 12.5, 400, c.dim);
    a.cut_top(8.0);
    let row = a.cut_top(24.0).columns(3, 4.0);
    for (r, (l, v)) in row.into_iter().zip([(tr("Feels like"), degrees(st, w.feels)), (tr("Wind"), format!("{:.0} km/h", w.wind)), (tr("Humidity"), format!("{:.0}%", w.humidity))]) {
        let lw = ui.p.measure(l, 12.0, 400) + 5.0;
        ui.text(l, r, 12.0, 400, c.faint);
        ui.text(&v, rect(r.x + lw, r.y, r.w - lw, r.h), 12.0, 600, c.dim);
    }
    a.cut_top(10.0);
    let hours = a.cut_top(92.0);
    ui.card(hours);
    for (r, (h, t, s, rain)) in hours.inset(8.0, 8.0).columns(7, 0.0).into_iter().zip(w.hours.iter().step_by(2)) {
        ui.center(&st.clock(*h as i64 * 60), rect(r.x, r.y, r.w, 16.0), 10.8, 400, c.faint);
        ui.p.text(sky_glyph(*s, (6..21).contains(h)), rect(r.x, r.y + 18.0, r.w, 24.0), Ui::style(17.0, 400, c.text, smooth_compose::Align::Center));
        ui.center(&degrees(st, *t), rect(r.x, r.y + 43.0, r.w, 18.0), 13.0, 600, c.text);
        ui.center(&if *rain >= 10.0 { format!("{rain:.0}%") } else { String::new() }, rect(r.x, r.y + 61.0, r.w, 14.0), 10.5, 400, c.accent);
    }
    a.cut_top(10.0);
    let (lo, hi) = w.days.iter().take(5).fold((f32::MAX, f32::MIN), |m, d| (m.0.min(d.1), m.1.max(d.2)));
    for (n, (d, l, h, s)) in w.days.iter().take(5).enumerate() {
        let mut r = a.cut_top(27.0);
        let name = if n == 0 { tr("Today").to_string() } else { capital(weekday(d.weekday())) };
        ui.text(&name, r.cut_left(108.0), 13.0, 400, c.text);
        ui.p.text(sky_glyph(*s, true), r.cut_left(34.0), Ui::style(15.0, 400, c.text, smooth_compose::Align::Center));
        ui.right(&degrees(st, *l), r.cut_left(38.0), 12.5, 400, c.dim);
        ui.right(&degrees(st, *h), r.cut_right(36.0), 12.5, 600, c.text);
        let b = rect(r.x + 10.0, r.cy() - 2.5, r.w - 14.0, 5.0);
        let k = (hi - lo).max(1.0);
        ui.p.fill(b, 2.5, c.track);
        ui.p.fill_gradient(rect(b.x + b.w * (l - lo) / k, b.y, (b.w * (h - l) / k).max(5.0), 5.0), 2.5, &[(0.0, c.accent), (1.0, c.warn)], true);
    }
}
fn sky_name(s: smooth_core::feeds::Sky) -> &'static str {
    use smooth_core::feeds::Sky::*;
    match s {
        Clear => tr("Clear"),
        Partly => tr("Partly cloudy"),
        Cloudy => tr("Cloudy"),
        Fog => tr("Fog"),
        Rain => tr("Rain"),
        Snow => tr("Snow"),
        Storm => tr("Storm"),
    }
}

fn github(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let user = &st.cfg.feeds.github;
    title(ui, &mut a, "GitHub", user);
    if user.is_empty() || st.github.is_empty() {
        ui.empty(rect(a.x, a.y, a.w, a.h - 46.0), g::CODE, if user.is_empty() { tr("Whose contributions?") } else { tr("Nothing to show yet") }, tr("Enter a user name in settings"));
        ui.button(a.cut_bottom(36.0), None, tr("Open settings"), Kind::Normal, Act::Open(What::Settings(Page::Feeds)));
        return;
    }
    let today = st.today();
    let sum = |n: i64| st.github.iter().filter(|d| d.0 > today.add(-n) && d.0 <= today).map(|d| d.2 as u64).sum::<u64>();
    let row = a.cut_top(56.0).columns(3, 8.0);
    for (r, (l, v)) in row.into_iter().zip([(tr("Today"), sum(1)), (tr("Week"), sum(7)), (tr("Streak"), streak(st, today))]) {
        ui.card(r);
        ui.text(&v.to_string(), rect(r.x + 13.0, r.y + 7.0, r.w - 20.0, 24.0), 18.0, 600, c.text);
        ui.text(l, rect(r.x + 13.0, r.y + 31.0, r.w - 20.0, 16.0), 11.5, 400, c.dim);
    }
    a.cut_top(12.0);
    let weeks = 24;
    let first = today.week_start(st.cfg.general.week_starts_monday).add(-(weeks - 1) * 7);
    let cell = (a.w + 3.0) / weeks as f32;
    for d in &st.github {
        let n = d.0.days() - first.days();
        if n >= 0 && d.0 <= today {
            ui.p.fill(rect(a.x + (n / 7) as f32 * cell, a.y + (n % 7) as f32 * cell, cell - 3.0, cell - 3.0), 3.4, level_color(&c, d.1));
        }
    }
    let area = rect(a.x, a.y, a.w, 7.0 * cell);
    ui.spot(area, tr("Open profile"), 6.0, Act::Url(format!("https://github.com/{user}"))).glow = None;
}
fn streak(st: &State, today: Date) -> u64 {
    let n = |d: Date| st.github.iter().find(|x| x.0 == d).map_or(0, |x| x.2);
    // Today does not break the streak until it is over.
    let start = if n(today) > 0 { 0 } else { 1 };
    (start..400i64).take_while(|i| n(today.add(-i)) > 0).count() as u64
}

fn screen(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    let day = today.add(st.screen_day);
    let mut h = a.cut_top(34.0);
    a.cut_top(6.0);
    if st.screen_day < 0 {
        ui.icon_button(h.cut_right(30.0).center(28.0, 28.0), g::RIGHT, tr("Next day"), Act::ScreenDay(st.screen_day + 1));
    } else {
        h.cut_right(30.0);
    }
    ui.icon_button(h.cut_right(30.0).center(28.0, 28.0), g::LEFT, tr("Previous day"), Act::ScreenDay(st.screen_day - 1));
    let name = match st.screen_day {
        0 => tr("Today").to_string(),
        -1 => tr("Yesterday").to_string(),
        _ => smooth_core::i18n::long_date(day),
    };
    ui.text(tr("Screen time"), h, 15.0, 600, c.text);
    let mut t = a.cut_top(60.0);
    ui.text(&span(st.screen.total(day)), rect(t.x, t.y, t.w, 34.0), 28.0, 600, c.text);
    ui.text(&name, rect(t.x, t.y + 35.0, t.w, 18.0), 12.5, 400, c.dim);
    t = a.cut_top(118.0);
    a.cut_top(8.0);
    let first = day.week_start(st.cfg.general.week_starts_monday);
    let week: Vec<_> = (0..7).map(|i| first.add(i)).collect();
    let max = week.iter().map(|d| st.screen.total(*d)).max().unwrap_or(0).max(3600) as f32;
    for (d, r) in week.into_iter().zip(t.columns(7, 8.0)) {
        let v = st.screen.total(d) as f32 / max;
        let bar = rect(r.x + 4.0, r.y, r.w - 8.0, r.h - 24.0);
        ui.p.fill(bar, 8.0, c.card);
        let q = rect(bar.x, bar.bottom() - (bar.h * v).max(if v > 0.0 { 8.0 } else { 0.0 }), bar.w, (bar.h * v).max(8.0));
        if v > 0.0 {
            ui.p.fill(q, 8.0, if d == day { c.accent } else { c.accent.alpha(0.38) });
        }
        ui.center(
            weekday_short(d.weekday()).trim_end_matches('.'),
            rect(r.x - 4.0, r.bottom() - 19.0, r.w + 8.0, 16.0),
            11.0,
            if d == day { 600 } else { 400 },
            if d == day { c.text } else { c.faint },
        );
        if d <= today {
            ui.spot(r, &format!("{}: {}", weekday(d.weekday()), span(st.screen.total(d))), 9.0, Act::ScreenDay(d.days() - today.days())).role = Role::Radio(d == day);
        }
    }
    let top = st.screen.top(day, 6);
    if top.is_empty() {
        ui.text(tr("Nothing recorded that day"), a.cut_top(38.0), 13.0, 400, c.faint);
    }
    for (id, s) in top {
        let mut r = a.cut_top(38.0);
        ui.picture(&IconRef::App(id.clone()), r.cut_left(26.0).center(24.0, 24.0));
        r.cut_left(10.0);
        ui.right(&span(s), r.cut_right(74.0), 12.5, 600, c.text);
        ui.text(&st.app_name(&id), r, 13.0, 400, c.text);
    }
}

/// A preview represents the whole app. Never guess between two sessions or use the current player as a fallback.
fn preview_player<'a>(st: &'a State, id: &str) -> Option<&'a Player> {
    if st.cfg.context.presentation || !st.cfg.home.media || st.players.is_empty() {
        return None;
    }
    let windows = st.wins.iter().filter_map(|w| Some((st.owner.get(&w.hwnd)?.as_str(), w.aumid.as_str(), w.exe.as_str())));
    let mut matches = st.players.iter().filter(|p| smooth_core::tasks::media_owner(&p.app, windows.clone()) == Some(id));
    let p = matches.next()?;
    (matches.next().is_none() && (p.can_prev || p.can_play_pause || p.can_next)).then_some(p)
}

/// All windows of one app, as live pictures.
fn app_windows(ui: &mut Ui, id: &str) {
    let (st, c) = (ui.st, ui.c);
    let list = st.windows_on(id, ui.ctx.monitor);
    let mut area = ui.p.area();
    let player = preview_player(st, id);
    if let Some(p) = player {
        let keys = area.cut_bottom(TRANSPORT).offset(0.0, -10.0);
        let cmd = |b| Cmd::Preview(p.key, b);
        let toggle = if p.playing { Button::Pause } else { Button::Play };
        super::home::transport_keys(ui, keys, p.playing, p.can_prev.then(|| cmd(Button::Previous)), p.can_play_pause.then(|| cmd(toggle)), p.can_next.then(|| cmd(Button::Next)));
    }
    let (cols, width, height) = preview_grid(st, ui.ctx, list.len());
    let rows = list.len().div_ceil(cols).max(1);
    let step = ((area.h - 20.0) / rows as f32).min(height);
    for (n, w) in list.iter().enumerate() {
        let r = rect(13.0 + (n % cols) as f32 * width, 13.0 + (n / cols) as f32 * step, width - 6.0, (step - 6.0).max(1.0));
        let on = w.hwnd == st.active;
        if on {
            ui.p.fill(r, 15.0, c.accent.alpha(0.18));
        }
        let title = if st.cfg.context.presentation { format!("{} {}", st.app_name(id), n + 1) } else { w.title.clone() };
        ui.spot(r, &title, 15.0, Act::Window(w.hwnd)).role = Role::Radio(on);
        preview(ui, w, r, true, player);
    }
}
/// The name of a window and what it looks like now. `closes`: with a button for that.
fn preview(ui: &mut Ui, w: &Win, r: Rect, closes: bool, player: Option<&Player>) {
    let mut h = rect(r.x + 10.0, r.y + 4.0, r.w - 14.0, 28.0);
    if ui.st.cfg.context.presentation {
        let id = ui.st.owner.get(&w.hwnd).cloned().unwrap_or_default();
        ui.center(&ui.st.app_name(&id), h, 12.0, 500, ui.c.text);
        ui.picture(&IconRef::App(id), r.center(38.0, 38.0));
        return;
    }
    let x = h.cut_right(26.0);
    if closes {
        ui.icon_button(x.center(24.0, 24.0), g::CLOSE, &format!("{} {}", tr("Close"), w.title), Act::CloseWindow(w.hwnd));
    }
    let profile = ui.st.groups.profiles.get(&w.hwnd);
    let name = profile.and_then(|key| ui.st.cfg.bar.grouping.aliases.get(key)).cloned().or_else(|| {
        let id = profile?.strip_prefix("profile:")?;
        let badge = id.split_once(".userdata.profile").map_or("D", |(_, n)| n);
        Some(format!("{} {}", tr("Profile"), badge))
    });
    let label = name.map_or_else(|| w.title.clone(), |s| format!("{s} · {}", w.title));
    ui.text(&label, h, 12.0, 400, ui.c.text);
    let shot = rect(r.x + 8.0, r.y + 34.0, r.w - 16.0, r.h - 42.0);
    if shot.h <= 0.0 {
        return;
    }
    ui.p.fill(shot, 9.0, ui.c.card);
    if !w.minimized {
        ui.out.thumbs.push((w.hwnd, shot));
    } else if let Some(id) = ui.st.owner.get(&w.hwnd) {
        if let (Some(p), Some(t), Some(cover)) = (player, &ui.st.track, &ui.st.cover) {
            if shot.h > 24.0 && p.app.eq_ignore_ascii_case(&t.app) {
                let side = (shot.h - 16.0).min(104.0);
                let tint = music_color(ui.st);
                ui.p.fill_gradient(shot, 9.0, &[(0.0, tint.alpha(0.26)), (1.0, tint.alpha(0.08))], true);
                ui.p.image(&cover.1, shot.center(side, side), 10.0, 1.0);
                return;
            }
        }
        ui.picture(&IconRef::App(id.clone()), shot.center(40.0, 40.0));
    }
}

pub(crate) fn more(st: &State, ctx: Ctx) -> Vec<(String, Act)> {
    let q = st.draft(Field::FindApp).trim();
    let mut entries = vec![];
    for t in st.tasks_on(ctx.monitor).into_iter().skip(ctx.apps) {
        entries.push((st.app_name(&t.id), Act::App(t.id)));
    }
    let order = &st.cfg.bar.order;
    for &i in order.iter().chain(Island::ALL.iter().filter(|i| !order.contains(i))) {
        if ctx.extra & (1 << i as u32) != 0 {
            entries.push((super::settings::island_name(i).to_owned(), Act::Open(What::Widget(i))));
        }
    }
    if !q.is_empty() {
        entries.retain(|(name, _)| smooth_core::search::score(q, name).is_some());
    }
    entries
}

fn overflow(ui: &mut Ui) {
    let st = ui.st;
    let cols = (ui.p.area().w / 84.0).floor().max(1.0) as usize;
    for (n, (name, act)) in more(st, ui.ctx).into_iter().enumerate() {
        let r = rect((n % cols) as f32 * 84.0, (n / cols) as f32 * 86.0, 84.0, 86.0).inset(2.0, 2.0);
        let icon = rect(r.cx() - 18.0, r.y + 12.0, 36.0, 36.0);
        let s = ui.spot(r, &name, 14.0, act.clone());
        s.tip = Some(name.clone());
        if let Act::App(id) = act {
            if let Some(name) = id.strip_prefix("folder:") {
                s.alt = Act::Open(What::Menu(Menu::Folder(name.into())));
                ui.p.icon(g::FOLDER, icon, 26.0, ui.c.accent);
            } else {
                s.alt = Act::Open(What::Menu(Menu::App(id.clone())));
                s.drag = Some(id.clone());
                ui.picture(&IconRef::App(id.clone()), icon);
            }
            if let Some(t) = st.tasks.iter().find(|t| t.id == id && !t.windows.is_empty()) {
                let col = if st.alert(t) { ui.c.warn } else { ui.c.accent };
                ui.p.fill(rect(r.cx() - 3.0, r.y + 51.0, 6.0, 3.0), 1.5, col);
            }
        } else if let Act::Open(What::Widget(i)) = act {
            s.alt = crate::editor::Command::Widget(i).into();
            ui.p.icon(super::settings::tile(i).0, icon, 23.0, ui.c.accent);
        }
        ui.center(&name, rect(r.x + 4.0, r.bottom() - 26.0, r.w - 8.0, 18.0), 11.5, 400, ui.c.text);
    }
}

pub fn body(ui: &mut Ui, w: &What) {
    if *w == What::Widget(Island::Apps) {
        return overflow(ui);
    }
    let st = ui.st;
    let mut a = ui.p.area();
    if *w == What::Widget(Island::Ai) {
        return super::ai::body(ui);
    }
    if *w != What::Widget(Island::Wallpaper) {
        return;
    }
    for row in st.wallpapers.chunks(3) {
        for (p, r) in row.iter().zip(a.cut_top(88.0).columns(3, 8.0)) {
            let r = rect(r.x, r.y, r.w, r.h - 8.0);
            match st.icon(&format!("wall:{p}")) {
                Some(b) => ui.p.image(&b, r, 12.0, 1.0),
                None => ui.p.fill(r, 12.0, ui.c.card),
            }
            let name = smooth_platform::util::file_stem(p);
            ui.spot(r, &name, 12.0, Act::Wallpaper(p.clone()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> State {
        let mut st =
            State::new(Default::default(), smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None });
        st.owner.insert(1, "Player".into());
        st.wins.push(Win { hwnd: 1, title: "Other.exe".into(), aumid: "Player.Id".into(), exe: r"C:\Apps\Player.exe".into(), pid: 1, minimized: false, monitor: 1 });
        for (key, app) in [(1, "Other.exe"), (2, "player.EXE")] {
            st.players.push(Player { key, app: app.into(), playing: key == 1, can_play_pause: true, can_prev: false, can_next: false });
        }
        st
    }

    #[test]
    fn hiding_an_empty_ai_tile_also_hides_an_empty_cluster() {
        let mut st = example();
        st.cfg.bar.order = vec![Island::Apps, Island::Ai, Island::Status];
        st.cfg.bar.resource_cluster = true;
        st.cfg.bar.widgets.hide_ai = true;
        assert!(resource_cards(&st).is_empty());
        assert!(!st.widget_ready(Island::Memory));
        st.cfg.bar.order.push(Island::Cpu);
        assert!(st.widget_ready(Island::Memory));
        assert_eq!(resource_cards(&st).len(), 1);
        st.cfg.bar.widgets.hide_ai = false;
        assert_eq!(resource_cards(&st).len(), 2);
    }

    #[test]
    fn shared_executable_does_not_target_another_profile() {
        let mut st = example();
        st.owner.insert(2, "Work".into());
        st.wins.push(Win { hwnd: 2, aumid: "Work.Id".into(), ..st.wins[0].clone() });
        assert!(preview_player(&st, "Player").is_none());
        assert!(preview_player(&st, "Work").is_none());
        st.players[1].app = "Work.Id".into();
        assert!(preview_player(&st, "Player").is_none());
        assert_eq!(preview_player(&st, "Work").unwrap().key, 2);
    }

    #[test]
    fn preview_targets_the_owner_even_when_paused() {
        let mut st = example();
        assert_eq!(preview_player(&st, "Player").unwrap().key, 2);
        assert!(preview_player(&st, "Unrelated").is_none());
        for name in ["PLAYER.ID", "player", r"C:\Apps\Player.exe"] {
            st.players[1].app = name.into();
            assert_eq!(preview_player(&st, "Player").unwrap().key, 2);
        }
        st.players.pop();
        assert!(preview_player(&st, "Player").is_none());
    }

    #[test]
    fn preview_has_no_controls_for_ambiguous_disabled_or_read_only_sessions() {
        let mut st = example();
        st.players[0].app = "Player.exe".into();
        assert!(preview_player(&st, "Player").is_none());
        st.players.pop();
        st.cfg.home.media = false;
        assert!(preview_player(&st, "Player").is_none());
        st.cfg.home.media = true;
        st.players[0].can_play_pause = false;
        assert!(preview_player(&st, "Player").is_none());
        st.players[0].can_next = true;
        assert!(preview_player(&st, "Player").is_some());
    }

    #[test]
    fn preview_reserves_one_row_per_app_and_respects_screen_height() {
        let mut st = example();
        let mut ctx = Ctx { wrapped: 0, extra: 0, w: 1366.0, h: 768.0, monitor: 1, apps: 1 };
        let what = What::Windows("Player".into());
        let height = size(&st, ctx, &what).1;
        st.cfg.home.media = false;
        assert_eq!(height, size(&st, ctx, &what).1 + TRANSPORT);
        st.cfg.home.media = true;
        ctx.h = 300.0;
        assert_eq!(size(&st, ctx, &what).1, 210.0);
    }
}
