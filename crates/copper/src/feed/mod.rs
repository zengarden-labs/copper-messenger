//! The feed: channels run by @copper (discussion 2026-12-03-feed, docs/design/08-feed.md).
//!
//! A channel is a Jami conversation that the @copper agent account started, with its owner
//! as a member. @copper posts cards in it; the owner (and whoever they invite) reacts and
//! comments. What a channel looks for is its [`Recipe`]: kept here on the machine that
//! runs it, and posted into the channel when it changes so its followers can read it.
//!
//! This module has no UI and no daemon: the card format, recipes, the store on disk and
//! the usage log. `sources` collects items without a model, `llm` runs the model roles,
//! `run` is one channel run, `agent` is @copper itself.

pub mod agent;
pub mod editor;
mod newsroom;
pub use newsroom::DO_MIME;
pub mod llm;
pub mod run;
pub mod sources;
pub mod story;
pub mod view;

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// The last line of a card message starts with this, then the card as JSON. The lines
/// above are the card in words, which is what a Jami app without Copper shows.
pub const MARK: &str = "⟦copper⟧";
/// Cards posted before the rename to Copper (0.6) carry this one: still read.
pub const LEGACY_MARK: &str = "⟦joma⟧";

/// The card line's JSON, under either mark.
fn after_mark(line: &str) -> Option<&str> {
    line.strip_prefix(MARK).or_else(|| line.strip_prefix(LEGACY_MARK))
}

/// What a card is. News and stories (discussion 2026-12-08-timeline, questions 3, 7, 8:
/// "news and stories instead of bits, stories, reports").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// News: one thing found, or a few sources telling the same thing (`post` in the
    /// JSON, as before).
    #[default]
    Post,
    /// A story: an event, a followed topic, a question researched or a channel's week,
    /// with a dated timeline that grows (`entries`). Each version is a new message with
    /// the same `story` id; the newest is shown. Older story cards (before 0.6.1) have no
    /// entries and read as news.
    Story,
    /// A channel @copper proposes (in its chat), with the recipe.
    Draft,
    /// The channel's recipe (posted when it is made or changed).
    Recipe,
    /// A change to the recipe, with what was added and removed.
    Change,
}

/// Where something comes from: `hn`, `reddit`, `youtube`, `rss`, `github`, `web`,
/// `wikipedia`, and its name (`r/hyprland`, a blog's title, a YouTube channel).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub kind: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub title: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kind: String,
    /// When it was published (unix seconds; 0: unknown).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub date: i64,
}

/// One step of a story's timeline.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// When it happened (unix seconds; the day counts).
    pub date: i64,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    /// When @copper added it.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub found: i64,
    /// `new` (★, amber, while unread), `late` (◷ found after later events, blue, for
    /// good), `fix` (✎ a correction), or empty (the story's start).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mark: String,
    /// Its chapter in a book, from 1.
    #[serde(default, skip_serializing_if = "is_none")]
    pub ch: u32,
}

/// What a story is about, where it comes from.
pub const ORIGINS: [(&str, &str); 4] = [("event", "story"), ("topic", "followed topic"), ("question", "research"), ("digest", "week")];

/// A story's origin in words.
pub fn origin_name(o: &str) -> &'static str {
    ORIGINS.iter().find(|(k, _)| *k == o).map(|(_, n)| *n).unwrap_or("story")
}

