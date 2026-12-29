//! One run of a channel: collect (no model) → score (scout) → write (writer) → cards.
//! Also learning from reactions and finding more on a topic. Blocking: call it from a
//! thread.

use serde_json::{json, Value};

use super::llm;
use super::sources::{self, Item};
use super::story;
use super::{iso_day, Archived, Card, Entry, Feedback, Kind, Learned, Link, Recipe, Role, Roles, Source, Usage};

/// What a run did.
#[derive(Debug, Clone, Default)]
pub struct RunOut {
    /// Items the sources had that were new.
    pub found: usize,
    /// News to post.
    pub cards: Vec<Card>,
    /// New stories.
    pub stories: Vec<Card>,
    /// Entries for stories @copper already keeps.
    pub updates: Vec<Update>,
    pub usage: Vec<Usage>,
    pub errors: Vec<String>,
    /// URLs to remember as seen (all judged, posted or not).
    pub seen: Vec<String>,
    /// Found and not posted as news: kept for stories and digests.
    pub archive: Vec<Archived>,
}

/// New entries for a story.
#[derive(Debug, Clone, Default)]
pub struct Update {
    pub story: String,
    pub entries: Vec<Entry>,
    pub summary: Option<String>,
}

/// A story as the writer sees it.
#[derive(Debug, Clone, Default)]
pub struct Brief {
    pub id: String,
    pub title: String,
    pub summary: String,
    /// The newest entries: (date, title).
    pub recent: Vec<(i64, String)>,
}

impl Brief {
    pub fn of(c: &Card) -> Brief {
        Brief { id: c.story.clone(), title: c.title.clone(), summary: c.summary.chars().take(300).collect(), recent: c.entries.iter().rev().take(4).map(|e| (e.date, e.title.clone())).collect() }
    }
}

const MAX_ITEMS: usize = 60;
const PASS: i64 = 6;
/// Undated items whose page is read for a date, per run.
const DATE_LOOKUPS: usize = 25;

/// Is an item too old to be news for this recipe?
fn is_old(recipe: &Recipe, it: &Item, now: i64) -> bool {
    !recipe.include_old && it.published != 0 && it.published < now - recipe.fresh_days.max(1) as i64 * 86_400
}

fn when(recipe: &Recipe, it: &Item, now: i64) -> String {
    if it.published == 0 {
        " · no date found".into()
    } else if is_old(recipe, it, now) {
        format!(" · published {} · OLD: only as an entry of a story, never as news", iso_day(it.published))
    } else {
        format!(" · published {}", iso_day(it.published))
    }
}

fn list(items: &[Item]) -> String {
    list_for(&Recipe { include_old: true, ..Default::default() }, items)
}

fn list_for(recipe: &Recipe, items: &[Item]) -> String {
    let now = super::now();
    let mut s = String::new();
    for (i, it) in items.iter().enumerate() {
        s += &format!("[{i}] {} — {} ({})", it.title, it.source.name, it.source.kind);
        if !it.meta.is_empty() {
            s += &format!(" · {}", it.meta);
        }
        s += &when(recipe, it, now);
        s += &format!("\n    {}\n", it.url);
        if !it.snippet.is_empty() {
            s += &format!("    {}\n", it.snippet);
        }
    }
    s
}

fn liked(feedback: &[Feedback]) -> String {
    let up: Vec<&str> = feedback.iter().filter(|f| f.emoji == "👍" || f.emoji == "❤️" || f.emoji == "🔥").map(|f| f.title.as_str()).collect();
    let down: Vec<&str> = feedback.iter().filter(|f| f.emoji == "👎").map(|f| f.title.as_str()).collect();
    let mut s = String::new();
    if !up.is_empty() {
        s += &format!("The reader liked: {}\n", up.iter().rev().take(15).cloned().collect::<Vec<_>>().join(" | "));
    }
    if !down.is_empty() {
        s += &format!("The reader disliked: {}\n", down.iter().rev().take(15).cloned().collect::<Vec<_>>().join(" | "));
    }
    s
}

/// Read the date from the page of items that came without one (discussion
/// 2026-12-08-timeline, question 1).
fn date_pages(items: &mut [Item]) {
    let undated: Vec<usize> = items.iter().enumerate().filter(|(_, i)| i.published == 0).map(|(n, _)| n).take(DATE_LOOKUPS).collect();
    let urls: Vec<String> = undated.iter().map(|n| items[*n].url.clone()).collect();
    let dates: Vec<i64> = std::thread::scope(|sc| {
        let hs: Vec<_> = urls.iter().map(|u| sc.spawn(move || sources::page_date(u))).collect();
        hs.into_iter().map(|h| h.join().unwrap_or(0)).collect()
    });
    for (n, d) in undated.into_iter().zip(dates) {
        items[n].published = d;
    }
}

