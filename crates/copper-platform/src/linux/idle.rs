//! The compositor's idle notifications (`ext-idle-notify-v1`). Moved from
//! `crates/copper/src/presence.rs`.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols::ext::idle_notify::v1::client::{
    ext_idle_notification_v1 as note, ext_idle_notifier_v1 as notifier,
};

use crate::idle::now;

struct S {
    seat: Option<wl_seat::WlSeat>,
    notifier: Option<notifier::ExtIdleNotifierV1>,
    idle: Arc<AtomicU64>,
    timeout: Duration,
}

pub fn watch(timeout: Duration, idle: Arc<AtomicU64>) -> anyhow::Result<()> {
    let conn = Connection::connect_to_env()?;
    let mut queue = conn.new_event_queue();
    let qh = queue.handle();
    conn.display().get_registry(&qh, ());
    let mut s = S { seat: None, notifier: None, idle, timeout };
    queue.roundtrip(&mut s)?;
    let (Some(seat), Some(n)) = (&s.seat, &s.notifier) else {
        anyhow::bail!("the compositor has no ext-idle-notify-v1");
    };
    n.get_idle_notification(timeout.as_millis() as u32, seat, &qh, ());
    loop {
        queue.blocking_dispatch(&mut s)?;
    }
}

impl Dispatch<wl_registry::WlRegistry, ()> for S {
    fn event(
        s: &mut S,
        reg: &wl_registry::WlRegistry,
        ev: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<S>,
    ) {
        if let wl_registry::Event::Global { name, interface, .. } = ev {
            match interface.as_str() {
                "wl_seat" if s.seat.is_none() => s.seat = Some(reg.bind(name, 1, qh, ())),
                "ext_idle_notifier_v1" => s.notifier = Some(reg.bind(name, 1, qh, ())),
                _ => {}
            }
        }
    }
}

impl Dispatch<note::ExtIdleNotificationV1, ()> for S {
    fn event(s: &mut S, _: &note::ExtIdleNotificationV1, ev: note::Event, _: &(), _: &Connection, _: &QueueHandle<S>) {
        let v = match ev {
            // Idle since the last input, `timeout` ago.
            note::Event::Idled => now().saturating_sub(s.timeout.as_secs()).max(1),
            note::Event::Resumed => 0,
            _ => return,
        };
        s.idle.store(v, Ordering::Relaxed);
    }
}

wayland_client::delegate_noop!(S: ignore wl_seat::WlSeat);
wayland_client::delegate_noop!(S: ignore notifier::ExtIdleNotifierV1);