/// A card: a post, a story, a draft, a recipe or a change.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Card {
    #[serde(rename = "t", default)]
    pub kind: Kind,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub url: String,
    #[serde(default)]
    pub source: Source,
    /// A picture for the card (a URL): the video's thumbnail, the page's og:image.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub image: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub summary: String,
    /// Why @copper proposes it, from the reader's side.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    /// Points, comments, length: what the source says about it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub meta: String,
    /// A story's sources, or links related to a post.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    /// Terms in the card a reader may not know, with their Wikipedia page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wiki: Vec<Link>,
    /// Found because someone asked @copper in a comment.
    #[serde(default, skip_serializing_if = "is_false")]
    pub asked: bool,
    /// The channel's name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub channel: String,
    /// A draft's or a recipe card's recipe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<Recipe>,
    /// A change: what the recipe gained and lost.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plus: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub minus: Vec<String>,
    /// When it happened: the newest source's published date (unix seconds; 0: unknown).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub date: i64,
    /// No source had a date, not even on its page: the card offers "mark as outdated"
    /// (discussion 2026-12-08-timeline, question 1: check before discarding them).
    #[serde(default, skip_serializing_if = "is_false")]
    pub undated: bool,
    /// A story's id (its versions share it).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub story: String,
    /// A story's origin: `event`, `topic`, `question`, `digest` ([`ORIGINS`]).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub origin: String,
    /// A story's timeline, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<Entry>,
    /// What this version of a story changed: `★ …`, `◷ …`, `✎ …`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub log: Vec<String>,
    /// When this version was made (unix seconds).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub updated: i64,
    /// Besides news (empty): `pill`, a short piece on what the reader likes, or `ground`,
    /// something new close to it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub form: String,
    /// The story or book it also went into, and its name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub part_of: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub part_name: String,
    /// A story read by subject: its chapters (entries say which, `ch`). Chapters without
    /// `book` are the editor's proposal.
    #[serde(default, skip_serializing_if = "is_false")]
    pub book: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chapters: Vec<String>,
    /// A story that stopped updating.
    #[serde(default, skip_serializing_if = "is_false")]
    pub archived: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn is_none(n: &u32) -> bool {
    *n == 0
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(n: &i64) -> bool {
    *n == 0
}

/// A day as cards show it: `Dec 7`, `Dec 7 2025` in another year.
pub fn day(t: i64) -> String {
    // 0: no date. Before 1970 is negative.
    if t == 0 {
        return String::new();
    }
    const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let (y, m, d) = civil(t + local_offset(t));
    let (ny, _, _) = civil(now() + local_offset(now()));
    if y == ny {
        format!("{} {d}", M[(m - 1) as usize])
    } else {
        format!("{} {d} {y}", M[(m - 1) as usize])
    }
}

/// `2026-12-07` for the models.
pub fn iso_day(t: i64) -> String {
    let (y, m, d) = civil(t);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Year, month, day of unix seconds (UTC).
fn civil(t: i64) -> (i64, i64, i64) {
    let z = t.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

impl Card {
    /// A story with a timeline (not an older story card, which reads as news).
    pub fn is_story(&self) -> bool {
        self.kind == Kind::Story && !self.story.is_empty()
    }

    /// "Dec 7 · 3 sources, Dec 5–7": when it happened and when its sources were
    /// published; "no date found" for an undated card.
    pub fn when(&self) -> String {
        if self.undated {
            return "no date found".into();
        }
        let mut dates: Vec<i64> = self.links.iter().map(|l| l.date).filter(|d| *d != 0).collect();
        if self.date != 0 {
            dates.push(self.date);
        }
        if self.is_story() {
            dates.extend(self.entries.iter().map(|e| e.date).filter(|d| *d != 0));
        }
        dates.sort();
        let (Some(first), Some(last)) = (dates.first().copied(), dates.last().copied()) else { return String::new() };
        let n = if self.is_story() { self.entries.len() } else { self.links.len().max(1) };
        let what = if self.is_story() { "entries" } else { "sources" };
        if n <= 1 || day(first) == day(last) {
            return day(last);
        }
        format!("{} · {n} {what}, {}–{}", day(last), day(first), day(last))
    }
}

impl Card {
    /// The message that carries the card: words first, the JSON on the last line.
    pub fn encode(&self) -> String {
        let mut words = String::new();
        let head = match self.kind {
            Kind::Story if self.book => "📖",
            Kind::Story if !self.story.is_empty() => "📚",
            Kind::Post | Kind::Story => "🗞",
            Kind::Draft => "📝 draft:",
            Kind::Recipe => "📜 recipe:",
            Kind::Change => "♻ recipe changed:",
        };
        words.push_str(head);
        words.push(' ');
        words.push_str(if self.title.is_empty() { &self.channel } else { &self.title });
        words.push('\n');
        if !self.summary.is_empty() {
            words.push_str(&self.summary);
            words.push('\n');
        }
        for p in &self.plus {
            words.push_str(&format!("+ {p}\n"));
        }
        for m in &self.minus {
            words.push_str(&format!("− {m}\n"));
        }
        if !self.url.is_empty() {
            words.push_str(&self.url);
            words.push('\n');
        }
        for l in &self.links {
            words.push_str(&format!("· {} {}\n", l.title, l.url));
        }
        for e in self.entries.iter().rev().take(5) {
            words.push_str(&format!("{} {} {}\n", match e.mark.as_str() {
                "new" => "★",
                "late" => "◷",
                "fix" => "✎",
                _ => "·",
            }, day(e.date), e.title));
        }
        let json = serde_json::to_string(self).unwrap_or_default();
        format!("{words}{MARK}{json}")
    }

    /// The card in a message, if it carries one.
    pub fn decode(text: &str) -> Option<Card> {
        let json = text.lines().rev().find_map(after_mark)?;
        serde_json::from_str(json).ok()
    }

    /// The text before the card's JSON (what other apps show).
    pub fn words(text: &str) -> &str {
        match text.rfind(MARK).or_else(|| text.rfind(LEGACY_MARK)) {
            Some(i) => text[..i].trim_end(),
            None => text,
        }
    }
}

/// Is this message a card?
pub fn is_card(text: &str) -> bool {
    (text.contains(MARK) || text.contains(LEGACY_MARK)) && Card::decode(text).is_some()
}

/// Where a channel looks: `hn` (a search, or the front page when empty), `reddit`
/// (`r/name`, or `search:words`), `youtube` (a channel: `UC…` id or `@handle`), `rss`
/// (a feed's URL: blogs, news sites), `github` (`owner/repo`: its releases), `web` (a
/// search the scout model runs).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceSpec {
    pub kind: String,
    pub target: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
}

/// A line @copper learned from reactions and comments: more of (`plus`) or less of.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Learned {
    pub text: String,
    pub plus: bool,
    /// When (unix seconds) and why: `3 👍`, `comment`.
    #[serde(default)]
    pub at: i64,
    #[serde(default)]
    pub cause: String,
}

/// Which model does which part of the work (user, 2026-12-03: cheap models for the
/// bulk, a better one where it shows). Model names as Claude Code takes them: `haiku`,
/// `sonnet`, `opus`, or a full id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Roles {
    /// Scores what the sources found against the recipe; runs web searches.
    #[serde(default = "haiku")]
    pub scout: String,
    /// Reads what passed and writes the cards, stories included.
    #[serde(default = "sonnet")]
    pub writer: String,
    /// Talks: the @copper chat, answers in comments, recipe changes.
    #[serde(default = "sonnet")]
    pub chat: String,
    /// Researches a question or a followed topic into a story (opus by default:
    /// question 12).
    #[serde(default = "opus")]
    pub research: String,
}

