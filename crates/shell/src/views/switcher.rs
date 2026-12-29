//! Alt+Tab: live pictures of every window, numbered, filtered by typing.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::rect;

const PAD: f32 = 16.0;
const HEAD: f32 = 32.0;

/// Columns and tile size for `n` windows on this screen.
fn grid(n: usize, ctx: Ctx) -> (usize, f32, f32) {
    let n = n.max(1);
    let room = (ctx.w * 0.86 - 2.0 * PAD, ctx.h * 0.74 - 2.0 * PAD);
    let tile = |cols: usize| (room.0 / cols as f32).min(330.0).min((room.1 / n.div_ceil(cols) as f32 - HEAD) * 1.6);
    // As big as possible while everything fits. Several ways to do that: rather wide than tall, and full rows.
    let most = (1..=n.min(9)).map(tile).fold(0.0, f32::max);
    let shape = |cols: usize| {
        let rows = n.div_ceil(cols);
        let wide = cols as f32 * most / (rows as f32 * (most / 1.6 + HEAD));
        (wide / 2.2).ln().abs() + 0.3 * (cols * rows - n) as f32
    };
    let cols = (1..=n.min(9)).filter(|c| tile(*c) > most - 0.5).min_by(|a, b| shape(*a).total_cmp(&shape(*b))).unwrap_or(1);
    (cols, most, most / 1.6 + HEAD)
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let n = st.switch.len();
    let filter = if st.draft(Field::Filter).is_empty() { 0.0 } else { 40.0 };
    if n == 0 {
        return (380.0, 130.0 + filter);
    }
    let (cols, w, h) = grid(n, ctx);
    ((cols as f32 * w + 2.0 * PAD).max(260.0), n.div_ceil(cols) as f32 * h + 2.0 * PAD + filter)
}

/// Navigate the window grid, independent of the filter field and the close button.
pub fn adjacent_row(n: usize, selected: usize, down: bool, ctx: Ctx) -> Option<usize> {
    let (cols, _, _) = grid(n, ctx);
    if down {
        let next = (selected / cols + 1) * cols;
        (next < n).then(|| (selected + cols).min(n - 1))
    } else {
        selected.checked_sub(cols)
    }
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    if !st.draft(Field::Filter).is_empty() {
        let mut f = a.cut_top(34.0);
        a.cut_top(6.0);
        ui.p.icon(g::SEARCH, f.cut_left(28.0), 14.0, c.dim);
        ui.edit(f, Field::Filter, "", 14.0);
    }
    if st.switch.is_empty() {
        return ui.empty(a, g::WINDOW, tr("No windows"), if st.draft(Field::Filter).is_empty() { "" } else { tr("Nothing matches") });
    }
    let (cols, w, h) = grid(st.switch.len(), ui.ctx);
    let left = a.cx() - cols as f32 * w / 2.0;
    let mut close_button = None;
    for (i, hwnd) in st.switch.iter().enumerate() {
        let Some(win) = st.wins.iter().find(|x| x.hwnd == *hwnd) else { continue };
        let id = st.owner.get(hwnd).cloned().unwrap_or_default();
        let r = rect(left + (i % cols) as f32 * w, a.y + (i / cols) as f32 * h, w, h).inset(4.0, 4.0);
        let on = i == st.selected;
        if on {
            ui.out.ring = Some((r, 16.0));
        }
        let title = if st.cfg.context.presentation { st.app_name(&id) } else { win.title.clone() };
        let s = ui.spot(r, &title, 16.0, Act::Window(*hwnd));
        s.role = Role::Radio(on);
        s.glow = None;
        let mut t = rect(r.x + 5.0, r.y + 4.0, (r.w - 10.0).max(0.0), 24.0);
        if st.switch_hover == Some(*hwnd) {
            let close = t.cut_right(26.0);
            ui.p.fill(close, 8.0, c.bad.alpha(0.16));
            ui.p.icon(g::CLOSE, close, 13.0, c.bad);
            close_button = Some((close, format!("{} {title}", tr("Close")), *hwnd));
            t.cut_right(4.0);
        }
        if t.w >= 24.0 {
            ui.picture(&IconRef::App(id.clone()), t.cut_left(26.0).center(17.0, 17.0));
            t.cut_left(3.0);
        }
        if i < 9 && t.w >= 18.0 {
            ui.center(&(i + 1).to_string(), t.cut_right(18.0), 11.0, 600, c.faint);
        }
        if t.w > 0.0 {
            ui.text(&title, t, 12.0, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
        }
        let shot = rect(r.x + 7.0, r.y + 30.0, r.w - 14.0, r.h - 37.0);
        ui.p.fill(shot, 11.0, c.card);
        if win.minimized || st.cfg.context.presentation {
            ui.picture(&IconRef::App(id), shot.center(48.0, 48.0));
        } else {
            ui.out.thumbs.push((*hwnd, shot));
        }
    }
    // Put the button above the card without renumbering the other hit targets on hover.
    if let Some((r, label, hwnd)) = close_button {
        ui.spot(r, &label, 8.0, Act::CloseWindow(hwnd));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn any_number_of_windows_fits_the_screen() {
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (1080.0, 1920.0), (2560.0, 1440.0)] {
            let ctx = Ctx { wrapped: 0, extra: 0, apps: 0, monitor: 0, w, h };
            for n in 1..60 {
                let (cols, tw, th) = grid(n, ctx);
                assert!(cols as f32 * tw + 2.0 * PAD <= w && n.div_ceil(cols) as f32 * th + 2.0 * PAD <= h * 0.8, "{n} on {w}x{h}");
                assert!(tw > 40.0, "{n} on {w}x{h}: {tw}");
            }
        }
    }

    #[test]
    fn wide_rather_than_tall() {
        let ctx = Ctx { wrapped: 0, extra: 0, apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let cols = |n| grid(n, ctx).0;
        assert_eq!((cols(1), cols(2), cols(3), cols(4)), (1, 2, 3, 2));
        assert_eq!((cols(5), cols(6), cols(7), cols(8), cols(9)), (3, 3, 4, 4, 3));
    }

    #[test]
    fn vertical_selection_tracks_windows_and_the_partial_last_row() {
        let ctx = Ctx { wrapped: 0, extra: 0, apps: 0, monitor: 1, w: 1920.0, h: 1080.0 };
        assert_eq!(adjacent_row(0, 0, true, ctx), None);
        assert_eq!(adjacent_row(5, 0, false, ctx), None);
        assert_eq!(adjacent_row(5, 0, true, ctx), Some(3));
        assert_eq!(adjacent_row(5, 2, true, ctx), Some(4));
        assert_eq!(adjacent_row(5, 4, false, ctx), Some(1));
        assert_eq!(adjacent_row(5, 4, true, ctx), None);
    }
}
