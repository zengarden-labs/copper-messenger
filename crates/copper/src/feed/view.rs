//! What the Feed tab shows and what its clicks do (render/feed.rs draws it).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use gpui::{AppContext, Context, Focusable, Window};

use super::{Card, Kind, Recipe};
use crate::app::{AppMsg, Copper, Mode};
use crate::model::{bare_uri, MsgKind, Reaction};

#[derive(Default)]
pub struct FeedUi {
    /// The channel shown (its conversation); `None`: all channels.
    pub channel: Option<String>,
    /// "invite" is open on the channel's page.
    pub inviting: bool,
    /// The @copper panel (its channel chat) is open on the right.
    pub copper_open: bool,
    /// The next message in the panel answers this one (a draft to change).
    pub copper_reply: Option<String>,
    /// Messages the @copper panel showed last (it follows the newest).
    pub copper_seen: usize,
    /// The channel's recipe is open on the right (from "edit channel" only).
    pub recipe_open: bool,
    /// Only what we liked.
    pub liked: bool,
    /// The comments shown on the right: (conversation, card message).
    pub thread: Option<(String, String)>,
    /// "send to…" is open for this card.
    pub sending: Option<(String, String)>,
    /// Pictures by URL: the file, or `None` when it could not be fetched.
    pub images: HashMap<String, Option<PathBuf>>,
    /// Pictures the last frame wanted.
    pub want: RefCell<HashSet<String>>,
    fetching: HashSet<String>,
    /// Cards read from messages, by message id.
    cards: RefCell<HashMap<String, Option<Card>>>,
    /// Followed channels turned off here.
    pub hidden: HashSet<String>,
    /// Now (the timeline) or Stories (discussion 2026-12-08-timeline, question 9).
    pub stories: bool,
    /// The story open on the right (its id).
    pub story: Option<String>,
    /// When each story was last read (its `updated` then), for "since you read".
    pub read: HashMap<String, i64>,
    /// Catch up: one card at a time, ← not for me, → dive in (question 10).
    pub catchup: bool,
    /// The card last put away with "not for me", for undo: (conversation, message).
    pub undo: Option<(String, String)>,
    /// The newsroom is open, and the field being written in it.
    pub newsroom: bool,
    pub write: Option<Write>,
    /// The book being read, and its page.
    pub book: Option<String>,
    pub page: usize,
    /// What our devices were last told of the newsroom.
    pub told: String,
    /// Topics picked the first time.
    pub picks: HashSet<String>,
    /// Stories: show the archived ones too.
    pub archived: bool,
    /// "merge into…" is open for the story shown.
    pub merging: bool,
    /// When the story shown had last been read before it was opened: entries found
    /// since are new to the reader.
    pub story_since: i64,
}


/// What the newsroom's input writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Write {
    /// Send a reporter after something.
    Send,
    Wishes,
    /// A topic in the reader's words; `First` with the picks of the first time.
    Topic,
    First,
    /// A chapter for this book.
    Chapter(String),
}

/// A book's pages in reading order: by chapter, then as they happened.
pub fn pages(c: &Card) -> Vec<&super::Entry> {
    let mut v: Vec<&super::Entry> = c.entries.iter().collect();
    v.sort_by_key(|e| e.ch);
    v
}

/// One card in the feed.
#[derive(Clone)]
pub struct Item {
    pub conv: String,
    pub msg: String,
    pub ts: i64,
    pub card: Card,
    pub reactions: Vec<Reaction>,
    pub comments: usize,
    /// A story's earlier versions (their messages): its comments may be on any of them.
    pub versions: Vec<String>,
}

/// A channel the Feed tab lists.
#[derive(Clone)]
pub struct ChannelRow {
    pub conv: String,
    pub name: String,
    /// Ours (@copper runs it here), or someone else's we follow.
    pub own: bool,
    pub on: bool,
    pub unread: u32,
    /// Whose it is, for one we follow.
    pub by: String,
}

fn hidden_path() -> PathBuf {
    super::dir().join("hidden.json")
}

fn read_path() -> PathBuf {
    super::dir().join("read.json")
}

