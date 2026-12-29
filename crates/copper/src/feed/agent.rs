//! @copper, the agent that runs an account's channels (discussion 2026-12-03-feed).
//!
//! It is a Jami account of its own on this machine (`State::agent`), a contact of its
//! owner: their conversation is the @copper chat, pinned in Chats. Each channel is a
//! conversation @copper started with the owner in it. @copper reads what arrives on its own
//! account: the owner's messages in the chat, comments that call @copper on a card,
//! reactions to cards. Model calls run on threads and come back as [`Done`].
//!
//! Only the owner talks to it, unless a channel lets its members call it.

use std::collections::{HashMap, HashSet};

use anyhow::{bail, Result};
use copper_jami::{Event, SwarmMessage};
use serde_json::{json, Value};

use super::run::{self, Brief, Researched, RunOut, Update};
use super::{llm, story, Card, Channel, Feedback, Kind, Recipe, Role, SourceSpec, State, Story, Usage};
use crate::model::bare_uri;

/// What a thread finished.
#[derive(Debug)]
pub enum Done {
    /// A channel ran; `dry`: "try once" of a draft (the chat message it answers), nothing
    /// posted in a channel.
    Run { channel: String, out: RunOut, dry: Option<String> },
    /// The chat model answered the owner's message `to`.
    Chat { to: String, value: Result<Value>, usage: Option<Usage> },
    /// The live chat's model answered: in the chat (`root` empty) or in card `root`'s
    /// comments.
    Live { root: String, value: Result<Value>, usage: Option<Usage> },
    /// The chat model answered a comment (`to`) on card `card` of `channel`.
    Comment { channel: String, card: String, to: String, value: Result<Value>, usage: Option<Usage> },
    /// Lines learned from reactions.
    Learned { channel: String, lines: Vec<super::Learned>, usage: Vec<Usage> },
    /// More found on a topic someone asked about.
    More { channel: String, out: RunOut },
    /// A question or a topic researched into a story.
    Researched { question: String, origin: String, every: String, res: Researched },
    /// A followed story looked at again.
    Refreshed { story: String, update: Option<Update>, usage: Vec<Usage>, error: Option<String> },
    /// The editor's plan, an assignment, a story's chapters.
    Planned { res: Result<llm::Answer> },
    Assigned { id: String, res: Result<llm::Answer> },
    Arranged { story: String, now: bool, res: Result<llm::Answer> },
    /// A channel's week as a story.
    Digest { channel: String, card: Option<Card>, usage: Vec<Usage>, error: Option<String> },
}

pub type Tx = std::sync::Arc<dyn Fn(Done) + Send + Sync>;

pub struct Agent {
    /// The owner's account.
    pub owner: String,
    pub state: State,
    /// Channels running now.
    pub busy: HashSet<String>,
    /// The chat is thinking.
    pub thinking: bool,
    /// Cards @copper posted, by message id: (conversation, card).
    cards: HashMap<String, (String, Card)>,
    /// The chat's latest messages, oldest first: (from the owner, text).
    chat_log: Vec<(bool, String)>,
    /// The live chat's latest messages (not comments), oldest first.
    live_log: Vec<(bool, String)>,
    /// Cards in the live chat (anyone's) and their comments, oldest first.
    live_cards: HashMap<String, Card>,
    threads: HashMap<String, Vec<(bool, String)>>,
    live_asked: bool,
    /// Messages already handled (a message can arrive twice).
    handled: HashSet<String>,
    contact_asked: bool,
    loaded: bool,
    /// The newest draft @copper posted in the chat (its message id).
    last_draft: Option<String>,
    /// Research asked in the chat, waiting for "go" (its cost was shown): (question,
    /// origin).
    pending: Option<(String, String)>,
    /// Stories being researched or looked at again.
    pub researching: HashSet<String>,
    pub(super) tx: Tx,
    /// The editor is making the plan; assignments out now.
    pub planning: bool,
    pub(super) out: HashSet<String>,
    /// The last problem, for the UI.
    pub error: Option<String>,
}

/// A channel conversation says so in its description.
pub const CHANNEL_DESC: &str = "copper channel";
/// So does the live chat.
pub const LIVE_DESC: &str = "copper live";

impl Agent {
    /// @copper for `owner` if it was set up here.
    pub fn load(owner: &str, tx: Tx) -> Option<Agent> {
        let state = State::load(owner);
        (!state.agent.is_empty()).then(|| Agent::new(owner, state, tx))
    }

    fn new(owner: &str, state: State, tx: Tx) -> Agent {
        Agent {
            owner: owner.to_owned(),
            state,
            busy: HashSet::new(),
            thinking: false,
            cards: HashMap::new(),
            chat_log: vec![],
            live_log: vec![],
            live_cards: HashMap::new(),
            threads: HashMap::new(),
            live_asked: false,
            handled: HashSet::new(),
            contact_asked: false,
            loaded: false,
            last_draft: None,
            pending: None,
            researching: HashSet::new(),
            tx,
            planning: false,
            out: HashSet::new(),
            error: None,
        }
    }

    /// Make @copper for `owner` (whose URI is `owner_uri`): a new local account, no name
    /// on the name server.
    pub fn setup(owner: &str, owner_uri: &str, owner_name: &str, tx: Tx) -> Result<Agent> {
        if owner_uri.is_empty() {
            bail!("the account is not ready yet");
        }
        let name = display_name(owner_name);
        let id = copper_jami::create_account(&name)?;
        let state = State { agent: id, owner_uri: owner_uri.to_owned(), owner_name: owner_name.to_owned(), ..Default::default() };
        state.save(owner)?;
        let mut a = Agent::new(owner, state, tx);
        a.tick();
        Ok(a)
    }

    pub(super) fn save(&mut self) {
        if let Err(e) = self.state.save(&self.owner) {
            self.error = Some(format!("could not save @copper's state: {e:#}"));
        }
    }

    pub fn ready(&self) -> bool {
        !self.state.chat.is_empty()
    }

