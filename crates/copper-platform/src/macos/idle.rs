//! Idle time from Core Graphics (seconds since the last keyboard or pointer input in this
//! login session), checked every few seconds: macOS has no idle notification to wait on.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::idle::now;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventSourceSecondsSinceLastEventType(state: i32, event_type: u32) -> f64;
}

/// kCGEventSourceStateCombinedSessionState, kCGAnyInputEventType.
const COMBINED_SESSION: i32 = 0;
const ANY_INPUT: u32 = !0;

fn seconds_idle() -> f64 {
    // SAFETY: a plain C function with no pointers.
    unsafe { CGEventSourceSecondsSinceLastEventType(COMBINED_SESSION, ANY_INPUT) }
}

pub fn watch(timeout: Duration, idle: Arc<AtomicU64>) -> anyhow::Result<()> {
    let every = (timeout / 6).clamp(Duration::from_secs(1), Duration::from_secs(10));
    loop {
        let secs = seconds_idle();
        let v = if secs >= timeout.as_secs_f64() { now().saturating_sub(secs as u64).max(1) } else { 0 };
        // Keep the first "since" while idle, as the Wayland watcher does.
        if v == 0 || idle.load(Ordering::Relaxed) == 0 {
            idle.store(v, Ordering::Relaxed);
        }
        std::thread::sleep(every);
    }
}
