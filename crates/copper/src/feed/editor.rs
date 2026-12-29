//! The feed's editor: each morning it reads what the reader follows, likes and has read,
//! writes a line on the day, and sends reporters after a few things (pills on what the
//! reader likes, and new ground close to it). It also turns a story whose dates do not
//! help into a book with chapters.
//!
//! One planning call a day, then one call for each assignment. A pill enters the feed only
//! with two independent sources; with one it waits in the newsroom.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::agent::{Agent, Done};
use super::{llm, sources, story, Card, Entry, Kind, Link, Role, Source, State};

/// Something a reporter is sent after.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Assignment {
    pub id: String,
    /// `find`, `write`, `explore` (new ground), `watch` (a story looked at again).
    pub kind: String,
    pub what: String,
    #[serde(default)]
    pub why: String,
    /// The topic (a channel) it goes to.
    #[serde(default)]
    pub topic: String,
    /// The story or book it is for.
    #[serde(default)]
    pub story: String,
    /// The book's chapter, from 1.
    #[serde(default)]
    pub ch: u32,
    /// `planned`, `searching`, `done`, `nothing`, `one source`, `failed`, `cancelled`.
    pub state: String,
    /// What came of it: a headline, or why nothing did.
    #[serde(default)]
    pub result: String,
    /// Written but backed by one source only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<Card>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    /// The local day it is for (YYYY-MM-DD).
    pub day: String,
    /// The editor's line on the day.
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub items: Vec<Assignment>,
}

/// What the editor knows of the reader beyond the topics.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Interest {
    pub text: String,
    #[serde(default)]
    pub why: String,
    /// `told` (kept by the reader), `noticed`, `trying`.
    pub kind: String,
}

/// Assignments a day, unless the reader changes it.
pub const A_DAY: u32 = 4;
/// Pieces a story needs before the editor thinks of a book.
const BOOK_AT: usize = 9;

/// The topics offered the first time: name, what to look for, feeds that need no model.
pub const STARTERS: [(&str, &str, &[(&str, &str)]); 6] = [
    ("Local AI", "Models that run on your own computer: releases, tools, what they can do", &[("reddit", "r/LocalLLaMA"), ("hn", "local llm")]),
    ("Italy", "Transport, laws and events that affect daily life in Italy", &[("rss", "https://www.ansa.it/sito/ansait_rss.xml")]),
    ("Science", "Results that change what we know, explained plainly", &[("rss", "https://www.quantamagazine.org/feed/"), ("rss", "https://www.sciencedaily.com/rss/top/science.xml")]),
    ("History", "People, objects and events, and new finds about them", &[("rss", "https://www.smithsonianmag.com/rss/history/"), ("web", "new archaeology and history research findings")]),
    ("Design", "Objects, type, interfaces and the reasons behind them", &[("rss", "https://www.core77.com/rss.xml"), ("rss", "https://www.dezeen.com/feed/")]),
    ("Space", "Missions, launches and discoveries", &[("rss", "https://www.nasa.gov/feed/"), ("rss", "https://spacenews.com/feed/")]),
];

/// The recipe of a topic picked the first time, or written in the reader's words.
pub fn starter(topic: &str) -> super::Recipe {
    let known = STARTERS.iter().find(|s| s.0 == topic);
    let name: String = topic.split([',', '.']).next().unwrap_or(topic).trim().chars().take(40).collect();
    super::Recipe {
        name,
        prompt: known.map_or(topic, |k| k.1).to_owned(),
        sources: known.map_or_else(|| vec![("web", topic)], |k| k.2.to_vec()).into_iter().map(|(kind, target)| super::SourceSpec { kind: kind.into(), target: target.into(), ..Default::default() }).collect(),
        times: vec!["08:00".into(), "18:00".into()],
        ..Default::default()
    }
}

/// How the reader wants the feed, for every prompt that chooses or writes.
pub fn wishes(s: &State) -> String {
    let mut p = String::new();
    if !s.wishes.is_empty() {
        p += &format!("The reader's wishes: {}\n", s.wishes);
    }
    for (kind, label) in [("told", "Also interested in"), ("noticed", "Seems to like"), ("trying", "Being tried")] {
        let v: Vec<&str> = s.interests.iter().filter(|i| i.kind == kind).map(|i| i.text.as_str()).collect();
        if !v.is_empty() {
            p += &format!("{label}: {}\n", v.join("; "));
        }
    }
    p
}