    /// Every minute and after events: finish setting up, start due runs.
    pub fn tick(&mut self) {
        let agent = self.state.agent.clone();
        if self.state.agent_uri.is_empty() {
            if let Ok(uri) = copper_jami::account_uri(&agent) {
                if !uri.is_empty() {
                    self.state.agent_uri = bare_uri(&uri).to_owned();
                    self.save();
                }
            }
            return;
        }
        // Its name and picture: "copper · <owner>", the logo.
        let name = display_name(&self.state.owner_name);
        if self.state.shown_as != name {
            set_logo(&agent, &name);
            self.state.shown_as = name;
            self.save();
        }
        if self.state.chat.is_empty() {
            let found = copper_jami::contacts(&agent)
                .unwrap_or_default()
                .into_iter()
                .find(|c| c.get("id").is_some_and(|i| bare_uri(i) == self.state.owner_uri))
                .and_then(|c| c.get("conversationId").cloned())
                .filter(|c| !c.is_empty());
            match found {
                Some(conv) => {
                    self.state.chat = conv.clone();
                    self.save();
                    let _ = copper_jami::send_message(&agent, &conv, "Hi, I'm @copper. Tell me what you'd like to follow and I'll make a channel for it: a topic, some subreddits, YouTube channels, blogs, GitHub projects. Or press “new channel”.", "");
                }
                None if !self.contact_asked => {
                    self.contact_asked = true;
                    if let Err(e) = copper_jami::add_contact(&agent, &self.state.owner_uri) {
                        self.error = Some(format!("@copper could not add you: {e:#}"));
                    }
                }
                None => {}
            }
            return;
        }
        // The live chat (also for @copper set up before it existed).
        if self.state.live.is_empty() && !self.live_asked {
            self.live_asked = true;
            match copper_jami::start_conversation(&agent) {
                Ok(conv) => {
                    let mut infos = copper_jami::Details::new();
                    infos.insert("title".into(), "copper".into());
                    infos.insert("description".into(), format!("{LIVE_DESC} · {}", self.state.owner_uri));
                    let _ = copper_jami::update_conversation_infos(&agent, &conv, &infos);
                    let _ = copper_jami::add_member(&agent, &conv, &self.state.owner_uri);
                    self.state.live = conv.clone();
                    self.save();
                    let _ = copper_jami::send_message(&agent, &conv, "Ask me anything: a question, a topic, “tell me the story of…”. Each question starts a thread; I answer with sources, and with a story when there is one to tell.", "");
                }
                // Its account is still starting: tried again at the next tick.
                Err(_) => self.live_asked = false,
            }
        }
        if !self.loaded {
            self.loaded = true;
            let _ = copper_jami::load_conversation(&agent, &self.state.chat, "", 30);
            if !self.state.live.is_empty() {
                let _ = copper_jami::load_conversation(&agent, &self.state.live, "", 300);
            }
            for c in self.state.channels.clone() {
                let _ = copper_jami::load_conversation(&agent, &c.id, "", 200);
            }
        }
        // Runs that are due: a time of the day passed since the last run.
        let start = super::today_start();
        let now = super::now();
        let due: Vec<String> = self
            .state
            .channels
            .iter()
            .filter(|c| c.on && !self.busy.contains(&c.id))
            .filter(|c| {
                c.recipe.times.iter().filter_map(|t| t.split_once(':')).filter_map(|(h, m)| Some(h.trim().parse::<i64>().ok()? * 3600 + m.trim().parse::<i64>().ok()? * 60)).any(|at| {
                    let at = start + at;
                    at <= now && c.last_run < at && now - at < 3 * 3600
                })
            })
            .map(|c| c.id.clone())
            .collect();
        for id in due {
            self.run(&id, None);
        }
        // A channel's week (or month), once it has run in that time.
        let digests: Vec<String> = self
            .state
            .channels
            .iter()
            .filter(|c| c.on && c.last_run > 0 && !self.busy.contains(&c.id))
            .filter(|c| {
                let days = match c.recipe.digest.as_str() {
                    "week" => 7,
                    "month" => 30,
                    _ => return false,
                };
                let last = self.state.digests.get(&c.id).copied().unwrap_or(0);
                // The first one a period after the channel was first digested or made.
                if last == 0 {
                    return false;
                }
                now - last >= days * 86_400
            })
            .map(|c| c.id.clone())
            .collect();
        for id in digests {
            self.digest(&id);
        }
        for c in self.state.channels.clone() {
            self.state.digests.entry(c.id.clone()).or_insert(now);
        }
        // Followed topics and research looked at again.
        let refresh: Vec<String> = self
            .state
            .stories
            .iter()
            .filter(|s| !s.card.archived && !self.researching.contains(&s.card.story))
            .filter(|s| match s.every.as_str() {
                "week" => now - s.card.updated >= 7 * 86_400,
                "month" => now - s.card.updated >= 30 * 86_400,
                _ => false,
            })
            .map(|s| s.card.story.clone())
            .collect();
        for id in refresh.into_iter().take(2) {
            self.refresh_story(&id);
        }
        self.editor_tick();
    }

    /// The owner's account side: accept what @copper sends (its contact request, channels).
    pub fn from_agent(&self, from: &str) -> bool {
        !self.state.agent_uri.is_empty() && bare_uri(from) == self.state.agent_uri
    }

    /// An event on @copper's own account. Returns whether the UI should redraw.
    pub fn on_event(&mut self, ev: &Event) -> bool {
        let agent = self.state.agent.clone();
        match ev {
            Event::Registration { account, .. } | Event::AccountDetails { account } if *account == agent => {
                self.tick();
                true
            }
            Event::ContactAdded { account, .. } | Event::ConversationReady { account, .. } if *account == agent => {
                self.tick();
                true
            }
            Event::SwarmLoaded { account, conversation, messages, .. } if *account == agent => {
                for m in messages {
                    self.remember(conversation, m);
                }
                false
            }
            Event::MessageReceived { account, conversation, message } if *account == agent => {
                tracing::info!(conversation = %conversation, author = %bare_uri(message.author()), kind = %message.kind, text = %message.text().chars().take(60).collect::<String>(), "@copper received");
                self.remember(conversation, message);
                self.received(conversation, message);
                true
            }
            Event::ReactionAdded { account, conversation, message, reaction } if *account == agent => {
                let author = reaction.get("author").map(|a| bare_uri(a).to_owned()).unwrap_or_default();
                if author == self.state.agent_uri {
                    return false;
                }
                if let Some((_, card)) = self.cards.get(message) {
                    let emoji = reaction.get("body").cloned().unwrap_or_default();
                    if emoji == super::OUTDATED {
                        // "Mark as outdated" on an undated card: counted, to see how many
                        // undated items are old (question 1).
                        self.state.undated.entry(conversation.clone()).or_default().outdated += 1;
                    } else {
                        let fb = Feedback { title: card.title.clone(), emoji, at: super::now() };
                        self.state.feedback.entry(conversation.clone()).or_default().push(fb);
                    }
                    self.save();
                }
                false
            }
            _ => false,
        }
    }

    fn remember(&mut self, conversation: &str, m: &SwarmMessage) {
        let author = bare_uri(m.author()).to_owned();
        let text = m.text();
        if conversation == self.state.chat && m.kind == "text/plain" && !text.is_empty() && m.body.get("react-to").is_none_or(|r| r.is_empty()) {
            let mine = author == self.state.owner_uri;
            let line = super::Card::decode(text).map(|c| format!("[card {:?}: {}]", c.kind, c.title)).unwrap_or_else(|| text.to_owned());
            self.chat_log.push((mine, line));
            if self.chat_log.len() > 20 {
                self.chat_log.remove(0);
            }
        }
        if conversation == self.state.live && m.kind == "text/plain" && !text.is_empty() && m.body.get("react-to").is_none_or(|r| r.is_empty()) {
            let reply = m.body.get("reply-to").cloned().unwrap_or_default();
            let card = Card::decode(text);
            let line = card.as_ref().map(|c| format!("[card: {}] {} {}", c.title, c.summary, c.links.iter().map(|l| l.url.as_str()).chain(std::iter::once(c.url.as_str())).collect::<Vec<_>>().join(" "))).unwrap_or_else(|| text.to_owned());
            let mine = author == self.state.owner_uri;
            if let Some(c) = card {
                self.live_cards.insert(m.id.clone(), c);
            }
            if !reply.is_empty() && self.live_cards.contains_key(&reply) {
                let t = self.threads.entry(reply).or_default();
                t.push((mine, line));
                if t.len() > 30 {
                    t.remove(0);
                }
            } else {
                self.live_log.push((mine, line));
                if self.live_log.len() > 16 {
                    self.live_log.remove(0);
                }
            }
        }
        if author == self.state.agent_uri {
            if let Some(c) = Card::decode(text) {
                if let (Kind::Draft, Some(r)) = (c.kind, c.recipe.clone()) {
                    self.state.drafts.entry(m.id.clone()).or_insert(r);
                    self.last_draft = Some(m.id.clone());
                }
                if c.is_story() {
                    if let Some(s) = self.state.story_mut(&c.story) {
                        if !s.msgs.contains(&m.id) {
                            s.msgs.push(m.id.clone());
                        }
                    }
                }
                self.cards.insert(m.id.clone(), (conversation.to_owned(), c));
            }
        }
    }