fn haiku() -> String {
    "haiku".into()
}
fn sonnet() -> String {
    "sonnet".into()
}
fn opus() -> String {
    "opus".into()
}

impl Default for Roles {
    fn default() -> Self {
        Roles { scout: haiku(), writer: sonnet(), chat: sonnet(), research: opus() }
    }
}

impl Roles {
    pub fn get(&self, role: Role) -> &str {
        match role {
            Role::Scout => &self.scout,
            Role::Writer => &self.writer,
            Role::Chat => &self.chat,
            Role::Research => &self.research,
        }
    }

    pub fn set(&mut self, role: Role, model: &str) {
        match role {
            Role::Scout => self.scout = model.into(),
            Role::Writer => self.writer = model.into(),
            Role::Chat => self.chat = model.into(),
            Role::Research => self.research = model.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Scout,
    Writer,
    Chat,
    Research,
}

impl Role {
    pub const ALL: [Role; 4] = [Role::Scout, Role::Writer, Role::Chat, Role::Research];

    pub fn name(self) -> &'static str {
        match self {
            Role::Scout => "scout",
            Role::Writer => "writer",
            Role::Chat => "chat",
            Role::Research => "research",
        }
    }

    pub fn what(self) -> &'static str {
        match self {
            Role::Scout => "scores what the sources found, runs web searches",
            Role::Writer => "reads what passed and writes the cards and stories",
            Role::Chat => "talks with you, answers @copper in comments, edits recipes",
            Role::Research => "researches questions and followed topics into stories",
        }
    }
}

