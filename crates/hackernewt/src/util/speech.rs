//! Read aloud with the system's own voice: Windows' speech synthesizer
//! (through PowerShell), `say` on macOS, and `espeak-ng`, `espeak` or
//! `spd-say` on Linux. One thing speaks at a time; starting another, or
//! Stop, ends the one before. The text goes in through stdin, so nothing
//! in it can be read as a command. The demo shows reading but stays silent.

use std::io::Write as _;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use gpui_kit::{App, Global, SharedString};

/// Longer texts are cut here: about an hour of listening.
const LONGEST: usize = 60_000;

#[derive(Default)]
struct Speech {
    /// What is being read, e.g. `article:<url>` or `item:<id>`.
    key: Option<SharedString>,
    child: Option<Child>,
}

impl Global for Speech {}

/// What is being read aloud now, by key.
pub fn current(cx: &App) -> Option<SharedString> {
    cx.try_global::<Speech>().and_then(|s| s.key.clone())
}

/// Whether `key` is being read aloud now.
pub fn speaking(key: &str, cx: &App) -> bool {
    cx.try_global::<Speech>().and_then(|s| s.key.as_deref()) == Some(key)
}

/// Read `text` aloud as `key`, ending whatever was being read.
pub fn speak(key: impl Into<SharedString>, text: &str, cx: &mut App) {
    let first = !cx.has_global::<Speech>();
    stop(cx);
    // The demo shows it reading but makes no sound.
    if crate::demo::get(cx).is_some() {
        cx.set_global(Speech { key: Some(key.into()), child: None });
        cx.refresh_windows();
        return;
    }
    let text: String = text.chars().take(LONGEST).collect();
    let Some(mut child) = spawn() else {
        crate::ui::toast::show("No voice to read with: install espeak-ng or speech-dispatcher".to_string(), None, cx);
        return;
    };
    if let Some(mut stdin) = child.stdin.take() {
        std::thread::spawn(move || {
            let _ = stdin.write_all(text.as_bytes());
        });
    }
    if first {
        // Quitting mid-sentence stops the voice too.
        cx.on_app_quit(|cx| {
            stop(cx);
            async {}
        })
        .detach();
    }
    cx.set_global(Speech { key: Some(key.into()), child: Some(child) });
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(Duration::from_millis(400)).await;
            let done = cx.update(|cx| {
                let speech = cx.default_global::<Speech>();
                let finished = speech.child.as_mut().is_none_or(|child| !matches!(child.try_wait(), Ok(None)));
                if finished && speech.key.take().is_some() {
                    speech.child = None;
                    cx.refresh_windows();
                }
                finished
            });
            if done {
                break;
            }
        }
    })
    .detach();
}

/// Stop reading aloud.
pub fn stop(cx: &mut App) {
    let speech = cx.default_global::<Speech>();
    if let Some(mut child) = speech.child.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    if speech.key.take().is_some() {
        cx.refresh_windows();
    }
}

/// Start the first voice this system has, reading its text from stdin.
fn spawn() -> Option<Child> {
    candidates().into_iter().find_map(|mut command| command.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok())
}

#[cfg(windows)]
fn candidates() -> Vec<Command> {
    use std::os::windows::process::CommandExt as _;
    const NO_WINDOW: u32 = 0x0800_0000;
    let script = "[Console]::InputEncoding = [Text.Encoding]::UTF8; Add-Type -AssemblyName System.Speech; \
                  $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.Speak([Console]::In.ReadToEnd())";
    let mut command = Command::new("powershell.exe");
    command.args(["-NoProfile", "-NonInteractive", "-Command", script]).creation_flags(NO_WINDOW);
    vec![command]
}

#[cfg(target_os = "macos")]
fn candidates() -> Vec<Command> {
    vec![Command::new("say")]
}

#[cfg(not(any(windows, target_os = "macos")))]
fn candidates() -> Vec<Command> {
    let mut espeak_ng = Command::new("espeak-ng");
    espeak_ng.arg("--stdin");
    let mut espeak = Command::new("espeak");
    espeak.arg("--stdin");
    let mut spd = Command::new("spd-say");
    spd.args(["--wait", "--pipe-mode"]);
    vec![espeak_ng, espeak, spd]
}

/// An article's text, as it should be heard: its title, then each block,
/// leaving out code.
pub fn article_text(article: &hn_api::article::Article) -> String {
    use hn_api::article::Block;
    let mut out = article.title.clone().map(|t| format!("{t}.\n\n")).unwrap_or_default();
    for block in &article.blocks {
        match block {
            Block::Heading(t) | Block::Para(t) | Block::Item(t) | Block::Quote(t) => {
                out.push_str(t);
                out.push_str("\n\n");
            }
            Block::Code(_) => {}
        }
    }
    out
}