    /// A message someone else wrote where @copper is.
    fn received(&mut self, conversation: &str, m: &SwarmMessage) {
        let author = bare_uri(m.author()).to_owned();
        if author == self.state.agent_uri || m.kind != "text/plain" || !self.handled.insert(m.id.clone()) {
            return;
        }
        let text = m.text().trim().to_owned();
        if text.is_empty() || m.body.get("react-to").is_some_and(|r| !r.is_empty()) {
            return;
        }
        let reply_to = m.body.get("reply-to").cloned().unwrap_or_default();
        if conversation == self.state.chat {
            if author == self.state.owner_uri {
                self.chat(&m.id, &text, &reply_to);
            }
            return;
        }
        if conversation == self.state.live {
            // A card of the owner's is a post, not a question; a comment on a card is
            // answered in its thread, anything else in the chat.
            if author == self.state.owner_uri && !super::is_card(&text) {
                let thread = if self.live_cards.contains_key(&reply_to) { reply_to } else { String::new() };
                self.live(&thread);
            }
            return;
        }
        let Some(ch) = self.state.channel(conversation).cloned() else { return };
        let allowed = author == self.state.owner_uri || ch.recipe.callers == "members";
        if !allowed {
            return;
        }
        let parent = self.cards.get(&reply_to).cloned();
        if text.eq_ignore_ascii_case("undo") && parent.as_ref().is_some_and(|(_, c)| c.kind == Kind::Change) {
            self.undo(conversation, &m.id);
            return;
        }
        // @joma: the name before the rename to Copper (0.6).
        if text.to_lowercase().contains("@copper") || text.to_lowercase().contains("@joma") {
            self.comment(conversation, &m.id, &reply_to, &text, parent.map(|(_, c)| c));
        }
    }

    pub(super) fn post(&mut self, conversation: &str, text: &str, reply_to: &str) {
        if let Err(e) = copper_jami::send_message(&self.state.agent, conversation, text, reply_to) {
            self.error = Some(format!("@copper could not post: {e:#}"));
        }
    }

    fn say(&mut self, text: &str) {
        let chat = self.state.chat.clone();
        self.post(&chat, text, "");
    }

    // ---- The chat ---------------------------------------------------------------

    /// The owner wrote in the @copper chat. The board's buttons send words handled here
    /// without a model; the rest goes to the chat model.
    fn chat(&mut self, id: &str, text: &str, reply_to: &str) {
        let lower = text.trim().trim_end_matches('.').to_lowercase();
        let draft = self.state.drafts.get(reply_to).cloned().or_else(|| (lower == "create" || lower == "try").then(|| self.latest_draft()).flatten());
        match lower.as_str() {
            "create" if draft.is_some() => return self.create(draft.unwrap_or_default()),
            "try" | "try once" if draft.is_some() => {
                let r = draft.unwrap_or_default();
                return self.try_draft(r, id);
            }
            "run all now" | "run all" => {
                let ids: Vec<String> = self.state.channels.iter().filter(|c| c.on).map(|c| c.id.clone()).collect();
                if ids.is_empty() {
                    return self.say("No channel is on yet: tell me what to follow.");
                }
                self.say(&format!("Running {} channels.", ids.len()));
                for c in ids {
                    self.run(&c, None);
                }
                return;
            }
            "channels" => {
                let list = self.channel_list();
                return self.say(&if list.is_empty() { "No channels yet.".to_owned() } else { list });
            }
            "usage" | "usage today" => return self.say(&self.usage_text()),
            "stories" => return self.say(&self.story_list()),
            "go" | "go ahead" | "start" if self.pending.is_some() => {
                let (q, origin) = self.pending.take().unwrap_or_default();
                let every = if origin == "topic" { "week" } else { "off" };
                return self.research(&q, &origin, every);
            }
            "undated" => return self.say(&self.undated_text()),
            "new channel" => {
                return self.say("What should the channel follow? A topic, subreddits (r/…), YouTube channels, blogs, GitHub projects, Hacker News searches. Say how often too (three times a day if you don't mind).");
            }
            _ => {}
        }
        // Words with an argument: research, follow, archive, merge, delete a story.
        let arg = |p: &str| lower.strip_prefix(p).map(|_| text.trim()[p.len()..].trim().trim_start_matches(':').trim().to_owned()).filter(|a| !a.is_empty());
        if let Some(q) = arg("research") {
            return self.ask_research(&q, "question");
        }
        if let Some(q) = arg("follow") {
            return self.ask_research(&q, "topic");
        }
        if let Some(n) = arg("archive") {
            return self.story_word(&n, |a, id| a.archive_story(id, true));
        }
        if let Some(n) = arg("unarchive") {
            return self.story_word(&n, |a, id| a.archive_story(id, false));
        }
        if let Some(n) = arg("delete story") {
            return self.story_word(&n, |a, id| a.delete_story(id));
        }
        if let Some(rest) = arg("merge") {
            if let Some((a, b)) = rest.split_once(" into ") {
                let (Some(from), Some(to)) = (self.state.find_story(a).map(|s| s.card.story.clone()), self.state.find_story(b).map(|s| s.card.story.clone())) else {
                    return self.say("Which stories? Say “merge <story> into <story>”; “stories” lists them.");
                };
                return self.merge_stories(&from, &to);
            }
        }
        if !llm::can(&self.state.roles.chat) {
            return self.say("I need Claude Code on this computer to think (installed and signed in). The buttons still work.");
        }
        self.thinking = true;
        let prompt = self.chat_prompt(text, draft.as_ref());
        let model = self.state.roles.chat.clone();
        let (tx, to) = (self.tx.clone(), id.to_owned());
        std::thread::spawn(move || {
            let r = llm::call(Role::Chat, &model, &prompt, &chat_schema(), true);
            let (value, usage) = match r {
                Ok(a) => (Ok(a.value), Some(a.usage)),
                Err(e) => (Err(e), None),
            };
            tx(Done::Chat { to, value, usage });
        });
    }

    fn latest_draft(&self) -> Option<Recipe> {
        self.last_draft.as_ref().and_then(|id| self.state.drafts.get(id)).cloned()
    }

