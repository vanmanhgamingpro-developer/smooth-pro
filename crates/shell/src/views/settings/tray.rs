use super::*;

pub(super) fn icons(l: &mut List) {
    let t = &l.ui.st.cfg.tray;
    let arrow = |v| Rc::new(move |c: &mut Config| c.tray.arrow_last = v) as Change;
    l.pick(tr("Arrow position"), "", &[(tr("Left"), !t.arrow_last, arrow(false)), (tr("Right"), t.arrow_last, arrow(true))]);
    l.adjust(tr("Tray icon size"), "", t.icon_size.into(), Control::TraySize, " px");
    l.adjust(tr("Icon spacing"), "", t.icon_gap.into(), Control::TrayGap, " px");
    l.adjust(tr("Rows in the menu"), "", t.rows.into(), Control::TrayRows, "");
    l.adjust(tr("Alert duration"), tr("Show the icon for tray alerts"), t.attention_seconds.into(), Control::AlertSeconds, " s");
    l.adjust(tr("Visible icon limit"), tr("0 adapts to the screen"), t.max_pins.into(), Control::TrayLimit, "");
}

pub(super) fn clock(l: &mut List) {
    let st = l.ui.st;
    let t = &st.cfg.tray;
    let (time, date) = crate::views::system_tray::labels(st);
    let r = l.a.cut_top(64.0).inset(0.0, 4.0);
    if !l.dry {
        let c = l.ui.c;
        l.ui.p.fill(r, ROW_RADIUS, c.well);
        if t.two_rows && !date.is_empty() {
            l.ui.center(&time, r.offset(0.0, -9.0), 13.5, 600, c.text);
            l.ui.center(&date, r.offset(0.0, 9.0), 12.5, 400, c.dim);
        } else {
            l.ui.center(&format!("{date}  {time}"), r, 13.5, 600, c.text);
        }
    }
    let pick = |v| Rc::new(move |c: &mut Config| c.general.clock = v) as Change;
    let current = st.cfg.general.clock;
    l.pick(tr("Clock"), "", &[(tr("Auto"), current == Clock::Auto, pick(Clock::Auto)), ("24 h", current == Clock::H24, pick(Clock::H24)), ("12 h", current == Clock::H12, pick(Clock::H12))]);
    let r = l.a.cut_top(44.0).inset(0.0, 4.0);
    if !l.dry {
        let data = [tr("System"), tr("Short date"), tr("Weekday"), "ISO", tr("Time only")];
        let items: Vec<_> = DayLabel::ALL.iter().zip(data).map(|(&v, label)| (label.into(), t.date == v, Act::Set(Rc::new(move |c| c.tray.date = v)))).collect();
        l.ui.segments(r, &items);
    }
    l.toggle(tr("Second time zone"), "", t.second_zone, |c| c.tray.second_zone ^= true);
    if t.second_zone {
        l.adjust(tr("UTC offset"), tr("Fixed offset in hours"), t.utc_offset.into(), Control::Zone, " h");
    }
}

pub(super) fn order(l: &mut List) {
    use StatusItem::*;
    l.section(tr("System button order"));
    let buttons = &l.ui.st.cfg.tray.buttons;
    for (index, &button) in buttons.iter().enumerate() {
        let name = match button {
            Weather => tr("Weather"),
            Privacy => tr("Privacy indicators"),
            Keyboard => tr("Touch keyboard"),
            Language => tr("Keyboard layout"),
            Network => tr("Network"),
            Volume => tr("Volume"),
            Battery => tr("Battery"),
            Bluetooth => tr("Bluetooth batteries"),
            Clock => tr("Date and time"),
            Bell => tr("Notification bell"),
            Desktop => tr("Show desktop"),
        };
        if let Some(mut q) = l.row(name, "", 82.0) {
            for (pos, glyph, label) in [(Some(index + 1), g::DOWN, tr("Move right")), (index.checked_sub(1), g::UP, tr("Move left"))] {
                let r = q.cut_right(40.0).center(32.0, 32.0);
                if let Some(next) = pos.filter(|&x| x < buttons.len()) {
                    let to = buttons[next];
                    let change = Act::Set(Rc::new(move |c| {
                        let list = &mut c.tray.buttons;
                        if let (Some(a), Some(b)) = (list.iter().position(|v| *v == button), list.iter().position(|v| *v == to)) {
                            list.swap(a, b);
                        }
                    }));
                    l.ui.icon_button(r, glyph, label, change).detail = name.into();
                }
            }
        }
    }
    l.button(tr("System button order"), "", tr("Reset"), Act::Set(Rc::new(|c| c.tray.buttons = StatusItem::ALL.to_vec())));
}
