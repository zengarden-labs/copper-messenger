//! What the Flutter app calls. Functions run on flutter_rust_bridge's worker threads
//! and are `Future`s in Dart; libjami's signals arrive on the stream [`start`] returns.

use std::sync::{Mutex, OnceLock};

use anyhow::{anyhow, bail, Context, Result};
use copper_jami::{Event, SwarmMessage};

use crate::frb_generated::StreamSink;

/// Where libjami keeps its files on the phone, and the name other devices see.
pub struct AppPaths {
    pub files: String,
    pub config: String,
    pub cache: String,
    pub device: String,
}

pub struct Message {
    pub id: String,
    /// libjami's kind: `text/plain`, `application/data-transfer+json`, `member`, …
    pub kind: String,
    pub author: String,
    pub text: String,
    /// Seconds since the epoch.
    pub timestamp: i64,
    /// The file a `application/data-transfer+json` message carries (none once withdrawn).
    pub file: Option<FileRef>,
    /// The message this one answers (the desktop's transcript answers its voice message).
    pub reply_to: String,
    /// How far it got with each member (Jami id), libjami's states: 1 sending, 2 on their
    /// device, 3 read, 4 failed; the author included.
    pub status: std::collections::HashMap<String, i32>,
    /// The emojis put on it.
    pub reactions: Vec<Reaction>,
    /// Set when this message is itself a reaction (on that message): not shown as one.
    pub react_to: String,
    /// Its author changed the text (libjami keeps the texts it replaced).
    pub edited: bool,
    /// Set when this message is itself an edit (of that message): not shown as one.
    pub edit_of: String,
}

/// An emoji someone put on a message; `id` is the reaction's own message (taking it back
/// empties that one, [`unreact`]).
pub struct Reaction {
    pub id: String,
    pub author: String,
    pub emoji: String,
}

impl Reaction {
    fn of(r: &copper_jami::Details) -> Option<Self> {
        Some(Reaction {
            id: r.get("id")?.clone(),
            author: bare(r.get("author").map(String::as_str).unwrap_or("")).into(),
            emoji: r.get("body").filter(|b| !b.is_empty())?.clone(),
        })
    }
}

pub struct FileRef {
    /// libjami's file id (`<hash>_<time>.<ext>` for most).
    pub id: String,
    pub name: String,
    pub size: u64,
    /// Where it is on this phone, empty until downloaded (or when sent from elsewhere).
    pub path: String,
}

impl Message {
    fn of(account: &str, conversation: &str, m: &SwarmMessage) -> Self {
        let file = (m.kind == "application/data-transfer+json")
            .then(|| m.body.get("fileId").filter(|f| !f.is_empty()))
            .flatten()
            .map(|id| FileRef {
                path: saved_file(account, conversation, id).unwrap_or_default(),
                id: id.clone(),
                name: m.body.get("displayName").cloned().unwrap_or_default(),
                size: m.body.get("totalSize").and_then(|s| s.parse().ok()).unwrap_or(0),
            });
        Message {
            id: m.id.clone(),
            kind: m.kind.clone(),
            author: m.author().into(),
            text: m.text().into(),
            timestamp: m.timestamp(),
            file,
            reply_to: m.body.get("reply-to").cloned().unwrap_or_default(),
            status: m.status.iter().map(|(k, v)| (bare(k).to_owned(), *v)).collect(),
            reactions: m.reactions.iter().filter_map(Reaction::of).collect(),
            react_to: m.body.get("react-to").cloned().unwrap_or_default(),
            edited: !m.editions.is_empty(),
            edit_of: m.body.get("edit").cloned().unwrap_or_default(),
        }
    }
}

/// Where [`download`] puts a conversation's file: `<files>/downloads/<conversation>/<id>`
/// (the id keeps the extension). A fixed place under the app's folder, as on iOS the
/// folder's absolute path changes with each install and libjami's links would go stale.
fn download_path(conversation: &str, file_id: &str) -> Option<std::path::PathBuf> {
    let name = std::path::Path::new(file_id).file_name()?;
    Some(std::path::Path::new(FILES.get()?).join("downloads").join(conversation).join(name))
}

/// A file of a conversation on this phone: downloaded here, or linked by libjami in its
/// conversation folder (a hard link for one sent from this phone, a symbolic link to a
/// download), as the desktop's `saved_file`.
fn saved_file(account: &str, conversation: &str, file_id: &str) -> Option<String> {
    if let Some(p) = download_path(conversation, file_id).filter(|p| p.is_file()) {
        return Some(p.to_string_lossy().into_owned());
    }
    let link = std::path::Path::new(FILES.get()?).join(account).join("conversation_data").join(conversation).join(file_id);
    let p = match std::fs::read_link(&link) {
        Ok(target) => target.is_file().then_some(target)?,
        Err(_) => link.is_file().then_some(link)?,
    };
    Some(p.to_string_lossy().into_owned())
}

/// libjami's signals the app uses; the rest are dropped here.
pub enum CopperEvent {
    AccountsChanged,
    /// Joining with a scanned code ([`join`]).
    Joining { step: JoinStep, detail: String },
    /// Sending the account to a new device ([`add_device`]): `done` with an empty `error`
    /// when it has it.
    DeviceAdded { account: String, done: bool, error: String },
    Registration { account: String, state: String },
    ConversationReady { account: String, conversation: String },
    /// Someone asks to talk (a contact request or an invitation to a group): see [`requests`].
    ConversationRequest { account: String, conversation: String, from: String },
    ConversationRemoved { account: String, conversation: String },
    Loaded { account: String, conversation: String, messages: Vec<Message> },
    Message { account: String, conversation: String, message: Message },
    /// A message changed (edited, reacted to, its file withdrawn).
    Updated { account: String, conversation: String, message: Message },
    /// Member `from` started or stopped writing in a conversation.
    Composing { account: String, conversation: String, from: String, composing: bool },
    /// Someone put an emoji on `message`.
    Reacted { account: String, conversation: String, message: String, reaction: Reaction },
    /// Reaction `reaction` (its id) on `message` was taken back.
    Unreacted { account: String, conversation: String, message: String, reaction: String },
    /// Message `message` got as far as `state` with member `peer` (see [`Message::status`]).
    Status { account: String, conversation: String, peer: String, message: String, state: i32 },
    /// A file moved on; `path` is where it is once `Done`.
    Transfer { account: String, conversation: String, interaction: String, file: String, state: TransferState, path: String },
    /// A name server's answer: `state` 0 found, 1 not valid, 2 not found, 3 no answer
    /// (`query` is what was asked).
    NameFound { account: String, query: String, state: i32, address: String, name: String },
    /// A peer's profile arrived: the name and picture in its vCard (either may be empty).
    Profile { account: String, uri: String, name: String, photo: String },
    /// A message straight from a device (`from`: its Jami id), MIME type to payload; your
    /// desktop sends its theme this way (`application/x-copper-theme+json`).
    AccountMessage { account: String, from: String, payloads: std::collections::HashMap<String, String> },
    /// Someone calls (`from`: their Jami id; `video`: the call offers video).
    IncomingCall { account: String, call: String, from: String, video: bool },
    /// A call's state, libjami's words: INCOMING, CONNECTING, RINGING, CURRENT, HOLD,
    /// BUSY, FAILURE, HUNGUP, OVER, INACTIVE.
    CallState { account: String, call: String, state: String },
    /// Decoded video to show: sink `id` (the peer's video, or `camera://…`), its size
    /// upright; again when the size changes. Android draws it into a texture (Video.kt).
    Video { id: String, width: i64, height: i64 },
    /// Sink `id` stopped.
    VideoStopped { id: String },
}

