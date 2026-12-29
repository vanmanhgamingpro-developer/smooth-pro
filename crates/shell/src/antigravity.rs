//! Optional quota checks through the user's installed Antigravity CLI.
use crate::jobs::{wait, Link, Msg};
use smooth_core::release::Version;
use smooth_core::usage::{self, Plan};
use smooth_platform::util::{data_dir, now, thread};
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Missing,
    Outdated,
    Unavailable,
    NoQuota,
}

/// The last reading is held only in memory. A slow check must not delay local providers.
#[derive(Default)]
pub struct Source {
    pub plan: Option<Plan>,
    pub error: Option<Error>,
    pub busy: bool,
    requested: Option<Instant>,
    generation: u64,
}

impl Source {
    pub fn clear(&mut self) {
        *self = Self { generation: self.generation.wrapping_add(1), ..Self::default() };
    }

    pub fn refresh(&mut self, link: &Link, manual: bool) -> bool {
        if self.busy || !manual && self.requested.is_some_and(|t| t.elapsed() < Duration::from_secs(300)) {
            return false;
        }
        self.busy = true;
        self.requested = Some(Instant::now());
        let (generation, link) = (self.generation, link.clone());
        thread("antigravity", move || link.send(Msg::Antigravity(generation, read())));
        true
    }

    pub fn finish(&mut self, generation: u64, result: Result<Plan, Error>) -> bool {
        if self.generation != generation {
            return false;
        }
        self.busy = false;
        match result {
            Ok(plan) => {
                self.plan = Some(plan);
                self.error = None;
            }
            Err(error) => {
                self.error = Some(error);
                // A brief network failure can reuse a recent reading, but never across a reset.
                let fresh = |p: &Plan| {
                    let t = now();
                    t - p.seen < 900 && p.windows.iter().all(|w| w.resets_at == 0 || w.resets_at > t)
                };
                if error != Error::Unavailable || !self.plan.as_ref().is_some_and(fresh) {
                    self.plan = None;
                }
            }
        }
        true
    }
}

fn executable() -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let bin = std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join(r"agy\bin"));
    std::env::split_paths(&path).chain(bin).filter(|p| p.is_absolute()).map(|p| p.join("agy.exe")).find(|p| p.is_file())
}

fn arguments(version: Version) -> Result<&'static [&'static str], Error> {
    // Only use the slash command on versions known to handle it as a read-only command.
    if version >= Version(1, 5, 22) {
        Ok(&["usage", "--json"])
    } else if version >= Version(1, 4, 8) {
        Ok(&["-p", "/usage", "--output-format", "json", "--print-timeout", "12s"])
    } else {
        Err(Error::Outdated)
    }
}

fn read() -> Result<Plan, Error> {
    let exe = executable().ok_or(Error::Missing)?;
    let version = output(&exe, &["--version"], 5)?;
    let args = arguments(Version::parse(&version).ok_or(Error::Outdated)?)?;
    let text = output(&exe, args, 18)?;
    let report = serde_json::from_str(&text).map_err(|_| Error::Unavailable)?;
    usage::antigravity(&report, now()).ok_or(Error::NoQuota)
}

fn output(exe: &Path, args: &[&str], timeout: u64) -> Result<String, Error> {
    let mut child = Command::new(exe)
        .args(args)
        .current_dir(data_dir())
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| Error::Unavailable)?;
    // Drain while waiting so a report larger than the Windows pipe cannot block the CLI.
    let stdout = child.stdout.take().expect("piped stdout");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(std::io::read_to_string(stdout.take(256 * 1024)));
    });
    match wait(&mut child, Duration::from_secs(timeout)) {
        Some(true) => rx.recv_timeout(Duration::from_secs(1)).ok().and_then(Result::ok).ok_or(Error::Unavailable),
        Some(false) => Err(Error::Unavailable),
        None => {
            let _ = child.kill();
            let _ = child.wait();
            Err(Error::Unavailable)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_supported_cli_versions_get_a_quota_command() {
        assert_eq!(arguments(Version(1, 1, 0)), Err(Error::Outdated));
        assert_eq!(&arguments(Version(1, 4, 8)).unwrap()[..2], ["-p", "/usage"]);
        assert_eq!(arguments(Version(1, 5, 22)).unwrap(), ["usage", "--json"]);
    }

    #[test]
    fn disabling_discards_in_flight_results_and_transient_failures_expire() {
        let mut src = Source::default();
        let plan = Plan { seen: now(), ..Default::default() };
        assert!(src.finish(0, Ok(plan.clone())));
        assert!(src.finish(0, Err(Error::Unavailable)));
        assert!(src.plan.is_some());
        src.plan.as_mut().unwrap().seen -= 901;
        assert!(src.finish(0, Err(Error::Unavailable)));
        assert!(src.plan.is_none());
        src.clear();
        assert!(!src.finish(0, Ok(plan)));
        assert!(src.plan.is_none());
        assert!(src.error.is_none());
    }
}
