//! The Feed tab (discussion 2026-12-03-feed): the channels on the left, their cards in the
//! middle, a card's comments or a channel's recipe on the right. Also the cards inside a
//! chat, and the board on top of the @copper chat.

use super::*;
use crate::feed::view::Item;
use crate::feed::{Card, Kind, Recipe};

/// A source as a coloured tag: what it is at a glance.
fn source_tag(t: &Theme, kind: &str) -> (&'static str, Hsla) {
    match kind {
        "youtube" => ("▶ YouTube", t.red),
        "reddit" => ("● Reddit", t.yellow),
        "hn" => ("Y Hacker News", t.accent),
        "github" => ("◆ GitHub", t.text),
        "rss" | "blog" => ("✎ Blog", t.cyan),
        "wikipedia" => ("W Wikipedia", t.text),
        "story" => ("◇ Story", t.green),
        _ => ("◎ Web", t.magenta),
    }
}

fn tag(t: &Theme, kind: &str) -> gpui::Div {
    let (label, color) = source_tag(t, kind);
    div().flex_none().px(px(5.)).bg(color).text_color(t.bg).text_size(px(t.size - 3.)).font_weight(FontWeight::BOLD).child(label)
}

impl Copper {
    /// The Feed tab's list: all channels, ours, the ones we follow.
    pub(super) fn feed_list(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let rows = self.feed_channels();
        let sel = self.feed_ui.channel.clone();
        let all_unread: u32 = rows.iter().filter(|r| r.on).map(|r| r.unread).sum();
        let mut list = div().id("feed-list").flex().flex_col().flex_1().overflow_y_scroll().pb(px(S2));
        let row = |id: String, on_sel: bool| {
            div()
                .id(SharedString::from(id))
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(S3))
                .h(px(34.))
                .cursor_pointer()
                .when(on_sel, |d| d.bg(t.raised))
                .hover(|d| d.bg(t.raised))
        };
        list = list.child(
            row("feed-all".into(), sel.is_none())
                .text_color(if sel.is_none() { t.accent_text } else { t.bright })
                .child(G_FEED)
                .child(div().flex_1().child("All channels"))
                .when(all_unread > 0, |d| d.child(badge(t, all_unread.min(99).to_string())))
                .on_click(cx.listener(|this, _, _, cx| this.feed_select(None, cx))),
        );
        let section = |name: &'static str| div().px(px(S3)).pt(px(S3)).pb(px(S1)).text_size(px(t.size - 3.)).text_color(t.muted).child(sentence(name));
        for (own, name) in [(true, "my channels"), (false, "following")] {
            let group: Vec<_> = rows.iter().filter(|r| r.own == own).cloned().collect();
            if group.is_empty() {
                continue;
            }
            list = list.child(section(name));
            for r in group {
                let on_sel = sel.as_deref() == Some(r.conv.as_str());
                let (c1, c2) = (r.conv.clone(), r.conv.clone());
                let busy = self.feed.as_ref().is_some_and(|a| a.busy.contains(&r.conv));
                list = list.child(
                    row(format!("feed-ch-{}", r.conv), on_sel)
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .truncate()
                                .text_color(if on_sel { t.accent_text } else if r.on { t.bright } else { t.muted })
                                .child(r.name.clone())
                                .when(!r.by.is_empty(), |d| d.child(div().text_size(px(t.size - 3.)).text_color(t.muted).child(r.by.clone()))),
                        )
                        .when(busy, |d| d.child(div().text_size(px(t.size - 3.)).text_color(t.magenta).child("running…")))
                        .when(r.unread > 0 && r.on, |d| d.child(badge(t, r.unread.min(99).to_string())))
                        .child(self.switch(t, format!("feed-on-{}", r.conv), r.on, cx).on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.feed_toggle(&c1, cx)
                        })))
                        .on_click(cx.listener(move |this, _, _, cx| this.feed_select(Some(c2.clone()), cx))),
                );
            }
        }
        if self.copper_ready() {
            list = list.child(div().flex().px(px(S3)).pt(px(S3)).child(button("feed-new", G_PLUS, "new channel", t, false).on_click(cx.listener(|this, _, window, cx| this.copper_new_channel(window, cx)))));
        }
        list.into_any_element()
    }

    /// A small on/off switch.
    fn switch(&self, t: &Theme, id: String, on: bool, _cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id(SharedString::from(id))
            .flex_none()
            .w(px(26.))
            .h(px(14.))
            .border_1()
            .border_color(if on { t.accent } else { t.hair })
            .bg(if on { t.accent_bg } else { t.raised })
            .relative()
            .cursor_pointer()
            .child(div().absolute().top(px(2.)).left(px(if on { 14. } else { 2. })).size(px(8.)).bg(if on { t.accent } else { t.muted }))
    }

    /// Open the @copper panel and ask for a new channel.
    pub fn copper_new_channel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.copper_panel("", window, cx);
        self.copper_say("new channel", "", cx);
    }

    /// The Feed tab's main part.
    pub(super) fn feed_view(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(agent) = self.feed.as_ref() else {
            return self.feed_setup(t, cx);
        };
        let ready = self.copper_ready();
        let error = agent.error.clone();
        let stories_view = self.feed_ui.stories;
        let items = self.feed_items();
        let channel = self.feed_ui.channel.clone();
        let rows = self.feed_channels();
        let title = channel.as_ref().and_then(|c| rows.iter().find(|r| r.conv == *c)).map(|r| r.name.clone()).unwrap_or_else(|| "All channels".into());
        let recipe = channel.as_ref().and_then(|c| self.feed_recipe(c));
        let own = channel.as_ref().is_some_and(|c| self.feed.as_ref().is_some_and(|a| a.state.channel(c).is_some()));
        let busy = channel.as_ref().is_some_and(|c| self.feed.as_ref().is_some_and(|a| a.busy.contains(c)));
        let side_panel = self.feed_ui.copper_open || self.feed_ui.thread.is_some() || self.feed_ui.story.is_some() || recipe.is_some() && self.feed_ui.recipe_open;

        // Now or Stories (question 9).
        let views = div()
            .flex()
            .flex_none()
            .child(button("feed-v-now", Mark::None, "now", t, !stories_view).on_click(cx.listener(|this, _, _, cx| {
                this.feed_ui.stories = false;
                cx.notify()
            })))
            .child(button("feed-v-stories", Mark::None, "stories", t, stories_view).on_click(cx.listener(|this, _, _, cx| {
                this.feed_ui.stories = true;
                this.feed_ui.catchup = false;
                cx.notify()
            })));
        let mut head = div().flex().flex_none().overflow_hidden().items_center().gap(px(8.)).h(px(44.)).pl(px(S3)).pr(px(if side_panel { S3 } else { CLOSE_W })).border_b_1().border_color(t.hair).child(div().text_color(t.bright).font_weight(FontWeight::BOLD).child(title)).child(views);
        let sub = match (&channel, &recipe) {
            _ if stories_view => format!("{} stories", self.feed_stories().len()),
            (Some(_), Some((r, own))) => format!("{} · runs at {}", if *own { "yours" } else { "followed" }, r.times.join(", ")),
            (None, _) => format!("{} posts", items.len()),
            _ => String::new(),
        };
        head = head.child(div().flex_1().min_w(px(0.)).truncate().text_size(px(t.size - 2.)).text_color(t.muted).child(sub));
        if let (Some(c), true) = (channel.clone(), own) {
            // A channel's header has many buttons: run and invite are icons (names in
            // tooltips), so edit channel and catch up stay clear of the window's ✕.
            let l = |s: &'static str| if side_panel || s != "running…" { "" } else { s };
            head = head.child(button("feed-run", G_REFRESH, if busy { l("running…") } else { l("run now") }, t, busy).tooltip(tip(t, "run now")).on_click(cx.listener(move |this, _, _, cx| this.feed_run(&c, cx))));
            head = head.child(button("feed-invite", G_USER_PLUS, l("invite"), t, self.feed_ui.inviting).tooltip(tip(t, "let a contact follow it")).on_click(cx.listener(|this, _, _, cx| {
                this.feed_ui.inviting = !this.feed_ui.inviting;
                cx.notify()
            })));
            let name = rows.iter().find(|r| Some(&r.conv) == channel.as_ref()).map(|r| r.name.clone()).unwrap_or_default();
            let _ = name;
        }
        // The recipe opens only from here (edit channel), never by picking a channel.
        if channel.is_some() && recipe.is_some() {
            let shown = self.feed_ui.recipe_open;
            head = head.child(button("feed-edit", G_PENCIL, if side_panel { "" } else { "edit channel" }, t, shown).tooltip(tip(t, if shown { "hide the recipe" } else { "the channel's recipe: edit it, or change it with @copper" })).on_click(cx.listener(|this, _, _, cx| {
                this.feed_ui.recipe_open = !this.feed_ui.recipe_open;
                cx.notify()
            })));
        }
        if ready && (!side_panel || self.feed_ui.copper_open) {
            head = head.child(button("feed-copper", G_COMMENT, if side_panel { "" } else { "@copper" }, t, self.feed_ui.copper_open).tooltip(tip(t, "talk to @copper about channels")).on_click(cx.listener(|this, _, window, cx| {
                if this.feed_ui.copper_open {
                    this.copper_panel_close(window, cx)
                } else {
                    this.copper_panel("", window, cx)
                }
            })));
        }
        if channel.is_none() && ready && !side_panel && !stories_view {
            head = head.child(button("feed-run-all", G_REFRESH, "run mine now", t, false).on_click(cx.listener(|this, _, _, cx| { this.copper_say("run all now", "", cx); })));
        }
        let l = |s: &'static str| if side_panel { "" } else { s };
        if !stories_view {
            head = head.child(button("feed-catchup", G_FORWARD, l("catch up"), t, self.feed_ui.catchup).tooltip(tip(t, "one card at a time: ← not for me, → dive in")).on_click(cx.listener(|this, _, _, cx| {
                this.feed_ui.catchup = !this.feed_ui.catchup;
                cx.notify()
            })));
        } else if ready {
            head = head.child(button("feed-research", G_SEARCH, l("ask for research"), t, false).tooltip(tip(t, "@copper researches a question into a story (its cost first)")).on_click(cx.listener(|this, _, window, cx| this.copper_panel("research: ", window, cx))));
            head = head.child(button("feed-follow", G_PLUS, l("follow a topic"), t, false).tooltip(tip(t, "a story @copper keeps up to date every week")).on_click(cx.listener(|this, _, window, cx| this.copper_panel("follow: ", window, cx))));
            head = head.child(button("feed-archived", G_TRAY, l("archived"), t, self.feed_ui.archived).tooltip(tip(t, "show archived stories")).on_click(cx.listener(|this, _, _, cx| {
                this.feed_ui.archived = !this.feed_ui.archived;
                cx.notify()
            })));
        }

        let mut chips = div().flex().flex_none().flex_wrap().gap(px(6.)).px(px(S3)).py(px(6.)).border_b_1().border_color(t.hair);
        chips = chips.child(button("chip-all", Mark::None, "all", t, channel.is_none() && !self.feed_ui.liked).on_click(cx.listener(|this, _, _, cx| {
            this.feed_ui.liked = false;
            this.feed_select(None, cx)
        })));
        for r in rows.iter().filter(|r| r.on).take(8) {
            let c = r.conv.clone();
            chips = chips.child(button(format!("chip-{}", r.conv), Mark::None, &r.name, t, channel.as_deref() == Some(r.conv.as_str())).on_click(cx.listener(move |this, _, _, cx| this.feed_select(Some(c.clone()), cx))));
        }
        chips = chips.child(button("chip-liked", G_THUMB_UP, "liked", t, self.feed_ui.liked).on_click(cx.listener(|this, _, _, cx| {
            this.feed_ui.liked = !this.feed_ui.liked;
            cx.notify()
        })));

        // "invite": the contacts to let follow it.
        let invite = (self.feed_ui.inviting && own).then(|| {
            let conv = channel.clone().unwrap_or_default();
            let members: Vec<String> = self.model.conversations.get(&conv).map(|c| c.peers.clone()).unwrap_or_default();
            let mut menu = div().flex().flex_none().flex_wrap().items_center().gap(px(6.)).px(px(S3)).py(px(6.)).bg(t.raised).child(div().text_size(px(t.size - 2.)).text_color(t.muted).child("let follow:"));
            for c in self.contact_list().into_iter().filter(|c| c.confirmed && !members.contains(&c.uri)).take(12) {
                let (cv, uri) = (conv.clone(), c.uri.clone());
                menu = menu.child(button(SharedString::from(format!("inv-{}", c.uri)), Mark::None, &self.model.name_of(&c.uri), t, false).on_click(cx.listener(move |this, _, _, cx| this.feed_invite(&cv, &uri, cx))));
            }
            menu
        });
        let mut list = div().id("feed-cards").flex().flex_col().flex_1().min_h(px(0.)).overflow_y_scroll().gap(px(S3)).p(px(S3));
        if let Some(e) = error {
            list = list.child(div().p(px(S2)).border_1().border_color(t.red).text_color(t.red).child(e));
        }
        if !ready {
            list = list.child(div().text_color(t.muted).child("@copper is being set up: its account starts, then its chat appears in Chats. A minute at most."));
        } else if items.is_empty() {
            let empty = if rows.is_empty() {
                "No channels yet. Tell @copper what you want to follow: a topic, subreddits, YouTube channels, blogs, GitHub projects."
            } else if busy || self.feed.as_ref().is_some_and(|a| !a.busy.is_empty()) {
                "Running: the first posts arrive in a minute or two."
            } else {
                "Nothing here yet: the channels post at their times, or press run now."
            };
            list = list.child(div().flex().flex_col().gap(px(S2)).child(div().text_color(t.muted).child(empty)).when(rows.is_empty(), |d| {
                d.child(div().flex().child(primary("feed-first", G_PLUS, "new channel with @copper", t).on_click(cx.listener(|this, _, window, cx| this.copper_new_channel(window, cx)))))
            }));
        }
        let thread = self.feed_ui.thread.clone();
        let side = side_panel;
        // Undo the last "not for me".
        if let Some((c, m)) = self.feed_ui.undo.clone() {
            let title = self.model.conversations.get(&c).and_then(|cv| cv.messages.iter().find(|x| x.id == m)).and_then(|x| self.feed_ui.card(&x.id, &x.text)).map(|c| c.title).unwrap_or_default();
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .p(px(S2))
                    .bg(t.raised)
                    .text_size(px(t.size - 2.))
                    .child(div().flex_1().min_w(px(0.)).truncate().text_color(t.text).child(format!("Put away (not for me): {title}")))
                    .child(button("feed-undo", G_UNDO, "undo", t, false).on_click(cx.listener(|this, _, _, cx| this.feed_undo(cx))))
                    .child(button("feed-undo-x", Mark::None, "ok", t, false).on_click(cx.listener(|this, _, _, cx| {
                        this.feed_ui.undo = None;
                        cx.notify()
                    }))),
            );
        }
        if stories_view {
            for e in self.feed_stories_list(t, cx) {
                list = list.child(e);
            }
        } else if self.feed_ui.catchup {
            list = list.child(self.feed_deck_view(t, cx));
        } else {
            let _ = &thread;
            for e in self.feed_now(t, &items, side, cx) {
                list = list.child(e);
            }
        }

        // The panel follows its newest message.
        if self.feed_ui.copper_open {
            let n = self.feed.as_ref().and_then(|a| self.model.conversations.get(&a.state.chat)).map_or(0, |c| c.messages.len());
            if n != self.feed_ui.copper_seen {
                self.feed_ui.copper_seen = n;
                self.copper_scroll.scroll_to_bottom();
            }
        }
        let right: Option<AnyElement> = if self.feed_ui.copper_open && ready {
            Some(self.copper_panel_view(t, cx))
        } else if let Some(id) = self.feed_ui.story.clone() {
            Some(self.story_panel(t, &id, cx))
        } else if let Some((c, m)) = thread {
            Some(self.feed_thread_panel(t, &c, &m, cx))
        } else if let (Some(c), Some((r, own)), false) = (channel.clone(), recipe, !self.feed_ui.recipe_open || self.recipe_form.is_some()) {
            Some(self.recipe_panel(t, &c, &r, own, cx))
        } else {
            None
        };
        div()
            .flex()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .child(match self.recipe_form.as_ref().filter(|f| Some(&f.channel) == channel.as_ref()) {
                Some(_) => self.recipe_form_view(t, cx),
                None => div().flex().flex_col().flex_1().min_w(px(0.)).min_h(px(0.)).child(head).children(invite).child(chips).child(list).into_any_element(),
            })
            .when_some(right, |d, r| d.child(r))
            .into_any_element()
    }

    /// No @copper yet: what it is, and the button.
    fn feed_setup(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let claude = crate::feed::llm::available();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .items_center()
            .justify_center()
            .gap(px(S3))
            .p(px(24.))
            .child(div().text_color(t.magenta).child(G_FEED.sized(40.)))
            .child(div().text_color(t.bright).font_weight(FontWeight::BOLD).text_size(px(t.size + 3.)).child("Your feed, run by @copper"))
            .child(div().max_w(px(520.)).text_color(t.text).child(
                "@copper is an agent on this computer. Tell it what to follow and it makes a channel: it looks through Hacker News, Reddit, YouTube, blogs and GitHub at the times you choose, and posts what is worth your time here. Your 👍, 👎 and comments teach it; write @copper in a comment to ask it something.",
            ))
            .child(div().max_w(px(520.)).text_size(px(t.size - 2.)).text_color(t.muted).child(
                "It gets a Jami account of its own on this computer (no username), so its chat and channels reach your phone too. It thinks with Claude Code, installed and signed in here: runs count against that account. It reads the web and writes only in its chat and channels.",
            ))
            .when(!claude, |d| d.child(div().text_color(t.yellow).child("Claude Code is not found on this computer (the claude command): @copper can be set up, but cannot think until it is.")))
            .child(primary("copper-setup", G_PLUS, "set up @copper", t).on_click(cx.listener(|this, _, _, cx| this.setup_copper(cx))))
            .into_any_element()
    }

    /// One card: in the feed (`compact` false), or inside a chat.
    pub(super) fn feed_card(&self, t: &Theme, it: &Item, compact: bool, sel: bool, cx: &mut Context<Self>) -> AnyElement {
        self.feed_card_as(t, it, compact, false, sel, cx)
    }

    /// `stacked`: the picture above the text (a narrow column, beside a side panel).
    pub(super) fn feed_card_as(&self, t: &Theme, it: &Item, compact: bool, stacked: bool, sel: bool, cx: &mut Context<Self>) -> AnyElement {
        let c = &it.card;
        let kind = if c.kind == Kind::Story { "story" } else { c.source.kind.as_str() };
        let image = self.feed_ui.image(&c.image);
        let (w, h) = if compact { (120., 68.) } else if stacked { (320., 150.) } else { (208., 117.) };
        let video = c.source.kind == "youtube";
        let picture = (!c.image.is_empty()).then(|| {
            let url = c.url.clone();
            let mut p = div().id(SharedString::from(format!("pic-{}", it.msg))).flex_none().h(px(h)).bg(t.raised).relative().overflow_hidden().cursor_pointer();
            p = if stacked { p.w_full() } else { p.w(px(w)) };
            p = match image.clone() {
                Some(path) => p.child(if stacked { gpui::img(path).w_full().h(px(h)).object_fit(ObjectFit::Cover) } else { gpui::img(path).w(px(w)).h(px(h)).object_fit(ObjectFit::Cover) }),
                None => p.child(div().size_full().flex().items_center().justify_center().text_color(t.muted).child(source_tag(t, kind).0)),
            };
            if video {
                p = p.child(div().absolute().top(px(h / 2. - 16.)).left(if stacked { gpui::relative(0.5) } else { px(w / 2. - 16.).into() }).size(px(32.)).rounded_full().bg(gpui::black().opacity(0.6)).flex().items_center().justify_center().text_color(gpui::white()).child(G_PLAY));
            }
            p.on_click(cx.listener(move |this, _, _, cx| this.feed_open(&url, cx)))
        });
        let mut meta = div().flex().flex_wrap().items_center().gap(px(6.)).text_size(px(t.size - 3.)).text_color(t.muted).child(tag(t, kind));
        if !c.source.name.is_empty() {
            meta = meta.child(div().child(c.source.name.clone()));
        }
        if !compact && !c.channel.is_empty() {
            meta = meta.child(div().text_color(t.text).child(c.channel.clone()));
        }
        // When it was published (its sources' dates), then when @copper found it.
        let happened = c.when();
        if !happened.is_empty() && !c.undated {
            meta = meta.child(div().text_color(t.bright).child(format!("published {happened}")));
        }
        meta = meta.child(div().child(format!("found {}", super::stamp(it.ts))));
        if c.undated {
            let (cv, m) = (it.conv.clone(), it.msg.clone());
            meta = meta.child(div().text_color(t.yellow).child("no date found")).child(
                div()
                    .id(SharedString::from(format!("old-{}", it.msg)))
                    .text_color(t.cyan)
                    .cursor_pointer()
                    .hover(|d| d.text_color(t.accent_text))
                    .child("mark as outdated")
                    .on_click(cx.listener(move |this, _, _, cx| this.feed_outdated(&cv, &m, cx))),
            );
        }
        if !c.meta.is_empty() {
            meta = meta.child(div().child(c.meta.clone()));
        }
        if c.asked {
            meta = meta.child(div().text_color(t.magenta).child("asked for"));
        }
        let url = c.url.clone();
        let mut body = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .gap(px(5.))
            .child(meta)
            .child(
                div()
                    .id(SharedString::from(format!("title-{}", it.msg)))
                    .text_color(t.bright)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(t.size + if compact { 0. } else { 1. }))
                    .cursor_pointer()
                    .hover(|d| d.text_color(t.accent_text))
                    .child(c.title.clone())
                    .on_click(cx.listener(move |this, _, _, cx| this.feed_open(&url, cx))),
            );
        if !c.summary.is_empty() {
            body = body.child(div().text_color(t.text).text_size(px(t.size - 1.)).child(c.summary.clone()));
        }
        if !c.why.is_empty() {
            body = body.child(div().flex().gap(px(5.)).text_size(px(t.size - 2.)).text_color(t.magenta).child(div().flex_none().pt(px(2.)).child(G_SPARK.sized(11.))).child(div().flex_1().min_w(px(0.)).child(c.why.clone())));
        }
        if !c.links.is_empty() && !compact {
            let mut ls = div().flex().flex_col().gap(px(3.)).pl(px(S2)).border_l_2().border_color(t.hair);
            for (i, l) in c.links.iter().enumerate().take(8) {
                let u = l.url.clone();
                ls = ls.child(
                    div()
                        .id(SharedString::from(format!("lnk-{}-{i}", it.msg)))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(t.size - 2.))
                        .cursor_pointer()
                        .hover(|d| d.text_color(t.accent_text))
                        .child(tag(t, if l.kind.is_empty() { "web" } else { &l.kind }))
                        .child(div().flex_1().min_w(px(0.)).truncate().child(l.title.clone()))
                        .on_click(cx.listener(move |this, _, _, cx| this.feed_open(&u, cx))),
                );
            }
            body = body.child(ls);
        }
        if !c.wiki.is_empty() && !compact {
            let mut w = div().flex().flex_wrap().items_center().gap(px(6.)).text_size(px(t.size - 2.)).child(tag(t, "wikipedia"));
            for (i, l) in c.wiki.iter().enumerate().take(8) {
                let u = l.url.clone();
                w = w.child(div().id(SharedString::from(format!("wiki-{}-{i}", it.msg))).text_color(t.cyan).cursor_pointer().hover(|d| d.text_color(t.accent_text)).child(l.title.clone()).on_click(cx.listener(move |this, _, _, cx| this.feed_open(&u, cx))));
            }
            body = body.child(w);
        }
        // 👍 👎, other emoji, comments, send to…, open.
        let me = self.model.me.clone();
        let count = |e: &str| it.reactions.iter().filter(|r| r.emoji == e).count();
        let mine = |e: &str| it.reactions.iter().any(|r| r.emoji == e && crate::model::bare_uri(&r.author) == me);
        let mut acts = div().flex().flex_wrap().items_center().gap(px(10.)).pt(px(2.)).text_size(px(t.size - 2.)).text_color(t.muted);
        for (e, icon) in [("👍", G_THUMB_UP), ("👎", G_THUMB_DOWN)] {
            let (cv, m) = (it.conv.clone(), it.msg.clone());
            let n = count(e);
            acts = acts.child(
                div()
                    .id(SharedString::from(format!("r-{e}-{}", it.msg)))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .cursor_pointer()
                    .text_color(if mine(e) { t.accent_text } else { t.muted })
                    .hover(|d| d.text_color(t.bright))
                    .child(icon.sized(14.))
                    .when(n > 0, |d| d.child(n.to_string()))
                    .on_click(cx.listener(move |this, _, _, cx| this.feed_react(&cv, &m, e, cx))),
            );
        }
        let mut others: Vec<(String, usize)> = vec![];
        for r in it.reactions.iter().filter(|r| r.emoji != "👍" && r.emoji != "👎") {
            match others.iter_mut().find(|(e, _)| *e == r.emoji) {
                Some(x) => x.1 += 1,
                None => others.push((r.emoji.clone(), 1)),
            }
        }
        for (e, n) in others {
            acts = acts.child(div().child(format!("{e} {n}")));
        }
        if !compact {
            // Swipe's two ways (question 10): not for me, dive in.
            let (cv, m) = (it.conv.clone(), it.msg.clone());
            acts = acts.child(super::stories::act(format!("nfm-{}", it.msg), G_TIMES, "not for me".into(), false, t).on_click(cx.listener(move |this, _, _, cx| this.feed_not_for_me(&cv, &m, cx))));
            let (cv, m) = (it.conv.clone(), it.msg.clone());
            acts = acts.child(
                div()
                    .id(SharedString::from(format!("cm-{}", it.msg)))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .cursor_pointer()
                    .text_color(if sel { t.accent_text } else { t.muted })
                    .hover(|d| d.text_color(t.bright))
                    .child(G_FORWARD.sized(14.))
                    .child(if it.comments > 0 { format!("dive in · {}", it.comments) } else { "dive in".into() })
                    .on_click(cx.listener(move |this, _, window, cx| this.feed_thread(&cv, &m, window, cx))),
            );
            let (cv, m) = (it.conv.clone(), it.msg.clone());
            acts = acts.child(
                div()
                    .id(SharedString::from(format!("st-{}", it.msg)))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .cursor_pointer()
                    .hover(|d| d.text_color(t.bright))
                    .child(G_SHARE.sized(14.))
                    .child("send to…")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let same = this.feed_ui.sending.as_ref().is_some_and(|(a, b)| *a == cv && *b == m);
                        this.feed_ui.sending = if same { None } else { Some((cv.clone(), m.clone())) };
                        cx.notify()
                    })),
            );
        }
        let u = c.url.clone();
        acts = acts.child(
            div()
                .id(SharedString::from(format!("op-{}", it.msg)))
                .flex()
                .items_center()
                .gap(px(4.))
                .cursor_pointer()
                .hover(|d| d.text_color(t.bright))
                .child(G_EXTERNAL.sized(14.))
                .child(if video { "watch" } else { "open" })
                .on_click(cx.listener(move |this, _, _, cx| this.feed_open(&u, cx))),
        );
        body = body.child(acts);
        // "send to…": the chats to send it to.
        if self.feed_ui.sending.as_ref().is_some_and(|(a, b)| *a == it.conv && *b == it.msg) {
            let mut menu = div().flex().flex_wrap().gap(px(6.)).p(px(S2)).bg(t.raised);
            for conv in self.listed().into_iter().filter(|c| !c.request && !self.is_copper_chat(&c.id)).take(10) {
                let (cv, m, target) = (it.conv.clone(), it.msg.clone(), conv.id.clone());
                menu = menu.child(button(SharedString::from(format!("to-{}-{}", it.msg, conv.id)), Mark::None, &conv.title, t, false).on_click(cx.listener(move |this, _, _, cx| this.feed_send_to(&cv, &m, &target, cx))));
            }
            body = body.child(menu);
        }
        // flex_none: in the scrolling list a card keeps its height (it shrank to fit and
        // was cut before).
        div()
            .flex()
            .flex_none()
            .when(stacked, |d| d.flex_col())
            .gap(px(S3))
            .p(px(if compact { 8. } else { 12. }))
            .bg(t.bar)
            .border_1()
            .border_color(if sel { t.accent } else { t.hair })
            .children(picture)
            .child(body)
            .into_any_element()
    }

    /// A card's comments, and the field to add one.
    pub(super) fn feed_thread_panel(&self, t: &Theme, conv: &str, msg: &str, cx: &mut Context<Self>) -> AnyElement {
        let mut list = div().id("thread").flex().flex_col().flex_1().min_h(px(0.)).overflow_y_scroll().gap(px(10.)).p(px(S3));
        let has = self.model.conversations.get(conv).is_some_and(|c| c.messages.iter().any(|m| m.reply_to.as_deref() == Some(msg)));
        if !has {
            let channel = self.model.conversations.get(conv).is_some_and(|c| c.is_channel());
            let live = self.feed.as_ref().is_some_and(|a| a.state.live == conv);
            list = list.child(div().text_color(t.muted).text_size(px(t.size - 2.)).child(if channel {
                "No comments yet. Write @copper to ask it why, to find more, or to show less of something."
            } else if live {
                "No comments yet. Ask @copper about it here: it answers in this thread."
            } else {
                "No comments yet: start the thread."
            }));
        }
        let thinking = self.feed.as_ref().is_some_and(|a| a.thinking);
        for b in self.feed_replies(t, conv, &[msg.to_owned()], cx) {
            list = list.child(b);
        }
        if thinking {
            list = list.child(div().text_color(t.magenta).text_size(px(t.size - 2.)).child("@copper is thinking…"));
        }
        let (c2, m2) = (conv.to_owned(), msg.to_owned());
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(340.))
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
                    .child(div().flex_1().text_color(t.bright).font_weight(FontWeight::BOLD).child("Comments"))
                    .child(button("thread-close", Mark::None, "hide", t, false).on_click(cx.listener(move |this, _, window, cx| this.feed_thread(&c2, &m2, window, cx)))),
            )
            .child(list)
            .child(div().flex_none().p(px(S2)).border_t_1().border_color(t.hair).child(self.input.clone()))
            .into_any_element()
    }

    /// The replies to any of `ids` in `conv`, oldest first: comments, @copper's answers,
    /// recipe changes with undo, cards.
    pub(super) fn feed_replies(&self, t: &Theme, conv: &str, ids: &[String], cx: &mut Context<Self>) -> Vec<AnyElement> {
        let agent = self.feed.as_ref().map(|a| a.state.agent_uri.clone()).unwrap_or_default();
        let replies: Vec<crate::model::Msg> = self.model.conversations.get(conv).map(|c| c.messages.iter().filter(|m| m.reply_to.as_ref().is_some_and(|r| ids.contains(r))).cloned().collect()).unwrap_or_default();
        let mut out = vec![];
        for m in replies {
            let bare = crate::model::bare_uri(&m.author).to_owned();
            let is_copper = !agent.is_empty() && bare == agent;
            let who = if is_copper { "@copper".to_owned() } else { self.model.name_of(&m.author) };
            let mut block = div().flex().flex_col().gap(px(2.)).text_size(px(t.size - 1.)).child(
                div().flex().gap(px(6.)).child(div().font_weight(FontWeight::BOLD).text_color(if is_copper { t.magenta } else { t.bright }).child(who)).child(div().text_size(px(t.size - 3.)).text_color(t.muted).child(when(m.ts))),
            );
            match self.feed_ui.card(&m.id, &m.text).filter(|_| m.kind == MsgKind::Card) {
                Some(card) if card.kind == Kind::Change => {
                    let mut box_ = div().flex().flex_col().gap(px(2.)).p(px(S2)).border_1().border_color(t.magenta).text_size(px(t.size - 2.));
                    box_ = box_.child(div().text_color(t.magenta).child(if card.summary == "undone" { "recipe: undone" } else { "recipe changed" }));
                    for p in &card.plus {
                        box_ = box_.child(div().text_color(t.green).child(format!("+ {p}")));
                    }
                    for p in &card.minus {
                        box_ = box_.child(div().text_color(t.red).child(format!("− {p}")));
                    }
                    let mid = m.id.clone();
                    let cv = conv.to_owned();
                    if card.summary != "undone" {
                        box_ = box_.child(div().flex().child(button(SharedString::from(format!("undo-{}", m.id)), G_UNDO, "undo", t, false).on_click(cx.listener(move |this, _, _, cx| {
                            if let Err(e) = copper_jami::send_message(&this.model.account, &cv, "undo", &mid) {
                                this.show_flash(format!("not sent: {e}"), cx);
                            }
                        }))));
                    }
                    block = block.child(box_);
                }
                Some(card) => {
                    let it = Item { conv: conv.to_owned(), msg: m.id.clone(), ts: m.ts, card, reactions: m.reactions.clone(), comments: 0, versions: vec![] };
                    block = block.child(self.feed_card(t, &it, true, false, cx));
                }
                None => {
                    // Links in an answer open in the browser.
                    for (i, line) in m.text.lines().enumerate() {
                        let url = line.split_whitespace().find(|w| w.starts_with("http")).map(str::to_owned);
                        let l = div().id(SharedString::from(format!("tl-{}-{i}", m.id))).text_color(if url.is_some() { t.cyan } else { t.text }).child(line.to_owned());
                        block = block.child(match url {
                            Some(u) => l.cursor_pointer().hover(|d| d.text_color(t.accent_text)).on_click(cx.listener(move |this, _, _, cx| this.feed_open(&u, cx))).into_any_element(),
                            None => l.into_any_element(),
                        });
                    }
                }
            }
            out.push(block.into_any_element());
        }
        out
    }

    /// A channel's recipe on the right of its page.
    fn recipe_panel(&self, t: &Theme, conv: &str, r: &Recipe, own: bool, cx: &mut Context<Self>) -> AnyElement {
        let h = |name: &'static str| div().pt(px(S2)).text_size(px(t.size - 3.)).text_color(t.muted).child(sentence(name));
        let mut p = div().id("recipe").flex().flex_col().flex_none().w(px(340.)).gap(px(4.)).p(px(S3)).pr(px(CLOSE_W)).border_l_1().border_color(t.hair).overflow_y_scroll().text_size(px(t.size - 1.));
        let c = conv.to_owned();
        let name = self.feed_channels().into_iter().find(|r| r.conv == conv).map(|r| r.name).unwrap_or_default();
        p = p.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(div().flex_1().text_color(t.bright).font_weight(FontWeight::BOLD).child("Recipe"))
                .when(own, |d| d.child(button("recipe-edit", G_PENCIL, "edit", t, false).tooltip(tip(t, "edit the recipe's fields")).on_click(cx.listener(move |this, _, window, cx| this.recipe_form_open(&c, window, cx)))))
                .child(button("recipe-copper", G_COMMENT, "", t, false).tooltip(tip(t, "change it with @copper")).on_click(cx.listener(move |this, _, window, cx| this.copper_panel(&format!("About “{name}”: "), window, cx))))
                .child(button("recipe-close", Mark::None, "hide", t, false).on_click(cx.listener(|this, _, _, cx| {
                    this.feed_ui.recipe_open = false;
                    cx.notify()
                }))),
        );
        if !r.prompt.is_empty() {
            p = p.child(h("about")).child(div().text_color(t.text).child(r.prompt.clone()));
        }
        if !r.looks_for.is_empty() {
            p = p.child(h("looks for"));
            for l in &r.looks_for {
                p = p.child(div().text_color(t.bright).child(format!("· {l}")));
            }
        }
        if !r.skips.is_empty() {
            p = p.child(h("skips"));
            for l in &r.skips {
                p = p.child(div().text_color(t.text).child(format!("· {l}")));
            }
        }
        p = p.child(h("sources"));
        for s in &r.sources {
            p = p.child(div().flex().items_center().gap(px(6.)).child(tag(t, &s.kind)).child(div().flex_1().min_w(px(0.)).truncate().text_color(t.text).child(if s.label.is_empty() { s.target.clone() } else { format!("{} · {}", s.label, s.target) })));
        }
        p = p.child(h("learned"));
        if r.learned.is_empty() {
            p = p.child(div().text_size(px(t.size - 2.)).text_color(t.muted).child("Nothing yet: 👍 and 👎 teach it after a few reactions."));
        }
        for (i, l) in r.learned.iter().enumerate() {
            let c = conv.to_owned();
            p = p.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(div().text_color(if l.plus { t.green } else { t.red }).child(if l.plus { "+" } else { "−" }))
                    .child(div().flex_1().min_w(px(0.)).text_color(t.text).child(l.text.clone()))
                    .child(div().text_size(px(t.size - 3.)).text_color(t.muted).child(l.cause.clone()))
                    .when(own, |d| d.child(button(SharedString::from(format!("unlearn-{i}")), G_TIMES, "", t, false).on_click(cx.listener(move |this, _, _, cx| this.feed_unlearn(&c, i, cx))))),
            );
        }
        p = p.child(h("schedule and limits")).child(div().text_color(t.text).child(format!(
            "runs at {} · at most {} posts a run{} · @copper answers {}",
            r.times.join(", "),
            r.max_posts,
            if r.include_old { " · old posts too" } else { "" },
            if r.callers == "members" { "everyone here" } else { "only you" }
        )));
        if own {
            let roles = self.feed.as_ref().map(|a| a.state.roles_for(conv)).unwrap_or_default();
            p = p.child(h("models")).child(div().text_color(t.text).child(format!("scout {} · writer {} · chat {}", roles.scout, roles.writer, roles.chat)));
            if let Some(a) = self.feed.as_ref() {
                let today = crate::feed::usage_since(&a.owner, crate::feed::today_start());
                let (n, i, o, cost) = crate::feed::totals(today.iter().filter(|u| u.channel == conv));
                p = p.child(h("today")).child(div().text_color(t.text).child(format!("{n} model calls · {}k in, {}k out · ≈ ${cost:.2}", i / 1000, o / 1000)));
            }
        }
        p.into_any_element()
    }

    /// A card inside a chat: drafts with their buttons, changes, posts sent to a chat.
    pub(super) fn chat_card(&self, t: &Theme, conv: &str, m: &crate::model::Msg, width: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let card: Card = self.feed_ui.card(&m.id, &m.text)?;
        let el = match card.kind {
            Kind::Draft => {
                let r = card.recipe.clone().unwrap_or_default();
                let row = |k: &str, v: String| div().flex().gap(px(8.)).child(div().flex_none().w(px(84.)).text_color(t.muted).child(k.to_owned())).child(div().flex_1().min_w(px(0.)).text_color(t.text).child(v));
                let sources = r.sources.iter().map(|s| format!("{} {}", s.kind, if s.label.is_empty() { &s.target } else { &s.label })).collect::<Vec<_>>().join(" · ");
                let copper = self.is_copper_chat(conv);
                let (m1, m2, m3) = (m.id.clone(), m.id.clone(), m.id.clone());
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .w(px(width))
                    .p(px(10.))
                    .bg(t.bar)
                    .border_1()
                    .border_color(t.magenta)
                    .text_size(px(t.size - 1.))
                    .when(!card.summary.is_empty(), |d| d.child(div().text_color(t.text).pb(px(4.)).child(card.summary.clone())))
                    .child(div().text_color(t.magenta).text_size(px(t.size - 3.)).child("DRAFT CHANNEL"))
                    .child(row("name", r.name.clone()))
                    .when(!r.looks_for.is_empty(), |d| d.child(row("looks for", r.looks_for.join("; "))))
                    .when(!r.skips.is_empty(), |d| d.child(row("skips", r.skips.join("; "))))
                    .child(row("sources", sources))
                    .child(row("when", format!("{} · at most {} posts a run", r.times.join(", "), r.max_posts)))
                    .when(copper, |d| {
                        d.child(
                            div()
                                .flex()
                                .gap(px(6.))
                                .pt(px(6.))
                                .child(primary(SharedString::from(format!("d-create-{}", m.id)), G_CHECK, "create", t).on_click(cx.listener(move |this, _, _, cx| { this.copper_say("create", &m1, cx); })))
                                .child(button(SharedString::from(format!("d-edit-{}", m.id)), G_PENCIL, "change it", t, false).on_click(cx.listener(move |this, _, window, cx| {
                                    this.feed_ui.copper_reply = Some(m2.clone());
                                    this.copper_panel("", window, cx)
                                })))
                                .child(button(SharedString::from(format!("d-try-{}", m.id)), G_REFRESH, "try once, don't post", t, false).on_click(cx.listener(move |this, _, _, cx| { this.copper_say("try", &m3, cx); }))),
                        )
                    })
                    .into_any_element()
            }
            Kind::Change | Kind::Recipe => {
                let mut b = div().flex().flex_col().gap(px(2.)).w(px(width)).p(px(8.)).border_1().border_color(t.magenta).text_size(px(t.size - 2.));
                b = b.child(div().text_color(t.magenta).child(match card.kind {
                    Kind::Recipe => format!("recipe of {}", card.channel),
                    _ => format!("{}: recipe changed", card.channel),
                }));
                for p in &card.plus {
                    b = b.child(div().text_color(t.green).child(format!("+ {p}")));
                }
                for p in &card.minus {
                    b = b.child(div().text_color(t.red).child(format!("− {p}")));
                }
                b.into_any_element()
            }
            Kind::Post | Kind::Story => {
                // In a chat a card has its comments: it works as a thread.
                let comments = self.model.conversations.get(conv).map_or(0, |c| c.messages.iter().filter(|x| x.reply_to.as_deref() == Some(m.id.as_str())).count());
                let sel = self.feed_ui.thread.as_ref().is_some_and(|(c, x)| c == conv && *x == m.id);
                let it = Item { conv: conv.to_owned(), msg: m.id.clone(), ts: m.ts, card, reactions: m.reactions.clone(), comments, versions: vec![] };
                div().w(px(width)).child(self.feed_card_as(t, &it, false, width < 520., sel, cx)).into_any_element()
            }
        };
        Some(el)
    }

    /// Settings › @copper.
    pub(super) fn settings_copper(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let mut page = div().flex().flex_col().gap(px(S2)).px(px(S2));
        let Some(a) = self.feed.as_ref() else {
            return page
                .child(div().text_color(t.text).child("@copper runs your feed's channels on this computer: tell it what to follow, it posts what it finds. It thinks with Claude Code, installed and signed in here."))
                .child(div().flex().child(primary("copper-setup-s", G_PLUS, "set up @copper", t).on_click(cx.listener(|this, _, _, cx| this.setup_copper(cx)))));
        };
        let claude = crate::feed::llm::available();
        page = page
            .child(div().text_color(t.text).child(if self.copper_ready() { "@copper is ready: its chat is pinned in Chats, its channels are in Feed." } else { "@copper is being set up…" }))
            .child(div().text_size(px(t.size - 2.)).text_color(if claude { t.muted } else { t.yellow }).child(if claude {
                "Claude Code is installed here: @copper uses the account it is signed in with (runs count against its limits). Calls run with web search and web fetch only, no other tools, no MCP servers, nothing of yours."
            } else {
                "Claude Code (the claude command) is not found: install it and sign in, then @copper can think."
            }))
            .child(Self::heading(t, "models by role"));
        for role in crate::feed::Role::ALL {
            let cur = a.state.roles.get(role).to_owned();
            let mut row = div().flex().items_center().gap(px(6.)).child(div().w(px(70.)).text_color(t.bright).child(role.name())).child(div().w(px(330.)).text_size(px(t.size - 2.)).text_color(t.muted).child(role.what()));
            for m in crate::feed::MODELS {
                row = row.child(button(SharedString::from(format!("model-{}-{m}", role.name())), Mark::None, m, t, cur == m).on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(a) = this.feed.as_mut() {
                        a.set_model(role, m);
                    }
                    cx.notify()
                })));
            }
            page = page.child(row);
        }
        page = page.child(Self::heading(t, "usage"));
        let week = crate::feed::usage_since(&a.owner, crate::feed::today_start() - 6 * 86_400);
        let today_start = crate::feed::today_start();
        let line = |label: String, f: &dyn Fn(&crate::feed::Usage) -> bool| {
            let (n, i, o, c) = crate::feed::totals(week.iter().filter(|u| u.at >= today_start && f(u)));
            let (wn, _, _, wc) = crate::feed::totals(week.iter().filter(|u| f(u)));
            div()
                .flex()
                .gap(px(8.))
                .text_size(px(t.size - 1.))
                .child(div().w(px(180.)).truncate().text_color(t.text).child(label))
                .child(div().w(px(250.)).whitespace_nowrap().text_color(t.muted).child(format!("today {n} · {}k/{}k tokens · ${c:.2}", i / 1000, o / 1000)))
                .child(div().whitespace_nowrap().text_color(t.muted).child(format!("7 days {wn} · ${wc:.2}")))
        };
        page = page.child(line("all".into(), &|_| true));
        for ch in &a.state.channels {
            let id = ch.id.clone();
            page = page.child(line(ch.recipe.name.clone(), &move |u| u.channel == id));
        }
        page = page.child(line("chat and comments".into(), &|u| u.channel == "chat"));
        for m in crate::feed::MODELS {
            page = page.child(line(format!("model {m}"), &move |u| u.model.contains(m)));
        }
        page.child(div().text_size(px(t.size - 2.)).text_color(t.muted).child("Costs are at list prices; on a Claude subscription they count against its limits instead."))
    }
}

