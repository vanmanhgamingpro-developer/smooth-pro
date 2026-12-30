//! Installed apps, their icons, and what is pinned to the Windows taskbar.
use crate::image::{self, Pixels};
use crate::util::{reg_bytes, reg_keys, reg_text, reg_u32, take};
use crate::Post;
use smooth_core::removal::{self, Entries, Entry, Remove};
use smooth_core::tasks::Shortcut;
use std::path::{Path, PathBuf};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::DeleteObject;
use windows::Win32::Storage::EnhancedStorage::*;
use windows::Win32::Storage::FileSystem::{FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification, FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME};
use windows::Win32::Storage::Packaging::Appx::{GetStagedPackageOrigin, PackageOrigin, PackageOrigin_Inbox};
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::{
    RegCloseKey, RegNotifyChangeKeyValue, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_NOTIFY, KEY_READ, REG_NOTIFY_CHANGE_LAST_SET, REG_NOTIFY_CHANGE_NAME,
};
use windows::Win32::System::Threading::{CreateEventW, WaitForMultipleObjects, INFINITE};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct App {
    /// The name Windows knows it by, valid under `shell:AppsFolder`; a `steam:` link for games.
    pub id: String,
    pub name: String,
    /// The program behind the shortcut, if there is one.
    pub target: String,
    /// The folder of a package or a game.
    pub place: String,
    pub remove: Remove,
}

fn prop(i: &IShellItem2, k: &PROPERTYKEY) -> String {
    unsafe { i.GetString(k).map(take).unwrap_or_default() }
}

/// Known to Windows by these names, but not to the bindings.
const fn package(pid: u32) -> PROPERTYKEY {
    PROPERTYKEY { fmtid: GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3), pid }
}
const PACKAGE_PLACE: PROPERTYKEY = package(15);
const PACKAGE_NAME: PROPERTYKEY = package(21);

/// Shortcuts that hand something to a common program, such as a prepared command prompt, must
/// not claim every window of that program. The flag says whether the shortcut has arguments.
fn own_targets(v: Vec<(App, bool)>) -> Vec<App> {
    let windows = std::env::var("SystemRoot").unwrap_or_default().to_lowercase();
    let plain: std::collections::HashSet<String> = v.iter().filter(|a| !a.1).map(|a| a.0.target.to_lowercase()).collect();
    v.into_iter()
        .map(|(mut a, args)| {
            let t = a.target.to_lowercase();
            if args && (t.starts_with(&windows) || plain.contains(&t)) {
                a.target.clear();
            }
            a
        })
        .collect()
}

/// The shortcuts on the desktop, the user's own and those for everybody.
fn shortcuts(dir: &Path) -> Vec<PathBuf> {
    let ours = |p: &PathBuf| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk") || e.eq_ignore_ascii_case("url"));
    let mut v: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| f.path()).filter(ours).collect();
    v.sort();
    v
}
fn desktops() -> impl Iterator<Item = PathBuf> {
    [&FOLDERID_Desktop, &FOLDERID_PublicDesktop].into_iter().filter_map(known_dir)
}
/// Many games put a shortcut there and none into the Start menu.
fn on_desktop() -> Vec<(App, bool)> {
    let found = desktops().flat_map(|d| shortcuts(&d)).filter_map(|path| {
        let id = path.to_string_lossy().into_owned();
        let app = App { name: path.file_stem()?.to_string_lossy().into_owned(), ..Default::default() };
        if path.extension()?.eq_ignore_ascii_case("url") {
            return starts_a_game(&crate::util::read(&path)?).then_some((App { id, ..app }, false));
        }
        let i = item(&id).ok()?.cast::<IShellItem2>().ok()?;
        let target = prop(&i, &PKEY_Link_TargetParsingPath);
        // Asking for a file on the network could wake a computer that sleeps.
        let program = target.to_lowercase().ends_with(".exe") && !target.starts_with("\\\\") && Path::new(&target).is_file();
        program.then(|| (App { id, target, ..app }, !prop(&i, &PKEY_Link_Arguments).is_empty()))
    });
    found.collect()
}
/// Launchers have addresses of their own, such as `com.epicgames.launcher://`. The games of Steam come from Steam.
fn starts_a_game(url: &str) -> bool {
    let link = url.lines().find_map(|l| l.trim().strip_prefix("URL=")).unwrap_or_default().to_lowercase();
    link.split_once("://").is_some_and(|(scheme, _)| !matches!(scheme, "" | "http" | "https" | "file" | "ftp" | "steam"))
}
/// Without those that go by the name of a known app, or only start the program of one.
fn new_ones(known: &[(App, bool)], found: Vec<(App, bool)>) -> Vec<(App, bool)> {
    let same = |a: &str, b: &str| !a.is_empty() && a.to_lowercase() == b.to_lowercase();
    let mut out: Vec<(App, bool)> = vec![];
    for (a, args) in found {
        if !known.iter().chain(&out).any(|(k, _)| same(&a.name, &k.name) || !args && same(&a.target, &k.target)) {
            out.push((a, args));
        }
    }
    out
}

