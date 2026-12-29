//! The first start's screens: one small panel in the middle, one question on each.

use super::*;
use crate::onboard::{NameState, Step};

/// A large choice: what it is, and a quiet line; the main one slanted on the accent.
fn way(id: &'static str, icon: Icon, head: &str, about: &str, main: bool, t: &Theme) -> gpui::Stateful<gpui::Div> {
    let edge = t.edge;
    div()
        .id(id)
        .relative()
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(if main { 24. } else { 16. }))
        .py(px(12.))
        .cursor_pointer()
        .when(main, |d| d.text_color(t.on_accent).hover(|d| d.opacity(0.88)).child(slant(t.accent)))
        .when(!main, |d| d.bg(t.raised).hover(move |d| d.bg(edge)))
        .child(div().relative().flex_none().child(icon))
        .child(
            div()
                .relative()
                .flex_1()
                .min_w(px(0.))
                .child(div().font_weight(FontWeight::SEMIBOLD).when(!main, |d| d.text_color(t.bright)).child(head.to_owned()))
                .child(div().text_size(px(t.size - 1.)).when(!main, |d| d.text_color(t.muted)).child(about.to_owned())),
        )
}

impl Copper {
    fn onboard_back(&self, to: Step, t: &Theme, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        button("onboard-back", G_BACK, "back", t, false).on_click(cx.listener(move |this, _, window, cx| {
            if to == Step::Welcome && this.adding_account.is_some() && this.onboard.step == Step::Welcome {
                this.cancel_new_account(window, cx)
            } else {
                this.onboard_go(to, window, cx)
            }
        }))
    }

