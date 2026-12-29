//! The chats sidebar: requests, starred and other conversations, search, add, removed.

use super::*;

impl Copper {
    pub(super) fn sidebar(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let convs: Vec<Conversation> = self.visible_conversations().into_iter().cloned().collect();
        let mut list = div().id("conversations").flex().flex_col().flex_1().overflow_y_scroll();
        // The groups: requests first, then the starred, then the rest.
        let mut group = "";
        let chats = self.mode != Mode::Removed && self.mode != Mode::Search;
        for c in convs {
            let here = if c.request { "requests" } else if self.quick.favorites.contains(&c.id) { "starred" } else { "recent" };
            if chats && here != group {
                group = here;
                list = list.child(caption(t, here).px(px(S3 + 2.)).pt(px(S3)).pb(px(S1)));
            }
            let selected = self.selected.as_deref() == Some(c.id.as_str());
            let has_call = self.model.calls.values().any(|k| k.conversation.as_deref() == Some(&c.id));
            let dot = if c.request {
                Dot::None
            } else if c.peers.iter().any(|p| self.dot_of(p) == Dot::Active) {
                Dot::Active
            } else if c.peers.iter().any(|p| self.dot_of(p) == Dot::Reachable) {
                Dot::Reachable
            } else {
                Dot::None
            };
            let last = if c.composing {
                "typing…".to_owned()
            } else {
                c.last().map(|m| crate::feed::Card::words(&m.text).lines().next().unwrap_or("").to_owned()).unwrap_or_default()
            };
            let id = c.id.clone();
            let dragged = Dragged { tab: Tab::Chats, id: c.id.clone(), title: c.title.clone() };
            let peer = (c.peers.len() == 1).then(|| c.peers[0].clone());
            let key = peer.clone().unwrap_or_else(|| c.id.clone());
            let picture = peer.as_ref().and_then(|p| self.model.avatars.get(crate::model::bare_uri(p)).cloned());
            let dot_color = match dot {
                Dot::Active => Some(t.green),
                Dot::Reachable => Some(t.green.opacity(0.35)),
                Dot::None => None,
            };
            let stamp = c.last().map(|m| short_when(m.ts)).unwrap_or_default();
            // Two lines: the name with its marks and the time, the last message and what
            // is unread.
            let row = div()
                    .id(SharedString::from(format!("conv-{}", c.id)))
                    .flex()
                    .flex_col()
                    .flex_none()
                    .px(px(S3))
                    .when(selected, |d| d.bg(t.raised))
                    .hover(|d| d.bg(t.raised))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.set_mode(Mode::Chat, window, cx);
                        this.select(id.clone(), cx);
                        this.narrow_chat = true;
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(S3 - 2.))
                            .h(px(t.size * 2. + 28.))
                            .child(avatar(t, picture, &key, &c.title, 30., dot_color))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(6.))
                                            .child(
                                                div()
                                                    .min_w(px(0.))
                                                    .truncate()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(if selected { t.accent_text } else { t.text })
                                                    .child(c.title.clone()),
                                            )
                                            .when(self.is_agent_chat(&c), |d| d.child(chip(t, "agent")))
                                            .when(has_call, |d| d.child(div().flex_none().text_size(px(t.size - 2.)).text_color(t.green).child(G_PHONE))),
                                    )
                                    .child(div().truncate().text_color(t.muted).text_size(px(t.size - 1.)).child(last)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_none()
                                    .items_end()
                                    .gap(px(2.))
                                    .child(div().text_size(px(t.size - 2.)).text_color(t.muted).child(stamp))
                                    .when(c.unread > 0, |d| d.child(badge(t, c.unread.min(99).to_string()))),
                            ),
                    )
                    .when(self.mode == Mode::Removed, |d| {
                        let (a, b) = (c.id.clone(), c.id.clone());
                        let armed = self.confirm_delete.as_ref().is_some_and(|(k, at)| *k == c.id && at.elapsed().as_secs() < 5);
                        d.child(
                            div()
                                .flex()
                                .gap(px(6.))
                                .pt(px(4.))
                                .child(button(SharedString::from(format!("restore-{}", c.id)), G_UNDO, "restore", t, false).on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.restore(&a, cx);
                                    },
                                )))
                                .child(
                                    button(SharedString::from(format!("delete-{}", c.id)), G_TRASH, if armed { "sure? click again" } else { "delete history" }, t, armed)
                                        .text_color(t.red)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.delete_for_good(&b, cx);
                                        })),
                                ),
                        )
                    });
            list = list.child(if c.request || self.mode == Mode::Removed { row } else { draggable(row, dragged, t, cx) });
        }
        div()
            .flex()
            .flex_col()
            .when(!self.narrow, |d| d.flex_none().w(px(LIST_W)))
            .when(self.narrow, |d| d.flex_1().min_w(px(0.)))
            .h_full()
            .overflow_hidden()
            .bg(t.panel)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_none()
                    .pr(px(S1))
                    .h(px(HEAD_H))
                    .border_b_1()
                    .border_color(t.hair)
                    // Chats and contacts: a search line (a click searches); elsewhere the
                    // view's name.
                    .map(|d| match self.tab {
                        Tab::Chats | Tab::Contacts => d.child(
                            div()
                                .id("find")
                                .flex()
                                .flex_1()
                                .items_center()
                                .gap(px(S2))
                                .h_full()
                                .pl(px(S3))
                                .text_color(t.muted)
                                .cursor_pointer()
                                .hover(|d| d.text_color(t.text))
                                .child(G_SEARCH)
                                .child("Search")
                                .on_click(cx.listener(|this, _, window, cx| this.set_mode(Mode::Search, window, cx))),
                        ),
                        tab => d.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(S2))
                                .pl(px(S3))
                                // Back to settings, where these three are listed.
                                .when(tab.in_settings(), |d| {
                                    d.child(
                                        div()
                                            .id("back-settings")
                                            .flex()
                                            .items_center()
                                            .gap(px(4.))
                                            .text_color(t.muted)
                                            .cursor_pointer()
                                            .hover(|d| d.text_color(t.bright))
                                            .child(G_BACK)
                                            .child("Settings ·")
                                            .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx))),
                                    )
                                })
                                .child(div().text_color(t.bright).font_weight(FontWeight::BOLD).child(match tab {
                                Tab::Calls => "Calls",
                                Tab::Devices => "Devices",
                                Tab::Files => "Files",
                                Tab::Feed => "Feed",
                                Tab::Accounts => "Accounts",
                                _ => "Agents",
                            })),
                        ),
                    })
                    .when(matches!(self.tab, Tab::Chats | Tab::Contacts), |d| d.child(
                        div()
                            .flex()
                            .gap(px(2.))
                            .child(
                                button("btn-add", G_PLUS, "", t, self.mode == Mode::Add)
                                    .on_click(cx.listener(|this, _, window, cx| this.set_mode(Mode::Add, window, cx))),
                            )
                            .when(self.tab == Tab::Chats && (!self.quick.removed.is_empty() || self.mode == Mode::Removed), |d| {
                                d.child(button("btn-removed", G_TRASH, "", t, self.mode == Mode::Removed).on_click(cx.listener(|this, _, window, cx| {
                                    let next = if this.mode == Mode::Removed { Mode::Chat } else { Mode::Removed };
                                    this.set_mode(next, window, cx);
                                })))
                            }),
                    )),
            )
            .when(self.mode == Mode::Removed, |d| {
                d.child(div().px(px(10.)).pb(px(6.)).text_color(t.muted).text_size(px(t.size - 2.)).child(if self.quick.removed.is_empty() {
                    "no removed contacts"
                } else {
                    "removed contacts: restore, or delete for good"
                }))
            })
            .when(!matches!(self.mode, Mode::Chat | Mode::Removed | Mode::Turtle | Mode::NewFolder | Mode::Comment | Mode::CopperChat), |d| d.child(self.mode_box(t, cx)))
            .child(match self.tab {
                Tab::Chats => list.into_any_element(),
                Tab::Calls => self.calls_list(t, false, cx),
                Tab::Contacts => self.contacts_list(t, cx),
                Tab::Devices => div().id("devices").flex().flex_col().flex_1().overflow_y_scroll().child(self.devices_group(t, cx)).child(self.sync_summary(t, cx)).into_any_element(),
                Tab::Files => self.files_list(t, cx),
                // The whole width (`feed_view`).
                Tab::Feed => div().into_any_element(),
                Tab::Accounts => self.accounts_list(t, cx),
                // Settings, not a list here (`set_tab`).
                Tab::Agents => div().into_any_element(),
            })
            .into_any_element()
    }

    /// What the mode asks for (add a contact, a username, a password…): a line saying
    /// what, the input, its keys. In the list, and in settings for the account and
    /// device sections.
    pub(super) fn mode_box(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .px(px(8.))
            .pb(px(6.))
            .child(div().text_color(t.muted).text_size(px(t.size - 2.)).pb(px(3.)).child(match self.mode {
                Mode::Add => "add a contact",
                Mode::Username => "choose your username (contacts find you by it)",
                Mode::LinkDevice => "link a device: on the new one choose \"link to an account\"",
                Mode::DeviceName => "rename this device",
                Mode::Rename => "your name, as contacts see it",
                Mode::ShareWith => "share the folder with a contact or a conversation's members (they read it; you choose who writes)",
                Mode::RemoveAccount => "remove this account: only this device has it, so it is lost for good",
                Mode::Password if self.password_ask.as_ref().is_some_and(|a| a.restore) => "restore: the backup's password",
                Mode::Password if self.password_ask.as_ref().is_some_and(|a| a.first.is_some()) => "backup: type the same password again",
                Mode::Password => "backup: one password for all your accounts (a forgotten one makes the backup useless)",
                _ => "filter",
            }))
            .child(self.input.clone())
            .child(div().text_color(t.muted).text_size(px(t.size - 2.5)).pt(px(3.)).child(match self.mode {
                Mode::Add => "enter: add · esc: cancel",
                Mode::Search => "enter: open first · esc: cancel",
                Mode::Username => "enter: register · esc: cancel",
                Mode::LinkDevice => "enter: link · esc: cancel",
                Mode::DeviceName | Mode::Rename => "enter: rename · esc: cancel",
                Mode::ShareWith => "enter: offer it · esc: cancel",
                Mode::RemoveAccount => "type delete, then enter · esc: keep it",
                Mode::Password => "enter: continue · esc: cancel",
                _ => "",
            }))
            .when_some(self.gh_found.clone().filter(|_| self.mode == Mode::Add), |d, (login, id, listed)| {
                // What github.com/<login> lists: nothing is sent until one is chosen.
                let mut card = div().flex().flex_col().gap(px(4.)).mt(px(6.)).p(px(8.)).bg(t.raised).child(
                    div().text_color(t.bright).child(format!("✓ github.com/{login}")),
                );
                for a in listed {
                    let (l, j) = (login.clone(), a.jami.clone());
                    let label = if a.label.is_empty() { "account".to_owned() } else { a.label.clone() };
                    card = card.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(div().flex_1().min_w(px(0.)).truncate().child(format!("{label} · {}…", &a.jami[..a.jami.len().min(8)])))
                            .child(primary(SharedString::from(format!("gh-add-{}", a.jami)), G_USER_PLUS, "add", t).on_click(cx.listener(move |this, _, window, cx| this.add_github(&l, id, &j, window, cx)))),
                    );
                }
                d.child(card)
            })
    }
}
