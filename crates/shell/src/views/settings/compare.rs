//! Compare the two complete layouts without changing the running desktop.
use super::*;
use crate::editor::{default_pair, Choice};
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::color::Color;
use smooth_core::preset::{BuiltIn, Parts, Preset};
use smooth_platform::util::Monitor;

/// Copy only inputs to the bar's measurements. No window handles are opened
/// and neither the user's task order nor their preview history is edited.
fn stage(live: &State, preset: &Preset) -> State {
    let mut cfg = live.cfg.clone();
    preset.apply(&mut cfg, Parts::ALL);
    let mut sample = State::new(cfg, live.look);
    sample.main = live.main;
    sample.displays.clone_from(&live.displays);
    sample.wins.clone_from(&live.wins);
    sample.user.clone_from(&live.user);
    sample.now = live.now;
    sample.stats.clone_from(&live.stats);
    sample.traffic.clone_from(&live.traffic);
    sample.net.clone_from(&live.net);
    sample.battery.clone_from(&live.battery);
    sample.in_use.clone_from(&live.in_use);
    sample.keyboards.layouts.clone_from(&live.keyboards.layouts);
    sample.keyboards.active = live.keyboards.active;
    sample.accounts.clone_from(&live.accounts);
    sample.events.clone_from(&live.events);
    sample.agents.clone_from(&live.agents);
    sample.timer.clone_from(&live.timer);
    sample.track.clone_from(&live.track);
    sample.weather.clone_from(&live.weather);
    sample.tray.clone_from(&live.tray);
    sample.tray_alerts.clone_from(&live.tray_alerts);
    sample.github.clone_from(&live.github);
    if sample.cfg.bar.shows(Island::ScreenTime) {
        sample.screen.clone_from(&live.screen);
    }
    if sample.cfg.bar.grouping == live.cfg.bar.grouping {
        sample.tasks.clone_from(&live.tasks);
        sample.groups.buttons.clone_from(&live.groups.buttons);
    } else {
        let (groups, windows) = live.project(&sample.cfg.bar.grouping);
        let mut order = live.order.clone();
        sample.tasks = groups.arrange(&mut order, &windows, &sample.cfg.bar.hidden_apps, &sample.cfg.bar.grouping.order);
        sample.groups = groups;
    }
    sample
}

struct Layout {
    ctx: Ctx,
    places: Vec<(Island, Rect)>,
    total: usize,
    folded: Vec<Island>,
}

impl Layout {
    fn menu_count(&self) -> usize {
        self.total - self.ctx.apps + self.ctx.extra.count_ones() as usize
    }
}

fn measure(st: &State, sh: &Shared, screen: &Monitor) -> Layout {
    let scale = screen.scale * st.size_on(screen.id).factor();
    let mut ctx = Ctx { monitor: screen.id, w: screen.w as f32 / scale, h: screen.h as f32 / scale, apps: 0, wrapped: 0, extra: 0 };
    let places = crate::layout::islands(st, sh, &mut ctx, None);
    let total = st.tasks_on(screen.id).len();
    let folded = places.iter().filter_map(|&(i, r)| (!i.fixed() && !i.system() && bar::size(st, sh, ctx, i).0 > r.w + 0.5).then_some(i)).collect();
    Layout { ctx, places, total, folded }
}

fn title(choice: &Choice) -> &str {
    match choice {
        Choice::BuiltIn(id) => appearance::name(*id),
        Choice::Saved(key) => key,
    }
}

fn shift(pair: &[Choice; 2], side: usize, choices: &[Choice], forward: bool) -> [Choice; 2] {
    let mut next = pair.clone();
    let len = choices.len();
    let i = choices.iter().position(|c| c == &pair[side]).unwrap_or(0);
    let step = if forward { 1 } else { len - 1 };
    let mut at = (i + step) % len;
    if choices[at] == pair[1 - side] {
        at = (at + step) % len;
    }
    next[side] = choices[at].clone();
    next
}

fn selector(ui: &mut Ui, mut r: Rect, pair: &[Choice; 2], side: usize, choices: &[Choice]) {
    let name = title(&pair[side]);
    ui.p.fill(r, ROW_RADIUS, ui.c.card);
    for (forward, glyph, label) in [(false, g::LEFT, tr("Previous")), (true, g::RIGHT, tr("Next"))] {
        let next = shift(pair, side, choices, forward);
        let b = if forward { r.cut_right(36.0) } else { r.cut_left(36.0) };
        let hint = format!("{} · {}", label, title(&next[side]));
        let cmd = Command::Compare(Some(next));
        let button = ui.icon_button(b.center(32.0, 32.0), glyph, &hint, cmd.into());
        button.tip = Some(hint);
    }
    ui.center(name, r, 13.5, 600, ui.c.text);
}

