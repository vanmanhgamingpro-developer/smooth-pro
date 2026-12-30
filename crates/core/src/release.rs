//! New versions: what GitHub says about the newest one, and what is remembered from one run to the next.
use crate::config::Lang;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

/// Where releases come from.
pub const REPO: &str = "vanmanhgamingpro-developer/smooth-pro";
/// The file of a release that is the program.
const FILE: &str = "smooth.exe";
/// Nothing this program has a reason to be bigger than.
pub const LARGEST: u64 = 64 << 20;
pub const SIGNATURE_SIZE: usize = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);
impl Version {
    /// `0.2.0`, also with a `v` in front. A beta has more after that and is not for everybody, so it is none.
    pub fn parse(s: &str) -> Option<Version> {
        let mut n = s.trim().trim_start_matches('v').split('.').map(|p| p.parse::<u32>().ok().filter(|_| p.bytes().all(|b| b.is_ascii_digit())));
        let v = Version(n.next()??, n.next()??, n.next()??);
        n.next().is_none().then_some(v)
    }
    /// The one that is running.
    pub fn own() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_default()
    }
    pub fn installer(self) -> String {
        format!("Smooth-Pro-{self}-x64.msi")
    }
    /// Matched byte-for-byte by installer/sign-update.ps1, including the final LF.
    pub fn manifest(self, size: u64, digest: &str) -> String {
        format!("Smooth Pro update v1\n{REPO}\nv{self}\n{}\n{size}\n{digest}\n", self.installer())
    }
}
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    Head(String),
    Item(String),
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: Version,
    pub notes: Vec<Note>,
    /// Where the program can be fetched, and the same for somebody who has signed in.
    pub url: String,
    pub api: String,
    pub size: u64,
    /// SHA-256 in small hexadecimal letters.
    pub sum: String,
    pub page: String,
}

/// The answer of `/repos/…/releases/latest`. A release that lacks anything needed to check the file is none.
pub fn read(json: &str) -> Option<Release> {
    let v: Value = serde_json::from_str(json).ok()?;
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    if ["draft", "prerelease"].iter().any(|k| v.get(k).and_then(Value::as_bool).unwrap_or(false)) {
        return None;
    }
    let file = v.get("assets")?.as_array()?.iter().find(|a| text(a, "name") == FILE)?;
    let digest = text(file, "digest").to_lowercase();
    let r = Release {
        version: Version::parse(&text(&v, "tag_name"))?,
        notes: notes(&text(&v, "body")),
        url: text(file, "browser_download_url"),
        api: text(file, "url"),
        size: file.get("size")?.as_u64()?,
        sum: digest.strip_prefix("sha256:")?.into(),
        page: text(&v, "html_url"),
    };
    let ours = r.url.starts_with(&format!("https://github.com/{REPO}/releases/download/"))
        && r.api.starts_with(&format!("https://api.github.com/repos/{REPO}/releases/assets/"))
        && r.page.starts_with(&format!("https://github.com/{REPO}/releases/"));
    let whole = r.sum.len() == 64 && r.sum.bytes().all(|b| b.is_ascii_hexdigit()) && (1..=LARGEST).contains(&r.size);
    (ours && whole).then_some(r)
}

#[derive(Debug, PartialEq)]
pub struct InvalidRelease;

/// New MSI releases must have exactly one complete installer and its detached
/// signature. Older releases predate signing and never qualify for installation.
pub fn read_msi(json: &str, own: Version, lang: Lang) -> Result<Option<Release>, InvalidRelease> {
    let data: Value = serde_json::from_str(json).map_err(|_| InvalidRelease)?;
    if data["draft"].as_bool().ok_or(InvalidRelease)? || data["prerelease"].as_bool().ok_or(InvalidRelease)? {
        return Ok(None);
    }
    let tag = data["tag_name"].as_str().ok_or(InvalidRelease)?;
    let version = Version::parse(tag).filter(|v| tag == format!("v{v}")).ok_or(InvalidRelease)?;
    if version < own {
        return Ok(None);
    }
    let page = format!("https://github.com/{REPO}/releases/tag/{tag}");
    if data["html_url"] != page {
        return Err(InvalidRelease);
    }
    let name = version.installer();
    let url = format!("https://github.com/{REPO}/releases/download/{tag}/{name}");
    let mut release = Release { version, notes: local_notes(data["body"].as_str().unwrap_or_default(), lang), url, api: String::new(), size: 0, sum: String::new(), page };
    if version == own {
        return Ok(Some(release));
    }
    let assets = data["assets"].as_array().ok_or(InvalidRelease)?;
    let asset = |suffix: &str| {
        let filename = format!("{name}{suffix}");
        let mut found = assets.iter().filter(|a| a["name"] == filename);
        let entry = found.next().ok_or(InvalidRelease)?;
        if found.next().is_some() || entry["state"] != "uploaded" || entry["browser_download_url"] != format!("{}{suffix}", release.url) {
            return Err(InvalidRelease);
        }
        Ok(entry)
    };
    let file = asset("")?;
    if asset(".sig")?["size"].as_u64() != Some(SIGNATURE_SIZE as u64) {
        return Err(InvalidRelease);
    }
    release.size = file["size"].as_u64().filter(|n| (1..=LARGEST).contains(n)).ok_or(InvalidRelease)?;
    release.sum = file["digest"].as_str().and_then(|s| s.strip_prefix("sha256:")).filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())).ok_or(InvalidRelease)?.to_ascii_lowercase();
    Ok(Some(release))
}

