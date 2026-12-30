use super::*;
use crate::editor::Tab;
use smooth_core::appearance::{Finish, Ink, Paint, Scope};
use smooth_core::color::{rgb, Color};
use smooth_core::preset::{BuiltIn, Preset};

pub(super) fn choices(l: &mut List, actions: Vec<(&str, bool, Command)>) {
    let row = l.a.cut_top(43.0).inset(0.0, 4.0);
    if !l.dry {
        let items: Vec<_> = actions.into_iter().map(|(label, on, cmd)| (label.to_string(), on, cmd.into())).collect();
        l.ui.segments(row, &items);
    }
}

pub(super) fn rows(l: &mut List) -> bool {
    let st = l.ui.st;
    let e = &st.editor;
    choices(
        l,
        vec![
            (tr("Glass and colour"), e.tab == Tab::Glass, Command::Tab(Tab::Glass)),
            (tr("Presets"), e.tab == Tab::Presets, Command::Tab(Tab::Presets)),
            (tr("Theme and motion"), e.tab == Tab::Motion, Command::Tab(Tab::Motion)),
        ],
    );
    if let Some(night) = st.scheduled {
        let rules = &st.cfg.context;
        let active = if night { &rules.dark } else { &rules.light };
        if st.cfg.presets.contains_key(active) {
            l.button(tr("Active rule"), active, tr("Pause rules"), Act::Set(Rc::new(|c| c.context.paused = true)));
        }
    }
    if !e.message.is_empty() {
        l.note(&e.message);
    }
    match e.tab {
        Tab::Glass => glass(l),
        Tab::Presets => presets(l),
        Tab::Motion => return false,
    }
    true
}