/// The models Settings offers for a role.
pub const MODELS: [&str; 3] = ["haiku", "sonnet", "opus"];

/// A channel's algorithm (discussion question 6): the prompt, then the structured part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    pub name: String,
    /// What the channel is about, in the owner's words.
    #[serde(default)]
    pub prompt: String,
    #[serde(default)]
    pub looks_for: Vec<String>,
    #[serde(default)]
    pub skips: Vec<String>,
    #[serde(default)]
    pub sources: Vec<SourceSpec>,
    #[serde(default)]
    pub learned: Vec<Learned>,
    /// Local times (`HH:MM`) of the runs.
    #[serde(default = "default_times")]
    pub times: Vec<String>,
    #[serde(default = "six")]
    pub max_posts: u32,
    /// Old posts are welcome too (a blog's archive), not only new ones.
    #[serde(default)]
    pub include_old: bool,
    /// Items older than this many days are not news: they go to the archive and into
    /// stories as late finds (user, 2026-12-08: one week by default).
    #[serde(default = "seven")]
    pub fresh_days: u32,
    /// The channel's week as a story: `week`, `month` or `off`.
    #[serde(default = "week")]
    pub digest: String,
    /// Models for this channel; empty fields take the global ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<Roles>,
    /// Who may call @copper in its comments: `me` or `members`.
    #[serde(default = "me")]
    pub callers: String,
}

fn default_times() -> Vec<String> {
    vec!["08:00".into(), "14:00".into(), "20:00".into()]
}
fn six() -> u32 {
    6
}
fn seven() -> u32 {
    7
}
fn week() -> String {
    "week".into()
}
fn me() -> String {
    "me".into()
}

impl Default for Recipe {
    fn default() -> Self {
        Recipe {
            name: String::new(),
            prompt: String::new(),
            looks_for: vec![],
            skips: vec![],
            sources: vec![],
            learned: vec![],
            times: default_times(),
            max_posts: six(),
            include_old: false,
            fresh_days: seven(),
            digest: week(),
            roles: None,
            callers: me(),
        }
    }
}

impl Recipe {
    /// The recipe as the models read it.
    pub fn brief(&self) -> String {
        let mut s = format!("Channel: {}\n", self.name);
        if !self.prompt.is_empty() {
            s += &format!("About: {}\n", self.prompt);
        }
        if !self.looks_for.is_empty() {
            s += &format!("Looks for: {}\n", self.looks_for.join("; "));
        }
        if !self.skips.is_empty() {
            s += &format!("Skips: {}\n", self.skips.join("; "));
        }
        let more: Vec<&str> = self.learned.iter().filter(|l| l.plus).map(|l| l.text.as_str()).collect();
        let less: Vec<&str> = self.learned.iter().filter(|l| !l.plus).map(|l| l.text.as_str()).collect();
        if !more.is_empty() {
            s += &format!("Learned, more of: {}\n", more.join("; "));
        }
        if !less.is_empty() {
            s += &format!("Learned, less of: {}\n", less.join("; "));
        }
        if self.include_old {
            s += "Older posts are welcome too, not only new ones.\n";
        }
        s
    }

