//! What the window and the `copper` command do in the newsroom.

use copper_quick::ipc::Reply;
use gpui::{Context, Window};
use serde_json::json;

use super::editor;
use super::view::Write;
use crate::app::{Copper, Mode};

/// The newsroom as our other devices show it, and what they ask of it:
/// `{"do": …, "arg": …, "text": …}`, the words of `copper feed`.
pub const NEWSROOM_MIME: &str = "application/x-copper-newsroom+json";
pub const DO_MIME: &str = "application/x-copper-newsroom-do+json";

impl Copper {
    /// Tell our devices the newsroom when it changed (or `always`).
    pub fn tell_newsroom(&mut self, always: bool) {
        if self.gate != crate::app::Gate::Ready {
            return;
        }
        let Some(f) = self.feed.as_ref() else { return };
        let mut plan = f.state.plan.clone();
        // The pieces waiting stay here: only their headlines travel.
        plan.items.iter_mut().for_each(|a| a.card = None);
        let topics: Vec<_> = f.state.channels.iter().map(|c| json!({"id": c.id, "name": c.recipe.name, "on": c.on, "times": c.recipe.times})).collect();
        let name = self.model.devices.get(&self.model.device).cloned().unwrap_or_default();
        let v = json!({"name": name, "plan": plan, "interests": f.state.interests, "wishes": f.state.wishes, "a_day": f.state.a_day(), "topics": topics}).to_string();
        if v == self.feed_ui.told && !always {
            return;
        }
        let mut p = copper_jami::Details::new();
        p.insert(NEWSROOM_MIME.into(), v.clone());
        let _ = copper_jami::send_account_message(&self.model.account, &self.model.me, &p, false);
        self.feed_ui.told = v;
    }