/// Everything in the Start menu's app list and the shortcuts on the desktop.
pub fn installed() -> Vec<App> {
    let read = || -> Result<Vec<(App, bool)>> {
        unsafe {
            let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
            let list: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
            let mut out = vec![];
            loop {
                let mut one = [None];
                let mut n = 0;
                if list.Next(&mut one, Some(&mut n)).is_err() || n == 0 {
                    break;
                }
                let Some(i) = one[0].take() else { break };
                let Ok(id) = i.GetDisplayName(SIGDN_PARENTRELATIVEPARSING) else { continue };
                let Ok(name) = i.GetDisplayName(SIGDN_NORMALDISPLAY) else { continue };
                let i = i.cast::<IShellItem2>().ok();
                let get = |k| i.as_ref().map(|i| prop(i, k)).unwrap_or_default();
                let mut a = App { id: take(id), name: take(name), target: get(&PKEY_Link_TargetParsingPath), ..Default::default() };
                if a.id.contains('!') {
                    a.place = get(&PACKAGE_PLACE);
                    a.remove = removable(get(&PACKAGE_NAME));
                }
                out.push((a, !get(&PKEY_Link_Arguments).is_empty()));
            }
            Ok(out)
        }
    };
    let mut apps = read().unwrap_or_default();
    apps.extend(new_ones(&apps, on_desktop()));
    let mut v = own_targets(apps);
    // Manuals and web links next to programs only get in the way.
    v.retain(|a| {
        let t = a.target.to_lowercase();
        !(t.starts_with("http") || a.id.starts_with("http") || [".url", ".chm", ".txt", ".pdf", ".html", ".htm", ".rtf"].iter().any(|e| t.ends_with(e)))
    });
    let entries = Entries::new(entries());
    let windows = std::env::var("SystemRoot").unwrap_or_default().to_lowercase() + "\\";
    for a in v.iter_mut().filter(|a| !a.id.contains('!')) {
        // What only starts a part of Windows can still have been installed.
        let own = a.target.get(1..3) == Some(":\\") && !a.target.to_lowercase().starts_with(&windows);
        a.remove = match (a.id.strip_prefix(STEAM), entries.find(&a.name, if own { &a.target } else { "" })) {
            (Some(n), _) => Remove::Steam(n.into()),
            (_, Some(e)) => Remove::Entry(e.clone()),
            _ if own => Remove::List,
            _ => Remove::No,
        };
    }
    v
}
fn removable(full: String) -> Remove {
    // Windows says no to these, although they come from the Store.
    let needed = ["Microsoft.SecHealthUI_", "Microsoft.DesktopAppInstaller_"].iter().any(|n| full.starts_with(n));
    let mut from = PackageOrigin::default();
    let known = !full.is_empty() && unsafe { GetStagedPackageOrigin(&HSTRING::from(&full), &mut from) }.is_ok();
    if known && !needed && from != PackageOrigin_Inbox {
        Remove::Package(full)
    } else {
        Remove::No
    }
}

