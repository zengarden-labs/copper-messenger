//! What Copper knows about the account: conversations, messages, names and calls. It is
//! fed daemon events and has no UI, so it is tested on its own.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{Duration, Instant};

use copper_jami::{Details, Event, SwarmMessage};

/// A message as Copper shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Msg {
    pub id: String,
    pub author: String,
    pub text: String,
    pub ts: i64,
    pub kind: MsgKind,
    /// The file a data-transfer message offers.
    pub file: Option<FileRef>,
    /// The message this one answers.
    pub reply_to: Option<String>,
    pub reactions: Vec<Reaction>,
    pub edited: bool,
    /// Its author took it back: the place stays, the text is gone.
    pub deleted: bool,
    /// How far it got with each member (libjami's `MessageStates`: 1 sending, 2 sent,
    /// i.e. on their device, 3 displayed, i.e. read, 4 failed), the author included.
    pub status: BTreeMap<String, i32>,
}

/// The ticks under a message of ours, as WhatsApp shows them: one when it is sent from
/// here, two when it is on the others' devices, two in colour when they have read it.
/// In a group, the member who got least far decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ticks {
    Sent,
    Delivered,
    Read,
    Failed,
}

impl Ticks {
    pub fn name(self) -> &'static str {
        match self {
            Ticks::Sent => "sent",
            Ticks::Delivered => "delivered",
            Ticks::Read => "read",
            Ticks::Failed => "failed",
        }
    }
}

/// An emoji someone put on a message; `id` is what takes it back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reaction {
    pub id: String,
    pub author: String,
    pub emoji: String,
}

/// A file sent into a conversation; `id` is what the daemon downloads it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRef {
    pub id: String,
    pub name: String,
    /// Bytes; 0 when unknown.
    pub size: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MsgKind {
    Text,
    /// A call, a member joining, a file: shown as a quiet line.
    Event,
    /// A file or folder added to a folder shared with the conversation (a text message
    /// starting with [`NOTICE`], so the Jami app shows it as text): a coloured line.
    Notice,
    /// A card of the feed (a post, a story, a draft, a recipe change): words for other
    /// apps, then the card as JSON (`crate::feed::MARK`).
    Card,
}

/// How a notice about a conversation's folders starts: `📁 added folder Trip plans`,
/// `📁 added Trip plans/plan.pdf`, or `📁 added 3 files to Trip plans` and one path per line.
pub const NOTICE: &str = "📁 added ";

/// A notice's paths (relative to the conversation's folder): the one in its first line,
/// or the lines under it.
pub fn notice_paths(text: &str) -> Vec<String> {
    let mut lines = text.lines();
    let first = lines.next().unwrap_or("").strip_prefix(NOTICE).unwrap_or("");
    let rest: Vec<String> = lines.map(|l| l.trim().to_owned()).filter(|l| !l.is_empty()).collect();
    if !rest.is_empty() {
        return rest;
    }
    vec![first.strip_prefix("folder ").unwrap_or(first).to_owned()]
}

