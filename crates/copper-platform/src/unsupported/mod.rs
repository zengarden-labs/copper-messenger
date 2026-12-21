//! Every system without its own folder yet (Windows for now): the same API, with the
//! folders a Windows user expects and "not available here" for the rest. Windows gets its
//! own `windows/` when its build starts; this keeps it compiling until then.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const SYSTEM: &str = std::env::consts::OS;
pub const JAMI_APP: &str = "Jami";

fn not_here(what: &str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::Unsupported, format!("{what} is not available on {SYSTEM} yet"))
}

pub fn has_desktop() -> bool {
    true
}

pub fn open(_target: &OsStr) -> std::io::Result<()> {
    Err(not_here("opening files"))
}

pub fn trash(_path: &Path) -> std::io::Result<()> {
    Err(not_here("the trash"))
}

pub fn notify(_title: &str, _body: &str, _icon: Option<&Path>) {}

pub mod dirs {
    use super::*;

    fn env(var: &str) -> Option<PathBuf> {
        std::env::var_os(var).map(PathBuf::from)
    }

    pub fn home() -> Option<PathBuf> {
        env("USERPROFILE").or_else(|| env("HOME"))
    }

    pub fn data() -> Option<PathBuf> {
        env("APPDATA").or_else(|| Some(home()?.join(".local/share")))
    }

    pub fn config() -> Option<PathBuf> {
        env("APPDATA").or_else(|| Some(home()?.join(".config")))
    }

    pub fn jami() -> Option<PathBuf> {
        Some(crate::dirs::data()?.join("jami"))
    }

    pub fn cache() -> Option<PathBuf> {
        env("LOCALAPPDATA").or_else(|| Some(home()?.join(".cache")))
    }

    pub fn runtime() -> Option<PathBuf> {
        Some(std::env::temp_dir())
    }

    /// The folder named `fallback` in the home folder (`~/Downloads`, `~/Pictures`).
    pub fn user(_name: &str, fallback: &str) -> PathBuf {
        home().unwrap_or_default().join(fallback)
    }
}

pub mod secrets {
    use anyhow::{bail, Result};

    pub fn available() -> bool {
        false
    }

    pub fn store(_service: &str, _kind: &str, _secret: &str) -> Result<()> {
        bail!("there is no keyring for Copper on {} yet", super::SYSTEM)
    }

    pub fn lookup(_service: &str, _kind: &str) -> Option<String> {
        None
    }

    pub fn clear(_service: &str, _kind: &str) {}
}

pub mod idle {
    use super::*;

    pub fn watch(_timeout: Duration, _idle: std::sync::Arc<std::sync::atomic::AtomicU64>) -> anyhow::Result<()> {
        Err(not_here("idle time").into())
    }
}

pub mod process {
    pub fn list() -> Vec<crate::process::Process> {
        Vec::new()
    }
}

pub mod window {
    use crate::window::Shape;

    pub fn hide() -> bool {
        false
    }

    pub fn start_hidden() -> bool {
        false
    }

    pub fn float_at_start() {}

    pub fn show_as(_shape: Shape) -> bool {
        false
    }

    pub fn focused() -> bool {
        false
    }

    pub fn hidden() -> bool {
        false
    }
}

pub mod tray {
    use crate::tray::{Model, OnEvent};

    pub struct Tray;

    impl Tray {
        pub fn start(_model: Model, _on: OnEvent) -> anyhow::Result<Tray> {
            Err(super::not_here("the tray icon").into())
        }

        pub fn set(&self, _model: Model) {}
    }
}
