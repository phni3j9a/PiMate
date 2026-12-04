//! 共通部品。見本は docs/design/desktop の `Components`・`Tokens`、使い方は apps/desktop/UI.md。
//! 色・角丸・影・文字は `theme.rs` のトークンだけを使う。`cargo run -p pimate-desktop -- --gallery`
//! で、ここの部品を 1 枚に並べた見本が開く。
mod gallery;
mod icons;
use super::*;
pub(crate) use gallery::Gallery;
pub(crate) use icons::Assets;
pub(super) use icons::{icon, mark};
use std::rc::Rc;
use theme::*;

/// 修飾キーの表記。macOS は ⌘、ほかは Ctrl。
pub(super) const MOD: &str = if cfg!(target_os = "macos") {
    "⌘"
} else {
    "Ctrl"
};

/// 状態の印の種類。色だけでなく、必ず文字でも状態を示すこと。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)] // 完了・オフラインは段階2以降（サブエージェント・マシン）で使う。
pub(super) enum State {
    /// 作業中: 2×2 の升が時計回りに明るくなる。
    Run,
    /// 入力待ち: 黄の四角。
    Wait,
    /// 失敗: コーラルの四角。
    Fail,
    /// 完了・接続中: 青の四角。
    Done,
    /// 待機: 小さな無彩色の四角。
    Idle,
    /// オフライン: 枠だけ。
    Off,
}

#[derive(IntoElement)]
struct Spinner;

#[derive(Default)]
pub(super) struct SpinnerClock {
    tick: Option<Task<()>>,
    _activation: Option<Subscription>,
    caret: bool,
    pub(super) phase: u8,
}
impl RenderOnce for Spinner {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        w.use_state(cx, |w, cx| cx.new(|cx| SpinnerClock::new(false, w, cx)))
            .read(cx)
            .clone()
    }
}
impl Render for SpinnerClock {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phase = self.phase;
        let clock = cx.entity();
        if self.caret {
            let color = Colors::of(cx).accent;
            return canvas(
                |_, _, _| (),
                move |_, _, w, cx| {
                    let visible: Vec<_> = w
                        .marked_paint_bounds(OUTPUT_CARET)
                        .filter(|h| h.allows_animation(w))
                        .cloned()
                        .collect();
                    if w.is_window_active() && !visible.is_empty() {
                        clock.update(cx, |c, cx| c.schedule(500, cx));
                    }
                    if !w.is_window_active() || phase.is_multiple_of(2) {
                        for h in visible {
                            w.with_content_mask(Some(h.content_mask), |w| {
                                w.paint_quad(fill(h.bounds, color).corner_radii(px(1.)))
                            });
                        }
                    }
                },
            )
            .absolute()
            .inset_0()
            .into_any_element();
        }
        let color = Colors::of(cx).run;
        canvas(
            |bounds, w, _| w.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, w, cx| {
                if hitbox.allows_animation(w) {
                    // Inactive rows only need an occasional elapsed-time update.
                    let ms = if w.is_window_active() { 500 } else { 60_000 };
                    clock.update(cx, |clock, cx| clock.schedule(ms, cx));
                }
                let phase = if w.is_window_active() { phase } else { 0 };
                for (i, (x, y)) in [(0., 0.), (6., 0.), (6., 6.), (0., 6.)]
                    .into_iter()
                    .enumerate()
                {
                    let alpha = [1., 0.34, 0.56, 0.78][(4 + i - usize::from(phase)) % 4];
                    w.paint_quad(
                        fill(
                            Bounds::new(bounds.origin + point(px(x), px(y)), size(px(4.), px(4.))),
                            color.opacity(alpha),
                        )
                        .corner_radii(px(1.)),
                    );
                }
            },
        )
        .size(px(10.))
        .into_any_element()
    }
}
pub(super) const OUTPUT_CARET: &str = "tool-output-caret";
impl SpinnerClock {
    pub(super) fn new(caret: bool, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let activation = cx.observe_window_activation(w, |clock, _, cx| {
            clock.tick = None;
            clock.phase = 0;
            cx.notify();
        });
        Self {
            _activation: Some(activation),
            caret,
            ..Default::default()
        }
    }
    pub(super) fn schedule(&mut self, ms: u64, cx: &mut Context<Self>) {
        if self.tick.is_some() {
            return;
        }
        self.tick = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(ms))
                .await;
            let _ = this.update(cx, |clock, cx| {
                clock.tick = None;
                clock.phase = (clock.phase + 1) % 4;
                cx.notify();
            });
        }));
    }
}
// ── 印・メーター ────────────────────────────────────────
#[allow(dead_code)] // メーター・スイッチなどは段階2以降の画面で使う（見本は --gallery）。
impl Colors {
    pub(super) fn model_button(
        &self,
        id: &'static str,
        name: String,
        thinking: Option<&str>,
    ) -> Button {
        Button::new(id)
            .ghost()
            .tooltip(match thinking {
                Some(level) => format!("{name} · {level}"),
                None => name.clone(),
            })
            .max_w_full()
            .child(div().min_w_0().truncate().child(name))
            .children(thinking.map(|s| div().f12().text_color(self.ink3).child(s.to_owned())))
            .child(icon("chevDown", 12., self.ink3))
    }
    pub(super) fn composer(&self, focused: bool) -> Div {
        div()
            .flex()
            .flex_col()
            .rounded(px(R_COMPOSER))
            .bg(self.panel)
            .shadow(if focused {
                let mut edges = self.shadow_field_focus();
                edges.push(theme::edge(1., self.accent));
                edges
            } else {
                self.shadow_card()
            })
    }