impl Copper {
    /// The @copper panel on the right of the Feed tab: the channel chat, its buttons, the
    /// field to write in.
    fn copper_panel_view(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(a) = self.feed.as_ref() else { return div().into_any_element() };
        let thinking = a.thinking || !a.busy.is_empty();
        let model = a.state.roles.chat.clone();
        let agent = a.state.agent_uri.clone();
        let today = crate::feed::usage_since(&a.owner, crate::feed::today_start());
        let (calls, _, _, cost) = crate::feed::totals(&today);
        let conv = self.model.conversations.get(&a.state.chat).cloned();
        let mut list = div().id("copper-panel-msgs").flex().flex_col().flex_1().min_h(px(0.)).overflow_y_scroll().gap(px(8.)).p(px(S3)).track_scroll(&self.copper_scroll);
        let width = 300.;
        if let Some(c) = conv.as_ref() {
            let skip = c.messages.len().saturating_sub(60);
            for m in c.messages.iter().skip(skip) {
                if m.kind == MsgKind::Event {
                    continue;
                }
                let mine = crate::model::bare_uri(&m.author) == self.model.me;
                let is_copper = !mine && crate::model::bare_uri(&m.author) == agent;
                let head = div().text_size(px(t.size - 3.)).text_color(if is_copper { t.magenta } else { t.muted }).child(format!("{} · {}", if mine { "you" } else { "@copper" }, when(m.ts)));
                let body: AnyElement = match self.chat_card(t, &c.id, m, width, cx) {
                    Some(card) => card,
                    None => div().max_w(px(width)).p(px(8.)).bg(if mine { t.sent } else { t.raised }).text_color(t.text).text_size(px(t.size - 1.)).child(crate::feed::Card::words(&m.text).to_owned()).into_any_element(),
                };
                list = list.child(div().flex().flex_col().gap(px(2.)).when(mine, |d| d.items_end()).child(head).child(body));
            }
        }
        if thinking {
            list = list.child(div().text_color(t.magenta).text_size(px(t.size - 2.)).child("@copper is working…"));
        }
        let reply = self.feed_ui.copper_reply.as_ref().map(|_| {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(S2))
                .text_size(px(t.size - 2.))
                .text_color(t.magenta)
                .child(div().flex_1().child("changing the draft: say what to change"))
                .child(button("copper-reply-x", G_TIMES, "", t, false).on_click(cx.listener(|this, _, _, cx| {
                    this.feed_ui.copper_reply = None;
                    cx.notify()
                })))
        });
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(340.))
            .border_l_1()
            .border_color(t.hair)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(6.))
                    .h(px(44.))
                    .pl(px(S3))
                    .pr(px(CLOSE_W))
                    .border_b_1()
                    .border_color(t.hair)
                    .child(div().text_color(t.magenta).child(G_FEED))
                    .child(div().flex_1().text_color(t.bright).font_weight(FontWeight::BOLD).child("@copper · channels"))
                    .child(button("copper-close", Mark::None, "hide", t, false).on_click(cx.listener(|this, _, window, cx| this.copper_panel_close(window, cx)))),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .px(px(S3))
                    .py(px(6.))
                    .border_b_1()
                    .border_color(t.hair)
                    .child(primary("jp-new", G_PLUS, "new channel", t).on_click(cx.listener(|this, _, _, cx| {
                        this.copper_say("new channel", "", cx);
                    })))
                    .child(button("jp-run", G_REFRESH, "run all", t, false).on_click(cx.listener(|this, _, _, cx| {
                        this.copper_say("run all now", "", cx);
                    })))
                    .child(button("jp-usage", Mark::None, "usage", t, false).on_click(cx.listener(|this, _, _, cx| {
                        this.copper_say("usage", "", cx);
                    })))
                    .child(button("jp-model", G_ROBOT, &model, t, false).on_click(cx.listener(|this, _, _, cx| this.open_settings_at(7, cx))))
                    .child(div().text_size(px(t.size - 3.)).text_color(t.muted).child(format!("today {calls} calls · ${cost:.2}"))),
            )
            .child(list)
            .children(reply)
            .child(div().flex_none().p(px(S2)).border_t_1().border_color(t.hair).child(self.input.clone()))
            .into_any_element()
    }
}