    pub(super) fn onboard_screen(&self, card: gpui::Div, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let quiet = |s: &str| div().text_color(t.muted).text_size(px(t.size - 1.)).child(s.to_owned());
        let label = |s: &str| div().text_color(t.text).font_weight(FontWeight::SEMIBOLD).child(s.to_owned());
        match self.onboard.step {
            Step::Welcome => card
                .child(title(t, if self.adding_account.is_some() { "Another account" } else { "Welcome to Copper" }, 24.))
                .child(way("onboard-create", G_USER_PLUS, "Create an account", "Pick a username. Ready in a minute.", true, t).on_click(cx.listener(|this, _, window, cx| this.onboard_go(Step::Create, window, cx))))
                .child(way("onboard-existing", G_LINK, "I already have an account", "With GitHub, or from another device", false, t).on_click(cx.listener(|this, _, window, cx| this.onboard_go(Step::Existing, window, cx))))
                .child(quiet("Your messages and keys stay on your devices."))
                .when(self.adding_account.is_some(), |d| d.child(div().flex().child(self.onboard_back(Step::Welcome, t, cx)))),
            Step::Create => {
                let (word, color) = match self.onboard.name {
                    NameState::Empty => ("", t.muted),
                    NameState::Bad => ("3 to 32 letters, digits, - or _", t.yellow),
                    NameState::Checking => ("checking…", t.muted),
                    NameState::Free => ("✓ free", t.green),
                    NameState::Taken => ("taken", t.red),
                    NameState::Unknown => ("the name server does not answer: check the network", t.yellow),
                };
                let ready = self.onboard.name == NameState::Free && !self.onboard.busy;
                card.child(title(t, "Create your account", 24.))
                    .child(div().flex().items_center().child(div().flex_1().child(label("Username"))).child(div().text_color(color).text_size(px(t.size - 1.)).child(word)))
                    .child(self.input.clone())
                    .when(!self.onboard.near.is_empty(), |d| {
                        d.child(div().flex().flex_wrap().items_center().gap(px(8.)).child(quiet("Free:")).children(self.onboard.near.iter().enumerate().map(|(i, n)| {
                            let name = n.clone();
                            choice(SharedString::from(format!("near-{i}")), &format!("@{n}"), t, false).on_click(cx.listener(move |this, _, _, cx| this.take_username(&name, cx)))
                        })))
                    })
                    .child(quiet("Your handle: people add you with it. It is yours for good and cannot be changed later."))
                    .child(label("Display name"))
                    .child(self.display.clone())
                    .child(quiet("What people see in chats. It starts as your username; change it whenever you like."))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .child(self.onboard_back(Step::Welcome, t, cx))
                            .child(div().flex_1())
                            .child(primary("onboard-make", G_CHECK, if self.onboard.busy { "creating…" } else { "create" }, t).when(!ready, |d| d.opacity(0.45)).on_click(cx.listener(|this, _, _, cx| this.create_account(cx)))),
                    )
            }
            Step::Existing => card
                .child(title(t, "Bring your account here", 24.))
                .when(self.gh_signin.is_none(), |d| {
                    d.child(way("onboard-gh", G_DOWNLOAD, "Continue with GitHub", "Opens your backup", true, t).on_click(cx.listener(|this, _, window, cx| this.need_github(crate::signin::After::Restore, window, cx))))
                        .child(way("onboard-device", G_LAPTOP, "Use another device", "Scan a code with your phone", false, t).on_click(cx.listener(|this, _, _, cx| this.start_link(cx))))
                        .child(quiet("GitHub shows a one-time code. Copper copies it and opens the page, so you paste it and confirm."))
                })
                .children(self.github_signin_card(t, cx))
                .child(div().flex().child(self.onboard_back(Step::Welcome, t, cx))),
            Step::GitHub => {
                let user = self.pending_username.clone().unwrap_or_else(|| self.model.username.clone());
                let who = if user.is_empty() { self.model.my_name.clone() } else { format!("@{user}") };
                let gain = |s: &str| div().flex().gap(px(8.)).child(div().text_color(t.green).child("✓")).child(div().child(s.to_owned()));
                card.child(title(t, format!("{who} is ready"), 24.))
                    .when(self.gh_signin.is_none(), |d| {
                        d.child(div().child("Link GitHub to get:"))
                            .child(gain("encrypted backups in your own private repo"))
                            .child(gain("sign-in on new devices"))
                            .child(gain("the GitHub badge on your profile"))
                            .child(way("onboard-link", G_LINK, "Link GitHub", "And back up your account", true, t).on_click(cx.listener(|this, _, window, cx| this.onboard_github(window, cx))))
                            .child(way("onboard-later", G_TIMES, "Not now", "It stays in Settings › Account", false, t).on_click(cx.listener(|this, _, window, cx| this.onboard_done(window, cx))))
                    })
                    .children(self.github_signin_card(t, cx))
            }
            Step::Backup => card
                .child(title(t, "Back up to GitHub", 24.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(label("Encryption password (optional)"))
                        .child(button("onboard-about", "ⓘ", "", t, self.onboard.about).on_click(cx.listener(|this, _, _, cx| {
                            this.onboard.about = !this.onboard.about;
                            cx.notify();
                        }))),
                )
                .child(self.input.clone())
                .when(self.onboard.about, |d| {
                    d.child(div().p(px(12.)).bg(t.raised).text_size(px(t.size - 1.)).child(
                        "The backup holds the keys of your account. With a password, only you can open it. Without one, anyone who gets into your GitHub can. If you forget it, set a new one from a device where you are signed in; with no such device, the backup cannot be opened.",
                    ))
                })
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(button("onboard-skip", G_TIMES, "not now", t, false).on_click(cx.listener(|this, _, window, cx| this.onboard_done(window, cx))))
                        .child(div().flex_1())
                        .child(primary("onboard-backup", G_CHECK, "back up", t).on_click(cx.listener(|this, _, window, cx| this.onboard_backup(window, cx)))),
                ),
        }
    }

    /// Joining from another device: the code, as a picture and as text.
    pub(super) fn link_card(&self, card: gpui::Div, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let Some(l) = &self.linking else { return card };
        let quiet = |s: String| div().text_color(t.muted).text_size(px(t.size - 1.)).child(s);
        if !l.error.is_empty() {
            return card.child(title(t, "It did not work", 24.)).child(div().text_color(t.red).child(sentence(&l.error))).child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(button("link-back", G_BACK, "back", t, false).on_click(cx.listener(|this, _, _, cx| this.cancel_link(cx))))
                    .child(div().flex_1())
                    .child(primary("link-retry", G_UNDO, "new code", t).on_click(cx.listener(|this, _, _, cx| {
                        this.linking = None;
                        this.start_link(cx);
                    }))),
            );
        }
        let waiting = !l.token.is_empty() && l.status.starts_with("waiting");
        if !waiting && l.password_scheme.is_none() && !l.token.is_empty() {
            return card.child(title(t, "Opening your account", 24.)).child(div().child("Adding this computer to your devices")).child(quiet(sentence(&l.status)));
        }
        let token = l.token.clone();
        card.child(title(t, "Use another device", 24.))
            .child(div().child("On your phone open Copper › Settings › Devices › Add a computer, and scan this."))
            .when(!token.is_empty() && waiting, |d| {
                let copy = token.clone();
                d.child(div().flex().justify_center().child(qr(&token)))
                    .child(quiet("From another computer: copy the code, and paste it there in Settings › Devices › Add a device. The Jami app can scan it too.".into()))
                    .child(
                        div().flex().child(button("link-copy", G_COPY, "copy the code", t, false).on_click(cx.listener(move |this, _, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(copy.clone()));
                            this.show_flash("code copied", cx);
                        }))),
                    )
            })
            .when(l.password_scheme.is_some(), |d| d.child(self.input.clone()))
            .child(quiet(sentence(&l.status)))
            .child(div().flex().child(button("link-cancel", G_BACK, "back", t, false).on_click(cx.listener(|this, _, _, cx| this.cancel_link(cx)))))
    }

    /// Settings › Devices › Add a device: the code the new one scans.
    pub(super) fn link_steps(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let quiet = |s: String| div().text_color(t.muted).text_size(px(t.size - 1.)).child(s);
        let left = self.invite.as_ref().map(|(c, at)| (c.to_string(), copper_jami::join::GOOD_FOR.saturating_sub(at.elapsed()).as_secs()));
        let new_code = |id: &'static str, label: &str, cx: &mut Context<Self>| {
            primary(id, G_LINK, label, t).on_click(cx.listener(|this, _, _, cx| {
                if let Err(e) = this.invite_device(cx) {
                    this.show_flash(e, cx);
                }
            }))
        };
        let body = div().flex().flex_col().gap(px(12.)).max_w(px(480.)).child(title(t, "Add your phone", 20.));
        let body = match left {
            None => body.child(div().child("The new phone gets your account by scanning a code shown here.")).child(div().flex().child(new_code("dev-code", "show the code", cx))),
            Some((_, 0)) => body.child(div().child("The code expired.")).child(div().flex().child(new_code("dev-code-again", "new code", cx))),
            Some((code, s)) => body
                .child(div().child("Open Copper on the new phone, choose I already have an account › Use another device, and scan."))
                .child(div().flex().child(qr(&code)))
                .child(quiet(format!("Works once, for {}:{:02}. Whoever scans it gets your account, so don't share a picture of it.", s / 60, s % 60))),
        };
        body.child(div().h(px(1.)).bg(t.border))
            .child(title(t, "Add a computer", 20.))
            .child(div().child("On the new computer choose I already have an account › Use another device. Scan its code with your phone, or paste it here."))
            .child(div().flex().child(button("dev-link", G_LINK, "paste the code", t, self.mode == Mode::LinkDevice).on_click(cx.listener(|this, _, window, cx| this.set_mode(Mode::LinkDevice, window, cx)))))
            .child(quiet("Without a window: copper link there, then copper link-device <code> here.".into()))
    }

    /// Chats with nobody in it yet: three things to start with.
    pub(super) fn first_chats(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(440.))
            .max_w_full()
            .p(px(16.))
            .child(title(t, "Start here", 24.))
            .child(way("start-contact", G_USER_PLUS, "Add a contact", "By username, or gh: and their GitHub name", true, t).on_click(cx.listener(|this, _, window, cx| this.set_mode(Mode::Add, window, cx))))
            .child(way("start-agent", G_SPARK, "Create an agent", "It answers you, and does things on its own", false, t).on_click(cx.listener(|this, _, window, cx| this.set_tab(Tab::Agents, window, cx))))
            .child(way("start-feed", G_FEED, "Start your feed", "News and stories about what you care for", false, t).on_click(cx.listener(|this, _, window, cx| this.set_tab(Tab::Feed, window, cx))))
    }
}
