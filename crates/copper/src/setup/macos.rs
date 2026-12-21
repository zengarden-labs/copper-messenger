//! Copper on macOS, without a package: starting at login is a LaunchAgent of the user's
//! (`~/Library/LaunchAgents`), started hidden. The launcher, the bar's tray pin and the
//! shortcut are Omarchy's: macOS has the Dock, the menu bar icon and its own shortcuts.

use std::path::PathBuf;

use anyhow::{bail, Result};

use super::{exe, home, test_profile, write_if_changed};

/// The desktop app's identifier (the phones' with `.flutter`).
const LABEL: &str = "io.github.zengardenlabs.copper";

fn agent_path() -> PathBuf {
    home().join("Library/LaunchAgents").join(format!("{LABEL}.plist"))
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn agent_text() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- Written by Copper (Start at login). -->
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>{LABEL}</string>
	<key>ProgramArguments</key>
	<array>
		<string>{}</string>
		<string>--hidden</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
	<key>ProcessType</key>
	<string>Interactive</string>
</dict>
</plist>
"#,
        xml_escape(&exe().to_string_lossy())
    )
}

/// launchd reads the agent at the next login; nothing to load now (Copper runs already).
pub fn starts_at_login() -> bool {
    !test_profile() && agent_path().exists()
}

pub fn set_start_at_login(on: bool) -> Result<()> {
    if test_profile() {
        bail!("not in a test profile");
    }
    if on {
        write_if_changed(&agent_path(), agent_text().as_bytes())?;
    } else {
        let _ = std::fs::remove_file(agent_path());
    }
    Ok(())
}

pub fn has_shortcut() -> bool {
    false
}

pub fn shortcut_possible() -> bool {
    false
}

pub fn add_shortcut() -> Result<()> {
    bail!("a global shortcut is not available on macOS yet")
}

pub fn bar_has_tray() -> bool {
    false
}

pub fn pinned_in_bar() -> bool {
    false
}

pub fn pin_in_bar() -> Result<()> {
    bail!("macOS shows Copper's icon in the menu bar by itself")
}

/// Joma (Copper's old name) never ran on macOS.
pub fn migrate_from_joma() {}

/// An agent written by an earlier Copper that names another binary: point it at this one.
pub fn refresh() {
    if !test_profile()
        && agent_path().exists()
        && std::fs::read_to_string(agent_path()).is_ok_and(|t| t != agent_text())
    {
        let _ = write_if_changed(&agent_path(), agent_text().as_bytes());
    }
}