/// Everything the sources have that `seen` does not know, newest first, with dates
/// (read from the page when the source gave none). Items older than the recipe's window
/// stay in the list, marked old in the writer's list: they can only join stories.
/// Sources that refuse to be read (Reddit does, from some places, without its API key)
/// become web searches for the scout, in `searches`.
pub fn collect(recipe: &Recipe, seen: &dyn Fn(&str) -> bool, errors: &mut Vec<String>, searches: &mut Vec<String>) -> Vec<Item> {
    let mut items: Vec<Item> = vec![];
    for s in recipe.sources.iter().filter(|s| s.kind != "web") {
        match sources::collect(s) {
            Ok(v) => items.extend(v),
            Err(_) if s.kind == "reddit" => {
                let sub = s.target.trim().trim_start_matches("r/");
                searches.push(match sub.strip_prefix("search:") {
                    Some(q) => format!("reddit {q}"),
                    None => format!("recent threads on reddit.com/r/{sub} about {}", recipe.looks_for.join(", ")),
                });
            }
            Err(e) => errors.push(format!("{} {}: {e:#}", s.kind, s.target)),
        }
    }
    items.retain(|i| !seen(&i.url));
    let mut urls = std::collections::HashSet::new();
    items.retain(|i| urls.insert(i.url.clone()));
    items.sort_by(|a, b| b.published.cmp(&a.published));
    items.truncate(MAX_ITEMS);
    date_pages(&mut items);
    items
}

/// The scout searches the web for the recipe's `web` sources and `extra` queries (or a
/// `topic`).
fn web_search(recipe: &Recipe, roles: &Roles, topic: Option<&str>, extra: &[String], seen: &dyn Fn(&str) -> bool, out: &mut RunOut) -> Vec<Item> {
    let queries: Vec<String> = match topic {
        Some(t) => vec![t.to_owned()],
        None => recipe.sources.iter().filter(|s| s.kind == "web").map(|s| s.target.clone()).chain(extra.iter().cloned()).collect(),
    };
    if queries.is_empty() {
        return vec![];
    }
    if roles.scout.starts_with("local:") {
        out.errors.push("web search: a local model cannot search; feeds only".into());
        return vec![];
    }
    let prompt = format!(
        "{}\nToday is {}. Search the web for recent, substantial pages on: {}.\nReturn up to 8 distinct pages (articles, \
         posts, videos, discussions), each with its real URL, title, a one-line snippet, the site's name and the date it \
         was published (YYYY-MM-DD) when the page or the search shows it, else an empty date. Prefer primary sources and \
         pages from the last days.",
        recipe.brief(),
        iso_day(super::now()),
        queries.join("; ")
    );
    let schema = json!({"type":"object","properties":{"items":{"type":"array","items":{"type":"object","properties":{
        "title":{"type":"string"},"url":{"type":"string"},"snippet":{"type":"string"},"site":{"type":"string"},
        "date":{"type":"string"}},"required":["title","url"]}}},"required":["items"]});
    match llm::call(Role::Scout, roles.get(Role::Scout), &prompt, &schema, true) {
        Ok(a) => {
            out.usage.push(a.usage);
            a.value["items"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| {
                    let url = v["url"].as_str()?.to_owned();
                    (!seen(&url) && url.starts_with("http")).then(|| Item {
                        title: v["title"].as_str().unwrap_or_default().to_owned(),
                        snippet: v["snippet"].as_str().unwrap_or_default().to_owned(),
                        source: Source {
                            kind: if url.contains("youtube.com") || url.contains("youtu.be") {
                                "youtube".into()
                            } else if url.contains("reddit.com") {
                                "reddit".into()
                            } else {
                                "web".into()
                            },
                            name: v["site"].as_str().unwrap_or_default().to_owned(),
                        },
                        published: sources::parse_date(v["date"].as_str().unwrap_or_default()),
                        url,
                        ..Default::default()
                    })
                })
                .collect::<Vec<Item>>()
        }
        Err(e) => {
            out.errors.push(format!("web search: {e:#}"));
            vec![]
        }
    }
}

