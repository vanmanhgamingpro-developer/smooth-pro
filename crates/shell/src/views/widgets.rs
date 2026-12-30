//! The panels that open above the smaller islands.
use super::bar::*;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::Island;
use smooth_core::date::{span, Date};
use smooth_core::i18n::{capital, tr, weekday, weekday_short};
use smooth_core::sampling::Ranking;
use smooth_core::{rect, Rect};
use smooth_platform::media::{Button, Cmd, Player};
use smooth_platform::wins::Win;

const PAD: f32 = 18.0;
const TOP: usize = 6;
const BACK_H: f32 = 36.0;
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
    let detail = matches!(w, What::ResourceDetail(_));
    let (width, height) = match w {
        What::Weather => (400.0, 376.0),
        What::Windows(id) => {
            let n = st.windows_on(id, ctx.monitor).len().max(1);
            let (cols, width, height) = preview_grid(st, ctx, n);
            let keys = if preview_player(st, id).is_some() { TRANSPORT } else { 0.0 };
            (cols as f32 * width + 20.0, (n.div_ceil(cols) as f32 * height + 20.0 + keys).min(max))
        }
        What::Widget(i) | What::ResourceDetail(i) => match i {
            Island::Memory if !detail && st.cfg.bar.resource_cluster => {
                let rows = resource_cards(st, ctx.monitor).len().max(1).div_ceil(2);
                let gaps = rows.saturating_sub(1) as f32 * RESOURCE_CARD_GAP;
                (500.0, PAD * 2.0 + 34.0 + rows as f32 * RESOURCE_CARD_H + gaps + 54.0)
            }
            Island::Memory | Island::Cpu => (340.0, PAD * 2.0 + 30.0 + 92.0 + 34.0 + TOP as f32 * 38.0),
            Island::Gpu if st.stats.gpus.is_empty() => (374.0, 220.0),
            Island::Gpu => (374.0, (PAD * 2.0 + 30.0 + 92.0 + 56.0 + 44.0 + TOP as f32 * 38.0).min(max)),
            Island::Network => (340.0, PAD * 2.0 + 30.0 + 150.0 + 66.0),
            Island::Disk => (360.0, (PAD * 2.0 + 34.0 + st.stats.disks.len().max(1) as f32 * 72.0 + 40.0).min(max)),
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
    };
    if detail {
        (width, (height + BACK_H).min(max))
    } else {
        (width, height)
    }
}

fn title(ui: &mut Ui, a: &mut Rect, s: &str, right: &str) {
    let mut h = a.cut_top(24.0);
    a.cut_top(6.0);
    let w = (ui.p.measure(right, 12.5, 400) + 4.0).min(h.w * 0.65);
    ui.right(right, h.cut_right(w), 12.5, 400, ui.c.dim);
    ui.text(s, h, 15.0, 600, ui.c.text);
}

pub fn draw(ui: &mut Ui, w: &What) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let detail = matches!(w, What::ResourceDetail(_));
    let i = match w {
        What::Weather => return weather(ui, a),
        What::Windows(id) => return app_windows(ui, id),
        What::Carried(h) => {
            if let Some(w) = st.wins.iter().find(|w| w.hwnd == *h) {
                preview(ui, w, ui.p.area(), false, None);
            }
            return;
        }
        What::ResourceDetail(i) => {
            let mut back = a.cut_top(BACK_H);
            let name = tr("Resources");
            let width = ui.p.measure(name, 12.5, 500) + 40.0;
            let r = back.cut_left(width).offset(-6.0, -5.0);
            ui.spot(r, tr("Back"), 12.0, Act::Open(What::Widget(Island::Memory))).detail = name.to_owned();
            let mut label = r;
            ui.p.icon(g::BACK, label.cut_left(30.0), 13.0, c.dim);
            ui.text(name, label, 12.5, 500, c.dim);
            *i
        }
        What::Widget(i) => *i,
        _ => return,
    };
    match i {
        Island::Memory if !detail && st.cfg.bar.resource_cluster => resource_panel(ui, a),
        Island::Memory => {
            let s = &st.stats;
            let v = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 } else { 0.0 };
            title(ui, &mut a, tr("Memory"), &format!("{} / {}", bytes(s.mem_used), bytes(s.mem_total)));
            big(ui, &mut a, v, tr("in use"), &st.ram);
            top(ui, a, Ranking::Memory);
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
            top(ui, a, Ranking::Cpu);
        }
        Island::Gpu => {
            let Some(card) = st.stats.gpus.first() else {
                return ui.empty(a, g::GPU, tr("Graphics card"), tr("No data"));
            };
            let heat = card.celsius.map(|t| degrees(st, t)).unwrap_or_default();
            title(ui, &mut a, &card.name, &heat);
            big(ui, &mut a, card.load, tr("GPU load"), st.gpu.of(card.id));
            let mut r = a.cut_top(56.0);
            ui.card(r);
            r = r.inset(14.0, 9.0);
            let mut row = r.cut_top(22.0);
            let value = format!("{} / {}", bytes(card.used), bytes(card.total));
            let width = ui.p.measure(&value, 12.5, 600) + 4.0;
            ui.right(&value, row.cut_right(width), 12.5, 600, c.text);
            ui.text(tr("Graphics memory"), row, 12.5, 500, c.dim);
            let track = rect(r.x, r.cy() - 2.5, r.w, 5.0);
            ui.p.fill(track, 2.5, c.track);
            let used = (card.used as f32 / card.total.max(1) as f32).min(1.0);
            if used > 0.0 {
                ui.p.fill(rect(track.x, track.y, track.w * used, track.h), 2.5, load_color(&c, used));
            }
            a.cut_top(10.0);
            top(ui, a, Ranking::Gpu);
        }
        Island::Network => {
            let adapter = &st.cfg.bar.widgets.adapter;
            let name = if !adapter.is_empty() {
                adapter
            } else if st.net.name.is_empty() {
                tr("Not connected")
            } else {
                &st.net.name
            };
            title(ui, &mut a, tr("Network"), name);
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
            let (down, up) = st.network_rate();
            for (r, (l, v, col)) in a.columns(2, 10.0).into_iter().zip([(tr("Download"), down, c.accent), (tr("Upload"), up, c.good)]) {
                ui.card(r);
                ui.p.circle(r.x + 17.0, r.y + 21.0, 4.0, col);
                ui.text(l, rect(r.x + 28.0, r.y + 11.0, r.w - 34.0, 18.0), 12.0, 400, c.dim);
                ui.text(&speed(v), rect(r.x + 14.0, r.y + 31.0, r.w - 20.0, 22.0), 15.0, 600, c.text);
            }
        }
        Island::Disk => {
            title(ui, &mut a, tr("Disks"), "");
            a.cut_top(4.0);
            let foot = a.cut_bottom(34.0);
            a.cut_bottom(6.0);
            if st.stats.disks.is_empty() {
                ui.center(tr("Waiting for data"), a, 13.0, 400, c.dim);
            } else {
                ui.out.body = Some((a, st.stats.disks.len() as f32 * 72.0));
            }
            ui.button(foot, None, tr("Free up space"), Kind::Normal, Act::Url("ms-settings:storagesense".into()));
        }
        Island::Ai => super::ai::panel(ui, a),
        Island::Github => github(ui, a),
        Island::Timer => super::home::timer(ui, a),
        Island::Media if st.track.is_some() && !st.cfg.context.presentation => super::home::media(ui, a),
        Island::Media => {
            let foot = a.cut_bottom(36.0);
            a.cut_bottom(10.0);
            ui.center(tr("Nothing playing"), a, 13.0, 400, c.dim);
            let slots = foot.columns(2, 6.0);
            ui.button(slots[0], Some(g::PLAY), tr("Open Spotify"), Kind::Normal, Act::Url("spotify:".into()));
            ui.button(slots[1], Some(g::CAST), tr("Preferred player"), Kind::Normal, Act::Open(What::Menu(Menu::MediaSources)));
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
    let cards = resource_cards(st, ui.ctx.monitor);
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
        ui.text(&card.label, rect(r.x + 44.0, r.y + 7.0, r.w - 76.0, 18.0), 12.0, 600, c.dim);
        ui.p.icon(g::RIGHT, rect(r.right() - 25.0, r.y + 8.0, 14.0, 18.0), 10.0, c.dim);
        let spot = ui.spot(r, &card.label, 14.0, Act::Open(What::ResourceDetail(card.tile)));
        spot.detail = match &card.value {
            ResourceCardValue::Text(s) => s.clone(),
            ResourceCardValue::Network { down, up } => format!("{} {down}, {} {up}", tr("Download"), tr("Upload")),
            ResourceCardValue::Ai => ai_detail(st),
        };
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

pub fn tasks_size(st: &State, ctx: Ctx) -> (f32, f32) {
    let max_w = (ctx.w - 24.0).max(520.0);
    let max_h = (ctx.h - 56.0).max(380.0);
    if st.tasks_maximized {
        let bar_h = if st.cfg.bar.hide == smooth_core::config::Hide::Never { crate::layout::strip(st, ctx) + 12.0 } else { 20.0 };
        return ((ctx.w - 16.0).max(520.0), (ctx.h - bar_h - 12.0).max(380.0));
    }
    let (w, h) = st.tasks_size.unwrap_or((1120.0, 720.0));
    (w.clamp(560.0_f32.min(max_w), max_w), h.clamp(400.0_f32.min(max_h), max_h))
}

fn filtered_tasks(st: &State) -> (Vec<&smooth_platform::stats::Process>, Vec<&smooth_platform::stats::Process>) {
    let q = st.draft(Field::FindTasks).trim().to_ascii_lowercase();
    let mut apps = vec![];
    let mut bg = vec![];
    for p in &st.top {
        if !q.is_empty() {
            let name = st.app_name(&p.exe).to_ascii_lowercase();
            let exe = p.exe.to_ascii_lowercase();
            let pid = p.pid.to_string();
            if !name.contains(&q) && !exe.contains(&q) && !pid.contains(&q) {
                continue;
            }
        }
        if st.wins.iter().any(|w| w.exe.eq_ignore_ascii_case(&p.exe)) {
            apps.push(p);
        } else {
            bg.push(p);
        }
    }
    (apps, bg)
}

enum TaskRow<'a> {
    Section(String),
    Proc(&'a smooth_platform::stats::Process),
}

fn task_rows(st: &State) -> Vec<TaskRow<'_>> {
    let (apps, bg) = filtered_tasks(st);
    let mut rows = Vec::with_capacity(apps.len() + bg.len() + 2);
    if !apps.is_empty() {
        rows.push(TaskRow::Section(format!("{} ({})", tr("Apps"), apps.len())));
        rows.extend(apps.into_iter().map(TaskRow::Proc));
    }
    if !bg.is_empty() {
        rows.push(TaskRow::Section(format!("{} ({})", tr("Apps in the background"), bg.len())));
        rows.extend(bg.into_iter().map(TaskRow::Proc));
    }
    rows
}

