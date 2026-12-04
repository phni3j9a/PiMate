use super::*;
use settings::{group, line, link};
use state::FirstStep;
fn bridge(p: &Colors) -> Div {
    let chip = |s| {
        div()
            .px_3()
            .py_1()
            .rounded(px(theme::R_CONTROL))
            .border_1()
            .border_color(p.line)
            .bg(p.panel)
            .child(s)
    };
    line()
        .p_3()
        .justify_center()
        .rounded(px(theme::R_ROW))
        .bg(p.raised)
        .text_color(p.accent)
        .child(chip("この端末"))
        .child("···")
        .child(chip("Tailscale"))
        .child("···")
        .child(chip("PC"))
}
pub(super) fn connected_mark(p: &Colors, size: f32) -> Div {
    let device = |name, accent| {
        div()
            .size(px(size))
            .rounded(px(theme::R_CARD))
            .border_1()
            .border_color(if accent { p.accent_line } else { p.line })
            .bg(if accent { p.accent_soft } else { p.raised })
            .flex()
            .justify_center()
            .items_center()
            .child(icon(
                name,
                size / 2.,
                if accent { p.accent_ink } else { p.ink2 },
            ))
    };
    line()
        .gap(px(10.))
        .child(device("monitor", false))
        .child(
            div()
                .flex()
                .gap(px(4.))
                .children((0..5).map(|_| div().size(px(4.)).rounded(px(1.)).bg(p.run))),
        )
        .child(device("laptop", true))
}
fn example_qr(p: &Colors) -> Div {
    // ペアリング用の情報は含まない、PC の表示例（pages.mjs の模様）。
    let ink = p.ink;
    let qr = canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            for r in 0..21 {
                for c in 0..21 {
                    let (rr, cc) = (r % 14, c % 14);
                    let finder = (r < 7 && !(7..14).contains(&c)) || (r >= 14 && c < 7);
                    let on = if finder {
                        rr == 0
                            || rr == 6
                            || cc == 0
                            || cc == 6
                            || ((2..=4).contains(&rr) && (2..=4).contains(&cc))
                    } else {
                        (r * 7 + c * 13 + (r * c % 5) * 3 + (r ^ c)) % 3 == 0
                    };
                    if on {
                        w.paint_quad(fill(
                            Bounds::new(
                                bounds.origin + point(px((c * 5) as f32), px((r * 5) as f32)),
                                size(px(5.), px(5.)),
                            ),
                            ink,
                        ));
                    }
                }
            }
        },
    )
    .size(px(105.));
    div()
        .flex_none()
        .p(px(10.))
        .bg(p.panel)
        .rounded(px(theme::R_CONTROL))
        .child(qr)
}
pub(super) fn pair_intro(p: &Colors) -> Div {
    let term = Colors::new(true);
    let link = div()
        .mt(px(8.))
        .p(px(5.))
        .rounded(px(theme::R_CHIP))
        .mono()
        .truncate()
        .bg(term.accent_soft)
        .text_color(term.accent_ink)
        .child("pimate://pair?h=100.64.0.12…");
    let copy = div()
        .min_w_0()
        .flex_1()
        .flex()
        .flex_col()
        .f12()
        .text_color(term.ink2)
        .child(div().w6().text_color(term.ink).child("PiMate とペアリング"))
        .child("スマホは「QR コードを読み取る」、デスクトップはこのリンクを貼り付け:")
        .child(link)
        .child(
            div()
                .mt(px(8.))
                .f11()
                .text_color(term.ink3)
                .child("10 分間・1 回だけ使えます"),
        );
    let terminal = div()
        .mt(px(32.))
        .rounded(px(theme::R_DIALOG))
        .border_1()
        .border_color(term.line)
        .bg(term.panel)
        .shadow(p.shadow_card())
        .child(
            div()
                .px(px(12.))
                .py(px(6.))
                .border_b_1()
                .border_color(term.line)
                .mono()
                .f11()
                .text_color(term.ink3)
                .child("pi — ~/code/demo"),
        )
        .child(
            div()
                .flex()
                .items_start()
                .p(px(18.))
                .gap(px(16.))
                .child(example_qr(p))
                .child(copy),
        );
    div().flex().flex_col().child(ui::mark(p,40.))
        .child(div().mt(px(26.)).f(30.,40.).w6().child("PC の Pi とつなぐ"))
        .child(div().mt(px(10.)).f(15.,26.).text_color(p.ink2).child("PC で動いている Pi を、このアプリから見て、指示できます。Pi はいつもどおり PC のターミナルで動き続けます。"))
        .child(terminal)
        .child(p.caption("PC の Pi で /pimate setup を実行すると、この画面が出ます。").mt(px(12.)))
}

