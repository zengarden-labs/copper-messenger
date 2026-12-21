//! Thumbnails and the live preview on a system without a capture of its own yet: the same
//! API as Linux's `preview.rs`, answering "not available here".

use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{bail, Result};

use crate::share::Source;
use crate::view::Picture;

const NOT_HERE: &str = "screen previews are not available on this system yet";

pub fn thumbnail(_source: &Source, _max: (u32, u32)) -> Result<Picture> {
    bail!(NOT_HERE)
}

/// A live picture of what is shared. It cannot be made here: `never` has no value.
pub struct Preview {
    pub picture: Arc<Mutex<Option<Picture>>>,
    never: std::convert::Infallible,
}

impl Preview {
    pub fn start(
        _source: Source,
        _max: (u32, u32),
        _every: Duration,
        _changed: impl Fn() + Send + 'static,
    ) -> Result<Preview> {
        bail!(NOT_HERE)
    }

    pub fn set_source(&self, _source: Source) {
        match self.never {}
    }
}