fn plan_prompt(s: &State) -> String {
    let mut p = String::from(
        "You are the editor of a personal feed: news, short pieces (pills) on what the reader likes, and now and then new \
         ground close to it. Decide today's line. Facts from serious sources, no clickbait, nothing they already read.\n\n",
    );
    p += &format!("Today is {}.\n{}\nTopics:\n", super::iso_day(super::now()), wishes(s));
    for c in s.channels.iter().filter(|c| c.on) {
        p += &format!("- {}: {}\n", c.recipe.name, c.recipe.prompt);
        for a in s.posted.get(&c.id).into_iter().flatten().rev().take(8) {
            p += &format!("    already in the feed: {}\n", a.title);
        }
        for f in s.feedback.get(&c.id).into_iter().flatten().rev().take(8) {
            p += &format!("    the reader's {}: {}\n", f.emoji, f.title);
        }
    }
    p += "\nStories and books (id in brackets):\n";
    for st in s.stories.iter().filter(|x| !x.card.archived && x.card.origin != "digest") {
        p += &format!("({}) {}{} · {} pieces\n", st.card.story, st.card.title, if st.card.book { " [book]" } else { "" }, st.card.entries.len());
        for (i, c) in st.card.chapters.iter().enumerate() {
            p += &format!("    chapter {}: {c} · {} pieces\n", i + 1, st.card.entries.iter().filter(|e| e.ch as usize == i + 1).count());
        }
    }
    if !s.plan.items.is_empty() {
        p += "\nThe last plan:\n";
        for a in &s.plan.items {
            p += &format!("- {} ({}) {}\n", a.what, a.state, a.result);
        }
    }
    if !s.never.is_empty() {
        p += &format!("\nThe reader said no to: {}\n", s.never.join("; "));
    }
    p + &format!(
        "\nGive `note` (one or two sentences to the reader on what you are after today and why, first person) and at most {} \
         `assignments`: `kind` (find: a fact or piece on a topic or for a book; write: a pill on something specific; explore: \
         new ground close to what they like, at most one; watch: a story that is moving), `what` (specific, up to 10 words), \
         `why` (up to 10 words, from the reader's side), `topic` (a topic's name), `story` and `chapter` when it is for one. \
         Then the reader's interests as they are now: `noticed` (only what the reactions show) and `trying` (new ground), \
         each with `text` and `why`.",
        s.a_day()
    )
}

fn plan_schema() -> Value {
    let line = json!({"type":"array","items":{"type":"object","properties":{"text":{"type":"string"},"why":{"type":"string"}},"required":["text","why"]}});
    json!({"type":"object","properties":{"note":{"type":"string"},
        "assignments":{"type":"array","items":{"type":"object","properties":{
            "kind":{"type":"string","enum":["find","write","explore","watch"]},"what":{"type":"string"},"why":{"type":"string"},
            "topic":{"type":"string"},"story":{"type":"string"},"chapter":{"type":"integer"}},"required":["kind","what","why","topic"]}},
        "noticed":line,"trying":line},"required":["note","assignments","noticed","trying"]})
}

fn assign_prompt(s: &State, a: &Assignment) -> String {
    let mut p = format!("Today is {}. You are a reporter for a personal feed. Your assignment: {}\nWhy: {}\n{}", super::iso_day(super::now()), a.what, a.why, wishes(s));
    if let Some(c) = s.channel(&a.topic) {
        p += &c.recipe.brief();
    }
    if let Some(st) = s.story(&a.story) {
        p += &format!("It is for “{}”, which already has:\n", st.card.title);
        for e in &st.card.entries {
            p += &format!("    {}\n", e.title);
        }
    }
    p + "\nSearch the web and read the pages. Write one short piece: `title` (a plain factual headline), `summary` (2 to 4 \
         sentences: the facts, with numbers and names), `why` (one short line: why it is for this reader), `date` (YYYY-MM-DD, when it \
         happened, else empty) and `links`: the pages that say it, each with its published date. Use at least two sources that do \
         not copy each other; if you find only one, give that one. `image`: the URL of a real picture you saw on one of \
         them, else empty. If there is nothing solid and new, `found` is false and `summary` says why in one line."
}