impl FeedUi {
    pub fn load_hidden(&mut self) {
        self.hidden = std::fs::read_to_string(hidden_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        self.read = std::fs::read_to_string(read_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    }

    /// A story counts as read up to `updated`.
    pub fn mark_story_read(&mut self, id: &str, updated: i64) {
        if self.read.get(id).copied().unwrap_or(0) >= updated {
            return;
        }
        self.read.insert(id.to_owned(), updated);
        let _ = std::fs::create_dir_all(super::dir());
        let _ = std::fs::write(read_path(), serde_json::to_string(&self.read).unwrap_or_default());
    }

    /// When a story was last read (0: never).
    pub fn story_read(&self, id: &str) -> i64 {
        self.read.get(id).copied().unwrap_or(0)
    }

    fn save_hidden(&self) {
        let _ = std::fs::create_dir_all(super::dir());
        let _ = std::fs::write(hidden_path(), serde_json::to_string(&self.hidden).unwrap_or_default());
    }

    /// The card a message carries (decoded once).
    pub fn card(&self, id: &str, text: &str) -> Option<Card> {
        if let Some(c) = self.cards.borrow().get(id) {
            return c.clone();
        }
        let c = Card::decode(text);
        self.cards.borrow_mut().insert(id.to_owned(), c.clone());
        c
    }

    /// A picture's file, asking for it when it is not here yet.
    pub fn image(&self, url: &str) -> Option<PathBuf> {
        if url.is_empty() {
            return None;
        }
        match self.images.get(url) {
            Some(p) => p.clone(),
            None => {
                self.want.borrow_mut().insert(url.to_owned());
                None
            }
        }
    }
}

impl Copper {
    /// The channels: ours first (in @copper's order), then those we follow.
    pub fn feed_channels(&self) -> Vec<ChannelRow> {
        let own: Vec<(String, bool)> = self.feed.as_ref().map(|a| a.state.channels.iter().map(|c| (c.id.clone(), c.on)).collect()).unwrap_or_default();
        let mut rows = vec![];
        for (id, on) in &own {
            if let Some(c) = self.model.conversations.get(id) {
                rows.push(ChannelRow { conv: id.clone(), name: c.title.clone(), own: true, on: *on, unread: c.unread, by: String::new() });
            } else if let Some(ch) = self.feed.as_ref().and_then(|a| a.state.channel(id)) {
                rows.push(ChannelRow { conv: id.clone(), name: ch.recipe.name.clone(), own: true, on: *on, unread: 0, by: String::new() });
            }
        }
        let agent = self.feed.as_ref().map(|a| a.state.agent_uri.clone()).unwrap_or_default();
        let mut others: Vec<ChannelRow> = self
            .model
            .conversations
            .values()
            .filter(|c| c.is_channel() && !c.request && !own.iter().any(|(id, _)| *id == c.id))
            .map(|c| {
                // A channel is started by its owner's @copper; the other member is the owner.
                let by = c.channel_owner().map(|o| self.model.name_of(o)).or_else(|| c.peers.iter().find(|p| **p != agent).map(|p| self.model.name_of(p))).unwrap_or_default();
                ChannelRow { conv: c.id.clone(), name: c.title.clone(), own: false, on: !self.feed_ui.hidden.contains(&c.id), unread: c.unread, by }
            })
            .collect();
        others.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        rows.extend(others);
        rows
    }

    /// Unread posts in channels that are on.
    pub fn feed_unread(&self) -> u32 {
        self.feed_channels().iter().filter(|c| c.on && !self.feed_ui.hidden.contains(&c.conv)).map(|c| c.unread).sum()
    }

    /// Every news card and the newest version of every story, from one channel or every
    /// channel that is on, and the stories in @copper's live chat (research, followed
    /// topics); newest first.
    fn feed_all(&self) -> Vec<Item> {
        let rows = self.feed_channels();
        let mut convs: Vec<String> = match &self.feed_ui.channel {
            Some(id) => rows.iter().filter(|r| r.conv == *id).map(|r| r.conv.clone()).collect(),
            None => rows.iter().filter(|r| r.on && !self.feed_ui.hidden.contains(&r.conv)).map(|r| r.conv.clone()).collect(),
        };
        // The live chat: ours, or the one a linked @copper started with us.
        if self.feed_ui.channel.is_none() {
            convs.extend(self.model.conversations.values().filter(|c| c.is_live()).map(|c| c.id.clone()));
        }
        let mut items: Vec<Item> = vec![];
        let mut stories: HashMap<String, usize> = HashMap::new();
        for conv in convs {
            let Some(c) = self.model.conversations.get(&conv) else { continue };
            let live = c.is_live();
            for m in c.messages.iter().filter(|m| m.kind == MsgKind::Card && m.reply_to.is_none()) {
                let Some(card) = self.feed_ui.card(&m.id, &m.text) else { continue };
                if !matches!(card.kind, Kind::Post | Kind::Story) || live && !card.is_story() {
                    continue;
                }
                let comments = c.messages.iter().filter(|x| x.reply_to.as_deref() == Some(m.id.as_str())).count();
                let it = Item { conv: conv.clone(), msg: m.id.clone(), ts: m.ts, card, reactions: m.reactions.clone(), comments, versions: vec![] };
                if it.card.is_story() {
                    match stories.get(&it.card.story).copied() {
                        Some(i) => {
                            let old = &mut items[i];
                            let comments = old.comments + it.comments;
                            if it.ts >= old.ts {
                                let mut versions = std::mem::take(&mut old.versions);
                                versions.push(old.msg.clone());
                                *old = Item { comments, versions, ..it };
                            } else {
                                old.versions.push(it.msg);
                                old.comments = comments;
                            }
                        }
                        None => {
                            stories.insert(it.card.story.clone(), items.len());
                            items.push(it);
                        }
                    }
                } else {
                    items.push(it);
                }
            }
        }
        // A story's reactions are on its newest version.
        items.sort_by(|a, b| b.ts.cmp(&a.ts));
        items
    }

    /// Put away by its reader: "not for me" (👎) or "outdated" (🕰).
    pub fn put_away(&self, it: &Item) -> bool {
        it.reactions.iter().any(|x| bare_uri(&x.author) == self.model.me && (x.emoji == "👎" || x.emoji == super::OUTDATED))
    }

    /// Now: the news and the stories that changed, newest first, without what was put
    /// away (or only what we liked).
    pub fn feed_items(&self) -> Vec<Item> {
        let mut items: Vec<Item> = self
            .feed_all()
            .into_iter()
            // A book is on the shelf; what is new in it is a card of its own.
            .filter(|it| !it.card.archived && it.card.origin != "digest" && !it.card.book)
            .filter(|it| if self.feed_ui.liked { it.reactions.iter().any(|x| bare_uri(&x.author) == self.model.me && x.emoji != "👎" && x.emoji != super::OUTDATED) } else { !self.put_away(it) })
            .collect();
        items.truncate(200);
        items
    }

    /// Stories: every story (archived ones when asked), the most recently updated first.
    pub fn feed_stories(&self) -> Vec<Item> {
        let mut v: Vec<Item> = self.feed_all().into_iter().filter(|it| it.card.is_story() && (self.feed_ui.archived || !it.card.archived)).collect();
        v.sort_by(|a, b| b.card.updated.max(b.ts).cmp(&a.card.updated.max(a.ts)));
        v
    }

    /// A story by id, as the feed has it.
    pub fn feed_story(&self, id: &str) -> Option<Item> {
        self.feed_all().into_iter().find(|it| it.card.story == id)
    }

    /// Who follows a story: the members of the conversation it is in, without @copper.
    pub fn story_followers(&self, conv: &str) -> Vec<String> {
        let agent = self.feed.as_ref().map(|a| a.state.agent_uri.clone()).unwrap_or_default();
        let Some(c) = self.model.conversations.get(conv) else { return vec![] };
        let mut v = vec!["you".to_owned()];
        for p in c.peers.iter().filter(|p| bare_uri(p) != agent && bare_uri(p) != self.model.me) {
            v.push(self.model.name_of(p));
        }
        v
    }

    /// Open a story on the right, with its comments (dive in); again closes it.
    pub fn feed_open_story(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.feed_ui.story.as_deref() == Some(id) {
            self.feed_ui.story = None;
            self.feed_ui.thread = None;
            if self.mode == Mode::Comment {
                self.set_mode(Mode::Chat, window, cx);
            }
            return cx.notify();
        }
        let Some(it) = self.feed_story(id) else { return };
        self.feed_ui.story_since = self.feed_ui.story_read(id);
        if it.card.book {
            self.feed_ui.book = Some(id.to_owned());
            self.feed_ui.page = 0;
            self.feed_ui.mark_story_read(id, it.card.updated.max(it.ts));
            return cx.notify();
        }
        self.feed_ui.story = Some(id.to_owned());
        self.feed_ui.merging = false;
        self.feed_ui.copper_open = false;
        self.feed_ui.thread = Some((it.conv.clone(), it.msg.clone()));
        self.set_mode(Mode::Comment, window, cx);
        cx.notify();
    }

    /// Mark the open story read (once it has been shown).
    pub fn feed_story_seen(&mut self) {
        let Some(id) = self.feed_ui.story.clone() else { return };
        if let Some(it) = self.feed_story(&id) {
            self.feed_ui.mark_story_read(&id, it.card.updated.max(it.ts));
        }
    }

    /// Swipe left, ✕ or ←: not for me (👎, which teaches the channel), put away with undo.
    pub fn feed_not_for_me(&mut self, conv: &str, msg: &str, cx: &mut Context<Self>) {
        let mine = self.model.conversations.get(conv).and_then(|c| c.messages.iter().find(|m| m.id == msg)).is_some_and(|m| m.reactions.iter().any(|r| r.emoji == "👎" && bare_uri(&r.author) == self.model.me));
        if !mine {
            self.react_in(conv, msg, "👎", cx);
        }
        self.feed_ui.undo = Some((conv.to_owned(), msg.to_owned()));
        cx.notify();
    }

    /// Undo the last "not for me".
    pub fn feed_undo(&mut self, cx: &mut Context<Self>) {
        if let Some((c, m)) = self.feed_ui.undo.take() {
            self.react_in(&c, &m, "👎", cx);
        }
        cx.notify();
    }

    /// Swipe right, → or "dive in": a story opens on the right, news opens its comments.
    pub fn feed_dive(&mut self, it: &Item, window: &mut Window, cx: &mut Context<Self>) {
        if it.card.is_story() {
            let id = it.card.story.clone();
            if self.feed_ui.story.as_deref() != Some(id.as_str()) {
                self.feed_open_story(&id, window, cx);
            }
        } else {
            self.feed_ui.story = None;
            if self.feed_ui.thread.as_ref().is_none_or(|(c, m)| *c != it.conv || *m != it.msg) {
                self.feed_thread(&it.conv, &it.msg, window, cx);
            }
        }
    }

    /// "Mark as outdated" on a card without a date (question 1).
    pub fn feed_outdated(&mut self, conv: &str, msg: &str, cx: &mut Context<Self>) {
        self.react_in(conv, msg, super::OUTDATED, cx);
    }

    /// A ready question on a story (Expand, What came before?…): a comment to @copper.
    pub fn feed_ask_story(&mut self, ask: &str, cx: &mut Context<Self>) {
        let Some((conv, msg)) = self.feed_ui.thread.clone() else { return };
        if let Err(e) = copper_jami::send_message(&self.model.account, &conv, &format!("@copper {ask}"), &msg) {
            self.show_flash(format!("not sent: {e}"), cx);
        }
        cx.notify();
    }

    /// Catch up: the cards not seen yet (put away ones excluded), oldest first.
    pub fn feed_deck(&self) -> Vec<Item> {
        let mut v = self.feed_items();
        v.reverse();
        v.retain(|it| !it.reactions.iter().any(|x| bare_uri(&x.author) == self.model.me));
        v
    }

    /// A channel's recipe: ours from @copper, someone else's from the latest recipe card.
    pub fn feed_recipe(&self, conv: &str) -> Option<(Recipe, bool)> {
        if let Some(ch) = self.feed.as_ref().and_then(|a| a.state.channel(conv)) {
            return Some((ch.recipe.clone(), true));
        }
        let c = self.model.conversations.get(conv)?;
        c.messages.iter().rev().filter(|m| m.kind == MsgKind::Card).find_map(|m| self.feed_ui.card(&m.id, &m.text).and_then(|c| c.recipe)).map(|r| (r, false))
    }

    pub fn feed_select(&mut self, channel: Option<String>, cx: &mut Context<Self>) {
        self.feed_ui.channel = channel;
        self.feed_ui.recipe_open = false;
        self.feed_ui.thread = None;
        self.feed_ui.story = None;
        self.recipe_form = None;
        if self.mode == Mode::Comment && !self.feed_ui.copper_open {
            self.mode = Mode::Chat;
            self.configure_inputs(cx);
        }
        self.feed_ui.sending = None;
        self.feed_mark_read();
        cx.notify();
    }

    /// The posts shown count as read.
    pub fn feed_mark_read(&mut self) {
        let ids: Vec<String> = match &self.feed_ui.channel {
            Some(id) => vec![id.clone()],
            None => self.feed_channels().into_iter().filter(|c| c.on).map(|c| c.conv).collect(),
        };
        for id in ids {
            self.mark_read_pub(&id);
        }
    }

    pub fn feed_thread(&mut self, conv: &str, msg: &str, window: &mut Window, cx: &mut Context<Self>) {
        let same = self.feed_ui.thread.as_ref().is_some_and(|(c, m)| c == conv && m == msg);
        self.feed_ui.thread = if same { None } else { Some((conv.to_owned(), msg.to_owned())) };
        self.feed_ui.copper_open = false;
        if self.feed_ui.thread.is_some() {
            self.set_mode(Mode::Comment, window, cx);
        } else if self.mode == Mode::Comment {
            self.set_mode(Mode::Chat, window, cx);
        }
        cx.notify();
    }

    /// Enter in the comment field.
    pub fn feed_comment_submit(&mut self, text: String, cx: &mut Context<Self>) {
        let Some((conv, msg)) = self.feed_ui.thread.clone() else { return };
        if text.trim().is_empty() {
            return;
        }
        match copper_jami::send_message(&self.model.account, &conv, text.trim(), &msg) {
            Ok(()) => self.input.update(cx, |c, cx| c.clear(cx)),
            Err(e) => self.show_flash(format!("not sent: {e}"), cx),
        }
        cx.notify();
    }

    pub fn feed_react(&mut self, conv: &str, msg: &str, emoji: &str, cx: &mut Context<Self>) {
        self.react_in(conv, msg, emoji, cx);
    }

    /// Open a link in the browser (not from a test profile).
    pub fn feed_open(&mut self, url: &str, cx: &mut Context<Self>) {
        if !url.starts_with("http") {
            return;
        }
        if crate::app::own_profile() {
            return self.show_flash(format!("would open {url} (skipped in a test profile)"), cx);
        }
        let _ = std::process::Command::new("xdg-open").arg(url).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
    }

    /// "send to…": the card into a chat.
    pub fn feed_send_to(&mut self, conv: &str, msg: &str, target: &str, cx: &mut Context<Self>) {
        let text = self.model.conversations.get(conv).and_then(|c| c.messages.iter().find(|m| m.id == msg)).map(|m| m.text.clone());
        self.feed_ui.sending = None;
        let Some(mut text) = text else { return };
        // It arrives as the same card, without being part of a channel's thread.
        if let Some(mut c) = Card::decode(&text) {
            c.asked = false;
            text = c.encode();
        }
        let title = self.model.conversations.get(target).map(|c| c.title.clone()).unwrap_or_default();
        match copper_jami::send_message(&self.model.account, target, &text, "") {
            Ok(()) => self.show_flash(format!("sent to {title}"), cx),
            Err(e) => self.show_flash(format!("not sent: {e}"), cx),
        }
        cx.notify();
    }

    /// A topic in or out of the feed on this device; it keeps running.
    pub fn feed_filter(&mut self, conv: &str, cx: &mut Context<Self>) {
        if !self.feed_ui.hidden.remove(conv) {
            self.feed_ui.hidden.insert(conv.to_owned());
        }
        self.feed_ui.save_hidden();
        cx.notify();
    }

    /// A channel on or off: ours stops running; one we follow leaves the feed.
    pub fn feed_toggle(&mut self, conv: &str, cx: &mut Context<Self>) {
        let own = self.feed.as_ref().and_then(|a| a.state.channel(conv)).map(|c| c.on);
        match own {
            Some(on) => {
                if let Some(a) = self.feed.as_mut() {
                    a.set_on(conv, !on);
                }
            }
            None => {
                if !self.feed_ui.hidden.remove(conv) {
                    self.feed_ui.hidden.insert(conv.to_owned());
                }
                self.feed_ui.save_hidden();
            }
        }
        cx.notify();
    }

    /// "invite": a contact follows the channel (@copper adds them to it).
    pub fn feed_invite(&mut self, conv: &str, uri: &str, cx: &mut Context<Self>) {
        self.feed_ui.inviting = false;
        let name = self.model.name_of(uri);
        let r = match self.feed.as_mut() {
            Some(a) => a.invite(conv, uri),
            None => return,
        };
        match r {
            Ok(()) => self.show_flash(format!("{name} is invited: the channel appears in their feed once they accept"), cx),
            Err(e) => self.show_flash(format!("not invited: {e}"), cx),
        }
        cx.notify();
    }

    pub fn feed_run(&mut self, conv: &str, cx: &mut Context<Self>) {
        if let Some(a) = self.feed.as_mut() {
            a.run(conv, None);
            if let Some(e) = a.error.take() {
                self.show_flash(e, cx);
            } else {
                self.show_flash("running: the posts arrive in a minute or two", cx);
            }
        }
        cx.notify();
    }

    /// The × on a learned line.
    pub fn feed_unlearn(&mut self, conv: &str, i: usize, cx: &mut Context<Self>) {
        if let Some(a) = self.feed.as_mut() {
            a.edit(conv, |r| {
                if i < r.learned.len() {
                    r.learned.remove(i);
                }
            });
        }
        cx.notify();
    }

    /// Pictures the feed is waiting for.
    pub fn feed_poll(&mut self) {
        let want: Vec<String> = self.feed_ui.want.borrow_mut().drain().collect();
        for url in want {
            if self.feed_ui.images.contains_key(&url) || !self.feed_ui.fetching.insert(url.clone()) {
                continue;
            }
            let tx = self.tx.clone();
            std::thread::spawn(move || {
                let p = super::sources::cache_image(&url);
                let _ = tx.unbounded_send(AppMsg::FeedImage(url, p));
            });
        }
    }

    /// @copper's chat is there on our side too (its request accepted).
    pub fn copper_ready(&self) -> bool {
        self.feed.as_ref().is_some_and(|a| a.ready() && self.model.conversations.get(&a.state.chat).is_some_and(|c| !c.request))
    }

    /// The @copper chat's board: a word sent as if typed.
    pub fn copper_say(&mut self, text: &str, reply_to: &str, cx: &mut Context<Self>) -> bool {
        let Some(chat) = self.feed.as_ref().map(|a| a.state.chat.clone()).filter(|_| self.copper_ready()) else {
            self.show_flash("@copper's chat is not ready yet", cx);
            return false;
        };
        let ok = match copper_jami::send_message(&self.model.account, &chat, text, reply_to) {
            Ok(()) => true,
            Err(e) => {
                self.show_flash(format!("not sent: {e}"), cx);
                false
            }
        };
        cx.notify();
        ok
    }

    /// Is this the @copper chat (channels)?
    pub fn is_copper_chat(&self, conv: &str) -> bool {
        self.feed.as_ref().is_some_and(|a| !a.state.chat.is_empty() && a.state.chat == conv)
    }


    /// Open the @copper panel in the Feed tab; `prefill` starts the message.
    pub fn copper_panel(&mut self, prefill: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.tab != crate::app::Tab::Feed {
            self.set_tab(crate::app::Tab::Feed, window, cx);
        }
        self.feed_ui.copper_open = true;
        self.feed_ui.copper_seen = 0;
        self.feed_ui.thread = None;
        self.set_mode(Mode::CopperChat, window, cx);
        if !prefill.is_empty() {
            let p = prefill.to_owned();
            self.input.update(cx, |c, cx| c.set_text(&p, cx));
        }
        if let Some(chat) = self.feed.as_ref().map(|a| a.state.chat.clone()) {
            self.mark_read_pub(&chat);
        }
        cx.notify();
    }

    /// The Feed tab's panel on the right, if one is open.
    pub fn feed_side_open(&self) -> bool {
        self.tab == crate::app::Tab::Feed && (self.feed_ui.copper_open || self.feed_ui.story.is_some() || self.feed_ui.thread.is_some() || self.feed_ui.recipe_open && self.feed_ui.channel.is_some())
    }

    /// Close the Feed tab's panel on the right (the window's ✕ does this first).
    pub fn feed_close_side(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.feed_ui.copper_open {
            return self.copper_panel_close(window, cx);
        }
        if self.feed_ui.story.is_some() {
            self.feed_story_seen();
            self.feed_ui.story = None;
            self.feed_ui.thread = None;
        } else if self.feed_ui.thread.is_some() {
            self.feed_ui.thread = None;
            if self.mode == Mode::Comment {
                self.set_mode(Mode::Chat, window, cx);
            }
        } else {
            self.feed_ui.recipe_open = false;
        }
        cx.notify();
    }

    pub fn copper_panel_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.feed_ui.copper_open = false;
        self.feed_ui.copper_reply = None;
        if self.mode == Mode::CopperChat {
            self.set_mode(Mode::Chat, window, cx);
        }
        cx.notify();
    }
}

impl Copper {
    /// `copper feed …` (see `Request::Feed`).
    pub fn feed_request(&mut self, what: &str, arg: &str, text: &str, json: bool, cx: &mut Context<Self>) -> copper_quick::ipc::Reply {
        use copper_quick::ipc::Reply;
        use serde_json::json;
        let err = |m: &str| Reply::Error { message: m.to_owned() };
        if what == "setup" {
            if self.feed.is_some() {
                return Reply::Text { text: "@copper is set up already".into() };
            }
            self.setup_copper(cx);
            return match self.feed.as_ref() {
                Some(a) => Reply::Text { text: format!("@copper set up (account {}); its chat appears in a moment", a.state.agent) },
                None => err("could not set up @copper"),
            };
        }
        if let Some(r) = self.newsroom_request(what, arg, text, json, cx) {
            return r;
        }
        let find = |j: &Copper, name: &str| -> Option<String> {
            let n = name.trim().to_lowercase();
            j.feed_channels().into_iter().find(|c| c.conv == name || c.name.to_lowercase() == n).map(|c| c.conv)
        };
        match what {
            "channels" => {
                let rows = self.feed_channels();
                if json {
                    let v: Vec<_> = rows.iter().map(|r| json!({"id": r.conv, "name": r.name, "own": r.own, "on": r.on, "unread": r.unread, "by": r.by})).collect();
                    let ready = self.copper_ready();
                    return Reply::Text { text: serde_json::to_string(&json!({"copper": self.feed.as_ref().map(|a| json!({"ready": ready, "account": a.state.agent, "chat": a.state.chat})), "channels": v})).unwrap_or_default() };
                }
                let ready = self.copper_ready();
                let mut s = match self.feed.as_ref() {
                    Some(_) if ready => String::from("@copper: ready\n"),
                    Some(_) => String::from("@copper: being set up\n"),
                    None => String::from("@copper: not set up (copper feed setup)\n"),
                };
                for r in rows {
                    s += &format!("{}  {}{}{}  {}\n", if r.on { "on " } else { "off" }, r.name, if r.own { "" } else { " · by " }, r.by, r.conv);
                }
                Reply::Text { text: s.trim_end().to_owned() }
            }
            "posts" => {
                let keep = self.feed_ui.channel.clone();
                if !arg.is_empty() {
                    match find(self, arg) {
                        Some(c) => self.feed_ui.channel = Some(c),
                        None => return err("no such channel"),
                    }
                } else {
                    self.feed_ui.channel = None;
                }
                let n: usize = text.parse().unwrap_or(20);
                let items: Vec<Item> = self.feed_items().into_iter().take(n).collect();
                self.feed_ui.channel = keep;
                if json {
                    let v: Vec<_> = items
                        .iter()
                        .map(|i| json!({"id": i.msg, "channel": i.conv, "ts": i.ts, "card": i.card, "reactions": i.reactions.iter().map(|r| r.emoji.clone()).collect::<Vec<_>>(), "comments": i.comments}))
                        .collect();
                    return Reply::Text { text: serde_json::to_string(&v).unwrap_or_default() };
                }
                let s = items.iter().map(|i| format!("{}  [{}] {} · {}\n    {}", i.msg, i.card.source.kind, i.card.title, i.card.channel, i.card.url)).collect::<Vec<_>>().join("\n");
                Reply::Text { text: if s.is_empty() { "no posts".into() } else { s } }
            }
            "say" => {
                if !self.copper_ready() {
                    return err("@copper is not ready (copper feed setup, then wait for its chat)");
                }
                if self.copper_say(text, "", cx) {
                    Reply::Text { text: "sent to @copper".into() }
                } else {
                    err("not sent")
                }
            }
            "run" => {
                let Some(a) = self.feed.as_mut() else { return err("@copper is not set up") };
                if arg == "all" {
                    let ids: Vec<String> = a.state.channels.iter().filter(|c| c.on).map(|c| c.id.clone()).collect();
                    for id in &ids {
                        a.run(id, None);
                    }
                    return Reply::Text { text: format!("running {} channels", ids.len()) };
                }
                let Some(id) = a.state.find(arg).map(|c| c.id.clone()) else { return err("no such channel of yours") };
                a.run(&id, None);
                match a.error.take() {
                    Some(e) => err(&e),
                    None => Reply::Text { text: "running".into() },
                }
            }
            "on" | "off" => {
                let Some(id) = find(self, arg) else { return err("no such channel") };
                let on = self.feed_channels().into_iter().find(|c| c.conv == id).map(|c| c.on).unwrap_or(false);
                if on != (what == "on") {
                    self.feed_toggle(&id, cx);
                }
                Reply::Text { text: format!("{what}") }
            }
            "comment" | "react" => {
                let conv = self.model.conversations.values().find(|c| c.messages.iter().any(|m| m.id == arg)).map(|c| c.id.clone());
                let Some(conv) = conv else { return err("no such post or card") };
                if what == "react" {
                    self.feed_react(&conv, arg, text, cx);
                    return Reply::Done;
                }
                match copper_jami::send_message(&self.model.account, &conv, text, arg) {
                    Ok(()) => Reply::Done,
                    Err(e) => err(&e.to_string()),
                }
            }
            "usage" => {
                let Some(a) = self.feed.as_ref() else { return err("@copper is not set up") };
                if json {
                    let week = super::usage_since(&a.owner, super::today_start() - 6 * 86_400);
                    return Reply::Text { text: serde_json::to_string(&week).unwrap_or_default() };
                }
                Reply::Text { text: a.usage_text() }
            }
            "ask" => {
                // `arg`: a card to ask about in its comments, or none: in the chat.
                let Some(live) = self.feed.as_ref().map(|a| a.state.live.clone()).filter(|l| self.model.conversations.get(l).is_some_and(|c| !c.request)) else {
                    return err("@copper's live chat is not ready");
                };
                match copper_jami::send_message(&self.model.account, &live, text, arg) {
                    Ok(()) => Reply::Text { text: "asked @copper".into() },
                    Err(e) => err(&e.to_string()),
                }
            }
            "card" => {
                // `arg`: the chat; `text`: {"title", "links", "text"}.
                let Ok(conv) = self.target_pub(arg) else { return err("no such chat") };
                let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
                let s = |k: &str| v[k].as_str().unwrap_or("").to_owned();
                let Some(mut card) = card_from_form(&s("title"), &s("links"), &s("text")) else { return err("a card needs a title, a link or some text") };
                let tx = self.tx.clone();
                std::thread::spawn(move || {
                    if !card.url.is_empty() {
                        card.image = match crate::media::youtube_id(&card.url) {
                            Some(id) => format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg"),
                            None => super::sources::page_image(&card.url).unwrap_or_default(),
                        };
                    }
                    let _ = tx.unbounded_send(AppMsg::CardReady(conv, card.encode()));
                });
                Reply::Text { text: "card posted".into() }
            }
            "invite" => {
                let Some(id) = self.feed.as_ref().and_then(|a| a.state.find(arg)).map(|c| c.id.clone()) else { return err("no such channel of yours") };
                let Some(uri) = self.model.contact_named(text) else { return err("no such contact") };
                let r = self.feed.as_mut().map(|a| a.invite(&id, &uri));
                match r {
                    Some(Ok(())) => Reply::Text { text: format!("invited {}", self.model.name_of(&uri)) },
                    Some(Err(e)) => err(&e.to_string()),
                    None => err("@copper is not set up"),
                }
            }
            "stories" => {
                let keep = self.feed_ui.archived;
                self.feed_ui.archived = true;
                let v = self.feed_stories();
                self.feed_ui.archived = keep;
                if json {
                    let v: Vec<_> = v
                        .iter()
                        .map(|i| json!({"id": i.card.story, "message": i.msg, "conversation": i.conv, "title": i.card.title, "origin": i.card.origin, "entries": i.card.entries.len(), "updated": i.card.updated, "archived": i.card.archived, "log": i.card.log, "read": self.feed_ui.story_read(&i.card.story)}))
                        .collect();
                    return Reply::Text { text: serde_json::to_string(&v).unwrap_or_default() };
                }
                let s = v.iter().map(|i| format!("{}  {} · {} · {} entries{}", i.card.story, i.card.title, super::origin_name(&i.card.origin), i.card.entries.len(), if i.card.archived { " · archived" } else { "" })).collect::<Vec<_>>().join("\n");
                Reply::Text { text: if s.is_empty() { "no stories".into() } else { s } }
            }
            "story" => {
                let keep = self.feed_ui.archived;
                self.feed_ui.archived = true;
                let found = self.feed_stories().into_iter().find(|i| i.card.story == arg || i.card.title.to_lowercase() == arg.to_lowercase());
                self.feed_ui.archived = keep;
                let Some(i) = found else { return err("no such story") };
                if json {
                    return Reply::Text { text: serde_json::to_string(&json!({"id": i.card.story, "message": i.msg, "conversation": i.conv, "versions": i.versions, "comments": i.comments, "card": i.card, "followers": self.story_followers(&i.conv)})).unwrap_or_default() };
                }
                let c = &i.card;
                let mut s = format!("{} ({}, {})\n", c.title, super::origin_name(&c.origin), c.when());
                for l in &c.log {
                    s += &format!("  {l}\n");
                }
                if !c.summary.is_empty() {
                    s += &format!("{}\n", c.summary);
                }
                for e in &c.entries {
                    s += &format!("{} {} {}\n", match e.mark.as_str() { "new" => "★", "late" => "◷", "fix" => "✎", _ => "·" }, super::iso_day(e.date), e.title);
                }
                Reply::Text { text: s.trim_end().to_owned() }
            }
            "research" | "follow" => {
                let Some(a) = self.feed.as_mut() else { return err("@copper is not set up") };
                if text.trim().is_empty() {
                    return err("what to research or follow?");
                }
                let (cost, known) = a.research_cost();
                let model = a.state.roles.research.clone();
                a.research(text.trim(), if what == "follow" { "topic" } else { "question" }, if what == "follow" { "week" } else { "off" });
                match a.error.take() {
                    Some(e) => err(&e),
                    None => Reply::Text { text: format!("researching with {model}, about ${cost:.2}{}; the story appears in Stories", if known { "" } else { " (a guess)" }) },
                }
            }
            "story-archive" | "story-unarchive" | "story-delete" | "story-merge" | "story-every" | "story-refresh" => {
                let Some(a) = self.feed.as_mut() else { return err("@copper is not set up") };
                let Some(id) = a.state.find_story(arg).map(|s| s.card.story.clone()) else { return err("no such story of yours") };
                match what {
                    "story-archive" => a.archive_story(&id, true),
                    "story-unarchive" => a.archive_story(&id, false),
                    "story-delete" => a.delete_story(&id),
                    "story-refresh" => a.refresh_story(&id),
                    "story-every" => {
                        if !["week", "month", "off"].contains(&text) {
                            return err("week, month or off");
                        }
                        a.follow_story(&id, text);
                    }
                    _ => {
                        let Some(to) = a.state.find_story(text).map(|s| s.card.story.clone()) else { return err("no story to merge into") };
                        if to == id {
                            return err("the same story");
                        }
                        a.merge_stories(&id, &to);
                    }
                }
                Reply::Done
            }
            "not-for-me" | "outdated" | "undo" => {
                if what == "undo" {
                    if self.feed_ui.undo.is_none() {
                        return err("nothing to undo");
                    }
                    self.feed_undo(cx);
                    return Reply::Done;
                }
                let conv = self.model.conversations.values().find(|c| c.messages.iter().any(|m| m.id == arg)).map(|c| c.id.clone());
                let Some(conv) = conv else { return err("no such post") };
                if what == "outdated" {
                    self.feed_outdated(&conv, arg, cx);
                } else {
                    self.feed_not_for_me(&conv, arg, cx);
                }
                Reply::Done
            }
            "undated" => {
                let Some(a) = self.feed.as_ref() else { return err("@copper is not set up") };
                if json {
                    return Reply::Text { text: serde_json::to_string(&a.state.undated.iter().map(|(k, u)| json!({"channel": k, "posted": u.posted, "outdated": u.outdated})).collect::<Vec<_>>()).unwrap_or_default() };
                }
                Reply::Text { text: a.undated_text() }
            }
            "deck" => {
                let v = self.feed_deck();
                if json {
                    return Reply::Text { text: serde_json::to_string(&v.iter().map(|i| json!({"id": i.msg, "title": i.card.title, "story": i.card.story})).collect::<Vec<_>>()).unwrap_or_default() };
                }
                Reply::Text { text: format!("{} to catch up{}", v.len(), v.first().map(|i| format!(", next: {}", i.card.title)).unwrap_or_default()) }
            }
            "model" => {
                let Some(role) = super::Role::ALL.into_iter().find(|r| r.name() == arg) else { return err("role: scout, writer, chat or research") };
                let Some(a) = self.feed.as_mut() else { return err("@copper is not set up") };
                if !super::MODELS.contains(&text) && !(text.starts_with("local:") && super::llm::can(text)) {
                    return err("haiku, sonnet, opus, or local:<provider> (copper provider list)");
                }
                a.set_model(role, text);
                Reply::Text { text: format!("{arg}: {text}") }
            }
            _ => err("unknown feed command"),
        }
    }
}

/// The recipe as a form (user, 2026-12-03: fields and buttons, the JSON underneath).
pub struct RecipeForm {
    pub channel: String,
    /// What Save keeps.
    pub draft: Recipe,
    pub name: gpui::Entity<crate::composer::Composer>,
    pub prompt: gpui::Entity<crate::composer::Composer>,
    /// The "add" fields: looks for, skips, a source's target, a time.
    pub add: [gpui::Entity<crate::composer::Composer>; 4],
    /// The kind of the source being added.
    pub source_kind: String,
}

/// How a source's target is written, by kind.
pub fn source_hint(kind: &str) -> &'static str {
    match kind {
        "hn" => "words to search Hacker News for (empty: the front page)",
        "reddit" => "r/name, or search:words",
        "youtube" => "@handle, or the channel's UC… id",
        "rss" => "the feed's address (https://…/feed.xml)",
        "github" => "owner/repo (its releases)",
        _ => "words to search the web for",
    }
}

