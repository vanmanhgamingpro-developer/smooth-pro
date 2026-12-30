//! Processor, memory, disks, network traffic. Read only while something shows them.
use smooth_core::sampling::Demand;
use std::time::Instant;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::NetworkManagement::IpHelper::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Ioctl::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::IO::DeviceIoControl;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Disk {
    pub letter: char,
    pub label: String,
    pub free: u64,
    pub total: u64,
    /// How much of the time the drive it is on was at work, 0–1.
    pub busy: f32,
    pub read_bps: f64,
    pub write_bps: f64,
    pub resp_ms: f32,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct GpuLive {
    pub name: String,
    /// Overall GPU utilization 0.0..1.0 across active engines.
    pub util: f32,
    pub eng_3d: f32,
    pub eng_copy: f32,
    pub eng_decode: f32,
    pub eng_encode: f32,
    pub eng_vproc: f32,
    pub temp_c: Option<u32>,
    pub dedicated_used: u64,
    pub shared_used: u64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct NetAdapterLive {
    pub index: u32,
    pub alias: String,
    pub desc: String,
    pub conn_type: String,
    pub ipv4: String,
    pub ipv6: String,
    pub link_speed_bps: u64,
    pub down: f64,
    pub up: f64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Stats {
    /// 0–1.
    pub cpu: f32,
    pub gpus: Vec<crate::gpu::Gpu>,
    pub mem_used: u64,
    pub mem_total: u64,
    pub disks: Vec<Disk>,
    /// Bytes per second.
    pub down: f64,
    pub up: f64,
    pub perf: PerfCounters,
    pub gpu_live: Vec<GpuLive>,
    pub nets: Vec<NetAdapterLive>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Process {
    pub exe: String,
    pub pid: u32,
    pub count: usize,
    pub cpu: f32,
    pub gpu: f32,
    pub memory: u64,
}

type DriveSnap = (i64, i64, i64, i64, i64, i64, u32);

#[derive(Default)]
pub struct Sampler {
    cpu: (u64, u64),
    volumes: Vec<Disk>,
    capacity_at: Option<Instant>,
    net: Option<(u32, u64, u64, Instant)>,
    /// Idle, query, bytes_read, bytes_written, read_time, write_time, ops of each drive, by its number.
    drives: std::collections::HashMap<u32, DriveSnap>,
    per_process: std::collections::HashMap<u32, u64>,
    process_total: u64,
    gpu_pdh: Option<PdhGpu>,
    nets: std::collections::HashMap<u32, (u64, u64, Instant)>,
}

fn ft(t: FILETIME) -> u64 {
    (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
}
fn cpu_times() -> (u64, u64) {
    let (mut i, mut k, mut u) = Default::default();
    unsafe {
        let _ = GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u));
    }
    // Kernel time includes idle time.
    (ft(i), ft(k) + ft(u))
}

impl Sampler {
    pub fn sample(&mut self) -> Stats {
        self.sample_on(0)
    }
    pub fn sample_on(&mut self, interface: u32) -> Stats {
        let all = Demand { cpu: true, memory: true, network: true, capacity: true, activity: true, ..Default::default() };
        self.measure(interface, all, true).0
    }

    /// A skipped reading must not appear as a real zero in the chart. Return the
    /// mask of fresh values separately, including whether capacity was polled.
    pub fn measure(&mut self, interface: u32, need: Demand, refresh: bool) -> (Stats, Demand) {
        let mut now = Stats::default();
        let mut read = need;
        if need.cpu {
            let (idle, total) = cpu_times();
            let di = idle.saturating_sub(self.cpu.0);
            let dt = total.saturating_sub(self.cpu.1);
            if self.cpu.1 != 0 && dt > 0 {
                now.cpu = (1.0 - di as f32 / dt as f32).clamp(0.0, 1.0);
            } else {
                read.cpu = false;
            }
            self.cpu = (idle, total);
        } else {
            self.cpu = (0, 0);
        }
        if need.memory {
            let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
            if unsafe { GlobalMemoryStatusEx(&mut m) }.is_ok() {
                now.mem_used = m.ullTotalPhys.saturating_sub(m.ullAvailPhys);
                now.mem_total = m.ullTotalPhys;
            } else {
                read.memory = false;
            }
        }
        let previous = self.net.take();
        if need.network {
            if let Some((id, rx, tx)) = traffic(interface) {
                let at = Instant::now();
                self.net = Some((id, rx, tx, at));
                if let Some((_, r, t, start)) = previous.filter(|&(old, ..)| old == id) {
                    let elapsed = at.duration_since(start).as_secs_f64().max(0.001);
                    now.down = rx.saturating_sub(r) as f64 / elapsed;
                    now.up = tx.saturating_sub(t) as f64 / elapsed;
                } else {
                    read.network = false;
                }
            } else {
                read.network = false;
            }
        }
        if need.memory {
            now.perf = perf_counters(now.mem_total);
        }
        if need.network {
            let primary_if = self.net.map_or(interface, |(id, _, _, _)| id);
            now.nets = self.sample_nets(primary_if);
        }
        if need.gpu || need.activity {
            now.gpu_live = sample_gpus(&mut self.gpu_pdh);
        }
        read.capacity = need.capacity && (refresh || self.capacity_at.is_none_or(|t| t.elapsed() >= need.capacity_period()));
        if read.capacity {
            self.volumes = disks();
            self.capacity_at = Some(Instant::now());
        } else if !need.capacity {
            self.capacity_at = None;
            self.volumes.clear();
        }
        if read.capacity || need.activity {
            now.disks.clone_from(&self.volumes);
        }
        if need.activity {
            self.activity(&mut now.disks);
        } else {
            self.drives.clear();
        }
        if need.ranking.is_none() {
            self.process_total = 0;
            self.per_process.clear();
        }
        (now, read)
    }

    fn sample_nets(&mut self, primary: u32) -> Vec<NetAdapterLive> {
        use std::net::{Ipv4Addr, Ipv6Addr};
        use windows::Win32::Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC};
        let mut out = Vec::new();
        let now = Instant::now();
        let mut ip4: std::collections::HashMap<u32, String> = std::collections::HashMap::new();
        let mut ip6: std::collections::HashMap<u32, String> = std::collections::HashMap::new();
        unsafe {
            let mut u_tbl = std::ptr::null_mut();
            if GetUnicastIpAddressTable(AF_UNSPEC, &mut u_tbl).is_ok() && !u_tbl.is_null() {
                let rows = std::slice::from_raw_parts((*u_tbl).Table.as_ptr(), (*u_tbl).NumEntries as usize);
                for r in rows {
                    let idx = r.InterfaceIndex;
                    let fam = r.Address.si_family;
                    if fam == AF_INET {
                        let a = Ipv4Addr::from(u32::from_be(r.Address.Ipv4.sin_addr.S_un.S_addr));
                        if !a.is_loopback() && !a.is_unspecified() {
                            ip4.entry(idx).or_insert_with(|| a.to_string());
                        }
                    } else if fam == AF_INET6 {
                        let b = r.Address.Ipv6.sin6_addr.u.Byte;
                        let a = Ipv6Addr::from(b);
                        if !a.is_loopback() && !a.is_unspecified() {
                            let is_link_local = b[0] == 0xfe && (b[1] & 0xc0) == 0x80;
                            match ip6.get(&idx) {
                                None => {
                                    ip6.insert(idx, a.to_string());
                                }
                                Some(prev) if !is_link_local && prev.starts_with("fe80:") => {
                                    ip6.insert(idx, a.to_string());
                                }
                                _ => {}
                            }
                        }
                    }
                }
                FreeMibTable(u_tbl.cast());
            }
            let mut table = std::ptr::null_mut();
            if GetIfTable2(&mut table).is_ok() && !table.is_null() {
                let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
                let mut seen = std::collections::HashMap::new();
                for r in rows {
                    if r.OperStatus.0 != 1 || (r.Type != 6 && r.Type != 71) {
                        continue;
                    }
                    let is_hw = (r.InterfaceAndOperStatusFlags._bitfield & 1) != 0;
                    let alias = crate::util::text(&r.Alias);
                    let desc = crate::util::text(&r.Description);
                    let is_vmware = alias.starts_with("VMware") || desc.contains("VMware");
                    if (!is_hw && !is_vmware) || (alias.is_empty() && desc.is_empty()) || alias.starts_with("Local Area Connection*") {
                        continue;
                    }
                    let idx = r.InterfaceIndex;
                    seen.insert(idx, (r.InOctets, r.OutOctets, now));
                    let (mut down, mut up) = (0.0, 0.0);
                    if let Some(&(old_rx, old_tx, prev)) = self.nets.get(&idx) {
                        let dt = now.duration_since(prev).as_secs_f64().max(0.001);
                        down = r.InOctets.saturating_sub(old_rx) as f64 / dt;
                        up = r.OutOctets.saturating_sub(old_tx) as f64 / dt;
                    }
                    out.push(NetAdapterLive {
                        index: idx,
                        alias,
                        desc,
                        conn_type: if r.Type == 71 { "Wi-Fi".into() } else { "Ethernet".into() },
                        ipv4: ip4.get(&idx).cloned().unwrap_or_default(),
                        ipv6: ip6.get(&idx).cloned().unwrap_or_default(),
                        link_speed_bps: r.TransmitLinkSpeed,
                        down,
                        up,
                    });
                }
                FreeMibTable(table.cast());
                self.nets = seen;
            }
        }
        out.sort_by(|a, b| (b.index == primary).cmp(&(a.index == primary)).then_with(|| a.alias.cmp(&b.alias)));
        out
    }

    /// Partitions of one drive share its activity, as in Task Manager.
    fn activity(&mut self, disks: &mut [Disk]) {
        let mut seen = std::collections::HashMap::new();
        for d in disks {
            let Some(n) = drive(d.letter) else { continue };
            let Some(now) = seen.get(&n).copied().or_else(|| drive_perf(n)) else { continue };
            seen.insert(n, now);
            if let Some(was) = self.drives.get(&n) {
                d.busy = busy((was.0, was.1), (now.0, now.1));
                let dt_s = ((now.1 - was.1) as f64 / 10_000_000.0).max(0.05);
                d.read_bps = (now.2.saturating_sub(was.2).max(0) as f64) / dt_s;
                d.write_bps = (now.3.saturating_sub(was.3).max(0) as f64) / dt_s;
                let dops = now.6.saturating_sub(was.6);
                let dt_io = (now.4.saturating_sub(was.4) + now.5.saturating_sub(was.5)).max(0) as f64;
                d.resp_ms = if dops > 0 { (dt_io / 10_000.0 / dops as f64) as f32 } else { 0.0 };
            }
        }
        self.drives = seen;
    }

    /// The hungriest programs, processes of one program added together (or ungrouped for Details).
    pub fn top(&mut self, n: usize, by_memory: bool) -> Vec<Process> {
        self.processes(n, by_memory, true)
    }

    pub fn processes(&mut self, n: usize, by_memory: bool, grouped: bool) -> Vec<Process> {
        let mut out: Vec<Process> = vec![];
        let mut seen = std::collections::HashMap::new();
        let (_, total) = cpu_times();
        let dt = total.saturating_sub(self.process_total).max(1);
        unsafe {
            let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(s, &mut e).is_ok();
            while more {
                let pid = e.th32ProcessID;
                if let Some(p) = (pid > 4).then(|| OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()).flatten() {
                    let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
                    let _ = GetProcessMemoryInfo(p, &mut c as *mut _ as _, size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
                    let (mut a, mut b, mut k, mut u) = Default::default();
                    let _ = GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u);
                    let (mut buf, mut len) = ([0u16; 1024], 1024u32);
                    let exe = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).map(|_| String::from_utf16_lossy(&buf[..len as usize])).unwrap_or_default();
                    let _ = CloseHandle(p);
                    let used = ft(k) + ft(u);
                    let cpu = self.per_process.get(&pid).map_or(0.0, |old| used.saturating_sub(*old) as f32 / dt as f32);
                    seen.insert(pid, used);
                    if !exe.is_empty() {
                        if grouped {
                            match out.iter_mut().find(|o| o.exe == exe) {
                                Some(o) => {
                                    o.cpu += cpu;
                                    o.memory += c.PrivateUsage as u64;
                                    o.count += 1;
                                }
                                None => out.push(Process { exe, pid, count: 1, cpu, gpu: 0.0, memory: c.PrivateUsage as u64 }),
                            }
                        } else {
                            out.push(Process { exe, pid, count: 1, cpu, gpu: 0.0, memory: c.PrivateUsage as u64 });
                        }
                    }
                }
                more = Process32NextW(s, &mut e).is_ok();
            }
            let _ = CloseHandle(s);
        }
        self.per_process = seen;
        self.process_total = total;
        if by_memory {
            out.sort_by_key(|p| std::cmp::Reverse(p.memory));
        } else {
            out.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then(b.memory.cmp(&a.memory)));
        }
        out.truncate(n);
        out
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StartupItem {
    pub name: String,
    pub command: String,
    pub enabled: bool,
}

/// Windows startup entries configured under HKCU / HKLM Run keys.
pub fn startup_apps() -> Vec<StartupItem> {
    use windows::Win32::System::Registry::{RegCloseKey, RegEnumValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
    let mut entries: Vec<StartupItem> = Vec::new();
    for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let mut h = HKEY::default();
        if unsafe { RegOpenKeyExW(root, w!(r"Software\Microsoft\Windows\CurrentVersion\Run"), None, KEY_READ, &mut h) }.is_ok() {
            let mut i = 0u32;
            let (mut name, mut nl) = ([0u16; 128], 128u32);
            let (mut val, mut vl) = ([0u8; 1024], 1024u32);
            while unsafe { RegEnumValueW(h, i, Some(PWSTR(name.as_mut_ptr())), &mut nl, None, None, Some(val.as_mut_ptr()), Some(&mut vl)) }.is_ok() {
                let s = String::from_utf16_lossy(&name[..nl as usize]);
                if !s.is_empty() && !entries.iter().any(|e| e.name.eq_ignore_ascii_case(&s)) {
                    let u16s: Vec<u16> = val[..vl as usize].as_chunks::<2>().0.iter().map(|&c| u16::from_le_bytes(c)).collect();
                    let cmd = crate::util::text(&u16s);
                    let disabled = crate::util::reg_bytes(root, r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run", &s).is_some_and(|b| b.first().is_some_and(|&v| v & 1 != 0));
                    entries.push(StartupItem { name: s, command: cmd, enabled: !disabled });
                }
                i += 1;
                nl = 128;
                vl = 1024;
            }
            unsafe {
                let _ = RegCloseKey(h);
            }
        }
    }
    entries.sort_by_key(|a| a.name.to_lowercase());
    entries
}

#[derive(Clone, Debug, PartialEq)]
pub struct Service {
    pub name: String,
    pub display: String,
    pub pid: u32,
    pub running: bool,
}

/// Windows services enumerated via sc.exe without showing a console window.
pub fn services() -> Vec<Service> {
    use std::os::windows::process::CommandExt;
    let Ok(out) = std::process::Command::new("sc.exe").args(["queryex", "type=", "service", "state=", "all"]).creation_flags(CREATE_NO_WINDOW.0).output() else {
        return vec![];
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut list = Vec::new();
    let (mut name, mut display, mut running, mut pid) = (String::new(), String::new(), false, 0u32);
    for line in text.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("SERVICE_NAME:") {
            if !name.is_empty() {
                list.push(Service { name: std::mem::take(&mut name), display: std::mem::take(&mut display), pid, running });
            }
            name = v.trim().to_string();
            display.clear();
            running = false;
            pid = 0;
        } else if let Some(v) = line.strip_prefix("DISPLAY_NAME:") {
            display = v.trim().to_string();
        } else if line.starts_with("STATE") {
            running = line.contains("RUNNING");
        } else if let Some(v) = line.strip_prefix("PID") {
            if let Some(num) = v.split(':').nth(1) {
                pid = num.trim().parse().unwrap_or(0);
            }
        }
    }
    if !name.is_empty() {
        list.push(Service { name, display, pid, running });
    }
    list.sort_by(|a, b| b.running.cmp(&a.running).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    list
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NpuInfo {
    pub name: String,
    pub driver_version: String,
    pub driver_date: String,
    pub location: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GpuInfo {
    pub name: String,
    pub dedicated_vram: u64,
    pub shared_mem: u64,
    pub driver_version: String,
    pub driver_date: String,
    pub location: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SystemInfo {
    pub cpu_name: String,
    pub cpu_mhz: u32,
    pub sockets: u32,
    pub cores: u32,
    pub logical_cpus: u32,
    pub virtualization: bool,
    pub l1_bytes: u64,
    pub l2_bytes: u64,
    pub l3_bytes: u64,
    pub npus: Vec<NpuInfo>,
    pub gpus: Vec<GpuInfo>,
    pub disk_models: std::collections::HashMap<char, String>,
    pub mem_speed_mts: u32,
    pub mem_slots_used: u32,
    pub mem_slots_total: u32,
    pub net_desc: String,
    pub net_conn_type: String,
    pub ipv4: String,
    pub ipv6: String,
    pub link_speed_bps: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PerfCounters {
    pub processes: u32,
    pub threads: u32,
    pub handles: u32,
    pub commit_used: u64,
    pub commit_limit: u64,
    pub cached: u64,
    pub paged_pool: u64,
    pub nonpaged_pool: u64,
    pub hw_reserved: u64,
}

/// Live Windows kernel performance counters (Processes, Threads, Handles, Commit, Cache, Pools).
pub fn perf_counters(mem_total: u64) -> PerfCounters {
    let mut pi = PERFORMANCE_INFORMATION { cb: std::mem::size_of::<PERFORMANCE_INFORMATION>() as u32, ..Default::default() };
    let mut out = PerfCounters::default();
    if unsafe { GetPerformanceInfo(&mut pi, pi.cb) }.is_ok() {
        let page = pi.PageSize as u64;
        out.processes = pi.ProcessCount;
        out.threads = pi.ThreadCount;
        out.handles = pi.HandleCount;
        out.commit_used = pi.CommitTotal as u64 * page;
        out.commit_limit = pi.CommitLimit as u64 * page;
        out.cached = pi.SystemCache as u64 * page;
        out.paged_pool = pi.KernelPaged as u64 * page;
        out.nonpaged_pool = pi.KernelNonpaged as u64 * page;
    }
    let mut phys_kb = 0u64;
    if unsafe { GetPhysicallyInstalledSystemMemory(&mut phys_kb) }.is_ok() {
        out.hw_reserved = (phys_kb * 1024).saturating_sub(mem_total);
    }
    out
}

fn cpu_topology() -> (u32, u32, u64, u64, u64) {
    let (mut sockets, mut cores, mut l1, mut l2, mut l3) = (0u32, 0u32, 0u64, 0u64, 0u64);
    let mut len = 0u32;
    let _ = unsafe { GetLogicalProcessorInformationEx(RelationAll, None, &mut len) };
    if len == 0 {
        return (1, 1, 0, 0, 0);
    }
    let mut buf = vec![0u8; len as usize];
    if unsafe { GetLogicalProcessorInformationEx(RelationAll, Some(buf.as_mut_ptr().cast()), &mut len) }.is_err() {
        return (1, 1, 0, 0, 0);
    }
    let mut off = 0usize;
    while off + std::mem::size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX>() <= len as usize {
        let info = unsafe { &*(buf.as_ptr().add(off) as *const SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX) };
        match info.Relationship {
            r if r == RelationProcessorPackage => sockets += 1,
            r if r == RelationProcessorCore => cores += 1,
            r if r == RelationCache => {
                let c = unsafe { info.Anonymous.Cache };
                match c.Level {
                    1 => l1 += c.CacheSize as u64,
                    2 => l2 += c.CacheSize as u64,
                    3 => l3 += c.CacheSize as u64,
                    _ => {}
                }
            }
            _ => {}
        }
        if info.Size == 0 {
            break;
        }
        off += info.Size as usize;
    }
    (sockets.max(1), cores.max(1), l1, l2, l3)
}

fn pci_locations() -> std::collections::HashMap<String, String> {
    use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
    let mut map = std::collections::HashMap::new();
    let pci = r"SYSTEM\CurrentControlSet\Enum\PCI";
    for dev in crate::util::reg_keys(HKEY_LOCAL_MACHINE, pci) {
        let dev_path = format!("{pci}\\{dev}");
        for inst in crate::util::reg_keys(HKEY_LOCAL_MACHINE, &dev_path) {
            let inst_path = format!("{dev_path}\\{inst}");
            let Some(drv) = crate::util::reg_text(HKEY_LOCAL_MACHINE, &inst_path, "Driver") else { continue };
            if !drv.starts_with("{4d36e968") && !drv.starts_with("{f01a9d53") {
                continue;
            }
            if let Some(loc) = crate::util::reg_text(HKEY_LOCAL_MACHINE, &inst_path, "LocationInformation") {
                if let Some(nums) = loc.rsplit(';').next() {
                    let parts: Vec<&str> = nums.trim_matches(|c| c == '(' || c == ')').split(',').collect();
                    if parts.len() == 3 {
                        map.insert(drv.to_ascii_lowercase(), format!("PCI bus {}, device {}, function {}", parts[0], parts[1], parts[2]));
                    }
                }
            }
        }
    }
    map
}

fn scan_npus(locs: &std::collections::HashMap<String, String>) -> Vec<NpuInfo> {
    use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
    let guid = "{f01a9d53-3ff6-48d2-9f97-c8a7004be10c}";
    let base = format!(r"SYSTEM\CurrentControlSet\Control\Class\{guid}");
    let mut npus = Vec::new();
    for sub in crate::util::reg_keys(HKEY_LOCAL_MACHINE, &base) {
        let path = format!("{base}\\{sub}");
        if let Some(name) = crate::util::reg_text(HKEY_LOCAL_MACHINE, &path, "DriverDesc").filter(|s| !s.trim().is_empty()) {
            let key = format!("{guid}\\{sub}").to_ascii_lowercase();
            npus.push(NpuInfo {
                name: name.trim().to_string(),
                driver_version: crate::util::reg_text(HKEY_LOCAL_MACHINE, &path, "DriverVersion").unwrap_or_default(),
                driver_date: crate::util::reg_text(HKEY_LOCAL_MACHINE, &path, "DriverDate").unwrap_or_default(),
                location: locs.get(&key).cloned().unwrap_or_default(),
            });
        }
    }
    npus
}

fn net_ips() -> (String, String, String, String, u64) {
    use std::net::Ipv4Addr;
    let mut desc = String::new();
    let mut conn_type = String::from("Ethernet");
    let mut v4 = String::new();
    let mut link_bps = 0u64;
    let mut idx = 0u32;
    if unsafe { GetBestInterface(u32::from_le_bytes([1, 1, 1, 1]), &mut idx) } == 0 {
        let mut table = std::ptr::null_mut();
        if unsafe { GetIfTable2(&mut table) }.is_ok() && !table.is_null() {
            let rows = unsafe { std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize) };
            if let Some(r) = rows.iter().find(|r| r.InterfaceIndex == idx) {
                desc = crate::util::text(&r.Description);
                conn_type = if r.Type == 71 { "Wi-Fi".into() } else { "Ethernet".into() };
                link_bps = r.TransmitLinkSpeed;
            }
            unsafe { FreeMibTable(table.cast()) };
        }
        let mut sz = 0u32;
        let _ = unsafe { GetIpAddrTable(None, &mut sz, false) };
        if sz > 0 {
            let mut buf = vec![0u32; (sz as usize).div_ceil(4)];
            if unsafe { GetIpAddrTable(Some(buf.as_mut_ptr().cast()), &mut sz, false) } == 0 && sz as usize >= size_of::<u32>() {
                let tbl = unsafe { &*(buf.as_ptr() as *const MIB_IPADDRTABLE) };
                let header = size_of::<u32>();
                let max_rows = (buf.len() * 4).saturating_sub(header) / size_of_val(&tbl.table[0]);
                let n = (tbl.dwNumEntries as usize).min(max_rows);
                let rows = unsafe { std::slice::from_raw_parts(tbl.table.as_ptr(), n) };
                if let Some(r) = rows.iter().find(|r| r.dwIndex == idx && r.dwAddr != 0) {
                    v4 = Ipv4Addr::from(u32::from_be(r.dwAddr)).to_string();
                }
            }
        }
    }
    (desc, conn_type, v4, String::new(), link_bps)
}

fn smbios_memory() -> (u32, u32, u32) {
    let prov = FIRMWARE_TABLE_PROVIDER(0x5253_4D42);
    let mut sz = unsafe { GetSystemFirmwareTable(prov, 0, None) };
    if sz < 8 {
        return (0, 0, 0);
    }
    let mut buf = vec![0u8; sz as usize];
    sz = unsafe { GetSystemFirmwareTable(prov, 0, Some(&mut buf)) };
    if sz < 8 {
        return (0, 0, 0);
    }
    let data = &buf[8..sz as usize];
    let mut off = 0usize;
    let (mut speed, mut used, mut total) = (0u32, 0u32, 0u32);
    while off + 4 <= data.len() {
        let kind = data[off];
        let len = data[off + 1] as usize;
        if len < 4 || off + len > data.len() {
            break;
        }
        if kind == 17 && len >= 23 {
            total += 1;
            let size_mb = u16::from_le_bytes([data[off + 12], data[off + 13]]);
            if size_mb != 0 && size_mb != 0xFFFF {
                used += 1;
                let s = u16::from_le_bytes([data[off + 21], data[off + 22]]) as u32;
                let ext = if len >= 84 { u32::from_le_bytes([data[off + 80], data[off + 81], data[off + 82], data[off + 83]]) } else { 0 };
                speed = speed.max(if ext > 0 { ext } else { s });
            }
        }
        off += len;
        while off + 1 < data.len() && !(data[off] == 0 && data[off + 1] == 0) {
            off += 1;
        }
        off += 2;
    }
    (speed, used, total)
}

/// Physical disk model name via IOCTL_STORAGE_QUERY_PROPERTY.
pub fn disk_model(letter: char) -> String {
    let path = HSTRING::from(format!("\\\\.\\{letter}:"));
    let Ok(h) = (unsafe { CreateFileW(&path, 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None) }) else {
        return String::new();
    };
    let q = STORAGE_PROPERTY_QUERY { PropertyId: StorageDeviceProperty, QueryType: PropertyStandardQuery, ..Default::default() };
    let mut out = [0u8; 512];
    let mut ret = 0u32;
    let ok = unsafe {
        DeviceIoControl(h, IOCTL_STORAGE_QUERY_PROPERTY, Some(&q as *const _ as _), size_of::<STORAGE_PROPERTY_QUERY>() as u32, Some(out.as_mut_ptr().cast()), out.len() as u32, Some(&mut ret), None)
    }
    .is_ok();
    unsafe {
        let _ = CloseHandle(h);
    }
    if !ok || ret < size_of::<STORAGE_DEVICE_DESCRIPTOR>() as u32 {
        return String::new();
    }
    let d = unsafe { &*(out.as_ptr() as *const STORAGE_DEVICE_DESCRIPTOR) };
    let cstr = |off: u32| -> String {
        let o = off as usize;
        if o == 0 || o >= ret as usize {
            return String::new();
        }
        let end = out[o..ret as usize].iter().position(|&b| b == 0).unwrap_or(ret as usize - o);
        String::from_utf8_lossy(&out[o..o + end]).trim().to_string()
    };
    let vendor = cstr(d.VendorIdOffset);
    let prod = cstr(d.ProductIdOffset);
    if vendor.is_empty() {
        prod
    } else if prod.is_empty() {
        vendor
    } else {
        format!("{vendor} {prod}")
    }
}

fn scan_gpus(locs: &std::collections::HashMap<String, String>) -> Vec<GpuInfo> {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE};
    use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
    let guid = "{4d36e968-e325-11ce-bfc1-08002be10318}";
    let drv_base = format!(r"SYSTEM\CurrentControlSet\Control\Class\{guid}");
    let mut drivers: Vec<(String, String, String, String)> = Vec::new();
    for sub in crate::util::reg_keys(HKEY_LOCAL_MACHINE, &drv_base) {
        let path = format!("{drv_base}\\{sub}");
        if let Some(desc) = crate::util::reg_text(HKEY_LOCAL_MACHINE, &path, "DriverDesc").filter(|s| !s.trim().is_empty()) {
            let ver = crate::util::reg_text(HKEY_LOCAL_MACHINE, &path, "DriverVersion").unwrap_or_default();
            let date = crate::util::reg_text(HKEY_LOCAL_MACHINE, &path, "DriverDate").unwrap_or_default();
            let loc = locs.get(&format!("{guid}\\{sub}").to_ascii_lowercase()).cloned().unwrap_or_default();
            drivers.push((desc.trim().to_string(), ver, date, loc));
        }
    }
    let mut gpus: Vec<GpuInfo> = Vec::new();
    if let Ok(factory) = unsafe { CreateDXGIFactory1::<IDXGIFactory1>() } {
        let mut i = 0u32;
        while let Ok(adapter) = unsafe { factory.EnumAdapters1(i) } {
            i += 1;
            let Ok(desc) = (unsafe { adapter.GetDesc1() }) else { continue };
            if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
                continue;
            }
            let name = crate::util::text(&desc.Description);
            let lower = name.to_ascii_lowercase();
            let is_virtual = lower.contains("microsoft basic")
                || lower.contains("virtual")
                || lower.contains("parsec")
                || lower.contains("usb mobile monitor")
                || lower.contains("idd")
                || lower.contains("mirage")
                || lower.contains("indirect")
                || lower.contains("mumu");
            if name.is_empty() || is_virtual || gpus.iter().any(|g| g.name == name) {
                continue;
            }
            let (driver_version, driver_date, location) = drivers
                .iter()
                .find(|(d, _, _, _)| d.eq_ignore_ascii_case(&name) || lower.contains(&d.to_ascii_lowercase()))
                .map(|(_, v, dt, l)| (v.clone(), dt.clone(), l.clone()))
                .unwrap_or_default();
            gpus.push(GpuInfo { name, dedicated_vram: desc.DedicatedVideoMemory as u64, shared_mem: desc.SharedSystemMemory as u64, driver_version, driver_date, location });
        }
    }
    let is_discrete = |s: &str| {
        let l = s.to_ascii_lowercase();
        l.contains("nvidia") || l.contains("geforce") || l.contains("rtx") || l.contains("gtx") || l.contains("quadro") || l.contains("radeon rx") || l.contains("intel(r) arc")
    };
    gpus.sort_by_key(|g| is_discrete(&g.name));
    gpus
}

#[link(name = "pdh")]
extern "system" {
    fn PdhOpenQueryW(data_source: PCWSTR, user_data: usize, query: *mut isize) -> i32;
    fn PdhCloseQuery(query: isize) -> i32;
    fn PdhAddEnglishCounterW(query: isize, path: PCWSTR, user_data: usize, counter: *mut isize) -> i32;
    fn PdhCollectQueryData(query: isize) -> i32;
    fn PdhGetFormattedCounterArrayW(counter: isize, format: u32, buf_size: *mut u32, item_count: *mut u32, item_buf: *mut u8) -> i32;
}

#[repr(C)]
struct PdhFmtCounterItemW {
    name: PWSTR,
    status: u32,
    val: u64,
}

struct PdhGpu {
    query: isize,
    eng: isize,
    ded: isize,
    shared: isize,
}

impl PdhGpu {
    fn open() -> Option<Self> {
        let (mut query, mut eng, mut ded, mut shared) = (0, 0, 0, 0);
        unsafe {
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 {
                return None;
            }
            let ok = PdhAddEnglishCounterW(query, w!(r"\GPU Engine(*)\Utilization Percentage"), 0, &mut eng) == 0
                && PdhAddEnglishCounterW(query, w!(r"\GPU Adapter Memory(*)\Dedicated Usage"), 0, &mut ded) == 0
                && PdhAddEnglishCounterW(query, w!(r"\GPU Adapter Memory(*)\Shared Usage"), 0, &mut shared) == 0;
            if !ok {
                let _ = PdhCloseQuery(query);
                return None;
            }
            let _ = PdhCollectQueryData(query);
        }
        Some(Self { query, eng, ded, shared })
    }
}

impl Drop for PdhGpu {
    fn drop(&mut self) {
        unsafe {
            let _ = PdhCloseQuery(self.query);
        }
    }
}

fn pdh_read_array(counter: isize, format: u32, mut on_item: impl FnMut(&str, u64)) {
    let (mut sz, mut cnt) = (0u32, 0u32);
    let _ = unsafe { PdhGetFormattedCounterArrayW(counter, format, &mut sz, &mut cnt, std::ptr::null_mut()) };
    if sz == 0 {
        return;
    }
    let mut buf = vec![0u64; (sz as usize).div_ceil(8)];
    if unsafe { PdhGetFormattedCounterArrayW(counter, format, &mut sz, &mut cnt, buf.as_mut_ptr().cast()) } != 0 {
        return;
    }
    let max_items = (buf.len() * 8) / size_of::<PdhFmtCounterItemW>();
    let items = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const PdhFmtCounterItemW, (cnt as usize).min(max_items)) };
    for it in items {
        if it.status == 0 && !it.name.is_null() {
            let name = unsafe { it.name.to_string() }.unwrap_or_default();
            on_item(&name, it.val);
        }
    }
}

fn parse_luid_low(instance: &str) -> Option<u32> {
    let parts: Vec<&str> = instance.split('_').collect();
    let i = parts.iter().position(|&p| p == "luid")?;
    u32::from_str_radix(parts.get(i + 2)?.trim_start_matches("0x"), 16).ok()
}

fn nvml_temp() -> Option<u32> {
    use std::sync::OnceLock;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    type InitFn = unsafe extern "C" fn() -> i32;
    type HandleFn = unsafe extern "C" fn(u32, *mut *mut core::ffi::c_void) -> i32;
    type TempFn = unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut u32) -> i32;
    static NVML: OnceLock<Option<(HandleFn, TempFn)>> = OnceLock::new();
    let fns = NVML
        .get_or_init(|| unsafe {
            let lib = LoadLibraryW(w!("nvml.dll")).ok()?;
            let init: InitFn = std::mem::transmute(GetProcAddress(lib, s!("nvmlInit_v2"))?);
            if init() != 0 {
                return None;
            }
            let handle: HandleFn = std::mem::transmute(GetProcAddress(lib, s!("nvmlDeviceGetHandleByIndex_v2"))?);
            let temp: TempFn = std::mem::transmute(GetProcAddress(lib, s!("nvmlDeviceGetTemperature"))?);
            Some((handle, temp))
        })
        .as_ref()?;
    let mut dev = std::ptr::null_mut();
    let mut t = 0u32;
    unsafe {
        if (fns.0)(0, &mut dev) == 0 && (fns.1)(dev, 0, &mut t) == 0 {
            Some(t)
        } else {
            None
        }
    }
}

fn sample_gpus(pdh_slot: &mut Option<PdhGpu>) -> Vec<GpuLive> {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE};
    let mut out = Vec::new();
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else { return out };
    if pdh_slot.is_none() {
        *pdh_slot = PdhGpu::open();
    }
    let mut eng_by_luid: std::collections::HashMap<u32, [f32; 5]> = std::collections::HashMap::new();
    let mut mem_by_luid: std::collections::HashMap<u32, (u64, u64)> = std::collections::HashMap::new();
    if let Some(pdh) = pdh_slot.as_ref() {
        if unsafe { PdhCollectQueryData(pdh.query) } == 0 {
            const PDH_FMT_DOUBLE: u32 = 0x0000_0200;
            const PDH_FMT_LARGE: u32 = 0x0000_0400;
            pdh_read_array(pdh.eng, PDH_FMT_DOUBLE, |name, bits| {
                let pct = f64::from_bits(bits) as f32;
                if pct <= 0.0 {
                    return;
                }
                let Some(luid) = parse_luid_low(name) else { return };
                let Some(et) = name.split("engtype_").nth(1) else { return };
                let slot = eng_by_luid.entry(luid).or_default();
                let idx = match et {
                    "3D" => 0,
                    "Copy" => 1,
                    "VideoDecode" => 2,
                    "VideoEncode" => 3,
                    "VideoProcessing" => 4,
                    _ => return,
                };
                slot[idx] = (slot[idx] + pct / 100.0).clamp(0.0, 1.0);
            });
            pdh_read_array(pdh.ded, PDH_FMT_LARGE, |name, val| {
                if let Some(luid) = parse_luid_low(name) {
                    mem_by_luid.entry(luid).or_default().0 = val;
                }
            });
            pdh_read_array(pdh.shared, PDH_FMT_LARGE, |name, val| {
                if let Some(luid) = parse_luid_low(name) {
                    mem_by_luid.entry(luid).or_default().1 = val;
                }
            });
        }
    }
    let nv_temp = nvml_temp();
    let mut i = 0u32;
    while let Ok(adapter) = unsafe { factory.EnumAdapters1(i) } {
        i += 1;
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else { continue };
        if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
            continue;
        }
        let name = crate::util::text(&desc.Description);
        if name.is_empty() || out.iter().any(|g: &GpuLive| g.name == name) {
            continue;
        }
        let luid = desc.AdapterLuid.LowPart;
        let [eng_3d, eng_copy, eng_decode, eng_encode, eng_vproc] = eng_by_luid.get(&luid).copied().unwrap_or_default();
        let (dedicated_used, shared_used) = mem_by_luid.get(&luid).copied().unwrap_or_default();
        let util = eng_3d.max(eng_copy).max(eng_decode).max(eng_encode).max(eng_vproc);
        let temp_c = if name.to_ascii_lowercase().contains("nvidia") { nv_temp } else { None };
        out.push(GpuLive { name, util, eng_3d, eng_copy, eng_decode, eng_encode, eng_vproc, temp_c, dedicated_used, shared_used });
    }
    out
}