/// Notes in CHANGELOG.md and manually authored releases use different heading depths.
fn local_notes(md: &str, lang: Lang) -> Vec<Note> {
    let section = |name: &str| {
        let mut lines = md.lines().map(str::trim);
        let heading = lines.find(|l| l.starts_with('#') && l.trim_start_matches('#').trim() == name)?;
        let level = heading.bytes().take_while(|&b| b == b'#').count();
        let content = lines.take_while(|l| !l.starts_with('#') || l.bytes().take_while(|&b| b == b'#').count() > level).filter(|l| !l.contains("/releases/download/")).collect::<Vec<_>>().join("\n");
        (!content.trim().is_empty()).then_some(content)
    };
    let local = match lang {
        Lang::Vi => section("Tiếng Việt"),
        Lang::Pl => section("Polski"),
        _ => None,
    };
    notes(local.or_else(|| section("English")).as_deref().unwrap_or(md))
}

/// The Markdown of a release as plain lines.
fn notes(md: &str) -> Vec<Note> {
    let mut v: Vec<Note> = vec![];
    // Whether the next line still belongs to the last one.
    let mut on = false;
    for l in md.lines().map(str::trim) {
        if l.is_empty() || l.starts_with("<!--") {
            on = false;
        } else if l.starts_with('#') {
            v.push(Note::Head(plain(l.trim_start_matches('#'))));
            on = false;
        } else if let Some(t) = l.strip_prefix("- ").or(l.strip_prefix("* ")) {
            v.push(Note::Item(plain(t)));
            on = true;
        } else if let (true, Some(Note::Item(t) | Note::Text(t))) = (on, v.last_mut()) {
            if t.len() < 1200 {
                t.push(' ');
                t.push_str(&plain(l));
            }
        } else {
            v.push(Note::Text(plain(l)));
            on = true;
        }
        if v.len() >= 60 {
            break;
        }
    }
    v.retain(|n| !matches!(n, Note::Head(t) | Note::Item(t) | Note::Text(t) if t.is_empty()));
    v
}
/// Without the signs that make words bold, and with links reduced to their words.
fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(a) = rest.find('[') {
        let Some((b, c)) = rest[a..].find("](").and_then(|b| Some((a + b, a + b + rest[a + b..].find(')')?))) else { break };
        out += &rest[..a];
        out += &rest[a + 1..b];
        rest = &rest[c + 1..];
    }
    out += rest;
    out.replace("**", "").replace('`', "").trim().chars().take(400).collect()
}

