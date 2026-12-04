use super::*;
use std::collections::{HashMap, HashSet};

/// 開いたツールの出力は、まずこの行数だけ見せる（mock の Failed: 全 42 行のうち 6 行）。
const OUTPUT_LINES: usize = 12;
/// 「すべて表示」で出す上限。1 つの文字として描くので、これより長い出力はコピーで全体を取る。
const OUTPUT_FULL: usize = 2000;
/// その場の差分に出す行数。超える分は右ペインで開く。
const DIFF_LINES: usize = 60;

/// ツールの対象（等幅で出す 1 行）と、変更の行数（追加・削除）。
fn tool_subject(name: &str, args: &Value, details: &Value) -> (String, Option<(usize, usize)>) {
    let subject = tool_target(name, args)
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(100)
        .collect::<String>();
    let stats = tool_patch(name, details)
        .map(state::review::Patch::parse)
        .filter(|patch| !patch.hunks.is_empty())
        .map(|patch| (patch.added, patch.removed));
    (subject, stats)
}
/// 見せてよい引数だけ（知らないツールの引数は出さない）。
fn tool_target<'a>(name: &str, args: &'a Value) -> &'a str {
    match name {
        "bash" => args["command"].as_str(),
        "edit" | "write" | "read" => args["path"].as_str().or(args["file_path"].as_str()),
        _ => None,
    }
    .unwrap_or("")
}
fn tool_patch<'a>(name: &str, details: &'a Value) -> Option<&'a str> {
    match name {
        "edit" => details["patch"].as_str(),
        "write" => details["pimate"]["patch"].as_str(),
        _ => None,
    }
}
/// ターンのまとめ（mock の sum）: 「18秒 作業 · ツール 4 回 · 2 ファイル編集」。
fn work_summary(
    start: Option<u64>,
    end: Option<u64>,
    calls: usize,
    files: usize,
    read_only: bool,
) -> String {
    let secs = start
        .zip(end)
        .map_or(0, |(a, b)| b.saturating_sub(a) / 1000);
    let mut label = match secs {
        0 => "作業".into(),
        1..60 => format!("{secs}秒 作業"),
        _ => format!("{}分{:02}秒 作業", secs / 60, secs % 60),
    };
    if calls > 0 {
        label.push_str(&format!(" · ツール {calls} 回"));
    }
    if files > 0 {
        label.push_str(&format!(" · {files} ファイル編集"));
    } else if read_only {
        label.push_str(" · 読み取りのみ");
    }
    label
}
/// ツールの行の時間（等幅）: 12s・2m08s。
fn clock(ms: u64) -> String {
    match ms / 1000 {
        s @ 0..60 => format!("{s}s"),
        s => format!("{}m{:02}s", s / 60, s % 60),
    }
}
/// 実行中のターンの経過時間（等幅）: 1:04・1:02:03。
pub(super) fn elapsed(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}
/// トークン数: 210・6.2k・31k・1.2M。
fn token_count(n: f64) -> String {
    let short = |v: f64, unit: &str| {
        if v >= 100. {
            format!("{v:.0}{unit}")
        } else {
            format!("{}{unit}", format!("{v:.1}").trim_end_matches(".0"))
        }
    };
    match n {
        n if n >= 1e6 => short(n / 1e6, "M"),
        n if n >= 1e3 => short(n / 1e3, "k"),
        n => format!("{n:.0}"),
    }
}
/// 回答の下のメタ行（等幅）: いつ（1 時間以上前だけ）・モデル・トークン。費用は出さない。
fn meta_line(v: &Value, now: u64) -> Option<String> {
    if v["stopReason"] == "toolUse" {
        return None;
    }
    let mut meta = Vec::new();
    if let Some(m) = v["model"]["id"].as_str() {
        meta.push(m.to_owned())
    }
    if v["usage"].is_object() {
        let sum = |keys: &[&str]| keys.iter().filter_map(|k| v["usage"][k].as_f64()).sum();
        // 入力はキャッシュの読み書きも含む（含めないと、キャッシュが効いた回は数トークンに見える）。
        meta.push(format!(
            "{} in",
            token_count(sum(&["input", "cacheRead", "cacheWrite"]))
        ));
        meta.push(format!("{} out", token_count(sum(&["output"]))));
    }
    if meta.is_empty() {
        return None;
    }
    if let Some(t) = v["timestamp"]
        .as_u64()
        .filter(|t| now.saturating_sub(*t) >= 3_600_000)
    {
        let ago = super::ago(now, t);
        meta.insert(0, if ago == "昨日" { ago } else { ago + "前" });
    }
    Some(meta.join(" · "))
}
/// 実行中のターンの開始時刻（ms）。確かに分かるときだけ返す。
///
/// いまのターンを始めた自分の発言（最後に終わった回答のすぐ後の発言）の時刻を使う。状態の層が
/// `agent_start` を見ていれば（`view/runningSince`）、早い方を取る。`runningSince` だけでは、途中から
/// 見始めたときに「見始めた時刻」になるので使わない。自分の発言から始まっていないターン（Extension が
/// 始めた・古い RC で回答の終わり方が分からない）は None。時刻は Pi 側の時計なので、PC との時計のずれは
/// そのまま誤差になる（サイドバーの「5分」と同じ）。
pub(super) fn running_since(rows: &Rows) -> Option<u64> {
    if !rows.agent_active() {
        return None;
    }
    let entries = rows.group("entry");
    // 最後に終わった回答（作業の途中の toolUse ではない回答）の次から。
    let mut after = 0;
    for (i, (_, v)) in entries.iter().enumerate().rev() {
        if v["kind"] != "assistant" {
            continue;
        }
        match v["stopReason"].as_str() {
            Some("toolUse") => continue,
            Some(_) => {
                after = i + 1;
                break;
            }
            None => return None,
        }
    }
    // 2 件目の発言は、割り込みと古い toolUse からの分岐を区別できない。
    if entries[after..]
        .iter()
        .filter(|(_, v)| v["kind"] == "user")
        .nth(1)
        .is_some()
    {
        return None;
    }
    let (_, first) = entries[after..]
        .iter()
        .find(|(_, v)| v["kind"] != "other")?;
    let asked = first["timestamp"]
        .as_u64()
        .filter(|_| first["kind"] == "user")?;
    Some(
        rows.get("view", "runningSince")
            .as_u64()
            .map_or(asked, |seen| seen.min(asked)),
    )
}
fn failed_answer(v: &Value) -> bool {
    v["stopReason"] != "aborted" && (v["stopReason"] == "error" || !v["errorMessage"].is_null())
}
fn at_tail(list: &ListState) -> bool {
    let n = list.item_count();
    n == 0
        || list
            .bounds_for_item(n - 1)
            .is_some_and(|last| last.bottom() <= list.viewport_bounds().bottom() + px(2.))
}
#[derive(Default)]
struct Follow {
    pinned: Option<(usize, Pixels)>,
}
impl Follow {
    fn offset(list: &ListState) -> (usize, Pixels) {
        let top = list.logical_scroll_top();
        (top.item_ix, top.offset_in_item)
    }
    fn wants(
        &self,
        list: &ListState,
        changed: bool,
        at_end: bool,
        manual: bool,
        focused: bool,
    ) -> bool {
        !manual && !focused && ((changed && at_end) || self.pinned == Some(Self::offset(list)))
    }
    fn pin(&mut self, list: &ListState) {
        list.scroll_to(ListOffset {
            item_ix: list.item_count(),
            offset_in_item: px(0.),
        });
        self.pinned = Some(Self::offset(list));
    }
    fn measured(&mut self, list: &ListState) {
        // Top-aligned ListState resolves the end sentinel to a concrete item during prepaint.
        // Save that position: a later Markdown publish isn't user scrolling.
        if self.pinned.is_some() && at_tail(list) {
            self.pinned = Some(Self::offset(list));
        }
    }
}
/// 実行中のツール（親の分）と、見えている出力の中身の印。実行中の行は初めから開いているので、
/// 閉じた行（`toggled`）の出力が変わっても追従しない。
fn parent_tools(rows: &Rows, toggled: &HashSet<String>) -> (Vec<usize>, u64) {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut contents = DefaultHasher::new();
    let mut live = Vec::new();
    for (i, (id, v)) in rows.group("tool").iter().enumerate() {
        if v["status"] != "running" || !v["parentToolCallId"].is_null() {
            continue;
        }
        live.push(i);
        id.hash(&mut contents);
        if !toggled.contains(&format!("live:{id}")) {
            v["partial"]["content"].hash(&mut contents);
        }
    }
    (live, contents.finish())
}
fn thought_label(active: bool, ms: Option<u64>) -> String {
    if active {
        "考えています…".into()
    } else if let Some(ms) = ms.filter(|ms| *ms >= 1000) {
        format!("{}秒 考えた", ms.saturating_add(500) / 1000)
    } else {
        "考えた".into()
    }
}

