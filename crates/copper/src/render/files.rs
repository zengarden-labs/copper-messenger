//! The files view (discussion `2026-11-27-files`, mock-ups `copper-sync-mockups`): synced
//! folders on the left (offers, yours, shared with people, conversations, received), the
//! chosen folder on the right with its members, the path to each device, and its files.

use super::*;
use crate::app::{ConvAt, ConvFile, FileEntry, FileSort, FilesKey};
use crate::shares::category_label;

const COL_OWNER: f32 = 110.;
const COL_KIND: f32 = 110.;
const COL_SIZE: f32 = 70.;
const COL_DATE: f32 = 90.;

fn small(t: &Theme, s: impl Into<SharedString>, c: Hsla) -> gpui::Div {
    div().text_size(px(t.size - 2.)).text_color(c).child(s.into())
}

fn head(t: &Theme, s: &str) -> gpui::Div {
    div().px(px(10.)).pt(px(10.)).pb(px(4.)).text_size(px(t.size - 2.5)).text_color(t.muted).child(sentence(s))
}

impl Copper {
    /// The left column: what syncs, grouped.
    pub(super) fn files_list(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut list = div().id("files").flex().flex_col().flex_1().overflow_y_scroll();
        if self.sync.st.is_none() {
            if let Some(s) = &self.restored_sync {
                list = list.child(self.restored_card(t, s, cx));
            }
            return list
                .child(head(t, "synced folders"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .px(px(10.))
                        .child(small(t, if self.sync.starting { "starting Syncthing…" } else { "Folders sync with your devices and, when you share them, with people and conversations." }, t.muted))
                        .when_some(self.sync.error.clone(), |d, e| d.child(small(t, e, t.red)))
                        .when(!self.sync.starting, |d| d.child(div().flex().child(primary("files-sync-on", G_EXCHANGE, "turn sync on", t).on_click(cx.listener(|this, _, _, cx| this.sync_switch(true, cx)))))),
                )
                .child(self.files_conv_list(t, cx))
                .into_any_element();
        }
        let Some(r) = &self.sync_view else { return list.child(head(t, "synced folders")).child(div().px(px(10.)).child(small(t, "reading…", t.muted))).into_any_element() };
        if let Some(s) = &self.restored_sync {
            list = list.child(self.restored_card(t, s, cx));
        }
        if !r.offers.is_empty() {
            list = list.child(head(t, "offered to you"));
            for o in &r.offers {
                let (j, d) = (o.folder.clone(), o.folder.clone());
                let from = self.model.name_of(&o.owner);
                let what = match &o.conv {
                    Some(c) => format!("{from}'s files in {}", self.conv_title_of(c)),
                    None => format!("from {from}"),
                };
                list = list.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .mx(px(10.))
                        .my(px(3.))
                        .p(px(8.))
                        .bg(t.raised)
                        .child(div().flex().items_center().gap(px(6.)).text_color(t.bright).child(G_FOLDER).child(div().truncate().child(o.label.clone())))
                        .child(small(t, format!("{what} · you read it, {from} writes"), t.muted))
                        .child(
                            div()
                                .flex()
                                .gap(px(6.))
                                .child(primary(SharedString::from(format!("offer-join-{}", o.folder)), G_CHECK, "join", t).on_click(cx.listener(move |this, _, _, cx| this.join_share_ui(&j, cx))))
                                .child(button(SharedString::from(format!("offer-no-{}", o.folder)), G_TIMES, "not now", t, false).on_click(cx.listener(move |this, _, _, cx| this.decline_share(&d, cx)))),
                        ),
                );
            }
        }
        let shares: std::collections::HashMap<&str, &crate::shares::Share> = r.shares.iter().map(|s| (s.id.as_str(), s)).collect();
        let row = |key: FilesKey, label: String, sub: String, warn: bool| {
            let on = self.files.key.as_ref() == Some(&key);
            let id = SharedString::from(format!("files-{}", key.id()));
            div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(10.))
                .py(px(5.))
                .cursor_pointer()
                .when(on, |d| d.bg(t.raised))
                .hover(|d| d.bg(t.raised))
                .child(div().flex_none().text_color(if on { t.accent_text } else { t.muted }).child(G_FOLDER))
                .child(div().flex().flex_col().flex_1().min_w(px(0.)).child(div().truncate().text_color(if on { t.accent_text } else { t.bright }).child(label)).child(small(t, sub, if warn { t.yellow } else { t.muted }).truncate()))
                .on_click(cx.listener(move |this, _, _, cx| this.files_open(key.clone(), cx)))
        };
        let state = |f: &copper_sync::FolderStatus| {
            let need = if f.need_files > 0 { format!(" · ↓ {} files, {}", f.need_files, crate::sync::size(f.need_bytes)) } else { String::new() };
            (format!("{} · {} files, {}{need}", f.state, f.files, crate::sync::size(f.bytes)), !need.is_empty() || !f.error.is_empty())
        };
        // Yours: on your devices only.
        let own: Vec<&copper_sync::FolderStatus> = r.folders.iter().filter(|f| !shares.contains_key(f.id.as_str())).collect();
        let people: Vec<&copper_sync::FolderStatus> = r.folders.iter().filter(|f| shares.get(f.id.as_str()).is_some_and(|s| s.conv.is_none())).collect();
        list = list.child(head(t, "your devices"));
        if own.is_empty() {
            list = list.child(div().px(px(10.)).child(small(t, "no folder yet", t.muted)));
        }
        for f in own {
            let (sub, warn) = state(f);
            list = list.child(row(FilesKey::Folder(f.id.clone()), f.label.clone(), sub, warn));
        }
        list = list.child(div().flex().px(px(10.)).py(px(4.)).child(button("sync-add", G_PLUS, "add folder", t, false).on_click(cx.listener(|this, _, _, cx| this.choose_sync_folder(cx)))));
        if !people.is_empty() {
            list = list.child(head(t, "shared with people"));
            for f in people {
                let s = shares[f.id.as_str()];
                let (sub, warn) = state(f);
                let who: Vec<String> = s.others(&self.model.me).map(|u| self.model.name_of(u)).collect();
                list = list.child(row(FilesKey::Folder(f.id.clone()), f.label.clone(), format!("{} · {sub}", who.join(", ")), warn));
            }
        }
        list.child(self.files_conv_list(t, cx)).into_any_element()
    }

    /// After a restore: the folders the backup kept, to set up again.
    fn restored_card(&self, t: &Theme, s: &crate::sync::Saved, cx: &mut Context<Self>) -> gpui::Div {
        let names: Vec<&str> = s.folders.iter().map(|f| f.label.as_str()).collect();
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .mx(px(10.))
            .my(px(6.))
            .p(px(8.))
            .bg(t.raised)
            .child(div().text_color(t.bright).child("From your backup"))
            .child(small(t, format!("{} synced folders: {}", names.len(), names.join(", ")), t.muted))
            .child(
                div()
                    .flex()
                    .gap(px(6.))
                    .child(primary("restored-yes", G_CHECK, "set them up again", t).on_click(cx.listener(|this, _, _, cx| this.restore_sync(true, cx))))
                    .child(button("restored-no", G_TIMES, "not now", t, false).on_click(cx.listener(|this, _, _, cx| this.restore_sync(false, cx)))),
            )
    }

    /// The conversations with files (Chat, and the folders added next to it).
    fn files_conv_list(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let mut list = div().flex().flex_col();
        let row = |key: FilesKey, label: String, sub: String| {
            let on = self.files.key.as_ref() == Some(&key);
            div()
                .id(SharedString::from(format!("files-{}", key.id())))
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(10.))
                .py(px(5.))
                .cursor_pointer()
                .when(on, |d| d.bg(t.raised))
                .hover(|d| d.bg(t.raised))
                .child(div().flex_none().text_color(if on { t.accent_text } else { t.muted }).child(G_COMMENT))
                .child(div().flex().flex_col().flex_1().min_w(px(0.)).child(div().truncate().text_color(if on { t.accent_text } else { t.bright }).child(label)).child(small(t, sub, t.muted).truncate()))
                .on_click(cx.listener(move |this, _, _, cx| this.files_open(key.clone(), cx)))
        };
        // Conversations with files: Chat and the folders added next to it.
        let mut convs: Vec<(i64, String, usize, usize)> = Vec::new();
        for c in self.model.conversations.values().filter(|c| !c.request) {
            let files = c.messages.iter().filter(|m| m.file.is_some() && !m.deleted).count();
            let folders = self.sync.store.folders_of(&c.id).count();
            if files + folders > 0 || self.sync.store.of_conv(&c.id).next().is_some() {
                convs.push((c.messages.last().map_or(0, |m| m.ts), c.id.clone(), files, folders));
            }
        }
        convs.sort_by(|a, b| b.0.cmp(&a.0));
        if !convs.is_empty() {
            list = list.child(head(t, "conversations"));
            for (_, c, files, folders) in convs {
                let title = self.conv_title_of(&c);
                let sub = format!("{files} sent in the chat{}", if folders > 0 { format!(" · {folders} {}", if folders == 1 { "folder" } else { "folders" }) } else { String::new() });
                list = list.child(row(FilesKey::Conversation(c), title, sub));
            }
        }
        list
    }

    /// The right side: the chosen folder.
    pub(super) fn files_browser(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(key) = self.files.key.clone() else {
            return div()
                .flex()
                .flex_col()
                .flex_1()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .text_color(t.muted)
                .child(div().text_size(px(t.size + 6.)).child(G_FOLDER))
                .child("Pick a folder")
                .child(small(t, "Files dropped in a conversation also land in its folder, sorted into images, gifs, audio, video and documents.", t.muted))
                .into_any_element();
        };
        // A conversation: the same view as from its chat.
        if let FilesKey::Conversation(c) = &key {
            if let Some(conv) = self.model.conversations.get(c).cloned() {
                if self.conv_files.as_ref().is_some_and(|f| f.conv == *c && f.in_tab) {
                    return self.conv_files_panel(t, &conv, cx);
                }
            }
        }
        let r = self.sync_view.clone().unwrap_or_default();
        let me = self.model.me.clone();
        let (title, root, share, status) = match &key {
            FilesKey::Received => ("From conversations".to_owned(), crate::app::download_dir(), None, None),
            FilesKey::Folder(id) => {
                let f = r.folders.iter().find(|f| f.id == *id).cloned();
                let s = r.shares.iter().find(|s| s.id == *id).cloned();
                (f.as_ref().map(|f| f.label.clone()).unwrap_or_else(|| id.clone()), f.as_ref().map(|f| std::path::PathBuf::from(&f.path)).unwrap_or_default(), s, f)
            }
            FilesKey::Conversation(c) => {
                let mine = r.shares.iter().find(|s| s.conv.as_ref() == Some(c) && s.owner == me).or_else(|| r.shares.iter().find(|s| s.conv.as_ref() == Some(c)));
                let root = mine.map(|s| std::path::PathBuf::from(&s.path).parent().map(|p| p.to_path_buf()).unwrap_or_default()).unwrap_or_default();
                (self.conv_title_of(c), root, None, None)
            }
        };
        let dir = self.files.dir.clone().unwrap_or_else(|| root.clone());
        let readonly = status.as_ref().is_some_and(|f| f.kind == "receiveonly");
        let mut top = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .px(px(S3 + 4.))
            .when(!self.narrow, |d| d.pr(px(S3 + 4. + CLOSE_W)))
            .py(px(8.))
            .border_b_1()
            .border_color(t.border)
            .when(self.narrow, |d| d.child(button("files-back", G_BACK, "", t, false).on_click(cx.listener(|this, _, _, cx| this.files_close(cx)))))
            .child(div().flex().flex_col().flex_1().min_w(px(0.)).child(div().truncate().text_color(t.bright).font_weight(FontWeight::BOLD).child(title)).child(small(t, dir.display().to_string(), t.muted).truncate()));
        if dir != root && dir.starts_with(&root) {
            top = top.child(button("files-up", G_UNDO, "up", t, false).on_click(cx.listener(|this, _, _, cx| this.files_up(cx))));
        }
        let d2 = dir.clone();
        top = top.child(button("files-manager", G_FOLDER, "open in file manager", t, false).on_click(cx.listener(move |this, _, _, cx| this.open_outside_checked(&d2, cx))));
        if let FilesKey::Folder(id) = &key {
            let can_share = share.as_ref().is_none_or(|s| s.owner == me);
            if can_share {
                let id2 = id.clone();
                top = top.child(button("files-share", G_USER_PLUS, "share…", t, false).on_click(cx.listener(move |this, _, window, cx| this.ask_share_with(&id2, window, cx))));
            }
            if let Some(s) = &share {
                let id3 = s.id.clone();
                if s.owner != me {
                    top = top.child(button("files-leave", G_TIMES, if self.is_armed(&format!("leave:{id3}")) { "leave?" } else { "leave" }, t, false).on_click(cx.listener(move |this, _, _, cx| this.leave_share_ui(&id3, cx))));
                }
            }
            if readonly && status.as_ref().is_some_and(|f| f.local_changed > 0) {
                let id4 = id.clone();
                top = top.child(button("files-revert", G_UNDO, "undo my changes", t, false).on_click(cx.listener(move |this, _, _, cx| this.revert_folder(&id4, cx))));
            }
        }
        let mut body = div().id("files-body").flex().flex_col().flex_1().overflow_y_scroll();
        if let Some(f) = &status {
            if !f.error.is_empty() {
                body = body.child(div().px(px(S3 + 4.)).pt(px(6.)).child(small(t, f.error.clone(), t.red)));
            }
            if readonly {
                body = body.child(div().px(px(S3 + 4.)).pt(px(6.)).child(small(
                    t,
                    "You read this folder: what you change or delete stays on your side (\"undo my changes\" brings the shared files back).",
                    t.muted,
                )));
            }
        }
        body = body.child(self.files_members(t, &key, share.as_ref(), &r, cx));
        // The files.
        body = body.child(head(t, "files"));
        if self.files.entries.is_empty() {
            body = body.child(div().px(px(S3 + 4.)).child(small(t, if readonly { "empty" } else { "empty: drop files here" }, t.muted)));
        }
        for e in &self.files.entries {
            body = body.child(self.file_row(t, e, cx));
        }
        let accent_bg = t.accent_bg;
        div()
            .id("files-pane")
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .child(top)
            .child(body)
            .when(!readonly && !matches!(key, FilesKey::Conversation(_)), |d| {
                d.drag_over::<ExternalPaths>(move |s, _, _, _| s.bg(accent_bg)).on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| this.files_drop(paths.paths().to_vec(), cx)))
            })
            .into_any_element()
    }

    fn file_row(&self, t: &Theme, e: &FileEntry, cx: &mut Context<Self>) -> AnyElement {
        let on = self.files.picked.as_ref() == Some(&e.path);
        let p = e.path.clone();
        let dir = e.dir;
        let when = if e.modified > 0 { crate::render::when(e.modified) } else { String::new() };
        let mut row = div()
            .id(SharedString::from(format!("file-{}", e.path.display())))
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(S3 + 4.))
            .py(px(4.))
            .cursor_pointer()
            .when(on, |d| d.bg(t.raised))
            .hover(|d| d.bg(t.raised))
            .child(div().flex_none().text_color(if dir { t.accent_text } else { t.muted }).child(if dir { G_FOLDER } else { G_FILE }))
            .child(div().flex_1().min_w(px(0.)).truncate().text_color(if on { t.accent_text } else { t.bright }).child(e.name.clone()))
            .child(div().flex_none().text_size(px(t.size - 2.)).text_color(t.muted).child(if dir { String::new() } else { crate::sync::size(e.size) }))
            .child(div().flex_none().w(px(90.)).text_size(px(t.size - 2.)).text_color(t.muted).child(when))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                if dir {
                    this.files_enter(&p, cx);
                } else if ev.click_count == 2 {
                    this.files_activate(&p, cx);
                } else {
                    this.files.picked = Some(p.clone());
                    cx.notify();
                }
            }));
        let mut col = None;
        if !e.conflicts.is_empty() {
            let mut warn = div().flex().flex_col().gap(px(2.)).px(px(S3 + 30.)).pb(px(4.));
            for (i, copy) in e.conflicts.iter().enumerate() {
                let (f1, c1, f2, c2) = (e.path.clone(), copy.clone(), e.path.clone(), copy.clone());
                let from = copy.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                warn = warn.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.))
                        .child(small(t, format!("conflict: another device changed it too ({from})"), t.yellow))
                        .child(button(SharedString::from(format!("cf-this-{}-{i}", e.path.display())), G_CHECK, "keep this", t, false).on_click(cx.listener(move |this, _, _, cx| this.resolve_conflict(&f1, &c1, false, cx))))
                        .child(button(SharedString::from(format!("cf-other-{}-{i}", e.path.display())), G_EXCHANGE, "keep the other", t, false).on_click(cx.listener(move |this, _, _, cx| this.resolve_conflict(&f2, &c2, true, cx)))),
                );
            }
            col = Some(warn);
        }
        if on && !dir {
            let (a, b, c) = (e.path.clone(), e.path.clone(), e.path.clone());
            let d = e.path.clone();
            let armed = self.is_armed(&format!("del:{}", e.path.display()));
            row = row
                .child(button("file-open", G_EXPAND, "open", t, false).on_click(cx.listener(move |this, _, _, cx| this.files_activate(&a, cx))))
                .child(button("file-show", G_FOLDER, "show in folder", t, false).on_click(cx.listener(move |this, _, _, cx| this.open_outside_checked(b.parent().unwrap_or(&b), cx))))
                .child(button("file-copy", G_COPY, "copy path", t, false).on_click(cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(c.display().to_string()));
                    this.show_flash("path copied", cx);
                })))
                .child(button("file-del", G_TRASH, if armed { "delete?" } else { "" }, t, armed).text_color(if armed { t.red } else { t.muted }).on_click(cx.listener(move |this, _, _, cx| this.files_delete(&d, cx))));
        }
        match col {
            Some(w) => div().flex().flex_col().child(row).child(w).into_any_element(),
            None => row.into_any_element(),
        }
    }

    /// Who has the folder: the owner and members (reading or writing), your devices, and
    /// the path to each device that syncs it.
    fn files_members(&self, t: &Theme, key: &FilesKey, share: Option<&crate::shares::Share>, r: &crate::sync::Report, cx: &mut Context<Self>) -> gpui::Div {
        let me = self.model.me.clone();
        let mut g = div().flex().flex_col().child(head(t, "members"));
        let line = |name: String, what: String, c: Hsla| div().flex().items_center().gap(px(8.)).px(px(S3 + 4.)).py(px(3.)).child(div().flex_1().min_w(px(0.)).truncate().text_color(t.text).child(name)).child(small(t, what, c));
        // Devices that sync it, with the path (relayed: slow for large files).
        let path_of = |d: &crate::sync::DeviceLine| match d.path {
            Some(p) if d.relayed => (format!("{} · slow for large files", p.label()), t.yellow),
            Some(p) => (p.label().to_string(), t.green),
            None if d.connected => ("connected".to_string(), t.green),
            None => ("not connected now".to_string(), t.muted),
        };
        match (key, share) {
            (FilesKey::Received, _) => return g.child(line("this device".into(), "files you received in conversations".into(), t.muted)),
            (FilesKey::Conversation(c), _) => {
                for s in r.shares.iter().filter(|s| s.conv.as_ref() == Some(c)) {
                    let k = FilesKey::Folder(s.id.clone());
                    let who = if s.owner == me { "you".to_owned() } else { self.model.name_of(&s.owner) };
                    g = g.child(
                        div()
                            .id(SharedString::from(format!("conv-share-{}", s.id)))
                            .cursor_pointer()
                            .hover(|d| d.bg(t.raised))
                            .child(line(format!("{who}: {}", s.label), if s.owner == me { "you write".into() } else if s.can_write(&me) { "you write too".into() } else { "you read".into() }, t.muted))
                            .on_click(cx.listener(move |this, _, _, cx| this.files_open(k.clone(), cx))),
                    );
                }
                return g;
            }
            _ => {}
        }
        let Some(s) = share else {
            // A folder of your own devices.
            for d in r.devices.iter().filter(|d| d.uri.is_empty()) {
                let (p, c) = path_of(d);
                g = g.child(line(if d.name.is_empty() { d.device[..d.device.len().min(8)].to_owned() } else { d.name.clone() }, p, c));
            }
            if r.devices.iter().all(|d| !d.uri.is_empty()) {
                g = g.child(line("your other devices".into(), "none heard yet: start Copper with sync on there".into(), t.muted));
            }
            return g;
        };
        let admin = s.is_admin(&me);
        let owner = if s.owner == me { "you".to_owned() } else { self.model.name_of(&s.owner) };
        g = g.child(line(owner, "owner · writes".into(), t.muted));
        if admin && s.members.len() > 1 {
            let all = s.members.iter().all(|m| m.write);
            let f = s.id.clone();
            g = g.child(
                line("everybody".into(), String::new(), t.muted)
                    .child(button("member-w-all", if all { G_PENCIL } else { G_EYE }, if all { "everybody writes" } else { "set everybody to write" }, t, all).on_click(cx.listener(move |this, _, _, cx| this.set_member_write(&f, "all", !all, cx)))),
            );
        }
        for m in &s.members {
            let name = if m.uri == me { "you".to_owned() } else { self.model.name_of(&m.uri) };
            let mut row = line(name, String::new(), t.muted);
            if admin && m.uri != me {
                let (f, u, w) = (s.id.clone(), m.uri.clone(), !m.write);
                row = row.child(button(SharedString::from(format!("member-w-{}", m.uri)), if m.write { G_PENCIL } else { G_EYE }, if m.write { "writes" } else { "reads" }, t, m.write).on_click(cx.listener(move |this, _, _, cx| this.set_member_write(&f, &u, w, cx))));
                if s.owner == me {
                    let (f, u, a) = (s.id.clone(), m.uri.clone(), !m.admin);
                    row = row.child(button(SharedString::from(format!("member-a-{}", m.uri)), G_USERS, if m.admin { "admin" } else { "member" }, t, m.admin).on_click(cx.listener(move |this, _, _, cx| this.set_member_admin(&f, &u, a, cx))));
                }
            } else {
                row = row.child(small(t, if m.write { "writes" } else { "reads" }, t.muted));
            }
            g = g.child(row);
        }
        // Their devices and ours, and how each is reached.
        let devices: Vec<&crate::sync::DeviceLine> = r.devices.iter().filter(|d| d.uri.is_empty() || s.has(&d.uri)).collect();
        if !devices.is_empty() {
            g = g.child(head(t, "devices"));
        }
        for d in devices {
            let (p, c) = path_of(d);
            let name = if d.uri.is_empty() { format!("your {}", if d.name.is_empty() { "device" } else { &d.name }) } else { format!("{} · {}", self.model.name_of(&d.uri), d.name) };
            let mut row = line(name, p, c);
            if d.uri.is_empty() {
                let on = !s.off.contains(&d.syncthing);
                let (f, st) = (s.id.clone(), d.syncthing.clone());
                row = row.child(button(SharedString::from(format!("dev-on-{}", d.device)), G_CHECK, if on { "on" } else { "off" }, t, on).on_click(cx.listener(move |this, _, _, cx| this.set_folder_device(&f, &st, !on, cx))));
            }
            g = g.child(row);
        }
        g
    }

    /// A conversation's files (discussion `2026-12-01-files-view`): the same view in place
    /// of the messages and on the right of the files tab. At the top, Chat and the folders
    /// added next to it; inside, the files with owner, kind, size and date, sortable.
    pub(super) fn conv_files_panel(&self, t: &Theme, conv: &crate::model::Conversation, cx: &mut Context<Self>) -> AnyElement {
        let Some(cf) = self.conv_files.as_ref() else { return div().into_any_element() };
        let me = self.model.me.clone();
        let folder = match &cf.at {
            ConvAt::Folder(id, _) => self.sync.store.shares.get(id).cloned(),
            _ => None,
        };
        // Where we are: Files › Chat, or Files › folder › sub-folders.
        let mut crumbs = div().flex().flex_1().min_w(px(0.)).items_center().gap(px(4.)).overflow_hidden();
        let crumb = |id: String, label: String, last: bool, at: ConvAt| {
            div()
                .id(SharedString::from(id))
                .flex_none()
                .max_w(px(220.))
                .truncate()
                .text_color(if last { t.bright } else { t.muted })
                .when(last, |d| d.font_weight(FontWeight::BOLD))
                .when(!last, |d| d.cursor_pointer().hover(|d| d.text_color(t.accent_text)).on_click(cx.listener(move |this, _, _, cx| this.conv_files_go(at.clone(), cx))))
                .child(label)
        };
        let sep = || div().flex_none().text_color(t.muted).child("›");
        crumbs = crumbs.child(crumb("cf-crumb-top".into(), "Files".into(), cf.at == ConvAt::Top, ConvAt::Top));
        match &cf.at {
            ConvAt::Top => {}
            ConvAt::Chat => crumbs = crumbs.child(sep()).child(crumb("cf-crumb-chat".into(), "Chat".into(), true, ConvAt::Chat)),
            ConvAt::Folder(id, sub) => {
                let parts: Vec<String> = sub.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
                let label = folder.as_ref().map(|s| s.label.clone()).unwrap_or_else(|| id.clone());
                crumbs = crumbs.child(sep()).child(crumb("cf-crumb-f".into(), label, parts.is_empty(), ConvAt::Folder(id.clone(), Default::default())));
                let mut acc = std::path::PathBuf::new();
                for (i, part) in parts.iter().enumerate() {
                    acc.push(part);
                    crumbs = crumbs.child(sep()).child(crumb(format!("cf-crumb-{i}"), part.clone(), i + 1 == parts.len(), ConvAt::Folder(id.clone(), acc.clone())));
                }
            }
        }
        let mut top = div().flex().flex_none().flex_wrap().items_center().gap(px(6.)).px(px(S3 + 4.)).when(cf.in_tab && !self.narrow, |d| d.pr(px(S3 + 4. + CLOSE_W))).py(px(8.)).border_b_1().border_color(t.hair);
        if cf.in_tab && self.narrow {
            top = top.child(button("files-back", G_BACK, "", t, false).on_click(cx.listener(|this, _, _, cx| this.files_close(cx))));
        }
        if cf.at != ConvAt::Top {
            top = top.child(button("cf-up", G_BACK, "", t, false).tooltip(tip(t, "up")).on_click(cx.listener(|this, _, _, cx| this.conv_files_up(cx))));
        }
        top = top.child(crumbs);
        let writable = folder.as_ref().is_none_or(|s| s.can_write(&me));
        if cf.at != ConvAt::Chat && writable {
            top = top.child(button("cf-new-folder", G_PLUS, "new folder", t, false).on_click(cx.listener(|this, _, window, cx| this.conv_folder_ask(window, cx))));
        }
        top = top.child(button("cf-manager", G_FOLDER, "open in file browser", t, false).on_click(cx.listener(|this, _, _, cx| match this.conv_files_dir() {
            Some(d) if d.is_dir() => this.open_outside_checked(&d, cx),
            _ => this.show_flash("nothing on disk yet: the folder appears with the first synced file", cx),
        })));
        if !cf.in_tab {
            top = top.child(button("cf-close", G_COMMENT, "messages", t, false).on_click(cx.listener(|this, _, _, cx| this.conv_files_toggle(cx))));
        }

        let mut body = div().id("cf-body").flex().flex_col().flex_1().min_h(px(0.)).overflow_y_scroll();
        // Naming a new folder (and, next to Chat, who edits it).
        if self.mode == Mode::NewFolder && cf.new_folder.is_some() {
            let chosen = cf.new_folder.unwrap_or_default();
            let mut dialog = div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .m(px(S3))
                .p(px(12.))
                .bg(t.raised)
                .border_1()
                .border_color(t.accent)
                .child(div().text_color(t.bright).font_weight(FontWeight::BOLD).child(if cf.at == ConvAt::Top { "New folder, shared with the conversation" } else { "New folder" }))
                .child(self.input.clone());
            if cf.at == ConvAt::Top {
                let mut modes = div().flex().flex_col().gap(px(4.));
                for (m, name, what) in crate::shares::MODES {
                    let on = chosen == m;
                    let soon = m == "own";
                    modes = modes.child(
                        div()
                            .id(SharedString::from(format!("cf-mode-{m}")))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .px(px(8.))
                            .py(px(4.))
                            .border_1()
                            .border_color(if on { t.accent } else { t.hair })
                            .when(on, |d| d.bg(t.accent.opacity(0.15)))
                            .when(soon, |d| d.opacity(0.5))
                            .when(!soon, |d| d.cursor_pointer().hover(|d| d.border_color(t.bright)).on_click(cx.listener(move |this, _, window, cx| this.conv_folder_mode(m, window, cx))))
                            .child(div().flex_none().text_color(if on { t.accent_text } else { t.muted }).child(if on { G_CHECK } else { G_CIRCLE }))
                            .child(div().flex_none().text_color(t.bright).child(name))
                            .child(small(t, if soon { format!("{what} (not built yet)") } else { what.to_owned() }, t.muted).truncate()),
                    );
                }
                dialog = dialog.child(modes);
            }
            body = body.child(
                dialog.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(primary("cf-create", G_CHECK, "create", t).on_click(cx.listener(|this, _, window, cx| this.conv_folder_submit(window, cx))))
                        .child(button("cf-cancel", G_TIMES, "cancel", t, false).on_click(cx.listener(|this, _, window, cx| this.conv_folder_cancel(window, cx))))
                        .child(div().flex_1())
                        .child(small(t, "enter: create · esc: cancel", t.muted)),
                ),
            );
        }
        match &cf.at {
            ConvAt::Top => {
                let n = cf.items.len();
                let bytes: u64 = cf.items.iter().map(|i| i.size).sum();
                body = body.child(self.cf_folder_row(t, "cf-chat", "Chat", format!("{n} {} · {} · each edits their own", if n == 1 { "file" } else { "files" }, crate::sync::size(bytes)), ConvAt::Chat, cx));
                let mut folders: Vec<crate::shares::Share> = self.sync.store.folders_of(&conv.id).cloned().collect();
                folders.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
                for s in folders {
                    let owner = if s.owner == me { "yours".to_owned() } else { format!("{}'s", self.model.name_of(&s.owner)) };
                    let mode = crate::shares::mode_name(s.mode.as_deref().unwrap_or_default());
                    let access = if s.can_write(&me) { "you edit" } else { "you read" };
                    body = body.child(self.cf_folder_row(t, &format!("cf-folder-{}", s.id), &s.label, format!("{mode} · {owner} · {access}"), ConvAt::Folder(s.id.clone(), Default::default()), cx));
                }
                // Offered and not joined yet.
                let mut offers: Vec<crate::shares::Offer> = self.sync.store.offers.values().filter(|o| o.conv.as_deref() == Some(conv.id.as_str()) && o.mode.is_some()).cloned().collect();
                offers.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
                for o in offers {
                    let mode = crate::shares::mode_name(o.mode.as_deref().unwrap_or_default());
                    let (j, d) = (o.folder.clone(), o.folder.clone());
                    body = body.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .px(px(S3 + 4.))
                            .py(px(7.))
                            .child(div().flex_none().text_color(t.muted).child(G_FOLDER))
                            .child(div().flex().flex_col().flex_1().min_w(px(0.)).child(div().truncate().text_color(t.text).child(o.label.clone())).child(small(t, format!("{mode} · {}'s · offered to you", self.model.name_of(&o.owner)), t.muted).truncate()))
                            .child(primary(SharedString::from(format!("cf-join-{}", o.folder)), G_CHECK, "join", t).on_click(cx.listener(move |this, _, _, cx| this.join_share_ui(&j, cx))))
                            .child(button(SharedString::from(format!("cf-decline-{}", o.folder)), G_TIMES, "not now", t, false).on_click(cx.listener(move |this, _, _, cx| this.decline_share(&d, cx)))),
                    );
                }
                if self.sync.st.is_none() {
                    body = body.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .px(px(S3 + 4.))
                            .pt(px(10.))
                            .child(small(t, "Folders next to Chat are shared with the members and kept the same on their devices: they need sync.", t.muted))
                            .child(div().flex().child(primary("cf-sync-on", G_EXCHANGE, "turn sync on", t).on_click(cx.listener(|this, _, _, cx| this.sync_switch(true, cx))))),
                    );
                } else {
                    body = body.child(div().px(px(S3 + 4.)).pt(px(10.)).child(small(t, "new folder: a folder shared with the members, next to Chat. Files dropped here are sent in the chat.", t.muted)));
                }
            }
            ConvAt::Chat => {
                body = body.child(self.cf_columns(t, cf, cx));
                if cf.items.is_empty() {
                    body = body.child(div().px(px(S3 + 4.)).py(px(8.)).child(small(t, "nothing sent yet: drop files here to send them in the chat", t.muted)));
                }
                for it in &cf.items {
                    body = body.child(self.conv_file_row(t, it, cf.picked.as_deref() == Some(it.key.as_str()), cx));
                }
            }
            ConvAt::Folder(..) => {
                body = body.child(self.cf_columns(t, cf, cx));
                if cf.entries.is_empty() {
                    body = body.child(div().px(px(S3 + 4.)).py(px(8.)).child(small(t, if writable { "empty: drop files here" } else { "empty" }, t.muted)));
                }
                let owner = folder.as_ref().filter(|s| s.mode.as_deref() == Some("owner")).map(|s| if s.owner == me { "you".to_owned() } else { self.model.name_of(&s.owner) }).unwrap_or_default();
                for e in &cf.entries {
                    body = body.child(self.cf_entry_row(t, e, &owner, cf.picked.as_deref() == Some(&*e.path.to_string_lossy()), cx));
                }
            }
        }
        let sel = t.sel;
        div()
            .id("conv-files")
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .child(top)
            .child(body)
            .when(writable, |d| d.drag_over::<ExternalPaths>(move |s, _, _, _| s.bg(sel)).on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| this.conv_files_drop(paths.paths().to_vec(), cx))))
            .into_any_element()
    }

    fn cf_folder_row(&self, t: &Theme, id: &str, label: &str, sub: String, at: ConvAt, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id(SharedString::from(id.to_owned()))
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(S3 + 4.))
            .py(px(7.))
            .cursor_pointer()
            .hover(|d| d.bg(t.raised))
            .child(div().flex_none().text_color(t.accent_text).child(G_FOLDER))
            .child(div().flex().flex_col().flex_1().min_w(px(0.)).child(div().truncate().text_color(t.bright).child(label.to_owned())).child(small(t, sub, t.muted).truncate()))
            .on_click(cx.listener(move |this, _, _, cx| this.conv_files_go(at.clone(), cx)))
            .into_any_element()
    }

    /// The column headers: a click sorts by the column, again turns the order round.
    fn cf_columns(&self, t: &Theme, cf: &crate::app::ConvFiles, cx: &mut Context<Self>) -> AnyElement {
        let col = |by: FileSort, label: &'static str, w: Option<f32>| {
            let on = cf.sort.0 == by;
            let arrow = if on { if cf.sort.1 { " ↓" } else { " ↑" } } else { "" };
            div()
                .id(SharedString::from(format!("cf-sort-{label}")))
                .when_some(w, |d, w| d.flex_none().w(px(w)))
                .when(w.is_none(), |d| d.flex_1().min_w(px(0.)))
                .text_size(px(t.size - 2.5))
                .text_color(if on { t.accent_text } else { t.muted })
                .cursor_pointer()
                .hover(|d| d.text_color(t.bright))
                .child(format!("{}{arrow}", sentence(label)))
                .on_click(cx.listener(move |this, _, _, cx| this.conv_files_sort(by, cx)))
        };
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(S3 + 4.))
            .py(px(5.))
            .border_b_1()
            .border_color(t.hair)
            .child(div().flex_none().w(px(16.)))
            .child(col(FileSort::Name, "name", None))
            .when(!self.narrow, |d| d.child(col(FileSort::Owner, "owner", Some(COL_OWNER))).child(col(FileSort::Kind, "kind", Some(COL_KIND))))
            .child(col(FileSort::Size, "size", Some(COL_SIZE)))
            .child(col(FileSort::Date, if cf.at == ConvAt::Chat { "sent" } else { "changed" }, Some(COL_DATE)))
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn cf_cells(&self, t: &Theme, icon: Icon, icon_c: Hsla, name: String, name_c: Hsla, owner: String, kind: &str, size: String, date: String) -> gpui::Div {
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(div().flex_none().w(px(16.)).text_color(icon_c).child(icon))
            .child(div().flex_1().min_w(px(0.)).truncate().text_color(name_c).child(name))
            .when(!self.narrow, |d| {
                d.child(div().flex_none().w(px(COL_OWNER)).truncate().text_size(px(t.size - 2.)).text_color(t.muted).child(owner))
                    .child(div().flex_none().w(px(COL_KIND)).truncate().text_size(px(t.size - 2.)).text_color(t.muted).child(kind.to_owned()))
            })
            .child(div().flex_none().w(px(COL_SIZE)).text_size(px(t.size - 2.)).text_color(t.muted).child(size))
            .child(div().flex_none().w(px(COL_DATE)).truncate().text_size(px(t.size - 2.)).text_color(t.muted).child(date))
    }

    fn conv_file_row(&self, t: &Theme, it: &ConvFile, on: bool, cx: &mut Context<Self>) -> AnyElement {
        let here = it.path.is_some();
        let who = if it.from == self.model.me { "you".to_owned() } else { self.model.name_of(&it.from) };
        let key = it.key.clone();
        let cells = self.cf_cells(
            t,
            if here { G_FILE } else { G_DOWNLOAD },
            if on || !here { t.accent } else { t.muted },
            it.name.clone(),
            if on { t.accent } else if here { t.bright } else { t.text },
            who,
            category_label(it.cat),
            if it.size > 0 { crate::sync::size(it.size) } else { String::new() },
            if it.ts > 0 { crate::render::when(it.ts) } else { String::new() },
        );
        let row = div()
            .id(SharedString::from(format!("cf-file-{}", it.key)))
            .flex()
            .flex_col()
            .px(px(S3 + 4.))
            .py(px(4.))
            .cursor_pointer()
            .when(on, |d| d.bg(t.raised))
            .hover(|d| d.bg(t.raised))
            .child(cells)
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                if ev.click_count == 2 {
                    this.conv_file_activate(&key, cx);
                } else {
                    this.conv_files_pick(&key, cx);
                }
            }));
        if !on {
            return row.into_any_element();
        }
        let k = it.key.clone();
        let mut acts = div().flex().flex_wrap().gap(px(4.)).pl(px(24.)).pt(px(4.));
        acts = acts.child(button("cf-open", if here { G_EXPAND } else { G_DOWNLOAD }, if here { "open" } else { "download" }, t, false).on_click(cx.listener(move |this, _, _, cx| this.conv_file_activate(&k, cx))));
        if let Some(p) = it.path.clone() {
            acts = acts.child(self.cf_path_actions(t, p, cx));
        }
        row.child(acts).into_any_element()
    }

    fn cf_entry_row(&self, t: &Theme, e: &FileEntry, owner: &str, on: bool, cx: &mut Context<Self>) -> AnyElement {
        let key = e.path.to_string_lossy().into_owned();
        let kind = if e.dir { "folder" } else { category_label(crate::shares::chat_category(&e.name)) };
        let cells = self.cf_cells(
            t,
            if e.dir { G_FOLDER } else { G_FILE },
            if e.dir || on { t.accent } else { t.muted },
            e.name.clone(),
            if on { t.accent } else { t.bright },
            owner.to_owned(),
            kind,
            if e.dir { String::new() } else { crate::sync::size(e.size) },
            if e.modified > 0 { crate::render::when(e.modified) } else { String::new() },
        );
        let dir = e.dir;
        let k2 = key.clone();
        let row = div()
            .id(SharedString::from(format!("cf-entry-{key}")))
            .flex()
            .flex_col()
            .px(px(S3 + 4.))
            .py(px(4.))
            .cursor_pointer()
            .when(on, |d| d.bg(t.raised))
            .hover(|d| d.bg(t.raised))
            .child(cells)
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                if dir || ev.click_count == 2 {
                    this.conv_file_activate(&k2, cx);
                } else {
                    this.conv_files_pick(&k2, cx);
                }
            }));
        if !on || dir {
            return row.into_any_element();
        }
        let p = e.path.clone();
        let p2 = p.clone();
        let acts = div()
            .flex()
            .flex_wrap()
            .gap(px(4.))
            .pl(px(24.))
            .pt(px(4.))
            .child(button("cf-open", G_EXPAND, "open", t, false).on_click(cx.listener(move |this, _, _, cx| this.files_activate(&p2, cx))))
            .child(self.cf_path_actions(t, p, cx));
        row.child(acts).into_any_element()
    }

    /// Show in folder and copy path, for a file on this device.
    fn cf_path_actions(&self, t: &Theme, p: std::path::PathBuf, cx: &mut Context<Self>) -> gpui::Div {
        let c = p.clone();
        div()
            .flex()
            .gap(px(4.))
            .child(button("cf-show", G_FOLDER, "show in folder", t, false).on_click(cx.listener(move |this, _, _, cx| this.open_outside_checked(p.parent().unwrap_or(&p), cx))))
            .child(button("cf-copy", G_COPY, "copy path", t, false).on_click(cx.listener(move |this, _, _, cx| {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(c.display().to_string()));
                this.show_flash("path copied", cx);
            })))
    }
}