    /// Lines of the recipe as one list, to compare two versions.
    fn lines(&self) -> Vec<String> {
        let mut v: Vec<String> = vec![];
        v.extend(self.looks_for.iter().map(|l| format!("looks for: {l}")));
        v.extend(self.skips.iter().map(|l| format!("skips: {l}")));
        v.extend(self.sources.iter().map(|s| format!("source: {} {}", s.kind, s.target)));
        v.extend(self.learned.iter().map(|l| format!("learned: {} {}", if l.plus { "more of" } else { "less of" }, l.text)));
        v.push(format!("runs at {}", self.times.join(", ")));
        v.push(format!("at most {} posts a run", self.max_posts));
        v.push(format!("news is at most {} days old", self.fresh_days));
        v.push(format!("digest: {}", self.digest));
        if !self.prompt.is_empty() {
            v.push(format!("about: {}", self.prompt));
        }
        v
    }

    /// What `new` added and removed compared with this one.
    pub fn diff(&self, new: &Recipe) -> (Vec<String>, Vec<String>) {
        let (a, b) = (self.lines(), new.lines());
        let plus = b.iter().filter(|l| !a.contains(l)).cloned().collect();
        let minus = a.iter().filter(|l| !b.contains(l)).cloned().collect();
        (plus, minus)
    }

}

/// One channel as this machine runs it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Channel {
    /// The conversation.
    pub id: String,
    pub recipe: Recipe,
    /// Off: no runs, and the feed hides it.
    #[serde(default = "yes")]
    pub on: bool,
    /// The agent that reads and writes it (its account); empty: @copper.
    #[serde(default)]
    pub reporter: String,
    /// Earlier recipes, newest last, for undo.
    #[serde(default)]
    pub history: Vec<Recipe>,
    /// Unix seconds of the last run.
    #[serde(default)]
    pub last_run: i64,
}

fn yes() -> bool {
    true
}

/// A reaction or comment on one of the channel's cards, for learning.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Feedback {
    pub title: String,
    pub emoji: String,
    pub at: i64,
}

/// What @copper keeps for an account, in `$XDG_CONFIG_HOME/copper/feed/<account>.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct State {
    /// The account @copper runs as (its own, on this machine).
    #[serde(default)]
    pub agent: String,
    /// Its URI.
    #[serde(default)]
    pub agent_uri: String,
    /// The owner's URI.
    #[serde(default)]
    pub owner_uri: String,
    /// The owner's name: @copper shows as "copper · <name>", so two people's @copper differ
    /// (user, 2026-12-03).
    #[serde(default)]
    pub owner_name: String,
    /// The name @copper's profile has now.
    #[serde(default)]
    pub shown_as: String,
    /// The @copper chat: the conversation between the owner and the agent, where channels
    /// are made and changed (shown in the Feed tab).
    #[serde(default)]
    pub chat: String,
    /// The live chat: questions and stories in threads (pinned in Chats), a conversation
    /// @copper started with its owner (user, 2026-12-03).
    #[serde(default)]
    pub live: String,
    #[serde(default)]
    pub channels: Vec<Channel>,
    /// Models by role.
    #[serde(default)]
    pub roles: Roles,
    /// URLs already shown or judged, by channel.
    #[serde(default)]
    pub seen: BTreeMap<String, Vec<String>>,
    /// Reactions to learn from, by channel; cleared once learned.
    #[serde(default)]
    pub feedback: BTreeMap<String, Vec<Feedback>>,
    /// The latest draft proposed in the chat, by its message id.
    #[serde(default)]
    pub drafts: BTreeMap<String, Recipe>,
    /// The stories @copper keeps up to date.
    #[serde(default)]
    pub stories: Vec<Story>,
    /// Items found but not posted as news (older than the channel's window, or not
    /// chosen), by channel: stories and digests use them (the newest 300).
    #[serde(default)]
    pub archive: BTreeMap<String, Vec<Archived>>,
    /// News posted, by channel (the newest 200): a digest gathers its week.
    #[serde(default)]
    pub posted: BTreeMap<String, Vec<Archived>>,
    /// Cards without a date: how many were posted, how many marked outdated, by channel.
    #[serde(default)]
    pub undated: BTreeMap<String, Undated>,
    /// The editor's plan for the day, what it knows of the reader, the reader's wishes,
    /// and what they said no to (`feed::editor`).
    #[serde(default)]
    pub plan: editor::Plan,
    #[serde(default)]
    pub interests: Vec<editor::Interest>,
    #[serde(default)]
    pub wishes: String,
    #[serde(default)]
    pub never: Vec<String>,
    /// Assignments a day; `None`: [`editor::A_DAY`].
    #[serde(default)]
    pub a_day: Option<u32>,
    /// Topics picked before @copper was ready.
    #[serde(default)]
    pub starters: Vec<String>,
    /// Unix seconds of each channel's last digest.
    #[serde(default)]
    pub digests: BTreeMap<String, i64>,
}