// Keep the virtual list: opening a turn mounts only the work rows in the viewport.
#[derive(Default)]
struct LayoutRows {
    indices: Vec<usize>,
    summaries: HashMap<usize, String>,
    pairs: state::review::ToolPairs,
    folded_answers: HashSet<usize>,
    /// 各行が属するターンの先頭（自分の発言）の位置。
    begins: Vec<usize>,
}
impl LayoutRows {
    fn new(entries: &[(String, Value)], running: bool, expanded: &HashSet<String>) -> Self {
        let mut layout = Self {
            pairs: state::review::ToolPairs::read(entries),
            ..Self::default()
        };
        let mut turns = std::collections::BTreeMap::<usize, Vec<usize>>::new();
        let mut current = 0;
        for (i, (_, v)) in entries.iter().enumerate() {
            if v["kind"] == "user" {
                current = i;
            }
            let turn = layout.pairs.by_result.get(&i).map_or(current, |p| p.start);
            turns.entry(turn).or_default().push(i);
            layout.begins.push(turn);
        }
        for (begin, rows) in turns {
            let mut calls = 0;
            let mut work = false;
            let mut files = HashSet::new();
            let mut read_only = true;
            for &ix in &rows {
                let v = &entries[ix].1;
                for (slot, call) in v["toolCalls"].as_array().into_iter().flatten().enumerate() {
                    calls += 1;
                    let name = call["name"].as_str().unwrap_or("");
                    read_only &= matches!(name, "read" | "ls" | "grep" | "find");
                    if matches!(name, "edit" | "write")
                        && let Some(result) = layout.pairs.by_call.get(&(ix, slot))
                        && entries[*result].1["isError"] != true
                        && !tool_target(name, &call["args"]).is_empty()
                    {
                        files.insert(tool_target(name, &call["args"]));
                    }
                }
                work |= v["kind"] == "tool_result"
                    || v["thinking"].as_str().is_some_and(|t| !t.is_empty());
            }
            let (id, first) = &entries[begin];
            let failed = rows.iter().any(|&idx| {
                entries[idx].1["kind"] == "assistant" && failed_answer(&entries[idx].1)
            });
            let summary = !failed
                && first["kind"] == "user"
                && (work || calls > 0)
                && (begin != current || !running);
            if summary {
                layout.summaries.insert(
                    begin,
                    work_summary(
                        first["timestamp"].as_u64(),
                        entries[*rows.last().unwrap()].1["timestamp"].as_u64(),
                        calls,
                        files.len(),
                        calls > 0 && read_only,
                    ),
                );
            }
            let show = !summary || expanded.contains(id);
            for idx in rows {
                let v = &entries[idx].1;
                if !show {
                    if v["kind"] == "tool_result" && v["isError"] != true {
                        continue;
                    }
                    if v["kind"] == "assistant" {
                        if v["text"].as_str().unwrap_or("").is_empty()
                            && v["errorMessage"].is_null()
                            && v["stopReason"] != "aborted"
                        {
                            continue;
                        }
                        layout.folded_answers.insert(idx);
                    }
                }
                layout.indices.push(idx);
            }
        }
        layout
    }
    /// このターンに、差分のある編集があるか（失敗の知らせの「変更を見る」）。
    fn changed(&self, entries: &[(String, Value)], begin: usize) -> bool {
        self.pairs.by_result.iter().any(|(result, pos)| {
            pos.start == begin && self.pairs.change_turn(entries, *result).is_some()
        })
    }
    /// 何も描かない回答の行（ツールを呼んだだけ）。前後の行の間隔とレールは、これを飛ばして決める。
    fn blank(&self, entries: &[(String, Value)], data: &Rows, idx: usize) -> bool {
        let v = &entries[idx].1;
        v["kind"] == "assistant"
            && v["text"].as_str().unwrap_or("").is_empty()
            && (self.folded_answers.contains(&idx)
                || v["thinking"].as_str().unwrap_or("").is_empty())
            && v["errorMessage"].is_null()
            && !matches!(v["stopReason"].as_str(), Some("aborted" | "error"))
            && state::images::history_count(v) == 0
            && meta_line(v, 0).is_none()
            && self.waiting_calls(v, data, idx).next().is_none()
    }
    /// 結果がまだなく、実行中でもない呼び出し（回答の行の中に出す）。
    fn waiting_calls<'a>(
        &'a self,
        v: &'a Value,
        data: &'a Rows,
        idx: usize,
    ) -> impl Iterator<Item = &'a Value> {
        let shown = !self.folded_answers.contains(&idx);
        v["toolCalls"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .filter(move |(j, c)| {
                let id = c["id"].as_str().unwrap_or("");
                shown
                    && !self.pairs.by_call.contains_key(&(idx, *j))
                    && !(self
                        .pairs
                        .pending
                        .get(id)
                        .is_some_and(|pos| (pos.entry, pos.slot) == (idx, *j))
                        && data.get("tool", id)["status"] == "running")
            })
            .map(|(_, c)| c)
    }
}
/// 並んだ行の種類。間隔とツールのレールを、前後の行から決める。
#[derive(Clone, Copy, PartialEq)]
enum RowKind {
    User,
    Answer,
    Tool,
}
#[derive(Clone, Copy)]
struct TurnClock {
    revision: u64,
    observed: Option<u64>,
    start: Option<u64>,
}
// Both the virtual rows and their measured scroll position belong to the editor, not a panel.
pub(crate) struct History {
    pub(super) key: EditorKey,
    pub(super) scroll: ListState,
    conversation: Entity<Conversation>,
    _observe: Subscription,
    since: std::cell::Cell<Option<TurnClock>>,
}
impl History {
    pub(super) fn new(key: EditorKey, cx: &mut Context<Desktop>) -> Self {
        let conversation = cx.new(|_| Conversation::default());
        Self {
            key,
            since: Default::default(),
            scroll: transcript(),
            _observe: cx.observe(&conversation, |_, _, cx| cx.notify()),
            conversation,
        }
    }
}
#[derive(Default)]
struct Conversation {
    documents: markdown::Messages,
    /// 既定（実行中・失敗は開く、ほかは閉じる）から切り替えたツールの行。
    toggled: HashSet<String>,
    /// 「すべて表示」にした出力。
    full: HashSet<String>,
    turns: HashSet<String>,
    thought: HashMap<String, bool>,
    manual: bool,
    last_content: Option<(u64, usize, usize, u64)>,
    follow: Follow,
    layout: LayoutRows,
    layout_version: Option<(u64, bool)>,
    // The append boundary from the last time we saw a live answer, even if its row was offscreen.
    // Increment at completion/replacement, not on deltas or an intervening user row.
    stream_generation: u64,
    stream_tail: Option<(usize, Option<String>)>,
    /// 会話が表示範囲より短いとき、先頭の行の上に空ける高さ（mock は短い会話を入力欄の側に寄せる）。
    lead: Pixels,
}
impl Conversation {
    fn open(&self, id: &str, by_default: bool) -> bool {
        by_default != self.toggled.contains(id)
    }
    fn prepare(
        &mut self,
        entries: &[(String, Value)],
        streaming: bool,
        list: &ListState,
        running: bool,
        revision: u64,
        live_count: usize,
    ) {
        self.documents.begin_frame();
        let mut committed = None;
        if let Some((old, last)) = &self.stream_tail {
            if *old <= entries.len() && old.checked_sub(1).map(|i| &entries[i].0) == last.as_ref() {
                let added = &entries[*old..];
                let done = added.iter().position(|(_, v)| v["kind"] == "assistant");
                committed = done.map(|i| old + i);
                if done.is_some() || !streaming {
                    if let Some(i) = done
                        && let Some(open) = self
                            .thought
                            .remove(&format!("stream:{}", self.stream_generation))
                    {
                        self.thought.insert(format!("entry:{}", added[i].0), open);
                    }
                    self.stream_generation += 1;
                    self.documents
                        .finish_stream(done.map(|i| added[i].0.as_str()));
                }
            } else {
                // A replaced history is not an acknowledgement of the old stream.
                self.stream_generation += 1;
                self.documents.finish_stream(None);
            }
        }
        if streaming {
            if self.stream_tail.as_ref().is_none_or(|(n, last)| {
                *n != entries.len() || last.as_ref() != entries.last().map(|(id, _)| id)
            }) {
                self.stream_tail = Some((entries.len(), entries.last().map(|(id, _)| id.clone())));
            }
        } else {
            self.stream_tail = None;
        }
        if self.layout_version != Some((revision, running)) {
            self.layout_version = Some((revision, running));
            let next = LayoutRows::new(entries, running, &self.turns);
            let prefix = self
                .layout
                .indices
                .iter()
                .zip(&next.indices)
                .take_while(|(a, b)| a == b)
                .count();
            let suffix = self.layout.indices[prefix..]
                .iter()
                .rev()
                .zip(next.indices[prefix..].iter().rev())
                .take_while(|(a, b)| a == b)
                .count();
            let history = self.layout.indices.len();
            if prefix == history
                && list.item_count() == history + 1
                && let Some(slot) = committed
                    .and_then(|ix| next.indices.iter().position(|v| *v == ix))
                    .filter(|slot| *slot >= prefix)
            {
                // Reuse the measured stream slot for message_end, inserting a steer *before* it.
                list.splice(prefix..prefix, slot - prefix);
                list.splice(slot + 1..slot + 1, next.indices.len() - slot - 1);
            } else if list.item_count() >= history
                && (prefix + suffix != history || prefix + suffix != next.indices.len())
            {
                list.splice(
                    prefix..history - suffix,
                    next.indices.len() - prefix - suffix,
                );
            }
            self.layout = next;
        }
        let n = self.layout.indices.len() + live_count + usize::from(streaming);
        let old = list.item_count();
        if old != n {
            list.splice(old.min(n)..old, n.saturating_sub(old));
        }
    }
    /// 会話が表示範囲に収まるとき、先頭の行の上に空ける高さを測り直す。変わったら true。
    fn measure_lead(&mut self, list: &ListState) -> bool {
        let n = list.item_count();
        // Do not change the first row’s padding under a reader selecting a growing answer.
        let lead = if self.stream_tail.is_some() {
            px(0.)
        } else {
            match (
                list.bounds_for_item(0),
                n.checked_sub(1).and_then(|i| list.bounds_for_item(i)),
            ) {
                (Some(first), Some(last)) => {
                    let content = last.bottom() - first.top() - self.lead;
                    (list.viewport_bounds().size.height - content).max(px(0.))
                }
                _ => px(0.),
            }
        };
        let changed = (lead - self.lead).abs() > px(0.5);
        if changed {
            self.lead = lead;
        }
        changed
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ToolState {
    Done,
    Run,
    Fail,
    /// 呼び出したが、まだ実行されていない。
    Idle,
}
struct ToolLine<'a> {
    name: &'a str,
    text: &'a str,
    state: ToolState,
    /// 行に出す対象（1 行に切ったもの）と、コピーする全体。
    subject: String,
    target: &'a str,
    stats: Option<(usize, usize)>,
    patch: Option<&'a str>,
    duration: Option<u64>,
    truncated: bool,
    /// 左のレールが上・下の行につながるか。
    rail: (bool, bool),
}
/// ツールの印。完了は小さな青い四角、実行中は 2×2 の升、失敗はコーラル。
fn tool_mark(p: &Colors, state: ToolState) -> Div {
    match state {
        ToolState::Run => p.pixel(State::Run),
        ToolState::Fail => p.pixel(State::Fail),
        ToolState::Idle => p.pixel(State::Idle),
        ToolState::Done => div()
            .size(px(14.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .size(px(6.))
                    .rounded(px(1.5))
                    .bg(p.run.opacity(if p.dark { 0.75 } else { 0.7 })),
            ),
    }
}
/// 出力のうち見せる部分と、全体の行数。`tail` は末尾から（コマンドの結果は終わりの方が要る）。
fn clip(text: &str, limit: usize, tail: bool) -> (&str, usize) {
    let text = text.trim_end_matches('\n');
    let total = text.lines().count();
    if total <= limit {
        return (text, total);
    }
    let shown = if tail {
        let start = text
            .rmatch_indices('\n')
            .nth(limit - 1)
            .map_or(0, |(i, _)| i + 1);
        &text[start..]
    } else {
        let end = text
            .match_indices('\n')
            .nth(limit - 1)
            .map_or(text.len(), |(i, _)| i);
        &text[..end]
    };
    (shown, total)
}
/// 出力の下の 1 行（何行のうち何行か）と、コピーのラベル。
fn output_labels(
    total: usize,
    shown: usize,
    tail: bool,
    truncated: bool,
) -> (String, &'static str) {
    let mut label = if shown < total {
        format!(
            "全 {total} 行のうち{} {shown} 行",
            if tail { "末尾" } else { "" }
        )
    } else {
        format!("{total} 行")
    };
    if truncated {
        // Pi の側で切られた出力。全体はここにはない。
        label.push_str("・一部省略");
        (label, "表示分をコピー")
    } else {
        (label, "出力をコピー")
    }
}
/// `bash` の失敗の終了コード（Pi の出力の決まり文句から）。
fn exit_code(text: &str) -> Option<&str> {
    let rest = text.rsplit_once("exited with code ")?.1;
    let digits = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    (digits > 0).then(|| &rest[..digits])
}
/// ツールの 1 行（mock の tool）と、開いたときの出力・その場の差分。行の左の印はレールでつなぐ。
fn tool_row(
    conversation: &Entity<Conversation>,
    p: &Colors,
    id: String,
    line: ToolLine<'_>,
    review: Option<(Entity<super::Inspector>, state::Page, state::review::Turn)>,
    w: &mut Window,
    cx: &mut App,
) -> Div {
    let ToolLine {
        name,
        text,
        state,
        subject,
        target,
        stats,
        patch,
        duration,
        truncated,
        rail,
    } = line;
    let (live, failed) = (state == ToolState::Run, state == ToolState::Fail);
    let expandable = state != ToolState::Idle && (patch.is_some() || !text.trim().is_empty());
    let open = expandable && conversation.read(cx).open(&id, live || failed);
    let full = conversation.read(cx).full.contains(&id);
    let toggle = |set: fn(&mut Conversation) -> &mut HashSet<String>| {
        let (c, key) = (conversation.clone(), id.clone());
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            c.update(cx, |c, cx| {
                c.manual = true;
                let set = set(c);
                if !set.remove(&key) {
                    set.insert(key.clone());
                }
                cx.notify()
            })
        }
    };
    let open_review =
        |ins: Entity<super::Inspector>, page: state::Page, turn: state::review::Turn| {
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                // 行そのもの（開閉）には伝えない。
                cx.stop_propagation();
                ins.update(cx, |s, cx| {
                    s.load(page.clone(), Some(turn.clone()), false, cx)
                })
            }
        };
    // ホバーで出す操作。キーボードでは Shift+F10 のメニューから同じことができるので、Tab では止めない。
    let mut actions = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .invisible()
        .group_hover("tool", |s| s.visible());
    if let Some((ins, page, turn)) = review.clone() {
        actions = actions.child(
            Button::new(SharedString::from(format!("diff:{id}")))
                .link()
                .tab_stop(false)
                .label("差分を開く")
                .on_click(open_review(ins, page, turn)),
        );
    }
    if !target.is_empty() {
        let copied = target.to_owned();
        actions = actions.child(
            Button::icon(SharedString::from(format!("copy-target:{id}")), "copy")
                .small()
                .tab_stop(false)
                .tooltip(if name == "bash" {
                    "コマンドをコピー"
                } else {
                    "パスをコピー"
                })
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()))
                }),
        );
    }
    let mut fact = div().flex().flex_none().items_center().gap(px(8.));
    if let Some((added, removed)) = stats {
        fact = fact.child(super::diff_view::plus_minus(p, added, removed));
    } else if failed {
        fact = fact.child(div().text_color(p.fail_ink).child(match exit_code(text) {
            Some(code) => format!("終了コード {code}"),
            None => "失敗".into(),
        }));
    } else if state == ToolState::Done && !text.trim().is_empty() {
        fact = fact.child(format!(
            "{} 行",
            text.trim_end_matches('\n').lines().count()
        ));
    }
    if let Some(ms) = duration.filter(|ms| live || *ms >= 1000) {
        fact = fact.child(clock(ms));
    }
    let row = Button::new(SharedString::from(format!("tool:{id}")))
        .row()
        .h(px(30.))
        .gap(px(9.))
        .pl(px(5.))
        .pr(px(8.))
        .rounded(px(theme::R_CONTROL))
        .mono()
        .f(12., 18.)
        .text_color(p.ink3)
        .child(tool_mark(p, state))
        .child(
            div()
                .flex_none()
                .w5()
                .text_color(p.ink)
                .child(name.to_owned()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(p.ink2)
                .child(subject),
        )
        .child(actions)
        .child(fact)
        .child(if expandable {
            icon(if open { "chevDown" } else { "chevRight" }, 12., p.ink4).into_any_element()
        } else {
            div().size(px(12.)).flex_none().into_any_element()
        })
        .when(expandable, |b| b.on_click(toggle(|c| &mut c.toggled)));
    let foot = |label: String| {
        div()
            .h(px(30.))
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(11.))
            .pr(px(5.))
            .border_t_1()
            .border_color(p.line)
            .f(11.5, 18.)
            .text_color(p.ink3)
            .child(div().flex_1().min_w_0().truncate().child(label))
    };
    let frame = || {
        chat_text::out_frame(p)
            .ml(px(23.))
            .mt(px(2.))
            // 並びの最後の出力は、下に余白を足さない（mock の Main・Failed）。
            .mb(px(if rail.1 { 6. } else { 0. }))
            .when(failed, |d| d.border_color(p.fail_line))
    };
    let output = text.to_owned();
    let body = if !open {
        None
    } else if let Some(patch) = patch {
        let (view, total, shown) =
            chat_text::diff(&format!("diff:{id}"), patch, target, DIFF_LINES, w, cx);
        Some(frame().child(view).when(shown < total, |d| {
            d.child(foot(format!("全 {total} 行のうち {shown} 行")).when_some(
                review.clone(),
                |d, (ins, page, turn)| {
                    d.child(
                        Button::new(SharedString::from(format!("diff-all:{id}")))
                            .link()
                            .px(px(6.))
                            .label("差分を開く")
                            .on_click(open_review(ins, page, turn)),
                    )
                },
            ))
        }))
    } else {
        let tail = live || name == "bash";
        let (shown, total) = clip(text, if full { OUTPUT_FULL } else { OUTPUT_LINES }, tail);
        let lines = shown.lines().count();
        let (label, copy) = output_labels(total, lines, tail, truncated);
        let copied = output.clone();
        Some(
            frame()
                .child(
                    div()
                        .id(SharedString::from(format!("out-scroll:{id}")))
                        .flex()
                        .overflow_x_scroll()
                        .px(px(11.))
                        .py(px(8.))
                        .mono()
                        .f(12., 19.)
                        .text_color(p.ink2)
                        .child(div().flex_none().pr(px(12.)).child(chat_text::pre(
                            &format!("out:{id}"),
                            shown.to_owned().into(),
                            [].into(),
                            // 実行中の出力は、末尾に入力位置の縦線を出す（1 秒の半分ずつ点滅）。
                            live,
                            w,
                            cx,
                        ))),
                )
                .when(lines < total || full || truncated, |d| {
                    d.child(
                        foot(label)
                            .when(total > OUTPUT_LINES, |d| {
                                d.child(
                                    Button::new(SharedString::from(format!("all:{id}")))
                                        .link()
                                        .px(px(6.))
                                        .label(if full { "たたむ" } else { "すべて表示" })
                                        .on_click(toggle(|c| &mut c.full)),
                                )
                            })
                            .child(
                                Button::icon(SharedString::from(format!("copy-out:{id}")), "copy")
                                    .small()
                                    .tooltip(copy)
                                    .on_click(move |_, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            copied.clone(),
                                        ))
                                    }),
                            ),
                    )
                }),
        )
    };
    // レールは印の上下だけに引く（印の枠 14px と上下 2px は空ける）。開いた出力の横も通る。
    let rail_line = || div().absolute().left(px(6.5)).w(px(1.)).bg(p.line_strong);
    let opened = body.is_some();
    let panel = div()
        .relative()
        .child(div().group("tool").ml(px(-5.)).mr(px(-8.)).child(row))
        .children(body)
        .when(rail.0, |d| d.child(rail_line().top_0().h(px(6.))))
        .when(rail.1, |d| d.child(rail_line().top(px(24.)).bottom_0()))
        .when(!rail.1 && opened, |d| {
            d.child(rail_line().top(px(24.)).bottom(px(16.)))
        });
    let (_, copy) = output_labels(0, 0, false, truncated);
    context::on_right_click(panel, move |m| {
        m.item(context::copy(copy, output.clone())).when_some(
            review.clone(),
            |m, (ins, page, turn)| {
                m.item(
                    gpui_component::menu::PopupMenuItem::new("変更をレビュー").on_click(
                        move |_, _, cx| {
                            ins.update(cx, |s, cx| {
                                s.load(page.clone(), Some(turn.clone()), false, cx)
                            })
                        },
                    ),
                )
            },
        )
    })
}
/// まとめ・考えた時間の 1 行（mock の sum）: 弱い文字と、開閉の矢印。
fn fold_button(p: &Colors, id: String, label: String, open: bool) -> Button {
    Button::new(SharedString::from(id))
        .link()
        .muted()
        .h(px(24.))
        .gap(px(6.))
        .font_weight(FontWeight::NORMAL)
        .label(label)
        .child(icon(
            if open { "chevDown" } else { "chevRight" },
            12.,
            p.ink4,
        ))
}
/// 入力欄の上や会話の中に出す、知らせの 1 行（css.mjs の slip）。
pub(super) fn slip(p: &Colors, kind: Option<State>) -> Div {
    let (bg, line, ink) = match kind {
        Some(State::Wait) => (p.wait_soft, p.wait_line, p.wait_ink),
        Some(State::Fail) => (p.fail_soft, p.fail_line, p.fail_ink),
        Some(State::Run) => (p.accent_soft, p.accent_line, p.accent_ink),
        _ => (p.raised, p.line, p.ink2),
    };
    div()
        .min_h(px(32.))
        .flex()
        .items_center()
        .gap(px(8.))
        .pl(px(9.))
        .pr(px(5.))
        .rounded(px(theme::R_ROW))
        .bg(bg)
        .border_1()
        .border_color(line)
        .f12()
        .text_color(ink)
}