    fn channel_list(&self) -> String {
        self.state
            .channels
            .iter()
            .map(|c| format!("• {} — {}{}", c.recipe.name, if c.on { "on, runs at " } else { "off, " }, if c.on { c.recipe.times.join(", ") } else { String::new() }))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn usage_text(&self) -> String {
        let today = super::usage_since(&self.owner, super::today_start());
        let (n, i, o, cost) = super::totals(&today);
        let mut s = format!("Today: {n} model calls, {}k tokens in, {}k out, ≈ ${cost:.2} at list prices.", i / 1000, o / 1000);
        for c in &self.state.channels {
            let (n, _, _, cost) = super::totals(today.iter().filter(|u| u.channel == c.id));
            if n > 0 {
                s += &format!("\n• {}: {n} calls, ≈ ${cost:.2}", c.recipe.name);
            }
        }
        let (n, _, _, cost) = super::totals(today.iter().filter(|u| u.channel == "chat"));
        if n > 0 {
            s += &format!("\n• chat and comments: {n} calls, ≈ ${cost:.2}");
        }
        s
    }

    fn chat_prompt(&self, text: &str, draft: Option<&Recipe>) -> String {
        let mut p = String::from(
            "You are @copper, talking with your owner in the Copper messenger. You run their news channels: each channel has a \
             recipe that says what it looks for, what it skips, its sources and when it runs. Help them make and change \
             channels. Keep replies short and friendly.\n\nSource kinds: hn (a Hacker News search; empty target = front \
             page), reddit (target r/name, or search:words), youtube (a channel: @handle or its UC… id), rss (a feed URL: \
             find the real RSS/Atom URL of blogs and sites), github (owner/repo: its releases), web (a web search the \
             scout runs every time: use it for topics no feed covers). Prefer feeds over web searches: they cost nothing.\n\n",
        );
        p += "Channels now:\n";
        if self.state.channels.is_empty() {
            p += "(none)\n";
        }
        for c in &self.state.channels {
            p += &format!("- {} ({}): {}\n", c.recipe.name, if c.on { "on" } else { "off" }, serde_json::to_string(&c.recipe).unwrap_or_default());
        }
        if let Some(d) = draft {
            p += &format!("\nThe draft being discussed: {}\n", serde_json::to_string(d).unwrap_or_default());
        }
        p += "\nThe chat so far:\n";
        for (mine, line) in self.chat_log.iter().rev().skip(1).take(12).collect::<Vec<_>>().into_iter().rev() {
            p += &format!("{}: {}\n", if *mine { "owner" } else { "@copper" }, line);
        }
        p += &format!("\nThe owner now writes: {text}\n\n");
        p += "Answer with `reply` and one `action`:\n\
              - draft: propose a channel (or a changed draft): fill `recipe` completely (name, prompt in the owner's words, \
              looks_for, skips, sources with real targets, times as HH:MM, max_posts, include_old). The owner then presses create.\n\
              - update: change the channel named in `channel`: `recipe` is its whole new recipe.\n\
              - run, pause, resume, delete: the channel named in `channel`.\n\
              - none: just talk, or ask what is unclear.";
        p
    }

    fn chat_done(&mut self, to: &str, value: Result<Value>, usage: Option<Usage>) {
        self.thinking = false;
        if let Some(mut u) = usage {
            u.channel = "chat".into();
            super::log_usage(&self.owner, &u);
        }
        let v = match value {
            Ok(v) => v,
            Err(e) => return self.say(&format!("I could not think that through: {e:#}")),
        };
        let reply = v["reply"].as_str().unwrap_or("").to_owned();
        let name = v["channel"].as_str().unwrap_or("").to_owned();
        let recipe = v.get("recipe").and_then(|r| serde_json::from_value::<Recipe>(r.clone()).ok());
        let chat = self.state.chat.clone();
        match v["action"].as_str().unwrap_or("none") {
            "draft" if recipe.as_ref().is_some_and(|r| !r.name.is_empty()) => {
                let r = recipe.unwrap_or_default();
                let card = Card { kind: Kind::Draft, title: r.name.clone(), summary: reply.clone(), channel: r.name.clone(), recipe: Some(r), ..Default::default() };
                self.post(&chat, &card.encode(), to);
            }
            "update" => match (self.state.find(&name).map(|c| c.id.clone()), recipe) {
                (Some(id), Some(r)) => {
                    if !reply.is_empty() {
                        self.post(&chat, &reply, to);
                    }
                    self.set_recipe(&id, r, "");
                }
                _ => self.post(&chat, &format!("{reply}\n(I could not find the channel “{name}”.)"), to),
            },
            act @ ("run" | "pause" | "resume" | "delete") => {
                let Some(id) = self.state.find(&name).map(|c| c.id.clone()) else {
                    return self.post(&chat, &format!("I could not find the channel “{name}”."), to);
                };
                if !reply.is_empty() {
                    self.post(&chat, &reply, to);
                }
                match act {
                    "run" => self.run(&id, None),
                    "pause" => self.set_on(&id, false),
                    "resume" => self.set_on(&id, true),
                    _ => self.delete(&id),
                }
            }
            _ => self.post(&chat, if reply.is_empty() { "…" } else { &reply }, to),
        }
    }

    // ---- Channels ------------------------------------------------------------------

    /// Make a channel from a recipe: a conversation with the owner in it.
    pub fn create(&mut self, recipe: Recipe) {
        let agent = self.state.agent.clone();
        let conv = match copper_jami::start_conversation(&agent) {
            Ok(c) => c,
            Err(e) => return self.say(&format!("I could not make the channel: {e:#}")),
        };
        let mut infos = copper_jami::Details::new();
        infos.insert("title".into(), recipe.name.clone());
        // Followers see whose channel it is (they cannot tell @copper from its owner).
        infos.insert("description".into(), format!("{CHANNEL_DESC} · {} · {}", self.state.owner_uri, recipe.prompt.chars().take(120).collect::<String>()));
        let _ = copper_jami::update_conversation_infos(&agent, &conv, &infos);
        let _ = copper_jami::add_member(&agent, &conv, &self.state.owner_uri);
        self.state.channels.push(Channel { id: conv.clone(), recipe: recipe.clone(), on: true, reporter: String::new(), history: vec![], last_run: 0 });
        self.save();
        let card = Card { kind: Kind::Recipe, title: recipe.name.clone(), channel: recipe.name.clone(), recipe: Some(recipe.clone()), ..Default::default() };
        self.post(&conv, &card.encode(), "");
        self.say(&format!("Created “{}”. First run now; then at {}.", recipe.name, recipe.times.join(", ")));
        self.run(&conv, None);
    }

    fn try_draft(&mut self, recipe: Recipe, to: &str) {
        if !llm::available() {
            return self.say("I need Claude Code on this computer to try it.");
        }
        let chat = self.state.chat.clone();
        self.post(&chat, &format!("Trying “{}” once, without posting…", recipe.name), to);
        let roles = self.state.roles.clone();
        let (tx, to) = (self.tx.clone(), to.to_owned());
        self.busy.insert(chat.clone());
        std::thread::spawn(move || {
            let mut r = recipe;
            r.max_posts = r.max_posts.min(3);
            let out = run::run(&r, &roles, &|_| false, &[], &[]);
            tx(Done::Run { channel: chat, out, dry: Some(to) });
        });
    }

    /// Run a channel now (on a thread).
    pub fn run(&mut self, id: &str, _why: Option<&str>) {
        if self.busy.contains(id) {
            return;
        }
        let Some(mut ch) = self.state.channel(id).cloned() else { return };
        let line = super::editor::wishes(&self.state);
        if !line.is_empty() {
            ch.recipe.prompt += &format!("\n{line}");
        }
        if !llm::can(&self.state.roles_for(id).writer) {
            self.error = Some("@copper needs Claude Code on this computer (installed and signed in)".into());
            return;
        }
        self.busy.insert(id.to_owned());
        let roles = self.state.roles_for(id);
        let seen: HashSet<String> = self.state.seen.get(id).cloned().unwrap_or_default().into_iter().collect();
        let feedback = self.state.feedback.get(id).cloned().unwrap_or_default();
        let briefs = self.briefs(id);
        let (tx, id) = (self.tx.clone(), id.to_owned());
        std::thread::spawn(move || {
            let out = run::run(&ch.recipe, &roles, &|u| seen.contains(u), &feedback, &briefs);
            let learn_from = feedback.clone();
            tx(Done::Run { channel: id.clone(), out, dry: None });
            if learn_from.len() >= 3 {
                let mut usage = vec![];
                let lines = run::learn(&ch.recipe, &roles, &learn_from, &mut usage);
                tx(Done::Learned { channel: id, lines, usage });
            }
        });
    }

    fn run_done(&mut self, channel: &str, out: RunOut, dry: Option<String>) {
        self.busy.remove(channel);
        for mut u in out.usage.clone() {
            u.channel = if dry.is_some() { "chat".into() } else { channel.to_owned() };
            super::log_usage(&self.owner, &u);
        }
        // An empty sum of f64 is -0.0.
        let cost: f64 = out.usage.iter().map(|u| u.cost).sum::<f64>() + 0.0;
        if let Some(to) = dry {
            let chat = self.state.chat.clone();
            let mut text = format!("Tried once: {} new items, {} would be posted (≈ ${cost:.3}).", out.found, out.cards.len());
            for c in &out.cards {
                text += &format!("\n• {} — {}", c.title, c.url);
            }
            for e in &out.errors {
                text += &format!("\n⚠ {e}");
            }
            return self.post(&chat, &text, &to);
        }
        let Some(name) = self.state.channel(channel).map(|c| c.recipe.name.clone()) else { return };
        if let Some(c) = self.state.channel_mut(channel) {
            c.last_run = super::now();
        }
        let (stories, updated) = self.apply(channel, &out);
        // A run that found nothing says nothing (three runs a day would fill the chat).
        if out.cards.is_empty() && out.errors.is_empty() && out.found == 0 {
            return;
        }
        let mut report = format!("{name}: {} new, {} posted (≈ ${cost:.3}).", out.found, out.cards.len());
        if stories + updated > 0 {
            report += &format!(" Stories: {stories} new, {updated} updated.");
        }
        if let Some(top) = out.cards.first() {
            report += &format!(" Top: “{}”.", top.title);
        }
        for e in out.errors.iter().take(3) {
            report += &format!("\n⚠ {e}");
        }
        self.say(&report);
    }

    /// Let a contact follow a channel: @copper invites them into its conversation.
    pub fn invite(&mut self, id: &str, uri: &str) -> Result<()> {
        if self.state.channel(id).is_none() {
            bail!("not a channel of yours");
        }
        copper_jami::add_member(&self.state.agent, id, bare_uri(uri))
    }

    pub fn set_on(&mut self, id: &str, on: bool) {
        if let Some(c) = self.state.channel_mut(id) {
            c.on = on;
        }
        self.save();
    }

    pub fn delete(&mut self, id: &str) {
        let name = self.state.channel(id).map(|c| c.recipe.name.clone()).unwrap_or_default();
        self.state.channels.retain(|c| c.id != id);
        self.state.seen.remove(id);
        self.state.feedback.remove(id);
        self.save();
        let _ = copper_jami::remove_conversation(&self.state.agent, id);
        self.say(&format!("Deleted “{name}”."));
    }

    /// A new recipe for a channel: kept, posted into the channel with what changed.
    pub fn set_recipe(&mut self, id: &str, new: Recipe, reply_to: &str) {
        let Some(c) = self.state.channel_mut(id) else { return };
        let mut new = new;
        for v in [&mut new.looks_for, &mut new.skips] {
            let mut seen = HashSet::new();
            v.retain(|x| seen.insert(x.trim().to_lowercase()));
        }
        let mut seen = HashSet::new();
        new.sources.retain(|x| seen.insert((x.kind.clone(), x.target.trim().to_lowercase())));
        let old = c.recipe.clone();
        if old == new {
            return;
        }
        c.history.push(old.clone());
        if c.history.len() > 30 {
            c.history.remove(0);
        }
        c.recipe = new.clone();
        self.save();
        let (plus, minus) = old.diff(&new);
        if plus.is_empty() && minus.is_empty() {
            return;
        }
        let change = Card { kind: Kind::Change, title: new.name.clone(), channel: new.name.clone(), plus, minus, recipe: Some(new.clone()), ..Default::default() };
        self.post(id, &change.encode(), reply_to);
    }

    fn undo(&mut self, id: &str, to: &str) {
        let Some(c) = self.state.channel_mut(id) else { return };
        let Some(prev) = c.history.pop() else { return };
        let cur = std::mem::replace(&mut c.recipe, prev.clone());
        self.save();
        let (plus, minus) = cur.diff(&prev);
        let change = Card { kind: Kind::Change, title: prev.name.clone(), channel: prev.name.clone(), summary: "undone".into(), plus, minus, recipe: Some(prev), ..Default::default() };
        self.post(id, &change.encode(), to);
    }

    // ---- The live chat --------------------------------------------------------------

    /// A question in the live chat (`root` empty) or on card `root`: answered there, with
    /// a story card when several sources tell one.
    fn live(&mut self, root: &str) {
        let live = self.state.live.clone();
        if !llm::available() {
            return self.post(&live, "I need Claude Code on this computer to think (installed and signed in).", root);
        }
        let mut thread = vec![];
        if let Some(c) = self.live_cards.get(root) {
            thread.push((true, format!("[the card being discussed: {}] {} {}{}", c.title, c.summary, c.links.iter().map(|l| l.url.as_str()).chain(std::iter::once(c.url.as_str())).collect::<Vec<_>>().join(" "), story_text(c))));
            thread.extend(self.threads.get(root).cloned().unwrap_or_default());
        } else {
            thread = self.live_log.clone();
        }
        let mut prompt = String::from(
            "You are @copper in the Copper messenger, the owner's live chat: they ask about a topic and you answer like a \
             knowledgeable friend who reads the web: search and read pages when the question needs facts or news. Give \
             the substance in a few short paragraphs, then the pages you used in `sources`. When the question is about \
             a topic with a story (what happened, why, how it developed) and you used two or more sources, set `story` \
             with a title, and add `wiki`: terms a reader may not know with their Wikipedia URL. Answer in the language \
             of the question. On a story with a timeline: when your answer adds an event to it, or corrects one after \
             checking the sources, give it in `entry` (date YYYY-MM-DD when it happened, title, one or two sentences, \
             links; `fix` true for a correction).\n\nThe conversation so far (the last line is what to answer):\n",
        );
        for (mine, line) in &thread {
            prompt += &format!("{}: {}\n", if *mine { "owner" } else { "@copper" }, line);
        }
        let model = self.state.roles.chat.clone();
        let (tx, root) = (self.tx.clone(), root.to_owned());
        self.thinking = true;
        std::thread::spawn(move || {
            let r = llm::call(Role::Chat, &model, &prompt, &live_schema(), true);
            let (value, usage) = match r {
                Ok(a) => (Ok(a.value), Some(a.usage)),
                Err(e) => (Err(e), None),
            };
            tx(Done::Live { root, value, usage });
        });
    }

    fn live_done(&mut self, root: &str, value: Result<Value>, usage: Option<Usage>) {
        self.thinking = false;
        if let Some(mut u) = usage {
            u.channel = "live".into();
            super::log_usage(&self.owner, &u);
        }
        let live = self.state.live.clone();
        let v = match value {
            Ok(v) => v,
            Err(e) => return self.post(&live, &format!("I could not answer: {e:#}"), root),
        };
        let answer = v["answer"].as_str().unwrap_or("").trim().to_owned();
        if let Some(id) = self.live_cards.get(root).filter(|c| c.is_story()).map(|c| c.story.clone()) {
            self.story_entry(&id, &v["entry"]);
        }
        let links: Vec<super::Link> = v["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| {
                let url = s["url"].as_str()?.to_owned();
                url.starts_with("http").then(|| super::Link { title: s["title"].as_str().unwrap_or(&url).to_owned(), url, kind: String::new(), date: 0 })
            })
            .collect();
        let title = v["story"].as_str().unwrap_or("").trim().to_owned();
        if !title.is_empty() && links.len() >= 2 {
            let wiki: Vec<super::Link> = v["wiki"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| {
                    let url = s["url"].as_str()?.to_owned();
                    url.contains("wikipedia.org").then(|| super::Link { title: s["title"].as_str().unwrap_or(&url).to_owned(), url, kind: String::new(), date: 0 })
                })
                .collect();
            let image = links.first().and_then(|l| super::sources::page_image(&l.url)).unwrap_or_default();
            let card = Card {
                kind: Kind::Post,
                title,
                url: links[0].url.clone(),
                source: super::Source { kind: "story".into(), name: "@copper".into() },
                image,
                summary: answer,
                links,
                wiki,
                ..Default::default()
            };
            return self.post(&live, &card.encode(), root);
        }
        let mut text = answer;
        for l in links.iter().take(6) {
            text += &format!("\n· {} {}", l.title, l.url);
        }
        self.post(&live, if text.is_empty() { "…" } else { &text }, root);
    }

