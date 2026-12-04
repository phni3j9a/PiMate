//! 会話の文字。選択してコピーできる文（インラインのコードの札・リンク・`@パス`）、コードの色づけ、
//! Markdown のブロック。色・文字・角丸はトークン（theme.rs）だけを使う。
use super::chat_media::{Gallery, Media, Viewer};
use super::*;
use crate::markdown_chunks::{GROUP, Measurement};
use pimate_markdown::{Block, Content, Inline};
use std::{ops::Range, rc::Rc};

/// インラインのコードの札の左右に入れる余白（1/3 em の空白）。コピーするときは取り除く。
const PAD: char = '\u{2004}';
/// これより長いコードは色づけしない。結果は覚えるので、走査するのは中身が変わったときだけ。
const HIGHLIGHT_LIMIT: usize = 64 << 10;
/// 札を描くために 1 文字ずつ位置を調べる上限。これより長いインラインのコードは面だけを塗る。
const CHIP_LIMIT: usize = 160;

fn web_link(s: &str) -> bool {
    s.split_once("://").is_some_and(|(scheme, host)| {
        !host.is_empty()
            && (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
    })
}

struct Selection {
    focus: FocusHandle,
    anchor: usize,
    end: usize,
    displayed: SharedString,
}
impl Selection {
    fn reconcile(&mut self, text: &SharedString) {
        let range = self.range(&self.displayed);
        // Re-parsing can remove markup before the selection, and the same words can reappear
        // elsewhere (e.g. a new link label). Keep the range only when everything up to its end
        // is unchanged; otherwise drop it rather than guess.
        if self.displayed.as_str() != text.as_str()
            && !text.starts_with(&self.displayed[..range.end])
        {
            self.anchor = 0;
            self.end = 0;
        }
        self.displayed = text.clone();
    }
    fn range(&self, text: &str) -> Range<usize> {
        let r = self.anchor.min(self.end)..self.anchor.max(self.end);
        if text.get(r.clone()).is_some() {
            r
        } else {
            0..0
        }
    }
}

// Only standalone references in prose, never the middle of a URL or email address.
fn references(text: &str) -> Vec<(Range<usize>, bool)> {
    let mut spans = Vec::new();
    let mut it = text.char_indices().peekable();
    while let Some((i, marker @ ('/' | '@'))) = it.find(|(_, c)| matches!(c, '/' | '@')) {
        if i > 0
            && !text[..i]
                .ends_with(|c: char| c.is_whitespace() || matches!(c, '(' | '[' | '（' | '「'))
        {
            continue;
        }
        let file = marker == '@';
        let mut end = i + 1;
        while let Some(&(j, c)) = it.peek() {
            if !(c.is_alphanumeric() || matches!(c, '-' | '_') || file && matches!(c, '/' | '.')) {
                break;
            }
            end = j + c.len_utf8();
            it.next();
        }
        if end > i + 1 && (file || !text[end..].starts_with('/')) {
            spans.push((i..end, file));
        }
    }
    spans
}

/// 文の一部の飾り。大きさは変えられない（GPUI 0.2.2 は 1 つの文の中で文字の大きさを 1 つしか持てない）。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) struct Mark {
    pub color: Option<Hsla>,
    pub bg: Option<Hsla>,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub underline: bool,
    /// 機械の言葉（JetBrains Mono）。
    pub mono: bool,
}
/// 並び順で重ならない範囲と、その飾り。
pub(super) type Marks = Rc<[(Range<usize>, Mark)]>;

/// 飾りつきの文字。周りの文字の大きさ・色を継ぎ、範囲ごとにフォントを替える。
/// インラインのコードの札（角丸の面と縁）と、実行中の出力の入力位置の縦線もここで描く。
struct RichText {
    text: SharedString,
    marks: Marks,
    chips: Vec<Range<usize>>,
    selected: Range<usize>,
    /// 見えている間だけ点滅する出力末尾の縦線。
    caret: bool,
    inner: Option<StyledText>,
    p: Colors,
}
impl IntoElement for RichText {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}
impl Element for RichText {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        w: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let base = w.text_style();
        let mut cuts = vec![0, self.selected.start, self.selected.end, self.text.len()];
        for (r, _) in self.marks.iter() {
            cuts.extend([r.start, r.end]);
        }
        cuts.sort_unstable();
        cuts.dedup();
        let mut marks = self.marks.iter().peekable();
        let mut runs = Vec::with_capacity(cuts.len());
        for pair in cuts.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            while marks.peek().is_some_and(|(r, _)| r.end <= a) {
                marks.next();
            }
            let m = marks
                .peek()
                .filter(|(r, _)| r.start <= a)
                .map(|(_, m)| *m)
                .unwrap_or_default();
            let mut run = base.to_run(b - a);
            if m.mono {
                run.font.family = theme::FONT_MONO.into();
                run.font.features =
                    FontFeatures(Arc::new(vec![("palt".into(), 0), ("calt".into(), 0)]));
            }
            if m.bold {
                run.font.weight = FontWeight::SEMIBOLD;
            }
            if m.italic {
                run.font.style = FontStyle::Italic;
            }
            if let Some(color) = m.color {
                run.color = color;
            }
            run.background_color = if self.selected.contains(&a) {
                // theme::sync_component_theme の selection と同じ（入力欄の選択と色をそろえる）。
                Some(self.p.accent.opacity(if self.p.dark { 0.36 } else { 0.22 }))
            } else {
                m.bg
            };
            if m.underline {
                run.underline = Some(UnderlineStyle {
                    thickness: px(1.),
                    ..Default::default()
                });
            }
            if m.strike {
                run.strikethrough = Some(StrikethroughStyle {
                    thickness: px(1.),
                    ..Default::default()
                });
            }
            runs.push(run);
        }
        let mut inner = self.inner.take().expect("laid out once").with_runs(runs);
        let layout = inner.request_layout(None, None, w, cx);
        self.inner = Some(inner);
        layout
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let Some(inner) = self.inner.as_mut() else {
            return;
        };
        inner.prepaint(None, None, bounds, &mut (), w, cx);
        if !self.caret {
            return;
        }
        let layout = inner.layout();
        let Some(end) = layout.position_for_index(self.text.len()) else {
            return;
        };
        let h = px(13.);
        let rect = Bounds::new(
            end + point(px(6.), (layout.line_height() - h) / 2.),
            size(px(2.), h),
        );
        w.mark_paint_bounds(ui::OUTPUT_CARET, rect);
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut Self::PrepaintState,
        w: &mut Window,
        cx: &mut App,
    ) {
        let Some(inner) = &mut self.inner else { return };
        let layout = inner.layout().clone();
        let line = layout.line_height();
        if !self.chips.is_empty() {
            // 札は行の高さより少し低くする（css.mjs の ic: 文字の上下に 1.5px）。
            let size = w.text_style().font_size.to_pixels(w.rem_size());
            let inset = ((line - size * 1.36) / 2.).max(px(0.));
            for chip in &self.chips {
                for (y, left, right) in segments(&layout, &self.text, chip.clone(), bounds.left()) {
                    w.paint_quad(quad(
                        Bounds::from_corners(
                            point(left, y + inset),
                            point(right, y + line - inset),
                        ),
                        px(theme::R_CHIP),
                        self.p.raised,
                        px(1.),
                        self.p.line,
                        BorderStyle::default(),
                    ));
                }
            }
        }
        inner.paint(None, None, bounds, &mut (), &mut (), w, cx);
    }
}
/// 範囲が占める行ごとの (行の上端, 左, 右)。折り返しをまたぐ範囲は行ごとに分ける。
fn segments(
    layout: &TextLayout,
    text: &str,
    range: Range<usize>,
    line_left: Pixels,
) -> Vec<(Pixels, Pixels, Pixels)> {
    let mut rows: Vec<(Pixels, Pixels, Pixels)> = Vec::new();
    for (i, c) in text[range.clone()].char_indices() {
        let at = range.start + i;
        let (Some(a), Some(b)) = (
            layout.position_for_index(at),
            layout.position_for_index(at + c.len_utf8()),
        ) else {
            continue;
        };
        // 折り返しの直後の文字は、始まりが前の行の右端として返る。
        let left = if a.y == b.y { a.x } else { line_left };
        match rows.last_mut() {
            Some(row) if row.0 == b.y => row.2 = b.x,
            _ => rows.push((b.y, left, b.x)),
        }
    }
    rows
}