impl Copper {
    /// Open the form for one of our channels.
    pub fn recipe_form_open(&mut self, conv: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(r) = self.feed.as_ref().and_then(|a| a.state.channel(conv)).map(|c| c.recipe.clone()) else { return };
        let theme = self.theme.clone();
        let field = |cx: &mut Context<Self>, key: &str, placeholder: &str, text: &str| {
            let e = cx.new(crate::composer::Composer::new);
            let (k, p, t, th) = (key.to_owned(), placeholder.to_owned(), text.to_owned(), theme.clone());
            e.update(cx, |c, cx| {
                c.configure(k, th, true);
                c.set_placeholder(p);
                c.set_text(&t, cx);
            });
            e
        };
        let name = field(cx, "rf-name", "The channel's name", &r.name);
        let prompt = field(cx, "rf-prompt", "What it is about, in your words", &r.prompt);
        let add = [
            field(cx, "rf-add-0", "Add something it looks for, then Enter", ""),
            field(cx, "rf-add-1", "Add something it skips, then Enter", ""),
            field(cx, "rf-add-2", source_hint("reddit"), ""),
            field(cx, "rf-add-3", "A time, like 18:30, then Enter", ""),
        ];
        for (i, e) in add.iter().enumerate() {
            cx.subscribe(e, move |this, _, _: &crate::composer::Submit, cx| this.recipe_form_add(i, cx)).detach();
        }
        self.recipe_form = Some(RecipeForm { channel: conv.to_owned(), draft: r, name: name.clone(), prompt, add, source_kind: "reddit".into() });
        self.feed_ui.copper_open = false;
        window.focus(&name.focus_handle(cx));
        cx.notify();
    }