    // ---- Comments -----------------------------------------------------------------

    fn comment(&mut self, channel: &str, to: &str, card_id: &str, text: &str, card: Option<Card>) {
        if !llm::available() {
            return self.post(channel, "I need Claude Code on the owner's computer to answer.", to);
        }
        let ch = self.state.channel(channel).cloned().unwrap_or_default();
        let mut prompt = format!("{}\n", ch.recipe.brief());
        if let Some(c) = &card {
            prompt += &format!("The card being discussed: {}\n{}\n{}\nSources: {}\n{}", c.title, c.summary, c.url, c.links.iter().map(|l| l.url.as_str()).collect::<Vec<_>>().join(" "), story_text(c));
            if c.is_story() {
                prompt += "When your answer adds an event to this story, or corrects one after checking the sources, give it in \
                           `entry` (date YYYY-MM-DD when it happened, title, one or two sentences, links; `fix` true for a \
                           correction).\n";
            }
        }
        prompt += &format!(
            "\nA reader comments on it and calls you: {text}\n\nAnswer the question in `answer` (read the sources or search \
             when needed; 2-6 sentences), with the pages you used in `sources`. If they ask for more on something, put the \
             topic in `find_more`. If they say the channel should show more or less of something, or add a source, fill \
             `more_of`, `less_of`, `add_sources`. Leave lists empty otherwise."
        );
        let model = self.state.roles_for(channel).chat;
        let (tx, channel, card_id, to) = (self.tx.clone(), channel.to_owned(), card_id.to_owned(), to.to_owned());
        self.thinking = true;
        std::thread::spawn(move || {
            let r = llm::call(Role::Chat, &model, &prompt, &comment_schema(), true);
            let (value, usage) = match r {
                Ok(a) => (Ok(a.value), Some(a.usage)),
                Err(e) => (Err(e), None),
            };
            tx(Done::Comment { channel, card: card_id, to, value, usage });
        });
    }

