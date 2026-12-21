//! The main window beyond what GPUI does: closing it keeps Copper running, hidden, and it
//! comes back from the tray, `copper toggle`, `copper open` or a call (D-8).
//!
//! Linux (Hyprland): the window moves to the special workspace `special:copper`; it has
//! two floating shapes, compact (a panel under the bar at the right) and full (centred).
//! macOS: the app hides (as ⌘H) and comes back from the menu bar or the Dock; one shape.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::imp;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Compact,
    Full,
}

/// The window opens hidden (starting in the tray) when it is created with this title.
pub const HIDDEN_TITLE: &str = "copper-start-hidden";

/// Started with `--hidden` (at login) or restarted while hidden.
pub static START_HIDDEN: AtomicBool = AtomicBool::new(false);
static FULL: AtomicBool = AtomicBool::new(false);

/// The shape the window shows in.
pub fn shape() -> Shape {
    if FULL.load(Ordering::Relaxed) {
        Shape::Full
    } else {
        Shape::Compact
    }
}

pub fn set_shape(s: Shape) {
    FULL.store(s == Shape::Full, Ordering::Relaxed);
}

/// Hide the main window. False when that is not possible: then it closes.
pub fn hide() -> bool {
    imp::window::hide()
}

/// Can the window start hidden here? (On Hyprland: a rule on [`HIDDEN_TITLE`].)
pub fn start_hidden() -> bool {
    imp::window::start_hidden()
}

/// A normal start shows the window floating and centred where the system needs telling.
pub fn float_at_start() {
    imp::window::float_at_start()
}

/// Show the window in a shape, focused.
pub fn show_as(shape: Shape) -> bool {
    imp::window::show_as(shape)
}

/// Is the main window the focused one?
pub fn focused() -> bool {
    imp::window::focused()
}

/// Is the main window hidden?
pub fn hidden() -> bool {
    imp::window::hidden()
}