    /// Enter in an "add" field.
    pub fn recipe_form_add(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(f) = self.recipe_form.as_mut() else { return };
        let text = f.add[i].read(cx).text().trim().to_owned();
        if text.is_empty() && !(i == 2 && f.source_kind == "hn") {
            return;
        }
        match i {
            0 => f.draft.looks_for.push(text),
            1 => f.draft.skips.push(text),
            2 => f.draft.sources.push(super::SourceSpec { kind: f.source_kind.clone(), target: text, label: String::new() }),
            _ => {
                let ok = text.split_once(':').is_some_and(|(h, m)| h.trim().parse::<u32>().is_ok_and(|h| h < 24) && m.trim().len() == 2 && m.trim().parse::<u32>().is_ok_and(|m| m < 60));
                if !ok {
                    return self.show_flash("a time is HH:MM, like 18:30", cx);
                }
                let (h, m) = text.split_once(':').unwrap_or_default();
                let t = format!("{:02}:{}", h.trim().parse::<u32>().unwrap_or(0), m.trim());
                if !f.draft.times.contains(&t) {
                    f.draft.times.push(t);
                    f.draft.times.sort();
                }
            }
        }
        f.add[i].update(cx, |c, cx| c.clear(cx));
        cx.notify();
    }

    pub fn recipe_form_edit(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut RecipeForm)) {
        if let Some(f) = self.recipe_form.as_mut() {
            change(f);
            if f.add[2].read(cx).text().is_empty() {
                let hint = source_hint(&f.source_kind);
                f.add[2].update(cx, |c, _| c.set_placeholder(hint));
            }
        }
        cx.notify();
    }

    pub fn recipe_form_save(&mut self, cx: &mut Context<Self>) {
        let Some(f) = self.recipe_form.as_ref() else { return };
        let mut r = f.draft.clone();
        r.name = f.name.read(cx).text().trim().to_owned();
        r.prompt = f.prompt.read(cx).text().trim().to_owned();
        if r.name.is_empty() {
            return self.show_flash("the channel needs a name", cx);
        }
        if r.times.is_empty() {
            return self.show_flash("give it at least one time to run", cx);
        }
        let conv = f.channel.clone();
        let name = r.name.clone();
        if let Some(a) = self.feed.as_mut() {
            a.edit(&conv, |old| *old = r);
        }
        // The title follows the name.
        if let Some(agent) = self.feed.as_ref().map(|a| a.state.agent.clone()) {
            let mut infos = copper_jami::Details::new();
            infos.insert("title".into(), name);
            let _ = copper_jami::update_conversation_infos(&agent, &conv, &infos);
        }
        self.recipe_form = None;
        self.show_flash("recipe saved", cx);
    }

    pub fn recipe_form_close(&mut self, cx: &mut Context<Self>) {
        self.recipe_form = None;
        cx.notify();
    }
}