/// 選択してコピーできる文字。`links` は押して開く範囲、`chips` はインラインのコードの札。
#[allow(clippy::too_many_arguments)]
fn selectable(
    id: &str,
    text: SharedString,
    marks: Marks,
    chips: Vec<Range<usize>>,
    links: Vec<(Range<usize>, String)>,
    live: bool,
    w: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let p = Colors::of(cx);
    let state = w.use_keyed_state(
        SharedString::from(format!("selection:{id}")),
        cx,
        |_, cx| Selection {
            focus: cx.focus_handle(),
            anchor: 0,
            end: 0,
            displayed: SharedString::default(),
        },
    );
    state.update(cx, |s, _| s.reconcile(&text));
    let focus = state.read(cx).focus.clone();
    let selected = if focus.is_focused(w) {
        state.read(cx).range(&text)
    } else {
        0..0
    };
    let styled = StyledText::new(text.clone());
    let pos = styled.layout().clone();
    let move_pos = pos.clone();
    let up_pos = pos.clone();
    let down = state.clone();
    let drag = state.clone();
    let up = state.clone();
    let keyboard_links = links.clone();
    let copy_chips = chips.clone();
    div()
        .id(SharedString::from(id.to_owned()))
        .track_focus(&focus.tab_stop(!links.is_empty()))
        .when(!links.is_empty(), |d| {
            d.rounded(px(theme::R_CHIP))
                .focus(|style| style.bg(p.hover_panel))
        })
        .cursor_text()
        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
            let i = pos.index_for_position(e.position).unwrap_or_else(|i| i);
            down.update(cx, |s, cx| {
                s.focus.focus(w);
                s.anchor = i;
                s.end = i;
                cx.notify()
            });
        })
        .on_mouse_move(move |e, w, cx| {
            if e.dragging() && drag.read(cx).focus.is_focused(w) {
                let i = move_pos
                    .index_for_position(e.position)
                    .unwrap_or_else(|i| i);
                drag.update(cx, |s, cx| {
                    if s.end != i {
                        s.end = i;
                        cx.notify()
                    }
                });
            }
        })
        .on_mouse_up(MouseButton::Left, move |e, w, cx| {
            if let Ok(i) = up_pos.index_for_position(e.position)
                && up.read(cx).focus.is_focused(w)
                && up.read(cx).anchor == i
                && up.read(cx).end == i
                && let Some((_, url)) = links.iter().find(|(r, _)| r.contains(&i))
            {
                cx.open_url(url)
            }
        })
        .on_key_down({
            let text = text.clone();
            move |e, _, cx| {
                // One tab stop per linked paragraph, arrows select its next/previous link.
                if !keyboard_links.is_empty() && !e.keystroke.modifiers.modified() {
                    let selected = state.read(cx).range(&text);
                    let current = keyboard_links.iter().position(|(r, _)| *r == selected);
                    let count = keyboard_links.len();
                    let next = match e.keystroke.key.as_str() {
                        "left" => Some(current.map_or(count - 1, |i| (i + count - 1) % count)),
                        "right" => Some(current.map_or(0, |i| (i + 1) % count)),
                        "enter" => {
                            cx.open_url(&keyboard_links[current.unwrap_or(0)].1);
                            cx.stop_propagation();
                            None
                        }
                        _ => None,
                    };
                    if let Some(i) = next {
                        let r = &keyboard_links[i].0;
                        state.update(cx, |s, cx| {
                            s.anchor = r.start;
                            s.end = r.end;
                            cx.notify();
                        });
                        cx.stop_propagation();
                    }
                }
                if e.keystroke.modifiers.secondary() && e.keystroke.key == "c" {
                    let r = state.read(cx).range(&text);
                    if !r.is_empty() {
                        // 札の余白は表示のためのもので、元の文にはない。
                        let mut copied = String::new();
                        let mut at = r.start;
                        for pad in copy_chips
                            .iter()
                            .flat_map(|c| [c.start, c.end - PAD.len_utf8()])
                            .filter(|i| r.contains(i))
                        {
                            copied.push_str(&text[at..pad]);
                            at = pad + PAD.len_utf8();
                        }
                        copied.push_str(&text[at..r.end]);
                        cx.write_to_clipboard(ClipboardItem::new_string(copied));
                        cx.stop_propagation();
                    }
                }
            }
        })
        .child(RichText {
            text,
            marks,
            chips,
            selected,
            caret: live,
            inner: Some(styled),
            p,
        })
        .into_any_element()
}

/// 整形済みの文字（コード・差分・ツールの出力）。折り返さないので、置く側で横にスクロールさせる。
pub(super) fn pre(
    id: &str,
    text: SharedString,
    marks: Marks,
    live: bool,
    w: &mut Window,
    cx: &mut App,
) -> AnyElement {
    div()
        .whitespace_nowrap()
        .child(selectable(id, text, marks, vec![], vec![], live, w, cx))
        .into_any_element()
}

/// 飾りのない文（考えた内容・失敗の理由）。折り返し、選択してコピーできる。
pub(super) fn plain(id: &str, text: SharedString, w: &mut Window, cx: &mut App) -> AnyElement {
    selectable(id, text, [].into(), vec![], vec![], false, w, cx)
}
fn line(id: &str, spans: &[Inline], w: &mut Window, cx: &mut App) -> AnyElement {
    let p = Colors::of(cx);
    let mut text = String::new();
    let mut marks = Vec::new();
    let mut chips = Vec::new();
    let mut chip_budget = CHIP_LIMIT * 2;
    let mut links = Vec::new();
    for s in spans {
        let (t, m) = match s {
            Inline::Image(i) => {
                text.push_str(&i.alt);
                continue;
            }
            Inline::Text { text, style } => (text, style),
        };
        let mut mark = Mark {
            bold: m.bold,
            italic: m.italic,
            strike: m.strike,
            ..Mark::default()
        };
        let link = m.href.as_ref().filter(|u| web_link(u));
        if link.is_some() {
            mark.color = Some(p.accent_ink);
            mark.underline = true;
        }
        let start = text.len();
        if m.code {
            mark.mono = true;
            // 長いコードは 1 文字ずつ位置を調べず、面だけを塗る。
            let cost = t.len() + 2; // include padding even for empty spans
            let chip = t.len() <= CHIP_LIMIT && cost <= chip_budget;
            if chip {
                chip_budget -= cost;
                text.push(PAD);
            } else {
                mark.bg = Some(p.raised);
            }
            let from = text.len();
            text.push_str(t);
            marks.push((from..text.len(), mark));
            if chip {
                text.push(PAD);
                chips.push(start..text.len());
            }
        } else {
            text.push_str(t);
            let mut at = start;
            // `@パス` と `/コマンド` は等幅にし、パスはアクセントで示す。
            let refs = if link.is_none() {
                references(t)
            } else {
                vec![]
            };
            for (r, file) in refs {
                let (a, b) = (start + r.start, start + r.end);
                if mark != Mark::default() && at < a {
                    marks.push((at..a, mark));
                }
                marks.push((
                    a..b,
                    Mark {
                        mono: true,
                        color: file.then_some(p.accent_ink),
                        ..mark
                    },
                ));
                at = b;
            }
            if mark != Mark::default() && at < text.len() {
                marks.push((at..text.len(), mark));
            }
        }
        if let Some(url) = link {
            links.push((start..text.len(), url.to_string()));
        }
    }
    selectable(id, text.into(), marks.into(), chips, links, false, w, cx)
}