fn glass(l: &mut List) {
    let st = l.ui.st;
    let scope = st.editor.scope;
    let tile = matches!(scope, Scope::Tile(_));
    let panels = matches!(scope, Scope::Panels | Scope::Home | Scope::Start | Scope::Settings | Scope::Menu);
    choices(
        l,
        vec![
            (tr("All"), scope == Scope::All, Command::Scope(Scope::All)),
            (tr("Taskbar"), scope == Scope::Taskbar, Command::Scope(Scope::Taskbar)),
            (tr("Panels"), panels, Command::Scope(Scope::Panels)),
            (tr("One tile"), tile, Command::Scope(Scope::Tile(Island::Apps))),
        ],
    );
    if panels {
        choices(
            l,
            [(tr("All"), Scope::Panels), (tr("Home"), Scope::Home), (tr("Start"), Scope::Start), (tr("Menu"), Scope::Menu), (tr("Settings"), Scope::Settings)]
                .into_iter()
                .map(|(s, k)| (s, k == scope, Command::Scope(k)))
                .collect(),
        );
    }
    if tile {
        for group in Island::ALL.chunks(4) {
            choices(l, group.iter().map(|&i| (super::tile(i).1, scope == Scope::Tile(i), Command::Scope(Scope::Tile(i)))).collect());
        }
    }
    let look = &st.cfg.look;
    let f = st.finish(scope, l.ui.ctx.monitor);
    let layer = look.surfaces.layer(scope);
    let material = f.material.unwrap_or(look.glass);
    let actual = st.material(&f, l.ui.ctx.monitor);
    let pal = f.palette(st.pal, st.accent, st.look.accent, actual == Glass::Solid);
    let opacity = f.opacity.unwrap_or((st.pal.tint.0.a * 100.0).round() as u8);
    let sample = l.a.cut_top(78.0).inset(0.0, 6.0);
    if !l.dry {
        let p = &mut l.ui.p;
        p.fill_gradient(sample, 16.0, &[(0.0, rgb(0x122343)), (0.5, rgb(0x617aa5)), (1.0, rgb(0xd9c6b8))], true);
        let r = sample.inset(16.0, 11.0);
        let radius = (f.radius.unwrap_or(22) as f32).min(r.h * 0.5);
        p.fill_gradient(r, radius, &[(0.0, pal.tint.0), (1.0, pal.tint.1)], false);
        if f.border != Some(0) {
            p.stroke(r, radius, f.border.unwrap_or(1) as f32, pal.rim);
        }
        let mut a = r.inset(20.0, 0.0);
        let app = a.cut_left(24.0);
        p.icon(g::APPS, app, 18.0, pal.accent);
        p.fill(rect(app.cx() - 7.0, r.bottom() - 4.0, 14.0, 2.0), 1.0, pal.accent);
        a.cut_left(12.0);
        p.icon(g::FOLDER, a.cut_left(24.0), 18.0, rgb(0xf8bf42));
        a.cut_left(18.0);
        l.ui.right("18:47", a.cut_right(62.0), 13.0, 600, pal.text);
        l.ui.right("↓ 124 KB/s    ↑ 36 KB/s", a.cut_right(168.0), 12.0, 500, pal.dim);
        l.ui.text(&format!("{}   {}%", pal.tint.0.hex().to_uppercase(), (pal.tint.0.a * 100.0).round()), a, 12.5, 600, pal.text);
    }
    let m = |v| Rc::new(move |c: &mut Config| c.look.surfaces.edit(scope).material = Some(v)) as Change;
    l.pick(
        tr("Material"),
        "",
        &[(tr("Live"), material == Glass::Live, m(Glass::Live)), (tr("Wallpaper"), material == Glass::Wallpaper, m(Glass::Wallpaper)), (tr("Solid"), material == Glass::Solid, m(Glass::Solid))],
    );
    if !st.look.transparency && material != Glass::Solid {
        let on = f.wallpaper_fallback == Some(true);
        let hint = if on { tr("Using wallpaper. Transparency is off in Windows.") } else { tr("Using solid colour. Transparency is off in Windows.") };
        l.switch(tr("Use wallpaper when transparency is off"), hint, on, Act::Set(Rc::new(move |c| c.look.surfaces.edit(scope).wallpaper_fallback = Some(!on))));
    } else if material == Glass::Live && actual == Glass::Wallpaper && !st.live_glass(l.ui.ctx.monitor) {
        l.note(tr("Live glass is unavailable on this display. Using wallpaper."));
    }
    if actual != Glass::Solid {
        l.adjust(tr("Background opacity"), tr("Slide left to see more behind the bar"), opacity.into(), Control::Opacity, "%");
    } else if material == Glass::Solid {
        l.note(tr("Solid colour uses 100% opacity."));
    }
    if actual == Glass::Wallpaper {
        l.adjust(tr("Wallpaper blur"), "", f.blur.unwrap_or(9).into(), Control::Blur, "");
    }
    let v = f.paint.unwrap_or_default();
    let select = |p| {
        Rc::new(move |c: &mut Config| {
            let layer = c.look.surfaces.edit(scope);
            layer.paint = Some(p);
            if p == Paint::Custom && layer.color.is_none() {
                layer.color = Some("#101C32".into());
            }
        }) as Change
    };
    l.pick(
        tr("Background colour"),
        "",
        &[
            (tr("Theme"), v == Paint::Theme, select(Paint::Theme)),
            ("Windows", v == Paint::Windows, select(Paint::Windows)),
            (tr("Wallpaper"), v == Paint::Wallpaper, select(Paint::Wallpaper)),
            ("HEX", v == Paint::Custom, select(Paint::Custom)),
        ],
    );
    l.swatch(tr("Custom colour"), Swatch::Fill, &pal.tint.0.hex().to_uppercase());
    let colors = ["#101C32", "#112039", "#131820", "#24374E", "#343045", "#143334", "#592438", "#F3F6FC"];
    if let Some(mut q) = l.row(tr("Colour palette"), "", 316.0) {
        for hex in colors.into_iter().rev() {
            let r = q.cut_right(38.0).center(32.0, 32.0);
            let c = Color::parse(hex).unwrap_or(Color::BLACK);
            l.ui.p.fill(r, 10.0, c);
            l.ui.p.stroke(r, 10.0, 1.0, l.ui.c.line);
            if c.hex() == pal.tint.0.hex() {
                l.ui.p.icon(g::CHECK, r, 13.0, pal.text);
            }
            l.ui.spot(r, hex, 10.0, Command::Color(Swatch::Fill, hex.into()).into()).role = Role::Radio(c.hex() == pal.tint.0.hex());
        }
    }
    if !look.recent.is_empty() {
        if let Some(mut q) = l.row(tr("Recent colours"), "", 300.0) {
            for hex in &look.recent {
                let r = q.cut_right(36.0).center(30.0, 30.0);
                l.ui.p.fill(r, 9.0, Color::parse(hex).unwrap_or(Color::BLACK));
                l.ui.spot(r, hex, 9.0, Command::Color(Swatch::Fill, hex.clone()).into());
            }
        }
    }
    if actual == Glass::Live {
        l.note(tr("Windows manages Live blur. Choose Wallpaper to adjust blur."));
    }
    if f.legible == Some(true) && opacity < 90 && actual != Glass::Solid {
        l.note(tr("Readability raises opacity to 90%."));
    }
    l.adjust(tr("Corner radius"), tr("Limited to half the height"), f.radius.unwrap_or(if panels { 28 } else { 22 }).into(), Control::Radius, " px");
    l.adjust(tr("Border opacity"), "", f.border_opacity.unwrap_or((pal.rim.a * 100.0).round() as u8).into(), Control::BorderOpacity, "%");
    l.adjust(tr("Shadow"), "", f.shadow.unwrap_or(if pal.dark { 100 } else { 55 }).into(), Control::Shadow, "%");
    l.switch(
        tr("Improve readability"),
        tr("Strengthen text and its background"),
        f.legible.unwrap_or(false),
        Act::Set(Rc::new(move |c| c.look.surfaces.edit(scope).legible = Some(f.legible != Some(true)))),
    );
    let inherit = if scope == Scope::All {
        tr("Theme defaults")
    } else if tile {
        tr("Inherit from Taskbar")
    } else if panels && scope != Scope::Panels {
        tr("Inherit from panels")
    } else {
        tr("Inherit global style")
    };
    if *layer == Finish::default() {
        l.note(inherit);
    } else {
        l.button(tr("This section"), inherit, tr("Reset"), Command::Reset(scope).into());
    }
    l.switch(tr("Advanced"), tr("Border, gradient, shadow, saturation and text"), st.editor.advanced, Command::Advanced.into());
    if st.editor.advanced {
        l.adjust(tr("Border thickness"), "", f.border.unwrap_or(1).into(), Control::Border, " px");
        l.swatch(tr("Border colour"), Swatch::Border, &pal.rim.hex());
        l.adjust(tr("Top highlight"), "", f.highlight.unwrap_or(70).into(), Control::Highlight, "%");
        l.adjust(tr("Shadow spread"), "", f.reach.unwrap_or(34).into(), Control::Reach, " px");
        l.adjust(tr("Shadow offset"), "", f.offset.unwrap_or(6).into(), Control::Offset, " px");
        if actual != Glass::Solid {
            l.adjust(
                tr("Saturation"),
                "",
                f.saturation
                    .unwrap_or(if actual == Glass::Wallpaper {
                        100
                    } else if pal.dark {
                        155
                    } else {
                        135
                    })
                    .into(),
                Control::Saturation,
                "%",
            );
        }
        let gradient = f.gradient.unwrap_or(v == Paint::Theme);
        l.switch(tr("Two-colour gradient"), "", gradient, Act::Set(Rc::new(move |c| c.look.surfaces.edit(scope).gradient = Some(!gradient))));
        if gradient {
            l.swatch(tr("Bottom colour"), Swatch::End, &pal.tint.1.hex());
        }
        let ink = f.ink.unwrap_or_default();
        let set = |v| Rc::new(move |c: &mut Config| c.look.surfaces.edit(scope).ink = Some(v)) as Change;
        l.pick(tr("Text and icons"), "", &[(tr("Automatic"), ink == Ink::Auto, set(Ink::Auto)), (tr("Light"), ink == Ink::Light, set(Ink::Light)), (tr("Dark"), ink == Ink::Dark, set(Ink::Dark))]);
        l.swatch(tr("Secondary text"), Swatch::Secondary, &pal.dim.hex());
    }
    l.section(tr("Global accent"));
    accent(l);
    l.swatch(tr("Custom accent"), Swatch::Accent, &st.pal.accent.hex());
}

