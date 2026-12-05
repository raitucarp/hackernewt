//! Where links open: the system default, or a chosen browser, optionally
//! in a private window. Every "open link" in the app goes through here.

use std::path::{Path, PathBuf};
use std::process::Command;

use gpui_kit::{App, Global};
use serde::{Deserialize, Serialize};

use crate::state::AppState;

const KEY: &str = "browser";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BrowserPref {
    /// A browser executable; `None` uses the system default.
    pub program: Option<PathBuf>,
    /// Open links in a private / incognito window (chosen browser only).
    pub private: bool,
}

impl Global for BrowserPref {}

pub fn init(cx: &mut App) {
    let pref: BrowserPref = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(pref);
}

pub fn get(cx: &App) -> BrowserPref {
    cx.try_global::<BrowserPref>().cloned().unwrap_or_default()
}

pub fn set(pref: BrowserPref, cx: &mut App) {
    if let Err(err) = AppState::hub(cx).store().set_setting(KEY, &pref) {
        log::warn!("could not save the browser choice: {err}");
    }
    cx.set_global(pref);
    cx.refresh_windows();
}

/// The private-window flag each browser family understands.
fn private_flag(program: &Path) -> Option<&'static str> {
    let name = program.file_stem()?.to_string_lossy().to_lowercase();
    Some(match name.as_str() {
        n if n.contains("firefox") || n.contains("librewolf") || n.contains("zen") => "--private-window",
        n if n.contains("msedge") => "--inprivate",
        n if n.contains("chrome") || n.contains("brave") || n.contains("chromium") || n.contains("vivaldi") || n.contains("opera") => "--incognito",
        _ => return None,
    })
}

pub fn open(url: &str, cx: &mut App) {
    let pref = get(cx);
    let Some(program) = pref.program else {
        cx.open_url(url);
        return;
    };
    let mut command = Command::new(&program);
    if pref.private
        && let Some(flag) = private_flag(&program)
    {
        command.arg(flag);
    }
    if let Err(err) = command.arg(url).spawn() {
        log::warn!("could not start {}: {err}; using the system browser", program.display());
        cx.open_url(url);
    }
}

/// Browsers found in their usual install locations.
pub fn detected() -> Vec<(&'static str, PathBuf)> {
    let roots: Vec<PathBuf> = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"].iter().filter_map(std::env::var_os).map(PathBuf::from).collect();
    let windows = [
        ("Google Chrome", r"Google\Chrome\Application\chrome.exe"),
        ("Microsoft Edge", r"Microsoft\Edge\Application\msedge.exe"),
        ("Firefox", r"Mozilla Firefox\firefox.exe"),
        ("Brave", r"BraveSoftware\Brave-Browser\Application\brave.exe"),
        ("Vivaldi", r"Vivaldi\Application\vivaldi.exe"),
    ];
    let unix = [
        ("Google Chrome", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"),
        ("Firefox", "/Applications/Firefox.app/Contents/MacOS/firefox"),
        ("Brave", "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser"),
        ("Firefox", "/usr/bin/firefox"),
        ("Chromium", "/usr/bin/chromium"),
        ("Google Chrome", "/usr/bin/google-chrome"),
    ];
    let mut found: Vec<(&'static str, PathBuf)> = Vec::new();
    for (name, rel) in windows {
        if let Some(path) = roots.iter().map(|root| root.join(rel)).find(|p| p.exists()) {
            found.push((name, path));
        }
    }
    found.extend(unix.into_iter().map(|(name, p)| (name, PathBuf::from(p))).filter(|(_, p)| p.exists()));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_flags_follow_the_browser_family() {
        assert_eq!(private_flag(Path::new(r"C:\x\msedge.exe")), Some("--inprivate"));
        assert_eq!(private_flag(Path::new("/usr/bin/firefox")), Some("--private-window"));
        assert_eq!(private_flag(Path::new("brave.exe")), Some("--incognito"));
        assert_eq!(private_flag(Path::new("lynx")), None);
    }
}