/// Kept in `update.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    /// The version that ran last.
    pub ran: String,
    /// The newest one the user was told about.
    pub told: String,
    /// One that did not start and was taken back.
    pub failed: String,
    /// A deliberate skip hides this version's badge, even after a restart.
    pub skipped: String,
    /// Windows Installer completed and requested a restart of Windows.
    pub reboot: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    Updated,
    Failed(String),
    Restart,
}
impl Memory {
    /// Called once at every start: is there something to say about the version now running?
    pub fn begin(&mut self, own: Version) -> Option<News> {
        let was = Version::parse(&std::mem::replace(&mut self.ran, own.to_string()));
        if Version::parse(&self.skipped).is_some_and(|v| v <= own) {
            self.skipped.clear();
        }
        let reboot = std::mem::take(&mut self.reboot);
        match std::mem::take(&mut self.failed) {
            f if !f.is_empty() => Some(News::Failed(f)),
            _ if reboot => Some(News::Restart),
            _ => was.filter(|w| *w < own).map(|_| News::Updated),
        }
    }
    /// Whether this version is still news. It is only once.
    pub fn tell(&mut self, v: Version) -> bool {
        let new = Version::parse(&self.told).is_none_or(|t| t < v);
        if new {
            self.told = v.to_string();
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(change: impl Fn(&mut Value)) -> Option<Release> {
        let mut v = serde_json::json!({
            "tag_name": "v0.3.0", "draft": false, "prerelease": false, "html_url": "https://github.com/vanmanhgamingpro-developer/smooth-pro/releases/tag/v0.3.0",
            "body": "## New\r\n\r\n- **Updates** from the [program](https://x.y/z) itself,\r\n  with `notes`\r\n* Second\r\n\r\nThanks!\r\n",
            "assets": [{
                "name": "smooth.exe", "size": 3000000, "digest": "sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD",
                "url": "https://api.github.com/repos/vanmanhgamingpro-developer/smooth-pro/releases/assets/1",
                "browser_download_url": "https://github.com/vanmanhgamingpro-developer/smooth-pro/releases/download/v0.3.0/smooth.exe",
            }],
        });
        change(&mut v);
        read(&v.to_string())
    }

    #[test]
    fn versions() {
        let v = |s| Version::parse(s);
        assert_eq!(v("v0.2.10"), Some(Version(0, 2, 10)));
        assert!(v("0.2.10") > v("0.2.9") && v("1.0.0") > v("0.99.99"));
        for bad in ["", "v", "1.2", "1.2.3.4", "0.3.0-beta", "1.+2.3", "1.2.99999999999"] {
            assert_eq!(v(bad), None, "{bad}");
        }
        assert_eq!(Version::own().to_string(), env!("CARGO_PKG_VERSION"));
    }
    #[test]
    fn a_release() {
        let r = answer(|_| {}).unwrap();
        assert_eq!((r.version, r.size), (Version(0, 3, 0), 3_000_000));
        assert!(r.sum.starts_with("ba7816bf"));
        assert_eq!(r.notes, [Note::Head("New".into()), Note::Item("Updates from the program itself, with notes".into()), Note::Item("Second".into()), Note::Text("Thanks!".into())]);
    }
    /// Whatever cannot be checked, or comes from somewhere else, is not offered.
    #[test]
    fn not_a_release() {
        assert_eq!(answer(|v| v["prerelease"] = true.into()), None);
        assert_eq!(answer(|v| v["assets"][0]["name"] = "smooth-arm64.exe".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["digest"] = Value::Null), None);
        assert_eq!(answer(|v| v["assets"][0]["digest"] = "sha256:12".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["size"] = (1u64 << 40).into()), None);
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = "https://github.com/fursonek/smooth-shell/releases/download/v0.3.0/smooth.exe".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = "http://github.com/fursonek/smooth/releases/download/v0.3.0/smooth.exe".into()), None);
        assert_eq!(read(r#"{"message": "Not Found"}"#), None);
    }
    #[test]
    fn told_once() {
        let mut m = Memory::default();
        assert!(m.tell(Version(0, 3, 0)) && !m.tell(Version(0, 3, 0)) && !m.tell(Version(0, 2, 9)) && m.tell(Version(0, 3, 1)));
    }

    const PREVIOUS: Version = Version(1, 1, 0);
    const TARGET: Version = Version(1, 1, 1);

    fn msi() -> Value {
        let file = TARGET.installer();
        let url = format!("https://github.com/{REPO}/releases/download/v{TARGET}/{file}");
        serde_json::json!({
            "tag_name": "v1.1.1", "draft": false, "prerelease": false,
            "html_url": format!("https://github.com/{REPO}/releases/tag/v{TARGET}"),
            "assets": [
                {"name": file, "state": "uploaded", "size": 8100000, "digest": format!("sha256:{}", "AB".repeat(32)), "browser_download_url": url},
                {"name": format!("{file}.sig"), "state": "uploaded", "size": 64, "browser_download_url": format!("{url}.sig")}
            ],
            "body": "### English\n\n- Updated.\n### Tiếng Việt\n\n- Đã **cập nhật**.\n### Credits\nCredits here."
        })
    }

    #[test]
    fn msi_requires_a_complete_newer_stable_release() {
        let mut data = msi();
        let available = read_msi(&data.to_string(), PREVIOUS, Lang::Vi).unwrap().unwrap();
        assert_eq!(available.version, TARGET);
        assert_eq!(available.sum, "ab".repeat(32));
        assert_eq!(available.notes, [Note::Item("Đã cập nhật.".into())]);
        assert_eq!(read_msi(&data.to_string(), TARGET, Lang::Pl).unwrap().unwrap().notes, [Note::Item("Updated.".into())]);
        data["assets"] = Value::Null;
        assert_eq!(read_msi(&data.to_string(), PREVIOUS, Lang::En), Err(InvalidRelease));
        // The latest public release may be older and predate the updater entirely.
        assert_eq!(read_msi(&data.to_string(), Version(2, 0, 0), Lang::En), Ok(None));
        for flag in ["draft", "prerelease"] {
            let mut data = msi();
            data[flag] = true.into();
            assert_eq!(read_msi(&data.to_string(), PREVIOUS, Lang::En), Ok(None));
        }
    }

    #[test]
    fn rejects_ambiguous_or_foreign_installers_and_signatures() {
        for (pointer, value) in [
            ("/tag_name", "vv1.1.1".into()),
            ("/tag_name", "v1.01.1".into()),
            ("/tag_name", "v1.1.1-rc1".into()),
            ("/html_url", "https://github.com/fursonek/smooth/releases/tag/v1.1.1".into()),
            ("/assets/0/size", 0.into()),
            ("/assets/0/size", (LARGEST + 1).into()),
            ("/assets/0/state", "new".into()),
            ("/assets/0/name", "Smooth-Pro-1.1.1-arm64.msi".into()),
            ("/assets/0/digest", Value::Null),
            ("/assets/0/digest", format!("sha256:{}", "g".repeat(64)).into()),
            ("/assets/0/browser_download_url", format!("https://github.com/{REPO}/releases/download/v1.1.0/{}", TARGET.installer()).into()),
            ("/assets/1/browser_download_url", "https://example.com/sig".into()),
            ("/assets/1/name", "update.sig".into()),
            ("/assets/1/size", 63.into()),
            ("/assets/1/state", "new".into()),
        ] {
            let mut data = msi();
            *data.pointer_mut(pointer).unwrap() = value;
            assert_eq!(read_msi(&data.to_string(), PREVIOUS, Lang::En), Err(InvalidRelease), "{pointer}");
        }
        for i in [0, 1] {
            let mut data = msi();
            let duplicate = data["assets"][i].clone();
            data["assets"].as_array_mut().unwrap().push(duplicate);
            assert_eq!(read_msi(&data.to_string(), PREVIOUS, Lang::En), Err(InvalidRelease));
        }
    }

    #[test]
    fn notes_keep_subheadings_and_hide_other_languages_and_download_links() {
        let body = "## English\r\n[Download](https://github.com/example/releases/download/v1/a)\r\n### Fixes\n- app\n## Tiếng Việt\n- mới\n## Installer\n- a";
        assert_eq!(local_notes(body, Lang::En), [Note::Head("Fixes".into()), Note::Item("app".into())]);
        assert_eq!(local_notes(body, Lang::Vi), [Note::Item("mới".into())]);
        assert_eq!(local_notes("- One", Lang::Vi), [Note::Item("One".into())]);
    }

    #[test]
    fn stored_update_choices_survive_an_old_state_file() {
        let mut memory: Memory = serde_json::from_str(r#"{"ran":"1.1.0","told":"1.1.1"}"#).unwrap();
        assert!(!memory.tell(TARGET));
        memory.skipped = TARGET.to_string();
        assert_eq!(memory.begin(PREVIOUS), None);
        assert_eq!(memory.skipped, "1.1.1");
        memory.reboot = true;
        assert_eq!(memory.begin(TARGET), Some(News::Restart));
        assert!(memory.skipped.is_empty());
        assert_eq!(memory.begin(TARGET), None);
    }
    #[test]
    fn after_an_update() {
        let mut m = Memory::default();
        // The very first start is no update.
        assert_eq!(m.begin(Version(0, 2, 0)), None);
        assert_eq!(m.begin(Version(0, 3, 0)), Some(News::Updated));
        assert_eq!(m.begin(Version(0, 3, 0)), None);
        // Back to an old one by hand.
        assert_eq!(m.begin(Version(0, 2, 0)), None);
        m.failed = "0.3.1".into();
        assert_eq!(m.begin(Version(0, 2, 0)), Some(News::Failed("0.3.1".into())));
        assert_eq!(m.begin(Version(0, 2, 0)), None);
    }
}
