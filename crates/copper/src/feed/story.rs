//! Stories that grow (discussion 2026-12-08-timeline, questions 4, 5, 7, 8): a story is a
//! dated timeline. New entries are placed at their own date; one dated before what the
//! story already told is a late find (◷), the others are new (★). Each update says what
//! it changed in `log` and goes out as a new version of the card.

use super::{day, Card, Entry, Kind, Link};

/// Entries a card carries at most (a Jami message stays small).
pub const MAX_ENTRIES: usize = 40;
/// A book keeps more: its first pages are not the oldest news.
pub const MAX_PAGES: usize = 60;

/// A new story id.
pub fn new_id() -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    std::time::SystemTime::now().hash(&mut h);
    std::process::id().hash(&mut h);
    format!("s{:012x}", h.finish() & 0xffff_ffff_ffff)
}

/// A new story card.
pub fn new_story(title: &str, origin: &str, summary: &str, channel: &str, entries: Vec<Entry>, now: i64) -> Card {
    let mut c = Card {
        kind: Kind::Story,
        story: new_id(),
        origin: origin.to_owned(),
        title: title.to_owned(),
        summary: summary.to_owned(),
        channel: channel.to_owned(),
        updated: now,
        source: super::Source { kind: "story".into(), name: String::new() },
        ..Default::default()
    };
    let mut entries = entries;
    for e in &mut entries {
        e.found = now;
        e.mark.clear();
    }
    entries.sort_by_key(|e| e.date);
    c.entries = entries;
    c.date = c.entries.iter().map(|e| e.date).max().unwrap_or(0);
    c.log = vec![format!("started with {} entries", c.entries.len())];
    trim(&mut c);
    c
}

fn same(a: &Entry, b: &Entry) -> bool {
    let urls = |e: &Entry| e.links.iter().map(|l| l.url.clone()).collect::<Vec<_>>();
    let (ua, ub) = (urls(a), urls(b));
    (!ua.is_empty() && ua.iter().any(|u| ub.contains(u))) || (a.title.trim().eq_ignore_ascii_case(b.title.trim()) && day(a.date) == day(b.date))
}

/// Add entries to a story: placed by date, marked ★ new or ◷ late, each named in the
/// log. Entries it already has (same link, or same title on the same day) are skipped;
/// `fix` entries are corrections (✎). Returns how many were added.
pub fn add(c: &mut Card, entries: Vec<Entry>, summary: Option<&str>, now: i64) -> usize {
    let newest = c.entries.iter().map(|e| e.date).filter(|d| *d != 0).max().unwrap_or(0);
    // Marks stay on their entries (a late find stays one); the log is this update's.
    let mut log = vec![];
    let mut n = 0;
    for mut e in entries {
        // A correction is new by its words: only the same title on the same day repeats it.
        let repeat = if e.mark == "fix" { c.entries.iter().any(|x| x.title.trim().eq_ignore_ascii_case(e.title.trim()) && day(x.date) == day(e.date)) } else { c.entries.iter().any(|x| same(x, &e)) };
        if repeat {
            continue;
        }
        e.found = now;
        if e.mark != "fix" {
            // A day's slack: the same day as the newest is not late.
            e.mark = if newest != 0 && e.date != 0 && e.date + 86_400 < newest { "late".into() } else { "new".into() };
        }
        log.push(match e.mark.as_str() {
            "late" => format!("◷ {} · {} (found late)", day(e.date), e.title),
            "fix" => format!("✎ {}", e.title),
            _ => format!("★ {} · {}", day(e.date), e.title),
        });
        c.entries.push(e);
        n += 1;
    }
    if n == 0 && summary.is_none() {
        return 0;
    }
    if let Some(s) = summary.filter(|s| !s.trim().is_empty()) {
        c.summary = s.to_owned();
    }
    c.entries.sort_by_key(|e| e.date);
    c.date = c.entries.iter().map(|e| e.date).max().unwrap_or(c.date);
    c.updated = now;
    c.log = log;
    trim(c);
    n
}

/// The newest [`MAX_ENTRIES`], texts cut.
fn trim(c: &mut Card) {
    let len = c.entries.len();
    let max = if c.book { MAX_PAGES } else { MAX_ENTRIES };
    if len > max {
        c.entries.drain(..len - max);
    }
    for e in &mut c.entries {
        if e.text.chars().count() > 400 {
            e.text = e.text.chars().take(399).collect::<String>() + "…";
        }
        e.links.truncate(4);
    }
}

/// Merge story `b` into `a` (user, question 6: merge compatible ones): `a` gets `b`'s
/// entries it lacks, marked as they would be when found now.
pub fn merge(a: &mut Card, b: &Card, now: i64) -> usize {
    let entries: Vec<Entry> = b.entries.iter().cloned().map(|mut e| {
        e.mark.clear();
        e
    }).collect();
    let n = add(a, entries, None, now);
    a.log.insert(0, format!("merged “{}”", b.title));
    n
}

