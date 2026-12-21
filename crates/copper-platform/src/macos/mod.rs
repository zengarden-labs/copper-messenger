//! macOS.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub mod idle;
pub mod process;
pub mod tray;
pub mod window;

pub const SYSTEM: &str = "macOS";
pub const JAMI_APP: &str = "Jami";

/// Not over SSH: macOS gives an SSH login no access to the window server.
pub fn has_desktop() -> bool {
    std::env::var_os("SSH_CONNECTION").is_none() && std::env::var_os("SSH_TTY").is_none()
}

pub fn open(target: &OsStr) -> std::io::Result<()> {
    Command::new("open").arg(target).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(drop)
}

/// Into the Trash through NSFileManager (Finder's "Put Back" works).
pub fn trash(path: &Path) -> std::io::Result<()> {
    use objc2_foundation::{NSFileManager, NSString, NSURL};
    let abs = std::path::absolute(path)?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(&abs.to_string_lossy()));
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&url, None)
        .map_err(|e| std::io::Error::other(e.localizedDescription().to_string()))
}

/// Through `osascript`, which needs no app bundle (a notification from the bundled app
/// will use UserNotifications). The texts go as arguments, never inside the script.
pub fn notify(title: &str, body: &str, _icon: Option<&Path>) {
    let _ = Command::new("osascript")
        .args([
            "-e",
            "on run argv",
            "-e",
            "display notification (item 2 of argv) with title (item 1 of argv)",
            "-e",
            "end run",
        ])
        .args([title, body])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub mod dirs {
    use super::*;

    pub fn home() -> Option<PathBuf> {
        std::env::var_os("HOME").map(PathBuf::from)
    }

    pub fn data() -> Option<PathBuf> {
        Some(home()?.join("Library/Application Support"))
    }

    pub fn config() -> Option<PathBuf> {
        data()
    }

    /// libjami ignores `$XDG_DATA_HOME` on macOS.
    pub fn jami() -> Option<PathBuf> {
        Some(data()?.join("jami"))
    }

    pub fn cache() -> Option<PathBuf> {
        Some(home()?.join("Library/Caches"))
    }

    /// `$TMPDIR`: per user, private, and kept for the login.
    pub fn runtime() -> Option<PathBuf> {
        Some(std::env::temp_dir())
    }

    /// The folder named `fallback` in the home folder (`~/Downloads`, `~/Pictures`).
    pub fn user(_name: &str, fallback: &str) -> PathBuf {
        home().unwrap_or_default().join(fallback)
    }
}

/// The login Keychain, as generic passwords (service, account = kind).
pub mod secrets {
    use anyhow::{Context, Result};
    use security_framework::passwords;

    pub fn available() -> bool {
        true
    }

    pub fn store(service: &str, kind: &str, secret: &str) -> Result<()> {
        passwords::set_generic_password(service, kind, secret.as_bytes()).context("the Keychain refused it")
    }

    pub fn lookup(service: &str, kind: &str) -> Option<String> {
        let bytes = passwords::get_generic_password(service, kind).ok()?;
        String::from_utf8(bytes).ok().filter(|s| !s.is_empty())
    }

    pub fn clear(service: &str, kind: &str) {
        let _ = passwords::delete_generic_password(service, kind);
    }
}
