//! 差分の表示（mock の `Review`・css.mjs の「差分」）。パッチの解析は `state::review::Patch` に任せ、
//! ここは表示用の行の並び・語単位の強調・コードの色づけ・1 行の描画だけを持つ。
//!
//! - [`Model::build`] は背景のスレッドで呼ぶ。描くのは見えている行だけ（[`File::row_at`]・[`File::top`]）。
//! - [`syntax`]・[`word_diff`]・[`plus_minus`]・[`line`] は Review に依存しないので、
//!   会話の中の差分でもそのまま使える。
use super::*;
use state::review::{ChangedFile, Patch, Review};
use std::ops::Range;

/// コードの色づけの種類。色は描くときにトークン（`p.syn_*`）から引く。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Syn {
    Keyword,
    String,
    Number,
    Comment,
}
/// コメントの書き方。拡張子で決める。色づけしないファイル（文章など）は `Plain`。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Lang {
    Plain,
    /// `//` のコメント（TypeScript・Rust・Go・Swift・Kotlin など）。
    Slash,
    /// `#` のコメント（Python・シェル・YAML・TOML など）。
    Hash,
}
impl Lang {
    pub(super) fn of(path: &str) -> Self {
        let name = path.rsplit('/').next().unwrap_or(path);
        match name.rsplit_once('.').map_or("", |(_, ext)| ext) {
            "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "rs" | "go" | "swift" | "kt" | "kts"
            | "java" | "c" | "h" | "cc" | "cpp" | "hpp" | "cs" | "dart" | "zig" | "scala"
            | "php" | "json" | "jsonc" | "css" | "scss" | "vue" | "svelte" => Self::Slash,
            "py" | "rb" | "sh" | "bash" | "zsh" | "fish" | "yml" | "yaml" | "toml" | "pl" | "r"
            | "ex" | "exs" | "nix" | "tf" => Self::Hash,
            _ => Self::Plain,
        }
    }
}
const KEYWORDS: &[&str] = &[
    // mock（parts.mjs の KW）と同じ並び。
    "export",
    "function",
    "const",
    "return",
    "import",
    "from",
    "let",
    "if",
    "else",
    "async",
    "await",
    "new",
    "type",
    "interface",
    "true",
    "false",
    "null",
    "undefined",
    "describe",
    "it",
    // ほかの言語でよく出るもの。
    "class",
    "enum",
    "struct",
    "impl",
    "trait",
    "fn",
    "pub",
    "use",
    "mod",
    "mut",
    "match",
    "for",
    "while",
    "loop",
    "in",
    "def",
    "var",
    "val",
    "fun",
    "func",
    "package",
    "extends",
    "implements",
    "static",
    "switch",
    "case",
    "break",
    "continue",
    "try",
    "catch",
    "finally",
    "throw",
    "this",
    "self",
    "None",
    "True",
    "False",
    "nil",
    "void",
    "elif",
    "except",
    "raise",
    "lambda",
    "defer",
    "typeof",
];
fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}
/// 1 行を最小限に色づけする（mock の tokenize と同じ決め方: コメント・閉じた文字列・数値・キーワード）。
/// 行をまたぐコメントや文字列は追わない。返す範囲は左から順で重ならない。
pub(super) fn syntax(code: &str, lang: Lang) -> Vec<(Range<usize>, Syn)> {
    let mut out = Vec::new();
    // 1 行が長すぎるもの（圧縮済みのコードなど）は色づけしない。
    if lang == Lang::Plain || code.len() > 2000 {
        return out;
    }
    let bytes = code.as_bytes();
    let mut chars = code.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let comment = match lang {
            Lang::Slash => c == '/' && bytes.get(i + 1) == Some(&b'/'),
            Lang::Hash => c == '#',
            Lang::Plain => false,
        };
        if comment {
            out.push((i..code.len(), Syn::Comment));
            break;
        }
        if matches!(c, '"' | '\'' | '`') {
            // 同じ行で閉じた文字列だけ（アポストロフィや Rust のライフタイムを巻き込まない）。
            let mut end = None;
            let mut escaped = false;
            for (j, d) in code[i + 1..].char_indices() {
                if escaped {
                    escaped = false;
                } else if d == '\\' {
                    escaped = true;
                } else if d == c {
                    end = Some(i + 1 + j + d.len_utf8());
                    break;
                }
            }
            if let Some(end) = end {
                out.push((i..end, Syn::String));
                while chars.peek().is_some_and(|(j, _)| *j < end) {
                    chars.next();
                }
                continue;
            }
        }
        // 語は先頭からまとめて読むので、ここに来るのはいつも語の境界。
        if word(c) {
            let mut end = i + c.len_utf8();
            while let Some((j, d)) = chars.peek().copied() {
                // 数値は小数点も続ける（`0.2`）。
                if !(word(d) || d == '.' && c.is_ascii_digit()) {
                    break;
                }
                end = j + d.len_utf8();
                chars.next();
            }
            let token = &code[i..end];
            if c.is_ascii_digit() {
                let token = token.trim_end_matches('.');
                if token.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
                    out.push((i..i + token.len(), Syn::Number));
                }
            } else if KEYWORDS.contains(&token) {
                out.push((i..end, Syn::Keyword));
            }
        }
    }
    out
}