fn event(e: Event) -> Option<CopperEvent> {
    Some(match e {
        // A device linked, renamed or revoked: the account (and its devices) read again.
        Event::AccountsChanged | Event::KnownDevices { .. } => CopperEvent::AccountsChanged,
        Event::Registration { account, state } => CopperEvent::Registration { account, state },
        Event::ConversationReady { account, conversation } => CopperEvent::ConversationReady { account, conversation },
        Event::AddDevice { account, op, state, detail } => {
            // The person scanned that device's code: no second question.
            if state == copper_jami::AUTH_AUTHENTICATING {
                let _ = copper_jami::confirm_add_device(&account, op);
            }
            CopperEvent::DeviceAdded { account, done: state == copper_jami::AUTH_DONE, error: detail.get("error").cloned().unwrap_or_default() }
        }
        Event::ConversationRequest { account, conversation, metadata } if metadata.get("title").is_some_and(|t| copper_jami::join::is_join(t)) => {
            // A device joining with the code another device of ours shows: its business.
            let _ = (account, conversation);
            return None;
        }
        Event::ConversationRequest { account, conversation, metadata } => {
            let from = bare(metadata.get("from").map(String::as_str).unwrap_or("")).into();
            CopperEvent::ConversationRequest { account, conversation, from }
        }
        Event::TrustRequest { account, conversation, from } => {
            CopperEvent::ConversationRequest { account, conversation, from: bare(&from).into() }
        }
        Event::ConversationRemoved { account, conversation } => {
            CopperEvent::ConversationRemoved { account, conversation }
        }
        Event::SwarmLoaded { account, conversation, messages, .. } => {
            let messages = messages.iter().map(|m| Message::of(&account, &conversation, m)).collect();
            CopperEvent::Loaded { account, conversation, messages }
        }
        Event::MessageReceived { account, conversation, message } => {
            let message = Message::of(&account, &conversation, &message);
            CopperEvent::Message { account, conversation, message }
        }
        Event::MessageUpdated { account, conversation, message } => {
            let message = Message::of(&account, &conversation, &message);
            CopperEvent::Updated { account, conversation, message }
        }
        Event::Composing { account, conversation, from, composing } => {
            CopperEvent::Composing { account, conversation, from: bare(&from).into(), composing }
        }
        Event::ReactionAdded { account, conversation, message, reaction } => {
            CopperEvent::Reacted { account, conversation, message, reaction: Reaction::of(&reaction)? }
        }
        Event::ReactionRemoved { account, conversation, message, reaction } => {
            CopperEvent::Unreacted { account, conversation, message, reaction }
        }
        Event::MessageStatus { account, conversation, peer, message, state } => {
            CopperEvent::Status { account, conversation, peer: bare(&peer).into(), message, state: state as i32 }
        }
        Event::Transfer { account, conversation, interaction, file, code } => {
            let path = if code == 6 { saved_file(&account, &conversation, &file).unwrap_or_default() } else { String::new() };
            CopperEvent::Transfer { account, conversation, interaction, file, state: TransferState::of(code), path }
        }
        Event::NameFound { account, query, state, address, name } => {
            CopperEvent::NameFound { account, query, state: state as i32, address, name }
        }
        Event::AccountMessage { account, from, payloads } => {
            CopperEvent::AccountMessage { account, from: bare(&from).into(), payloads: payloads.into_iter().collect() }
        }
        Event::IncomingCall { account, call, from, media } => {
            let video = media.iter().any(|m| m.get("MEDIA_TYPE").map(String::as_str) == Some(copper_jami::VIDEO));
            CopperEvent::IncomingCall { account, call, from: bare(&from).into(), video }
        }
        Event::CallState { account, call, state, .. } => CopperEvent::CallState { account, call, state },
        Event::DecodingStarted { id, width, height, .. } => CopperEvent::Video { id, width, height },
        Event::DecodingStopped { id } => CopperEvent::VideoStopped { id },
        Event::ProfileReceived { account, from, vcard } => {
            let text = if !vcard.contains('\n') { std::fs::read_to_string(&vcard).unwrap_or_default() } else { vcard };
            let uri = bare(&from).to_owned();
            let name = vcard_name(&text).unwrap_or_default();
            let photo = vcard_photo(&text).and_then(|b| keep_photo(&uri, &b)).unwrap_or_default();
            if name.is_empty() && photo.is_empty() {
                return None;
            }
            CopperEvent::Profile { account, uri, name, photo }
        }
        _ => return None,
    })
}

/// libjami's `DataTransferEventCode`, as the app needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferState {
    /// Created, waiting for the other side, or moving.
    Going,
    Done,
    Failed,
}

impl TransferState {
    fn of(code: i64) -> Self {
        match code {
            6 => TransferState::Done,
            7..=11 => TransferState::Failed,
            _ => TransferState::Going,
        }
    }
}

/// The Dart side listening now. Flutter may start a new Dart side in the same process
/// (Android recreating the activity) while libjami keeps running: the new one takes over.
static EVENTS: Mutex<Option<StreamSink<CopperEvent>>> = Mutex::new(None);
/// libjami's "files" folder, where each account keeps its peers' vCards.
static FILES: OnceLock<String> = OnceLock::new();
/// libjami's cache folder; decoded voice messages go in its `voice` folder.
static CACHE: OnceLock<String> = OnceLock::new();

/// `ring:<id>@<device>` → `<id>`.
fn bare(uri: &str) -> &str {
    let u = uri.strip_prefix("ring:").unwrap_or(uri);
    u.split('@').next().unwrap_or(u)
}

/// The display name inside a vCard (`FN:` or `FN;…:`), as the desktop's model.rs reads it.
/// The picture of a vCard (`PHOTO;ENCODING=BASE64;TYPE=…:<data>`, folded or not), as the
/// desktop reads it (crates/copper: avatar::vcard_photo).
fn vcard_photo(vcard: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    let mut lines = vcard.lines().peekable();
    while let Some(line) = lines.next() {
        if !line.to_ascii_uppercase().starts_with("PHOTO") {
            continue;
        }
        let (head, data) = line.split_once(':')?;
        // A URI photo (`VALUE=URI`) is not something we fetch.
        if head.to_ascii_uppercase().contains("VALUE=URI") || data.starts_with("http") {
            return None;
        }
        let mut b64 = data.trim().to_owned();
        // Folded lines continue with a space or a tab.
        while let Some(next) = lines.peek() {
            if next.starts_with(' ') || next.starts_with('\t') {
                b64.push_str(next.trim());
                lines.next();
            } else {
                break;
            }
        }
        let b64: String = b64.chars().filter(|c| !c.is_whitespace() && *c != '=').map(|c| match c {
            '-' => '+',
            '_' => '/',
            c => c,
        }).collect();
        let bytes = base64::engine::general_purpose::STANDARD_NO_PAD.decode(b64).ok()?;
        return (bytes.len() > 16).then_some(bytes);
    }
    None
}