fn rich_line(
    id: &str,
    spans: &[Inline],
    media: Option<(&Media, &Gallery)>,
    w: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let Some((m, g)) = media else {
        return line(id, spans, w, cx);
    };
    if !spans.iter().any(|s| matches!(s, Inline::Image(_))) {
        return line(&format!("{id}:0"), spans, w, cx);
    }
    let mut col = div().w_full().flex().flex_col().gap(px(8.));
    let mut i = 0;
    while i < spans.len() {
        let start = i;
        if !matches!(spans[i], Inline::Image(_)) {
            while i < spans.len() && !matches!(spans[i], Inline::Image(_)) {
                i += 1;
            }
            col = col.child(line(&format!("{id}:{start}"), &spans[start..i], w, cx));
            continue;
        }
        let width = w.use_keyed_state(
            SharedString::from(format!("tiles-width:{id}:{start}")),
            cx,
            |_, _| px(0.),
        );
        let available = *width.read(cx);
        let mut tiles = div()
            .when(available > px(0.), |d| d.w(available).max_w_full())
            .flex()
            .flex_wrap()
            .items_end()
            .gap(px(6.));
        while let Some(Inline::Image(image)) = spans.get(i) {
            tiles = tiles.child(
                if let Some(link) = g.http_link(image.index, format!("link:{id}:{i}")) {
                    link.into_any_element()
                } else {
                    m.tile(
                        &format!("md:{id}:{i}:{:p}", image.src.as_ptr()),
                        g.clone(),
                        image.index,
                        chat_media::TILE_ANSWER,
                        w,
                        cx,
                    )
                },
            );
            i += 1;
            if matches!(spans.get(i),Some(Inline::Text{text,..}) if text.trim().is_empty())
                && matches!(spans.get(i + 1), Some(Inline::Image(_)))
            {
                i += 1;
            }
        }
        // A virtual row is first measured without a definite flex width. Wrap at the painted
        // column width, not the min-content width of a single image.
        col = col.child(
            div()
                .w_full()
                .child(div().w_full().child(tiles))
                .on_children_prepainted(move |bounds, _, cx| {
                    if let [b] = bounds.as_slice()
                        && *width.read(cx) != b.size.width
                    {
                        width.update(cx, |v, cx| {
                            *v = b.size.width;
                            cx.notify()
                        })
                    }
                }),
        );
    }
    col.into_any_element()
}

// ── コードの色づけ ──────────────────────────────────────
pub(super) use super::syntax::{Lang, lang};
use super::syntax::{Token, tokenize};
fn token_mark(p: &Colors, token: Token) -> Mark {
    Mark {
        color: Some(token.color(p)),
        italic: token == Token::Comment,
        ..Mark::default()
    }
}
/// 色づけした範囲。`code` の先頭からの位置に `offset` を足して返す（差分の 1 行ずつに使う）。
pub(super) fn highlight(
    p: &Colors,
    code: &str,
    lang: Lang,
    offset: usize,
) -> Vec<(Range<usize>, Mark)> {
    if code.len() > HIGHLIGHT_LIMIT {
        return vec![];
    }
    tokenize(code, lang)
        .into_iter()
        .map(|(r, token)| (r.start + offset..r.end + offset, token_mark(p, token)))
        .collect()
}
struct Highlighted {
    text: SharedString,
    key: (Lang, bool),
    marks: Marks,
    lines: usize,
}
/// 色づけの結果を、同じ中身の間は覚えておく（描くたびに走査しない）。
fn highlighted(
    id: &str,
    code: &str,
    lang: Lang,
    w: &mut Window,
    cx: &mut App,
) -> (SharedString, Marks, usize) {
    let p = Colors::of(cx);
    let cache = w.use_keyed_state(SharedString::from(format!("syntax:{id}")), cx, |_, _| {
        Highlighted {
            text: SharedString::default(),
            lines: 0,
            key: (Lang::None, false),
            marks: Rc::new([]),
        }
    });
    if cache.read(cx).text.as_ref() != code || cache.read(cx).key != (lang, p.dark) {
        let next = Highlighted {
            text: code.to_owned().into(),
            lines: code.lines().count(),
            key: (lang, p.dark),
            marks: highlight(&p, code, lang, 0).into(),
        };
        cache.update(cx, |c, _| *c = next);
    }
    let c = cache.read(cx);
    (c.text.clone(), c.marks.clone(), c.lines)
}

