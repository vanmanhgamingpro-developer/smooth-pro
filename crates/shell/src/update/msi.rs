//! MSI updates use only public GitHub assets. Neither the API nor the local
//! cache is a trust anchor. The helper verifies the package again and holds it
//! open against writes and deletion until Windows Installer returns.
use super::{bytes, exe, memory_file, Answer, Link, Outcome};
use crate::{guard, install};
use smooth_core::i18n::{language, tr};
use smooth_core::release::{read_msi, Memory, Release, Version, LARGEST, SIGNATURE_SIZE};
use smooth_core::store;
use smooth_platform::{util, web};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;
use windows::Win32::Storage::FileSystem::FILE_SHARE_READ;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, DETACHED_PROCESS};

const PUBLIC_KEY: &[u8; 72] = include_bytes!("../../../../installer/update-public-key.bin");
const HELPER: &str = "SmoothPro.Update.exe";

fn folder() -> PathBuf {
    util::data_dir().join("updates")
}

fn installed() -> PathBuf {
    install::home().join("smooth.exe")
}

fn registered() -> bool {
    std::env::var_os("SMOOTH_HOME").is_none()
        && std::env::var_os("SMOOTH_TEST").is_none()
        && installed().is_absolute()
        && util::reg_text(HKEY_CURRENT_USER, r"Software\Smooth Pro", "Version").as_deref() == Some(env!("CARGO_PKG_VERSION"))
}

pub fn can_install() -> bool {
    exe().as_os_str().eq_ignore_ascii_case(installed().as_os_str()) && registered()
}

pub(super) fn latest(json: &str) -> Answer {
    let own = Version::own();
    match read_msi(json, own, language()) {
        Ok(Some(release)) => {
            let cached = release.version > own && checked(&folder().join(release.version.installer()), release.version, Some(&release)).is_some();
            Answer::Newest { release, cached }
        }
        Ok(None) => Answer::Nothing,
        Err(_) => Answer::Invalid,
    }
}

fn signed(version: Version, size: u64, digest: &str, signature: &[u8]) -> bool {
    digest.len() == 64 && util::verify_p256(PUBLIC_KEY, version.manifest(size, digest).as_bytes(), signature)
}

fn lock(path: &Path) -> io::Result<File> {
    File::options().read(true).share_mode(FILE_SHARE_READ.0).open(path)
}

fn checked(path: &Path, version: Version, expected: Option<&Release>) -> Option<File> {
    if path.file_name()? != version.installer().as_str() {
        return None;
    }
    let mut sig = lock(&path.with_extension("msi.sig")).ok()?;
    if sig.metadata().ok()?.len() != SIGNATURE_SIZE as u64 {
        return None;
    }
    let mut signature = [0; SIGNATURE_SIZE];
    sig.read_exact(&mut signature).ok()?;
    let mut package = lock(path).ok()?;
    let size = package.metadata().ok()?.len();
    if !(1..=LARGEST).contains(&size) || expected.is_some_and(|r| r.size != size || r.version != version) {
        return None;
    }
    let mut data = vec![0; size as usize];
    package.read_exact(&mut data).ok()?;
    let digest = util::sha256(&data);
    if expected.is_some_and(|r| r.sum != digest) || !signed(version, size, &digest, &signature) {
        return None;
    }
    Some(package)
}

/// Used by the release job on the same executable that ships inside the MSI.
pub fn verify_package(path: &Path) -> bool {
    checked(path, Version::own(), None).is_some()
}

