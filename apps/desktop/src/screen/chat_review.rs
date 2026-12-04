//! 右ペインの「変更」（mock の `Review`）。差分の解析は状態 API（`page.review`・`Patch::parse`）、
//! 表示用の行と 1 行の描画は `diff_view.rs`。ここは範囲の切替・ファイルの開閉・行の選択と引用を持つ。
use super::diff_view::{self, Kind, Metrics, Model, Row};
use super::*;
use state::{
    Page,
    review::{Review, Turn},
};
use std::collections::{HashMap, HashSet};

/// 下書きに引用する行。1 つのファイルの中の連続した範囲（`anchor` から `head` まで）。
#[derive(Clone, Copy, PartialEq, Debug)]
struct Selection {
    file: usize,
    anchor: usize,
    head: usize,
}
impl Selection {
    fn rows(&self) -> std::ops::RangeInclusive<usize> {
        self.anchor.min(self.head)..=self.anchor.max(self.head)
    }
    fn contains(&self, file: usize, row: usize) -> bool {
        self.file == file && self.rows().contains(&row)
    }
}
#[derive(Default)]
pub(crate) struct Inspector {
    pub review: Option<Arc<Review>>,
    pub(super) tab: Option<Tab>,
    /// GitHub でいま開いているもの（一覧か、選んだ Issue・PR の詳細）。
    pub(super) github: Option<Navigation>,
    /// GitHub の一覧。詳細を開いている間も上に出すために持っておく。
    pub(super) github_list: Option<Navigation>,
    /// GitHub の一覧で Issue の側を出しているか（既定はプルリクエスト）。
    pub(super) github_issues: bool,
    read: Option<Task<()>>,
    error: Option<Error>,
    pub child: Option<state::Child>,
    pub run: Option<String>,
    /// サブエージェントの「以前の実行」を開いているか。
    pub(super) older_runs: bool,
    /// `review` を表示用に直したもの。背景で作り、どの `review` のものかも持つ。
    diff: Option<(Arc<Review>, Arc<Model>)>,
    building: Option<Task<()>>,
    /// 範囲: セッション全体か（false は「このターン」）。
    session: bool,
    /// 「このターン」が指すターン。セッション全体に切り替えても覚えておく。
    this_turn: Option<Turn>,
    /// 変更のあった最新のターンを追うか（ヘッダーから開いたとき）。会話の「変更」から開いたときは追わない。
    follow: bool,
    /// `load` で読んだ内容を、会話が進んだら読み直す。`seen` は最後に見た会話の版。
    watch: bool,
    seen: Option<u64>,
    collapsed: HashSet<SharedString>,
    selection: Option<Selection>,
    dragging: bool,
    scroll: ScrollHandle,
    /// 長い行を横に送った量（ファイルごと）。
    pans: HashMap<SharedString, f32>,
}
impl Inspector {
    /// 変更を読んで「変更」のタブを開く。`turn` が `None` で `latest` なら、変更のあった最新のターン
    /// （mock の「このターン」）、`latest` でなければセッション全体。
    pub(super) fn load(
        &mut self,
        pg: Page,
        turn: Option<state::review::Turn>,
        latest: bool,
        cx: &mut Context<Self>,
    ) {
        self.tab = Some(Tab::Review);
        self.session = turn.is_none() && !latest;
        if !self.session {
            self.follow = latest;
            self.this_turn = turn.clone();
        }
        self.watch = true;
        self.read(pg, turn, latest, false, cx)
    }
    /// 範囲の切替（mock のセグメント）。
    fn scope(&mut self, pg: Page, session: bool, cx: &mut Context<Self>) {
        if session {
            self.load(pg, None, false, cx)
        } else if self.follow || self.this_turn.is_none() {
            self.load(pg, None, true, cx)
        } else {
            self.load(pg, self.this_turn.clone(), false, cx)
        }
    }
    fn read(
        &mut self,
        pg: Page,
        turn: Option<Turn>,
        latest: bool,
        refresh: bool,
        cx: &mut Context<Self>,
    ) {
        self.error = None;
        // 同じ範囲の自動更新を除き、次の結果が届くまで前の差分に操作させない。
        if !refresh {
            self.review = None;
            self.diff = None;
            self.building = None;
            self.selection = None;
            self.dragging = false;
        }
        self.read = Some(cx.spawn(async move |this, cx| {
            let r = cx
                .background_executor()
                .spawn(async move {
                    let mut r = pg.review(turn)?;
                    if latest && let Some(turn) = r.latest_changed_turn.clone() {
                        r = pg.review(Some(turn))?;
                    }
                    let model = Model::build(&r);
                    Ok((Arc::new(r), Arc::new(model)))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.read = None;
                match r {
                    Ok((review, model)) => this.show(review, model, refresh),
                    Err(e) => {
                        this.review = None;
                        this.diff = None;
                        this.selection = None;
                        this.error = Some(e)
                    }
                }
                cx.notify()
            });
        }));
        cx.notify()
    }
    fn show(&mut self, review: Arc<Review>, model: Arc<Model>, refresh: bool) {
        if !self.session && review.turn.is_some() {
            self.this_turn = review.turn.clone();
        }
        // 読み直しでは位置を保つ。選んだ行は、同じファイルの中身が変わっていなければ残す。
        let kept = refresh
            && self
                .selection
                .zip(self.diff.as_ref())
                .is_some_and(|(s, (_, old))| {
                    old.files
                        .get(s.file)
                        .zip(model.files.get(s.file))
                        .is_some_and(|(a, b)| {
                            a.path == b.path
                                && a.rows
                                    .get(s.rows())
                                    .is_some_and(|selected| Some(selected) == b.rows.get(s.rows()))
                        })
                });
        if !kept {
            self.selection = None;
        }
        self.dragging = false;
        if !refresh {
            self.pans.clear();
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
        self.diff = Some((review.clone(), model));
        self.review = Some(review);
    }
    /// いまの `review` の表示用のデータ。まだなければ背景で作り始める（`review` を直接置いたとき）。
    fn model(&mut self, cx: &mut Context<Self>) -> Option<Arc<Model>> {
        let review = self.review.clone()?;
        if let Some((of, model)) = &self.diff
            && Arc::ptr_eq(of, &review)
        {
            return Some(model.clone());
        }
        if self.building.is_none() {
            self.building = Some(cx.spawn(async move |this, cx| {
                let source = review.clone();
                let model = cx
                    .background_executor()
                    .spawn(async move { Arc::new(Model::build(&source)) })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.building = None;
                    this.selection = None;
                    this.diff = Some((review, model));
                    cx.notify()
                });
            }));
        }
        None
    }
    fn press(&mut self, file: usize, row: usize, extend: bool) {
        self.dragging = true;
        self.selection = match self.selection {
            Some(s) if extend && s.file == file => Some(Selection { head: row, ..s }),
            // 1 行だけ選んでいるその行をもう一度押すと、選択を外す。
            Some(s) if s.file == file && s.anchor == row && s.head == row => {
                self.dragging = false;
                None
            }
            _ => Some(Selection {
                file,
                anchor: row,
                head: row,
            }),
        };
    }
    fn drag(&mut self, file: usize, row: usize) -> bool {
        match &mut self.selection {
            Some(s) if self.dragging && s.file == file && s.head != row => {
                s.head = row;
                true
            }
            _ => false,
        }
    }
    /// 畳んだファイル・hunk 見出し・注記を飛ばし、キーを押した方向の最初のコード行を選ぶ。
    fn step(&mut self, model: &Model, forward: bool, extend: bool, m: &Metrics) {
        let prev = self.selection;
        let mut file = prev.map_or(
            if forward {
                0
            } else {
                model.files.len().saturating_sub(1)
            },
            |s| s.file,
        );
        while let Some(f) = model.files.get(file) {
            if !self.collapsed.contains(&f.path) {
                let from = prev.filter(|s| s.file == file).map(|s| s.head);
                let selectable = |i: &usize| matches!(f.rows[*i], Row::Line(_));
                let head = if forward {
                    (from.map_or(0, |i| i + 1)..f.rows.len()).find(selectable)
                } else {
                    (0..from.unwrap_or(f.rows.len())).rev().find(selectable)
                };
                if let Some(head) = head {
                    let anchor = prev
                        .filter(|s| extend && s.file == file)
                        .map_or(head, |s| s.anchor);
                    self.selection = Some(Selection { file, anchor, head });
                    let top = model.files[..file].iter().fold(FILE_HEAD, |y, f| {
                        y + FILE_HEAD
                            + if self.collapsed.contains(&f.path) {
                                0.
                            } else {
                                f.height(m) + FILE_TAIL
                            }
                    }) + f.top(head, m);
                    let height = f32::from(self.scroll.bounds().size.height);
                    if height >= m.line {
                        let offset = (-f32::from(self.scroll.offset().y))
                            .clamp(top + m.line - height, top)
                            .max(0.);
                        self.scroll.set_offset(point(px(0.), px(-offset)));
                    }
                    return;
                }
            }
            if extend && prev.is_some() {
                break;
            }
            if forward {
                file += 1;
            } else if let Some(i) = file.checked_sub(1) {
                file = i;
            } else {
                break;
            }
        }
    }
    /// 引用・コピーの対象の行。`at` が選択の外なら、その 1 行だけ。
    fn target(
        selected: Option<Selection>,
        model: &Model,
        at: Option<(usize, usize)>,
    ) -> Option<(&diff_view::File, Vec<&diff_view::Line>)> {
        let selection = match (selected, at) {
            (Some(s), Some((file, row))) if !s.contains(file, row) => Selection {
                file,
                anchor: row,
                head: row,
            },
            (Some(s), _) => s,
            (None, Some((file, row))) => Selection {
                file,
                anchor: row,
                head: row,
            },
            (None, None) => return None,
        };
        let file = model.files.get(selection.file)?;
        let lines: Vec<_> = file
            .rows
            .get(selection.rows())?
            .iter()
            .filter_map(|r| match r {
                Row::Line(l) => Some(l),
                _ => None,
            })
            .collect();
        (!lines.is_empty()).then_some((file, lines))
    }
}
fn focused_preedit(w: &mut Window, cx: &mut App) -> bool {
    w.focused_input(cx).is_some_and(|i| {
        i.focus_handle(cx).is_focused(w)
            && i.update(cx, |s, cx| s.marked_text_range(w, cx).is_some())
    })
}
/// 下書きに入れる引用。1 行目は `パス:行番号`（mock の参照のチップと同じ書き方）、続けて行の中身。
fn quote(file: &diff_view::File, lines: &[&diff_view::Line]) -> String {
    lines
        .chunk_by(|a, b| a.section == b.section)
        .map(|group| quote_section(file, group))
        .collect::<Vec<_>>()
        .join("\n\n")
}
fn quote_section(file: &diff_view::File, lines: &[&diff_view::Line]) -> String {
    // 行番号は変更後を優先し、削除した行だけを選んだときは変更前の番号にする。
    let new: Vec<u64> = lines.iter().filter_map(|l| l.new).collect();
    let (numbers, side) = if new.is_empty() {
        (lines.iter().filter_map(|l| l.old).collect(), "（変更前）")
    } else {
        (new, "")
    };
    let mut text = match (numbers.first(), numbers.last()) {
        (Some(a), Some(b)) if a != b => format!("{}:{a}-{b}{side}", file.path),
        (Some(a), _) => format!("{}:{a}{side}", file.path),
        _ => file.path.to_string(),
    };
    for l in lines {
        text.push_str(match l.kind {
            Kind::Add => "\n> +",
            Kind::Del => "\n> -",
            Kind::Context => "\n>  ",
        });
        text.push_str(l.source());
    }
    text
}