fn assign_schema() -> Value {
    let link = json!({"type":"object","properties":{"title":{"type":"string"},"url":{"type":"string"},"date":{"type":"string"}},"required":["title","url"]});
    json!({"type":"object","properties":{"found":{"type":"boolean"},"title":{"type":"string"},"summary":{"type":"string"},"why":{"type":"string"},
        "date":{"type":"string"},"image":{"type":"string"},"links":{"type":"array","items":link}},"required":["found","title","summary","links"]})
}

fn arrange_prompt(c: &Card) -> String {
    let mut p = format!(
        "“{}” has {} pieces. If it reads better by subject than by date, arrange it as a book: `book` true, 2 to 8 `chapters` in \
         reading order (short titles), each with the numbers of its `pieces`; every piece in one chapter. If its dates tell \
         the story (an event, a chronicle), `book` is false.\n",
        c.title,
        c.entries.len()
    );
    for (i, e) in c.entries.iter().enumerate() {
        p += &format!("[{i}] {}: {}\n", e.title, e.text.chars().take(160).collect::<String>());
    }
    p
}

fn arrange_schema() -> Value {
    json!({"type":"object","properties":{"book":{"type":"boolean"},"chapters":{"type":"array","items":{"type":"object","properties":{
        "title":{"type":"string"},"pieces":{"type":"array","items":{"type":"integer"}}},"required":["title","pieces"]}}},"required":["book","chapters"]})
}

fn host(url: &str) -> String {
    let h = url.split("://").nth(1).unwrap_or(url).split('/').next().unwrap_or("").trim_start_matches("www.");
    h.to_lowercase()
}

/// Do two independent sites say it?
fn checked(links: &[Link]) -> bool {
    links.iter().map(|l| host(&l.url)).collect::<std::collections::HashSet<_>>().len() >= 2
}

/// The piece a reporter wrote.
fn piece(v: &Value, a: &Assignment, topic: &str) -> Option<Card> {
    let links: Vec<Link> = v["links"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|l| {
            let url = l["url"].as_str().filter(|u| u.starts_with("http"))?.to_owned();
            Some(Link { title: l["title"].as_str().unwrap_or(&url).to_owned(), date: sources::parse_date(l["date"].as_str().unwrap_or_default()), kind: "web".into(), url })
        })
        .collect();
    let title = v["title"].as_str().filter(|t| !t.trim().is_empty())?;
    let first = links.first()?.clone();
    (v["found"].as_bool() == Some(true)).then(|| Card {
        kind: Kind::Post,
        form: if a.kind == "explore" { "ground" } else { "pill" }.into(),
        title: title.to_owned(),
        summary: v["summary"].as_str().unwrap_or_default().to_owned(),
        why: v["why"].as_str().unwrap_or_default().to_owned(),
        date: sources::parse_date(v["date"].as_str().unwrap_or_default()),
        image: v["image"].as_str().filter(|i| i.starts_with("http")).unwrap_or_default().to_owned(),
        source: Source { kind: "web".into(), name: host(&first.url) },
        url: first.url,
        links,
        channel: topic.to_owned(),
        ..Default::default()
    })
}

/// Chapters for a card's entries, from the model's answer; false when it is no book.
fn arrange(c: &mut Card, v: &Value) -> bool {
    let chapters: Vec<(&str, Vec<usize>)> = v["chapters"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| Some((x["title"].as_str().filter(|t| !t.is_empty())?, x["pieces"].as_array().into_iter().flatten().filter_map(|n| n.as_u64().map(|n| n as usize)).collect())))
        .collect();
    if v["book"].as_bool() != Some(true) || chapters.len() < 2 {
        return false;
    }
    c.chapters = chapters.iter().map(|(t, _)| t.to_string()).collect();
    for (i, e) in c.entries.iter_mut().enumerate() {
        // A piece the model forgot goes to the last chapter: none is lost.
        e.ch = chapters.iter().position(|(_, p)| p.contains(&i)).unwrap_or(chapters.len() - 1) as u32 + 1;
    }
    true
}

impl State {
    pub fn a_day(&self) -> u32 {
        self.a_day.unwrap_or(A_DAY)
    }
}

impl Agent {
    /// Topics picked before @copper was ready, the day's plan, and the next assignment.
    pub(super) fn editor_tick(&mut self) {
        if !self.state.starters.is_empty() && !self.state.live.is_empty() {
            for t in std::mem::take(&mut self.state.starters) {
                self.create(starter(&t));
            }
            self.save();
        }
        let first = self.state.channels.iter().filter(|c| c.on).flat_map(|c| &c.recipe.times).filter_map(|t| crate::agents::clock(t)).min().unwrap_or(8 * 3600);
        let ran = self.state.channels.iter().any(|c| c.on && c.last_run > 0);
        if ran && self.busy.is_empty() && self.state.a_day() > 0 && self.state.plan.day != super::local_day(super::now()) && super::second_of_day(super::now()) >= first {
            self.make_plan();
        }
        self.next_assignment();
    }

