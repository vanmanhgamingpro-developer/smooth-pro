//! Placement and reordering of the islands on a screen.

use crate::config::{Alignment, Island};
use crate::{rect, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item<K> {
    pub kind: K,
    pub w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<K> {
    pub kind: K,
    pub x: f32,
    pub w: f32,
}

/// A row of islands, centred as a whole.
pub fn row<K: Copy>(items: &[Item<K>], width: f32, gap: f32) -> Vec<Placed<K>> {
    let total = items.iter().map(|i| i.w + gap).sum::<f32>() - gap;
    let mut x = ((width - total) / 2.0).round();
    let mut out = Vec::with_capacity(items.len());
    for i in items {
        out.push(Placed { kind: i.kind, x, w: i.w });
        x += i.w + gap;
    }
    out
}

/// Place the system group at the far right and return the space left for the main row.
pub fn pin_system(row: &mut [Placed<Island>], width: f32, gap: f32, margin: f32) -> (usize, f32) {
    let end = row.iter().position(|p| p.kind.system()).unwrap_or(row.len());
    let mut limit = width - margin;
    for p in row[end..].iter_mut().rev() {
        p.x = limit - p.w;
        limit = p.x - gap;
    }
    (end, limit)
}

/// Align the whole row or the group left after pinning. The anchor may be off-centre
/// inside the row, so clamp the shift using both ends of the actual group.
pub fn align(row: &mut [Placed<Island>], width: f32, gap: f32, margin: f32, alignment: Alignment, center_apps: bool, pin_tray: bool) {
    let (end, limit) = if pin_tray { pin_system(row, width, gap, margin) } else { (row.len(), width - margin) };
    let group = &mut row[..end];
    let (Some(first), Some(last)) = (group.first(), group.last()) else { return };
    let right = last.x + last.w;
    let left_shift = margin - first.x;
    let right_shift = limit - right;
    let shift = match alignment {
        Alignment::Left => left_shift,
        Alignment::Right => right_shift,
        Alignment::Center => {
            let apps = group.iter().find(|i| center_apps && i.kind == Island::Apps);
            let center = apps.map_or((first.x + right) / 2.0, |p| p.x + p.w / 2.0);
            (width / 2.0 - center).min(right_shift).max(left_shift)
        }
    };
    for p in group {
        p.x += shift;
    }
}

/// Choose a slot for Start + apps that leaves similar widths on both sides.
/// Measure the visible tiles on the chosen screen, counting the space a pinned tray needs.
/// Prefer the current position in a tie, so repeated clicks leave the order stable.
pub fn balance_target(row: &[(Island, Rect)], gap: f32, pin_tray: bool) -> Option<Island> {
    let from = row.iter().position(|(i, _)| *i == Island::Apps)?;
    let others = row.iter().filter(|(i, _)| *i != Island::Apps);
    let mut difference = -others.clone().map(|(_, r)| r.w + gap).sum::<f32>();
    let mut best = (difference.abs(), from, 0);
    for (index, (kind, r)) in others.enumerate() {
        if pin_tray && kind.system() {
            break;
        }
        // Crossing a tile adds its width to the left and takes it from the right.
        difference += 2.0 * (r.w + gap);
        let slot = index + 1;
        let candidate = (difference.abs(), from.abs_diff(slot), slot);
        if candidate < best {
            best = candidate;
        }
    }
    let slot = best.2;
    (slot != from).then(|| row[slot].0)
}

/// A drag uses the slots as they were on press. Animated neighbours and live readings
/// can move underneath the pointer without changing the insertion thresholds.
#[derive(Clone, Debug)]
pub struct IslandDrag {
    slots: Vec<(Island, Rect)>,
    from: usize,
    grip: f32,
    x: f32,
}

impl IslandDrag {
    pub fn new(item: Island, row: impl Iterator<Item = (Island, Rect)>, press: f32, pin_tray: bool) -> Option<Self> {
        let slots: Vec<_> = row.filter(|(i, _)| !pin_tray || !i.system()).collect();
        let from = slots.iter().position(|s| s.0 == item)?;
        let grip = press - slots[from].1.x;
        Some(Self { slots, from, grip, x: press })
    }

    pub fn item(&self) -> Island {
        self.slots[self.from].0
    }

    pub fn move_pointer(&mut self, x: f32) {
        self.x = x;
    }

    pub fn target(&self) -> Island {
        let to = crossed(self.slots.len(), self.from, self.x, |i| self.slots[i].1.cx());
        self.slots[to].0
    }

    pub fn follow_pointer(&self, row: &mut [(Island, Rect)], width: f32) {
        if let Some((_, r)) = row.iter_mut().find(|p| p.0 == self.item()) {
            r.x = (self.x - self.grip).clamp(0.0, (width - r.w).max(0.0));
        }
    }

    /// Only the source monitor previews the move. Other monitors see the committed order on release.
    pub fn preview(&self, row: &mut [(Island, Rect)], width: f32) {
        let Some(from) = row.iter().position(|p| p.0 == self.item()) else { return };
        let target = self.target();
        let to = row.iter().position(|p| p.0 == target).unwrap_or(from);
        if to > from {
            let step = row[from + 1].1.x - row[from].1.x;
            for (_, r) in &mut row[from + 1..=to] {
                r.x -= step;
            }
        } else if to < from {
            let step = row[from].1.right() - row[from - 1].1.right();
            for (_, r) in &mut row[to..from] {
                r.x += step;
            }
        }
        self.follow_pointer(row, width);
    }
}

/// One island of a row takes a different width and the others make room for it. `hold` says which
/// point of it stays where it was: 0 is the left edge, 1 the right one. Who no longer fits is left out.
pub fn grow<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let (old, last) = (row[at], (width - margin - w).max(margin));
    let new = Placed { x: (old.x + (old.w - w) * hold).round().clamp(margin, last), w, ..old };
    let mut out = vec![new];
    let mut x = new.x;
    for p in row[..at].iter().rev() {
        x -= gap + p.w;
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
    }
    let mut x = new.x + new.w + gap;
    for p in &row[at + 1..] {
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        x += p.w + gap;
    }
    out
}

/// How many apps fit. With overflow one slot goes to the "more" button.
pub fn fit_apps(count: usize, slot: f32, pad: f32, room: f32) -> usize {
    let slots = ((room - pad) / slot).floor().max(1.0) as usize;
    if count <= slots {
        count
    } else {
        slots.saturating_sub(1)
    }
}

/// Where a dragged thing belongs, given the centres of all things in order (its own included).
/// A neighbour gives way once the pointer reaches its centre.
pub fn drop_index(centres: &[f32], from: usize, x: f32) -> usize {
    crossed(centres.len(), from, x, |i| centres[i])
}

fn crossed(len: usize, from: usize, x: f32, center: impl Fn(usize) -> f32) -> usize {
    let mut i = from;
    while i + 1 < len && x >= center(i + 1) {
        i += 1;
    }
    while i > 0 && x <= center(i - 1) {
        i -= 1;
    }
    i
}

pub fn move_item<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from != to && from < v.len() && to < v.len() {
        let x = v.remove(from);
        v.insert(to, x);
    }
}

