//! The running Copper listens on `$XDG_RUNTIME_DIR/copper.sock`. Each connection sends one
//! JSON request line and reads one JSON reply line.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "kebab-case")]
pub enum Request {
    /// Raise the window.
    Show,
    /// Show the window, or hide it when it has the focus (the tray icon, Super+Alt+M).
    Toggle,
    /// The quick-message targets and messages, for the bar plugin.
    Quick,
    /// Send `text` to a conversation (by id, or by a member's name or URI).
    Send { to: String, text: String },
    /// Send quick message number `index` (0-based) to `to`.
    SendQuick { to: String, index: usize },
    /// The latest messages of a conversation; marks it read.
    Chat { to: String, limit: usize },
    /// Call a conversation.
    Call { to: String, video: bool },
    /// Call a conversation and share the desktop once it answers (or share in the call
    /// already running). `source` (`screen:<output>`, `window:<address>`, `focused`)
    /// skips the picker.
    ShareScreen {
        to: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<String>,
    },
    /// Send a file; without a path Copper asks for one.
    SendFile { to: String, path: Option<String> },
    /// Raise the window on a conversation.
    Open { to: String },
    /// Watch the desktop a peer offers without a call.
    Watch { to: String },
    /// Block a contact (Jami's ban), or unblock them.
    Block { to: String, block: bool },
    /// On a Copper without an account: start joining one from another device; the answer is
    /// the code to enter there.
    Link,
    /// Send this account to the new device showing `token` (confirmed without asking).
    LinkDevice { token: String },
    /// Show a code for a new device to scan; the reply is the code.
    DeviceCode,
    /// This machine's accounts, the open one marked.
    Accounts,
    /// Open another account (by name, username or id).
    UseAccount { to: String },
    /// Watch `url` (a link or a file both sides can open) together with `to`.
    WatchTogether { to: String, url: String },
    /// Set the profile picture from a file (cropped square), or remove it (`None`).
    Avatar { path: Option<String> },
    /// On the screen we share: `laser`, `pen`, `off` (the sharer's tool), `clear` (the
    /// drawings), `shot` (a screenshot into the conversation).
    Draw { what: String },
    /// Open a part of the interface (`settings`, `profile`, `keys`, `menu`, `chat-menu`,
    /// `emoji`, `quick`, `close`): for scripts and screenshots.
    Ui { what: String },
    /// The account's connections to other devices and the path each one takes (all, or
    /// one conversation's members); `json` asks for the rows as JSON.
    Connections {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<String>,
        #[serde(default)]
        json: bool,
    },
    /// Folder sync: `status`, `on`, `off`, `add` (arg: a path, label), `remove` (arg: a
    /// folder id or label).
    Sync {
        what: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        arg: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        label: Option<String>,
        #[serde(default)]
        json: bool,
    },
    /// Back up accounts (labels, usernames or ids; none: the open one; `all`: every
    /// account here), encrypted with a password Copper asks for in its window, into the
    /// private GitHub repo or into `file`.
    Backup {
        #[serde(default)]
        accounts: Vec<String>,
        #[serde(default)]
        all: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file: Option<String>,
    },
    /// What the backup repo holds.
    BackupList,
    /// Restore accounts from the repo or from `file` (none named: all), asking for the
    /// password in Copper's window.
    Restore {
        #[serde(default)]
        accounts: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file: Option<String>,
    },
    /// The GitHub connection and the backup repo.
    GithubStatus,
    /// The ✓ GitHub badge: `publish` / `unpublish` the open account in our public gist
    /// (`label` its label), `find` a login's accounts (`arg`), `add` one as a contact
    /// (`arg` the login, `label` which account when it lists several).
    Github {
        what: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        arg: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        label: Option<String>,
        #[serde(default)]
        json: bool,
    },
    /// This account's devices (`list`, `json` for JSON), or `keep` a new one (`arg`: its
    /// name or id), one that joined without this machine linking it.
    Devices {
        what: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        arg: Option<String>,
        #[serde(default)]
        json: bool,
    },
    /// Contacts: `add` a Jami ID (sends a request), `requests` waiting, `accept` or
    /// `decline` one (`arg`: a name or the conversation id).
    Contact {
        what: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        arg: Option<String>,
    },
    /// The files view: `list` the folders, `ls` one (`arg`: folder, `path`: inside it),
    /// `show` one in Copper's window, `open` a file with the system's app.
    Files {
        what: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        arg: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        path: Option<String>,
        #[serde(default)]
        json: bool,
    },
    /// Transcription: `role` shows or sets this device's (""/"all"/"off", with
    /// `send`), `transcribe` one message (`arg`: the conversation; the newest voice or
    /// video message, or the `n`th from the end).
    Transcription {
        what: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        arg: Option<String>,
        #[serde(default)]
        n: usize,
        #[serde(default)]
        json: bool,
    },
    /// The feed and @copper (discussion 2026-12-03-feed): `setup`, `channels`, `posts`
    /// (`arg`: a channel), `run` (`arg`: a channel or `all`), `on` / `off` (`arg`),
    /// `say` (`text` to @copper), `comment` (`arg`: a post id, `text`), `react` (`arg`: a
    /// post id, `text`: the emoji), `usage`, `model` (`arg`: role, `text`: model),
    /// `invite` (`arg`: a channel, `text`: a contact), `ask` (`text` in the live chat,
    /// `arg`: a thread), `threads`.
    Feed {
        what: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        arg: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        #[serde(default)]
        json: bool,
    },
    /// Agents on this device: `copper agent <args>`.
    Agent {
        args: Vec<String>,
        #[serde(default)]
        json: bool,
    },
    /// Quit Copper (closing its window only hides it).
    Quit,
}