    /// 状態の印。14px の枠の中央に四角を置く（丸は使わない）。
    pub(super) fn pixel(&self, state: State) -> Div {
        let frame = div()
            .size(px(14.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center();
        let square = |size: f32, radius: f32| div().size(px(size)).rounded(px(radius));
        match state {
            State::Run => frame.child(Spinner),
            State::Wait => frame.child(square(8., 2.).bg(self.wait)),
            State::Fail => frame.child(square(8., 2.).bg(self.fail)),
            State::Done => frame.child(square(8., 2.).bg(self.run)),
            State::Idle => frame.child(square(6., 1.5).bg(self.idle)),
            State::Off => frame.child(square(8., 2.).border(px(1.5)).border_color(self.ink4)),
        }
    }
    /// 升目のメーター（20 升）。80% から黄、100% でコーラル。数値は横に文字でも書くこと。
    pub(super) fn meter(&self, percent: f32) -> Div {
        self.meter_with(percent, 20, 5., 10.)
    }
    /// 升の数と大きさを指定するメーター。
    pub(super) fn meter_with(&self, percent: f32, cells: usize, w: f32, h: f32) -> Div {
        let on = lit(percent, cells);
        let fill = self.level(percent, self.accent);
        div()
            .flex()
            .flex_none()
            .gap(px(2.))
            .children((0..cells).map(|i| {
                div().w(px(w)).h(px(h)).rounded(px(1.)).bg(if i < on {
                    fill
                } else {
                    self.line_strong.opacity(if self.dark { 0.7 } else { 0.6 })
                })
            }))
    }
    /// 入力欄に置く使用状況の印: 縦 4 升 × 本数（コンテキスト・Claude・Codex）。未確認は空。
    pub(super) fn usage_glyph(&self, percents: &[Option<f32>]) -> Div {
        div()
            .flex()
            .flex_none()
            .gap(px(2.))
            .children(percents.iter().map(|percent| {
                let percent = percent.unwrap_or(0.);
                let on = lit(percent, 4);
                let fill = self.level(percent, self.ink2);
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .children((0..4).rev().map(|i| {
                        div().size(px(3.)).rounded(px(0.5)).bg(if i < on {
                            fill
                        } else {
                            self.line_strong
                        })
                    }))
            }))
    }
    fn level(&self, percent: f32, normal: Hsla) -> Hsla {
        if percent >= 100. {
            self.fail
        } else if percent >= 80. {
            self.wait
        } else {
            normal
        }
    }

    // ── 小さな部品 ──────────────────────────────────────
    /// キーの表示（パネルの上）。`p.kbd([MOD, "K"])`。
    pub(super) fn kbd<'a>(&self, keys: impl IntoIterator<Item = &'a str>) -> Div {
        self.kbd_on(keys, self.sunken)
    }
    /// キーの表示（サイドバーなどベース面の上）。
    pub(super) fn kbd_base<'a>(&self, keys: impl IntoIterator<Item = &'a str>) -> Div {
        self.kbd_on(keys, self.hover_base)
    }
    fn kbd_on<'a>(&self, keys: impl IntoIterator<Item = &'a str>, bg: Hsla) -> Div {
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.))
            .children(keys.into_iter().map(|key| {
                div()
                    .min_w(px(18.))
                    .h(px(18.))
                    .px(px(5.))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(px(R_CHIP))
                    .bg(bg)
                    .text_color(self.ink3)
                    .f(11., 11.)
                    .w5()
                    .child(key.to_owned())
            }))
    }
    /// 状態のチップ（印＋文字。塗りは薄く）。`time` は経過時間など（等幅）。
    pub(super) fn chip(
        &self,
        state: State,
        label: impl Into<SharedString>,
        time: Option<SharedString>,
    ) -> Div {
        let (bg, fg) = match state {
            State::Run => (self.accent_soft, self.accent_ink),
            State::Wait => (self.wait_soft, self.wait_ink),
            State::Fail => (self.fail_soft, self.fail_ink),
            _ => (self.sunken, self.ink2),
        };
        div()
            .h(px(22.))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(5.))
            .pl(px(5.))
            .pr(px(7.))
            .rounded(px(R_CHIP + 1.))
            .bg(bg)
            .text_color(fg)
            .f(11.5, 16.)
            .w5()
            .whitespace_nowrap()
            .child(self.pixel(state))
            .child(label.into())
            .children(time.map(|t| {
                div()
                    .mono()
                    .f(11., 16.)
                    .text_color(fg.opacity(0.86))
                    .child(t)
            }))
    }
    /// 等幅のタグ（役割名・ブランチ名）。
    pub(super) fn tag(&self, text: impl Into<SharedString>) -> Div {
        div()
            .h(px(18.))
            .px(px(5.))
            .flex()
            .flex_none()
            .items_center()
            .rounded(px(R_CHIP))
            .bg(self.sunken)
            .text_color(self.ink2)
            .mono()
            .f(11., 11.)
            .whitespace_nowrap()
            .child(text.into())
    }
    /// 件数の小さなバッジ。`wait` は要対応（黄）。
    pub(super) fn count(&self, n: usize, wait: bool) -> Div {
        div()
            .min_w(px(18.))
            .h(px(18.))
            .px(px(5.))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(9.))
            .f(11., 11.)
            .w6()
            .map(|d| {
                if wait {
                    d.bg(self.wait_soft)
                        .text_color(self.wait_ink)
                        .border_1()
                        .border_color(self.wait_line)
                        .px(px(4.))
                } else {
                    d.bg(self.sunken).text_color(self.ink2)
                }
            })
            .child(n.to_string())
    }
    /// 補足の文字（12px・弱い色）。
    pub(super) fn caption(&self, text: impl Into<SharedString>) -> Div {
        div().f12().text_color(self.ink3).child(text.into())
    }
    /// 横に並ぶものの間の縦線。
    pub(super) fn vr(&self) -> Div {
        div()
            .w(px(1.))
            .h(px(16.))
            .mx(px(4.))
            .flex_none()
            .bg(self.line)
    }
    /// スイッチの見た目（32×18）。押す面とフォーカスは包む側（`Button::new(id).bare()`）が持つ。
    pub(super) fn switch(&self, on: bool) -> Div {
        div()
            .w(px(32.))
            .h(px(18.))
            .p(px(2.))
            .flex()
            .flex_none()
            .items_center()
            .rounded(px(9.))
            .bg(if on { self.accent } else { self.line_strong })
            .when(on, |d| d.justify_end())
            .child(
                div()
                    .size(px(14.))
                    .rounded(px(7.))
                    .bg(if on {
                        self.on_accent
                    } else if self.dark {
                        self.ink
                    } else {
                        self.panel
                    })
                    .shadow(vec![BoxShadow {
                        color: gpui::black().opacity(0.2),
                        offset: point(px(0.), px(1.)),
                        blur_radius: px(1.),
                        spread_radius: px(0.),
                    }]),
            )
    }
    /// ラジオの見た目（16px）。
    pub(super) fn radio(&self, on: bool) -> Div {
        div().size(px(16.)).flex_none().rounded(px(8.)).map(|d| {
            if on {
                d.border(px(5.)).border_color(self.accent)
            } else {
                d.border(px(1.5)).border_color(self.ink4)
            }
        })
    }
    /// セグメント（どれか 1 つを選ぶ）。押された番号が `pick` に来る。
    pub(super) fn segment(
        &self,
        id: &'static str,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        on: usize,
        pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Div {
        let pick = Rc::new(pick);
        div()
            .flex()
            .flex_none()
            .p(px(2.))
            .gap(px(2.))
            .rounded(px(R_CONTROL + 1.))
            .bg(self.sunken)
            .children(items.into_iter().enumerate().map(|(i, label)| {
                let pick = pick.clone();
                Button::new((id, i))
                    .kind(Kind::Segment)
                    .selected(i == on)
                    .label(label)
                    .on_click(move |_, w, cx| pick(i, w, cx))
            }))
    }

    // ── 面 ──────────────────────────────────────────────
    /// パネル（会話・右ペイン・ページ）。ベースの上に載る角丸 10 の面。
    pub(super) fn panel(&self) -> Div {
        div()
            .relative()
            .flex()
            .flex_col()
            .min_w_0()
            .bg(self.panel)
            .rounded(px(R_PANEL))
            .shadow(self.shadow_panel())
            .overflow_hidden()
    }
    /// パネルのヘッダー（48px、下に 1px の線）。ウィンドウを動かす持ち手にするには `window_drag` で包む。
    pub(super) fn header(&self) -> Div {
        div()
            .h(px(HEADER))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(16.))
            .pr(px(8.))
            .border_b_1()
            .border_color(self.line)
    }
    /// パネルのタイトル（14px・600）。
    pub(super) fn title(&self, text: impl Into<SharedString>) -> Div {
        div()
            .f14()
            .w6()
            .text_color(self.ink)
            .truncate()
            .child(text.into())
    }
    /// パネル上のカード（コード・出力・質問）。持ち上げた面に 1px の縁。
    pub(super) fn card(&self) -> Div {
        div()
            .bg(self.raised)
            .rounded(px(R_CARD))
            .border_1()
            .border_color(self.line)
    }
    /// 設定などの枠（パネルと同じ面に 1px の縁）。中に行を並べる。
    pub(super) fn group(&self) -> Div {
        div()
            .flex()
            .flex_col()
            .bg(self.panel)
            .rounded(px(R_CARD))
            .border_1()
            .border_color(self.line)
    }
    /// 入力欄の枠（32px）。`focused` で縁がアクセントになり、外に淡い枠が出る。
    /// gpui-component の `Input` を入れるなら `Field` を使う。
    pub(super) fn field(&self, focused: bool) -> Div {
        div()
            .h(px(32.))
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(9.))
            .rounded(px(R_CONTROL))
            .bg(self.panel)
            .border_1()
            .border_color(self.line_strong)
            .text_color(self.ink)
            .f13()
            .when(focused, |d| {
                d.border_color(self.accent)
                    .shadow(self.shadow_field_focus())
            })
    }
    /// メニュー・ポップオーバーの外枠。中に `Button::new(id).menu()` と `separator()` を並べる。
    /// 置く場所（`anchored()` など）は呼ぶ側で決める。
    pub(super) fn popover(&self) -> Div {
        div()
            .occlude()
            .flex()
            .flex_col()
            .p(px(5.))
            .bg(self.panel)
            .rounded(px(R_CARD))
            .shadow(self.shadow_pop())
            .text_color(self.ink)
    }
    /// メニューの区切り線。
    pub(super) fn separator(&self) -> Div {
        div()
            .h(px(1.))
            .flex_none()
            .mx(px(3.))
            .my(px(5.))
            .bg(self.line)
    }
    /// メニューの中の小見出し。
    pub(super) fn pop_label(&self, text: impl Into<SharedString>) -> Div {
        div()
            .pt(px(6.))
            .px(px(8.))
            .pb(px(3.))
            .label(self)
            .child(text.into())
    }
    /// ダイアログの外枠（角丸 12・強い影）。幅と中身は呼ぶ側。`scrim()` の中に置く。
    pub(super) fn dialog(&self) -> Div {
        div()
            .occlude()
            .flex()
            .flex_col()
            .max_w_full()
            .bg(self.panel)
            .rounded(px(R_DIALOG))
            .shadow(self.shadow_dialog())
            .overflow_hidden()
            .text_color(self.ink)
    }
    /// ダイアログの見出し（15px・600）。
    pub(super) fn dialog_title(&self, text: impl Into<SharedString>) -> Div {
        div().f15().w6().text_color(self.ink).child(text.into())
    }
    /// ダイアログの下端（52px、ボタンを右に寄せて並べる）。
    pub(super) fn dialog_foot(&self) -> Div {
        div()
            .h(px(52.))
            .flex_none()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(8.))
            .pl(px(16.))
            .pr(px(14.))
            .bg(self.raised)
            // 親の角丸は子の面を切り取らないので、下の角は自分で丸める。
            .rounded_b(px(R_DIALOG))
            .border_t_1()
            .border_color(self.line)
    }
    /// 浮く面の背景を暗くする覆い。ウィンドウ全体を覆い、下の操作を止める。
    pub(super) fn scrim(&self) -> Div {
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .flex()
            .bg(self.scrim)
    }
    /// キーボードで動かしている間だけ、フォーカスした要素の外にアクセント 2px の枠を出す。
    /// `own` はその要素がふだん持っている影（なければ空）。
    pub(super) fn focus_ring<E: InteractiveElement>(&self, el: E, own: Vec<BoxShadow>) -> E {
        if !self.keyboard_focus {
            return el;
        }
        self.focus_ring_always(el, own)
    }
    /// マウスで開いたときもフォーカスの枠を出す（確認ダイアログのボタン。Enter で押されるものを見せる）。
    pub(super) fn focus_ring_always<E: InteractiveElement>(&self, el: E, own: Vec<BoxShadow>) -> E {
        let mut ring = own;
        ring.extend(self.shadow_focus());
        el.focus(move |s| s.shadow(ring))
    }
    /// ペイン（サイドバー・パネル）にフォーカスがあるときの枠。F6 で移ったことが分かるようにする。
    pub(super) fn pane_ring<E: InteractiveElement>(&self, el: E, own: Vec<BoxShadow>) -> E {
        if !self.keyboard_focus {
            return el;
        }
        let mut ring = own;
        ring.push(edge(2., self.accent));
        el.focus(move |s| s.shadow(ring))
    }
}
impl Colors {
    /// サイドバーの Pi の行（2 行: 名前と時間／補足）。選択は白い札、ホバーは一段濃い面。
    /// `sub` は補足の中身（等幅のパス、「質問 · …」など）。色を付けなければ弱い文字になる。
    pub(super) fn pi_row(
        &self,
        id: impl Into<ElementId>,
        state: State,
        name: impl Into<SharedString>,
        time: impl Into<SharedString>,
        sub: impl IntoElement,
    ) -> Button {
        let strong = matches!(state, State::Wait | State::Fail);
        Button::new(id)
            .row()
            .on_base()
            .items_start()
            .gap(px(8.))
            .min_h(px(48.))
            .pt(px(7.))
            .px(px(9.))
            .pb(px(8.))
            .child(div().mt(px(2.)).flex_none().child(self.pixel(state)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .f(13., 18.)
                                    .font_weight(if strong {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(self.ink)
                                    .child(name.into()),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .f(11., 18.)
                                    .text_color(self.ink3)
                                    .child(time.into()),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(1.))
                            .truncate()
                            .f(11.5, 16.)
                            .text_color(self.ink3)
                            .child(sub),
                    ),
            )
    }
    /// サイドバーのグループの見出し（要対応・マシン）。右端に件数や ＋ を足せる。
    pub(super) fn group_head(&self, lead: impl IntoElement, name: impl IntoElement) -> Div {
        div()
            .h(px(28.))
            .mt(px(10.))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(7.))
            .px(px(9.))
            .label(self)
            .child(lead)
            .child(div().flex_1().min_w_0().truncate().child(name))
    }
}
fn lit(percent: f32, cells: usize) -> usize {
    let on = (percent.clamp(0., 100.) / 100. * cells as f32).round() as usize;
    on.max(usize::from(percent > 0.))
}