impl Copper {
    /// A channel's recipe as a form: fields, lists, choices; Save keeps it.
    fn recipe_form_view(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(f) = self.recipe_form.as_ref() else { return div().into_any_element() };
        let d = &f.draft;
        let label = |text: &'static str| div().pt(px(S3)).pb(px(S1)).text_size(px(t.size - 3.)).text_color(t.muted).child(sentence(text));
        let item = |id: String, body: AnyElement, remove: Box<dyn Fn(&mut crate::feed::view::RecipeForm) + 'static>| {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .py(px(2.))
                .child(div().flex_1().min_w(px(0.)).child(body))
                .child(button(SharedString::from(id), G_TIMES, "", t, false).on_click(cx.listener(move |this, _, _, cx| this.recipe_form_edit(cx, |f| remove(f)))))
        };
        let mut body = div().id("recipe-form").flex().flex_col().flex_1().min_h(px(0.)).overflow_y_scroll().px(px(S3 * 2.)).pb(px(24.)).max_w(px(760.));
        body = body.child(label("name")).child(f.name.clone());
        body = body.child(label("about (what @copper reads first)")).child(f.prompt.clone());
        for (k, (title, list)) in [("looks for", &d.looks_for), ("skips", &d.skips)].into_iter().enumerate() {
            body = body.child(label(title));
            for (i, l) in list.iter().enumerate() {
                body = body.child(item(format!("rf-x-{k}-{i}"), div().text_color(t.bright).child(l.clone()).into_any_element(), Box::new(move |f| {
                    let v = if k == 0 { &mut f.draft.looks_for } else { &mut f.draft.skips };
                    if i < v.len() {
                        v.remove(i);
                    }
                })));
            }
            body = body.child(f.add[k].clone());
        }
        body = body.child(label("sources"));
        for (i, src) in d.sources.iter().enumerate() {
            let row = div().flex().items_center().gap(px(6.)).child(tag(t, &src.kind)).child(div().flex_1().min_w(px(0.)).truncate().text_color(t.text).child(if src.label.is_empty() { src.target.clone() } else { format!("{} · {}", src.label, src.target) }));
            body = body.child(item(format!("rf-xs-{i}"), row.into_any_element(), Box::new(move |f| {
                if i < f.draft.sources.len() {
                    f.draft.sources.remove(i);
                }
            })));
        }
        let mut kinds = div().flex().flex_wrap().items_center().gap(px(6.)).py(px(4.)).child(div().text_size(px(t.size - 2.)).text_color(t.muted).child("add:"));
        for k in ["reddit", "youtube", "rss", "hn", "github", "web"] {
            let on = f.source_kind == k;
            kinds = kinds.child(button(SharedString::from(format!("rf-kind-{k}")), Mark::None, source_tag(t, k).0, t, on).on_click(cx.listener(move |this, _, _, cx| this.recipe_form_edit(cx, |f| f.source_kind = k.into()))));
        }
        body = body.child(kinds).child(f.add[2].clone());
        if !d.learned.is_empty() {
            body = body.child(label("learned from your reactions"));
            for (i, l) in d.learned.iter().enumerate() {
                let row = div().flex().gap(px(6.)).child(div().text_color(if l.plus { t.green } else { t.red }).child(if l.plus { "more of" } else { "less of" })).child(div().text_color(t.text).child(l.text.clone()));
                body = body.child(item(format!("rf-xl-{i}"), row.into_any_element(), Box::new(move |f| {
                    if i < f.draft.learned.len() {
                        f.draft.learned.remove(i);
                    }
                })));
            }
        }
        body = body.child(label("runs at"));
        let mut times = div().flex().flex_wrap().items_center().gap(px(6.));
        for (i, tm) in d.times.iter().enumerate() {
            times = times.child(button(SharedString::from(format!("rf-xt-{i}")), G_TIMES, tm, t, false).on_click(cx.listener(move |this, _, _, cx| {
                this.recipe_form_edit(cx, |f| {
                    if i < f.draft.times.len() {
                        f.draft.times.remove(i);
                    }
                })
            })));
        }
        body = body.child(times).child(div().pt(px(4.)).child(f.add[3].clone()));
        let n = d.max_posts;
        body = body.child(label("posts a run, at most")).child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(button("rf-less", Mark::None, "−", t, false).on_click(cx.listener(|this, _, _, cx| this.recipe_form_edit(cx, |f| f.draft.max_posts = f.draft.max_posts.saturating_sub(1).max(1)))))
                .child(div().w(px(28.)).text_color(t.bright).child(n.to_string()))
                .child(button("rf-more", Mark::None, "+", t, false).on_click(cx.listener(|this, _, _, cx| this.recipe_form_edit(cx, |f| f.draft.max_posts = (f.draft.max_posts + 1).min(20))))),
        );
        let old = d.include_old;
        body = body.child(label("older posts")).child(
            div()
                .flex()
                .gap(px(6.))
                .child(button("rf-new", Mark::None, "only new ones", t, !old).on_click(cx.listener(|this, _, _, cx| this.recipe_form_edit(cx, |f| f.draft.include_old = false))))
                .child(button("rf-old", Mark::None, "old ones too (a blog's archive)", t, old).on_click(cx.listener(|this, _, _, cx| this.recipe_form_edit(cx, |f| f.draft.include_old = true)))),
        );
        let members = d.callers == "members";
        body = body.child(label("who can call @copper in comments")).child(
            div()
                .flex()
                .gap(px(6.))
                .child(button("rf-me", Mark::None, "only me", t, !members).on_click(cx.listener(|this, _, _, cx| this.recipe_form_edit(cx, |f| f.draft.callers = "me".into()))))
                .child(button("rf-members", Mark::None, "everyone in the channel", t, members).on_click(cx.listener(|this, _, _, cx| this.recipe_form_edit(cx, |f| f.draft.callers = "members".into())))),
        );
        body = body.child(label("models for this channel"));
        let global = self.feed.as_ref().map(|a| a.state.roles.clone()).unwrap_or_default();
        for role in crate::feed::Role::ALL {
            let own = d.roles.as_ref().map(|r| r.get(role).to_owned()).filter(|m| *m != global.get(role));
            let mut row = div().flex().flex_wrap().items_center().gap(px(6.)).py(px(2.)).child(div().w(px(70.)).text_color(t.bright).child(role.name()));
            let g = global.get(role).to_owned();
            row = row.child(button(SharedString::from(format!("rf-m-{}-global", role.name())), Mark::None, &format!("as in settings ({g})"), t, own.is_none()).on_click(cx.listener(move |this, _, _, cx| {
                this.recipe_form_edit(cx, |f| {
                    if let Some(r) = f.draft.roles.as_mut() {
                        r.set(role, &g);
                    }
                })
            })));
            for m in crate::feed::MODELS {
                let on = own.as_deref() == Some(m);
                let base = global.clone();
                row = row.child(button(SharedString::from(format!("rf-m-{}-{m}", role.name())), Mark::None, m, t, on).on_click(cx.listener(move |this, _, _, cx| {
                    let base = base.clone();
                    this.recipe_form_edit(cx, |f| f.draft.roles.get_or_insert(base).set(role, m))
                })));
            }
            body = body.child(row);
        }
        let conv = f.channel.clone();
        let head = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(px(44.))
            .pl(px(S3))
            .pr(px(CLOSE_W))
            .border_b_1()
            .border_color(t.hair)
            .child(div().flex_1().text_color(t.bright).font_weight(FontWeight::BOLD).child(format!("Recipe of {}", d.name)))
            .child(button("rf-ask", G_COMMENT, "ask @copper instead", t, false).on_click(cx.listener(move |this, _, window, cx| {
                let name = this.recipe_form.as_ref().map(|f| f.draft.name.clone()).unwrap_or_default();
                this.recipe_form = None;
                let _ = &conv;
                this.copper_panel(&format!("About “{name}”: "), window, cx)
            })))
            .child(button("rf-cancel", Mark::None, "cancel", t, false).on_click(cx.listener(|this, _, _, cx| this.recipe_form_close(cx))))
            .child(primary("rf-save", G_CHECK, "save", t).on_click(cx.listener(|this, _, _, cx| this.recipe_form_save(cx))));
        div().flex().flex_col().flex_1().min_w(px(0.)).min_h(px(0.)).child(head).child(body).into_any_element()
    }
}