/// A story as @copper keeps it: the card it posts (each update a new version) and where.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Story {
    pub card: Card,
    /// The conversation its versions go to: a channel, or the live chat.
    pub conv: String,
    /// Channels whose runs may add to it (empty: all).
    #[serde(default)]
    pub channels: Vec<String>,
    /// What to look for (a followed topic's or a question's words).
    #[serde(default)]
    pub prompt: String,
    /// How often @copper looks again on its own: `week`, `month`, `off`.
    #[serde(default)]
    pub every: String,
    pub created: i64,
    /// The reader keeps the timeline: no book proposed again.
    #[serde(default)]
    pub no_book: bool,
    /// Its messages (all versions), to delete them.
    #[serde(default)]
    pub msgs: Vec<String>,
}

/// Something found and kept without being posted.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Archived {
    pub url: String,
    pub title: String,
    #[serde(default)]
    pub date: i64,
    #[serde(default)]
    pub found: i64,
    #[serde(default)]
    pub source: Source,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub snippet: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Undated {
    pub posted: u32,
    pub outdated: u32,
}

/// Mark on a card (a reaction) by which its reader says an undated card is old.
pub const OUTDATED: &str = "🕰";

/// Keep the newest `n` of a list, by url.
fn push_capped(v: &mut Vec<Archived>, items: impl IntoIterator<Item = Archived>, n: usize) {
    for a in items {
        if let Some(i) = v.iter().position(|x| x.url == a.url) {
            v.remove(i);
        }
        v.push(a);
    }
    let len = v.len();
    if len > n {
        v.drain(..len - n);
    }
}

impl State {
    pub fn channel(&self, id: &str) -> Option<&Channel> {
        self.channels.iter().find(|c| c.id == id)
    }

    pub fn channel_mut(&mut self, id: &str) -> Option<&mut Channel> {
        self.channels.iter_mut().find(|c| c.id == id)
    }

    /// A channel by name (any case) or id.
    pub fn find(&self, name: &str) -> Option<&Channel> {
        let n = name.trim().to_lowercase();
        self.channels.iter().find(|c| c.id == name || c.recipe.name.to_lowercase() == n)
    }

    /// The models for a channel: its own, else the global ones.
    pub fn roles_for(&self, id: &str) -> Roles {
        self.channel(id).and_then(|c| c.recipe.roles.clone()).unwrap_or_else(|| self.roles.clone())
    }

    /// Remember URLs as seen for a channel (the newest 2000).
    pub fn mark_seen(&mut self, channel: &str, urls: impl IntoIterator<Item = String>) {
        let v = self.seen.entry(channel.to_owned()).or_default();
        for u in urls {
            if !v.contains(&u) {
                v.push(u);
            }
        }
        let n = v.len();
        if n > 2000 {
            v.drain(..n - 2000);
        }
    }