// ── ボタン ──────────────────────────────────────────────
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Outline,
    Primary,
    Quiet,
    Ghost,
    Icon,
    Link,
    Nav,
    Row,
    Menu,
    Segment,
    Bare,
}
/// 押せるもの全部。種類は作ったあとのメソッドで選ぶ（既定は枠つきの標準ボタン 32px）。
///
/// ```ignore
/// Button::new("save").primary().label("起動")           // 塗りの主ボタン。1 つの面に 1 つ
/// Button::new("cancel").label("キャンセル")              // 標準（枠つき）
/// Button::new("skip").quiet().label("あとで")            // 控えめ（枠なし）
/// Button::new("quit").danger().label("終了する")         // 終了・削除・停止（コーラルの枠）
/// Button::new("diff").ghost().lead("diff").label("3")    // 文字つきの控えめなボタン 28px
/// Button::icon("more", "more").tooltip("メニュー")       // アイコンだけ 28px。ツールチップ必須
/// Button::new("open").link().label("差分を開く")         // 文字だけ
/// Button::new("pi-1").row().selected(true)               // 一覧の行（中身は child で）
/// Button::new("resume").menu().lead("history").label("過去のセッションを開く…")
/// ```
/// どの種類も `.selected()` `.disabled()` `.tooltip()` `.on_click()` が使え、Tab で止まり、
/// Enter・Space で押せる。フォーカスの枠はキーボードで動かしたときだけ出る。
#[derive(IntoElement)]
pub(crate) struct Button {
    id: ElementId,
    base: Stateful<Div>,
    style: StyleRefinement,
    kind: Kind,
    small: bool,
    on_base: bool,
    accent: bool,
    danger: bool,
    muted: bool,
    lead: Option<&'static str>,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
    disabled: bool,
    selected: bool,
    tooltip: Option<SharedString>,
    on_click: Option<Click>,
    tab_stop: bool,
    show_focus: bool,
    focus: Option<FocusHandle>,
}
type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
#[allow(dead_code)] // 種類の一部は段階2以降の画面で使う（見本は --gallery）。
impl Button {
    pub(super) fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            base: div().id(id.clone()),
            id,
            style: StyleRefinement::default(),
            kind: Kind::Outline,
            small: false,
            on_base: false,
            accent: false,
            danger: false,
            muted: false,
            lead: None,
            label: None,
            children: Vec::new(),
            disabled: false,
            selected: false,
            tooltip: None,
            on_click: None,
            tab_stop: true,
            show_focus: false,
            focus: None,
        }
    }
    /// アイコンだけのボタン（28px）。意味が分かるよう `.tooltip()` を必ず付ける。
    pub(super) fn icon(id: impl Into<ElementId>, name: &'static str) -> Self {
        Self::new(id).kind(Kind::Icon).lead(name)
    }
    fn kind(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self
    }
    /// 塗りの主ボタン。1 つの面に 1 つだけ。
    pub(super) fn primary(self) -> Self {
        self.kind(Kind::Primary)
    }
    /// 枠なしの控えめなボタン（キャンセルなど）。
    pub(super) fn quiet(self) -> Self {
        self.kind(Kind::Quiet)
    }
    /// 文字つきの控えめなボタン（28px・12px）。ヘッダーの統計・ツールバー・タブ。
    pub(super) fn ghost(self) -> Self {
        self.kind(Kind::Ghost)
    }
    /// 文字だけのボタン（アクセントの文字）。
    pub(super) fn link(self) -> Self {
        self.kind(Kind::Link)
    }
    /// サイドバーの 1 行の操作（新しい Pi・検索・設定の項目）。`.selected()` で白い札。
    pub(super) fn nav(self) -> Self {
        self.kind(Kind::Nav).on_base()
    }
    /// 一覧の行。高さと中身は呼ぶ側で決める。`.selected()` で選択の面。
    pub(super) fn row(self) -> Self {
        self.kind(Kind::Row)
    }
    /// メニューの行（30px）。`popover()` の中に並べる。
    pub(super) fn menu(self) -> Self {
        self.kind(Kind::Menu)
    }
    /// 見た目を持たない押せる面（スイッチ・タイルなどを包む）。フォーカスの枠だけ付く。
    pub(super) fn bare(self) -> Self {
        self.kind(Kind::Bare)
    }
    /// 終了・削除・停止・取り消し。標準ボタンはコーラルの枠、文字・メニューはコーラルの文字。
    pub(super) fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
    /// 文字ボタンを弱い色に（再確認など）。
    pub(super) fn muted(mut self) -> Self {
        self.muted = true;
        self
    }
    /// 小さい標準ボタン（28px・12px）。アイコンだけのボタンでは 22px。
    pub(super) fn small(mut self) -> Self {
        self.small = true;
        self
    }
    /// ベース面（サイドバー）の上に置く。ホバーと選択の色がベース用になる。
    pub(super) fn on_base(mut self) -> Self {
        self.on_base = true;
        self
    }
    /// 選択をアクセントの淡い面で示す（右ペインに表示中の入口）。
    pub(super) fn accent(mut self) -> Self {
        self.accent = true;
        self
    }
    /// 先頭に置くアイコン（icons.mjs の名前）。色は文字に合わせる。
    pub(super) fn lead(mut self, name: &'static str) -> Self {
        self.lead = Some(name);
        self
    }
    pub(super) fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub(super) fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
    pub(super) fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub(super) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub(super) fn persistent_focus(mut self, f: FocusHandle) -> Self {
        self.focus = Some(f);
        self
    }
    /// false にすると Tab で止まらない（入力欄の横の送信など）。
    pub(super) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }
    /// キーボードで動かしていなくても、フォーカスの枠を出す。確認ダイアログのボタンに付ける
    /// （既定のフォーカス＝キャンセルが、Enter で押されるものだと分かるように）。
    pub(super) fn show_focus(mut self) -> Self {
        self.show_focus = true;
        self
    }
    pub(super) fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}
impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}
impl InteractiveElement for Button {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}
impl RenderOnce for Button {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Colors::of(cx);
        let focus = self.focus.unwrap_or_else(|| {
            w.use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone()
        });
        let (kind, on, off) = (self.kind, self.selected, self.disabled);
        let clear = gpui::transparent_black();
        let hover = p.hover(self.on_base);
        let press = p.press(self.on_base);
        // 文字・面・縁・ホバー・押下。
        let (mut fg, mut bg, mut line, mut over, mut down) = match kind {
            Kind::Outline if self.danger => {
                (p.fail_ink, clear, p.fail_line, p.fail_soft, p.fail_soft)
            }
            Kind::Outline => (p.ink, p.panel, p.line_strong, p.hover_panel, p.line),
            Kind::Primary => (p.on_accent, p.accent, clear, p.accent_hover, p.accent_hover),
            Kind::Link => (
                if self.danger {
                    p.fail_ink
                } else if self.muted {
                    p.ink3
                } else {
                    p.accent_ink
                },
                clear,
                clear,
                clear,
                clear,
            ),
            Kind::Icon | Kind::Segment => (p.ink3, clear, clear, hover, press),
            Kind::Quiet | Kind::Ghost | Kind::Nav => (p.ink2, clear, clear, hover, press),
            Kind::Row | Kind::Menu => (
                if self.danger { p.fail_ink } else { p.ink },
                clear,
                clear,
                hover,
                press,
            ),
            Kind::Bare => (p.ink, clear, clear, clear, clear),
        };
        let mut shadow = Vec::new();
        if on {
            match kind {
                Kind::Nav | Kind::Row if self.on_base => {
                    (fg, bg) = (p.ink, p.sel_base);
                    shadow = p.shadow_panel();
                }
                Kind::Row | Kind::Menu => bg = p.sel_panel,
                Kind::Segment => {
                    (fg, bg) = (p.ink, if p.dark { p.line_strong } else { p.panel });
                    if !p.dark {
                        shadow = p.shadow_panel();
                    }
                }
                Kind::Icon | Kind::Ghost if self.accent => (fg, bg) = (p.accent_ink, p.accent_soft),
                Kind::Icon | Kind::Ghost | Kind::Outline | Kind::Quiet | Kind::Nav => {
                    (fg, bg) = (p.ink, p.sunken)
                }
                Kind::Primary | Kind::Link | Kind::Bare => {}
            }
            (over, down) = (bg, bg);
        }
        if off {
            fg = p.ink4;
            if matches!(kind, Kind::Outline | Kind::Primary) {
                (bg, line) = (p.sunken, clear);
            }
            (over, down) = (bg, bg);
        }
        let lead_color = if kind == Kind::Menu && !self.danger && !off {
            p.ink3
        } else {
            fg
        };
        let group = SharedString::from(format!("button-{:?}", self.id));
        let lead = self.lead.map(|name| {
            let size = match kind {
                Kind::Icon if self.small => 13.,
                Kind::Icon => 16.,
                Kind::Link => 13.,
                _ => 15.,
            };
            icon(name, size, lead_color).when(kind == Kind::Icon && !on && !off, |i| {
                i.group_hover(group.clone(), |s| s.text_color(p.ink))
            })
        });
        let wide = matches!(kind, Kind::Nav | Kind::Row | Kind::Menu);
        let label = self.label.map(|text| {
            if wide {
                div().flex_1().min_w_0().truncate().child(text)
            } else {
                div().flex_none().whitespace_nowrap().child(text)
            }
        });
        let mut base = self
            .base
            .group(group)
            .when(!off, |d| {
                d.track_focus(&focus.tab_index(0).tab_stop(self.tab_stop))
            })
            .flex()
            .flex_none()
            .items_center()
            .cursor_default()
            .text_color(fg)
            .bg(bg);
        base = match kind {
            Kind::Outline | Kind::Primary | Kind::Quiet => base
                .h(px(if self.small { 28. } else { 32. }))
                .px(px(if self.small { 10. } else { 12. }))
                .gap(px(6.))
                .justify_center()
                .rounded(px(R_CONTROL))
                .map(|d| if self.small { d.f12() } else { d.f13() })
                .font_weight(if kind == Kind::Primary || on {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .when(kind == Kind::Outline, |d| {
                    // 縁の 1px は内側に取られるので、左右の余白から引く。
                    d.border_1()
                        .border_color(line)
                        .px(px(if self.small { 9. } else { 11. }))
                }),
            Kind::Ghost => base
                .h(px(28.))
                .px(px(8.))
                .gap(px(6.))
                .rounded(px(R_CONTROL))
                .f12()
                .font_weight(if on && !self.accent {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                }),
            Kind::Icon => base
                .size(px(if self.small { 22. } else { 28. }))
                .justify_center()
                .rounded(px(R_CONTROL)),
            Kind::Link => base.gap(px(5.)).rounded(px(R_CHIP)).f12().w5(),
            Kind::Nav => base
                .w_full()
                .h(px(32.))
                .px(px(9.))
                .gap(px(9.))
                .rounded(px(R_ROW))
                .f13()
                .w5(),
            Kind::Row => base.w_full().rounded(px(R_ROW)).f13(),
            Kind::Menu => base
                .w_full()
                .h(px(30.))
                .px(px(8.))
                .gap(px(9.))
                .rounded(px(R_CONTROL))
                .f13(),
            Kind::Segment => base
                .h(px(24.))
                .px(px(10.))
                .gap(px(5.))
                .justify_center()
                .rounded(px(R_CONTROL - 1.))
                .f12()
                .w5(),
            Kind::Bare => base.rounded(px(R_CONTROL)),
        };
        base.style().refine(&self.style);
        let clickable = !off && self.on_click.is_some();
        if self.show_focus {
            p.focus_ring_always(base, shadow.clone())
        } else {
            p.focus_ring(base, shadow.clone())
        }
        .when(!shadow.is_empty(), |d| d.shadow(shadow))
        .when(!off, |d| d.hover(|s| s.bg(over)).active(|s| s.bg(down)))
        .on_mouse_down(MouseButton::Left, move |_, w, cx| {
            if off {
                // 無効のボタンの下にあるものを押させない。
                cx.stop_propagation();
                return;
            }
            // 押してもフォーカスは移さない（入力欄の変換・選択を保つ）。
            w.prevent_default();
        })
        .when_some(self.on_click, |d, on_click| {
            d.on_click(move |e, w, cx| {
                if clickable {
                    on_click(e, w, cx)
                } else {
                    cx.stop_propagation()
                }
            })
        })
        .when_some(self.tooltip, |d, text| d.tooltip(tooltip(text)))
        .children(lead)
        .children(label)
        .children(self.children)
    }
}

/// 会話の列。幅 760px までを中央に置く（中の行が左右に持つ 16px の余白ぶんを足す）。
pub(super) fn column(child: impl IntoElement) -> Div {
    div().w_full().px(px(8.)).flex().justify_center().child(
        div()
            .w_full()
            .max_w(px(COLUMN + 32.))
            .min_w_0()
            .debug_selector(|| "chat-column".into())
            .child(child),
    )
}

// ── 入力欄 ──────────────────────────────────────────────
/// 1 行の入力欄。gpui-component の `Input`（IME・選択・コピー）を `field()` の枠に入れる。
/// `Field::new(&state).mono()` でパス・コマンド用の等幅になる。
#[derive(IntoElement)]
pub(super) struct Field {
    input: Entity<InputState>,
    disabled: bool,
    mono: bool,
    lead: Option<&'static str>,
}
#[allow(dead_code)] // 等幅・先頭アイコンは段階4・5の画面で使う。
impl Field {
    pub(super) fn new(input: &Entity<InputState>) -> Self {
        Self {
            input: input.clone(),
            disabled: false,
            mono: false,
            lead: None,
        }
    }
    pub(super) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub(super) fn mono(mut self) -> Self {
        self.mono = true;
        self
    }
    /// 先頭に置くアイコン（検索など）。
    pub(super) fn lead(mut self, name: &'static str) -> Self {
        self.lead = Some(name);
        self
    }
}
impl RenderOnce for Field {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Colors::of(cx);
        let focused = self.input.focus_handle(cx).is_focused(w);
        p.field(focused && !self.disabled)
            .when(self.disabled, |d| d.bg(p.sunken).text_color(p.ink4))
            .children(self.lead.map(|name| icon(name, 15., p.ink3)))
            .child(
                Input::new(&self.input)
                    .appearance(false)
                    .disabled(self.disabled)
                    .h(px(30.))
                    .px_0()
                    .py(px(5.))
                    .map(|i| {
                        if self.mono {
                            i.mono().f(12.5, 20.)
                        } else {
                            i.f13()
                        }
                    }),
            )
    }
}

