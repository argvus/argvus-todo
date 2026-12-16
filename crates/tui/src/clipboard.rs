//! The clipboard. Copying uses `wl-copy` on Wayland, otherwise the OSC 52
//! escape sequence, which kitty and most terminals turn into a clipboard
//! write (ARGVUS TODO also runs without the ARGVUS desktop). Pasting with
//! Ctrl+V reads it with `wl-paste`; terminals refuse to let a program read
//! the clipboard through OSC 52, so outside Wayland only the terminal's own
//! paste (Ctrl+Shift+V) works.

use std::io::Write;
use std::process::{Command, Stdio};

/// The clipboard could not be written or read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClipboardError;

/// Where Ctrl+C writes and Ctrl+V reads; tests put a fake one in.
pub trait Clipboard {
  fn copy(&mut self, text: &str) -> Result<(), ClipboardError>;
  /// The text on the clipboard; empty when it holds none.
  fn paste(&mut self) -> Result<String, ClipboardError>;
}

/// The clipboard of the desktop.
#[derive(Debug, Default)]
pub struct SystemClipboard;

impl Clipboard for SystemClipboard {
  fn copy(&mut self, text: &str) -> Result<(), ClipboardError> {
    copy(text)
  }

  fn paste(&mut self) -> Result<String, ClipboardError> {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
      return Err(ClipboardError);
    }
    // `--type text` picks a text type the clipboard offers. An empty
    // clipboard makes it fail, which is nothing to paste.
    let output = Command::new("wl-paste")
      .args(["--no-newline", "--type", "text"])
      .stdin(Stdio::null())
      .stderr(Stdio::null())
      .output()
      .map_err(|_| ClipboardError)?;
    Ok(if output.status.success() {
      String::from_utf8_lossy(&output.stdout).into_owned()
    } else {
      String::new()
    })
  }
}

fn copy(text: &str) -> Result<(), ClipboardError> {
  if std::env::var_os("WAYLAND_DISPLAY").is_some() && wl_copy(text) {
    return Ok(());
  }
  let mut out = std::io::stdout();
  out
    .write_all(osc52(text).as_bytes())
    .and_then(|()| out.flush())
    .map_err(|_| ClipboardError)
}

/// `wl-copy` stays in the background to serve the clipboard, so it gets no
/// terminal: holding the terminal's output would keep its window open
/// after the TUI quits, and its messages would land on the screen.
fn wl_copy(text: &str) -> bool {
  let Ok(mut child) = Command::new("wl-copy")
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
  else {
    return false;
  };
  // Dropping the pipe ends the input before the wait.
  let written = child
    .stdin
    .take()
    .is_some_and(|mut stdin| stdin.write_all(text.as_bytes()).is_ok());
  child.wait().is_ok_and(|status| status.success()) && written
}

/// `ESC ] 52 ; c ; base64 BEL`: write `text` to the clipboard.
fn osc52(text: &str) -> String {
  format!("\x1b]52;c;{}\x07", base64(text.as_bytes()))
}

fn base64(bytes: &[u8]) -> String {
  const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
  for chunk in bytes.chunks(3) {
    let value = chunk.iter().enumerate().fold(0u32, |value, (index, byte)| {
      value | u32::from(*byte) << (16 - 8 * index)
    });
    for index in 0..4 {
      if index <= chunk.len() {
        let sextet = (value >> (18 - 6 * index)) & 0x3f;
        encoded.push(char::from(ALPHABET[sextet as usize]));
      } else {
        encoded.push('=');
      }
    }
  }
  encoded
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn base64_matches_the_standard_alphabet_and_padding() {
    assert_eq!(base64(b""), "");
    assert_eq!(base64(b"f"), "Zg==");
    assert_eq!(base64(b"fo"), "Zm8=");
    assert_eq!(base64(b"foo"), "Zm9v");
    assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    assert_eq!(base64("ação".as_bytes()), "YcOnw6Nv");
  }

  #[test]
  fn osc52_writes_to_the_clipboard_selection() {
    assert_eq!(osc52("hi"), "\x1b]52;c;aGk=\x07");
  }
}