/// The scout scores items against the recipe: those that pass, best first.
fn score(recipe: &Recipe, roles: &Roles, feedback: &[Feedback], items: Vec<Item>, out: &mut RunOut) -> Vec<Item> {
    if items.is_empty() {
        return items;
    }
    let prompt = format!(
        "{}{}\nScore each item from 0 to 10 for this channel's reader: 10 = exactly what the channel is for, 0 = off topic \
         or in its skip list. Be strict: most items should score under 6.\n\nItems:\n{}",
        recipe.brief(),
        liked(feedback),
        list(&items)
    );
    let schema = json!({"type":"object","properties":{"scores":{"type":"array","items":{"type":"object","properties":{
        "i":{"type":"integer"},"score":{"type":"integer"}},"required":["i","score"]}}},"required":["scores"]});
    let a = match llm::call(Role::Scout, roles.get(Role::Scout), &prompt, &schema, false) {
        Ok(a) => a,
        Err(e) => {
            out.errors.push(format!("scoring: {e:#}"));
            return vec![];
        }
    };
    out.usage.push(a.usage);
    let mut scored: Vec<(i64, usize)> =
        a.value["scores"].as_array().into_iter().flatten().filter_map(|s| Some((s["score"].as_i64()?, s["i"].as_u64()? as usize))).filter(|(s, i)| *s >= PASS && *i < items.len()).collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    let mut taken = std::collections::HashSet::new();
    scored.into_iter().filter(|(_, i)| taken.insert(*i)).map(|(_, i)| items[i].clone()).collect()
}

fn stories_text(stories: &[Brief]) -> String {
    let mut s = String::new();
    for b in stories {
        s += &format!("({}) {} — {}\n", b.id, b.title, b.summary);
        for (d, t) in &b.recent {
            s += &format!("    {} {t}\n", iso_day(*d));
        }
    }
    s
}

fn entry_schema() -> Value {
    json!({"type":"object","properties":{"items":{"type":"array","items":{"type":"integer"}},"date":{"type":"string"},
        "title":{"type":"string"},"text":{"type":"string"}},"required":["items","date","title"]})
}

/// The writer reads what passed and writes: news, entries for the open stories, and new
/// stories when items tell an event that develops over time.
fn write(recipe: &Recipe, roles: &Roles, items: &[Item], stories: &[Brief], asked: bool, out: &mut RunOut) -> Vec<Card> {
    if items.is_empty() {
        return vec![];
    }
    let open = if stories.is_empty() { String::new() } else { format!("\nOpen stories (id in brackets, their newest entries):\n{}", stories_text(stories)) };
    let prompt = format!(
        "{}\nToday is {}. Write the feed for these items. Open a page when the snippet is not enough (for a YouTube video, \
         its page or transcript).\n\
         - An item that adds to an open story goes into `updates` as an entry of that story (its date: when it happened, \
         YYYY-MM-DD; a title; one or two sentences), not as news. Never repeat what the story already tells.\n\
         - Items marked OLD may only become entries of stories (an open one, or a new one), never news: they are \
         placed at their own date.\n\
         - Other items are news: a title (yours, clear, no clickbait), a summary of 2-3 sentences with the substance, and \
         \"why\": one short line telling the reader why this is for them, tied to the recipe. When two or more items tell \
         the same thing, make one news card listing them (and other good links you find). Never call something old new: \
         say when it happened when it is not this week. A news card may add a \"wiki\" list of terms a reader may not know \
         with their Wikipedia URL. Give \"image\" only when you saw a real picture URL for it.\n\
         - Make a new story (kind \"story\") only for an event that develops over time and has at least two dated \
         steps among the items; give its entries.\n\
         At most {} news cards.{}\n\nItems:\n{}",
        recipe.brief(),
        iso_day(super::now()),
        recipe.max_posts,
        open,
        list_for(recipe, items)
    );
    let link = json!({"type":"object","properties":{"title":{"type":"string"},"url":{"type":"string"}},"required":["title","url"]});
    let schema = json!({"type":"object","properties":{"cards":{"type":"array","items":{"type":"object","properties":{
        "kind":{"type":"string","enum":["news","story"]},"items":{"type":"array","items":{"type":"integer"}},
        "title":{"type":"string"},"summary":{"type":"string"},"why":{"type":"string"},"image":{"type":"string"},
        "links":{"type":"array","items":link},"wiki":{"type":"array","items":link},"entries":{"type":"array","items":entry_schema()}},
        "required":["kind","items","title","summary","why"]}},
        "updates":{"type":"array","items":{"type":"object","properties":{"story":{"type":"string"},
        "entries":{"type":"array","items":entry_schema()},"summary":{"type":"string"}},"required":["story","entries"]}}},
        "required":["cards"]});
    let a = match llm::call(Role::Writer, roles.get(Role::Writer), &prompt, &schema, true) {
        Ok(a) => a,
        Err(e) => {
            out.errors.push(format!("writing: {e:#}"));
            return vec![];
        }
    };
    out.usage.push(a.usage);
    let ids: Vec<&str> = stories.iter().map(|b| b.id.as_str()).collect();
    out.updates.extend(updates_from(&a.value, items, &ids));
    let (news, new_stories) = cards_from(&a.value, items, recipe, asked);
    out.stories.extend(new_stories);
    news
}