/// Keep a peer's picture as `<files>/../avatars/<uri>-<hash>.<png|jpg>`, for Flutter to
/// show: the name changes with the picture (images are cached by path) and the older ones
/// of that peer go. Its path, or None when it is no picture we can show.
fn keep_photo(uri: &str, bytes: &[u8]) -> Option<String> {
    let ext = match image::guess_format(bytes).ok()? {
        image::ImageFormat::Png => "png",
        image::ImageFormat::Jpeg => "jpg",
        _ => return None,
    };
    let dir = std::path::Path::new(FILES.get()?).parent()?.join("avatars");
    std::fs::create_dir_all(&dir).ok()?;
    let hash = bytes.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3));
    let name = format!("{uri}-{hash:016x}.{ext}");
    let path = dir.join(&name);
    if !path.exists() {
        std::fs::write(&path, bytes).ok()?;
        for e in std::fs::read_dir(&dir).ok()?.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with(&format!("{uri}-")) && n != name {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    Some(path.to_string_lossy().into_owned())
}

fn vcard_name(vcard: &str) -> Option<String> {
    vcard
        .lines()
        .find_map(|l| {
            let (key, value) = l.split_once(':')?;
            key.split(';').next()?.eq_ignore_ascii_case("FN").then(|| value.trim().to_owned())
        })
        .filter(|n| !n.is_empty())
}

/// libjami's signals, from [`start`] on; replaces an earlier listener. Call before [`start`].
pub fn events(sink: StreamSink<CopperEvent>) {
    *EVENTS.lock().unwrap_or_else(|e| e.into_inner()) = Some(sink);
}

/// The phones: libjami's own audio for calls (AAudio on Android, its CoreAudio layer with
/// VoiceProcessingIO on iOS, which also sets up the audio session), and video: the app's
/// camera feeds libjami (Android: Video.kt and copper-jami's `android_video.cpp`; iOS:
/// AppDelegate.swift and `ios_video.cpp`).
#[cfg(any(target_os = "android", target_os = "ios"))]
const LOCAL_MEDIA: u16 = 0;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const LOCAL_MEDIA: u16 = copper_jami::flags::NO_LOCAL_MEDIA;

/// Start libjami with its folders; returns once it runs (at once when it already does).
pub fn start(paths: AppPaths) -> Result<()> {
    if copper_jami::running() {
        return Ok(());
    }
    for d in [&paths.files, &paths.config, &paths.cache] {
        std::fs::create_dir_all(d).with_context(|| format!("cannot make {d}"))?;
    }
    let _ = FILES.set(paths.files.clone());
    let _ = CACHE.set(paths.cache.clone());
    #[cfg(any(target_os = "android", target_os = "ios"))]
    copper_jami::set_app_paths(&paths.files, &paths.config, &paths.cache, &paths.device)?;
    copper_jami::start(LOCAL_MEDIA, |e| {
        joining(Some(&e));
        if let Event::MediaChangeRequested { account, call, media } = &e {
            answer_media_change(account, call, media);
            return;
        }
        if let Event::CallState { call, state, .. } = &e {
            if matches!(state.as_str(), "HUNGUP" | "OVER" | "FAILURE" | "BUSY") {
                cameras().remove(call);
            }
        }
        if let Some(e) = event(e) {
            if let Some(sink) = EVENTS.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                let _ = sink.add(e);
            }
        }
    })?;
    // libjami's own log, for finding out what went wrong on a phone (`jami.log` in the
    // cache folder; started again past 5 MB).
    let log = std::path::Path::new(&paths.cache).join("jami.log");
    if std::fs::metadata(&log).map(|m| m.len() > 5 << 20).unwrap_or(false) {
        let _ = std::fs::remove_file(&log);
    }
    let _ = copper_jami::log_to_file(&log.to_string_lossy());
    #[cfg(target_os = "android")]
    let _ = copper_jami::log_to_system();
    // A daemon call that never returns: written down, and after a minute the app stops,
    // leaving a crash report with every thread (seen on the iPhone, 2026-12-17).
    copper_jami::watch_calls(&std::path::Path::new(&paths.cache).join("copper-stuck.log"), std::time::Duration::from_secs(60));
    for id in copper_jami::accounts().unwrap_or_default() {
        phone_settings(&id);
    }
    // iOS: the layer's default output (0, the loudspeaker) is forced; 3 ("receiver", no
    // override) is the earpiece, or a headset when one is on. The app's speaker button
    // overrides it (AppDelegate.swift).
    #[cfg(target_os = "ios")]
    let _ = copper_jami::set_audio_output_device(3);
    // The iPhone's one camera for libjami, portrait (front or back is the app's choice).
    #[cfg(target_os = "ios")]
    copper_jami::ios_add_camera("camera", 720, 1280, 30)?;
    Ok(())
}

/// The same settings for a new account, given when it is created.
fn phone_details() -> copper_jami::Details {
    #[cfg(target_os = "android")]
    return copper_jami::dht_proxy_details();
    #[cfg(not(target_os = "android"))]
    copper_jami::Details::new()
}

/// Android keeps libjami running in the background: as a DHT node it kept the radio
/// awake and emptied the battery in a day, so it goes through the DHT proxy there.
fn phone_settings(account: &str) {
    #[cfg(target_os = "android")]
    if let Err(e) = copper_jami::use_dht_proxy(account) {
        eprintln!("copper: cannot turn the DHT proxy on for {account}: {e:#}");
    }
    #[cfg(not(target_os = "android"))]
    let _ = account;
}

pub struct Account {
    pub id: String,
    /// The Jami id (40 hex digits).
    pub uri: String,
    pub display_name: String,
    pub registered_name: String,
    /// libjami's registration state (`REGISTERED`, `TRYING`, `UNREGISTERED`, …).
    pub state: String,
    /// This device's id on the account.
    pub device_id: String,
    /// The account's devices (getKnownRingDevices), this one included.
    pub devices: Vec<Device>,
    /// The picture in our own profile (a file here), empty when there is none.
    pub photo: String,
}

pub struct Device {
    pub id: String,
    /// The name the device gave itself; empty when it never said.
    pub name: String,
}

/// A new account with this name (a new Jami id, its keys on this phone); returns its id.
pub fn create_account(name: String) -> Result<String> {
    copper_jami::create_account_with(name.trim(), &phone_details())
}

/// Ask for `name` as the account's username, for good; the answer comes with the
/// account's details once the name server has it.
pub fn register_name(account: String, name: String) -> Result<bool> {
    copper_jami::register_name(&account, name.trim())
}

/// The account sealed for the backup (`copper-backup`'s format), with `password` or none.
pub fn seal(account: String, label: String, password: String, scratch: String) -> Result<Vec<u8>> {
    if let Some(why) = copper_backup::weak(&password).filter(|_| !password.is_empty()) {
        bail!("password too weak: {why}, or leave it empty");
    }
    let uri = copper_jami::account_uri(&account)?;
    let file = std::path::Path::new(&scratch).join(format!("{uri}.gz"));
    let archive = copper_jami::export_archive(&account, &file.to_string_lossy()).and_then(|_| Ok(std::fs::read(&file)?));
    let _ = std::fs::remove_file(&file);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    copper_backup::seal(&archive?, &password, &uri, &label, now)
}

/// Copper's version.
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

/// Where [`join`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinStep {
    Finding,
    Receiving,
    /// The account is here (`detail`: its id).
    Done,
    /// `detail` says why.
    Failed,
}

static JOIN: Mutex<Option<copper_jami::join::Join>> = Mutex::new(None);

