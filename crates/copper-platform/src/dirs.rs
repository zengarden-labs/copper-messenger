//! Where Copper keeps its files. `$XDG_DATA_HOME`, `$XDG_CONFIG_HOME`, `$XDG_CACHE_HOME`
//! and `$XDG_RUNTIME_DIR` win on every system when set (a test profile sets them, see
//! `COPPER_PROFILE`); otherwise each system's own place:
//!
//! | | Linux | macOS | Windows |
//! |---|---|---|---|
//! | data | `~/.local/share` | `~/Library/Application Support` | `%APPDATA%` |
//! | config | `~/.config` | `~/Library/Application Support` | `%APPDATA%` |
//! | cache | `~/.cache` | `~/Library/Caches` | `%LOCALAPPDATA%` |
//! | runtime (the socket) | `$XDG_RUNTIME_DIR` only | `$TMPDIR` (per user) | the temp folder |
//!
//! Callers add `copper/…` themselves. libjami keeps Jami's data in the same places on
//! Linux and macOS (`jami/` beside `copper/`).

use std::path::PathBuf;

use crate::imp;

fn env(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from)
}

/// The user's home folder.
pub fn home() -> Option<PathBuf> {
    imp::dirs::home()
}

pub fn data() -> Option<PathBuf> {
    env("XDG_DATA_HOME").or_else(imp::dirs::data)
}

pub fn config() -> Option<PathBuf> {
    env("XDG_CONFIG_HOME").or_else(imp::dirs::config)
}

pub fn cache() -> Option<PathBuf> {
    env("XDG_CACHE_HOME").or_else(imp::dirs::cache)
}

/// Jami's data (accounts, conversations), where libjami keeps it: `<data>/jami` on Linux
/// (it reads `$XDG_DATA_HOME`), `~/Library/Application Support/jami` on macOS (it reads
/// only `$HOME` there: a test profile sets `HOME` too).
pub fn jami() -> Option<PathBuf> {
    imp::dirs::jami()
}

/// Per-session files that go with the login (Copper's socket).
pub fn runtime() -> Option<PathBuf> {
    env("XDG_RUNTIME_DIR").or_else(imp::dirs::runtime)
}

/// The user's downloads folder.
pub fn downloads() -> PathBuf {
    imp::dirs::user("DOWNLOAD", "Downloads")
}

/// The user's pictures folder.
pub fn pictures() -> PathBuf {
    imp::dirs::user("PICTURES", "Pictures")
}
