//! Pair the classic and LE endpoints with battery readings from Windows drivers.
use crate::config::{BluetoothCfg, BluetoothOverride};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub connected: bool,
    pub battery: Option<u8>,
}

impl Device {
    pub fn low(&self) -> bool {
        self.battery.is_some_and(|level| level <= 15)
    }
}

/// Endpoint and driver names can have suffixes such as "(Hands-Free AG Audio)".
/// Only a unique name can stand in for a missing common identifier.
fn battery_target(devices: &[Device], id: &str, name: &str) -> Option<usize> {
    if !id.is_empty() {
        if let Some(index) = devices.iter().position(|d| d.id == id) {
            return Some(index);
        }
    }
    let name = name.trim().to_lowercase();
    let mut candidates = devices.iter().enumerate().filter(|(_, d)| {
        let key = d.name.trim().to_lowercase();
        !key.is_empty()
            && name
                .strip_prefix(&key)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(" (") || rest.starts_with(" - ") || rest.starts_with(" hands-free") || rest.starts_with(" avrcp") || rest.starts_with(" le "))
    });
    let (index, device) = candidates.next()?;
    if candidates.next().is_some() || id.starts_with("container:") && device.id.starts_with("container:") {
        return None;
    }
    Some(index)
}

pub fn resolve(endpoints: Vec<Device>, levels: Vec<(String, String, u8)>) -> Vec<Device> {
    let mut devices: Vec<Device> = Vec::new();
    for mut device in endpoints {
        if device.name.trim().is_empty() || device.id.is_empty() {
            continue;
        }
        if let Some(found) = devices.iter_mut().find(|other| other.id == device.id) {
            found.connected |= device.connected;
            found.battery = found.battery.or(device.battery);
        } else {
            device.battery = device.battery.filter(|&v| v <= 100);
            devices.push(device);
        }
    }
    for (id, name, level) in levels {
        if let Some(index) = battery_target(&devices, &id, &name) {
            let d = &mut devices[index];
            if level <= 100 && (d.battery.is_none() || d.id == id) {
                d.battery = Some(level);
            }
        }
    }
    for d in &mut devices {
        if !d.connected || d.battery.is_some_and(|b| b > 100) {
            d.battery = None;
        }
    }
    devices.sort_by_cached_key(|d| (!d.connected, d.name.to_lowercase(), d.id.clone()));
    devices
}

impl BluetoothCfg {
    /// Only run on a complete enumeration, including paired devices that are offline.
    pub fn migrate_names(&mut self, devices: &[Device]) -> bool {
        let mut changed = false;
        for d in devices {
            if d.name == d.id || self.devices.contains_key(&d.id) || !self.devices.contains_key(&d.name) {
                continue;
            }
            if devices.iter().filter(|other| other.name == d.name).count() == 1 {
                if let Some(value) = self.devices.remove(&d.name) {
                    self.devices.insert(d.id.clone(), value);
                    changed = true;
                }
            }
        }
        changed
    }

    pub fn edit(&mut self, id: &str, change: impl FnOnce(&mut BluetoothOverride)) {
        let entry = self.devices.entry(id.to_owned()).or_default();
        change(entry);
        if entry == &BluetoothOverride::default() {
            self.devices.remove(id);
        }
    }

    pub fn readings<'a>(&self, devices: &'a [Device]) -> Vec<&'a Device> {
        let mut list: Vec<_> = devices.iter().filter(|d| d.connected && d.battery.is_some_and(|b| b <= 100)).collect();
        list.sort_by_key(|d| !self.devices.get(&d.id).is_some_and(|v| v.pinned));
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::BluetoothIcon;

    fn device(id: &str, name: &str, battery: Option<u8>) -> Device {
        Device { id: id.into(), name: name.into(), connected: true, battery }
    }

    #[test]
    fn identities_win_over_duplicate_and_prefix_names() {
        let mut other = device("container:b", "Mouse", None);
        other.connected = false;
        let devices = resolve(
            vec![device("container:a", "Mouse", None), other, device("container:a", "Mouse LE", None), device("endpoint:c", "Mouse Pro", None)],
            vec![("".into(), "Mouse".into(), 91), ("container:a".into(), "Unrelated driver name".into(), 12), ("".into(), "Mouse Pro (Hands-Free)".into(), 80)],
        );
        assert_eq!(devices.len(), 3);
        assert_eq!(devices.iter().map(|d| d.battery).collect::<Vec<_>>(), [Some(12), Some(80), None]);
        assert!(devices[0].low() && !devices[1].low());
        assert!(battery_target(&devices, "", "Mouse").is_none());
        assert!(battery_target(&devices, "", "Mouse Pro 2").is_none());
        assert!(battery_target(&[device("container:a", "Mouse", None)], "container:unknown", "Mouse").is_none());
    }

    #[test]
    fn only_unambiguous_legacy_names_migrate_and_pins_take_priority() {
        let mut cfg = BluetoothCfg::default();
        cfg.edit("Mouse", |v| v.label = "My mouse".into());
        cfg.edit("Buds", |v| v.icon = BluetoothIcon::Headphones);
        let devices = [device("first", "Mouse", Some(12)), device("second", "Mouse", Some(80)), device("third", "Buds", Some(90)), device("last", "Keyboard", None)];
        assert!(cfg.migrate_names(&devices));
        assert!(!cfg.migrate_names(&devices));
        assert_eq!(cfg.devices["third"].icon, BluetoothIcon::Headphones);
        assert!(!cfg.devices.contains_key("first") && !cfg.devices.contains_key("second"));
        cfg.edit("third", |v| v.pinned = true);
        let row = cfg.readings(&devices);
        assert_eq!(row.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["third", "first", "second"]);
        assert!(!row[0].low() && row[1].low() && !row[2].low());
    }
}