/// Joining, moved on by an event or by time. Not from inside libjami's signal: it calls
/// libjami, on a thread of its own.
fn joining(e: Option<&Event>) {
    static WAKE: std::sync::OnceLock<std::sync::mpsc::Sender<Option<Event>>> = std::sync::OnceLock::new();
    let relevant = matches!(e, None | Some(Event::Registration { .. } | Event::DeviceAuth { .. }));
    if !relevant {
        return;
    }
    let tx = WAKE.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<Option<Event>>();
        std::thread::spawn(move || {
            let mut last = None;
            loop {
                let e = match rx.recv_timeout(std::time::Duration::from_secs(1)) {
                    Ok(e) => e,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => None,
                    Err(_) => return,
                };
                let mut slot = JOIN.lock().unwrap_or_else(|e| e.into_inner());
                let Some(j) = slot.as_mut() else {
                    last = None;
                    continue;
                };
                match &e {
                    Some(e) => j.on_event(e),
                    None => j.tick(),
                }
                if last.as_ref() == Some(&j.step) {
                    continue;
                }
                last = Some(j.step.clone());
                use copper_jami::join::Step;
                let (step, detail, over) = match &j.step {
                    Step::Finding => (JoinStep::Finding, String::new(), false),
                    Step::Receiving => (JoinStep::Receiving, String::new(), false),
                    Step::Done(id) => (JoinStep::Done, id.clone(), true),
                    Step::Failed(why) => (JoinStep::Failed, why.clone(), true),
                };
                if over {
                    *slot = None;
                }
                drop(slot);
                if let Some(sink) = EVENTS.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                    let _ = sink.add(CopperEvent::Joining { step, detail });
                }
            }
        });
        tx
    });
    let _ = tx.send(e.cloned());
}

/// What a scanned code is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeKind {
    /// A device with the account shows it: this phone can join ([`join`]).
    Join,
    /// A new device shows it: this phone can send it its account ([`add_device`]).
    NewDevice,
    Other,
}

pub fn code_kind(code: String) -> CodeKind {
    if copper_jami::join::Code::parse(&code).is_some() {
        CodeKind::Join
    } else if code.trim().starts_with("jami-auth://") {
        CodeKind::NewDevice
    } else {
        CodeKind::Other
    }
}

/// Get the account of the device that shows `code`; [`CopperEvent::Joining`] tells the rest.
pub fn join(code: String) -> Result<()> {
    let code = copper_jami::join::Code::parse(&code).ok_or_else(|| anyhow!("this is not a Copper code"))?;
    cancel_join();
    let j = copper_jami::join::Join::start(code, &phone_details())?;
    *JOIN.lock().unwrap_or_else(|e| e.into_inner()) = Some(j);
    joining(None);
    Ok(())
}

pub fn cancel_join() {
    if let Some(j) = JOIN.lock().unwrap_or_else(|e| e.into_inner()).take() {
        j.cancel();
    }
}

/// Send this account to the new device whose code was scanned.
pub fn add_device(account: String, code: String) -> Result<()> {
    copper_jami::add_device(&account, &code).map(drop)
}

/// Take the account away from one of its devices.
pub fn revoke_device(account: String, device: String) -> Result<()> {
    copper_jami::revoke_device(&account, &device).map(drop)
}

/// The QR code in a camera picture: its brightness plane, `stride` bytes a row.
pub fn read_code(luma: Vec<u8>, width: u32, height: u32, stride: u32) -> Option<String> {
    let (w, h, s) = (width as usize, height as usize, stride as usize);
    if s < w || w == 0 || luma.len() < s * h.saturating_sub(1) + w {
        return None;
    }
    let mut img = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| luma[y * s + x]);
    img.detect_grids().into_iter().find_map(|g| g.decode().ok()).map(|(_, text)| text)
}

pub fn accounts() -> Result<Vec<Account>> {
    let busy = |id: &String| JOIN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|j| j.owns(id));
    copper_jami::accounts()?
        .into_iter()
        .filter(|id| !busy(id))
        .map(|id| {
            let d = copper_jami::account_details(&id)?;
            let v = copper_jami::volatile_details(&id).unwrap_or_default();
            let get = |m: &copper_jami::Details, k: &str| m.get(k).cloned().unwrap_or_default();
            let uri = get(&d, "Account.username").trim_start_matches("ring:").to_owned();
            let photo = FILES
                .get()
                .and_then(|f| std::fs::read_to_string(std::path::Path::new(f).join(&id).join("profile.vcf")).ok())
                .and_then(|v| vcard_photo(&v))
                .and_then(|b| keep_photo(&uri, &b))
                .unwrap_or_default();
            Ok(Account {
                photo,
                uri,
                display_name: get(&d, "Account.displayName"),
                registered_name: get(&v, "Account.registeredName"),
                state: get(&v, "Account.registrationStatus"),
                // The volatile details have it (as the desktop reads it); the stored ones
                // are empty or stale for an account restored or linked here.
                device_id: Some(get(&v, "Account.deviceID")).filter(|x| !x.is_empty()).unwrap_or_else(|| get(&d, "Account.deviceID")),
                devices: copper_jami::known_devices(&id)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(id, name)| Device { id, name })
                    .collect(),
                id,
            })
        })
        .collect()
}

/// Our profile, as contacts receive it: the name, and the picture (`photo`: a picture
/// file, made a 256 px square PNG; `-` takes it away; empty keeps it). `crop`: the square
/// chosen, `[x, y, side]` in the upright picture's pixels; empty takes the centre.
pub fn set_profile(account: String, name: String, photo: String, crop: Vec<u32>) -> Result<()> {
    match photo.as_str() {
        "" => copper_jami::update_profile(&account, &name),
        "-" => copper_jami::set_avatar(&account, &name, None),
        src => {
            use image::ImageDecoder;
            let mut decoder = image::ImageReader::open(src)?.with_guessed_format()?.into_decoder()?;
            let orientation = decoder.orientation()?;
            let mut img = image::DynamicImage::from_decoder(decoder)?;
            img.apply_orientation(orientation);
            let img = match crop[..] {
                [x, y, side] if side > 0 => {
                    let (w, h) = (img.width(), img.height());
                    let side = side.min(w).min(h);
                    let (x, y) = (x.min(w - side), y.min(h - side));
                    img.crop_imm(x, y, side, side).resize_exact(256, 256, image::imageops::FilterType::Lanczos3)
                }
                _ => img.resize_to_fill(256, 256, image::imageops::FilterType::Lanczos3),
            };
            let dir = std::path::Path::new(FILES.get().ok_or_else(|| anyhow!("not started"))?)
                .parent()
                .ok_or_else(|| anyhow!("no folder"))?
                .join("avatars");
            std::fs::create_dir_all(&dir)?;
            let png = dir.join(format!("me-{account}.png"));
            img.save_with_format(&png, image::ImageFormat::Png)?;
            copper_jami::set_avatar(&account, &name, Some(&png.to_string_lossy()))
        }
    }
}

/// What a backup file (`<jami id>.copperbk`) says about itself, before its password.
pub struct BackupInfo {
    pub account: String,
    pub label: String,
}

pub fn backup_info(data: Vec<u8>) -> Result<BackupInfo> {
    let (h, _, _) = copper_backup::header(&data)?;
    Ok(BackupInfo { account: h.account, label: h.label })
}

/// Decrypt a backup and add its account (a new device of it). `scratch` is a private
/// folder for the archive while libjami reads it. Returns the account's local id; the
/// error is "wrong password" when it is.
pub fn restore(data: Vec<u8>, password: String, scratch: String) -> Result<String> {
    let (h, archive) = match copper_backup::open(&data, &password) {
        Ok(x) => x,
        Err(e) if e.downcast_ref::<copper_backup::WrongPassword>().is_some() => bail!("wrong password"),
        Err(e) => return Err(e),
    };
    std::fs::create_dir_all(&scratch)?;
    let path = std::path::Path::new(&scratch).join(format!("{}.gz", h.account));
    std::fs::write(&path, &archive)?;
    let id = copper_jami::import_archive_with(&path.to_string_lossy(), &phone_details());
    // libjami reads the archive while it loads the account, after addAccount returns.
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(30));
        let _ = std::fs::remove_file(path);
    });
    id
}

