//! Is the user at the computer? (Presence: away after a while without input.)

use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::time::Duration;

use crate::imp;

/// Watch for `timeout` without input, on the calling thread, until the process ends:
/// `idle_since` holds the Unix seconds of the last input while idle, and 0 while active.
/// An error says this system or session cannot tell (then count the user as active).
pub fn watch(timeout: Duration, idle_since: Arc<AtomicU64>) -> anyhow::Result<()> {
    imp::idle::watch(timeout, idle_since)
}

#[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
pub(crate) fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