const LISTS: [(HKEY, &str); 3] = [
    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
    (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
    (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
];
/// What "Installed apps" in the settings of Windows lists, except packages.
fn entries() -> Vec<Entry> {
    let mut out = vec![];
    for (n, (root, list)) in LISTS.into_iter().enumerate() {
        for k in reg_keys(root, list) {
            let at = format!("{list}\\{k}");
            let text = |v| reg_text(root, &at, v).unwrap_or_default();
            let on = |v| reg_u32(root, &at, v) == Some(1);
            let name = text("DisplayName");
            if name.is_empty() || on("SystemComponent") || on("NoRemove") || !text("ParentKeyName").is_empty() {
                continue;
            }
            let mut command = removal::msi(&text("UninstallString"));
            if command.is_empty() && on("WindowsInstaller") {
                command = format!("MsiExec.exe /X{k}");
            }
            if !command.is_empty() {
                out.push(Entry { key: format!("{n}{k}"), name, place: text("InstallLocation"), icon: text("DisplayIcon"), command });
            }
        }
    }
    out
}
/// Whether an entry is still in the list.
pub fn listed(e: &Entry) -> bool {
    let list = e.key.get(..1).and_then(|n| LISTS.get(n.parse::<usize>().ok()?));
    list.is_some_and(|(root, list)| reg_text(*root, &format!("{list}\\{}", &e.key[1..]), "DisplayName").is_some())
}

/// Start whatever removes an app. `Ok(false)`: somebody has thought better of it.
/// A package is gone when this returns; everything else asks its own questions and takes its time.
pub fn uninstall(r: &Remove) -> std::result::Result<bool, String> {
    let (program, args) = match r {
        Remove::No | Remove::List => return Ok(false),
        Remove::Package(full) => {
            use windows::Management::Deployment::PackageManager;
            let gone = PackageManager::new().and_then(|m| m.RemovePackageAsync(&HSTRING::from(full))).and_then(|o| o.join());
            let error = gone.and_then(|d| Ok((d.ExtendedErrorCode()?, d.ErrorText()?))).map_err(|e| e.message())?;
            return if error.0.is_ok() { Ok(true) } else { Err(Error::from(error.0).message()) };
        }
        Remove::Steam(n) => (format!("steam://uninstall/{n}"), String::new()),
        Remove::Entry(e) => removal::split(&e.command, |p| Path::new(p).is_file()),
    };
    if crate::util::run(&program, &args, false) {
        return Ok(true);
    }
    let e = Error::from_thread();
    if e.code() == ERROR_CANCELLED.to_hresult() {
        Ok(false)
    } else {
        Err(e.message())
    }
}

const STEAM: &str = "steam://rungameid/";
fn steam_libs() -> Vec<PathBuf> {
    use smooth_core::feeds::vdf;
    let Some(root) = reg_text(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath") else { return vec![] };
    let mut libs = vec![PathBuf::from(&root)];
    if let Ok(t) = std::fs::read_to_string(PathBuf::from(&root).join("steamapps/libraryfolders.vdf")) {
        libs.extend(vdf(&t, "path").into_iter().map(|p| PathBuf::from(p.replace("\\\\", "\\"))));
    }
    let mut seen = std::collections::HashSet::new();
    libs.retain(|p| seen.insert(p.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase()));
    libs
}
/// Installed Steam games.
pub fn steam() -> Vec<App> {
    use smooth_core::feeds::vdf;
    let mut out: Vec<App> = vec![];
    for l in steam_libs() {
        for f in std::fs::read_dir(l.join("steamapps")).into_iter().flatten().flatten() {
            let n = f.file_name().to_string_lossy().into_owned();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) {
                continue;
            }
            let Ok(t) = std::fs::read_to_string(f.path()) else { continue };
            if let (Some(id), Some(name)) = (vdf(&t, "appid").first(), vdf(&t, "name").first()) {
                let place = vdf(&t, "installdir").first().map(|d| l.join("steamapps/common").join(d).to_string_lossy().replace('/', "\\")).unwrap_or_default();
                let remove = Remove::Steam(id.to_string());
                let id = format!("{STEAM}{id}");
                if !name.starts_with("Steamworks") && !out.iter().any(|a| a.id == id) {
                    out.push(App { id, name: name.to_string(), place, remove, ..Default::default() });
                }
            }
        }
    }
    out
}

fn item(id: &str) -> Result<IShellItem> {
    unsafe {
        let direct = id.contains(":\\") || id.starts_with("\\\\") || id.starts_with("::");
        let p = if direct { id.to_string() } else { format!("shell:AppsFolder\\{id}") };
        SHCreateItemFromParsingName(&HSTRING::from(p), None)
    }
}

/// Match an existing shortcut using shell properties, without reading any browser data.
pub fn shortcut_profile(path: &str) -> Option<String> {
    if !path.to_ascii_lowercase().ends_with(".lnk") || !Path::new(path).is_file() {
        return None;
    }
    let it: IShellItem2 = item(path).ok()?.cast().ok()?;
    let target = prop(&it, &PKEY_Link_TargetParsingPath);
    let aumid = prop(&it, &PKEY_AppUserModel_ID);
    if target.is_empty() || !prop(&it, &PKEY_Link_Arguments).to_ascii_lowercase().contains("--profile-directory=") {
        return None;
    }
    smooth_core::groups::profile_key(&aumid, &target)
}

/// The icon of an app id or of any file. `px` is the wanted size in pixels.
pub fn icon(id: &str, px: i32) -> Option<Pixels> {
    if let Some(app) = id.strip_prefix(STEAM) {
        return steam_icon(app, px);
    }
    unsafe {
        let it = item(id).ok()?;
        if let Some(p) = drawn(&it, px) {
            return Some(image::trim(p));
        }
        let f: IShellItemImageFactory = it.cast().ok()?;
        let b = f.GetImage(SIZE { cx: px, cy: px }, SIIGBF_ICONONLY).ok()?;
        let p = image::from_hbitmap(b);
        let _ = DeleteObject(b.into());
        p.map(image::trim)
    }
}
/// The icon straight from the file it is in. The usual way leaves every icon it has touched in a
/// list of the shell's, at 256×256 and for as long as the process lives: 48 MB for all apps here.
fn drawn(it: &IShellItem, px: i32) -> Option<Pixels> {
    unsafe {
        let x: IExtractIconW = it.BindToHandler(None, &BHID_SFUIObject).ok()?;
        let (mut path, mut index, mut flags) = ([0u16; 1024], 0, 0);
        x.GetIconLocation(GIL_FORSHELL, &mut path, &mut index, &mut flags).ok()?;
        let mut h = HICON::default();
        if flags & GIL_NOTFILENAME == 0 {
            SHDefExtractIconW(PCWSTR(path.as_ptr()), index, 0, Some(&mut h), None, px as u32).ok().ok()?;
        } else {
            x.Extract(PCWSTR(path.as_ptr()), index as u32, Some(&mut h), None, px as u32).ok()?;
        }
        let p = image::from_hicon(h);
        let _ = DestroyIcon(h);
        p
    }
}
/// A small preview of a file: the picture itself, a page, a video frame, or else its icon.
pub fn preview(path: &str, px: i32) -> Option<Pixels> {
    unsafe {
        let f: IShellItemImageFactory = item(path).ok()?.cast().ok()?;
        let b = f.GetImage(SIZE { cx: px, cy: px }, SIIGBF_RESIZETOFIT).ok()?;
        let p = image::from_hbitmap(b);
        let _ = DeleteObject(b.into());
        p
    }
}
/// Open a picture where it can be drawn on: in the Snipping Tool, or in whatever edits pictures here.
pub fn draw_on(path: &str) -> bool {
    unsafe {
        let snip = || -> Result<u32> {
            let m: IApplicationActivationManager = CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_ALL)?;
            let one: IShellItemArray = SHCreateShellItemArrayFromShellItem(&item(path)?)?;
            m.ActivateForFile(w!("Microsoft.ScreenSketch_8wekyb3d8bbwe!App"), &one, w!("open"))
        };
        snip().is_ok() || crate::util::edit(path)
    }
}
/// What a program that sends notifications calls itself; empty if nobody knows.
pub fn sender_name(id: &str) -> String {
    let key = format!(r"Software\Classes\AppUserModelId\{id}");
    let own = [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].into_iter().find_map(|root| reg_text(root, &key, "DisplayName"));
    own.filter(|n| !n.is_empty() && !n.starts_with("ms-resource:") && !n.starts_with('@')).or_else(|| unsafe { item(id).ok()?.GetDisplayName(SIGDN_NORMALDISPLAY).ok().map(take) }).unwrap_or_default()
}
/// Only use the notification activator registered by this particular sender.
pub fn listener(id: &str) -> Option<GUID> {
    if id.is_empty() || id.contains(['\\', '/', '\0']) {
        return None;
    }
    let key = format!(r"Software\Classes\AppUserModelId\{id}");
    if let Some(c) = [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].into_iter().find_map(|root| class(&reg_text(root, &key, "CustomActivator")?)) {
        return Some(c);
    }
    if let Some((_, app)) = id.split_once('!') {
        let place = prop(&item(id).ok()?.cast().ok()?, &PACKAGE_PLACE);
        if place.is_empty() {
            return None;
        }
        return class(&smooth_core::toast::listener(&crate::util::read(Path::new(&place).join("AppxManifest.xml"))?, app)?);
    }
    fn find(at: &Path, id: &str, depth: u32) -> Option<GUID> {
        let (folders, files): (Vec<_>, Vec<_>) = std::fs::read_dir(at).ok()?.flatten().map(|f| f.path()).partition(|p| p.is_dir());
        let own = files.iter().filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk"))).find_map(|p| {
            // Windows takes its time with each. Most of them do not even have the name in them.
            let name: Vec<u8> = id.encode_utf16().flat_map(u16::to_le_bytes).collect();
            std::fs::read(p).ok()?.windows(name.len()).any(|b| b == name).then_some(())?;
            let i: IShellItem2 = item(&p.to_string_lossy()).ok()?.cast().ok()?;
            unsafe { i.GetCLSID(&PKEY_AppUserModel_ToastActivatorCLSID) }.ok().filter(|_| prop(&i, &PKEY_AppUserModel_ID) == id)
        });
        own.or_else(|| folders.iter().filter(|_| depth < 5).find_map(|f| find(f, id, depth + 1)))
    }
    [&FOLDERID_Programs, &FOLDERID_CommonPrograms].into_iter().filter_map(known_dir).find_map(|d| find(&d, id, 0))
}
/// Written with or without the braces around it.
fn class(s: &str) -> Option<GUID> {
    let digits: String = s.trim().trim_start_matches('{').trim_end_matches('}').split('-').collect();
    (digits.len() == 32).then(|| u128::from_str_radix(&digits, 16).ok()).flatten().map(GUID::from_u128)
}
/// The picture a program registered for its notifications, when it is no app Windows knows.
pub fn sender_icon(id: &str) -> Option<Pixels> {
    let key = format!(r"Software\Classes\AppUserModelId\{id}");
    let path = [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].into_iter().find_map(|root| reg_text(root, &key, "IconUri"))?;
    image::load(&path, 128).ok()
}
fn steam_icon(app: &str, px: i32) -> Option<Pixels> {
    let root = PathBuf::from(reg_text(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath")?);
    let dir = root.join("appcache/librarycache").join(app);
    // Newer Steam keeps the square icon under a hashed name.
    let hashed = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|f| f.path()).find(|p| p.extension().is_some_and(|e| e == "jpg") && p.file_stem().is_some_and(|s| s.len() == 40));
    let old = root.join(format!("appcache/librarycache/{app}_icon.jpg"));
    let file = hashed.or(old.exists().then_some(old));
    match file {
        Some(f) => image::load(&f.to_string_lossy(), px as u32).ok(),
        None => icon(&root.join("steam.exe").to_string_lossy().replace('/', "\\"), px),
    }
}

pub fn launch(id: &str, admin: bool) -> bool {
    if id.starts_with("steam:") {
        return crate::util::open(id);
    }
    let direct = id.contains(":\\");
    if admin && !direct {
        // Only a real program can be started as administrator.
        let target = item(id).ok().and_then(|i| i.cast::<IShellItem2>().ok()).map(|i| prop(&i, &PKEY_Link_TargetParsingPath)).unwrap_or_default();
        if !target.is_empty() {
            return crate::util::run(&target, "", true);
        }
        return crate::util::run(&format!("shell:AppsFolder\\{id}"), "", true);
    }
    crate::util::run(&if direct { id.to_string() } else { format!("shell:AppsFolder\\{id}") }, "", admin)
}

/// What is pinned to the Windows taskbar, in its order.
pub fn taskbar_pins() -> Vec<Shortcut> {
    let blob = reg_bytes(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Taskband", "Favorites").unwrap_or_default();
    let mut out: Vec<Shortcut> = vec![];
    let mut at = 0;
    // Records of: one byte, a length, an item id list. 0xFF ends them.
    while at + 5 <= blob.len() && blob[at] != 0xFF {
        let n = u32::from_le_bytes(blob[at + 1..at + 5].try_into().unwrap()) as usize;
        let Some(list) = blob.get(at + 5..at + 5 + n) else { break };
        if let Some(p) = pin(list) {
            if !out.iter().any(|o| o.id == p.id) {
                out.push(p);
            }
        }
        at += 5 + n;
    }
    out
}
fn pin(list: &[u8]) -> Option<Shortcut> {
    use windows::Win32::UI::Shell::Common::ITEMIDLIST;
    // Check the chain of lengths before letting the shell walk it.
    let mut at = 0;
    loop {
        let n = u16::from_le_bytes(list.get(at..at + 2)?.try_into().ok()?) as usize;
        if n == 0 {
            break;
        }
        if n < 2 {
            return None;
        }
        at += n;
    }
    unsafe {
        let i: IShellItem2 = SHCreateItemFromIDList(list.as_ptr() as *const ITEMIDLIST).ok()?;
        let target = prop(&i, &PKEY_Link_TargetParsingPath);
        let mut id = prop(&i, &PKEY_AppUserModel_ID);
        if id.is_empty() {
            id = target.clone();
        }
        let file = i.GetDisplayName(SIGDN_FILESYSPATH).map(take).unwrap_or_default();
        if id.is_empty() {
            id = file.clone();
        }
        let plain = prop(&i, &PKEY_Link_Arguments).is_empty();
        (!id.is_empty()).then_some(Shortcut { id, program: if plain { target } else { String::new() }, file })
    }
}

/// Recently used documents, newest first: name and full path.
pub fn recent(max: usize) -> Vec<(String, String)> {
    let Some(dir) = std::env::var_os("APPDATA") else { return vec![] };
    let dir = PathBuf::from(dir).join(r"Microsoft\Windows\Recent");
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|f| f.path().extension().is_some_and(|e| e == "lnk"))
        .filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path())))
        .collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut out: Vec<(String, String)> = vec![];
    for (_, p) in v.into_iter().take(max * 4) {
        if let Some(t) = link_target(&p.to_string_lossy()) {
            let path = Path::new(&t);
            // Do not wake a sleeping network share just to list it.
            if !t.starts_with("\\\\") && path.is_file() && !out.iter().any(|o| o.1 == t) {
                out.push((path.file_name().unwrap_or_default().to_string_lossy().into_owned(), t));
            }
        }
        if out.len() == max {
            break;
        }
    }
    out
}