fn heat_bg(c: &smooth_core::color::Palette, frac: f32) -> smooth_core::color::Color {
    let f = frac.clamp(0.0, 1.0);
    if f < 0.005 {
        c.accent.alpha(0.08)
    } else if f < 0.20 {
        c.accent.alpha(0.16)
    } else if f < 0.60 {
        c.accent.alpha(0.28)
    } else {
        c.bad.alpha(0.32)
    }
}

pub fn tasks_draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut area = ui.p.area();

    // Top titlebar (Windows 11 Task Manager style)
    let mut titlebar = area.cut_top(46.0).inset(14.0, 6.0);
    ui.p.icon(g::SPEED, titlebar.cut_left(24.0), 16.0, c.accent);
    titlebar.cut_left(8.0);
    ui.text(tr("Task Manager"), titlebar.cut_left(150.0), 13.5, 600, c.text);
    ui.icon_button(titlebar.cut_right(32.0).center(30.0, 30.0), g::CLOSE, tr("Close"), Act::Close);
    titlebar.cut_right(2.0);
    let max_icon = if st.tasks_maximized { g::RESTORE } else { g::MAXIMIZE };
    ui.icon_button(titlebar.cut_right(32.0).center(30.0, 30.0), max_icon, "", Act::TasksMaximize);
    titlebar.cut_right(2.0);
    ui.icon_button(titlebar.cut_right(32.0).center(30.0, 30.0), g::MINIMIZE, "", Act::TasksMinimize);
    titlebar.cut_right(6.0);
    let search_w = (titlebar.w * 0.65).clamp(180.0, 340.0);
    let mut search_rect = titlebar.center(search_w, 32.0);
    if !st.draft(Field::FindTasks).is_empty() {
        let clr = search_rect.cut_right(28.0).center(24.0, 24.0);
        ui.field(search_rect, Field::FindTasks, tr("Search"), Some(g::SEARCH), 13.0);
        ui.icon_button(clr, g::CLOSE, tr("Delete"), Act::ClearTasksSearch);
    } else {
        ui.field(search_rect, Field::FindTasks, tr("Search"), Some(g::SEARCH), 13.0);
    }

    // Left navigation rail
    let mut rail = area.cut_left(52.0);
    ui.p.fill(rail, 0.0, c.text.alpha(0.03));
    ui.p.fill(rect(rail.right() - 1.0, rail.y, 1.0, rail.h), 0.0, c.text.alpha(0.08));
    rail.cut_top(8.0);
    for (idx, glyph, label) in [
        (0u8, g::APPS, tr("Apps")),
        (1u8, g::SPEED, tr("Performance")),
        (2u8, g::CLOCK, tr("App history")),
        (3u8, g::BOLT, tr("Startup apps")),
        (4u8, g::PERSON, tr("Users")),
        (5u8, g::LIST, tr("Details")),
        (6u8, g::PUZZLE, tr("Services")),
    ] {
        let cell = rail.cut_top(44.0).inset(6.0, 4.0);
        let active = st.tasks_tab == idx;
        if active {
            ui.p.fill(cell, 8.0, c.text.alpha(0.09));
            ui.p.fill(rect(cell.x, cell.y + 8.0, 3.0, cell.h - 16.0), 1.5, c.accent);
        }
        ui.icon_button(cell, glyph, label, Act::TasksTab(idx)).tip = Some(label.into());
    }
    let bottom_set = rail.cut_bottom(44.0).inset(6.0, 4.0);
    ui.icon_button(bottom_set, g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General))).tip = Some(tr("Settings").into());

    let mut content = area.inset(14.0, 10.0);
    match st.tasks_tab {
        1 => {
            tasks_perf_draw(ui, content);
            return;
        }
        2 => {
            tasks_history_draw(ui, content);
            return;
        }
        3 => {
            tasks_startup_draw(ui, content);
            return;
        }
        4 => {
            tasks_users_draw(ui, content);
            return;
        }
        5 => {
            tasks_details_draw(ui, content);
            return;
        }
        6 => {
            tasks_services_draw(ui, content);
            return;
        }
        _ => {}
    }

    // Toolbar: section title + Run new task + End task button
    let mut toolbar = content.cut_top(34.0);
    if st.tasks_selected != 0 {
        ui.button(toolbar.cut_right(140.0).center(140.0, 30.0), Some(g::CLOSE), tr("End task"), Kind::Normal, Act::EndProcess(st.tasks_selected));
        toolbar.cut_right(8.0);
    }
    ui.button(toolbar.cut_right(170.0).center(170.0, 30.0), Some(g::ADD), tr("Run new task"), Kind::Quiet, Act::RunNewTask);
    toolbar.cut_right(8.0);
    ui.button(toolbar.cut_right(104.0).center(104.0, 30.0), None, "taskmgr.exe", Kind::Quiet, Act::Url("taskmgr.exe".into()));
    ui.text(tr("Apps"), toolbar, 18.0, 600, c.text);
    content.cut_top(8.0);

    // Windows 11 Task Manager table header with live total percentages (CPU, Memory, Disk, Network)
    let hdr = content.cut_top(44.0);
    ui.p.fill(rect(hdr.x, hdr.bottom() - 1.0, hdr.w, 1.0), 0.0, c.text.alpha(0.12));
    let mut hrow = hdr;
    let end_w = 34.0;
    hrow.cut_right(end_w);
    let net_col = hrow.cut_right(84.0);
    let disk_col = hrow.cut_right(76.0);
    let ram_col = hrow.cut_right(96.0);
    let cpu_col = hrow.cut_right(78.0);
    let name_col = hrow;

    let ram_frac = st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32;
    let disk_frac = st.stats.disks.iter().map(|d| d.busy).fold(0.0_f32, f32::max);
    let (down, up) = st.network_rate();
    let net_pct = if down + up > 0.0 { 0.01 } else { 0.0 };
    let draw_hdr = |ui: &mut Ui, r: Rect, top: &str, sub: &str, active: bool, act: Option<Act>| {
        ui.p.fill(rect(r.x, r.y + 4.0, 1.0, r.h - 8.0), 0.0, c.text.alpha(0.08));
        if active {
            ui.p.fill(rect(r.x + 1.0, r.y, r.w - 1.0, r.h - 1.0), 4.0, c.text.alpha(0.06));
        }
        if let Some(a) = act {
            ui.spot(r, sub, 4.0, a);
        }
        ui.right(top, rect(r.x + 4.0, r.y + 4.0, r.w - 12.0, 18.0), 14.0, 600, if active { c.accent } else { c.text });
        ui.right(sub, rect(r.x + 4.0, r.y + 23.0, r.w - 12.0, 16.0), 11.0, 500, c.dim);
    };
    draw_hdr(ui, cpu_col, &percent(st.stats.cpu), "CPU", !st.tasks_by_memory, Some(Act::SortTasks(false)));
    draw_hdr(ui, ram_col, &percent(ram_frac), tr("Memory"), st.tasks_by_memory, Some(Act::SortTasks(true)));
    draw_hdr(ui, disk_col, &percent(disk_frac), tr("Disk"), false, None);
    draw_hdr(ui, net_col, &percent(net_pct), tr("Network"), false, None);
    ui.text(tr("Apps"), rect(name_col.x + 10.0, name_col.y + 18.0, name_col.w - 16.0, 20.0), 12.0, 600, c.dim);

    let count = task_rows(st).len();
    if count == 0 {
        ui.center(tr("No results"), content, 13.0, 400, c.dim);
    } else {
        ui.out.body = Some((content, count as f32 * 34.0));
    }
}

fn perf_stat(ui: &mut Ui, r: Rect, label: &str, value: &str) {
    let c = ui.c;
    ui.text(label, rect(r.x, r.y, r.w, 16.0), 11.5, 400, c.dim);
    ui.text(value, rect(r.x, r.y + 17.0, r.w, 22.0), 14.5, 600, c.text);
}

fn perf_chart_box(ui: &mut Ui, r: Rect, history: &[f32], color: smooth_core::color::Color) {
    let c = ui.c;
    ui.p.fill(r, 8.0, c.text.alpha(0.04));
    ui.p.chart(r.inset(8.0, 10.0), history, 2.0, color, true);
}

