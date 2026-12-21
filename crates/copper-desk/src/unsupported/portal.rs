//! The fallback (Jami's own screen share) on a system without the desktop portal: the
//! same API as Linux's `portal.rs`. libjami captures the screen itself on macOS and
//! Windows; picking what to share there is still to be built.

use anyhow::{bail, Result};

/// A screencast session, kept open while the call shares it.
pub struct PortalShare {
    /// The video source to give the call.
    pub resource: String,
}

impl PortalShare {
    /// Ask the user for a screen or window.
    pub fn start() -> Result<PortalShare> {
        bail!("sharing a screen with Jami's own share is not available on this system yet")
    }
}