/// Where a window of that size goes when it is dropped at a point: around it, but never over the
/// edges of `work`, and no larger than that.
pub fn land(size: (f32, f32), at: (f32, f32), work: Rect) -> Rect {
    let (w, h) = (size.0.min(work.w), size.1.min(work.h));
    let within = |v: f32, a: f32, b: f32| v.clamp(a, b.max(a)).round();
    rect(within(at.0 - w / 2.0, work.x, work.right() - w), within(at.1 - h / 2.0, work.y, work.bottom() - h), w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dropped_window_stays_on_its_screen() {
        let work = rect(-1920.0, 360.0, 1920.0, 1040.0);
        assert_eq!(land((800.0, 600.0), (-960.0, 880.0), work), rect(-1360.0, 580.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1919.0, 361.0), work), rect(-1920.0, 360.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1.0, 1399.0), work), rect(-800.0, 800.0, 800.0, 600.0));
        assert_eq!(land((2560.0, 1400.0), (-5.0, 900.0), work), work);
    }
    fn it(k: char, w: f32) -> Item<char> {
        Item { kind: k, w }
    }
    fn even(p: &[Placed<char>]) -> bool {
        p.windows(2).all(|w| (w[1].x - w[0].x - w[0].w - 8.0).abs() < 1e-3)
    }
    #[test]
    fn the_row_is_centred_whatever_is_in_it() {
        for items in [vec![it('p', 230.0)], vec![it('s', 232.0), it('p', 230.0), it('a', 346.0), it('i', 96.0)], vec![it('p', 200.0), it('a', 300.0)]] {
            let p = row(&items, 1920.0, 8.0);
            let last = p.last().unwrap();
            assert!(even(&p) && p.len() == items.len(), "{p:?}");
            assert!((p[0].x - (1920.0 - last.x - last.w)).abs() <= 1.0, "{p:?}");
        }
    }
    #[test]
    fn neighbours_step_back_from_the_one_that_grows() {
        let r = row(&[it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1200.0, 8.0);
        let p = grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0);
        assert!(even(&p) && p.len() == 3);
        assert_eq!(p[1].x + 200.0, r[1].x + 100.0, "it stays over the same place");
        // The one at the end grows outwards and nobody has to move.
        let p = grow(&r, 's', 300.0, 1.0, 1200.0, 8.0, 8.0);
        assert_eq!((p[0].x + p[0].w, p[1], p[2]), (r[0].x + r[0].w, r[1], r[2]));
    }
    #[test]
    fn what_grows_stays_on_the_screen() {
        let r = row(&[it('w', 100.0), it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1000.0, 8.0);
        let p = grow(&r, 's', 400.0, 1.0, 1000.0, 8.0, 8.0);
        assert_eq!(p[0], Placed { kind: 's', x: 8.0, w: 400.0 });
        assert!(even(&p) && p.last().unwrap().x + p.last().unwrap().w <= 992.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "spa", "the outermost gives way");
    }
    #[test]
    fn overflow_keeps_room_for_more() {
        assert_eq!(fit_apps(5, 40.0, 10.0, 210.0), 5);
        assert_eq!(fit_apps(6, 40.0, 10.0, 210.0), 4);
        assert_eq!(fit_apps(3, 40.0, 10.0, 0.0), 0);
    }
    #[test]
    fn balance_moves_the_app_group_only_and_accounts_for_a_docked_clock() {
        use Island::*;
        let tile = |kind, w| (kind, rect(0.0, 0.0, w, 40.0));
        let mut row = vec![tile(Pill, 96.0), tile(Apps, 510.0), tile(Disk, 92.0), tile(Network, 144.0), tile(Cpu, 124.0), tile(Tray, 60.0), tile(Status, 220.0)];
        assert_eq!(balance_target(&row, 8.0, true), Some(Network));
        move_item(&mut row, 1, 3);
        assert_eq!(balance_target(&row, 8.0, true), None);
        row = vec![tile(Apps, 200.0), tile(Pill, 80.0), tile(Tray, 72.0), tile(Status, 200.0)];
        assert_eq!(balance_target(&row, 8.0, true), Some(Pill));
        assert_eq!(balance_target(&row, 8.0, false), Some(Tray));
        assert_eq!(balance_target(&row[1..], 8.0, true), None);
    }

    #[test]
    fn a_drag_uses_stable_centres_and_never_crosses_a_pinned_tray() {
        use Island::*;
        let row = [
            (Apps, rect(20.0, 0.0, 300.0, 40.0)),
            (Cpu, rect(328.0, 0.0, 120.0, 40.0)),
            (Disk, rect(456.0, 0.0, 80.0, 40.0)),
            (Tray, rect(600.0, 0.0, 50.0, 40.0)),
            (Status, rect(658.0, 0.0, 200.0, 40.0)),
        ];
        let drag = |i, pinned| IslandDrag::new(i, row.into_iter(), 346.0, pinned);
        assert!(drag(Tray, true).is_none());
        let mut d = drag(Cpu, true).unwrap();
        let mut preview = row;
        d.move_pointer(495.0);
        assert_eq!(d.target(), Cpu);
        d.move_pointer(496.0);
        assert_eq!(d.target(), Disk, "a drop on the exact centre counts");
        d.move_pointer(497.0);
        d.preview(&mut preview, 900.0);
        assert_eq!(preview[1].1.x, 479.0, "keeps the 18px grip");
        assert_eq!(preview[2].1.x, 328.0);
        assert_eq!(&preview[3..], &row[3..]);
        assert_eq!(d.target(), Disk);
        d.move_pointer(950.0);
        assert_eq!(d.target(), Disk);
        d.move_pointer(497.0);
        assert_eq!(d.target(), Disk);
        d.move_pointer(170.0);
        preview = row;
        d.preview(&mut preview, 900.0);
        assert_eq!(d.target(), Apps);
        assert_eq!(preview[0].1.x, 148.0);
        let mut all = drag(Cpu, false).unwrap();
        all.move_pointer(900.0);
        assert_eq!(all.target(), Status);
    }

    #[test]
    fn neighbours_wait_for_the_pointer() {
        let c = [20.0, 60.0, 100.0, 140.0];
        assert_eq!(drop_index(&c, 1, 95.0), 1);
        assert_eq!(drop_index(&c, 1, 101.0), 2);
        assert_eq!(drop_index(&c, 1, 500.0), 3);
        assert_eq!(drop_index(&c, 3, 19.0), 0);
        let mut v = vec![1, 2, 3, 4];
        move_item(&mut v, 0, 2);
        assert_eq!(v, [2, 3, 1, 4]);
    }
}
