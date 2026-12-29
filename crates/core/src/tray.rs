//! Splitting live notification icons between the bar and the overflow on each monitor.
use crate::config::Config;

#[derive(Debug, Default, PartialEq)]
pub struct Icons {
    pub visible: Vec<usize>,
    pub overflow: Vec<usize>,
}

impl Icons {
    /// One index per available icon, even for programs sharing a pin key.
    pub fn arrange<'a>(cfg: &Config, icons: impl Iterator<Item = (usize, &'a str)>, capacity: usize) -> Self {
        Self::with_attention(cfg, icons, capacity, |_| false)
    }
    pub fn with_attention<'a>(cfg: &Config, icons: impl Iterator<Item = (usize, &'a str)>, capacity: usize, active: impl Fn(&str) -> bool) -> Self {
        let pins = &cfg.bar.tray_pins;
        let mut live: Vec<_> = icons.collect();
        let rank = |order: &[String], key: &str| order.iter().position(|id| id == key).unwrap_or(usize::MAX);
        live.sort_by_key(|&(_, k)| (rank(pins, k), rank(&cfg.tray.order, k)));
        let mut out = Icons::default();
        for (i, key) in live {
            if out.visible.len() < capacity && (pins.iter().any(|id| id == key) || cfg.tray.attention.iter().any(|id| id == key) && active(key)) {
                out.visible.push(i);
            } else {
                out.overflow.push(i);
            }
        }
        out
    }
}

/// Apply a drop once, on release. Keep offline apps in the saved order.
pub fn place(cfg: &mut Config, key: &str, pinned: bool, live: &[String], before: Option<&str>) {
    if before == Some(key) {
        return;
    }
    cfg.tray.attention.retain(|id| id != key);
    if cfg.bar.tray_pins.iter().any(|id| id == key) != pinned {
        cfg.bar.toggle_tray_pin(key);
    }
    let order = if pinned { &mut cfg.bar.tray_pins } else { &mut cfg.tray.order };
    if !pinned {
        for id in live {
            if !order.contains(id) {
                order.push(id.clone());
            }
        }
    }
    order.retain(|k| k != key);
    let at = before.and_then(|id| order.iter().position(|k| k == id)).unwrap_or(order.len());
    order.insert(at, key.to_owned());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alert_icons_yield_to_pins_and_return_to_overflow() {
        let cfg = Config::parse("[bar]\ntray_pins=['fixed']\n[tray]\nattention=['mail','chat']");
        let icons = || ["mail", "chat", "fixed"].into_iter().enumerate();
        assert_eq!(Icons::with_attention(&cfg, icons(), 2, |k| k == "mail").visible, [2, 0]);
        assert_eq!(Icons::with_attention(&cfg, icons(), 1, |_| true).visible, [2]);
        assert_eq!(Icons::arrange(&cfg, icons(), 3).overflow, [0, 1]);
    }

    #[test]
    fn pins_can_overflow_and_return_on_a_wider_monitor() {
        let cfg = Config::parse("[bar]\ntray_pins=['offline','b','a','b']\n[tray]\ncolumns=200");
        assert_eq!(cfg.tray.columns, 8);
        assert_eq!(cfg.bar.tray_pins, ["offline", "b", "a"]);
        let icons = || ["a", "b", "c", "c"].into_iter().enumerate();
        assert_eq!(Icons::arrange(&cfg, icons(), 1), Icons { visible: vec![1], overflow: vec![0, 2, 3] });
        assert_eq!(Icons::arrange(&cfg, icons(), 4).visible, [1, 0]);
    }

    #[test]
    fn drag_between_areas_then_restart_with_a_different_arrival_order() {
        let mut cfg = Config::default();
        let live = ["a".into(), "b".into(), "c".into()];
        place(&mut cfg, "c", true, &[], None);
        place(&mut cfg, "b", true, &[], Some("c"));
        assert_eq!(cfg.bar.tray_pins, ["b", "c"]);
        place(&mut cfg, "b", false, &live, Some("a"));
        place(&mut cfg, "c", false, &live, Some("b"));
        place(&mut cfg, "a", false, &live, Some("b"));
        let cfg = Config::parse(&toml::to_string(&cfg).unwrap());
        assert_eq!(cfg.tray.order, ["c", "a", "b"]);
        assert_eq!(Icons::arrange(&cfg, ["b", "c", "a"].into_iter().enumerate(), 3).overflow, [1, 2, 0]);
    }
}
