use super::*;
use pimate_protocol::{ModelRef, SetDefaultModelParams};
use state::{Page, SheetAction as A, SheetPage as S};

pub(super) fn copy_attach(rows: &Rows) -> Option<Button> {
    let cmd = state::attach_command(rows.get("view", "abducoSession").as_str()?)?;
    Some(
        Button::new("copy-attach")
            .label(format!("{cmd}　· コピー"))
            .on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(cmd.clone()))
            }),
    )
}
pub(super) fn preview(s: &str) -> String {
    s.lines()
        .find(|s| !s.trim().is_empty())
        .unwrap_or("本文なし")
        .chars()
        .take(80)
        .collect()
}
impl S {
    pub(super) fn is_popover(self) -> bool {
        matches!(self, S::Model | S::Usage)
    }
}
fn label(kind: S) -> &'static str {
    match kind {
        S::Model => "モデル",
        S::Usage => "使用状況",
        S::Resume => "過去のセッションを開く",
        S::Fork => "分岐元を選択",
        S::Tree => "セッションツリー",
        S::Commands => "コマンド",
    }
}
fn load(kind: S) -> Option<A> {
    match kind {
        S::Model => Some(A::Models),
        S::Resume => Some(A::Sessions),
        S::Tree => Some(A::Tree),
        _ => None,
    }
}
// Favorites replaces the PC's whole list. Never build that write from cached display rows.
fn scoped(reply: Option<&Value>) -> Option<Vec<ModelRef>> {
    serde_json::from_value(reply?.get("scoped")?.clone()).ok()
}
fn toggle_favorite(reply: Option<&Value>, model: &ModelRef, was_favorite: bool) -> Option<A> {
    let mut current = scoped(reply)?;
    if current.contains(model) != was_favorite {
        return None;
    }
    if was_favorite {
        current.retain(|m| m != model)
    } else {
        current.push(model.clone())
    }
    Some(A::Favorites(current))
}
/// Host の models 応答がまだないときだけ ID に戻す（同じ ID の別プロバイダーを区別）。
pub(super) fn model_display_name<'a>(rows: &'a Rows, model: &'a Value) -> Option<&'a str> {
    let id = model["id"].as_str()?;
    rows.group("model")
        .iter()
        .find(|(_, v)| v["provider"] == model["provider"] && v["id"] == id)
        .and_then(|(_, v)| v["name"].as_str())
        .filter(|s| !s.is_empty())
        .or(Some(id))
}
fn compact_number(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{}M", n as f64 / 1_000_000.)
    } else if n >= 1000 {
        format!("{}K", (n as f64 / 1000.).round())
    } else {
        n.to_string()
    }
}
pub(super) fn clock(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|t| {
            t.with_timezone(&chrono::Local)
                .format("%m/%d %H:%M")
                .to_string()
        })
        .unwrap_or_default()
}
fn percent(pct: Option<f64>) -> String {
    pct.map_or_else(|| "不明".into(), |v| format!("{v:.0}%"))
}
fn usage_meter(p: &Colors, pct: Option<f64>, cells: usize, height: f32) -> Option<Div> {
    pct.map(|v| p.meter_with(v as f32, cells, 6., height))
}
fn recorded_cost(cost: f64) -> Option<String> {
    (cost > 0.).then(|| format!("記録済み ${cost:.2}"))
}
fn remaining(ms: u64) -> String {
    let m = ms.div_ceil(60000);
    match m {
        0..60 => format!("{m}分"),
        60..1440 => format!("{}時間", m / 60),
        _ => format!("{}日 {}時間", m / 1440, m % 1440 / 60),
    }
}
fn section(title: &str, p: &Colors) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .px(px(14.))
        .py(px(12.))
        .border_t_1()
        .border_color(p.line)
        .child(div().f13().w6().child(title.to_owned()))
}
pub(super) fn action(
    id: impl Into<SharedString>,
    title: impl Into<SharedString>,
    disabled: bool,
    page: &Page,
    make: impl Fn() -> A + 'static,
    cx: &Context<Desktop>,
) -> Button {
    let pg = page.clone();
    Button::new(id.into())
        .map(|b| {
            let t = title.into();
            if t.is_empty() { b } else { b.label(t) }
        })
        .disabled(disabled)
        .on_click(cx.listener(move |this, _, w, cx| {
            if pg.visible(this) {
                this.sheet_action(make(), w, cx)
            }
        }))
}
impl Desktop {
    pub(super) fn confirm_shutdown(&mut self, page: &Page, w: &mut Window, cx: &mut Context<Self>) {
        if !page.visible(self) {
            return;
        }
        let Ok(stop) = page.shutdown_confirmation() else {
            return;
        };
        let pg = page.clone();
        let Some(key) = self.editor() else { return };
        let rows = &self.machines[&key.host].rows;

        let saved = rows.get("view", "session")["file"]
            .as_str()
            .is_some_and(|s| !s.trim().is_empty());
        let detail = if saved {
            "終了すると、いまの作業は途中で止まります。保存済みの会話は PC に残り、あとで /resume から開けます。"
        } else {
            "処理が止まります。保存先が不明なため履歴が失われる可能性があります。"
        };
        self.confirm_action(
            "この Pi を終了しますか？".into(),
            detail.into(),
            ("終了する", "power"),
            w,
            cx,
            move |app, _, cx| {
                if !pg.visible(app) {
                    return;
                }
                cx.spawn(async move |app, cx| {
                    let result = stop.confirm().await;
                    let _ = app.update(cx, |app, cx| {
                        if pg.visible(app) {
                            app.finish_send_notice(result.map(|_| String::new()));
                            cx.notify()
                        }
                    });
                })
                .detach();
            },
        );
    }
    pub(super) fn confirm_action(
        &mut self,
        title: String,
        detail: String,
        (label, symbol): (&'static str, &'static str),
        w: &mut Window,
        cx: &mut Context<Self>,
        run: impl FnOnce(&mut Desktop, &mut Window, &mut Context<Desktop>) + 'static,
    ) {
        if self.dialog_focus.borrow().is_some() {
            return;
        }
        self.prepare_dialog(w, cx);
        let run = std::rc::Rc::new(std::cell::RefCell::new(Some(run)));
        let open = self.dialog_focus.clone();
        let app = cx.weak_entity();
        let perform = std::rc::Rc::new(move |w: &mut Window, cx: &mut App| {
            if let Some(run) = run.borrow_mut().take() {
                let _ = app.update(cx, |app, cx| run(app, w, cx));
            }
        });
        let target = (label == "終了する")
            .then(|| {
                let k = self.editor()?;
                let m = self.machines.get(&k.host)?;
                let v = m.rows.get("instance", &k.instance);
                Some((
                    pi_title(v, &k.instance).to_owned(),
                    m.registration.name.clone(),
                    v["cwd"].as_str().unwrap_or("").to_owned(),
                    v["working"] == true,
                ))
            })
            .flatten();
        w.open_dialog(cx, move |dialog, w, cx| {
            // Tab stops exist only after the dialog (including its footer) has painted.
            if let Some(root) = open.borrow().clone().filter(|f| f.is_focused(w)) {
                w.on_next_frame(move |w, _| {
                    if root.is_focused(w) {
                        w.cycle_focus_within(&root, false)
                    }
                });
            }
            let yes = open.clone();
            let open = open.clone();
            let activate = perform.clone();
            let click = perform.clone();
            let p = Colors::of(cx);
            dialog
                .width(px(440.).min(w.viewport_size().width - px(24.)))
                .margin_top(
                    (w.viewport_size().height - px(if target.is_some() { 265. } else { 210. }))
                        * 0.5
                        - px(30.),
                )
                .p_0()
                .gap_0()
                .bg(p.panel)
                .rounded(px(theme::R_DIALOG))
                .border_0()
                .child(
                    div()
                        .p(px(20.))
                        .flex()
                        .flex_col()
                        .items_start()
                        .child(
                            div()
                                .size(px(36.))
                                .rounded(px(theme::R_ROW))
                                .flex()
                                .justify_center()
                                .items_center()
                                .border_1()
                                .border_color(p.fail_line)
                                .bg(p.fail_soft)
                                .child(icon(symbol, 18., p.fail_ink)),
                        )
                        .child(div().mt(px(14.)).f16().w6().child(title.clone()))
                        .child(
                            div()
                                .mt(px(6.))
                                .f(13., 21.)
                                .text_color(p.ink2)
                                .child(detail.clone()),
                        )
                        .when_some(target.as_ref(), |d, (title, host, path, working)| {
                            d.child(
                                p.card()
                                    .w_full()
                                    .mt(px(14.))
                                    .px(px(12.))
                                    .py(px(8.))
                                    .flex()
                                    .items_center()
                                    .gap(px(10.))
                                    .child(p.pixel(if *working { State::Run } else { State::Idle }))
                                    .child(
                                        div()
                                            .min_w_0()
                                            .flex_1()
                                            .child(div().w5().truncate().child(title.clone()))
                                            .child(
                                                div()
                                                    .mono()
                                                    .f11()
                                                    .text_color(p.ink3)
                                                    .truncate()
                                                    .child(host.clone()),
                                            )
                                            .child(
                                                div()
                                                    .mono()
                                                    .f11()
                                                    .text_color(p.ink3)
                                                    .truncate()
                                                    .id("confirm-path")
                                                    .tooltip(ui::tooltip(path.clone()))
                                                    .child(compact_path(path)),
                                            ),
                                    ),
                            )
                        }),
                )
                .overlay_closable(false)
                .close_button(false)
                .on_ok(move |_, w, cx| {
                    if w.context_stack()
                        .iter()
                        .any(|c| c.contains("ExplicitConfirmation"))
                    {
                        activate(w, cx)
                    }
                    true
                })
                .on_close(move |_, _, _| {
                    open.borrow_mut().take();
                })
                .footer(move |_, _, _, cx| {
                    let p = Colors::of(cx);
                    let click = click.clone();
                    let open = yes.clone();
                    let dismiss = yes.clone();
                    vec![
                        p.dialog_foot()
                            .w_full()
                            .child(p.kbd(["⇥"]))
                            .child(
                                div()
                                    .flex_1()
                                    .f11()
                                    .text_color(p.ink3)
                                    .child(format!("で「{label}」へ")),
                            )
                            .child(
                                // 既定のフォーカスはキャンセル（先頭の押せるもの）。見た目は標準ボタン。
                                Button::new("cancel")
                                    .show_focus()
                                    .label("キャンセル")
                                    .on_click(move |_, w, cx| {
                                        dismiss.borrow_mut().take();
                                        w.close_dialog(cx);
                                    }),
                            )
                            .child(
                                div().key_context("ExplicitConfirmation").child(
                                    Button::new("confirm-destructive")
                                        .show_focus()
                                        .debug_selector(|| "confirm-destructive".into())
                                        .label(label)
                                        .danger()
                                        .on_click(move |_, w, cx| {
                                            open.borrow_mut().take();
                                            w.close_dialog(cx);
                                            click(w, cx);
                                        }),
                                ),
                            )
                            .into_any_element(),
                    ]
                })
        });
        if let Some(root) = w.focused(cx) {
            self.push_overlay(keys::Overlay::Prompt);
            *self.dialog_focus.borrow_mut() = Some(root);
        }
    }
    pub(super) fn session_menu(&self, page: &Page, rows: &Rows, cx: &Context<Self>) -> Div {
        use gpui_component::menu::PopupMenu;
        let page = page.clone();
        let busy = !rows.group("busy").is_empty();
        let idle = rows.get("view", "status") == "idle" && rows.get("view", "agentActive") != true;
        let tree = rows.get("view", "sessionTree") == true;
        let attach = rows
            .get("view", "abducoSession")
            .as_str()
            .and_then(state::attach_command);
        let origin = self
            .editor()
            .and_then(|key| rows.get("instance", &key.instance)["origin"].as_str())
            .map(|o| match o {
                "mobile" => "スマホ",
                "grok-bot" => "Grok Bot",
                _ => "PC のターミナル",
            })
            .unwrap_or("PC のターミナル");
        let anchor = std::rc::Rc::new(std::cell::Cell::new(Point::<Pixels>::default()));
        let at = anchor.clone();
        div()
            .on_children_prepainted(move |bounds, _, _| {
                if let Some(b) = bounds.first() {
                    anchor.set(b.bottom_right())
                }
            })
            .child(
                Button::icon("session-menu", "more")
                    .debug_selector(|| "session-menu".into())
                    .selected(self.context_menu.is_some())
                    // メニューを開いている間は、ツールチップをメニューに重ねない（Enter も取られない）。
                    .when(self.context_menu.is_none(), |b| {
                        b.tooltip("セッションのメニュー")
                    })
                    .on_click(cx.listener(move |app, _: &ClickEvent, w, cx| {
                        if !page.visible(app) || app.dialog_focus.borrow().is_some() {
                            return;
                        }
                        let choose = |s| {
                            let page = page.clone();
                            context::menu_item(
                                label(s),
                                match s {
                                    S::Resume => "history",
                                    S::Fork => "fork",
                                    _ => "tree",
                                },
                                match s {
                                    S::Resume => "/resume",
                                    S::Fork => "/fork",
                                    _ => "/tree",
                                },
                            )
                            .on_click(cx.listener(
                                move |app, _, w, cx| {
                                    if page.visible(app) {
                                        app.show_sheet(s, w, cx)
                                    }
                                },
                            ))
                        };
                        let action = |text, icon, cmd, disabled, make: fn() -> A| {
                            let page = page.clone();
                            context::menu_item(text, icon, cmd)
                                .disabled(disabled)
                                .on_click(cx.listener(move |app, _, w, cx| {
                                    if !disabled && page.visible(app) && !app.sending {
                                        let ticket = page.sheet_ticket(cmd, make());
                                        app.run_submission(&page, ticket, false, w, cx);
                                    }
                                }))
                        };
                        let new = action(
                            "新しいセッション…",
                            "plus",
                            "/new",
                            busy || !idle,
                            || A::New,
                        );
                        let compact = action(
                            "コンテキストを圧縮",
                            "compact",
                            "/compact",
                            busy,
                            || A::Compact,
                        );
                        let reload = action(
                            "再読み込み",
                            "refresh",
                            "/reload",
                            busy || !idle,
                            || A::Reload,
                        );
                        let resume = choose(S::Resume);
                        let fork = choose(S::Fork);
                        let tree = tree.then(|| choose(S::Tree));
                        let stats = page
                            .usage(chrono::Utc::now().timestamp_millis() as u64)
                            .ok()
                            .map(|(s, _)| {
                                format!(
                                    "メッセージ　{}　·　トークン　{}",
                                    s.messages,
                                    compact_number(s.tokens as u64)
                                )
                            });
                        let page = page.clone();
                        let end = context::menu_item("この Pi を終了…", "power", "")
                            .disabled(busy)
                            .on_click(cx.listener(move |app, _, w, cx| {
                                if !busy {
                                    app.confirm_shutdown(&page, w, cx)
                                }
                            }));
                        let w_height =
                            (w.viewport_size().height - at.get().y - px(16.)).max(px(160.));
                        let width =
                            px(320. * app.size / 16.).min(w.viewport_size().width - px(24.));
                        let menu = PopupMenu::build(w, cx, |m, _, _| {
                            m.min_w(width)
                                .max_w(width)
                                .max_h(w_height)
                                .scrollable(true)
                                // PopupMenu selects index 0 on the first ↓ and on wrap, even if disabled.
                                .item(resume)
                                .item(new)
                                .when_some(tree, |m, t| m.item(t))
                                .item(fork)
                                .item(compact)
                                .item(reload)
                                .separator()
                                .label("この Pi")
                                .label(format!("起動元　{origin}"))
                                .when_some(stats.clone(), |m, info| m.label(info))
                                .when_some(attach.clone(), |m, cmd| {
                                    m.item(
                                        context::menu_item(cmd.clone(), "terminal", "コピー")
                                            .on_click(move |_, _, cx| {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    cmd.clone(),
                                                ))
                                            }),
                                    )
                                    .label("PC から同じ Pi につなぐコマンドです。")
                                })
                                .separator()
                                .item(end)
                        });
                        app.show_context(menu, at.get() + point(-width, px(4.)), w, cx);
                    })),
            )
    }
    pub(super) fn prepare_dialog(&mut self, w: &mut Window, cx: &App) {
        self.context_menu = None;
        self.sidebar_open = false;
        w.dismiss_tooltip();
        self.restore_input(w, cx);
    }
    pub(super) fn show_sheet(&mut self, kind: S, w: &mut Window, cx: &mut Context<Self>) {
        if self.media_keys.is_some() {
            return;
        }
        self.prepare_dialog(w, cx);
        if self.open_sheet(kind).is_ok() {
            if let Some(a) = load(kind) {
                self.sheet_action(a, w, cx)
            }
            cx.notify()
        }
    }
    pub(super) fn sheet_action(&mut self, action: A, w: &mut Window, cx: &mut Context<Self>) {
        let confirm = match &action {
            A::Fork(_) => Some(("この発言から会話を分岐しますか？", "分岐する", "fork")),
            A::Resume(_) => Some((
                "選んだセッションを開きますか？",
                "セッションを開く",
                "history",
            )),
            A::Move(_, _) => Some(("ツリー内の選んだ位置へ移りますか？", "ここへ移る", "tree")),
            _ => None,
        };
        if let Some((title, label, symbol)) = confirm {
            let Some(page) = self.active_sheet().map(|s| s.page.clone()) else {
                return;
            };
            self.confirm_action(
                title.into(),
                "現在の会話の送信先が変わります。".into(),
                (label, symbol),
                w,
                cx,
                move |app, w, cx| {
                    if page.visible(app) {
                        app.perform_sheet_action(action, w, cx);
                    }
                },
            );
        } else {
            self.perform_sheet_action(action, w, cx);
        }
    }
    fn perform_sheet_action(&mut self, action: A, w: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = self.state.sheet.as_mut() else {
            return;
        };
        let reload = match action {
            A::Label(_) => Some(A::Tree),
            A::Default(_) => Some(A::Models),
            _ => None,
        };
        let dismiss = matches!(
            action,
            A::Select(_) | A::Thinking(_) | A::Resume(_) | A::Fork(_) | A::Move(_, _)
        );
        let page = sheet.page.clone();
        let Ok(req) = sheet.begin(action) else { return };
        cx.spawn_in(w, async move |this, cx| {
            let reply = req.run().await;
            let _ = this.update_in(cx, |this, w, cx| {
                reply.finish(this);
                if page.visible(this) && this.active_sheet().is_some_and(|s| s.error.is_none()) {
                    if dismiss {
                        this.state.sheet = None;
                        this.restore_input(w, cx)
                    } else if let Some(refresh) = reload {
                        this.sheet_action(refresh, w, cx)
                    }
                }
                cx.notify()
            });
        })
        .detach();
        cx.notify()
    }
    pub(super) fn sheet_overlay(
        &self,
        key: &EditorKey,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let kind = self.active_sheet().unwrap().kind;
        let pop = kind.is_popover();
        let focus = self.modal_focus.clone();
        if !focus.contains_focused(w, cx) && self.front(w, cx) == Some(keys::Overlay::Sheet) {
            w.focus(&focus);
        }
        let scrim = p
            .scrim()
            .when(pop, |d| d.bg(gpui::transparent_black()))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, _, w, cx| {
                    app.state.sheet = None;
                    app.restore_input(w, cx);
                    cx.notify()
                }),
            );
        let width = match kind {
            S::Usage => 372.,
            S::Model => 348.,
            S::Tree => 720.,
            _ => 640.,
        };
        let size = w.viewport_size();
        let panel = (if pop { p.popover().p_0() } else { p.dialog() })
            .id("chat-overlay")
            .track_focus(&focus)
            .w(px(width).min(size.width - px(16.)))
            .max_h(size.height - px(24.))
            .overflow_hidden()
            .child(self.sheet_panel(key, p, w, cx));
        let overlay = div().absolute().inset_0().child(scrim);
        if pop {
            let at = self.popover_anchors.get()[usize::from(kind == state::SheetPage::Usage)];
            overlay.child(
                anchored()
                    .anchor(Corner::BottomLeft)
                    .position(at - point(px(0.), px(6.)))
                    .snap_to_window_with_margin(px(8.))
                    .child(panel),
            )
        } else {
            overlay.flex().items_center().justify_center().child(panel)
        }
    }
    pub(super) fn sheet_panel(
        &self,
        key: &EditorKey,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let sheet = self.active_sheet().unwrap();
        let pg = &sheet.page;
        let kind = sheet.kind;
        let rows = &self.machines[&key.host].rows;
        let view = |k| rows.get("view", k);
        let busy = sheet.loading() || !rows.group("busy").is_empty();
        let mut body = div()
            .id("sheet-scroll")
            .overflow_y_scroll()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_0();
        if sheet.loading() {
            body = body.child(p.caption("読み込み中…"))
        } else if let Some(err) = sheet.error {
            body = body.child(p.caption(format!("応答を確認できません: {err}")));
            if load(kind).is_some() {
                body = body.child(action(
                    "retry",
                    "再取得",
                    false,
                    pg,
                    move || load(kind).unwrap(),
                    cx,
                ))
            }
        }
        if let Some(r) = rows
            .receipts
            .shown(&key.instance, view("startedAt").as_u64())
        {
            body = body.child(
                div()
                    .px(px(12.))
                    .py(px(4.))
                    .child(p.caption(r.description())),
            );
        }
        let mut primary = None;
        let mut tree_foot = None;
        match kind {
            S::Tree => {
                let (list, foot) = self.tree(key, pg, p, w, cx);
                body = body.child(list);
                tree_foot = Some(foot);
            }
            S::Resume | S::Fork => {
                let (list, open) = self.history_picker(key, pg, kind, p, w, cx);
                body = body.child(list);
                primary = Some(open);
            }
            S::Model => {
                let models = rows.group("model");
                let current = serde_json::from_value::<ModelRef>(view("model").clone()).ok();
                let favorites = scoped(sheet.reply.as_ref());
                let only = w.use_keyed_state("favorite-filter", cx, |_, _| false);
                let filter = *only.read(cx);
                let search = w.use_keyed_state("model-search", cx, |w, cx| {
                    let s = InputState::new(w, cx).placeholder("モデルを検索");
                    s.focus(w, cx);
                    s
                });
                let query = search.read(cx).value().to_lowercase();
                body = body.child(
                    context::editor(
                        div()
                            .flex()
                            .items_center()
                            .px(px(12.))
                            .gap(px(8.))
                            .h(px(42.))
                            .flex_none()
                            .border_b_1()
                            .border_color(p.line),
                        search.clone(),
                        false,
                    )
                    .child(icon("search", 15., p.ink3))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(Input::new(&search).appearance(false)),
                    )
                    .child(
                        Button::new("favorites-filter")
                            .ghost()
                            .selected(filter)
                            .lead("star")
                            .label(if filter {
                                "お気に入りのみ"
                            } else {
                                "すべて"
                            })
                            .on_click(move |_, _, cx| {
                                only.update(cx, |s, cx| {
                                    *s = !*s;
                                    cx.notify()
                                })
                            }),
                    ),
                );
                let mut list = div()
                    .id("model-results")
                    .max_h(px(244.))
                    .overflow_y_scroll()
                    .p(px(5.));
                let mut matched = false;
                let mut thinking = div()
                    .flex()
                    .flex_wrap()
                    .p(px(2.))
                    .rounded(px(theme::R_CONTROL))
                    .bg(p.sunken);
                let mut models: Vec<_> = models.iter().collect();
                models.sort_by_key(|(_, v)| {
                    (v["favorite"] != true, v["provider"].as_str().unwrap_or(""))
                });
                let mut last_group = String::new();
                let mut active = false;
                let mut level = None;
                for (id, v) in models {
                    let Ok(m) = serde_json::from_value::<ModelRef>(v.clone()) else {
                        continue;
                    };
                    let selected = current.as_ref() == Some(&m);
                    let fav = favorites
                        .as_ref()
                        .map_or(v["favorite"] == true, |f| f.contains(&m));
                    let favorite_model = m.clone();
                    let page = pg.clone();
                    let name = v["name"]
                        .as_str()
                        .filter(|n| !n.is_empty())
                        .unwrap_or(&m.id)
                        .to_owned();
                    if (!filter || fav)
                        && [&name, &m.id, &m.provider]
                            .iter()
                            .any(|s| s.to_lowercase().contains(&query))
                    {
                        matched = true;
                        let group = if fav { "お気に入り" } else { &m.provider };
                        if last_group != *group {
                            list = list.child(p.pop_label(group.to_owned()));
                            last_group = group.to_owned();
                        }
                        let mut sub = format!("{}/{}", m.provider, m.id);
                        if let Some(n) = v["contextWindow"].as_u64() {
                            sub.push_str(&format!(" · {}", compact_number(n)));
                        }
                        list = list.child(
                            div()
                                .rounded(px(theme::R_CONTROL))
                                .when(selected, |d| d.bg(p.sel_panel))
                                .flex()
                                .items_center()
                                .pr(px(4.))
                                .child(
                                    action(
                                        id.clone(),
                                        "",
                                        busy || selected,
                                        pg,
                                        move || A::Select(m.clone()),
                                        cx,
                                    )
                                    .row()
                                    .w_auto()
                                    .min_w_0()
                                    .flex_1()
                                    .h(px(44.))
                                    .px(px(8.))
                                    .child(
                                        div()
                                            .min_w_0()
                                            .flex_1()
                                            .child(
                                                div()
                                                    .f13()
                                                    .w5()
                                                    .truncate()
                                                    .text_color(p.ink)
                                                    .child(name.to_owned()),
                                            )
                                            .child(
                                                div()
                                                    .mono()
                                                    .f11()
                                                    .truncate()
                                                    .text_color(p.ink3)
                                                    .child(sub),
                                            ),
                                    )
                                    .children(selected.then(|| icon("check", 15., p.accent_ink))),
                                )
                                .child(
                                    Button::new(SharedString::from(format!("fav:{id}")))
                                        .bare()
                                        .size(px(28.))
                                        .justify_center()
                                        .child(icon(
                                            "star",
                                            15.,
                                            if fav { p.wait_ink } else { p.ink3 },
                                        ))
                                        .tooltip(if fav {
                                            "お気に入りから外す"
                                        } else {
                                            "お気に入りに追加"
                                        })
                                        .disabled(busy || favorites.is_none())
                                        .on_click(cx.listener(move |this, _, w, cx| {
                                            if page.visible(this)
                                                && let Some(a) = toggle_favorite(
                                                    this.active_sheet()
                                                        .and_then(|s| s.reply.as_ref()),
                                                    &favorite_model,
                                                    fav,
                                                )
                                            {
                                                this.sheet_action(a, w, cx)
                                            }
                                        })),
                                ),
                        );
                    }
                    if selected {
                        active = true;
                        for val in v["thinkingLevels"].as_array().into_iter().flatten() {
                            if let Ok(l) = serde_json::from_value(val.clone()) {
                                let sel = view("thinking") == val;
                                if sel {
                                    level = Some(l)
                                }
                                let text = match val.as_str().unwrap_or("") {
                                    "minimal" => "min",
                                    "medium" => "med",
                                    v => v,
                                };
                                thinking = thinking.child(
                                    action(
                                        format!("level:{l:?}"),
                                        text.to_owned(),
                                        busy || sel,
                                        pg,
                                        move || A::Thinking(l),
                                        cx,
                                    )
                                    .ghost()
                                    .flex_1()
                                    .mono()
                                    .px(px(3.))
                                    .selected(sel)
                                    .when(sel, |b| b.bg(p.panel).text_color(p.accent_ink)),
                                );
                            }
                        }
                    }
                }
                if !matched && !busy && sheet.error.is_none() {
                    list = list.child(p.caption("該当するモデルはありません"))
                }
                body = body
                    .child(list)
                    .child(section("Thinking", p).child(thinking));
                if let Some(m) = current.filter(|_| active && !view("defaultModel").is_null()) {
                    let name = model_display_name(rows, &view("defaultModel")["model"])
                        .unwrap_or("未設定");
                    body = body.child(
                        div()
                            .px(px(12.))
                            .pb(px(10.))
                            .flex()
                            .items_center()
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .f11()
                                    .truncate()
                                    .text_color(p.ink3)
                                    .child(format!("新しい Pi の既定 · {name}")),
                            )
                            .child(
                                action(
                                    "save-default",
                                    "現在の設定を使う",
                                    busy,
                                    pg,
                                    move || {
                                        A::Default(SetDefaultModelParams {
                                            model: m.clone(),
                                            thinking: level,
                                        })
                                    },
                                    cx,
                                )
                                .link(),
                            ),
                    );
                }
            }
            S::Usage => {
                let ctx = view("context");
                let pct = ctx["percent"].as_f64();
                let num = |k: &str| {
                    ctx[k]
                        .as_u64()
                        .map(compact_number)
                        .unwrap_or_else(|| "—".into())
                };
                let mut card = div()
                    .px(px(14.))
                    .py(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(div().flex_1().f13().w6().child("コンテキスト"))
                            .child(div().mono().f11().text_color(p.ink3).child(format!(
                                "{} / {}",
                                num("tokens"),
                                num("contextWindow")
                            )))
                            .child(div().mono().f12().child(percent(pct))),
                    )
                    .children(usage_meter(p, pct, 43, 10.));
                let now = chrono::Utc::now().timestamp_millis() as u64;
                match pg.usage(now) {
                    Ok((stats, limits)) => {
                        card = card.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .flex_1()
                                        .f12()
                                        .text_color(p.ink3)
                                        .min_w_0()
                                        .child(format!(
                                            "このセッション · {} メッセージ",
                                            stats.messages
                                        ))
                                        .children(
                                            recorded_cost(stats.cost)
                                                .map(|cost| div().f11().child(cost)),
                                        ),
                                )
                                .child(
                                    action("compact", "圧縮する", busy, pg, || A::Compact, cx)
                                        .ghost()
                                        .child(
                                            div().mono().f11().text_color(p.ink3).child("/compact"),
                                        ),
                                ),
                        );
                        body = body.child(card);
                        for l in limits {
                            let mut block = div()
                                .border_t_1()
                                .border_color(p.line)
                                .px(px(14.))
                                .py(px(12.))
                                .flex()
                                .flex_col()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .child(div().f13().w6().child(if l.source == "claude" {
                                            "Claude"
                                        } else {
                                            "Codex"
                                        }))
                                        .children(l.observed_at.map(|t| {
                                            p.caption(format!("{} に取得", clock(t as i64)))
                                        })),
                                );
                            if l.windows.is_empty() {
                                block = block.child(p.caption("この PC の利用枠は未確認です"));
                            }
                            for win in l.windows {
                                let pct = win.used_percent;
                                let note = match win.resets_at {
                                    Some(t) if t > now => format!(
                                        "{} にリセット（あと {}）",
                                        clock(t as i64),
                                        remaining(t - now)
                                    ),
                                    _ => "次の応答で更新".into(),
                                };
                                block = block.child(
                                    div()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(8.))
                                                .child(
                                                    div()
                                                        .w(px(46.))
                                                        .f12()
                                                        .text_color(p.ink2)
                                                        .child(if win.minutes == 10080 {
                                                            "週間".into()
                                                        } else {
                                                            format!(
                                                                "{}時間",
                                                                win.minutes as f64 / 60.
                                                            )
                                                        }),
                                                )
                                                .children(usage_meter(p, pct, 24, 8.))
                                                .child(div().flex_1())
                                                .child(
                                                    div()
                                                        .mono()
                                                        .f12()
                                                        .text_color(if pct >= Some(100.) {
                                                            p.fail_ink
                                                        } else if pct >= Some(80.) {
                                                            p.wait_ink
                                                        } else {
                                                            p.ink
                                                        })
                                                        .child(percent(pct)),
                                                ),
                                        )
                                        .child(
                                            div().pl(px(54.)).f11().text_color(p.ink3).child(note),
                                        ),
                                );
                            }
                            body = body.child(block);
                        }
                    }
                    Err(e) => {
                        body = body
                            .child(card)
                            .child(p.caption(format!("取得できません: {e}")))
                    }
                }
                body=body.child(div().f11().px(px(14.)).py(px(10.)).bg(p.raised).border_t_1().border_color(p.line).text_color(p.ink3).child("利用枠は、この PC の Pi の最新の応答から読み取った値です。ほかの端末での利用は、次の応答まで反映されません。"));
            }
            S::Commands => {}
        }
        let panel = div().flex().flex_col().min_h_0();
        if kind.is_popover() {
            return panel.child(body);
        }
        let cmd = match kind {
            S::Tree => "/tree",
            S::Resume => "/resume",
            S::Fork => "/fork",
            _ => "",
        };
        let close = pg.clone();
        panel
            .child(
                div()
                    .px(px(16.))
                    .h(px(52.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(p.dialog_title(label(kind)))
                    .child(div().mono().f12().text_color(p.ink3).child(cmd))
                    .child(div().flex_1())
                    .child(icon("folder", 13., p.ink3))
                    .child(
                        div()
                            .max_w(relative(0.4))
                            .mono()
                            .f12()
                            .truncate()
                            .text_color(p.ink3)
                            .child(tilde(
                                rows.get("instance", &key.instance)["cwd"]
                                    .as_str()
                                    .unwrap_or(""),
                            )),
                    ),
            )
            .child(body)
            .when(
                matches!(kind, S::Tree | S::Resume | S::Fork)
                    && (view("status") != "idle" || view("agentActive") == true),
                |d| {
                    d.child(
                        p.caption("作業が終わってから切り替えられます。")
                            .debug_selector(|| "wait-before-switch".into())
                            .px_4()
                            .py_1(),
                    )
                },
            )
            .child(tree_foot.unwrap_or_else(|| {
                p.dialog_foot()
                    .child(p.kbd(["esc"]))
                    .child(p.caption("閉じる"))
                    .child(div().flex_1())
                    .child(
                        Button::new("close-sheet")
                            .quiet()
                            .label("キャンセル")
                            .on_click(cx.listener(move |this, _, w, cx| {
                                if close.visible(this) {
                                    this.state.sheet = None;
                                    this.restore_input(w, cx);
                                    cx.notify()
                                }
                            })),
                    )
                    .children(primary)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::{A, ModelRef, toggle_favorite};
    #[test]
    fn usage_distinguishes_missing_from_zero_and_shows_recorded_cost() {
        let p = super::Colors::new(false);
        assert!(super::usage_meter(&p, None, 24, 8.).is_none());
        assert!(super::usage_meter(&p, Some(0.), 24, 8.).is_some());
        assert_eq!(super::recorded_cost(0.), None);
        assert_eq!(
            super::recorded_cost(0.15).as_deref(),
            Some("記録済み $0.15")
        );
    }
    #[test]
    fn model_label_and_reset_use_host_values() {
        use pimate_core::{Item, Snapshot};
        use serde_json::json;
        let rows = super::Rows::snapshot(Snapshot {
            revision: 1,
            items: vec![Item {
                collection: "model".into(),
                id: "key".into(),
                position: 0,
                json: json!({"id":"gpt","provider":"one","name":"Display"}).to_string(),
            }],
        });
        for (provider, expected) in [("one", "Display"), ("two", "gpt")] {
            assert_eq!(
                super::model_display_name(&rows, &json!({"provider":provider,"id":"gpt"})),
                Some(expected)
            );
        }
        assert_eq!(super::remaining(36 * 3600000), "1日 12時間");
        assert_eq!(super::remaining(1), "1分");
        assert_eq!(super::percent(None), "不明");
    }
    #[test]
    fn favorite_requires_a_current_scoped_reply_and_preserves_unlisted_models() {
        use serde_json::json;
        let m = ModelRef {
            provider: "p".into(),
            id: "new".into(),
        };
        for reply in [None, Some(&json!({"model":m})), Some(&json!({"models":[]}))] {
            assert!(toggle_favorite(reply, &m, false).is_none())
        }
        let reply = json!({"scoped":[{"provider":"p","id":"old"}]});
        assert!(toggle_favorite(Some(&reply), &m, true).is_none());
        let Some(A::Favorites(next)) = toggle_favorite(Some(&reply), &m, false) else {
            panic!()
        };
        assert_eq!(next[0].id, "old");
        assert_eq!(next[1], m);
    }
}