/// A card written by hand in a chat (user, 2026-12-03): posted like @copper's cards, with
/// reactions and comments, so it works as a thread.
pub struct CardForm {
    pub conv: String,
    pub title: gpui::Entity<crate::composer::Composer>,
    /// One or more links (several make a story).
    pub links: gpui::Entity<crate::composer::Composer>,
    pub text: gpui::Entity<crate::composer::Composer>,
}

/// Where a link points, as a card's source.
pub fn link_source(url: &str) -> super::Source {
    let host = url.split("//").nth(1).unwrap_or(url).split('/').next().unwrap_or("").trim_start_matches("www.").to_owned();
    let kind = if host.contains("youtube.com") || host.contains("youtu.be") {
        "youtube"
    } else if host.contains("reddit.com") {
        "reddit"
    } else if host.contains("github.com") {
        "github"
    } else if host.contains("ycombinator.com") {
        "hn"
    } else if host.contains("wikipedia.org") {
        "wikipedia"
    } else {
        "web"
    };
    super::Source { kind: kind.into(), name: host }
}

/// The card a form makes (the picture is looked up after).
pub fn card_from_form(title: &str, links: &str, text: &str) -> Option<Card> {
    let urls: Vec<String> = links.split_whitespace().filter(|w| w.starts_with("http")).map(str::to_owned).collect();
    let title = title.trim();
    let text = text.trim();
    if title.is_empty() && text.is_empty() && urls.is_empty() {
        return None;
    }
    let first = urls.first().cloned().unwrap_or_default();
    let source = if first.is_empty() { super::Source { kind: "note".into(), name: String::new() } } else { link_source(&first) };
    let story = urls.len() > 1;
    Some(Card {
        kind: if story { Kind::Story } else { Kind::Post },
        title: if title.is_empty() { text.lines().next().unwrap_or(&first).chars().take(80).collect() } else { title.to_owned() },
        url: first,
        source,
        summary: text.to_owned(),
        links: if story { urls.iter().map(|u| super::Link { title: link_source(u).name, url: u.clone(), kind: link_source(u).kind, date: 0 }).collect() } else { vec![] },
        ..Default::default()
    })
}

