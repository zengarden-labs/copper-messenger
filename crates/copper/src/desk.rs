//! Desktop share. With a peer running Copper, the desktop goes through Copper's own stream
//! (gliff's pipeline, carried by a Jami service tunnel). With anyone else, or when the
//! Copper way fails, it falls back to Jami's screen share through the portal, in a call.
//!
//! A session is keyed by a call id, or by `direct:<peer uri>` for a share without a call:
//! then the handshake travels as account messages (straight to the peer's devices, kept in
//! no history), the viewer is asked first, and a peer that does not answer `Hello` within
//! a few seconds gets a call with the microphone off and Jami's screen share instead.
//!
//! 1. When a call becomes current, each Copper sends `Hello` as an in-call message.
//! 2. Share pressed, peer said hello, Hyprland here: start the share endpoint, expose it
//!    to the peer only, and send `Offer` (service, device, token).
//! 3. The viewer opens a tunnel to the service, connects with the token and sends
//!    `Accept` once pictures arrive. `Decline`, or no `Accept` within 15 s, makes the
//!    sharer switch to the portal share.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use anyhow::Result;
use copper_desk::portal::PortalShare;
use copper_desk::preview::Preview;
use copper_desk::share::{Share, ShareEvent, Source};
use copper_desk::signal::{self, DeskMsg};
use copper_desk::view::Viewer;
use copper_jami::Details;

const ACCEPT_TIMEOUT: Duration = Duration::from_secs(15);
/// Without a call: how long a Copper peer has to say hello, and the viewer to say yes.
const HELLO_TIMEOUT: Duration = Duration::from_secs(8);
const ASK_TIMEOUT: Duration = Duration::from_secs(90);
/// Older offers without a call are dropped (they can arrive late through the DHT).
const OFFER_MAX_AGE: u64 = 60;
/// The sharer's own preview: its size and how often it changes.
const PREVIEW_MAX: (u32, u32) = (480, 270);
const PREVIEW_EVERY: Duration = Duration::from_millis(1000);

const DIRECT: &str = "direct:";

/// The session key of a share without a call.
pub fn direct_key(uri: &str) -> String {
    format!("{DIRECT}{}", crate::model::bare_uri(uri))
}

/// The peer of a share without a call.
pub fn direct_peer(key: &str) -> Option<&str> {
    key.strip_prefix(DIRECT)
}

pub enum Sharing {
    Off,
    /// Asking the portal; the user is picking a screen.
    Picking,
    /// `answered`: the peer said hello (always so in a call). `preview` shows the sharer
    /// what goes out.
    Copper { share: Share, preview: Option<Preview>, service: String, offered: Instant, answered: bool, accepted: bool },
    Portal { portal: PortalShare, input: String },
}

pub enum Viewing {
    Off,
    /// Without a call: an offer waiting for the user's yes.
    Asked { uri: String, service: String, device: String, token: String },
    /// Asking the sharer's daemon which device advertises the service.
    Querying { request: u32, uri: String, service: String, device: String, token: String },
    Opening { tunnel: String, token: String },
    On { viewer: Viewer, tunnel: String, accepted: bool },
}

pub struct Session {
    pub sharing: Sharing,
    pub viewing: Viewing,
    /// Why the last Copper attempt fell back, for the status line.
    pub note: Option<String>,
}

impl Default for Session {
    fn default() -> Self {
        Session { sharing: Sharing::Off, viewing: Viewing::Off, note: None }
    }
}

impl Session {
    pub fn sharing_label(&self) -> Option<&'static str> {
        match self.sharing {
            Sharing::Off => None,
            Sharing::Picking => Some("choosing a screen…"),
            Sharing::Copper { answered: false, .. } => Some("asking…"),
            Sharing::Copper { accepted: false, .. } => Some("offering desktop (Copper)…"),
            Sharing::Copper { accepted: true, .. } => Some("sharing desktop · Copper"),
            Sharing::Portal { .. } => Some("sharing screen · Jami"),
        }
    }
}

/// What the app must do after the controller handled something.
#[derive(Debug, PartialEq, Eq)]
pub enum After {
    Nothing,
    /// Fall back to the portal share for this call.
    Portal(String),
    /// Without a call, the peer is no Copper: call them (microphone off) and share there.
    Call(String),
    /// Without a call, a peer offers their desktop: ask the user.
    Asked(String),
}

#[derive(Default)]
pub struct Desk {
    pub sessions: HashMap<String, Session>,
}

