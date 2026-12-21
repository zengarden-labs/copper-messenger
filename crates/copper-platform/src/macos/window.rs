//! The main window on macOS: hiding is the app's hide (⌘H); showing unhides and brings it
//! to the front. One shape: the window keeps the size the user gave it. These run on the
//! main thread (GPUI's); elsewhere they do nothing and say so.

use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;

use crate::window::Shape;

fn app() -> Option<objc2::rc::Retained<NSApplication>> {
    MainThreadMarker::new().map(NSApplication::sharedApplication)
}

pub fn hide() -> bool {
    let Some(app) = app() else { return false };
    app.hide(None);
    true
}

/// The app starts, then hides once its window is up (`START_HIDDEN`).
pub fn start_hidden() -> bool {
    true
}

pub fn float_at_start() {}

pub fn show_as(_shape: Shape) -> bool {
    let Some(app) = app() else { return false };
    app.unhide(None);
    #[allow(deprecated)] // activate() needs macOS 14; Copper supports 14.4 and later
    app.activateIgnoringOtherApps(true);
    true
}

pub fn focused() -> bool {
    app().is_some_and(|a| a.isActive() && !a.isHidden())
}

pub fn hidden() -> bool {
    app().is_some_and(|a| a.isHidden())
}