    /// Another of our devices asked something of the editor here.
    pub fn newsroom_from_device(&mut self, json: &str, cx: &mut Context<Self>) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return };
        if self.feed.is_none() {
            return;
        }
        let s = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
        let what = s("do");
        match what.as_str() {
            "ask" => {}
            "topic" => {
                let t = s("arg");
                if !t.trim().is_empty() {
                    self.start_topics(vec![t], cx);
                }
            }
            "on" | "off" => {
                let id = s("arg");
                if let Some(f) = self.feed.as_mut().filter(|f| f.state.channel(&id).is_some()) {
                    f.set_on(&id, what == "on");
                }
            }
            w => {
                let _ = self.newsroom_request(w, &s("arg"), &s("text"), false, cx);
            }
        }
        self.tell_newsroom(true);
        cx.notify();
    }

    /// 0 everything, 1 stories and books, 2 the newsroom.
    pub fn feed_show(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.feed_ui.copper_open = false;
        self.feed_ui.catchup = false;
        self.feed_ui.book = None;
        self.feed_ui.write = None;
        self.feed_select(None, cx);
        self.feed_ui.stories = i == 1;
        self.feed_ui.newsroom = i == 2;
        if self.mode != Mode::Chat {
            self.set_mode(Mode::Chat, window, cx);
        }
        if i == 2 {
            self.look_providers();
        }
        cx.notify();
    }

    /// Open one of the newsroom's fields to write in, or close it.
    pub fn newsroom_write(&mut self, w: Option<Write>, window: &mut Window, cx: &mut Context<Self>) {
        self.feed_ui.write = w.clone();
        self.set_mode(if w.is_some() { Mode::Newsroom } else { Mode::Chat }, window, cx);
        if w == Some(Write::Wishes) {
            let text = self.feed.as_ref().map(|f| f.state.wishes.clone()).unwrap_or_default();
            self.input.update(cx, |c, cx| c.set_text(&text, cx));
        }
    }

    pub fn newsroom_submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).text().trim().to_owned();
        let Some(w) = self.feed_ui.write.clone() else { return };
        if w == Write::First {
            return self.feed_start(window, cx);
        }
        let Some(f) = self.feed.as_mut() else { return };
        let r = match &w {
            Write::Send => f.send_reporter(&text, "", 0),
            Write::Wishes => Ok(f.set_wishes(&text)),
            Write::Topic if text.is_empty() => Ok(()),
            Write::Topic => Ok(f.create(editor::starter(&text))),
            Write::Chapter(id) => f.add_chapter(id, &text),
            Write::First => Ok(()),
        };
        match r {
            Ok(()) => self.newsroom_write(None, window, cx),
            Err(e) => self.show_flash(e.to_string(), cx),
        }
        cx.notify();
    }

    /// "Start my feed": @copper, and a topic for each pick.
    pub fn feed_start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut topics: Vec<String> = editor::STARTERS.iter().map(|s| s.0.to_owned()).filter(|n| self.feed_ui.picks.contains(n)).collect();
        if self.mode == Mode::Newsroom {
            let own = self.input.read(cx).text().trim().to_owned();
            if !own.is_empty() {
                topics.push(own);
            }
        }
        if topics.is_empty() {
            return self.show_flash("pick a topic, or write your own", cx);
        }
        self.start_topics(topics, cx);
        self.feed_ui.picks.clear();
        self.newsroom_write(None, window, cx);
    }

    fn start_topics(&mut self, topics: Vec<String>, cx: &mut Context<Self>) {
        let local = self.agent_ui.providers.first().filter(|p| p.is_local()).map(|p| format!("local:{}", p.id));
        self.setup_copper(cx);
        if let Some(f) = self.feed.as_mut() {
            f.state.starters.extend(topics);
            // No Claude Code here: a local server reads, writes and answers.
            if let Some(m) = local {
                for r in [super::Role::Scout, super::Role::Writer, super::Role::Chat] {
                    f.state.roles.set(r, &m);
                }
            }
            f.save();
        }
    }

    pub fn book_set(&mut self, id: &str, book: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(f) = self.feed.as_mut() {
            f.set_book(id, book);
        }
        if !book && self.feed_ui.book.is_some() {
            self.feed_show(1, window, cx);
        }
        cx.notify();
    }

    /// An agent reads and writes a topic with its own provider (empty: @copper).
    pub fn set_reporter(&mut self, conv: &str, agent: &str, cx: &mut Context<Self>) {
        if let Some(f) = self.feed.as_mut() {
            if let Some(c) = f.state.channel_mut(conv) {
                c.reporter = agent.to_owned();
            }
            f.save();
        }
        self.sync_reporters();
        cx.notify();
    }

    /// Topics given to an agent think with what it has now.
    pub fn sync_reporters(&mut self) {
        let (Some(f), Some(ag)) = (self.feed.as_mut(), self.agents.as_ref()) else { return };
        let research = f.state.roles.research.clone();
        let mut changed = false;
        for c in &mut f.state.channels {
            let roles = match ag.get(&c.reporter) {
                Some(a) => {
                    let m = if a.provider == crate::providers::CLAUDE { a.model.clone() } else { format!("local:{}", a.provider) };
                    Some(super::Roles { scout: m.clone(), writer: m.clone(), chat: m, research: research.clone() })
                }
                None if !c.reporter.is_empty() => {
                    // The agent is gone: @copper again.
                    c.reporter.clear();
                    None
                }
                None => continue,
            };
            if c.recipe.roles != roles {
                c.recipe.roles = roles;
                changed = true;
            }
        }
        if changed {
            f.save();
        }
    }

    /// `copper feed plan|send|cancel|show|wishes|interests|keep|forget|a-day|book|timeline|chapter|start`.
    pub fn newsroom_request(&mut self, what: &str, arg: &str, text: &str, js: bool, cx: &mut Context<Self>) -> Option<Reply> {
        let ok = |s: &str| Some(Reply::Text { text: s.to_owned() });
        let err = |s: &str| Some(Reply::Error { message: s.to_owned() });
        if !["plan", "plan-now", "send", "cancel", "show", "wishes", "interests", "keep", "forget", "a-day", "book", "timeline", "chapter", "start"].contains(&what) {
            return None;
        }
        if what == "start" {
            if arg.is_empty() {
                return err("start with which topic?");
            }
            self.start_topics(vec![arg.to_owned()], cx);
            return ok("starting your feed: the first cards arrive in a few minutes");
        }
        let Some(f) = self.feed.as_mut() else { return err("the feed is not set up (copper feed start <topic>)") };
        let story = |f: &super::agent::Agent, n: &str| f.state.find_story(n).map(|s| s.card.story.clone());
        let r = match what {
            "plan" => {
                let p = &f.state.plan;
                if js {
                    return ok(&serde_json::to_string_pretty(&json!({"plan": p, "planning": f.planning, "a_day": f.state.a_day()})).unwrap_or_default());
                }
                let mut s = if p.note.is_empty() { "No plan yet (copper feed plan now)".to_owned() } else { format!("{} · {}", p.day, p.note) };
                for a in &p.items {
                    s += &format!("\n{}  {}: {} · {}{}", a.id, a.kind, a.what, a.state, if a.result.is_empty() { String::new() } else { format!(" · {}", a.result) });
                }
                return ok(&s);
            }
            "interests" => {
                if js {
                    return ok(&serde_json::to_string_pretty(&json!({"interests": f.state.interests, "wishes": f.state.wishes, "never": f.state.never})).unwrap_or_default());
                }
                let mut s = format!("wishes: {}", if f.state.wishes.is_empty() { "none" } else { &f.state.wishes });
                for i in &f.state.interests {
                    s += &format!("\n{}: {} · {}", i.kind, i.text, i.why);
                }
                return ok(&s);
            }
            "plan-now" => {
                f.make_plan();
                if f.planning { Ok("planning".to_owned()) } else { Err("the editor's model is not available on this device".to_owned()) }
            }
            "send" => f.send_reporter(arg, "", 0).map(|_| "sent".into()).map_err(|e| e.to_string()),
            "cancel" => f.cancel_assignment(arg).then(|| "cancelled".into()).ok_or("no such assignment waiting".into()),
            "show" => (f.show_piece(arg) || f.show_left_out(arg)).then(|| "it is in the feed".into()).ok_or("nothing waits with that id or address".into()),
            "wishes" => {
                f.set_wishes(arg);
                Ok("saved".into())
            }
            "keep" => f.keep_interest(arg).then(|| "kept".into()).ok_or("no such interest".into()),
            "forget" => f.forget_interest(arg).then(|| "forgotten".into()).ok_or("no such interest".into()),
            "a-day" => match arg.parse::<u32>() {
                Ok(n) if n <= 6 => {
                    f.set_a_day(n);
                    Ok(format!("{n} assignments a day"))
                }
                _ => Err("a number from 0 to 6".into()),
            },
            "book" | "timeline" => match story(f, arg) {
                Some(id) => {
                    f.set_book(&id, what == "book");
                    Ok(if what == "book" { "arranging it as a book".into() } else { "a timeline".into() })
                }
                None => Err("no such story".into()),
            },
            _ => match story(f, arg) {
                Some(id) => f.add_chapter(&id, text).map(|_| "planned: a reporter goes after it".into()).map_err(|e| e.to_string()),
                None => Err("no such book".into()),
            },
        };
        cx.notify();
        Some(match r {
            Ok(text) => Reply::Text { text },
            Err(message) => Reply::Error { message },
        })
    }
}