/// ヘッダーの入口に出す変更の件数（ファイル数・追加・削除）。mock と同じ「このターン」＝変更のあった
/// 最新のターンのもの。数えるのは背景（`refresh_stats`）で、ここは結果を読むだけ。
struct Stats {
    revision: u64,
    value: Option<(usize, usize, usize)>,
    task: Option<Task<()>>,
}
fn stats(rows: &Rows, w: &mut Window, cx: &mut App) -> Entity<Stats> {
    w.use_keyed_state(
        SharedString::from(format!("change-stats:{:p}", Arc::as_ptr(&rows.view_life))),
        cx,
        |_, _| Stats {
            revision: u64::MAX,
            value: None,
            task: None,
        },
    )
}
pub(super) fn change_stats(
    rows: &Rows,
    w: &mut Window,
    cx: &mut App,
) -> Option<(usize, usize, usize)> {
    stats(rows, w, cx).read(cx).value
}
/// 会話が変わったときだけ、背景で数え直す。会話を描くたびに呼ぶ（`with_inspector`）。
pub(super) fn refresh_stats(page: &Page, rows: &Rows, w: &mut Window, cx: &mut App) {
    let memo = stats(rows, w, cx);
    let revision = rows.entry_revision;
    if memo.read(cx).revision == revision {
        return;
    }
    let page = page.clone();
    memo.update(cx, |m, cx| {
        m.revision = revision;
        m.task = Some(cx.spawn(async move |this, cx| {
            let value = cx
                .background_executor()
                .spawn(async move {
                    let turn = page.review(None).ok()?.latest_changed_turn?;
                    let review = page.review(Some(turn)).ok()?;
                    let (added, removed) = diff_view::totals(&review);
                    Some((review.files.len(), added, removed))
                })
                .await;
            let _ = this.update(cx, |m, cx| {
                m.task = None;
                if m.value != value {
                    m.value = value;
                    cx.notify()
                }
            });
        }));
    });
}
/// ファイルの見出しの高さと、差分の下の余白（css.mjs の fh・diff）。
const FILE_HEAD: f32 = 34.;
const FILE_TAIL: f32 = 6.;
impl Desktop {
    /// ヘッダーの「変更」の入口。件数は呼ぶ側が足す。
    pub(super) fn review_button(
        &self,
        ins: &Entity<Inspector>,
        pg: &Page,
        cx: &Context<Self>,
    ) -> Button {
        let pg = pg.clone();
        let ins = ins.clone();
        Button::new("review")
            .ghost()
            .accent()
            .lead("diff")
            .tooltip("変更をレビュー")
            .on_click(cx.listener(move |app, _, w, cx| {
                if pg.visible(app) {
                    ins.update(cx, |s, cx| {
                        if s.tab == Some(Tab::Review) {
                            s.tab = None;
                            cx.notify()
                        } else {
                            s.load(pg.clone(), None, true, cx)
                        }
                    });
                    app.restore_input(w, cx)
                }
            }))
    }
    /// 参照を入れたあと、下書きの末尾に入力位置を置いて、続きをすぐ書けるようにする。
    pub(super) fn focus_draft(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.bind_editor(w, cx);
        if let Some((_, input, _)) = &self.input {
            input.update(cx, |i, cx| {
                use gpui_component::RopeExt;
                let end = i.text().offset_to_position(i.text().len());
                i.set_cursor_position(end, w, cx);
                i.focus(w, cx);
            });
        }
    }
    /// 選んだ行を下書きに引用する。自動では送信しない。
    fn quote_lines(
        &mut self,
        pg: &Page,
        ins: &Entity<Inspector>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = {
            let s = ins.read(cx);
            let Some((_, model)) = &s.diff else { return };
            let Some((file, lines)) = Inspector::target(s.selection, model, None) else {
                return;
            };
            quote(file, &lines)
        };
        self.append_quote(pg, ins, &text, w, cx)
    }
    fn append_quote(
        &mut self,
        pg: &Page,
        ins: &Entity<Inspector>,
        text: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !pg.visible(self) {
            return;
        }
        match pg.append_reference(self, text, w, cx) {
            Ok(()) => {
                let overlay = Layout::of(w.viewport_size().width) != Layout::Wide;
                ins.update(cx, |s, cx| {
                    if overlay {
                        s.tab = None;
                    }
                    s.selection = None;
                    cx.notify()
                });
                self.focus_draft(w, cx)
            }
            Err(e) => self.notice = format!("入力欄に追加できません: {e}"),
        }
        cx.notify()
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn review_panel(
        &self,
        key: &EditorKey,
        pg: &Page,
        ins: &Entity<Inspector>,
        width: f32,
        wide: bool,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        // 開いている間に会話が進んだら、同じ範囲で読み直す（作業中のターンの変更が増えていく）。
        let revision = self.machines[&key.host].rows.entry_revision;
        if ins.read(cx).watch && ins.read(cx).seen != Some(revision) {
            let pg = pg.clone();
            ins.update(cx, |s, cx| {
                if s.seen.replace(revision).is_some() {
                    let (turn, latest) = match (s.session, s.follow) {
                        (true, _) => (None, false),
                        (false, true) => (None, true),
                        (false, false) => (s.this_turn.clone(), s.this_turn.is_none()),
                    };
                    s.read(pg, turn, latest, true, cx)
                }
            });
        }
        let model = ins.update(cx, |s, cx| s.model(cx));
        let m = Metrics::new(self.size / 16.);
        let (review, error, session) = {
            let s = ins.read(cx);
            (s.review.clone(), s.error, s.session)
        };
        let files = review.as_ref().map_or(0, |r| r.files.len());
        let all_closed = model.as_ref().is_some_and(|model| {
            let s = ins.read(cx);
            !model.files.is_empty() && model.files.iter().all(|f| s.collapsed.contains(&f.path))
        });
        let scope = {
            let (ins, pg) = (ins.clone(), pg.clone());
            p.segment(
                "review-scope",
                ["このターン", "セッション全体"],
                usize::from(session),
                move |i, _, cx| ins.update(cx, |s, cx| s.scope(pg.clone(), i == 1, cx)),
            )
        };
        let fold = {
            let (ins, model) = (ins.clone(), model.clone());
            // 状態ごとの id: 開いたツールチップは作り直されないので、押して入れ替わったら閉じる。
            Button::icon(("review-fold", usize::from(all_closed)), "compact")
                .tooltip(if all_closed {
                    "すべて開く"
                } else {
                    "すべて畳む"
                })
                .disabled(files == 0)
                .ml(px(2.))
                .on_click(move |_, _, cx| {
                    ins.update(cx, |s, cx| {
                        s.collapsed.clear();
                        if !all_closed && let Some(model) = &model {
                            s.collapsed
                                .extend(model.files.iter().map(|f| f.path.clone()));
                            s.selection = None;
                        }
                        cx.notify()
                    })
                })
        };
        let toolbar = div()
            .h(px(44.))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(12.))
            .child(scope)
            .child(div().flex_1())
            // 幅が足りないときは、ファイル数の文字を先に畳む（+n −m は残す）。
            .when(files > 0 && width >= 372. * m.scale.max(1.), |d| {
                d.child(
                    div()
                        .f12()
                        .text_color(p.ink3)
                        .whitespace_nowrap()
                        .child(format!("{files} ファイル")),
                )
            })
            .children(
                model
                    .as_ref()
                    .map(|model| diff_view::plus_minus(p, model.added, model.removed)),
            )
            .child(fold);
        let message = |text: SharedString| {
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .items_center()
                .justify_center()
                .px(px(24.))
                .f12()
                .text_color(p.ink3)
                .child(text)
        };
        let focus = w
            .use_keyed_state("review-focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let keyboard_hint = model.is_some() && focus.is_focused(w);
        let body = match (&review, &model, error) {
            (Some(r), _, _) if r.files.is_empty() => {
                message("この範囲に読み込み済みの変更はありません".into())
            }
            (Some(_), Some(model), _) => {
                self.review_files(model, pg, ins, &m, width, focus, p, w, cx)
            }
            (None, _, Some(e)) => message(format!("差分を取得できません: {e}").into()),
            _ => message("差分を集計中…".into()),
        };
        let ask = ins.clone();
        let page = pg.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(toolbar)
            .child(body)
            .child(
                div()
                    .h(px(52.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .pl(px(14.))
                    .pr(px(10.))
                    .border_t_1()
                    .border_color(p.line)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .f12()
                            .text_color(p.ink3)
                            .when(keyboard_hint, |d| {
                                d.debug_selector(|| "review-key-hint".into())
                            })
                            .child(if keyboard_hint {
                                "↑↓ で移動 · Shift で範囲選択 · Enter で引用"
                            } else {
                                "行を選ぶと、その行を下書きに引用できます"
                            }),
                    )
                    .child(
                        Button::new("ask-changes")
                            .small()
                            .debug_selector(|| "ask-changes".into())
                            .label("この変更について依頼")
                            .disabled(files == 0)
                            .on_click(cx.listener(move |this, _, w, cx| {
                                if !page.visible(this) {
                                    return;
                                }
                                let outcome = ask
                                    .read(cx)
                                    .review
                                    .clone()
                                    .as_ref()
                                    .map(|r| r.ask_about(this, w, cx));
                                match outcome {
                                    Some(Ok(())) => {
                                        // 重ねて出しているときは下書きが隠れるので閉じる。並べているときは見比べられるよう残す。
                                        if !wide {
                                            ask.update(cx, |s, cx| {
                                                s.tab = None;
                                                cx.notify()
                                            });
                                        }
                                        this.focus_draft(w, cx);
                                        cx.notify()
                                    }
                                    Some(Err(e)) => {
                                        this.notice = format!("入力欄に追加できません: {e}");
                                        cx.notify()
                                    }
                                    _ => {}
                                }
                            })),
                    ),
            )
    }
    /// ファイルの見出しと差分。行の高さは決まっているので、見えている範囲の行だけを作る
    /// （大きな差分でも、スクロールや幅のドラッグで描き直す量が増えない）。
    #[allow(clippy::too_many_arguments)]
    fn review_files(
        &self,
        model: &Arc<Model>,
        pg: &Page,
        ins: &Entity<Inspector>,
        m: &Metrics,
        width: f32,
        focus: FocusHandle,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        // Mozc が押下と同じ Wayland バッチで先に確定した場合も、このフレームの入力先を保つ。
        let marked = focused_preedit(w, cx);
        let (scroll, selection) = {
            let s = ins.read(cx);
            (s.scroll.clone(), s.selection)
        };
        // 見えている範囲（前後に少し余分に作る）。ペインはウィンドウより高くならない。
        let top = -f32::from(scroll.offset().y);
        let (from, to) = (top - 240., top + f32::from(w.viewport_size().height) + 240.);
        let code_width = (width - diff_view::NUMBER * 2. - diff_view::MARKER).max(1.);
        let mut content = div()
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .mono()
            .f(12., 20.)
            .text_color(p.ink);
        // 作らなかった行の高さは、まとめて 1 つの空白にする。
        let mut skipped = 0.;
        let mut y = 0.;
        let mut quote_at = None;
        macro_rules! place {
            ($height:expr, $element:expr) => {{
                let height: f32 = $height;
                if y + height > from && y < to {
                    if skipped > 0. {
                        content = content.child(div().h(px(skipped)).flex_none());
                        skipped = 0.;
                    }
                    content = content.child($element);
                } else {
                    skipped += height;
                }
                y += height;
            }};
        }
        // 畳んだ見出しが続くときは、間の線を 1 本にする（上の見出しの下の線だけ）。
        let mut after_head = false;
        for (fi, f) in model.files.iter().enumerate() {
            let closed = ins.read(cx).collapsed.contains(&f.path);
            place!(
                FILE_HEAD,
                self.file_head(fi, f, closed, !after_head, ins, p)
            );
            after_head = closed;
            if closed {
                continue;
            }
            let start = y;
            let height = f.height(m);
            let pan_max = (f.columns as f32 * m.cell() + 12. - code_width).max(0.);
            let pan = ins
                .read(cx)
                .pans
                .get(&f.path)
                .copied()
                .unwrap_or(0.)
                .min(pan_max);
            if let Some(s) = selection.filter(|s| s.file == fi) {
                quote_at = Some(start + f.top(s.rows().end() + 1, m) + 4.);
            }
            if start + height > from && start < to && !f.rows.is_empty() {
                let first = f.row_at(from - start, m);
                let last = f.row_at(to - start, m);
                skipped += f.top(first, m);
                y += f.top(first, m);
                for (ri, row) in f.rows.iter().enumerate().take(last + 1).skip(first) {
                    let element = match row {
                        Row::Hunk(header) => diff_view::hunk(p, header, m),
                        Row::Note(text) => diff_view::note(p, text, m),
                        Row::Line(l) => {
                            let selected = selection.is_some_and(|s| s.contains(fi, ri));
                            self.review_line(
                                diff_view::line(p, l, f.lang, m, selected, pan),
                                model,
                                (fi, ri),
                                (f.path.clone(), pan_max),
                                pg,
                                focus.clone(),
                                marked,
                                ins,
                                p,
                                cx,
                            )
                        }
                    };
                    place!(f.top(ri + 1, m) - f.top(ri, m), element);
                }
                skipped += height - f.top(last + 1, m);
            } else {
                skipped += height;
            }
            y = start + height;
            // 差分の下の 6px。長い行があるときは、横に送った位置をここに細い帯で示す。
            place!(
                FILE_TAIL,
                div()
                    .h(px(FILE_TAIL))
                    .flex_none()
                    .relative()
                    .when(pan_max > 0., |d| {
                        let track = code_width - 12.;
                        let shown = code_width / (code_width + pan_max);
                        d.child(
                            div()
                                .absolute()
                                .top(px(1.5))
                                .h(px(3.))
                                .left(px(width - code_width + pan / (code_width + pan_max) * track))
                                .w(px(shown * track))
                                .rounded(px(1.5))
                                .bg(p.ink4.opacity(0.6)),
                        )
                    })
            );
        }
        // 最後の行を選んだときも、引用のボタンが下に収まるようにする。
        skipped += 40.;
        content = content.child(div().h(px(skipped)).flex_none());
        if let Some(top) = quote_at {
            let (pg, ins) = (pg.clone(), ins.clone());
            content = content.child(
                // 下の行に押下を通さない（ボタンを押したつもりで、後ろの行を選び直さないように）。
                div()
                    .absolute()
                    .right(px(10.))
                    .top(px(top))
                    .occlude()
                    .child(
                        Button::new("quote-lines")
                            .small()
                            .debug_selector(|| "quote-lines".into())
                            .h(px(26.))
                            .px(px(7.))
                            .gap(px(5.))
                            // 縁は影（shadow_pop の 1px）に任せる。
                            .border_color(gpui::transparent_black())
                            .font(theme::ui_font())
                            .w6()
                            .text_color(p.accent_ink)
                            .shadow(p.shadow_pop())
                            .child(icon("quote", 13., p.accent_ink))
                            .child("下書きに引用")
                            .on_click(
                                cx.listener(move |app, _, w, cx| app.quote_lines(&pg, &ins, w, cx)),
                            ),
                    ),
            );
        }
        let focused = focus.is_focused(w);
        let (pg, ins, model, m) = (pg.clone(), ins.clone(), model.clone(), *m);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .id("review-files")
                    .track_focus(&focus)
                    .debug_selector(|| "review-files".into())
                    .on_key_down(cx.listener(move |app, e: &KeyDownEvent, w, cx| {
                        let mods = e.keystroke.modifiers;
                        if !focus.is_focused(w)
                            || !pg.visible(app)
                            || (mods != Modifiers::none() && mods != Modifiers::shift())
                        {
                            return;
                        }
                        match e.keystroke.key.as_str() {
                            "up" | "down" => ins.update(cx, |s, cx| {
                                s.step(&model, e.keystroke.key == "down", mods.shift, &m);
                                cx.notify()
                            }),
                            "enter" if !mods.shift => app.quote_lines(&pg, &ins, w, cx),
                            _ => return,
                        }
                        w.prevent_default();
                        cx.stop_propagation();
                    }))
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .child(content),
            )
            .vertical_scrollbar(&scroll)
            .when(focused && p.keyboard_focus, |d| {
                d.child(div().absolute().inset_0().border_2().border_color(p.accent))
            })
    }
    /// ファイルの見出し（開閉・状態の札・パス・`+n −m`）。右クリックでパスをコピー。
    fn file_head(
        &self,
        fi: usize,
        f: &diff_view::File,
        closed: bool,
        top_line: bool,
        ins: &Entity<Inspector>,
        p: &Colors,
    ) -> Div {
        let (dir, name) = f
            .path
            .rfind('/')
            .map_or(("", f.path.as_ref()), |i| f.path.split_at(i + 1));
        let (badge, bg, fg, line) = if f.created {
            ("A", p.accent_soft, p.accent_ink, p.accent_line)
        } else {
            ("M", p.sunken, p.ink2, p.line)
        };
        let ins = ins.clone();
        let path = f.path.clone();
        let copy = f.path.to_string();
        context::on_right_click(
            div()
                .h(px(FILE_HEAD))
                .flex_none()
                .flex()
                .items_center()
                .px(px(4.))
                .bg(p.raised)
                .border_b_1()
                .when(top_line, |d| d.border_t_1())
                .border_color(p.line)
                .font(theme::ui_font()),
            move |menu| menu.item(context::copy("パスをコピー", copy.clone())),
        )
        .child(
            // 見出しの面より 4px 内側に置き、キーボードのフォーカスの枠が切れないようにする。
            Button::new(("review-file", fi))
                .row()
                .h(px(26.))
                .rounded(px(theme::R_CONTROL))
                .pl(px(6.))
                .pr(px(8.))
                .gap(px(8.))
                .f12()
                .on_click(move |_, _, cx| {
                    ins.update(cx, |s, cx| {
                        if !s.collapsed.remove(&path) {
                            s.collapsed.insert(path.clone());
                            if s.selection.is_some_and(|s| s.file == fi) {
                                s.selection = None;
                            }
                        }
                        cx.notify()
                    })
                })
                .child(icon(
                    if closed { "chevRight" } else { "chevDown" },
                    12.,
                    p.ink3,
                ))
                .child(
                    div()
                        .size(px(16.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .bg(bg)
                        .border_1()
                        .border_color(line)
                        .text_color(fg)
                        .mono()
                        .f(10., 10.)
                        .w7()
                        .child(badge),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .mono()
                        .child(
                            div()
                                .flex_shrink()
                                .min_w_0()
                                .truncate()
                                .text_color(p.ink3)
                                .child(dir.to_owned()),
                        )
                        .child(
                            div()
                                .flex_none()
                                .w5()
                                .text_color(p.ink)
                                .child(name.to_owned()),
                        ),
                )
                .when(f.created, |b| {
                    b.child(div().flex_none().f11().text_color(p.ink3).child("新規"))
                })
                .child(diff_view::plus_minus(p, f.added, f.removed)),
        )
    }
    /// 差分の行に、選ぶ・ドラッグで広げる・右クリック・横に送る動きを付ける。
    #[allow(clippy::too_many_arguments)]
    fn review_line(
        &self,
        line: Div,
        model: &Arc<Model>,
        (fi, ri): (usize, usize),
        (path, pan_max): (SharedString, f32),
        pg: &Page,
        focus: FocusHandle,
        marked: bool,
        ins: &Entity<Inspector>,
        p: &Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let (press, drag, pan) = (ins.clone(), ins.clone(), ins.clone());
        let (quote_page, quote_ins, model, selection) = (
            pg.clone(),
            ins.clone(),
            model.clone(),
            ins.read(cx).selection,
        );
        let app = cx.weak_entity();
        let selected = ins.read(cx).selection.is_some_and(|s| s.contains(fi, ri));
        let line = line
            .when(!selected, |d| d.hover(|s| s.bg(p.hover_panel)))
            .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, w, cx| {
                // 選択直後の Enter は送信ではなく引用にする。
                w.prevent_default();
                // 変換中は OS の候補を勝手に確定・破棄しない。確定後のクリックで選ぶ。
                if marked || focused_preedit(w, cx) {
                    return;
                }
                focus.focus(w);
                press.update(cx, |s, cx| {
                    s.press(fi, ri, e.modifiers.shift);
                    cx.notify()
                })
            })
            .on_mouse_move(move |e, _, cx| {
                if e.pressed_button == Some(MouseButton::Left) {
                    drag.update(cx, |s, cx| {
                        if s.drag(fi, ri) {
                            cx.notify()
                        }
                    })
                } else if drag.read(cx).dragging {
                    drag.update(cx, |s, _| s.dragging = false)
                }
            })
            .when(pan_max > 0., |d| {
                // 横の動き（トラックパッドの横・Shift＋ホイール）だけを受け、縦のスクロールは親に任せる。
                d.on_scroll_wheel(move |e, w, cx| {
                    let delta = e.delta.pixel_delta(w.line_height());
                    let x = if e.modifiers.shift && delta.x.is_zero() {
                        delta.y
                    } else {
                        delta.x
                    };
                    if x.is_zero() || (!e.modifiers.shift && x.abs() < delta.y.abs()) {
                        return;
                    }
                    cx.stop_propagation();
                    pan.update(cx, |s, cx| {
                        let now = s.pans.get(&path).copied().unwrap_or(0.).min(pan_max);
                        let next = (now - f32::from(x)).clamp(0., pan_max);
                        if next != now {
                            s.pans.insert(path.clone(), next);
                            cx.notify()
                        }
                    })
                })
            });
        context::on_right_click(div().flex_none().child(line), move |menu| {
            // メニューが開いた後にターンが進んでも、押した時点の行と選択を使う。
            let (page, ins, app) = (quote_page.clone(), quote_ins.clone(), app.clone());
            let (quoted, copied) = (model.clone(), model.clone());
            let at = Some((fi, ri));
            menu.item(
                gpui_component::menu::PopupMenuItem::new("下書きに引用").on_click(
                    move |_, w, cx| {
                        if let Some((file, lines)) = Inspector::target(selection, &quoted, at) {
                            let text = quote(file, &lines);
                            let _ = app
                                .update(cx, |app, cx| app.append_quote(&page, &ins, &text, w, cx));
                        }
                    },
                ),
            )
            .item(
                gpui_component::menu::PopupMenuItem::new("コピー").on_click(move |_, _, cx| {
                    if let Some((_, lines)) = Inspector::target(selection, &copied, at) {
                        let text = lines
                            .iter()
                            .map(|l| l.source())
                            .collect::<Vec<_>>()
                            .join("\n");
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                    }
                }),
            )
        })
    }
}
#[cfg(test)]
mod tests {
    // `use super::*` は gpui の `test` マクロまで持ち込むので、使う名前だけを引く。
    use super::{Inspector, Model, diff_view, quote, state};
    #[test]
    fn keys_skip_headers_and_collapsed_files_and_quote_separate_changes_in_order() {
        let file = |name: &str| {
            diff_view::File::build(&state::review::ChangedFile {
                path: name.into(),
                pieces: [
                    "@@ -100 +100 @@\n-X\n+A\n@@ -5 +5 @@\n-Y\n+B\n",
                    "@@ -6 +6 @@\n-Z\n+C\n",
                ]
                .into_iter()
                .map(|p| state::review::Piece {
                    call: name.into(),
                    created: false,
                    patch: Some(p.into()),
                    content: None,
                    omitted: None,
                })
                .collect(),
            })
        };
        let model = Model {
            added: 9,
            removed: 9,
            files: vec![file("a"), file("b"), file("c")],
        };
        let mut s = Inspector::default();
        s.collapsed.insert("b".into());
        let m = diff_view::Metrics::new(1.);
        s.step(&model, true, false, &m);
        for _ in 0..6 {
            s.step(&model, true, true, &m);
        }
        let (file, lines) = Inspector::target(s.selection, &model, None).unwrap();
        assert_eq!(
            quote(file, &lines),
            "a:100\n> -X\n> +A\n\na:5\n> -Y\n> +B\n\na:6\n> -Z\n> +C"
        );
        s.step(&model, true, false, &m);
        assert_eq!(s.selection.unwrap().file, 2);
        s.step(&model, false, false, &m);
        assert_eq!(s.selection.unwrap().file, 0);
        assert_eq!(s.selection.unwrap().rows(), 8..=8);
    }
    #[test]
    fn quotes_original_code_even_if_the_screen_shortens_it() {
        let raw = format!("\t{}", "あ".repeat(400));
        let file = diff_view::File::build(&state::review::ChangedFile {
            path: "code.rs".into(),
            pieces: vec![state::review::Piece {
                call: "1".into(),
                created: true,
                patch: None,
                content: Some(raw.clone()),
                omitted: None,
            }],
        });
        let diff_view::Row::Line(line) = &file.rows[0] else {
            panic!()
        };
        assert_ne!(line.text.as_ref(), raw);
        assert_eq!(quote(&file, &[line]), format!("code.rs:1\n>  {raw}"));
    }
    #[test]
    fn selection_toggles_extends_and_quotes_with_line_numbers() {
        let file = diff_view::File::build(&state::review::ChangedFile {
            path: "src/greet.ts".into(),
            pieces: vec![state::review::Piece {
                call: "1".into(),
                created: false,
                patch: Some("@@ -1,2 +1,3 @@\n-old\n+new\n+more\n same\n".into()),
                content: None,
                omitted: None,
            }],
        });
        let model = Model {
            added: file.added,
            removed: file.removed,
            files: vec![file],
        };
        let mut s = Inspector::default();
        // 行 2・3（追加の 2 行）をドラッグで選ぶ。
        s.press(0, 2, false);
        assert!(s.drag(0, 3) && !s.drag(0, 3) && !s.drag(1, 0));
        let (file, lines) = Inspector::target(s.selection, &model, None).unwrap();
        assert_eq!(quote(file, &lines), "src/greet.ts:1-2\n> +new\n> +more");
        // 選択の中を右クリックしたら選択の全部、外なら押した 1 行だけ。
        assert_eq!(
            Inspector::target(s.selection, &model, Some((0, 2)))
                .unwrap()
                .1
                .len(),
            2
        );
        let (file, lines) = Inspector::target(s.selection, &model, Some((0, 1))).unwrap();
        assert_eq!(quote(file, &lines), "src/greet.ts:1（変更前）\n> -old");
        // Shift で広げる。見出しの行は数えない。
        s.press(0, 0, true);
        assert_eq!(s.selection.unwrap().rows(), 0..=2);
        let (file, lines) = Inspector::target(s.selection, &model, None).unwrap();
        assert_eq!(quote(file, &lines), "src/greet.ts:1\n> -old\n> +new");
        // 1 行だけの選択をもう一度押すと外れる。
        s.press(0, 4, false);
        assert_eq!(s.selection.unwrap().rows(), 4..=4);
        s.press(0, 4, false);
        assert!(
            s.selection.is_none()
                && !s.dragging
                && Inspector::target(s.selection, &model, None).is_none()
        );
    }
}