pub struct Conversation {
    pub id: String,
    /// The conversation's own title, empty when it has none.
    pub title: String,
    /// The members other than this account (Jami ids).
    pub peers: Vec<String>,
    /// Messages from the others since the last one read on any of this account's devices.
    pub unread: u32,
    /// The conversation's description: `copper channel · …` for a channel of @copper.
    pub description: String,
}

pub fn conversations(account: String) -> Result<Vec<Conversation>> {
    let me = copper_jami::account_details(&account)?.get("Account.username").cloned().unwrap_or_default();
    let me = me.trim_start_matches("ring:");
    copper_jami::conversations(&account)?
        .into_iter()
        .map(|id| {
            let infos = copper_jami::conversation_infos(&account, &id).unwrap_or_default();
            let members = copper_jami::conversation_members(&account, &id).unwrap_or_default();
            let read = members
                .iter()
                .find(|m| m.get("uri").map(String::as_str) == Some(me))
                .and_then(|m| m.get("lastDisplayed").cloned())
                .unwrap_or_default();
            let unread = copper_jami::count_interactions(&account, &id, &read, me).unwrap_or(0);
            let peers = members.into_iter().filter_map(|m| m.get("uri").cloned()).filter(|u| u != me).collect();
            Ok(Conversation {
                title: infos.get("title").cloned().unwrap_or_default(),
                description: infos.get("description").cloned().unwrap_or_default(),
                peers,
                unread,
                id,
            })
        })
        .collect()
}

pub struct PeerName {
    pub uri: String,
    /// Empty when the vCard has none.
    pub name: String,
    /// Their picture as a file (see [`keep_photo`]); empty when the vCard has none.
    pub photo: String,
}

/// The names and pictures in the peers' vCards libjami keeps
/// (`<account>/profiles/<base64 uri>.vcf`).
pub fn names(account: String) -> Vec<PeerName> {
    use base64::Engine;
    let Some(files) = FILES.get() else { return Vec::new() };
    let decode = |s: &str| {
        let s = s.trim_end_matches('=');
        base64::engine::general_purpose::STANDARD_NO_PAD.decode(s).or_else(|_| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(s)).ok()
    };
    // Every account's copies (`account`'s first): a contact sends its new profile to one
    // account's device and not yet to another's on the same phone; the newest one wins.
    let root = std::path::Path::new(files);
    let mut dirs = vec![root.join(&account).join("profiles")];
    for e in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let d = e.path().join("profiles");
        if d.is_dir() && !dirs.contains(&d) {
            dirs.push(d);
        }
    }
    let mut newest: std::collections::HashMap<String, (std::time::SystemTime, std::path::PathBuf)> = Default::default();
    for dir in dirs {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = e.path();
            let Some(uri) = path.file_stem().and_then(|s| s.to_str()).and_then(decode).and_then(|b| String::from_utf8(b).ok()) else {
                continue;
            };
            let uri = bare(&uri).to_owned();
            let at = e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
            if newest.get(&uri).is_none_or(|(t, _)| at > *t) {
                newest.insert(uri, (at, path));
            }
        }
    }
    newest
        .into_iter()
        .filter_map(|(uri, (_, path))| {
            let text = std::fs::read_to_string(&path).ok()?;
            let name = vcard_name(&text).unwrap_or_default();
            let photo = vcard_photo(&text).and_then(|b| keep_photo(&uri, &b)).unwrap_or_default();
            (!name.is_empty() || !photo.is_empty()).then_some(PeerName { uri, name, photo })
        })
        .collect()
}

/// Someone waiting for an answer: who, when, and the group's title when it is one.
pub struct Request {
    pub conversation: String,
    /// Their Jami id.
    pub from: String,
    /// Seconds since the epoch.
    pub received: i64,
    /// An invitation to a group (else a contact request).
    pub group: bool,
    /// The group's title, or the sender's name for a contact request: libjami fills a
    /// request's metadata from the vCard it carries (FN becomes `title`).
    pub title: String,
}

impl Request {
    fn of(r: &copper_jami::Details) -> Option<Self> {
        Some(Request {
            conversation: r.get("id").filter(|i| !i.is_empty())?.clone(),
            from: bare(r.get("from").map(String::as_str).unwrap_or("")).into(),
            received: r.get("received").and_then(|t| t.parse().ok()).unwrap_or(0),
            // A group's invitation carries its mode; a contact request (one-to-one) none.
            group: r.get("mode").is_some_and(|m| !m.is_empty() && m != "0"),
            title: r.get("title").cloned().unwrap_or_default(),
        })
    }
}

pub fn requests(account: String) -> Result<Vec<Request>> {
    Ok(copper_jami::conversation_requests(&account)?.iter().filter_map(Request::of).filter(|r| !copper_jami::join::is_join(&r.title)).collect())
}

/// Take a request: the conversation comes as [`CopperEvent::ConversationReady`].
pub fn accept(account: String, conversation: String) -> Result<()> {
    copper_jami::accept_request(&account, &conversation)
}

pub fn decline(account: String, conversation: String) -> Result<()> {
    copper_jami::decline_request(&account, &conversation)
}

/// Ask someone to talk (their Jami id): libjami starts the one-to-one conversation at
/// once (it shows with them as its peer) and sends the request; their messages come once
/// they accept.
pub fn add_contact(account: String, uri: String) -> Result<()> {
    copper_jami::add_contact(&account, bare(&uri))
}

/// A group with a title and these members (Jami ids), each invited; returns its id.
pub fn new_group(account: String, title: String, members: Vec<String>) -> Result<String> {
    let id = copper_jami::start_conversation(&account)?;
    let title = title.trim();
    if !title.is_empty() {
        let mut infos = copper_jami::Details::new();
        infos.insert("title".into(), title.into());
        copper_jami::update_conversation_infos(&account, &id, &infos)?;
    }
    for m in &members {
        copper_jami::add_member(&account, &id, bare(m))?;
    }
    Ok(id)
}

/// Ask for `n` messages back from message `from` (empty: the newest); they come as
/// [`CopperEvent::Loaded`].
pub fn load(account: String, conversation: String, from: String, n: u32) -> Result<u32> {
    copper_jami::load_conversation(&account, &conversation, &from, n)
}

/// The conversation is read up to `message` (the others see ✓✓ in colour, the account's
/// other devices take its count down).
pub fn mark_read(account: String, conversation: String, message: String) -> Result<()> {
    copper_jami::set_displayed(&account, &conversation, &message).map(drop)
}

/// Send a text, in answer to message `reply_to` (empty: to none).
pub fn send(account: String, conversation: String, text: String, reply_to: String) -> Result<()> {
    if text.trim().is_empty() {
        return Err(anyhow!("nothing to send"));
    }
    copper_jami::send_message(&account, &conversation, &text, &reply_to)
}

/// Change the text of our message `message`; an empty text deletes it (a file's message:
/// the file is withdrawn).
pub fn edit(account: String, conversation: String, message: String, text: String) -> Result<()> {
    copper_jami::edit_message(&account, &conversation, &message, &text)
}

