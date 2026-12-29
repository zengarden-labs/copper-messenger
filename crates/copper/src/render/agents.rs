//! Settings › Agents: the agents, each with its card, and all tasks; and this device's AI
//! providers, for Settings › Devices.

use super::*;
use crate::agents::{Agent, KINDS};
use crate::agents_ui::Field;

/// The row of `Tasks`, in the list of agents.
pub(super) const TASKS: &str = "tasks";
const NEW: &str = "new";
const COPPER: &str = "copper";

impl Copper {
    fn state_color(t: &Theme, s: &str) -> Hsla {
        match s {
            "online" | "working" => t.green,
            "paused" => t.muted,
            _ => t.yellow,
        }
    }

    fn agent_row(&self, t: &Theme, key: &str, uri: &str, name: &str, state: &str, place: &str, on: bool, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        self.pick_row(t, SharedString::from(format!("set-agent-{key}")), key.to_owned(), on, cx)
            .h(px(48.))
            .child(avatar(t, self.model.avatars.get(uri).cloned(), uri, name, 28., None))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(div().truncate().text_color(if on { t.accent_text } else { t.text }).child(name.to_owned()))
                    .child(div().truncate().text_size(px(t.size - 2.)).text_color(Self::state_color(t, state)).child(if place.is_empty() { state.to_owned() } else { format!("{state} · {place}") })),
            )
    }

    pub(super) fn settings_agents(&self, t: &Theme, v: &SettingsView, cx: &mut Context<Self>) -> gpui::Div {
        let here = self.model.devices.get(&self.model.device).cloned().unwrap_or_default();
        let agents: Vec<Agent> = self.agents.as_ref().map(|a| a.state.agents.clone()).unwrap_or_default();
        let others: Vec<(String, crate::agents_ui::Card)> = self.agent_ui.others.values().flat_map(|(d, v)| v.iter().map(move |c| (d.clone(), c.clone()))).collect();
        let first = agents.first().map(|a| a.account.clone()).unwrap_or_else(|| if self.feed.is_some() { COPPER.into() } else { NEW.into() });
        let pick = v.pick.clone().filter(|p| [TASKS, NEW, COPPER].contains(&p.as_str()) || agents.iter().any(|a| a.account == *p) || others.iter().any(|(_, c)| c.uri == *p)).unwrap_or(first);
        let mut list = div();
        for a in &agents {
            let state = self.agents.as_ref().map(|x| x.state_of(a)).unwrap_or("");
            list = list.child(self.agent_row(t, &a.account, &a.uri, &a.name, state, &here, pick == a.account, cx));
        }
        if let Some(f) = &self.feed {
            let state = if f.thinking || !f.busy.is_empty() { "working" } else { "online" };
            list = list.child(self.agent_row(t, COPPER, &f.state.agent_uri, "@copper", state, "your feed's editor", pick == COPPER, cx));
        }
        for (device, c) in &others {
            list = list.child(self.agent_row(t, &c.uri, &c.uri, &c.name, &c.state, device, pick == c.uri, cx));
        }
        let plain = |key: &'static str, icon: Icon, label: &str, on: bool, cx: &mut Context<Self>| {
            self.pick_row(t, SharedString::from(format!("set-agent-{key}")), key.to_owned(), on, cx)
                .child(div().flex_none().text_color(t.muted).child(icon))
                .child(div().flex_1().text_color(if on { t.accent_text } else { t.text }).child(label.to_owned()))
        };
        list = list.child(plain(NEW, G_PLUS, "New agent", pick == NEW, cx)).child(plain(TASKS, G_CHECK, "All tasks", pick == TASKS, cx));
        let details = match pick.as_str() {
            NEW => self.agent_form(t, cx),
            TASKS => self.tasks_view(t, &agents, cx),
            COPPER => self.settings_copper(t, cx),
            p => match agents.iter().find(|a| a.account == p) {
                Some(a) => self.agent_card(t, a, &here, cx),
                None => {
                    let (d, c) = others.iter().find(|(_, c)| c.uri == p).cloned().unwrap_or_default();
                    div().child(title(t, c.name.clone(), 20.)).child(div().child(c.description.clone())).child(div().text_color(t.muted).child(format!("It lives on {d}: change it there.")))
                }
            },
        };
        self.two_columns(t, list, details)
    }

    /// The provider and model to think with, one choice for each.
    fn think_with(&self, t: &Theme, id: &str, now: (String, String), pick: impl Fn(&mut Copper, String, String, &mut Context<Copper>) + Clone + 'static, cx: &mut Context<Self>) -> gpui::Div {
        let mut row = div().flex().flex_wrap().gap(px(6.));
        for p in &self.agent_ui.providers {
            for m in p.models() {
                let on = now.0 == p.id && now.1 == m;
                let (pid, mm, pick) = (p.id.clone(), m.clone(), pick.clone());
                let label = if p.is_local() { p.name() } else { format!("Claude · {m}") };
                row = row.child(choice(SharedString::from(format!("{id}-{}-{m}", p.id)), &label, t, on).on_click(cx.listener(move |this, _, _, cx| pick(this, pid.clone(), mm.clone(), cx))));
            }
        }
        if self.agent_ui.providers.is_empty() {
            row = row.child(div().text_color(t.yellow).child("No AI provider here yet."));
        }
        row.child(button(SharedString::from(format!("{id}-add")), G_PLUS, "add one", t, false).on_click(cx.listener(|this, _, window, cx| {
            this.open_settings_at(6, cx);
            this.provider_form(true, window, cx)
        })))
    }

    fn agent_form(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let label = |s: &str| div().pt(px(6.)).font_weight(FontWeight::SEMIBOLD).child(s.to_owned());
        let Some(kind) = self.agent_ui.making else {
            let mut d = div().child(title(t, "New agent", 20.));
            for (i, (name, about, _)) in KINDS.iter().enumerate() {
                let edge = t.edge;
                d = d.child(
                    div()
                        .id(SharedString::from(format!("agent-kind-{i}")))
                        .px(px(14.))
                        .py(px(10.))
                        .bg(t.raised)
                        .hover(move |d| d.bg(edge))
                        .cursor_pointer()
                        .child(div().font_weight(FontWeight::SEMIBOLD).text_color(t.bright).child(name.to_string()))
                        .child(div().text_color(t.muted).child(about.to_string()))
                        .on_click(cx.listener(move |this, _, window, cx| this.agent_new(i, window, cx))),
                );
            }
            return d.child(div().text_color(t.muted).text_size(px(t.size - 1.)).child("For news, start your feed: its editor and reporters are agents too."));
        };
        div()
            .child(title(t, format!("New {}", KINDS[kind].0.to_lowercase().replace("blank", "agent")), 20.))
            .child(label("Name"))
            .child(self.input.clone())
            .child(label("Description"))
            .child(self.display.clone())
            .child(label("AI provider"))
            .child(self.think_with(t, "new", self.agent_ui.with.clone(), |this, p, m, cx| {
                this.agent_ui.with = (p, m);
                cx.notify();
            }, cx))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .pt(px(8.))
                    .child(button("agent-back", G_BACK, "back", t, false).on_click(cx.listener(|this, _, window, cx| this.agent_cancel(window, cx))))
                    .child(div().flex_1())
                    .child(primary("agent-make", G_CHECK, "create", t).on_click(cx.listener(|this, _, window, cx| this.agent_create(window, cx)))),
            )
            .child(div().text_color(t.muted).text_size(px(t.size - 1.)).child("Instructions and tasks are in its card."))
    }

    /// The open form under a line of the card.
    fn agent_field(&self, t: &Theme, save: &str, second: bool, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .pb(px(10.))
            .child(self.input.clone())
            .when(second, |d| d.child(div().text_color(t.muted).child("When: daily 07:00 · mon,thu 09:00 · once 2027-01-28 09:00")).child(self.display.clone()))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(primary("agent-save", G_CHECK, save, t).on_click(cx.listener(|this, _, window, cx| this.agent_submit(window, cx))))
                    .child(button("agent-no", G_TIMES, "cancel", t, false).on_click(cx.listener(|this, _, window, cx| this.agent_cancel(window, cx)))),
            )
    }

    fn agent_card(&self, t: &Theme, a: &Agent, here: &str, cx: &mut Context<Self>) -> gpui::Div {
        let state = self.agents.as_ref().map(|x| x.state_of(a)).unwrap_or("");
        let editing = self.agent_ui.edit.as_ref().filter(|(id, _)| *id == a.account).map(|(_, f)| *f).filter(|_| self.mode == Mode::AgentText);
        let line = |id: &str, key: &str, value: String, open: bool| {
            let hover = t.raised;
            div()
                .id(SharedString::from(format!("agent-{id}")))
                .flex()
                .items_center()
                .gap(px(10.))
                .min_h(px(44.))
                .px(px(6.))
                .border_t_1()
                .border_color(t.hair)
                .cursor_pointer()
                .hover(move |d| d.bg(hover))
                .child(div().w(px(120.)).flex_none().text_color(t.muted).child(key.to_owned()))
                .child(div().flex_1().min_w(px(0.)).truncate().child(value))
                .child(div().flex_none().text_color(t.muted).child(if open { "▾" } else { "▸" }))
        };
        let edit = |row: gpui::Stateful<gpui::Div>, f: Field, cx: &mut Context<Self>| {
            let id = a.account.clone();
            row.on_click(cx.listener(move |this: &mut Copper, _: &gpui::ClickEvent, window: &mut Window, cx: &mut Context<Copper>| {
                if this.agent_ui.edit == Some((id.clone(), f)) && this.mode == Mode::AgentText {
                    this.agent_cancel(window, cx)
                } else {
                    this.agent_ui.open.clear();
                    this.agent_edit(&id, f, window, cx)
                }
            }))
        };
        let toggle = |row: gpui::Stateful<gpui::Div>, what: &'static str, cx: &mut Context<Self>| {
            row.on_click(cx.listener(move |this: &mut Copper, _: &gpui::ClickEvent, window: &mut Window, cx: &mut Context<Copper>| {
                let open = this.agent_ui.open == what;
                this.agent_cancel(window, cx);
                this.agent_ui.open = if open { String::new() } else { what.to_owned() };
                cx.notify();
            }))
        };
        let open = self.agent_ui.open.as_str();
        let provider = self.agent_ui.providers.iter().find(|p| p.id == a.provider);
        let today = crate::feed::usage_since(&self.model.account, crate::feed::today_start());
        let (calls, _, _, _) = crate::feed::totals(today.iter().filter(|u| u.channel == format!("agent:{}", a.account)));
        let short = |s: &str, none: &str| if s.is_empty() { none.to_owned() } else { s.lines().next().unwrap_or("").to_owned() };
        let (acc, acc2, acc3, chat) = (a.account.clone(), a.account.clone(), a.account.clone(), a.uri.clone());
        let armed = self.is_armed(&format!("agent:{}", a.account));
        let paused = a.paused;
        div()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(avatar(t, self.model.avatars.get(&a.uri).cloned(), &a.uri, &a.name, 40., None))
                    .child(div().flex_1().min_w(px(0.)).child(title(t, a.name.clone(), 20.)).child(div().text_color(Self::state_color(t, state)).child(format!("{state} · {here}"))))
                    .child(button("agent-write", G_COMMENT, "write to it", t, false).on_click(cx.listener(move |this, _, window, cx| {
                        let conv = this.model.conversations.values().find(|c| c.peers.len() == 1 && crate::model::bare_uri(&c.peers[0]) == chat).map(|c| c.id.clone());
                        match conv {
                            Some(c) => {
                                this.set_tab(Tab::Chats, window, cx);
                                this.select(c, cx)
                            }
                            None => this.show_flash("it is still adding you: a moment", cx),
                        }
                    }))),
            )
            .child(edit(line("name", "Name", a.name.clone(), editing == Some(Field::Name)), Field::Name, cx))
            .when(editing == Some(Field::Name), |d| d.child(self.agent_field(t, "save", false, cx)))
            .child(edit(line("about", "Description", short(&a.description, "none"), editing == Some(Field::Description)), Field::Description, cx))
            .when(editing == Some(Field::Description), |d| d.child(self.agent_field(t, "save", false, cx)))
            .child(
                toggle(line("provider", "AI provider", format!("{} · {}", provider.map(|p| p.name()).unwrap_or_else(|| format!("{} (not here)", a.provider)), a.model), open == "provider"), "provider", cx),
            )
            .when(open == "provider", |d| {
                d.child(
                    self.think_with(t, "card", (a.provider.clone(), a.model.clone()), move |this, p, m, cx| {
                        this.agent_change(&acc, cx, |a| {
                            a.provider = p;
                            a.model = m;
                        })
                    }, cx)
                    .pb(px(10.)),
                )
            })
            .child(edit(line("instructions", "Instructions", short(&a.instructions, "none"), editing == Some(Field::Instructions)), Field::Instructions, cx))
            .when(editing == Some(Field::Instructions), |d| {
                let d = d.child(self.agent_field(t, "save", false, cx));
                let mut old = div().flex().flex_col();
                for (i, o) in a.history.iter().enumerate().rev().take(5) {
                    let (id, text) = (a.account.clone(), o.text.clone());
                    old = old.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .py(px(4.))
                            .child(div().flex_none().text_color(t.muted).child(crate::feed::day(o.at)))
                            .child(div().flex_1().min_w(px(0.)).truncate().child(short(&o.text, "(empty)")))
                            .child(text_button(SharedString::from(format!("agent-restore-{i}")), "restore", t.accent_text).on_click(cx.listener(move |this, _, window, cx| {
                                let text = text.clone();
                                this.agent_change(&id, cx, |a| a.instructions = text);
                                this.agent_cancel(window, cx);
                            }))),
                    );
                }
                d.when(!a.history.is_empty(), |d| d.child(caption(t, "earlier versions")).child(old))
            })
            .child(toggle(line("tasks", "Tasks", match a.tasks.as_slice() { [] => "none".into(), [one] => one.what.clone(), [one, rest @ ..] => format!("{} · {} more", one.what, rest.len()) }, open == "tasks" || editing == Some(Field::Task)), "tasks", cx))
            .when(open == "tasks" || editing == Some(Field::Task), |d| {
                let d = d.children(a.tasks.iter().map(|x| self.task_row(t, a, x, false, cx)));
                if editing == Some(Field::Task) {
                    d.child(self.agent_field(t, "create task", true, cx))
                } else {
                    d.child(div().flex().pb(px(10.)).child(edit(button("agent-task-new", G_PLUS, "new task", t, false), Field::Task, cx)))
                }
            })
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .pt(px(12.))
                    .border_t_1()
                    .border_color(t.hair)
                    .child(button("agent-pause", if paused { G_PLAY } else { G_PAUSE }, if paused { "resume" } else { "pause" }, t, false).on_click(cx.listener(move |this, _, _, cx| this.agent_change(&acc2, cx, |a| a.paused = !paused))))
                    .child(button("agent-delete", G_TRASH, if armed { "delete? click again" } else { "delete" }, t, false).text_color(if armed { t.red } else { t.text }).on_click(cx.listener(move |this, _, _, cx| this.agent_delete(&acc3, cx)))),
            )
            .child(div().text_color(t.muted).text_size(px(t.size - 1.)).child(match calls {
                0 => "Nothing done yet today.".to_owned(),
                1 => "Today: 1 answer or task.".to_owned(),
                n => format!("Today: {n} answers and tasks."),
            }))
    }

    fn task_row(&self, t: &Theme, a: &Agent, x: &crate::agents::Task, who: bool, cx: &mut Context<Self>) -> gpui::Div {
        let running = self.agents.as_ref().is_some_and(|g| g.working.contains(&format!("{}/{}", a.account, x.id)));
        let state = if running {
            ("running".to_owned(), t.green)
        } else if x.failed {
            (format!("failed: {}", x.result), t.red)
        } else if x.last > 0 {
            (format!("{} · {}", crate::feed::day(x.last), x.result), t.muted)
        } else {
            ("not run yet".to_owned(), t.muted)
        };
        let (acc, id, acc2, id2) = (a.account.clone(), x.id.clone(), a.account.clone(), x.id.clone());
        let when = if x.due().is_none() { "done".to_owned() } else { x.when.words() };
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .py(px(6.))
            .when(who, |d| d.border_t_1().border_color(t.hair).child(avatar(t, self.model.avatars.get(&a.uri).cloned(), &a.uri, &a.name, 28., None)))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(div().truncate().child(x.what.clone()))
                    .child(div().truncate().text_size(px(t.size - 1.)).text_color(t.muted).child(if who { format!("{} · {when}", a.name) } else { when }))
                    .child(div().truncate().text_size(px(t.size - 1.)).text_color(state.1).child(state.0)),
            )
            .child(button(SharedString::from(format!("task-run-{}-{}", a.account, x.id)), G_PLAY, "", t, false).tooltip(tip(t, "do it now")).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(g) = this.agents.as_mut() {
                    g.run_task(&acc, &id);
                }
                cx.notify();
            })))
            .child(button(SharedString::from(format!("task-del-{}-{}", a.account, x.id)), G_TIMES, "", t, false).tooltip(tip(t, "remove the task")).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(g) = this.agents.as_mut() {
                    g.remove_task(&acc2, &id2);
                }
                this.show_flash("task removed", cx);
            })))
    }

    fn tasks_view(&self, t: &Theme, agents: &[Agent], cx: &mut Context<Self>) -> gpui::Div {
        let mut all: Vec<(&Agent, &crate::agents::Task)> = agents.iter().flat_map(|a| a.tasks.iter().map(move |x| (a, x))).collect();
        all.sort_by_key(|(_, x)| x.due().unwrap_or(i64::MAX));
        div()
            .child(title(t, "Tasks", 20.))
            .children(all.iter().map(|(a, x)| self.task_row(t, a, x, true, cx)).collect::<Vec<_>>())
            .child(div().text_color(t.muted).child(if all.is_empty() {
                "No tasks yet. Ask an agent in chat, “every Monday at 9, look for…”, or add one in its card."
            } else {
                "Add one in an agent's card, or just ask in chat: “every Monday at 9, look for…”."
            }))
    }

    /// This device's AI providers, and adding one.
    pub(super) fn providers_group(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let ui = &self.agent_ui;
        let quiet = |s: String| div().text_color(t.muted).text_size(px(t.size - 1.)).child(s);
        let mut d = div().flex().flex_col().gap(px(6.)).child(caption(t, "AI providers").pt(px(S2)));
        for p in &ui.providers {
            let users: Vec<String> = self.agents.iter().flat_map(|a| &a.state.agents).filter(|a| a.provider == p.id).map(|a| a.name.clone()).chain((!p.is_local() && self.feed.is_some()).then(|| "your feed".to_owned())).collect();
            let used = if users.is_empty() { String::new() } else { format!(" · used by {}", users.join(", ")) };
            let (q, id) = (p.clone(), p.id.clone());
            d = d.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().text_color(t.green).child("✓"))
                    .child(div().flex_1().min_w(px(0.)).child(div().child(p.name())).child(quiet(format!("{}{used}", if p.is_local() { format!("{} · {}", p.address.trim_start_matches("http://"), p.model) } else { "installed here".to_owned() }))))
                    .child(button(SharedString::from(format!("prov-test-{}", p.id)), G_BOLT, "", t, false).tooltip(tip(t, "ask it a test question")).on_click(cx.listener(move |this, _, _, cx| this.provider_test(q.clone(), cx))))
                    .when(p.is_local(), |d| d.child(button(SharedString::from(format!("prov-del-{}", p.id)), G_TIMES, "", t, false).tooltip(tip(t, "remove it")).on_click(cx.listener(move |this, _, _, cx| this.provider_remove(&id, cx))))),
            );
        }
        if ui.adding && self.mode == Mode::Provider {
            d = d
                .child(title(t, "Local server", 16.))
                .child(quiet("llama.cpp, Ollama or anything OpenAI-compatible. Its address:".into()))
                .child(self.input.clone());
            d = match &ui.found {
                Some((_, models)) => d.child(div().child("Model")).child(div().flex().flex_wrap().gap(px(6.)).children(models.iter().enumerate().map(|(i, m)| {
                    let mm = m.clone();
                    choice(SharedString::from(format!("prov-model-{i}")), m, t, false).on_click(cx.listener(move |this, _, _, cx| this.provider_add(mm.clone(), cx)))
                }))),
                None => d,
            };
            d = d
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .when(ui.found.is_none(), |d| d.child(primary("prov-look", G_SEARCH, "find its models", t).on_click(cx.listener(|this, _, _, cx| this.provider_look(cx)))))
                        .child(button("prov-cancel", G_TIMES, "cancel", t, false).on_click(cx.listener(|this, _, window, cx| this.provider_form(false, window, cx)))),
                )
                .child(quiet("Private: what agents read with it stays on this device.".into()));
        } else {
            d = d.child(div().flex().child(button("prov-add", G_PLUS, "add an AI provider", t, false).on_click(cx.listener(|this, _, window, cx| this.provider_form(true, window, cx)))));
        }
        d.when(ui.busy, |d| d.child(quiet("asking it…".into()))).children(ui.note.as_ref().map(|n| match n {
            Ok(s) => div().text_color(t.green).child(format!("✓ {s}")),
            Err(s) => div().text_color(t.red).child(sentence(s)),
        }))
    }
}
