//! The Feed tab's timeline and stories (discussion 2026-12-08-timeline): Now with day
//! separators, Catch up (one card at a time: ← not for me, → dive in), the Stories list,
//! and a story on the right: what changed since you read it, its summary, its dated
//! timeline (★ new in amber, ◷ found late in blue, ✎ corrections), who follows it, and
//! its room (comments with @copper and ready questions).

use super::*;
use crate::feed::view::Item;
use crate::feed::{day, origin_name, Entry};

/// How an entry shows: a late find and a correction for good, a new entry while the
/// reader has not seen it (`fresh`).
pub(super) fn shown_mark(mark: &str, fresh: bool) -> &str {
    match mark {
        "late" | "fix" => mark,
        "new" if fresh => "new",
        _ => "",
    }
}

/// The colour of a timeline mark.
pub(super) fn mark_color(t: &Theme, mark: &str) -> Hsla {
    match mark {
        "new" => t.yellow,
        "late" => t.cyan,
        "fix" => t.magenta,
        _ => t.muted,
    }
}

pub(super) fn mark_glyph(mark: &str) -> &'static str {
    match mark {
        "new" => "★",
        "late" => "◷",
        "fix" => "✎",
        _ => "·",
    }
}

/// A log line's colour, from its first sign.
fn log_color(t: &Theme, line: &str) -> Hsla {
    match line.chars().next() {
        Some('★') => t.yellow,
        Some('◷') => t.cyan,
        Some('✎') => t.magenta,
        _ => t.muted,
    }
}

/// "Today", "Yesterday", "Mon 7 Dec": a day separator in Now.
fn day_label(ts: i64) -> (i64, String) {
    let (_, d, label) = local_time(ts);
    let (_, today, _) = local_time(copper_desk::signal::now() as i64);
    let text = match today - d {
        0 => "Today".to_owned(),
        1 => "Yesterday".to_owned(),
        _ => label.rsplit_once(' ').map(|(a, _)| a.to_owned()).unwrap_or(label),
    };
    (d, text)
}

/// Questions ready to ask on a story (question 11).
pub const ASKS: [(&str, &str); 4] = [
    ("expand", "expand: tell me more about the latest entry, with sources"),
    ("what came before?", "what came before? Add the earlier events this timeline misses"),
    ("other side", "what does the other side say? Sources from them"),
    ("correct this", "check the timeline against the sources and correct what is wrong"),
];

impl Copper {
    /// Now: the timeline, newest first, a separator for each day.
    pub(super) fn feed_now(&self, t: &Theme, items: &[Item], side: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = vec![];
        let mut last = None;
        let thread = self.feed_ui.thread.clone();
        for it in items {
            let (d, label) = day_label(it.ts);
            if last != Some(d) {
                last = Some(d);
                out.push(div().flex().flex_none().items_center().gap(px(8.)).pt(px(if out.is_empty() { 0. } else { S2 })).text_size(px(t.size - 3.)).text_color(t.muted).child(sentence(&label)).child(div().flex_1().h(px(1.)).bg(t.hair)).into_any_element());
            }
            let sel = thread.as_ref().is_some_and(|(c, m)| *c == it.conv && (*m == it.msg || it.versions.contains(m)));
            out.push(if it.card.is_story() { self.story_card(t, it, sel, cx) } else { self.feed_card_as(t, it, false, side, sel, cx) });
        }
        out
    }