/// Tell the others we are writing in a conversation (`on`), or stopped.
pub fn composing(account: String, conversation: String, on: bool) -> Result<()> {
    copper_jami::set_composing(&account, &conversation, on)
}

/// Remove contact `uri` (`block`: and refuse their messages, calls and requests); their
/// one-to-one chat goes from this device.
pub fn remove_contact(account: String, uri: String, block: bool) -> Result<()> {
    copper_jami::remove_contact(&account, &uri, block)
}

/// Leave a group and drop it from this device.
pub fn leave(account: String, conversation: String) -> Result<()> {
    copper_jami::remove_conversation(&account, &conversation).map(drop)
}

/// Invite contact `uri` into a group.
pub fn invite(account: String, conversation: String, uri: String) -> Result<()> {
    copper_jami::add_member(&account, &conversation, &uri)
}

/// Give a group a new title (every member sees it).
pub fn rename(account: String, conversation: String, title: String) -> Result<()> {
    let mut infos = copper_jami::Details::new();
    infos.insert("title".into(), title);
    copper_jami::update_conversation_infos(&account, &conversation, &infos)
}

/// Put `emoji` on `message`.
pub fn react(account: String, conversation: String, message: String, emoji: String) -> Result<()> {
    copper_jami::react(&account, &conversation, &message, &emoji)
}

/// Take back our reaction `reaction` (its id).
pub fn unreact(account: String, conversation: String, reaction: String) -> Result<()> {
    copper_jami::edit_message(&account, &conversation, &reaction, "")
}

/// Send a file (a copy the app made, e.g. a picked photo) into a conversation; it comes
/// back as a message, its progress as [`CopperEvent::Transfer`].
pub fn send_file(account: String, conversation: String, path: String) -> Result<()> {
    if !std::path::Path::new(&path).is_file() {
        bail!("no file at {path}");
    }
    copper_jami::send_file(&account, &conversation, &path)
}

/// A photo as it goes: its pixels turned the way its EXIF orientation says (the desktop
/// does not read that tag; iOS's picker keeps it on the JPEG it writes), at most
/// `max_side` pixels on its longer side, as a JPEG without the tag. Written to `dst`.
pub fn upright_photo(src: String, dst: String, max_side: u32) -> Result<()> {
    use image::ImageDecoder;
    let mut decoder = image::ImageReader::open(&src)?.with_guessed_format()?.into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut img = image::DynamicImage::from_decoder(decoder)?;
    img.apply_orientation(orientation);
    if img.width().max(img.height()) > max_side {
        img = img.resize(max_side, max_side, image::imageops::FilterType::Lanczos3);
    }
    let out = std::io::BufWriter::new(std::fs::File::create(&dst)?);
    img.to_rgb8().write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(out, 88))?;
    Ok(())
}

/// A voice message ready to play: a 16-bit .wav both phones play, its length and its
/// level bars (the loudest sample of each slice, the loudest slice 1).
pub struct Sound {
    pub wav: String,
    pub millis: i64,
    pub bars: Vec<f32>,
}

/// How many bars a voice message shows.
const BARS: usize = 36;

/// Decode a voice message once (into `<cache>/voice/<file id>.wav`) with libjami's
/// FFmpeg: iOS plays no Ogg Opus, which the desktop sends.
pub fn voice(path: String, file_id: String) -> Result<Sound> {
    let name = std::path::Path::new(&file_id).file_stem().context("a bad file id")?.to_string_lossy().into_owned();
    let dir = std::path::Path::new(CACHE.get().context("libjami not started")?).join("voice");
    let wav = dir.join(format!("{name}.wav"));
    if !wav.is_file() {
        std::fs::create_dir_all(&dir)?;
        let part = dir.join(format!("{name}.part.wav"));
        decode(&path, &part.to_string_lossy())?;
        std::fs::rename(&part, &wav)?;
    }
    sound(&wav)
}

#[cfg(any(target_os = "android", target_os = "ios"))]
fn decode(input: &str, output: &str) -> Result<()> {
    copper_jami::audio_to_wav(input, output)
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn decode(_: &str, _: &str) -> Result<()> {
    bail!("voice messages are decoded on the phones only")
}

/// Length and bars of a .wav from `audio.cpp` (a 44-byte header, then 16-bit PCM).
fn sound(wav: &std::path::Path) -> Result<Sound> {
    let data = std::fs::read(wav)?;
    if data.len() < 44 || &data[..4] != b"RIFF" || &data[36..40] != b"data" {
        bail!("not a wav from audio.cpp");
    }
    let channels = u16::from_le_bytes([data[22], data[23]]).max(1) as usize;
    let rate = u32::from_le_bytes([data[24], data[25], data[26], data[27]]).max(1) as i64;
    let samples: Vec<i16> = data[44..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
    let frames = samples.len() / channels;
    let per = (frames / BARS).max(1);
    let mut bars: Vec<f32> = (0..BARS)
        .map(|i| {
            let (from, to) = (i * per * channels, ((i + 1) * per * channels).min(samples.len()));
            samples.get(from..to).map_or(0, |s| s.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0)) as f32
        })
        .collect();
    let top = bars.iter().cloned().fold(0., f32::max);
    for b in &mut bars {
        *b = if top > 0. { (*b / top).max(0.08) } else { 0.3 };
    }
    Ok(Sound { wav: wav.to_string_lossy().into_owned(), millis: frames as i64 * 1000 / rate, bars })
}

/// Fetch a received file into the app's downloads ([`download_path`]); returns the path
/// it will be at once [`CopperEvent::Transfer`] says `Done` (at once when it already is).
pub fn download(account: String, conversation: String, interaction: String, file_id: String) -> Result<String> {
    let path = download_path(&conversation, &file_id).context("libjami not started or a bad file id")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let p = path.to_string_lossy().into_owned();
    if !path.is_file() && !copper_jami::download_file(&account, &conversation, &interaction, &file_id, &p)? {
        bail!("libjami refused the download");
    }
    Ok(p)
}

// ---- Calls --------------------------------------------------------------------

/// The calls whose camera is on: a peer's request to add or change media is answered
/// with the camera on or off as here.
fn cameras() -> std::sync::MutexGuard<'static, std::collections::BTreeSet<String>> {
    static CAMERAS: Mutex<std::collections::BTreeSet<String>> = Mutex::new(std::collections::BTreeSet::new());
    CAMERAS.lock().unwrap_or_else(|e| e.into_inner())
}

/// The camera libjami uses (the front one, Video.kt sets it), as a media source.
fn camera_source() -> String {
    match copper_jami::default_video_device() {
        Ok(d) if !d.is_empty() => format!("camera://{d}"),
        _ => String::new(),
    }
}

fn is_video(m: &copper_jami::Media) -> bool {
    m.get("MEDIA_TYPE").map(String::as_str) == Some(copper_jami::VIDEO)
}

/// The microphone, and the camera when `video` (on unless `camera_off`).
fn call_media(video: bool, camera_off: bool) -> Vec<copper_jami::Media> {
    let mut media = vec![copper_jami::media(copper_jami::AUDIO, "audio_0", "", false)];
    if video {
        let source = camera_source();
        media.push(copper_jami::media(copper_jami::VIDEO, "video_0", &source, camera_off || source.is_empty()));
    }
    media
}