// ── ツールチップ ────────────────────────────────────────
struct Tip(SharedString);
impl Render for Tip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Colors::of(cx);
        // 外側の余白はポインターとの間を空けるため（ツールチップはウィンドウの根に描かれる）。
        div().p(px(8.)).child(
            div()
                .font(ui_font())
                .f12()
                .px(px(8.))
                .py(px(4.))
                .max_w(px(360.))
                .rounded(px(R_CONTROL))
                .bg(p.panel)
                .text_color(p.ink)
                .shadow(p.shadow_pop())
                .child(self.0.clone()),
        )
    }
}
/// ツールチップ。`div().id(..).tooltip(ui::tooltip("状態"))`。`Button` は `.tooltip("…")` でよい。
pub(super) fn tooltip(
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}

// ── ウィンドウ ──────────────────────────────────────────
/// ウィンドウを動かす持ち手（サイドバーの上端・パネルのヘッダー）。ドラッグで移動、
/// ダブルクリックで最大化、Linux では右クリックでウィンドウのメニュー。中のボタンは普通に押せる。
pub(super) fn window_drag(el: Stateful<Div>) -> Stateful<Div> {
    // 押してから動かすまでの間に描き直しが入っても続くよう、要素の外に持つ（ウィンドウは 1 つ）。
    thread_local!(static ARMED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    el.on_mouse_down(MouseButton::Left, |e, w, _| {
        // 中のボタンが受け取った押下では動かさない（Button は prevent_default する）。
        if w.default_prevented() {
            return;
        }
        if e.click_count == 2 {
            if cfg!(target_os = "macos") {
                w.titlebar_double_click()
            } else {
                w.zoom_window()
            }
        } else if cfg!(target_os = "macos") {
            // AppKit needs the mouse-down event, not the first mouse-dragged event.
            w.start_window_move();
        } else {
            ARMED.set(true);
        }
    })
    .on_mouse_up(MouseButton::Left, |_, _, _| ARMED.set(false))
    .on_mouse_move(|e, w, _| {
        if ARMED.replace(false) && e.pressed_button == Some(MouseButton::Left) {
            w.start_window_move();
        }
    })
    .when(cfg!(target_os = "linux"), |d| {
        d.on_mouse_down(MouseButton::Right, |e, w, _| {
            if matches!(w.window_decorations(), Decorations::Client { .. }) {
                w.show_window_menu(e.position)
            }
        })
    })
}
/// アプリがウィンドウの枠を描いているか（Linux の GNOME。OS がタイトルバーを描かない）。
pub(super) fn draws_window_controls(w: &Window) -> bool {
    cfg!(target_os = "linux") && matches!(w.window_decorations(), Decorations::Client { .. })
}
/// ウィンドウの操作（最小化・最大化・閉じる）。`draws_window_controls` のときだけ、
/// いちばん右のパネルのヘッダーの右端に置く（mock の `Linux`）。
pub(super) fn window_controls(p: &Colors, w: &Window) -> Option<Div> {
    if !draws_window_controls(w) {
        return None;
    }
    let button = |id: &'static str, name: &'static str, tip: &'static str| {
        div()
            .id(id)
            .debug_selector(|| id.into())
            .size(px(24.))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(12.))
            .bg(p.sunken)
            .hover(|s| s.bg(p.line))
            .active(|s| s.bg(p.line_strong))
            .tooltip(tooltip(tip))
            .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
            .child(icon(name, 12., p.ink2))
    };
    Some(
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .ml(px(8.))
            .pr(px(4.))
            .child(
                button("window-minimize", "minus", "最小化")
                    .on_click(|_, w, _| w.minimize_window()),
            )
            .child(
                if w.is_maximized() {
                    button("window-maximize", "window-restore", "元の大きさに戻す")
                } else {
                    button("window-maximize", "square", "最大化")
                }
                .on_click(|_, w, _| w.zoom_window()),
            )
            .child(button("window-close", "x", "閉じる").on_click(|_, w, _| w.remove_window())),
    )
}

#[cfg(test)]
mod clock_tests {
    use super::SpinnerClock;
    use gpui::prelude::*;
    #[gpui::test]
    fn spinner_schedules_only_one_tick_per_visible_paint(cx: &mut gpui::TestAppContext) {
        let clock = cx.new(|_| SpinnerClock::default());
        clock.update(cx, |clock, cx| {
            clock.schedule(250, cx);
            clock.schedule(250, cx);
        });
        cx.run_until_parked();
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(249));
        clock.read_with(cx, |c, _| assert_eq!(c.phase, 0));
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(1));
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(2));
        clock.read_with(cx, |c, _| {
            assert_eq!(c.phase, 1);
            assert!(c.tick.is_none());
        });
    }
}