fn tasks_perf_draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.text(tr("Performance"), a.cut_top(32.0), 18.0, 600, c.text);
    a.cut_top(8.0);
    let mut left = a.cut_left(212.0);
    a.cut_left(12.0);
    let ram = st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32;
    let (down, up) = st.network_rate();

    let mut items: Vec<(u8, String, String, String, Option<f32>)> = vec![
        (0, "CPU".into(), percent(st.stats.cpu), st.sys_info.cpu_name.clone(), Some(st.stats.cpu)),
        (1, tr("Memory").into(), percent(ram), format!("{} / {}", bytes(st.stats.mem_used), bytes(st.stats.mem_total)), Some(ram)),
    ];
    for (i, d) in st.stats.disks.iter().enumerate() {
        items.push((2 + i as u8, format!("{} {i} ({}:)", tr("Disk"), d.letter), percent(d.busy), d.label.clone(), Some(d.busy)));
    }
    let net_idx = 2 + st.stats.disks.len() as u8;
    let net_count = st.stats.nets.len().max(1) as u8;
    if st.stats.nets.is_empty() {
        let net_title = if st.net.name.is_empty() { tr("Network") } else { &st.net.name };
        let net_frac = (((down + up) as f32) / (125.0 * 1024.0 * 1024.0)).clamp(0.0, 1.0);
        items.push((net_idx, net_title.into(), format!("↓{} ↑{}", speed(down), speed(up)), String::new(), Some(net_frac)));
    } else {
        for (ni, n) in st.stats.nets.iter().enumerate() {
            let link_cap = (n.link_speed_bps as f32 / 8.0).max(100.0 * 1024.0 / 8.0);
            let net_frac = (((n.down + n.up) as f32) / link_cap).clamp(0.0, 1.0);
            let raw = if n.alias.is_empty() { n.conn_type.as_str() } else { n.alias.as_str() };
            let sub = raw.replace("VMware Network Adapter ", "VMware ");
            items.push((net_idx + ni as u8, n.conn_type.clone(), format!("↑{} ↓{}", speed(n.up), speed(n.down)), sub, Some(net_frac)));
        }
    }
    let npu_base = net_idx + net_count;
    for (ni, npu) in st.sys_info.npus.iter().enumerate() {
        items.push((npu_base + ni as u8, format!("NPU {ni}"), "0%".into(), npu.name.clone(), Some(0.0)));
    }
    let gpu_base = npu_base + st.sys_info.npus.len() as u8;
    for (gi, gpu) in st.sys_info.gpus.iter().enumerate() {
        let live = st.stats.gpu_live.iter().find(|g| g.name == gpu.name);
        let util = live.map_or(0.0, |g| g.util);
        let stat = match live.and_then(|g| g.temp_c) {
            Some(t) => format!("{} ({t} °C)", percent(util)),
            None => percent(util),
        };
        items.push((gpu_base + gi as u8, format!("GPU {gi}"), stat, gpu.name.clone(), Some(util)));
    }
    let max_idx = gpu_base + st.sys_info.gpus.len() as u8;

    let active_perf = if st.tasks_perf < max_idx { st.tasks_perf } else { 0 };
    let card_h = (left.h / items.len().max(1) as f32).clamp(36.0, 50.0);
    for (idx, label, stat, sub, frac) in &items {
        let card = left.cut_top(card_h).inset(0.0, 1.5);
        if card.h < 28.0 {
            break;
        }
        let active = active_perf == *idx;
        ui.p.fill(card, 8.0, if active { c.text.alpha(0.11) } else { c.card });
        if active {
            ui.p.fill(rect(card.x, card.y + 7.0, 3.0, card.h - 14.0), 1.5, c.accent);
        }
        ui.spot(card, label, 8.0, Act::TasksPerf(*idx));
        let top_y = card.y + if card_h < 44.0 { 3.0 } else { 6.0 };
        let sub_y = card.y + if card_h < 44.0 { 19.0 } else { 24.0 };
        let stat_w = (ui.p.measure(stat, 11.0, 600) + 4.0).min(card.w * 0.62);
        let label_w = (card.w - 22.0 - stat_w).max(40.0);
        let stat_col = frac.map_or(c.dim, |f| load_color(&c, f));
        ui.text(label, rect(card.x + 12.0, top_y, label_w, 17.0), 12.0, 600, c.text);
        ui.right(stat, rect(card.x + 12.0 + label_w, top_y, stat_w, 17.0), 11.0, 600, stat_col);
        if !sub.is_empty() {
            ui.text(sub, rect(card.x + 12.0, sub_y, card.w - 20.0, 15.0), 10.5, 500, stat_col);
        }
    }

    // Right chart + full Windows 11 detail stats pane
    ui.card(a);
    let mut inner = a.inset(18.0, 16.0);
    let perf = &st.stats.perf;
    if active_perf == 0 {
        let cpu_sub = if st.sys_info.cpu_name.is_empty() { percent(st.stats.cpu) } else { st.sys_info.cpu_name.clone() };
        title(ui, &mut inner, "CPU", &cpu_sub);
        let mut h: Vec<f32> = st.cpu.iter().copied().collect();
        while h.len() < 60 {
            h.insert(0, 0.0);
        }
        let chart_h = (inner.h - 158.0).max(160.0);
        perf_chart_box(ui, inner.cut_top(chart_h), &h, load_color(&c, st.stats.cpu));
        inner.cut_top(14.0);
        let r1 = inner.cut_top(42.0).columns(5, 10.0);
        let up_s = smooth_platform::stats::uptime_secs();
        let up_str = format!("{}:{:02}:{:02}:{:02}", up_s / 86400, (up_s % 86400) / 3600, (up_s % 3600) / 60, up_s % 60);
        let base_ghz = format!("{:.2} GHz", st.sys_info.cpu_mhz as f32 / 1000.0);
        perf_stat(ui, r1[0], tr("Utilization"), &percent(st.stats.cpu));
        perf_stat(ui, r1[1], tr("Processes"), &perf.processes.to_string());
        perf_stat(ui, r1[2], tr("Threads"), &perf.threads.to_string());
        perf_stat(ui, r1[3], tr("Handles"), &perf.handles.to_string());
        perf_stat(ui, r1[4], tr("Uptime"), &up_str);

        inner.cut_top(8.0);
        let r2 = inner.cut_top(42.0).columns(5, 10.0);
        perf_stat(ui, r2[0], tr("Base speed"), &base_ghz);
        perf_stat(ui, r2[1], tr("Sockets"), &st.sys_info.sockets.to_string());
        perf_stat(ui, r2[2], tr("Cores"), &st.sys_info.cores.to_string());
        perf_stat(ui, r2[3], tr("Logical processors"), &st.sys_info.logical_cpus.to_string());
        perf_stat(ui, r2[4], tr("Virtualization"), if st.sys_info.virtualization { tr("Enabled") } else { tr("Disabled") });

        inner.cut_top(8.0);
        let r3 = inner.cut_top(42.0).columns(3, 10.0);
        perf_stat(ui, r3[0], tr("L1 cache"), &bytes(st.sys_info.l1_bytes));
        perf_stat(ui, r3[1], tr("L2 cache"), &bytes(st.sys_info.l2_bytes));
        perf_stat(ui, r3[2], tr("L3 cache"), &bytes(st.sys_info.l3_bytes));
    } else if active_perf == 1 {
        let cap_gb = st.stats.mem_total.div_ceil(1 << 30);
        title(ui, &mut inner, tr("Memory"), &format!("{cap_gb} GB DDR5"));
        let mut h: Vec<f32> = st.ram.iter().copied().collect();
        while h.len() < 60 {
            h.insert(0, 0.0);
        }
        let chart_h = (inner.h - 208.0).max(160.0);
        perf_chart_box(ui, inner.cut_top(chart_h), &h, load_color(&c, ram));
        inner.cut_top(10.0);
        ui.text(tr("Memory composition"), inner.cut_top(18.0), 11.5, 400, c.dim);
        let comp_bar = inner.cut_top(26.0);
        ui.p.fill(comp_bar, 4.0, c.text.alpha(0.05));
        let total = st.stats.mem_total.max(1) as f32;
        let used_w = comp_bar.w * (st.stats.mem_used as f32 / total).clamp(0.0, 1.0);
        let cache_w = (comp_bar.w * (perf.cached as f32 / total)).min((comp_bar.w - used_w).max(0.0));
        ui.p.fill(rect(comp_bar.x, comp_bar.y, used_w, comp_bar.h), 4.0, c.accent.alpha(0.45));
        ui.p.fill(rect(comp_bar.x + used_w, comp_bar.y, cache_w, comp_bar.h), 2.0, c.accent.alpha(0.20));

        inner.cut_top(12.0);
        let avail = st.stats.mem_total.saturating_sub(st.stats.mem_used);
        let r1 = inner.cut_top(42.0).columns(4, 10.0);
        perf_stat(ui, r1[0], tr("In use"), &bytes(st.stats.mem_used));
        perf_stat(ui, r1[1], tr("Available"), &bytes(avail));
        perf_stat(ui, r1[2], tr("Speed"), &if st.sys_info.mem_speed_mts > 0 { format!("{} MT/s", st.sys_info.mem_speed_mts) } else { "—".into() });
        perf_stat(ui, r1[3], tr("Slots used"), &if st.sys_info.mem_slots_total > 0 { format!("{} / {}", st.sys_info.mem_slots_used, st.sys_info.mem_slots_total) } else { "—".into() });

        inner.cut_top(8.0);
        let r2 = inner.cut_top(42.0).columns(4, 10.0);
        perf_stat(ui, r2[0], tr("Committed"), &format!("{} / {}", bytes(perf.commit_used), bytes(perf.commit_limit)));
        perf_stat(ui, r2[1], tr("Cached"), &bytes(perf.cached));
        perf_stat(ui, r2[2], tr("Form factor"), "DIMM");
        perf_stat(ui, r2[3], tr("Hardware reserved"), &bytes(perf.hw_reserved));

        inner.cut_top(8.0);
        let r3 = inner.cut_top(42.0).columns(2, 10.0);
        perf_stat(ui, r3[0], tr("Paged pool"), &bytes(perf.paged_pool));
        perf_stat(ui, r3[1], tr("Non-paged pool"), &bytes(perf.nonpaged_pool));
    } else if active_perf < net_idx {
        let di = (active_perf - 2) as usize;
        if let Some(d) = st.stats.disks.get(di) {
            let sub = st.sys_info.disk_models.get(&d.letter).filter(|s| !s.is_empty()).unwrap_or(&d.label);
            title(ui, &mut inner, &format!("{} {di} ({}:)", tr("Disk"), d.letter), sub);
            let mut h: Vec<f32> = st.disk_hist.get(di).map(|q| q.iter().copied().collect()).unwrap_or_default();
            while h.len() < 60 {
                h.insert(0, 0.0);
            }
            let top_h = (inner.h - 210.0).max(120.0);
            ui.text(tr("Active time"), inner.cut_top(18.0), 11.5, 400, c.dim);
            perf_chart_box(ui, inner.cut_top(top_h), &h, load_color(&c, d.busy));
            inner.cut_top(8.0);
            ui.text(tr("Disk transfer rate"), inner.cut_top(18.0), 11.5, 400, c.dim);
            let io_frac = ((d.read_bps + d.write_bps) / (100.0 * 1024.0 * 1024.0)).clamp(0.0, 1.0) as f32;
            let mut io_h = vec![0.0_f32; 59];
            io_h.push(io_frac);
            perf_chart_box(ui, inner.cut_top(58.0), &io_h, c.good);

            inner.cut_top(12.0);
            let r1 = inner.cut_top(42.0).columns(4, 10.0);
            perf_stat(ui, r1[0], tr("Active time"), &percent(d.busy));
            perf_stat(ui, r1[1], tr("Average response time"), &format!("{:.1} ms", d.resp_ms));
            perf_stat(ui, r1[2], tr("Capacity"), &bytes(d.total));
            perf_stat(ui, r1[3], tr("Formatted"), &bytes(d.total));

            inner.cut_top(8.0);
            let r2 = inner.cut_top(42.0).columns(5, 10.0);
            perf_stat(ui, r2[0], tr("Read speed"), &speed(d.read_bps));
            perf_stat(ui, r2[1], tr("Write speed"), &speed(d.write_bps));
            perf_stat(ui, r2[2], tr("System disk"), if d.letter == 'C' { tr("Yes") } else { tr("No") });
            perf_stat(ui, r2[3], tr("Page file"), if d.letter == 'C' { tr("Yes") } else { tr("No") });
            perf_stat(ui, r2[4], tr("Type"), if sub.to_ascii_lowercase().contains("nvme") || sub.to_ascii_lowercase().contains("ssd") { "SSD (NVMe)" } else { "SSD" });
        }
    } else if active_perf < npu_base {
        let ni = (active_perf - net_idx) as usize;
        if let Some(n) = st.stats.nets.get(ni) {
            title(ui, &mut inner, &n.conn_type, if n.desc.is_empty() { &n.alias } else { &n.desc });
            ui.text(tr("Throughput"), inner.cut_top(18.0), 11.5, 400, c.dim);
            let chart_h = (inner.h - 130.0).max(160.0);
            let chart = inner.cut_top(chart_h);
            ui.p.fill(chart, 8.0, c.text.alpha(0.04));
            let hist_ref = st.net_hist.get(ni);
            let peak = hist_ref.into_iter().flatten().flat_map(|t| [t.0, t.1]).fold(12.5 * 1024.0, f32::max);
            for (k, col) in [(0, c.accent), (1, c.good)] {
                let mut h: Vec<f32> = hist_ref.into_iter().flatten().map(|t| if k == 0 { t.0 } else { t.1 } / peak).collect();
                while h.len() < 60 {
                    h.insert(0, 0.0);
                }
                ui.p.chart(chart.inset(6.0, 8.0), &h, 2.0, col, k == 0);
            }
            inner.cut_top(12.0);
            let r1 = inner.cut_top(42.0).columns(3, 10.0);
            perf_stat(ui, r1[0], tr("Send"), &speed(n.up));
            perf_stat(ui, r1[1], tr("Receive"), &speed(n.down));
            perf_stat(ui, r1[2], tr("Adapter name"), if n.alias.is_empty() { &n.conn_type } else { &n.alias });
            inner.cut_top(8.0);
            let r2 = inner.cut_top(42.0).columns(4, 10.0);
            let link_str = if n.link_speed_bps >= 1_000_000_000 {
                format!("{:.1} Gbps", n.link_speed_bps as f64 / 1_000_000_000.0)
            } else if n.link_speed_bps >= 1_000_000 {
                format!("{} Mbps", n.link_speed_bps / 1_000_000)
            } else {
                "—".into()
            };
            perf_stat(ui, r2[0], tr("Connection type"), &n.conn_type);
            perf_stat(ui, r2[1], tr("IPv4 address"), if n.ipv4.is_empty() { "—" } else { &n.ipv4 });
            perf_stat(ui, r2[2], tr("IPv6 address"), if n.ipv6.is_empty() { "—" } else { &n.ipv6 });
            perf_stat(ui, r2[3], tr("Link speed"), &link_str);
        } else {
            let net_sub = if !st.sys_info.net_desc.is_empty() {
                st.sys_info.net_desc.as_str()
            } else if st.net.name.is_empty() {
                tr("Not connected")
            } else {
                &st.net.name
            };
            title(ui, &mut inner, tr("Network"), net_sub);
            ui.text(tr("Throughput"), inner.cut_top(18.0), 11.5, 400, c.dim);
            let chart_h = (inner.h - 130.0).max(160.0);
            let chart = inner.cut_top(chart_h);
            ui.p.fill(chart, 8.0, c.text.alpha(0.04));
            let peak = st.traffic.iter().flat_map(|t| [t.0, t.1]).fold(64.0 * 1024.0, f32::max);
            for (k, col) in [(0, c.accent), (1, c.good)] {
                let mut h: Vec<f32> = st.traffic.iter().map(|t| if k == 0 { t.0 } else { t.1 } / peak).collect();
                while h.len() < 60 {
                    h.insert(0, 0.0);
                }
                ui.p.chart(chart.inset(6.0, 8.0), &h, 2.0, col, k == 0);
            }
            inner.cut_top(12.0);
            let r1 = inner.cut_top(42.0).columns(3, 10.0);
            perf_stat(ui, r1[0], tr("Send"), &speed(up));
            perf_stat(ui, r1[1], tr("Receive"), &speed(down));
            perf_stat(ui, r1[2], tr("Adapter name"), if st.net.name.is_empty() { "Ethernet" } else { &st.net.name });
            inner.cut_top(8.0);
            let r2 = inner.cut_top(42.0).columns(3, 10.0);
            let link_str = if st.sys_info.link_speed_bps >= 1_000_000_000 {
                format!("{:.1} Gbps", st.sys_info.link_speed_bps as f64 / 1_000_000_000.0)
            } else if st.sys_info.link_speed_bps >= 1_000_000 {
                format!("{} Mbps", st.sys_info.link_speed_bps / 1_000_000)
            } else {
                "—".into()
            };
            perf_stat(ui, r2[0], tr("Connection type"), &st.sys_info.net_conn_type);
            perf_stat(ui, r2[1], tr("IPv4 address"), if st.sys_info.ipv4.is_empty() { "—" } else { &st.sys_info.ipv4 });
            perf_stat(ui, r2[2], tr("Link speed"), &link_str);
        }
    } else if active_perf < gpu_base {
        let ni = (active_perf - npu_base) as usize;
        if let Some(npu) = st.sys_info.npus.get(ni) {
            title(ui, &mut inner, &format!("NPU {ni}"), &npu.name);
            let chart_h = (inner.h - 112.0).max(180.0);
            perf_chart_box(ui, inner.cut_top(chart_h), &vec![0.0; 60], c.accent);
            inner.cut_top(14.0);
            let r1 = inner.cut_top(42.0).columns(3, 12.0);
            perf_stat(ui, r1[0], tr("Utilization"), "0%");
            perf_stat(ui, r1[1], tr("Driver version"), if npu.driver_version.is_empty() { "—" } else { &npu.driver_version });
            perf_stat(ui, r1[2], tr("Driver date"), if npu.driver_date.is_empty() { "—" } else { &npu.driver_date });
            inner.cut_top(8.0);
            let r2 = inner.cut_top(42.0).columns(2, 12.0);
            perf_stat(ui, r2[0], tr("DirectX version"), "12 (FL 1.0)");
            perf_stat(ui, r2[1], tr("Physical location"), if npu.location.is_empty() { "—" } else { &npu.location });
        }
    } else {
        let gi = (active_perf - gpu_base) as usize;
        if let Some(gpu) = st.sys_info.gpus.get(gi) {
            title(ui, &mut inner, &format!("GPU {gi}"), &gpu.name);
            let live = st.stats.gpu_live.iter().find(|g| g.name == gpu.name);
            let util = live.map_or(0.0, |g| g.util);
            let eng_3d = live.map_or(0.0, |g| g.eng_3d);
            let eng_copy = live.map_or(0.0, |g| g.eng_copy);
            let eng_decode = live.map_or(0.0, |g| g.eng_decode);
            let eng_encode = live.map_or(0.0, |g| g.eng_encode);
            let eng_vproc = live.map_or(0.0, |g| g.eng_vproc);
            let ded_used = live.map_or(0, |g| g.dedicated_used);
            let shared_used = live.map_or(0, |g| g.shared_used);
            let is_discrete = gpu.dedicated_vram >= 256 * 1024 * 1024;
            let gh = st.gpu_hist.get(gi);
            let hist_vec = |sel: fn(&GpuHist) -> &std::collections::VecDeque<f32>| -> Vec<f32> {
                let mut v: Vec<f32> = gh.map(|g| sel(g).iter().copied().collect()).unwrap_or_default();
                while v.len() < 60 {
                    v.insert(0, 0.0);
                }
                v
            };

            let mini_chart = |ui: &mut Ui, mut r: Rect, label: &str, right_txt: &str, hist: &[f32], val: f32| {
                let mut head = r.cut_top(18.0);
                ui.right(right_txt, head.cut_right(70.0), 11.5, 500, c.dim);
                ui.text(label, head, 11.5, 500, c.dim);
                perf_chart_box(ui, r, hist, load_color(&c, val));
            };

            // 2x2 engine graphs: 3D, Copy, Video Encode / Video Processing, Video Decode
            let row1 = inner.cut_top(108.0).columns(2, 10.0);
            mini_chart(ui, row1[0], "3D", &percent(eng_3d), &hist_vec(|g| &g.eng_3d), eng_3d);
            mini_chart(ui, row1[1], "Copy", &percent(eng_copy), &hist_vec(|g| &g.eng_copy), eng_copy);
            inner.cut_top(8.0);
            let row2 = inner.cut_top(108.0).columns(2, 10.0);
            if is_discrete {
                mini_chart(ui, row2[0], "Video Encode", &percent(eng_encode), &hist_vec(|g| &g.eng_encode), eng_encode);
                mini_chart(ui, row2[1], "Video Decode", &percent(eng_decode), &hist_vec(|g| &g.eng_decode), eng_decode);
            } else {
                mini_chart(ui, row2[0], "Video Decode", &percent(eng_decode), &hist_vec(|g| &g.eng_decode), eng_decode);
                mini_chart(ui, row2[1], "Video Processing", &percent(eng_vproc), &hist_vec(|g| &g.eng_vproc), eng_vproc);
            }

            // Dedicated (if discrete) + Shared GPU memory graphs
            if is_discrete {
                inner.cut_top(8.0);
                let ded_f = (ded_used as f32 / gpu.dedicated_vram.max(1) as f32).clamp(0.0, 1.0);
                mini_chart(ui, inner.cut_top(66.0), tr("Dedicated GPU memory"), &bytes(gpu.dedicated_vram), &hist_vec(|g| &g.ded_mem), ded_f);
            }
            inner.cut_top(8.0);
            let sh_f = (shared_used as f32 / gpu.shared_mem.max(1) as f32).clamp(0.0, 1.0);
            mini_chart(ui, inner.cut_top(if is_discrete { 66.0 } else { 96.0 }), tr("Shared GPU memory"), &bytes(gpu.shared_mem), &hist_vec(|g| &g.shared_mem), sh_f);

            // Bottom details matching Windows 11 Task Manager
            inner.cut_top(10.0);
            let total_gpu = if is_discrete { gpu.dedicated_vram.saturating_add(gpu.shared_mem) } else { gpu.shared_mem };
            let total_used = if is_discrete { ded_used.saturating_add(shared_used) } else { shared_used };
            let temp_str = live.and_then(|g| g.temp_c).map_or_else(|| "—".into(), |t| format!("{t} °C"));
            let r1 = inner.cut_top(40.0).columns(4, 10.0);
            perf_stat(ui, r1[0], tr("Utilization"), &percent(util));
            if is_discrete {
                perf_stat(ui, r1[1], tr("Dedicated GPU memory"), &format!("{} / {}", bytes(ded_used), bytes(gpu.dedicated_vram)));
            } else {
                perf_stat(ui, r1[1], tr("Shared GPU memory"), &format!("{} / {}", bytes(shared_used), bytes(gpu.shared_mem)));
            }
            perf_stat(ui, r1[2], tr("Driver version"), if gpu.driver_version.is_empty() { "—" } else { &gpu.driver_version });
            perf_stat(ui, r1[3], tr("Driver date"), if gpu.driver_date.is_empty() { "—" } else { &gpu.driver_date });

            inner.cut_top(6.0);
            let r2 = inner.cut_top(40.0).columns(4, 10.0);
            perf_stat(ui, r2[0], tr("GPU memory"), &format!("{} / {}", bytes(total_used), bytes(total_gpu)));
            if is_discrete {
                perf_stat(ui, r2[1], tr("Shared GPU memory"), &format!("{} / {}", bytes(shared_used), bytes(gpu.shared_mem)));
                perf_stat(ui, r2[2], tr("Temperature"), &temp_str);
            } else {
                perf_stat(ui, r2[1], tr("DirectX version"), "12 (FL 12.2)");
                perf_stat(ui, r2[2], tr("Physical location"), if gpu.location.is_empty() { "—" } else { &gpu.location });
            }
            if is_discrete {
                let ceil_gb = gpu.dedicated_vram.div_ceil(1 << 30) * (1 << 30);
                let hw_res = ceil_gb.saturating_sub(gpu.dedicated_vram);
                let loc_or_dx = if gpu.location.is_empty() { tr("DirectX version") } else { tr("Physical location") };
                let loc_val = if gpu.location.is_empty() { "12 (FL 12.2)" } else { &gpu.location };
                let _ = hw_res;
                perf_stat(ui, r2[3], loc_or_dx, loc_val);
            }
        }
    }
}