/// A writer's entries, filled from the items they name.
fn entries_from(v: &Value, items: &[Item]) -> Vec<Entry> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let its: Vec<&Item> = e["items"].as_array().into_iter().flatten().filter_map(|i| items.get(i.as_u64()? as usize)).collect();
            let title = e["title"].as_str().filter(|t| !t.is_empty())?.to_owned();
            // The item's own date wins over the writer's.
            let date = its.iter().map(|i| i.published).filter(|d| *d > 0).max().unwrap_or_else(|| sources::parse_date(e["date"].as_str().unwrap_or_default()));
            let links = its.iter().map(|i| Link { title: i.title.clone(), url: i.url.clone(), kind: i.source.kind.clone(), date: i.published }).collect();
            Some(story::entry_of(&title, e["text"].as_str().unwrap_or_default(), date, links))
        })
        .collect()
}

/// The writer's entries for open stories (only those it was given).
pub fn updates_from(v: &Value, items: &[Item], ids: &[&str]) -> Vec<Update> {
    v["updates"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|u| {
            let id = u["story"].as_str()?.trim_matches(|c| c == '(' || c == ')').to_owned();
            if !ids.contains(&id.as_str()) {
                return None;
            }
            let entries = entries_from(&u["entries"], items);
            let summary = u["summary"].as_str().filter(|s| !s.trim().is_empty()).map(str::to_owned);
            (!entries.is_empty()).then_some(Update { story: id, entries, summary })
        })
        .collect()
}

fn links(v: &Value) -> Vec<Link> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|l| {
            let url = l["url"].as_str()?.to_owned();
            url.starts_with("http").then(|| Link { title: l["title"].as_str().unwrap_or(&url).to_owned(), url, kind: String::new(), date: 0 })
        })
        .collect()
}

/// The writer's answer as news and new stories, filled from the items it names. News
/// made only of items too old for the channel is dropped (they stay in the archive).
pub fn cards_from(v: &Value, items: &[Item], recipe: &Recipe, asked: bool) -> (Vec<Card>, Vec<Card>) {
    let now = super::now();
    let mut cards = vec![];
    let mut stories = vec![];
    for c in v["cards"].as_array().into_iter().flatten() {
        let idx: Vec<&Item> = c["items"].as_array().into_iter().flatten().filter_map(|i| items.get(i.as_u64()? as usize)).collect();
        let Some(first) = idx.first() else { continue };
        if c["kind"].as_str() == Some("story") {
            let mut entries = entries_from(&c["entries"], items);
            if entries.is_empty() {
                entries = idx.iter().map(|i| story::entry_of(&i.title, &i.snippet, i.published, vec![Link { title: i.title.clone(), url: i.url.clone(), kind: i.source.kind.clone(), date: i.published }])).collect();
            }
            if entries.len() >= 2 {
                let title = c["title"].as_str().filter(|t| !t.is_empty()).unwrap_or(&first.title);
                let mut s = story::new_story(title, "event", c["summary"].as_str().unwrap_or_default(), &recipe.name, entries, now);
                s.why = c["why"].as_str().unwrap_or_default().to_owned();
                s.image = idx.iter().map(|i| i.image.clone()).find(|i| !i.is_empty()).unwrap_or_default();
                s.asked = asked;
                stories.push(s);
                continue;
            }
        }
        if cards.len() >= recipe.max_posts.max(1) as usize || idx.iter().all(|i| is_old(recipe, i, now)) {
            continue;
        }
        let several = idx.len() + c["links"].as_array().map_or(0, Vec::len) > 1;
        let mut ls: Vec<Link> = if several { idx.iter().map(|i| Link { title: i.title.clone(), url: i.url.clone(), kind: i.source.kind.clone(), date: i.published }).collect() } else { vec![] };
        for l in links(&c["links"]) {
            if !ls.iter().any(|x| x.url == l.url) && l.url != first.url {
                ls.push(l);
            }
        }
        let image = Some(first.image.clone()).filter(|i| !i.is_empty()).or_else(|| idx.iter().map(|i| i.image.clone()).find(|i| !i.is_empty())).or_else(|| c["image"].as_str().filter(|i| i.starts_with("http")).map(str::to_owned)).unwrap_or_default();
        let mut wiki = links(&c["wiki"]);
        wiki.retain(|w| w.url.contains("wikipedia.org"));
        let date = idx.iter().map(|i| i.published).max().unwrap_or(0);
        cards.push(Card {
            kind: Kind::Post,
            title: c["title"].as_str().filter(|t| !t.is_empty()).unwrap_or(&first.title).to_owned(),
            url: first.url.clone(),
            date,
            undated: date == 0,
            source: first.source.clone(),
            image,
            summary: c["summary"].as_str().unwrap_or_default().to_owned(),
            why: c["why"].as_str().unwrap_or_default().to_owned(),
            meta: first.meta.clone(),
            links: ls,
            wiki,
            asked,
            channel: recipe.name.clone(),
            ..Default::default()
        });
    }
    (cards, stories)
}