/// 語単位の強調の範囲（1 行の中のバイトの範囲、左から順）。
pub(super) type Marks = Vec<Range<usize>>;
/// 語に分ける: 英数字と `_` `$` の並び、空白の並び、それ以外は 1 文字ずつ（日本語も 1 文字ずつ）。
fn tokens(s: &str) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = Vec::new();
    let mut last = 0u8; // 1＝語、2＝空白、0＝それ以外
    for (i, c) in s.char_indices() {
        let class = if c.is_ascii_alphanumeric() || c == '_' || c == '$' {
            1
        } else if c.is_whitespace() {
            2
        } else {
            0
        };
        match out.last_mut() {
            Some(r) if class != 0 && class == last => r.end = i + c.len_utf8(),
            _ => out.push(i..i + c.len_utf8()),
        }
        last = class;
    }
    out
}
/// 削除した行と追加した行の、語単位の差。変わった範囲（バイト）を旧・新の順で返す。
/// 似ていない行（共通部分が 4 割に満たない）は、行全体が塗られるだけなので `None`。
pub(super) fn word_diff(old: &str, new: &str) -> Option<(Marks, Marks)> {
    if old == new || old.len() > 600 || new.len() > 600 {
        return None;
    }
    let (a, b) = (tokens(old), tokens(new));
    let same = |x: &Range<usize>, y: &Range<usize>| old[x.clone()] == new[y.clone()];
    let pre = a.iter().zip(&b).take_while(|(x, y)| same(x, y)).count();
    let suf = a[pre..]
        .iter()
        .rev()
        .zip(b[pre..].iter().rev())
        .take_while(|(x, y)| same(x, y))
        .count();
    let (am, bm) = (&a[pre..a.len() - suf], &b[pre..b.len() - suf]);
    let (n, m) = (am.len(), bm.len());
    let mut keep = (vec![false; n], vec![false; m]);
    // 残りは LCS（語の数が多すぎる行は先頭と末尾の一致だけで決める）。
    if n > 0 && m > 0 && n * m <= 40_000 {
        let at = |i: usize, j: usize| i * (m + 1) + j;
        let mut t = vec![0u16; (n + 1) * (m + 1)];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                t[at(i, j)] = if same(&am[i], &bm[j]) {
                    t[at(i + 1, j + 1)] + 1
                } else {
                    t[at(i + 1, j)].max(t[at(i, j + 1)])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < n && j < m {
            if same(&am[i], &bm[j]) {
                (keep.0[i], keep.1[j]) = (true, true);
                i += 1;
                j += 1;
            } else if t[at(i + 1, j)] >= t[at(i, j + 1)] {
                i += 1;
            } else {
                j += 1;
            }
        }
    }
    let solid = |s: &str| s.chars().filter(|c| !c.is_whitespace()).count();
    let common: usize = a[..pre]
        .iter()
        .chain(&a[a.len() - suf..])
        .chain(am.iter().zip(&keep.0).filter(|(_, k)| **k).map(|(r, _)| r))
        .map(|r| solid(&old[r.clone()]))
        .sum();
    let longest = solid(old).max(solid(new));
    if longest == 0 || common * 5 < longest * 2 {
        return None;
    }
    // 変わった語をつなぐ。間が空白だけなら 1 つにまとめ、前後の空白は外す。
    let marks = |s: &str, mid: &[Range<usize>], keep: &[bool]| {
        let mut out: Vec<Range<usize>> = Vec::new();
        for (r, _) in mid.iter().zip(keep).filter(|(_, k)| !**k) {
            match out.last_mut() {
                Some(last) if s[last.end..r.start].trim().is_empty() => last.end = r.end,
                _ => out.push(r.clone()),
            }
        }
        out.into_iter()
            .filter_map(|r| {
                let text = &s[r.clone()];
                let start = r.start + (text.len() - text.trim_start().len());
                let end = r.end - (text.len() - text.trim_end().len());
                (start < end).then_some(start..end)
            })
            .collect::<Vec<_>>()
    };
    Some((marks(old, am, &keep.0), marks(new, bm, &keep.1)))
}

/// `+26 −2`（等幅 11px。追加＝青、削除＝コーラル。0 は出さない）。
pub(super) fn plus_minus(p: &Colors, added: usize, removed: usize) -> Div {
    div()
        .flex()
        .flex_none()
        .gap(px(6.))
        .mono()
        .f11()
        .when(added > 0, |d| {
            d.child(div().text_color(p.add_ink).child(format!("+{added}")))
        })
        .when(removed > 0, |d| {
            d.child(div().text_color(p.del_ink).child(format!("−{removed}")))
        })
}

/// 追加・削除の行数だけを数える（ヘッダーの入口用。語単位の差は取らない）。
pub(super) fn totals(review: &Review) -> (usize, usize) {
    let mut total = (0, 0);
    for piece in review.files.iter().flat_map(|f| &f.pieces) {
        if let Some(patch) = &piece.patch {
            let patch = Patch::parse(patch);
            total.0 += patch.added;
            total.1 += patch.removed;
        }
    }
    total
}

// ── 表示用の行 ──────────────────────────────────────────
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kind {
    Context,
    Add,
    Del,
}
#[derive(PartialEq)]
pub(super) struct Line {
    /// この hunk（差分がない場合は書き込み）の先頭位置。別の変更の行番号はつなげない。
    pub(super) section: usize,
    pub kind: Kind,
    pub old: Option<u64>,
    pub new: Option<u64>,
    /// タブを空白に直した表示用の文字。長すぎる行は切ってある。
    pub text: SharedString,
    original: Option<SharedString>,
    /// 語単位の強調（`text` のバイトの範囲）。
    pub marks: Vec<Range<usize>>,
}
impl Line {
    fn new(section: usize, kind: Kind, old: Option<u64>, new: Option<u64>, raw: &str) -> Self {
        let text = shown(raw);
        // 表示のためにタブや長い行を縮めても、引用・コピーには元のコードを使う。
        let original = (text.as_ref() != raw).then(|| raw.to_owned().into());
        Self {
            section,
            kind,
            old,
            new,
            text,
            original,
            marks: Vec::new(),
        }
    }
    pub(super) fn source(&self) -> &str {
        self.original.as_deref().unwrap_or(&self.text)
    }
}
#[derive(PartialEq)]
pub(super) enum Row {
    /// hunk の見出し（`@@ -1,5 +1,9 @@ …`）。
    Hunk(SharedString),
    Line(Line),
    /// 差分を出せない理由・末尾の改行なし。
    Note(SharedString),
}
/// 行の高さ。文字の倍率（設定の「文字サイズ」）に合わせ、すき間が出ないよう整数にする。
#[derive(Clone, Copy)]
pub(super) struct Metrics {
    pub scale: f32,
    pub line: f32,
    pub hunk: f32,
    pub note: f32,
}
impl Metrics {
    pub(super) fn new(scale: f32) -> Self {
        Self {
            scale,
            line: (20. * scale).round(),
            hunk: (26. * scale).round(),
            note: (24. * scale).round(),
        }
    }
    /// 等幅 12px の半角 1 字の幅（JetBrains Mono は 0.6em）。
    pub(super) fn cell(&self) -> f32 {
        7.2 * self.scale
    }
}
pub(super) struct File {
    pub path: SharedString,
    /// このセッションで新しく作ったファイル。
    pub created: bool,
    pub added: usize,
    pub removed: usize,
    pub rows: Vec<Row>,
    pub lang: Lang,
    /// いちばん長い行の桁数（全角は 2 桁）。横に送れる範囲を決める。
    pub columns: usize,
    // 行でない row の位置（昇順）。高さの違う行を数えて、縦の位置を計算で出す。
    hunks: Vec<usize>,
    notes: Vec<usize>,
}
impl File {
    pub(super) fn build(source: &ChangedFile) -> Self {
        let mut f = Self {
            path: source.path.clone().into(),
            created: source.pieces.first().is_some_and(|p| p.created),
            added: 0,
            removed: 0,
            rows: Vec::new(),
            lang: Lang::of(&source.path),
            columns: 0,
            hunks: Vec::new(),
            notes: Vec::new(),
        };
        for piece in &source.pieces {
            if let Some(patch) = &piece.patch {
                let patch = Patch::parse(patch);
                f.added += patch.added;
                f.removed += patch.removed;
                if patch.hunks.is_empty() {
                    f.note("差分は空です");
                }
                for hunk in &patch.hunks {
                    let section = f.rows.len();
                    // 新しいファイルの `@@ -0,0 +1,n @@` は見出しを出さない（mock）。
                    if !(piece.created && hunk.header.starts_with("@@ -0,0 ")) {
                        f.hunks.push(f.rows.len());
                        f.rows.push(Row::Hunk(shown(hunk.header)));
                    }
                    let mut lines: Vec<_> = hunk
                        .lines
                        .iter()
                        .map(|l| {
                            Line::new(
                                section,
                                match (l.old, l.new) {
                                    (Some(_), None) => Kind::Del,
                                    (None, Some(_)) => Kind::Add,
                                    _ => Kind::Context,
                                },
                                l.old,
                                l.new,
                                l.text,
                            )
                        })
                        .collect();
                    mark_words(&mut lines);
                    for (line, source) in lines.into_iter().zip(&hunk.lines) {
                        f.line(line);
                        if source.no_newline {
                            f.note("ファイルの末尾に改行がありません");
                        }
                    }
                }
                continue;
            }
            if let Some(reason) = &piece.omitted {
                f.note(match reason.as_str() {
                    "too_large" => "差分が大きいため省略されました",
                    "binary" => "バイナリのため表示できません",
                    "unreadable" => "ファイルを読めなかったため、差分はありません",
                    "concurrent" => "同時に変更されたため、差分を確定できません",
                    "unknown_before" => "変更前の内容が分からないため、書き込んだ内容を表示します",
                    _ => "差分は提供されていません",
                });
            }
            let section = f.rows.len();
            for (i, text) in piece.content.iter().flat_map(|s| s.lines()).enumerate() {
                // write 本文だけでは、どの行が増えたか分からない。
                f.line(Line::new(
                    section,
                    Kind::Context,
                    None,
                    Some(i as u64 + 1),
                    text,
                ));
            }
        }
        f
    }
    fn line(&mut self, line: Line) {
        let columns = line
            .text
            .chars()
            .map(|c| if c.len_utf8() >= 3 { 2 } else { 1 })
            .sum();
        self.columns = self.columns.max(columns);
        self.rows.push(Row::Line(line));
    }
    fn note(&mut self, text: &'static str) {
        self.notes.push(self.rows.len());
        self.rows.push(Row::Note(text.into()));
    }
    /// `row` 番目の行の上端（このファイルの差分の上端から）。`rows.len()` を渡すと全体の高さ。
    pub(super) fn top(&self, row: usize, m: &Metrics) -> f32 {
        let hunks = self.hunks.partition_point(|&i| i < row);
        let notes = self.notes.partition_point(|&i| i < row);
        (row - hunks - notes) as f32 * m.line + hunks as f32 * m.hunk + notes as f32 * m.note
    }
    pub(super) fn height(&self, m: &Metrics) -> f32 {
        self.top(self.rows.len(), m)
    }
    /// 縦の位置 `y` にかかる行（範囲の外は端の行）。
    pub(super) fn row_at(&self, y: f32, m: &Metrics) -> usize {
        let (mut low, mut high) = (0, self.rows.len());
        while low < high {
            let mid = (low + high) / 2;
            if self.top(mid + 1, m) <= y {
                low = mid + 1
            } else {
                high = mid
            }
        }
        low.min(self.rows.len().saturating_sub(1))
    }
}
/// 表示用に直す: タブは空白 4 つ、長すぎる行は切る（1 行の配置が重くなるため）。
fn shown(text: &str) -> SharedString {
    const LIMIT: usize = 1000;
    let text = text.trim_end_matches('\r');
    if !text.contains('\t') && text.len() <= LIMIT {
        return text.to_owned().into();
    }
    let mut out = text.replace('\t', "    ");
    if out.len() > LIMIT {
        let mut end = LIMIT;
        while !out.is_char_boundary(end) {
            end -= 1;
        }
        out.truncate(end);
        out.push_str(" …");
    }
    out.into()
}
/// 削除の並びのすぐ後に追加の並びがあれば、同じ順番の行どうしで語単位の差を取る。
fn mark_words(lines: &mut [Line]) {
    let run = |lines: &[Line], from: usize, kind: Kind| {
        from + lines[from..].iter().take_while(|l| l.kind == kind).count()
    };
    let mut i = 0;
    while i < lines.len() {
        if lines[i].kind != Kind::Del {
            i += 1;
            continue;
        }
        let adds = run(lines, i, Kind::Del);
        let end = run(lines, adds, Kind::Add);
        for k in 0..(adds - i).min(end - adds) {
            let (dels, rest) = lines.split_at_mut(adds);
            let (del, add) = (&mut dels[i + k], &mut rest[k]);
            if let Some((old, new)) = word_diff(&del.text, &add.text) {
                (del.marks, add.marks) = (old, new);
            }
        }
        i = end.max(i + 1);
    }
}
/// 変更レビューの表示用のデータ。`Review` から背景で 1 回だけ作る。
pub(super) struct Model {
    pub files: Vec<File>,
    pub added: usize,
    pub removed: usize,
}
impl Model {
    /// 大きな差分でも UI を止めないよう、背景のスレッドで呼ぶ。
    pub(super) fn build(review: &Review) -> Self {
        let files: Vec<_> = review.files.iter().map(File::build).collect();
        Self {
            added: files.iter().map(|f| f.added).sum(),
            removed: files.iter().map(|f| f.removed).sum(),
            files,
        }
    }
}

// ── 1 行の描画 ──────────────────────────────────────────
/// 行番号の欄の幅（旧・新で 2 つ。css の dn は幅 34＋右の余白 8）と、記号の欄の幅。
pub(super) const NUMBER: f32 = 42.;
pub(super) const MARKER: f32 = 18.;
/// 差分の 1 行（行番号 2 つ・記号・コード）。`selected` は下書きに引用する行、`pan` は横に送った量。
/// 押したときの動きは呼ぶ側が付ける。
pub(super) fn line(p: &Colors, l: &Line, lang: Lang, m: &Metrics, selected: bool, pan: f32) -> Div {
    let (bg, bar, ink, sign, mark) = match l.kind {
        Kind::Add => (Some(p.add_bg), Some(p.add_bar), p.add_ink, "+", p.add_hl),
        Kind::Del => (Some(p.del_bg), Some(p.del_bar), p.del_ink, "−", p.del_hl),
        Kind::Context => (None, None, p.ink3, "", p.add_hl),
    };
    let p = *p;
    let numbers = [l.old, l.new];
    let (text, marks, scale) = (l.text.clone(), l.marks.clone(), m.scale);
    // 行内の幅は固定。桁・記号・コードを別々の flex 要素にせず、1 回の描画で並べる。
    div()
        .h(px(m.line))
        .flex_none()
        .when_some(if selected { Some(p.sel_panel) } else { bg }, |d, bg| {
            d.bg(bg)
        })
        .child(
            canvas(
                |_, _, _| (),
                move |b, _, w, cx| {
                    let style = w.text_style();
                    let sys = w.text_system();
                    let small = px(11. * scale);
                    let normal = px(12. * scale);
                    let y = b.top();
                    let h = b.size.height;
                    let shape = |text: SharedString, color, font_size| {
                        let run = TextRun {
                            color,
                            ..style.to_run(text.len())
                        };
                        sys.shape_line(text, font_size, &[run], None)
                    };
                    let nums =
                        numbers.map(|n| n.map(|n| shape(n.to_string().into(), p.ink4, small)));
                    let sign = shape(sign.into(), ink, normal);
                    let mut runs = Vec::new();
                    let mut start = 0;
                    for (range, token) in syntax(&text, lang) {
                        if start < range.start {
                            runs.push(style.to_run(range.start - start));
                        }
                        let color = match token {
                            Syn::Keyword => p.syn_kw,
                            Syn::String => p.syn_str,
                            Syn::Number => p.syn_num,
                            Syn::Comment => p.syn_com,
                        };
                        runs.push(TextRun {
                            color,
                            ..style.to_run(range.len())
                        });
                        start = range.end;
                    }
                    if start < text.len() {
                        runs.push(style.to_run(text.len() - start));
                    }
                    let code = sys.shape_line(text, normal, &runs, None);
                    for (i, n) in nums.into_iter().enumerate() {
                        if let Some(n) = n {
                            let x = b.left() + px(NUMBER * (i + 1) as f32 - 8.) - n.width;
                            let _ = n.paint(point(x, y), h, w, cx);
                        }
                    }
                    let x = b.left() + px(NUMBER * 2. + MARKER / 2.) - sign.width / 2.;
                    let _ = sign.paint(point(x, y), h, w, cx);
                    let left = b.left() + px(NUMBER * 2. + MARKER);
                    let origin = point(left - px(pan), y);
                    let mask = ContentMask {
                        bounds: Bounds::from_corners(point(left, y), b.bottom_right()),
                    };
                    w.with_content_mask(Some(mask), |w| {
                        for r in marks {
                            w.paint_quad(
                                fill(
                                    Bounds::from_corners(
                                        point(origin.x + code.x_for_index(r.start), y + h * 0.104),
                                        point(origin.x + code.x_for_index(r.end), y + h * 0.896),
                                    ),
                                    mark,
                                )
                                .corner_radii(px(2.)),
                            );
                        }
                        let _ = code.paint(origin, h, w, cx);
                    });
                    if let Some(color) = if selected { Some(p.accent) } else { bar } {
                        w.paint_quad(fill(Bounds::new(b.origin, size(px(2.), h)), color));
                    }
                },
            )
            .size_full(),
        )
}
/// hunk の見出しの行。
pub(super) fn hunk(p: &Colors, header: &SharedString, m: &Metrics) -> Div {
    div()
        .h(px(m.hunk))
        .flex_none()
        .flex()
        .items_center()
        .pl(px(NUMBER * 2. + MARKER))
        .pr(px(12.))
        .bg(p.raised)
        .text_color(p.ink3)
        .f(11.5, 18.)
        .child(div().min_w_0().truncate().child(header.clone()))
}
/// 差分を出せない理由などの 1 行。
pub(super) fn note(p: &Colors, text: &SharedString, m: &Metrics) -> Div {
    div()
        .h(px(m.note))
        .flex_none()
        .flex()
        .items_center()
        .pl(px(NUMBER * 2. + MARKER))
        .pr(px(12.))
        .font(theme::ui_font())
        .f11()
        .text_color(p.ink3)
        .child(div().min_w_0().truncate().child(text.clone()))
}

#[cfg(test)]
mod tests {
    use super::{
        ChangedFile, File, Kind, Lang, Metrics, Range, Row, Syn, state, syntax, word_diff,
    };
    fn cut<'a>(s: &'a str, ranges: &[Range<usize>]) -> Vec<&'a str> {
        ranges.iter().map(|r| &s[r.clone()]).collect()
    }
    #[test]
    fn word_diff_marks_only_the_changed_words() {
        // mock の Review: `return` → `const s =`。
        let (old, new) = (
            "  return `Hello, ${name}!`;",
            "  const s = `Hello, ${name}!`;",
        );
        let (a, b) = word_diff(old, new).unwrap();
        assert_eq!(cut(old, &a), ["return"]);
        assert_eq!(cut(new, &b), ["const s ="]);
        // 引数を次の行へ送った行: 消えた部分だけを塗り、増えていない側は塗らない。
        let (old, new) = (
            "export function greet(name: string) {",
            "export function greet(",
        );
        let (a, b) = word_diff(old, new).unwrap();
        assert_eq!(cut(old, &a), ["name: string) {"]);
        assert!(b.is_empty());
        // 途中の 1 語。日本語は 1 文字ずつ比べる。
        let (old, new) = ("foo(a, b)", "foo(a, c, b)");
        let (a, b) = word_diff(old, new).unwrap();
        assert!(a.is_empty());
        assert_eq!(cut(new, &b), ["c,"]);
        let (old, new) = ("見出しを直す", "見出しを足す");
        let (a, b) = word_diff(old, new).unwrap();
        assert_eq!((cut(old, &a), cut(new, &b)), (vec!["直"], vec!["足"]));
    }
    #[test]
    fn word_diff_skips_unrelated_and_identical_lines() {
        assert!(word_diff("let total = 0;", "return Err(e)?;").is_none());
        assert!(word_diff("same", "same").is_none());
        assert!(word_diff("", "new line").is_none());
        let long = "x ".repeat(400);
        assert!(word_diff(&long, "x").is_none());
    }
    #[test]
    fn syntax_colors_keywords_strings_numbers_and_comments() {
        let code = r#"export const VERSION = "0.2.0"; // 版 12"#;
        let spans = syntax(code, Lang::Slash);
        let seen: Vec<_> = spans.iter().map(|(r, s)| (&code[r.clone()], *s)).collect();
        assert_eq!(
            seen,
            [
                ("export", Syn::Keyword),
                ("const", Syn::Keyword),
                ("\"0.2.0\"", Syn::String),
                ("// 版 12", Syn::Comment),
            ]
        );
        // 語の途中の数字や、閉じていない引用符は色づけしない。範囲は左から順で重ならない。
        let code = "let v2 = it's + 42 + 1.5 + `a ${b}`";
        let spans = syntax(code, Lang::Slash);
        let seen: Vec<_> = spans.iter().map(|(r, s)| (&code[r.clone()], *s)).collect();
        assert_eq!(
            seen,
            [
                ("let", Syn::Keyword),
                ("it", Syn::Keyword),
                ("42", Syn::Number),
                ("1.5", Syn::Number),
                ("`a ${b}`", Syn::String),
            ]
        );
        assert!(spans.windows(2).all(|w| w[0].0.end <= w[1].0.start));
        assert_eq!(
            syntax("x = 1  # 注", Lang::Hash).last().unwrap().1,
            Syn::Comment
        );
        // 文章のファイルは色づけしない（「if」「new」が青くならない）。
        assert!(syntax("use it if you need a new type", Lang::of("README.md")).is_empty());
        assert_eq!(Lang::of("src/greet.test.ts"), Lang::Slash);
        assert_eq!(Lang::of("scripts/demo.py"), Lang::Hash);
        assert_eq!(Lang::of("Makefile"), Lang::Plain);
    }
    fn piece(patch: &str, created: bool) -> state::review::Piece {
        state::review::Piece {
            call: "call".into(),
            created,
            patch: Some(patch.into()),
            content: None,
            omitted: None,
        }
    }
    #[test]
    fn rows_keep_numbers_marks_and_positions() {
        let patch = "--- a/src/greet.ts\n+++ b/src/greet.ts\n@@ -1,3 +1,4 @@ export function greet\n-\treturn `Hello`;\n+\tconst s = `Hello`;\n+\treturn s;\n }\n \n\\ No newline at end of file\n";
        let f = File::build(&ChangedFile {
            path: "src/greet.ts".into(),
            pieces: vec![piece(patch, false)],
        });
        assert_eq!((f.added, f.removed, f.created), (2, 1, false));
        let kinds: Vec<_> = f
            .rows
            .iter()
            .map(|r| match r {
                Row::Hunk(_) => 'h',
                Row::Note(_) => 'n',
                Row::Line(l) => match l.kind {
                    Kind::Add => '+',
                    Kind::Del => '-',
                    Kind::Context => ' ',
                },
            })
            .collect();
        assert_eq!(kinds, ['h', '-', '+', '+', ' ', ' ', 'n']);
        let Row::Line(del) = &f.rows[1] else { panic!() };
        // タブは空白に直し、強調はその表示用の文字に対して付く。
        assert_eq!(del.text.as_ref(), "    return `Hello`;");
        assert_eq!(cut(&del.text, &del.marks), ["return"]);
        assert_eq!((del.old, del.new), (Some(1), None));
        let Row::Line(context) = &f.rows[4] else {
            panic!()
        };
        assert_eq!((context.old, context.new), (Some(2), Some(3)));
        // 縦の位置は高さの違う行（見出し 26・行 20・注記 24）を数えて出す。
        let m = Metrics::new(1.);
        assert_eq!(f.top(1, &m), 26.);
        assert_eq!(f.top(6, &m), 26. + 5. * 20.);
        assert_eq!(f.height(&m), 26. + 5. * 20. + 24.);
        for (y, row) in [
            (0., 0),
            (25., 0),
            (26., 1),
            (45.9, 1),
            (126., 6),
            (9999., 6),
        ] {
            assert_eq!(f.row_at(y, &m), row, "{y}");
        }
        // 新しいファイルは見出しなしで、全部が追加。
        let f = File::build(&ChangedFile {
            path: "a.md".into(),
            pieces: vec![piece("@@ -0,0 +1,2 @@\n+one\n+日本語\n", true)],
        });
        assert!(f.created && f.rows.len() == 2 && f.columns == 6);
        assert_eq!(f.lang, Lang::Plain);
    }
    #[test]
    fn missing_diffs_explain_themselves_and_show_written_content() {
        let f = File::build(&ChangedFile {
            path: "big.bin".into(),
            pieces: vec![
                state::review::Piece {
                    call: "1".into(),
                    created: false,
                    patch: None,
                    content: None,
                    omitted: Some("binary".into()),
                },
                state::review::Piece {
                    call: "2".into(),
                    created: false,
                    patch: None,
                    content: Some("a\nb\n".into()),
                    omitted: Some("unknown_before".into()),
                },
            ],
        });
        assert_eq!((f.rows.len(), f.added), (4, 0));
        assert!(matches!(&f.rows[0], Row::Note(s) if s.contains("バイナリ")));
        assert!(matches!(&f.rows[3], Row::Line(l) if l.new == Some(2) && l.kind == Kind::Context));
    }
}