    pub fn archive_add(&mut self, channel: &str, items: impl IntoIterator<Item = Archived>) {
        push_capped(self.archive.entry(channel.to_owned()).or_default(), items, 300);
    }

    pub fn posted_add(&mut self, channel: &str, items: impl IntoIterator<Item = Archived>) {
        push_capped(self.posted.entry(channel.to_owned()).or_default(), items, 200);
    }

    pub fn story(&self, id: &str) -> Option<&Story> {
        self.stories.iter().find(|s| s.card.story == id)
    }

    pub fn story_mut(&mut self, id: &str) -> Option<&mut Story> {
        self.stories.iter_mut().find(|s| s.card.story == id)
    }

    /// A story by id, or by title (any case, or the start of it).
    pub fn find_story(&self, name: &str) -> Option<&Story> {
        let n = name.trim().to_lowercase();
        self.story(name.trim())
            .or_else(|| self.stories.iter().find(|s| s.card.title.to_lowercase() == n))
            .or_else(|| self.stories.iter().find(|s| !n.is_empty() && s.card.title.to_lowercase().starts_with(&n)))
    }

    /// Open stories a channel's run may add to.
    pub fn open_stories(&self, channel: &str) -> Vec<&Story> {
        self.stories.iter().filter(|s| !s.card.archived && s.card.origin != "digest" && (s.channels.is_empty() || s.channels.iter().any(|c| c == channel))).collect()
    }

    #[cfg(test)]
    pub fn is_seen(&self, channel: &str, url: &str) -> bool {
        self.seen.get(channel).is_some_and(|v| v.iter().any(|u| u == url))
    }
}

fn xdg(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var)
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(fallback)))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn dir() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config").join("copper/feed")
}

/// Pictures of cards, downloaded once.
pub fn image_dir() -> PathBuf {
    xdg("XDG_CACHE_HOME", ".cache").join("copper/feed")
}

fn state_path(account: &str) -> PathBuf {
    dir().join(format!("{account}.json"))
}

impl State {
    pub fn load(account: &str) -> State {
        std::fs::read_to_string(state_path(account)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save(&self, account: &str) -> anyhow::Result<()> {
        std::fs::create_dir_all(dir())?;
        let path = state_path(account);
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(tmp, path)?;
        Ok(())
    }
}

/// The agent accounts of this machine (their ids), from every owner's state.
pub fn agent_accounts() -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(dir()) else { return vec![] };
    rd.flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| serde_json::from_str::<State>(&std::fs::read_to_string(e.path()).ok()?).ok())
        .map(|s| s.agent)
        .filter(|a| !a.is_empty())
        .collect()
}

/// The accounts a person uses here: the daemon's, without the agents'.
pub fn user_accounts() -> Vec<String> {
    let mut agents = agent_accounts();
    agents.extend(crate::agents::accounts());
    copper_jami::accounts().unwrap_or_default().into_iter().filter(|a| !agents.contains(a)).collect()
}

/// One model call, as the usage log keeps it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    pub at: i64,
    /// The channel's conversation, or `chat`.
    pub channel: String,
    pub role: String,
    pub model: String,
    pub input: u64,
    pub output: u64,
    /// What it would cost at list prices (on a subscription it counts against its
    /// limits instead).
    pub cost: f64,
}

fn usage_path(account: &str) -> PathBuf {
    xdg("XDG_DATA_HOME", ".local/share").join("copper/feed").join(format!("{account}-usage.jsonl"))
}

pub fn log_usage(account: &str, u: &Usage) {
    let path = usage_path(account);
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{}", serde_json::to_string(u).unwrap_or_default());
    }
}

/// Model calls since `since` (unix seconds).
pub fn usage_since(account: &str, since: i64) -> Vec<Usage> {
    std::fs::read_to_string(usage_path(account))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Usage>(l).ok())
        .filter(|u| u.at >= since)
        .collect()
}

