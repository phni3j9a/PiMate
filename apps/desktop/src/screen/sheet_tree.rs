use super::sheet_chat::action;
use super::*;
use state::{Page, SheetAction as A};
fn depths(nodes: &[Value]) -> HashMap<&str, usize> {
    let mut n = HashMap::new();
    let mut d = HashMap::new();
    for v in nodes {
        if let Some(p) = v["parentId"].as_str() {
            *n.entry(p).or_insert(0) += 1;
        }
    }
    for v in nodes {
        if let Some(id) = v["id"].as_str() {
            let parent = v["parentId"].as_str().unwrap_or("");
            let depth = d.get(parent).copied().unwrap_or(0)
                + usize::from(n.get(parent).copied().unwrap_or(0) > 1);
            d.insert(id, depth);
        }
    }
    d
}
impl Desktop {
    pub(super) fn history_picker(
        &self,
        key: &EditorKey,
        pg: &Page,
        kind: state::SheetPage,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Div, Button) {
        let resume = kind == state::SheetPage::Resume;
        let sheet = self.active_sheet().unwrap();
        let rows = &self.machines[&key.host].rows;
        let busy = sheet.loading()
            || sheet.error.is_some()
            || !rows.group("busy").is_empty()
            || rows.get("view", "status") != "idle"
            || rows.get("view", "agentActive") == true;
        let search = w.use_keyed_state("history-search", cx, |w, cx| {
            let s = InputState::new(w, cx).placeholder(if resume {
                "名前・最初のメッセージで検索"
            } else {
                "分岐元の発言を検索"
            });
            s.focus(w, cx);
            s
        });
        let query = search.read(cx).value().to_lowercase();
        let selected = w.use_keyed_state("history-selection", cx, |_, _| None::<String>);
        let scroll = w
            .use_keyed_state("history-scroll", cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let mut list = div()
            .id("history-rows")
            .track_scroll(&scroll)
            .max_h(w.viewport_size().height * 0.52)
            .overflow_y_scroll()
            .px(px(8.))
            .pb(px(8.));
        let mut choices = Vec::new();
        let mut count = 0;
        for (id, v) in rows.group(if resume { "session" } else { "entry" }) {
            let (arg, title, sub) = if resume {
                let Some(path) = v["path"].as_str() else {
                    continue;
                };
                (
                    path,
                    v["name"].as_str().unwrap_or("（名前なし）"),
                    v["firstMessage"].as_str().unwrap_or(""),
                )
            } else {
                if v["kind"] != "user" {
                    continue;
                }
                (id.as_str(), v["text"].as_str().unwrap_or("画像のみ"), "")
            };
            if !format!("{title} {sub}").to_lowercase().contains(&query) {
                continue;
            }
            let current = resume && v["current"] == true;
            if !current {
                choices.push((arg.to_owned(), count));
            }
            count += 1;
            let arg = arg.to_owned();
            let pick = selected.clone();
            let sel = selected.read(cx).as_ref() == Some(&arg);
            let time = v[if resume { "modified" } else { "timestamp" }]
                .as_i64()
                .map(super::sheet_chat::clock)
                .unwrap_or_default();
            list = list.child(
                Button::new(SharedString::from(format!("history:{id}")))
                    .row()
                    .min_h(px(48.))
                    .px(px(12.))
                    .py(px(6.))
                    .gap(px(8.))
                    .selected(sel)
                    .disabled(current)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .w5()
                                            .text_color(p.ink)
                                            .child(super::sheet_chat::preview(title)),
                                    )
                                    .when(current, |d| d.child(p.tag("開いています"))),
                            )
                            .when(resume, |d| {
                                d.child(
                                    div()
                                        .truncate()
                                        .f12()
                                        .text_color(p.ink3)
                                        .child(sub.to_owned()),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .child(p.caption(time))
                            .when_some(v["messageCount"].as_u64(), |d, n| {
                                d.child(p.caption(format!("{n} メッセージ")))
                            }),
                    )
                    .on_click(move |_, _, cx| {
                        pick.update(cx, |s, cx| {
                            *s = Some(arg.clone());
                            cx.notify()
                        })
                    }),
            );
        }
        if count == 0 && !sheet.loading() && sheet.error.is_none() {
            list = list.child(
                div()
                    .p(px(12.))
                    .text_color(p.ink3)
                    .child("対象のメッセージ・セッションはありません"),
            );
        }
        let arg = selected
            .read(cx)
            .clone()
            .filter(|a| choices.iter().any(|(id, _)| id == a));
        let op = move |arg| if resume { A::Resume(arg) } else { A::Fork(arg) };
        let primary = action(
            "history-open",
            if resume {
                "このセッションを開く"
            } else {
                "ここから分岐"
            },
            busy || arg.is_none(),
            pg,
            {
                let arg = arg.clone();
                move || op(arg.clone().unwrap())
            },
            cx,
        )
        .primary();
        let input = search.clone();
        let page = pg.clone();
        let pick = selected.clone();
        let content = div()
            .capture_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                if !input.focus_handle(cx).is_focused(w)
                    || e.keystroke.modifiers != Modifiers::none()
                    || input.update(cx, |s, cx| s.marked_text_range(w, cx).is_some())
                {
                    return;
                }
                let ix = choices.iter().position(|(id, _)| Some(id) == arg.as_ref());
                match e.keystroke.key.as_str() {
                    "up" | "down" if !choices.is_empty() => {
                        let ix = match (e.keystroke.key.as_str(), ix) {
                            ("up", Some(i)) => i.saturating_sub(1),
                            (_, Some(i)) => (i + 1).min(choices.len() - 1),
                            _ => 0,
                        };
                        scroll.scroll_to_item(choices[ix].1);
                        pick.update(cx, |s, cx| {
                            *s = Some(choices[ix].0.clone());
                            cx.notify()
                        });
                        cx.stop_propagation();
                    }
                    "enter" if !e.is_held && !busy && page.visible(this) => {
                        if let Some(a) = &arg {
                            this.sheet_action(op(a.clone()), w, cx)
                        }
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            }))
            .child(
                div().px(px(16.)).pb(px(10.)).child(
                    context::editor(div(), search.clone(), false)
                        .child(ui::Field::new(&search).lead("search")),
                ),
            )
            .child(list);
        (content, primary)
    }
    pub(super) fn tree(
        &self,
        key: &EditorKey,
        pg: &Page,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Div, Div) {
        let sheet = self.active_sheet().unwrap();
        let selected = w.use_keyed_state("tree-selection", cx, |_, _| None::<String>);
        let rows = &self.machines[&key.host].rows;
        let busy = sheet.loading() || !rows.group("busy").is_empty();
        let idle = rows.get("view", "status") == "idle" && rows.get("view", "agentActive") != true;
        let mut card = div()
            .p(px(8.))
            .border_t_1()
            .border_color(p.line)
            .flex()
            .flex_col()
            .gap(px(4.));
        {
            let mut nodes = div()
                .id("tree-rows")
                .overflow_y_scroll()
                .max_h((w.viewport_size().height * 0.46).min(px(360.)));
            let raw = sheet.reply.as_ref().and_then(|r| r["nodes"].as_array());
            let list = raw
                .cloned()
                .unwrap_or_else(|| rows.group("node").iter().map(|(_, v)| v.clone()).collect());
            let depth = depths(&list);
            card = card.child(p.caption("移動先のメッセージを選択"));
            if sheet.reply.as_ref().is_some_and(|r| r["truncated"] == true) {
                card = card.child("大きなツリーのため一部を省略しています")
            }
            if list.is_empty() && !busy && sheet.error.is_none() {
                card = card.child("まだ会話がありません")
            }
            for v in &list {
                let Some(id) = v["id"].as_str() else { continue };
                let d = depth.get(id).copied().unwrap_or(0);
                let id = id.to_owned();
                let sel = selected.clone();
                let here = v["isCurrent"] == true;
                let branch = v["onBranch"] == true;
                nodes = nodes.child(
                    Button::new(SharedString::from(format!("node:{id}")))
                        .row()
                        .h(px(34.))
                        .px(px(8.))
                        .gap(px(8.))
                        .selected(selected.read(cx).as_ref() == Some(&id))
                        .child(div().w(px(22. * d.min(6) as f32)).when(d > 0, |r| {
                            r.border_l_1()
                                .border_b_1()
                                .border_color(p.line_strong)
                                .h(px(14.))
                        }))
                        .child(p.pixel(if here {
                            State::Done
                        } else if branch {
                            State::Idle
                        } else {
                            State::Off
                        }))
                        .child(div().f11().w6().text_color(p.ink3).child(
                            match v["kind"].as_str() {
                                Some("user") => "自分",
                                Some("assistant") => "Pi",
                                _ => "ツール",
                            },
                        ))
                        .child(
                            div()
                                .flex_1()
                                .truncate()
                                .text_color(if branch { p.ink } else { p.ink3 })
                                .child(super::sheet_chat::preview(
                                    v["preview"].as_str().unwrap_or("本文なし"),
                                )),
                        )
                        .when_some(v["label"].as_str(), |b, l| b.child(p.tag(l.to_owned())))
                        .when(here, |b| b.child(p.tag("いまここ")))
                        .when_some(
                            v["timestamp"]
                                .as_i64()
                                .and_then(chrono::DateTime::from_timestamp_millis),
                            |b, t| {
                                b.child(div().mono().f11().text_color(p.ink3).child(
                                    t.with_timezone(&chrono::Local).format("%H:%M").to_string(),
                                ))
                            },
                        )
                        .on_click(move |_, _, cx| {
                            sel.update(cx, |s, cx| {
                                *s = Some(id.clone());
                                cx.notify()
                            })
                        }),
                );
            }
            card = card.child(nodes);
        }
        let id = selected.read(cx).clone().unwrap_or_default();
        let v = rows.get("node", &id);
        let editing = w.use_keyed_state("edit-tree-label", cx, |_, _| false);
        let summarize = w.use_keyed_state("summarize", cx, |_, _| false);
        let on = *summarize.read(cx);
        if !v.is_null() && *editing.read(cx) {
            let label = w.use_keyed_state(
                SharedString::from(format!("node-label:{id}")),
                cx,
                |w, cx| {
                    InputState::new(w, cx)
                        .placeholder("ラベル")
                        .default_value(v["label"].as_str().unwrap_or("").to_owned())
                },
            );
            let text = label.read(cx).value().to_string();
            let trimmed = text.trim().to_owned();
            let entry = id.clone();
            let input = label.clone();
            let page = pg.clone();
            let mut controls = div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div().flex_1().min_w_0().child(
                        context::editor(div(), label.clone(), busy)
                            .child(ui::Field::new(&label).disabled(busy)),
                    ),
                )
                .child(
                    Button::new("save-label")
                        .label("ラベルを保存")
                        .disabled(
                            busy || trimmed.is_empty()
                                || trimmed.encode_utf16().count() > 200
                                || v["label"] == trimmed,
                        )
                        .on_click(cx.listener(move |this, _, w, cx| {
                            if page.visible(this) && committed_input_matches(&input, &text, w, cx) {
                                this.sheet_action(
                                    A::Label(pimate_protocol::SetLabelParams {
                                        entry_id: entry.clone(),
                                        label: Some(trimmed.clone()),
                                    }),
                                    w,
                                    cx,
                                )
                            }
                        })),
                );
            if v["label"].is_string() {
                let entry = id.clone();
                controls = controls.child(action(
                    "clear-label",
                    "ラベルを外す",
                    busy,
                    pg,
                    move || {
                        A::Label(pimate_protocol::SetLabelParams {
                            entry_id: entry.clone(),
                            label: None,
                        })
                    },
                    cx,
                ))
            }
            card = card.child(controls);
        }
        let fork = id.clone();
        let foot = p
            .dialog_foot()
            .gap(px(6.))
            .child(
                Button::new("summarize")
                    .ghost()
                    .selected(on)
                    .tooltip("離れる枝を要約（時間と利用料金がかかります。元の枝は残ります）")
                    .label(if on {
                        "✓ 枝を要約"
                    } else {
                        "枝を要約"
                    })
                    .on_click(move |_, _, cx| {
                        summarize.update(cx, |s, cx| {
                            *s = !*s;
                            cx.notify()
                        })
                    }),
            )
            .child(div().flex_1())
            .child(
                Button::new("edit-label")
                    .quiet()
                    .label("ラベル")
                    .disabled(v.is_null() || busy)
                    .on_click(move |_, _, cx| {
                        editing.update(cx, |s, cx| {
                            *s = !*s;
                            cx.notify()
                        })
                    }),
            )
            .child(action(
                "fork-node",
                "ここから分岐",
                busy || !idle || v["kind"] != "user",
                pg,
                move || A::Fork(fork.clone()),
                cx,
            ))
            .child(
                action(
                    "move-node",
                    "ここへ移る",
                    busy || !idle || v.is_null() || v["isCurrent"] == true,
                    pg,
                    move || A::Move(id.clone(), on),
                    cx,
                )
                .primary(),
            );
        (card, foot)
    }
}
#[cfg(test)]
mod tests {
    use super::depths;
    use serde_json::json;
    #[test]
    fn indent_only_at_forks() {
        let nodes = vec![
            json!({"id":"a"}),
            json!({"id":"b","parentId":"a"}),
            json!({"id":"c","parentId":"b"}),
            json!({"id":"d","parentId":"a"}),
        ];
        let d = depths(&nodes);
        assert_eq!((d["a"], d["b"], d["c"], d["d"]), (0, 1, 1, 1));
    }
}
