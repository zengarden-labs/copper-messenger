//! The window's and the `copper` command's side of agents and AI providers.

use std::collections::HashMap;

use copper_quick::ipc::Reply;
use gpui::{Context, Focusable, Window};
use serde_json::json;

use crate::agents::{Agents, KINDS};
use crate::app::{AppMsg, Copper, Gate, Mode};
use crate::providers::{self, Provider};

/// What our devices say of the agents on them.
pub const AGENTS_MIME: &str = "application/x-copper-agents+json";

/// A line of an agent's card being written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Name,
    Description,
    Instructions,
    /// A new task: what in the input, when in the second field.
    Task,
}

/// An agent on another of our devices.
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize)]
pub struct Card {
    pub uri: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub state: String,
}

#[derive(Default)]
pub struct AgentUi {
    /// The kind being made ([`KINDS`]).
    pub making: Option<usize>,
    /// The provider and model for the new one.
    pub with: (String, String),
    pub edit: Option<(String, Field)>,
    /// The line of the card that is open: `provider`, `instructions`, `tasks`.
    pub open: String,
    /// This device's providers, as last looked.
    pub providers: Vec<Provider>,
    /// A local server being added: the address asked, its models.
    pub adding: bool,
    pub found: Option<(String, Vec<String>)>,
    pub busy: bool,
    /// What the provider said last: works, or not.
    pub note: Option<Result<String, String>>,
    /// Agents on our other devices, by device: its name and they.
    pub others: HashMap<String, (String, Vec<Card>)>,
}

/// What a thread about providers found.
#[derive(Debug)]
pub enum Found {
    Providers(Vec<Provider>),
    Models(String, Result<Vec<String>, String>),
    Added(Result<(Provider, f32), String>),
    Tested(Result<String, String>),
}

impl Copper {
    pub fn agents_tx(&self) -> crate::agents::Tx {
        let tx = self.tx.clone();
        std::sync::Arc::new(move |d| {
            let _ = tx.unbounded_send(AppMsg::Agent(d));
        })
    }

    pub fn load_agents(&mut self) {
        self.agents = Some(Agents::load(&self.model.account, &self.model.me, self.agents_tx()));
        self.agent_ui = AgentUi::default();
        self.look_providers();
    }