impl Request {
    /// Requests that wait for the user (a password typed in Copper's window) or for the
    /// network.
    pub fn slow(&self) -> bool {
        matches!(self, Request::Backup { .. } | Request::Restore { .. } | Request::BackupList | Request::GithubStatus | Request::Github { .. })
    }
}

/// One conversation offered by Quick Messages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Target {
    pub conversation: String,
    pub title: String,
    pub unread: u32,
    pub favorite: bool,
    /// The last message, shortened.
    pub last: String,
    /// A member of the conversation is reachable now.
    #[serde(default)]
    pub online: bool,
}

/// One message of a quick chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatLine {
    pub mine: bool,
    pub author: String,
    pub text: String,
    /// Unix seconds.
    pub ts: i64,
    /// A call, a file or a member change rather than a text.
    pub event: bool,
    /// Ours only: "sent" (one tick), "delivered" (on the others' devices), "read" or
    /// "failed".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticks: Option<String>,
    /// The message's id (to comment or react on it), and what it answers.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reply_to: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ChatState {
    pub conversation: String,
    pub title: String,
    pub online: bool,
    pub composing: bool,
    /// A call with this conversation is running.
    pub in_call: bool,
    /// Oldest first.
    pub messages: Vec<ChatLine>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct QuickState {
    pub account: String,
    pub registered: bool,
    /// Sending contacts no presence.
    #[serde(default)]
    pub invisible: bool,
    pub unread: u32,
    pub targets: Vec<Target>,
    pub messages: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "ok", rename_all = "kebab-case")]
pub enum Reply {
    Done,
    Quick(QuickState),
    Chat(ChatState),
    /// Text to print.
    Text { text: String },
    Error { message: String },
}

/// `copper.sock`, or `copper-<name>.sock` for a `COPPER_PROFILE` (so test profiles never reach
/// the user's Copper).
pub fn socket_path() -> Option<PathBuf> {
    let name = match std::env::var_os("COPPER_PROFILE") {
        Some(p) => {
            let p = PathBuf::from(p);
            format!("copper-{}.sock", p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
        }
        None => "copper.sock".to_owned(),
    };
    Some(copper_platform::dirs::runtime()?.join(name))
}

/// Send one request to the running Copper.
pub fn request(req: &Request) -> Result<Reply> {
    let path = socket_path().ok_or_else(|| anyhow!("no folder for the socket (XDG_RUNTIME_DIR is not set)"))?;
    let mut s = UnixStream::connect(&path).map_err(|_| anyhow!("Copper is not running"))?;
    s.set_read_timeout(Some(if req.slow() { Duration::from_secs(15 * 60) } else { Duration::from_secs(10) }))?;
    s.write_all(format!("{}\n", serde_json::to_string(req)?).as_bytes())?;
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line)?;
    Ok(serde_json::from_str(&line)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_format() {
        let r = Request::Send { to: "bob".into(), text: "hi".into() };
        assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"cmd":"send","to":"bob","text":"hi"}"#);
        let r: Reply = serde_json::from_str(r#"{"ok":"done"}"#).unwrap();
        assert_eq!(r, Reply::Done);
        let r = Request::Devices { what: "keep".into(), arg: Some("zoma".into()), json: false };
        assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"cmd":"devices","what":"keep","arg":"zoma","json":false}"#);
        let r = Request::SendFile { to: "bob".into(), path: None };
        assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"cmd":"send-file","to":"bob","path":null}"#);
        let r = Request::ShareScreen { to: "bob".into(), source: None };
        assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"cmd":"share-screen","to":"bob"}"#);
    }
}
