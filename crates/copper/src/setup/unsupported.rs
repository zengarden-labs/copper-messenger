//! Copper on a system without its own setup yet (Windows for now): nothing is installed
//! and the banner offers nothing.

use anyhow::{bail, Result};

pub fn starts_at_login() -> bool {
    false
}

pub fn set_start_at_login(_on: bool) -> Result<()> {
    bail!("starting at login is not available on this system yet")
}

pub fn has_shortcut() -> bool {
    false
}

pub fn shortcut_possible() -> bool {
    false
}

pub fn add_shortcut() -> Result<()> {
    bail!("a global shortcut is not available on this system yet")
}

pub fn bar_has_tray() -> bool {
    false
}

pub fn pinned_in_bar() -> bool {
    false
}

pub fn pin_in_bar() -> Result<()> {
    bail!("pinning in the bar is not available on this system yet")
}

pub fn migrate_from_joma() {}

pub fn refresh() {}