// A sidebar or header clock must not re-layout the transcript. GPUI can reuse the
// painted scene because the enclosing flex column, not the text, sizes this view.
struct Transcript {
    desktop: WeakEntity<Desktop>,
    key: EditorKey,
    media: chat_media::Media,
    inspector: Entity<super::chat_review::Inspector>,
    reader: FocusHandle,
}
impl Render for Transcript {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = self
            .desktop
            .update(cx, |desktop, cx| {
                desktop.transcript_body(self, &Colors::of(cx), w, cx)
            })
            .ok();
        div().size_full().flex().flex_col().children(body)
    }
}
// Keep foreground controls above the caret even when only its overlay repaints.
fn transcript_layers(
    body: impl IntoElement,
    caret: impl IntoElement,
    scroll: &ListState,
    latest: Option<impl IntoElement>,
) -> Div {
    div()
        .relative()
        .child(body)
        .child(caret)
        .vertical_scrollbar(scroll)
        .children(latest.map(|button| {
            div()
                .absolute()
                .bottom(px(10.))
                .right(px(24.))
                .child(button)
        }))
}
impl Desktop {
    pub(super) fn turn_elapsed(&self, host: &str, id: &str) -> Option<String> {
        let r = &self.machines.get(host)?.rows;
        let h = self.history.as_ref()?;
        if h.key.host != host
            || h.key.instance != id
            || !r.agent_active()
            || r.editor(host, id).as_ref() != Some(&h.key)
        {
            return None;
        }
        let observed = r.get("view", "runningSince").as_u64();
        let since = match h.since.get() {
            Some(clock) if clock.revision == r.entry_revision && clock.observed == observed => {
                clock.start
            }
            _ => {
                let since = running_since(r);
                h.since.set(Some(TurnClock {
                    revision: r.entry_revision,
                    observed,
                    start: since,
                }));
                since
            }
        }?;
        let now = chrono::Utc::now().timestamp_millis() as u64;
        now.checked_sub(since).map(elapsed)
    }
    /// 何もない会話の案内（mock の Empty）: コマンド・ファイル・画像の 3 つの入口。
    fn empty_conversation(&self, key: &EditorKey, p: &Colors) -> AnyElement {
        let rows = &self.machines[&key.host].rows;
        let cwd = rows.get("instance", &key.instance)["cwd"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let shown = compact_path(&cwd);
        let card = |key: Div, title: &'static str, body: Div| {
            div()
                .flex_1()
                .min_w(px(168.))
                .flex()
                .flex_col()
                .gap(px(6.))
                .pt(px(11.))
                .px(px(13.))
                .pb(px(12.))
                .rounded(px(theme::R_CARD))
                .border_1()
                .border_color(p.line)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            key.min_w(px(20.))
                                .h(px(20.))
                                .px(px(5.))
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .rounded(px(theme::R_CHIP))
                                .bg(p.sunken)
                                .text_color(p.ink3)
                                .f(11., 11.)
                                .w5(),
                        )
                        .child(div().f13().w6().text_color(p.ink).child(title)),
                )
                .child(body.f12().text_color(p.ink3))
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .px(px(24.))
            .debug_selector(|| "empty-conversation".into())
            .child(
                div()
                    .w_full()
                    .max_w(px(640.))
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(ui::mark(p, 34.))
                    .child(
                        div()
                            .mt(px(18.))
                            .f20()
                            .w6()
                            .text_color(p.ink)
                            .child("何から始めますか？"),
                    )
                    .child(
                        div()
                            .mt(px(6.))
                            .w_full()
                            .prose()
                            .text_color(p.ink2)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .mono()
                                            .f(13., 22.)
                                            .id("empty-folder")
                                            .tooltip(ui::tooltip(cwd.clone()))
                                            .child(shown),
                                    )
                                    .when(!cwd.is_empty(), |d| {
                                        d.child(
                                            Button::icon("copy-empty-folder", "copy")
                                                .small()
                                                .tooltip("フォルダのパスをコピー")
                                                .on_click(move |_, _, cx| {
                                                    cx.write_to_clipboard(
                                                        ClipboardItem::new_string(cwd.clone()),
                                                    )
                                                }),
                                        )
                                    }),
                            )
                            .child("Pi が待機しています。PC のターミナルの Pi と同じ会話です。"),
                    )
                    .child(
                        div()
                            .mt(px(22.))
                            .w_full()
                            .flex()
                            .flex_wrap()
                            .gap(px(10.))
                            .child(card(
                                div().child("/"),
                                "コマンド",
                                div().child("/resume で過去の会話を開く、/tree で途中へ戻る"),
                            ))
                            .child(card(
                                div().child("@"),
                                "ファイル",
                                div().child("ファイル名を書くと、Pi がその中身を読んで答えます"),
                            ))
                            .child(card(
                                div().child(icon("image", 12., p.ink3)),
                                "画像",
                                div().child("ドラッグ＆ドロップか貼り付けで、4 枚まで添付できます"),
                            )),
                    ),
            )
            .into_any_element()
    }
    pub(super) fn conversation(
        &self,
        key: &EditorKey,
        p: &Colors,
        media: super::chat_media::Media,
        inspector: Entity<super::chat_review::Inspector>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let desktop = cx.entity();
        let history = self.history.as_ref().unwrap();
        let identity = history.conversation.entity_id();
        let holder = w.use_keyed_state(("transcript", identity), cx, |_, cx| {
            cx.new(|cx| {
                cx.observe(&desktop, |_, _, cx| cx.notify()).detach();
                Transcript {
                    desktop: desktop.downgrade(),
                    reader: cx.focus_handle(),
                    key: key.clone(),
                    media: media.clone(),
                    inspector: inspector.clone(),
                }
            })
        });
        let view = holder.read(cx).clone();
        view.update(cx, |t, _| {
            t.media = media;
            t.inspector = inspector;
        });
        // A caret tick invalidates its overlay, not the cached sibling transcript.
        let carets = w
            .use_state(cx, |w, cx| cx.new(|cx| ui::SpinnerClock::new(true, w, cx)))
            .read(cx)
            .clone();
        let manual = history.conversation.clone();
        let latest = (!at_tail(&history.scroll)).then(|| {
            let latest = history.scroll.clone();
            let resume = history.conversation.clone();
            Button::new("latest")
                .small()
                .lead("arrowDown")
                .label("最新へ")
                .shadow(p.shadow_card())
                .on_click(move |_, w, cx| {
                    resume.update(cx, |c, _| c.follow.pin(&latest));
                    w.refresh()
                })
        });
        transcript_layers(
            AnyView::from(view.clone()).cached(StyleRefinement::default().size_full()),
            carets,
            &history.scroll,
            latest,
        )
        .on_action(move |_: &chat_text::ToggleCodeDisclosure, _, cx| {
            manual.update(cx, |c, cx| {
                c.manual = true;
                cx.notify();
            });
        })
        .track_focus(&view.read(cx).reader)
        .flex_1()
        .min_h_0()
        .w_full()
        .into_any_element()
    }
    fn transcript_body(
        &self,
        transcript: &Transcript,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = &transcript.key;
        let media = transcript.media.clone();
        let inspector = transcript.inspector.clone();
        let rows = &self.machines[&key.host].rows;
        let entries = rows.group("entry");
        let streaming = ["text", "thinking"].iter().any(|k| {
            rows.get("stream", k)
                .as_str()
                .is_some_and(|s| !s.is_empty())
        });
        let history = self
            .history
            .as_ref()
            .expect("history is bound before rendering chat");
        let conversation = history.conversation.clone();
        let scroll = &history.scroll;
        let stream_reader = w.use_state(cx, |_, cx| cx.focus_handle()).read(cx).clone();
        let old_count = scroll.item_count();
        let at_end = at_tail(scroll);
        let (live, tools) = parent_tools(rows, &conversation.read(cx).toggled);
        let content = (
            rows.entry_revision,
            rows.get("stream", "text").as_str().map_or(0, str::len),
            rows.get("stream", "thinking").as_str().map_or(0, str::len),
            tools,
        );
        let new_content = old_count == 0 || conversation.read(cx).last_content != Some(content);
        let stream_focused = stream_reader.contains_focused(w, cx);
        let scroll_top = scroll.logical_scroll_top();
        let before = conversation.read(cx).stream_tail.as_ref().map(|p| p.0);
        let running = rows.agent_active();
        let follow = conversation.read(cx).follow.wants(
            scroll,
            new_content,
            at_end,
            conversation.read(cx).manual,
            transcript.reader.contains_focused(w, cx),
        );
        conversation.update(cx, |c, _| {
            c.manual = false;
            if !follow {
                c.follow.pinned = None;
            }
            c.last_content = Some(content);
            c.prepare(
                entries,
                streaming,
                scroll,
                running,
                rows.entry_revision,
                live.len(),
            )
        });
        let stream_answer = format!(
            "stream:{}:{}",
            conversation.entity_id().as_u64(),
            conversation.read(cx).stream_generation
        );
        let n = scroll.item_count();
        if stream_focused
            && let Some(before) = before
            && before < entries.len()
        {
            // message_end replaces the stream; an intervening steer inserts above it.
            // A splice must not remount the selected heading at the bottom of a tall answer.
            let committed = entries[before..]
                .iter()
                .position(|(_, v)| v["kind"] == "assistant");
            let row = committed
                .and_then(|i| {
                    conversation
                        .read(cx)
                        .layout
                        .indices
                        .iter()
                        .position(|v| *v == before + i)
                })
                .unwrap_or(n.saturating_sub(1));
            scroll.scroll_to(ListOffset {
                item_ix: row,
                offset_in_item: if scroll_top.item_ix == old_count.saturating_sub(1) {
                    scroll_top.offset_in_item
                } else {
                    px(0.)
                },
            });
        } else if follow {
            conversation.update(cx, |c, _| c.follow.pin(scroll));
        }
        if n == 0 {
            return self.empty_conversation(key, p);
        }
        let after = scroll.clone();
        let measured = conversation.clone();
        let p = *p;
        let desktop = cx.entity();
        let k = key.clone();
        let list = list(scroll.clone(), move |i, w, cx| {
            let item = desktop.update(cx, |this, cx| {
                let data = &this.machines[&k.host].rows;
                let entries = data.group("entry");
                let now = chrono::Utc::now().timestamp_millis() as u64;
                // 前後の行（何も描かない回答は飛ばす）から、上の間隔とツールのレールを決める。
                let c = conversation.read(cx);
                let layout = &c.layout;
                let history_len = layout.indices.len();
                let count = history_len + live.len() + usize::from(streaming);
                let kind_at = |j: usize| match layout.indices.get(j) {
                    Some(&idx) => match entries.get(idx).map(|(_, v)| v["kind"].as_str()) {
                        Some(Some("user")) => Some(RowKind::User),
                        Some(Some("tool_result")) => Some(RowKind::Tool),
                        Some(_) if !layout.blank(entries, data, idx) => Some(RowKind::Answer),
                        _ => None,
                    },
                    None if j < history_len + live.len() => Some(RowKind::Tool),
                    None if j < count => Some(RowKind::Answer),
                    None => None,
                };
                let prev = (i.saturating_sub(8)..i)
                    .rev()
                    .find_map(|j| Some((j, kind_at(j)?)));
                let next = (i + 1..count.min(i + 9)).find_map(kind_at);
                let kind = kind_at(i);
                let gap = match (kind, prev) {
                    (None, _) => 0.,
                    (_, None) => 18.,
                    (Some(RowKind::User), _) => 26.,
                    (Some(RowKind::Tool), Some((_, RowKind::Tool))) => 0.,
                    (Some(RowKind::Tool), _) => 6.,
                    // まとめの 1 行（ターンをたたんだとき）のすぐ下は詰める。
                    (Some(RowKind::Answer), Some((j, RowKind::User)))
                        if layout
                            .indices
                            .get(j)
                            .is_some_and(|idx| layout.summaries.contains_key(idx)) =>
                    {
                        4.
                    }
                    (Some(RowKind::Answer), Some((_, RowKind::User))) => 14.,
                    (Some(RowKind::Answer), _) => 10.,
                };
                let rail = (
                    matches!(prev, Some((_, RowKind::Tool))),
                    next == Some(RowKind::Tool),
                );
                let lead = if i == 0 { c.lead } else { px(0.) };
                let frame = move || {
                    div()
                        .w_full()
                        .px(px(16.))
                        .pt(lead + px(gap))
                        .when(i + 1 == count, |d| d.pb(px(18.)))
                };
                if let Some(ix) = i.checked_sub(history_len).and_then(|j| live.get(j))
                    && let Some((id, v)) = data.group("tool").get(*ix)
                {
                    let text = v["partial"]["content"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|b| b["text"].as_str())
                        .collect::<Vec<_>>()
                        .join("\n");
                    let name = v["toolName"].as_str().unwrap_or("ツール");
                    return frame()
                        .child(tool_row(
                            &conversation,
                            &p,
                            format!("live:{id}"),
                            ToolLine {
                                name,
                                text: &text,
                                state: ToolState::Run,
                                subject: tool_subject(name, &v["args"], &Value::Null).0,
                                target: tool_target(name, &v["args"]),
                                stats: None,
                                patch: None,
                                duration: v["startedAt"].as_u64().map(|t| now.saturating_sub(t)),
                                truncated: false,
                                rail,
                            },
                            None,
                            w,
                            cx,
                        ))
                        .into_any_element();
                }
                let index = layout.indices.get(i).copied().unwrap_or(entries.len());
                let row = entries.get(index);
                let v = row.map(|(_, v)| v).unwrap_or(&Value::Null);
                let stream = row.is_none();
                if !stream && kind.is_none() {
                    return frame().into_any_element();
                }
                let id = row.map_or_else(|| "stream".to_owned(), |(id, _)| format!("entry:{id}"));
                let text = if stream {
                    data.get("stream", "text").as_str()
                } else {
                    v["text"].as_str()
                }
                .unwrap_or("");
                let images = state::images::history_count(v);
                let fetch = data.get("view", "entryImages") == true;

                let open_run = |call: &str| -> Option<Button> {
                    let run = data.original_run(call)?.to_owned();
                    let ins = inspector.clone();
                    Some(
                        Button::new(SharedString::from(format!("original:{id}:{call}")))
                            .link()
                            .lead("agents")
                            .label("サブエージェントの実行を開く")
                            .on_click(move |_, _, cx| {
                                ins.update(cx, |s, cx| {
                                    s.tab = Some(Tab::Agents);
                                    s.child = None;
                                    s.run = Some(run.clone());
                                    cx.notify()
                                })
                            }),
                    )
                };
                if v["kind"] == "tool_result" {
                    let cid = v["toolCallId"].as_str().unwrap_or("");
                    let pairs = &layout.pairs;
                    let call = pairs
                        .by_result
                        .get(&index)
                        .map(|pos| &entries[pos.entry].1["toolCalls"][pos.slot]);
                    let name = call
                        .and_then(|c| c["name"].as_str())
                        .or(v["toolName"].as_str())
                        .unwrap_or("ツール");
                    let args = call.map_or(&Value::Null, |c| &c["args"]);
                    let (subject, stats) = tool_subject(name, args, &v["details"]);
                    let unique = pairs.unique(cid) && call.is_some();
                    let duration = unique
                        .then(|| data.get("tool", cid)["durationMs"].as_u64())
                        .flatten();
                    let review = pairs
                        .change_turn(entries, index)
                        .map(|turn| (inspector.clone(), media.page.clone(), turn));
                    let run = unique.then(|| open_run(cid)).flatten();
                    let line = ToolLine {
                        name,
                        text,
                        state: if v["isError"] == true {
                            ToolState::Fail
                        } else {
                            ToolState::Done
                        },
                        subject,
                        target: tool_target(name, args),
                        stats,
                        patch: tool_patch(name, &v["details"]).filter(|_| stats.is_some()),
                        duration,
                        truncated: v["truncated"] == true,
                        rail,
                    };
                    return frame()
                        .child(tool_row(&conversation, &p, id, line, review, w, cx))
                        .children(run.map(|b| div().ml(px(23.)).mt(px(2.)).flex().child(b)))
                        .when(images > 0, |b| {
                            b.child(div().ml(px(23.)).mt(px(4.)).child(media.history(
                                &row.unwrap().0,
                                v,
                                fetch,
                                chat_media::TILE_MESSAGE,
                                w,
                                cx,
                            )))
                        })
                        .into_any_element();
                }
                let user = v["kind"] == "user";
                let show_work = !layout.folded_answers.contains(&index);
                let thinking = if !show_work {
                    &Value::Null
                } else if stream {
                    data.get("stream", "thinking")
                } else {
                    &v["thinking"]
                };
                // この先は会話の状態を書き換える（文の組み立て）ので、読んだものを先に取り出す。
                let stream_generation = c.stream_generation;
                let thought = thinking.as_str().filter(|s| !s.is_empty()).map(|t| {
                    let active =
                        stream && text.is_empty() && data.get("stream", "thinkingUntil").is_null();
                    let ms = if stream {
                        data.get("stream", "thinkingUntil")
                            .as_u64()
                            .zip(data.get("stream", "thinkingSince").as_u64())
                            .map(|(a, b)| a.saturating_sub(b))
                    } else {
                        data.get("thinkingMs", &row.unwrap().0).as_u64()
                    };
                    let tid = if stream {
                        format!("stream:{stream_generation}")
                    } else {
                        id.clone()
                    };
                    (
                        t,
                        thought_label(active, ms),
                        c.thought.get(&tid).copied().unwrap_or(active),
                        tid,
                    )
                });
                let summary = layout
                    .summaries
                    .get(&index)
                    .map(|s| (s.clone(), c.turns.contains(&entries[index].0)));
                let waiting: Vec<_> = if stream {
                    vec![]
                } else {
                    layout
                        .waiting_calls(v, data, index)
                        .map(|call| {
                            let name = call["name"].as_str().unwrap_or("ツール");
                            (
                                name.to_owned(),
                                tool_subject(name, &call["args"], &Value::Null).0,
                                call["id"]
                                    .as_str()
                                    .filter(|id| layout.pairs.unique(id))
                                    .and_then(open_run),
                            )
                        })
                        .collect()
                };
                let failed = failed_answer(v);
                let review = (failed && !stream)
                    .then(|| layout.begins.get(index).copied())
                    .flatten()
                    .filter(|begin| layout.changed(entries, *begin))
                    .map(|begin| state::review::Turn::at(entries, begin));

                let doc = (!text.is_empty()).then(|| {
                    conversation.update(cx, |c, cx| {
                        let answer = if stream { &stream_answer } else { &id };
                        c.documents
                            .view(id.clone(), text, stream, Some((&media, answer)), w, cx)
                    })
                });
                let copy_button = |id: &str| {
                    let copy = text.to_owned();
                    Button::icon(SharedString::from(format!("copy-message:{id}")), "copy")
                        .small()
                        .tab_stop(false)
                        .tooltip("コピー")
                        .invisible()
                        .group_hover("message", |s| s.visible())
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()))
                        })
                };
                let toggle_turn = |uid: String| {
                    let c = conversation.clone();
                    move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                        c.update(cx, |s, cx| {
                            s.manual = true;
                            s.layout_version = None;
                            if !s.turns.remove(&uid) {
                                s.turns.insert(uid.clone());
                            }
                            cx.notify()
                        })
                    }
                };
                let message = if user {
                    // 自分の発言: 右に寄せた札（左上・右上・左下は 12px、右下だけ 3px）。
                    let bubble = div()
                        .min_w_0()
                        .max_w(relative(0.76))
                        .bg(p.raised)
                        .border_1()
                        .border_color(p.line)
                        .rounded(px(theme::R_COMPOSER))
                        .rounded_br(px(3.))
                        .text_color(p.ink)
                        .prose()
                        .f(14., 23.)
                        .map(|d| {
                            if images > 0 {
                                d.p(px(7.))
                            } else {
                                d.px(px(12.)).py(px(7.))
                            }
                        })
                        .when(images > 0, |d| {
                            d.child(media.history(
                                &row.unwrap().0,
                                v,
                                fetch,
                                chat_media::TILE_MESSAGE,
                                w,
                                cx,
                            ))
                        })
                        .children(
                            doc.map(|doc| {
                                div().when(images > 0, |d| d.pt(px(6.)).px(px(5.))).child(doc)
                            }),
                        );
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex()
                                .items_end()
                                .justify_end()
                                .gap(px(6.))
                                .when(!text.is_empty(), |d| d.child(copy_button(&id)))
                                .child(bubble),
                        )
                        .children(summary.map(|(label, open)| {
                            div().mt(px(14.)).flex().child(
                                fold_button(&p, format!("turn:{id}"), label, open)
                                    .on_click(toggle_turn(entries[index].0.clone())),
                            )
                        }))
                } else {
                    let has_thought = thought.is_some();
                    let meta = (!stream).then(|| meta_line(v, now)).flatten();
                    div()
                        .flex()
                        .flex_col()
                        .children(thought.map(|(thinking, label, open, tid)| {
                            let c = conversation.clone();
                            let key = tid.clone();
                            div()
                                .flex()
                                .flex_col()
                                .items_start()
                                .child(
                                    fold_button(&p, format!("thought:{id}"), label, open)
                                        .lead("bulb")
                                        .on_click(move |_, _, cx| {
                                            c.update(cx, |s, cx| {
                                                s.manual = true;
                                                s.thought.insert(key.clone(), !open);
                                                cx.notify()
                                            })
                                        }),
                                )
                                .when(open, |d| {
                                    d.child(
                                        div()
                                            .mt(px(2.))
                                            .mb(px(4.))
                                            .pl(px(12.))
                                            .border_l_2()
                                            .border_color(p.line)
                                            .f12()
                                            .text_color(p.ink3)
                                            .child(chat_text::plain(
                                                &format!("thinking:{tid}"),
                                                thinking.to_owned().into(),
                                                w,
                                                cx,
                                            )),
                                    )
                                })
                        }))
                        .children(doc.map(|doc| {
                            div()
                                .when(has_thought, |d| d.mt(px(4.)))
                                .map(|d| {
                                    if v["kind"] == "assistant" || stream {
                                        d.prose().text_color(p.ink)
                                    } else {
                                        // Pi の回答ではない記録（圧縮の要約など）は控えめに出す。
                                        d.f12().text_color(p.ink3)
                                    }
                                })
                                .child(doc)
                        }))
                        .children(waiting.into_iter().map(|(name, subject, run)| {
                            div()
                                .mt(px(6.))
                                .flex()
                                .flex_col()
                                .items_start()
                                .child(
                                    div()
                                        .h(px(30.))
                                        .w_full()
                                        .flex()
                                        .items_center()
                                        .gap(px(9.))
                                        .mono()
                                        .f(12., 18.)
                                        .child(tool_mark(&p, ToolState::Idle))
                                        .child(div().flex_none().w5().text_color(p.ink).child(name))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .truncate()
                                                .text_color(p.ink2)
                                                .child(subject),
                                        ),
                                )
                                .children(run.map(|b| div().ml(px(23.)).child(b)))
                        }))
                        .when(v["stopReason"] == "aborted", |d| {
                            d.child(
                                slip(&p, None)
                                    .mt(px(10.))
                                    .child(icon("stop", 13., p.ink3))
                                    .child(
                                        "中断しました。変更は差分で、送信待ちは履歴で確認してください。",
                                    ),
                            )
                        })
                        .when(failed, |d| {
                            // 失敗の知らせ（mock の Failed）。変更があれば、そのターンの差分を開ける。
                            let ins = inspector.clone();
                            let page = media.page.clone();
                            d.child(
                                div()
                                    .mt(px(14.))
                                    .flex()
                                    .items_center()
                                    .gap(px(10.))
                                    .py(px(11.))
                                    .pl(px(13.))
                                    .pr(px(11.))
                                    .rounded(px(theme::R_CARD))
                                    .bg(p.fail_soft)
                                    .border_1()
                                    .border_color(p.fail_line)
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .text_color(p.fail_ink)
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(10.))
                                                    .f13()
                                                    .w6()
                                                    .child(p.pixel(State::Fail))
                                                    .child("このターンは失敗で終わりました"),
                                            )
                                            .children(v["errorMessage"].as_str().map(|e| {
                                                div().pl(px(24.)).f12().child(chat_text::plain(
                                                    &format!("error:{id}"),
                                                    e.to_owned().into(),
                                                    w,
                                                    cx,
                                                ))
                                            })),
                                    )
                                    .children(review.map(|turn| {
                                        Button::new(SharedString::from(format!("failed:{id}")))
                                            .small()
                                            .label("変更を見る")
                                            .on_click(move |_, _, cx| {
                                                ins.update(cx, |s, cx| {
                                                    s.load(
                                                        page.clone(),
                                                        Some(turn.clone()),
                                                        false,
                                                        cx,
                                                    )
                                                })
                                            })
                                    })),
                            )
                        })
                        .when(images > 0, |d| {
                            d.child(div().mt(px(8.)).child(media.history(
                                &row.unwrap().0,
                                v,
                                fetch,
                                chat_media::TILE_ANSWER,
                                w,
                                cx,
                            )))
                        })
                        .children(meta.map(|meta| {
                            div()
                                .mt(px(8.))
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .mono()
                                .f(11., 16.)
                                .text_color(p.ink3)
                                .child(meta)
                                .when(!text.is_empty(), |d| d.child(copy_button(&id)))
                        }))
                };
                let message = frame()
                    .group("message")
                    .debug_selector(|| format!("message-{id}"))
                    .when(stream, |d| d.track_focus(&stream_reader))
                    .child(message);
                let raw = text.to_owned();
                let pg = media.page.clone();
                let app = cx.weak_entity();
                let fork = row
                    .filter(|_| user && data.get("view", "status") == "idle")
                    .map(|(id, _)| id.clone());
                context::on_right_click(message, move |m| {
                    let owner = app.clone();
                    let source = pg.clone();
                    let pg = pg.clone();
                    let app = app.clone();
                    let quoted = raw.clone();
                    m.item(context::copy("メッセージ全文をコピー", raw.clone()))
                        .item(
                            gpui_component::menu::PopupMenuItem::new("引用して返信").on_click(
                                move |_, w, cx| {
                                    let _ = app.update(cx, |app, cx| {
                                        if pg.visible(app)
                                            && !app.composing
                                            && let Some((_, input, _)) = &app.input
                                        {
                                            input.update(cx, |s, cx| {
                                                s.insert(
                                                    format!(
                                                        "{}\n",
                                                        quoted
                                                            .lines()
                                                            .map(|s| format!("> {s}"))
                                                            .collect::<Vec<_>>()
                                                            .join("\n")
                                                    ),
                                                    w,
                                                    cx,
                                                );
                                                s.focus(w, cx)
                                            });
                                        }
                                    });
                                },
                            ),
                        )
                        .when_some(fork.clone(), |m, id| {
                            m.item(
                                gpui_component::menu::PopupMenuItem::new("ここから分岐").on_click(
                                    move |_, w, cx| {
                                        let _ = owner.update(cx, |app, cx| {
                                            if !source.visible(app) {
                                                return;
                                            }
                                            app.prepare_dialog(w, cx);
                                            if app.open_sheet(state::SheetPage::Fork).is_ok() {
                                                app.sheet_action(
                                                    state::SheetAction::Fork(id.clone()),
                                                    w,
                                                    cx,
                                                );
                                            }
                                        });
                                    },
                                ),
                            )
                        })
                })
                .into_any_element()
            });
            ui::column(item).into_any_element()
        })
        .size_full();
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .on_children_prepainted(move |_, _, cx| {
                measured.update(cx, |c, cx| {
                    c.follow.measured(&after);
                    if c.measure_lead(&after) {
                        cx.notify()
                    }
                })
            })
            .child(list)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::transcript;
    use gpui::{Context, ListOffset, ListState, Window, div, list, point, prelude::*, px, size};
    #[gpui::test]
    fn latest_button_paints_after_the_caret(cx: &mut gpui::TestAppContext) {
        use std::{cell::RefCell, rc::Rc};
        type Paint = (&'static str, gpui::Bounds<gpui::Pixels>);
        struct Layers(Rc<RefCell<Vec<Paint>>>);
        impl Render for Layers {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let layer = |name| {
                    let log = self.0.clone();
                    gpui::canvas(
                        |_, _, _| (),
                        move |bounds, _, _, _| log.borrow_mut().push((name, bounds)),
                    )
                };
                super::transcript_layers(
                    layer("list").size_full(),
                    layer("caret")
                        .absolute()
                        .bottom(px(14.))
                        .right(px(30.))
                        .w(px(2.))
                        .h(px(13.)),
                    &transcript(),
                    Some(layer("latest").size(px(40.))),
                )
                .size_full()
            }
        }
        cx.update(gpui_component::init);
        let log = Rc::new(RefCell::new(Vec::new()));
        let (_, w) = cx.add_window_view(|_, _| Layers(log.clone()));
        w.run_until_parked();
        let log = log.borrow();
        let [("list", list), ("caret", caret), ("latest", latest)] = &log[log.len() - 3..] else {
            panic!("unexpected paint order: {log:?}")
        };
        assert_eq!(list.intersect(caret), *caret);
        assert_eq!(latest.intersect(caret), *caret);
    }
    #[gpui::test]
    fn follows_through_delayed_height_but_not_reader_movement(cx: &mut gpui::TestAppContext) {
        use std::{cell::Cell, rc::Rc};
        struct Growing(ListState, Rc<Cell<f32>>);
        impl Render for Growing {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let height = self.1.get();
                list(self.0.clone(), move |_, _, _| {
                    div().h(px(height)).into_any_element()
                })
                .size_full()
            }
        }
        let list = transcript();
        list.splice(0..0, 1);
        let h = Rc::new(Cell::new(600.));
        let window = cx.add_empty_window();
        let mut follow = super::Follow::default();
        let mut draw = || {
            window.draw(point(px(0.), px(0.)), size(px(400.), px(200.)), |_, cx| {
                cx.new(|_| Growing(list.clone(), h.clone()))
            })
        };
        follow.pin(&list);
        draw();
        follow.measured(&list);
        assert!(super::at_tail(&list));
        h.set(900.);
        draw();
        assert!(!super::at_tail(&list));
        assert!(follow.wants(&list, false, false, false, false));
        follow.pin(&list);
        draw();
        follow.measured(&list);
        assert!(super::at_tail(&list));
        assert!(!follow.wants(&list, true, true, true, false));
        assert!(!follow.wants(&list, true, true, false, true));
        list.scroll_by(px(-70.));
        assert!(!follow.wants(&list, true, false, false, false));
    }
    fn transcript_heights(
        cx: &mut gpui::TestAppContext,
        kind: &str,
        text: String,
    ) -> [gpui::Pixels; 5] {
        let (app, w, _) = super::super::tests::open_chat(cx);
        app.update(w, |d, cx| {
            d.machines.get_mut("fixture").unwrap().rows.apply(
                (
                    2,
                    vec![pimate_core::Change::Upsert(pimate_core::Item {
                        collection: "entry".into(),
                        id: "sample".into(),
                        position: 0,
                        json: serde_json::json!({"kind":kind, "text":text}).to_string(),
                    })],
                ),
                || unreachable!(),
            );
            cx.notify();
        });
        w.update(|_, cx| super::super::keys::init(cx));
        [
            (1200., None),
            (480., None),
            (1200., None),
            (1200., Some("secondary-shift-d")),
            (1200., Some("escape")),
        ]
        .map(|(width, key)| {
            w.simulate_resize(size(px(width), px(900.)));
            if let Some(key) = key {
                w.simulate_keystrokes(key);
            }
            w.run_until_parked();
            w.update(|w, _| w.refresh());
            w.run_until_parked();
            w.debug_bounds("message-entry:sample").unwrap().size.height
        })
    }
    #[gpui::test]
    fn unlinked_paragraph_between_linked_paragraphs_uses_transcript_width(
        cx: &mut gpui::TestAppContext,
    ) {
        let text = format!(
            "[North](https://example.org/north) と [South](https://example.org/south) を `directory` で確認します。\n\n明日の観察では東側から出発して、**目印の旗**を確認します。{}\n\n[公園](https://example.org/park) の周辺を歩きます。{} `map` を確認しました。",
            "夕方には出発した場所まで歩いて戻ります。".repeat(6),
            "気を付けて歩いてください。".repeat(12)
        );
        let heights = transcript_heights(cx, "assistant", text);
        assert!(
            heights.iter().all(|height| *height < px(900.)),
            "{heights:?}"
        );
    }
    #[gpui::test]
    fn long_user_bubble_keeps_a_readable_width(cx: &mut gpui::TestAppContext) {
        let text = ("広場へ行って青い旗を見つけました。そのあとに駅まで戻りました。".repeat(3)
            + "\n\n")
            .repeat(32);
        let [initial, narrow, restored, docked, undocked] = transcript_heights(cx, "user", text);
        assert!(
            initial < narrow && narrow < px(5000.),
            "{initial}, {narrow}"
        );
        assert_eq!(restored, initial);
        assert!(docked > initial, "{docked}, {initial}");
        assert_eq!(undocked, initial);
    }
    #[gpui::test]
    fn expanding_the_last_code_block_releases_tail_follow(cx: &mut gpui::TestAppContext) {
        let (app, w, _socket) = super::super::tests::open_chat(cx);
        w.simulate_resize(size(px(1200.), px(950.)));
        app.update(w, |d, cx| {
            let code = format!("```rust\n{}```", "let x = 1;\n".repeat(180));
            d.machines.get_mut("fixture").unwrap().rows.apply(
                (
                    2,
                    vec![
                        pimate_core::Change::Upsert(pimate_core::Item {
                            collection: "entry".into(),
                            id: "first".into(),
                            position: 0,
                            json:
                                serde_json::json!({"kind":"user", "text":"prior line\n".repeat(50)})
                                    .to_string(),
                        }),
                        pimate_core::Change::Remove {
                            collection: "question".into(),
                            id: "q".into(),
                        },
                        pimate_core::Change::Upsert(pimate_core::Item {
                            collection: "entry".into(),
                            id: "last".into(),
                            position: 1,
                            json: serde_json::json!({"kind":"assistant", "text":code}).to_string(),
                        }),
                    ],
                ),
                || unreachable!(),
            );
            cx.notify();
        });
        w.run_until_parked();
        w.update(|w, _| w.refresh());
        w.run_until_parked();
        let list = app.read_with(w, |d, cx| {
            let h = d.history.as_ref().unwrap();
            assert!(h.conversation.read(cx).follow.pinned.is_some());
            h.scroll.clone()
        });
        assert!(super::at_tail(&list));
        let before = super::Follow::offset(&list);
        let button = w.debug_bounds("code-disclosure").unwrap().center();
        w.simulate_click(button, Default::default());
        w.run_until_parked();
        w.update(|w, _| w.refresh());
        w.run_until_parked();
        assert!(list.max_offset_for_scrollbar().height > px(2000.));
        assert!(!super::at_tail(&list));
        assert_eq!(super::Follow::offset(&list), before);
    }
    #[gpui::test]
    fn final_delta_stays_visible_after_markdown_publishes_without_another_event(
        cx: &mut gpui::TestAppContext,
    ) {
        let (app, w, _) = super::super::tests::open_chat(cx);
        w.simulate_resize(size(px(1000.), px(600.)));
        let delta = |rev, lines, w: &mut gpui::VisualTestContext| {
            let text = "改行する段落。\n\n".repeat(lines);
            app.update(w, |d, cx| {
                d.machines.get_mut("fixture").unwrap().rows.apply(
                    (
                        rev,
                        vec![pimate_core::Change::Upsert(pimate_core::Item {
                            collection: "stream".into(),
                            id: "text".into(),
                            position: 0,
                            json: serde_json::json!(text).to_string(),
                        })],
                    ),
                    || unreachable!(),
                );
                cx.notify();
            });
            w.run_until_parked();
            w.executor()
                .advance_clock(std::time::Duration::from_millis(160));
            w.run_until_parked();
        };
        delta(2, 1, w);
        delta(3, 50, w);
        let list = app.read_with(w, |d, _| d.history.as_ref().unwrap().scroll.clone());
        assert!(list.max_offset_for_scrollbar().height > px(150.));
        assert!(super::at_tail(&list));
        list.scroll_by(px(-90.));
        let top = super::Follow::offset(&list);
        delta(4, 80, w);
        assert_eq!(super::Follow::offset(&list), top);
        assert!(!super::at_tail(&list));
    }
    #[test]
    fn parent_preview_changes_only_when_visible() {
        use pimate_core::{Item, Snapshot};
        use serde_json::json;
        let rows = |parent, child| {
            super::Rows::snapshot(Snapshot{revision:1,items:[("p",parent,None),("c",child,Some("p"))].into_iter().map(|(id,text,owner)|Item{collection:"tool".into(),id:id.into(),position:0,json:json!({"status":"running","parentToolCallId":owner,"partial":{"content":[{"text":text}]}}).to_string()}).collect()})
        };
        // 実行中の行は初めから開いている。閉じた行の出力が変わっても、追従のきっかけにしない。
        let key = |p, c| super::parent_tools(&rows(p, c), &Default::default());
        assert_ne!(key("a", "a"), key("b", "a"));
        assert_eq!(key("a", "a"), key("a", "b"));
        let closed = ["live:p".into()].into();
        assert_eq!(
            super::parent_tools(&rows("a", "x"), &closed),
            super::parent_tools(&rows("b", "x"), &closed)
        );
    }
    #[test]
    fn truncated_preview_labels_both_count_and_copy() {
        assert_eq!(
            super::output_labels(2, 2, false, true),
            ("2 行・一部省略".into(), "表示分をコピー")
        );
        assert_eq!(
            super::output_labels(2, 2, false, false),
            ("2 行".into(), "出力をコピー")
        );
        assert_eq!(
            super::output_labels(42, 12, true, false).0,
            "全 42 行のうち末尾 12 行"
        );
        assert_eq!(
            super::output_labels(42, 12, false, false).0,
            "全 42 行のうち 12 行"
        );
    }
    #[test]
    fn long_output_shows_its_head_or_tail_on_line_boundaries() {
        let text = "一\n二\n三\n四\n";
        assert_eq!(super::clip(text, 4, false), ("一\n二\n三\n四", 4));
        assert_eq!(super::clip(text, 2, false), ("一\n二", 4));
        assert_eq!(super::clip(text, 2, true), ("三\n四", 4));
        assert_eq!(super::clip("", 2, true), ("", 0));
        assert_eq!(
            super::exit_code("x\nCommand exited with code 127\n"),
            Some("127")
        );
        assert_eq!(super::exit_code("exited with code ?"), None);
    }
    #[test]
    fn summary_counts_only_successful_file_results() {
        use serde_json::json;
        let entries = [json!({"kind":"user"}),json!({"kind":"assistant","toolCalls":[{"name":"edit","id":"fail","args":{"path":"old"}},{"name":"write","id":"success","args":{"file_path":"new"}},{"name":"edit","id":"pending","args":{"path":"other"}}]}),json!({"kind":"tool_result","toolCallId":"fail","isError":true}),json!({"kind":"tool_result","toolCallId":"success","isError":false})].into_iter().enumerate().map(|(i,v)|(i.to_string(),v)).collect::<Vec<_>>();
        assert!(
            super::LayoutRows::new(&entries, false, &Default::default()).summaries[&0]
                .ends_with("1 ファイル編集")
        );
    }
    #[test]
    fn folding_keeps_mixed_replies_and_aborts_but_hides_their_work() {
        use serde_json::json;
        let entries = vec![
            ("u".into(), json!({"kind":"user"})),
            (
                "a".into(),
                json!({"kind":"assistant","text":"読みました","thinking":"考察","toolCalls":[{"id":"t"}]}),
            ),
            ("r".into(), json!({"kind":"tool_result","toolCallId":"t"})),
            (
                "end".into(),
                json!({"kind":"assistant","stopReason":"aborted","errorMessage":"This operation was aborted"}),
            ),
        ];
        assert!(!super::failed_answer(&entries[3].1));
        let mut opened = std::collections::HashSet::new();
        let folded = super::LayoutRows::new(&entries, false, &opened);
        assert_eq!(folded.indices, [0, 1, 3]);
        assert!(folded.folded_answers.contains(&1));
        assert_eq!(folded.pairs.by_call[&(1, 0)], 2);
        opened.insert("u".into());
        let expanded = super::LayoutRows::new(&entries, false, &opened);
        assert_eq!(expanded.indices, [0, 1, 2, 3]);
        assert!(expanded.folded_answers.is_empty());
    }
    #[test]
    fn pending_question_uses_parent_activity_and_late_results_stay_in_call_turn() {
        use serde_json::json;
        let entries = vec![
            ("u".into(), json!({"kind":"user"})),
            (
                "a".into(),
                json!({"kind":"assistant","toolCalls":[{"id":"x"}]}),
            ),
            ("next".into(), json!({"kind":"user"})),
            ("r".into(), json!({"kind":"tool_result","toolCallId":"x"})),
            (
                "thinking".into(),
                json!({"kind":"assistant","thinking":"plan"}),
            ),
        ];
        for active in [true, false] {
            let rows = super::Rows::snapshot(pimate_core::Snapshot {
                revision: 1,
                items: [
                    ("status", json!("waiting_input")),
                    ("agentActive", json!(active)),
                ]
                .into_iter()
                .map(|(id, v)| pimate_core::Item {
                    collection: "view".into(),
                    position: 0,
                    id: id.into(),
                    json: v.to_string(),
                })
                .collect(),
            });
            let layout = super::LayoutRows::new(&entries, rows.agent_active(), &Default::default());
            assert_eq!(layout.indices.contains(&4), active);
            assert!(!layout.indices.contains(&3));
            let opened =
                super::LayoutRows::new(&entries, rows.agent_active(), &["u".into()].into());
            assert_eq!(&opened.indices[..4], &[0, 1, 3, 2]);
        }
    }
    #[test]
    fn tool_subjects_and_turn_caption() {
        use serde_json::json;
        for (name, args, details, expected, stats) in [
            ("read", json!({"path":"a.rs"}), json!({}), "a.rs", None),
            (
                "read",
                json!({"file_path":"日本語"}),
                json!({}),
                "日本語",
                None,
            ),
            ("bash", json!({"command":"pwd\nls"}), json!({}), "pwd", None),
            ("bash", json!({"path":"x"}), json!({}), "", None),
            (
                "edit",
                json!({"path":"a"}),
                json!({"patch":"@@ -1 +1,2 @@\n-a\n+b\n+c"}),
                "a",
                Some((2, 1)),
            ),
            (
                "edit",
                json!({"path":"a"}),
                json!({"patch":"unknown"}),
                "a",
                None,
            ),
            ("write", json!({"path":"new"}), json!({}), "new", None),
            ("read", json!(null), json!(null), "", None),
            (
                "unknown",
                json!({"password":"secret","path":"secret"}),
                json!({}),
                "",
                None,
            ),
            ("write", json!({"path":42}), json!({}), "", None),
        ] {
            assert_eq!(
                super::tool_subject(name, &args, &details),
                (expected.to_owned(), stats)
            );
        }
        assert_eq!(
            super::work_summary(Some(2000), Some(20000), 4, 0, false),
            "18秒 作業 · ツール 4 回"
        );
        assert_eq!(
            super::work_summary(Some(0), Some(128_000), 4, 1, false),
            "2分08秒 作業 · ツール 4 回 · 1 ファイル編集"
        );
        assert_eq!(
            super::work_summary(Some(0), Some(52_000), 7, 0, true),
            "52秒 作業 · ツール 7 回 · 読み取りのみ"
        );
        assert_eq!(super::thought_label(true, None), "考えています…");
        assert_eq!(super::thought_label(false, Some(500)), "考えた");
        assert_eq!(super::thought_label(false, Some(4400)), "4秒 考えた");
        assert_eq!(
            [12_000, 128_000].map(super::clock),
            ["12s".to_owned(), "2m08s".into()]
        );
        assert_eq!(
            [64_000, 3_723_000].map(super::elapsed),
            ["1:04".to_owned(), "1:02:03".into()]
        );
    }
    #[test]
    fn meta_line_has_tokens_without_cost_and_a_time_only_for_old_answers() {
        use serde_json::json;
        let hour = 3_600_000;
        let answer = json!({"kind":"assistant","stopReason":"stop","timestamp":10 * hour,
            "model":{"id":"claude-opus-5-5"},
            "usage":{"input":200,"cacheRead":6000,"output":210,"cost":0.04}});
        assert_eq!(
            super::meta_line(&answer, 10 * hour + 60_000).as_deref(),
            Some("claude-opus-5-5 · 6.2k in · 210 out")
        );
        assert_eq!(
            super::meta_line(&answer, 13 * hour).as_deref(),
            Some("3時間前 · claude-opus-5-5 · 6.2k in · 210 out")
        );
        assert!(
            super::meta_line(&answer, 40 * hour)
                .unwrap()
                .starts_with("昨日 · ")
        );
        // 作業の途中の回答（ツールを呼んだだけ）には出さない。
        let mut working = answer.clone();
        working["stopReason"] = json!("toolUse");
        assert_eq!(super::meta_line(&working, 0), None);
        assert_eq!(
            [210., 6200., 12_000., 18_400., 31_000., 128_000., 1_200_000.].map(super::token_count),
            ["210", "6.2k", "12k", "18.4k", "31k", "128k", "1.2M"].map(str::to_owned)
        );
    }
    #[test]
    fn elapsed_time_starts_at_the_prompt_of_the_running_turn_or_is_unknown() {
        use serde_json::json;
        let rows = |since: Option<u64>, entries: serde_json::Value| {
            let mut items = vec![("view", "agentActive".to_owned(), json!(true))];
            if let Some(since) = since {
                items.push(("view", "runningSince".into(), json!(since)));
            }
            for (i, v) in entries.as_array().unwrap().iter().enumerate() {
                items.push(("entry", i.to_string(), v.clone()));
            }
            super::Rows::snapshot(pimate_core::Snapshot {
                revision: 1,
                items: items
                    .into_iter()
                    .enumerate()
                    .map(|(i, (c, id, v))| pimate_core::Item {
                        collection: c.into(),
                        id,
                        position: i as u64,
                        json: v.to_string(),
                    })
                    .collect(),
            })
        };
        let done = json!({"kind":"assistant","stopReason":"stop","timestamp":50});
        let ask = json!({"kind":"user","timestamp":100});
        let work = json!({"kind":"assistant","stopReason":"toolUse","timestamp":110});
        let steer = json!({"kind":"user","timestamp":300});
        // 途中から見始めた（runningSince は見始めた時刻）: 1件の発言ならその時刻を使う。複数件なら /tree と割り込みを区別できない。
        let seen_late = rows(Some(900), json!([done, ask, work, steer, work]));
        assert_eq!(super::running_since(&seen_late), None);
        assert_eq!(
            super::running_since(&rows(Some(900), json!([done, ask, work]))),
            Some(100)
        );
        // agent_start を見ていた: 早い方（開始そのもの）。
        let seen_start = rows(Some(98), json!([done, ask, work]));
        assert_eq!(super::running_since(&seen_start), Some(98));
        assert_eq!(super::running_since(&rows(None, json!([ask]))), Some(100));
        // 自分の発言から始まっていない・終わり方が分からない・時刻がないターンは出さない。
        assert_eq!(
            super::running_since(&rows(Some(900), json!([done, work]))),
            None
        );
        let old_rc = json!({"kind":"assistant","timestamp":110});
        assert_eq!(
            super::running_since(&rows(Some(900), json!([ask, old_rc, steer]))),
            None
        );
        assert_eq!(
            super::running_since(&rows(Some(900), json!([{"kind":"user"}]))),
            None
        );
        assert_eq!(super::running_since(&rows(Some(900), json!([]))), None);
        // 実行中でなければ出さない。
        let idle = super::Rows::snapshot(pimate_core::Snapshot {
            revision: 1,
            items: vec![],
        });
        assert_eq!(super::running_since(&idle), None);
    }
    #[gpui::test]
    fn stream_image_identity_survives_interruptions_but_not_the_next_answer(
        _cx: &mut gpui::TestAppContext,
    ) {
        let list = transcript();
        let mut c = super::Conversation::default();
        let mut entries = vec![];
        c.prepare(&entries, true, &list, false, entries.len() as u64, 0);
        let first = c.stream_generation;
        entries.push(("interrupt".into(), serde_json::json!({"kind":"user"})));
        c.prepare(&entries, true, &list, false, entries.len() as u64, 0);
        assert_eq!(c.stream_generation, first);
        entries.push(("done".into(), serde_json::json!({"kind":"assistant"})));
        c.prepare(&entries, true, &list, false, entries.len() as u64, 0);
        let second = c.stream_generation;
        assert_ne!(first, second);
        c.prepare(&entries, true, &list, false, entries.len() as u64, 0);
        assert_eq!(second, c.stream_generation);
        c.prepare(&entries, false, &list, false, entries.len() as u64, 0);
        c.prepare(&entries, true, &list, false, entries.len() as u64, 0);
        assert_ne!(second, c.stream_generation);
    }
    #[gpui::test]
    fn ten_thousand_history_rows_only_mount_near_the_viewport(cx: &mut gpui::TestAppContext) {
        use std::{cell::RefCell, rc::Rc};
        struct Probe(ListState, Rc<RefCell<Vec<usize>>>);
        impl Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let mounted = self.1.clone();
                list(self.0.clone(), move |i, _, _| {
                    mounted.borrow_mut().push(i);
                    div().h(px(40.)).into_any_element()
                })
                .size_full()
            }
        }
        let state = transcript();
        state.splice(0..0, 10_000);
        let mounted = Rc::new(RefCell::new(Vec::new()));
        let window = cx.add_empty_window();
        for ix in [10_000, 615] {
            state.scroll_to(ListOffset {
                item_ix: ix,
                offset_in_item: px(0.),
            });
            mounted.borrow_mut().clear();
            window.draw(point(px(0.), px(0.)), size(px(600.), px(480.)), |_, cx| {
                cx.new(|_| Probe(state.clone(), mounted.clone()))
            });
            let indices = mounted.borrow();
            assert!(!indices.is_empty());
            assert!(
                indices.len() < 40 && indices.iter().all(|i| i.abs_diff(ix) < 20),
                "unexpected layout: {indices:?}"
            );
        }
    }
    #[gpui::test]
    fn expanded_tool_survives_a_real_unmount(cx: &mut gpui::TestAppContext) {
        struct Tools {
            list: ListState,
            conversation: gpui::Entity<super::Conversation>,
        }
        impl Render for Tools {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let c = self.conversation.clone();
                list(self.list.clone(), move |i, w, cx| {
                    div()
                        .id(("row", i))
                        .debug_selector(|| format!("tool-{i}"))
                        .child(super::tool_row(
                            &c,
                            &super::Colors::new(false),
                            i.to_string(),
                            super::ToolLine {
                                name: "read",
                                truncated: false,
                                text: "complete output",
                                state: super::ToolState::Done,
                                subject: String::new(),
                                target: "",
                                stats: None,
                                patch: None,
                                duration: None,
                                rail: (false, false),
                            },
                            None,
                            w,
                            cx,
                        ))
                        .into_any_element()
                })
                .size_full()
            }
        }
        cx.update(gpui_component::init);
        let (view, w) = cx.add_window_view(|_, cx| Tools {
            list: ListState::new(300, gpui::ListAlignment::Top, px(0.)),
            conversation: cx.new(|_| Default::default()),
        });
        let bounds = w.debug_bounds("tool-0").unwrap();
        w.simulate_click(
            point(bounds.left() + px(50.), bounds.center().y),
            Default::default(),
        );
        // The production view observes the Conversation through use_keyed_state.
        view.update(w, |_, cx| cx.notify());
        w.run_until_parked();
        let expanded = w.debug_bounds("tool-0").unwrap().size.height;
        assert!(expanded > bounds.size.height);
        let list = view.read_with(w, |v, _| v.list.clone());
        list.scroll_to(ListOffset {
            item_ix: 200,
            offset_in_item: px(0.),
        });
        view.update(w, |_, cx| cx.notify());
        w.run_until_parked();
        assert_eq!(list.logical_scroll_top().item_ix, 200);
        assert!(list.bounds_for_item(0).is_none());
        list.scroll_to(ListOffset {
            item_ix: 0,
            offset_in_item: px(0.),
        });
        view.update(w, |_, cx| cx.notify());
        w.run_until_parked();
        assert_eq!(w.debug_bounds("tool-0").unwrap().size.height, expanded);
    }
}