/// Hardware CPU, Cache, NPU, GPU (integrated first, discrete last), Disk models, and Network info from Windows.
pub fn system_info() -> SystemInfo {
    use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
    let cpu_name = crate::util::reg_text(HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString").unwrap_or_default().trim().to_string();
    let cpu_mhz = crate::util::reg_u32(HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "~MHz").unwrap_or(0);
    let (sockets, cores, l1_bytes, l2_bytes, l3_bytes) = cpu_topology();
    let logical_cpus = std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(cores);
    let virtualization = unsafe { IsProcessorFeaturePresent(PF_VIRT_FIRMWARE_ENABLED) }.as_bool() || unsafe { IsProcessorFeaturePresent(PF_SECOND_LEVEL_ADDRESS_TRANSLATION) }.as_bool();
    let locs = pci_locations();
    let npus = scan_npus(&locs);
    let gpus = scan_gpus(&locs);
    let mut disk_models = std::collections::HashMap::new();
    for d in disks() {
        let m = disk_model(d.letter);
        if !m.is_empty() {
            disk_models.insert(d.letter, m);
        }
    }
    let (mem_speed_mts, mem_slots_used, mem_slots_total) = smbios_memory();
    let (net_desc, net_conn_type, ipv4, ipv6, link_speed_bps) = net_ips();
    SystemInfo {
        cpu_name,
        cpu_mhz,
        sockets,
        cores,
        logical_cpus,
        virtualization,
        l1_bytes,
        l2_bytes,
        l3_bytes,
        npus,
        gpus,
        disk_models,
        mem_speed_mts,
        mem_slots_used,
        mem_slots_total,
        net_desc,
        net_conn_type,
        ipv4,
        ipv6,
        link_speed_bps,
    }
}

/// System uptime in seconds.
pub fn uptime_secs() -> u64 {
    unsafe { GetTickCount64() / 1000 }
}

/// Enable or disable a Run startup entry in Windows StartupApproved.
pub fn set_startup_enabled(name: &str, enabled: bool) -> bool {
    use windows::Win32::System::Registry::{RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_BINARY, REG_OPTION_NON_VOLATILE};
    let mut h = HKEY::default();
    let ok = unsafe {
        RegCreateKeyExW(HKEY_CURRENT_USER, w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"), None, None, REG_OPTION_NON_VOLATILE, KEY_SET_VALUE, None, &mut h, None)
    }
    .is_ok();
    if !ok {
        return false;
    }
    let wname: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let data: [u8; 12] = [if enabled { 0x02 } else { 0x03 }, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let res = unsafe { RegSetValueExW(h, PCWSTR(wname.as_ptr()), None, REG_BINARY, Some(&data)) }.is_ok();
    unsafe {
        let _ = RegCloseKey(h);
    }
    res
}

/// Start, stop, or restart a Windows service via sc.exe.
pub fn service_control(name: &str, action: &str) -> bool {
    use std::os::windows::process::CommandExt;
    let run = |cmd: &str| std::process::Command::new("sc.exe").args([cmd, name]).creation_flags(CREATE_NO_WINDOW.0).output().is_ok_and(|o| o.status.success());
    match action {
        "start" => run("start"),
        "stop" => run("stop"),
        "restart" => {
            let _ = run("stop");
            std::thread::sleep(std::time::Duration::from_millis(400));
            run("start")
        }
        _ => false,
    }
}

/// Open the native Windows Run dialog ("Run new task").
pub fn run_new_task() {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("rundll32.exe").args(["shell32.dll,#61"]).creation_flags(CREATE_NO_WINDOW.0).spawn();
}

pub fn adapters() -> Vec<(u32, String)> {
    unsafe {
        let mut table = std::ptr::null_mut();
        if GetIfTable2(&mut table).is_err() || table.is_null() {
            return vec![];
        }
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
        let mut out: Vec<_> = rows.iter().filter(|r| r.Type != 24 && r.Type != 131).map(|r| (r.InterfaceIndex, crate::util::text(&r.Alias))).filter(|(_, s)| !s.is_empty()).collect();
        FreeMibTable(table.cast());
        out.sort_unstable_by(|a, b| a.1.cmp(&b.1));
        out
    }
}

fn traffic(mut i: u32) -> Option<(u32, u64, u64)> {
    unsafe {
        if i == 0 && GetBestInterface(u32::from_le_bytes([1, 1, 1, 1]), &mut i) != 0 {
            return None;
        }
        let mut row = MIB_IF_ROW2 { InterfaceIndex: i, ..Default::default() };
        if GetIfEntry2(&mut row).is_err() {
            return None;
        }
        Some((i, row.InOctets, row.OutOctets))
    }
}

/// The part of the time between two readings of (idle time, clock) that was not idle.
fn busy(was: (i64, i64), now: (i64, i64)) -> f32 {
    let (idle, time) = (now.0 - was.0, now.1 - was.1);
    if time <= 0 {
        return 0.0;
    }
    (1.0 - idle as f64 / time as f64).clamp(0.0, 1.0) as f32
}
/// Ask a drive something that needs no rights and does not wake it up.
fn ask<T: Default>(path: &str, code: u32) -> Option<T> {
    unsafe {
        let h = CreateFileW(&HSTRING::from(path), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, Default::default(), None).ok()?;
        let (mut out, mut n) = (T::default(), 0u32);
        let done = DeviceIoControl(h, code, None, 0, Some(&mut out as *mut T as _), size_of::<T>() as u32, Some(&mut n), None);
        let _ = CloseHandle(h);
        done.ok().map(|_| out)
    }
}
/// The number of the drive a letter is on. A volume over several drives has none.
fn drive(letter: char) -> Option<u32> {
    ask::<STORAGE_DEVICE_NUMBER>(&format!(r"\\.\{letter}:"), IOCTL_STORAGE_GET_DEVICE_NUMBER).map(|d| d.DeviceNumber)
}
fn drive_perf(n: u32) -> Option<(i64, i64, i64, i64, i64, i64, u32)> {
    ask::<DISK_PERFORMANCE>(&format!(r"\\.\PhysicalDrive{n}"), IOCTL_DISK_PERFORMANCE)
        .map(|p| (p.IdleTime, p.QueryTime, p.BytesRead, p.BytesWritten, p.ReadTime, p.WriteTime, p.ReadCount + p.WriteCount))
}

/// The letters of the disks that are built in, or behave like it.
pub(crate) fn fixed() -> Vec<char> {
    letters(false)
}
fn letters(removable: bool) -> Vec<char> {
    const FIXED: u32 = 3;
    let mask = unsafe { GetLogicalDrives() };
    let letters = (0..26u32).filter(|i| mask & (1 << i) != 0).map(|i| (b'A' + i as u8) as char);
    letters
        .filter(|l| unsafe {
            let kind = GetDriveTypeW(&HSTRING::from(format!("{l}:\\")));
            kind == FIXED || (removable && kind == 2)
        })
        .collect()
}
pub fn disks() -> Vec<Disk> {
    letters(true)
        .into_iter()
        .filter_map(|letter| unsafe {
            let root = HSTRING::from(format!("{letter}:\\"));
            let (mut free, mut total) = (0u64, 0u64);
            GetDiskFreeSpaceExW(&root, Some(&mut free), Some(&mut total), None).ok()?;
            let mut b = [0u16; 64];
            let _ = GetVolumeInformationW(&root, Some(&mut b), None, None, None, None);
            (total > 0).then(|| Disk { letter, label: crate::util::text(&b), free, total, busy: 0.0, read_bps: 0.0, write_bps: 0.0, resp_ms: 0.0 })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sampler_skips_unselected_sources_and_refreshes_capacity_on_demand() {
        let mut sampler = Sampler::default();
        let mut need = Demand { memory: true, ..Default::default() };
        let (stats, reads) = sampler.measure(0, need, false);
        assert!(stats.mem_total > 0);
        assert_eq!(reads, need);
        assert!(sampler.net.is_none() && sampler.capacity_at.is_none() && sampler.cpu == (0, 0));
        need.capacity = true;
        assert!(sampler.measure(0, need, false).1.capacity);
        for _ in 0..10 {
            assert!(!sampler.measure(0, need, false).1.capacity);
        }
        need.activity = true;
        let (_, reads) = sampler.measure(0, need, false);
        assert!(!reads.capacity && reads.activity);
        assert!(sampler.measure(0, need, true).1.capacity);
        let (empty, read) = sampler.measure(0, Demand::default(), false);
        assert_eq!(empty, Stats::default());
        assert!(!read.active() && sampler.capacity_at.is_none() && sampler.drives.is_empty());
    }

    #[test]
    fn activity_is_the_time_not_idle() {
        assert_eq!(busy((0, 0), (75, 100)), 0.25);
        assert_eq!(busy((50, 100), (50, 200)), 1.0);
        // The two clocks are not read at the very same moment.
        assert_eq!(busy((0, 0), (101, 100)), 0.0);
        assert_eq!(busy((10, 100), (10, 100)), 0.0);
        // After a drive was taken out and another has its number.
        assert_eq!(busy((500, 900), (1, 2)), 0.0);
    }
}