fn filtered_history(st: &State) -> Vec<&smooth_platform::stats::Process> {
    let q = st.draft(Field::FindTasks).trim().to_ascii_lowercase();
    st.top.iter().filter(|p| q.is_empty() || st.app_name(&p.exe).to_ascii_lowercase().contains(&q) || p.exe.to_ascii_lowercase().contains(&q)).collect()
}

fn tasks_history_draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.text(tr("App history"), a.cut_top(34.0), 18.0, 600, c.text);
    a.cut_top(8.0);
    let hdr = a.cut_top(34.0);
    ui.p.fill(rect(hdr.x, hdr.bottom() - 1.0, hdr.w, 1.0), 0.0, c.text.alpha(0.12));
    let mut hrow = hdr;
    let proc_col = hrow.cut_right(86.0);
    let ram_col = hrow.cut_right(96.0);
    let cpu_col = hrow.cut_right(78.0);
    ui.text(tr("Name"), rect(hrow.x + 10.0, hrow.y + 8.0, hrow.w - 16.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(cpu_col.x, cpu_col.y + 4.0, 1.0, cpu_col.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.right("CPU", rect(cpu_col.x + 4.0, cpu_col.y + 8.0, cpu_col.w - 12.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(ram_col.x, ram_col.y + 4.0, 1.0, ram_col.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.right(tr("Memory"), rect(ram_col.x + 4.0, ram_col.y + 8.0, ram_col.w - 12.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(proc_col.x, proc_col.y + 4.0, 1.0, proc_col.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.right(tr("Processes"), rect(proc_col.x + 4.0, proc_col.y + 8.0, proc_col.w - 12.0, 18.0), 12.0, 600, c.dim);

    let count = filtered_history(st).len();
    if count == 0 {
        ui.center(tr("No results"), a, 13.0, 400, c.dim);
    } else {
        ui.out.body = Some((a, count as f32 * 34.0));
    }
}

fn filtered_startup(st: &State) -> Vec<&smooth_platform::stats::StartupItem> {
    let q = st.draft(Field::FindTasks).trim().to_ascii_lowercase();
    st.startup.iter().filter(|s| q.is_empty() || s.name.to_ascii_lowercase().contains(&q) || s.command.to_ascii_lowercase().contains(&q)).collect()
}

fn filtered_details(st: &State) -> Vec<&smooth_platform::stats::Process> {
    let q = st.draft(Field::FindTasks).trim().to_ascii_lowercase();
    st.top.iter().filter(|p| q.is_empty() || p.exe.to_ascii_lowercase().contains(&q) || p.pid.to_string().contains(&q)).collect()
}

fn filtered_services(st: &State) -> Vec<&smooth_platform::stats::Service> {
    let q = st.draft(Field::FindTasks).trim().to_ascii_lowercase();
    st.services.iter().filter(|s| q.is_empty() || s.name.to_ascii_lowercase().contains(&q) || s.display.to_ascii_lowercase().contains(&q) || (s.pid > 0 && s.pid.to_string().contains(&q))).collect()
}

fn tasks_startup_draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut head = a.cut_top(34.0);
    ui.button(head.cut_right(140.0).center(140.0, 30.0), None, tr("Windows settings"), Kind::Quiet, Act::Url("ms-settings:startupapps".into()));
    head.cut_right(8.0);
    if let Some(sel) = st.tasks_startup_sel.as_ref().and_then(|n| st.startup.iter().find(|s| &s.name == n)) {
        let (lbl, next) = if sel.enabled { (tr("Disable"), false) } else { (tr("Enable"), true) };
        ui.button(head.cut_right(118.0).center(118.0, 30.0), None, lbl, Kind::Normal, Act::ToggleStartup(sel.name.clone(), next));
        head.cut_right(8.0);
    }
    ui.button(head.cut_right(170.0).center(170.0, 30.0), Some(g::ADD), tr("Run new task"), Kind::Quiet, Act::RunNewTask);
    ui.text(tr("Startup apps"), head, 18.0, 600, c.text);
    a.cut_top(8.0);
    let mut hdr = a.cut_top(30.0);
    ui.p.fill(rect(hdr.x, hdr.bottom() - 1.0, hdr.w, 1.0), 0.0, c.text.alpha(0.12));
    let status_col = hdr.cut_right(96.0);
    let name_w = ((hdr.w - 20.0) * 0.42).clamp(140.0, 260.0);
    let name_col = hdr.cut_left(name_w + 10.0);
    ui.text(tr("Name"), rect(name_col.x + 10.0, name_col.y + 6.0, name_col.w - 16.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(hdr.x, hdr.y + 4.0, 1.0, hdr.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.text(tr("Command"), rect(hdr.x + 6.0, hdr.y + 6.0, hdr.w - 12.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(status_col.x, status_col.y + 4.0, 1.0, status_col.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.right(tr("Status"), rect(status_col.x + 4.0, status_col.y + 6.0, status_col.w - 12.0, 18.0), 12.0, 600, c.dim);
    let count = filtered_startup(st).len();
    if count == 0 {
        ui.center(tr("No results"), a, 13.0, 400, c.dim);
    } else {
        ui.out.body = Some((a, count as f32 * 34.0));
    }
}

fn tasks_users_draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.text(tr("Users"), a.cut_top(34.0), 18.0, 600, c.text);
    a.cut_top(8.0);
    let hdr = a.cut_top(44.0);
    ui.p.fill(rect(hdr.x, hdr.bottom() - 1.0, hdr.w, 1.0), 0.0, c.text.alpha(0.12));
    let mut hrow = hdr;
    let net_col = hrow.cut_right(112.0);
    let disk_col = hrow.cut_right(72.0);
    let ram_col = hrow.cut_right(98.0);
    let cpu_col = hrow.cut_right(78.0);
    let status_col = hrow.cut_right(94.0);
    let name_col = hrow;
    let ram_frac = st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32;
    let disk = st.stats.disks.iter().map(|d| d.busy).fold(0.0_f32, f32::max);
    let (down, up) = st.network_rate();

    ui.text(tr("Users"), rect(name_col.x + 10.0, name_col.y + 18.0, name_col.w - 16.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(status_col.x, status_col.y + 4.0, 1.0, status_col.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.text(tr("Status"), rect(status_col.x + 8.0, status_col.y + 18.0, status_col.w - 12.0, 18.0), 12.0, 600, c.dim);
    for (col, top, sub) in
        [(cpu_col, percent(st.stats.cpu), "CPU"), (ram_col, percent(ram_frac), tr("Memory")), (disk_col, percent(disk), tr("Disk")), (net_col, format!("↓{}", speed(down)), tr("Network"))]
    {
        ui.p.fill(rect(col.x, col.y + 4.0, 1.0, col.h - 8.0), 0.0, c.text.alpha(0.08));
        ui.right(&top, rect(col.x + 4.0, col.y + 4.0, col.w - 12.0, 18.0), 14.0, 600, c.text);
        ui.right(sub, rect(col.x + 4.0, col.y + 23.0, col.w - 12.0, 16.0), 11.0, 500, c.dim);
    }

    let r = a.cut_top(42.0);
    let mut line = r;
    let net_cell = line.cut_right(112.0);
    let disk_cell = line.cut_right(72.0);
    let ram_cell = line.cut_right(98.0);
    let cpu_cell = line.cut_right(78.0);
    let status_cell = line.cut_right(94.0);
    let mut name_cell = line.inset(10.0, 0.0);
    ui.p.fill(rect(cpu_cell.x + 1.0, cpu_cell.y + 1.0, cpu_cell.w - 2.0, cpu_cell.h - 2.0), 0.0, heat_bg(&c, st.stats.cpu));
    ui.p.fill(rect(ram_cell.x + 1.0, ram_cell.y + 1.0, ram_cell.w - 2.0, ram_cell.h - 2.0), 0.0, heat_bg(&c, ram_frac));
    ui.p.fill(rect(disk_cell.x + 1.0, disk_cell.y + 1.0, disk_cell.w - 2.0, disk_cell.h - 2.0), 0.0, heat_bg(&c, disk));
    ui.p.fill(rect(net_cell.x + 1.0, net_cell.y + 1.0, net_cell.w - 2.0, net_cell.h - 2.0), 0.0, heat_bg(&c, if down + up > 0.0 { 0.1 } else { 0.0 }));
    let pic = name_cell.cut_left(24.0).center(22.0, 22.0);
    if let Some(avatar) = &st.user_avatar {
        ui.p.image(avatar, pic, 11.0, 1.0);
    } else {
        ui.p.icon(g::PERSON, pic, 15.0, c.accent);
    }
    name_cell.cut_left(8.0);
    let uname = if st.user.is_empty() { "Windows" } else { &st.user };
    ui.text(uname, name_cell, 13.0, 500, c.text);
    ui.text(tr("Running"), status_cell.inset(8.0, 0.0), 12.0, 500, c.good);
    ui.right(&share(st.stats.cpu), rect(cpu_cell.x + 4.0, cpu_cell.y, cpu_cell.w - 12.0, cpu_cell.h), 12.0, 500, c.text);
    ui.right(&bytes(st.stats.mem_used), rect(ram_cell.x + 4.0, ram_cell.y, ram_cell.w - 12.0, ram_cell.h), 12.0, 500, c.text);
    ui.right(&percent(disk), rect(disk_cell.x + 4.0, disk_cell.y, disk_cell.w - 12.0, disk_cell.h), 12.0, 500, c.text);
    ui.right(&speed(down), rect(net_cell.x + 4.0, net_cell.y, net_cell.w - 12.0, net_cell.h), 11.5, 500, c.text);
    ui.p.fill(rect(r.x, r.bottom() - 1.0, r.w, 1.0), 0.0, c.text.alpha(0.06));
}

fn tasks_details_draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut head = a.cut_top(34.0);
    if st.tasks_selected != 0 {
        ui.button(head.cut_right(140.0).center(140.0, 30.0), Some(g::CLOSE), tr("End task"), Kind::Normal, Act::EndProcess(st.tasks_selected));
    }
    ui.text(tr("Details"), head, 18.0, 600, c.text);
    a.cut_top(8.0);

    let hdr = a.cut_top(34.0);
    ui.p.fill(rect(hdr.x, hdr.bottom() - 1.0, hdr.w, 1.0), 0.0, c.text.alpha(0.12));
    let mut hrow = hdr;
    hrow.cut_right(34.0);
    let ram_col = hrow.cut_right(94.0);
    let cpu_col = hrow.cut_right(68.0);
    let acct_col = hrow.cut_right(108.0);
    let pid_col = hrow.cut_right(68.0);
    let status_col = hrow.cut_right(90.0);
    let name_col = hrow;

    ui.text(tr("Name"), rect(name_col.x + 10.0, name_col.y + 8.0, name_col.w - 16.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(status_col.x, status_col.y + 4.0, 1.0, status_col.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.text(tr("Status"), rect(status_col.x + 6.0, status_col.y + 8.0, status_col.w - 12.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(pid_col.x, pid_col.y + 4.0, 1.0, pid_col.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.right("PID", rect(pid_col.x + 4.0, pid_col.y + 8.0, pid_col.w - 12.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(acct_col.x, acct_col.y + 4.0, 1.0, acct_col.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.text(tr("Account"), rect(acct_col.x + 6.0, acct_col.y + 8.0, acct_col.w - 12.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(cpu_col.x, cpu_col.y + 4.0, 1.0, cpu_col.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.spot(cpu_col, "CPU", 4.0, Act::SortTasks(false));
    ui.right("CPU", rect(cpu_col.x + 4.0, cpu_col.y + 8.0, cpu_col.w - 12.0, 18.0), 12.0, 600, if !st.tasks_by_memory { c.accent } else { c.dim });
    ui.p.fill(rect(ram_col.x, ram_col.y + 4.0, 1.0, ram_col.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.spot(ram_col, tr("Memory"), 4.0, Act::SortTasks(true));
    ui.right(tr("Memory"), rect(ram_col.x + 4.0, ram_col.y + 8.0, ram_col.w - 12.0, 18.0), 12.0, 600, if st.tasks_by_memory { c.accent } else { c.dim });

    let count = filtered_details(st).len();
    if count == 0 {
        ui.center(tr("No results"), a, 13.0, 400, c.dim);
    } else {
        ui.out.body = Some((a, count as f32 * 34.0));
    }
}

fn tasks_services_draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut head = a.cut_top(34.0);
    ui.button(head.cut_right(128.0).center(128.0, 30.0), None, tr("Open Services"), Kind::Quiet, Act::Url("services.msc".into()));
    head.cut_right(8.0);
    if let Some(sel) = st.tasks_service_sel.as_ref().and_then(|n| st.services.iter().find(|s| &s.name == n)) {
        if sel.running {
            ui.button(head.cut_right(116.0).center(116.0, 30.0), None, tr("Restart"), Kind::Normal, Act::ServiceAction(sel.name.clone(), "restart"));
            head.cut_right(6.0);
            ui.button(head.cut_right(90.0).center(90.0, 30.0), None, tr("Stop"), Kind::Normal, Act::ServiceAction(sel.name.clone(), "stop"));
        } else {
            ui.button(head.cut_right(96.0).center(96.0, 30.0), None, tr("Start"), Kind::Normal, Act::ServiceAction(sel.name.clone(), "start"));
        }
        head.cut_right(8.0);
    }
    ui.button(head.cut_right(170.0).center(170.0, 30.0), Some(g::ADD), tr("Run new task"), Kind::Quiet, Act::RunNewTask);
    ui.text(tr("Services"), head, 18.0, 600, c.text);
    a.cut_top(8.0);

    let hdr = a.cut_top(34.0);
    ui.p.fill(rect(hdr.x, hdr.bottom() - 1.0, hdr.w, 1.0), 0.0, c.text.alpha(0.12));
    let mut hrow = hdr;
    let status_col = hrow.cut_right(104.0);
    let pid_col = hrow.cut_right(76.0);
    let name_w = ((hrow.w - 10.0) * 0.36).clamp(130.0, 220.0);
    let name_col = hrow.cut_left(name_w + 10.0);
    ui.text(tr("Name"), rect(name_col.x + 10.0, name_col.y + 8.0, name_col.w - 16.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(hrow.x, hrow.y + 4.0, 1.0, hrow.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.text(tr("Description"), rect(hrow.x + 6.0, hrow.y + 8.0, hrow.w - 12.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(pid_col.x, pid_col.y + 4.0, 1.0, pid_col.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.right("PID", rect(pid_col.x + 4.0, pid_col.y + 8.0, pid_col.w - 12.0, 18.0), 12.0, 600, c.dim);
    ui.p.fill(rect(status_col.x, status_col.y + 4.0, 1.0, status_col.h - 8.0), 0.0, c.text.alpha(0.08));
    ui.right(tr("Status"), rect(status_col.x + 4.0, status_col.y + 8.0, status_col.w - 12.0, 18.0), 12.0, 600, c.dim);

    let count = filtered_services(st).len();
    if count == 0 {
        ui.center(tr("No results"), a, 13.0, 400, c.dim);
    } else {
        ui.out.body = Some((a, count as f32 * 34.0));
    }
}

fn startup_exe(cmd: &str) -> String {
    let s = cmd.trim();
    let raw = if let Some(rest) = s.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else if let Some(i) = s.to_ascii_lowercase().find(".exe") {
        &s[..i + 4]
    } else {
        s.split_whitespace().next().unwrap_or("")
    };
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    raw.replace("%windir%", &windir).replace("%SystemRoot%", &windir)
}

pub fn tasks_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let ram_total = st.stats.mem_total.max(1) as f32;
    match st.tasks_tab {
        2 => {
            for p in filtered_history(st) {
                let r = a.cut_top(34.0);
                let mut line = r;
                let proc_col = line.cut_right(86.0);
                let ram_col = line.cut_right(96.0);
                let cpu_col = line.cut_right(78.0);
                let mut nr = line.inset(10.0, 0.0);
                ui.p.fill(rect(cpu_col.x + 1.0, cpu_col.y + 1.0, cpu_col.w - 2.0, cpu_col.h - 2.0), 0.0, heat_bg(&c, p.cpu));
                ui.p.fill(rect(ram_col.x + 1.0, ram_col.y + 1.0, ram_col.w - 2.0, ram_col.h - 2.0), 0.0, heat_bg(&c, p.memory as f32 / ram_total * 2.5));
                ui.picture(&IconRef::App(p.exe.clone()), nr.cut_left(18.0).center(16.0, 16.0));
                nr.cut_left(8.0);
                ui.text(&st.app_name(&p.exe), nr, 12.5, 400, c.text);
                ui.right(&share(p.cpu), rect(cpu_col.x + 4.0, cpu_col.y, cpu_col.w - 12.0, cpu_col.h), 12.0, 500, c.text);
                ui.right(&bytes(p.memory), rect(ram_col.x + 4.0, ram_col.y, ram_col.w - 12.0, ram_col.h), 12.0, 500, c.text);
                ui.right(&p.count.max(1).to_string(), rect(proc_col.x + 4.0, proc_col.y, proc_col.w - 12.0, proc_col.h), 12.0, 400, c.dim);
                ui.p.fill(rect(r.x, r.bottom() - 1.0, r.w, 1.0), 0.0, c.text.alpha(0.04));
            }
            return;
        }
        3 => {
            for item in filtered_startup(st) {
                let r = a.cut_top(34.0);
                if st.tasks_startup_sel.as_deref() == Some(&item.name) {
                    ui.p.fill(r, 4.0, c.text.alpha(0.11));
                }
                let mut line = r;
                let status_col = line.cut_right(96.0);
                let mut left = line.inset(10.0, 0.0);
                ui.spot(r, &item.name, 4.0, Act::SelectStartup(item.name.clone())).tip = Some(item.command.clone());
                let name_w = (left.w * 0.42).clamp(140.0, 260.0);
                let mut nr = left.cut_left(name_w);
                let exe = startup_exe(&item.command);
                if !exe.is_empty() {
                    ui.picture(&IconRef::App(exe), nr.cut_left(18.0).center(16.0, 16.0));
                    nr.cut_left(8.0);
                }
                ui.text(&item.name, nr, 12.5, 500, c.text);
                ui.text(&item.command, left.inset(6.0, 0.0), 11.5, 400, c.dim);
                ui.right(
                    if item.enabled { tr("On") } else { tr("Off") },
                    rect(status_col.x + 4.0, status_col.y, status_col.w - 12.0, status_col.h),
                    12.0,
                    500,
                    if item.enabled { c.good } else { c.dim },
                );
                ui.p.fill(rect(r.x, r.bottom() - 1.0, r.w, 1.0), 0.0, c.text.alpha(0.04));
            }
            return;
        }
        5 => {
            let uname = if st.user.is_empty() { "Windows" } else { &st.user };
            for p in filtered_details(st) {
                let r = a.cut_top(34.0);
                if st.tasks_selected == p.pid && p.pid != 0 {
                    ui.p.fill(r, 4.0, c.text.alpha(0.11));
                }
                let mut line = r;
                let end = line.cut_right(34.0).center(24.0, 24.0);
                let ram_col = line.cut_right(94.0);
                let cpu_col = line.cut_right(68.0);
                let acct_col = line.cut_right(108.0);
                let pid_col = line.cut_right(68.0);
                let status_col = line.cut_right(90.0);
                let name_col = line;

                ui.p.fill(rect(cpu_col.x + 1.0, cpu_col.y + 1.0, cpu_col.w - 2.0, cpu_col.h - 2.0), 0.0, heat_bg(&c, p.cpu));
                ui.p.fill(rect(ram_col.x + 1.0, ram_col.y + 1.0, ram_col.w - 2.0, ram_col.h - 2.0), 0.0, heat_bg(&c, p.memory as f32 / ram_total * 2.5));

                ui.spot(rect(name_col.x, name_col.y, r.w - 34.0, r.h), &p.exe, 4.0, Act::SelectTask(p.pid));
                ui.icon_button(end, g::CLOSE, tr("End task"), Act::EndProcess(p.pid));

                ui.text(tr("Running"), status_col.inset(6.0, 0.0), 11.5, 400, c.dim);
                ui.right(&p.pid.to_string(), rect(pid_col.x + 4.0, pid_col.y, pid_col.w - 12.0, pid_col.h), 12.0, 400, c.dim);
                ui.text(uname, acct_col.inset(6.0, 0.0), 11.5, 400, c.dim);
                ui.right(&share(p.cpu), rect(cpu_col.x + 4.0, cpu_col.y, cpu_col.w - 12.0, cpu_col.h), 12.0, 500, c.text);
                ui.right(&bytes(p.memory), rect(ram_col.x + 4.0, ram_col.y, ram_col.w - 12.0, ram_col.h), 12.0, 500, c.text);

                let mut nr = name_col.inset(10.0, 0.0);
                ui.picture(&IconRef::App(p.exe.clone()), nr.cut_left(18.0).center(16.0, 16.0));
                nr.cut_left(8.0);
                ui.text(&p.exe, nr, 12.5, 400, c.text);
                ui.p.fill(rect(r.x, r.bottom() - 1.0, r.w, 1.0), 0.0, c.text.alpha(0.04));
            }
            return;
        }
        6 => {
            for s in filtered_services(st) {
                let r = a.cut_top(34.0);
                if st.tasks_service_sel.as_deref() == Some(&s.name) {
                    ui.p.fill(r, 4.0, c.text.alpha(0.11));
                }
                let mut line = r;
                let status_col = line.cut_right(104.0);
                let pid_col = line.cut_right(76.0);
                let mut left = line.inset(10.0, 0.0);
                ui.spot(r, &s.name, 4.0, Act::SelectService(s.name.clone()));
                let name_w = (left.w * 0.36).clamp(130.0, 220.0);
                ui.text(&s.name, left.cut_left(name_w), 12.5, 500, c.text);
                ui.text(&s.display, left.inset(6.0, 0.0), 11.5, 400, c.dim);
                let pid_str = if s.pid > 0 { s.pid.to_string() } else { String::new() };
                ui.right(&pid_str, rect(pid_col.x + 4.0, pid_col.y, pid_col.w - 12.0, pid_col.h), 12.0, 400, c.dim);
                ui.right(
                    if s.running { tr("Running") } else { tr("Stopped") },
                    rect(status_col.x + 4.0, status_col.y, status_col.w - 12.0, status_col.h),
                    12.0,
                    500,
                    if s.running { c.good } else { c.dim },
                );
                ui.p.fill(rect(r.x, r.bottom() - 1.0, r.w, 1.0), 0.0, c.text.alpha(0.04));
            }
            return;
        }
        0 => {}
        _ => return,
    }
    for row in task_rows(st) {
        let r = a.cut_top(34.0);
        match row {
            TaskRow::Section(label) => {
                ui.text(&label, rect(r.x + 10.0, r.y + 8.0, r.w - 20.0, 20.0), 12.5, 600, c.text);
            }
            TaskRow::Proc(p) => {
                let selected = st.tasks_selected == p.pid && p.pid != 0;
                if selected {
                    ui.p.fill(r, 4.0, c.text.alpha(0.11));
                }
                let mut line = r;
                let end = line.cut_right(34.0).center(24.0, 24.0);
                let net_col = line.cut_right(84.0);
                let disk_col = line.cut_right(76.0);
                let ram_col = line.cut_right(96.0);
                let cpu_col = line.cut_right(78.0);
                let name_col = line;

                // Heatmap cell backgrounds like Windows 11 Task Manager
                ui.p.fill(rect(cpu_col.x + 1.0, cpu_col.y + 1.0, cpu_col.w - 2.0, cpu_col.h - 2.0), 0.0, heat_bg(&c, p.cpu));
                ui.p.fill(rect(ram_col.x + 1.0, ram_col.y + 1.0, ram_col.w - 2.0, ram_col.h - 2.0), 0.0, heat_bg(&c, p.memory as f32 / ram_total * 2.5));
                ui.p.fill(rect(disk_col.x + 1.0, disk_col.y + 1.0, disk_col.w - 2.0, disk_col.h - 2.0), 0.0, heat_bg(&c, 0.0));
                ui.p.fill(rect(net_col.x + 1.0, net_col.y + 1.0, net_col.w - 2.0, net_col.h - 2.0), 0.0, heat_bg(&c, 0.0));

                ui.spot(rect(name_col.x, name_col.y, r.w - 34.0, r.h), &st.app_name(&p.exe), 4.0, Act::SelectTask(p.pid));
                ui.icon_button(end, g::CLOSE, tr("End task"), Act::EndProcess(p.pid));

                ui.right(&share(p.cpu), rect(cpu_col.x + 4.0, cpu_col.y, cpu_col.w - 12.0, cpu_col.h), 12.0, 500, c.text);
                ui.right(&bytes(p.memory), rect(ram_col.x + 4.0, ram_col.y, ram_col.w - 12.0, ram_col.h), 12.0, 500, c.text);
                ui.right("0 MB/s", rect(disk_col.x + 4.0, disk_col.y, disk_col.w - 12.0, disk_col.h), 11.5, 400, c.dim);
                ui.right("0 Mbps", rect(net_col.x + 4.0, net_col.y, net_col.w - 12.0, net_col.h), 11.5, 400, c.dim);

                let mut nr = name_col.inset(10.0, 0.0);
                ui.picture(&IconRef::App(p.exe.clone()), nr.cut_left(18.0).center(16.0, 16.0));
                nr.cut_left(8.0);
                let name = if p.count > 1 { format!("{} ({})", st.app_name(&p.exe), p.count) } else { st.app_name(&p.exe) };
                ui.text(&name, nr, 12.5, 400, c.text);
                ui.p.fill(rect(r.x, r.bottom() - 1.0, r.w, 1.0), 0.0, c.text.alpha(0.04));
            }
        }
    }
}

fn resource_limits(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut content = r.inset(12.0, 7.0);
    content.cut_top(19.0);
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
            ui.text(&super::bar::quota_number(&st.cfg.ai, w, super::bar::utc(st)), cell, 12.5, 600, if used > 0.8 { load_color(&c, used) } else { c.text });
        }
    }
}

struct ResourceCard {
    tile: Island,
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

fn resource_cards(st: &State, monitor: isize) -> Vec<ResourceCard> {
    let mut cards = Vec::new();
    let ram = st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32;
    if st.metric_on(monitor, Island::Cpu) {
        cards.push(ResourceCard { tile: Island::Cpu, label: "CPU".into(), value: ResourceCardValue::Text(percent(st.stats.cpu)), glyph: g::CPU, fraction: Some(st.stats.cpu) });
    }
    if st.metric_on(monitor, Island::Memory) {
        cards.push(ResourceCard { tile: Island::Memory, label: "RAM".into(), value: ResourceCardValue::Text(percent(ram)), glyph: g::MEMORY, fraction: Some(ram) });
    }
    if st.metric_on(monitor, Island::Gpu) {
        let (text, fraction) = gpu_value(st);
        cards.push(ResourceCard { tile: Island::Gpu, label: "GPU".into(), value: ResourceCardValue::Text(text), glyph: g::GPU, fraction });
    }
    if st.metric_on(monitor, Island::Disk) {
        let disk = st.disk().map_or_else(|| "—".into(), |d| bytes(d.free));
        let used = st.disk().map_or(0.0, |d| 1.0 - d.free as f32 / d.total.max(1) as f32);
        cards.push(ResourceCard { tile: Island::Disk, label: tr("Disk").into(), value: ResourceCardValue::Text(disk), glyph: g::DISK, fraction: Some(used) });
    }
    if st.metric_on(monitor, Island::Network) {
        let (down, up) = st.network_rate();
        cards.push(ResourceCard { tile: Island::Network, label: tr("Network").into(), value: ResourceCardValue::Network { down: speed(down), up: speed(up) }, glyph: g::NETWORK, fraction: None });
    }
    if st.cluster_ai(monitor) {
        cards.push(ResourceCard { tile: Island::Ai, label: tr("AI limits").into(), value: ResourceCardValue::Ai, glyph: g::BOLT, fraction: None });
    }
    cards
}

fn big(ui: &mut Ui, a: &mut Rect, v: f32, what: &str, history: &std::collections::VecDeque<f32>) {
    let c = ui.c;
    let r = a.cut_top(80.0);
    a.cut_top(12.0);
    ui.card(r);
    let mut q = r.inset(16.0, 0.0);
    let ring = q.cut_left(56.0);
    ui.p.ring(ring.cx(), ring.cy(), 24.0, 6.0, v, load_color(&c, v), c.track);
    q.cut_left(16.0);
    let plot = q.cut_right((q.w - 94.0).max(0.0)).inset(2.0, 17.0);
    if history.len() >= 2 && plot.w > 24.0 {
        let history: Vec<_> = history.iter().copied().collect();
        ui.p.chart(plot, &history, 2.0, load_color(&c, v), true);
    }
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
fn top(ui: &mut Ui, mut a: Rect, order: Ranking) {
    let (st, c) = (ui.st, ui.c);
    let label = match order {
        Ranking::Memory => tr("Takes the most memory"),
        Ranking::Cpu => tr("Works the hardest"),
        Ranking::Gpu => tr("Highest GPU usage"),
    };
    ui.text(label, a.cut_top(28.0), 12.5, 600, c.dim);
    a.cut_top(6.0);
    if st.top.is_empty() && order == Ranking::Gpu {
        ui.center(tr("No active apps"), a, 13.0, 400, c.faint);
    }
    for p in st.top.iter().take(TOP.min((a.h / 38.0) as usize)) {
        let mut r = a.cut_top(38.0);
        ui.picture(&IconRef::App(p.exe.clone()), r.cut_left(26.0).center(24.0, 24.0));
        r.cut_left(10.0);
        let value = match order {
            Ranking::Memory => bytes(p.memory),
            Ranking::Cpu => share(p.cpu),
            Ranking::Gpu => share(p.gpu),
        };
        ui.right(&value, r.cut_right(74.0), 12.5, 600, c.text);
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
    let pinned = st.tray_right(ctx.monitor);
    let mut order = st.cfg.bar.arranged_on(pinned, st.display(ctx.monitor));
    st.cfg.bar.sort_by_anchor(&mut order, st.alignment(ctx.monitor), pinned);
    for &i in order.iter().chain(Island::ALL.iter().filter(|i| !order.contains(i))) {
        if ctx.extra & (1 << i as u32) != 0 {
            let panel = if i == Island::Bluetooth { What::Quick(Quick::Bluetooth) } else { What::Widget(i) };
            entries.push((super::settings::row_tile(&st.cfg.bar, i).1.to_owned(), Act::Open(panel)));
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
        } else if let Act::Open(What::Quick(Quick::Bluetooth)) = act {
            s.alt = Act::Open(What::Settings(Page::SystemTray));
            ui.p.icon(g::BLUETOOTH, icon, 23.0, ui.c.accent);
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
    if matches!(w, What::Widget(Island::Ai) | What::ResourceDetail(Island::Ai)) {
        return super::ai::body(ui);
    }
    if matches!(w, What::Widget(Island::Disk) | What::ResourceDetail(Island::Disk)) {
        let c = ui.c;
        let selected = st.disk().map(|d| d.letter);
        let mut drives: Vec<_> = st.stats.disks.iter().collect();
        drives.sort_by_key(|d| Some(d.letter) != selected);
        for d in drives {
            let r = a.cut_top(72.0).inset(0.0, 4.0);
            ui.card(r);
            if Some(d.letter) == selected && !st.cfg.bar.widgets.drive.is_empty() {
                ui.p.stroke(r.inset(0.5, 0.5), 14.0, 1.0, ui.c.accent);
            }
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
        return;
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
        assert!(resource_cards(&st, 0).is_empty());
        assert!(!st.widget_ready(0, Island::Memory));
        st.cfg.bar.order.push(Island::Cpu);
        assert!(st.widget_ready(0, Island::Memory));
        assert_eq!(resource_cards(&st, 0).len(), 1);
        st.cfg.bar.widgets.hide_ai = false;
        assert_eq!(resource_cards(&st, 0).len(), 2);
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
