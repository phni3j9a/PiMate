use super::sheet_chat::copy_attach;
use super::*;
fn child_activity(rows: &Rows, info: &Value) -> (usize, &'static str) {
    if rows.group("runWatch").is_empty() {
        let counts = &info["subagents"];
        let active = counts["active"]
            .as_u64()
            .unwrap_or(0)
            .saturating_sub(counts["waiting"].as_u64().unwrap_or(0));
        (active as usize, "実行・開始待ち")
    } else {
        let counts = rows.subagent_counts();
        match counts.get("running") {
            Some(&n) => (n, "実行中"),
            None => (counts.get("queued").copied().unwrap_or(0), "開始待ち"),
        }
    }
}
impl Desktop {
    pub(super) fn reconnect_hint(&self, p: &Colors) -> Option<Div> {
        let (h, pi) = self.selected.as_ref()?;
        let m = self.machines.get(h)?;
        if !matches!(
            m.rows.get("host", "connection").as_str(),
            Some("offline" | "connecting" | "reconnecting")
        ) {
            return None;
        }
        // Offline, there is no current session. Group only this Pi's unconfirmed sends and label
        // their original destination; restoring or re-sending waits for a live Page.
        let drafts = m
            .rows
            .group("draft")
            .iter()
            .filter(|(_, d)| d["instanceId"] == *pi && d["status"] == "unconfirmed");
        let count = drafts.clone().count();
        let detail = if count == 0 {
            "接続が戻るまで送信できません。下書きは保持しています。".into()
        } else {
            format!("{count} 件の送信が未確認です。自動では再送しません。")
        };
        let conn = m.conn.clone();
        let banner = div()
            .w_full()
            .min_h(px(36.))
            .px(px(12.))
            .py(px(4.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .bg(p.wait_soft)
            .border_b_1()
            .border_color(p.wait_line)
            .f12()
            .text_color(p.wait_ink)
            .child(icon("offline", 14., p.wait_ink))
            .child(
                div()
                    .w6()
                    .child(format!("{} につなぎ直しています", m.registration.name)),
            )
            .child(detail)
            .child(div().flex_1())
            .child(
                Button::new("retry-chat")
                    .small()
                    .label("今すぐつなぎ直す")
                    .on_click(move |_, _, _| conn.retry_now()),
            );
        Some(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(banner)
                .children(self.state.unsent_sessions(h, pi).map(|dest| {
                    p.caption(format!("{NOT_SENT}（送信先: {dest}）"))
                        .text_color(p.wait_ink)
                        .px_4()
                        .py_1()
                }))
                .when(count > 0, |d| {
                    d.child(
                        div()
                            .id("offline-sends")
                            .overflow_y_scroll()
                            .child(ui::column(
                                div()
                                    .mx_4()
                                    .py_3()
                                    .flex()
                                    .flex_col()
                                    .items_end()
                                    .gap(px(8.))
                                    .children(drafts.map(|(_, draft)| {
                                        let text = draft["params"]["text"]
                                            .as_str()
                                            .filter(|s| !s.is_empty())
                                            .unwrap_or("添付画像");
                                        let dest =
                                            draft["sessionId"].as_str().unwrap_or("新規セッション");
                                        div()
                                            .max_w(relative(0.76))
                                            .child(
                                                div()
                                                    .rounded(px(theme::R_COMPOSER))
                                                    .rounded_br(px(3.))
                                                    .border_1()
                                                    .border_color(p.wait_line)
                                                    .px(px(12.))
                                                    .py(px(7.))
                                                    .prose()
                                                    .text_color(p.ink2)
                                                    .child(text.to_owned()),
                                            )
                                            .child(
                                                p.caption(format!("届いたか未確認 · {dest}"))
                                                    .text_color(p.wait_ink),
                                            )
                                    })),
                            )),
                    )
                }),
        )
    }

    pub(super) fn chat_area(
        &mut self,
        mut main: Div,
        key: EditorKey,
        question: Option<(String, Entity<super::chat_question::Form>)>,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        if self.receive_editor_text(w, cx) {
            self.bind_editor(w, cx);
        }
        let held = w.use_keyed_state("chat-page", cx, |_, _| None::<state::Page>);
        let background = self
            .navigation
            .as_ref()
            .is_some_and(|n| matches!(n.read(cx).route, Route::New(_)));
        let page = if let Some(page) = held.read(cx).clone().filter(|p| p.visible(self)) {
            page
        } else {
            let Some(page) = (if background || self.active_sheet().is_some() {
                self.background_chat()
            } else {
                self.open_chat().ok()
            }) else {
                return main;
            };
            if !background
                && self.active_sheet().is_none()
                && self.machines[&key.host].rows.get("view", "model")["id"].is_string()
                && self.machines[&key.host].rows.group("model").is_empty()
            {
                let pg = page.clone();
                cx.background_spawn(async move {
                    let _ = pg.sheet(state::SheetAction::Models).await;
                })
                .detach();
            }
            held.update(cx, |h, _| *h = Some(page.clone()));
            page
        };
        let send_page = page.clone();
        let stop_page = page.clone();
        let key_page = page.clone();
        let rows = &self.machines[&key.host].rows;
        let inspector = w.use_keyed_state(
            SharedString::from(format!(
                "inspector:{}:{:p}",
                self.epoch,
                Arc::as_ptr(&rows.view_life)
            )),
            cx,
            |_, _| super::chat_review::Inspector::default(),
        );
        let media = super::chat_media::Media {
            page: page.clone(),
            files: rows.get("view", "fileImages") == true,
            viewer: w.use_keyed_state(
                SharedString::from(format!("viewer:{:p}", Arc::as_ptr(&rows.view_life))),
                cx,
                |_, _| Default::default(),
            ),
        };
        let github_viewer = inspector
            .read(cx)
            .github
            .as_ref()
            .filter(|_| inspector.read(cx).tab == Some(Tab::Github))
            .and_then(|g| g.read(cx).github.viewer.clone());
        self.media_keys = std::iter::once(media.viewer.clone())
            .chain(github_viewer.clone())
            .find(|v| v.read(cx).has_photo());
        let mut viewer = media
            .panel(p, w, cx)
            .map(|panel| (media.viewer.clone(), panel))
            .or_else(|| {
                let viewer = github_viewer?;
                let panel = chat_media::Viewer::panel(&viewer, None, p, w, cx)?;
                Some((viewer, panel))
            });
        if let Some((host, pi, start, action)) = self.row_action.take()
            && key.host == host
            && key.instance == pi
            && rows.get("view", "startedAt").as_u64() == Some(start)
        {
            if action == RowAction::Shutdown {
                self.confirm_shutdown(&page, w, cx)
            } else {
                for viewer in self
                    .media_keys
                    .take()
                    .into_iter()
                    .chain(viewer.take().map(|(v, _)| v))
                {
                    viewer.update(cx, |v, cx| {
                        *v = Default::default();
                        cx.notify();
                    });
                }
                match action {
                    RowAction::Review => {
                        inspector.update(cx, |s, cx| s.load(page.clone(), None, true, cx))
                    }
                    RowAction::Agents => inspector.update(cx, |s, cx| {
                        s.tab = Some(Tab::Agents);
                        cx.notify();
                    }),
                    RowAction::Github if github_available(rows, &host, &pi) => {
                        Self::open_github_query(
                            &page,
                            &inspector,
                            pimate_protocol::GitHubQuery::List,
                            cx,
                        )
                    }
                    _ => (),
                }
            }
        }
        if let Some((viewer, panel)) = viewer {
            if self.media_keys.is_none() {
                self.media_keys = Some(viewer);
            }
            return main.child(panel);
        }
        if !background {
            self.chat_keys = Some((page.clone(), inspector.clone()));
        }
        let rows = &self.machines[&key.host].rows;
        let movement = rows.pending_move(&key, &self.drafts).or_else(|| {
            rows.pending_move_with(&key, |k| !self.state.attachments.images(k).is_empty())
        });
        let info = rows.get("instance", &key.instance);
        let running = rows.get("view", "status") == "running";
        let can_stop = rows.can_stop();
        let pc = rows.get("view", "pcPrompt");
        let blocked = !rows.group("question").is_empty() || !pc.is_null();
        let failed = info["failureText"].as_str().is_some_and(|e| !e.is_empty());
        let pc_only = rows.pc_only_wait();
        let status = if pc_only {
            "PC で操作待ち"
        } else if blocked {
            "入力待ち"
        } else if running {
            "作業中"
        } else if failed {
            "失敗"
        } else {
            "待機"
        };
        let machine = self.machines[&key.host].registration.name.clone();
        let path = tilde(info["cwd"].as_str().unwrap_or_default());
        let layout = Layout::of(w.viewport_size().width);
        // 760px 未満では、マシン／フォルダと右ペインの入口の文字を置く幅がない。
        let narrow = layout == Layout::Narrow;
        let shown = inspector.read(cx).tab;
        let stats = super::chat_review::change_stats(rows, w, cx);
        let (active_agents, activity) = child_activity(rows, info);
        let github = github_available(rows, &key.host, &key.instance).then(|| {
            Button::icon("pr", "pr")
                .accent()
                .selected(shown == Some(Tab::Github))
                .tooltip("GitHub — Issue / PR")
                .debug_selector(|| "nav-github".into())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_github(pimate_protocol::GitHubQuery::List, cx)
                }))
        });
        let agents = {
            let ins = inspector.clone();
            Button::new("agents")
                .ghost()
                .accent()
                .selected(shown == Some(Tab::Agents))
                .lead("agents")
                .tooltip("サブエージェント")
                .when(active_agents > 0 && !narrow, |b| {
                    b.child(active_agents.to_string())
                })
                .on_click(cx.listener(move |app, _, w, cx| {
                    ins.update(cx, |s, cx| {
                        s.tab = (s.tab != Some(Tab::Agents)).then_some(Tab::Agents);
                        s.run = None;
                        s.child = None;
                        cx.notify()
                    });
                    app.restore_input(w, cx)
                }))
        };
        let state = if blocked {
            State::Wait
        } else if running {
            State::Run
        } else if failed {
            State::Fail
        } else {
            State::Idle
        };
        let header = self
            .panel_header("chat-header", p, w, cx)
            .debug_selector(|| "chat-header".into())
            .child(
                div()
                    .flex_shrink()
                    .min_w_0()
                    .max_w(relative(if narrow { 0.6 } else { 0.46 }))
                    .child(
                        p.title(pi_title(info, "Pi").to_owned())
                            .id("chat-target-name")
                            .tooltip(ui::tooltip(format!(
                                "{} · Pi: {} · セッション: {}",
                                pi_title(info, "Pi"),
                                key.instance,
                                key.session.as_deref().unwrap_or("新規")
                            )))
                            .debug_selector(|| "chat-title".into()),
                    ),
            )
            .when(!narrow, |d| {
                d.child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        // 幅が足りないときは、状態のチップに重ねず右から切る。
                        .overflow_hidden()
                        .items_center()
                        .gap(px(6.))
                        .ml(px(4.))
                        .f12()
                        .text_color(p.ink3)
                        .child(icon("laptop", 13., p.ink3))
                        .child(div().flex_none().child(machine))
                        .child(div().flex_none().text_color(p.ink4).child("/"))
                        .child(div().min_w_0().truncate().mono().f(11.5, 18.).child(path)),
                )
            })
            .when(narrow, |d| {
                d.child(div().flex_1())
                    .children(ui::window_controls(p, w).filter(|_| shown.is_none()))
            });
        // At compact widths the session name gets its own line, not the space left between controls.
        let actions = if narrow {
            main = main.child(header);
            div()
                .id("chat-toolbar")
                .debug_selector(|| "chat-toolbar".into())
                .flex()
                .items_center()
                .h(px(38.))
                .flex_none()
                .px(px(10.))
                .gap(px(6.))
        } else {
            header
        };
        main = main.child(
            actions
                .child(
                    // 状態ごとの id: 開いたツールチップは作り直されないので、状態が変わったら閉じる。
                    // 狭いときも文字つきのチップを出すが、切れたときのためにツールチップにも状態名を出す。
                    p.chip(
                        state,
                        if active_agents > 0 {
                            format!("{status} · 子 {active_agents} {activity}")
                        } else {
                            status.to_owned()
                        },
                        self.turn_elapsed(&key.host, &key.instance).map(Into::into),
                    )
                    .id(status)
                    .debug_selector(|| "chat-status".into())
                    .tooltip(ui::tooltip(status)),
                )
                .when(narrow, |d| d.child(div().flex_1()))
                .when(!narrow, |d| d.child(p.vr()))
                .child(
                    self.review_button(&inspector, &page, cx)
                        .selected(shown == Some(Tab::Review))
                        .when_some(stats.filter(|_| !narrow), |b, (files, added, removed)| {
                            b.child(files.to_string()).child(
                                div()
                                    .flex()
                                    .gap(px(4.))
                                    .mono()
                                    .f(11., 18.)
                                    .when(added > 0, |d| {
                                        d.child(
                                            div().text_color(p.add_ink).child(format!("+{added}")),
                                        )
                                    })
                                    .when(removed > 0, |d| {
                                        d.child(
                                            div()
                                                .text_color(p.del_ink)
                                                .child(format!("−{removed}")),
                                        )
                                    }),
                            )
                        }),
                )
                .child(agents)
                .children(github)
                .child(self.session_menu(&page, rows, cx))
                // 右ペインを開いている間、ウィンドウの操作はそちらのヘッダーに置く。
                .children(ui::window_controls(p, w).filter(|_| !narrow && shown.is_none())),
        );
        main = main.child(self.conversation(&key, p, media, inspector.clone(), w, cx));
        // 会話の下の部品も、会話と同じ列にそろえる。
        let outer = main;
        let mut main = div()
            .flex()
            .flex_col()
            .min_w_0()
            .children(self.notices(p, cx));
        if let Some(rev) = movement {
            let shown = key.clone();
            let change = rows.get("notice", "sessionChanged");
            let via = match change["reason"].as_str() {
                Some("resume") => "/resume",
                Some("new") => "/new",
                Some("fork") => "/fork",
                _ => "",
            };
            main = main.child(
                div()
                    .mx_4()
                    .my(px(4.))
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(px(theme::R_ROW))
                    .bg(p.wait_soft)
                    .text_color(p.wait_ink)
                    .f12()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(p.pixel(State::Wait))
                    .child(div().w6().child("送信先が変わりました"))
                    .when(!via.is_empty(), |d| d.child(p.tag(via)))
                    .child(div().min_w_0().flex_1().child(format!(
                        "前の下書きは保持しています。送信先: {}",
                        key.session.as_deref().unwrap_or("新規セッション")
                    )))
                    .child(
                        Button::new("confirm-move")
                            .small()
                            .label("現在の送信先を確認")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.editor().as_ref() == Some(&shown) {
                                    this.machines
                                        .get_mut(&shown.host)
                                        .unwrap()
                                        .rows
                                        .confirm_move(&shown, rev);
                                    cx.notify();
                                }
                            })),
                    ),
            );
        }
        let pending_scroll = w
            .use_keyed_state(
                SharedString::from(format!("pending-scroll:{key:?}")),
                cx,
                |_, _| ScrollHandle::new(),
            )
            .read(cx)
            .clone();
        let mut chat = pending_panel("pending-drafts".into(), &pending_scroll)
            .f12()
            .text_color(p.ink2);
        for (id, d) in rows.group("draft") {
            if d["instanceId"] == key.instance && d["sessionId"].as_str() == key.session.as_deref()
            {
                let row = div()
                    .my(px(2.))
                    .px(px(10.))
                    .py(px(4.))
                    .rounded(px(theme::R_ROW));
                let text = d["params"]["text"].as_str().unwrap_or_default().to_owned();
                chat = chat.child(if d["status"] == "queued" {
                    row.bg(p.raised)
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .child(icon("reply", 13., p.ink3))
                        .child(div().flex_none().text_color(p.ink3).child("割り込み待ち"))
                        .child(div().min_w_0().flex_1().truncate().child(text))
                        .child(
                            div()
                                .flex_none()
                                .f11()
                                .text_color(p.ink3)
                                .child("次の区切りで反映"),
                        )
                } else if d["status"] == "sending" {
                    row.bg(p.accent_soft)
                        .text_color(p.accent_ink)
                        .child(format!("送信中: {text}"))
                } else {
                    row.bg(p.wait_soft)
                        .text_color(p.wait_ink)
                        .child(format!("未確認（自動再送しません）: {text}"))
                });
                if d["status"] == "unconfirmed"
                    && !self.composing
                    && !self.sending
                    && !self.state.attachments.busy()
                    && self.state.attachments.images(&key).is_empty()
                    && self.drafts.get(&key).is_none_or(String::is_empty)
                {
                    let pg = page.clone();
                    let id = id.clone();
                    chat = chat.child(
                        Button::new(SharedString::from(format!("restore-{id}")))
                            .debug_selector(|| "restore-draft".into())
                            .label("入力欄へ戻す")
                            .on_click(cx.listener(move |this, _, w, cx| {
                                if pg.visible(this) {
                                    if let Err(e) = this.restore_draft(&pg, id.clone(), w, cx) {
                                        this.notice = format!("復元できません: {e}")
                                    };
                                    cx.notify()
                                }
                            })),
                    );
                }
            }
        }
        main = main.child(
            div()
                .relative()
                .flex_shrink_0()
                .child(chat)
                .vertical_scrollbar(&pending_scroll),
        );
        if let Some((id, form)) = question {
            main = main.child(self.question_card(&page, &id, form, p, w, cx));
        }
        main = main.children(self.agent_summary(rows, &inspector));
        if pc_only {
            let terminal = div()
                .size(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .bg(p.wait_soft)
                .rounded(px(theme::R_ROW))
                .child(icon("terminal", 16., p.wait_ink));
            let title = div()
                .child(div().f14().w6().child("PC のターミナルで操作が必要です"))
                .children(
                    pc["title"]
                        .as_str()
                        .map(|t| p.caption(format!("Extension「{t}」の画面"))),
                );
            let command = copy_attach(rows).map(|copy| div().flex().flex_col().gap(px(6.))
                .child(copy.mono()).child(p.caption("PC のターミナルで実行すると同じ Pi の画面が開きます。Ctrl+\\ で切り離しても Pi は動き続けます。")));
            main = main.child(p.card().mx_4().my_2().p_4().flex().flex_col().gap(px(10.))
                .child(div().flex().items_center().gap(px(10.)).child(terminal).child(title))
                .child(div().f13().text_color(p.ink2).child("この画面はアプリからは操作できません。PC で操作が終わるまで、Pi はこのまま待ちます。"))
                .children(command));
        }
        if let Some(r) = rows
            .receipts
            .shown(&key.instance, rows.get("view", "startedAt").as_u64())
        {
            main = main.child(p.caption(r.description()).px_4());
        }
        let (suggestions, candidates) = if background || blocked || movement.is_some() {
            (None, None)
        } else {
            self.commands(&key, &page, p, w, cx)
        };
        self.slash_visible = suggestions.is_some();

        if let Some((_, input, _)) = &self.input {
            let movement = movement.is_some();
            let disabled = self.state.attachments.busy()
                || blocked
                || movement
                || self.sending
                || self.composing
                || (self.state.attachments.images(&key).is_empty()
                    && self.drafts.get(&key).is_none_or(|s| s.trim().is_empty()));
            let now = chrono::Utc::now().timestamp_millis() as u64;
            let allowances = self.machines[&key.host].conn.allowances(now);
            let gauges = std::iter::once((
                "コンテキスト",
                rows.get("view", "context")["percent"].as_f64(),
            ))
            .chain(allowances.iter().map(|a| {
                (
                    if a.source == "claude" {
                        "Claude"
                    } else {
                        "Codex"
                    },
                    a.gauge,
                )
            }))
            .collect::<Vec<_>>();
            let usage_hint = gauges
                .iter()
                .map(|(label, v)| {
                    format!(
                        "{label}: {}",
                        v.map_or_else(|| "未確認".into(), |n| format!("{n:.0}%"))
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
            let model = sheet_chat::model_display_name(rows, rows.get("view", "model"))
                .unwrap_or("モデル")
                .to_owned();
            let pg = page.clone();
            let usage_page = page.clone();
            let drop_page = page.clone();
            let paste_page = page.clone();
            let locked = blocked || movement;
            let room = self.image_room(&key);
            let thinking = rows.get("view", "thinking").as_str();
            let focused = input.focus_handle(cx).is_focused(w) && !locked;
            main = main
                .child(
                    p.composer(focused)
                        .id("chat-composer")
                        .relative()
                        .children(suggestions.map(|s| {
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .bottom(relative(1.))
                                .pb(px(6.))
                                .child(s)
                        }))
                        .on_drop(cx.listener(move |app, paths: &ExternalPaths, w, cx| {
                            if locked {
                                return;
                            }
                            app.add_images(
                                &drop_page,
                                chat_media::ImageInput::Files(paths.paths().to_vec()),
                                w,
                                cx,
                            )
                        }))
                        .capture_action(cx.listener(
                            move |app, _: &gpui_component::input::Paste, w, cx| {
                                if locked {
                                    cx.stop_propagation();
                                    return;
                                }
                                if let Some(read) = cx.clipboard_image_reader() {
                                    cx.stop_propagation();
                                    app.add_images(
                                        &paste_page,
                                        chat_media::ImageInput::Clipboard(read),
                                        w,
                                        cx,
                                    );
                                }
                            },
                        ))
                        .mx_4()
                        .mt(px(5.))
                        .pb(px(6.))
                        .children(self.attachments(&key, &page, p, w, cx))
                        .child(
                            super::context::editor(
                                div()
                                    .min_w_0()
                                    .px(px(10.))
                                    .pt(px(7.))
                                    .debug_selector(|| "composer-input".into()),
                                input.clone(),
                                locked,
                            )
                            .key_context("Composer")
                            .when_some(candidates, |div, c| c.bind(div, cx))
                            .on_action(cx.listener(move |this, _: &keys::Newline, w, cx| {
                                if !locked
                                    && !this.composing
                                    && let Some((_, input, _)) = &this.input
                                {
                                    input.update(cx, |s, cx| s.replace("\n", w, cx));
                                }
                            }))
                            .capture_action(cx.listener(move |this, e: &Enter, w, cx| {
                                if e.secondary == this.ctrl_enter {
                                    if !disabled {
                                        this.submit_chat(&key_page, w, cx);
                                    }
                                    cx.stop_propagation();
                                }
                            }))
                            .when(!locked, |b| {
                                b.child(Input::new(input).appearance(false).h(rems(2.4)))
                            })
                            .when(locked, |b| {
                                b.child(
                                    div()
                                        .track_focus(&input.focus_handle(cx))
                                        .h(rems(2.4))
                                        .prose()
                                        .text_color(p.ink3)
                                        .child(if movement {
                                            "送信先を確認すると入力できます"
                                        } else if pc_only {
                                            "PC での操作が終わると入力できます"
                                        } else {
                                            "上の質問に回答すると入力できます"
                                        }),
                                )
                            }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .px(px(6.))
                                .child(self.attach_button(&key, &page, blocked || movement, cx))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .flex_1()
                                        .min_w_0()
                                        .justify_between()
                                        .on_children_prepainted({
                                            let anchors = self.popover_anchors.clone();
                                            move |b, _, _| {
                                                if let [model, usage] = b.as_slice() {
                                                    anchors.set([model.origin, usage.origin])
                                                }
                                            }
                                        })
                                        .child(
                                            p.model_button("composer-model", model, thinking)
                                                .max_w(px(185. * self.size / 16.))
                                                .on_click(cx.listener(
                                                    move |app, e: &ClickEvent, w, cx| {
                                                        if pg.visible(app)
                                                            && (e.is_keyboard()
                                                                || !app.pointer_down_on_overlay)
                                                            && !app.overlay_open(w, cx)
                                                        {
                                                            app.show_sheet(
                                                                state::SheetPage::Model,
                                                                w,
                                                                cx,
                                                            )
                                                        }
                                                    },
                                                )),
                                        )
                                        .child(
                                            Button::new("composer-usage")
                                                .ghost()
                                                .tooltip(usage_hint)
                                                .child(
                                                    p.usage_glyph(
                                                        &gauges
                                                            .iter()
                                                            .map(|(_, v)| v.map(|n| n as f32))
                                                            .collect::<Vec<_>>(),
                                                    ),
                                                )
                                                .children(gauges.first().and_then(|(_, v)| *v).map(
                                                    |n| {
                                                        div()
                                                            .mono()
                                                            .f(11., 18.)
                                                            .text_color(p.ink3)
                                                            .child(format!("{n:.0}%"))
                                                    },
                                                ))
                                                .on_click(cx.listener(
                                                    move |app, e: &ClickEvent, w, cx| {
                                                        if usage_page.visible(app)
                                                            && (e.is_keyboard()
                                                                || !app.pointer_down_on_overlay)
                                                            && !app.overlay_open(w, cx)
                                                        {
                                                            app.show_sheet(
                                                                state::SheetPage::Usage,
                                                                w,
                                                                cx,
                                                            )
                                                        }
                                                    },
                                                )),
                                        ),
                                )
                                .when(can_stop, |row| {
                                    row.child(
                                        Button::new("abort")
                                            .small()
                                            .tab_stop(false)
                                            .lead("stop")
                                            .label("停止")
                                            .child(p.kbd(["esc"]))
                                            .debug_selector(|| "abort-turn".into())
                                            .disabled(self.stopping)
                                            .on_click(cx.listener(move |this, e, w, cx| {
                                                if this.background_click(e) {
                                                    return;
                                                }
                                                this.stop_chat(&stop_page, w, cx)
                                            })),
                                    )
                                })
                                .child(
                                    Button::new("send")
                                        .primary()
                                        .small()
                                        .tab_stop(false)
                                        .debug_selector(|| "send-message".into())
                                        .when(running, |b| b.label("割り込む"))
                                        .child(icon(
                                            "arrowUp",
                                            14.,
                                            if disabled { p.ink4 } else { p.on_accent },
                                        ))
                                        .tooltip(if running { "割り込む" } else { "送信" })
                                        .disabled(disabled)
                                        .on_click(cx.listener(move |this, e, w, cx| {
                                            if this.background_click(e) {
                                                return;
                                            }
                                            this.submit_chat(&send_page, w, cx)
                                        })),
                                ),
                        )
                        .when(!locked && cx.has_active_drag(), |b| {
                            b.child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .invisible()
                                    .cursor_default()
                                    .drag_over::<ExternalPaths>(|s, _, _, _| s.visible())
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(theme::R_COMPOSER))
                                    .border_2()
                                    .border_color(p.accent)
                                    .bg(p.accent_soft)
                                    .child(
                                        div()
                                            .f15()
                                            .w6()
                                            .text_color(p.accent_ink)
                                            .child("画像をドロップ"),
                                    )
                                    .child(p.caption(room.map_or_else(
                                        || "画像の添付に対応していません".into(),
                                        |n| format!("あと {n} 枚添付できます"),
                                    ))),
                            )
                        }),
                )
                .child(
                    div()
                        .mx_4()
                        .py(px(5.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .f11()
                        .text_color(p.ink3)
                        .when(!blocked && !movement, |d| {
                            d.child(p.kbd(if self.ctrl_enter {
                                vec![ui::MOD, "↩"]
                            } else {
                                vec!["↩"]
                            }))
                            .child(div().debug_selector(|| "send-hint".into()).child("送信"))
                            .child(p.kbd(["Shift", "↩"]))
                            .child("改行")
                        })
                        .child(div().flex_1())
                        .child(p.kbd([ui::MOD, "K"]))
                        .child("コマンド"),
                );
        }
        let chat = outer.child(ui::column(main).flex_shrink_0());
        self.with_inspector(chat, &page, &inspector, p, w, cx)
    }
    fn submit_chat(&mut self, page: &state::Page, w: &mut Window, cx: &mut Context<Self>) {
        if self.overlay_open(w, cx) || !page.visible(self) {
            return;
        }
        let t = match self.prepare_submission(page, w, cx) {
            Ok(t) => t,
            Err(e) => {
                self.finish_send_notice(Err(e));
                cx.notify();
                return;
            }
        };
        self.run_submission(page, t, true, w, cx);
    }
    pub(super) fn run_submission(
        &mut self,
        page: &state::Page,
        t: state::Submission,
        from_input: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(t.kind, state::SubmitKind::Sheet(state::SheetAction::New)) {
            let page = page.clone();
            self.confirm_action(
                "新しいセッションを開始しますか？".into(),
                "現在の会話から新しい会話に切り替えます。".into(),
                ("新しく開始", "plus"),
                w,
                cx,
                move |app, w, cx| {
                    if page.visible(app) {
                        app.send_submission(&page, t, from_input, w, cx)
                    }
                },
            );
        } else {
            self.send_submission(page, t, from_input, w, cx);
        }
    }
    fn send_submission(
        &mut self,
        page: &state::Page,
        t: state::Submission,
        from_input: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sending = true;
        let uses_draft = matches!(t.kind, state::SubmitKind::Send);
        let local = matches!(t.kind, state::SubmitKind::Open(_));
        if !local {
            self.start_send_notice(page);
        }
        let page = page.clone();
        cx.spawn_in(w, async move |this, cx| {
            let result = t.submit().await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.sending = false;
                match result {
                    Ok(ack) => {
                        let open = if from_input {
                            ack.finish(this, w, cx)
                        } else if page.visible(this) {
                            ack.opened_sheet()
                        } else {
                            None
                        };
                        if let Some(name) = open {
                            use state::SheetPage::*;
                            this.show_sheet(
                                match name.as_str() {
                                    "model" => Model,
                                    "resume" => Resume,
                                    "fork" => Fork,
                                    _ => Tree,
                                },
                                w,
                                cx,
                            );
                        } else if page.visible(this) {
                            this.finish_send_notice(Ok(String::new()));
                        }
                    }
                    Err(_) if local && !page.visible(this) => (),
                    Err(e) if local => this.finish_send_notice(Err(e)),
                    Err(e) => this.submission_failed(&page, e, uses_draft),
                };
                if !local {
                    this.finish_submission_slot(&page);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{Rows, child_activity};
    use serde_json::json;
    #[test]
    fn only_detailed_counts_identify_running_children() {
        let mut rows = Rows::default();
        let info = json!({"status":"idle", "subagents":{"active":3,"waiting":0}});
        assert_eq!(child_activity(&rows, &info), (3, "実行・開始待ち"));
        for (rev, first, expected) in [
            (1, "running", (1, "実行中")),
            (2, "queued", (3, "開始待ち")),
        ] {
            let items = [
                ("runWatch", json!(true)),
                (
                    "run",
                    json!({"children":[{"state":first},{"state":"queued"},{"state":"queued"}]}),
                ),
            ];
            rows.apply(
                (
                    rev,
                    items
                        .map(|(c, v)| {
                            pimate_core::Change::Upsert(pimate_core::Item {
                                collection: c.into(),
                                id: "r".into(),
                                position: 0,
                                json: v.to_string(),
                            })
                        })
                        .into(),
                ),
                || panic!(),
            );
            assert_eq!(child_activity(&rows, &info), expected);
        }
    }
}