/// Remove the Windows Recent shortcut(s) pointing to `target`, without touching the target file itself.
pub fn remove_recent(target: &str) {
    let Some(dir) = std::env::var_os("APPDATA") else { return };
    let dir = PathBuf::from(dir).join(r"Microsoft\Windows\Recent");
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = f.path();
        if p.extension().is_some_and(|e| e == "lnk") && link_target(&p.to_string_lossy()).is_some_and(|t| t.eq_ignore_ascii_case(target)) {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// Clear Windows Recent file shortcuts, without touching the target files themselves.
pub fn clear_recent() {
    let Some(dir) = std::env::var_os("APPDATA") else { return };
    let dir = PathBuf::from(dir).join(r"Microsoft\Windows\Recent");
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = f.path();
        if p.extension().is_some_and(|e| e == "lnk") && link_target(&p.to_string_lossy()).is_some_and(|t| !t.starts_with("\\\\") && Path::new(&t).is_file()) {
            let _ = std::fs::remove_file(p);
        }
    }
}

fn link_target(lnk: &str) -> Option<String> {
    unsafe {
        let i: IShellItem2 = SHCreateItemFromParsingName(&HSTRING::from(lnk), None).ok()?;
        Some(prop(&i, &PKEY_Link_TargetParsingPath)).filter(|t| !t.is_empty())
    }
}

/// Read a shortcut without resolving it, following it or launching its target.
pub fn link_command(at: &Path) -> Result<(PathBuf, String, u32)> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.cast::<IPersistFile>()?.Load(&HSTRING::from(at.as_os_str()), STGM_READ)?;
        let mut path = [0u16; 1024];
        let mut args = [0u16; 1024];
        let mut cached = windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW::default();
        link.GetPath(&mut path, &mut cached, SLGP_RAWPATH.0 as u32)?;
        link.GetArguments(&mut args)?;
        Ok((crate::util::text(&path).into(), crate::util::text(&args), cached.nFileSizeLow))
    }
}

