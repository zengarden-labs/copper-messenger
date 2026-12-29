//! The first start (discussion 2026-12-29, 11.1–11.11): create an account (a username,
//! required), or bring one you have; then GitHub, offered once. One question on a screen.

use std::process::Command;

use gpui::{Context, Focusable, Window};

use crate::app::{own_profile, valid_username, AppMsg, Copper, Gate, Mode};
use crate::signin::After;

/// Where the first start is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    Welcome,
    Create,
    /// An account you already have: GitHub, or another device.
    Existing,
    /// The account is made: link GitHub?
    GitHub,
    /// The first backup, its password optional.
    Backup,
}

/// A username, as the name server sees it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NameState {
    #[default]
    Empty,
    /// Not one it can take.
    Bad,
    Checking,
    Free,
    Taken,
    /// No answer.
    Unknown,
}

#[derive(Debug, Clone, Default)]
pub struct Onboard {
    pub step: Step,
    pub name: NameState,
    /// Free ones near a taken one.
    pub near: Vec<String>,
    /// The check the answer must be for.
    asked: u64,
    /// The display name was typed, so it no longer follows the username.
    named: bool,
    /// The account is being made.
    pub busy: bool,
    /// The ⓘ of the backup's password is open.
    pub about: bool,
}

/// Names like `name`, to offer when it is taken.
pub fn near(name: &str) -> Vec<String> {
    let base: String = name.chars().take(26).collect();
    [format!("{base}_1"), format!("the-{base}"), format!("{base}_chat"), format!("{base}-2")].into_iter().filter(|n| valid_username(n).is_some()).collect()
}

/// Ask the name server. Blocks.
pub fn check(name: &str) -> NameState {
    let base = std::env::var("COPPER_NAME_SERVER").unwrap_or_else(|_| "https://ns.jami.net".into());
    let out = Command::new("curl").args(["-s", "-o", "/dev/null", "--max-time", "10", "-w", "%{http_code}"]).arg(format!("{base}/name/{name}")).output();
    match out.as_ref().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned()).as_deref() {
        Ok("404") => NameState::Free,
        Ok("200") => NameState::Taken,
        _ => NameState::Unknown,
    }
}

impl Copper {
    /// Is one of the first start's screens over the window (also once the account is made)?
    pub fn onboarding(&self) -> bool {
        self.gate == Gate::Onboarding || (self.gate == Gate::Ready && matches!(self.onboard.step, Step::GitHub | Step::Backup))
    }

    pub fn onboard_go(&mut self, step: Step, window: &mut Window, cx: &mut Context<Self>) {
        self.onboard = Onboard { step, ..Default::default() };
        self.input.update(cx, |c, cx| c.clear(cx));
        self.display.update(cx, |c, cx| c.clear(cx));
        self.configure_inputs(cx);
        match step {
            Step::Create | Step::Backup => window.focus(&self.input.focus_handle(cx)),
            _ => window.focus(&self.focus),
        }
        cx.notify();
    }

