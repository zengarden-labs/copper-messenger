//! Linux (Omarchy, Hyprland). Moved here from `crates/copper` unchanged (D-37).

use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub mod idle;
pub mod tray;
pub mod window;

pub const SYSTEM: &str = "Linux";
pub const JAMI_APP: &str = "jami";

/// A Wayland or X11 display to connect to.
pub fn has_desktop() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("DISPLAY").is_some()
}

pub fn open(target: &OsStr) -> std::io::Result<()> {
    Command::new("xdg-open").arg(target).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(drop)
}

/// Into the desktop's trash (`gio trash`).
pub fn trash(path: &Path) -> std::io::Result<()> {
    let out = Command::new("gio").arg("trash").arg(path).output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(String::from_utf8_lossy(&out.stderr).trim().to_owned()))
    }
}

pub fn notify(title: &str, body: &str, icon: Option<&Path>) {
    let icon = icon.map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| "internet-chat".into());
    let _ = Command::new("notify-send")
        .args(["-a", "Copper", "-i", &icon, title, body])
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
        Some(home()?.join(".local/share"))
    }

    pub fn config() -> Option<PathBuf> {
        Some(home()?.join(".config"))
    }

    pub fn jami() -> Option<PathBuf> {
        Some(crate::dirs::data()?.join("jami"))
    }

    pub fn cache() -> Option<PathBuf> {
        Some(home()?.join(".cache"))
    }

    /// Only `$XDG_RUNTIME_DIR` (systemd's per-login folder): no fallback.
    pub fn runtime() -> Option<PathBuf> {
        None
    }

    /// `xdg-user-dir <NAME>` (DOWNLOAD, PICTURES), else `~/<fallback>`.
    pub fn user(name: &str, fallback: &str) -> PathBuf {
        let home = home().unwrap_or_default();
        Command::new("xdg-user-dir")
            .arg(name)
            .env("HOME", &home)
            .output()
            .ok()
            .map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()))
            .filter(|p| p.is_absolute() && *p != home)
            .unwrap_or_else(|| home.join(fallback))
    }
}

/// Secret Service through `secret-tool`; secrets go through its stdin, never its command
/// line.
pub mod secrets {
    use super::*;
    use anyhow::{bail, Context, Result};

    fn attrs(service: &str, kind: &str) -> [String; 4] {
        ["service".into(), service.into(), "kind".into(), kind.into()]
    }

    pub fn available() -> bool {
        Command::new("secret-tool").arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok()
    }

    pub fn store(service: &str, kind: &str, secret: &str) -> Result<()> {
        let mut child = Command::new("secret-tool")
            .arg("store")
            .arg(format!("--label=Copper: {kind}"))
            .args(attrs(service, kind))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .context("secret-tool is not installed (libsecret)")?;
        child.stdin.take().expect("piped").write_all(secret.as_bytes())?;
        let out = child.wait_with_output()?;
        if !out.status.success() {
            bail!("the keyring refused it: {}", String::from_utf8_lossy(&out.stderr).trim());
        }
        Ok(())
    }

    pub fn lookup(service: &str, kind: &str) -> Option<String> {
        let out =
            Command::new("secret-tool").arg("lookup").args(attrs(service, kind)).stderr(Stdio::null()).output().ok()?;
        let s = String::from_utf8(out.stdout).ok()?;
        (out.status.success() && !s.is_empty()).then(|| s.trim_end_matches('\n').to_owned())
    }

    pub fn clear(service: &str, kind: &str) {
        let _ = Command::new("secret-tool")
            .arg("clear")
            .args(attrs(service, kind))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

pub mod process {
    use crate::process::Process;

    pub fn list() -> Vec<Process> {
        let Ok(dir) = std::fs::read_dir("/proc") else { return Vec::new() };
        dir.filter_map(|e| e.ok()?.file_name().to_str()?.parse::<i32>().ok())
            .filter_map(|pid| {
                let name = std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()?.trim().to_owned();
                let cmdline = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
                let mut args: Vec<Vec<u8>> = cmdline.split(|b| *b == 0).map(<[u8]>::to_vec).collect();
                if args.last().is_some_and(Vec::is_empty) {
                    args.pop();
                }
                Some(Process { pid, name, args })
            })
            .collect()
    }
}