    /// Today's plan, now (on a thread).
    pub fn make_plan(&mut self) {
        let model = self.state.roles.writer.clone();
        if self.planning || !llm::can(&model) {
            return;
        }
        self.planning = true;
        let (tx, prompt) = (self.tx.clone(), plan_prompt(&self.state));
        std::thread::spawn(move || {
            let r = llm::call(Role::Writer, &model, &prompt, &plan_schema(), false);
            tx(Done::Planned { res: r });
        });
    }

    pub(super) fn planned(&mut self, res: anyhow::Result<llm::Answer>) {
        self.planning = false;
        let today = super::local_day(super::now());
        let a = match res {
            Ok(a) => a,
            Err(e) => {
                self.error = Some(format!("The editor could not make today's plan: {e:#}"));
                // Not again today: the reader can ask for it.
                self.state.plan = Plan { day: today, ..Default::default() };
                return self.save();
            }
        };
        self.log_editor(&a.usage);
        // What the reader asked for and still waits stays.
        let mut items: Vec<Assignment> = self.state.plan.items.drain(..).filter(|x| x.state == "one source" || (x.why.is_empty() && x.state == "planned")).collect();
        let max = self.state.a_day() as usize;
        for v in a.value["assignments"].as_array().into_iter().flatten().take(max) {
            let s = |k: &str| v[k].as_str().unwrap_or_default().trim_matches(|c| c == '(' || c == ')').trim().to_owned();
            let story = self.state.story(&s("story")).map(|x| x.card.story.clone()).unwrap_or_default();
            if s("what").is_empty() || items.iter().any(|x: &Assignment| x.what.eq_ignore_ascii_case(&s("what"))) || (s("kind") == "watch" && story.is_empty()) {
                continue;
            }
            let topic = self.topic_or_first(&s("topic"));
            items.push(Assignment { id: self.assignment_id(items.len()), kind: s("kind"), what: s("what"), why: s("why"), topic, ch: v["chapter"].as_u64().unwrap_or(0) as u32, story, state: "planned".into(), ..Default::default() });
        }
        let lines = |k: &str| -> Vec<Interest> {
            a.value[k].as_array().into_iter().flatten().filter_map(|v| Some(Interest { text: v["text"].as_str().filter(|t| !t.is_empty())?.to_owned(), why: v["why"].as_str().unwrap_or_default().to_owned(), kind: k.into() })).take(5).collect()
        };
        let (noticed, trying) = (lines("noticed"), lines("trying"));
        self.state.interests.retain(|i| i.kind == "told");
        for i in noticed.into_iter().chain(trying) {
            let same = |t: &String| t.eq_ignore_ascii_case(&i.text);
            if !self.state.never.iter().any(same) && !self.state.interests.iter().any(|x| same(&x.text)) {
                self.state.interests.push(i);
            }
        }
        self.state.plan = Plan { day: today, note: a.value["note"].as_str().unwrap_or_default().to_owned(), items };
        self.save();
        // One story a day may become a book.
        let long = self.state.stories.iter().find(|s| !s.card.archived && !s.card.book && !s.no_book && s.card.chapters.is_empty() && s.card.origin != "digest" && s.card.entries.len() >= BOOK_AT).map(|s| s.card.story.clone());
        if let Some(id) = long {
            self.arrange_book(&id, false);
        }
        self.next_assignment();
    }

    fn assignment_id(&self, extra: usize) -> String {
        format!("a{:x}{extra}", super::now() & 0xff_ffff)
    }

    fn topic_or_first(&self, name: &str) -> String {
        self.state.find(name).or_else(|| self.state.channels.iter().find(|c| c.on)).map(|c| c.id.clone()).unwrap_or_default()
    }