    /// A story in Now or Stories: what it is, what changed, its newest entries.
    pub(super) fn story_card(&self, t: &Theme, it: &Item, sel: bool, cx: &mut Context<Self>) -> AnyElement {
        let c = &it.card;
        let read = self.feed_ui.story_read(&c.story);
        let unread = c.updated.max(it.ts) > read;
        let mut meta = div().flex().flex_wrap().items_center().gap(px(6.)).text_size(px(t.size - 3.)).text_color(t.muted);
        meta = meta.child(div().flex_none().px(px(5.)).bg(t.green).text_color(t.bg).font_weight(FontWeight::BOLD).child(if c.book { "▤ Book".to_owned() } else { format!("◇ {}", origin_name(&c.origin)) }));
        if !c.channel.is_empty() {
            meta = meta.child(div().text_color(t.text).child(c.channel.clone()));
        }
        meta = meta.child(div().child(if c.book { format!("{} chapters · {} pieces", c.chapters.len(), c.entries.len()) } else { format!("{} events", c.entries.len()) }));
        meta = meta.child(div().child(format!("updated {}", super::stamp(it.ts))));
        if c.archived {
            meta = meta.child(div().text_color(t.yellow).child("archived"));
        } else if unread && read > 0 {
            meta = meta.child(div().text_color(t.yellow).child("updated since you read it"));
        } else if read == 0 {
            meta = meta.child(div().text_color(t.yellow).child("new"));
        }
        let id = c.story.clone();
        let mut body = div().flex().flex_col().flex_1().min_w(px(0.)).gap(px(5.)).child(meta).child(
            div().text_color(t.bright).font_weight(FontWeight::BOLD).text_size(px(t.size + 1.)).child(c.title.clone()),
        );
        // What this version changed.
        for l in c.log.iter().take(3) {
            body = body.child(div().text_size(px(t.size - 2.)).text_color(log_color(t, l)).truncate().child(l.clone()));
        }
        // The newest entries, as a mini timeline.
        let mut tl = div().flex().flex_col().gap(px(2.)).pl(px(S2)).border_l_2().border_color(t.hair);
        if c.book {
            for (i, n) in c.chapters.iter().enumerate().take(6) {
                let k = c.entries.iter().filter(|e| e.ch as usize == i + 1).count();
                tl = tl.child(div().text_size(px(t.size - 1.)).child(format!("{}  {n} · {}", i + 1, if k == 0 { "planned".to_owned() } else { k.to_string() })));
            }
        }
        for e in c.entries.iter().rev().take(if c.book { 0 } else { 3 }) {
            tl = tl.child(entry_line(t, e, e.found > read, true));
        }
        body = body.child(tl);
        let (cv, m) = (it.conv.clone(), it.msg.clone());
        let (cv2, m2) = (it.conv.clone(), it.msg.clone());
        let dive = it.clone();
        body = body.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.))
                .pt(px(2.))
                .text_size(px(t.size - 2.))
                .text_color(t.muted)
                .child(act(format!("dive-{}", it.msg), G_FORWARD, if it.comments > 0 { format!("dive in · {}", it.comments) } else { "dive in".into() }, sel, t).on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.feed_dive(&dive, window, cx)
                })))
                .child(act(format!("nfm-{}", it.msg), G_TIMES, "not for me".into(), false, t).on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.feed_not_for_me(&cv, &m, cx)
                })))
                .child(act(format!("like-{}", it.msg), G_THUMB_UP, String::new(), it.reactions.iter().any(|r| r.emoji == "👍" && crate::model::bare_uri(&r.author) == self.model.me), t).on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.feed_react(&cv2, &m2, "👍", cx)
                }))),
        );
        div()
            .id(SharedString::from(format!("story-{}", it.msg)))
            .flex()
            .flex_none()
            .gap(px(S3))
            .p(px(12.))
            .bg(t.bar)
            .border_1()
            .border_color(if sel { t.accent } else if unread { t.green } else { t.hair })
            .cursor_pointer()
            .child(body)
            .on_click(cx.listener(move |this, _, window, cx| this.feed_open_story(&id, window, cx)))
            .into_any_element()
    }

    /// Catch up: one card at a time (question 10, option B; the scroll has the same two
    /// actions on every card, option A).
    pub(super) fn feed_deck_view(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let deck = self.feed_deck();
        let mut col = div().flex().flex_col().flex_1().items_center().gap(px(S3)).p(px(S3));
        let Some(top) = deck.first().cloned() else {
            return col
                .justify_center()
                .child(div().text_color(t.bright).font_weight(FontWeight::BOLD).child("All caught up"))
                .child(div().text_color(t.muted).text_size(px(t.size - 2.)).child("Every card has your 👍, 👎 or a comment. Back to Now for the whole timeline."))
                .child(primary("deck-done", Mark::None, "back to now", t).on_click(cx.listener(|this, _, _, cx| {
                    this.feed_ui.catchup = false;
                    cx.notify()
                })))
                .into_any_element();
        };
        col = col.child(div().text_size(px(t.size - 2.)).text_color(t.muted).child(format!("{} to catch up · ← not for me · → dive in · ↓ later", deck.len())));
        let card = if top.card.is_story() { self.story_card(t, &top, false, cx) } else { self.feed_card_as(t, &top, false, false, false, cx) };
        col = col.child(div().w_full().max_w(px(640.)).child(card));
        let (cv, m) = (top.conv.clone(), top.msg.clone());
        let dive = top.clone();
        let (cv2, m2) = (top.conv.clone(), top.msg.clone());
        col = col.child(
            div()
                .flex()
                .flex_wrap()
                .justify_center()
                .gap(px(S2))
                .child(button("deck-no", G_TIMES, "not for me", t, false).on_click(cx.listener(move |this, _, _, cx| this.feed_not_for_me(&cv, &m, cx))))
                .child(button("deck-later", Mark::None, "later", t, false).on_click(cx.listener(move |this, _, _, cx| this.feed_react(&cv2, &m2, "👀", cx))))
                .child(primary("deck-dive", G_FORWARD, "dive in", t).on_click(cx.listener(move |this, _, window, cx| this.feed_dive(&dive, window, cx)))),
        );
        col.into_any_element()
    }

    /// Keys in Catch up. Returns whether one was used.
    pub fn feed_keypress(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(top) = self.feed_deck().into_iter().next() else { return false };
        match key {
            "left" => self.feed_not_for_me(&top.conv, &top.msg, cx),
            "right" => self.feed_dive(&top, window, cx),
            "down" => self.feed_react(&top.conv, &top.msg, "👀", cx),
            _ => return false,
        }
        true
    }

    /// Stories: every story, the newest change first.
    pub(super) fn feed_stories_list(&self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let stories = self.feed_stories();
        let mut out = vec![];
        if stories.is_empty() {
            out.push(
                div()
                    .text_color(t.muted)
                    .child("No stories yet. One starts when news develops; ask for research or follow a topic to start your own.")
                    .into_any_element(),
            );
        }
        let sel = self.feed_ui.story.clone();
        for (group, origins) in [("books", &["book"][..]), ("followed topics and research", &["topic", "question"][..]), ("stories", &["event"][..]), ("weeks", &["digest"][..])] {
            let v: Vec<&Item> = stories
                .iter()
                .filter(|s| if s.card.book { group == "books" } else { origins.contains(&s.card.origin.as_str()) || (origins.contains(&"event") && s.card.origin.is_empty()) })
                .collect();
            if v.is_empty() {
                continue;
            }
            out.push(div().pt(px(S1)).text_size(px(t.size - 3.)).text_color(t.muted).child(sentence(group)).into_any_element());
            for it in v {
                out.push(self.story_card(t, it, sel.as_deref() == Some(it.card.story.as_str()), cx));
            }
        }
        out
    }

    /// A story on the right: changes since read, summary, timeline, followers, actions,
    /// and its room.
    pub(super) fn story_panel(&mut self, t: &Theme, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let Some(it) = self.feed_story(id) else {
            return div().into_any_element();
        };
        let c = it.card.clone();
        let read = self.feed_ui.story_since;
        let own = self.feed.as_ref().is_some_and(|a| a.state.story(id).is_some());
        let every = self.feed.as_ref().and_then(|a| a.state.story(id)).map(|s| s.every.clone()).unwrap_or_default();
        let researching = self.feed.as_ref().is_some_and(|a| a.researching.contains(id));
        let mut p = div().id("story-panel").flex().flex_col().flex_1().min_h(px(0.)).overflow_y_scroll().gap(px(S2)).p(px(S3)).text_size(px(t.size - 1.));
        let h = |name: &str| div().pt(px(S2)).text_size(px(t.size - 3.)).text_color(t.muted).child(sentence(name));
        p = p.child(div().text_size(px(t.size - 3.)).text_color(t.green).child(format!("◇ {}{}", origin_name(&c.origin), if c.channel.is_empty() { String::new() } else { format!(" · {}", c.channel) })));
        p = p.child(div().text_color(t.bright).font_weight(FontWeight::BOLD).text_size(px(t.size + 2.)).child(c.title.clone()));
        p = p.child(div().text_size(px(t.size - 2.)).text_color(t.muted).child(c.when()));
        // What changed since you read it (question 8): this version's log, or the
        // entries found after your last read.
        let since: Vec<&Entry> = c.entries.iter().filter(|e| read > 0 && e.found > read).collect();
        let log: Vec<String> = if read == 0 || since.is_empty() {
            c.log.clone()
        } else {
            since.iter().map(|e| format!("{} {} · {}", mark_glyph(if e.mark.is_empty() { "new" } else { &e.mark }), day(e.date), e.title)).collect()
        };
        if !log.is_empty() {
            let counts = |g: char| log.iter().filter(|l| l.starts_with(g)).count();
            let mut b = div().flex().flex_col().gap(px(2.)).p(px(S2)).bg(t.raised).border_l_2().border_color(t.yellow);
            b = b.child(div().text_size(px(t.size - 2.)).text_color(t.bright).child(format!(
                "{} · ★ {} new · ◷ {} found late · ✎ {} corrected",
                if read > 0 && !since.is_empty() { "Since you read it" } else { "This update" },
                counts('★'),
                counts('◷'),
                counts('✎')
            )));
            for l in log.iter().take(8) {
                b = b.child(div().text_size(px(t.size - 2.)).text_color(log_color(t, l)).child(l.clone()));
            }
            p = p.child(b);
        }
        if !c.summary.is_empty() {
            for para in c.summary.split("\n\n") {
                p = p.child(div().text_color(t.text).child(para.trim().to_owned()));
            }
        }
        if !c.why.is_empty() {
            p = p.child(div().flex().gap(px(5.)).text_size(px(t.size - 2.)).text_color(t.magenta).child(div().flex_none().pt(px(2.)).child(G_SPARK.sized(11.))).child(div().flex_1().min_w(px(0.)).child(c.why.clone())));
        }
        p = p.children(self.book_proposal(t, &it, cx));
        p = p.child(h("timeline"));
        let mut tl = div().flex().flex_col().gap(px(S2)).pl(px(S2)).border_l_2().border_color(t.hair);
        for (i, e) in c.entries.iter().enumerate() {
            let fresh = if read == 0 { e.found >= c.updated } else { e.found > read };
            let mut row = div().flex().flex_col().gap(px(1.)).child(entry_line(t, e, fresh, false));
            if !e.text.is_empty() {
                row = row.child(div().pl(px(18.)).text_size(px(t.size - 2.)).text_color(t.text).child(e.text.clone()));
            }
            for (j, l) in e.links.iter().enumerate() {
                let u = l.url.clone();
                row = row.child(
                    div()
                        .id(SharedString::from(format!("sl-{i}-{j}")))
                        .pl(px(18.))
                        .flex()
                        .gap(px(6.))
                        .text_size(px(t.size - 3.))
                        .text_color(t.cyan)
                        .cursor_pointer()
                        .hover(|d| d.text_color(t.accent_text))
                        .child(div().flex_1().min_w(px(0.)).truncate().child(l.title.clone()))
                        .when(l.date != 0, |d| d.child(div().flex_none().text_color(t.muted).child(day(l.date))))
                        .on_click(cx.listener(move |this, _, _, cx| this.feed_open(&u, cx))),
                );
            }
            tl = tl.child(row);
        }
        p = p.child(tl);
        // Who follows it (question 13).
        let followers = self.story_followers(&it.conv);
        p = p.child(h("followed by")).child(div().text_size(px(t.size - 2.)).text_color(t.text).child(followers.join(", ")));
        // Its actions: ours only (another's @copper keeps theirs).
        if own {
            let mut acts = div().flex().flex_wrap().gap(px(6.)).pt(px(S1));
            let id2 = id.to_owned();
            let next = match every.as_str() {
                "week" => "month",
                "month" => "off",
                _ => "week",
            };
            acts = acts.child(
                button("st-follow", G_REFRESH, &match every.as_str() {
                    "week" => "looks again weekly".to_owned(),
                    "month" => "looks again monthly".to_owned(),
                    _ => "follow: look again weekly".to_owned(),
                }, t, every == "week" || every == "month")
                .tooltip(tip(t, "how often @copper looks for more on its own"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(a) = this.feed.as_mut() {
                        a.follow_story(&id2, next);
                    }
                    cx.notify()
                })),
            );
            let id3 = id.to_owned();
            acts = acts.child(button("st-now", G_SEARCH, if researching { "looking…" } else { "look now" }, t, researching).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(a) = this.feed.as_mut() {
                    a.refresh_story(&id3);
                }
                cx.notify()
            })));
            let (id4, arch) = (id.to_owned(), c.archived);
            acts = acts.child(button("st-archive", G_TRAY, if arch { "unarchive" } else { "archive" }, t, false).tooltip(tip(t, "an archived story stops updating")).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(a) = this.feed.as_mut() {
                    a.archive_story(&id4, !arch);
                }
                cx.notify()
            })));
            acts = acts.child(button("st-merge", Mark::None, "merge into…", t, self.feed_ui.merging).on_click(cx.listener(|this, _, _, cx| {
                this.feed_ui.merging = !this.feed_ui.merging;
                cx.notify()
            })));
            if c.chapters.is_empty() {
                let idb = id.to_owned();
                acts = acts.child(button("st-book", Mark::None, "make it a book", t, false).tooltip(tip(t, "chapters instead of dates; you can go back")).on_click(cx.listener(move |this, _, window, cx| this.book_set(&idb, true, window, cx))));
            }
            let id5 = id.to_owned();
            acts = acts.child(button("st-delete", G_TRASH, "delete", t, false).on_click(cx.listener(move |this, _, window, cx| {
                if let Some(a) = this.feed.as_mut() {
                    a.delete_story(&id5);
                }
                this.feed_open_story(&id5, window, cx);
            })));
            p = p.child(acts);
            if self.feed_ui.merging {
                let mut menu = div().flex().flex_wrap().gap(px(6.)).p(px(S2)).bg(t.raised).child(div().text_size(px(t.size - 2.)).text_color(t.muted).child("merge it into:"));
                let others: Vec<(String, String)> = self.feed.as_ref().map(|a| a.state.stories.iter().filter(|s| s.card.story != id && !s.card.archived).map(|s| (s.card.story.clone(), s.card.title.clone())).collect()).unwrap_or_default();
                for (oid, title) in others {
                    let from = id.to_owned();
                    menu = menu.child(button(SharedString::from(format!("mi-{oid}")), Mark::None, &title, t, false).on_click(cx.listener(move |this, _, window, cx| {
                        if let Some(a) = this.feed.as_mut() {
                            a.merge_stories(&from, &oid);
                        }
                        this.feed_ui.merging = false;
                        this.feed_open_story(&from, window, cx);
                    })));
                }
                p = p.child(menu);
            }
        }
        // The room: comments on any version, and the ready questions.
        p = p.child(h("dive in"));
        let mut ids = it.versions.clone();
        ids.push(it.msg.clone());
        for e in self.feed_replies(t, &it.conv, &ids, cx) {
            p = p.child(e);
        }
        if self.feed.as_ref().is_some_and(|a| a.thinking) {
            p = p.child(div().text_color(t.magenta).text_size(px(t.size - 2.)).child("@copper is thinking…"));
        }
        let mut chips = div().flex().flex_wrap().gap(px(6.));
        for (label, ask) in ASKS {
            chips = chips.child(button(SharedString::from(format!("ask-{label}")), Mark::None, label, t, false).on_click(cx.listener(move |this, _, _, cx| this.feed_ask_story(ask, cx))));
        }
        p = p.child(chips);
        self.feed_story_seen();
        let id6 = id.to_owned();
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(400.))
            .border_l_1()
            .border_color(t.hair)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(px(44.))
                    .pl(px(S3))
                    .pr(px(CLOSE_W))
                    .border_b_1()
                    .border_color(t.hair)
                    .child(div().flex_1().text_color(t.bright).font_weight(FontWeight::BOLD).child("Story"))
                    .child(button("story-close", Mark::None, "hide", t, false).on_click(cx.listener(move |this, _, window, cx| this.feed_open_story(&id6, window, cx)))),
            )
            .child(p)
            .child(div().flex_none().p(px(S2)).border_t_1().border_color(t.hair).child(self.input.clone()))
            .into_any_element()
    }
}

/// One timeline line: mark, day, title. `fresh`: found since the reader last read it.
fn entry_line(t: &Theme, e: &Entry, fresh: bool, small: bool) -> gpui::Div {
    let mark = shown_mark(&e.mark, fresh);
    let color = mark_color(t, mark);
    div()
        .flex()
        .gap(px(6.))
        .text_size(px(t.size - if small { 2. } else { 1. }))
        .child(div().flex_none().w(px(12.)).text_color(color).child(mark_glyph(mark)))
        .child(div().flex_none().text_color(if mark.is_empty() { t.muted } else { color }).child(day(e.date)))
        .child(div().flex_1().min_w(px(0.)).when(small, |d| d.truncate()).text_color(if mark == "late" { t.cyan } else { t.bright }).child(e.title.clone()))
}

/// A small action under a card: an icon and a word.
pub(super) fn act(id: String, icon: Icon, label: String, on: bool, t: &Theme) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(id))
        .flex()
        .items_center()
        .gap(px(4.))
        .cursor_pointer()
        .text_color(if on { t.accent_text } else { t.muted })
        .hover(|d| d.text_color(t.bright))
        .child(icon.sized(14.))
        .when(!label.is_empty(), |d| d.child(label))
}