    pub fn look_providers(&self) {
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.unbounded_send(AppMsg::Providers(Found::Providers(providers::list())));
        });
    }

    /// Every half minute, and after what may have changed.
    pub fn agents_tick(&mut self) {
        let me = self.model.me.clone();
        if let Some(a) = self.agents.as_mut() {
            if a.state.owner_uri.is_empty() {
                a.state.owner_uri = me;
            }
            a.tick();
            if let Some(e) = a.error.take() {
                self.flash = Some((e, std::time::Instant::now()));
            }
        }
        self.sync_reporters();
        self.tell_newsroom(false);
        self.tell_agents(false);
    }

    /// Tell our other devices which agents live here: the phone lists them.
    pub fn tell_agents(&mut self, always: bool) {
        let Some(a) = self.agents.as_mut() else { return };
        if self.gate != Gate::Ready || !(std::mem::take(&mut a.changed) || always) {
            return;
        }
        let name = self.model.devices.get(&self.model.device).cloned().unwrap_or_default();
        let mut p = copper_jami::Details::new();
        p.insert(AGENTS_MIME.into(), json!({"device": self.model.device, "name": name, "agents": a.cards()}).to_string());
        let _ = copper_jami::send_account_message(&self.model.account, &self.model.me, &p, false);
    }

    pub fn on_agents_told(&mut self, json: &str) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return };
        let device = v["device"].as_str().unwrap_or("").to_owned();
        if device.is_empty() || device == self.model.device {
            return;
        }
        let cards: Vec<Card> = v["agents"].as_array().into_iter().flatten().filter_map(|a| serde_json::from_value(a.clone()).ok()).collect();
        self.agent_ui.others.insert(device, (v["name"].as_str().unwrap_or("").to_owned(), cards));
    }

    /// An agent of ours: here, @copper, or on another of our devices.
    pub fn is_our_agent(&self, uri: &str) -> bool {
        let uri = crate::model::bare_uri(uri);
        self.feed.as_ref().is_some_and(|a| !a.state.agent_uri.is_empty() && a.state.agent_uri == uri)
            || self.agents.as_ref().is_some_and(|a| a.by_uri(uri).is_some())
            || self.agent_ui.others.values().any(|(_, v)| v.iter().any(|a| a.uri == uri))
    }

    pub fn on_providers(&mut self, f: Found, cx: &mut Context<Self>) {
        let ui = &mut self.agent_ui;
        match f {
            Found::Providers(v) => {
                if !v.iter().any(|p| p.id == ui.with.0) {
                    if let Some(p) = v.first() {
                        ui.with = (p.id.clone(), if p.is_local() { p.model.clone() } else { "sonnet".into() });
                    }
                }
                ui.providers = v;
            }
            Found::Models(address, r) => {
                ui.busy = false;
                match r {
                    Ok(m) => ui.found = Some((address, m)),
                    Err(e) => ui.note = Some(Err(e)),
                }
            }
            Found::Added(r) => {
                ui.busy = false;
                match r {
                    Ok((p, took)) => {
                        ui.note = Some(Ok(format!("{} answered a test question in {took:.1} s", p.name())));
                        ui.adding = false;
                        ui.found = None;
                        self.look_providers();
                    }
                    Err(e) => ui.note = Some(Err(e)),
                }
            }
            Found::Tested(r) => {
                ui.busy = false;
                ui.note = Some(r);
            }
        }
        cx.notify();
    }

    fn provider_job(&mut self, job: impl FnOnce() -> Found + Send + 'static, cx: &mut Context<Self>) {
        self.agent_ui.busy = true;
        self.agent_ui.note = None;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.unbounded_send(AppMsg::Providers(job()));
        });
        cx.notify();
    }

    pub fn provider_form(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.agent_ui.adding = open;
        self.agent_ui.found = None;
        self.agent_ui.note = None;
        self.set_mode(if open { Mode::Provider } else { Mode::Chat }, window, cx);
        if open {
            self.input.update(cx, |c, cx| c.set_text("http://127.0.0.1:8080", cx));
        }
    }

    /// The address was typed: which models are there?
    pub fn provider_look(&mut self, cx: &mut Context<Self>) {
        match providers::address(&self.input.read(cx).text()) {
            Ok(a) => self.provider_job(move || Found::Models(a.clone(), providers::models(&a).map_err(|e| format!("{e:#}"))), cx),
            Err(e) => {
                self.agent_ui.note = Some(Err(e.to_string()));
                cx.notify();
            }
        }
    }

    pub fn provider_add(&mut self, model: String, cx: &mut Context<Self>) {
        let Some((address, _)) = self.agent_ui.found.clone() else { return };
        self.provider_job(move || Found::Added(providers::add(&address, &model).map_err(|e| format!("{e:#}"))), cx);
    }

    pub fn provider_test(&mut self, p: Provider, cx: &mut Context<Self>) {
        self.provider_job(
            move || {
                let mut q = p.clone();
                if !q.is_local() {
                    q.model = "haiku".into();
                }
                Found::Tested(providers::test(&q).map(|s| format!("{} works: it answered in {s:.1} s", p.name())).map_err(|e| format!("{}: {e:#}", p.name())))
            },
            cx,
        );
    }

    pub fn provider_remove(&mut self, id: &str, cx: &mut Context<Self>) {
        let used: Vec<String> = self.agents.iter().flat_map(|a| &a.state.agents).filter(|a| a.provider == id).map(|a| a.name.clone()).collect();
        if !used.is_empty() {
            return self.show_flash(format!("{} uses it: give it another AI provider first", used.join(", ")), cx);
        }
        if let Err(e) = providers::remove(id) {
            self.show_flash(e.to_string(), cx);
        }
        self.look_providers();
        cx.notify();
    }

    /// New agent, second step: a name and a description.
    pub fn agent_new(&mut self, kind: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.agent_ui.making = Some(kind);
        self.agent_ui.edit = None;
        self.set_mode(Mode::AgentText, window, cx);
        let about = format!("{}'s assistant", self.model.my_name);
        self.display.update(cx, |c, cx| c.set_text(if kind == 0 { &about } else { "" }, cx));
    }

    pub fn agent_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(kind), name, about) = (self.agent_ui.making, self.input.read(cx).text(), self.display.read(cx).text()) else { return };
        let (p, m) = self.agent_ui.with.clone();
        let Some(a) = self.agents.as_mut() else { return };
        match a.create(&name, &about, &p, &m, KINDS[kind].2) {
            Ok(id) => {
                self.agent_ui.making = None;
                self.set_mode(Mode::Chat, window, cx);
                if let Some(s) = self.settings.as_mut() {
                    s.pick = Some(id);
                }
                self.load_accounts();
                self.show_flash(format!("creating {}: it adds you in a moment", name.trim()), cx);
            }
            Err(e) => self.show_flash(format!("{e:#}"), cx),
        }
        cx.notify();
    }

    /// Open a line of the card to write in.
    pub fn agent_edit(&mut self, account: &str, f: Field, window: &mut Window, cx: &mut Context<Self>) {
        let Some(a) = self.agents.as_ref().and_then(|a| a.get(account)).cloned() else { return };
        self.agent_ui.edit = Some((account.to_owned(), f));
        self.agent_ui.making = None;
        self.set_mode(Mode::AgentText, window, cx);
        let text = match f {
            Field::Name => a.name,
            Field::Description => a.description,
            Field::Instructions => a.instructions,
            Field::Task => String::new(),
        };
        self.input.update(cx, |c, cx| c.set_text(&text, cx));
        self.display.update(cx, |c, cx| c.set_text(if f == Field::Task { "daily 07:00" } else { "" }, cx));
    }

    /// Enter in an agent's form.
    pub fn agent_submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.agent_ui.making.is_some() {
            if self.input.focus_handle(cx).is_focused(window) && self.display.read(cx).text().is_empty() {
                return window.focus(&self.display.focus_handle(cx));
            }
            return self.agent_create(window, cx);
        }
        let Some((id, f)) = self.agent_ui.edit.clone() else { return };
        let text = self.input.read(cx).text().trim().to_owned();
        let when = self.display.read(cx).text();
        let taken = |a: &Agents| a.find(&text).is_some_and(|o| o.account != id);
        let Some(a) = self.agents.as_mut() else { return };
        let r = match f {
            Field::Name if text.is_empty() => Err("an agent needs a name".to_owned()),
            Field::Name if taken(a) => Err(format!("there is already an agent named {text}")),
            Field::Name => Ok(a.edit(&id, |x| x.name = text)),
            Field::Description => Ok(a.edit(&id, |x| x.description = text)),
            Field::Instructions => Ok(a.edit(&id, |x| x.instructions = text)),
            Field::Task => a.add_task(&id, &when, &text).map(drop).map_err(|e| e.to_string()),
        };
        match r {
            Ok(()) => {
                self.agent_ui.edit = None;
                self.set_mode(Mode::Chat, window, cx);
                self.agents_tick();
            }
            Err(e) => self.show_flash(e, cx),
        }
        cx.notify();
    }

    pub fn agent_cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.agent_ui.edit = None;
        self.agent_ui.making = None;
        self.agent_ui.adding = false;
        self.set_mode(Mode::Chat, window, cx);
    }

    pub fn agent_change(&mut self, account: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut crate::agents::Agent)) {
        if let Some(a) = self.agents.as_mut() {
            a.edit(account, f);
        }
        self.agents_tick();
        cx.notify();
    }

    /// Two clicks: its account goes.
    pub fn agent_delete(&mut self, account: &str, cx: &mut Context<Self>) {
        let Some(name) = self.agents.as_ref().and_then(|a| a.get(account)).map(|a| a.name.clone()) else { return };
        if !self.armed(&format!("agent:{account}"), &format!("click again to delete {name}: its instructions and tasks go with it"), cx) {
            return;
        }
        if let Some(Err(e)) = self.agents.as_mut().map(|a| a.delete(account)) {
            self.show_flash(format!("{e:#}"), cx);
        }
        if let Some(s) = self.settings.as_mut() {
            s.pick = None;
        }
        self.tell_agents(true);
    }

    /// `copper agent …`.
    pub fn agent_request(&mut self, args: &[String], js: bool, cx: &mut Context<Self>) -> Reply {
        let err = |m: String| Reply::Error { message: m };
        let ok = |t: String| Reply::Text { text: t };
        let arg = |i: usize| args.get(i).map(String::as_str).unwrap_or("");
        let Some(ag) = self.agents.as_mut() else { return err("no account is open".into()) };
        let what = arg(0);
        if what == "list" {
            let v: Vec<serde_json::Value> = ag
                .state
                .agents
                .iter()
                .map(|a| {
                    json!({"name": a.name, "uri": a.uri, "description": a.description, "state": ag.state_of(a), "provider": a.provider, "model": a.model,
                    "instructions": a.instructions, "tasks": a.tasks.iter().map(|t| json!({"id": t.id, "what": t.what, "when": t.when.code(), "next": t.due(), "last": t.last, "result": t.result, "failed": t.failed})).collect::<Vec<_>>()})
                })
                .collect();
            if js {
                return ok(serde_json::to_string_pretty(&v).unwrap_or_default());
            }
            return ok(if ag.state.agents.is_empty() {
                "no agents here yet: copper agent new <name>".into()
            } else {
                ag.state.agents.iter().map(|a| format!("{} · {} · {} {} · {} tasks{}", a.name, ag.state_of(a), a.provider, a.model, a.tasks.len(), if a.description.is_empty() { String::new() } else { format!(" · {}", a.description) })).collect::<Vec<_>>().join("\n")
            });
        }
        if what == "new" {
            let (mut about, mut p, mut m, mut ins) = (String::new(), self.agent_ui.with.0.clone(), String::new(), KINDS[0].2.to_owned());
            for f in args[2.min(args.len())..].chunks(2) {
                let v = f.get(1).cloned().unwrap_or_default();
                match f[0].as_str() {
                    "--about" => about = v,
                    "--provider" => p = v,
                    "--model" => m = v,
                    "--instructions" => ins = v,
                    o => return err(format!("what is {o}? (--about, --provider, --model, --instructions)")),
                }
            }
            return match ag.create(arg(1), &about, &p, &m, &ins) {
                Ok(_) => {
                    self.load_accounts();
                    ok(format!("creating {}: it adds you in a moment", arg(1)))
                }
                Err(e) => err(format!("{e:#}")),
            };
        }
        let Some(a) = ag.find(arg(1)).cloned() else { return err(format!("no agent named {} here (copper agent list)", arg(1))) };
        let id = a.account.clone();
        let rest = args.get(3..).unwrap_or_default().join(" ");
        let r = match what {
            "pause" | "resume" => {
                ag.edit(&id, |x| x.paused = what == "pause");
                ok(format!("{} is {}", a.name, if what == "pause" { "paused" } else { "on" }))
            }
            "delete" => match ag.delete(&id) {
                Ok(()) => ok(format!("deleted {}", a.name)),
                Err(e) => err(format!("{e:#}")),
            },
            "set" => match arg(2) {
                "name" if rest.is_empty() || ag.find(&rest).is_some_and(|o| o.account != id) => err("that name is empty or taken".into()),
                "name" => {
                    ag.edit(&id, |x| x.name = rest.clone());
                    ok("saved".into())
                }
                "description" => {
                    ag.edit(&id, |x| x.description = rest.clone());
                    ok("saved".into())
                }
                "instructions" => {
                    ag.edit(&id, |x| x.instructions = rest.clone());
                    ok("saved".into())
                }
                "provider" => {
                    let Some(p) = providers::find(arg(3)) else { return err(format!("no AI provider {} on this device", arg(3))) };
                    let m = if arg(4).is_empty() { if p.is_local() { p.model.clone() } else { "sonnet".into() } } else { arg(4).to_owned() };
                    if !p.models().contains(&m) {
                        return err(format!("{} has no model {m} ({})", p.name(), p.models().join(", ")));
                    }
                    ag.edit(&id, |x| {
                        x.provider = p.id.clone();
                        x.model = m;
                    });
                    ok("saved".into())
                }
                _ => err("set what? name, description, instructions, provider".into()),
            },
            // `task <agent> add <when> <what>`.
            "task" => match (arg(2), arg(3)) {
                ("add", when) => match ag.add_task(&id, when, &args.get(4..).unwrap_or_default().join(" ")) {
                    Ok(t) => ok(format!("{}: {} · {}", t.id, t.when.words(), t.what)),
                    Err(e) => err(e.to_string()),
                },
                ("remove", t) if ag.remove_task(&id, t) => ok("removed".into()),
                ("run", t) if a.tasks.iter().any(|x| x.id == t) => {
                    ag.run_task(&id, t);
                    ok("running".into())
                }
                ("remove" | "run", t) => err(format!("no task {t}: {}", a.tasks.iter().map(|t| t.id.as_str()).collect::<Vec<_>>().join(", "))),
                _ => err("task add <when> <what>, task remove <id>, task run <id>".into()),
            },
            o => err(format!("copper agent {o}? (list, new, set, pause, resume, delete, task)")),
        };
        self.agents_tick();
        cx.notify();
        r
    }
}

