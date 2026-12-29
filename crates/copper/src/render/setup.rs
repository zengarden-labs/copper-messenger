//! Settings' accounts, devices and agents sections (user, 2026-12-01): like audio and
//! video, in two columns: the list with adding and removing on the left, the chosen
//! one's details and actions on the right.

use super::*;

impl Copper {
    /// Two columns: the list, and what is chosen in it (one under the other when narrow).
    pub(super) fn two_columns(&self, t: &Theme, list: gpui::Div, details: gpui::Div) -> gpui::Div {
        div()
            .flex()
            .when(self.narrow, |d| d.flex_col())
            .gap(px(S3))
            // Same ground as the rest of settings; a hairline between list and details.
            .child(
                list.flex()
                    .flex_col()
                    .flex_none()
                    .when(!self.narrow, |d| d.w(px(250.)).pr(px(S3)).border_r_1())
                    .when(self.narrow, |d| d.pb(px(S3)).border_b_1())
                    .border_color(t.hair),
            )
            .child(details.flex().flex_col().flex_1().min_w(px(0.)).gap(px(S2)))
    }

    pub(super) fn pick_row(&self, t: &Theme, id: SharedString, key: String, on: bool, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(S2))
            .h(px(40.))
            .px(px(S2))
            .when(on, |d| d.bg(t.raised))
            .hover(|d| d.bg(t.raised))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(s) = this.settings.as_mut() {
                    s.pick = Some(key.clone());
                }
                cx.notify();
            }))
    }

    pub(super) fn heading(t: &Theme, text: &str) -> gpui::Div {
        caption(t, text).pt(px(S2))
    }

    /// Asked for by the account or device section (a username, a password, a code…).
    fn section_input(&self, t: &Theme, cx: &mut Context<Self>) -> Option<gpui::Div> {
        matches!(self.mode, Mode::Username | Mode::RemoveAccount | Mode::Password | Mode::LinkDevice | Mode::DeviceName | Mode::Rename).then(|| self.mode_box(t, cx).pt(px(S2)))
    }

    pub(super) fn settings_accounts(&self, t: &Theme, v: &SettingsView, cx: &mut Context<Self>) -> gpui::Div {
        let open = self.model.account.clone();
        let pick = v.pick.clone().filter(|p| self.accounts.iter().any(|(id, _)| id == p)).unwrap_or_else(|| open.clone());
        let mut list = div().child(div().px(px(S2)).child(Self::heading(t, "on this machine")));
        let mut accounts: Vec<(String, String)> = self.accounts.clone();
        accounts.sort_by_key(|(id, _)| *id != open);
        for (id, name) in accounts {
            let is_open = id == open;
            let (title, picture, key) = if is_open {
                (self.model.my_name.clone(), self.model.avatars.get(&self.model.me).cloned(), self.model.me.clone())
            } else {
                (name.clone(), None, id.clone())
            };
            list = list.child(
                self.pick_row(t, SharedString::from(format!("set-acc-{id}")), id.clone(), pick == id, cx)
                    .child(avatar(t, picture, &key, &title, 24., None))
                    .child(div().flex_1().min_w(px(0.)).truncate().text_color(if pick == id { t.accent_text } else { t.text }).child(title))
                    .when(is_open, |d| d.child(div().text_size(px(t.size - 2.5)).text_color(t.muted).child("open"))),
            );
        }
        list = list
            .child(div().px(px(S2)).child(Self::heading(t, "add")))
            .child(div().flex().px(px(S2)).py(px(2.)).child(button("account-new", G_USER_PLUS, "create a new account", t, false).on_click(cx.listener(|this, _, window, cx| this.new_account(window, cx)))))
            .child(div().flex().px(px(S2)).py(px(2.)).child(button("account-link", G_LINK, "log in with another device", t, false).on_click(cx.listener(|this, _, window, cx| {
                this.new_account(window, cx);
                this.start_link(cx);
            }))))
            .child(div().px(px(S2)).py(px(S1)).text_size(px(t.size - 2.5)).text_color(t.muted).child("Logging in with another device brings an account you already have (its username and contacts come with it)."));
        let details = if pick == open {
            let reg = self.model.registration.as_str();
            let invisible = self.quick.invisible;
            let state = match reg {
                "REGISTERED" if invisible => "online · invisible",
                "REGISTERED" => "online · visible",
                "" | "TRYING" | "INITIALIZING" => "connecting",
                _ => "offline",
            };
            let handle = if self.model.username.is_empty() { "no username yet".to_owned() } else { format!("@{}", self.model.username) };
            let armed = self.is_armed("remove-account") || self.mode == Mode::RemoveAccount;
            div()
                .children(self.section_input(t, cx))
                // Who you are: the picture (a click changes it), the name, the username.
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(S3))
                        .child(
                            div()
                                .id("acc-avatar")
                                .cursor_pointer()
                                .hover(|d| d.opacity(0.8))
                                .child(avatar(t, self.model.avatars.get(&self.model.me).cloned(), &self.model.me, &self.model.my_name, 56., None))
                                .on_click(cx.listener(|this, _, _, cx| this.open_profile(cx))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .min_w(px(0.))
                                .child(div().truncate().text_size(px(t.size + 2.)).text_color(t.bright).font_weight(FontWeight::BOLD).child(self.model.my_name.clone()))
                                .child(div().truncate().text_color(t.muted).child(format!("{handle} · {state}"))),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .child(button("acc-picture", G_IMAGE, "change avatar", t, false).on_click(cx.listener(|this, _, _, cx| this.open_profile(cx))))
                        .child(button("acc-rename", G_PENCIL, "rename", t, self.mode == Mode::Rename).on_click(cx.listener(|this, _, window, cx| {
                            let name = this.model.my_name.clone();
                            this.set_mode(Mode::Rename, window, cx);
                            this.input.update(cx, |c, cx| c.set_text_selected(&name, cx));
                        })))
                        .when(self.model.username.is_empty(), |d| {
                            d.child(button("acc-username", G_USER_PLUS, "choose a username", t, self.mode == Mode::Username).on_click(cx.listener(|this, _, window, cx| this.set_mode(Mode::Username, window, cx))))
                        })
                        .when(reg == "REGISTERED", |d| {
                            d.child(button("acc-invisible", if invisible { G_EYE } else { G_EYE_OFF }, if invisible { "become visible" } else { "become invisible" }, t, invisible).on_click(cx.listener(|this, _, _, cx| this.toggle_invisible(cx))))
                        }),
                )
                .child(Self::heading(t, "GitHub and backup"))
                .child(self.account_extras(t, cx).mx(px(-10.)))
                .child(Self::heading(t, "this account"))
                .child(div().text_size(px(t.size - 2.5)).text_color(t.muted).child(format!("Jami ID {}", self.model.me)))
                .child(
                    div().flex().child(
                        button("account-remove", G_TRASH, if armed { "remove? click again" } else { "remove from this machine" }, t, armed)
                            .text_color(if armed { t.red } else { t.muted })
                            .on_click(cx.listener(|this, _, window, cx| this.remove_account(window, cx))),
                    ),
                )
        } else {
            let name = self.accounts.iter().find(|(id, _)| *id == pick).map(|(_, n)| n.clone()).unwrap_or_default();
            let p = pick.clone();
            div()
                .child(div().text_color(t.bright).font_weight(FontWeight::BOLD).child(name))
                .child(div().text_size(px(t.size - 2.)).text_color(t.muted).child("Another account on this machine. Open it to see its contacts and conversations, back it up or remove it."))
                .child(div().flex().child(primary("acc-open", G_EXCHANGE, "open this account", t).on_click(cx.listener(move |this, _, window, cx| {
                    this.switch_account(&p, window, cx);
                    if let Some(s) = this.settings.as_mut() {
                        s.pick = None;
                    }
                }))))
        };
        self.two_columns(t, list, details)
    }

    /// A device's name as the list shows it (equal names get the start of the id).
    fn device_label(&self, id: &str) -> String {
        let name = self.model.devices.get(id).cloned().unwrap_or_default();
        let twins = !name.is_empty() && self.model.devices.values().filter(|n| **n == name).count() > 1;
        match (name.is_empty(), twins) {
            (true, _) => format!("{}…", &id[..id.len().min(8)]),
            (false, true) => format!("{name} · {}", &id[..id.len().min(6)]),
            (false, false) => name,
        }
    }

    pub(super) fn settings_devices(&self, t: &Theme, v: &SettingsView, cx: &mut Context<Self>) -> gpui::Div {
        let this_one = self.model.device.clone();
        let pick = v.pick.clone().filter(|p| p == "add" || self.model.devices.contains_key(p) || self.new_devices.contains(p)).unwrap_or_else(|| this_one.clone());
        let mut list = div();
        // A device asking for the account comes first: it waits for an answer.
        if let Some(d) = self.device_op.clone() {
            let asking = d.state == copper_jami::AUTH_AUTHENTICATING;
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .mx(px(S2))
                    .my(px(S1))
                    .p(px(6.))
                    .border_1()
                    .border_color(t.yellow)
                    .child(div().text_color(t.bright).child(if asking {
                        format!("A device at {} asks for your account.", if d.peer.is_empty() { "?" } else { &d.peer })
                    } else if d.state == copper_jami::AUTH_IN_PROGRESS {
                        "sending the account…".to_owned()
                    } else {
                        "connecting to the new device…".to_owned()
                    }))
                    .when(asking, |c| c.child(div().text_color(t.muted).text_size(px(t.size - 2.)).child("Send it only if it is yours: it gets your account and history.")))
                    .child(
                        div()
                            .flex()
                            .gap(px(6.))
                            .when(asking, |c| c.child(primary("dev-yes", G_CHECK, "send", t).on_click(cx.listener(|this, _, _, cx| this.answer_device(true, cx)))))
                            .child(button("dev-no", G_TIMES, "cancel", t, false).on_click(cx.listener(|this, _, _, cx| this.answer_device(false, cx)))),
                    ),
            );
        }
        list = list.child(div().px(px(S2)).child(Self::heading(t, "this account's devices")));
        let mut ids: Vec<String> = self.model.devices.keys().cloned().collect();
        for n in &self.new_devices {
            if !ids.contains(n) {
                ids.push(n.clone());
            }
        }
        ids.sort_by_key(|id| (*id != this_one, !self.new_devices.contains(id), self.device_label(id).to_lowercase()));
        for id in &ids {
            let dot = self.device_dot(id);
            let new = self.new_devices.contains(id);
            list = list.child(
                self.pick_row(t, SharedString::from(format!("set-dev-{id}")), id.clone(), pick == *id, cx)
                    .child(div().flex_none().text_color(t.muted).child(G_LAPTOP))
                    .child(div().flex_none().size(px(7.)).rounded_full().when(dot != Dot::None, |d| d.bg(if dot == Dot::Active { t.green } else { t.green.opacity(0.3) })))
                    .child(div().flex_1().min_w(px(0.)).truncate().text_color(if pick == *id { t.accent_text } else { t.text }).child(self.device_label(id)))
                    .when(*id == this_one, |d| d.child(div().text_size(px(t.size - 2.5)).text_color(t.muted).child("this one")))
                    .when(new, |d| d.child(div().text_size(px(t.size - 2.5)).text_color(t.yellow).child("new"))),
            );
        }
        list = list.child(
            self.pick_row(t, SharedString::from("set-dev-add"), "add".into(), pick == "add", cx)
                .child(div().flex_none().text_color(t.muted).child(G_PLUS))
                .child(div().flex_1().text_color(if pick == "add" { t.accent_text } else { t.text }).child("add a device")),
        );
        let details = if pick == "add" {
            div().children(self.section_input(t, cx)).child(self.link_steps(t, cx).mx(px(0.)).my(px(0.)))
        } else {
            let id = pick.clone();
            let is_this = id == this_one;
            let new = self.new_devices.contains(&id);
            let dot = self.device_dot(&id);
            let state = if is_this {
                "this device"
            } else {
                match dot {
                    Dot::Active => "connected now",
                    Dot::Reachable => "reachable",
                    Dot::None => "not seen right now",
                }
            };
            let key = format!("device:{id}");
            let dev = id.clone();
            let info = self.conn_panel(&key, |r| r.device == dev, t);
            let armed = self.is_armed(&format!("revoke:{id}"));
            let (k, r, r2, kk) = (id.clone(), id.clone(), id.clone(), key.clone());
            div()
                .children(self.section_input(t, cx).filter(|_| is_this))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(S2))
                        .child(div().text_color(t.bright).font_weight(FontWeight::BOLD).child(self.device_label(&id)))
                        .child(div().text_size(px(t.size - 2.)).text_color(t.muted).child(state)),
                )
                .child(div().text_size(px(t.size - 2.5)).text_color(t.muted).child(format!("device ID {id}")))
                .when(new, |d| {
                    d.child(div().text_color(t.text).child("It joined your account without this machine linking it: restored from your backup, or linked from another of your devices. If it is not yours, revoke it: it loses the account."))
                        .child(
                            div()
                                .flex()
                                .gap(px(6.))
                                .child(primary(SharedString::from(format!("dev-keep-{id}")), G_CHECK, "keep", t).on_click(cx.listener(move |this, _, _, cx| this.keep_device(&k, cx)))),
                        )
                })
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .when(is_this, |d| {
                            d.child(button("dev-rename", G_PENCIL, "rename", t, self.mode == Mode::DeviceName).on_click(cx.listener(|this, _, window, cx| this.set_mode(Mode::DeviceName, window, cx))))
                        })
                        .when(!is_this, |d| {
                            d.child(button(SharedString::from(format!("dev-conn-{id}")), G_SIGNAL, "connection", t, info.is_some()).on_click(cx.listener(move |this, _, _, cx| this.toggle_conn_info(kk.clone(), cx))))
                                .child(
                                    button(SharedString::from(format!("dev-revoke-{id}")), G_BAN, if armed { "revoke? click again" } else { "revoke" }, t, armed)
                                        .text_color(if armed { t.red } else { t.text })
                                        .on_click(cx.listener(move |this, _, _, cx| this.revoke_device(&r, cx))),
                                )
                        }),
                )
                .children(info)
                .when(is_this, |d| d.child(self.providers_group(t, cx)))
                .when(is_this, |d| d.child(Self::heading(t, "sync")).child(self.sync_summary(t, cx)))
                .when(!is_this && !new, |d| d.child(div().text_size(px(t.size - 2.)).text_color(t.muted).child(format!("Revoking {} takes the account off it for good; link it again to bring it back.", self.device_label(&r2)))))
        };
        self.two_columns(t, list, details)
    }
}