/// What was found and not used in a card: kept in the archive.
fn leftovers(items: &[Item], out: &RunOut) -> Vec<Archived> {
    let mut used: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for c in out.cards.iter().chain(&out.stories) {
        used.insert(c.url.as_str());
        used.extend(c.links.iter().map(|l| l.url.as_str()));
        for e in &c.entries {
            used.extend(e.links.iter().map(|l| l.url.as_str()));
        }
    }
    for u in &out.updates {
        for e in &u.entries {
            used.extend(e.links.iter().map(|l| l.url.as_str()));
        }
    }
    let now = super::now();
    items.iter().filter(|i| !used.contains(i.url.as_str())).map(|i| archived(i, now)).collect()
}

pub fn archived(i: &Item, now: i64) -> Archived {
    Archived { url: i.url.clone(), title: i.title.clone(), date: i.published, found: now, source: i.source.clone(), snippet: i.snippet.chars().take(200).collect() }
}

/// Pictures for cards whose sources gave none: the page's og:image.
fn add_images(cards: &mut [Card]) {
    for c in cards.iter_mut().filter(|c| c.image.is_empty()) {
        if let Some(i) = sources::page_image(&c.url) {
            c.image = i;
        }
    }
}

/// A scheduled run (or `run now`): new items from the sources, dated, scored, written
/// as news and story entries; the rest goes to the archive.
pub fn run(recipe: &Recipe, roles: &Roles, seen: &dyn Fn(&str) -> bool, feedback: &[Feedback], stories: &[Brief]) -> RunOut {
    let mut out = RunOut::default();
    let mut searches = vec![];
    let mut items = collect(recipe, seen, &mut out.errors, &mut searches);
    let mut web = web_search(recipe, roles, None, &searches, seen, &mut out);
    date_pages(&mut web);
    items.extend(web);
    out.found = items.len();
    out.seen = items.iter().map(|i| i.url.clone()).collect();
    let all = items.clone();
    let passed = score(recipe, roles, feedback, items, &mut out);
    let take: Vec<Item> = passed.into_iter().take(recipe.max_posts as usize * 2 + 4).collect();
    out.cards = write(recipe, roles, &take, stories, false, &mut out);
    add_images(&mut out.cards);
    out.archive = leftovers(&all, &out);
    out
}

/// "Find more on this": a web search on the topic, written as cards marked asked.
pub fn more(recipe: &Recipe, roles: &Roles, topic: &str, seen: &dyn Fn(&str) -> bool, stories: &[Brief]) -> RunOut {
    let mut out = RunOut::default();
    let mut items = web_search(recipe, roles, Some(topic), &[], seen, &mut out);
    date_pages(&mut items);
    out.found = items.len();
    out.seen = items.iter().map(|i| i.url.clone()).collect();
    let mut r = recipe.clone();
    r.max_posts = r.max_posts.min(3);
    out.cards = write(&r, roles, &items, stories, true, &mut out);
    add_images(&mut out.cards);
    out.archive = leftovers(&items, &out);
    out
}

/// What research gives back.
#[derive(Debug, Clone, Default)]
pub struct Researched {
    pub story: Option<Card>,
    /// Stories it found to overlap (their ids).
    pub overlaps: Vec<String>,
    pub usage: Vec<Usage>,
    pub error: Option<String>,
}