fn diagram(ui: &mut Ui, mut r: Rect, st: &State, screen: &Monitor, choice: &Choice) {
    let layout = measure(st, ui.p.shared(), screen);
    let ctx = layout.ctx;
    let surfaces = &st.cfg.look.surfaces;
    let fill = surfaces.taskbar.color.as_ref().or(surfaces.all.color.as_ref()).and_then(|s| Color::parse(s)).unwrap_or(st.pal.solid);
    let ink = if fill.contrast(Color::WHITE) >= fill.contrast(Color::BLACK) { Color::WHITE } else { Color::BLACK };
    let legible = |color: Color| if color.contrast(fill) >= 3.0 { color } else { color.mix(ink, 0.65) };
    let accent = legible(Color::parse(&st.cfg.look.accent).unwrap_or(ui.c.accent));
    let panel = r;
    ui.p.fill(panel, ROW_RADIUS, ui.c.card);
    r = r.inset(7.0, 5.0);
    let mut rail = r.cut_top(40.0);
    let square = st.cfg.bar.geometry.square_corners;
    ui.p.fill(rail, if square { 2.0 } else { 10.0 }, fill);
    rail = rail.inset(4.0, 0.0);
    let k = rail.w / ctx.w;
    for (i, tile) in &layout.places {
        let (y, h) = if ctx.wrapped == 0 {
            (rail.cy(), 15.0)
        } else {
            let above = ctx.second_row(*i) == (st.edge(ctx.monitor) == Edge::Bottom);
            (rail.cy() + if above { -8.0 } else { 8.0 }, 10.0)
        };
        let p = rect(rail.x + tile.x * k, y - h * 0.5, (tile.w * k - 1.0).max(1.4), h);
        let folded = layout.folded.contains(i);
        let color = if *i == Island::Apps {
            accent
        } else if folded {
            legible(ui.c.warn)
        } else {
            ink.alpha(0.42)
        };
        ui.p.fill(p, if square { 1.0 } else { 4.0 }, color);
        if *i == Island::Apps {
            let slot = st.cfg.bar.app_slot() * k;
            let first = p.x + (st.cfg.bar.geometry.padding as f32 + st.cfg.bar.start_slot()) * k;
            for index in 0..ctx.apps {
                let x = first + slot * (index as f32 + 0.5);
                ui.p.circle(x, p.cy(), (slot * 0.29).min(2.5), fill);
            }
        }
    }
    let counts = format!("{}/{}  ·  {} {}  ·  {} {}", ctx.apps, layout.total, tr("Compact"), layout.folded.len(), tr("Menu"), layout.menu_count());
    let summary = format!("{} {counts}", tr("Apps"));
    let caption = if ui.p.measure(&summary, 11.5, 400) > r.w { &counts } else { &summary };
    ui.center(caption, r, 11.5, 400, ui.c.dim);
    let mut details = vec![format!("{} · {}", title(choice), summary)];
    if layout.total > ctx.apps {
        details.push(format!("{} · {}", tr("More apps"), layout.total - ctx.apps));
    }
    let label = |i| row_tile(&st.cfg.bar, i).1;
    for (name, list) in
        [(tr("Compact"), layout.folded.iter().copied().map(label).collect::<Vec<_>>()), (tr("Menu"), Island::ALL.iter().copied().filter(|i| ctx.extra & (1 << *i as u32) != 0).map(label).collect())]
    {
        if !list.is_empty() {
            details.push(format!("{name} · {}", list.join(", ")));
        }
    }
    let spot = ui.spot(panel, title(choice), ROW_RADIUS, Command::TryFull(choice.clone()).into());
    spot.detail = summary;
    spot.tip = Some(details.join("\n"));
}