fn send(account: &str, key: &str, msg: &DeskMsg) {
    let mut payloads = Details::new();
    payloads.insert(signal::MIME.into(), msg.encode());
    let sent = match direct_peer(key) {
        Some(uri) => copper_jami::send_account_message(account, uri, &payloads, false),
        None => copper_jami::send_call_message(account, key, &payloads),
    };
    if let Err(e) = sent {
        tracing::warn!(error = %e, "could not send a desk message");
    }
}

impl Desk {
    pub fn session(&mut self, call: &str) -> &mut Session {
        self.sessions.entry(call.to_owned()).or_default()
    }

    /// Say hello when a call becomes current.
    pub fn hello(&mut self, account: &str, call: &str) {
        send(account, call, &DeskMsg::Hello { v: signal::VERSION, share: copper_desk::share::available(), view: true });
    }

    /// Start sharing `source`: Copper's way if the peer can take it, else the portal (which
    /// asks the user what to share itself). `changed` runs on each new preview picture.
    #[allow(clippy::too_many_arguments)]
    pub fn start(
        &mut self,
        account: &str,
        call: &str,
        peer: &str,
        peer_copper: bool,
        source: Source,
        events: impl Fn(ShareEvent) + Send + Sync + 'static,
        changed: impl Fn() + Send + Sync + 'static,
    ) -> After {
        if !matches!(self.session(call).sharing, Sharing::Off) {
            return After::Nothing;
        }
        if !peer_copper {
            return After::Portal(call.to_owned());
        }
        if !copper_desk::share::available() {
            self.session(call).note = Some("not on Hyprland: using Jami's screen share".into());
            return After::Portal(call.to_owned());
        }
        match self.offer(account, call, peer, source, events, changed) {
            Ok(()) => After::Nothing,
            Err(e) => {
                tracing::warn!(error = %format!("{e:#}"), "Copper share failed; falling back");
                self.session(call).note = Some(format!("Copper share failed ({e}); using Jami's"));
                After::Portal(call.to_owned())
            }
        }
    }

    /// Share `source` with a peer without a call.
    pub fn start_direct(
        &mut self,
        account: &str,
        uri: &str,
        source: Source,
        events: impl Fn(ShareEvent) + Send + Sync + 'static,
        changed: impl Fn() + Send + Sync + 'static,
    ) -> After {
        let key = direct_key(uri);
        if !matches!(self.session(&key).sharing, Sharing::Off) {
            return After::Nothing;
        }
        if !copper_desk::share::available() {
            return After::Call(uri.to_owned());
        }
        match self.offer(account, &key, uri, source, events, changed) {
            Ok(()) => After::Nothing,
            Err(e) => {
                tracing::warn!(error = %format!("{e:#}"), "Copper share failed; calling instead");
                After::Call(uri.to_owned())
            }
        }
    }

    /// The user said yes to a share without a call.
    pub fn accept_offer(&mut self, account: &str, key: &str) {
        let s = self.session(key);
        let Viewing::Asked { uri, service, device, token } = std::mem::replace(&mut s.viewing, Viewing::Off) else { return };
        match copper_jami::query_peer_services(account, &uri) {
            Ok(request) => self.session(key).viewing = Viewing::Querying { request, uri, service, device, token },
            Err(_) => self.open(account, key, &uri, &device, &service, token),
        }
    }

    /// The user said no, or stopped watching a share without a call.
    pub fn decline_offer(&mut self, account: &str, key: &str) {
        let s = self.session(key);
        let asked = matches!(s.viewing, Viewing::Asked { .. });
        if let Viewing::Opening { tunnel, .. } | Viewing::On { tunnel, .. } = &s.viewing {
            let _ = copper_jami::close_tunnel(account, tunnel);
        }
        s.viewing = Viewing::Off;
        if asked {
            send(account, key, &DeskMsg::Decline { reason: "declined".into() });
        } else {
            send(account, key, &DeskMsg::Stop);
        }
    }

    fn offer(
        &mut self,
        account: &str,
        call: &str,
        peer: &str,
        source: Source,
        events: impl Fn(ShareEvent) + Send + Sync + 'static,
        changed: impl Fn() + Send + Sync + 'static,
    ) -> Result<()> {
        let token = signal::token();
        let share = Share::start(token.clone(), source.clone(), events)?;
        let service = copper_jami::expose_service(account, "copper-desk", share.port, &[peer])?;
        let msg = DeskMsg::Offer {
            v: signal::VERSION,
            service: service.clone(),
            device: copper_jami::device_id(account)?,
            uri: copper_jami::account_uri(account)?,
            token,
            output: share.screen.name.clone(),
            width: share.screen.width,
            height: share.screen.height,
            ts: signal::now(),
        };
        send(account, call, &msg);
        let answered = direct_peer(call).is_none();
        let preview = Preview::start(source, PREVIEW_MAX, PREVIEW_EVERY, changed)
            .map_err(|e| tracing::warn!(error = %e, "no share preview"))
            .ok();
        self.session(call).sharing = Sharing::Copper { share, preview, service, offered: Instant::now(), answered, accepted: false };
        Ok(())
    }