    /// The username changed: check it once the typing stops.
    pub fn username_typed(&mut self, cx: &mut Context<Self>) {
        if self.gate != Gate::Onboarding || self.onboard.step != Step::Create {
            return;
        }
        let raw = self.input.read(cx).text().trim().trim_start_matches('@').to_lowercase();
        if !self.onboard.named {
            self.display.update(cx, |c, cx| c.set_text(&raw, cx));
        }
        self.onboard.asked += 1;
        self.onboard.near.clear();
        self.onboard.name = if raw.is_empty() {
            NameState::Empty
        } else if valid_username(&raw).is_none() {
            NameState::Bad
        } else {
            NameState::Checking
        };
        if self.onboard.name == NameState::Checking {
            let (n, tx) = (self.onboard.asked, self.tx.clone());
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(std::time::Duration::from_millis(400)).await;
                if !matches!(this.update(cx, |this, _| this.onboard.asked == n), Ok(true)) {
                    return;
                }
                std::thread::spawn(move || {
                    let state = check(&raw);
                    let _ = tx.unbounded_send(AppMsg::NameState(n, state, Vec::new()));
                    if state == NameState::Taken {
                        let free = near(&raw).into_iter().filter(|x| check(x) == NameState::Free).take(2).collect();
                        let _ = tx.unbounded_send(AppMsg::NameState(n, state, free));
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// The display name was typed by hand (or emptied: it follows the username again).
    pub fn display_typed(&mut self, cx: &mut Context<Self>) {
        let (user, shown) = (self.input.read(cx).text(), self.display.read(cx).text());
        if shown.trim() != user.trim().trim_start_matches('@').to_lowercase() {
            self.onboard.named = !shown.trim().is_empty();
        }
    }

    pub fn on_name_state(&mut self, n: u64, state: NameState, near: Vec<String>, cx: &mut Context<Self>) {
        if n == self.onboard.asked {
            self.onboard.name = state;
            self.onboard.near = near;
            cx.notify();
        }
    }

    pub fn take_username(&mut self, name: &str, cx: &mut Context<Self>) {
        self.input.update(cx, |c, cx| c.set_text(name, cx));
        self.username_typed(cx);
    }

    /// Create: the account now, its username once it is online.
    pub fn create_account(&mut self, cx: &mut Context<Self>) {
        let user = self.input.read(cx).text();
        let (Some(user), NameState::Free, false) = (valid_username(&user), self.onboard.name, self.onboard.busy) else {
            let why = match self.onboard.name {
                NameState::Taken => "that username is taken: choose another",
                NameState::Checking => "still checking the username",
                NameState::Unknown => "the name server does not answer: check the network",
                _ => "choose a username first",
            };
            return self.show_flash(why, cx);
        };
        let shown = Some(self.display.read(cx).text().trim().to_owned()).filter(|s| !s.is_empty()).unwrap_or_else(|| user.clone());
        match copper_jami::create_account(&shown) {
            Ok(_) => {
                self.onboard.busy = true;
                // Names are for good: a test profile never takes one.
                self.pending_username = (!own_profile()).then_some(user);
            }
            Err(e) => self.show_flash(format!("could not create the account: {e}"), cx),
        }
        cx.notify();
    }

    /// The account is open. One just made goes on with GitHub, the others go to Chats.
    pub fn onboard_opened(&mut self) {
        self.onboard = Onboard { step: if self.onboard.busy { Step::GitHub } else { Step::Welcome }, ..Default::default() };
    }

    /// GitHub linked: the badge, then the backup.
    pub fn onboard_linked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.github_publish(true, cx);
        self.onboard_go(Step::Backup, window, cx);
    }

    /// Back up now, with the typed password or none.
    pub fn onboard_backup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let password = self.input.read(cx).text();
        if let Some(why) = copper_backup::weak(&password).filter(|_| !password.is_empty()) {
            return self.show_flash(format!("password too weak: {why}, or leave it empty"), cx);
        }
        let account = crate::backup::Account {
            id: self.model.account.clone(),
            uri: self.model.me.clone(),
            label: if self.model.username.is_empty() { self.model.my_name.clone() } else { self.model.username.clone() },
        };
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let r = crate::backup::backup(&[account], &password, None).map_err(|e| format!("{e:#}"));
            let _ = tx.unbounded_send(AppMsg::BackupDone(false, r));
        });
        self.onboard_done(window, cx);
        self.show_flash("backing up…", cx);
    }

    /// To Chats.
    pub fn onboard_done(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel_github_signin(cx);
        self.onboard_go(Step::Welcome, window, cx);
        self.set_mode(Mode::Chat, window, cx);
    }

    pub fn onboard_github(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.need_github(After::First, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_names_are_ones_the_server_takes() {
        assert_eq!(near("ada").len(), 4);
        assert!(near(&"x".repeat(32)).iter().all(|n| n.len() <= 32));
        assert!(!near("ada").contains(&"ada".to_owned()));
    }
}
