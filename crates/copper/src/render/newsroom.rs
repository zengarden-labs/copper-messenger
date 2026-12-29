//! The feed's newsroom (today's plan, the reader's interests, how the editor chooses, who
//! works there), the plan beside the feed, the first choice of topics, and books.

use super::*;
use crate::feed::editor::{Assignment, STARTERS};
use crate::feed::view::{Item, Write};
use crate::feed::{day, Role};

fn small(t: &Theme, s: impl Into<SharedString>) -> gpui::Div {
    div().text_size(px(t.size - 1.)).text_color(t.muted).child(s.into())
}

/// A part of the newsroom: its name and what is in it.
fn part(t: &Theme, name: &str) -> gpui::Div {
    div().flex().flex_col().gap(px(8.)).pt(px(S3)).child(title(t, name.to_owned(), 17.))
}

fn row(t: &Theme) -> gpui::Div {
    div().flex().items_center().gap(px(10.)).py(px(8.)).border_t_1().border_color(t.hair)
}

/// A model's name for people.
fn model_name(m: &str) -> String {
    match m.strip_prefix("local:") {
        Some(id) => id.to_owned(),
        None => format!("Claude · {m}"),
    }
}

impl Copper {
    /// Everything · Stories and books · Newsroom.
    pub(super) fn feed_tabs(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let ui = &self.feed_ui;
        let now = if ui.newsroom { 2 } else if ui.stories { 1 } else { 0 };
        let mut d = div().flex().flex_none().gap(px(4.));
        for (i, name) in ["Everything", "Stories and books", "Newsroom"].into_iter().enumerate() {
            d = d.child(choice(SharedString::from(format!("feed-view-{i}")), name, t, now == i).on_click(cx.listener(move |this, _, window, cx| this.feed_show(i, window, cx))));
        }
        d
    }