/// Research a question or a topic into a story (questions 7 and 12): the research model
/// searches and reads, and writes a dated timeline, a summary with considerations, and
/// the existing stories it overlaps. `known`: what the archive and the news already have
/// on it, offered as sources.
pub fn research(model: &str, question: &str, origin: &str, known: &[Archived], stories: &[Brief]) -> Researched {
    let mut out = Researched::default();
    let mut k = String::new();
    for (i, a) in known.iter().take(40).enumerate() {
        k += &format!("[{i}] {} — {}{}\n    {}\n", a.title, a.source.name, if a.date != 0 { format!(" · published {}", iso_day(a.date)) } else { String::new() }, a.url);
    }
    let prompt = format!(
        "Today is {}. Research this {} for a reader who wants the whole picture: {question}\n\
         Search the web and read the pages. Write a story: a clear title, a summary (what it is, where it stands now, then \
         a short paragraph of considerations: what is uncertain, the other side, what to watch), and a timeline of dated \
         entries (YYYY-MM-DD, when it happened, oldest first, 4 to 20 entries), each with a title, one or two sentences \
         and the URLs of its sources with their published dates. Put \"why\" (one line: why it matters to the reader). \
         In `overlaps` give the ids of existing stories that cover the same thing, if any.\n\
         Pages already found (use them if they fit):\n{k}\nExisting stories:\n{}",
        iso_day(super::now()),
        if origin == "topic" { "topic to follow" } else { "question" },
        stories_text(stories)
    );
    let link = json!({"type":"object","properties":{"title":{"type":"string"},"url":{"type":"string"},"date":{"type":"string"}},"required":["title","url"]});
    let schema = json!({"type":"object","properties":{"title":{"type":"string"},"summary":{"type":"string"},"why":{"type":"string"},
        "entries":{"type":"array","items":{"type":"object","properties":{"date":{"type":"string"},"title":{"type":"string"},
        "text":{"type":"string"},"links":{"type":"array","items":link}},"required":["date","title"]}},
        "overlaps":{"type":"array","items":{"type":"string"}}},"required":["title","summary","entries"]});
    let a = match llm::call(Role::Research, model, &prompt, &schema, true) {
        Ok(a) => a,
        Err(e) => {
            out.error = Some(format!("{e:#}"));
            return out;
        }
    };
    out.usage.push(a.usage);
    out.overlaps = a.value["overlaps"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(|s| s.trim_matches(|c| c == '(' || c == ')').to_owned())).filter(|id| stories.iter().any(|b| b.id == *id)).collect();
    out.story = story_from(&a.value, origin, super::now());
    out
}

/// A researched story from the model's answer.
pub fn story_from(v: &Value, origin: &str, now: i64) -> Option<Card> {
    let entries: Vec<Entry> = v["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let title = e["title"].as_str().filter(|t| !t.is_empty())?.to_owned();
            let links: Vec<Link> = e["links"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|l| {
                    let url = l["url"].as_str().filter(|u| u.starts_with("http"))?.to_owned();
                    Some(Link { title: l["title"].as_str().unwrap_or(&url).to_owned(), kind: view_kind(&url), date: sources::parse_date(l["date"].as_str().unwrap_or_default()), url })
                })
                .collect();
            Some(story::entry_of(&title, e["text"].as_str().unwrap_or_default(), sources::parse_date(e["date"].as_str().unwrap_or_default()), links))
        })
        .collect();
    let title = v["title"].as_str().filter(|t| !t.is_empty())?;
    if entries.is_empty() {
        return None;
    }
    let mut c = story::new_story(title, origin, v["summary"].as_str().unwrap_or_default(), "", entries, now);
    c.why = v["why"].as_str().unwrap_or_default().to_owned();
    Some(c)
}

fn view_kind(url: &str) -> String {
    if url.contains("youtube.com") || url.contains("youtu.be") {
        "youtube"
    } else if url.contains("reddit.com") {
        "reddit"
    } else if url.contains("wikipedia.org") {
        "wikipedia"
    } else if url.contains("github.com") {
        "github"
    } else {
        "web"
    }
    .into()
}

