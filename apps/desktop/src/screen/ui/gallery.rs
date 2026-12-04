//! 部品の見本（`pimate-desktop --gallery`）。docs/design/desktop の `Components`・`Tokens` と
//! 見比べるための 1 枚で、アプリの画面からは開かない。
use super::*;
use gpui_component::scroll::ScrollableElement as _;

pub(crate) struct Gallery {
    phase: u8,
    segment: usize,
    switch: bool,
    input: Entity<InputState>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    _tick: Task<()>,
}
impl Gallery {
    pub(crate) fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(w, |_, _, cx| cx.notify())
            .detach();
        let tick = cx.spawn(async |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(250))
                    .await;
                if this
                    .update(cx, |this, cx| {
                        this.phase = (this.phase + 1) % 4;
                        cx.notify()
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        Self {
            phase: 0,
            segment: 0,
            switch: true,
            input: cx.new(|cx| InputState::new(w, cx).placeholder("名前・フォルダで検索")),
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
            _tick: tick,
        }
    }
}
fn section(p: &Colors, title: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(div().label(p).child(title))
}
fn states(p: &Colors, label: &'static str, part: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(6.))
        .child(part)
        .child(div().f11().text_color(p.ink3).child(label))
}
impl Render for Gallery {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // PIMATE_GALLERY=dark|light で固定、なければ OS の明暗。
        let dark = match std::env::var("PIMATE_GALLERY").as_deref() {
            Ok("dark") => true,
            Ok("light") => false,
            _ => matches!(
                w.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        };
        if gpui_component::Theme::global(cx).mode.is_dark() != dark {
            gpui_component::Theme::change(
                if dark {
                    gpui_component::ThemeMode::Dark
                } else {
                    gpui_component::ThemeMode::Light
                },
                Some(w),
                cx,
            );
        }
        let p = Colors {
            phase: self.phase,
            // 見本ではフォーカスの枠を常に見せる（Tab で動かして確かめる）。
            keyboard_focus: true,
            ..Colors::new(dark)
        };
        cx.set_global(p);
        sync_component_theme(&p, cx);
        // Tab で部品を巡れるよう、何もフォーカスしていなければ根に置く。
        if w.focused(cx).is_none() {
            w.focus(&self.focus);
        }
        let row = || div().flex().flex_wrap().items_center().gap(px(8.));
        let sub = |path: &'static str, extra: Option<&'static str>| {
            div()
                .flex()
                .child(div().mono().f(11., 16.).child(path))
                .children(extra.map(|e| {
                    div()
                        .flex()
                        .child(div().text_color(p.ink4).child("\u{a0}·\u{a0}"))
                        .child(e)
                }))
        };
        let menu_keys = |keys: Div| div().flex_none().pl(px(20.)).child(keys);
        let buttons = section(&p, "ボタン（32 / 28）")
            .child(
                row()
                    .child(Button::new("g-primary").primary().label("主操作"))
                    .child(Button::new("g-standard").label("標準"))
                    .child(Button::new("g-quiet").quiet().label("控えめ"))
                    .child(Button::new("g-danger").danger().label("終了する"))
                    .child(Button::new("g-off").label("無効").disabled(true))
                    .child(Button::new("g-on").label("選択").selected(true)),
            )
            .child(
                row()
                    .child(
                        Button::new("g-answer")
                            .primary()
                            .small()
                            .label("回答する")
                            .child(
                                div()
                                    .min_w(px(18.))
                                    .h(px(18.))
                                    .px(px(5.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(R_CHIP))
                                    .bg(p.on_accent.opacity(0.18))
                                    .f(11., 11.)
                                    .child("↩"),
                            ),
                    )
                    .child(Button::new("g-update").small().label("更新…"))
                    .child(
                        Button::new("g-primary-off")
                            .primary()
                            .label("無効")
                            .disabled(true),
                    ),
            );
        let icons = section(&p, "アイコン・統計のボタン（28）").child(
            div()
                .flex()
                .gap(px(22.))
                .child(states(
                    &p,
                    "標準",
                    Button::icon("g-ib", "more").tooltip("メニュー"),
                ))
                .child(states(
                    &p,
                    "開いている",
                    Button::icon("g-ib-on", "more").selected(true),
                ))
                .child(states(
                    &p,
                    "統計つき",
                    Button::new("g-gb").ghost().lead("diff").label("3").child(
                        div()
                            .flex()
                            .gap(px(4.))
                            .mono()
                            .f(11., 18.)
                            .child(div().text_color(p.add_ink).child("+26"))
                            .child(div().text_color(p.del_ink).child("−2")),
                    ),
                ))
                .child(states(
                    &p,
                    "右ペインに表示中",
                    Button::new("g-gb-on")
                        .ghost()
                        .accent()
                        .selected(true)
                        .lead("agents")
                        .label("2"),
                ))
                .child(states(
                    &p,
                    "無効",
                    Button::icon("g-ib-off", "pr").disabled(true),
                )),
        );
        let links = section(&p, "文字のボタン").child(
            div()
                .flex()
                .gap(px(22.))
                .child(Button::new("g-link").link().label("差分を開く"))
                .child(
                    Button::new("g-link-ext")
                        .link()
                        .label("GitHub で開く")
                        .child(icon("external", 13., p.accent_ink)),
                )
                .child(Button::new("g-link-muted").link().muted().label("再確認"))
                .child(
                    Button::new("g-link-danger")
                        .link()
                        .danger()
                        .label("取り消し…"),
                ),
        );
        let keys = section(&p, "キー").child(
            div()
                .flex()
                .gap(px(12.))
                .child(p.kbd(["⌘", "K"]))
                .child(p.kbd(["⌘", "⇧", "D"]))
                .child(p.kbd(["↩"]))
                .child(p.kbd(["⇧", "↩"]))
                .child(p.kbd(["esc"]))
                .child(p.kbd(["⇥"]))
                .child(p.kbd(["Ctrl", "K"])),
        );
        let chips = section(&p, "チップ・タグ・件数")
            .child(
                row()
                    .child(p.chip(State::Run, "作業中", Some("1:04".into())))
                    .child(p.chip(State::Wait, "入力待ち", None))
                    .child(p.chip(State::Fail, "失敗", None))
                    .child(p.chip(State::Idle, "待機", None)),
            )
            .child(
                row()
                    .child(p.tag("reviewer"))
                    .child(p.tag("fix/refresh-race"))
                    .child(p.count(3, false))
                    .child(p.count(2, true)),
            );
        let entity = cx.entity();
        let input = section(&p, "入力")
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .child(div().flex_1().child(Field::new(&self.input).lead("search")))
                    .child(p.field(true).flex_1().mono().f(12.5, 20.).child("~/work/w")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(20.))
                    .child(p.segment(
                        "g-seg",
                        ["このターン", "セッション全体"],
                        self.segment,
                        {
                            let entity = entity.clone();
                            move |i, _, cx| {
                                entity.update(cx, |g, cx| {
                                    g.segment = i;
                                    cx.notify()
                                })
                            }
                        },
                    ))
                    .child(
                        Button::new("g-switch")
                            .bare()
                            .rounded(px(9.))
                            .child(p.switch(self.switch))
                            .on_click(cx.listener(|g, _, _, cx| {
                                g.switch = !g.switch;
                                cx.notify()
                            })),
                    )
                    .child(p.switch(false))
                    .child(p.radio(true))
                    .child(p.radio(false)),
            );
        let rows = section(&p, "サイドバーの行").child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .p(px(8.))
                .bg(p.base)
                .rounded(px(R_CARD))
                .border_1()
                .border_color(p.line)
                .child(p.pi_row(
                    "g-pi-1",
                    State::Idle,
                    "API クライアントのリファクタ",
                    "12分",
                    sub("~/work/api", None),
                ))
                .child(p.pi_row(
                    "g-pi-2",
                    State::Idle,
                    "README の整理",
                    "1時間",
                    sub("~/code/website", Some("スマホで起動")),
                ))
                .child(
                    p.pi_row(
                        "g-pi-3",
                        State::Run,
                        "--shout フラグを追加",
                        "1:04",
                        sub("~/code/demo", None),
                    )
                    .selected(true),
                )
                .child(p.pi_row(
                    "g-pi-4",
                    State::Run,
                    "認証まわりのレビュー",
                    "5分",
                    sub("~/work/api", Some("子 2 実行中")),
                ))
                .child(
                    p.pi_row(
                        "g-pi-5",
                        State::Wait,
                        "ログイン画面の改修",
                        "今",
                        div()
                            .text_color(p.wait_ink)
                            .child("質問 · メールリンクの実装方式は？"),
                    ),
                )
                .child(
                    p.pi_row(
                        "g-pi-6",
                        State::Fail,
                        "依存パッケージの更新",
                        "3時間",
                        div()
                            .text_color(p.fail_ink)
                            .child("失敗 · npm ci が終了コード 1"),
                    ),
                ),
        );
        let menu = section(&p, "メニューの行（30）").child(
            p.popover()
                .child(
                    Button::new("g-mi-1")
                        .menu()
                        .lead("history")
                        .label("過去のセッションを開く…")
                        .child(
                            div()
                                .flex_none()
                                .pl(px(20.))
                                .mono()
                                .f(11.5, 20.)
                                .text_color(p.ink3)
                                .child("/resume"),
                        ),
                )
                .child(
                    Button::new("g-mi-2")
                        .menu()
                        .lead("diff")
                        .label("変更を開く")
                        .child(menu_keys(p.kbd(["⌘", "⇧", "D"]))),
                )
                .child(
                    Button::new("g-mi-3")
                        .menu()
                        .lead("check")
                        .label("選択中の項目")
                        .selected(true),
                )
                .child(p.separator())
                .child(
                    Button::new("g-mi-4")
                        .menu()
                        .danger()
                        .lead("power")
                        .label("この Pi を終了…"),
                ),
        );
        let marks = section(&p, "状態の印・メーター")
            .child(
                div().flex().items_center().gap(px(14.)).children(
                    [
                        (State::Run, "作業中"),
                        (State::Wait, "入力待ち"),
                        (State::Fail, "失敗"),
                        (State::Done, "完了"),
                        (State::Idle, "待機"),
                        (State::Off, "オフライン"),
                    ]
                    .map(|(state, name)| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(p.pixel(state))
                            .child(div().f12().child(name))
                    }),
                ),
            )
            .children([41., 84., 100.].map(|percent| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(p.meter_with(percent, 24, 6., 8.))
                    .child(div().mono().f(11.5, 16.).child(format!("{percent:.0}%")))
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(p.usage_glyph(&[Some(41.), Some(12.), Some(100.)]))
                    .child(p.meter(41.))
                    .child(mark(&p, 20.))
                    .child(p.caption("入力欄の印・既定のメーター・マーク")),
            );
        let shadows = section(&p, "影（浮く面だけ）").child(
            div()
                .flex()
                .gap(px(16.))
                .p(px(18.))
                .rounded(px(R_CARD))
                .bg(p.base)
                .children(
                    [
                        ("パネル", p.shadow_panel()),
                        ("入力欄", p.shadow_card()),
                        ("メニュー", p.shadow_pop()),
                        ("ダイアログ", p.shadow_dialog()),
                    ]
                    .map(|(name, shadow)| {
                        div()
                            .flex_1()
                            .h(px(56.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(R_CARD))
                            .bg(p.panel)
                            .shadow(shadow)
                            .f12()
                            .child(name)
                    }),
                ),
        );
        let weights = section(&p, "文字（Inter・JetBrains Mono・日本語は OS のフォント）")
            .child(
                div()
                    .f20()
                    .w6()
                    .child("ページの見出し 20 / 28 · 600 直認誤画骨"),
            )
            .child(
                div()
                    .f14()
                    .w6()
                    .child("パネルのタイトル 14 / 20 · 600 直認誤画骨"),
            )
            .child(
                div()
                    .prose()
                    .child("本文 — Pi の回答と自分の発言 14 / 24 · 400 直認誤画骨"),
            )
            .child(
                div()
                    .f13()
                    .w5()
                    .child("UI — 一覧・ボタン・メニュー 13 / 20 · 500 直認誤画骨"),
            )
            .child(div().f13().w7().child("太字 13 / 20 · 700 直認誤画骨"))
            .child(
                div()
                    .f12()
                    .text_color(p.ink2)
                    .child("補足 — 説明・ターンの要約 12 / 18"),
            )
            .child(
                div()
                    .label(&p)
                    .child("ラベル — グループ名・欄の名前 11 / 16 · 600"),
            )
            .child(
                div()
                    .mono()
                    .f12()
                    .child("~/code/demo · npm test · +6 −2 != => 日本語"),
            );
        let dialog = section(&p, "ダイアログの外枠").child(
            p.dialog()
                .w(px(360.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .p(px(16.))
                        .child(p.dialog_title("この Pi を終了しますか？"))
                        .child(
                            div()
                                .f13()
                                .text_color(p.ink2)
                                .child("処理が止まります。保存済みの履歴は一覧から開き直せます。"),
                        ),
                )
                .child(
                    p.dialog_foot()
                        .child(Button::new("g-dlg-cancel").label("キャンセル"))
                        .child(Button::new("g-dlg-ok").danger().label("終了する")),
                ),
        );
        let col = || div().flex().flex_col().gap(px(28.)).min_w_0();
        let title = row()
            .gap(px(12.))
            .child(mark(&p, 26.))
            .child(div().f(22., 30.).w7().child("PiMate デスクトップ"))
            .child(div().f14().text_color(p.ink3).child(if dark {
                "部品と状態 — ダーク"
            } else {
                "部品と状態 — ライト"
            }));
        let page = div()
            .flex()
            .gap(px(56.))
            .mt(px(30.))
            .child(
                col()
                    .flex_1()
                    .child(buttons)
                    .child(icons)
                    .child(links)
                    .child(keys)
                    .child(chips)
                    .child(input),
            )
            .child(col().w(px(320.)).flex_none().child(rows).child(menu))
            .child(
                col()
                    .flex_1()
                    .child(marks)
                    .child(shadows)
                    .child(weights)
                    .child(dialog),
            );
        div()
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .font(ui_font())
            .f13()
            .bg(p.panel)
            .text_color(p.ink)
            .child(
                div()
                    .id("gallery")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(div().px(px(56.)).py(px(44.)).child(title).child(page)),
            )
            .vertical_scrollbar(&self.scroll)
    }
}
