//! Independent reads of the local and user-configured quota sources. All queue
//! and cache state stays on the UI thread. Only the actual I/O runs elsewhere.
use smooth_core::config::Ai;
use smooth_core::usage::{self, Plan};
use std::time::{Duration, Instant};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Source {
    Codex,
    T3,
    Custom(String),
}

#[derive(Default)]
pub struct Reading {
    pub plans: Option<Vec<Plan>>,
    pub failed: bool,
    queued: bool,
    ticket: Option<u64>,
    checked: Option<Instant>,
}

impl Reading {
    pub fn busy(&self) -> bool {
        self.queued || self.ticket.is_some()
    }

    pub fn seen(&self) -> Option<i64> {
        self.plans.iter().flatten().map(|p| p.seen).filter(|&s| s > 0).max()
    }
}

#[derive(Default)]
pub struct Readings {
    entries: Vec<(Source, Reading)>,
    // Removed sources still count against the worker limit until they finish.
    running: Vec<(u64, Source)>,
    next: u64,
}

impl Readings {
    /// Preserve the matching cache on reorder, never reuse a removed request.
    pub fn configure(&mut self, cfg: &Ai, discover_t3: bool) {
        let mut previous = std::mem::take(&mut self.entries);
        let mut add = |source: Source| {
            if self.get(&source).is_none() {
                let entry = previous.iter().position(|(s, _)| *s == source).map(|i| previous.swap_remove(i).1).unwrap_or_default();
                self.entries.push((source, entry));
            }
        };
        if cfg.codex {
            add(Source::Codex);
        }
        if cfg.t3 || discover_t3 {
            add(Source::T3);
        }
        for source in &cfg.sources {
            add(Source::Custom(source.clone()));
        }
    }

    pub fn get(&self, key: &Source) -> Option<&Reading> {
        self.entries.iter().find(|(source, _)| source == key).map(|(_, reading)| reading)
    }

    pub fn source(&self, plan: &Plan) -> Option<&Source> {
        self.entries.iter().find(|(_, r)| r.plans.as_ref().is_some_and(|v| v.contains(plan))).map(|(s, _)| s)
    }

    pub fn request(&mut self, only: Option<&Source>, manual: bool) {
        for (source, r) in &mut self.entries {
            if only.is_some_and(|key| key != source) || r.busy() {
                continue;
            }
            // Keep the parsed reading and its original timestamp between polls.
            if matches!(source, Source::Custom(url) if url.starts_with("https://")) && !manual && r.checked.is_some_and(|time| time.elapsed() < Duration::from_secs(290)) {
                continue;
            }
            r.queued = true;
        }
    }

    pub fn take(&mut self) -> Option<(u64, Source)> {
        let custom = self.running.iter().filter(|(_, s)| matches!(s, Source::Custom(_))).count();
        let (source, r) = self.entries.iter_mut().find(|(s, r)| r.queued && (custom < 3 || !matches!(s, Source::Custom(_))) && !self.running.iter().any(|(_, active)| active == s))?;
        self.next = self.next.wrapping_add(1);
        r.ticket = Some(self.next);
        r.queued = false;
        self.running.push((self.next, source.clone()));
        Some((self.next, source.clone()))
    }

    pub fn finish(&mut self, ticket: u64, plans: Option<Vec<Plan>>) -> bool {
        self.running.retain(|(id, _)| *id != ticket);
        let Some((_, r)) = self.entries.iter_mut().find(|(_, r)| r.ticket == Some(ticket)) else { return false };
        r.ticket = None;
        r.checked = Some(Instant::now());
        r.failed = plans.is_none();
        if plans.is_some() {
            r.plans = plans;
        }
        true
    }

    pub fn plans(&self, cfg: &Ai) -> Vec<Plan> {
        let plans = self
            .entries
            .iter()
            .filter(|(key, _)| match key {
                Source::Codex => cfg.codex,
                Source::T3 => cfg.t3,
                Source::Custom(s) => cfg.sources.contains(s),
            })
            .flat_map(|(_, r)| r.plans.iter().flatten().cloned());
        usage::merge(plans.collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(id: &str, seen: i64) -> Plan {
        Plan { id: id.into(), seen, ..Default::default() }
    }

    #[test]
    fn disabled_t3_only_runs_during_discovery_and_never_publishes() {
        let cfg = Ai { codex: false, t3: false, ..Default::default() };
        let mut readings = Readings::default();
        readings.configure(&cfg, false);
        readings.request(None, false);
        assert!(readings.take().is_none());
        readings.configure(&cfg, true);
        readings.request(None, false);
        let (id, key) = readings.take().unwrap();
        assert_eq!(key, Source::T3);
        assert!(readings.finish(id, Some(vec![plan("claude", 100)])));
        assert!(readings.plans(&cfg).is_empty());
        assert_eq!(readings.get(&Source::T3).unwrap().seen(), Some(100));
    }

    #[test]
    fn a_slow_source_cannot_block_two_readings_or_return_after_removal() {
        let mut cfg = Ai { codex: true, t3: true, sources: vec!["https://slow".into(), "local".into()], ..Default::default() };
        let mut r = Readings::default();
        r.configure(&cfg, false);
        r.request(None, false);
        let (codex, _) = r.take().unwrap();
        let (t3, _) = r.take().unwrap();
        let (slow, _) = r.take().unwrap();
        let (local, _) = r.take().unwrap();
        r.request(None, false);
        assert!(r.take().is_none());
        r.finish(t3, Some(vec![plan("codex", 40), plan("claude", 50)]));
        r.finish(codex, Some(vec![plan("codex", 60)]));
        assert_eq!(r.plans(&cfg), [plan("claude", 50), plan("codex", 60)]);
        cfg.sources.reverse();
        r.configure(&cfg, false);
        assert!(r.finish(local, Some(vec![plan("file", 70)])));
        let removed = cfg.sources.pop().unwrap();
        r.configure(&cfg, false);
        cfg.sources.push(removed);
        r.configure(&cfg, false);
        r.request(Some(&Source::Custom("https://slow".into())), true);
        assert!(r.take().is_none());
        assert!(!r.finish(slow, Some(vec![plan("obsolete", 70)])));
        let (id, key) = r.take().unwrap();
        r.finish(id, Some(vec![plan("web", 80)]));
        r.request(Some(&key), false);
        assert!(r.take().is_none());
        r.request(Some(&key), true);
        let (id, _) = r.take().unwrap();
        r.finish(id, None);
        assert!(r.get(&key).unwrap().failed);
        assert_eq!(r.plans(&cfg), [plan("claude", 50), plan("codex", 60), plan("file", 70), plan("web", 80)]);
    }

    #[test]
    fn pending_custom_reads_are_bounded_and_do_not_queue_duplicates() {
        let cfg = Ai { codex: false, t3: false, sources: (0..9).map(|i| i.to_string()).collect(), ..Default::default() };
        let mut r = Readings::default();
        r.configure(&cfg, false);
        r.request(None, false);
        let active = std::iter::from_fn(|| r.take()).collect::<Vec<_>>();
        assert_eq!(active.len(), 3);
        for (id, _) in active {
            r.finish(id, None);
            assert!(r.take().is_some());
            assert!(r.take().is_none());
        }
    }
}