/// A followed topic or a question looked at again: what is new since its newest entry,
/// as entries (the research model, with web search).
pub fn refresh(model: &str, s: &Card, prompt: &str) -> (Option<Update>, Vec<Usage>, Option<String>) {
    let newest = s.entries.iter().map(|e| e.date).max().unwrap_or(0);
    let q = format!(
        "Today is {}. A story the reader follows: {}\nAbout: {prompt}\nIts newest entries:\n{}\nSearch the web for what \
         happened since {} and for earlier events the timeline misses. Give new entries (date YYYY-MM-DD when it \
         happened, title, one or two sentences, source URLs with their published dates), none that repeat the timeline. \
         Give `summary` only if where it stands changed.",
        iso_day(super::now()),
        s.title,
        s.entries.iter().rev().take(8).map(|e| format!("    {} {}", iso_day(e.date), e.title)).collect::<Vec<_>>().join("\n"),
        iso_day(newest)
    );
    let link = json!({"type":"object","properties":{"title":{"type":"string"},"url":{"type":"string"},"date":{"type":"string"}},"required":["title","url"]});
    let schema = json!({"type":"object","properties":{"summary":{"type":"string"},"entries":{"type":"array","items":{"type":"object",
        "properties":{"date":{"type":"string"},"title":{"type":"string"},"text":{"type":"string"},"links":{"type":"array","items":link}},
        "required":["date","title"]}}},"required":["entries"]});
    match llm::call(Role::Research, model, &q, &schema, true) {
        Ok(a) => {
            let c = story_from(&json!({"title": "x", "entries": a.value["entries"]}), "topic", super::now());
            let entries = c.map(|c| c.entries).unwrap_or_default();
            let summary = a.value["summary"].as_str().filter(|s| !s.trim().is_empty()).map(str::to_owned);
            (Some(Update { story: s.story.clone(), entries, summary }), vec![a.usage], None)
        }
        Err(e) => (None, vec![], Some(format!("{e:#}"))),
    }
}

/// A channel's week (or month) as a story: its news, its stories' entries and what the
/// archive kept, told as a timeline with a summary and considerations.
pub fn digest(recipe: &Recipe, roles: &Roles, period: &str, posted: &[Archived], archive: &[Archived]) -> (Option<Card>, Vec<Usage>, Option<String>) {
    if posted.is_empty() && archive.is_empty() {
        return (None, vec![], None);
    }
    let mut known: Vec<Archived> = posted.to_vec();
    known.extend(archive.iter().take(30).cloned());
    let mut k = String::new();
    for a in &known {
        k += &format!("- {}{} — {}\n  {}\n", if a.date != 0 { format!("{} ", iso_day(a.date)) } else { String::new() }, a.title, a.source.name, a.url);
    }
    let prompt = format!(
        "{}\nToday is {}. Write the channel's {period} as a story: a title (\"<channel> · <what the {period} was about>\"), a \
         summary (the main threads, then a short paragraph of considerations), and dated entries (YYYY-MM-DD, oldest \
         first, at most 15), each with a title, one or two sentences and its links. Use only these pages (the first \
         were posted as news, the others found but not posted):\n{k}",
        recipe.brief(),
        iso_day(super::now())
    );
    let link = json!({"type":"object","properties":{"title":{"type":"string"},"url":{"type":"string"},"date":{"type":"string"}},"required":["title","url"]});
    let schema = json!({"type":"object","properties":{"title":{"type":"string"},"summary":{"type":"string"},"entries":{"type":"array",
        "items":{"type":"object","properties":{"date":{"type":"string"},"title":{"type":"string"},"text":{"type":"string"},
        "links":{"type":"array","items":link}},"required":["date","title"]}}},"required":["title","summary","entries"]});
    match llm::call(Role::Writer, roles.get(Role::Writer), &prompt, &schema, false) {
        Ok(a) => {
            let mut c = story_from(&a.value, "digest", super::now());
            if let Some(c) = c.as_mut() {
                c.channel = recipe.name.clone();
            }
            (c, vec![a.usage], None)
        }
        Err(e) => (None, vec![], Some(format!("{e:#}"))),
    }
}

