//! Printing a web page to PDF with a Chromium browser that's already
//! installed (Edge, Chrome, Brave, Vivaldi or Chromium), run headless:
//! no window opens, and nothing is downloaded or sent anywhere.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Chromium browsers can print to PDF from the command line; Firefox can't.
fn prints(name: &str) -> bool {
    name != "Firefox"
}

/// A browser that can print, preferring Edge (always there on Windows).
pub fn printer() -> Option<PathBuf> {
    let found = super::browser::detected();
    let edge = found.iter().find(|(name, _)| *name == "Microsoft Edge");
    edge.or_else(|| found.iter().find(|(name, _)| prints(name))).map(|(_, path)| path.clone())
}

/// The arguments that print `page` (a local file) to `out`.
fn args(page: &Path, out: &Path, profile: &Path) -> Vec<String> {
    let url = url::Url::from_file_path(page).map(String::from).unwrap_or_else(|()| page.display().to_string());
    vec![
        "--headless".into(),
        "--disable-gpu".into(),
        "--no-first-run".into(),
        "--no-pdf-header-footer".into(),
        // A profile of its own, so a browser you have open isn't disturbed.
        format!("--user-data-dir={}", profile.display()),
        format!("--print-to-pdf={}", out.display()),
        url,
    ]
}

/// Print `html` to the PDF file `out` with `browser`. Blocks until done.
pub fn print(browser: &Path, html: &str, out: &Path) -> Result<(), String> {
    let work = std::env::temp_dir().join(format!("hackernewt-print-{}", std::process::id()));
    let page = work.join("thread.html");
    std::fs::create_dir_all(&work).and_then(|()| std::fs::write(&page, html)).map_err(|e| e.to_string())?;
    let mut command = Command::new(browser);
    command.args(args(&page, out, &work.join("profile")));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(0x0800_0000);
    }
    let status = command.status().map_err(|e| e.to_string());
    let _ = std::fs::remove_dir_all(&work);
    match status? {
        _ if out.metadata().is_ok_and(|m| m.len() > 0) => Ok(()),
        status => Err(format!("the browser stopped without a PDF ({status})")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_a_local_page_to_the_named_file() {
        let page = std::env::temp_dir().join("t.html");
        let args = args(&page, Path::new("out.pdf"), Path::new("p"));
        assert!(args.iter().any(|a| a == "--print-to-pdf=out.pdf") && args.iter().any(|a| a == "--headless"));
        assert!(args.last().unwrap().starts_with("file:///"));
        assert!(!prints("Firefox") && prints("Brave"));
    }
}