    fn comment_done(&mut self, channel: &str, card: &str, to: &str, value: Result<Value>, usage: Option<Usage>) {
        self.thinking = false;
        if let Some(mut u) = usage {
            u.channel = channel.to_owned();
            super::log_usage(&self.owner, &u);
        }
        let v = match value {
            Ok(v) => v,
            Err(e) => return self.post(channel, &format!("I could not answer: {e:#}"), card),
        };
        let mut answer = v["answer"].as_str().unwrap_or("").to_owned();
        for s in v["sources"].as_array().into_iter().flatten().take(5) {
            if let Some(u) = s["url"].as_str() {
                answer += &format!("\n· {} {u}", s["title"].as_str().unwrap_or(""));
            }
        }
        // In the card's thread, where the question is.
        let _ = to;
        if let Some(id) = self.cards.get(card).filter(|(_, c)| c.is_story()).map(|(_, c)| c.story.clone()) {
            self.story_entry(&id, &v["entry"]);
        }
        if !answer.trim().is_empty() {
            self.post(channel, &format!("@copper: {answer}"), card);
        }
        let strings = |k: &str| -> Vec<String> { v[k].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_owned)).filter(|s| !s.is_empty()).collect() };
        let (more, less) = (strings("more_of"), strings("less_of"));
        let add: Vec<SourceSpec> = v["add_sources"].as_array().into_iter().flatten().filter_map(|s| serde_json::from_value(s.clone()).ok()).collect();
        if !more.is_empty() || !less.is_empty() || !add.is_empty() {
            if let Some(mut r) = self.state.channel(channel).map(|c| c.recipe.clone()) {
                r.looks_for.extend(more);
                r.skips.extend(less);
                r.sources.extend(add);
                self.set_recipe(channel, r, card);
            }
        }
        if let Some(topic) = v["find_more"].as_str().filter(|t| !t.trim().is_empty()) {
            let Some(ch) = self.state.channel(channel).cloned() else { return };
            let roles = self.state.roles_for(channel);
            let seen: HashSet<String> = self.state.seen.get(channel).cloned().unwrap_or_default().into_iter().collect();
            let briefs = self.briefs(channel);
            let (tx, id, topic) = (self.tx.clone(), channel.to_owned(), topic.to_owned());
            self.busy.insert(id.clone());
            std::thread::spawn(move || {
                let out = run::more(&ch.recipe, &roles, &topic, &|u| seen.contains(u), &briefs);
                tx(Done::More { channel: id, out });
            });
        }
    }

    /// A thread finished.
    pub fn done(&mut self, d: Done) {
        match d {
            Done::Run { channel, out, dry } => self.run_done(&channel, out, dry),
            Done::Chat { to, value, usage } => self.chat_done(&to, value, usage),
            Done::Live { root, value, usage } => self.live_done(&root, value, usage),
            Done::Comment { channel, card, to, value, usage } => self.comment_done(&channel, &card, &to, value, usage),
            Done::Learned { channel, lines, usage } => {
                for mut u in usage {
                    u.channel = channel.clone();
                    super::log_usage(&self.owner, &u);
                }
                self.state.feedback.remove(&channel);
                self.save();
                if !lines.is_empty() {
                    if let Some(mut r) = self.state.channel(&channel).map(|c| c.recipe.clone()) {
                        r.learned.extend(lines);
                        self.set_recipe(&channel, r, "");
                    }
                }
            }
            Done::More { channel, out } => {
                self.busy.remove(&channel);
                for mut u in out.usage.clone() {
                    u.channel = channel.clone();
                    super::log_usage(&self.owner, &u);
                }
                let (stories, updated) = self.apply(&channel, &out);
                if out.cards.is_empty() && stories + updated == 0 {
                    return self.post(&channel, "@copper: I found nothing new on that.", "");
                }
            }
            Done::Researched { question, origin, every, res } => self.researched(&question, &origin, &every, res),
            Done::Refreshed { story, update, usage, error } => {
                self.researching.remove(&story);
                for mut u in usage {
                    u.channel = "stories".into();
                    super::log_usage(&self.owner, &u);
                }
                if let Some(e) = error {
                    self.error = Some(format!("@copper could not look at a story again: {e}"));
                }
                let now = super::now();
                if let Some(s) = self.state.story_mut(&story) {
                    // Looked at, even when nothing was new: the next look is a period later.
                    s.card.updated = now;
                }
                if let Some(u) = update {
                    self.update_story(&u.story, u.entries, u.summary.as_deref());
                }
                self.save();
            }
            Done::Planned { res } => self.planned(res),
            Done::Assigned { id, res } => self.assigned(&id, res),
            Done::Arranged { story, now, res } => self.arranged(&story, now, res),
            Done::Digest { channel, card, usage, error } => {
                self.busy.remove(&channel);
                for mut u in usage {
                    u.channel = channel.clone();
                    super::log_usage(&self.owner, &u);
                }
                if let Some(e) = error {
                    self.error = Some(format!("@copper could not write the digest: {e}"));
                }
                self.state.digests.insert(channel.clone(), super::now());
                if let Some(c) = card {
                    self.add_story(c, &channel, vec![channel.clone()], "", "off");
                }
                self.save();
            }
        }
    }

    // ---- Stories ------------------------------------------------------------------

    /// An entry @copper gave in a comment on a story (question 11: answers and corrections
    /// go back into the story).
    fn story_entry(&mut self, id: &str, v: &Value) {
        let Some(title) = v["title"].as_str().filter(|t| !t.trim().is_empty()) else { return };
        let links: Vec<super::Link> = v["links"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|l| {
                let url = l["url"].as_str().filter(|u| u.starts_with("http"))?.to_owned();
                Some(super::Link { title: l["title"].as_str().unwrap_or(&url).to_owned(), url, kind: String::new(), date: 0 })
            })
            .collect();
        let mut e = story::entry_of(title, v["text"].as_str().unwrap_or_default(), super::sources::parse_date(v["date"].as_str().unwrap_or_default()), links);
        if v["fix"].as_bool() == Some(true) {
            e.mark = "fix".into();
        }
        self.update_story(id, vec![e], None);
    }

    /// The open stories a channel's run may add to, as the writer reads them.
    fn briefs(&self, channel: &str) -> Vec<Brief> {
        self.state.open_stories(channel).into_iter().map(|s| Brief::of(&s.card)).collect()
    }

    /// Where stories that belong to no channel go: the live chat.
    fn stories_conv(&self) -> String {
        if self.state.live.is_empty() {
            self.state.chat.clone()
        } else {
            self.state.live.clone()
        }
    }

    /// What a run or "find more" gave: news posted, new stories, entries added to
    /// stories, the rest archived. Returns (new stories, stories updated).
    fn apply(&mut self, channel: &str, out: &RunOut) -> (usize, usize) {
        let now = super::now();
        self.state.mark_seen(channel, out.seen.clone());
        self.state.archive_add(channel, out.archive.clone());
        let posted: Vec<super::Archived> = out
            .cards
            .iter()
            .map(|c| super::Archived { url: c.url.clone(), title: c.title.clone(), date: c.date, found: now, source: c.source.clone(), snippet: c.summary.chars().take(200).collect() })
            .collect();
        self.state.posted_add(channel, posted);
        let undated = out.cards.iter().filter(|c| c.undated).count() as u32;
        if undated > 0 {
            self.state.undated.entry(channel.to_owned()).or_default().posted += undated;
        }
        for card in &out.cards {
            let text = card.encode();
            self.post(channel, &text, "");
        }
        let mut updated = 0;
        for u in &out.updates {
            if self.update_story(&u.story, u.entries.clone(), u.summary.as_deref()) {
                updated += 1;
            }
        }
        for s in &out.stories {
            self.add_story(s.clone(), channel, vec![channel.to_owned()], "", "off");
        }
        self.save();
        (out.stories.len(), updated)
    }

    /// Keep a new story and post it; say so when it looks like one we have.
    fn add_story(&mut self, card: Card, conv: &str, channels: Vec<String>, prompt: &str, every: &str) {
        let close: Vec<(String, String)> = self.state.stories.iter().filter(|s| !s.card.archived && story::likeness(&s.card, &card) >= 0.35).map(|s| (s.card.story.clone(), s.card.title.clone())).collect();
        let st = Story { card: card.clone(), conv: conv.to_owned(), channels, prompt: prompt.to_owned(), every: every.to_owned(), created: super::now(), no_book: false, msgs: vec![] };
        self.state.stories.push(st);
        self.save();
        self.post(conv, &card.encode(), "");
        if let Some((oid, other)) = close.first() {
            // A suggestion only (user, question 6: "just suggest"). Same titles: by id.
            let (a, b) = if *other == card.title { (card.story.clone(), oid.clone()) } else { (card.title.clone(), other.clone()) };
            self.say(&format!("“{}” looks close to “{other}”. To keep one, say “merge {a} into {b}” (or Merge in the story's menu); or keep both.", card.title));
        }
    }

    /// New entries for a story: placed by date, marked, posted as a new version.
    pub(super) fn update_story(&mut self, id: &str, entries: Vec<super::Entry>, summary: Option<&str>) -> bool {
        let now = super::now();
        let Some(s) = self.state.story_mut(id) else { return false };
        if s.card.archived || story::add(&mut s.card, entries, summary, now) == 0 && summary.is_none() {
            return false;
        }
        let (conv, text) = (s.conv.clone(), s.card.encode());
        self.save();
        self.post(&conv, &text, "");
        true
    }

    pub fn story_list(&self) -> String {
        if self.state.stories.is_empty() {
            return "No stories yet. “research <question>” or “follow <topic>” starts one; channels start them when news develops.".into();
        }
        let mut v: Vec<&Story> = self.state.stories.iter().collect();
        v.sort_by(|a, b| b.card.updated.cmp(&a.card.updated));
        v.iter()
            .map(|s| format!("• {} — {}, {} entries, updated {}{}", s.card.title, super::origin_name(&s.card.origin), s.card.entries.len(), super::day(s.card.updated), if s.card.archived { " (archived)" } else { "" }))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn undated_text(&self) -> String {
        let (p, o) = self.state.undated.values().fold((0, 0), |(p, o), u| (p + u.posted, o + u.outdated));
        let mut s = format!("Undated news: {p} posted, {o} marked outdated.");
        for c in &self.state.channels {
            if let Some(u) = self.state.undated.get(&c.id) {
                s += &format!("\n• {}: {} posted, {} outdated", c.recipe.name, u.posted, u.outdated);
            }
        }
        s
    }

    fn story_word(&mut self, name: &str, f: impl FnOnce(&mut Self, &str)) {
        match self.state.find_story(name).map(|s| s.card.story.clone()) {
            Some(id) => f(self, &id),
            None => self.say(&format!("I have no story “{name}”. “stories” lists them.")),
        }
    }

    /// What research costs, from earlier research calls (a guess before the first).
    pub fn research_cost(&self) -> (f64, bool) {
        let past: Vec<Usage> = super::usage_since(&self.owner, 0).into_iter().filter(|u| u.role == "research").collect();
        if past.is_empty() {
            return (0.40, false);
        }
        (past.iter().map(|u| u.cost).sum::<f64>() / past.len() as f64, true)
    }

    /// Research asked in the chat: its cost first, then "go" (question 12).
    fn ask_research(&mut self, q: &str, origin: &str) {
        let (cost, known) = self.research_cost();
        let model = self.state.roles.research.clone();
        self.pending = Some((q.to_owned(), origin.to_owned()));
        let what = if origin == "topic" { "follow it (I look again every week)" } else { "research it" };
        self.say(&format!(
            "I'll {what} with {model}: about ${cost:.2} {}. Say “go” to start.",
            if known { "(the average of your research so far)" } else { "(a guess: no research yet)" }
        ));
    }

    /// Research a question or a topic into a story (on a thread).
    pub fn research(&mut self, question: &str, origin: &str, every: &str) {
        if !llm::can(&self.state.roles.research) {
            return self.say("I need Claude Code on this computer to research (installed and signed in).");
        }
        let model = self.state.roles.research.clone();
        let mut known: Vec<super::Archived> = vec![];
        let words: Vec<String> = question.to_lowercase().split_whitespace().filter(|w| w.len() > 3).map(str::to_owned).collect();
        for v in self.state.archive.values().chain(self.state.posted.values()) {
            known.extend(v.iter().filter(|a| {
                let t = a.title.to_lowercase();
                words.iter().any(|w| t.contains(w.as_str()))
            }).cloned());
        }
        known.sort_by(|a, b| b.date.cmp(&a.date));
        let briefs: Vec<Brief> = self.state.stories.iter().filter(|s| !s.card.archived).map(|s| Brief::of(&s.card)).collect();
        let (tx, q, o, e) = (self.tx.clone(), question.to_owned(), origin.to_owned(), every.to_owned());
        self.researching.insert(q.clone());
        self.say(&format!("Researching “{question}” with {model}…"));
        std::thread::spawn(move || {
            let res = run::research(&model, &q, &o, &known, &briefs);
            tx(Done::Researched { question: q, origin: o, every: e, res });
        });
    }

    fn researched(&mut self, question: &str, _origin: &str, every: &str, res: Researched) {
        self.researching.remove(question);
        for mut u in res.usage {
            u.channel = "stories".into();
            u.role = "research".into();
            super::log_usage(&self.owner, &u);
        }
        let Some(mut card) = res.story else {
            return self.say(&format!("I could not research “{question}”: {}", res.error.unwrap_or_else(|| "no answer".into())));
        };
        card.asked = true;
        let conv = self.stories_conv();
        let overlaps: Vec<String> = res.overlaps.iter().filter_map(|id| self.state.story(id).map(|s| s.card.title.clone())).collect();
        let title = card.title.clone();
        self.add_story(card, &conv, vec![], question, every);
        if let Some(o) = overlaps.first() {
            self.say(&format!("“{title}” overlaps with “{o}”. Say “merge {title} into {o}” to keep one, or keep both."));
        }
    }

    /// Look at a followed story again (on a thread).
    pub fn refresh_story(&mut self, id: &str) {
        let Some(s) = self.state.story(id).cloned() else { return };
        if !llm::available() || !self.researching.insert(id.to_owned()) {
            return;
        }
        let model = self.state.roles.research.clone();
        let (tx, id) = (self.tx.clone(), id.to_owned());
        let prompt = if s.prompt.is_empty() { s.card.title.clone() } else { s.prompt.clone() };
        std::thread::spawn(move || {
            let (update, usage, error) = run::refresh(&model, &s.card, &prompt);
            tx(Done::Refreshed { story: id, update, usage, error });
        });
    }

    /// A channel's digest now (on a thread).
    pub fn digest(&mut self, id: &str) {
        let Some(ch) = self.state.channel(id).cloned() else { return };
        if !llm::available() || !self.busy.insert(id.to_owned()) {
            return;
        }
        let period = if ch.recipe.digest == "month" { "month" } else { "week" };
        let since = super::now() - if period == "month" { 30 } else { 7 } * 86_400;
        let recent = |v: Option<&Vec<super::Archived>>| -> Vec<super::Archived> { v.map(|v| v.iter().filter(|a| a.found >= since).cloned().collect()).unwrap_or_default() };
        let posted = recent(self.state.posted.get(id));
        let archive = recent(self.state.archive.get(id));
        let roles = self.state.roles_for(id);
        let (tx, id) = (self.tx.clone(), id.to_owned());
        std::thread::spawn(move || {
            let (card, usage, error) = run::digest(&ch.recipe, &roles, period, &posted, &archive);
            tx(Done::Digest { channel: id, card, usage, error });
        });
    }

    /// Archive a story (it stops updating) or take it back.
    pub fn archive_story(&mut self, id: &str, archived: bool) {
        let now = super::now();
        let Some(s) = self.state.story_mut(id) else { return };
        if s.card.archived == archived {
            return;
        }
        s.card.archived = archived;
        s.card.updated = now;
        s.card.log = vec![if archived { "archived: no more updates".into() } else { "back from the archive".into() }];
        let (conv, text, title) = (s.conv.clone(), s.card.encode(), s.card.title.clone());
        self.save();
        self.post(&conv, &text, "");
        self.say(&format!("{} “{title}”.", if archived { "Archived" } else { "Unarchived" }));
    }

    /// Delete a story and its messages.
    pub fn delete_story(&mut self, id: &str) {
        let Some(i) = self.state.stories.iter().position(|s| s.card.story == id) else { return };
        let s = self.state.stories.remove(i);
        self.save();
        for m in &s.msgs {
            let _ = copper_jami::edit_message(&self.state.agent, &s.conv, m, "");
        }
        self.say(&format!("Deleted the story “{}”.", s.card.title));
    }

    /// Merge story `from` into `to`: `to` gets its entries, `from` is deleted.
    pub fn merge_stories(&mut self, from: &str, to: &str) {
        if from == to {
            return;
        }
        let Some(b) = self.state.story(from).map(|s| s.card.clone()) else { return };
        let now = super::now();
        let Some(a) = self.state.story_mut(to) else { return };
        story::merge(&mut a.card, &b, now);
        if let Some(extra) = self.state.story(from).map(|s| s.channels.clone()) {
            if let Some(a) = self.state.story_mut(to) {
                if !a.channels.is_empty() {
                    for c in extra {
                        if !a.channels.contains(&c) {
                            a.channels.push(c);
                        }
                    }
                }
            }
        }
        let Some(a) = self.state.story(to) else { return };
        let (conv, text) = (a.conv.clone(), a.card.encode());
        self.post(&conv, &text, "");
        self.delete_story(from);
    }

    /// Follow a story (it becomes a topic @copper looks at again every week), or stop.
    pub fn follow_story(&mut self, id: &str, every: &str) {
        if let Some(s) = self.state.story_mut(id) {
            s.every = every.to_owned();
            if every != "off" && s.card.origin == "event" {
                s.card.origin = "topic".into();
                s.channels.clear();
            }
        }
        self.save();
    }

    /// Settings: the model for a role.
    pub fn set_model(&mut self, role: Role, model: &str) {
        self.state.roles.set(role, model);
        self.save();
    }

    /// The channel page: a learned line removed, or the recipe edited.
    pub fn edit(&mut self, id: &str, f: impl FnOnce(&mut Recipe)) {
        let Some(mut r) = self.state.channel(id).map(|c| c.recipe.clone()) else { return };
        f(&mut r);
        self.set_recipe(id, r, "");
    }
}

