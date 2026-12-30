//! Right-click menus.
use crate::search;
use crate::start::Command as Start;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::config::{Alignment, GroupMode, HomeMode, Island};
use smooth_core::i18n::tr;
use smooth_core::rect;
use smooth_core::removal::{self, Remove};
use smooth_core::start::Key;
use smooth_core::stash::StashKind;
use std::rc::Rc;

struct Item {
    glyph: char,
    label: String,
    act: Act,
    bad: bool,
}
const ROW: f32 = 34.0;
const GAP: f32 = 9.0;
/// Marks a line that only says something.
const QUESTION: char = ' ';

/// Names what the uninstaller belongs to, which may be more than the app that was clicked.
pub fn question(st: &State, id: &str) -> String {
    let name = match st.app(id).map(|a| &a.remove) {
        Some(Remove::Entry(e)) => removal::title(&st.app_name(id), e),
        _ => st.app_name(id),
    };
    tr("Uninstall {}?").replace("{}", &name)
}
fn items(st: &State, sh: &Shared, mut ctx: Ctx, m: &Menu) -> Vec<Option<Item>> {
    let monitor = ctx.monitor;
    let i = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: false });
    let bad = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: true });
    match m {
        Menu::MediaSources => {
            use smooth_platform::media::source_id;
            let preferred = source_id(&st.cfg.home.media_source);
            let current = st.track.as_ref().map(|t| source_id(&t.app));
            let mut sources = vec!["", "Spotify"];
            for app in st.players.iter().map(|p| source_id(&p.app)).chain(current).chain([preferred]) {
                if !sources.iter().any(|s| s.eq_ignore_ascii_case(app)) {
                    sources.push(app);
                }
            }
            sources
                .into_iter()
                .map(|id| {
                    let mut label = super::home::player_name(st, id);
                    let active = current.is_some_and(|s| s.eq_ignore_ascii_case(id));
                    if !id.is_empty() && !active && !st.players.iter().any(|p| source_id(&p.app).eq_ignore_ascii_case(id)) {
                        label = format!("{label} · {}", tr("Waiting"));
                    }
                    let glyph = if id.eq_ignore_ascii_case(preferred) {
                        g::CHECK
                    } else if active {
                        g::PLAY
                    } else {
                        g::CAST
                    };
                    let key = id.to_owned();
                    i(glyph, &label, Act::Set(Rc::new(move |c| c.home.media_source.clone_from(&key))))
                })
                .collect()
        }
        Menu::Folder(name) => {
            let members = st.folder_on(name, monitor);
            let mut v: Vec<_> = members.iter().map(|t| i(if t.windows.contains(&st.active) { g::CHECK } else { g::WINDOW }, &st.app_name(&t.id), Act::App(t.id.clone()))).collect();
            v.push(None);
            v.push(i(g::SETTINGS, tr("Apps and profiles"), Act::Open(What::Settings(Page::Apps))));
            if !st.cfg.context.presentation {
                let key = name.clone();
                v.push(i(g::BACK, tr("Ungroup icons"), Act::Set(Rc::new(move |c| c.bar.grouping.folders.retain(|_, v| *v != key)))));
            }
            v
        }
        Menu::PutInFolder(key) => {
            let mut v = vec![i(g::EDIT, tr("Edit folder name"), Act::EditButton(key.clone()))];
            let folders = &st.cfg.bar.grouping.folders;
            if folders.contains_key(key) {
                let key = key.clone();
                v.push(i(
                    g::BACK,
                    tr("Remove from folder"),
                    Act::Set(Rc::new(move |c| {
                        c.bar.grouping.folders.remove(&key);
                    })),
                ));
            }
            for name in folders.values().collect::<std::collections::BTreeSet<_>>() {
                let glyph = if folders.get(key) == Some(name) { g::CHECK } else { g::FOLDER };
                let folder = name.clone();
                let key = key.clone();
                v.push(i(
                    glyph,
                    name,
                    Act::Set(Rc::new(move |c| {
                        c.bar.grouping.folders.insert(key.clone(), folder.clone());
                    })),
                ));
            }
            v
        }
        Menu::Group(id) => {
            let key = st.button_key(id).to_owned();
            let browser = st.groups.buttons.get(id).and_then(|button| button.browser);
            let rules = &st.cfg.bar.grouping;
            let current = browser.map_or_else(|| rules.overrides.get(&key).copied().unwrap_or(if rules.separate_windows { GroupMode::Window } else { GroupMode::App }), |b| b.mode(rules));
            let mut items = vec![];
            for (mode, label) in
                [(GroupMode::App, tr("Group together")), (GroupMode::Profile, tr("Separate by profile")), (GroupMode::Window, tr("One per window")), (GroupMode::Legacy, tr("Like 0.5.1"))]
            {
                if browser.is_none() && matches!(mode, GroupMode::Profile | GroupMode::Legacy) {
                    continue;
                }
                let name = key.clone();
                items.push(i(
                    if current == mode { g::CHECK } else { g::WINDOW },
                    label,
                    Act::Set(Rc::new(move |c| {
                        if let Some(b) = browser {
                            b.set(&mut c.bar.grouping, mode);
                        } else {
                            c.bar.grouping.overrides.insert(name.clone(), mode);
                        }
                    })),
                ));
            }
            items.push(None);
            items.push(i(g::SETTINGS, tr("Why are these grouped?"), Act::Open(What::Settings(Page::Apps))));
            items
        }
        Menu::App(id) => {
            let t = st.tasks.iter().find(|t| t.id == *id);
            let windows = st.windows_on(id, monitor).len();
            let open = windows > 0;
            let game = id.starts_with("steam:");
            let mut v = vec![];
            let key = st.button_key(id).to_string();
            let button = st.groups.buttons.get(id);
            let can_open = st.target(id).is_some();
            let browser = button.and_then(|b| b.browser);
            if let Some(browser) = browser {
                let separate = browser.mode(&st.cfg.bar.grouping) == GroupMode::Profile;
                let toggle = if separate { tr("Group together") } else { tr("Separate by profile") };
                v.push(i(g::APPS, toggle, Act::Set(Rc::new(move |c| browser.set(&mut c.bar.grouping, if separate { GroupMode::App } else { GroupMode::Profile })))));
            }
            v.push(i(g::WINDOW, tr("Group windows…"), Act::Open(What::Menu(Menu::Group(id.clone())))));
            if !st.cfg.context.presentation && !button.is_some_and(|b| b.badge == "?") {
                v.push(i(g::EDIT, tr("Name and badge…"), Act::EditButton(key.clone())));
                v.push(i(g::FOLDER, tr("Icon folder"), Act::Open(What::Menu(Menu::PutInFolder(key.clone())))));
            }
            if !st.cfg.context.presentation && button.is_some_and(|b| b.profile && b.badge != "?") {
                v.push(i(g::FOLDER, tr("Link profile shortcut…"), Act::LinkProfile(key.clone())));
            }
            if open && !game && can_open {
                v.push(i(g::ADD, tr("New window"), Act::NewWindow(id.clone())));
            } else if !open && can_open {
                v.push(i(g::WINDOW, tr("Open"), Act::Launch(id.clone())));
            }
            if !game && can_open && browser.is_none() {
                v.push(i(g::SHIELD, tr("Run as administrator"), Act::Admin(id.clone())));
            }
            v.extend(search::place(st, id).map(|(glyph, label, act)| i(glyph, label, act)));
            if windows > 1 {
                // The way to them without a mouse to hover with.
                v.push(i(g::APPS, tr("All windows"), Act::Windows(id.clone())));
            }
            v.push(None);
            if t.is_some_and(|t| t.pinned) {
                v.push(i(g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.clone())));
            } else if can_open && !st.tasks.iter().any(|t| t.pinned && st.button_key(&t.id) == key) {
                v.push(i(g::PIN, tr("Pin to the bar"), Act::Pin(id.clone())));
            }
            v.push(if st.cfg.bar.icons.contains_key(&key) {
                i(g::RESTART, tr("Original icon"), Act::ResetIcon(key.clone()))
            } else {
                i(g::PICTURE, tr("Change icon…"), Act::ChooseIcon(key.clone()))
            });
            v.push(i(g::HIDE, tr("Hide from the bar"), Act::HideApp(key)));
            if open {
                v.push(None);
                v.push(i(g::CLOSE, if windows > 1 { tr("Close all windows") } else { tr("Close") }, Act::CloseApp(id.clone())));
                // Explorer is also the desktop.
                if !st.button_key(id).eq_ignore_ascii_case(smooth_core::tasks::EXPLORER) && st.can_end(id, monitor) {
                    v.push(bad(g::STOP, tr("End task"), Act::EndTask(id.clone())));
                }
            }
            v
        }
        Menu::StartFolder(id) => {
            let mut v = vec![];
            if st.start.folder != Some(*id) {
                v.push(i(g::FOLDER, tr("Open folder"), Act::Start(Start::Visit(Key::Folder(*id)))));
            }
            if !st.cfg.context.presentation {
                v.push(i(g::EDIT, &format!("{}   F2", tr("Rename folder")), Act::Start(Start::Rename(*id))));
            }
            v.push(i(g::BACK, tr("Dissolve folder"), Act::Start(Start::Dissolve(*id))));
            v
        }
        Menu::StartDestinations(app, page) => {
            let pins = st.start_pins();
            let parent = pins.parent(app);
            let choices: Vec<_> = pins.folders().filter(|f| Some(f.id) != parent).collect();
            let mut v = vec![];
            let show = |page| Act::Open(What::Menu(Menu::StartDestinations(app.clone(), page)));
            let count = ((ctx.h - 100.0) / ROW).clamp(2.0, 10.0) as usize;
            let page = (*page).min(choices.len().saturating_sub(1) / count);
            if page > 0 {
                v.push(i(g::LEFT, tr("Previous"), show(page - 1)));
            }
            for f in choices.iter().skip(page * count).take(count) {
                let title = st.folder_title(f);
                let first = f.apps.first().map(|a| st.app_name(a)).unwrap_or_default();
                v.push(i(g::FOLDER, &format!("{title} · {first}"), Act::Start(Start::MoveInto(app.clone(), f.id))));
            }
            if (page + 1) * count < choices.len() {
                v.push(i(g::RIGHT, tr("Next"), show(page + 1)));
            }
            v
        }
        Menu::StartApp(id) => {
            let [run, pins, gone] = search::with_app(st, id);
            let mut v = vec![i(g::WINDOW, tr("Open"), Act::Launch(id.clone()))];
            v.extend(run.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            v.push(None);
            v.extend(pins.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            if st.start_contains(id) {
                let layout = st.start_pins();
                let parent = layout.parent(id);
                if parent.is_some() {
                    v.push(i(g::BACK, tr("Move out of folder"), Act::Start(Start::MoveOut(id.clone()))));
                } else if !st.cfg.context.presentation {
                    v.push(i(g::ADD, tr("New folder"), Act::Start(Start::New(id.clone()))));
                }
                if layout.folders().any(|folder| Some(folder.id) != parent) {
                    v.push(i(g::FOLDER, tr("Move into folder"), Act::Open(What::Menu(Menu::StartDestinations(id.clone(), 0)))));
                }
            }
            if !gone.is_empty() {
                v.push(None);
                v.extend(gone.into_iter().map(|(glyph, label, act)| bad(glyph, label, act)));
            }
            v
        }
        Menu::Uninstall(id) => {
            // The question comes first, right under the pointer, so a second click hits nothing.
            let first = Item { glyph: QUESTION, label: question(st, id), act: Act::None, bad: false };
            vec![Some(first), None, bad(g::DELETE, tr("Uninstall"), Act::Uninstall(id.clone())), i(g::CLOSE, tr("Cancel"), Act::None)]
        }
        Menu::File(path) => {
            vec![i(g::WINDOW, tr("Open"), Act::Url(path.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(path.clone())), i(g::COPY, tr("Copy the path"), Act::Copy(path.clone()))]
        }
        Menu::Recent(path) => {
            vec![
                i(g::WINDOW, tr("Open"), Act::Url(path.clone())),
                i(g::FOLDER, tr("Show in folder"), Act::Reveal(path.clone())),
                i(g::COPY, tr("Copy the path"), Act::Copy(path.clone())),
                None,
                i(g::DELETE, tr("Remove from list"), Act::RecentRemove(path.clone())),
            ]
        }
        Menu::Bar | Menu::Tile(_) => {
            let mut v = vec![];
            if st.update.newer().is_some() {
                v = vec![i(g::DOWNLOAD, tr("Update Smooth"), Act::Open(What::Update)), None];
            }
            if *m == Menu::Tile(Island::Pill) {
                v.push(i(g::HIDE, tr("Hide Home tile"), Act::Set(Rc::new(|c| c.bar.home_tile.toggle()))));
                v.push(i(g::HOME, tr("Hide when idle"), Act::Set(Rc::new(|c| c.bar.home_tile.select(HomeMode::Activity)))));
            } else {
                v.push(i(g::HOME, tr("Open Home panel"), Act::Open(What::Home)));
                if st.cfg.bar.home_tile.mode == HomeMode::Hidden {
                    v.push(i(g::ADD, tr("Show Home tile"), Act::Set(Rc::new(|c| c.bar.home_tile.toggle()))));
                }
            }
            if st.editor.can_undo() {
                v.push(i(g::BACK, tr("Undo"), crate::editor::Command::Undo.into()));
            }
            if let Menu::Tile(item) = *m {
                if !item.fixed() && !item.system() {
                    v.push(i(g::SETTINGS, tr("Widget settings"), crate::editor::Command::Widget(item).into()));
                }
                v.push(i(g::BRUSH, tr("Tile appearance"), crate::editor::Command::Scope(smooth_core::appearance::Scope::Tile(item)).into()));
                let mut row = crate::layout::islands(st, sh, &mut ctx, None);
                row.retain(|(kind, _)| ctx.second_row(*kind) == ctx.second_row(item) && (!st.tray_right(monitor) || !kind.system()));
                if let Some(index) = row.iter().position(|(kind, _)| *kind == item) {
                    if !st.cfg.bar.locked(item) {
                        let pinned = st.tray_right(monitor);
                        let alignment = st.alignment(monitor);
                        let shift = |target| Act::Set(Rc::new(move |c| c.move_tile_on(item, target, pinned, alignment)));
                        if let Some(&(target, _)) = row[..index].iter().rev().find(|(tile, _)| !st.cfg.bar.locked(*tile)) {
                            v.push(i(g::LEFT, tr("Move left"), shift(target)));
                        }
                        if let Some(&(target, _)) = row[index + 1..].iter().find(|(tile, _)| !st.cfg.bar.locked(*tile)) {
                            v.push(i(g::RIGHT, tr("Move right"), shift(target)));
                        }
                    }
                    if !item.fixed() {
                        v.push(i(g::HIDE, tr("Hide from the bar"), Act::Set(Rc::new(move |c| c.bar.toggle_widget(item)))));
                    }
                    v.push(None);
                }
            }
            if st.cfg.bar.alignment != Alignment::Center || st.cfg.bar.center_apps || st.cfg.tray.align_right || st.cfg.bar.geometry.offset != 0 || st.cfg.bar.has_anchors() {
                v.push(i(
                    g::SCREEN,
                    tr("Center entire taskbar"),
                    Act::Set(Rc::new(|c| {
                        c.bar.alignment = Alignment::Center;
                        c.bar.center_apps = false;
                        c.bar.geometry.offset = 0;
                        c.bar.reset_anchors();
                        c.tray.align_right = false;
                    })),
                ));
            }
            v.extend([
                i(g::BRUSH, tr("Glass and colour"), crate::editor::Command::Scope(smooth_core::appearance::Scope::Taskbar).into()),
                i(g::PICTURE, tr("Presets"), crate::editor::Command::Tab(crate::editor::Tab::Presets).into()),
                i(g::APPS, tr("Taskbar layout"), Act::Open(What::Settings(Page::Bar))),
                i(g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General))),
                i(g::BELL, tr("System tray"), Act::Open(What::Settings(Page::SystemTray))),
                i(g::WINDOW, tr("Taskbar settings"), Act::Url("ms-settings:taskbar".into())),
                None,
                i(if st.cfg.context.presentation { g::CHECK } else { g::SCREEN }, tr("Presentation mode"), Act::Set(Rc::new(|c| c.context.presentation ^= true))),
                i(g::SPEED, tr("Task Manager"), Act::Open(What::Tasks)),
                i(g::RESTART, tr("Restart Explorer"), Act::RestartExplorer),
                None,
                i(g::CLOSE, tr("Quit"), Act::Quit),
            ]);
            v
        }
        Menu::Volume => vec![
            i(g::SPEAKER, tr("Volume mixer"), Act::Open(What::Quick(Quick::Sound))),
            i(g::MUTE, if st.sound.muted { tr("Unmute") } else { tr("Mute") }, Act::Mute),
            i(g::SETTINGS, tr("Sound settings"), Act::Url("ms-settings:sound".into())),
        ],
        Menu::Network => {
            let mut rows = vec![];
            if st.net.wifi.is_some() {
                rows.push(i(g::WIFI[4], "Wi-Fi", Act::Open(What::Quick(Quick::Wifi))));
            }
            if st.net.bluetooth.is_some() {
                rows.push(i(g::BLUETOOTH, "Bluetooth", Act::Open(What::Quick(Quick::Bluetooth))));
            }
            if !st.net.wireless {
                rows.push(i(g::ETHERNET, "Ethernet", Act::Url("ms-settings:network-ethernet".into())));
            }
            rows.push(i(g::SETTINGS, tr("Network settings"), Act::Url("ms-settings:network".into())));
            rows
        }
        Menu::Battery => vec![i(g::POWER, tr("Power"), Act::Open(What::Quick(Quick::Power))), i(g::SETTINGS, tr("Power settings"), Act::Url("ms-settings:powersleep".into()))],
        Menu::Clock => vec![
            i(g::CALENDAR, tr("Calendar and notifications"), Act::Open(What::Calendar)),
            i(g::BELL, tr("Windows notification center"), Act::WindowsNotifications),
            i(g::CLOCK, tr("Adjust date and time"), Act::Url("ms-settings:dateandtime".into())),
            i(g::SETTINGS, tr("Notification settings"), Act::Url("ms-settings:notifications".into())),
        ],
        Menu::Tools => {
            let mut v = vec![];
            for name in
                ["Installed apps", "Device Manager", "Network and internet", "Disk Management", "Computer Management", "Services", "Event Viewer", "Task Scheduler", "Control Panel", "Task Manager"]
            {
                if let Some((_, path, glyph)) = search::windows_tools().iter().find(|t| t.0 == name) {
                    v.push(i(*glyph, tr(name), Act::Url(path.clone())));
                }
            }
            v.extend([
                None,
                i(g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
                i(g::SEARCH, tr("Start and search"), Act::Open(What::Start)),
                i(g::HIDE, tr("Show desktop"), Act::Desktop),
                None,
                i(g::APPS, tr("Smooth Pro settings"), Act::Open(What::Settings(Page::General))),
                i(g::POWER, tr("Shut down or sign out"), Act::Open(What::Menu(Menu::Power))),
            ]);
            v
        }
        Menu::Power => vec![
            i(g::HOME, tr("Open Home panel"), Act::Open(What::Home)),
            i(g::APPS, tr("Taskbar layout"), Act::Open(What::Settings(Page::Bar))),
            i(g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General))),
            i(g::BRUSH, tr("Appearance"), Act::Open(What::Settings(Page::Look))),
            None,
            i(g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
            i(g::MOON, tr("Sleep"), Act::Session(Session::Sleep)),
            i(g::SIGN_OUT, tr("Sign out"), Act::Session(Session::SignOut)),
            None,
            i(g::RESTART, tr("Restart"), Act::Session(Session::Restart)),
            i(g::POWER, tr("Shut down"), Act::Session(Session::ShutDown)),
        ],
        Menu::Tray(pid, key) => {
            let (glyph, label) = if st.cfg.bar.tray_pins.contains(key) { (g::UNPIN, tr("Unpin from the bar")) } else { (g::PIN, tr("Pin to the bar")) };
            let mut rows = vec![i(glyph, label, super::quick::toggle_pin(key.clone()))];
            if let Some(pid) = pid {
                rows.push(bad(g::STOP, tr("End task"), Act::EndProcess(*pid)));
            }
            rows
        }
        Menu::Stash(id) => {
            let Some(x) = st.stash.items.iter().find(|i| i.id == *id) else { return vec![] };
            let mut v = vec![
                i(g::PASTE, tr("Paste"), Act::Paste(*id)),
                i(g::COPY, tr("Copy"), Act::StashCopy(*id)),
                i(if x.pinned { g::UNPIN } else { g::PIN }, if x.pinned { tr("Unpin") } else { tr("Keep") }, Act::StashPin(*id)),
                None,
            ];
            match &x.kind {
                StashKind::Files(f) => {
                    if let Some(f) = f.first() {
                        v.push(i(g::WINDOW, tr("Open"), Act::Url(f.clone())));
                        v.push(i(g::FOLDER, tr("Show in folder"), Act::Reveal(f.clone())));
                    }
                }
                StashKind::Text(_) if x.link().is_some() => v.extend(x.link().map(|l| i(g::GLOBE, tr("Open link"), Act::Url(l.into())))),
                StashKind::Image(p) => {
                    v.push(i(g::TEXT, tr("Copy text from image"), Act::ReadImage(*id)));
                    v.extend([i(g::WINDOW, tr("Open"), Act::Url(p.clone())), i(g::EDIT, tr("Draw on it"), Act::Edit(p.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()))])
                }
                _ => {}
            }
            if v.last().is_some_and(|l| l.is_some()) {
                v.push(None);
            }
            v.push(bad(g::DELETE, tr("Delete"), Act::StashDelete(*id)));
            v
        }
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, m: &Menu) -> (f32, f32) {
    let v = items(st, sh, ctx, m);
    let w = v.iter().flatten().map(|i| sh.measure(&i.label, 13.0, if i.glyph == QUESTION { 600 } else { 400 }, None).0 - if i.glyph == QUESTION { 28.0 } else { 0.0 });
    let w = w.fold(120.0, f32::max).min(320.0);
    ((w.ceil() + 68.0).min(ctx.w - 16.0), (v.iter().map(|i| if i.is_some() { ROW } else { GAP }).sum::<f32>() + 14.0).min(ctx.h - 18.0))
}