/// `copper provider …`: about this device only, so it needs no window. The exit code.
pub fn provider_command(args: &[String]) -> i32 {
    let arg = |i: usize| args.get(i).map(String::as_str).unwrap_or("");
    let js = args.iter().any(|a| a == "--json");
    let r = match arg(0) {
        "" | "list" | "--json" => {
            let v = providers::list();
            Ok(if js {
                serde_json::to_string_pretty(&v).unwrap_or_default()
            } else if v.is_empty() {
                "no AI providers here: install Claude Code, or copper provider add <address>".into()
            } else {
                v.iter().map(|p| if p.is_local() { format!("{} · {} · {}", p.id, p.address, p.model) } else { format!("{} · Claude Code", p.id) }).collect::<Vec<_>>().join("\n")
            })
        }
        "add" => providers::add(arg(1), arg(2)).map(|(p, s)| format!("added {}: it answered a test question in {s:.1} s", p.id)),
        "remove" => providers::remove(arg(1)).map(|_| "removed".into()),
        "test" => providers::find(arg(1)).ok_or_else(|| anyhow::anyhow!("no AI provider {} here", arg(1))).and_then(|mut p| {
            if !p.is_local() {
                p.model = "haiku".into();
            }
            providers::test(&p).map(|s| format!("works: it answered in {s:.1} s"))
        }),
        o => Err(anyhow::anyhow!("copper provider {o}? (list, add <address> [model], remove <id>, test <id>)")),
    };
    match r {
        Ok(t) => {
            println!("{t}");
            0
        }
        Err(e) => {
            eprintln!("{e:#}");
            1
        }
    }
}
