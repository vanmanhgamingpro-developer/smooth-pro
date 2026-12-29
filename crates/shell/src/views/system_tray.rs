//! Individual system buttons share the glass, but have their own hit areas and menus.
use super::bar::{battery_glyph, bluetooth_glyph_for, bluetooth_label, degrees, net_glyph, percent, sky_glyph, volume_glyph, Flow};
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{DayLabel, StatusItem};
use smooth_core::date::{minutes, span};
use smooth_core::i18n::{long_date, tr};
use smooth_core::{rect, Rect};

fn button<'a>(ui: &'a mut Ui, r: Rect, name: &str, detail: &str, act: Act, menu: Menu) -> &'a mut Spot {
    let s = ui.spot(r.center(r.w, 34.0), name, 10.0, act);
    s.alt = Act::Open(What::Menu(menu));
    s.detail = detail.into();
    s.tip = Some(if detail.is_empty() { name.to_owned() } else { format!("{name} · {detail}") });
    s
}

fn time(st: &State) -> String {
    if st.cfg.general.clock == smooth_core::config::Clock::Auto {
        if let Some(label) = smooth_platform::util::local_time_label(st.now, st.cfg.tray.seconds) {
            return label;
        }
    }
    let mut label = st.clock(minutes(st.now));
    if st.cfg.tray.seconds {
        let end = label.find(' ').unwrap_or(label.len());
        label.insert_str(end, &format!(":{:02}", st.now.rem_euclid(60)));
    }
    label
}

pub(crate) fn labels(st: &State) -> (String, String) {
    let day = st.today();
    let tray = &st.cfg.tray;
    let mut date = match tray.date {
        DayLabel::System => smooth_platform::util::short_date(day),
        DayLabel::Short => format!("{:02}/{:02}", day.d, day.m),
        DayLabel::Weekday => format!("{} {:02}/{:02}", smooth_core::i18n::weekday_short(day.weekday()), day.d, day.m),
        DayLabel::Iso => day.key(),
        DayLabel::None => String::new(),
    };
    if tray.second_zone {
        let offset = tray.utc_offset;
        let t = smooth_platform::util::now() + i64::from(offset) * 3600;
        if !date.is_empty() {
            date += " · ";
        }
        date.push_str(&format!("{} UTC{offset:+}", st.clock(minutes(t))));
    }
    (time(st), date)
}

fn clock(f: &mut Flow, st: &State, compact: bool) {
    let day = st.today();
    let (time, mut date) = labels(st);
    if compact && st.cfg.tray.second_zone {
        date = format!("{:02}/{:02}", day.d, day.m);
    }
    let like = if st.cfg.tray.seconds { "22:58:58" } else { "22:58" };
    let like = if st.h24() { like.into() } else { format!("{like} PM") };
    let width = |s: &str| f.sh.measure(s, 12.0, 600, None).0.ceil();
    let t = width(&time).max(width(&like));
    let d = width(&date);
    let stacked = !date.is_empty() && (st.cfg.tray.two_rows || compact);
    let w = if date.is_empty() {
        t
    } else if stacked {
        t.max(d)
    } else {
        t + d + 8.0
    };
    f.add(w + 14.0, |ui, r| {
        let c = ui.c;
        button(ui, r, tr("Calendar and notifications"), &format!("{}, {time}", long_date(day)), Act::Toggle(What::Calendar), Menu::Clock);
        let mut a = r.inset(7.0, 0.0);
        if date.is_empty() {
            ui.center(&time, a, 12.0, 600, c.text);
        } else if stacked {
            a = a.center(a.w, 32.0);
            ui.center(&time, a.cut_top(16.0), 12.0, 600, c.text);
            ui.center(&date, a, 11.5, 400, c.dim);
        } else {
            ui.center(&date, a.cut_left(d), 12.0, 400, c.dim);
            a.cut_left(8.0);
            ui.center(&time, a, 12.0, 500, c.text);
        }
    });
}

