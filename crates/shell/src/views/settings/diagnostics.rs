//! The visible rows and clipboard use the same small set of status values.
//! Source paths, app and account names, network and device IDs stay out.
use super::*;
use crate::antigravity::Error;
use crate::install::Claude;
use crate::quota::Source;
use crate::views::ai::age;

struct Line {
    label: String,
    value: String,
}

impl Line {
    fn new(label: &str, value: impl Into<String>) -> Self {
        Self { label: label.into(), value: value.into() }
    }
}

fn reservation(value: Reservation) -> &'static str {
    match value {
        Reservation::NoBar => tr("Taskbar hidden on this screen"),
        Reservation::Off => tr("Off"),
        Reservation::AutoHide => tr("Paused by auto-hide"),
        Reservation::WindowsBar => tr("Using the Windows Taskbar"),
        Reservation::WaitingExplorer => tr("Waiting for Explorer"),
        Reservation::Pending => tr("Checking work area"),
        Reservation::Overlap => tr("Space not reserved · BAR01"),
        Reservation::Reserved => tr("Space reserved"),
    }
}

fn report(st: &State, now: i64) -> Vec<Line> {
    use smooth_platform::util::WindowsVersion;
    let d = &st.diagnostics;
    let on_off = |on| if on { tr("On") } else { tr("Off") };
    let build = smooth_platform::util::windows_build().map_or_else(|| "—".into(), |n| n.to_string());
    let windows = match WindowsVersion::current() {
        WindowsVersion::Win10 => format!("Windows 10 ({build})"),
        WindowsVersion::Win11 => format!("Windows 11 ({build})"),
        _ => format!("Windows {build}"),
    };
    let startup = if d.startup_blocked {
        tr("Disabled in Windows · START01")
    } else if cfg!(feature = "msi") && st.cfg.general.start_with_windows && !st.autostart {
        tr("Check Startup shortcut · START02")
    } else {
        on_off(st.autostart)
    };
    let mut lines = vec![
        Line::new(smooth_core::APP, format!("{} · {windows}", Version::own())),
        Line::new(tr("Start with Windows"), startup),
        Line::new(tr("Game mode"), if d.game { tr("Background work paused") } else { on_off(st.cfg.games.step_aside) }),
    ];
    for (n, &(scale, primary, state)) in d.screens.iter().enumerate() {
        let tag = if primary { format!(" · {}", tr("Primary")) } else { String::new() };
        let label = format!("{} {}{tag}", tr("Screen"), n + 1);
        lines.push(Line::new(&label, format!("{scale}% · {}", reservation(state))));
    }

    let last = |time: Option<i64>| time.map_or_else(|| tr("Waiting for data").into(), |t| age(t, now));
    let status = |active: bool, time| if active { last(time) } else { tr("Paused").into() };
    lines.push(Line::new(tr("Last readings"), ""));
    let need = d.demand;
    for (tile, active) in [(Island::Cpu, need.cpu), (Island::Gpu, need.gpu), (Island::Memory, need.memory), (Island::Disk, need.capacity), (Island::Network, need.network)] {
        lines.push(Line::new(island_name(tile), status(active, st.sampled.get(&tile).copied())));
    }
    let bluetooth = match st.net.bluetooth {
        Some(true) if d.watches_devices && st.net.devices_seen.is_some() && !st.net.devices_complete => format!("{} · BT01", last(st.net.devices_seen)),
        Some(true) => status(d.watches_devices, st.net.devices_seen),
        Some(false) => tr("Off").into(),
        None => tr("Not available").into(),
    };
    lines.push(Line::new("Bluetooth", bluetooth));

    let ai = &st.cfg.ai;
    let reading = |source: Source, enabled: bool| {
        if !enabled {
            return tr("Off").to_owned();
        }
        let Some(r) = st.readings.get(&source) else { return last(None) };
        if r.busy() {
            tr("Refreshing…").into()
        } else if r.failed {
            r.seen().map_or_else(|| format!("{} · AI01", tr("No data")), |t| format!("{} · AI01", age(t, now)))
        } else {
            last(r.seen())
        }
    };
    let claude = match &st.claude {
        Claude::Repair => format!("{} · AI02", tr("Reconnect")),
        _ if !st.claude.linked() => tr("Off").into(),
        _ => last(st.claude.plan().map(|p| p.seen)),
    };
    lines.push(Line::new("Claude Code", claude));
    lines.push(Line::new("Codex", reading(Source::Codex, ai.codex)));
    let agy = &st.antigravity;
    let status = if !ai.antigravity {
        tr("Off").into()
    } else if agy.busy {
        tr("Refreshing…").into()
    } else if let Some(error) = agy.error {
        let code = match error {
            Error::Missing => "AGY01",
            Error::Outdated => "AGY02",
            Error::Unavailable => "AGY03",
            Error::NoQuota => "AGY04",
        };
        let value = agy.plan.as_ref().map_or_else(|| tr("Read failed").into(), |p| age(p.seen, now));
        format!("{value} · {code}")
    } else {
        last(agy.plan.as_ref().map(|p| p.seen))
    };
    lines.push(Line::new("Antigravity", status));
    lines.push(Line::new("T3 Code", reading(Source::T3, ai.t3)));
    for (i, source) in ai.sources.iter().enumerate() {
        lines.push(Line::new(&format!("{} {}", tr("Custom source"), i + 1), reading(Source::Custom(source.clone()), true)));
    }
    lines
}