impl Copper {
    /// A card being written, above the message field.
    pub(super) fn card_form_view(&self, t: &Theme, conv: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.card_form.as_ref().filter(|f| f.conv == conv)?;
        Some(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .gap(px(6.))
                .mx(px(S3))
                .mb(px(S2))
                .p(px(10.))
                .bg(t.bar)
                .border_1()
                .border_color(t.accent)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(div().flex_1().text_color(t.bright).font_weight(FontWeight::BOLD).child("New card"))
                        .child(div().text_size(px(t.size - 3.)).text_color(t.muted).child("everyone here can react and comment on it"))
                        .child(button("cf-cancel", G_TIMES, "", t, false).on_click(cx.listener(|this, _, _, cx| {
                            this.card_form = None;
                            cx.notify()
                        }))),
                )
                .child(f.title.clone())
                .child(f.links.clone())
                .child(f.text.clone())
                .child(div().flex().justify_end().child(primary("cf-post", G_SEND, "post", t).on_click(cx.listener(|this, _, _, cx| this.card_form_post(cx)))))
                .into_any_element(),
        )
    }

    /// The comments of a card in the open chat, on its right.
    pub(super) fn chat_thread(&self, t: &Theme, conv: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (c, m) = self.feed_ui.thread.clone().filter(|(c, _)| c == conv)?;
        Some(self.feed_thread_panel(t, &c, &m, cx))
    }
}