    /// "Send a reporter after something": today, on top of the plan.
    pub fn send_reporter(&mut self, what: &str, story: &str, ch: u32) -> anyhow::Result<()> {
        let what = what.trim();
        if what.is_empty() {
            anyhow::bail!("after what?");
        }
        let words = what.to_lowercase();
        let topic = self.state.channels.iter().filter(|c| c.on).find(|c| words.contains(&c.recipe.name.to_lowercase())).map(|c| c.id.clone()).unwrap_or_else(|| self.topic_or_first(""));
        if topic.is_empty() {
            anyhow::bail!("add a topic first");
        }
        let id = self.assignment_id(self.state.plan.items.len());
        self.state.plan.items.push(Assignment { id, kind: "find".into(), what: what.to_owned(), topic, story: story.to_owned(), ch, state: "planned".into(), ..Default::default() });
        self.save();
        self.next_assignment();
        Ok(())
    }

    pub fn cancel_assignment(&mut self, id: &str) -> bool {
        let Some(a) = self.state.plan.items.iter_mut().find(|a| a.id == id && matches!(a.state.as_str(), "planned" | "one source")) else { return false };
        a.state = "cancelled".into();
        a.card = None;
        self.save();
        true
    }

    /// The next planned assignment, one at a time.
    fn next_assignment(&mut self) {
        if self.state.plan.items.iter().any(|a| a.state == "searching" && self.out.contains(&a.id)) {
            return;
        }
        let model = self.state.roles.research.clone();
        // One left "searching" by a restart is sent again.
        let Some(a) = self.state.plan.items.iter_mut().find(|a| a.state == "planned" || a.state == "searching") else { return };
        if !llm::can(&model) {
            return;
        }
        if model.starts_with("local:") {
            a.state = "failed".into();
            a.result = "research needs a model that reads the web (Newsroom › Who works here)".into();
            return self.save();
        }
        a.state = "searching".into();
        let a = a.clone();
        self.out.insert(a.id.clone());
        self.save();
        if a.kind == "watch" {
            self.refresh_story(&a.story);
            return self.assignment_done(&a.id, "done", "looked again: what is new is in the story");
        }
        let (tx, prompt) = (self.tx.clone(), assign_prompt(&self.state, &a));
        std::thread::spawn(move || {
            let res = llm::call(Role::Research, &model, &prompt, &assign_schema(), true);
            tx(Done::Assigned { id: a.id, res });
        });
    }

    fn assignment_done(&mut self, id: &str, state: &str, result: &str) {
        self.out.remove(id);
        if let Some(a) = self.state.plan.items.iter_mut().find(|a| a.id == id) {
            a.state = state.into();
            a.result = result.chars().take(200).collect();
        }
        self.save();
        self.next_assignment();
    }

    pub(super) fn assigned(&mut self, id: &str, res: anyhow::Result<llm::Answer>) {
        let Some(a) = self.state.plan.items.iter().find(|a| a.id == id).cloned() else { return };
        let ans = match res {
            Ok(x) => x,
            Err(e) => return self.assignment_done(id, "failed", &format!("{e:#}")),
        };
        self.log_editor(&ans.usage);
        let topic = self.state.channel(&a.topic).map(|c| c.recipe.name.clone()).unwrap_or_default();
        let Some(card) = piece(&ans.value, &a, &topic) else {
            return self.assignment_done(id, "nothing", ans.value["summary"].as_str().unwrap_or("nothing solid found"));
        };
        if !checked(&card.links) {
            let title = card.title.clone();
            if let Some(x) = self.state.plan.items.iter_mut().find(|x| x.id == id) {
                x.card = Some(card);
            }
            return self.assignment_done(id, "one source", &title);
        }
        self.publish(&a, card);
    }

    /// Show a piece that waited for a second source.
    pub fn show_piece(&mut self, id: &str) -> bool {
        let Some(a) = self.state.plan.items.iter().find(|a| a.id == id).cloned() else { return false };
        let Some(mut card) = a.card.clone() else { return false };
        card.meta = "one source only".into();
        if let Some(x) = self.state.plan.items.iter_mut().find(|x| x.id == id) {
            x.card = None;
        }
        self.publish(&a, card);
        true
    }