    /// The input of the newsroom's open field, with its buttons.
    fn field(&self, t: &Theme, save: &str, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(self.input.clone())
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(primary("news-save", G_CHECK, save, t).on_click(cx.listener(|this, _, window, cx| this.newsroom_submit(window, cx))))
                    .child(button("news-cancel", G_TIMES, "cancel", t, false).on_click(cx.listener(|this, _, window, cx| this.newsroom_write(None, window, cx)))),
            )
    }

    fn assignment_row(&self, t: &Theme, a: &Assignment, cx: &mut Context<Self>) -> gpui::Div {
        let (state, color) = match a.state.as_str() {
            "planned" => ("planned".to_owned(), t.muted),
            "searching" => ("searching…".to_owned(), t.green),
            "done" => (format!("✓ {}", a.result), t.green),
            "nothing" => (format!("nothing good found: {}", a.result), t.muted),
            "one source" => (format!("only one source: {}", a.result), t.yellow),
            "failed" => (format!("failed: {}", a.result), t.red),
            s => (s.to_owned(), t.muted),
        };
        let verb = match a.kind.as_str() {
            "write" => "Write",
            "explore" => "Explore",
            "watch" => "Watch",
            _ => "Find",
        };
        let place = self.feed.as_ref().and_then(|f| f.state.story(&a.story)).map(|s| format!(", for {}", s.card.title)).unwrap_or_default();
        let (id, id2) = (a.id.clone(), a.id.clone());
        row(t)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(div().child(format!("{verb}: {}{place}", a.what)))
                    .when(!a.why.is_empty(), |d| d.child(small(t, a.why.clone())))
                    .child(small(t, state).text_color(color)),
            )
            .when(a.state == "one source", |d| {
                d.child(button(SharedString::from(format!("as-show-{id}")), Mark::None, "show it", t, false).on_click(cx.listener(move |this, _, _, cx| {
                    this.feed.as_mut().map(|f| f.show_piece(&id));
                    cx.notify()
                })))
            })
            .when(a.state == "planned", |d| {
                d.child(button(SharedString::from(format!("as-no-{id2}")), G_TIMES, "", t, false).tooltip(tip(t, "do not")).on_click(cx.listener(move |this, _, _, cx| {
                    this.feed.as_mut().map(|f| f.cancel_assignment(&id2));
                    cx.notify()
                })))
            })
    }

    /// Beside the feed while no card is open: the editor's line and today's plan.
    pub(super) fn plan_panel(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.feed.as_ref()?;
        let p = &f.state.plan;
        if p.note.is_empty() && p.items.is_empty() {
            return None;
        }
        Some(
            div()
                .id("plan-panel")
                .flex()
                .flex_col()
                .flex_none()
                .w(px(300.))
                .gap(px(S2))
                .p(px(S3))
                .pt(px(52.))
                .border_l_1()
                .border_color(t.hair)
                .overflow_y_scroll()
                .child(title(t, if p.day == crate::feed::local_day(crate::feed::now()) { "From your editor, today" } else { "From your editor" }, 16.))
                .when(!p.note.is_empty(), |d| d.child(div().child(p.note.clone())))
                .children(p.items.iter().filter(|a| a.state != "cancelled").map(|a| self.assignment_row(t, a, cx)).collect::<Vec<_>>())
                .child(div().flex().child(button("plan-change", Mark::None, "change the plan", t, false).on_click(cx.listener(|this, _, window, cx| this.feed_show(2, window, cx)))))
                .into_any_element(),
        )
    }

    pub(super) fn newsroom_view(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let page = div().id("newsroom").flex().flex_col().flex_1().min_h(px(0.)).overflow_y_scroll().px(px(20.)).pb(px(24.));
        let Some(f) = self.feed.as_ref() else { return page };
        let s = &f.state;
        let writing = self.feed_ui.write.clone().filter(|_| self.mode == Mode::Newsroom);
        let today = s.plan.day == crate::feed::local_day(crate::feed::now());

        // Today's plan.
        let mut plan = part(t, "Today's plan");
        if f.planning {
            plan = plan.child(small(t, "The editor is making it…").text_color(t.green));
        } else if !today && s.plan.items.is_empty() {
            plan = plan.child(small(t, "Made each morning, after the first run."));
        }
        if !s.plan.note.is_empty() {
            plan = plan.child(div().child(s.plan.note.clone()));
        }
        for a in s.plan.items.iter().filter(|a| a.state != "cancelled") {
            plan = plan.child(self.assignment_row(t, a, cx));
        }
        plan = if writing == Some(Write::Send) {
            plan.child(self.field(t, "send", cx))
        } else {
            plan.child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(button("news-send", G_PLUS, "send a reporter after something", t, false).on_click(cx.listener(|this, _, window, cx| this.newsroom_write(Some(Write::Send), window, cx))))
                    .child(button("news-plan", G_REFRESH, if today { "plan again" } else { "plan now" }, t, f.planning).on_click(cx.listener(|this, _, _, cx| {
                        if let Some(f) = this.feed.as_mut() {
                            f.make_plan();
                        }
                        cx.notify()
                    }))),
            )
        };
        let mut a_day = div().flex().items_center().gap(px(6.)).child(small(t, "Assignments a day, on top of the news:"));
        for n in [0u32, 2, 4, 6] {
            a_day = a_day.child(choice(SharedString::from(format!("a-day-{n}")), &if n == 0 { "none".to_owned() } else { n.to_string() }, t, s.a_day() == n).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(f) = this.feed.as_mut() {
                    f.set_a_day(n);
                }
                cx.notify()
            })));
        }
        plan = plan.child(a_day);

        // Topics: ours and followed ones.
        let mut topics = part(t, "Your topics");
        let agents: Vec<(String, String)> = self.agents.iter().flat_map(|a| &a.state.agents).map(|a| (a.account.clone(), a.name.clone())).collect();
        for r in self.feed_channels() {
            let (c, c2) = (r.conv.clone(), r.conv.clone());
            let ch = s.channel(&r.conv);
            let by = ch.map(|c| c.reporter.clone()).unwrap_or_default();
            let mut line = row(t)
                .child(
                    div()
                        .id(SharedString::from(format!("topic-{}", r.conv)))
                        .flex_1()
                        .min_w(px(0.))
                        .cursor_pointer()
                        .child(div().text_color(t.bright).child(r.name.clone()))
                        .child(small(t, match ch {
                            Some(c) => format!("{}{}", if c.on { format!("runs at {}", c.recipe.times.join(" and ")) } else { "paused".into() }, if f.busy.contains(&r.conv) { " · running…" } else { "" }),
                            None => format!("by {}", r.by),
                        }))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.feed_show(0, window, cx);
                            this.feed_select(Some(c.clone()), cx);
                            this.feed_ui.recipe_open = true;
                        })),
                );
            if r.own && !agents.is_empty() {
                for (id, name) in std::iter::once((String::new(), "@copper".to_owned())).chain(agents.iter().cloned()) {
                    let conv = r.conv.clone();
                    line = line.child(choice(SharedString::from(format!("by-{}-{id}", r.conv)), &name, t, by == id).tooltip(tip(t, "who reads and writes this topic")).on_click(cx.listener(move |this, _, _, cx| this.set_reporter(&conv, &id, cx))));
                }
            }
            topics = topics.child(line.child(button(SharedString::from(format!("topic-on-{}", r.conv)), if r.on { G_PAUSE } else { G_PLAY }, if r.on { "pause" } else { "resume" }, t, false).on_click(cx.listener(move |this, _, _, cx| this.feed_toggle(&c2, cx)))));
        }
        topics = if writing == Some(Write::Topic) {
            topics.child(small(t, "A topic in your own words, and the stories you like in it:")).child(self.field(t, "follow it", cx))
        } else {
            topics.child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(button("news-topic", G_PLUS, "follow a topic", t, false).on_click(cx.listener(|this, _, window, cx| this.newsroom_write(Some(Write::Topic), window, cx))))
                    .child(button("news-topic-chat", G_COMMENT, "with @copper", t, false).tooltip(tip(t, "it finds the sources with you")).on_click(cx.listener(|this, _, window, cx| {
                        this.feed_show(0, window, cx);
                        this.copper_new_channel(window, cx)
                    }))),
            )
        };

        // Interests.
        let mut know = part(t, "What I know of you");
        for (kind, name) in [("told", "You keep"), ("noticed", "I noticed"), ("trying", "I am trying")] {
            let v: Vec<_> = s.interests.iter().filter(|i| i.kind == kind).collect();
            if v.is_empty() {
                continue;
            }
            know = know.child(small(t, name));
            for i in v {
                let (a, b) = (i.text.clone(), i.text.clone());
                know = know.child(
                    row(t)
                        .child(div().flex_1().min_w(px(0.)).child(div().child(i.text.clone())).when(!i.why.is_empty(), |d| d.child(small(t, i.why.clone()))))
                        .when(kind != "told", |d| {
                            d.child(button(SharedString::from(format!("int-keep-{a}")), G_CHECK, "keep", t, false).on_click(cx.listener(move |this, _, _, cx| {
                                this.feed.as_mut().map(|f| f.keep_interest(&a));
                                cx.notify()
                            })))
                        })
                        .child(button(SharedString::from(format!("int-no-{b}")), G_TIMES, "not me", t, false).on_click(cx.listener(move |this, _, _, cx| {
                            this.feed.as_mut().map(|f| f.forget_interest(&b));
                            cx.notify()
                        }))),
                );
            }
        }
        if s.interests.is_empty() {
            know = know.child(small(t, "Nothing yet beyond your topics: 👍, not for me and your comments teach me."));
        }

        // How it chooses.
        let mut how = part(t, "How I choose").child(small(t, "Your wishes"));
        how = if writing == Some(Write::Wishes) {
            how.child(self.field(t, "save", cx))
        } else {
            how.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(div().flex_1().min_w(px(0.)).child(if s.wishes.is_empty() { "None yet. For example: facts first, no celebrity news, I like the story behind an object.".to_owned() } else { s.wishes.clone() }))
                    .child(button("news-wishes", G_PENCIL, "change", t, false).on_click(cx.listener(|this, _, window, cx| this.newsroom_write(Some(Write::Wishes), window, cx)))),
            )
        };
        let since = crate::feed::today_start();
        let mut left: Vec<&crate::feed::Archived> = s.archive.values().flatten().filter(|a| a.found >= since).collect();
        left.sort_by_key(|a| std::cmp::Reverse(a.found));
        if !left.is_empty() {
            how = how.child(small(t, format!("Left out today: {}", left.len())));
            for a in left.iter().take(6) {
                let (u, u2) = (a.url.clone(), a.url.clone());
                how = how.child(
                    row(t)
                        .child(
                            div()
                                .id(SharedString::from(format!("left-{u}")))
                                .flex_1()
                                .min_w(px(0.))
                                .cursor_pointer()
                                .child(div().truncate().child(a.title.clone()))
                                .child(small(t, if a.date != 0 { format!("{} · {}", a.source.name, day(a.date)) } else { a.source.name.clone() }))
                                .on_click(cx.listener(move |this, _, _, cx| this.feed_open(&u, cx))),
                        )
                        .child(button(SharedString::from(format!("left-show-{u2}")), Mark::None, "show it", t, false).on_click(cx.listener(move |this, _, _, cx| {
                            this.feed.as_mut().map(|f| f.show_left_out(&u2));
                            cx.notify()
                        }))),
                );
            }
        }

        // Who works here.
        let today_use = crate::feed::usage_since(&f.owner, since);
        let mut who = part(t, "Who works here").child(small(t, "@copper edits, and does every job you give to nobody else. Its work, and the model for each:"));
        for (role, name) in [(Role::Writer, "Editor and writer"), (Role::Scout, "Reads and sorts what arrives"), (Role::Research, "Reporters' research"), (Role::Chat, "Answers you")] {
            let cur = s.roles.get(role).to_owned();
            let (n, _, _, cost) = crate::feed::totals(today_use.iter().filter(|u| u.role == role.name() && !u.channel.starts_with("agent:")));
            let mut models: Vec<String> = crate::feed::MODELS.iter().map(|m| m.to_string()).collect();
            // Research needs the web, which a local model cannot read.
            if role != Role::Research {
                models.extend(self.agent_ui.providers.iter().filter(|p| p.is_local()).map(|p| format!("local:{}", p.id)));
            }
            let mut picks = div().flex().flex_wrap().justify_end().gap(px(6.));
            for m in models {
                let on = cur == m;
                picks = picks.child(choice(SharedString::from(format!("who-{}-{m}", role.name())), &model_name(&m), t, on).on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(f) = this.feed.as_mut() {
                        f.set_model(role, &m);
                    }
                    cx.notify()
                })));
            }
            who = who.child(row(t).child(div().w(px(200.)).flex_none().child(div().child(name)).child(small(t, if n == 0 { "not used today".into() } else { format!("today {n} · ${cost:.2}") }))).child(div().flex_1().child(picks)));
        }
        page.child(div().w_full().max_w(px(860.)).flex().flex_col().gap(px(S2)).child(plan).child(topics).child(know).child(how).child(who))
    }

    /// The first time: what do you want to follow?
    pub(super) fn feed_start_view(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let think = self.agent_ui.providers.first();
        let writing = self.mode == Mode::Newsroom && self.feed_ui.write == Some(Write::First);
        let mut picks = div().flex().flex_wrap().gap(px(8.));
        for (i, (name, about, _)) in STARTERS.iter().enumerate() {
            picks = picks.child(choice(SharedString::from(format!("starter-{i}")), *name, t, self.feed_ui.picks.contains(*name)).tooltip(tip(t, *about)).on_click(cx.listener(move |this, _, _, cx| {
                if !this.feed_ui.picks.remove(*name) {
                    this.feed_ui.picks.insert(name.to_string());
                }
                cx.notify()
            })));
        }
        div()
            .id("feed-start")
            .flex()
            .flex_col()
            .flex_1()
            .items_center()
            .justify_center()
            .p(px(24.))
            .child(
                div()
                    .w_full()
                    .max_w(px(520.))
                    .flex()
                    .flex_col()
                    .gap(px(S3))
                    .child(title(t, "What do you want to follow?", 24.))
                    .child(picks)
                    .child(if writing {
                        div().flex().flex_col().gap(px(6.)).child(small(t, "Or in your own words")).child(self.input.clone())
                    } else {
                        div().flex().child(button("start-words", G_PENCIL, "in your own words", t, false).on_click(cx.listener(|this, _, window, cx| this.newsroom_write(Some(Write::First), window, cx))))
                    })
                    .child(match think {
                        Some(p) => small(t, format!("Your editor, @copper, works on this computer with {}.", p.name())),
                        None => small(t, "Your editor needs an AI provider: install Claude Code, or add a local server in Settings › Devices.").text_color(t.yellow),
                    })
                    .child(div().flex().child(primary("feed-start-go", G_CHECK, "start my feed", t).on_click(cx.listener(|this, _, window, cx| this.feed_start(window, cx)))))
                    .child(small(t, "The first cards arrive in a few minutes. You can change everything later in the newsroom.")),
            )
            .into_any_element()
    }

    /// The editor asks before a story becomes a book.
    pub(super) fn book_proposal(&self, t: &Theme, it: &Item, cx: &mut Context<Self>) -> Option<gpui::Div> {
        let c = &it.card;
        let own = self.feed.as_ref().is_some_and(|f| f.state.story(&c.story).is_some());
        if c.book || c.chapters.is_empty() || !own {
            return None;
        }
        let (a, b) = (c.story.clone(), c.story.clone());
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .p(px(12.))
                .bg(t.raised)
                .child(div().font_weight(FontWeight::SEMIBOLD).text_color(t.bright).child("This story is becoming a book"))
                .child(small(t, format!("It has {} pieces, and dates do not help to read them. I would arrange them in chapters:", c.entries.len())))
                .children(c.chapters.iter().enumerate().map(|(i, n)| div().child(format!("{}  {n} · {}", i + 1, c.entries.iter().filter(|e| e.ch as usize == i + 1).count()))))
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(primary("book-yes", G_CHECK, "make it a book", t).on_click(cx.listener(move |this, _, window, cx| this.book_set(&a, true, window, cx))))
                        .child(button("book-no", Mark::None, "keep the timeline", t, false).on_click(cx.listener(move |this, _, window, cx| this.book_set(&b, false, window, cx)))),
                ),
        )
    }

    /// A book: contents on the left, the page in the middle.
    pub(super) fn book_view(&self, t: &Theme, it: &Item, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let c = &it.card;
        let own = self.feed.as_ref().is_some_and(|f| f.state.story(&c.story).is_some());
        let since = self.feed_ui.story_since;
        let pages = crate::feed::view::pages(c);
        let at = at.min(pages.len().saturating_sub(1));
        let mut toc = div().id("book-toc").flex().flex_col().flex_none().w(px(260.)).h_full().overflow_y_scroll().p(px(S3)).gap(px(2.)).bg(t.bar);
        toc = toc.child(title(t, c.title.clone(), 20.)).child(small(t, format!("{} pieces · edited by @copper", c.entries.len())));
        for (i, name) in c.chapters.iter().enumerate() {
            let mine: Vec<(usize, &crate::feed::Entry)> = pages.iter().copied().enumerate().filter(|(_, e)| e.ch as usize == i + 1).collect();
            toc = toc.child(div().pt(px(10.)).text_color(if mine.is_empty() { t.muted } else { t.bright }).font_weight(FontWeight::SEMIBOLD).child(format!("{}. {name}", i + 1)));
            if mine.is_empty() {
                toc = toc.child(small(t, "planned"));
            }
            for (n, e) in mine {
                let fresh = e.mark == "new" && since > 0 && e.found > since;
                let hover = t.raised;
                toc = toc.child(
                    div()
                        .id(SharedString::from(format!("page-{n}")))
                        .px(px(8.))
                        .py(px(4.))
                        .cursor_pointer()
                        .text_color(if n == at { t.accent_text } else { t.text })
                        .when(n == at, |d| d.bg(t.raised))
                        .hover(move |d| d.bg(hover))
                        .child(format!("{}{}", if fresh { "★ " } else { "" }, e.title))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.feed_ui.page = n;
                            cx.notify()
                        })),
                );
            }
        }
        if own {
            let (id, id2) = (c.story.clone(), c.story.clone());
            toc = if self.mode == Mode::Newsroom && self.feed_ui.write == Some(Write::Chapter(c.story.clone())) {
                toc.child(div().pt(px(10.)).child(self.field(t, "send a reporter", cx)))
            } else {
                toc.child(div().pt(px(10.)).flex().child(button("book-chapter", G_PLUS, "suggest a chapter", t, false).on_click(cx.listener(move |this, _, window, cx| this.newsroom_write(Some(Write::Chapter(id.clone())), window, cx)))))
            };
            toc = toc.child(div().flex().child(button("book-back", Mark::None, "read it as a timeline", t, false).on_click(cx.listener(move |this, _, window, cx| this.book_set(&id2, false, window, cx)))));
        }
        let mut page = div().id("book-page").flex().flex_col().flex_1().min_w(px(0.)).h_full().overflow_y_scroll().items_center().p(px(28.));
        if let Some(e) = pages.get(at) {
            let mut text = div().w_full().max_w(px(640.)).flex().flex_col().gap(px(12.)).text_size(px(t.size + 2.)).line_height(gpui::relative(1.6));
            let chapter = c.chapters.get((e.ch as usize).saturating_sub(1)).cloned().unwrap_or_default();
            text = text.child(small(t, format!("{} › {}. {chapter}", c.title, e.ch))).child(title(t, e.title.clone(), 26.));
            for p in e.text.split('\n').filter(|p| !p.trim().is_empty()) {
                text = text.child(div().child(p.to_owned()));
            }
            text = text.child(small(t, format!("{}{}", day(e.date), if e.found > 0 { format!(" · added {}", day(e.found)) } else { String::new() })));
            text = text.child(div().pt(px(8.)).font_weight(FontWeight::SEMIBOLD).child("Sources"));
            for (i, l) in e.links.iter().enumerate() {
                let u = l.url.clone();
                text = text.child(
                    div()
                        .id(SharedString::from(format!("book-src-{i}")))
                        .text_size(px(t.size))
                        .text_color(t.cyan)
                        .cursor_pointer()
                        .child(format!("{}  {}", i + 1, l.title))
                        .on_click(cx.listener(move |this, _, _, cx| this.feed_open(&u, cx))),
                );
            }
            let (id, name) = (c.story.clone(), e.title.clone());
            text = text.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .pt(px(12.))
                    .when(own && !e.mark.is_empty(), |d| {
                        d.child(button("page-undo", G_UNDO, "take this page out", t, false).on_click(cx.listener(move |this, _, _, cx| {
                            this.feed.as_mut().map(|f| f.remove_piece(&id, &name));
                            cx.notify()
                        })))
                    })
                    .child(div().flex_1())
                    .when_some(pages.get(at + 1), |d, n| {
                        d.child(button("page-next", G_FORWARD, &format!("Next: {}", n.title), t, false).on_click(cx.listener(move |this, _, _, cx| {
                            this.feed_ui.page = at + 1;
                            cx.notify()
                        })))
                    }),
            );
            page = page.child(text);
        }
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(px(44.))
                    .px(px(S3))
                    .border_b_1()
                    .border_color(t.hair)
                    .child(button("book-close", G_BACK, "stories and books", t, false).on_click(cx.listener(|this, _, window, cx| this.feed_show(1, window, cx)))),
            )
            .child(div().flex().flex_1().min_h(px(0.)).child(toc).child(page))
            .into_any_element()
    }
}
