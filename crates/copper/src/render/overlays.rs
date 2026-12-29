//! Settings, the profile and the drawing tool (with Turtle!).

use super::*;

impl Copper {
    /// Settings, as a page in place of the list and the conversation: the sections on the
    /// left, the chosen one on the right, one line for each setting.
    pub(super) fn settings_page(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let v = self.settings.clone()?;
        let title = |text: &str| super::title(t, text.to_owned(), 22.).pb(px(S3));
        let note = |text: &str| div().max_w(px(680.)).pt(px(10.)).text_size(px(t.size - 1.)).text_color(t.muted).child(text.to_owned());
        let narrow = self.narrow;
        let label = |text: &str| div().when(!narrow, |d| d.w(px(170.))).flex_none().text_color(t.text).child(sentence(text));
        let row = |l: gpui::Div, chips: gpui::Div| {
            div()
                .flex()
                .when(narrow, |d| d.flex_col())
                .when(!narrow, |d| d.items_center())
                .gap(px(if narrow { S1 } else { S3 }))
                .min_h(px(48.))
                .py(px(6.))
                .border_b_1()
                .border_color(t.hair)
                .child(l)
                .child(chips.flex().flex_wrap().gap(px(6.)).flex_1().min_w(px(0.)))
        };
        // A row of choices; `pick` runs with the chosen value.
        fn chips(t: &Theme, cx: &mut Context<Copper>, id: &str, options: Vec<(String, String)>, current: &str, pick: fn(&mut Copper, &str, &mut Context<Copper>)) -> gpui::Div {
            let mut d = div();
            for (i, (value, text)) in options.into_iter().enumerate() {
                let on = value == current;
                d = d.child(choice(SharedString::from(format!("{id}-{i}")), &text, t, on).on_click(cx.listener(move |this, _, _, cx| pick(this, &value, cx))));
            }
            d
        }
        let idx = |i: usize| v.current.get(i).copied().unwrap_or(0).to_string();
        let devices = |list: &[String]| list.iter().enumerate().map(|(i, n)| (i.to_string(), if n.is_empty() { format!("device {i}") } else { n.clone() })).collect::<Vec<_>>();
        let processing = vec![("auto".to_owned(), "auto".to_owned()), ("audioProcessor".into(), "Jami's".into()), ("system".into(), "system".into()), ("none".into(), "off".into())];
        let size_now = v.camera_settings.get("size").cloned().unwrap_or_default();
        let rate_now = v.camera_settings.get("rate").cloned().unwrap_or_default();
        let rates: Vec<(String, String)> = v
            .sizes
            .iter()
            .find(|(s, _)| *s == size_now)
            .map(|(_, r)| r.iter().map(|x| (x.clone(), format!("{} fps", x.split('.').next().unwrap_or(x)))).collect())
            .unwrap_or_default();
        let page = div().flex().flex_col();
        let content = match v.section {
            8 => page.child(title("Appearance")).child(self.settings_appearance(t, cx)),
            9 => page.child(title("Keys")).child(self.keys_body(t)),
            5 => page.child(title("Account")).child(self.settings_accounts(t, &v, cx)),
            6 => page.child(title("Devices")).child(self.settings_devices(t, &v, cx)),
            7 => page.child(title("Agents")).child(self.settings_agents(t, &v, cx)),
            1 => page
                .child(title("Audio"))
                .child(row(label("microphone"), chips(t, cx, "ain", devices(&v.inputs), &idx(1), |j, x, cx| j.set_audio("input", x.parse().unwrap_or(0), cx))))
                .child(row(label("speakers"), chips(t, cx, "aout", devices(&v.outputs), &idx(0), |j, x, cx| j.set_audio("output", x.parse().unwrap_or(0), cx))))
                .child(row(label("ringtone on"), chips(t, cx, "aring", devices(&v.outputs), &idx(2), |j, x, cx| j.set_audio("ringtone", x.parse().unwrap_or(0), cx))))
                .child(row(label("noise removal"), chips(t, cx, "ns", processing.clone(), &v.noise, |j, x, cx| j.set_processing("noise", x, cx))))
                .child(row(label("echo removal"), chips(t, cx, "ec", processing, &v.echo, |j, x, cx| j.set_processing("echo", x, cx))))
                .child(row(
                    label("auto gain"),
                    chips(t, cx, "agc", vec![("on".into(), "on".into()), ("off".into(), "off".into())], if v.agc { "on" } else { "off" }, |j, x, cx| j.set_processing("agc", x, cx)),
                ))
                .child(row(
                    label("voice messages"),
                    chips(
                        t,
                        cx,
                        "tr",
                        vec![("".into(), "superwhisper offline".into()), ("superwhisper".into(), "superwhisper, any mode".into()), ("off".into(), "off".into())],
                        &self.quick.transcribe,
                        |j, x, cx| j.set_transcribe(x, cx),
                    ),
                ))
                .child(row(
                    label("this device"),
                    chips(
                        t,
                        cx,
                        "trole",
                        vec![("".into(), "transcribes for itself".into()), ("all".into(), "for all my devices".into()), ("off".into(), "does not transcribe".into())],
                        &self.quick.transcriber,
                        |j, x, cx| j.set_transcriber(x, cx),
                    ),
                ))
                .child(note(
                    self.transcription_devices().iter().map(|(n, r, e)| format!("{n}: {r} · {e}")).collect::<Vec<_>>().join("\n").as_str(),
                ))
                .child(row(
                    label("my voice messages"),
                    chips(
                        t,
                        cx,
                        "trsend",
                        vec![("on".into(), "send the transcript with them".into()), ("off".into(), "send them alone".into())],
                        if self.quick.send_transcripts { "on" } else { "off" },
                        |j, x, cx| j.set_send_transcripts(x == "on", cx),
                    ),
                ))
                .child(note("New voice and video messages are transcribed as they arrive; older ones with cc. A device that transcribes for all your devices (an always-on one) does every conversation and brings the words to your other devices; your own voice messages then get their transcript attached even when sent from the phone. The transcript you send goes as a reply starting with 📝: every Jami app shows it, Copper shows it under the message."))
                .child(note(match crate::media::transcriber(&self.quick.transcribe) {
                    Some(_) if self.quick.transcribe.is_empty() => "Voice messages are transcribed with Superwhisper, which is set to work offline: they stay on this machine. Language: Superwhisper's (automatic by default).",
                    Some(_) => "Transcripts are made by Superwhisper in the mode it is set to: in a cloud mode the voice message leaves this machine.",
                    None if self.quick.transcribe == "off" => "Voice messages are not transcribed.",
                    None if crate::media::installed("superwhisper") => "Superwhisper is set to a cloud mode: choose \"superwhisper, any mode\" to use it anyway, or set it to work offline.",
                    None => "Superwhisper is not installed, so voice messages are not transcribed.",
                }))
                .child(note("Devices and sound processing apply to the next call.")),
            2 => page
                .child(title("Video"))
                .when(v.cameras.is_empty(), |d| d.child(div().py(px(3.)).text_color(t.muted).child("no camera found")))
                .when(!v.cameras.is_empty(), |d| {
                    d.child(row(label("camera"), chips(t, cx, "cam", v.cameras.iter().map(|c| (c.clone(), c.clone())).collect(), &v.camera, |j, x, cx| j.set_camera(x, cx))))
                        .child(row(label("resolution"), chips(
                            t,
                            cx,
                            "size",
                            // A size the GPU cannot take is marked: the call is then encoded in
                            // software (copper_jami::gpu_size, D-35).
                            v.sizes.iter().take(8).map(|(s, _)| (s.clone(), if copper_jami::gpu_size(s) { s.clone() } else { format!("{s} · software") })).collect(),
                            &size_now,
                            |j, x, cx| j.set_camera_mode(Some(x), None, cx),
                        )))
                        .child(row(label("frame rate"), chips(t, cx, "rate", rates, &rate_now, |j, x, cx| j.set_camera_mode(None, Some(x), cx))))
                        .child(note(if size_now.is_empty() || copper_jami::gpu_size(&size_now) {
                            "Video is encoded by the graphics card at this resolution. Resolutions marked software are encoded by the processor instead: slower and heavier on the battery (this Jami version's graphics-card encoder sends nothing at sizes that are not multiples of 8)."
                        } else {
                            "This resolution is encoded by the processor (software): slower and heavier on the battery. Pick one without the software mark to use the graphics card (this Jami version's graphics-card encoder sends nothing at sizes that are not multiples of 8)."
                        }))
                })
                .child(row(
                    label("call quality"),
                    chips(
                        t,
                        cx,
                        "vq",
                        vec![("auto".into(), "auto".into()), ("low".into(), "low · 0.5 Mb/s".into()), ("medium".into(), "medium · 1.5".into()), ("high".into(), "high · 4".into())],
                        &self.quick.video_quality,
                        |j, x, cx| j.set_video_quality(x, cx),
                    ),
                ))
                .child(note("Auto lets Jami adapt the bitrate; the others fix it.")),
            3 => page
                .child(title("Desktop share"))
                .child(row(
                    label("frame rate"),
                    chips(t, cx, "sfps", vec![("30".into(), "30 fps · lighter".into()), ("60".into(), "60 fps · smoother".into())], &self.quick.share_fps.to_string(), |j, x, cx| {
                        j.set_share_fps(x.parse().unwrap_or(60), cx)
                    }),
                ))
                .child(note("Applies to the next Copper share. Screenshots of a share go to ~/Pictures/copper.")),
            _ => page
                .child(title("About"))
                .child(row(
                    label("Copper"),
                    div().items_center().child(div().text_color(t.bright).child(format!("v{}", copper_quick::version::pretty(env!("CARGO_PKG_VERSION"))))).when(!self.update_note.is_empty(), |d| {
                        d.child(div().text_color(if self.update.is_some() { t.accent_text } else { t.muted }).child(format!("· {}", self.update_note)))
                    }),
                ))
                .child(row(
                    label("updates"),
                    div()
                        .when_some(self.update.clone(), |d, v| {
                            d.child(
                                primary("about-update", G_DOWNLOAD, &if self.updating { "installing…".to_owned() } else { format!("update to {} and restart", copper_quick::version::pretty(&v)) }, t)
                                    .on_click(cx.listener(|this, _, _, cx| this.update_now(cx))),
                            )
                        })
                        .child(button("about-check", G_UNDO, "check now", t, false).on_click(cx.listener(|this, _, _, cx| this.check_updates(true, cx)))),
                ))
                .child(row(
                    label("channel"),
                    chips(t, cx, "chan", vec![("off".into(), "stable releases only".into()), ("on".into(), "pre-releases too".into())], if self.quick.prereleases { "on" } else { "off" }, |j, x, cx| {
                        j.set_prereleases(x == "on", cx)
                    }),
                ))
                .child(row(
                    label("window ✕"),
                    chips(t, cx, "closeq", vec![("off".into(), "hides it, Copper stays in the bar".into()), ("on".into(), "quits Copper".into())], if self.quick.close_quits { "on" } else { "off" }, |j, x, cx| {
                        j.set_close_quits(x == "on", cx)
                    }),
                ))
                .child(row(label("account"), div().child(div().pt(px(4.)).child(format!("{} · libjami {}", if self.model.my_name.is_empty() { "jami" } else { &self.model.my_name }, self.model.account)))))
                .child(note(if Copper::installed_with_mise() {
                    "Copper looks for releases on GitHub every six hours. An update is installed with mise, then Copper restarts."
                } else {
                    "Copper looks for releases on GitHub every six hours. This copy was not installed with mise, so it shows the command instead of updating itself."
                }))
                .child(note("Settings are kept in ~/.config/copper/quick.toml and in Jami's own configuration.")),
        };
        let nav_item = |i: usize, icon: Icon, name: &'static str| {
            let on = v.section == i;
            div()
                .id(SharedString::from(format!("set-nav-{i}")))
                .flex()
                .items_center()
                .gap(px(S3))
                .h(px(44.))
                .px(px(S3 + 2.))
                .text_color(if on { t.accent_text } else { t.text })
                .when(on, |d| d.bg(t.raised))
                .cursor_pointer()
                .hover(|d| d.bg(t.raised))
                .child(icon)
                .when(!self.narrow, |d| d.child(name))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(s) = this.settings.as_mut() {
                        s.section = i;
                        s.pick = None;
                    }
                    cx.notify();
                }))
        };
        Some(
            div()
                .flex()
                .flex_1()
                .min_w(px(0.))
                .min_h(px(0.))
                .child(
                    tile(t, false)
                        .flex_none()
                        .w(px(if self.narrow { 48. } else { LIST_W }))
                        .bg(t.panel)
                        .when(!self.narrow, |d| d.child(div().flex().flex_none().items_center().h(px(HEAD_H)).px(px(S3 + 2.)).border_b_1().border_color(t.hair).child(super::title(t, "Settings", t.size + 2.))))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(nav_item(5, G_USER_CIRCLE, "Account"))
                                .child(nav_item(6, G_LAPTOP, "Devices"))
                                .child(nav_item(7, G_ROBOT, "Agents"))
                                .child(nav_item(8, G_FILL, "Appearance"))
                                .child(nav_item(1, G_MIC, "Audio"))
                                .child(nav_item(2, G_VIDEO, "Video"))
                                .child(nav_item(3, G_DESKTOP, "Desktop share"))
                                .child(nav_item(9, G_BOLT, "Keys"))
                                .child(nav_item(4, G_DOWNLOAD, "About")),
                        ),
                )
                .child(
                    tile(t, true)
                        .flex_1()
                        .bg(t.bg)
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_end()
                                .h(px(HEAD_H))
                                .pr(px(if self.narrow { S1 } else { S1 + CLOSE_W }))
                                .child(button("set-close", G_BACK, "back", t, false).on_click(cx.listener(|this, _, _, cx| {
                                    this.settings = None;
                                    cx.notify();
                                }))),
                        )
                        .child(div().id("settings-body").flex().flex_col().flex_1().min_h(px(0.)).overflow_y_scroll().px(px(if self.narrow { S3 } else { 24. })).pb(px(24.)).child(content.max_w(px(860.)))),
                )
                .into_any_element(),
        )
    }

    /// Settings → appearance: the theme, its accent, the font, the text size.
    fn settings_appearance(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let q = &self.quick;
        let narrow = self.narrow;
        let label = |text: &str| div().when(!narrow, |d| d.w(px(170.))).flex_none().text_color(t.text).child(text.to_owned());
        let row = |l: gpui::Div, what: gpui::Div| {
            div()
                .flex()
                .when(narrow, |d| d.flex_col())
                .when(!narrow, |d| d.items_center())
                .gap(px(if narrow { S1 } else { S3 }))
                .min_h(px(48.))
                .py(px(6.))
                .border_b_1()
                .border_color(t.hair)
                .child(l)
                .child(what.flex().flex_wrap().items_center().gap(px(6.)).flex_1().min_w(px(0.)))
        };
        let desktop = q.theme == copper_theme::DESKTOP;
        let on_omarchy = copper_theme::name();
        // A theme shows itself: a small window in its own colours.
        let tile = |name: String, note: String, cx: &mut Context<Self>| {
            let r = copper_theme::Roles::of(&copper_theme::named(&name).unwrap_or_default());
            let c = |v: u32| -> Hsla { gpui::rgb(v).into() };
            let on = !desktop && q.theme == name;
            let pick = name.clone();
            div()
                .id(SharedString::from(format!("theme-{name}")))
                .flex()
                .flex_col()
                .w(px(152.))
                .border_2()
                .border_color(if on { t.accent } else { t.hair })
                .cursor_pointer()
                .hover(|d| d.opacity(0.88))
                .child(
                    div()
                        .flex()
                        .h(px(66.))
                        .bg(c(r.ground))
                        .child(div().w(px(12.)).h_full().bg(c(r.rail)))
                        .child(div().w(px(30.)).h_full().bg(c(r.list)))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .gap(px(4.))
                                .p(px(7.))
                                .child(div().w(px(52.)).h(px(10.)).bg(c(r.card)))
                                .child(div().flex().justify_end().child(div().w(px(46.)).h(px(10.)).bg(c(r.mine))))
                                .child(div().w(px(60.)).h(px(10.)).bg(c(r.agent)))
                                .child(div().flex().gap(px(4.)).children([r.accent, r.good, r.attention, r.information].map(|v| div().size(px(7.)).bg(c(v))))),
                        ),
                )
                .child(
                    div()
                        .px(px(S2))
                        .py(px(6.))
                        .bg(t.card)
                        .child(div().truncate().font_weight(FontWeight::SEMIBOLD).text_color(if on { t.accent_text } else { t.text }).child(copper_theme::title(&name)))
                        .child(div().truncate().text_size(px(t.size - 2.)).text_color(t.muted).child(note)),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Err(e) = this.set_theme(&pick, cx) {
                        this.show_flash(e, cx);
                    }
                }))
        };
        let mut tiles = div().flex().flex_wrap().gap(px(S3)).py(px(S3));
        for name in copper_theme::names() {
            let light = copper_theme::named(&name).is_some_and(|p| !p.dark);
            let note = match name.as_str() {
                copper_theme::COPPER => "graphite and copper",
                "cupric" => "blue",
                n if on_omarchy.as_deref() == Some(n) => "your desktop now",
                _ if light => "light",
                _ => "dark",
            };
            tiles = tiles.child(tile(name.clone(), note.to_owned(), cx));
        }
        const ACCENTS: [&str; 8] = ["#d8743a", "#4fc3aa", "#7db4ee", "#e0a0c8", "#f2b84b", "#ef7f72", "#9b8cf0", "#8fbf5a"];
        let swatches = ACCENTS.into_iter().map(|a| {
            let on = q.accent.eq_ignore_ascii_case(a);
            div()
                .id(SharedString::from(format!("accent-{a}")))
                .size(px(t.size + 18.))
                .p(px(3.))
                .border_2()
                .border_color(if on { t.text } else { t.bg })
                .cursor_pointer()
                .hover(|d| d.opacity(0.8))
                .tooltip(tip(t, a))
                .child(div().size_full().bg(gpui::rgb(copper_theme::colour(a).unwrap_or(0))))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let _ = this.set_accent(a, cx);
                }))
        });
        div()
            .when(on_omarchy.is_some(), |d| {
                d.child(row(
                    label("Theme"),
                    div()
                        .child(choice("theme-desktop", "same as the desktop", t, desktop).on_click(cx.listener(|this, _, _, cx| {
                            let _ = this.set_theme(copper_theme::DESKTOP, cx);
                        })))
                        .child(choice("theme-here", "choose here", t, !desktop).on_click(cx.listener(|this, _, _, cx| {
                            if this.quick.theme == copper_theme::DESKTOP {
                                let _ = this.set_theme(copper_theme::COPPER, cx);
                            }
                        }))),
                ))
            })
            .child(row(
                label("Accent"),
                div()
                    .child(choice("accent-theme", "the theme's", t, q.accent.is_empty()).on_click(cx.listener(|this, _, _, cx| {
                        let _ = this.set_accent("", cx);
                    })))
                    .children(swatches),
            ))
            .child(row(
                label("Font"),
                div()
                    .child(choice("font-copper", "Copper's", t, q.font != "terminal").on_click(cx.listener(|this, _, _, cx| this.set_font("copper", cx))))
                    .child(choice("font-terminal", "the terminal's", t, q.font == "terminal").on_click(cx.listener(|this, _, _, cx| this.set_font("terminal", cx)))),
            ))
            .child(row(
                label("Text size"),
                div().children(["small", "normal", "large"].map(|s| choice(SharedString::from(format!("size-{s}")), s, t, q.text_size == s).on_click(cx.listener(move |this, _, _, cx| this.set_text_size(s, cx))))),
            ))
            .child(tiles)
            .child(div().flex().items_center().gap(px(S3)).pb(px(S3)).child(button("theme-import", G_FILE, "import a theme file", t, false).on_click(cx.listener(|this, _, _, cx| this.import_theme(cx)))).child(
                div().flex_1().min_w(px(0.)).text_size(px(t.size - 1.)).text_color(t.muted).child("With the keys of Omarchy's colors.toml."),
            ))
            .child(div().pt(px(10.)).text_size(px(t.size - 1.)).text_color(t.muted).child("Your phones set to “same as my desktop” take this theme too."))
    }

    /// A picture of the conversation, as large as the window allows: before and after,
    /// the system's viewer, close (Esc, or a click beside it).
    pub(super) fn viewer_overlay(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let path = self.viewer.clone()?;
        let all = self.pictures();
        let at = all.iter().position(|(p, _)| *p == path);
        let name = at.map(|i| all[i].1.clone()).unwrap_or_else(|| path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
        let count = match at {
            Some(i) if all.len() > 1 => format!("{} of {} · {name}", i + 1, all.len()),
            _ => name,
        };
        let outside = path.clone();
        let close = |this: &mut Copper, cx: &mut Context<Copper>| {
            this.viewer = None;
            cx.notify();
        };
        Some(
            div()
                .id("viewer")
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .bg(gpui::black().opacity(0.88))
                .occlude()
                .on_click(cx.listener(move |this, _, _, cx| close(this, cx)))
                .child(
                    div()
                        .id("viewer-bar")
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(S1))
                        .h(px(40.))
                        .px(px(S3))
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(div().flex_1().min_w(px(0.)).truncate().text_color(t.text).child(count))
                        .when(all.len() > 1, |d| {
                            d.child(button("viewer-prev", G_BACK, "", t, false).on_click(cx.listener(|this, _, _, cx| this.viewer_step(-1, cx))))
                                .child(button("viewer-next", G_FORWARD, "", t, false).on_click(cx.listener(|this, _, _, cx| this.viewer_step(1, cx))))
                        })
                        .child(button("viewer-out", G_EXPAND, "open outside", t, false).on_click(move |_, _, _| Copper::open_outside(&outside)))
                        .child(button("viewer-close", G_TIMES, "", t, false).on_click(cx.listener(move |this, _, _, cx| close(this, cx)))),
                )
                .child(div().flex_1().min_h(px(0.)).p(px(S3)).child(gpui::img(path).size_full().object_fit(ObjectFit::Contain)))
                .into_any_element(),
        )
    }

    /// Our picture: choose one, draw one in pixels, or remove it.
    pub(super) fn profile_overlay(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.profile_edit.as_ref()?;
        let me = self.model.me.clone();
        let current = self.model.avatars.get(&me).cloned();
        let body: AnyElement = match &p.drawing {
            None => div()
                .flex()
                .items_center()
                .gap(px(18.))
                .p(px(16.))
                .child(avatar(t, current.clone(), &me, &self.model.my_name, 112., None))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(div().text_color(t.bright).font_weight(FontWeight::BOLD).child(self.model.my_name.clone()))
                        .child(div().text_size(px(t.size - 2.)).text_color(t.muted).child("Contacts see it next to your name."))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(6.))
                                .child(button("pf-pick", G_IMAGE, "picture…", t, false).on_click(cx.listener(|this, _, _, cx| this.choose_picture(cx))))
                                .child(button("pf-draw", G_PENCIL, "draw", t, false).on_click(cx.listener(|this, _, _, cx| this.start_drawing(cx))))
                                .when(current.is_some(), |d| {
                                    d.child(button("pf-remove", G_TRASH, "remove", t, false).text_color(t.red).on_click(cx.listener(|this, _, _, cx| this.remove_avatar(cx))))
                                }),
                        ),
                )
                .into_any_element(),
            Some(art) => self.pixel_editor(t, p, art.clone(), cx),
        };
        Some(
            div()
                .id("profile-overlay")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::black().opacity(0.55))
                .occlude()
                .child(
                    div()
                        .id("profile-box")
                        .flex()
                        .flex_col()
                        .m(px(16.))
                        .bg(t.bg)
                        .border_1()
                        .border_color(t.border)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.))
                                .px(px(12.))
                                .py(px(8.))
                                .border_b_1()
                                .border_color(t.border)
                                .child(div().text_color(t.bright).font_weight(FontWeight::BOLD).child(if p.drawing.is_some() { "Draw" } else { "Change avatar" }))
                                .child(button("pf-close", G_TIMES, "", t, false).on_click(cx.listener(|this, _, _, cx| {
                                    this.profile_edit = None;
                                    cx.notify();
                                }))),
                        )
                        .child(body),
                )
                .into_any_element(),
        )
    }

    /// The drawing tool: the grid (with the turtle on it), its size, undo and redo; on
    /// the side the tools and colours, or Turtle! (blocks, run, examples).
    pub(super) fn pixel_editor(&self, t: &Theme, p: &ProfileEdit, art: crate::avatar::PixelArt, cx: &mut Context<Self>) -> AnyElement {
        let n = art.size;
        let side = if self.narrow { 300. } else { 420. };
        let bounds = p.grid.clone();
        let line = t.border.opacity(0.35);
        let art2 = art.clone();
        // The turtle: where the run has got to, or its start.
        let pose = p.turtle.as_ref().map(|tt| match tt.anim.as_ref().filter(|a| a.shown > 0) {
            Some(a) => {
                let s = a.segments[a.shown - 1];
                (s.to.0, s.to.1, s.heading)
            }
            None => (n as f32 / 2., n as f32 / 2., 0.),
        });
        let (turtle_color, turtle_edge) = (t.green, t.bar);
        let grid = canvas(
            |_, _, _| {},
            move |b, _, window, _| {
                bounds.set(b);
                let c = f32::from(b.size.width) / n as f32;
                window.paint_quad(gpui::fill(b, gpui::rgb(art2.background)));
                // A run of cells of one colour is one quad.
                for y in 0..n {
                    let mut x = 0;
                    while x < n {
                        let Some(rgb) = art2.get(x, y) else {
                            x += 1;
                            continue;
                        };
                        let start = x;
                        while x < n && art2.get(x, y) == Some(rgb) {
                            x += 1;
                        }
                        let r = Bounds::new(point(b.origin.x + px(start as f32 * c), b.origin.y + px(y as f32 * c)), size(px((x - start) as f32 * c + 0.3), px(c + 0.3)));
                        window.paint_quad(gpui::fill(r, gpui::rgb(rgb)));
                    }
                }
                // Grid lines while the cells are big enough to see them.
                if c >= 6. {
                    for i in 0..=n {
                        let o = px(i as f32 * c);
                        window.paint_quad(gpui::fill(Bounds::new(point(b.origin.x + o, b.origin.y), size(px(1.), b.size.height)), line));
                        window.paint_quad(gpui::fill(Bounds::new(point(b.origin.x, b.origin.y + o), size(b.size.width, px(1.))), line));
                    }
                }
                if let Some((x, y, heading)) = pose {
                    let s = (c * 1.6).max(12.);
                    let (cx_, cy_) = (f32::from(b.origin.x) + x * c, f32::from(b.origin.y) + y * c);
                    let r = heading.to_radians();
                    let pt = |a: f32, d: f32| point(px(cx_ + d * (r + a).sin()), px(cy_ - d * (r + a).cos()));
                    let mut pb = gpui::PathBuilder::fill();
                    pb.move_to(pt(0., s));
                    pb.line_to(pt(2.5, s * 0.75));
                    pb.line_to(pt(0., s * 0.2));
                    pb.line_to(pt(-2.5, s * 0.75));
                    pb.close();
                    if let Ok(path) = pb.build() {
                        window.paint_path(path, turtle_color);
                    }
                    let dot = Bounds::new(point(px(cx_ - 2.), px(cy_ - 2.)), size(px(4.), px(4.)));
                    window.paint_quad(gpui::fill(dot, turtle_edge));
                }
            },
        )
        .size(px(side));
        let grid = div()
            .id("pixel-grid")
            .size(px(side))
            .cursor_crosshair()
            .child(grid)
            .on_mouse_down(MouseButton::Left, cx.listener(|this, e: &MouseDownEvent, _, cx| this.paint_start(e.position, cx)))
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                let painting = this.profile_edit.as_ref().is_some_and(|p| p.painting);
                if painting && e.pressed_button == Some(MouseButton::Left) {
                    this.paint_at(e.position, cx);
                } else if painting {
                    this.paint_end();
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.paint_end()));
        // The grid's size: a slider from 8 to 128 cells.
        let (lo, hi) = (crate::avatar::GRID_MIN as f32, crate::avatar::GRID_MAX as f32);
        let frac = ((n as f32 / lo).ln() / (hi / lo).ln()).clamp(0., 1.);
        let sb = p.slider.clone();
        let (track, knob) = (t.raised, t.accent);
        let slider = div()
            .id("grid-size")
            .flex_1()
            .h(px(22.))
            .cursor_pointer()
            .child(
                canvas(
                    |_, _, _| {},
                    move |b, _, window, _| {
                        sb.set(b);
                        let mid = b.origin.y + b.size.height / 2.;
                        window.paint_quad(gpui::fill(Bounds::new(point(b.origin.x, mid - px(2.)), size(b.size.width, px(4.))), track));
                        let x = b.origin.x + b.size.width * frac;
                        window.paint_quad(gpui::fill(Bounds::new(point(b.origin.x, mid - px(2.)), size(x - b.origin.x, px(4.))), knob.opacity(0.5)));
                        window.paint_quad(gpui::fill(Bounds::new(point(x - px(5.), mid - px(8.)), size(px(10.), px(16.))), knob));
                    },
                )
                .size_full(),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(|this, e: &MouseDownEvent, _, cx| this.drawing_size_at(e.position, cx)))
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                if e.pressed_button == Some(MouseButton::Left) && this.profile_edit.as_ref().is_some_and(|p| p.sliding) {
                    this.drawing_size_at(e.position, cx);
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| {
                if let Some(p) = this.profile_edit.as_mut() {
                    p.sliding = false;
                }
            }));
        let left = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(grid)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().w(px(70.)).text_size(px(t.size - 2.)).text_color(t.muted).child(format!("{n} × {n}")))
                    .child(slider),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(4.))
                    .child(button("pt-undo", G_UNDO, "undo", t, false).when(p.undo.is_empty(), |d| d.opacity(0.4)).on_click(cx.listener(|this, _, _, cx| this.drawing_undo(false, cx))))
                    .child(button("pt-redo", G_REDO, "redo", t, false).when(p.redo.is_empty(), |d| d.opacity(0.4)).on_click(cx.listener(|this, _, _, cx| this.drawing_undo(true, cx))))
                    .child(button("pt-clear", G_TRASH, "clear", t, false).on_click(cx.listener(|this, _, _, cx| {
                        this.drawing_checkpoint();
                        if let Some(a) = this.profile_edit.as_mut().and_then(|p| p.drawing.as_mut()) {
                            a.cells.iter_mut().for_each(|c| *c = None);
                        }
                        cx.notify();
                    }))),
            );
        let turtle_on = p.turtle.is_some();
        let switch = div()
            .flex()
            .gap(px(4.))
            .child(button("pt-mode-draw", G_PENCIL, "draw", t, !turtle_on).on_click(cx.listener(move |this, _, _, cx| {
                if turtle_on {
                    this.turtle_toggle(cx)
                }
            })))
            .child(button("pt-mode-turtle", G_TURTLE, "Turtle!", t, turtle_on).on_click(cx.listener(move |this, _, _, cx| {
                if !turtle_on {
                    this.turtle_toggle(cx)
                }
            })));
        let side_panel = match &p.turtle {
            Some(tt) => self.turtle_panel(t, tt, cx),
            None => self.paint_panel(t, p, cx),
        };
        let preview = div().size(px(56.)).overflow_hidden().child({
            let a = art.clone();
            canvas(
                |_, _, _| {},
                move |b, _, window, _| {
                    let c = f32::from(b.size.width) / a.size as f32;
                    for y in 0..a.size {
                        for x in 0..a.size {
                            let r = Bounds::new(point(b.origin.x + px(x as f32 * c), b.origin.y + px(y as f32 * c)), size(px(c + 0.5), px(c + 0.5)));
                            window.paint_quad(gpui::fill(r, gpui::rgb(a.get(x, y).unwrap_or(a.background))));
                        }
                    }
                },
            )
            .size_full()
        });
        div()
            .id("pixel-editor")
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(16.))
            .max_h(px(if self.narrow { 620. } else { 660. }))
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .when(self.narrow, |d| d.flex_col())
                    .gap(px(16.))
                    .child(left)
                    .child(div().flex().flex_col().gap(px(10.)).w(px(if self.narrow { 300. } else { 380. })).child(switch).child(side_panel)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(preview)
                    .child(div().flex_1())
                    .child(button("pt-cancel", G_BACK, "back", t, false).on_click(cx.listener(|this, _, _, cx| {
                        let account = this.model.account.clone();
                        if let Some(p) = this.profile_edit.as_mut() {
                            if let Some(tt) = p.turtle.take() {
                                turtle_keep(&account, &tt.prog);
                            }
                            p.drawing = None;
                        }
                        cx.notify();
                    })))
                    .child(button("pt-export", G_DOWNLOAD, "save image", t, false).on_click(cx.listener(|this, _, _, cx| this.export_drawing(cx))))
                    .child(primary("pt-save", G_CHECK, "use as avatar", t).on_click(cx.listener(|this, _, _, cx| this.save_drawing(cx)))),
            )
            .into_any_element()
    }

    /// The painting tools, the colour and the colours to pick from.
    fn paint_panel(&self, t: &Theme, p: &ProfileEdit, cx: &mut Context<Self>) -> gpui::Div {
        let mut swatches = Vec::new();
        for (r, row) in crate::avatar::palette().into_iter().enumerate() {
            let mut line = div().flex();
            for (i, c) in row.into_iter().enumerate() {
                line = line.child(
                    div()
                        .id(SharedString::from(format!("sw-{r}-{i}")))
                        .size(px(22.))
                        .bg(gpui::rgb(c))
                        .border_1()
                        .border_color(if c == p.color { t.bright } else { gpui::black().opacity(0.25) })
                        .cursor_pointer()
                        .hover(|d| d.border_color(gpui::white()))
                        .on_click(cx.listener(move |this, e: &gpui::ClickEvent, _, cx| {
                            if let Some(p) = this.profile_edit.as_mut() {
                                // Shift picks the background behind empty cells.
                                if e.modifiers().shift {
                                    if let Some(a) = p.drawing.as_mut() {
                                        a.background = c;
                                    }
                                } else {
                                    p.color = c;
                                    if p.tool == PaintTool::Eraser {
                                        p.tool = PaintTool::Pen;
                                    }
                                }
                            }
                            cx.notify();
                        })),
                );
            }
            swatches.push(line);
        }
        fn tool(t: &Theme, p: &ProfileEdit, cx: &mut Context<Copper>, id: &'static str, g: Icon, label: &str, which: PaintTool) -> gpui::Stateful<gpui::Div> {
            button(id, g, label, t, p.tool == which).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(p) = this.profile_edit.as_mut() {
                    p.tool = which;
                }
                cx.notify();
            }))
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(4.))
                    .child(tool(t, p, cx, "pt-pen", G_PENCIL, "pen", PaintTool::Pen))
                    .child(tool(t, p, cx, "pt-erase", G_ERASER, "eraser", PaintTool::Eraser))
                    .child(tool(t, p, cx, "pt-fill", G_FILL, "fill", PaintTool::Fill))
                    .child(tool(t, p, cx, "pt-line", G_LINE, "line", PaintTool::Line))
                    .child(tool(t, p, cx, "pt-rect", G_RECT, "box", PaintTool::Rect))
                    .child(tool(t, p, cx, "pt-circle", G_CIRCLE, "circle", PaintTool::Circle))
                    .child(button("pt-mirror", G_MIRROR, "mirror", t, p.mirror).on_click(cx.listener(|this, _, _, cx| {
                        if let Some(p) = this.profile_edit.as_mut() {
                            p.mirror = !p.mirror;
                        }
                        cx.notify();
                    }))),
            )
            .child({
                // The pen's width in cells: a dot as wide as it, the number under it.
                let mut row = div().flex().items_end().gap(px(4.)).child(div().w(px(40.)).text_size(px(t.size - 2.)).text_color(t.muted).child("pen"));
                for w in 1..=crate::app::PEN_MAX {
                    let on = p.width == w;
                    let dot = 3. + w as f32 * 1.6;
                    row = row.child(
                        div()
                            .id(SharedString::from(format!("pt-width-{w}")))
                            .w(px(30.))
                            .h(px(36.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_end()
                            .gap(px(2.))
                            .border_1()
                            .border_color(if on { t.accent } else { t.hair })
                            .when(on, |d| d.bg(t.accent.opacity(0.18)))
                            .cursor_pointer()
                            .hover(|d| d.border_color(t.bright))
                            .child(div().flex_none().size(px(dot)).rounded_full().bg(if p.tool == PaintTool::Eraser { t.muted } else { gpui::rgb(p.color).into() }))
                            .child(div().text_size(px(t.size - 3.)).text_color(if on { t.bright } else { t.muted }).child(w.to_string()))
                            .on_click(cx.listener(move |this, _, _, cx| this.set_pen_width(w, cx))),
                    );
                }
                row.flex_wrap()
            })
            .child(div().text_size(px(t.size - 2.5)).text_color(t.muted).child("line, box, circle: press and drag; a circle starts from its middle. The width is for the eraser and shapes too."))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().size(px(22.)).bg(gpui::rgb(p.color)).border_1().border_color(t.bright))
                    .child(div().text_size(px(t.size - 2.)).text_color(t.muted).child(format!("#{:06x} · shift+click: background", p.color))),
            )
            .child(div().flex().flex_col().children(swatches))
    }

    /// Turtle!: the blocks to add, the program, run and examples.
    fn turtle_panel(&self, t: &Theme, tt: &crate::app::TurtleEdit, cx: &mut Context<Self>) -> gpui::Div {
        let add = |kind: &'static str, label: &'static str, color: Hsla| {
            div()
                .id(SharedString::from(format!("tb-add-{kind}")))
                .px(px(8.))
                .py(px(3.))
                .bg(color.opacity(0.22))
                .border_l_2()
                .border_color(color)
                .text_color(t.bright)
                .text_size(px(t.size - 1.))
                .cursor_pointer()
                .hover(|d| d.bg(color.opacity(0.4)))
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| this.turtle_add(kind, cx)))
        };
        let (moves, pen, ctl) = (t.cyan, t.green, t.yellow);
        let palette = div()
            .flex()
            .flex_wrap()
            .gap(px(4.))
            .child(add("forward", "forward", moves))
            .child(add("back", "back", moves))
            .child(add("left", "left ↺", moves))
            .child(add("right", "right ↻", moves))
            .child(add("goto", "go to", moves))
            .child(add("home", "home", moves))
            .child(add("pendown", "pen down", pen))
            .child(add("penup", "pen up", pen))
            .child(add("hue", "colour", pen))
            .child(add("repeat", "repeat", ctl))
            .child(add("if", "if", ctl))
            // Out of the repeat or if the blocks go into: one level per click.
            .child({
                let inside = crate::turtle::enclosing(&tt.prog, tt.sel.as_ref()).and_then(|p| crate::turtle::at(&tt.prog, &p).map(|b| b.name()));
                div()
                    .id("tb-end")
                    .px(px(8.))
                    .py(px(3.))
                    .border_l_2()
                    .text_size(px(t.size - 1.))
                    .when_some(inside, |d, name| {
                        d.bg(ctl.opacity(0.22))
                            .border_color(ctl)
                            .text_color(t.bright)
                            .cursor_pointer()
                            .hover(|d| d.bg(ctl.opacity(0.4)))
                            .child(format!("end {name}"))
                            .on_click(cx.listener(|this, _, _, cx| this.turtle_end_block(cx)))
                    })
                    .when(inside.is_none(), |d| d.border_color(t.hair).text_color(t.muted).child("end repeat"))
            });
        // The program, one line per block, repeats and ifs with their end line.
        let mut rows: Vec<AnyElement> = Vec::new();
        // Where the next block goes: a line in the accent.
        let at = crate::turtle::insert_point(&tt.prog, tt.sel.as_ref());
        fn mark(t: &Theme, depth: usize) -> AnyElement {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .pl(px(8. + 18. * depth as f32))
                .pr(px(8.))
                .h(px(14.))
                .text_size(px(t.size - 3.))
                .text_color(t.accent_text)
                .child("▸")
                .child(div().flex_1().h(px(1.)).bg(t.accent.opacity(0.6)))
                .into_any_element()
        }
        #[allow(clippy::too_many_arguments)]
        fn walk(j: &Copper, t: &Theme, tt: &crate::app::TurtleEdit, list: &[crate::turtle::Block], path: Vec<usize>, at: &[usize], rows: &mut Vec<AnyElement>, cx: &mut Context<Copper>) {
            let depth = path.len();
            for (i, b) in list.iter().enumerate() {
                let mut here = path.clone();
                here.push(i);
                if here == at {
                    rows.push(mark(t, depth));
                }
                rows.push(j.turtle_row(t, tt, b, here.clone(), false, depth, cx));
                if let Some(body) = b.body() {
                    walk(j, t, tt, body, here.clone(), at, rows, cx);
                    rows.push(j.turtle_row(t, tt, b, here, true, depth, cx));
                }
            }
            let mut end = path.clone();
            end.push(list.len());
            if end == at {
                rows.push(mark(t, depth));
            }
        }
        walk(self, t, tt, &tt.prog, Vec::new(), &at, &mut rows, cx);
        let empty = tt.prog.is_empty();
        let program = div()
            .id("turtle-program")
            .flex()
            .flex_col()
            .h(px(230.))
            .overflow_y_scroll()
            .bg(t.panel)
            .py(px(4.))
            .children(rows)
            .when(empty, |d| d.child(div().p(px(8.)).text_color(t.muted).child("Click a block above to add it here.")));
        let sel = tt.sel.is_some();
        let speed = |id: &'static str, label: &'static str, v: usize| {
            button(id, "", label, t, tt.speed == v).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(t) = this.profile_edit.as_mut().and_then(|p| p.turtle.as_mut()) {
                    t.speed = v;
                }
                cx.notify();
            }))
        };
        let running = tt.anim.as_ref().is_some_and(|a| a.shown < a.segments.len());
        let mut panel = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(palette)
            .child(program)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(4.))
                    .child(button("tb-up", "", "↑", t, false).when(!sel, |d| d.opacity(0.4)).on_click(cx.listener(|this, _, _, cx| this.turtle_move(false, cx))))
                    .child(button("tb-down", "", "↓", t, false).when(!sel, |d| d.opacity(0.4)).on_click(cx.listener(|this, _, _, cx| this.turtle_move(true, cx))))
                    .child(button("tb-del", G_TRASH, "", t, false).when(!sel, |d| d.opacity(0.4)).on_click(cx.listener(|this, _, _, cx| this.turtle_delete(cx))))
                    .child(div().flex_1())
                    .child(button("tb-examples", G_BOLT, "examples", t, tt.examples).on_click(cx.listener(|this, _, _, cx| {
                        if let Some(t) = this.profile_edit.as_mut().and_then(|p| p.turtle.as_mut()) {
                            t.examples = !t.examples;
                        }
                        cx.notify();
                    }))),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(4.))
                    .child(if running {
                        button("tb-stop", G_STOP, "finish", t, false).on_click(cx.listener(|this, _, _, cx| this.turtle_stop(cx)))
                    } else {
                        primary("tb-run", G_PLAY, "run", t).on_click(cx.listener(|this, _, _, cx| this.turtle_run(cx)))
                    })
                    .child(speed("tb-slow", "slow", 20))
                    .child(speed("tb-norm", "normal", 240))
                    .child(speed("tb-fast", "fast", 2400))
                    .child(speed("tb-now", "at once", 0))
                    .child(button("tb-clear", G_CHECK, "clear first", t, tt.clear_first).on_click(cx.listener(|this, _, _, cx| {
                        if let Some(t) = this.profile_edit.as_mut().and_then(|p| p.turtle.as_mut()) {
                            t.clear_first = !t.clear_first;
                        }
                        cx.notify();
                    }))),
            )
            .when_some(tt.error.clone(), |d, e| d.child(div().text_size(px(t.size - 2.)).text_color(t.red).child(e)))
            .child(div().text_size(px(t.size - 2.5)).text_color(t.muted).child(
                "New blocks go at the ▸ line; end repeat (or end if) steps out of the loop. Click a value to type it. i is the repeat's turn (1, 2, 3…), j and k the repeats around it, n the grid's size, x y heading where the turtle is; + - * / % ^, sin cos sqrt abs rnd. If takes == != < > and or not.",
            ));
        if tt.examples {
            let mut list = div().flex().flex_col().bg(t.panel).py(px(4.));
            for (i, (name, what, size, _)) in crate::turtle::examples().into_iter().enumerate() {
                list = list.child(
                    div()
                        .id(SharedString::from(format!("tb-ex-{i}")))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .px(px(8.))
                        .py(px(4.))
                        .cursor_pointer()
                        .hover(|d| d.bg(t.raised))
                        .child(div().flex_none().text_color(t.green).child(G_TURTLE))
                        .child(div().text_color(t.bright).child(name))
                        .child(div().flex_1().min_w(px(0.)).truncate().text_size(px(t.size - 2.)).text_color(t.muted).child(format!("{what} · {size}×{size}")))
                        .on_click(cx.listener(move |this, _, _, cx| this.turtle_example(i, cx))),
                );
            }
            panel = panel.child(list);
        }
        panel
    }

    /// One line of the program: a block with its values (click one to type it), or the
    /// end of a repeat or an if.
    #[allow(clippy::too_many_arguments)]
    fn turtle_row(&self, t: &Theme, tt: &crate::app::TurtleEdit, b: &crate::turtle::Block, path: Vec<usize>, end: bool, depth: usize, cx: &mut Context<Self>) -> AnyElement {
        use crate::turtle::Block;
        let color = match b {
            Block::Repeat { .. } | Block::If { .. } => t.yellow,
            Block::PenUp | Block::PenDown | Block::Hue { .. } => t.green,
            _ => t.cyan,
        };
        let on = tt.sel.as_ref().is_some_and(|(p, e)| *p == path && *e == end);
        let id = format!("tb-row-{}-{}", path.iter().map(|i| i.to_string()).collect::<Vec<_>>().join("."), end);
        let p2 = path.clone();
        let mut row = div()
            .id(SharedString::from(id.clone()))
            .flex()
            .items_center()
            .gap(px(6.))
            .min_h(px(26.))
            .pl(px(8. + depth as f32 * 18.))
            .pr(px(6.))
            .when(on, |d| d.bg(t.raised))
            .hover(|d| d.bg(t.raised))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.turtle_select(p2.clone(), end, cx)))
            .child(div().w(px(3.)).h(px(16.)).bg(color));
        if end {
            return row.child(div().text_color(t.muted).child(format!("end {}", b.name()))).into_any_element();
        }
        row = row.child(div().text_color(t.bright).child(b.name()));
        let editing = tt.editing.as_ref().filter(|(p, _)| *p == path).map(|(_, f)| *f);
        for (field, value) in b.fields() {
            if field == "y" {
                row = row.child(div().text_color(t.muted).child(","));
            }
            if editing == Some(field) {
                row = row.child(div().flex_1().min_w(px(80.)).child(self.input.clone()));
                continue;
            }
            let pe = path.clone();
            row = row.child(
                div()
                    .id(SharedString::from(format!("{id}-{field}")))
                    .px(px(6.))
                    .bg(t.bar)
                    .text_color(t.accent_text)
                    .cursor_text()
                    .child(if value.is_empty() { "…".to_owned() } else { value })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.turtle_edit(pe.clone(), field, window, cx);
                    })),
            );
        }
        let hint = match b {
            Block::Forward { .. } | Block::Back { .. } => "steps",
            Block::Left { .. } | Block::Right { .. } => "°",
            Block::Repeat { .. } => "times",
            Block::Hue { .. } => "hue 0-360",
            _ => "",
        };
        row.when(!hint.is_empty(), |d| d.child(div().text_size(px(t.size - 2.5)).text_color(t.muted).child(hint))).into_any_element()
    }
}