pub(super) fn fetch(link: &Link, release: &Release, trial: bool, install_now: bool) -> Result<Outcome, String> {
    if !can_install() || release.version <= Version::own() {
        return Err(tr("Open the installed copy of Smooth Pro to update").into());
    }
    let path = folder().join(release.version.installer());
    if checked(&path, release.version, Some(release)).is_none() {
        // Verify the metadata before downloading the much larger installer.
        let signature = web::fetch(&format!("{}.sig", release.url), SIGNATURE_SIZE, |_| {}).map_err(|e| e.message())?;
        if !signed(release.version, release.size, &release.sum, &signature) {
            return Err(tr("Could not verify the update signature").into());
        }
        let data = bytes(link, release)?;
        store::write_atomic(&path, &data).and_then(|_| store::write_atomic(&path.with_extension("msi.sig"), &signature)).map_err(|e| e.to_string())?;
        if checked(&path, release.version, Some(release)).is_none() {
            return Err(tr("Could not verify the update signature").into());
        }
        remove_older(&folder(), release.version);
    }
    if !install_now {
        return Ok(Outcome::Cached);
    }
    prepare(release.version, trial).map(Outcome::Prepared).map_err(|e| format!("{} {e}", tr("Could not start the update")))
}

/// A copy outside INSTALLFOLDER can wait for both the main process and its
/// watchdog without locking the file that Windows Installer needs to replace.
fn prepare(version: Version, trial: bool) -> io::Result<ChildStdin> {
    let helper = folder().join(HELPER);
    let image = fs::read(exe())?;
    store::write_atomic(&helper, &image)?;
    let mut held = lock(&helper)?;
    let mut copy = Vec::with_capacity(image.len());
    Read::by_ref(&mut held).take(image.len() as u64 + 1).read_to_end(&mut copy)?;
    if copy != image {
        return Err(io::Error::other(tr("What arrived is not what was published")));
    }
    let mut child = Command::new(helper)
        .current_dir(folder())
        .args(["--apply-update", &std::process::id().to_string(), &version.to_string()])
        .args(trial.then_some("--try"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0)
        .spawn()?;
    // Do not leave the UI in a downloading state if Windows delays or blocks
    // this process before it can confirm that it holds the verified package.
    let mut stdout = child.stdout.take().unwrap();
    let (send, receive) = mpsc::channel();
    std::thread::Builder::new().name("update-ready".into()).spawn(move || {
        let mut ready = [0; 1];
        let _ = send.send(stdout.read_exact(&mut ready).is_ok() && ready == [1]);
    })?;
    if receive.recv_timeout(Duration::from_secs(30)) != Ok(true) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(io::Error::other(tr("Could not verify the update signature")));
    }
    Ok(child.stdin.take().unwrap())
}

fn installer_command(program: &Path, package: &Path) -> Command {
    let mut command = Command::new(program);
    command.arg("/i").arg(package).args(["/passive", "/norestart"]);
    command
}

fn record(memory: &mut Memory, version: Version, code: Option<i32>) {
    memory.reboot = code == Some(3010);
    memory.failed = if matches!(code, Some(0 | 3010)) { String::new() } else { version.to_string() };
}

/// There is no command-line parameter for an arbitrary installer or command.
/// A live parent must explicitly confirm after saving its settings and timer.
pub fn apply(parent: &str, target: &str, trial: bool) -> bool {
    let Ok(pid) = parent.parse::<u32>() else { return false };
    let Some(version) = Version::parse(target).filter(|v| *v > Version::own()) else { return false };
    if exe() != folder().join(HELPER) || !registered() || !util::process_path(pid).is_some_and(|p| Path::new(&p).as_os_str().eq_ignore_ascii_case(installed().as_os_str())) {
        return false;
    }
    let Some(program) = util::system_installer().filter(|p| p.is_file()) else { return false };
    let package = folder().join(version.installer());
    let Some(held) = checked(&package, version, None) else { return false };
    let mut ack = [0; 1];
    if io::stdout().write_all(&[1]).and_then(|_| io::stdout().flush()).is_err() || io::stdin().read_exact(&mut ack).is_err() || ack != [1] {
        return false;
    }
    if !guard::ended(pid, Duration::from_secs(30)) {
        return false;
    }
    let code = if install::wait_until_free(&installed()).is_ok() && registered() { installer_command(&program, &package).status().ok().and_then(|s| s.code()) } else { None };
    drop(held);
    let mut memory: Memory = store::load(&memory_file());
    record(&mut memory, version, code);
    let _ = store::save(&memory_file(), &memory);
    // Windows Installer owns rollback. Start whichever installed copy survived.
    Command::new(installed()).current_dir(install::home()).args(trial.then_some("--try")).creation_flags(CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0).spawn().is_ok()
}

