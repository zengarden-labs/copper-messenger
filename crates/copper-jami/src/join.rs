//! A new device joins by scanning a code that a device with the account shows.
//!
//! Jami links the other way round only: the *new* device shows `jami-auth://…` and the old
//! one enters it. For "scan the QR on your computer" the new device therefore sends that
//! token itself: the code on the old device names its Jami id and a secret, and the new
//! device writes to it from a throw-away account. Jami connects only contacts, so the
//! message is the name in a contact request: that goes through the DHT, encrypted for the
//! account, from any network. The old device checks the secret, adds the device, and the
//! rest is Jami's own linking. Every Copper drops such a request without showing it
//! ([`is_join`]); the throw-away account is removed after.

use std::time::{Duration, Instant};

use anyhow::{bail, Result};

use crate::Event;

/// How the name in the request starts; its JSON follows.
const MARK: &str = "copper-join ";
const SCHEME: &str = "copper-join://";
/// How long a code is good for.
pub const GOOD_FOR: Duration = Duration::from_secs(120);

/// Is this contact request (its title) a device joining? Not one to show.
pub fn is_join(title: &str) -> bool {
    title.starts_with(MARK)
}

/// The code a device with the account shows: who to write to, and the secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Code {
    pub uri: String,
    pub secret: String,
}

impl Code {
    /// A new one for the account with this Jami id.
    pub fn new(uri: &str) -> Result<Code> {
        let mut b = [0u8; 16];
        use std::io::Read;
        std::fs::File::open("/dev/urandom")?.read_exact(&mut b)?;
        Ok(Code { uri: uri.trim_start_matches("ring:").trim_start_matches("jami:").to_owned(), secret: b.map(|x| format!("{x:02x}")).concat() })
    }

    pub fn parse(text: &str) -> Option<Code> {
        let (uri, secret) = text.trim().strip_prefix(SCHEME)?.split_once('/')?;
        let hex = |s: &str| s.bytes().all(|b| b.is_ascii_hexdigit());
        (uri.len() == 40 && hex(uri) && secret.len() == 32 && hex(secret)).then(|| Code { uri: uri.to_owned(), secret: secret.to_owned() })
    }

    /// The new device's token, if the request with this title is its and knows the secret.
    pub fn token(&self, title: &str) -> Option<String> {
        let v: serde_json::Value = serde_json::from_str(title.strip_prefix(MARK)?).ok()?;
        let token = v["token"].as_str().filter(|t| t.starts_with("jami-auth://"))?;
        (v["secret"].as_str() == Some(self.secret.as_str())).then(|| token.to_owned())
    }
}

impl std::fmt::Display for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{SCHEME}{}/{}", self.uri, self.secret)
    }
}

/// Where joining is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Looking for the device that showed the code.
    Finding,
    /// It answered: the account is on its way.
    Receiving,
    /// The account `0` is here.
    Done(String),
    /// Why it did not work, in words to show.
    Failed(String),
}

/// The new device's side. Feed it every event, and [`Join::tick`] about once a second.
pub struct Join {
    code: Code,
    account: String,
    helper: String,
    token: String,
    ready: bool,
    sent: Option<Instant>,
    started: Instant,
    pub step: Step,
}

impl Join {
    /// `extra`: settings for the accounts it makes (a phone's DHT proxy).
    pub fn start(code: Code, extra: &crate::Details) -> Result<Join> {
        let helper = crate::create_account_with("Copper", extra)?;
        let account = match crate::link_account_with(extra) {
            Ok(a) => a,
            Err(e) => {
                let _ = crate::remove_account(&helper);
                bail!(e)
            }
        };
        Ok(Join { code, account, helper, token: String::new(), ready: false, sent: None, started: Instant::now(), step: Step::Finding })
    }

    /// The two accounts being made: not for the interface to show.
    pub fn owns(&self, account: &str) -> bool {
        account == self.helper || (account == self.account && !matches!(self.step, Step::Done(_)))
    }

