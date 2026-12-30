//! A normal swipe scrolls. Hold a pin first to move it. The layout is only
//! edited on release, so cancelling never needs to reconstruct it.
use super::*;
use crate::start::{Command, Target};
use crate::views::start::{COLS, TILE};
use crate::win::Touch;
use smooth_core::start::Key;

const HOLD: Duration = Duration::from_millis(420);
const GROUP: Duration = Duration::from_millis(380);

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Press,
    Scroll,
    Drag,
}

pub struct Gesture {
    win: isize,
    slot: Slot,
    parent: Option<u64>,
    pin: Option<(Place, Key)>,
    pub(super) touch: bool,
    began: Instant,
    origin: (f32, f32),
    at: (f32, f32),
    mode: Mode,
    hovering: Option<(Key, Instant)>,
}

impl Gesture {
    fn moved(&self) -> bool {
        let distance = (self.origin.0 - self.at.0).hypot(self.origin.1 - self.at.1);
        distance > if self.touch { 9.0 } else { APP_DRAG }
    }

    fn update(&mut self, at: (f32, f32), now: Instant) {
        self.at = at;
        if self.mode != Mode::Press {
            return;
        }
        if self.touch && self.pin.is_some() && now.duration_since(self.began) >= HOLD {
            self.mode = Mode::Drag;
        } else if self.moved() {
            self.mode = if self.touch { Mode::Scroll } else { Mode::Drag };
        }
    }
}

#[derive(Clone, Copy)]
struct Grid {
    area: Rect,
    top: f32,
    len: usize,
}

impl Grid {
    fn bottom(self) -> f32 {
        self.top + self.len.div_ceil(COLS) as f32 * TILE
    }

    fn visible(self) -> Rect {
        let y = self.top.max(self.area.y);
        rect(self.area.x, y, self.area.w, (self.bottom().min(self.area.bottom()) - y).max(0.0))
    }

    fn scroll(self, x: f32, y: f32) -> f32 {
        if !self.area.contains(x, y) {
            return 0.0;
        }
        if y < self.area.y + 26.0 && self.top < self.area.y {
            return (self.top - self.area.y).max(-12.0);
        }
        if y > self.area.bottom() - 26.0 && self.bottom() > self.area.bottom() {
            return (self.bottom() - self.area.bottom()).min(12.0);
        }
        0.0
    }

    /// The outer edges of each cell are insertion points. Only the middle
    /// can form a group, and only after a deliberate pause.
    fn target(self, gesture: &mut Gesture, keys: &[Key], now: Instant) -> Target {
        let (x, y) = gesture.at;
        let Some((_, source)) = &gesture.pin else { return Target::Outside };
        if !self.visible().contains(x, y) {
            gesture.hovering = None;
            if gesture.parent.is_some() && rect(self.area.x, self.area.y - 72.0, self.area.w, 72.0).contains(x, y) {
                return Target::MoveOut;
            }
            return Target::Outside;
        }
        let col = (x - self.area.x) * COLS as f32 / self.area.w;
        let row = (y - self.top) / TILE;
        let i = (row as usize * COLS + col as usize).min(keys.len());
        let middle = (col.fract() - 0.5).abs() < 0.27 && (row.fract() - 0.5).abs() < 0.34;
        let candidate = keys.get(i).filter(|key| gesture.parent.is_none() && middle && *key != source && matches!(source, Key::App(_)));
        if let Some(key) = candidate {
            match &gesture.hovering {
                Some((old, since)) if old == key => {
                    if now.duration_since(*since) >= GROUP {
                        return Target::Group(key.clone());
                    }
                }
                _ => gesture.hovering = Some((key.clone(), now)),
            }
        } else {
            gesture.hovering = None;
        }
        Target::Insert((i + usize::from(col.fract() >= 0.5)).min(keys.len()))
    }
}

fn drop_command(keys: &[Key], source: Key, target: Target) -> Option<Command> {
    let from = keys.iter().position(|k| *k == source)?;
    match (source, target) {
        (key, Target::Insert(gap)) if gap <= keys.len() => {
            let to = gap - usize::from(gap > from);
            (to != from).then_some(Command::Reorder(key, to))
        }
        (Key::App(app), Target::Group(Key::App(target))) => Some(Command::Group(target, app)),
        (Key::App(app), Target::Group(Key::Folder(id))) => Some(Command::MoveInto(app, id)),
        (Key::App(app), Target::MoveOut) => Some(Command::MoveOut(app)),
        _ => None,
    }
}