fn chat_schema() -> Value {
    json!({"type":"object","properties":{
        "reply":{"type":"string"},
        "action":{"type":"string","enum":["none","draft","update","run","pause","resume","delete"]},
        "channel":{"type":"string"},
        "recipe":recipe_schema()},
        "required":["reply","action"]})
}

fn recipe_schema() -> Value {
    json!({"type":"object","properties":{
        "name":{"type":"string"},"prompt":{"type":"string"},
        "looks_for":{"type":"array","items":{"type":"string"}},
        "skips":{"type":"array","items":{"type":"string"}},
        "sources":{"type":"array","items":{"type":"object","properties":{"kind":{"type":"string","enum":["hn","reddit","youtube","rss","github","web"]},"target":{"type":"string"},"label":{"type":"string"}},"required":["kind","target"]}},
        "times":{"type":"array","items":{"type":"string"}},
        "max_posts":{"type":"integer"},"include_old":{"type":"boolean"}},
        "required":["name","prompt","looks_for","skips","sources","times","max_posts"]})
}

fn live_schema() -> Value {
    let link = json!({"type":"object","properties":{"title":{"type":"string"},"url":{"type":"string"}},"required":["url"]});
    json!({"type":"object","properties":{
        "answer":{"type":"string"},"sources":{"type":"array","items":link},
        "story":{"type":"string"},"wiki":{"type":"array","items":link},
        "entry":{"type":"object","properties":{"date":{"type":"string"},"title":{"type":"string"},"text":{"type":"string"},"fix":{"type":"boolean"},"links":{"type":"array","items":link}},"required":["date","title"]},},
        "required":["answer"]})
}