    pub fn on_event(&mut self, ev: &Event) {
        match ev {
            Event::Registration { account, state } if *account == self.helper && state == "REGISTERED" => self.ready = true,
            Event::DeviceAuth { account, state, detail } if *account == self.account => {
                let error = detail.get("error").cloned().unwrap_or_default();
                match *state {
                    crate::AUTH_TOKEN => self.token = detail.get("token").cloned().unwrap_or_default(),
                    crate::AUTH_AUTHENTICATING => {
                        self.step = Step::Receiving;
                        // Copper's accounts have no password of Jami's own. The scheme says
                        // nothing (libjami keeps a dangling view of it on the other side, and
                        // sends what it finds there): only a refusal does.
                        if detail.get("auth_error").is_none_or(|s| s.is_empty()) {
                            let _ = crate::provide_authentication(&self.account, "", "");
                        } else {
                            self.fail("This account has a Jami password: link it with the code instead.");
                        }
                    }
                    crate::AUTH_CONNECTING | crate::AUTH_IN_PROGRESS => self.step = Step::Receiving,
                    crate::AUTH_DONE if error.is_empty() => {
                        self.step = Step::Done(self.account.clone());
                        let _ = crate::remove_account(&self.helper);
                    }
                    crate::AUTH_DONE => self.fail(match error.as_str() {
                        "timeout" => "The code expired. Show a new one.",
                        "canceled" => "The other device cancelled.",
                        "network" => "The two devices could not connect.",
                        _ => "The account did not arrive. Try again with a new code.",
                    }),
                    _ => {}
                }
            }
            _ => {}
        }
        self.tick();
    }

    /// Sends the token (again every few seconds until the other device answers), and
    /// gives up in the end.
    pub fn tick(&mut self) {
        if self.step != Step::Finding {
            return;
        }
        if self.started.elapsed() > GOOD_FOR {
            self.fail("The device with the code did not answer. Check that Copper is open there, then show a new code.");
            return;
        }
        if self.ready && !self.token.is_empty() && self.sent.is_none_or(|s| s.elapsed() > Duration::from_secs(10)) {
            self.sent = Some(Instant::now());
            let body = serde_json::json!({"secret": self.code.secret, "token": self.token});
            let card = format!("BEGIN:VCARD\nVERSION:2.1\nFN:{MARK}{body}\nEND:VCARD");
            let _ = crate::call("sendTrustRequest", serde_json::json!([self.helper, self.code.uri, card]));
        }
    }

    fn fail(&mut self, why: &str) {
        self.step = Step::Failed(why.to_owned());
        self.clean();
    }

    /// Give up: nothing of it stays.
    pub fn cancel(mut self) {
        if !matches!(self.step, Step::Done(_)) {
            self.clean();
        }
    }

    fn clean(&mut self) {
        for a in [std::mem::take(&mut self.helper), std::mem::take(&mut self.account)] {
            if !a.is_empty() {
                let _ = crate::remove_account(&a);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_comes_back_and_only_its_secret_opens() {
        let uri = "a".repeat(40);
        let c = Code::new(&format!("ring:{uri}")).unwrap();
        assert_eq!(Code::parse(&c.to_string()), Some(c.clone()));
        assert_ne!(Code::new(&uri).unwrap().secret, c.secret);
        assert_eq!(Code::parse("jami-auth://x/1"), None);
        assert_eq!(Code::parse(&format!("copper-join://{uri}/short")), None);
        let msg = |secret: &str, token: &str| format!("{MARK}{}", serde_json::json!({"secret": secret, "token": token}));
        assert!(is_join(&msg("", "")) && !is_join("Joined"));
        assert_eq!(c.token(&msg(&c.secret, "jami-auth://t/1")).as_deref(), Some("jami-auth://t/1"));
        assert_eq!(c.token(&msg(&"0".repeat(32), "jami-auth://t/1")), None);
        assert_eq!(c.token(&msg(&c.secret, "http://x")), None);
    }
}