impl Msg {
    /// The visible form of a swarm commit, or `None` for commits that are not shown
    /// (merges, edits, reactions, votes).
    pub fn from_swarm(m: &SwarmMessage) -> Option<Msg> {
        let mut file = None;
        let (text, kind) = match m.kind.as_str() {
            "text/plain" => {
                // An edited or deleted message keeps its id. Its body is the current text
                // (empty once deleted); `editions` holds the texts it replaced.
                let text = m.text();
                if text.is_empty() && m.body.contains_key("edit") {
                    return None;
                }
                // A reaction is a message of its own on the one it is put on.
                if m.body.get("react-to").is_some_and(|r| !r.is_empty()) {
                    return None;
                }
                let kind = if text.starts_with(NOTICE) {
                    MsgKind::Notice
                } else if crate::feed::is_card(text) {
                    MsgKind::Card
                } else {
                    MsgKind::Text
                };
                (text.to_owned(), kind)
            }
            "application/call-history+json" => {
                let secs = m.body.get("duration").and_then(|d| d.parse::<u64>().ok()).map(|ms| ms / 1000);
                let text = match secs {
                    Some(s) if s > 0 => format!("call · {}:{:02}", s / 60, s % 60),
                    _ => "missed call".to_owned(),
                };
                (text, MsgKind::Event)
            }
            "application/data-transfer+json" => {
                let name = m.body.get("displayName").cloned().unwrap_or_default();
                let size = m.body.get("totalSize").and_then(|s| s.parse().ok()).unwrap_or(0);
                // A withdrawn file keeps its commit with an empty id.
                if let Some(id) = m.body.get("fileId").filter(|f| !f.is_empty()) {
                    file = Some(FileRef { id: id.clone(), name: name.clone(), size });
                }
                (format!("file · {name}"), MsgKind::Event)
            }
            "member" => {
                let action = m.body.get("action").map(String::as_str).unwrap_or("");
                let verb = match action {
                    "add" => "was invited",
                    "join" => "joined",
                    "remove" => "left",
                    "ban" => "was removed",
                    _ => return None,
                };
                (verb.to_owned(), MsgKind::Event)
            }
            "initial" => ("conversation started".to_owned(), MsgKind::Event),
            _ => return None,
        };
        let reactions = m
            .reactions
            .iter()
            .filter_map(|r| Some(Reaction { id: r.get("id")?.clone(), author: r.get("author").cloned().unwrap_or_default(), emoji: r.get("body").filter(|b| !b.is_empty())?.clone() }))
            .collect();
        let deleted = kind == MsgKind::Text && text.is_empty();
        Some(Msg {
            id: m.id.clone(),
            author: m.author().to_owned(),
            text,
            ts: m.timestamp(),
            kind,
            file,
            reply_to: m.body.get("reply-to").filter(|r| !r.is_empty()).cloned(),
            reactions,
            edited: !m.editions.is_empty() && !deleted,
            deleted,
            status: m.status.iter().map(|(k, v)| (bare_uri(k).to_owned(), *v)).collect(),
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct Conversation {
    pub id: String,
    pub title: String,
    /// The title was set on the conversation, not made from member names.
    pub own_title: bool,
    /// Member URIs other than ourselves.
    pub peers: Vec<String>,
    /// Oldest first.
    pub messages: Vec<Msg>,
    pub unread: u32,
    /// An incoming request not yet accepted.
    pub request: bool,
    /// A group (libjami's mode is not 0, one-to-one), even with one other member.
    pub group: bool,
    /// Someone is typing.
    pub composing: bool,
    /// The newest message was loaded (the history may be partial before it).
    pub loaded: bool,
    /// The conversation's description; a feed channel's starts with
    /// [`crate::feed::agent::CHANNEL_DESC`].
    pub description: String,
}

impl Conversation {
    pub fn last(&self) -> Option<&Msg> {
        self.messages.last()
    }

    pub fn last_ts(&self) -> i64 {
        self.last().map(|m| m.ts).unwrap_or(0)
    }

    /// A channel of the feed: shown in the Feed tab, not in Chats.
    pub fn is_channel(&self) -> bool {
        self.description.starts_with(crate::feed::agent::CHANNEL_DESC)
    }

    /// @copper's live chat (questions, research, followed topics).
    pub fn is_live(&self) -> bool {
        self.description.starts_with(crate::feed::agent::LIVE_DESC)
    }

    /// @copper's own conversations (a channel, the live chat): not a one-to-one chat with it.
    pub fn is_copper(&self) -> bool {
        self.is_channel() || self.description.starts_with(crate::feed::agent::LIVE_DESC)
    }

    /// A channel's owner, as its description names them.
    pub fn channel_owner(&self) -> Option<&str> {
        self.description.split(" · ").nth(1).filter(|u| u.len() == 40 && u.chars().all(|c| c.is_ascii_hexdigit()))
    }

    /// Add or replace messages, keeping time order. Returns how many were new.
    pub fn merge(&mut self, msgs: impl IntoIterator<Item = Msg>) -> usize {
        let mut added = 0;
        for m in msgs {
            if let Some(old) = self.messages.iter_mut().find(|o| o.id == m.id) {
                *old = m;
            } else {
                self.messages.push(m);
                added += 1;
            }
        }
        self.messages.sort_by_key(|m| m.ts);
        added
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallState {
    Incoming,
    Connecting,
    Ringing,
    Current,
    Hold,
    Over,
}

impl CallState {
    pub fn parse(s: &str) -> CallState {
        match s {
            "INCOMING" => CallState::Incoming,
            "CONNECTING" | "SEARCHING" => CallState::Connecting,
            "RINGING" => CallState::Ringing,
            "CURRENT" => CallState::Current,
            "HOLD" => CallState::Hold,
            // HUNGUP, BUSY, FAILURE, INACTIVE, OVER
            _ => CallState::Over,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            CallState::Incoming => "incoming call",
            CallState::Connecting => "connecting",
            CallState::Ringing => "ringing",
            CallState::Current => "in call",
            CallState::Hold => "on hold",
            CallState::Over => "call ended",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Call {
    pub id: String,
    pub peer: String,
    pub conversation: Option<String>,
    pub state: CallState,
    pub video: bool,
    pub muted_audio: bool,
    pub muted_video: bool,
    pub started: Option<std::time::Instant>,
    /// The peer said hello in Copper's handshake: it can take Copper's desktop share.
    pub peer_copper: bool,
    pub peer_can_share: bool,
    pub hello_sent: bool,
    /// Decoders of this call's remote video, to attach a sink to.
    pub sinks: Vec<String>,
}

/// A Jami URI without its scheme or host part: `ring:abc` and `abc@ring.dht` are `abc`.
pub fn bare_uri(uri: &str) -> &str {
    let uri = uri.strip_prefix("ring:").or_else(|| uri.strip_prefix("jami:")).unwrap_or(uri);
    uri.split('@').next().unwrap_or(uri)
}

/// The display name inside a vCard (`FN:`).
pub fn vcard_name(vcard: &str) -> Option<String> {
    // `FN:name`, or with parameters (`FN;CHARSET=UTF-8:name`), in any case.
    vcard
        .lines()
        .find_map(|l| {
            let (key, value) = l.split_once(':')?;
            let prop = key.split(';').next()?;
            prop.eq_ignore_ascii_case("FN").then(|| value.trim().to_owned())
        })
        .filter(|n| !n.is_empty())
}

/// The vCard of a `ProfileReceived` event: the daemon passes the file's path.
pub fn vcard_text(vcard: &str) -> String {
    if !vcard.contains('\n') && std::path::Path::new(vcard).is_file() {
        std::fs::read_to_string(vcard).unwrap_or_default()
    } else {
        vcard.to_owned()
    }
}

/// A Jami contact (`getContacts`): active ones and the banned.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Contact {
    pub uri: String,
    /// When added, seconds since the epoch.
    pub added: i64,
    /// They accepted (false: our request is still waiting).
    pub confirmed: bool,
    pub banned: bool,
    /// The one-to-one conversation, empty until there is one.
    pub conversation: String,
}

impl Contact {
    pub fn from_details(d: &Details) -> Option<Contact> {
        let uri = bare_uri(d.get("id")?).to_owned();
        Some(Contact {
            uri,
            added: d.get("added").and_then(|a| a.parse().ok()).unwrap_or(0),
            confirmed: d.get("confirmed").is_some_and(|c| c == "true"),
            banned: d.get("banned").is_some_and(|b| b == "true"),
            conversation: d.get("conversationId").cloned().unwrap_or_default(),
        })
    }
}

#[derive(Debug, Default)]
pub struct Model {
    pub account: String,
    /// Our own URI (40 hex digits).
    pub me: String,
    pub my_name: String,
    /// Our registered username, empty without one.
    pub username: String,
    pub registration: String,
    pub conversations: HashMap<String, Conversation>,
    /// Contacts by bare URI.
    pub contacts: HashMap<String, Contact>,
    /// The account's devices: id to name.
    pub devices: std::collections::BTreeMap<String, String>,
    /// This device's id.
    pub device: String,
    /// Names and registered names of peers, by bare URI.
    pub names: HashMap<String, String>,
    /// Profile pictures by bare URI (ours too), as cached files.
    pub avatars: HashMap<String, std::path::PathBuf>,
    pub calls: HashMap<String, Call>,
    /// Pending `loadConversation` requests.
    pub loading: HashMap<u32, String>,
    /// Peers (bare URIs) reachable now.
    pub online: HashSet<String>,
    /// Messages sent but not yet seen back from the daemon: conversation, text, when.
    pub unconfirmed: Vec<(String, String, Instant)>,
}

/// The daemon echoes a sent message at once (it commits it locally, also offline); one
/// not echoed by then was dropped, for example in a conversation it no longer has.
pub const SEND_TIMEOUT: Duration = Duration::from_secs(5);

/// What an event changed, for the UI.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Changed {
    pub any: bool,
    /// A message arrived from someone else in this conversation.
    pub incoming: Option<(String, String)>,
    /// Who wrote it (bare URI).
    pub incoming_author: String,
    pub incoming_call: Option<String>,
    /// Files someone else just sent: (conversation, message id, file).
    pub files: Vec<(String, String, FileRef)>,
    /// Files you just sent, from this device or another of yours (the app tells them
    /// apart: it fetches those from your phone or another computer).
    pub own_files: Vec<(String, String, FileRef)>,
    /// Names to resolve.
    pub lookup: Vec<String>,
    /// Conversations to (re)load.
    pub reload: Vec<String>,
    /// The contact list changed: reload it.
    pub contacts: bool,
}

impl Model {
    /// An incoming conversation request: shown with its sender until accepted.
    pub fn add_request(&mut self, id: &str, metadata: &Details) {
        let mut member = Details::new();
        member.insert("uri".into(), metadata.get("from").cloned().unwrap_or_default());
        self.set_conversation(id, metadata, &[member], true);
    }

    /// A message was handed to the daemon for this conversation.
    pub fn sent(&mut self, conversation: &str, text: &str, at: Instant) {
        self.unconfirmed.push((conversation.to_owned(), text.to_owned(), at));
    }

    /// Sends the daemon did not echo within [`SEND_TIMEOUT`]: conversation and text.
    pub fn take_unsent(&mut self, now: Instant) -> Vec<(String, String)> {
        let (late, keep): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.unconfirmed).into_iter().partition(|(_, _, t)| now.duration_since(*t) >= SEND_TIMEOUT);
        self.unconfirmed = keep;
        late.into_iter().map(|(c, text, _)| (c, text)).collect()
    }
}

impl Model {
    /// The ticks under `m`: `None` for someone else's message, an event, or a
    /// conversation with nobody else in it.
    pub fn ticks(&self, m: &Msg) -> Option<Ticks> {
        if bare_uri(&m.author) != self.me || m.kind == MsgKind::Event && m.file.is_none() {
            return None;
        }
        let others: Vec<i32> = m.status.iter().filter(|(k, _)| k.as_str() != self.me).map(|(_, v)| *v).collect();
        if others.iter().any(|s| *s == 4) {
            return Some(Ticks::Failed);
        }
        Some(match others.iter().min()? {
            3.. => Ticks::Read,
            2 => Ticks::Delivered,
            _ => Ticks::Sent,
        })
    }

    pub fn name_of(&self, uri: &str) -> String {
        let bare = bare_uri(uri);
        if bare == self.me {
            return "you".into();
        }
        self.names.get(bare).cloned().unwrap_or_else(|| format!("{}…", &bare[..bare.len().min(8)]))
    }

    /// Conversations newest first; requests first of all.
    pub fn ordered(&self) -> Vec<&Conversation> {
        let mut v: Vec<&Conversation> = self.conversations.values().collect();
        v.sort_by(|a, b| b.request.cmp(&a.request).then(b.last_ts().cmp(&a.last_ts())).then(a.id.cmp(&b.id)));
        v
    }

    /// Replace the contacts with the daemon's list.
    pub fn set_contacts(&mut self, list: &[Details]) {
        self.contacts = list.iter().filter_map(Contact::from_details).filter(|c| c.uri != self.me).map(|c| (c.uri.clone(), c)).collect();
    }

    pub fn is_banned(&self, uri: &str) -> bool {
        self.contacts.get(bare_uri(uri)).is_some_and(|c| c.banned)
    }

    /// A one-to-one conversation with someone we blocked.
    pub fn with_banned(&self, c: &Conversation) -> bool {
        c.peers.len() == 1 && self.is_banned(&c.peers[0])
    }

    /// The conversation to use with a contact: the best one-to-one with them, else the
    /// one the daemon names.
    pub fn chat_with(&self, uri: &str) -> Option<&Conversation> {
        self.conversation_with(uri).or_else(|| self.contacts.get(bare_uri(uri)).and_then(|c| self.conversations.get(&c.conversation)))
    }

    /// A contact by URI or name (blocked ones too).
    pub fn contact_named(&self, query: &str) -> Option<String> {
        let q = bare_uri(query).to_lowercase();
        self.contacts
            .values()
            .find(|c| c.uri == q || self.name_of(&c.uri).to_lowercase() == q)
            .map(|c| c.uri.clone())
    }

    /// A member of the conversation is online.
    pub fn is_online(&self, c: &Conversation) -> bool {
        c.peers.iter().any(|p| self.online.contains(p))
    }

    /// A title for a conversation: its own, else its members' names.
    pub fn title_for(&self, infos: &Details, peers: &[String]) -> String {
        if let Some(t) = infos.get("title").filter(|t| !t.is_empty()) {
            return t.clone();
        }
        if peers.is_empty() {
            return "Notes to self".into();
        }
        peers.iter().map(|p| self.name_of(p)).collect::<Vec<_>>().join(", ")
    }

    /// Refresh a conversation's members and title from the daemon's answers.
    pub fn set_conversation(&mut self, id: &str, infos: &Details, members: &[Details], request: bool) {
        let peers: Vec<String> = members
            .iter()
            .filter_map(|m| m.get("uri"))
            .map(|u| bare_uri(u).to_owned())
            .filter(|u| *u != self.me)
            .collect();
        let title = self.title_for(infos, &peers);
        let c = self.conversations.entry(id.to_owned()).or_insert_with(|| Conversation { id: id.to_owned(), ..Default::default() });
        c.peers = peers;
        c.title = title;
        c.own_title = infos.get("title").is_some_and(|t| !t.is_empty());
        c.description = infos.get("description").cloned().unwrap_or_default();
        c.request = request;
        c.group = infos.get("mode").is_some_and(|m| !m.is_empty() && m != "0");
    }

    /// Recompute titles made from member names, after a name arrived.
    pub fn retitle(&mut self) {
        let titles: Vec<(String, String)> = self
            .conversations
            .values()
            .filter(|c| !c.own_title && !c.peers.is_empty())
            .map(|c| (c.id.clone(), c.peers.iter().map(|p| self.name_of(p)).collect::<Vec<_>>().join(", ")))
            .collect();
        for (id, t) in titles {
            if let Some(c) = self.conversations.get_mut(&id) {
                c.title = t;
            }
        }
    }

    /// The conversation with exactly this peer, if any. Jami can hold two (unblocking
    /// starts a new one while the old one keeps working): the one with the latest real
    /// message wins.
    pub fn conversation_with(&self, peer: &str) -> Option<&Conversation> {
        let peer = bare_uri(peer);
        // A feed channel has one other member too (@copper), but it is not a chat with it.
        self.conversations.values().filter(|c| c.peers.len() == 1 && c.peers[0] == peer && !c.group && !c.is_copper()).max_by_key(|c| {
            let said = c.messages.iter().rev().find(|m| m.kind == MsgKind::Text).map_or(0, |m| m.ts);
            (!c.request, said, c.last_ts(), c.id.clone())
        })
    }

    /// A one-to-one conversation shadowed by another with the same peer. A group with one
    /// other member is not one (a phone's new group with you was hidden, 2026-12-13).
    pub fn is_duplicate(&self, c: &Conversation) -> bool {
        c.peers.len() == 1 && !c.group && !c.is_copper() && self.conversation_with(&c.peers[0]).is_some_and(|b| b.id != c.id)
    }

    /// Find a conversation by id, title or a member's name or URI.
    pub fn resolve(&self, query: &str) -> Option<&Conversation> {
        if let Some(c) = self.conversations.get(query) {
            return Some(c);
        }
        let q = query.to_lowercase();
        self.conversations.values().find(|c| {
            !self.is_duplicate(c)
                && (c.title.to_lowercase() == q
                    || !c.is_copper() && c.peers.iter().any(|p| p == bare_uri(query) || self.name_of(p).to_lowercase() == q))
        })
    }

    pub fn apply(&mut self, ev: &Event) -> Changed {
        let mut ch = Changed::default();
        match ev {
            Event::Registration { account, state } if *account == self.account => {
                self.registration = state.clone();
                ch.any = true;
            }
            Event::SwarmLoaded { request, account, conversation, messages } if *account == self.account => {
                self.loading.remove(request);
                if let Some(c) = self.conversations.get_mut(conversation) {
                    c.merge(messages.iter().filter_map(Msg::from_swarm));
                    c.loaded = true;
                    for m in &c.messages {
                        if !self.names.contains_key(bare_uri(&m.author)) && bare_uri(&m.author) != self.me && !m.author.is_empty() {
                            ch.lookup.push(bare_uri(&m.author).to_owned());
                        }
                    }
                    ch.any = true;
                }
            }
            Event::ReactionAdded { account, conversation, message, reaction } if *account == self.account => {
                if let Some(m) = self.conversations.get_mut(conversation).and_then(|c| c.messages.iter_mut().find(|m| m.id == *message)) {
                    if let (Some(id), Some(emoji)) = (reaction.get("id"), reaction.get("body").filter(|b| !b.is_empty())) {
                        if !m.reactions.iter().any(|r| r.id == *id) {
                            m.reactions.push(Reaction { id: id.clone(), author: reaction.get("author").cloned().unwrap_or_default(), emoji: emoji.clone() });
                        }
                        ch.any = true;
                    }
                }
            }
            Event::ReactionRemoved { account, conversation, message, reaction } if *account == self.account => {
                if let Some(m) = self.conversations.get_mut(conversation).and_then(|c| c.messages.iter_mut().find(|m| m.id == *message)) {
                    m.reactions.retain(|r| r.id != *reaction);
                    ch.any = true;
                }
            }
            Event::MessageReceived { account, conversation, message } | Event::MessageUpdated { account, conversation, message }
                if *account == self.account =>
            {
                let Some(msg) = Msg::from_swarm(message) else { return ch };
                let mine = bare_uri(&msg.author) == self.me;
                let received = matches!(ev, Event::MessageReceived { .. });
                if mine && received && msg.kind == MsgKind::Text {
                    if let Some(i) = self.unconfirmed.iter().position(|(c, _, _)| c == conversation) {
                        self.unconfirmed.remove(i);
                    }
                }
                if let Some(c) = self.conversations.get_mut(conversation) {
                    let added = c.merge([msg.clone()]);
                    if let Some(f) = msg.file.as_ref().filter(|_| added > 0 && received && mine) {
                        ch.own_files.push((conversation.clone(), msg.id.clone(), f.clone()));
                    }
                    if added > 0 && received && !mine && (matches!(msg.kind, MsgKind::Text | MsgKind::Card) || msg.file.is_some()) {
                        c.unread += 1;
                        c.composing = false;
                        ch.incoming = Some((conversation.clone(), msg.text.clone()));
                        ch.incoming_author = bare_uri(&msg.author).to_owned();
                        if let Some(f) = &msg.file {
                            ch.files.push((conversation.clone(), msg.id.clone(), f.clone()));
                        }
                    }
                    ch.any = true;
                } else {
                    ch.reload.push(conversation.clone());
                }
            }
            Event::MessageStatus { account, conversation, peer, message, state } if *account == self.account => {
                if let Some(m) = self.conversations.get_mut(conversation).and_then(|c| c.messages.iter_mut().find(|m| m.id == *message)) {
                    let old = m.status.entry(bare_uri(peer).to_owned()).or_insert(0);
                    // It only goes forward; a failure does not undo a delivery.
                    let new = if *state == 4 && *old >= 2 { *old } else { (*state as i32).max(*old) };
                    if new != *old {
                        *old = new;
                        ch.any = true;
                    }
                }
            }
            Event::ConversationReady { account, conversation } if *account == self.account => {
                ch.reload.push(conversation.clone());
            }
            Event::ConversationRequest { account, conversation, metadata } if *account == self.account => {
                self.add_request(conversation, metadata);
                if let Some(from) = metadata.get("from") {
                    ch.lookup.push(bare_uri(from).to_owned());
                }
                ch.any = true;
            }
            Event::ContactAdded { account, uri, .. } | Event::ContactRemoved { account, uri } if *account == self.account => {
                ch.contacts = true;
                ch.lookup.push(bare_uri(uri).to_owned());
                ch.any = true;
            }
            Event::ConversationRemoved { account, conversation } if *account == self.account => {
                self.conversations.remove(conversation);
                ch.any = true;
            }
            Event::MemberEvent { account, conversation, .. } | Event::ConversationProfile { account, conversation, .. }
                if *account == self.account =>
            {
                ch.reload.push(conversation.clone());
            }
            Event::Composing { account, conversation, from, composing } if *account == self.account => {
                if bare_uri(from) != self.me {
                    if let Some(c) = self.conversations.get_mut(conversation) {
                        c.composing = *composing;
                        ch.any = true;
                    }
                }
            }
            Event::NameFound { account, state, address, name, .. } if *account == self.account => {
                if *state == 0 && !name.is_empty() && !self.names.contains_key(bare_uri(address)) {
                    self.names.insert(bare_uri(address).to_owned(), name.clone());
                    self.retitle();
                    ch.any = true;
                }
            }
            Event::ProfileReceived { account, from, vcard } if *account == self.account => {
                let text = vcard_text(vcard);
                if let Some(n) = vcard_name(&text) {
                    self.names.insert(bare_uri(from).to_owned(), n);
                    self.retitle();
                    ch.any = true;
                }
                // A profile without a picture takes the old one away.
                match crate::avatar::from_vcard(bare_uri(from), &text) {
                    Some(p) => self.avatars.insert(bare_uri(from).to_owned(), p),
                    None => self.avatars.remove(bare_uri(from)),
                };
                ch.any = true;
            }
            Event::IncomingCall { account, call, from, media } if *account == self.account => {
                let video = media.iter().any(|m| m.get("MEDIA_TYPE").map(String::as_str) == Some(copper_jami::VIDEO));
                let peer = bare_uri(from).to_owned();
                let conversation = self.conversation_with(&peer).map(|c| c.id.clone());
                self.calls.insert(call.clone(), Call::new(call, &peer, conversation, CallState::Incoming, video));
                ch.incoming_call = Some(call.clone());
                ch.any = true;
            }
            Event::CallState { account, call, state, .. } if *account == self.account => {
                let state = CallState::parse(state);
                if state == CallState::Over {
                    self.calls.remove(call);
                } else if let Some(c) = self.calls.get_mut(call) {
                    if state == CallState::Current && c.started.is_none() {
                        c.started = Some(std::time::Instant::now());
                    }
                    c.state = state;
                }
                ch.any = true;
            }
            Event::Presence { account, uri, online } if *account == self.account => {
                let uri = bare_uri(uri).to_owned();
                ch.any = if *online { self.online.insert(uri) } else { self.online.remove(&uri) };
            }
            Event::DecodingStarted { id, .. } => {
                // The receive side of a call is named after the call.
                if let Some(c) = self.calls.values_mut().find(|c| id.contains(&c.id)) {
                    if !c.sinks.contains(id) {
                        c.sinks.push(id.clone());
                    }
                    ch.any = true;
                }
            }
            Event::DecodingStopped { id } => {
                for c in self.calls.values_mut() {
                    c.sinks.retain(|s| s != id);
                }
                ch.any = true;
            }
            _ => {}
        }
        ch
    }
}

impl Call {
    pub fn new(id: &str, peer: &str, conversation: Option<String>, state: CallState, video: bool) -> Call {
        Call {
            id: id.to_owned(),
            peer: bare_uri(peer).to_owned(),
            conversation,
            state,
            video,
            muted_audio: false,
            muted_video: !video,
            started: None,
            peer_copper: false,
            peer_can_share: false,
            hello_sent: false,
            sinks: Vec::new(),
        }
    }
}

#[cfg(test)]
mod notice_tests {
    use super::*;

    #[test]
    fn notice_paths_read_back() {
        assert_eq!(notice_paths("📁 added folder Trip plans"), vec!["Trip plans"]);
        assert_eq!(notice_paths("📁 added Trip plans/plan.pdf"), vec!["Trip plans/plan.pdf"]);
        assert_eq!(notice_paths("📁 added 2 files to Trip\nTrip/a.pdf\nTrip/b.pdf"), vec!["Trip/a.pdf", "Trip/b.pdf"]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn swarm(id: &str, author: &str, body: &str, ts: i64) -> SwarmMessage {
        let mut b = Details::new();
        b.insert("author".into(), author.into());
        b.insert("body".into(), body.into());
        b.insert("timestamp".into(), ts.to_string());
        SwarmMessage { id: id.into(), kind: "text/plain".into(), body: b, ..Default::default() }
    }

    fn model() -> Model {
        let mut m = Model { account: "acc".into(), me: "me".into(), ..Default::default() };
        m.set_conversation("c1", &Details::new(), &[[("uri".to_string(), "bob".to_string())].into()], false);
        m
    }

    #[test]
    fn a_channel_is_not_a_second_chat() {
        let mut m = Model { me: "me".into(), ..Default::default() };
        let chat = Conversation { id: "chat".into(), peers: vec!["copper".into()], ..Default::default() };
        let channel = Conversation { id: "ch".into(), title: "Rust".into(), peers: vec!["copper".into()], description: "copper channel · rust".into(), ..Default::default() };
        m.conversations.insert(chat.id.clone(), chat);
        m.conversations.insert(channel.id.clone(), channel);
        assert_eq!(m.conversation_with("copper").map(|c| c.id.as_str()), Some("chat"));
        assert!(!m.is_duplicate(&m.conversations["chat"]));
        assert!(!m.is_duplicate(&m.conversations["ch"]));
        assert_eq!(m.resolve("copper").map(|c| c.id.as_str()), Some("chat"));
        assert_eq!(m.resolve("rust").map(|c| c.id.as_str()), Some("ch"));
    }

    #[test]
    fn a_group_with_one_other_member_is_not_a_second_chat() {
        let mut m = model();
        let invite: Details = [("from".to_string(), "bob".to_string()), ("title".to_string(), "Testing groups".to_string()), ("mode".to_string(), "2".to_string())].into();
        m.add_request("g1", &invite);
        assert!(!m.is_duplicate(&m.conversations["g1"]), "the invitation shows");
        assert_eq!(m.conversation_with("bob").map(|c| c.id.as_str()), Some("c1"));
        assert!(!m.is_duplicate(&m.conversations["c1"]));
        // Accepted: the group's infos and members as libjami gives them.
        let infos: Details = [("title".to_string(), "Testing groups".to_string()), ("mode".to_string(), "2".to_string())].into();
        m.set_conversation("g1", &infos, &[[("uri".to_string(), "bob".to_string())].into(), [("uri".to_string(), "me".to_string())].into()], false);
        assert!(!m.is_duplicate(&m.conversations["g1"]));
        assert_eq!(m.conversation_with("bob").map(|c| c.id.as_str()), Some("c1"));
        // An old duplicate one-to-one chat is still hidden.
        m.set_conversation("c2", &[("mode".to_string(), "0".to_string())].into(), &[[("uri".to_string(), "bob".to_string())].into()], false);
        assert_eq!(m.conversations.values().filter(|c| c.peers == ["bob"] && m.is_duplicate(c)).count(), 1);
    }

    #[test]
    fn ticks_follow_the_others() {
        let mut m = model();
        let mut mine = swarm("1", "me", "hi", 5);
        mine.status = [("me".to_string(), 3), ("bob".to_string(), 1)].into();
        m.apply(&Event::MessageReceived { account: "acc".into(), conversation: "c1".into(), message: mine });
        m.apply(&Event::MessageReceived { account: "acc".into(), conversation: "c1".into(), message: swarm("2", "bob", "yo", 6) });
        let tick = |m: &Model, id: &str| {
            let msg = m.conversations["c1"].messages.iter().find(|x| x.id == id).unwrap().clone();
            m.ticks(&msg)
        };
        assert_eq!(tick(&m, "1"), Some(Ticks::Sent));
        assert_eq!(tick(&m, "2"), None, "theirs have no ticks");
        let status = |state| Event::MessageStatus { account: "acc".into(), conversation: "c1".into(), peer: "bob".into(), message: "1".into(), state };
        m.apply(&status(2));
        assert_eq!(tick(&m, "1"), Some(Ticks::Delivered));
        m.apply(&status(3));
        assert_eq!(tick(&m, "1"), Some(Ticks::Read));
        m.apply(&status(2));
        assert_eq!(tick(&m, "1"), Some(Ticks::Read), "it never goes back");
    }

    #[test]
    fn incoming_messages_count_as_unread_once() {
        let mut m = model();
        let ev = Event::MessageReceived { account: "acc".into(), conversation: "c1".into(), message: swarm("1", "bob", "hi", 5) };
        assert_eq!(m.apply(&ev).incoming, Some(("c1".into(), "hi".into())));
        assert_eq!(m.apply(&ev).incoming, None);
        let mine = Event::MessageReceived { account: "acc".into(), conversation: "c1".into(), message: swarm("2", "me", "yo", 6) };
        m.apply(&mine);
        assert_eq!(m.conversations["c1"].unread, 1);
        assert_eq!(m.conversations["c1"].messages.len(), 2);
    }

    #[test]
    fn sends_not_echoed_in_time_are_reported() {
        let mut m = model();
        let t = Instant::now();
        m.sent("c1", "yo", t);
        m.sent("c1", "lost", t + Duration::from_secs(1));
        let echo = Event::MessageReceived { account: "acc".into(), conversation: "c1".into(), message: swarm("2", "me", "yo", 6) };
        m.apply(&echo);
        // Someone else's message does not confirm ours.
        m.apply(&Event::MessageReceived { account: "acc".into(), conversation: "c1".into(), message: swarm("3", "bob", "hi", 7) });
        assert!(m.take_unsent(t + SEND_TIMEOUT).is_empty());
        assert_eq!(m.take_unsent(t + SEND_TIMEOUT * 2), vec![("c1".to_string(), "lost".to_string())]);
        assert!(m.unconfirmed.is_empty());
    }

    #[test]
    fn after_an_unblock_the_chat_with_messages_wins() {
        let mut m = model();
        m.apply(&Event::MessageReceived { account: "acc".into(), conversation: "c1".into(), message: swarm("1", "bob", "hi", 5) });
        // Unblocking made a new, empty one-to-one with bob, newer than c1's message.
        m.set_conversation("c2", &Details::new(), &[[("uri".to_string(), "bob".to_string())].into()], false);
        m.conversations.get_mut("c2").unwrap().messages.push(Msg { id: "e".into(), author: "me".into(), text: "joined".into(), ts: 9, kind: MsgKind::Event, file: None, reply_to: None, reactions: Vec::new(), edited: false, deleted: false, status: Default::default() });
        assert_eq!(m.conversation_with("bob").unwrap().id, "c1");
        assert!(m.is_duplicate(&m.conversations["c2"]) && !m.is_duplicate(&m.conversations["c1"]));
        assert_eq!(m.resolve("bob").unwrap().id, "c1");
        // Banned contacts are known by name too, for `copper unblock`.
        m.set_contacts(&[[("id".to_string(), "bob".to_string()), ("banned".to_string(), "true".to_string())].into()]);
        assert!(m.is_banned("bob") && m.with_banned(&m.conversations["c1"]));
        assert_eq!(m.contact_named("BOB").as_deref(), Some("bob"));
    }

    #[test]
    fn vcard_names_with_parameters_and_from_files() {
        assert_eq!(vcard_name("BEGIN:VCARD\nFN:Alice\nEND:VCARD"), Some("Alice".into()));
        assert_eq!(vcard_name("BEGIN:VCARD\r\nFN;CHARSET=UTF-8:Bob B\r\nEND:VCARD"), Some("Bob B".into()));
        assert_eq!(vcard_name("BEGIN:VCARD\nFN:\nEND:VCARD"), None);
        let path = std::env::temp_dir().join(format!("copper-test-{}.vcf", std::process::id()));
        std::fs::write(&path, "BEGIN:VCARD\nVERSION:2.1\nFN:Carol\nEND:VCARD\n").unwrap();
        let mut m = model();
        m.apply(&Event::ProfileReceived { account: "acc".into(), from: "ring:bob".into(), vcard: path.to_string_lossy().into() });
        let _ = std::fs::remove_file(&path);
        assert_eq!(m.name_of("bob"), "Carol");
    }

    #[test]
    fn received_files_are_offered_once() {
        let mut m = model();
        let mut file = swarm("f1", "bob", "", 5);
        file.kind = "application/data-transfer+json".into();
        file.body.insert("displayName".into(), "notes.txt".into());
        file.body.insert("totalSize".into(), "12".into());
        file.body.insert("fileId".into(), "f1_abc.txt".into());
        let ev = Event::MessageReceived { account: "acc".into(), conversation: "c1".into(), message: file.clone() };
        let ch = m.apply(&ev);
        assert_eq!(ch.files, vec![("c1".into(), "f1".into(), FileRef { id: "f1_abc.txt".into(), name: "notes.txt".into(), size: 12 })]);
        assert!(m.apply(&ev).files.is_empty());
        assert_eq!(m.conversations["c1"].unread, 1);
        // Our own files are not counted as new: they are offered apart (the app fetches
        // those sent from our other devices), once.
        let mut mine = file;
        mine.id = "f2".into();
        mine.body.insert("author".into(), "me".into());
        let ev = Event::MessageReceived { account: "acc".into(), conversation: "c1".into(), message: mine };
        let ch = m.apply(&ev);
        assert!(ch.files.is_empty());
        assert_eq!(ch.own_files, vec![("c1".into(), "f2".into(), FileRef { id: "f1_abc.txt".into(), name: "notes.txt".into(), size: 12 })]);
        assert!(m.apply(&ev).own_files.is_empty());
        assert_eq!(m.conversations["c1"].unread, 1);
    }

    #[test]
    fn history_merges_in_time_order() {
        let mut m = model();
        m.loading.insert(7, "c1".into());
        let ev = Event::SwarmLoaded {
            request: 7,
            account: "acc".into(),
            conversation: "c1".into(),
            messages: vec![swarm("b", "bob", "two", 2), swarm("a", "me", "one", 1)],
        };
        let ch = m.apply(&ev);
        assert_eq!(ch.lookup, ["bob"]);
        let texts: Vec<_> = m.conversations["c1"].messages.iter().map(|m| m.text.as_str()).collect();
        assert_eq!(texts, ["one", "two"]);
    }

    #[test]
    fn names_retitle_conversations() {
        let mut m = model();
        assert!(m.conversations["c1"].title.starts_with("bob"));
        m.apply(&Event::NameFound { account: "acc".into(), query: "".into(), state: 0, address: "bob".into(), name: "Bobby".into() });
        assert_eq!(m.conversations["c1"].title, "Bobby");
        assert_eq!(m.resolve("bobby").map(|c| c.id.as_str()), Some("c1"));
    }

    #[test]
    fn uris_and_vcards() {
        assert_eq!(bare_uri("ring:abc"), "abc");
        assert_eq!(bare_uri("abc@ring.dht"), "abc");
        assert_eq!(vcard_name("BEGIN:VCARD\nFN:Ann Lee\nEND:VCARD"), Some("Ann Lee".into()));
    }

    #[test]
    fn presence_marks_conversations_online() {
        let mut m = model();
        assert!(!m.is_online(&m.conversations["c1"]));
        let ev = Event::Presence { account: "acc".into(), uri: "ring:bob".into(), online: true };
        assert!(m.apply(&ev).any);
        assert!(m.is_online(&m.conversations["c1"]));
        assert!(!m.apply(&ev).any);
        m.apply(&Event::Presence { account: "acc".into(), uri: "bob".into(), online: false });
        assert!(!m.is_online(&m.conversations["c1"]));
    }

    #[test]
    fn calls_follow_state() {
        let mut m = model();
        m.apply(&Event::IncomingCall { account: "acc".into(), call: "k".into(), from: "ring:bob".into(), media: vec![] });
        assert_eq!(m.calls["k"].conversation.as_deref(), Some("c1"));
        m.apply(&Event::CallState { account: "acc".into(), call: "k".into(), state: "CURRENT".into(), code: 0 });
        assert!(m.calls["k"].started.is_some());
        m.apply(&Event::CallState { account: "acc".into(), call: "k".into(), state: "OVER".into(), code: 0 });
        assert!(m.calls.is_empty());
    }
}