    fn publish(&mut self, a: &Assignment, mut card: Card) {
        let now = super::now();
        if let Some(s) = self.state.story(&a.story).map(|s| s.card.clone()) {
            let mut e = story::entry_of(&card.title, &card.summary, if card.date != 0 { card.date } else { now }, card.links.clone());
            e.ch = if s.book { a.ch.clamp(1, s.chapters.len().max(1) as u32) } else { 0 };
            card.part_of = s.story.clone();
            card.part_name = if s.book { format!("{}, chapter {}", s.title, e.ch) } else { s.title.clone() };
            if !self.update_story(&s.story, vec![e], None) {
                return self.assignment_done(&a.id, "nothing", "it was already there");
            }
            if !s.book {
                // The story itself comes back to the top of the feed.
                return self.assignment_done(&a.id, "done", &card.title);
            }
        }
        self.state.posted_add(&a.topic, [super::Archived { url: card.url.clone(), title: card.title.clone(), date: card.date, found: now, source: card.source.clone(), snippet: card.summary.chars().take(200).collect() }]);
        self.state.mark_seen(&a.topic, [card.url.clone()]);
        let text = card.encode();
        self.post(&a.topic, &text, "");
        self.assignment_done(&a.id, "done", &card.title);
    }

    /// Something found and left out: into the feed after all, and the editor learns.
    pub fn show_left_out(&mut self, url: &str) -> bool {
        let Some((ch, x)) = self.state.archive.iter().find_map(|(c, v)| v.iter().find(|a| a.url == url).map(|a| (c.clone(), a.clone()))) else { return false };
        let name = self.state.channel(&ch).map(|c| c.recipe.name.clone()).unwrap_or_default();
        let card = Card { kind: Kind::Post, title: x.title.clone(), url: x.url.clone(), source: x.source.clone(), summary: x.snippet.clone(), date: x.date, undated: x.date == 0, channel: name, asked: true, ..Default::default() };
        if let Some(v) = self.state.archive.get_mut(&ch) {
            v.retain(|a| a.url != url);
        }
        self.state.feedback.entry(ch.clone()).or_default().push(super::Feedback { emoji: "👍".into(), title: x.title.clone(), ..Default::default() });
        self.state.posted_add(&ch, [x]);
        self.save();
        self.post(&ch, &card.encode(), "");
        true
    }

    pub fn keep_interest(&mut self, text: &str) -> bool {
        let r = self.state.interests.iter_mut().find(|i| i.text.eq_ignore_ascii_case(text)).map(|i| i.kind = "told".into()).is_some();
        self.save();
        r
    }

    pub fn forget_interest(&mut self, text: &str) -> bool {
        let n = self.state.interests.len();
        self.state.interests.retain(|i| !i.text.eq_ignore_ascii_case(text));
        let gone = self.state.interests.len() < n;
        if gone {
            self.state.never.push(text.to_owned());
            self.save();
        }
        gone
    }

    pub fn set_wishes(&mut self, text: &str) {
        self.state.wishes = text.trim().to_owned();
        self.save();
    }

    pub fn set_a_day(&mut self, n: u32) {
        self.state.a_day = Some(n.min(6));
        self.save();
    }

    /// Chapters for a story (on a thread): proposed, or made at once when the reader asked.
    pub fn arrange_book(&mut self, id: &str, now: bool) {
        let model = self.state.roles.writer.clone();
        let Some(c) = self.state.story(id).map(|s| s.card.clone()) else { return };
        if !llm::can(&model) || !self.researching.insert(id.to_owned()) {
            return;
        }
        let (tx, id) = (self.tx.clone(), id.to_owned());
        std::thread::spawn(move || {
            let mut p = arrange_prompt(&c);
            if now {
                p += "The reader asked for a book: `book` is true.\n";
            }
            let res = llm::call(Role::Writer, &model, &p, &arrange_schema(), false);
            tx(Done::Arranged { story: id, now, res });
        });
    }

    pub(super) fn arranged(&mut self, id: &str, now: bool, res: anyhow::Result<llm::Answer>) {
        self.researching.remove(id);
        let a = match res {
            Ok(a) => a,
            Err(e) => {
                self.error = Some(format!("The editor could not arrange the chapters: {e:#}"));
                return;
            }
        };
        self.log_editor(&a.usage);
        let Some(s) = self.state.story_mut(id) else { return };
        if !arrange(&mut s.card, &a.value) {
            s.no_book = !now;
            return self.save();
        }
        self.save();
        if now {
            self.set_book(id, true);
        } else {
            self.repost(id, "chapters proposed");
        }
    }