/// The peer adds or changes media: take it, with our camera as it is.
fn answer_media_change(account: &str, call: &str, media: &[copper_jami::Media]) {
    let on = cameras().contains(call);
    let source = camera_source();
    let answer: Vec<_> = media
        .iter()
        .map(|m| {
            let mut a = m.clone();
            if is_video(m) {
                a.insert("SOURCE".into(), source.clone());
                a.insert("MUTED".into(), (!on || source.is_empty()).to_string());
            }
            a
        })
        .collect();
    let _ = copper_jami::answer_media_change(account, call, &answer);
}

/// Call `to` (a Jami id, or `swarm:<conversation>` for a group), with the camera when
/// `video`. Returns the call id; its progress comes as [`CopperEvent::CallState`].
pub fn place_call(account: String, to: String, video: bool) -> Result<String> {
    let id = copper_jami::place_call(&account, &to, &call_media(video, false))?;
    if id.is_empty() {
        bail!("the call could not start");
    }
    if video {
        cameras().insert(id.clone());
    }
    Ok(id)
}

/// Answer with the microphone, and the camera when `video`. An offered video (`offered`)
/// is taken either way: the peer's video shows, ours only when `video`.
pub fn accept_call(account: String, call: String, offered: bool, video: bool) -> Result<()> {
    if video {
        cameras().insert(call.clone());
    }
    copper_jami::accept_call(&account, &call, &call_media(offered || video, !video)).map(drop)
}

/// Our camera on or off in a call; an audio call gains a video stream.
pub fn camera(account: String, call: String, on: bool) -> Result<()> {
    if on {
        cameras().insert(call.clone());
    } else {
        cameras().remove(&call);
    }
    let media = copper_jami::current_media(&account, &call)?;
    if on && !media.iter().any(is_video) {
        let mut media = media;
        media.push(copper_jami::media(copper_jami::VIDEO, "video_0", &camera_source(), false));
        return copper_jami::request_media_change(&account, &call, &media).map(drop);
    }
    copper_jami::mute_local(&account, &call, copper_jami::VIDEO, !on).map(drop)
}

/// Send camera `device` (Video.kt's id, "0", "1", …) in the call instead.
pub fn switch_camera(account: String, call: String, device: String) -> Result<()> {
    let mut media = copper_jami::current_media(&account, &call)?;
    let source = format!("camera://{device}");
    for m in media.iter_mut().filter(|m| is_video(m)) {
        m.insert("SOURCE".into(), source.clone());
    }
    copper_jami::request_media_change(&account, &call, &media).map(drop)
}

pub fn refuse_call(account: String, call: String) -> Result<()> {
    copper_jami::refuse_call(&account, &call).map(drop)
}

pub fn hang_up(account: String, call: String) -> Result<()> {
    copper_jami::hang_up(&account, &call).map(drop)
}

/// The microphone off (`mute`) or on in a call.
pub fn mute(account: String, call: String, mute: bool) -> Result<()> {
    copper_jami::mute_local(&account, &call, copper_jami::AUDIO, mute).map(drop)
}

/// The app was woken (iOS's background refresh, or back from suspended): libjami
/// reconnects, and what came meanwhile arrives as events.
pub fn wake() -> Result<()> {
    copper_jami::connectivity_changed()
}