fn comment_schema() -> Value {
    let link = json!({"type":"object","properties":{"title":{"type":"string"},"url":{"type":"string"}},"required":["url"]});
    json!({"type":"object","properties":{
        "answer":{"type":"string"},"sources":{"type":"array","items":link},
        "find_more":{"type":"string"},
        "entry":{"type":"object","properties":{"date":{"type":"string"},"title":{"type":"string"},"text":{"type":"string"},"fix":{"type":"boolean"},"links":{"type":"array","items":link}},"required":["date","title"]},
        "more_of":{"type":"array","items":{"type":"string"}},"less_of":{"type":"array","items":{"type":"string"}},
        "add_sources":{"type":"array","items":{"type":"object","properties":{"kind":{"type":"string"},"target":{"type":"string"},"label":{"type":"string"}},"required":["kind","target"]}}},
        "required":["answer"]})
}

/// A story's timeline for a prompt.
fn story_text(c: &Card) -> String {
    if !c.is_story() {
        return String::new();
    }
    let mut s = String::from("\nIts timeline:\n");
    for e in &c.entries {
        s += &format!("  {} {}{}\n", super::iso_day(e.date), e.title, if e.text.is_empty() { String::new() } else { format!(": {}", e.text) });
    }
    s
}

/// @copper's picture: the logo on black.
/// "copper · Dario"; "copper" while the owner has no name.
pub fn display_name(owner_name: &str) -> String {
    let n = owner_name.trim();
    if n.is_empty() {
        "copper".into()
    } else {
        format!("copper · {n}")
    }
}

impl Agent {
    /// The owner's name changed (or is known now): @copper's follows at the next tick.
    pub fn set_owner_name(&mut self, name: &str) {
        if !name.trim().is_empty() && self.state.owner_name != name.trim() {
            self.state.owner_name = name.trim().to_owned();
            self.save();
        }
    }
}

fn set_logo(agent: &str, name: &str) {
    let png: &[u8] = include_bytes!("../../../../assets/icon/copper-256.png");
    let Ok(img) = image::load_from_memory(png) else { return };
    let mut bg = image::RgbaImage::from_pixel(256, 256, image::Rgba([0, 0, 0, 255]));
    image::imageops::overlay(&mut bg, &img.to_rgba8(), 0, 0);
    let path = super::image_dir().join("copper-avatar.png");
    let _ = std::fs::create_dir_all(super::image_dir());
    if bg.save(&path).is_ok() {
        let _ = copper_jami::set_avatar(agent, name, Some(&path.to_string_lossy()));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn named_after_its_owner() {
        assert_eq!(super::display_name("Dario"), "copper · Dario");
        assert_eq!(super::display_name("  "), "copper");
    }
}
