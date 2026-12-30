//! Which readings can affect the visible bar, a resource panel or a warning.
use crate::config::{Bar, DiskShows, Island};
use crate::context::Display;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ranking {
    Cpu,
    Memory,
    Gpu,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Demand {
    pub cpu: bool,
    pub gpu: bool,
    pub temperature: bool,
    pub memory: bool,
    pub network: bool,
    pub capacity: bool,
    pub activity: bool,
    pub disk_panel: bool,
    pub adapters: bool,
    pub ranking: Option<Ranking>,
}

impl Demand {
    pub fn bar(&mut self, bar: &Bar, screen: Option<&Display>) {
        // The RAM switch and the slot used by the whole cluster are distinct.
        self.cpu |= bar.metric_on(Island::Cpu, screen);
        self.gpu |= bar.metric_on(Island::Gpu, screen);
        self.temperature |= self.gpu && bar.widgets.gpu == crate::config::GpuShows::Temperature;
        self.memory |= bar.metric_on(Island::Memory, screen);
        self.network |= bar.metric_on(Island::Network, screen);
        if bar.metric_on(Island::Disk, screen) {
            // The low-space colour also needs free space in Activity mode.
            self.capacity = true;
            self.activity |= !bar.resource_cluster && bar.disk == DiskShows::Activity;
        }
    }

    pub fn detail(&mut self, item: Island) {
        match item {
            Island::Cpu => {
                self.cpu = true;
                self.ranking = Some(Ranking::Cpu);
            }
            Island::Gpu => {
                self.gpu = true;
                self.temperature = true;
                self.ranking = Some(Ranking::Gpu);
            }
            Island::Memory => {
                self.memory = true;
                self.ranking = Some(Ranking::Memory);
            }
            Island::Network => self.network = true,
            Island::Disk => {
                self.capacity = true;
                self.activity = true;
                self.disk_panel = true;
            }
            _ => {}
        }
    }

    pub fn settings(&mut self, item: Island) {
        match item {
            Island::Gpu => self.gpu = true,
            Island::Network => self.adapters = true,
            Island::Disk => self.capacity = true,
            _ => {}
        }
    }

    pub fn active(self) -> bool {
        self != Self::default()
    }

    pub fn capacity_period(self) -> Duration {
        Duration::from_secs(if self.disk_panel { 5 } else { 30 })
    }

    pub fn interval_ms(self, seconds: u8, overview: bool) -> u64 {
        if self.ranking.is_some() || self.disk_panel || overview {
            1000
        } else if self.cpu || self.gpu || self.memory || self.network || self.activity {
            u64::from(seconds.max(1)) * 1000
        } else {
            30_000
        }
    }

    pub fn baseline_needed(self, old: Self) -> bool {
        self.cpu && !old.cpu || self.gpu && !old.gpu || self.network && !old.network || self.activity && !old.activity || self.ranking == Some(Ranking::Cpu) && old.ranking != self.ranking
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use Island::*;

    #[test]
    fn every_cluster_subset_reads_only_selected_sources() {
        let mut c = Config::first_run();
        c.bar.resource_cluster = true;
        c.bar.toggle_resource(Gpu);
        for mask in 0..64 {
            c.bar.hidden_widgets = Island::RESOURCES.into_iter().enumerate().filter_map(|(n, i)| (mask & (1 << n) == 0).then_some(i)).collect();
            let mut demand = Demand::default();
            demand.bar(&c.bar, None);
            assert_eq!(demand.active(), mask & 31 != 0);
            assert_eq!([demand.cpu, demand.memory, demand.gpu, demand.capacity, demand.network], [1, 2, 4, 8, 16].map(|bit| mask & bit != 0));
            assert!(!demand.activity && demand.ranking.is_none());
        }
        c.bar.toggle_widget(Memory);
        let mut demand = Demand::default();
        demand.bar(&c.bar, None);
        assert!(!demand.active());
    }

    #[test]
    fn only_detail_views_ask_for_processes_and_disk_activity() {
        let c = Config::first_run();
        let mut demand = Demand::default();
        demand.bar(&c.bar, None);
        assert!(demand.cpu && demand.memory && demand.network);
        assert!(!demand.capacity && !demand.activity && !demand.gpu && !demand.temperature);
        let mut other = Display::default();
        other.enabled.insert(Disk, true);
        demand.bar(&c.bar, Some(&other));
        assert!(demand.capacity && !demand.activity && demand.ranking.is_none());
        assert_eq!(demand.capacity_period().as_secs(), 30);
        demand.detail(Disk);
        assert!(demand.activity && demand.disk_panel);
        assert_eq!(demand.capacity_period().as_secs(), 5);
        let mut gpu = Demand::default();
        gpu.settings(Gpu);
        assert!(gpu.gpu && !gpu.temperature && gpu.ranking.is_none());
        gpu.detail(Gpu);
        assert!(gpu.temperature && gpu.ranking == Some(Ranking::Gpu));
        for (tile, rank) in [(Memory, Ranking::Memory), (Cpu, Ranking::Cpu)] {
            let mut widget = Demand::default();
            widget.settings(tile);
            assert!(!widget.active());
            widget.detail(tile);
            assert_eq!(widget.ranking, Some(rank));
        }
    }
}