/// Ask the name server for a Jami id's username; it comes as [`CopperEvent::NameFound`].
pub fn lookup(account: String, uri: String) -> Result<()> {
    copper_jami::lookup_address(&account, &uri).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(id: &str, text: &str) -> SwarmMessage {
        let mut m = SwarmMessage { id: id.into(), kind: "text/plain".into(), ..Default::default() };
        m.body.insert("body".into(), text.into());
        m.body.insert("author".into(), "abc".into());
        m.body.insert("timestamp".into(), "1765300000".into());
        m
    }

    #[test]
    fn a_code_on_a_screen_is_read_and_told_apart() {
        let text = format!("copper-join://{}/{}", "a".repeat(40), "b".repeat(32));
        let code = qrcode::QrCode::new(&text).unwrap();
        let (n, cell, edge) = (code.width(), 5, 20);
        let (w, stride) = (n * cell + 2 * edge, n * cell + 2 * edge + 16);
        let mut luma = vec![230u8; stride * w];
        for (i, c) in code.to_colors().iter().enumerate() {
            if *c == qrcode::Color::Dark {
                for y in 0..cell {
                    for x in 0..cell {
                        luma[(edge + i / n * cell + y) * stride + edge + i % n * cell + x] = 25;
                    }
                }
            }
        }
        assert_eq!(read_code(luma, w as u32, w as u32, stride as u32), Some(text.clone()));
        assert_eq!(read_code(vec![128; 100], 100, 100, 100), None);
        assert_eq!(code_kind(text), CodeKind::Join);
        assert_eq!(code_kind("jami-auth://abc/123".into()), CodeKind::NewDevice);
        assert_eq!(code_kind("https://example.org".into()), CodeKind::Other);
    }

    #[test]
    fn signals_become_the_apps_events() {
        let e =
            event(Event::MessageReceived { account: "a".into(), conversation: "c".into(), message: msg("m1", "hi") });
        let Some(CopperEvent::Message { message, .. }) = e else { panic!("not a message") };
        assert_eq!((message.text.as_str(), message.author.as_str(), message.timestamp), ("hi", "abc", 1765300000));

        let e = event(Event::SwarmLoaded {
            request: 1,
            account: "a".into(),
            conversation: "c".into(),
            messages: vec![msg("m2", "a"), msg("m1", "b")],
        });
        let Some(CopperEvent::Loaded { messages, .. }) = e else { panic!("not loaded") };
        assert_eq!(messages.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["m2", "m1"]);

        let found = |state| {
            event(Event::NameFound {
                account: "a".into(),
                query: "q".into(),
                state,
                address: "x".into(),
                name: "carol".into(),
            })
        };
        assert!(matches!(found(0), Some(CopperEvent::NameFound { name, state: 0, .. }) if name == "carol"));
        assert!(matches!(found(2), Some(CopperEvent::NameFound { state: 2, .. })), "a name not found says so");
        assert!(event(Event::Other { signal: "x".into(), args: vec![] }).is_none());

        let e = event(Event::ProfileReceived { account: "a".into(), from: "ring:bob@dev".into(), vcard: "BEGIN:VCARD\nFN;CHARSET=UTF-8:Bob B\nEND:VCARD".into() });
        assert!(matches!(e, Some(CopperEvent::Profile { uri, name, .. }) if uri == "bob" && name == "Bob B"));

        let mut p = copper_jami::Details::new();
        p.insert("application/x-copper-theme+json".into(), r#"{"name":"kanagawa"}"#.into());
        let e = event(Event::AccountMessage { account: "a".into(), from: "ring:me@dev".into(), payloads: p });
        assert!(matches!(e, Some(CopperEvent::AccountMessage { from, payloads, .. }) if from == "me" && payloads.len() == 1));
    }

    #[test]
    fn a_vcards_picture_folded_or_not() {
        // A 1×1 PNG, folded as libjami writes long lines.
        let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
        let (a, b) = png.split_at(40);
        let card = format!("BEGIN:VCARD\nFN:Ann\nPHOTO;ENCODING=BASE64;TYPE=PNG:{a}\n {b}\nEND:VCARD\n");
        let bytes = vcard_photo(&card).expect("a picture");
        assert_eq!(&bytes[1..4], b"PNG");
        assert_eq!(vcard_photo(&format!("BEGIN:VCARD\nPHOTO;ENCODING=BASE64;TYPE=PNG:{png}\nEND:VCARD")), Some(bytes));
        assert_eq!(vcard_photo("BEGIN:VCARD\nPHOTO;VALUE=URI:https://x/y.png\nEND:VCARD"), None);
        assert_eq!(vcard_photo("BEGIN:VCARD\nFN:Ann\nEND:VCARD"), None);
    }

    #[test]
    fn calls_say_who_and_whether_video() {
        let audio = copper_jami::media(copper_jami::AUDIO, "audio_0", "", false);
        let video = copper_jami::media(copper_jami::VIDEO, "video_0", "", false);
        let e = event(Event::IncomingCall { account: "a".into(), call: "k".into(), from: "ring:bob@dev".into(), media: vec![audio.clone()] });
        assert!(matches!(e, Some(CopperEvent::IncomingCall { from, video: false, .. }) if from == "bob"));
        let e = event(Event::IncomingCall { account: "a".into(), call: "k".into(), from: "bob".into(), media: vec![audio, video] });
        assert!(matches!(e, Some(CopperEvent::IncomingCall { video: true, .. })));
        let e = event(Event::CallState { account: "a".into(), call: "k".into(), state: "CURRENT".into(), code: 0 });
        assert!(matches!(e, Some(CopperEvent::CallState { call, state, .. }) if call == "k" && state == "CURRENT"));
        let e = event(Event::DecodingStarted { id: "k|video_0".into(), width: 720, height: 1280, mixer: false });
        assert!(matches!(e, Some(CopperEvent::Video { id, width: 720, height: 1280 }) if id == "k|video_0"));
        let e = event(Event::DecodingStopped { id: "k|video_0".into() });
        assert!(matches!(e, Some(CopperEvent::VideoStopped { id }) if id == "k|video_0"));
    }

    #[test]
    fn a_contact_requests_title_is_its_senders_name() {
        let mut r = copper_jami::Details::new();
        r.insert("id".into(), "c".into());
        r.insert("from".into(), "bob".into());
        r.insert("title".into(), "Bob B".into());
        let q = Request::of(&r).unwrap();
        assert!(!q.group);
        assert_eq!(q.title, "Bob B");
        r.insert("mode".into(), "2".into());
        assert!(Request::of(&r).unwrap().group);
    }

    #[test]
    fn requests_say_who_asks() {
        let mut meta = copper_jami::Details::new();
        meta.insert("from".into(), "bob".into());
        let e = event(Event::ConversationRequest { account: "a".into(), conversation: "c".into(), metadata: meta });
        assert!(matches!(e, Some(CopperEvent::ConversationRequest { from, .. }) if from == "bob"));
        let e = event(Event::TrustRequest { account: "a".into(), conversation: "c".into(), from: "ring:bob".into() });
        assert!(matches!(e, Some(CopperEvent::ConversationRequest { from, conversation, .. }) if from == "bob" && conversation == "c"));
    }

    #[test]
    fn files_and_their_transfers() {
        let mut m = SwarmMessage { id: "m3".into(), kind: "application/data-transfer+json".into(), ..Default::default() };
        m.body.insert("fileId".into(), "f1_abc.jpg".into());
        m.body.insert("displayName".into(), "beach.jpg".into());
        m.body.insert("totalSize".into(), "2048".into());
        let Some(CopperEvent::Message { message, .. }) =
            event(Event::MessageReceived { account: "a".into(), conversation: "c".into(), message: m.clone() })
        else {
            panic!("not a message")
        };
        let f = message.file.expect("a file");
        assert_eq!((f.id.as_str(), f.name.as_str(), f.size), ("f1_abc.jpg", "beach.jpg", 2048));
        // Not on this phone yet.
        assert!(f.path.is_empty());

        // A withdrawn file keeps its commit with an empty id.
        m.body.insert("fileId".into(), String::new());
        assert!(Message::of("a", "c", &m).file.is_none());

        let state = |code| match event(Event::Transfer {
            account: "a".into(),
            conversation: "c".into(),
            interaction: "m3".into(),
            file: "f1_abc.jpg".into(),
            code,
        }) {
            Some(CopperEvent::Transfer { state, .. }) => state,
            _ => panic!("not a transfer"),
        };
        assert_eq!([state(5), state(6), state(8)], [TransferState::Going, TransferState::Done, TransferState::Failed]);
    }

    #[test]
    fn a_photo_goes_upright() {
        // A 4×2 JPEG tagged "rotate 90° clockwise" (EXIF orientation 6).
        let dir = std::env::temp_dir().join(format!("copper-upright-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut jpeg = Vec::new();
        image::DynamicImage::new_rgb8(4, 2)
            .write_to(&mut std::io::Cursor::new(&mut jpeg), image::ImageFormat::Jpeg)
            .unwrap();
        // APP1 Exif segment after SOI: big-endian TIFF, one IFD entry 0x0112 = 6.
        let tiff: &[u8] = &[
            b'M', b'M', 0, 42, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0,
        ];
        let mut app1 = b"Exif\0\0".to_vec();
        app1.extend_from_slice(tiff);
        let len = (app1.len() + 2) as u16;
        let mut tagged = vec![0xFF, 0xD8, 0xFF, 0xE1];
        tagged.extend_from_slice(&len.to_be_bytes());
        tagged.extend_from_slice(&app1);
        tagged.extend_from_slice(&jpeg[2..]);
        let (src, dst) = (dir.join("in.jpg"), dir.join("out.jpg"));
        std::fs::write(&src, tagged).unwrap();
        upright_photo(src.display().to_string(), dst.display().to_string(), 2560).unwrap();
        let out = image::open(&dst).unwrap();
        assert_eq!((out.width(), out.height()), (2, 4));
        upright_photo(src.display().to_string(), dst.display().to_string(), 2).unwrap();
        assert_eq!(image::open(&dst).unwrap().height(), 2);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_wavs_length_and_bars() {
        // One second of mono 8 kHz: silence, then a loud half.
        let rate = 8000u32;
        let pcm: Vec<i16> = (0..rate).map(|i| if i < rate / 2 { 0 } else { 20000 }).collect();
        let bytes = (pcm.len() * 2) as u32;
        let mut wav = b"RIFF".to_vec();
        wav.extend((36 + bytes).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(rate.to_le_bytes());
        wav.extend((rate * 2).to_le_bytes());
        wav.extend(2u16.to_le_bytes());
        wav.extend(16u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend(bytes.to_le_bytes());
        for s in &pcm {
            wav.extend(s.to_le_bytes());
        }
        let path = std::env::temp_dir().join(format!("copper-wav-{}.wav", std::process::id()));
        std::fs::write(&path, wav).unwrap();
        let s = sound(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(s.millis, 1000);
        assert_eq!(s.bars.len(), BARS);
        assert_eq!((s.bars[0], s.bars[BARS - 1]), (0.08, 1.0));
    }

    #[test]
    fn a_wrong_password_says_so() {
        let sealed = copper_backup::seal(b"archive", "right horse battery staple", "acct", "label", 0).unwrap();
        assert_eq!(backup_info(sealed.clone()).unwrap().label, "label");
        let e = restore(sealed, "wrong".into(), std::env::temp_dir().display().to_string()).unwrap_err();
        assert_eq!(e.to_string(), "wrong password");
    }
}

/// Tell your other devices something: one account message to yourself, `json` under `mime`.
pub fn tell_devices(account: String, uri: String, mime: String, json: String) -> Result<()> {
    let mut p = copper_jami::Details::new();
    p.insert(mime, json);
    copper_jami::send_account_message(&account, &uri, &p, false)?;
    Ok(())
}
