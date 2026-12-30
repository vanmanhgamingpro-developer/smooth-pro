use super::*;
use smooth_core::date::minutes;
use smooth_core::release::REPO;

pub(super) fn rows(l: &mut List) {
    let st = l.ui.st;
    let (u, general) = (&st.update, &st.cfg.general);
    let title = format!("{} {}", smooth_core::APP, Version::own());
    let status = match &u.stage {
        Stage::Looking { .. } => tr("Looking for a new version…").into(),
        Stage::Fetching { progress, .. } => format!("{} · {:.0}%", tr("Fetching the new version"), progress * 100.0),
        Stage::Ready => tr("Starting it").into(),
        Stage::Failed(e) => e.clone(),
        Stage::Rest => {
            let state = if u.available().is_some() || u.looked.is_none() { tr("Stable releases") } else { tr("This is the newest version") };
            u.looked.map_or_else(|| state.to_owned(), |t| format!("{} · {}", state, tr("Checked at {}").replace("{}", &st.clock(minutes(t)))))
        }
    };
    let r = l.a.cut_top(88.0).inset(0.0, 3.0);
    if !l.dry {
        let ui = &mut l.ui;
        let c = ui.c;
        ui.p.fill(r, ROW_RADIUS, c.card);
        let mut q = r.inset(ROW_PAD, 0.0);
        super::super::welcome::mark(ui, q.cut_left(44.0).center(42.0, 42.0));
        q.cut_left(14.0);
        if !u.busy() {
            let label = tr("Check now");
            let w = ui.p.measure(label, 13.0, 600) + 34.0;
            let kind = if u.newer().is_some() { Kind::Normal } else { Kind::Primary };
            ui.button(q.cut_right(w).center(w, 34.0), None, label, kind, Act::LookForUpdate);
            q.cut_right(12.0);
        }
        ui.text(&title, rect(q.x, q.y + 16.0, q.w, 25.0), 17.0, 600, c.text);
        ui.text(&status, rect(q.x, q.y + 43.0, q.w, 20.0), 12.5, 400, if matches!(u.stage, Stage::Failed(_)) { c.bad } else { c.dim });
        if let Stage::Fetching { progress, .. } = u.stage {
            let track = rect(r.x + ROW_PAD, r.bottom() - 8.0, r.w - 2.0 * ROW_PAD, 3.0);
            ui.p.fill(track, 1.5, c.track);
            ui.p.fill(rect(track.x, track.y, track.w * progress, track.h), 1.5, c.accent);
        }
    }
    if let Some(release) = u.available().filter(|_| !u.busy()) {
        let version = release.version.to_string();
        if u.newer().is_none() {
            l.button(&tr("Skipped {}").replace("{}", &version), tr("You will still get newer releases"), tr("Show again"), Act::SkipUpdate);
        } else {
            let info = if u.cached { tr("Verified and ready to install").to_owned() } else { super::super::update::package_size(release) };
            let label = tr("See what is new");
            let skip = tr("Skip this version");
            let w = l.ui.p.measure(label, 13.0, 600) + 30.0;
            let sw = l.ui.p.measure(skip, 13.0, 600) + 26.0;
            if let Some(mut row) = l.row(&tr("Smooth Pro {} is available").replace("{}", &version), &info, w + sw + 4.0) {
                l.ui.button(row.cut_right(w).center(w, 32.0), None, label, Kind::Primary, Act::Open(What::Update));
                row.cut_right(4.0);
                l.ui.button(row.cut_right(sw).center(sw, 32.0), None, skip, Kind::Quiet, Act::SkipUpdate);
            }
        }
    }
    if let Some(reason) = super::super::update::paused(st) {
        l.note(reason);
    }
    l.section(tr("Preferences"));
    l.toggle(tr("Check automatically"), tr("At startup and every six hours on GitHub"), general.updates, |c| c.general.updates ^= true);
    if general.updates {
        l.toggle(tr("Update notifications"), tr("Show a Home popup once for each new version"), general.update_notifications, |c| c.general.update_notifications ^= true);
        if cfg!(feature = "msi") {
            l.toggle(tr("Download in the background"), tr("Verify the MSI now and choose when to install"), general.download_updates, |c| c.general.download_updates ^= true);
        }
    }
    l.section(tr("Release history"));
    l.button("GitHub Releases", tr("Release notes and previous versions"), tr("All changes"), Act::Url(format!("https://github.com/{REPO}/releases")));
}