/// Lines to learn from reactions: at most two, more of or less of.
pub fn learn(recipe: &Recipe, roles: &Roles, feedback: &[Feedback], usage: &mut Vec<Usage>) -> Vec<Learned> {
    if feedback.len() < 3 {
        return vec![];
    }
    let prompt = format!(
        "{}{}\nFrom these reactions, write at most two short lines the channel should learn: what to show more of, or \
         less of. Only lines not already in the recipe. None if the reactions say nothing clear.",
        recipe.brief(),
        liked(feedback)
    );
    let schema = json!({"type":"object","properties":{"lines":{"type":"array","items":{"type":"object","properties":{
        "text":{"type":"string"},"more":{"type":"boolean"}},"required":["text","more"]}}},"required":["lines"]});
    let Ok(a) = llm::call(Role::Scout, roles.get(Role::Scout), &prompt, &schema, false) else { return vec![] };
    usage.push(a.usage);
    let ups = feedback.iter().filter(|f| f.emoji != "👎").count();
    let downs = feedback.len() - ups;
    a.value["lines"]
        .as_array()
        .into_iter()
        .flatten()
        .take(2)
        .filter_map(|l| {
            let plus = l["more"].as_bool()?;
            Some(Learned { text: l["text"].as_str()?.to_owned(), plus, at: super::now(), cause: if plus { format!("{ups} 👍") } else { format!("{downs} 👎") } })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writer_answer_becomes_cards() {
        let items = vec![
            Item { url: "https://a".into(), title: "A".into(), source: Source { kind: "hn".into(), name: "Hacker News".into() }, meta: "1 points".into(), ..Default::default() },
            Item { url: "https://b".into(), title: "B".into(), image: "https://b/i.png".into(), source: Source { kind: "rss".into(), name: "Blog".into() }, ..Default::default() },
        ];
        let v = json!({"cards":[
            {"kind":"post","items":[0],"title":"A, clearly","summary":"S","why":"W"},
            {"kind":"story","items":[0,1],"title":"T","summary":"S2","why":"W2","links":[{"title":"C","url":"https://c"}],
             "wiki":[{"title":"Glyph","url":"https://en.wikipedia.org/wiki/Glyph"},{"title":"x","url":"https://evil"}]},
            {"kind":"post","items":[9],"title":"none","summary":"","why":""}]});
        let r = Recipe { name: "Rust".into(), ..Default::default() };
        let (c, s) = cards_from(&v, &items, &r, false);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].kind, Kind::Post);
        assert_eq!(c[0].title, "A, clearly");
        assert_eq!(c[0].meta, "1 points");
        assert!(c[0].undated);
        // A story from two undated items: entries, a story id, the channel.
        assert_eq!(s.len(), 1);
        assert!(s[0].is_story());
        assert_eq!(s[0].entries.len(), 2);
        assert_eq!(s[0].image, "https://b/i.png");
        assert_eq!(s[0].channel, "Rust");
    }

    #[test]
    fn old_items_are_never_news() {
        let now = crate::feed::now();
        let items = vec![
            Item { url: "https://old".into(), title: "FSD in the Netherlands".into(), published: now - 180 * 86_400, ..Default::default() },
            Item { url: "https://new".into(), title: "FSD in Italy".into(), published: now - 86_400, ..Default::default() },
        ];
        let r = Recipe { name: "Cars".into(), ..Default::default() };
        assert_eq!(r.fresh_days, 7);
        let listed = list_for(&r, &items);
        assert!(listed.contains("OLD: only as an entry of a story"));
        let v = json!({"cards":[
            {"kind":"news","items":[0],"title":"Old as news","summary":"","why":""},
            {"kind":"news","items":[1],"title":"Italy","summary":"","why":""}],
            "updates":[{"story":"(s1)","entries":[{"items":[0],"date":"2020-01-01","title":"Netherlands approves"}]},
                       {"story":"nope","entries":[{"items":[1],"date":"","title":"x"}]}]});
        let (c, _) = cards_from(&v, &items, &r, false);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].title, "Italy");
        assert_eq!(c[0].date, now - 86_400);
        assert!(!c[0].undated);
        let u = updates_from(&v, &items, &["s1"]);
        assert_eq!(u.len(), 1);
        // The item's own date, not the writer's.
        assert_eq!(u[0].entries[0].date, now - 180 * 86_400);
        assert_eq!(u[0].entries[0].links[0].url, "https://old");
        // Leftovers go to the archive.
        let out = RunOut { cards: c, updates: u, ..Default::default() };
        assert!(leftovers(&items, &out).is_empty());
    }

    #[test]
    fn research_answer_becomes_a_story() {
        let v = json!({"title":"War in Ukraine","summary":"Where it stands.","why":"You asked.","entries":[
            {"date":"2022-02-24","title":"Invasion","links":[{"title":"BBC","url":"https://bbc.co.uk/x","date":"2022-02-24"}]},
            {"date":"2026-11-30","title":"Talks","text":"In Geneva."}]});
        let s = story_from(&v, "topic", 1_800_000_000).unwrap();
        assert!(s.is_story());
        assert_eq!(s.origin, "topic");
        assert_eq!(s.entries[0].title, "Invasion");
        assert_eq!(s.entries[0].links[0].date, sources::parse_date("2022-02-24"));
        assert_eq!(s.date, sources::parse_date("2026-11-30"));
    }
}
