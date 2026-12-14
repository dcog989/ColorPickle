use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use anyhow::{Context, Result};
use arboard::SetExtLinux;

use crate::color::okhsl::Okhsl;
use crate::color::{ColorFormat, Precision};

const SERVE_ENVIRONMENT_VARIABLE: &str = "COLORPICKLE_CLIPBOARD_SERVE";
/// The helper writes this byte on stdout once it has opened the clipboard, so
/// the window never reports a copy that no process performed.
const HELPER_READY: u8 = b'1';
/// Opening a local socket is all the helper does before claiming the clipboard.
const HELPER_READY_TIMEOUT: Duration = Duration::from_secs(2);

static CLIPBOARD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);
/// The helper that owns the clipboard. The next copy stops it first, so copies
/// keep the order the user asked for them in.
static HELPER: Mutex<Option<Child>> = Mutex::new(None);

pub fn copy_color(format: ColorFormat, color: Okhsl, precision: Precision) -> Result<String> {
    let value = format.format(color, precision);
    set_text(value.clone())?;
    Ok(value)
}

/// A clipboard selection is owned by the process that set it, so closing the
/// window would take the copied color with it. Hand the text to a child that
/// keeps serving it and exits once another process claims the clipboard.
///
/// shortcut: the child stays inside this application's systemd scope, so a
/// launcher that stops the scope on exit takes the selection with it; upgrade
/// by spawning the child detached.
pub fn set_text(text: impl Into<String>) -> Result<()> {
    let text = text.into();
    match spawn_server(&text) {
        Ok(()) => Ok(()),
        Err(error) => {
            tracing::warn!(
                ?error,
                "clipboard helper failed; using the in-process clipboard"
            );
            set_text_in_process(text)
        }
    }
}

/// Runs in the helper started by [`set_text`]. `main` calls this before
/// anything else, so the helper opens no window and no log file.
pub fn serve() -> Result<()> {
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .context("failed to read the color")?;
    let mut clipboard = arboard::Clipboard::new().context("failed to open the system clipboard")?;
    let mut stdout = std::io::stdout();
    stdout
        .write_all(&[HELPER_READY])
        .context("failed to report the clipboard")?;
    stdout.flush().context("failed to report the clipboard")?;
    clipboard
        .set()
        .wait()
        .text(text)
        .context("failed to write to the system clipboard")
}

pub fn is_server() -> bool {
    std::env::var_os(SERVE_ENVIRONMENT_VARIABLE).is_some_and(|value| value.to_str() == Some("1"))
}

fn spawn_server(text: &str) -> Result<()> {
    stop_previous_helper();
    let executable = std::env::current_exe().context("failed to find the executable")?;
    let mut child = Command::new(executable)
        .env(SERVE_ENVIRONMENT_VARIABLE, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("failed to start the clipboard helper")?;
    match hand_off(&mut child, text) {
        Ok(()) => {
            *HELPER.lock().unwrap_or_else(PoisonError::into_inner) = Some(child);
            Ok(())
        }
        Err(error) => {
            stop(child);
            Err(error)
        }
    }
}

/// Sends the text and waits for the helper to confirm it holds the clipboard.
fn hand_off(child: &mut Child, text: &str) -> Result<()> {
    let mut stdin = child
        .stdin
        .take()
        .context("the clipboard helper has no input")?;
    let mut stdout = child
        .stdout
        .take()
        .context("the clipboard helper has no output")?;
    stdin
        .write_all(text.as_bytes())
        .context("failed to send the color to the clipboard helper")?;
    // The helper reads until end of input, so closing it hands over the text.
    drop(stdin);
    let (sender, ready) = mpsc::channel();
    std::thread::spawn(move || {
        let mut byte = [0u8; 1];
        let confirmed = stdout.read_exact(&mut byte).is_ok() && byte == [HELPER_READY];
        let _ = sender.send(confirmed);
    });
    match ready.recv_timeout(HELPER_READY_TIMEOUT) {
        Ok(true) => Ok(()),
        Ok(false) => anyhow::bail!("the clipboard helper gave up"),
        Err(error) => Err(error).context("the clipboard helper never reported ready"),
    }
}

/// Ends the helper of an earlier copy before a new one starts, so the old
/// helper cannot claim the clipboard after it and leave the older color.
fn stop_previous_helper() {
    let previous = HELPER.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(child) = previous {
        stop(child);
    }
}

/// Kills a helper and reaps it in the background, so no zombie is left behind.
fn stop(mut child: Child) {
    let _ = child.kill();
    std::thread::spawn(move || {
        let _ = child.wait();
    });
}

fn set_text_in_process(text: String) -> Result<()> {
    let mut slot = CLIPBOARD.lock().unwrap_or_else(PoisonError::into_inner);
    if slot.is_none() {
        *slot = Some(arboard::Clipboard::new().context("failed to open the system clipboard")?);
    }
    slot.as_mut()
        .expect("clipboard initialized")
        .set_text(text)
        .context("failed to write to the system clipboard")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_helper(script: &str) -> Child {
        Command::new("sh")
            .args(["-c", script])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("sh must be available")
    }

    #[test]
    fn a_helper_that_claims_the_clipboard_hands_off() {
        let mut child = fake_helper("cat >/dev/null; printf 1");

        assert!(hand_off(&mut child, "#ff8800").is_ok());
        stop(child);
    }

    #[test]
    fn a_helper_that_dies_is_a_failed_copy() {
        let mut child = fake_helper("exit 1");

        assert!(hand_off(&mut child, "#ff8800").is_err());
        stop(child);
    }
}