pub(super) fn bar(f: &mut Flow, st: &State, ctx: Ctx) {
    let cfg = &st.cfg.tray;
    let compact = ctx.w < 900.0;
    let small = ctx.w < 660.0;
    let cell = if compact { 25.0 } else { 30.0 };
    let quick = || Act::Toggle(What::Quick(Quick::Main));
    f.gap(6.0);
    let battery = st.battery.as_ref().filter(|_| cfg.battery);
    for &item in &cfg.buttons {
        if let Some(w) = st.weather.as_ref().filter(|_| item == StatusItem::Weather && !compact) {
            let temp = degrees(st, w.temp);
            let width = f.sh.measure(&temp, 13.0, 600, None).0.ceil() + 35.0;
            f.add(width, |ui, r| {
                button(ui, r, tr("Weather"), &temp, Act::Toggle(What::Weather), Menu::Bar);
                let mut a = r.inset(6.0, 0.0);
                ui.center(sky_glyph(w.sky, w.day), a.cut_left(19.0), 14.0, 400, ui.c.text);
                ui.right(&temp, a, 13.0, 600, ui.c.text);
            });
        }
        if item == StatusItem::Privacy && cfg.privacy {
            for (apps, glyph, label, url) in [
                (&st.in_use.microphone, g::MIC, tr("Microphone"), "ms-settings:privacy-microphone"),
                (&st.in_use.camera, g::CAMERA, tr("Camera"), "ms-settings:privacy-webcam"),
                (&st.in_use.location, g::PLACE, tr("Location"), "ms-settings:privacy-location"),
            ] {
                if !apps.is_empty() {
                    f.add(cell, |ui, r| {
                        let names = apps.iter().map(|a| st.app_name(a)).collect::<Vec<_>>().join(", ");
                        button(ui, r, label, &names, Act::Url(url.into()), Menu::Bar);
                        ui.p.icon(glyph, r, 14.0, ui.c.warn);
                    });
                }
            }
        }
        if item == StatusItem::Keyboard && cfg.touch_keyboard && !small {
            f.add(cell, |ui, r| {
                button(ui, r, tr("Touch keyboard"), "", Act::TouchKeyboard, Menu::Bar);
                ui.p.icon(g::KEYBOARD, r, 16.0, ui.c.text);
            });
        }
        if let Some(layout) = st.keyboards.selected().filter(|_| item == StatusItem::Language && cfg.language) {
            let w = if compact {
                34.0
            } else if layout.region.len() > 3 {
                46.0
            } else {
                40.0
            };
            f.add(w, |ui, r| {
                let label = format!("{} · {}", layout.language, layout.name);
                let s = button(ui, r, tr("Keyboard layout"), &label, Act::Toggle(What::Keyboard), Menu::Bar);
                s.alt = Act::Url("ms-settings:regionlanguage".into());
                let mut a = r.inset(1.0, 5.0);
                let single = layout.region.is_empty() || layout.region == layout.code;
                ui.center(&layout.code, if single { a } else { a.cut_top(15.0) }, 11.0, 600, ui.c.text);
                if !single {
                    ui.center(&layout.region, a, 10.5, 500, ui.c.dim);
                }
            });
        }
        if item == StatusItem::Network && cfg.network {
            f.add(cell, |ui, r| {
                let name = if st.net.name.is_empty() { tr("Not connected") } else { &st.net.name };
                let label = if st.net.wireless { "Wi-Fi" } else { tr("Network") };
                button(ui, r, label, name, quick(), Menu::Network);
                ui.p.icon(net_glyph(st), r, 16.0, if st.net.online { ui.c.text } else { ui.c.dim });
            });
        }
        if item == StatusItem::Volume && cfg.volume {
            f.add(cell, |ui, r| {
                let level = if st.sound.muted { tr("Muted").to_owned() } else { percent(st.sound.volume) };
                let device = st.sound.devices.iter().find(|d| d.id == st.sound.device);
                let detail = device.map_or_else(|| level.clone(), |d| format!("{} · {level}", d.name));
                button(ui, r, tr("Volume"), &detail, quick(), Menu::Volume);
                ui.p.icon(volume_glyph(st), r, 16.0, if st.sound.muted { ui.c.dim } else { ui.c.text });
            });
        }
        if let Some(b) = battery.filter(|_| item == StatusItem::Battery) {
            let number = cfg.battery_percent && !compact;
            f.add(cell + if number { 34.0 } else { 0.0 }, |ui, mut r| {
                let label = format!("{}%", b.percent);
                let state = if b.plugged { tr("Plugged in") } else { tr("On battery") };
                let mut info = format!("{label} · {state}");
                if let Some(m) = b.minutes.filter(|_| !b.plugged) {
                    info += &format!(" · {} {}", span(m as i64 * 60), tr("left"));
                }
                button(ui, r, tr("Battery"), &info, quick(), Menu::Battery);
                ui.p.icon(battery_glyph(b), r.cut_left(cell), 18.0, if b.percent <= 10 && !b.plugged { ui.c.bad } else { ui.c.text });
                if number {
                    ui.text(&label, r, 12.0, 500, ui.c.dim);
                }
            });
        }
        if item == StatusItem::Bluetooth && cfg.bluetooth {
            let devices: Vec<_> = st.net.devices.iter().filter(|d| d.connected && d.battery.is_some()).collect();
            if !devices.is_empty() {
                let levels = devices.iter().filter_map(|d| d.battery).map(|v| format!("{v}%")).collect::<Vec<_>>().join(" · ");
                let names = devices.iter().map(|d| bluetooth_label(st, &d.name)).collect::<Vec<_>>().join(", ");
                let width = cell + f.sh.measure(&levels, 12.0, 500, None).0.ceil() + 8.0;
                let low = devices.iter().filter_map(|d| d.battery).min().is_some_and(|v| v <= 15);
                f.add(width, |ui, mut r| {
                    button(ui, r, tr("Bluetooth batteries"), &names, Act::Toggle(What::Quick(Quick::Bluetooth)), Menu::Network);
                    ui.p.icon(devices.first().map_or(g::BLUETOOTH, |d| bluetooth_glyph_for(st, &d.name)), r.cut_left(cell), 16.0, if low { ui.c.bad } else { ui.c.text });
                    ui.text(&levels, r, 12.0, 500, if low { ui.c.bad } else { ui.c.dim });
                });
            }
        }
        if item == StatusItem::Volume && !cfg.volume && !cfg.network && battery.is_none() {
            f.add(cell, |ui, r| {
                button(ui, r, tr("Quick settings"), "", quick(), Menu::Bar);
                ui.p.icon(g::SETTINGS, r, 15.0, ui.c.text);
            });
        }
        if item == StatusItem::Clock && cfg.clock {
            clock(f, st, compact);
        }
        if item == StatusItem::Bell && cfg.bell && !(small && cfg.clock) {
            f.add(cell, |ui, r| {
                let quiet = st.quiet();
                let detail = if quiet { tr("Quiet").to_owned() } else { st.unread().to_string() };
                button(ui, r, tr("Notifications"), &detail, Act::Toggle(What::Calendar), Menu::Clock);
                ui.p.icon(if quiet { g::MOON } else { g::BELL }, r, 15.0, ui.c.text);
                if st.unread() > 0 && !quiet {
                    ui.p.circle(r.cx() + 6.0, r.cy() - 6.0, 3.0, ui.c.accent);
                }
            });
        }
        if item == StatusItem::Desktop && cfg.show_desktop {
            f.add(6.0 + f32::from(cfg.corner), |ui, r| {
                button(ui, r, tr("Show desktop"), "", Act::Desktop, Menu::Bar);
                ui.p.fill(r.center(1.5, 18.0), 0.75, ui.c.faint);
            });
        }
    }
    f.gap(6.0);
}