/// Totals: calls, tokens in and out, cost.
pub fn totals<'a>(v: impl IntoIterator<Item = &'a Usage>) -> (usize, u64, u64, f64) {
    v.into_iter().fold((0, 0, 0, 0.), |(n, i, o, c), u| (n + 1, i + u.input, o + u.output, c + u.cost))
}

pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Unix seconds of today's local midnight.
pub fn today_start() -> i64 {
    let t = now();
    let off = local_offset(t);
    let local = t + off;
    local - local.rem_euclid(86_400) - off
}


/// The local midnight `days` days after the day of `t` (across a clock change too).
pub fn day_start(t: i64, days: i64) -> i64 {
    let off = local_offset(t);
    let local = t + off;
    let start = local - local.rem_euclid(86_400) + days * 86_400;
    start - local_offset(start - off)
}

/// The second of the local day.
pub fn second_of_day(t: i64) -> i64 {
    (t + local_offset(t)).rem_euclid(86_400)
}

/// 0 Monday … 6 Sunday, locally.
pub fn weekday(t: i64) -> u8 {
    (((t + local_offset(t)).div_euclid(86_400) + 3).rem_euclid(7)) as u8
}

/// `2027-01-28`, the local day of `t`.
pub fn local_day(t: i64) -> String {
    iso_day(t + local_offset(t))
}

/// The local midnight of `2027-01-28`.
pub fn local_midnight(day: &str) -> Option<i64> {
    let v: Vec<i64> = day.split('-').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let [y, m, d] = v[..] else { return None };
    if !(1970..3000).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let (y2, m2) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + (153 * m2 + 2) / 5 + d - 1;
    let t = (era * 146_097 + doe - 719_468) * 86_400;
    // 30 February is not a day.
    (civil(t) == (y, m, d)).then(|| t - local_offset(t))
}

fn local_offset(t: i64) -> i64 {
    // SAFETY: localtime_r writes into the struct we pass.
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        let tt = t as libc::time_t;
        libc::localtime_r(&tt, &mut tm);
        tm.tm_gmtoff
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_survives_its_message() {
        let c = Card {
            kind: Kind::Post,
            title: "Layer rules after the new config format".into(),
            url: "https://reddit.com/r/hyprland/x".into(),
            source: Source { kind: "reddit".into(), name: "r/hyprland".into() },
            summary: "Blocks instead of lines.".into(),
            why: "A breaking change.".into(),
            ..Default::default()
        };
        let text = c.encode();
        assert!(text.starts_with("🗞 Layer rules"));
        assert!(Card::words(&text).ends_with("https://reddit.com/r/hyprland/x"));
        assert_eq!(Card::decode(&text), Some(c.clone()));
        assert!(is_card(&text));
        assert!(!is_card("just text"));
        // Posted before the rename to Copper.
        let old = text.replace(MARK, LEGACY_MARK);
        assert_eq!(Card::decode(&old), Some(c));
        assert!(is_card(&old));
        assert!(Card::words(&old).ends_with("https://reddit.com/r/hyprland/x"));
    }

    #[test]
    fn recipe_diff() {
        let a = Recipe { name: "x".into(), looks_for: vec!["config changes".into()], ..Default::default() };
        let mut b = a.clone();
        b.looks_for.push("migrations".into());
        b.skips.push("screenshots".into());
        let (plus, minus) = a.diff(&b);
        assert_eq!(plus, vec!["looks for: migrations".to_owned(), "skips: screenshots".to_owned()]);
        assert!(minus.is_empty());
    }

    #[test]
    fn seen_is_bounded() {
        let mut s = State::default();
        s.mark_seen("c", (0..2100).map(|i| format!("u{i}")));
        assert_eq!(s.seen["c"].len(), 2000);
        assert!(s.is_seen("c", "u2099"));
        assert!(!s.is_seen("c", "u0"));
    }
}