impl Copper {
    /// The card button beside the attachment one.
    pub fn card_form_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(conv) = self.selected.clone() else { return };
        if self.card_form.as_ref().is_some_and(|f| f.conv == conv) {
            self.card_form = None;
            return cx.notify();
        }
        let theme = self.theme.clone();
        let field = |cx: &mut Context<Self>, key: &str, placeholder: &str| {
            let e = cx.new(crate::composer::Composer::new);
            let (k, p, th) = (key.to_owned(), placeholder.to_owned(), theme.clone());
            e.update(cx, |c, _| {
                c.configure(k, th, true);
                c.set_placeholder(p);
            });
            e
        };
        let title = field(cx, "cf-title", "Title");
        let links = field(cx, "cf-links", "Link (several, space apart, make a story)");
        let text = field(cx, "cf-text", "What it is about (Shift+Enter: new line), then Enter to post");
        for e in [&title, &links, &text] {
            cx.subscribe(e, |this, _, _: &crate::composer::Submit, cx| this.card_form_post(cx)).detach();
        }
        window.focus(&title.focus_handle(cx));
        self.card_form = Some(CardForm { conv, title, links, text });
        cx.notify();
    }

    /// Post the card: its picture (a video's thumbnail, the page's) is found first.
    pub fn card_form_post(&mut self, cx: &mut Context<Self>) {
        let Some(f) = self.card_form.as_ref() else { return };
        let Some(mut card) = card_from_form(&f.title.read(cx).text(), &f.links.read(cx).text(), &f.text.read(cx).text()) else {
            return self.show_flash("a card needs a title, a link or some text", cx);
        };
        let conv = f.conv.clone();
        self.card_form = None;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            if !card.url.is_empty() {
                card.image = match crate::media::youtube_id(&card.url) {
                    Some(id) => format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg"),
                    None => super::sources::page_image(&card.url).unwrap_or_default(),
                };
            }
            let _ = tx.unbounded_send(AppMsg::CardReady(conv, card.encode()));
        });
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_makes_a_card() {
        let c = card_from_form("Dolomites", "https://www.youtube.com/watch?v=dQw4w9WgXcQ", "Four days hut to hut").unwrap();
        assert_eq!(c.kind, Kind::Post);
        assert_eq!(c.source.kind, "youtube");
        let s = card_from_form("", "https://a.org/x https://reddit.com/r/y", "Two takes").unwrap();
        assert_eq!(s.kind, Kind::Story);
        assert_eq!(s.title, "Two takes");
        assert_eq!(s.links.len(), 2);
        assert_eq!(s.links[1].kind, "reddit");
        let n = card_from_form("Idea", "", "").unwrap();
        assert_eq!(n.source.kind, "note");
        assert!(card_from_form(" ", "", "").is_none());
    }
}
