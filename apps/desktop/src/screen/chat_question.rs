use super::*;
use pimate_protocol::UIQuestionAnswer;
use state::Page;

pub(super) struct Form {
    values: Vec<Entity<InputState>>,
    selected: Vec<Vec<String>>,
    cursor: Vec<Option<usize>>,
    busy: bool,
    focused_once: bool,
    shown: Arc<Value>,
    life: std::sync::Weak<()>,
}
impl Form {
    fn new(life: &Arc<()>, q: &Value, w: &mut Window, cx: &mut App) -> Self {
        let count = q["questions"].as_array().map_or(1, Vec::len);
        Self {
            values: (0..count)
                .map(|_| {
                    cx.new(|cx| {
                        InputState::new(w, cx)
                            .multi_line(q["kind"] == "editor")
                            .default_value(if q["kind"] == "editor" {
                                q["message"].as_str().unwrap_or("").to_owned()
                            } else {
                                String::new()
                            })
                            .placeholder(if q["kind"] == "questionnaire" {
                                "その他（自由に入力）"
                            } else {
                                "回答を入力"
                            })
                    })
                })
                .collect(),
            selected: vec![vec![]; count],
            cursor: vec![None; count],
            busy: false,
            focused_once: false,
            life: Arc::downgrade(life),
            shown: Arc::new(q.clone()),
        }
    }
}
// Keep the editor mounted for the pending question, not for the card's visibility.
pub(super) fn pending_form(
    key: &EditorKey,
    life: &Arc<()>,
    id: &str,
    q: &Value,
    w: &mut Window,
    cx: &mut App,
) -> Entity<Form> {
    let form = w.use_keyed_state(
        SharedString::from(format!("question:{key:?}:{id}")),
        cx,
        |w, cx| Form::new(life, q, w, cx),
    );
    if form.read(cx).shown.as_ref() != q || !form.read(cx).life.ptr_eq(&Arc::downgrade(life)) {
        form.update(cx, |f, cx| *f = Form::new(life, q, w, cx));
    }
    form
}
fn questionnaire_fields(kind: &str, count: usize, part: &Value, title: &Value) -> (bool, bool) {
    let custom = kind == "questionnaire";
    (custom && (count > 1 || part["question"] != *title), custom)
}
fn answer_parts<'a>(
    multiple: bool,
    selected: &'a [String],
    text: &'a str,
) -> (&'a [String], Option<&'a str>) {
    let custom = (!text.trim().is_empty()).then_some(text);
    (
        if !multiple && custom.is_some() {
            &[]
        } else {
            selected
        },
        custom,
    )
}
fn choose(values: &mut Vec<String>, multiple: bool, value: String) {
    if multiple && values.contains(&value) {
        values.retain(|v| v != &value)
    } else {
        if !multiple {
            values.clear()
        }
        values.push(value)
    }
}
// Input の Escape は変換を解除してから伝播する。その物理キーで質問まで取り消さない。
fn preedit_escape(card: Stateful<Div>, inputs: Vec<Entity<InputState>>) -> Stateful<Div> {
    use gpui_component::input::Escape;
    let composing = std::rc::Rc::new(std::cell::Cell::new(false));
    let before = composing.clone();
    card.capture_action(move |_: &Escape, w, cx| {
        before.set(inputs.iter().any(|input| {
            input.focus_handle(cx).is_focused(w)
                && input.update(cx, |s, cx| s.marked_text_range(w, cx).is_some())
        }));
    })
    .on_action(move |_: &Escape, _, cx| {
        if !composing.get() {
            cx.propagate();
        }
    })
}
fn choice_key(key: &str, at: Option<usize>, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let at = at.unwrap_or(0);
    match key {
        "up" => Some(at.saturating_sub(1)),
        "down" => Some(at.saturating_add(1).min(count - 1)),
        "space" => Some(at),
        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => key
            .parse::<usize>()
            .ok()
            .filter(|&n| n <= count)
            .map(|n| n - 1),
        _ => None,
    }
}
impl Desktop {
    pub(super) fn question_card(
        &self,
        page: &Page,
        id: &str,
        form: Entity<Form>,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shown = form.read(cx).shown.clone();
        let q = shown.as_ref();
        let mut card = div()
            .id("question-card")
            .key_context("QuestionCard")
            .debug_selector(|| "question-card".into())
            .max_h(w.viewport_size().height * 0.46)
            .overflow_y_scroll()
            .mx_4()
            .my(px(6.))
            .p(px(7.))
            .bg(p.raised)
            .rounded(px(theme::R_CARD))
            .shadow(p.shadow_card())
            .child(
                div()
                    .px(px(10.))
                    .mt(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(p.pixel(State::Wait))
                    .child(
                        div()
                            .f12()
                            .w6()
                            .text_color(p.wait_ink)
                            .child("Pi からの質問"),
                    ),
            )
            .child(
                div()
                    .px(px(10.))
                    .py(px(7.))
                    .f15()
                    .w6()
                    .child(q["title"].as_str().unwrap_or("入力待ち").to_owned()),
            );
        let kind = q["kind"].as_str().unwrap_or("");
        if kind != "editor"
            && let Some(text) = q["message"].as_str()
        {
            card = card.child(text.to_owned())
        }
        let mut valid = true;
        match kind {
            "select" | "questionnaire" => {
                let parts = q["questions"]
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or(std::slice::from_ref(q));
                for (i, part) in parts.iter().enumerate() {
                    let multiple = part["multiSelect"] == true;
                    let (prompt, custom) =
                        questionnaire_fields(kind, parts.len(), part, &q["title"]);
                    let focus = w
                        .use_keyed_state(("answer-focus", i), cx, |_, cx| {
                            cx.focus_handle().tab_stop(true)
                        })
                        .read(cx)
                        .clone();
                    // Select a choice with the keyboard immediately, but never steal an overlay's focus.
                    if i == 0
                        && !form.read(cx).focused_once
                        && !self.composing
                        && !self.overlay_open(w, cx)
                        && self.chat_keys.is_some()
                    {
                        form.update(cx, |f, _| f.focused_once = true);
                        w.focus(&focus);
                    }
                    let field = form.read(cx).values[i].clone();
                    let text = field.read(cx).value();
                    let (selected, free_answer) =
                        answer_parts(multiple, &form.read(cx).selected[i], &text);
                    let filled = free_answer.is_some();
                    if !multiple && selected.is_empty() && !filled {
                        valid = false
                    }
                    if prompt {
                        card = card
                            .child(p.caption(part["question"].as_str().unwrap_or("").to_owned()));
                    }
                    let names: Arc<[String]> = part["options"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|o| o.as_str().or(o["label"].as_str()).unwrap_or("").into())
                        .collect();
                    let choose_at = {
                        let f = form.clone();
                        let field = field.clone();
                        let pg = page.clone();
                        let names = names.clone();
                        move |app: &Desktop,
                              j: usize,
                              toggle: bool,
                              w: &mut Window,
                              cx: &mut App| {
                            if !pg.visible(app)
                                || app.overlay_open(w, cx)
                                || f.read(cx).busy
                                || f.read(cx).values.get(i) != Some(&field)
                            {
                                return;
                            }
                            let free = custom && j == names.len();
                            if !multiple && !free {
                                field.update(cx, |s, cx| s.set_value("", w, cx));
                            }
                            f.update(cx, |s, cx| {
                                s.cursor[i] = Some(j);
                                if free {
                                    if !multiple {
                                        s.selected[i].clear();
                                    }
                                } else if !multiple || toggle {
                                    choose(&mut s.selected[i], multiple, names[j].clone());
                                }
                                cx.notify()
                            });
                            if free && (!multiple || toggle) {
                                field.focus_handle(cx).focus(w);
                            }
                        }
                    };
                    let by_key = choose_at.clone();
                    let f = form.clone();
                    let count = names.len() + usize::from(custom);
                    let mut options = div()
                        .track_focus(&focus)
                        .debug_selector(move || format!("question-options-{i}"))
                        .capture_key_down(cx.listener(move |app, e: &KeyDownEvent, w, cx| {
                            if e.keystroke.modifiers != Modifiers::none() || app.overlay_open(w, cx)
                            {
                                return;
                            }
                            let key = e.keystroke.key.as_str();
                            if let Some(j) = choice_key(key, f.read(cx).cursor[i], count) {
                                by_key(app, j, !matches!(key, "up" | "down"), w, cx);
                                w.prevent_default();
                                cx.stop_propagation();
                            }
                        }));
                    let indicator = |checked: bool| {
                        if multiple {
                            div()
                                .size(px(15.))
                                .rounded(px(3.))
                                .border_1()
                                .border_color(if checked { p.accent } else { p.line_strong })
                                .when(checked, |d| {
                                    d.bg(p.accent).child(icon("check", 12., p.on_accent))
                                })
                        } else {
                            p.radio(checked)
                        }
                    };
                    for (j, o) in part["options"].as_array().into_iter().flatten().enumerate() {
                        let name = &names[j];
                        let checked = selected.contains(name);
                        let select = choose_at.clone();
                        let target = focus.clone();
                        let cursor = p.keyboard_focus
                            && focus.is_focused(w)
                            && form.read(cx).cursor[i].unwrap_or(0) == j;
                        options = options.child(
                            Button::new(SharedString::from(format!("answer:{i}:{j}")))
                                .row()
                                .tab_stop(false)
                                .disabled(form.read(cx).busy)
                                .debug_selector(move || format!("choice-{i}-{j}-{checked}"))
                                .w_full()
                                .px(px(10.))
                                .py(px(6.))
                                .gap(px(10.))
                                .items_start()
                                .rounded(px(theme::R_ROW))
                                .when(checked || cursor, |b| {
                                    b.bg(p.panel).shadow(vec![theme::edge(1., p.accent)])
                                })
                                .child(div().mt(px(2.)).child(indicator(checked)))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .child(div().f13().w5().child(name.clone()))
                                        .children(
                                            o["description"]
                                                .as_str()
                                                .map(|d| p.caption(d.to_owned())),
                                        ),
                                )
                                .when(j < 9, |b| b.child(p.kbd([&(j + 1).to_string()[..]])))
                                .on_click(cx.listener(move |app, _, w, cx| {
                                    select(app, j, true, w, cx);
                                    w.focus(&target);
                                })),
                        );
                    }
                    card = card.child(options);
                    if custom {
                        let j = names.len();
                        let cursor = p.keyboard_focus
                            && (field.focus_handle(cx).is_focused(w)
                                || focus.is_focused(w) && form.read(cx).cursor[i] == Some(j));
                        let busy = form.read(cx).busy;
                        let free = div()
                            .flex()
                            .items_center()
                            .px(px(10.))
                            .gap(px(10.))
                            .rounded(px(theme::R_ROW))
                            .debug_selector(move || format!("custom-choice-{i}"))
                            .when(filled || cursor, |d| {
                                d.bg(p.panel).shadow(vec![theme::edge(1., p.accent)])
                            })
                            .child(indicator(filled))
                            .child(
                                div().flex_1().min_w_0().child(
                                    Input::new(&field)
                                        .appearance(false)
                                        .disabled(busy)
                                        .text_size(px(13.)),
                                ),
                            )
                            .when(j < 9, |d| d.child(p.kbd([&(j + 1).to_string()[..]])))
                            .capture_any_mouse_down(cx.listener(
                                move |app, e: &MouseDownEvent, w, cx| {
                                    if e.button == MouseButton::Left {
                                        choose_at(app, j, true, w, cx)
                                    }
                                },
                            ));
                        card = card.child(context::editor(free, field, busy));
                    }
                }
            }
            "input" | "editor" => {
                card = card.child(context::field(&form.read(cx).values[0], form.read(cx).busy))
            }
            "confirm" => {}
            _ => {
                return card
                    .child("Pi を起動した PC で回答してください。")
                    .into_any_element();
            }
        }
        if self.front(w, cx).is_none() {
            card = preedit_escape(card, form.read(cx).values.clone());
        }
        let mut actions = div()
            .mt_2()
            .px(px(6.))
            .pb(px(4.))
            .flex()
            .items_center()
            .gap_2()
            .when(matches!(kind, "select" | "questionnaire"), |d| {
                d.child(p.kbd(["↑", "↓"])).child(p.caption("選ぶ"))
            })
            .child(div().flex_1());
        for yes in [false, true] {
            let f = form.clone();
            let pg = page.clone();
            let id = id.to_owned();
            let shown = shown.clone();
            let kind = kind.to_owned();
            let label_kind = kind.clone();
            let respond = move |this: &mut Desktop, w: &mut Window, cx: &mut Context<Desktop>| {
                if this.overlay_open(w, cx)
                    || (yes && !valid)
                    || !pg.visible(this)
                    || f.read(cx).busy
                    || !Arc::ptr_eq(&f.read(cx).shown, &shown)
                {
                    return;
                }
                let form = f.read(cx);
                let Ok(mut answer) = pg.question(&id, &shown) else {
                    return;
                };
                if kind == "confirm" {
                    answer.fields.confirmed = Some(yes)
                } else if !yes {
                    answer.fields.cancelled = Some(true)
                } else {
                    let values = form.values.clone();
                    let mut texts = vec![];
                    for v in values {
                        let text = v.read(cx).value().to_string();
                        if !committed_input_matches(&v, &text, w, cx) {
                            return;
                        }
                        texts.push(text)
                    }
                    let selected = &f.read(cx).selected;
                    match kind.as_str() {
                        "select" => answer.fields.value = selected[0].first().cloned(),
                        "questionnaire" => {
                            answer.fields.answers = Some(
                                selected
                                    .iter()
                                    .zip(texts)
                                    .enumerate()
                                    .map(|(i, (selected, t))| {
                                        let (selected, custom) = answer_parts(
                                            shown["questions"][i]["multiSelect"] == true,
                                            selected,
                                            &t,
                                        );
                                        UIQuestionAnswer {
                                            selected: selected.to_vec(),
                                            custom: custom.map(str::to_owned),
                                        }
                                    })
                                    .collect(),
                            )
                        }
                        _ => answer.fields.value = texts.pop(),
                    }
                }
                f.update(cx, |f, cx| {
                    f.busy = true;
                    cx.notify()
                });
                let f = f.clone();
                let pg = pg.clone();
                let shown = shown.clone();
                cx.spawn(async move |this, cx| {
                    let r = answer.answer().await;
                    let _ = this.update(cx, |this, cx| {
                        f.update(cx, |f, cx| {
                            if Arc::ptr_eq(&f.shown, &shown) {
                                f.busy = false;
                                cx.notify()
                            }
                        });
                        if pg.visible(this) {
                            this.finish_send_notice(r.map(|_| String::new()));
                            cx.notify()
                        }
                    });
                })
                .detach();
            };
            if yes {
                let send = respond.clone();
                card = card.capture_action(cx.listener(move |this, e: &Enter, w, cx| {
                    if e.secondary {
                        send(this, w, cx);
                        cx.stop_propagation();
                    } else {
                        cx.propagate();
                    }
                }));
            }
            if !yes {
                let cancel = respond.clone();
                card = card.on_action(cx.listener(move |this, _: &keys::EscapeTop, w, cx| {
                    if this.front(w, cx).is_some() {
                        cx.propagate();
                        return;
                    }
                    cancel(this, w, cx);
                    cx.stop_propagation();
                }));
            }
            actions = actions.child(
                (if yes {
                    Button::new("answer").primary().small()
                } else {
                    Button::new("cancel-answer").quiet().small()
                })
                .label(match (yes, label_kind.as_str()) {
                    (true, "confirm") => "はい",
                    (false, "confirm") => "いいえ",
                    (true, _) => "回答する",
                    _ => "キャンセル",
                })
                .child(if yes {
                    p.kbd([ui::MOD, "↩"])
                } else {
                    p.kbd(["esc"])
                })
                .disabled(form.read(cx).busy || (yes && !valid))
                .on_click(cx.listener(move |this, _, w, cx| respond(this, w, cx))),
            );
        }
        // Input edits must also refresh the completeness of a questionnaire.
        let inputs = form.read(cx).values.clone();
        let _ = w.use_keyed_state(
            SharedString::from(format!(
                "observe:{}",
                inputs.first().map_or(0, |e| e.entity_id().as_u64())
            )),
            cx,
            |_, cx| {
                inputs
                    .iter()
                    .map(|e| cx.observe(e, |_, _, cx| cx.notify()))
                    .collect::<Vec<_>>()
            },
        );
        card.child(actions).into_any_element()
    }
}
#[cfg(test)]
mod tests {
    use super::{choose, questionnaire_fields};
    #[test]
    fn option_keys_stay_in_the_current_question() {
        use super::choice_key;
        assert_eq!(choice_key("3", None, 3), Some(2));
        assert_eq!(choice_key("4", None, 3), None);
        assert_eq!(choice_key("up", Some(0), 3), Some(0));
        assert_eq!(choice_key("down", None, 3), Some(1));
        assert_eq!(choice_key("space", None, 3), Some(0));
        assert_eq!(choice_key("down", Some(2), 3), Some(2));
        assert_eq!(choice_key("space", Some(1), 3), Some(1));
        assert_eq!(choice_key("down", None, 0), None);
    }
    #[test]
    fn whitespace_does_not_override_the_selected_answer() {
        let selected = ["A".to_string()];
        assert_eq!(
            super::answer_parts(false, &selected, " \t　"),
            (&selected[..], None)
        );
        assert_eq!(
            super::answer_parts(false, &selected, " B "),
            (&[][..], Some(" B "))
        );
        assert_eq!(
            super::answer_parts(true, &selected, " B "),
            (&selected[..], Some(" B "))
        );
    }
    #[test]
    fn duplicate_prompt_only_hides_its_label() {
        let q = serde_json::json!({"question":"Topic"});
        assert_eq!(
            questionnaire_fields("questionnaire", 1, &q, &q["question"]),
            (false, true)
        );
        assert_eq!(
            questionnaire_fields("questionnaire", 2, &q, &q["question"]),
            (true, true)
        );
        assert_eq!(
            questionnaire_fields("select", 1, &q, &q["question"]),
            (false, false)
        );
    }
    #[gpui::test]
    fn marked_escape_only_unmarks_and_next_escape_reaches_the_card(cx: &mut gpui::TestAppContext) {
        use super::{Input, InputState, keys, preedit_escape};
        use gpui::{prelude::*, *};
        struct Card(Entity<InputState>, usize);
        impl Render for Card {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                div()
                    .key_context("PiMate")
                    .on_action(cx.listener(|this, _: &keys::EscapeTop, _, _| this.1 += 1))
                    .child(preedit_escape(
                        div().id("card").child(Input::new(&self.0)),
                        vec![self.0.clone()],
                    ))
            }
        }
        cx.update(gpui_component::init);
        cx.update(keys::init);
        let mut card = None;
        let (_, w) = cx.add_window_view(|w, cx| {
            let input = cx.new(|cx| InputState::new(w, cx));
            let view = cx.new(|_| Card(input, 0));
            card = Some(view.clone());
            gpui_component::Root::new(view, w, cx)
        });
        let card = card.unwrap();
        let input = card.read_with(w, |c, _| c.0.clone());
        w.update(|w, cx| {
            input.update(cx, |s, cx| {
                s.focus(w, cx);
                s.replace_and_mark_text_in_range(None, "にほんご", None, w, cx);
            })
        });
        w.simulate_keystrokes("escape");
        assert!(w.update(|w, cx| input.update(cx, |s, cx| s.marked_text_range(w, cx).is_none())));
        assert_eq!(card.read_with(w, |c, _| c.1), 0);
        w.simulate_keystrokes("escape");
        assert_eq!(card.read_with(w, |c, _| c.1), 1);
    }
    #[gpui::test]
    fn panel_roundtrip_retains_only_the_same_pending_answer(cx: &mut gpui::TestAppContext) {
        use super::{EditorKey, Form, pending_form};
        use gpui::{Context, Entity, Window, div, prelude::*};
        use gpui_component::input::Input;
        use std::sync::Arc;
        struct Chat {
            key: EditorKey,
            q: serde_json::Value,
            life: Arc<()>,
            panel: bool,
            form: Option<Entity<Form>>,
        }
        impl Render for Chat {
            fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let f = pending_form(&self.key, &self.life, "q", &self.q, w, cx);
                self.form = Some(f.clone());
                div().when(!self.panel, |d| d.child(Input::new(&f.read(cx).values[0])))
            }
        }
        cx.update(gpui_component::init);
        let (chat, w) = cx.add_window_view(|_, _| Chat {
            key: EditorKey {
                host: "a".into(),
                instance: "pi".into(),
                session: Some("s".into()),
            },
            q: serde_json::json!({"kind":"questionnaire","questions":[{}]}),
            life: Arc::new(()),
            panel: false,
            form: None,
        });
        for changed in ["panel", "question", "lifetime", "destination"] {
            let form = chat.read_with(w, |c, _| c.form.clone().unwrap());
            let rendered = form.read_with(w, |f, _| f.shown.clone());
            w.update(|w, cx| {
                form.update(cx, |f, cx| {
                    f.values[0].update(cx, |v, cx| v.set_value("draft", w, cx));
                    f.selected[0] = vec!["A".into()]
                })
            });
            chat.update(w, |c, cx| {
                c.panel = true;
                cx.notify()
            });
            w.run_until_parked();
            chat.update(w, |c, cx| {
                match changed {
                    "question" => c.q["title"] = "new".into(),
                    "lifetime" => c.life = Arc::new(()),
                    "destination" => c.key.host = "b".into(),
                    _ => {}
                }
                c.panel = false;
                cx.notify()
            });
            w.run_until_parked();
            chat.read_with(w, |c, cx| {
                let f = c.form.as_ref().unwrap().read(cx);
                assert_eq!(
                    f.values[0].read(cx).value().as_str(),
                    if changed == "panel" { "draft" } else { "" }
                );
                assert_eq!(f.selected[0].contains(&"A".into()), changed == "panel");
                assert_eq!(Arc::ptr_eq(&rendered, &f.shown), changed == "panel");
            });
        }
    }
    #[test]
    fn choices_start_empty_and_toggle_without_duplicates() {
        let mut a = vec![];
        choose(&mut a, true, "A".into());
        choose(&mut a, true, "B".into());
        choose(&mut a, true, "A".into());
        assert_eq!(a, ["B"]);
        choose(&mut a, false, "C".into());
        assert_eq!(a, ["C"]);
    }
}