    /// Share another screen or window in a running Copper share.
    pub fn set_source(&mut self, key: &str, source: Source) -> Result<()> {
        match &mut self.session(key).sharing {
            Sharing::Copper { share, preview, .. } => {
                share.set_source(source.clone())?;
                if let Some(p) = preview {
                    p.set_source(source);
                }
                Ok(())
            }
            _ => anyhow::bail!("not sharing the Copper way"),
        }
    }

    /// What a running Copper share sends, and its preview.
    pub fn shared(&self, key: &str) -> Option<(&Share, Option<&Preview>)> {
        match &self.sessions.get(key)?.sharing {
            Sharing::Copper { share, preview, .. } => Some((share, preview.as_ref())),
            _ => None,
        }
    }

    /// The portal answered: share its stream as the call's video.
    pub fn portal_ready(&mut self, account: &str, call: &str, portal: Result<PortalShare>) {
        let s = self.session(call);
        let portal = match portal {
            Ok(p) => p,
            Err(e) => {
                s.sharing = Sharing::Off;
                s.note = Some(format!("screen share cancelled ({e})"));
                return;
            }
        };
        // Open the source first, as the Qt client does, so the daemon takes the fd now.
        let input = copper_jami::open_video_input(&portal.resource).unwrap_or_default();
        let mut media = copper_jami::current_media(account, call).unwrap_or_default();
        match media.iter_mut().find(|m| m.get("MEDIA_TYPE").map(String::as_str) == Some(copper_jami::VIDEO)) {
            Some(v) => {
                v.insert("SOURCE".into(), portal.resource.clone());
                v.insert("MUTED".into(), "false".into());
                v.insert("ENABLED".into(), "true".into());
            }
            None => media.push(copper_jami::media(copper_jami::VIDEO, "video_0", &portal.resource, false)),
        }
        copper_jami::choose_encoding(true);
        if let Err(e) = copper_jami::request_media_change(account, call, &media) {
            s.note = Some(format!("could not share: {e}"));
        }
        s.sharing = Sharing::Portal { portal, input };
    }

    pub fn picking(&mut self, call: &str) {
        self.session(call).sharing = Sharing::Picking;
    }

    /// Stop sharing. `camera` is the source to put back for a portal share (empty: none).
    pub fn stop(&mut self, account: &str, call: &str, camera: &str, camera_muted: bool) {
        let s = self.session(call);
        match std::mem::replace(&mut s.sharing, Sharing::Off) {
            Sharing::Copper { share, service, .. } => {
                send(account, call, &DeskMsg::Stop);
                let _ = copper_jami::remove_service(account, &service);
                drop(share);
            }
            Sharing::Portal { portal, input } => {
                let mut media = copper_jami::current_media(account, call).unwrap_or_default();
                if let Some(v) = media.iter_mut().find(|m| m.get("SOURCE").is_some_and(|s| s.starts_with("display://"))) {
                    v.insert("SOURCE".into(), camera.into());
                    v.insert("MUTED".into(), camera_muted.to_string());
                }
                copper_jami::choose_encoding(false);
                let _ = copper_jami::request_media_change(account, call, &media);
                if !input.is_empty() {
                    let _ = copper_jami::close_video_input(&input);
                }
                drop(portal);
            }
            Sharing::Off | Sharing::Picking => {}
        }
    }

    /// A call ended: drop everything it had.
    pub fn end(&mut self, account: &str, call: &str) {
        if let Some(mut s) = self.sessions.remove(call) {
            if let Sharing::Copper { service, .. } = &s.sharing {
                let _ = copper_jami::remove_service(account, service);
            }
            if let Viewing::Opening { tunnel, .. } | Viewing::On { tunnel, .. } = &s.viewing {
                let _ = copper_jami::close_tunnel(account, tunnel);
            }
            s.sharing = Sharing::Off;
            s.viewing = Viewing::Off;
        }
    }

