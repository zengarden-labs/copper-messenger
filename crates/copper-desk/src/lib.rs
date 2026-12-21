//! Copper's desktop share between Jami peers.
//!
//! The same on every system:
//! - [`signal`]: the in-call handshake (`Hello`, `Offer`, `Accept`, `Decline`, `Stop`).
//! - [`source`]: what is shared (a screen, a window, an area) and the sharer's events.
//! - [`view`]: decode on the viewer (the CPU tier everywhere, the GPU's where [`gpu`] has one).
//! - [`ink`]: the laser and the marker on a share.
//!
//! Each system's own (Linux: Hyprland, Wayland, Vulkan, VA-API; elsewhere `unsupported/`,
//! the same API answering "not available here", until that system's capture is written):
//! - [`share`]: capture and encode on the sharer (gliff's pipeline).
//! - [`preview`]: thumbnails for the picker and a live preview of what is shared.
//! - [`portal`]: the fallback, Jami's own screen share through the desktop portal.
//! - [`gpu`]: which hardware encodes and decodes (`va` is Linux's VA-API-only tier).

pub mod gpu;
pub mod ink;
#[allow(dead_code)] // vendored whole from gliff
mod rate;
pub mod signal;
pub mod source;
pub mod view;

#[cfg(target_os = "linux")]
mod ink_wayland;
#[cfg(target_os = "linux")]
pub mod portal;
#[cfg(target_os = "linux")]
pub mod preview;
#[cfg(target_os = "linux")]
pub mod share;
#[cfg(target_os = "linux")]
pub mod va;

#[cfg(not(target_os = "linux"))]
#[path = "unsupported/portal.rs"]
pub mod portal;
#[cfg(not(target_os = "linux"))]
#[path = "unsupported/preview.rs"]
pub mod preview;
#[cfg(not(target_os = "linux"))]
#[path = "unsupported/share.rs"]
pub mod share;
