use super::*;
use keys::{Command, SHORTCUTS};
#[derive(Clone)]
enum Choice {
    Pi(String, String, Option<u64>),
    Slash(state::Page, String),
    App(Command),
}
impl Choice {
    fn opens_pane(&self, app: &Desktop, cx: &App) -> bool {
        match self {
            Self::Pi(_, _, started) => started.is_some(),
            Self::App(c @ (Command::Review | Command::Agents | Command::Github)) => {
                app.navigation
                    .as_ref()
                    .is_some_and(|n| n.read(cx).route == Route::Home)
                    && app.chat_keys.as_ref().is_some_and(|(pg, _)| {
                        pg.visible(app)
                            && (*c != Command::Github
                                || app.selected.as_ref().is_some_and(|(h, i)| {
                                    github_available(&app.machines[h].rows, h, i)
                                }))
                    })
            }
            _ => false,
        }
    }
}
impl Desktop {
    pub(super) fn open_palette(&mut self, shortcuts: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.palette_form_input = (self
            .navigation
            .as_ref()
            .is_some_and(|n| n.read(cx).route != Route::Home)
            && w.context_stack().iter().any(|c| c.contains("Input")))
        .then(|| w.focused(cx).map(|f| f.downgrade()))
        .flatten();
        self.push_overlay(crate::screen::keys::Overlay::Palette);
        self.palette_open = true;
        self.shortcuts_open = shortcuts;
        w.dismiss_tooltip();
        self.palette_index = 0;
        if let Some((s, _)) = &self.search {
            s.update(cx, |s, cx| {
                s.set_value("", w, cx);
                s.focus(w, cx)
            });
        }
        if !shortcuts
            && let Some((page, _)) = &self.chat_keys
            && page.visible(self)
        {
            let pg = page.clone();
            cx.spawn(async move |app, cx| {
                let result = pg.sheet(state::SheetAction::Commands).await;
                let _ = app.update(cx, |app, cx| {
                    if app.palette_open && pg.visible(app) {
                        if let Err(e) = result {
                            app.notice = format!("コマンドを取得できません: {e}");
                        }
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }
    pub(super) fn close_palette(&mut self, w: &mut Window, cx: &App) {
        self.palette_open = false;
        let previous = self.palette_form_input.take();
        if self.front(w, cx) == Some(keys::Overlay::Route)
            && let Some(input) = previous.and_then(|f| f.upgrade())
        {
            w.focus(&input);
        } else {
            self.restore_input(w, cx);
        }
    }
    fn choose(&mut self, choice: &Choice, pane: bool, w: &mut Window, cx: &mut Context<Self>) {
        let opens_pane = choice.opens_pane(self, cx);
        if self.front(w, cx) != Some(keys::Overlay::Palette) || (pane && !opens_pane) {
            return;
        }
        if opens_pane && matches!(choice, Choice::App(_)) {
            self.state.sheet = None;
        }
        self.close_palette(w, cx);
        match choice {
            Choice::Pi(h, i, Some(start)) if pane => {
                self.queue_row_action(h, i, *start, RowAction::Review, cx)
            }
            Choice::Pi(h, i, _) => {
                if let Some(nav) = self.navigation.clone()
                    && self.navigate(&nav, Route::Home, cx)
                {
                    self.select(h.clone(), i.clone(), cx);
                }
            }
            Choice::App(c) => {
                if !matches!(c, Command::Sidebar | Command::NextPane) {
                    self.sidebar_open = false;
                }
                self.execute_command(*c, w, cx);
            }
            Choice::Slash(pg, name) if pg.visible(self) => {
                if self.sending {
                    return;
                }
                let t = match pg.command_ticket(name) {
                    Ok(t) => t,
                    Err(e) => {
                        self.finish_send_notice(Err(e));
                        cx.notify();
                        return;
                    }
                };
                self.run_submission(pg, t, false, w, cx);
            }
            _ => {}
        }
        cx.notify();
    }
    pub(super) fn command_palette(
        &self,
        p: &Colors,
        size: Size<Pixels>,
        cx: &Context<Self>,
    ) -> Option<Div> {
        if !self.palette_open {
            return None;
        }
        let input = &self.search.as_ref()?.0;
        let scrim = p.scrim().flex_col().items_center().on_mouse_down(
            MouseButton::Left,
            cx.listener(|app, _, w, cx| {
                app.close_palette(w, cx);
                cx.notify();
            }),
        );
        if self.shortcuts_open {
            return Some(
                scrim
                    .justify_center()
                    .child(self.shortcuts(p, size, input, cx)),
            );
        }
        let query = input.read(cx).value().trim().to_lowercase();
        let app_only = query.starts_with('>');
        let query = query.trim_start_matches('>').trim();
        let mut items = Vec::new();
        let mut numbered: [Option<Choice>; 9] = Default::default();
        if !app_only {
            for (idx, (h, i, wait)) in self.pi_order().into_iter().enumerate() {
                let data = self.machines[&h].rows.get("instance", &i);
                let title = pi_title(data, &i).to_owned();
                let cwd = data["cwd"].as_str().unwrap_or("");
                let host = self.machines[&h].registration.name.clone();
                let failure = data["failureText"].as_str().filter(|s| !s.is_empty());
                let (state, sub, color) = if let Some(msg) = failure {
                    (State::Fail, format!("失敗 · {msg}"), p.fail_ink)
                } else if wait {
                    (
                        State::Wait,
                        self.machines[&h].rows.wait_label(&i),
                        p.wait_ink,
                    )
                } else {
                    (
                        if data["working"] == true {
                            State::Run
                        } else {
                            State::Idle
                        },
                        tilde(cwd),
                        p.ink3,
                    )
                };
                let sub = match self.machines[&h].rows.pi_identity(&i) {
                    Some(label) => format!("{label} · {sub}"),
                    None => sub,
                };
                let origin = match data["origin"].as_str() {
                    Some("grok-bot") => "Grok Bot",
                    Some("mobile") => "スマホで起動 mobile",
                    _ => "PC で起動",
                };
                if !format!("{title} {cwd} {sub} {origin} {host}")
                    .to_lowercase()
                    .contains(query)
                {
                    continue;
                }
                let row = div()
                    .flex()
                    .gap(px(10.))
                    .items_center()
                    .w_full()
                    .child(p.pixel(state))
                    .child(div().max_w(relative(0.46)).truncate().w5().child(title))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .mono()
                            .f12()
                            .text_color(color)
                            .child(sub),
                    )
                    .child(p.caption(host))
                    .when(idx < 9, |r| {
                        r.child(p.kbd([ui::MOD, &(idx + 1).to_string()]))
                    });
                let choice = Choice::Pi(h, i, data["startedAt"].as_u64());
                if let Some(slot) = numbered.get_mut(idx) {
                    *slot = Some(choice.clone());
                }
                items.push((if wait { "要対応" } else { "Pi" }, row, choice));
            }
        }
        let cmd_row = |lead, title: String, sub: String| {
            div()
                .flex()
                .w_full()
                .items_center()
                .gap(px(10.))
                .child(icon(lead, 15., p.ink3))
                .child(div().w5().child(title))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .f12()
                        .text_color(p.ink3)
                        .child(sub),
                )
        };
        for &(c, key, label) in SHORTCUTS {
            if c != Command::EscapeTop
                && c != Command::Search
                && format!("{label} {key} {}", key_label(key))
                    .to_lowercase()
                    .contains(query)
            {
                let row = cmd_row(
                    match c {
                        Command::NewPi => "plus",
                        Command::Review => "diff",
                        Command::Model => "bulb",
                        Command::Preferences => "settings",
                        _ => "keyboard",
                    },
                    label.into(),
                    String::new(),
                )
                .child(key_caps(p, key));
                items.push(("コマンド", row, Choice::App(c)));
            }
        }
        if !app_only && let Some((pg, _)) = &self.chat_keys {
            for (name, v) in self.machines[pg.host()].rows.group("command") {
                let desc = v["description"].as_str().unwrap_or("");
                let title = format!("/{name}");
                if format!("{title} {desc}").to_lowercase().contains(query) {
                    items.push((
                        "この Pi のコマンド",
                        cmd_row("terminal", title, desc.into()),
                        Choice::Slash(pg.clone(), name.clone()),
                    ));
                }
            }
        }
        let n = items.len();
        let ix = self.palette_index.min(n.saturating_sub(1));
        let mut group = "";
        let mut list = div()
            .id("palette-list")
            .overflow_y_scroll()
            .max_h((size.height - px(176.)).min(px(445.)))
            .px(px(6.))
            .track_scroll(&self.palette_scroll);
        let mut active_row = ix;
        let mut section_count = 0;
        let choice = items.get(ix).map(|i| i.2.clone());
        let pane = choice.clone().filter(|c| c.opens_pane(self, cx));
        let can_pane = pane.is_some();
        for (i, (section, row, choice)) in items.into_iter().enumerate() {
            if section != group {
                group = section;
                section_count += 1;
                list = list.child(p.pop_label(section));
            }
            if i == ix {
                active_row = ix + section_count;
            }

            list = list.child(
                Button::new(("palette-choice", i))
                    .row()
                    .selected(ix == i)
                    .h(px(34.))
                    .px(px(10.))
                    .child(row)
                    .on_click(cx.listener(move |app, _, w, cx| app.choose(&choice, false, w, cx))),
            );
        }
        Some(
            scrim
                .justify_start()
                .pt((size.height * 0.11).min(px(96.)))
                .child(
                    p.dialog()
                        .id("palette")
                        .debug_selector(|| "command-palette".into())
                        .w(px(640.))
                        .max_w(relative(0.95))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .key_context("Palette Picker")
                        .on_action(cx.listener(move |app, _: &keys::PickUp, w, cx| {
                            if !input_marked(app, w, cx) {
                                app.palette_index = ix.saturating_sub(1);
                                app.palette_scroll
                                    .scroll_to_item(active_row.saturating_sub(1));
                                cx.notify();
                            }
                        }))
                        .on_action(cx.listener(move |app, _: &keys::PickDown, w, cx| {
                            if !input_marked(app, w, cx) {
                                app.palette_index = (ix + 1).min(n.saturating_sub(1));
                                app.palette_scroll.scroll_to_item(active_row + 1);
                                cx.notify();
                            }
                        }))
                        .on_action(cx.listener(move |app, n: &keys::PickNumber, w, cx| {
                            app.consumed_keys.insert((n.0 + 1).to_string(), None);
                            if !input_marked(app, w, cx)
                                && let Some(Some(choice)) = numbered.get(n.0)
                            {
                                app.choose(choice, false, w, cx);
                            }
                        }))
                        .on_action(cx.listener(move |app, _: &keys::PickPane, w, cx| {
                            if !input_marked(app, w, cx)
                                && let Some(choice) = &pane
                            {
                                app.choose(choice, true, w, cx);
                            }
                        }))
                        .on_action(cx.listener(move |app, _: &keys::PickEnter, w, cx| {
                            if !input_marked(app, w, cx)
                                && let Some(choice) = &choice
                            {
                                app.choose(choice, false, w, cx);
                            }
                        }))
                        .child(
                            super::context::editor(
                                div()
                                    .flex()
                                    .items_center()
                                    .h(px(52.))
                                    .px(px(16.))
                                    .gap(px(10.))
                                    .border_b_1()
                                    .border_color(p.line),
                                input.clone(),
                                false,
                            )
                            .child(icon("search", 18., p.ink3))
                            .child(div().flex_1().child(Input::new(input).appearance(false)))
                            .child(p.kbd(["esc"])),
                        )
                        .child(list)
                        .when(n == 0, |d| {
                            d.child(
                            p.caption(
                                "一致する項目はありません。別の名前やフォルダで検索してください。",
                            )
                            .p(px(16.)),
                        )
                        })
                        .child(
                            p.dialog_foot()
                                .h(px(40.))
                                .justify_start()
                                .when(n == 0, |d| {
                                    d.child(p.kbd(["esc"])).child(p.caption("閉じる"))
                                })
                                .when(n > 0, |d| {
                                    d.child(p.kbd(["↑", "↓"]))
                                        .child(p.caption("移動"))
                                        .child(p.kbd(["↩"]))
                                        .child(p.caption("開く"))
                                        .when(can_pane, |d| {
                                            d.child(p.kbd([ui::MOD, "↩"]))
                                                .child(p.caption("右ペインで開く"))
                                        })
                                        .child(div().flex_1())
                                        .child(
                                            p.caption("名前・フォルダ・コマンド名で絞り込めます"),
                                        )
                                }),
                        ),
                ),
        )
    }
    fn shortcuts(
        &self,
        p: &Colors,
        size: Size<Pixels>,
        input: &Entity<InputState>,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let group = |name, rows: &[(&str, &[&str])]| {
            let mut group = div()
                .flex_1()
                .min_w_0()
                .child(div().label(p).mb(px(4.)).child(name));
            for &(label, keys) in rows {
                group = group.child(
                    div()
                        .flex()
                        .items_center()
                        .h(px(30.))
                        .gap(px(4.))
                        .child(div().flex_1().truncate().child(label.to_owned()))
                        .children(keys.iter().map(|k| key_caps(p, k))),
                );
            }
            group
        };
        let pair = |a, b| {
            div()
                .flex()
                .gap(px(28.))
                .when(size.width < px(660.), |d| d.flex_col().gap(px(14.)))
                .child(a)
                .child(b)
        };
        let chat = group(
            "会話",
            &[
                (
                    "送信",
                    &[if self.ctrl_enter {
                        "secondary-enter"
                    } else {
                        "enter"
                    }],
                ),
                ("改行", &["shift-enter"]),
                ("停止（作業中）", &["escape"]),
                ("入力欄へ", &["secondary-l"]),
                ("会話を上／下にスクロール", &["pageup", "pagedown"]),
                ("会話の末尾へ", &["secondary-end"]),
            ],
        );
        let nav = group(
            "移動",
            &[
                ("Pi・コマンドを検索", &["secondary-k"]),
                ("新しい Pi", &["secondary-n"]),
                ("前の Pi ／ 次の Pi", &["secondary-↑ / ↓"]),
                ("番号で Pi を選ぶ", &["secondary-1〜9"]),
                ("次の要対応へ", &["secondary-shift-a"]),
            ],
        );
        let pane = group(
            "右ペイン",
            &[
                ("変更", &["secondary-shift-d"]),
                ("サブエージェント", &["secondary-shift-s"]),
                ("GitHub", &["secondary-shift-g"]),
                ("モデル・Thinking", &["secondary-shift-m"]),
                ("手前の面を閉じる", &["escape"]),
            ],
        );
        let window = group(
            "ウィンドウ",
            &[
                ("サイドバーを出す／隠す", &["secondary-b"]),
                ("次のペインへ", &["f6"]),
                ("文字を大きく／小さく", &["secondary-+", "secondary--"]),
                ("文字を標準サイズに", &["secondary-0"]),
                ("設定", &["secondary-,"]),
                ("この一覧", &["secondary-/"]),
            ],
        );
        let close = Button::icon("close-keys", "x")
            .tooltip("閉じる")
            .on_click(cx.listener(|app, _, w, cx| {
                app.close_palette(w, cx);
                cx.notify()
            }));
        let head = div()
            .px(px(18.))
            .h(px(52.))
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .border_b_1()
            .border_color(p.line)
            .child(p.dialog_title("キーボードショートカット"))
            .child(close);
        let body = div()
            .id("key-list")
            .overflow_y_scroll()
            .min_h_0()
            .p(px(20.))
            .flex()
            .flex_col()
            .gap(px(22.))
            .child(pair(chat, nav))
            .child(pair(pane, window));
        let foot=p.dialog_foot().h_auto().min_h(px(52.)).py(px(8.)).justify_start().child(p.caption("日本語の変換中の ↩ は確定だけで、送信しません。送信のキーは「設定 → 一般」で変えられます。").flex_1().min_w_0().whitespace_normal());
        p.dialog()
            .w(px(760.))
            .max_w(relative(0.96))
            .max_h(size.height - px(24.))
            .track_focus(&input.focus_handle(cx))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(head)
            .child(body)
            .child(foot)
    }
}
fn input_marked(app: &Desktop, w: &mut Window, cx: &mut Context<Desktop>) -> bool {
    app.search
        .as_ref()
        .is_some_and(|(input, _)| input.update(cx, |s, cx| s.marked_text_range(w, cx).is_some()))
}

fn key_caps(p: &Colors, key: &str) -> Div {
    p.kbd(key_label(key).split_whitespace())
}
fn key_label(key: &str) -> String {
    let mut keys = Vec::new();
    let mut tail = key;
    if let Some(k) = tail.strip_prefix("secondary-") {
        keys.push(ui::MOD);
        tail = k;
    }
    if let Some(k) = tail.strip_prefix("shift-") {
        keys.push("⇧");
        tail = k;
    }
    let last = match tail {
        "escape" => "esc".into(),
        "up" => "↑".into(),
        "down" => "↓".into(),
        "enter" => "↩".into(),
        "end" => "End".into(),
        "pageup" => "PageUp".into(),
        "pagedown" => "PageDown".into(),
        "-" => "−".into(),
        k => k.to_uppercase(),
    };
    keys.push(&last);
    keys.join(" ")
}