pub(super) fn name(p: BuiltIn) -> &'static str {
    match p {
        BuiltIn::Midnight => tr("Compact midnight"),
        BuiltIn::Clear => tr("Light glass"),
        BuiltIn::Day => tr("Soft daylight"),
        BuiltIn::Focus => tr("Focus"),
        BuiltIn::Classic => tr("Classic"),
        BuiltIn::Aurora => tr("Aurora resources"),
        BuiltIn::Edge => tr("Edge-to-edge"),
        BuiltIn::Studio => tr("Studio workspace"),
    }
}

fn presets(l: &mut List) {
    let st = l.ui.st;
    let parts = st.editor.parts;
    l.note(tr("Test for 15 seconds. Choose Keep changes or press Esc to go back."));
    super::compare::rows(l);
    let row = l.a.cut_top(44.0);
    if !l.dry {
        let labels = [(tr("Appearance"), parts.appearance), (tr("Layout and Home"), parts.layout), (tr("Grouping"), parts.groups)];
        for (index, ((label, on), r)) in labels.into_iter().zip(row.columns(3, 6.0)).enumerate() {
            let mut next = parts;
            match index {
                0 => next.appearance ^= true,
                1 => next.layout ^= true,
                _ => next.groups ^= true,
            }
            let act = Command::Parts(next).into();
            l.ui.button(r.inset(0.0, 5.0), on.then_some(g::CHECK), label, if on { Kind::Primary } else { Kind::Normal }, act).role = Role::Radio(on);
        }
    }
    let enabled = parts.appearance || parts.layout || parts.groups;
    for id in BuiltIn::ALL {
        let r = l.a.cut_top(70.0).inset(0.0, 3.0);
        if l.dry {
            continue;
        }
        let p = id.make(&st.cfg);
        let f = &p.surfaces.all;
        let fill = f.color.as_deref().and_then(Color::parse).unwrap_or(st.pal.solid);
        let accent = Color::parse(&p.accent).unwrap_or(st.pal.accent);
        let info = description(&p);
        l.ui.p.fill(r, ROW_RADIUS, l.ui.c.card);
        let mut a = r.inset(14.0, 0.0);
        let sample = a.cut_left(64.0).center(56.0, 34.0);
        l.ui.p.fill(sample, 16.0, fill);
        for n in 0..3 {
            l.ui.p.circle(sample.x + 14.0 + 14.0 * n as f32, sample.cy(), 4.0, if n == 0 { accent } else { accent.alpha(0.5) });
        }
        a.cut_left(6.0);
        let w = l.ui.p.measure(tr("Try all"), 13.0, 600) + 28.0;
        l.ui.button(a.cut_right(w).center(w, 32.0), None, tr("Try all"), Kind::Normal, Command::Try(id, true).into()).detail = name(id).into();
        if enabled {
            let w = l.ui.p.measure(tr("Preview"), 13.0, 600) + 28.0;
            l.ui.button(a.cut_right(w + 6.0).center(w, 32.0), None, tr("Preview"), Kind::Quiet, Command::Try(id, false).into()).detail = name(id).into();
        }
        l.ui.text(name(id), a.cut_top(33.0).offset(0.0, 4.0), 14.0, 600, l.ui.c.text);
        l.ui.text(&info, a.offset(0.0, -4.0), 11.8, 400, l.ui.c.dim);
    }
    l.section(tr("My presets"));
    if let Some(mut q) = l.row(tr("Save a copy"), "", 332.0) {
        let w = l.ui.p.measure(tr("Save"), 13.0, 600) + 30.0;
        l.ui.button(q.cut_right(w).center(w, 32.0), None, tr("Save"), Kind::Normal, Command::Save.into());
        l.ui.field(q.cut_right(216.0).center(202.0, 34.0), Field::PresetName, tr("Preset name"), None, 13.0);
    }
    for (key, p) in &st.cfg.presets {
        if let Some(mut q) = l.row(key, &description(p), 244.0) {
            let confirm = st.editor.confirm_delete.as_ref() == Some(key);
            let label = if confirm { tr("Confirm") } else { tr("Delete") };
            let w = l.ui.p.measure(label, 13.0, 600) + 28.0;
            l.ui.button(q.cut_right(w).center(w, 32.0), None, label, Kind::Quiet, Command::Remove(key.clone()).into());
            if enabled {
                let w = l.ui.p.measure(tr("Preview"), 13.0, 600) + 30.0;
                l.ui.button(q.cut_right(w).center(w, 32.0), None, tr("Preview"), Kind::Normal, Command::Custom(key.clone()).into());
            }
        }
    }
    l.button(tr("Import preset"), tr("Preview colours and optional layout"), tr("Import"), Command::Import.into());
    l.button(tr("Export current preset"), tr("Colours and layout only"), tr("Export"), Command::Export.into());
}

fn description(p: &Preset) -> String {
    let f = p.surfaces.resolve(Scope::Taskbar, None);
    let glass = match f.material.unwrap_or(p.glass) {
        Glass::Live => tr("Live"),
        Glass::Solid => tr("Solid"),
        Glass::Wallpaper => tr("Wallpaper"),
    };
    let value = if f.material.unwrap_or(p.glass) == Glass::Solid { 100 } else { f.opacity.unwrap_or((p.tint * 100.0).round() as u8) };
    let home = match p.home {
        HomeMode::Hidden => tr("Hidden"),
        HomeMode::Greeting => tr("Greeting"),
        HomeMode::Activity => tr("Activity"),
        HomeMode::Icon => tr("Icon"),
    };
    let group = match p.chrome {
        GroupMode::App => tr("App"),
        GroupMode::Profile => tr("Profile"),
        GroupMode::Window => tr("Window"),
        GroupMode::Legacy => tr("Old"),
    };
    let resources = if p.resource_cluster { format!("  ·  {}", tr("Resource cluster")) } else { String::new() };
    format!("{glass} {value}%  ·  Home {home}  ·  Chrome {group}{resources}")
}
