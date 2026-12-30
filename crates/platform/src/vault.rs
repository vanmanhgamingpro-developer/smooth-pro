//! What was copied is sealed on the disk, with the key Windows keeps for this user.
use crate::util::data_dir;
use std::io::{Error, ErrorKind, Result};
use std::path::Path;
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::*;

/// In front of everything sealed. Whatever comes without it is read as it is.
const MARK: &[u8] = b"Smooth sealed 1\n";

/// Use the Windows user's key, even for a custom data folder. Never downgrade to plaintext on failure.
pub fn seal(plain: &[u8]) -> Result<Vec<u8>> {
    let sealed = crypt(plain, true).ok_or_else(Error::last_os_error)?;
    Ok([MARK, &sealed].concat())
}

pub fn write(path: &Path, plain: &[u8]) -> Result<()> {
    smooth_core::store::write_atomic(path, &seal(plain)?)
}

/// Only old, unprotected data should be rewritten during startup.
pub fn needs_migration(path: &Path) -> bool {
    use std::io::Read;
    let mut header = [0; MARK.len()];
    std::fs::File::open(path).and_then(|mut f| f.read(&mut header)).is_ok_and(|n| n > 0 && header != MARK)
}
/// An error if it was sealed by another user, or on another computer.
pub fn unseal(b: Vec<u8>) -> Result<Vec<u8>> {
    match b.strip_prefix(MARK) {
        Some(s) => crypt(s, false).ok_or(Error::from(ErrorKind::InvalidData)),
        None => Ok(b),
    }
}
fn crypt(b: &[u8], seal: bool) -> Option<Vec<u8>> {
    unsafe {
        let from = CRYPT_INTEGER_BLOB { cbData: b.len().try_into().ok()?, pbData: b.as_ptr() as _ };
        let mut to = CRYPT_INTEGER_BLOB::default();
        if seal { CryptProtectData(&from, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut to) } else { CryptUnprotectData(&from, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut to) }
            .ok()?;
        let out = std::slice::from_raw_parts(to.pbData, to.cbData as usize).to_vec();
        LocalFree(Some(HLOCAL(to.pbData as _)));
        Some(out)
    }
}

pub fn read(path: impl AsRef<Path>) -> Result<Vec<u8>> {
    unseal(std::fs::read(path)?)
}
/// Only files with the stash layout may be unsealed in place or removed. Early
/// versions used stash/<hash>.png, later versions use stash/<hash>/<name>.png.
pub fn ours(path: &str) -> bool {
    picture_in(&data_dir().join("stash"), Path::new(path))
}
fn picture_in(root: &Path, path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    let Ok(relative) = path.strip_prefix(root) else { return false };
    if !relative.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("png")) {
        return false;
    }
    let hash = match relative.components().count() {
        1 => relative.file_stem(),
        2 => relative.parent().and_then(Path::file_name),
        _ => return false,
    };
    if !hash.and_then(|s| s.to_str()).is_some_and(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit())) {
        return false;
    }
    // Do not follow a junction or a symbolic link to another folder.
    path.ancestors().take(relative.components().count() + 1).all(|p| p.symlink_metadata().is_ok_and(|m| m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0))
}
/// Before another program gets to see a file. One of ours becomes an ordinary picture then, and stays one:
/// nobody knows how long the other program comes back to it.
pub fn lend(path: &str) {
    if ours(path) {
        open_up(Path::new(path));
    }
}
fn open_up(path: &Path) {
    if let Some(plain) = std::fs::read(path).ok().filter(|b| b.starts_with(MARK)).and_then(|b| unseal(b).ok()) {
        let _ = smooth_core::store::write_atomic(path, &plain);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_history_survives_encryption_and_a_second_start() {
        use smooth_core::{stash::Stash, store};
        let path = std::env::temp_dir().join(format!("smooth-history-{}.json", std::process::id()));
        let old = br#"{"items":[{"id":7,"at":3,"pinned":true,"kind":{"Text":"previous clip"}}],"next":7}"#;
        std::fs::write(&path, old).unwrap();
        assert!(needs_migration(&path));
        let first: Stash = store::load_with(&path, unseal);
        assert!(first.get(7).unwrap().pinned);
        write(&path, old).unwrap();
        assert!(!needs_migration(&path));
        assert_eq!(read(&path).unwrap(), old);
        let next: Stash = store::load_with(&path, unseal);
        assert_eq!(next.items, first.items);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn only_generated_picture_paths_belong_to_the_stash() {
        let root = std::env::temp_dir().join(format!("smooth-picture-test-{}", std::process::id()));
        let dir = root.join("0123456789abcdef");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = [root.join("0123456789abcdef.png"), dir.join("Picture.png"), root.join("private.png")];
        for p in &paths {
            std::fs::write(p, b"legacy PNG").unwrap();
            assert_eq!(read(p).unwrap(), b"legacy PNG");
        }
        assert!(picture_in(&root, &paths[0]));
        assert!(picture_in(&root, &paths[1]));
        assert!(!picture_in(&root, &paths[2]));
        assert!(!picture_in(&root, &dir.join("../private.png")));
        for p in paths {
            std::fs::remove_file(p).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    fn only_what_is_sealed_is_opened() {
        let sealed = seal(b"a secret").unwrap();
        assert!(sealed.starts_with(MARK) && !sealed.windows(6).any(|w| w == b"secret"));
        assert_eq!(unseal(sealed.clone()).unwrap(), b"a secret");
        assert_eq!(unseal(b"[]".to_vec()).unwrap(), b"[]");
        assert!(unseal(sealed[..sealed.len() - 4].to_vec()).is_err());
        let file = std::env::temp_dir().join(format!("smooth-vault-{}", std::process::id()));
        std::fs::write(&file, &sealed).unwrap();
        assert_eq!(read(&file).unwrap(), b"a secret");
        open_up(&file);
        assert_eq!(std::fs::read(&file).unwrap(), b"a secret");
        let _ = std::fs::remove_file(file);
    }
}