fn words(s: &str) -> std::collections::HashSet<String> {
    const SMALL: [&str; 14] = ["the", "a", "an", "of", "in", "on", "and", "for", "to", "with", "its", "at", "by", "from"];
    s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 1 && !SMALL.contains(w)).map(str::to_owned).collect()
}

/// How alike two stories are, 0 to 1: their titles' and newest entries' words.
pub fn likeness(a: &Card, b: &Card) -> f32 {
    let text = |c: &Card| format!("{} {}", c.title, c.entries.iter().rev().take(5).map(|e| e.title.as_str()).collect::<Vec<_>>().join(" "));
    let (x, y) = (words(&text(a)), words(&text(b)));
    if x.is_empty() || y.is_empty() {
        return 0.;
    }
    x.intersection(&y).count() as f32 / x.union(&y).count() as f32
}

/// An entry from a link (a news card that joins a story).
pub fn entry_of(title: &str, text: &str, date: i64, links: Vec<Link>) -> Entry {
    Entry { date, title: title.to_owned(), text: text.to_owned(), links, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    const D: i64 = 86_400;

    #[test]
    fn events_before_1970_keep_their_day() {
        let d = crate::feed::sources::parse_date("1945-08-21");
        assert!(d < 0);
        assert_eq!(day(d), "Aug 21 1945");
        let mut s = new_story("Demon core", "event", "", "", vec![e("Second accident", crate::feed::sources::parse_date("1946-05-21"), "https://b")], 1);
        add(&mut s, vec![e("First accident", d, "https://a")], None, 2);
        assert_eq!(s.entries[0].title, "First accident");
        assert_eq!(s.entries[0].mark, "late");
    }

    fn e(title: &str, date: i64, url: &str) -> Entry {
        entry_of(title, "", date, vec![Link { title: title.into(), url: url.into(), ..Default::default() }])
    }

    #[test]
    fn a_late_find_goes_to_its_date() {
        // Italy in October, then the Netherlands in April found afterwards.
        let oct = 20_000 * D;
        let mut s = new_story("FSD in Europe", "event", "", "Cars", vec![e("Italy allows tests", oct, "https://it")], oct);
        assert_eq!(s.log, vec!["started with 1 entries".to_owned()]);
        let n = add(&mut s, vec![e("Netherlands approves FSD", oct - 180 * D, "https://nl"), e("Germany next", oct + 2 * D, "https://de")], None, oct + 3 * D);
        assert_eq!(n, 2);
        assert_eq!(s.entries.iter().map(|e| e.title.as_str()).collect::<Vec<_>>(), ["Netherlands approves FSD", "Italy allows tests", "Germany next"]);
        assert_eq!(s.entries[0].mark, "late");
        assert_eq!(s.entries[1].mark, "");
        assert_eq!(s.entries[2].mark, "new");
        assert!(s.log[0].starts_with("◷ ") && s.log[0].ends_with("(found late)"));
        assert!(s.log[1].starts_with("★ "));
        assert_eq!(s.date, oct + 2 * D);
        // The same link again adds nothing.
        assert_eq!(add(&mut s, vec![e("Germany, again", oct + 2 * D, "https://de")], None, oct + 4 * D), 0);
        // The marks are this update's: a correction alone.
        let mut fix = e("Italy: tests only on motorways", oct, "https://it2");
        fix.mark = "fix".into();
        assert_eq!(add(&mut s, vec![fix.clone()], None, oct + 5 * D), 1);
        assert_eq!(s.log, vec!["✎ Italy: tests only on motorways".to_owned()]);
        // Marks stay; the same correction again adds nothing.
        assert_eq!(s.entries.iter().filter(|e| e.mark == "late").count(), 1);
        assert_eq!(add(&mut s, vec![fix], None, oct + 6 * D), 0);
    }

    #[test]
    fn merging_and_likeness() {
        let t = 20_000 * D;
        let mut a = new_story("War in Ukraine", "topic", "", "", vec![e("Talks in Geneva", t, "https://a")], t);
        let b = new_story("Ukraine war talks", "question", "", "", vec![e("Talks in Geneva", t, "https://a"), e("Ceasefire proposal", t + D, "https://b")], t);
        assert!(likeness(&a, &b) > 0.3);
        let c = new_story("Rust 2027 edition", "event", "", "", vec![e("RFC merged", t, "https://r")], t);
        assert!(likeness(&a, &c) < 0.1);
        assert_eq!(merge(&mut a, &b, t + 2 * D), 1);
        assert_eq!(a.entries.len(), 2);
        assert_eq!(a.log[0], "merged “Ukraine war talks”");
    }

    #[test]
    fn a_story_card_stays_small() {
        let t = 20_000 * D;
        let many: Vec<Entry> = (0..60).map(|i| e(&format!("step {i}"), t + i * D, &format!("https://x/{i}"))).collect();
        let s = new_story("Long", "topic", "", "", many, t);
        assert_eq!(s.entries.len(), MAX_ENTRIES);
        assert_eq!(s.entries.last().unwrap().title, "step 59");
        assert!(s.encode().len() < 20_000);
    }
}
