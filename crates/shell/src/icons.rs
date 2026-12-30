//! Where pictures come from. A key is an app id, a path, or one of these prefixes.
use smooth_platform::image::Pixels;
use smooth_platform::{apps, image};
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

/// Pixels of an app icon; depends on how fine the screens are.
pub static SIZE: AtomicI32 = AtomicI32::new(64);

/// Pictures that came with notifications.
pub const FACE: &str = "face:";

/// A locally cached browser profile picture, keyed by the stable group id.
const PROFILE_AVATAR: &str = "profile-avatar:";

/// Pictures to look at closely: only a few of them are kept.
pub const BIG: &str = "big:";

const CLAUDE_LOGO: &[u8] = include_bytes!("../res/claude.png");
const OPENAI_LOGO: &[u8] = include_bytes!("../res/openai.png");
const ANTIGRAVITY_LOGO: &[u8] = include_bytes!("../res/antigravity.png");
const NINE_ROUTER_LOGO: &[u8] = include_bytes!("../res/9router.png");

/// Slow; runs on a worker thread.
pub fn load(key: &str) -> Option<Pixels> {
    if key == "logo:antigravity" {
        return image::decode(ANTIGRAVITY_LOGO, 96).ok();
    }
    if key == "logo:claude" {
        return image::decode(CLAUDE_LOGO, 96).ok();
    }
    if matches!(key, "logo:openai" | "logo:codex" | "logo:gpt") {
        return image::decode(OPENAI_LOGO, 96).ok();
    }
    if key == "logo:9router" {
        return image::decode(NINE_ROUTER_LOGO, 96).ok();
    }
    if let Some(path) = key.strip_prefix("preview:").or_else(|| key.strip_prefix(BIG)).filter(|p| smooth_platform::vault::ours(p)) {
        let max = if key.starts_with(BIG) { crate::jobs::BIG } else { 256 };
        return image::decode(&smooth_platform::vault::read(path).ok()?, max).ok();
    }
    if let Some(p) = key.strip_prefix("preview:") {
        return apps::preview(p, 256);
    }
    if let Some(p) = key.strip_prefix(BIG) {
        return image::load(p, crate::jobs::BIG).ok().or_else(|| apps::preview(p, 256));
    }
    if let Some(p) = key.strip_prefix("wall:") {
        return image::load(p, 280).ok();
    }
    if let Some(p) = key.strip_prefix(FACE) {
        return image::load(p, 128).ok();
    }
    if let Some(profile) = key.strip_prefix(PROFILE_AVATAR) {
        return profile_avatar(profile);
    }
    if key.starts_with("tray:") || key.is_empty() {
        return None;
    }
    let ext = std::path::Path::new(key).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    // An icon chosen by the user.
    if key.contains(":\\") && ["png", "jpg", "jpeg", "ico", "webp", "bmp"].contains(&ext.as_str()) {
        return image::load(key, 96).ok();
    }
    apps::icon(key, SIZE.load(Relaxed)).or_else(|| apps::sender_icon(key))
}

fn profile_avatar(key: &str) -> Option<Pixels> {
    let (_, id) = key.split_once(':')?;
    let lower = id.to_ascii_lowercase();
    let (family, suffix) = lower.split_once(".userdata.")?;
    let directory = match suffix {
        "default" => "Default".to_string(),
        s if s.starts_with("profile") && s[7..].bytes().all(|b| b.is_ascii_digit()) => format!("Profile {}", &s[7..]),
        _ => return None,
    };
    let local = std::env::var_os("LOCALAPPDATA")?;
    let roots = match family {
        "chrome" => ["Google\\Chrome\\User Data"],
        "chrome.beta" => ["Google\\Chrome Beta\\User Data"],
        "chrome.dev" => ["Google\\Chrome Dev\\User Data"],
        "chrome.sxs" => ["Google\\Chrome SxS\\User Data"],
        "chromebeta" => ["Google\\Chrome Beta\\User Data"],
        "chromedev" => ["Google\\Chrome Dev\\User Data"],
        "chromesxs" => ["Google\\Chrome SxS\\User Data"],
        "msedge" => ["Microsoft\\Edge\\User Data"],
        "msedge.beta" => ["Microsoft\\Edge Beta\\User Data"],
        "msedge.dev" => ["Microsoft\\Edge Dev\\User Data"],
        "msedge.sxs" => ["Microsoft\\Edge SxS\\User Data"],
        "brave" | "bravesoftware.brave-browser" => ["BraveSoftware\\Brave-Browser\\User Data"],
        "brave.beta" => ["BraveSoftware\\Brave-Browser-Beta\\User Data"],
        "brave.dev" => ["BraveSoftware\\Brave-Browser-Dev\\User Data"],
        "brave.nightly" => ["BraveSoftware\\Brave-Browser-Nightly\\User Data"],
        _ => return None,
    };
    let names = ["Google Profile Picture.png", "Google Profile.ico", "Edge Profile Picture.png", "Edge Profile.ico", "Brave Profile Picture.png", "Brave Profile.ico", "Profile Picture.png"];
    let dir = std::path::Path::new(&local).join(roots[0]).join(directory);
    let path = names.iter().map(|name| dir.join(name)).find(|path| path.is_file())?;
    let mut pixels = image::load(path.to_string_lossy().as_ref(), 96).ok()?;
    round(&mut pixels);
    Some(pixels)
}

fn round(p: &mut Pixels) {
    let (w, h) = (p.w as f32, p.h as f32);
    let (cx, cy, radius) = (w / 2.0, h / 2.0, w.min(h) / 2.0);
    for (i, pixel) in p.bgra.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = i as u32 % p.w;
        let y = i as u32 / p.w;
        let dx = x as f32 + 0.5 - cx;
        let dy = y as f32 + 0.5 - cy;
        if dx * dx + dy * dy > radius * radius {
            *pixel = [0; 4];
        }
    }
}