    /// A story as a book (its chapters are there), or back to a timeline. Nothing is lost.
    pub fn set_book(&mut self, id: &str, book: bool) {
        let Some(s) = self.state.story_mut(id) else { return };
        if book && s.card.chapters.is_empty() {
            return self.arrange_book(id, true);
        }
        let had = s.card.book;
        s.card.book = book;
        s.no_book = !book;
        if !book && !had {
            // "Keep the timeline": the proposal goes.
            s.card.chapters.clear();
            s.card.entries.iter_mut().for_each(|e| e.ch = 0);
        }
        self.repost(id, if book { "now a book" } else { "a timeline again" });
    }

    /// A chapter the reader wants: planned, and a reporter goes after it.
    pub fn add_chapter(&mut self, id: &str, title: &str) -> anyhow::Result<()> {
        let title = title.trim().to_owned();
        let Some(s) = self.state.story_mut(id).filter(|s| s.card.book) else { anyhow::bail!("not a book") };
        if title.is_empty() {
            anyhow::bail!("a chapter on what?");
        }
        s.card.chapters.push(title.clone());
        let ch = s.card.chapters.len() as u32;
        self.repost(id, &format!("planned chapter: {title}"));
        self.send_reporter(&title, id, ch)
    }

    /// Take a piece out again ("undo" under a page).
    pub fn remove_piece(&mut self, id: &str, title: &str) -> bool {
        let Some(s) = self.state.story_mut(id) else { return false };
        let n = s.card.entries.len();
        if n < 2 {
            return false;
        }
        s.card.entries.retain(|e: &Entry| e.title != title);
        if s.card.entries.len() == n {
            return false;
        }
        self.repost(id, &format!("removed: {title}"));
        true
    }

    fn repost(&mut self, id: &str, log: &str) {
        let Some(s) = self.state.story_mut(id) else { return };
        s.card.updated = super::now();
        s.card.log = vec![log.to_owned()];
        let (conv, text) = (s.conv.clone(), s.card.encode());
        self.save();
        self.post(&conv, &text, "");
    }

    fn log_editor(&self, u: &super::Usage) {
        let mut u = u.clone();
        u.channel = "editor".into();
        super::log_usage(&self.owner, &u);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pill_needs_two_sites() {
        let a = Assignment { kind: "explore".into(), what: "x".into(), ..Default::default() };
        let v = json!({"found":true,"title":"Roman concrete","summary":"S","date":"2023-01-06","links":[{"title":"MIT","url":"https://news.mit.edu/a"},{"title":"MIT again","url":"https://www.news.mit.edu/b"}]});
        let c = piece(&v, &a, "Materials").unwrap();
        assert_eq!(c.form, "ground");
        assert!(!checked(&c.links));
        let v = json!({"found":true,"title":"Roman concrete","summary":"S","links":[{"title":"MIT","url":"https://news.mit.edu/a"},{"title":"Science","url":"https://science.org/b"}]});
        assert!(checked(&piece(&v, &a, "Materials").unwrap().links));
        assert!(piece(&json!({"found":false,"title":"x","summary":"no","links":[{"title":"a","url":"https://a"}]}), &a, "").is_none());
    }

    #[test]
    fn a_book_keeps_every_piece() {
        let entries = (0..4).map(|i| story::entry_of(&format!("p{i}"), "", 86_400 * (i + 1), vec![])).collect();
        let mut c = story::new_story("Materials", "topic", "", "", entries, 1);
        assert!(!arrange(&mut c, &json!({"book":false,"chapters":[]})));
        assert!(arrange(&mut c, &json!({"book":true,"chapters":[{"title":"One","pieces":[0,2]},{"title":"Two","pieces":[1]}]})));
        assert_eq!(c.chapters, ["One", "Two"]);
        assert_eq!(c.entries.iter().map(|e| e.ch).collect::<Vec<_>>(), [1, 2, 1, 2]);
        // It survives its message.
        assert_eq!(Card::decode(&c.encode()).unwrap(), c);
    }

    #[test]
    fn a_topic_in_own_words() {
        let r = starter("Strange materials, and the stories behind them");
        assert_eq!(r.name, "Strange materials");
        assert_eq!(r.sources[0].kind, "web");
        assert_eq!(starter("Space").sources.len(), 2);
    }

    #[test]
    fn the_plan_reads_wishes() {
        let s = State { wishes: "Facts first".into(), interests: vec![Interest { text: "accidents".into(), kind: "noticed".into(), ..Default::default() }], ..Default::default() };
        let p = plan_prompt(&s);
        assert!(p.contains("Facts first") && p.contains("Seems to like: accidents") && p.contains("at most 4"));
    }
}