fn preview(lines: &[Line]) -> String {
    lines.iter().map(|line| if line.value.is_empty() { line.label.clone() } else { format!("{}  {}", line.label, line.value) }).collect::<Vec<_>>().join("\r\n")
}

pub(super) fn rows(l: &mut List) {
    let lines = report(l.ui.st, smooth_platform::util::now());
    let mut head = l.a.cut_top(44.0);
    if !l.dry {
        let copy = tr("Copy summary");
        let width = l.ui.p.measure(copy, 13.0, 600) + 32.0;
        l.ui.button(head.cut_right(width).center(width, 32.0), None, copy, Kind::Normal, Act::Copy(preview(&lines)));
        head.cut_right(8.0);
        l.ui.icon_button(head.cut_right(36.0), g::REFRESH, tr("Refresh"), Act::RefreshDiagnostics).tip = Some(tr("Refresh").into());
        l.ui.text(tr("Summary preview"), head.inset(4.0, 0.0), 13.5, 600, l.ui.c.text);
    }
    for line in lines {
        if line.value.is_empty() {
            l.section(&line.label);
            continue;
        }
        let r = l.a.cut_top(32.0).inset(0.0, 1.5);
        if !l.dry {
            let c = l.ui.c;
            l.ui.p.fill(r, 10.0, c.card);
            let mut row = r.inset(14.0, 0.0);
            let width = (l.ui.p.measure(&line.label, 13.0, 500) + 8.0).min(row.w * 0.45);
            l.ui.text(&line.label, row.cut_left(width), 13.0, 500, c.text);
            let issue = line.value.rsplit_once(" · ").is_some_and(|(_, code)| matches!(code, "START01" | "START02" | "BAR01" | "BT01" | "AI01" | "AI02" | "AGY01" | "AGY02" | "AGY03" | "AGY04"));
            l.ui.right(&line.value, row, 12.5, 400, if issue { c.warn } else { c.dim });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_only_contains_visible_diagnostic_fields() {
        let mut st = State::new(Config::default(), smooth_platform::util::system_look());
        st.cfg.general.name = "private-owner".into();
        st.cfg.ai.sources = vec!["https://private-source/path".into(), r"C:\private-path".into()];
        st.net.name = "private-network".into();
        st.diagnostics.screens = vec![(125, true, Reservation::Reserved), (150, false, Reservation::Overlap)];
        st.diagnostics.startup_blocked = true;
        let text = preview(&report(&st, 1_000_000));
        for needle in ["125%", "150%", "BAR01", "START01"] {
            assert!(text.contains(needle));
        }
        assert!(!text.contains("private-"));
    }
}