    /// An in-call message from the peer. Returns true for a `Hello` (with its abilities).
    pub fn message(&mut self, account: &str, call: &str, peer: &str, msg: DeskMsg) -> (Option<(bool, bool)>, After) {
        match msg {
            DeskMsg::Hello { share, view, .. } => {
                if let Sharing::Copper { answered, .. } = &mut self.session(call).sharing {
                    *answered = true;
                }
                return (Some((share, view)), After::Nothing);
            }
            DeskMsg::Offer { service, device, uri, token, ts, .. } if direct_peer(call).is_some() => {
                if signal::now().saturating_sub(ts) > OFFER_MAX_AGE {
                    return (None, After::Nothing);
                }
                let s = self.session(call);
                if let Viewing::Opening { tunnel, .. } | Viewing::On { tunnel, .. } = &s.viewing {
                    let _ = copper_jami::close_tunnel(account, tunnel);
                }
                let uri = if uri.is_empty() { peer.to_owned() } else { uri };
                s.viewing = Viewing::Asked { uri, service, device, token };
                // Tell the sharer a Copper is here, so it waits for the user's answer.
                send(account, call, &DeskMsg::Hello { v: signal::VERSION, share: copper_desk::share::available(), view: true });
                return (None, After::Asked(call.to_owned()));
            }
            DeskMsg::Offer { service, device, uri, token, .. } => {
                let s = self.session(call);
                if let Viewing::Opening { tunnel, .. } | Viewing::On { tunnel, .. } = &s.viewing {
                    let _ = copper_jami::close_tunnel(account, tunnel);
                }
                s.viewing = Viewing::Off;
                let uri = if uri.is_empty() { peer.to_owned() } else { uri };
                // The daemon names the device that advertises the service (the id format
                // it wants); the offer's device is the fallback.
                match copper_jami::query_peer_services(account, &uri) {
                    Ok(request) => self.session(call).viewing = Viewing::Querying { request, uri, service, device, token },
                    Err(_) => self.open(account, call, &uri, &device, &service, token),
                }
            }
            DeskMsg::Accept => {
                if let Sharing::Copper { accepted, .. } = &mut self.session(call).sharing {
                    *accepted = true;
                }
            }
            DeskMsg::Decline { reason } if direct_peer(call).is_some() => {
                if matches!(self.session(call).sharing, Sharing::Copper { .. }) {
                    self.stop(account, call, "", true);
                    if reason == "declined" {
                        self.session(call).note = Some("they declined the share".into());
                    } else {
                        self.session(call).note = Some(format!("they could not view ({reason}); calling instead"));
                        return (None, After::Call(direct_peer(call).unwrap_or_default().to_owned()));
                    }
                }
            }
            DeskMsg::Decline { reason } => {
                if matches!(self.session(call).sharing, Sharing::Copper { .. }) {
                    self.stop(account, call, "", true);
                    self.session(call).note = Some(format!("peer could not view ({reason}); using Jami's share"));
                    return (None, After::Portal(call.to_owned()));
                }
            }
            DeskMsg::Stop => {
                // Without a call the viewer's Stop ends the share too.
                if direct_peer(call).is_some() && matches!(self.session(call).sharing, Sharing::Copper { .. }) {
                    self.stop(account, call, "", true);
                    self.session(call).note = Some("they stopped watching".into());
                }
                let s = self.session(call);
                if let Viewing::Opening { tunnel, .. } | Viewing::On { tunnel, .. } = &s.viewing {
                    let _ = copper_jami::close_tunnel(account, tunnel);
                }
                s.viewing = Viewing::Off;
            }
        }
        (None, After::Nothing)
    }

    fn open(&mut self, account: &str, call: &str, uri: &str, device: &str, service: &str, token: String) {
        tracing::info!(%uri, %device, %service, "opening the desktop-share tunnel");
        match copper_jami::open_tunnel(account, uri, device, service, "copper-desk") {
            Ok(tunnel) => self.session(call).viewing = Viewing::Opening { tunnel, token },
            Err(e) => {
                self.session(call).viewing = Viewing::Off;
                send(account, call, &DeskMsg::Decline { reason: e.to_string() });
            }
        }
    }

    /// The peer's service list arrived: open the tunnel to the advertising device.
    pub fn peer_services(&mut self, account: &str, request: u32, peer: &str, services: &str) {
        let list: Vec<serde_json::Value> = serde_json::from_str(services).unwrap_or_default();
        let found = self.sessions.iter().find_map(|(call, s)| match &s.viewing {
            Viewing::Querying { request: r, uri, service, device, token }
                if *r == request || (request == 0 && crate::model::bare_uri(uri) == crate::model::bare_uri(peer)) =>
            {
                let advertised = list
                    .iter()
                    .find(|v| v.get("id").and_then(|i| i.as_str()) == Some(service.as_str()))
                    .and_then(|v| v.get("device").and_then(|d| d.as_str()))
                    .filter(|d| !d.is_empty())
                    .map(str::to_owned);
                Some((call.clone(), uri.clone(), advertised.unwrap_or_else(|| device.clone()), service.clone(), token.clone()))
            }
            _ => None,
        });
        if let Some((call, uri, device, service, token)) = found {
            self.open(account, &call, &uri, &device, &service, token);
        }
    }

