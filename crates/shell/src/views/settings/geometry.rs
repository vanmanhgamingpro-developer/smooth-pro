use super::*;

pub(super) fn preview(l: &mut List) {
    let st = l.ui.st;
    let r = l.a.cut_top(58.0).inset(0.0, 4.0);
    if l.dry {
        return;
    }
    let mut ctx = l.ui.ctx;
    let list = crate::layout::islands(st, l.ui.p.shared(), &mut ctx, None);
    let pal = l.ui.c;
    let p = &mut l.ui.p;
    p.fill(r, 14.0, pal.well);
    let track = r.inset(12.0, 0.0);
    let k = track.w / ctx.w;
    for (i, tile) in &list {
        let h = if *i == Island::Apps { 18.0 } else { 14.0 };
        let y = if ctx.wrapped == 0 {
            r.cy()
        } else if ctx.second_row(*i) == (st.edge(ctx.monitor) == Edge::Bottom) {
            r.cy() - 10.0
        } else {
            r.cy() + 10.0
        };
        let bar = rect(track.x + tile.x * k, y - h * 0.5, (tile.w * k - 1.0).max(3.0), h);
        p.fill(bar, 5.0, if *i == Island::Apps { pal.accent } else { pal.dim });
    }
    p.fill(rect(track.cx(), track.y + 4.0, 1.0, track.h - 8.0), 0.5, pal.text.alpha(0.7));
    if let (Some((_, first)), Some((_, last))) = (list.first(), list.iter().rev().find(|(i, _)| !ctx.second_row(*i) && (!st.tray_right(ctx.monitor) || !i.system()))) {
        let mid = list.iter().find(|(i, _)| *i == Island::Apps && st.cfg.bar.center_apps).map_or((first.x + last.right()) / 2.0, |(_, r)| r.cx());
        p.circle(track.x + mid * k, track.bottom() - 6.0, 3.0, pal.accent);
    }
}
pub(super) fn rows(l: &mut List) {
    let bar = &l.ui.st.cfg.bar;
    let g = &bar.geometry;
    l.section(tr("Size and shape"));
    let shape = |v| Rc::new(move |c: &mut Config| c.bar.geometry.shape = v) as Change;
    l.pick(
        tr("Taskbar style"),
        "",
        &[
            (tr("Separate tiles"), g.shape == BarShape::Islands, shape(BarShape::Islands)),
            (tr("Joined"), g.shape == BarShape::Joined, shape(BarShape::Joined)),
            (tr("Dividers"), g.shape == BarShape::Divided, shape(BarShape::Divided)),
        ],
    );
    if g.shape != BarShape::Islands {
        l.toggle(tr("Full-width background"), tr("Panels open above the joined bar"), g.stretch, |c| c.bar.geometry.stretch ^= true);
        l.toggle(tr("Touch screen edges"), tr("Remove the gap around the joined bar"), g.edge_to_edge, |c| c.bar.geometry.edge_to_edge ^= true);
        l.toggle(tr("Square corners"), tr("Remove rounded corners from the joined bar"), g.square_corners, |c| c.bar.geometry.square_corners ^= true);
    }
    let active = format!("{}  ·  {} px", tr("Effective height"), bar.height());
    l.adjust(tr("Bar height"), &active, g.height.into(), Control::Height, " px");
    l.adjust(tr("App padding"), "", g.padding.into(), Control::Padding, " px");
    l.adjust(tr("Icon spacing"), "", g.icon_gap.into(), Control::IconGap, " px");
    l.adjust(tr("Start size"), "", g.start_size.into(), Control::StartSize, " px");
    l.adjust(tr("Maximum width"), tr("Keeps room for Start and system buttons"), g.width.into(), Control::Width, "%");
    if g.shape == BarShape::Islands {
        l.toggle(tr("Second row for widgets"), tr("Move widgets to a second row when space runs out"), g.wrap_widgets, |c| c.bar.geometry.wrap_widgets ^= true);
    }
    l.section(tr("Tile positions"));
    l.note(tr("Choose where each tile sits within the taskbar row. Home has its own control above."));
    for i in [Island::Apps, Island::Tray, Island::Status] {
        if !l.ui.st.cfg.tray.align_right || !i.system() {
            widget::anchor(l, i);
        }
    }
    l.button(tr("Anchor"), "", tr("Reset"), Act::Set(Rc::new(|c| c.bar.geometry.anchors.clear())));
    l.button(
        tr("Size and shape"),
        "",
        tr("Reset"),
        Act::Set(Rc::new(|c| {
            let g = &mut c.bar.geometry;
            *g = Geometry {
                anchors: std::mem::take(&mut g.anchors),
                priority: std::mem::take(&mut g.priority),
                locked: std::mem::take(&mut g.locked),
                min_width: std::mem::take(&mut g.min_width),
                max_width: std::mem::take(&mut g.max_width),
                ..Default::default()
            };
        })),
    );
}