impl App {
    fn start_grid(&self, n: usize, slot: Slot) -> Option<Grid> {
        let s = self.screens.get(n)?.surface(slot)?;
        if s.what != What::Start || self.st.start.renaming || self.shown.menu.is_some() || !self.st.ime.is_empty() || !self.st.draft(Field::Search).trim().is_empty() {
            return None;
        }
        let (body, _) = s.page.out.body?;
        let len = match self.st.start_folder() {
            Some(folder) => folder.apps.len(),
            None => self.st.cfg.bar.start_pins.as_ref().map_or_else(|| self.st.pins().len(), |p| p.0.len()),
        };
        if len == 0 {
            return None;
        }
        let top = s.page.place(Place::Body(0))?.cy() - TILE / 2.0 + s.rect.y;
        Some(Grid { area: body.offset(s.rect.x, s.rect.y), top, len })
    }

    pub(crate) fn start_area(&self) -> Option<(isize, Rect)> {
        if self.panel() != Some(&What::Start) {
            return None;
        }
        let (n, slot) = self.front()?;
        let screen = &self.screens[n];
        let local = crate::surface::px(self.start_grid(n, slot)?.visible(), screen.scale);
        Some((screen.input, local.offset(screen.m.x as f32, screen.m.y as f32)))
    }

    pub(super) fn start_press(&mut self, n: usize, slot: Slot, at: (f32, f32), touch: bool) {
        let win = self.screens[n].input;
        let pin = self.screens[n].hit(&self.st, at.0, at.1).and_then(|(s, place)| {
            let p = place?;
            let Act::Start(Command::Visit(key)) = &self.screens[n].spot(s, p)?.0.act else { return None };
            (s == slot).then(|| (p, key.clone()))
        });
        if let Some((place, _)) = &pin {
            self.feel(n, slot, *place, Some(at));
            if touch {
                self.later(Tick::TileDrag, HOLD.as_millis() as u64);
            }
        }
        self.grab = Grab::Start(Gesture { win, slot, parent: self.st.start.folder, pin, touch, began: Instant::now(), origin: at, at, mode: Mode::Press, hovering: None });
    }

    pub(super) fn start_touch(&mut self, h: isize, phase: Touch, x: i32, y: i32) {
        let Some(n) = self.index(h) else { return };
        let at = self.screens[n].point(x, y);
        if phase == Touch::Down {
            let Some((front, slot)) = self.front() else { return };
            if front == n && matches!(self.grab, Grab::None) && self.start_grid(n, slot).is_some() {
                self.show_focus(None);
                self.point(n, None);
                self.hide_tip();
                self.start_press(n, slot, at, true);
            }
        } else if matches!(&self.grab, Grab::Start(g) if g.touch && g.win == h) {
            match phase {
                Touch::Cancel => self.let_go(),
                Touch::Move => self.move_start(n, at, false),
                Touch::Up => self.release_start(n, at),
                _ => {}
            }
        }
    }

    pub(super) fn tick_start(&mut self) {
        let Grab::Start(g) = &self.grab else { return };
        let Some(n) = self.index(g.win) else { return self.let_go() };
        self.move_start(n, g.at, true);
    }