// ── Markdown のブロック ─────────────────────────────────
/// コード・出力を載せる枠（css.mjs の out）。
pub(super) fn out_frame(p: &Colors) -> Div {
    div()
        .rounded(px(theme::R_ROW))
        .bg(p.raised)
        .border_1()
        .border_color(p.line)
        .overflow_hidden()
}
gpui::actions!(pimate, [ToggleCodeDisclosure]);
const CODE_PREVIEW_LINES: usize = 20;
fn code_preview(text: &str, lines: usize) -> Option<&str> {
    if lines <= markdown::CODE_PREVIEW_LIMIT {
        return None;
    }
    let (end, _) = text.match_indices('\n').nth(CODE_PREVIEW_LINES - 1)?;
    Some(&text[..end])
}
fn code_block(
    id: &str,
    control: Option<&markdown::BlockControl>,
    text: &str,
    language: Option<&str>,
    w: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let p = Colors::of(cx);
    let (shown, marks, lines) = highlighted(id, text, language.map_or(Lang::None, lang), w, cx);
    let copied = shown.clone();
    let menu = shown.clone();
    let disclosure = control.and_then(|c| c.disclosure.clone()).or_else(|| {
        (lines > markdown::CODE_PREVIEW_LIMIT).then(|| {
            w.use_keyed_state(
                SharedString::from(format!("long-code:{id}")),
                cx,
                |_, cx| {
                    (
                        cx.focus_handle().tab_stop(true),
                        Rc::<std::cell::Cell<bool>>::default(),
                    )
                },
            )
            .read(cx)
            .clone()
        })
    });
    let expanded = disclosure.as_ref().is_some_and(|(_, v)| v.get());
    let (shown, marks) = if !expanded && let Some(preview) = code_preview(&shown, lines) {
        let (excerpt, marks, _) = highlighted(
            &format!("preview:{id}"),
            preview,
            language.map_or(Lang::None, lang),
            w,
            cx,
        );
        (excerpt, marks)
    } else {
        (shown, marks)
    };
    context::on_right_click(
        out_frame(&p)
            .child(
                div()
                    .h(px(30.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .pl(px(11.))
                    .pr(px(5.))
                    .border_b_1()
                    .border_color(p.line)
                    .mono()
                    .f(11.5, 18.)
                    .text_color(p.ink3)
                    .children(language.map(str::to_owned))
                    .when_some(disclosure, |d, (focus, toggle)| {
                        d.child(format!("{lines} 行")).child(
                            Button::new(SharedString::from(format!("code-open:{id}")))
                                .persistent_focus(focus.clone())
                                .debug_selector(|| "code-disclosure".into())
                                .small()
                                .link()
                                .label(if expanded {
                                    "折り畳む"
                                } else {
                                    "すべて表示"
                                })
                                .on_click(move |_, w, cx| {
                                    // Clicks leave focus in the composer; notify the button’s own transcript.
                                    focus.dispatch_action(&ToggleCodeDisclosure, w, cx);
                                    toggle.set(!toggle.get());
                                    w.refresh();
                                }),
                        )
                    })
                    .child(div().flex_1())
                    .child(
                        Button::new(SharedString::from(format!("copy-code:{id}")))
                            .when_some(control, |b, c| b.persistent_focus(c.focus.clone()))
                            .ghost()
                            .h(px(24.))
                            .px(px(6.))
                            .f(11.5, 18.)
                            .lead("copy")
                            .label("コピー")
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(copied.to_string()))
                            }),
                    ),
            )
            .child(
                div()
                    .id(SharedString::from(format!("code-scroll:{id}")))
                    .when_some(control, |d, c| d.track_scroll(&c.scroll))
                    .flex()
                    .overflow_x_scroll()
                    .map(|mut d| {
                        // GPUI otherwise converts vertical wheel motion to horizontal scrolling.
                        d.style().restrict_scroll_to_axis = Some(true);
                        d
                    })
                    .px(px(11.))
                    .py(px(9.))
                    .mono()
                    .f(12., 20.)
                    .text_color(p.ink)
                    .child(div().flex_none().child(pre(id, shown, marks, false, w, cx))),
            )
            .when(lines > markdown::CODE_PREVIEW_LIMIT, |d| {
                d.child(
                    p.caption(if expanded {
                        "長い行は横にスクロールできます".to_owned()
                    } else {
                        format!("先頭 {CODE_PREVIEW_LINES} 行 · 長い行は横にスクロールできます")
                    })
                    .px(px(11.))
                    .py(px(4.)),
                )
            }),
        move |m| m.item(context::copy("コードをコピー", menu.to_string())),
    )
    .into_any_element()
}
pub(crate) fn block(
    parent: &str,
    b: &Block,
    control: Option<&markdown::BlockControl>,
    viewer: Option<&Entity<Viewer>>,
    media: Option<(&Media, &Gallery)>,
    w: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let p = Colors::of(cx);
    let id = format!("{parent}/{}", b.id);
    let col = div().flex().flex_col().min_w_0();
    match &b.content {
        Content::Paragraph(s) => rich_line(&id, s, media, w, cx),
        Content::Heading { level, spans } => col
            .w6()
            .pt(px(4.))
            .map(|d| match *level {
                1 => d.f(18., 26.),
                2 => d.f(16., 24.),
                _ => d,
            })
            .child(rich_line(&id, spans, media, w, cx))
            .into_any_element(),
        Content::Rule => div().h(px(1.)).my(px(4.)).bg(p.line).into_any_element(),
        Content::Code { text, language } => {
            code_block(&id, control, text, language.as_deref(), w, cx)
        }
        Content::Quote(children) => col
            .gap(px(6.))
            .pl(px(12.))
            .border_l_2()
            .border_color(p.line_strong)
            .text_color(p.ink2)
            .children(
                children
                    .iter()
                    .map(|c| block(&id, c, None, viewer, media, w, cx)),
            )
            .into_any_element(),
        Content::Item { children, .. } => col
            .gap(px(2.))
            .children(
                children
                    .iter()
                    .map(|c| block(&id, c, None, viewer, media, w, cx)),
            )
            .into_any_element(),
        Content::List { start, items } => col
            .gap(px(2.))
            .pl(px(4.))
            .children(items.iter().enumerate().map(|(i, c)| {
                let mark = match c.content {
                    Content::Item {
                        checked: Some(done),
                        ..
                    } => div()
                        .mt(px(5.))
                        .size(px(14.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(3.))
                        .map(|d| {
                            if done {
                                d.bg(p.accent).child(icon("check", 10., p.on_accent))
                            } else {
                                d.border(px(1.5)).border_color(p.ink4)
                            }
                        }),
                    _ => match start {
                        Some(n) => div()
                            .text_color(p.ink3)
                            .child(format!("{}.", u64::from(*n) + i as u64)),
                        None => div().text_color(p.ink4).child("–"),
                    },
                };
                div()
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .child(mark.flex_none())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(block(&id, c, None, viewer, media, w, cx)),
                    )
            }))
            .into_any_element(),
        Content::Table(t) => {
            let cached = w.use_keyed_state(
                SharedString::from(format!("table-data:{id}")),
                cx,
                |_, _| TableData::new(t),
            );
            if cached.read(cx).table.as_ref() != t {
                cached.update(cx, |data, _| *data = TableData::new(t));
            }
            let data = cached.read(cx).clone();
            let mode = TableMode::inline(data.table.rows.len(), viewer.is_some());
            col.gap(px(4.))
                .when_some(viewer, |c, viewer| {
                    let viewer = viewer.clone();
                    let t = data.clone();
                    let g = media.map(|(_, g)| g.clone());
                    c.child(
                        Button::new(SharedString::from(format!("expand:{id}")))
                            .when_some(control, |b, c| b.persistent_focus(c.focus.clone()))
                            .link()
                            .muted()
                            .lead("expand")
                            .label(if let TableMode::Preview(rows) = mode {
                                format!(
                                    "表を開く · 全 {} 行（先頭 {rows} 行を表示）",
                                    t.table.rows.len()
                                )
                            } else {
                                "表を開く".to_owned()
                            })
                            .debug_selector(|| "open-markdown-table".into())
                            .on_click(move |_, _, cx| {
                                viewer.update(cx, |v, cx| {
                                    v.table = Some((t.clone(), g.clone()));
                                    cx.notify()
                                })
                            }),
                    )
                })
                .child(table(
                    &id,
                    &data,
                    control.map(|c| &c.scroll),
                    mode,
                    media,
                    w,
                    cx,
                ))
                .into_any_element()
        }
    }
}