    /// The tunnel to a sharer is up: start viewing through it.
    pub fn tunnel_opened(&mut self, tunnel_id: &str, port: u16, changed: impl Fn() + Send + Sync + 'static) {
        for s in self.sessions.values_mut() {
            if let Viewing::Opening { tunnel, token } = &s.viewing {
                if tunnel == tunnel_id {
                    let (tunnel, token) = (tunnel.clone(), token.clone());
                    s.viewing = match Viewer::start(port, token, changed) {
                        Ok(viewer) => Viewing::On { viewer, tunnel, accepted: false },
                        Err(e) => {
                            s.note = Some(format!("cannot view: {e}"));
                            Viewing::Off
                        }
                    };
                    return;
                }
            }
        }
    }

    pub fn tunnel_closed(&mut self, account: &str, tunnel_id: &str, reason: &str) -> Option<String> {
        for (call, s) in self.sessions.iter_mut() {
            let ours = matches!(&s.viewing, Viewing::Opening { tunnel, .. } | Viewing::On { tunnel, .. } if tunnel == tunnel_id);
            if ours {
                let never_shown = matches!(s.viewing, Viewing::Opening { .. } | Viewing::On { accepted: false, .. });
                s.viewing = Viewing::Off;
                if never_shown {
                    send(account, call, &DeskMsg::Decline { reason: reason.to_owned() });
                }
                return Some(call.clone());
            }
        }
        None
    }

    /// Housekeeping on each UI tick: accept once pictures flow, fall back on silence.
    pub fn tick(&mut self, account: &str) -> Vec<After> {
        let mut out = Vec::new();
        let calls: Vec<String> = self.sessions.keys().cloned().collect();
        for call in calls {
            let s = self.session(&call);
            if let Viewing::On { viewer, accepted, .. } = &mut s.viewing {
                let st = viewer.state.lock().unwrap();
                if !*accepted && st.picture.is_some() {
                    *accepted = true;
                    drop(st);
                    send(account, &call, &DeskMsg::Accept);
                } else if let Some(why) = st.ended.clone() {
                    let never_shown = st.picture.is_none();
                    drop(st);
                    s.viewing = Viewing::Off;
                    if never_shown {
                        send(account, &call, &DeskMsg::Decline { reason: why });
                    }
                }
            }
            let s = self.session(&call);
            if let Some(uri) = direct_peer(&call).map(str::to_owned) {
                match &s.sharing {
                    Sharing::Copper { offered, answered: false, .. } if offered.elapsed() > HELLO_TIMEOUT => {
                        self.stop(account, &call, "", true);
                        self.session(&call).note = Some("no Copper there; calling instead".into());
                        out.push(After::Call(uri));
                    }
                    Sharing::Copper { offered, accepted: false, .. } if offered.elapsed() > ASK_TIMEOUT => {
                        self.stop(account, &call, "", true);
                        self.session(&call).note = Some("no answer to the share".into());
                    }
                    _ => {}
                }
                continue;
            }
            if let Sharing::Copper { offered, accepted: false, .. } = &s.sharing {
                if offered.elapsed() > ACCEPT_TIMEOUT {
                    self.stop(account, &call, "", true);
                    self.session(&call).note = Some("no answer to the Copper share; using Jami's".into());
                    out.push(After::Portal(call.clone()));
                }
            }
        }
        out
    }

    /// Shares without a call that are over: (peer uri, why), removed from the sessions.
    pub fn reap_direct(&mut self) -> Vec<(String, Option<String>)> {
        let done: Vec<String> = self
            .sessions
            .iter()
            .filter(|(k, s)| direct_peer(k).is_some() && matches!(s.sharing, Sharing::Off) && matches!(s.viewing, Viewing::Off))
            .map(|(k, _)| k.clone())
            .collect();
        done.into_iter()
            .filter_map(|k| self.sessions.remove(&k).map(|s| (direct_peer(&k).unwrap_or_default().to_owned(), s.note)))
            .collect()
    }

    /// Shares without a call that are running or asked: their keys.
    pub fn direct_sessions(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.sessions.keys().filter(|k| direct_peer(k).is_some()).cloned().collect();
        keys.sort();
        keys
    }

    pub fn viewer(&self, call: &str) -> Option<&Viewer> {
        match &self.sessions.get(call)?.viewing {
            Viewing::On { viewer, .. } => Some(viewer),
            _ => None,
        }
    }
}