pub(super) fn rows(l: &mut List) {
    let st = l.ui.st;
    let pair = st.editor.compare.as_ref();
    l.switch(tr("Compare full presets"), tr("App buttons, compact widgets and items in the menu"), pair.is_some(), Command::Compare(pair.is_none().then(default_pair)).into());
    let Some(pair) = pair else { return };
    let head = l.a.cut_top(44.0).inset(0.0, 3.0);
    let displays = &st.displays;
    let previews = l.a.cut_top(105.0 * displays.len() as f32);
    let foot = l.a.cut_top(42.0).inset(0.0, 4.0);
    if l.dry {
        return;
    }
    let choices: Vec<_> = BuiltIn::ALL.into_iter().map(Choice::BuiltIn).chain(st.cfg.presets.keys().cloned().map(Choice::Saved)).collect();
    for (side, r) in head.columns(2, 8.0).into_iter().enumerate() {
        selector(l.ui, r, pair, side, &choices);
    }
    for (side, mut column) in previews.columns(2, 8.0).into_iter().enumerate() {
        let Some(preset) = pair[side].preset(&st.cfg) else { continue };
        let sample = stage(st, &preset);
        for (i, display) in displays.iter().enumerate() {
            let s = &display.screen;
            let mut row = column.cut_top(105.0);
            let mut label = row.cut_top(28.0);
            if side == 0 {
                label.w = previews.w;
                let mut info = format!("{} {}  ·  {} × {}  ·  {:.0}%", tr("Screen"), i + 1, s.w, s.h, s.scale * 100.0);
                if !s.primary && !st.cfg.bar.all_screens {
                    info.push_str(&format!("  ·  {}", tr("Preview")));
                }
                l.ui.text(&info, label.inset(4.0, 0.0), 12.0, 600, l.ui.c.dim);
            }
            diagram(l.ui, row.inset(0.0, 2.0), &sample, s, &pair[side]);
        }
    }
    for (choice, r) in pair.iter().zip(foot.columns(2, 8.0)) {
        l.ui.button(r, None, tr("Try all"), Kind::Normal, Command::TryFull(choice.clone()).into()).detail = title(choice).into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    use smooth_platform::util::SystemLook;

    fn desktop() -> State {
        let mut cfg = Config::first_run();
        cfg.general.start_with_windows = true;
        cfg.bar.reserve_space = false;
        cfg.home.media_source = "Spotify".into();
        cfg.bluetooth.devices.insert("mouse".into(), BluetoothOverride { icon: BluetoothIcon::Mouse, label: "Chuột".into(), pinned: true });
        let look = SystemLook { dark: true, transparency: true, animations: true, h24: true, language: Lang::En, accent: None };
        State::new(cfg, look)
    }

    #[test]
    fn full_preset_comparison_uses_each_screen_and_the_real_overflow_list() {
        let sh = Gfx::fonts().unwrap();
        let mut live = desktop();
        live.cfg.bar.all_screens = true;
        live.cfg.bar.apps_on = AppsOn::Everywhere;
        live.cfg.bar.geometry.max_width.insert(Island::Cpu, 36);
        live.cfg.bar.geometry.priority.insert(Island::Network, Priority::Overflow);
        live.taskbar_pins = (0..40).map(|id| format!("App{id}")).collect();
        live.tasks = live.taskbar_pins.iter().map(|id| smooth_core::tasks::Task { id: id.clone(), pinned: true, windows: vec![] }).collect();
        let before = live.cfg.clone();
        for choice in default_pair() {
            let sample = stage(&live, &choice.preset(&live.cfg).unwrap());
            assert_eq!(sample.cfg.bluetooth, before.bluetooth);
            assert!(sample.cfg.general.start_with_windows);
            assert!(!sample.cfg.bar.reserve_space);
            assert_eq!(sample.cfg.home.media_source, before.home.media_source);
            for (id, w, h, scale) in [(1, 1920, 1080, 1.25), (2, 1280, 720, 1.5)] {
                let screen = Monitor { id, w, h, scale, x: 0, y: 0, primary: id == 1, name: String::new() };
                let layout = measure(&sample, &sh, &screen);
                assert_eq!(layout.total, 40);
                assert_eq!(layout.ctx.w, w as f32 / (scale * sample.cfg.general.size.factor()));
                assert!((1..40).contains(&layout.ctx.apps));
                assert_eq!(layout.menu_count(), crate::views::widgets::more(&sample, layout.ctx).len());
                assert!(layout.places.iter().all(|(_, r)| r.x >= 0.0 && r.right() <= layout.ctx.w + 0.01));
                if id == 1 && !sample.cfg.bar.resource_cluster {
                    assert!(layout.folded.contains(&Island::Cpu));
                    assert_ne!(layout.ctx.extra & (1 << Island::Network as u32), 0);
                }
            }
        }
        assert_eq!(live.cfg, before);
        assert!(!live.editor.previewing() && !live.editor.can_undo());
    }

    #[test]
    fn profile_counts_change_by_preset_without_reordering_live_windows() {
        let mut live = desktop();
        live.cfg.bar.grouping.chrome = GroupMode::Legacy;
        live.order = vec!["keep".into()];
        for hwnd in [1, 2] {
            live.wins.push(smooth_platform::wins::Win {
                hwnd,
                title: String::new(),
                aumid: format!("Chrome.UserData.Profile{hwnd}"),
                exe: r"C:\Chrome\chrome.exe".into(),
                pid: 1,
                minimized: false,
                monitor: 0,
            });
        }
        let buttons = |choice: BuiltIn| stage(&live, &choice.make(&live.cfg)).tasks_on(0).len();
        assert_eq!(buttons(BuiltIn::Edge), 1);
        assert_eq!(buttons(BuiltIn::Midnight), 2);
        assert_eq!(live.order, ["keep"]);
    }

    #[test]
    fn selecting_a_saved_preset_skips_the_other_column_in_both_directions() {
        let pair = default_pair();
        let custom = Choice::Saved("Work".into());
        let all = [pair[0].clone(), pair[1].clone(), custom.clone()];
        let changed = shift(&pair, 0, &all, true);
        assert!(changed[0] == custom && changed[1] == pair[1]);
        assert!(shift(&changed, 0, &all, false) == pair);
    }
}