#[derive(Clone)]
pub(crate) struct TableData {
    pub table: Rc<pimate_markdown::Table>,
    natural: Rc<[u64]>,
    linked: Rc<[bool]>,
}
impl TableData {
    fn new(t: &pimate_markdown::Table) -> Self {
        let mut natural = vec![0; t.header.len()];
        for row in std::iter::once(&t.header).chain(&t.rows) {
            natural.resize(natural.len().max(row.len()), 0);
            for (n, cell) in natural.iter_mut().zip(row) {
                *n = (*n).max(pimate_markdown::cell_width(cell));
            }
        }
        Self {
            table: Rc::new(t.clone()),
            natural: natural.into(),
            linked: (0..=t.rows.len())
                .step_by(GROUP)
                .map(|start| {
                    (start..(start + GROUP).min(t.rows.len() + 1)).any(|r| {
                        (if r == 0 { &t.header } else { &t.rows[r - 1] })
                            .iter()
                            .any(|cell| crate::markdown::linked(cell))
                    })
                })
                .collect(),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TableMode {
    All,
    Preview(usize),
    Viewer,
}
impl TableMode {
    fn inline(rows: usize, can_open: bool) -> Self {
        if can_open && rows > 25 {
            Self::Preview(10)
        } else {
            Self::All
        }
    }
}
pub(crate) fn table(
    id: &str,
    data: &TableData,
    offset: Option<&ScrollHandle>,
    mode: TableMode,
    media: Option<(&Media, &Gallery)>,
    w: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let p = Colors::of(cx);
    let measured = w.use_keyed_state(
        SharedString::from(format!("table-width:{id}")),
        cx,
        |_, _| px(0.),
    );
    let available = f32::from(*measured.read(cx));
    let natural = &data.natural;
    // 幅の計算はセルの余白を左右 8px と見ている。ここは 12px なので、その差を列ごとに足す。
    const EXTRA: f32 = 8.;
    let widths = pimate_markdown::table_widths(
        natural,
        (available - 2. - EXTRA * natural.len() as f32).max(0.) as f64,
        f32::from(w.rem_size()) as f64 / 16.,
    );
    let cache = w.use_keyed_state(
        SharedString::from(format!("table-rows:{id}")),
        cx,
        |_, _| (data.table.clone(), Vec::<Measurement>::new(), -1.),
    );
    let heights = cache.update(cx, |(source, heights, width), _| {
        if !Rc::ptr_eq(source, &data.table) || *width != available {
            *source = data.table.clone();
            *width = available;
            *heights = (0..(data.table.rows.len() + 1).div_ceil(GROUP))
                .map(|_| Measurement::default())
                .collect();
        }
        heights.clone()
    });
    let row_count = if let TableMode::Preview(rows) = mode {
        1 + rows // header + preview body
    } else {
        data.table.rows.len() + 1
    };
    let grid_width: f32 = widths.iter().map(|n| *n as f32 + EXTRA).sum();
    let render_row = move |id: &str,
                           t: &pimate_markdown::Table,
                           r: usize,
                           widths: &[f64],
                           media: Option<(&Media, &Gallery)>,
                           w: &mut Window,
                           cx: &mut App| {
        let row = if r == 0 { &t.header } else { &t.rows[r - 1] };
        div()
            .flex()
            .map(|v| {
                if r == 0 {
                    v.bg(p.raised)
                        .rounded_t(px(theme::R_ROW - 1.))
                        .f(12., 18.)
                        .w6()
                        .text_color(p.ink2)
                } else {
                    v.f13().text_color(p.ink).border_t_1().border_color(p.line)
                }
            })
            .children(row.iter().enumerate().map(|(k, s)| {
                div()
                    .flex_none()
                    .w(px(widths[k] as f32 + EXTRA))
                    .px(px(12.))
                    .py(px(7.))
                    .child(rich_line(&format!("{id}/{r}/{k}"), s, media, w, cx))
            }))
    };
    let scroll = div()
        .flex()
        .flex_col()
        .min_w_0()
        .id(SharedString::from(format!("table:{id}")))
        .when_some(offset, |d, offset| d.track_scroll(offset))
        .overflow_x_scroll()
        .border_1()
        .border_color(p.line)
        .rounded(px(theme::R_ROW))
        .when(mode == TableMode::Viewer, |d| {
            d.flex_1()
                .min_h_0()
                .child(div().flex_none().min_w(px(grid_width)).child(render_row(
                    id,
                    &data.table,
                    0,
                    &widths,
                    media,
                    w,
                    cx,
                )))
        })
        .child(
            div()
                .id(SharedString::from(format!("body:{id}")))
                .flex_none()
                .min_w(px(grid_width))
                .when(mode == TableMode::Viewer, |d| {
                    d.flex_1().min_h_0().overflow_y_scroll()
                })
                .children(
                    heights
                        .iter()
                        .take(row_count.div_ceil(GROUP))
                        .enumerate()
                        .map(|(i, h)| {
                            let t = data.table.clone();
                            let id = id.to_owned();
                            let media = media.map(|(m, g)| (m.clone(), g.clone()));
                            let widths = widths.clone();
                            let render = move |w: &mut Window, cx: &mut App| {
                                let media = media.as_ref().map(|(m, g)| (m, g));
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .children(
                                        ((i * GROUP).max(usize::from(mode == TableMode::Viewer))
                                            ..((i + 1) * GROUP).min(row_count))
                                            .map(|r| render_row(&id, &t, r, &widths, media, w, cx)),
                                    )
                                    .into_any_element()
                            };
                            h.render(heights.len() > 1 && !data.linked[i], render)
                        }),
                ),
        )
        .w_full();
    div()
        .w_full()
        .min_w_0()
        .when(mode == TableMode::Viewer, |d| d.h_full().flex().flex_col())
        .child(scroll)
        .on_children_prepainted(move |bounds, _, cx| {
            if let Some(b) = bounds.first()
                && *measured.read(cx) != b.size.width
            {
                measured.update(cx, |v, cx| {
                    *v = b.size.width;
                    cx.notify()
                });
            }
        })
        .into_any_element()
}

// ── 差分 ────────────────────────────────────────────────
#[derive(Clone, Copy, PartialEq)]
enum DiffRow {
    Context,
    Added,
    Removed,
    Hunk,
}
struct DiffView {
    patch: String,
    key: (Lang, bool, usize),
    text: SharedString,
    marks: Marks,
    rows: Rc<[DiffRow]>,
    total: usize,
}
/// 色づけ（文字の色）の上に、語の強調（面の色）を重ねる。どちらも並び順で重ならない範囲。
fn layer(
    base: Vec<(Range<usize>, Mark)>,
    over: &[(Range<usize>, Hsla)],
) -> Vec<(Range<usize>, Mark)> {
    if over.is_empty() {
        return base;
    }
    let mut cuts: Vec<usize> = base
        .iter()
        .map(|(r, _)| r)
        .chain(over.iter().map(|(r, _)| r))
        .flat_map(|r| [r.start, r.end])
        .collect();
    cuts.sort_unstable();
    cuts.dedup();
    let (mut a, mut b) = (base.iter().peekable(), over.iter().peekable());
    let mut out = Vec::new();
    for pair in cuts.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        while a.peek().is_some_and(|(r, _)| r.end <= from) {
            a.next();
        }
        while b.peek().is_some_and(|(r, _)| r.end <= from) {
            b.next();
        }
        let mut mark = a
            .peek()
            .filter(|(r, _)| r.start <= from)
            .map(|(_, m)| *m)
            .unwrap_or_default();
        mark.bg = b.peek().filter(|(r, _)| r.start <= from).map(|(_, c)| *c);
        if mark != Mark::default() {
            out.push((from..to, mark));
        }
    }
    out
}
fn diff_view(p: &Colors, patch: &str, lang: Lang, limit: usize) -> DiffView {
    let parsed = state::review::Patch::parse(patch);
    let total = parsed.hunks.iter().map(|h| h.lines.len()).sum();
    let mut text = String::new();
    let mut rows = Vec::new();
    let mut marks = Vec::new();
    let mut emphasis: Vec<(Range<usize>, Hsla)> = Vec::new();
    // 削除の並びのあとに追加の並びが続くとき、同じ順番の行を組にして語を比べる。
    let mut removed: Vec<Range<usize>> = Vec::new();
    'hunks: for (n, hunk) in parsed.hunks.iter().enumerate() {
        if n > 0 {
            let start = text.len();
            text.push_str(hunk.header);
            text.push('\n');
            marks.push((
                start..text.len() - 1,
                Mark {
                    color: Some(p.ink3),
                    ..Mark::default()
                },
            ));
            rows.push(DiffRow::Hunk);
        }
        removed.clear();
        let mut paired = 0;
        for l in &hunk.lines {
            if rows.len() >= limit {
                break 'hunks;
            }
            let start = text.len();
            text.push_str(l.text);
            let range = start..text.len();
            text.push('\n');
            marks.extend(highlight(p, l.text, lang, start));
            rows.push(match (l.old, l.new) {
                (Some(_), None) => {
                    if paired > 0 {
                        removed.clear();
                        paired = 0;
                    }
                    removed.push(range);
                    DiffRow::Removed
                }
                (None, Some(_)) => {
                    if let Some(old) = removed.get(paired) {
                        if let Some((a, b)) =
                            super::diff_view::word_diff(&text[old.clone()], &text[range.clone()])
                        {
                            for a in a {
                                emphasis.push((old.start + a.start..old.start + a.end, p.del_hl));
                            }
                            for b in b {
                                emphasis.push((start + b.start..start + b.end, p.add_hl));
                            }
                        }
                        paired += 1;
                    }
                    DiffRow::Added
                }
                _ => {
                    removed.clear();
                    paired = 0;
                    DiffRow::Context
                }
            });
        }
    }
    if text.ends_with('\n') {
        text.pop();
    }
    emphasis.sort_by_key(|(r, _)| r.start);
    DiffView {
        patch: patch.to_owned(),
        key: (lang, p.dark, limit),
        text: text.into(),
        marks: layer(marks, &emphasis).into(),
        rows: rows.into(),
        total,
    }
}
/// その場の差分（css.mjs の diff）。追加＝青・削除＝コーラルの面と左の縦線、語の強調、コードの色づけ。
/// コードは 1 つの文字として置くので、行をまたいで選択・コピーできる（記号の列は含まない）。
/// 返す数は (全体の行数, 表示した行数)。`limit` 行を超える分は出さない。
pub(super) fn diff(
    id: &str,
    patch: &str,
    path: &str,
    limit: usize,
    w: &mut Window,
    cx: &mut App,
) -> (AnyElement, usize, usize) {
    let p = Colors::of(cx);
    let lang = lang(path);
    let cache = w.use_keyed_state(SharedString::from(format!("diff:{id}")), cx, |_, _| {
        diff_view(&p, "", Lang::None, 0)
    });
    if cache.read(cx).patch != patch || cache.read(cx).key != (lang, p.dark, limit) {
        let next = diff_view(&p, patch, lang, limit);
        cache.update(cx, |c, _| *c = next);
    }
    let view = cache.read(cx);
    let (text, marks, rows, total) = (
        view.text.clone(),
        view.marks.clone(),
        view.rows.clone(),
        view.total,
    );
    let shown = rows.iter().filter(|r| **r != DiffRow::Hunk).count();
    let row = px(20.);
    let element = div()
        .id(SharedString::from(format!("diff-scroll:{id}")))
        .flex()
        .overflow_x_scroll()
        .py(px(4.))
        .mono()
        .f(12., 20.)
        .text_color(p.ink)
        .child(
            div()
                .relative()
                .flex()
                .flex_none()
                .min_w_full()
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .flex()
                        .flex_col()
                        .children(rows.iter().map(|kind| {
                            let line = div().h(row).flex_none();
                            match kind {
                                DiffRow::Added => {
                                    line.bg(p.add_bg).border_l_2().border_color(p.add_bar)
                                }
                                DiffRow::Removed => {
                                    line.bg(p.del_bg).border_l_2().border_color(p.del_bar)
                                }
                                DiffRow::Hunk => line.bg(p.sunken),
                                DiffRow::Context => line,
                            }
                        })),
                )
                .child(
                    div()
                        .w(px(18.))
                        .ml(px(4.))
                        .flex_none()
                        .flex()
                        .flex_col()
                        .children(rows.iter().map(|kind| {
                            let sign = div().h(row).flex().justify_center();
                            match kind {
                                DiffRow::Added => sign.text_color(p.add_ink).child("+"),
                                DiffRow::Removed => sign.text_color(p.del_ink).child("−"),
                                _ => sign,
                            }
                        })),
                )
                .child(
                    div()
                        .flex_none()
                        .pr(px(12.))
                        .child(pre(id, text, marks, false, w, cx)),
                ),
        )
        .into_any_element();
    (element, total, shown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::core::prelude::v1::test;
    #[test]
    fn code_preview_begins_at_41_lines_and_shows_the_first_20() {
        let mut code = "let 値 = 1;\n".repeat(40);
        assert_eq!(code_preview(&code, code.lines().count()), None);
        code.push_str("// 最終行");
        let preview = code_preview(&code, code.lines().count()).unwrap();
        assert_eq!(preview.lines().count(), 20);
        assert!(code.starts_with(preview));
    }
    #[test]
    fn table_preview_begins_at_26_body_rows_and_shows_the_first_10() {
        assert!(matches!(TableMode::inline(25, true), TableMode::All));
        assert!(matches!(
            TableMode::inline(26, true),
            TableMode::Preview(10)
        ));
        assert!(matches!(TableMode::inline(26, false), TableMode::All));
    }
    #[test]
    fn only_web_links() {
        for s in ["https://example.org", "HtTp://localhost"] {
            assert!(web_link(s));
        }
        for s in ["file:///x", "javascript:alert(1)", "HTTPS://", "/local"] {
            assert!(!web_link(s));
        }
    }
    #[test]
    fn references_ignore_addresses_and_keep_unicode_byte_ranges() {
        let text = "@場所/名.rs と /help user@example.org https://a/b /src/file";
        assert_eq!(
            references(text)
                .into_iter()
                .map(|(r, file)| (&text[r], file))
                .collect::<Vec<_>>(),
            [("@場所/名.rs", true), ("/help", false)]
        );
    }
    #[test]
    fn keywords_are_sorted_for_the_lookup() {
        use super::super::syntax::KEYWORDS;
        assert!(KEYWORDS.windows(2).all(|w| w[0] < w[1]), "{KEYWORDS:?}");
    }
    #[test]
    fn tokens_follow_the_language_and_keep_unicode_byte_ranges() {
        let code = "export const 名前 = `Hello, ${name}!`; // 挨拶\nreturn 0.25 + n.max(1);";
        let tokens: Vec<_> = tokenize(code, lang("src/greet.ts"))
            .into_iter()
            .map(|(r, t)| (&code[r], t))
            .collect();
        assert_eq!(
            tokens,
            [
                ("export", Token::Keyword),
                ("const", Token::Keyword),
                ("`Hello, ${name}!`", Token::Text),
                ("// 挨拶", Token::Comment),
                ("return", Token::Keyword),
                ("0.25", Token::Number),
                ("1", Token::Number),
            ]
        );
        // シェルのコメント、CSS の at-rule と単位つきの数値、Rust のライフタイム。
        let of = |code: &'static str, name| {
            tokenize(code, lang(name))
                .into_iter()
                .map(|(r, t)| (&code[r], t))
                .collect::<Vec<_>>()
        };
        assert_eq!(of("npm ci # 'x'", "sh"), [("# 'x'", Token::Comment)]);
        assert_eq!(
            of("@media (max-width: 768px) { /* a */ }", "css"),
            [
                ("@media", Token::Keyword),
                ("768px", Token::Number),
                ("/* a */", Token::Comment)
            ]
        );
        assert_eq!(
            of("fn f<'a>(x: &'a str) -> char { 'x' }", "rs"),
            [("fn", Token::Keyword), ("'x'", Token::Text)]
        );
        assert_eq!(
            of("-old\n+new\n ctx\n@@ -1 +1 @@", "diff"),
            [
                ("-old", Token::Removed),
                ("+new", Token::Added),
                ("@@ -1 +1 @@", Token::Comment)
            ]
        );
        assert_eq!(
            of("fn f(x: impl Send + 'static) -> bool { true }", "rs").last(),
            Some(&("true", Token::Keyword))
        );
        assert_eq!(of("'界'", "rs"), [("'界'", Token::Text)]);
        assert!(tokenize("let x = 1;", lang("unknown")).is_empty());
    }
    #[test]
    fn cpp_digit_separators_do_not_hide_the_following_comment() {
        let code = "auto n = 1'000 + 0xFA'CE; char c = 'A'; // 件数";
        for name in ["c++", "src/count.cpp"] {
            let tokens: Vec<_> = tokenize(code, lang(name))
                .into_iter()
                .map(|(r, t)| (&code[r], t))
                .collect();
            assert_eq!(
                tokens,
                [
                    ("1'000", Token::Number),
                    ("0xFA'CE", Token::Number),
                    ("'A'", Token::Text),
                    ("// 件数", Token::Comment)
                ]
            );
        }
    }
    #[test]
    fn quotes_are_local_to_their_line_except_backticks() {
        let code = "\"a\\\"b\" \"未完了\\\n12 `複数\n行`";
        let tokens: Vec<_> = tokenize(code, Lang::Slash)
            .into_iter()
            .map(|(r, t)| (&code[r], t))
            .collect();
        assert_eq!(
            tokens,
            [
                ("\"a\\\"b\"", Token::Text),
                ("12", Token::Number),
                ("`複数\n行`", Token::Text)
            ]
        );
        assert_eq!(
            tokenize("return'x'", Lang::Slash),
            [(0..6, Token::Keyword), (6..9, Token::Text)]
        );
        let packed = "[\"x\",\"y\"],".repeat(6000);
        assert_eq!(tokenize(&packed, Lang::Slash).len(), 12000);
    }
    #[test]
    fn word_emphasis_marks_only_the_changed_middle_of_similar_lines() {
        let (old, new) = (
            "  return `Hello, ${name}!`;",
            "  const s = `Hello, ${name}!`;",
        );
        let (a, b) = super::super::diff_view::word_diff(old, new).unwrap();
        assert_eq!(
            (&old[a[0].clone()], &new[b[0].clone()]),
            ("return", "const s =")
        );
        let (old, new) = (
            "export function greet(name: string) {",
            "export function greet(",
        );
        let (a, b) = super::super::diff_view::word_diff(old, new).unwrap();
        assert_eq!(&old[a[0].clone()], "name: string) {");
        assert!(b.is_empty());
        assert_eq!(super::super::diff_view::word_diff("alpha", "omega"), None);
        // 日本語でも文字の境界で切る。
        let (a, b) = super::super::diff_view::word_diff("値は一です", "値は二です").unwrap();
        assert_eq!(
            (&"値は一です"[a[0].clone()], &"値は二です"[b[0].clone()]),
            ("一", "二")
        );
    }
    #[test]
    fn diff_pairs_removed_and_added_lines_and_stops_at_the_limit() {
        let patch = "@@ -1,3 +1,4 @@\n-let a = 1;\n-let b = 2;\n+let a = 10;\n+let b = 2;\n+let c = 3;\n ctx\n";
        let p = Colors::new(false);
        let view = diff_view(&p, patch, lang("x.ts"), 100);
        assert_eq!(view.total, 6);
        assert_eq!(
            view.text.as_ref(),
            "let a = 1;\nlet b = 2;\nlet a = 10;\nlet b = 2;\nlet c = 3;\nctx"
        );
        let emphasized: Vec<_> = view
            .marks
            .iter()
            .filter_map(|(r, m)| m.bg.map(|bg| (&view.text[r.clone()], bg)))
            .collect();
        assert_eq!(emphasized, [("1", p.del_hl), ("10", p.add_hl)]);
        // 範囲は並び順で重ならない（RichText の前提）。
        assert!(view.marks.windows(2).all(|w| w[0].0.end <= w[1].0.start));
        let cut = diff_view(&p, patch, lang("x.ts"), 2);
        assert_eq!((cut.total, cut.rows.len()), (6, 2));
    }
    #[gpui::test]
    fn reparsed_markup_never_retargets_the_selection(cx: &mut gpui::TestAppContext) {
        let plain = |source| pimate_markdown::parse(source, false).blocks[0].plain_text();
        cx.update(|cx| {
            let mut sel = Selection {
                focus: cx.focus_handle(),
                anchor: 7,
                end: 2,
                displayed: plain("**alpha beta").into(),
            };
            // Plain appends keep the selection.
            sel.reconcile(&plain("**alpha beta gamma").into());
            assert_eq!(&sel.displayed[sel.range(&sel.displayed)], "alpha");
            // Closing the markup shifts the text before the selection: drop, never copy "pha b".
            sel.reconcile(&plain("**alpha beta gamma**").into());
            assert!(sel.range(&sel.displayed).is_empty());
            // A selected word that becomes a link target must not jump to a new label with the same text.
            let shown: SharedString = plain("[doc](https://old.example").into();
            let at = shown.find("old").unwrap();
            let mut sel = Selection {
                focus: cx.focus_handle(),
                anchor: at,
                end: at + 3,
                displayed: shown,
            };
            assert_eq!(&sel.displayed[sel.range(&sel.displayed)], "old");
            sel.reconcile(&plain("[doc](https://old.example) [old](https://new.example)").into());
            assert!(sel.range(&sel.displayed).is_empty());
        });
    }
    #[gpui::test]
    fn adjacent_images_share_a_row_until_the_column_is_too_narrow(cx: &mut gpui::TestAppContext) {
        struct Tiles(pimate_markdown::Document, f32);
        impl Render for Tiles {
            fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let doc = &self.0;
                let Content::Paragraph(spans) = &doc.blocks[0].content else {
                    panic!()
                };
                let m = Media {
                    page: crate::state::dummy_page(),
                    files: true,
                    viewer: w.use_state(cx, |_, _| Default::default()),
                };
                let g = Gallery::markdown(&m.page, "a", doc.images.clone().into());
                div().size_full().child(
                    div()
                        .w(px(self.1))
                        .min_w_0()
                        .debug_selector(|| "tile-parent".into())
                        .child(rich_line("tiles", spans, Some((&m, &g)), w, cx)),
                )
            }
        }
        cx.update(gpui_component::init);
        let (view, w) = cx.add_window_view(|_, _| {
            Tiles(
                pimate_markdown::parse("![a](a.png) ![b](b.png)", true),
                760.,
            )
        });
        for (width, same_row) in [(760., true), (240., false)] {
            view.update(w, |v, cx| {
                v.1 = width;
                cx.notify();
            });
            w.run_until_parked();
            assert_eq!(w.debug_bounds("tile-parent").unwrap().size.width, px(width));
            let a = w.debug_bounds("gallery-tile-0").unwrap();
            let b = w.debug_bounds("gallery-tile-1").unwrap();
            assert_eq!(a.top() == b.top(), same_row, "{a:?}, {b:?}");
        }
    }
    #[gpui::test]
    fn selected_prefix_copies_after_image_appends(cx: &mut gpui::TestAppContext) {
        struct Text(String);
        impl Render for Text {
            fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let doc = pimate_markdown::parse(&self.0, true);
                let Content::Paragraph(spans) = &doc.blocks[0].content else {
                    panic!()
                };
                let media = Media {
                    page: crate::state::dummy_page(),
                    files: true,
                    viewer: w.use_state(cx, |_, _| Default::default()),
                };
                let gallery = Gallery::markdown(&media.page, "a", doc.images.into());
                rich_line("answer", spans, Some((&media, &gallery)), w, cx)
            }
        }
        cx.update(gpui_component::init);
        let (v, w) = cx.add_window_view(|_, _| Text("stable paragraph".into()));
        let a = point(px(1.), px(8.));
        let b = point(px(39.), px(8.));
        w.simulate_mouse_down(a, MouseButton::Left, Default::default());
        w.simulate_mouse_move(b, MouseButton::Left, Default::default());
        w.simulate_mouse_up(b, MouseButton::Left, Default::default());
        let copy = if cfg!(target_os = "macos") {
            "cmd-c"
        } else {
            "ctrl-c"
        };
        w.simulate_keystrokes(copy);
        let first = w
            .update(|_, cx| cx.read_from_clipboard())
            .and_then(|c| c.text())
            .unwrap();
        assert!(!first.is_empty() && "stable paragraph".starts_with(&first));
        w.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string("not copied".into())));
        v.update(w, |v, cx| {
            v.0.push_str(" ![plot](http://example.org/image.png)");
            cx.notify()
        });
        w.run_until_parked();
        w.simulate_keystrokes(copy);
        assert_eq!(cx.read_from_clipboard().and_then(|c| c.text()), Some(first));
    }
    #[gpui::test]
    fn inline_code_is_padded_on_screen_but_copied_as_written(cx: &mut gpui::TestAppContext) {
        struct Text;
        impl Render for Text {
            fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let doc = pimate_markdown::parse("a `b` c\u{2004}d", false);
                let Content::Paragraph(spans) = &doc.blocks[0].content else {
                    panic!()
                };
                line("code", spans, w, cx)
            }
        }
        cx.update(gpui_component::init);
        let (_, w) = cx.add_window_view(|_, _| Text);
        let (a, b) = (point(px(1.), px(8.)), point(px(400.), px(8.)));
        w.simulate_mouse_down(a, MouseButton::Left, Default::default());
        w.simulate_mouse_move(b, MouseButton::Left, Default::default());
        w.simulate_mouse_up(b, MouseButton::Left, Default::default());
        w.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-c"
        } else {
            "ctrl-c"
        });
        assert_eq!(
            cx.read_from_clipboard().and_then(|c| c.text()).as_deref(),
            Some("a b c\u{2004}d")
        );
    }
    #[gpui::test]
    fn output_caret_ticks_only_when_end_is_uncovered(cx: &mut gpui::TestAppContext) {
        struct Output {
            renders: usize,
            scroll: ScrollHandle,
            cover: Option<Hsla>,
            radius: Pixels,
        }
        impl Render for Output {
            fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                self.renders += 1;
                div()
                    .relative()
                    .size_full()
                    .child(
                        div()
                            .id("viewport")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(pre(
                                "probe",
                                ("line\n".repeat(50) + "tail").into(),
                                [].into(),
                                true,
                                w,
                                cx,
                            )),
                    )
                    .when_some(self.cover, |d, color| {
                        d.child(
                            div()
                                .absolute()
                                .inset_0()
                                .occlude()
                                .rounded(self.radius)
                                .bg(color),
                        )
                    })
            }
        }
        cx.update(gpui_component::init);
        struct Host(Entity<Output>, Entity<ui::SpinnerClock>);
        impl Render for Host {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .child(
                        AnyView::from(self.0.clone())
                            .cached(StyleRefinement::default().size_full()),
                    )
                    .child(self.1.clone())
            }
        }
        let (host, w) = cx.add_window_view(|w, cx| {
            Host(
                cx.new(|_| Output {
                    renders: 0,
                    scroll: ScrollHandle::new(),
                    cover: None,
                    radius: px(0.),
                }),
                cx.new(|cx| ui::SpinnerClock::new(true, w, cx)),
            )
        });
        let (root, clock) = host.read_with(w, |h, _| (h.0.clone(), h.1.clone()));
        w.update(|w, _| w.activate_window());
        w.simulate_resize(size(px(200.), px(100.)));
        w.run_until_parked();
        let tick = |w: &mut gpui::VisualTestContext| {
            w.executor()
                .advance_clock(std::time::Duration::from_millis(500));
            w.run_until_parked();
            clock.read_with(w, |c, _| c.phase)
        };
        let initial = tick(w);
        assert_eq!(tick(w), initial);
        root.update(w, |r, cx| {
            r.scroll.scroll_to_bottom();
            cx.notify();
        });
        w.run_until_parked();
        let renders = root.read_with(w, |r, _| r.renders);
        assert_ne!(
            tick(w),
            initial,
            "the heading is not needed to drive the caret"
        );
        assert_eq!(renders, root.read_with(w, |r, _| r.renders));
        w.deactivate_window();
        let paused = tick(w);
        assert_eq!(tick(w), paused);
        w.update(|w, _| w.activate_window());
        w.run_until_parked();
        assert_ne!(tick(w), paused);

        root.update(w, |r, cx| {
            r.cover = Some(gpui::white());
            cx.notify();
        });
        w.run_until_parked();
        let hidden = tick(w);
        assert_eq!(tick(w), hidden);
        root.update(w, |r, cx| {
            r.radius = px(16.);
            cx.notify()
        });
        w.run_until_parked();
        assert_eq!(
            tick(w),
            hidden,
            "the straight bottom edge of a rounded panel is opaque"
        );
        root.update(w, |r, cx| {
            r.radius = px(50.);
            cx.notify()
        });
        w.run_until_parked();
        assert_ne!(tick(w), hidden, "the rounded edge is not guaranteed opaque");
        let hidden = tick(w);
        root.update(w, |r, cx| {
            r.radius = px(0.);
            r.cover = Some(gpui::transparent_black());
            cx.notify();
        });
        w.run_until_parked();
        assert_ne!(tick(w), hidden, "a transparent event blocker is not opaque");
    }
}