    pub(super) fn move_start(&mut self, n: usize, at: (f32, f32), tick: bool) {
        let Grab::Start(g) = &self.grab else { return };
        let slot = g.slot;
        if g.win != self.screens[n].input || self.panel() != Some(&What::Start) || g.parent != self.st.start.folder {
            return self.let_go();
        }
        let Some(mut grid) = self.start_grid(n, slot) else { return self.let_go() };
        let Grab::Start(g) = &mut self.grab else { return };
        let (old, prev) = (g.mode, g.at);
        let now = Instant::now();
        g.update(at, now);
        if g.mode == Mode::Press {
            if tick && g.touch {
                self.after(Tick::TileDrag, 16);
            }
            return;
        }
        let scrolling = g.mode == Mode::Scroll;
        let by = if scrolling {
            prev.1 - at.1
        } else if tick {
            grid.scroll(at.0, at.1)
        } else {
            0.0
        };
        if old == Mode::Press {
            let place = g.pin.as_ref().map(|(p, _)| *p);
            if let Some(place) = place {
                self.feel(n, slot, place, None);
            }
            self.hide_tip();
        }
        if by != 0.0 {
            let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.scroll_direct(cx, &s.what, by));
            grid = self.start_grid(n, slot).unwrap_or(grid);
            win::set_start_area(self.start_area());
        }
        if scrolling {
            return;
        }
        let Grab::Start(g) = &mut self.grab else { return };
        let keys = self.st.start_pins().keys(g.parent);
        let target = grid.target(g, &keys, now);
        let waiting = g.hovering.is_some() && !matches!(target, Target::Group(_));
        let Some((_, key)) = &g.pin else { return };
        let preview = Some((key.clone(), target));
        if self.st.start.drag != preview {
            self.st.start.drag = preview;
            self.dirty |= topic::SEARCH;
        }
        if waiting || grid.scroll(at.0, at.1) != 0.0 {
            self.after(Tick::TileDrag, 36);
        }
    }

    pub(super) fn release_start(&mut self, n: usize, at: (f32, f32)) {
        self.move_start(n, at, false);
        self.cancel(Tick::TileDrag);
        let Grab::Start(g) = std::mem::replace(&mut self.grab, Grab::None) else { return };
        let preview = self.st.start.drag.take();
        self.dirty |= topic::SEARCH;
        let Some((place, key)) = g.pin else { return };
        if g.mode == Mode::Press {
            self.feel(n, g.slot, place, None);
            let here = self.screens[n].hit(&self.st, at.0, at.1);
            let same = self.screens[n].spot(g.slot, place).is_some_and(|(s, _)| matches!(&s.act, Act::Start(Command::Visit(id)) if *id == key));
            if here == Some((g.slot, Some(place))) && same {
                self.start_command(Command::Visit(key));
            }
        } else if g.mode == Mode::Drag {
            let keys = self.st.start_pins().keys(g.parent);
            if g.touch && (g.origin.0 - at.0).hypot(g.origin.1 - at.1) <= 9.0 && keys.contains(&key) {
                let menu = match key {
                    Key::App(id) => Menu::StartApp(id),
                    Key::Folder(id) => Menu::StartFolder(id),
                };
                self.open_menu(What::Menu(menu), self.screens[n].m.id, at.0, at.1);
            } else if let Some((source, target)) = preview {
                if let Some(cmd) = drop_command(&keys, source, target) {
                    self.start_command(cmd);
                }
            }
        }
    }

    pub(super) fn cancel_start(&mut self, g: Gesture) {
        self.st.start.drag = None;
        self.dirty |= topic::SEARCH;
        if let (Some(n), Some((place, _))) = (self.index(g.win), g.pin) {
            self.feel(n, g.slot, place, None);
        }
    }

    pub(super) fn start_key(&mut self, k: VIRTUAL_KEY, ctrl: bool) -> bool {
        if self.shown.menu.is_some() || self.panel() != Some(&What::Start) || !self.st.draft(Field::Search).trim().is_empty() || !self.st.ime.is_empty() {
            return false;
        }
        if self.st.start.renaming {
            if k == VK_ESCAPE {
                self.start_command(Command::CancelName);
                return true;
            }
            return false;
        }
        if k == VK_ESCAPE && self.st.start.folder.is_some() {
            self.start_command(Command::Back);
            return true;
        }
        if k != VK_F2 && !(ctrl && matches!(k, VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN)) {
            return false;
        }
        let focus = self.focus.and_then(|(win, slot, place)| {
            let (spot, _) = self.screens[self.index(win)?].spot(slot, place)?;
            match &spot.act {
                Act::Start(Command::Visit(key)) => Some(key.clone()),
                _ => None,
            }
        });
        if k == VK_F2 {
            let id = match focus {
                Some(Key::Folder(id)) => Some(id),
                _ => self.st.start.folder,
            };
            if let Some(id) = id {
                self.start_command(Command::Rename(id));
            }
            return true;
        }
        let Some(key) = focus else { return false };
        let keys = self.st.start_pins().keys(self.st.start.folder);
        let Some(i) = keys.iter().position(|p| *p == key) else { return false };
        let by = match k {
            VK_LEFT => -1,
            VK_RIGHT => 1,
            VK_UP => -(COLS as isize),
            _ => COLS as isize,
        };
        self.start_command(Command::Reorder(key, i.saturating_add_signed(by).min(keys.len() - 1)));
        true
    }

    pub(super) fn restore_start_focus(&mut self) {
        if self.panel() != Some(&What::Start) || self.shown.menu.is_some() {
            return;
        }
        let Some(key) = self.st.start.focus.take() else { return };
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        let place = s.page.order().into_iter().find(|p| matches!(s.page.spot(*p).map(|s| &s.act), Some(Act::Start(Command::Visit(k))) if *k == key));
        if let Some(p) = place {
            self.focus_on(n, slot, p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gesture(now: Instant, touch: bool) -> Gesture {
        Gesture {
            win: 1,
            slot: Slot::Pop,
            parent: None,
            pin: Some((Place::Body(0), Key::App("A".into()))),
            touch,
            began: now,
            origin: (50.0, 146.0),
            at: (50.0, 146.0),
            mode: Mode::Press,
            hovering: None,
        }
    }

    #[test]
    fn holding_over_a_center_groups_but_crossing_it_only_moves() {
        let now = Instant::now();
        let mut g = gesture(now, false);
        let keys = [Key::App("A".into()), Key::App("B".into()), Key::Folder(3)];
        let grid = Grid { area: rect(0.0, 70.0, 600.0, 272.0), top: 100.0, len: keys.len() };
        g.update((150.0, 146.0), now);
        assert_eq!(grid.target(&mut g, &keys, now), Target::Insert(2));
        assert_eq!(grid.target(&mut g, &keys, now + GROUP), Target::Group(keys[1].clone()));
        g.update((193.0, 146.0), now + GROUP);
        assert_eq!(grid.target(&mut g, &keys, now + GROUP), Target::Insert(2));
        g.update((250.0, 146.0), now + GROUP);
        assert_eq!(grid.target(&mut g, &keys, now + GROUP), Target::Insert(3));
        let dest = grid.target(&mut g, &keys, now + 2 * GROUP);
        assert!(matches!(drop_command(&keys, keys[0].clone(), dest), Some(Command::MoveInto(_, 3))));
        assert!(matches!(drop_command(&keys, keys[0].clone(), Target::Insert(3)), Some(Command::Reorder(_, 2))));
        assert!(drop_command(&keys, keys[0].clone(), Target::Insert(1)).is_none());
        assert!(drop_command(&keys, keys[0].clone(), Target::Outside).is_none());
    }

    #[test]
    fn touch_scroll_wins_until_a_stationary_long_press() {
        let now = Instant::now();
        let mut g = gesture(now, true);
        g.update((51.0, 125.0), now + Duration::from_millis(80));
        g.update((51.0, 80.0), now + HOLD);
        assert!(g.mode == Mode::Scroll);
        let mut g = gesture(now, true);
        g.update((52.0, 143.0), now + HOLD);
        assert!(g.mode == Mode::Drag);
        let keys = [Key::App("A".into()), Key::App("B".into())];
        g.parent = Some(1);
        let grid = Grid { area: rect(0.0, 70.0, 600.0, 272.0), top: 100.0, len: keys.len() };
        g.update((150.0, 146.0), now + HOLD);
        assert_eq!(grid.target(&mut g, &keys, now + HOLD + GROUP), Target::Insert(2));
        g.update((120.0, 35.0), now + HOLD + GROUP);
        assert_eq!(grid.target(&mut g, &keys, now + HOLD + GROUP), Target::MoveOut);
    }

    #[test]
    fn drag_scroll_is_limited_to_the_pin_rows_at_any_scale() {
        let area = rect(18.0, 78.0, 604.0, 260.0);
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let grid = Grid { area, top: 108.0, len: 40 };
            let bottom = (area.bottom() * scale - 10.0) / scale;
            assert_eq!(grid.scroll(50.0, bottom), 12.0);
            assert_eq!(grid.scroll(50.0, area.y + 4.0), 0.0);
            let end = Grid { top: area.bottom() - 7.0 * TILE, ..grid };
            assert_eq!(end.scroll(50.0, bottom), 0.0);
            assert_eq!(end.scroll(50.0, area.y + 4.0), -12.0);
            assert_eq!(end.scroll(5.0, area.y + 4.0), 0.0);
        }
    }
}
