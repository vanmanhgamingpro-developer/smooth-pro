//! Notification icons on the bar and their standalone, scrollable overflow.
use super::bar::Flow;
use super::quick::tray_icon;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::Edge;
use smooth_core::i18n::tr;

const CELL: f32 = 40.0;
const PAD: f32 = 8.0;

pub(super) fn bar(f: &mut Flow, st: &State, ctx: Ctx) {
    let icons = st.tray_icons(ctx.w);
    let arrow = st.cfg.tray.chevron && !icons.overflow.is_empty();
    if !arrow && icons.visible.is_empty() {
        return;
    }
    f.gap(5.0);
    let cell = st.cfg.tray.cell();
    let chevron = |ui: &mut Ui, r: smooth_core::Rect| {
        let title = tr("Hidden icons");
        let s = ui.spot(r.center(32.0, 32.0), title, 12.0, Act::Toggle(What::Overflow));
        s.tip = Some(title.into());
        s.detail = icons.overflow.len().to_string();
        s.alt = Act::Open(What::Settings(Page::SystemTray));
        ui.out.sprites.push(Sprite { key: "overflow".into(), r: r.center(18.0, 18.0), draw: Drawn::Chevron(st.edge(ctx.monitor) == Edge::Bottom), magnify: false });
    };
    if arrow && !st.cfg.tray.arrow_last {
        f.add(32.0, chevron);
    }
    for i in icons.visible {
        f.add(cell, |ui, r| tray_icon(ui, i, r.center(cell, 32.0)));
    }
    if arrow && st.cfg.tray.arrow_last {
        f.add(32.0, chevron);
    }
    f.gap(5.0);
}

fn grid(st: &State, ctx: Ctx) -> (usize, f32) {
    let count = st.tray_icons(ctx.w).overflow.len();
    let columns = st.cfg.tray.columns.min(count.max(1)).min(((ctx.w - 32.0) / CELL) as usize).max(1);
    (columns, count.div_ceil(columns) as f32 * CELL)
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let (columns, height) = grid(st, ctx);
    if height == 0.0 {
        return (188.0, 60.0);
    }
    (2.0 * PAD + CELL * columns as f32, (2.0 * PAD + height.min(st.cfg.tray.rows as f32 * CELL)).min((ctx.h - 100.0).max(56.0)))
}

pub fn draw(ui: &mut Ui) {
    let (_, height) = grid(ui.st, ui.ctx);
    let a = ui.p.area().inset(PAD, PAD);
    if height == 0.0 {
        ui.center(tr("Drop an icon here"), a, 13.0, 400, ui.c.dim);
    } else {
        ui.out.body = Some((a, height));
    }
}

pub fn body(ui: &mut Ui) {
    let mut a = ui.p.area();
    let (columns, _) = grid(ui.st, ui.ctx);
    for row in ui.st.tray_icons(ui.ctx.w).overflow.chunks(columns) {
        for (i, cell) in row.iter().zip(a.cut_top(CELL).columns(columns, 0.0)) {
            tray_icon(ui, *i, cell.center(38.0, 38.0));
        }
    }
}