/// Put a shortcut to a program in a folder.
pub fn write_link(at: &Path, exe: &str, args: &str, about: &str) -> Result<()> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe))?;
        if let Some(dir) = Path::new(exe).parent() {
            l.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))?;
        }
        l.SetArguments(&HSTRING::from(args))?;
        l.SetDescription(&HSTRING::from(about))?;
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(at.as_os_str()), true)
    }
}

enum Source {
    Dir(HANDLE),
    /// Files come and go there all day, so only the shortcuts among them are news.
    Desktop(HANDLE, PathBuf, Vec<PathBuf>),
    Reg(HKEY, HANDLE),
}
impl Source {
    fn dir(path: &Path, subtree: bool) -> Option<Source> {
        Source::changes(path, subtree).map(Source::Dir)
    }
    fn desktop(path: PathBuf) -> Option<Source> {
        let h = Source::changes(&path, false)?;
        let there = shortcuts(&path);
        Some(Source::Desktop(h, path, there))
    }
    fn changes(path: &Path, subtree: bool) -> Option<HANDLE> {
        let h = unsafe { FindFirstChangeNotificationW(&HSTRING::from(path.as_os_str()), subtree, FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME) }.ok()?;
        (!h.is_invalid()).then_some(h)
    }
    fn reg(root: HKEY, path: &str) -> Option<Source> {
        unsafe {
            let mut key = HKEY::default();
            RegOpenKeyExW(root, &HSTRING::from(path), None, KEY_NOTIFY | KEY_READ, &mut key).ok().ok()?;
            let Ok(event) = CreateEventW(None, false, false, None) else {
                let _ = RegCloseKey(key);
                return None;
            };
            let s = Source::Reg(key, event);
            s.arm().then_some(s)
        }
    }
    fn handle(&self) -> HANDLE {
        match self {
            Source::Dir(h) | Source::Desktop(h, ..) | Source::Reg(_, h) => *h,
        }
    }
    /// Has something happened that matters?
    fn news(&mut self) -> bool {
        let Source::Desktop(_, path, was) = self else { return true };
        let now = shortcuts(path);
        std::mem::replace(was, now) != *was
    }
    fn arm(&self) -> bool {
        unsafe {
            match self {
                Source::Dir(h) | Source::Desktop(h, ..) => FindNextChangeNotification(*h).is_ok(),
                Source::Reg(key, event) => RegNotifyChangeKeyValue(*key, false, REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET, Some(*event), true).is_ok(),
            }
        }
    }
}
impl Drop for Source {
    fn drop(&mut self) {
        unsafe {
            match self {
                Source::Dir(h) | Source::Desktop(h, ..) => {
                    let _ = FindCloseChangeNotification(*h);
                }
                Source::Reg(key, event) => {
                    // Cancel any pending notification on the key before closing its event handle.
                    let _ = RegCloseKey(*key);
                    let _ = CloseHandle(*event);
                }
            }
        }
    }
}