impl Desktop {
    /// マシンが1台もないときの最初の画面。案内を中央に1つだけ置く。
    pub(super) fn first_screen(
        &self,
        n: &Navigation,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let step = |number: &'static str, body: Div| {
            div()
                .flex()
                .items_start()
                .gap_3()
                .child(
                    div()
                        .size(px(26.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(theme::R_CONTROL))
                        .bg(p.raised)
                        .mono()
                        .f12()
                        .child(number),
                )
                .child(body.flex().flex_col().gap_2().flex_1().min_w_0())
        };
        let command = |id: &'static str, prompt: &'static str, text: &'static str| {
            div()
                // コマンドの 1 行（mock の cmd）。
                .h(px(36.))
                .pl(px(12.))
                .pr(px(4.))
                .flex()
                .items_center()
                .gap(px(10.))
                .rounded(px(theme::R_ROW))
                .bg(p.raised)
                .border_1()
                .border_color(p.line)
                .mono()
                .f(12.5, 18.)
                .child(div().text_color(p.ink3).child(prompt))
                .child(div().flex_1().min_w_0().truncate().child(text))
                .child(
                    Button::icon(id, "copy")
                        .tooltip("コピー")
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.into()))
                        }),
                )
        };
        let input = w.use_keyed_state("pair-link", cx, |w, cx| {
            cx.observe_window_activation(w, |i: &mut InputState, w, cx| {
                if w.is_window_active()
                    && i.value().is_empty()
                    && let Some(link) = cx.read_from_clipboard().and_then(|v| v.text())
                    && pimate_protocol::parse_pairing_link(link.trim()).is_some()
                {
                    i.set_value(link.trim().to_owned(), w, cx);
                }
            })
            .detach();
            InputState::new(w, cx)
                .masked(true)
                .placeholder("pimate://pair?…")
        });
        let go = |id: &'static str, label: &'static str, route: Route| {
            let n = n.clone();
            Button::new(id)
                .link()
                .label(label)
                .debug_selector(move || format!("nav-{id}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.navigate(&n, route.clone(), cx);
                }))
        };
        let warned =
            self.state.registration.error.is_some() || self.state.registration.save_unknown;
        let wide = Layout::of(w.viewport_size().width) == Layout::Wide;
        let field = input.clone();
        let submit = std::rc::Rc::new(cx.listener(move |app, _: &(), w, cx| {
            if app.pairing {
                return;
            }
            let value = input.read(cx).value();
            if value.trim().is_empty() {
                app.paste(cx);
                return;
            }
            if let Some(link) = pimate_protocol::parse_pairing_link(value.trim()) {
                app.state.registration.pair_message.clear();
                app.push_overlay(keys::Overlay::Pair);
                app.confirmation = Some((
                    value.trim().to_owned(),
                    format!("{} · {}", link.host_name, link.address),
                ));
                input.update(cx, |i, cx| i.set_value("", w, cx));
            } else {
                app.state.registration.pair_message =
                    "有効なペアリングリンクを貼り付けてください".into();
            }
            cx.notify();
        }));
        let enter = submit.clone();
        let body = div()
            .w(px(560.))
            .max_w_full()
            .flex()
            .flex_col()
            .gap(px(26.))
            .debug_selector(|| "first-screen".into())
            .when(!wide, |d| d.child(pair_intro(p)))
            .child(step(
                "1",
                div()
                    .child(div().f14().w6().child("PC に PiMate を入れる"))
                    .child(command("install-cmd", "$", "pi install npm:@phni3j9a/pimate"))
                    .child(p.caption("Pi を動かしている PC のターミナルで実行します。")),
            ))
            .child(step(
                "2",
                div()
                    .child(div().f14().w6().child("Pi の入力欄で setup を実行する"))
                    .child(command("setup-cmd", "›", "/pimate setup"))
                    .child(p.caption("常駐の登録を聞かれます（任意）。最後にリンクが表示されます。")),
            ))
            .child(step(
                "3",
                div()
                    .child(div().f14().w6().child("表示されたリンクを貼り付ける"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .capture_action(move |_: &Enter, w, cx| {
                                        enter(&(), w, cx);
                                        cx.stop_propagation();
                                    })
                                    .child(
                                        ui::Field::new(&field)
                                            .mono()
                                            .lead("link")
                                            .disabled(self.pairing),
                                    ),
                            )
                            .child(
                                Button::new("paste")
                                    .primary()
                                    .label("つなぐ")
                                    .disabled(self.pairing)
                                    .on_click(move |_, w, cx| submit(&(), w, cx)),
                            ),
                    )
                    .child(p.caption("クリップボードにリンクがあれば、このウィンドウに戻ったときに自動で入ります。"))
                    .children(self.registration_notice(p, cx)),
            ))
            .child(p.separator())
            .child(
                div()
                    .flex()
                    .gap(px(12.))
                    .child(icon("globe", 16., p.ink3))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(div().w5().child("別の PC とつなぐとき"))
                            .child(p.caption("この PC と相手の PC を、同じアカウントの Tailscale に入れてください。PiMate はインターネットには公開しません。この PC の Pi とつなぐだけなら不要です。"))
                            .child(go("setup", "Tailscale の入れ方", Route::Tailscale)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(16.))
                    // 読み出せないときは、上の知らせの中に同じボタンが出る。
                    .when(!warned, |row| {
                        row.child(self.reload_button("reload", "登録を読み直す", cx))
                    })
                    .child(go("settings", "設定", Route::Settings)),
            );
        div()
            .id("first-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .items_center()
            .px_6()
            // 上下の余白を auto にして中央へ。低いウィンドウでは上から読める。
            .child(div().my_auto().py_6().flex_none().max_w_full().child(body))
    }
    pub(super) fn guide(&self, n: &Navigation, p: &Colors, pc: bool, cx: &Context<Self>) -> Div {
        let root = div().flex().flex_col().gap_3().child(p.caption(if pc {
            "ペアリングの準備　2 / 3"
        } else {
            "ペアリングの準備　1 / 3"
        }));
        if !pc {
            return root
                .child(bridge(p))
                .child(
                    group("01　この端末", p)
                        .child("Tailscale にログインし、VPN の接続を許可してください。")
                        .child(link(
                            "tailscale",
                            "Tailscale をダウンロード ↗",
                            "https://tailscale.com/download",
                        )),
                )
                .child(
                    group("02　Pi を動かす PC", p)
                        .child("PC にも Tailscale を入れ、同じアカウントでログインします。")
                        .child(p.caption("Tailscale の端末一覧に PC が表示されれば準備完了です。")),
                )
                .child(self.nav_button(
                    n,
                    "guide-next",
                    "次へ：PC に PiMate を入れる　→",
                    Route::SetupPc,
                    cx,
                ));
        }
        let command = |id: &'static str, text: &'static str| {
            line()
                .justify_between()
                .p_2()
                .rounded(px(theme::R_CONTROL))
                .bg(p.raised)
                .child(div().mono().child(text))
                .child(
                    Button::new(id)
                        .small()
                        .ghost()
                        .label("コピー")
                        .tooltip(format!("{text} をコピー"))
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.into()))
                        }),
                )
        };
        root.child(group("01　PC のターミナルで実行",p).child("Rust 版の公開前は開発版パッケージを使ってください。公開後は次のコマンドで導入できます。").child(command("install-cmd","pi install npm:@phni3j9a/pimate")).child(command("pi-cmd","pi")))
            .child(group("02　Pi の入力欄で実行",p).child(command("setup-cmd","/pimate setup")).child(p.caption("表示されたペアリングリンクをコピーします。2台目や再登録には /pimate pair を使います。")))
            .child(Button::new("guide-paste").primary().label("リンクを貼り付ける").disabled(self.pairing).on_click(cx.listener(|this,_,_,cx|this.paste(cx))))
    }
    pub(super) fn first_step(
        &self,
        n: &Navigation,
        p: &Colors,
        id: &str,
        cx: &Context<Self>,
    ) -> Div {
        let host = self.hosts.iter().find(|h| h.id == id);
        let rows = self.machines.get(id).map(|m| &m.rows);
        let phase = if host.is_some_and(|h| h.needs_pairing)
            || self.state.registration.connection_errors.contains_key(id)
        {
            FirstStep::Offline
        } else {
            rows.map(Rows::first_step).unwrap_or(FirstStep::Loading)
        };
        let mut v = div().flex().flex_col().gap_3();
        match phase {
            FirstStep::Loading => return v.child("PC の Pi を確認しています…"),
            FirstStep::Offline => {
                return v.child("PC に接続していません。Tailscale と Host を確認してください。");
            }
            _ => {}
        }
        v = v
            .child(connected_mark(p, 40.))
            .child(div().mt(px(6.)).f(22., 30.).w6().child(format!(
                "{} とつながりました",
                host.map(|h| self.host_label(h)).unwrap_or_default()
            )))
            .child(
                div()
                    .f14()
                    .text_color(p.ink2)
                    .child("開く Pi を選ぶか、新しい Pi を起動します。"),
            );
        if phase == FirstStep::Empty {
            v = v.child(
                group("まだ起動中の Pi はありません", p)
                    .child("この端末から PC のフォルダを選んで、新しい Pi を起動できます。")
                    .child(div().p_3().bg(p.raised).mono().child("$ pi"))
                    .child(p.caption("PC のターミナルで起動した Pi も、ここに表示されます。")),
            );
        } else if let Some(rows) = rows {
            let mut list = p.group();
            for (index, (i, v)) in rows.group("instance").iter().enumerate() {
                let id = id.to_string();
                let i = i.clone();
                let nav = n.clone();
                list = list.when(index > 0, |d| d.child(p.separator())).child(
                    Button::new(SharedString::from(format!("first-{i}")))
                        .row()
                        .min_h(px(54.))
                        .px(px(14.))
                        .gap(px(8.))
                        .child(p.pixel(if v["failureText"].is_string() {
                            State::Fail
                        } else if v["section"] == "waiting" {
                            State::Wait
                        } else if v["working"] == true {
                            State::Run
                        } else {
                            State::Idle
                        }))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(div().w5().truncate().child(pi_title(v, &i).to_owned()))
                                .child(
                                    p.caption(tilde(v["cwd"].as_str().unwrap_or("")))
                                        .mono()
                                        .truncate(),
                                ),
                        )
                        .when(v["working"] == true, |row| row.child(p.caption("作業中")))
                        .when(v["section"] == "waiting", |row| {
                            row.child(p.caption(if v["failureText"].is_string() {
                                "失敗"
                            } else {
                                "入力待ち"
                            }))
                        })
                        .child(icon("chevRight", 14., p.ink4))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.navigate(&nav, Route::Home, cx) {
                                this.select(id.clone(), i.clone(), cx);
                            }
                        })),
                );
            }
            v = v
                .child(div().label(p).mt(px(8.)).child("起動中の Pi"))
                .child(list);
        }
        v.child(
            line()
                .child(
                    self.nav_button(
                        n,
                        "first-new",
                        "新しい Pi を起動",
                        Route::New(id.to_string()),
                        cx,
                    )
                    .primary()
                    .lead("plus"),
                )
                .child(p.caption("PC のターミナルで起動した Pi も、左の一覧に出ます。")),
        )
    }
}