#[test]
fn tray_time_keeps_seconds_before_the_day_period() {
    use smooth_core::config::Clock;
    let mut st = State::new(Default::default(), smooth_platform::util::system_look());
    st.cfg.general.clock = Clock::H12;
    st.cfg.tray.seconds = true;
    st.now = 5;
    assert_eq!(time(&st), "12:00:05 AM");
    st.now += 12 * 3600;
    assert_eq!(time(&st), "12:00:05 PM");
    st.cfg.general.clock = Clock::H24;
    st.now = 86399;
    assert_eq!(time(&st), "23:59:59");
    st.cfg.tray.seconds = false;
    assert_eq!(time(&st), "23:59");
    st.cfg.general.clock = Clock::Auto;
    assert_eq!(time(&st), smooth_platform::util::local_time_label(86399, false).unwrap());
}

const ROW: f32 = 52.0;
pub fn keyboard_size(st: &State, ctx: Ctx) -> (f32, f32) {
    (350.0_f32.min(ctx.w - 16.0), (104.0 + st.keyboards.layouts.len() as f32 * ROW).min(450.0).min(ctx.h - 100.0))
}

pub fn keyboard(ui: &mut Ui) {
    let mut a = ui.p.area().inset(16.0, 14.0);
    let mut head = a.cut_top(36.0);
    ui.right("Win + Space", head.cut_right(100.0), 12.0, 400, ui.c.dim);
    ui.text(tr("Keyboard layout"), head, 15.0, 600, ui.c.text);
    let foot = a.cut_bottom(40.0);
    ui.button(foot.inset(0.0, 3.0), Some(g::SETTINGS), tr("Language settings"), Kind::Normal, Act::Url("ms-settings:regionlanguage".into()));
    ui.out.body = Some((a, ROW * ui.st.keyboards.layouts.len() as f32));
}

pub fn layouts(ui: &mut Ui) {
    let mut a = ui.p.area();
    let c = ui.c;
    for (i, k) in ui.st.keyboards.layouts.iter().enumerate() {
        let on = i == ui.st.keyboards.active;
        let mut row = a.cut_top(ROW).inset(0.0, 2.0);
        if on {
            ui.p.fill(row, 12.0, c.card);
            ui.p.icon(g::CHECK, row.cut_right(30.0), 14.0, c.accent);
        }
        let hit = rect(a.x, row.y, a.w, row.h);
        ui.spot(hit, &format!("{} · {}", k.language, k.name), 12.0, Act::Keyboard(k.profile)).role = Role::Radio(on);
        ui.center(&k.code, row.cut_left(50.0), 12.0, 600, c.dim);
        row.cut_right(5.0);
        row = row.inset(0.0, 4.0);
        ui.text(&k.language, row.cut_top(22.0), 13.5, 600, c.text);
        ui.text(&k.name, row, 12.0, 400, c.dim);
    }
}
