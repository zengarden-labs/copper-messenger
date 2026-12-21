//! Copper on this desktop, without a package or the install script: the launcher entry and
//! icons, starting at login, and the pieces the setup banner offers. Each system has its
//! own (`omarchy.rs`: Linux; `macos.rs`; `unsupported.rs`: the rest), with the same
//! functions; what they share is here.
//!
//! Each piece names the `copper` to run. Installed with mise that is the shim, which follows
//! upgrades; otherwise the running binary.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

#[cfg(target_os = "linux")]
mod omarchy;
#[cfg(target_os = "linux")]
pub use omarchy::*;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod unsupported;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub use unsupported::*;

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

fn xdg(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var).map(PathBuf::from).unwrap_or_else(|| home().join(fallback))
}

/// The `copper` the launcher, the unit and the binding run.
pub fn exe() -> PathBuf {
    let current = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("copper"));
    let mise = xdg("XDG_DATA_HOME", ".local/share").join("mise");
    let shim = mise.join("shims/copper");
    if current.starts_with(mise.join("installs")) && shim.exists() {
        shim
    } else {
        current
    }
}

/// A test profile (`COPPER_PROFILE`) has its own HOME, but the system's services (systemd
/// and Hyprland, launchd) are the user's real ones: nothing there is touched.
fn test_profile() -> bool {
    std::env::var_os("COPPER_PROFILE").is_some()
}

/// Write `text` to `path` unless it already holds it. True when written.
fn write_if_changed(path: &Path, text: &[u8]) -> Result<bool> {
    if std::fs::read(path).is_ok_and(|old| old == text) {
        return Ok(false);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, text).with_context(|| format!("writing {}", path.display()))?;
    Ok(true)
}
