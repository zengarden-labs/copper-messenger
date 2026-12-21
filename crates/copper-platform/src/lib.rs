//! What Copper asks of the operating system, behind one API (D-37, `docs/design/13-platforms.md`).
//!
//! The app (`crates/copper`) calls only this crate for the system: folders, opening and
//! trashing files, notifications, the keyring, idle time, the main window, the tray icon
//! and other processes. Each system implements the same functions in its own folder:
//!
//! - `linux/`: Omarchy and Hyprland (XDG folders, `xdg-open`, `notify-send`,
//!   `secret-tool`, `ext-idle-notify-v1`, `hyprctl`, StatusNotifierItem, `/proc`);
//! - `macos/`: `~/Library`, `open`, the Keychain, Core Graphics' idle time, NSApplication,
//!   the menu bar (NSStatusItem), `sysctl`;
//! - `unsupported/`: every other system (Windows for now), answering "not available here"
//!   where it has nothing yet, so its build keeps working.
//!
//! A function added here must be added to every folder, or that system's build breaks:
//! that is the point, nothing falls behind unnoticed.

use std::ffi::OsStr;
use std::path::Path;

pub mod dirs;
pub mod idle;
pub mod process;
pub mod secrets;
pub mod tray;
pub mod window;

#[cfg(target_os = "linux")]
#[path = "linux/mod.rs"]
mod imp;
#[cfg(target_os = "macos")]
#[path = "macos/mod.rs"]
mod imp;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[path = "unsupported/mod.rs"]
mod imp;

/// The system's name, for logs and for what the app tells the user.
pub const SYSTEM: &str = imp::SYSTEM;

/// The Jami app's process name here: it shares Jami's data folder with Copper, so the two
/// must not run at once (D-1).
pub const JAMI_APP: &str = imp::JAMI_APP;

/// Can this process show a window? False in a shell without a desktop (over SSH, a TTY).
pub fn has_desktop() -> bool {
    imp::has_desktop()
}

/// Open a file, folder or URL with the user's default application.
pub fn open(target: impl AsRef<OsStr>) -> std::io::Result<()> {
    imp::open(target.as_ref())
}

/// Move a file or folder to the system's trash, so a deletion can be undone.
pub fn trash(path: &Path) -> std::io::Result<()> {
    imp::trash(path)
}

/// A desktop notification from Copper, with a picture when the system shows one. It does
/// not wait for the notification to be shown.
pub fn notify(title: &str, body: &str, icon: Option<&Path>) {
    imp::notify(title, body, icon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xdg_folders_win_everywhere() {
        // A test profile sets them; every system must honour them.
        std::env::set_var("XDG_CONFIG_HOME", "/profile/config");
        assert_eq!(dirs::config(), Some("/profile/config".into()));
        std::env::remove_var("XDG_CONFIG_HOME");
        assert!(dirs::config().is_some_and(|d| d.is_absolute()));
    }

    #[test]
    fn tray_icon_turns_rgba() {
        let i = tray::Icon { width: 1, height: 1, argb: vec![0x80, 1, 2, 3] };
        assert_eq!(i.rgba(), [1, 2, 3, 0x80]);
        let m = tray::Model {
            id: "c".into(),
            title: "C".into(),
            tooltip: String::new(),
            icons: vec![i.clone(), tray::Icon { width: 32, height: 32, argb: vec![0; 32 * 32 * 4] }],
            items: vec![],
        };
        assert_eq!(m.icon_near(44).map(|i| i.width), Some(32));
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn finds_this_process() {
        let me = std::process::id() as i32;
        let p = process::list().into_iter().find(|p| p.pid == me).expect("this process is listed");
        assert!(!p.name.is_empty() && !p.args.is_empty());
    }
}
