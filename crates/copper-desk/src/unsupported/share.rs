//! Sharing on a system without a capture of its own yet (macOS and Windows for now): the
//! same API as Linux's `share.rs`, answering "not available here". Watching a share works
//! everywhere ([`crate::view`]); only sending one needs this module.

use std::sync::Arc;

use anyhow::{bail, Result};

pub use crate::source::{crop_bgra, set_max_fps, Screen, ShareEvent, Source, SourceInfo};

const NOT_HERE: &str = "sharing this screen the Copper way is not available on this system yet";

/// Where a source lies on its output, as fractions of it (for the ink overlay).
pub fn place_of(_source: &Source) -> (String, crate::ink::Place) {
    (String::new(), (0., 0., 1., 1.))
}

/// The drawing on a share. A share cannot start here, so there is never one.
#[derive(Default)]
pub struct InkHub {
    pub canvas: crate::ink::Canvas,
    pub tool: crate::ink::Tool,
    pub drew: bool,
}

impl InkHub {
    pub fn set_tool(&mut self, tool: crate::ink::Tool, _source: &Source) {
        self.tool = tool;
    }

    pub fn apply(&mut self, ink: &crate::ink::Ink, _source: &Source) {
        self.canvas.apply(ink);
        if *ink == crate::ink::Ink::Clear {
            self.drew = false;
        }
    }

    pub fn moved(&mut self) {}
}

/// False: this system cannot stream its desktop the Copper way yet.
pub fn available() -> bool {
    false
}

pub fn focused_screen() -> Result<Screen> {
    bail!(NOT_HERE)
}

pub fn sources() -> Result<Vec<SourceInfo>> {
    bail!(NOT_HERE)
}

impl Source {
    pub fn draw_area() -> Result<Source> {
        bail!(NOT_HERE)
    }
}

/// A running share endpoint. It cannot be made here: `never` has no value.
pub struct Share {
    pub port: u16,
    pub token: String,
    pub source: Source,
    pub screen: Screen,
    pub ink: Arc<std::sync::Mutex<InkHub>>,
    never: std::convert::Infallible,
}

impl Share {
    pub fn start(
        _token: String,
        _source: Source,
        _events: impl Fn(ShareEvent) + Send + Sync + 'static,
    ) -> Result<Share> {
        bail!(NOT_HERE)
    }

    pub fn set_source(&mut self, _source: Source) -> Result<()> {
        match self.never {}
    }

    pub fn ink_state(&self) -> (crate::ink::Tool, bool) {
        match self.never {}
    }

    pub fn set_tool(&self, _tool: crate::ink::Tool) {
        match self.never {}
    }

    pub fn clear_ink(&self) {
        match self.never {}
    }
}