/// Remove only our own superseded packages. Leave a verified future download for later.
pub(super) fn clean() {
    if !can_install() {
        return;
    }
    let _ = fs::remove_file(folder().join(HELPER));
    let own = Version::own();
    remove_older(&folder(), Version(own.0, own.1, own.2.saturating_add(1)));
}

fn remove_older(dir: &Path, before: Version) {
    let Ok(files) = fs::read_dir(dir) else { return };
    for entry in files.flatten() {
        let filename = entry.file_name();
        let Some(name) = filename.to_str() else { continue };
        let base = name.strip_suffix(".sig").unwrap_or(name);
        let version = base.strip_prefix("Smooth-Pro-").and_then(|s| s.strip_suffix("-x64.msi")).and_then(Version::parse);
        if version.is_some_and(|v| v < before && v.installer() == base) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::release::News;

    #[test]
    fn only_installer_success_and_restart_required_count_as_success() {
        let target = Version(2, 3, 4);
        let mut m = Memory::default();
        for status in [None, Some(1602), Some(1603), Some(1618), Some(1638)] {
            record(&mut m, target, status);
            assert_eq!(m.begin(Version::own()), Some(News::Failed(target.to_string())));
            assert_eq!(m.begin(Version::own()), None);
        }
        record(&mut m, target, Some(0));
        assert_eq!(m.begin(target), Some(News::Updated));
        record(&mut m, target, Some(3010));
        assert_eq!(m.begin(target), Some(News::Restart));
        assert_eq!(m.begin(target), None);
    }

    #[test]
    fn the_system_installer_gets_one_path_and_never_reboots_windows() {
        let program = util::system_installer().unwrap();
        assert!(program.is_absolute() && program.is_file());
        let path = r"C:\Users\Thử nghiệm\Smooth Pro\updates\Smooth-Pro-1.2.0-x64.msi";
        let command = installer_command(&program, Path::new(path));
        assert_eq!(command.get_program(), program.as_os_str());
        assert!(command.get_args().eq(["/i", path, "/passive", "/norestart"]));
    }

    #[test]
    fn staged_files_are_locked_and_a_forged_signature_is_rejected() {
        let dir = std::env::temp_dir().join(format!("smooth-signature-{}", std::process::id()));
        let path = dir.join(Version::own().installer());
        let sig = path.with_extension("msi.sig");
        store::write_atomic(&path, b"test").unwrap();
        store::write_atomic(&sig, &[0; SIGNATURE_SIZE]).unwrap();
        let held = lock(&path).unwrap();
        assert!(fs::write(&path, b"other").is_err());
        assert!(fs::remove_file(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"test");
        assert!(!verify_package(&path));
        drop(held);
        fs::remove_file(sig).unwrap();
        assert!(!verify_package(&path));
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn cache_cleanup_preserves_future_and_unrelated_files() {
        let dir = std::env::temp_dir().join(format!("smooth-cache-{}", std::process::id()));
        let old = Version(1, 1, 1).installer();
        let next = Version(1, 1, 2).installer();
        let files = [&old, &format!("{old}.sig"), &next, &format!("{next}.sig"), "save.msi", "Smooth-Pro-v1.0.1-x64.msi", "extra.sig"];
        for file in files {
            store::write_atomic(&dir.join(file), b"test").unwrap();
        }
        remove_older(&dir, Version(1, 1, 2));
        for (i, file) in files.iter().enumerate() {
            assert_eq!(dir.join(file).exists(), i >= 2);
            if i >= 2 {
                fs::remove_file(dir.join(file)).unwrap();
            }
        }
        fs::remove_dir(dir).unwrap();
    }
}