fn known_dir(id: &GUID) -> Option<PathBuf> {
    unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok().map(take).filter(|p| !p.is_empty()).map(PathBuf::from) }
}
fn steam_dirs() -> Vec<PathBuf> {
    steam_libs().into_iter().map(|l| l.join("steamapps")).filter(|d| d.is_dir()).take(8).collect()
}

fn wait_loop(mut sources: Vec<Source>, stop: Option<HANDLE>, post: Post<()>) {
    while !sources.is_empty() {
        let mut handles: Vec<HANDLE> = sources.iter().map(Source::handle).collect();
        if let Some(s) = stop {
            handles.push(s);
        }
        let r = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
        let i = r.0.wrapping_sub(WAIT_OBJECT_0.0) as usize;
        if i >= sources.len() {
            break;
        }
        let (goes_on, news) = (sources[i].arm(), sources[i].news());
        if !goes_on {
            sources.remove(i);
        }
        if news {
            post(());
        }
    }
}

/// Reports whenever apps are installed or removed; sleeps in between.
pub fn watch(post: Post<()>) {
    crate::util::thread("apps-watch", move || {
        let mut sources = vec![];
        for id in [&FOLDERID_StartMenu, &FOLDERID_CommonStartMenu] {
            if let Some(dir) = known_dir(id) {
                sources.extend(Source::dir(&dir, true));
            }
        }
        sources.extend(desktops().filter_map(Source::desktop));
        for dir in steam_dirs() {
            sources.extend(Source::dir(&dir, false));
        }
        const PACKAGES: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";
        for (root, path) in [(HKEY_CURRENT_USER, PACKAGES)].into_iter().chain(LISTS) {
            sources.extend(Source::reg(root, path));
        }
        wait_loop(sources, None, post);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_shortcut_with_arguments_does_not_own_the_program() {
        let a = |n: &str, t: &str| App { id: n.into(), name: n.into(), target: t.into(), ..Default::default() };
        let cmd = format!("{}\\system32\\cmd.exe", std::env::var("SystemRoot").unwrap());
        let v = own_targets(vec![(a("Build prompt", &cmd), true), (a("Mail", r"C:\B\brave.exe"), true), (a("Brave", r"C:\B\brave.exe"), false), (a("Discord", r"C:\D\Update.exe"), true)]);
        assert_eq!(v.iter().map(|a| a.target.is_empty()).collect::<Vec<_>>(), [true, true, false, false]);
    }
    #[test]
    fn the_desktop_adds_only_what_is_new() {
        let a = |n: &str, t: &str, args| (App { id: n.into(), name: n.into(), target: t.into(), ..Default::default() }, args);
        let known = [a("Launcher", r"D:\L\Launcher.exe", false), a("Mail", "", false)];
        let found = vec![
            a("Play the game", r"D:\G\Game.exe", false),
            a("Start it", r"d:\l\launcher.exe", false),
            a("mail", r"C:\M\m.exe", false),
            a("Another profile", r"D:\L\Launcher.exe", true),
            a("The game again", r"D:\G\Game.exe", false),
            a("A link", "", false),
        ];
        let names: Vec<_> = new_ones(&known, found).into_iter().map(|a| a.0.name).collect();
        assert_eq!(names, ["Play the game", "Another profile", "A link"]);
    }
    #[test]
    fn only_links_of_launchers_are_games() {
        assert!(starts_a_game("[InternetShortcut]\r\nIconIndex=0\r\nURL=com.epicgames.launcher://apps/x?action=launch\r\n"));
        for other in ["https://example.com", "HTTP://example.com", "file:///C:/a.exe", "steam://rungameid/1", "://x", r"C:\a.exe", ""] {
            assert!(!starts_a_game(&format!("[InternetShortcut]\nURL={other}")), "{other}");
        }
        assert!(!starts_a_game("BASEURL=game://x"));
    }
    #[test]
    fn other_files_on_the_desktop_are_no_news() {
        let dir = std::env::temp_dir().join(format!("smooth-desktop-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut s = Source::desktop(dir.clone()).unwrap();
        std::fs::write(dir.join("a.png"), "").unwrap();
        assert!(!s.news());
        std::fs::write(dir.join("Game.LNK"), "").unwrap();
        assert!(s.news() && !s.news());
        drop(s);
        std::fs::remove_file(dir.join("a.png")).unwrap();
        std::fs::remove_file(dir.join("Game.LNK")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn dir_watcher_hears_added_and_removed_shortcuts() {
        use std::sync::mpsc::channel;
        use std::time::Duration;
        use windows::Win32::System::Threading::SetEvent;
        let dir = std::env::temp_dir().join(format!("smooth-apps-watch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let stop = unsafe { CreateEventW(None, true, false, None) }.unwrap();
        let stop_raw = stop.0 as isize;
        let (tx, rx) = channel();
        let (ready_tx, ready_rx) = channel();
        let watch_dir = dir.clone();
        let handle = std::thread::spawn(move || {
            let src = Source::dir(&watch_dir, true).unwrap();
            let _ = ready_tx.send(());
            wait_loop(
                vec![src],
                Some(HANDLE(stop_raw as _)),
                std::sync::Arc::new(move |()| {
                    let _ = tx.send(());
                }),
            );
        });
        ready_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        let file = dir.join("demo.lnk");
        std::fs::write(&file, b"x").unwrap();
        assert!(rx.recv_timeout(Duration::from_secs(2)).is_ok(), "adding a shortcut notifies");
        while rx.try_recv().is_ok() {}
        std::fs::remove_file(&file).unwrap();
        assert!(rx.recv_timeout(Duration::from_secs(2)).is_ok(), "removing a shortcut notifies");
        unsafe {
            let _ = SetEvent(stop);
        }
        handle.join().unwrap();
        unsafe {
            let _ = CloseHandle(stop);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