pub fn draw(ui: &mut Ui, m: &Menu) {
    let c = ui.c;
    let mut a = ui.p.area().inset(7.0, 7.0);
    let list = items(ui.st, ui.p.shared(), ui.ctx, m);
    let n = list.iter().flatten().count().max(1);
    let height = ((a.h - (list.len() - n) as f32 * GAP) / n as f32).min(ROW);
    for i in list {
        let Some(i) = i else {
            let r = a.cut_top(GAP);
            ui.p.fill(rect(r.x + 8.0, r.cy() - 0.5, r.w - 16.0, 1.0), 0.0, c.line);
            continue;
        };
        let r = a.cut_top(height);
        if i.glyph == QUESTION {
            ui.text(&i.label, r.inset(11.0, 0.0), 13.0, 600, c.text);
            continue;
        }
        let icon = match (&i.act, m) {
            (Act::App(id), Menu::Folder(_)) => Some(id.clone()),
            _ => None,
        };
        let spot = ui.spot(r, &i.label, 11.0, i.act);
        if let Some(id) = &icon {
            spot.alt = Act::Open(What::Menu(Menu::App(id.clone())));
        }
        let mut q = r.inset(11.0, 0.0);
        let col = if i.bad { c.bad } else { c.text };
        if let Some(id) = icon {
            ui.picture(&IconRef::App(id), q.cut_left(16.0).center(18.0, 18.0));
        } else {
            ui.p.icon(i.glyph, q.cut_left(16.0), 14.0, if i.bad { c.bad } else { c.dim });
        }
        q.cut_left(12.0);
        ui.text(&i.label, q, 13.0, 400, col);
    }
}
