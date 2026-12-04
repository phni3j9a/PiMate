//! 右ペインの「サブエージェント」（mock の `Subagents`）。実行ごとの一覧と、選んだ子の詳細
//! （親からの依頼・作業記録・指示）を 1 つのペインに出す。状態と操作は状態 API（`state/agents.rs`）。
use super::chat_review::Inspector;
use super::*;
use state::{Child, Instruction, Page, WorkRecord};
use std::collections::HashSet;

fn state_label(s: &str) -> &str {
    match s {
        "running" => "実行中",
        "queued" => "待機中",
        "waiting" => "入力待ち",
        "complete" => "完了",
        "paused" => "一時停止",
        "failed" => "失敗",
        "stopping" => "停止中",
        "stopped" => "停止済み",
        _ => "状態不明",
    }
}
/// 子の状態の印。色だけでなく、必ず `state_label` の文字も添える。
fn state_pixel(s: &str) -> State {
    match s {
        "running" | "stopping" => State::Run,
        "waiting" => State::Wait,
        "failed" => State::Fail,
        "complete" => State::Done,
        "stopped" => State::Off,
        _ => State::Idle,
    }
}
fn instruction(c: &Value) -> Option<(&'static str, bool)> {
    let a = c["actions"].as_array()?;
    if a.iter().any(|x| x == "steer") {
        Some(("割り込む", true))
    } else if c["state"] != "running" && a.iter().any(|x| x == "resume") {
        Some(("指示して再開", false))
    } else {
        None
    }
}
type StopScope<'a> = (&'a str, Option<&'a str>, &'a str);
fn stop_key(scope: StopScope<'_>) -> SharedString {
    format!("stop:{scope:?}").into()
}
fn matches_scope(shown: StopScope<'_>, current: StopScope<'_>) -> bool {
    shown == current
}
/// 停止の操作の名前と、確認で見せる影響範囲。`title` は子の名前、`active` はその実行で動いている子の数。
fn stop_effect(action: &str, title: &str, active: usize) -> Option<(&'static str, String)> {
    Some(match action {
        "stop_child" => (
            "この子を停止",
            format!("「{title}」だけを停止します。ほかの子と親の Pi は動き続けます。"),
        ),
        "abort_parent" => (
            "親の Pi ごと停止",
            format!("この実行の子 {active} 件に加えて、親の Pi の作業中のターンも停止します。"),
        ),
        "interrupt" => (
            "実行全体を一時停止",
            format!("この実行の子 {active} 件がすべて一時停止します。あとで再開できます。"),
        ),
        "stop" => (
            "実行全体を停止",
            format!("この実行の子 {active} 件がすべて停止します。"),
        ),
        _ => return None,
    })
}
fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}
/// 経過時間（`4:12`、1 時間からは `1:04:12`）。
fn clock(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}
/// 子が動いた時間。動いている間は今まで、終わっていれば終わりまで。
fn elapsed(c: &Value, now: u64) -> Option<String> {
    let start = c["startedAt"].as_u64()?;
    let end = match c["endedAt"].as_u64() {
        Some(end) => end,
        None if matches!(
            c["state"].as_str(),
            Some("running" | "waiting" | "stopping")
        ) =>
        {
            now
        }
        None => return None,
    };
    Some(clock(end.saturating_sub(start)))
}
fn child_title(c: &Value) -> &str {
    c["title"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or(c["agent"].as_str())
        .or(c["id"].as_str())
        .unwrap_or("サブエージェント")
}
// Long requests often share a preamble; keep the end in view without fetching the transcript.
fn request_preview(text: &str) -> String {
    let mut chars = text.chars();
    let start: String = chars.by_ref().take(25).collect();
    if chars.by_ref().nth(15).is_none() {
        return text.to_owned();
    }
    let tail = text.char_indices().rev().nth(15).map_or(0, |(i, _)| i);
    format!("{start}…{}", &text[tail..])
}
fn active(c: &Value) -> bool {
    matches!(
        c["state"].as_str(),
        Some("running" | "queued" | "waiting" | "stopping")
    )
}
/// 実行の見出し（実行そのものには名前がないので、進め方で呼ぶ）。
fn run_title(r: &Value) -> String {
    match r["mode"].as_str() {
        Some("parallel") => "並列の実行".into(),
        Some("chain") => match (r["stage"]["index"].as_u64(), r["stage"]["count"].as_u64()) {
            (Some(i), Some(n)) if n > 0 => format!("順番に実行 {}/{n}", (i + 1).min(n)),
            _ => "順番に実行".into(),
        },
        Some("workflow") => "ワークフロー".into(),
        Some("single") => "単独の実行".into(),
        _ => "実行".into(),
    }
}
/// ツールの引数を 1 行にする（パス・コマンド・検索語）。
fn tool_arg(args: &Value) -> String {
    let s = |k: &str| args[k].as_str().filter(|s| !s.is_empty());
    let text = if let Some(command) = s("command") {
        command.to_owned()
    } else if let Some(pattern) = s("pattern") {
        match s("path") {
            Some(path) => format!("{pattern} {path}"),
            None => pattern.to_owned(),
        }
    } else if let Some(v) = s("path").or(s("file_path")).or(s("query")).or(s("url")) {
        v.to_owned()
    } else if args.as_object().is_none_or(|o| o.is_empty()) {
        String::new()
    } else {
        args.to_string()
    };
    let line = text.lines().next().unwrap_or_default();
    match line.char_indices().nth(120) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line.to_owned(),
    }
}
/// ツールの結果の要約（読んだ行数・見つかった件数）。
fn tool_fact(name: &str, text: &str, failed: bool) -> Option<SharedString> {
    if failed {
        return Some("失敗".into());
    }
    let lines = text.lines().filter(|l| !l.trim().is_empty()).count();
    match name {
        "read" => Some(format!("{} 行", text.lines().count()).into()),
        "ls" | "grep" | "find" | "glob" => Some(format!("{lines} 件").into()),
        _ => None,
    }
}
/// 出力は先頭だけを出す（子の記録は読むためのもので、全文は親の会話や PC で見られる）。
fn clip(text: &str) -> SharedString {
    const LINES: usize = 24;
    let mut out: String = text
        .lines()
        .take(LINES)
        .map(|l| match l.char_indices().nth(240) {
            Some((end, _)) => &l[..end],
            None => l,
        })
        .collect::<Vec<_>>()
        .join("\n");
    if text.lines().count() > LINES {
        out.push_str("\n…（以下省略）");
    }
    out.into()
}
struct Tool {
    id: SharedString,
    name: SharedString,
    arg: SharedString,
    /// 結果: `None`＝まだ、`Some(true)`＝失敗。
    failed: Option<bool>,
    fact: Option<SharedString>,
    output: SharedString,
}
/// 作業記録の 1 かたまり。
enum Entry {
    Thinking {
        id: SharedString,
        text: SharedString,
    },
    Text {
        id: String,
        text: String,
    },
    /// 続けて呼んだツール（レールで 1 つの作業としてつなぐ）。
    Tools(Vec<Tool>),
    /// 子への指示（割り込みなど）。
    User(SharedString),
    Other(SharedString),
}
fn entries(items: &[Value]) -> Vec<Entry> {
    fn push_tools(out: &mut Vec<Entry>, tools: Vec<Tool>) {
        match out.last_mut() {
            Some(Entry::Tools(last)) => last.extend(tools),
            _ => out.push(Entry::Tools(tools)),
        }
    }
    let mut out: Vec<Entry> = Vec::new();
    for v in items {
        let id = v["entryId"].as_str().unwrap_or_default();
        let text = v["text"].as_str().unwrap_or_default();
        match v["kind"].as_str() {
            Some("user") if !text.trim().is_empty() => {
                out.push(Entry::User(text.trim().to_owned().into()))
            }
            Some("assistant") => {
                if let Some(thinking) = v["thinking"].as_str().filter(|s| !s.trim().is_empty()) {
                    out.push(Entry::Thinking {
                        id: format!("think:{id}").into(),
                        text: thinking.trim().to_owned().into(),
                    });
                }
                if !text.trim().is_empty() {
                    out.push(Entry::Text {
                        id: format!("text:{id}"),
                        text: text.to_owned(),
                    });
                }
                let calls: Vec<_> = v["toolCalls"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|c| Tool {
                        id: c["id"].as_str().unwrap_or_default().to_owned().into(),
                        name: c["name"].as_str().unwrap_or("tool").to_owned().into(),
                        arg: tool_arg(&c["args"]).into(),
                        failed: None,
                        fact: None,
                        output: "".into(),
                    })
                    .collect();
                if !calls.is_empty() {
                    push_tools(&mut out, calls);
                }
            }
            Some("tool_result") => {
                let failed = v["isError"] == true;
                let name = v["toolName"].as_str().unwrap_or("tool");
                // 新しい方から、まだ結果のない同じ ID の呼び出しを探す。
                let call = out
                    .iter_mut()
                    .rev()
                    .filter_map(|e| match e {
                        Entry::Tools(tools) => Some(tools),
                        _ => None,
                    })
                    .flat_map(|tools| tools.iter_mut().rev())
                    .find(|t| t.failed.is_none() && v["toolCallId"] == t.id.as_ref());
                if let Some(tool) = call {
                    tool.failed = Some(failed);
                    tool.fact = tool_fact(&tool.name, text, failed);
                    tool.output = clip(text);
                } else {
                    // 呼び出しが記録にない結果は、ツール名だけの行にする。
                    let tool = Tool {
                        id: format!("result:{id}").into(),
                        name: name.to_owned().into(),
                        arg: "".into(),
                        failed: Some(failed),
                        fact: tool_fact(name, text, failed),
                        output: clip(text),
                    };
                    push_tools(&mut out, vec![tool]);
                }
            }
            _ => {
                let text = v["label"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .unwrap_or(text);
                if !text.trim().is_empty() {
                    out.push(Entry::Other(text.trim().to_owned().into()));
                }
            }
        }
    }
    out
}
struct Transcript {
    task: Option<SharedString>,
    entries: Vec<Entry>,
    truncated: bool,
    more: bool,
}
impl From<&WorkRecord> for Transcript {
    fn from(r: &WorkRecord) -> Self {
        Self {
            task: r.task.clone().map(Into::into),
            entries: entries(&r.items),
            truncated: r.truncated,
            more: r.more,
        }
    }
}
/// 1 度に描く作業記録の数（古いものは「前の記録を表示」で足す）。
const PAGE: usize = 120;
#[derive(Default)]
struct Record {
    reader: Option<WorkRecord>,
    shown: Option<Transcript>,
    task: Option<Task<()>>,
    error: Option<Error>,
    busy: bool,
    again: bool,
    observed: Value,
    next_run: Option<String>,
    docs: markdown::Messages,
    /// 開いているツールの出力と思考。
    open: HashSet<SharedString>,
    scroll: ScrollHandle,
    /// `PAGE` より多く見せる数。
    extra: usize,
}
impl Record {
    fn load(&mut self, pg: Page, child: Child, cx: &mut Context<Self>) {
        if self.task.is_some() {
            self.again = true;
            return;
        }
        let old = self.reader.take();
        self.error = None;
        self.task = Some(cx.spawn(async move |this, cx| {
            let r = async {
                let mut record = match old {
                    Some(r) => r,
                    None => pg.work_record(child.clone())?,
                };
                let r = record.load().await;
                Ok((record, r))
            }
            .await;
            let _ = this.update(cx, |s, cx| {
                s.task = None;
                match r {
                    Ok((record, r)) => {
                        // Pages fetched before a failing page are valid; show them with the error.
                        s.shown = Some(Transcript::from(&record));
                        s.reader = Some(record);
                        s.error = r.err()
                    }
                    Err(e) => s.error = Some(e),
                }
                if std::mem::take(&mut s.again) {
                    s.load(pg, child, cx)
                }
                cx.notify()
            });
        }));
        cx.notify()
    }
}
/// 入力欄の上の 1 行（mock の `agentsSlip`）。右ペインに出しているかは描くときに読む。
#[derive(IntoElement)]
struct RunsSlip {
    ins: Entity<Inspector>,
    state: State,
    summary: SharedString,
}
impl RenderOnce for RunsSlip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Colors::of(cx);
        let shown = self.ins.read(cx).tab == Some(Tab::Agents);
        div()
            .w_full()
            .min_h(px(32.))
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(9.))
            .pr(px(5.))
            .rounded(px(theme::R_ROW))
            .bg(p.raised)
            .border_1()
            .border_color(p.line)
            .hover(|s| s.bg(p.hover_panel))
            .f12()
            .text_color(p.ink2)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .w5()
                    .text_color(p.ink)
                    .child(p.pixel(self.state))
                    .child("サブエージェント"),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(p.ink3)
                    .child(self.summary),
            )
            .child(if shown {
                div()
                    .flex_none()
                    .pr(px(6.))
                    .text_color(p.ink3)
                    .child("右に表示中")
            } else {
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(5.))
                    .pr(px(1.))
                    .w5()
                    .text_color(p.accent_ink)
                    .child("開く")
                    .child(icon("chevRight", 12., p.accent_ink))
            })
    }
}
fn child_in<'a>(run: &'a Value, id: &str) -> Option<&'a Value> {
    run["children"].as_array()?.iter().find(|c| c["id"] == id)
}
impl Inspector {
    fn pick_child(&mut self, child: Child) {
        if self.run.is_some() {
            self.run = Some(child.run.clone());
        }
        self.child = Some(child);
    }
}
impl Desktop {
    /// 入力欄の上に出す、サブエージェントの 1 行。押すと右ペインに開く。
    pub(super) fn agent_summary(&self, rows: &Rows, ins: &Entity<Inspector>) -> Option<Div> {
        let counts = rows.subagent_counts();
        if counts.is_empty() {
            return None;
        }
        let count = |s: &str| counts.get(s).copied().unwrap_or(0);
        // 動いているものを先に、終わったものを後に（mock:「2 実行中 · 1 完了」）。
        let summary = [
            "running", "queued", "waiting", "paused", "failed", "stopped", "complete",
        ]
        .into_iter()
        .filter(|s| count(s) > 0)
        .map(|s| format!("{} {}", count(s), state_label(s)))
        .collect::<Vec<_>>()
        .join(" · ");
        let state = if count("waiting") > 0 {
            State::Wait
        } else if count("running") > 0 || count("queued") > 0 {
            State::Run
        } else if count("failed") > 0 {
            State::Fail
        } else {
            State::Done
        };
        let open = ins.clone();
        // 会話と同じ列（760px）にそろえる。
        Some(ui::column(
            div().px(px(16.)).pb(px(6.)).child(
                Button::new("subagents")
                    .bare()
                    .w_full()
                    .rounded(px(theme::R_ROW))
                    .debug_selector(|| "subagents-slip".into())
                    .child(RunsSlip {
                        ins: ins.clone(),
                        state,
                        summary: summary.into(),
                    })
                    .on_click(move |_, _, cx| {
                        open.update(cx, |s, cx| {
                            s.tab = Some(Tab::Agents);
                            s.run = None;
                            s.child = None;
                            cx.notify()
                        })
                    }),
            ),
        ))
    }
    /// 停止（一時停止）のボタンに、対象の確認つきの動きを付ける。確認には影響範囲を出し、
    /// 押した時点から対象が変わっていたら何もしない。
    fn stop_control(
        button: Button,
        pg: &Page,
        id: &str,
        child: Option<&str>,
        action: &str,
        (label, warning): (&'static str, String),
        cx: &mut Context<Self>,
    ) -> Button {
        let pg = pg.clone();
        let id = id.to_owned();
        let child = child.map(str::to_owned);
        let action = action.to_owned();
        button.on_click(cx.listener(move |this, _, w, cx| {
            if !pg.visible(this) {
                return;
            }
            match pg.stop(&id, child.as_deref()) {
                Ok(stop) if matches_scope((&id, child.as_deref(), &action), stop.scope()) => {
                    let pg = pg.clone();
                    this.confirm_action(
                        format!("{label}しますか？"),
                        warning.clone(),
                        (label, "stop"),
                        w,
                        cx,
                        move |app, _, cx| {
                            if !pg.visible(app) {
                                return;
                            }
                            cx.spawn(async move |app, cx| {
                                let r = stop.confirm().await;
                                let _ = app.update(cx, |app, cx| {
                                    if pg.visible(app) {
                                        app.finish_send_notice(r.map(|_| String::new()));
                                        cx.notify()
                                    }
                                });
                            })
                            .detach();
                        },
                    );
                }
                _ => {
                    this.notice = "停止の対象が変わりました。現在の状態を確認してください。".into();
                    cx.notify()
                }
            }
        }))
    }
    pub(super) fn agent_panel(
        &self,
        key: &EditorKey,
        page: &Page,
        ins: &Entity<Inspector>,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let rows = &self.machines[&key.host].rows;
        let (selected, filter, older) = ins.update(cx, |s, _| {
            // 完了して一覧から畳まれただけなら保持し、reset で消えた対象のみ選び直す。
            if let Some(unit) = &s.child {
                let run = rows.get("run", &unit.run);
                if child_in(run, &unit.child).is_none() {
                    if run.is_null() && s.run.as_ref() == Some(&unit.run) {
                        s.run = None;
                    }
                    s.child = None;
                }
            }
            (s.child.clone(), s.run.clone(), s.older_runs)
        });
        let runs: Vec<&(String, Value)> = rows
            .group("run")
            .iter()
            .filter(|(id, _)| filter.as_ref().is_none_or(|f| f == id))
            .collect();
        let root = div().size_full().flex().flex_col();
        if runs.is_empty() {
            return root.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .px(px(24.))
                    .f12()
                    .text_color(p.ink3)
                    .child("サブエージェントの実行はありません"),
            );
        }
        let now = now_ms();
        // 動いている・再開できる実行を上に、終わったものは「以前の実行」に畳む。会話から 1 つの実行を
        // 開いたとき（filter）は、その実行だけを出す。
        let (current, past): (Vec<_>, Vec<_>) = runs
            .into_iter()
            .partition(|(_, r)| r["open"] == true || filter.is_some());
        let show_past = older || current.is_empty();
        // 選んだ子。なければ、いちばん上の実行の最初の子を出す。
        let unit = selected.or_else(|| {
            let child = current.iter().chain(&past).find_map(|(id, r)| {
                Some(Child {
                    run: id.clone(),
                    child: r["children"][0]["id"].as_str()?.to_owned(),
                })
            })?;
            ins.update(cx, |s, _| s.pick_child(child.clone()));
            Some(child)
        });
        let mut list = div().flex().flex_col().pt(px(6.)).px(px(6.)).pb(px(8.));
        let groups = current
            .iter()
            .map(|r| (r, true))
            .chain(past.iter().filter(|_| show_past).map(|r| (r, false)));
        let mut past_shown = false;
        for ((id, r), open) in groups {
            if !open && !std::mem::replace(&mut past_shown, true) && !current.is_empty() {
                list = list.child(self.older_toggle(ins, past.len(), true, p));
            }
            let children: Vec<&Value> = r["children"].as_array().into_iter().flatten().collect();
            let mut head = div()
                .h(px(30.))
                .flex_none()
                .flex()
                .items_center()
                .gap(px(8.))
                .pl(px(10.))
                .pr(px(6.))
                .label(p)
                .child(div().flex_none().child(run_title(r)))
                .children(
                    r["backend"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .map(|backend| p.tag(backend.to_owned())),
                )
                .child(div().flex_1().min_w_0().truncate().w4().child(
                    if r["background"] == true {
                        "バックグラウンド"
                    } else {
                        "親のターンの中"
                    },
                ));
            if r["active"] == true
                && let Some(action) = r["stopAction"].as_str()
                && let Some(effect) =
                    stop_effect(action, "", children.iter().filter(|c| active(c)).count())
            {
                head = head.child(Self::stop_control(
                    Button::new(stop_key((id.as_str(), None, action)))
                        .link()
                        .danger()
                        .h(px(24.))
                        .px(px(6.))
                        .label(match action {
                            "interrupt" => "すべて一時停止…",
                            "abort_parent" => "親ごと停止…",
                            _ => "すべて停止…",
                        }),
                    page,
                    id,
                    None,
                    action,
                    effect,
                    cx,
                ));
            }
            list = list.child(head);
            for c in children {
                let Some(child) = c["id"].as_str() else {
                    continue;
                };
                let this = Child {
                    run: id.clone(),
                    child: child.into(),
                };
                let state = c["state"].as_str().unwrap_or("");
                let sub = match state {
                    "running" => match c["activity"]["tool"].as_str() {
                        Some(tool) => div().mono().child(format!(
                            "{tool} {}",
                            c["activity"]["args"].as_str().unwrap_or_default()
                        )),
                        None => div().child("作業中"),
                    },
                    "waiting" => div().text_color(p.wait_ink).child(
                        match c["question"].as_str().filter(|s| !s.is_empty()) {
                            Some(q) => format!("質問 · {q}"),
                            None => "入力待ち".into(),
                        },
                    ),
                    "failed" => div().text_color(p.fail_ink).child(
                        match c["error"].as_str().filter(|s| !s.is_empty()) {
                            Some(e) => format!("失敗 · {e}"),
                            None => "失敗".into(),
                        },
                    ),
                    s => div().child(state_label(s).to_owned()),
                };
                let pick = ins.clone();
                let target = this.clone();
                list = list.child(
                    Button::new(SharedString::from(format!("unit:{id}:{child}")))
                        .row()
                        .tooltip(child_title(c).to_owned())
                        .selected(unit.as_ref() == Some(&this))
                        .items_start()
                        .gap(px(9.))
                        .py(px(7.))
                        .px(px(10.))
                        .child(
                            div()
                                .mt(px(2.))
                                .flex_none()
                                .child(p.pixel(state_pixel(state))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .w_full()
                                        .whitespace_normal()
                                        .line_clamp(2)
                                        .text_ellipsis()
                                        .w5()
                                        .text_color(p.ink)
                                        .child(request_preview(child_title(c))),
                                )
                                .child(
                                    div()
                                        .mt(px(2.))
                                        .flex()
                                        .items_center()
                                        .gap(px(6.))
                                        .f12()
                                        .text_color(p.ink3)
                                        .children(
                                            c["agent"]
                                                .as_str()
                                                .filter(|a| !a.is_empty() && *a != child_title(c))
                                                .map(|a| {
                                                    p.tag(
                                                        a.rsplit('.')
                                                            .next()
                                                            .unwrap_or(a)
                                                            .to_owned(),
                                                    )
                                                }),
                                        )
                                        .child(sub.min_w_0().flex_1().truncate())
                                        .children(
                                            elapsed(c, now)
                                                .map(|t| div().flex_none().mono().f11().child(t)),
                                        ),
                                ),
                        )
                        .on_click(move |_, _, cx| {
                            pick.update(cx, |s, cx| {
                                s.pick_child(target.clone());
                                cx.notify()
                            })
                        }),
                );
            }
        }
        if !show_past && !past.is_empty() {
            list = list.child(self.older_toggle(ins, past.len(), false, p));
        }
        if filter.is_some() {
            let all = ins.clone();
            list = list.child(
                div().h(px(30.)).flex().items_center().pl(px(10.)).child(
                    Button::new("all-runs")
                        .link()
                        .label("すべての実行を表示")
                        .on_click(move |_, _, cx| {
                            all.update(cx, |s, cx| {
                                s.run = None;
                                cx.notify()
                            })
                        }),
                ),
            );
        }
        let scroll = w
            .use_keyed_state("agent-runs-scroll", cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        root.child(
            // 一覧は中身の高さまで。長いときはペインの半分までにして、中でスクロールする。
            div()
                .relative()
                .flex()
                .flex_col()
                .flex_shrink()
                .min_h(px(80.))
                .max_h(relative(0.5))
                .child(
                    div()
                        .id("agent-runs")
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&scroll)
                        .child(list),
                )
                .vertical_scrollbar(&scroll),
        )
        .child(div().h(px(1.)).flex_none().bg(p.line))
        .children(unit.map(|unit| self.agent_detail(key, page, ins, &unit, now, p, w, cx)))
    }
    /// 「以前の実行」の開閉。
    fn older_toggle(
        &self,
        ins: &Entity<Inspector>,
        count: usize,
        open: bool,
        p: &Colors,
    ) -> Button {
        let ins = ins.clone();
        Button::new("older-runs")
            .row()
            .h(px(30.))
            .mt(px(2.))
            .rounded(px(theme::R_CONTROL))
            .gap(px(8.))
            .pl(px(10.))
            .pr(px(6.))
            .child(icon(
                if open { "chevDown" } else { "chevRight" },
                12.,
                p.ink3,
            ))
            .child(div().flex_none().label(p).child("以前の実行"))
            .child(p.count(count, false).h(px(16.)).min_w(px(16.)))
            .on_click(move |_, _, cx| {
                ins.update(cx, |s, cx| {
                    s.older_runs = !open;
                    cx.notify()
                })
            })
    }
    /// 選んだ子の詳細: 見出し（名前・役割・状態・停止）、親からの依頼と作業記録、指示の入力欄。
    #[allow(clippy::too_many_arguments)]
    fn agent_detail(
        &self,
        key: &EditorKey,
        page: &Page,
        ins: &Entity<Inspector>,
        unit: &Child,
        now: u64,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let rows = &self.machines[&key.host].rows;
        let run = rows.get("run", &unit.run);
        let root = div().flex().flex_col().flex_1().min_h_0();
        let caption = |text: &'static str| {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .px(px(24.))
                .f12()
                .text_color(p.ink3)
                .child(text)
        };
        let Some(c) = child_in(run, &unit.child) else {
            return root.child(caption("この子は一覧にありません"));
        };
        let state = c["state"].as_str().unwrap_or("");
        let agent = c["agent"].as_str().unwrap_or("");
        let title = child_title(c);
        let rec = w.use_keyed_state(
            SharedString::from(format!("record:{:?}:{:?}", unit.run, unit.child)),
            cx,
            |_, _| Record::default(),
        );
        if c["hasTranscript"] == true && rec.read(cx).observed != *c {
            rec.update(cx, |r, cx| {
                r.observed = c.clone();
                r.load(page.clone(), unit.clone(), cx)
            })
        }
        let resuming = rec.read(cx).next_run.clone();
        if let Some(next) = &resuming
            && let Some(dest) = self.state.instructions.resumed(page, unit, next).cloned()
        {
            rec.update(cx, |r, _| r.next_run = None);
            ins.update(cx, |s, cx| {
                s.pick_child(dest);
                cx.notify()
            });
        }

        // ── 見出し ──
        let role = [
            agent.rsplit('.').next().unwrap_or(agent),
            c["model"].as_str().unwrap_or_default(),
        ]
        .into_iter()
        .filter(|s| !s.is_empty() && *s != title)
        .collect::<Vec<_>>()
        .join(" · ");
        let mut head = div()
            .min_h(px(46.))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(14.))
            .pr(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .py(px(4.))
                    .child(
                        div()
                            .w_full()
                            .whitespace_normal()
                            .line_clamp(2)
                            .text_ellipsis()
                            .f(14., 22.)
                            .w6()
                            .child(request_preview(title)),
                    )
                    .when(!role.is_empty(), |d| {
                        d.child(div().f11().text_color(p.ink3).truncate().child(role))
                    }),
            )
            .child(
                p.chip(
                    state_pixel(state),
                    if state == "running" {
                        "作業中"
                    } else {
                        state_label(state)
                    }
                    .to_owned(),
                    elapsed(c, now).map(Into::into),
                ),
            );
        if run["active"] == true && matches!(state, "waiting" | "running" | "queued") {
            let action = if c["actions"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|v| v == "stop_child")
            {
                Some("stop_child")
            } else {
                run["stopAction"].as_str()
            };
            let siblings = run["children"]
                .as_array()
                .map_or(0, |a| a.iter().filter(|c| active(c)).count());
            if let Some(action) = action
                && let Some(effect) = stop_effect(action, title, siblings)
            {
                // 停止はコーラル。一時停止（実行全体）しかできないときは、一時停止の印にする。
                let (name, color) = if action == "interrupt" {
                    ("pause", p.ink3)
                } else {
                    ("stop", p.fail_ink)
                };
                head = head.child(Self::stop_control(
                    Button::new(stop_key((&unit.run, Some(&unit.child), action)))
                        .ghost()
                        .w(px(28.))
                        .px_0()
                        .justify_center()
                        .when(self.dialog_focus.borrow().is_none(), |b| {
                            b.tooltip(format!("{}…", effect.0))
                        })
                        .child(icon(name, 15., color)),
                    page,
                    &unit.run,
                    Some(&unit.child),
                    action,
                    effect,
                    cx,
                ));
            }
        }

        // ── 親からの依頼と作業記録 ──
        let sent = self.state.instructions.for_child(page, unit);
        let scroll = rec.read(cx).scroll.clone();
        // いちばん下を見ている間は、記録が増えても下に付いていく。
        if -scroll.offset().y >= scroll.max_offset().height - px(8.) {
            scroll.scroll_to_bottom();
        }
        let running = state == "running";
        // 実行中のツールの経過（`8s`、1 分からは `1:05`）。
        let working: Option<SharedString> = c["activity"]["startedAt"].as_u64().map(|start| {
            let ms = now.saturating_sub(start);
            if ms < 60_000 {
                format!("{}s", ms / 1000).into()
            } else {
                clock(ms).into()
            }
        });
        let has_record = c["hasTranscript"] == true;
        let log = rec.update(cx, |r, cx| {
            r.docs.begin_frame();
            let mut col = div().flex().flex_col().px(px(14.)).pt(px(4.)).pb(px(12.));
            let Record {
                shown,
                docs,
                open,
                extra,
                task: loading,
                error,
                ..
            } = r;
            let note = |text: SharedString| div().mt(px(8.)).f12().text_color(p.ink3).child(text);
            if let Some(record) = shown {
                col = col.child(
                    p.card()
                        .pt(px(9.))
                        .px(px(11.))
                        .pb(px(10.))
                        .child(div().label(p).child("親の Pi からの依頼"))
                        .child(match &record.task {
                            Some(task) => div()
                                .mt(px(4.))
                                .prose()
                                .f(13., 21.)
                                .text_color(p.ink)
                                .child(docs.view("task".into(), task, false, None, w, cx)),
                            None => div()
                                .mt(px(4.))
                                .f12()
                                .text_color(p.ink3)
                                .child("依頼文は未取得です"),
                        }),
                );
                let total = record.entries.len();
                let from = total.saturating_sub(PAGE + *extra);
                if from > 0 {
                    let more = cx.entity();
                    col = col.child(
                        div().mt(px(8.)).child(
                            Button::new("older-entries")
                                .link()
                                .muted()
                                .label(format!("前の記録を表示（残り {from} 件）"))
                                .on_click(move |_, _, cx| {
                                    more.update(cx, |r, cx| {
                                        r.extra += PAGE;
                                        cx.notify()
                                    })
                                }),
                        ),
                    );
                }
                // 自分が送った指示は、記録に同じ文があればその場所に名前を付け、なければ末尾に足す。
                let mine = |text: &str| sent.iter().find(|s| s.text == text);
                let last = total.saturating_sub(1);
                for (i, entry) in record.entries.iter().enumerate().skip(from) {
                    col = col.child(match entry {
                        Entry::Thinking { id, text } => {
                            thinking(p, id, text, open.contains(id), cx.entity())
                        }
                        Entry::Text { id, text } => div()
                            .mt(px(8.))
                            .prose()
                            .f(13., 21.)
                            .text_color(p.ink)
                            .child(docs.view(id.clone(), text, false, None, w, cx)),
                        Entry::Tools(list) => tools(
                            p,
                            list,
                            open,
                            (running && i == last).then_some(working.clone()),
                            cx.entity(),
                        ),
                        Entry::User(text) => bubble(
                            p,
                            text,
                            match mine(text).map(|s| &s.action) {
                                Some(Instruction::Steer) => "あなた · 割り込み",
                                Some(Instruction::Resume) => "あなた · 再開の指示",
                                Some(Instruction::FollowUp) => "あなた · 追加の指示",
                                None => "指示",
                            },
                        ),
                        Entry::Other(text) => note(text.clone()),
                    });
                }
                let recorded: HashSet<&str> = record
                    .entries
                    .iter()
                    .filter_map(|e| match e {
                        Entry::User(text) => Some(text.as_ref()),
                        _ => None,
                    })
                    .collect();
                for s in sent.iter().filter(|s| !recorded.contains(s.text.as_str())) {
                    col = col.child(bubble(
                        p,
                        &s.text.clone().into(),
                        match s.action {
                            Instruction::Steer => "あなた · 割り込み",
                            Instruction::Resume => "あなた · 再開の指示",
                            Instruction::FollowUp => "あなた · 追加の指示",
                        },
                    ));
                }
                if record.truncated {
                    col = col.child(note("記録の一部を省略しています".into()));
                }
            } else if loading.is_some() {
                col = col.child(note("作業記録を読み込み中…".into()));
            } else if error.is_none() {
                col = col.child(note("作業記録は提供されていません".into()));
            }
            if let Some(e) = error {
                col = col.child(
                    div()
                        .mt(px(8.))
                        .f12()
                        .text_color(p.fail_ink)
                        .child(format!("読み込めません: {e}")),
                );
            }
            if resuming.is_some() {
                col = col.child(note("再開先の作業記録を待っています…".into()));
            }
            // 状態が動かなくても、PC で後から追記された末尾を同じ cursor から読み直せる。
            let more = shown.as_ref().is_some_and(|r| r.more);
            if has_record {
                let (reload, pg, unit) = (cx.entity(), page.clone(), unit.clone());
                col = col.child(
                    div().mt(px(8.)).flex().child(
                        Button::new("refresh-log")
                            .link()
                            .muted()
                            .lead("refresh")
                            .label(if more {
                                "続きの記録を読む"
                            } else if error.is_some() {
                                "もう一度読む"
                            } else {
                                "記録を更新"
                            })
                            .disabled(loading.is_some())
                            .on_click(move |_, _, cx| {
                                reload.update(cx, |r, cx| r.load(pg.clone(), unit.clone(), cx))
                            }),
                    ),
                );
            }
            col
        });
        let body = div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .id("agent-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .child(log),
            )
            .vertical_scrollbar(&scroll);

        // ── 質問・失敗の知らせと、指示の入力欄 ──
        let mut foot = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.))
            .px(px(10.))
            .pb(px(10.));
        let slip = |bg: Hsla, line: Hsla, ink: Hsla| {
            div()
                .min_h(px(32.))
                .flex()
                .items_center()
                .gap(px(8.))
                .py(px(5.))
                .pl(px(9.))
                .pr(px(5.))
                .rounded(px(theme::R_ROW))
                .bg(bg)
                .border_1()
                .border_color(line)
                .f12()
                .text_color(ink)
        };
        if state == "waiting" {
            let question = c["question"].as_str().unwrap_or("").to_owned();
            let prefix = format!("{title}（{agent}）の質問への回答: ");
            let key = key.clone();
            let pg = page.clone();
            let inspector = ins.clone();
            foot = foot.child(
                slip(p.wait_soft, p.wait_line, p.wait_ink)
                    .child(div().flex_1().min_w_0().child(if question.is_empty() {
                        "親の Pi への問い合わせを待っています".to_owned()
                    } else {
                        format!("質問 · {question}")
                    }))
                    .child(
                        Button::new("answer-child")
                            .small()
                            .debug_selector(|| "answer-child".into())
                            .label(if question.is_empty() {
                                "チャットで確認"
                            } else {
                                "チャットで回答"
                            })
                            .on_click(cx.listener(move |app, _, w, cx| {
                                let draft =
                                    app.drafts.get(&key).map(String::as_str).unwrap_or_default();
                                if !pg.visible(app)
                                    || app.composing
                                    || app.sending
                                    || (app.input.is_some()
                                        && !app.live_matches(&key, draft, w, cx))
                                {
                                    app.notice =
                                        "現在の入力を確定してからもう一度操作してください".into();
                                } else {
                                    app.drafts
                                        .entry(key.clone())
                                        .or_default()
                                        .insert_str(0, &prefix);
                                    app.input = None;
                                    app.bind_editor(w, cx);
                                    inspector.update(cx, |i, cx| {
                                        *i = Inspector::default();
                                        cx.notify()
                                    });
                                    if let Some((_, input, _)) = &app.input {
                                        input.update(cx, |i, cx| {
                                            use gpui_component::RopeExt;
                                            let end = i.text().offset_to_position(i.text().len());
                                            i.set_cursor_position(end, w, cx);
                                        });
                                    }
                                }
                                cx.notify();
                            })),
                    ),
            );
        }
        if let Some(error) = c["error"].as_str().filter(|s| !s.is_empty()) {
            foot = foot.child(
                slip(p.fail_soft, p.fail_line, p.fail_ink)
                    .child(div().flex_1().min_w_0().child(format!("失敗 · {error}"))),
            );
        }
        let input = w.use_keyed_state(
            SharedString::from(format!("agent-input:{}:{}", unit.run, unit.child)),
            cx,
            |w, cx| InputState::new(w, cx).placeholder("このサブエージェントに指示…"),
        );
        if let Some((label, steer)) = instruction(c) {
            let disable = rec.read(cx).busy || resuming.is_some();
            let empty = input.read(cx).value().trim().is_empty();
            let focused = input.focus_handle(cx).is_focused(w);
            let send = {
                let (pg, unit, rec, input) =
                    (page.clone(), unit.clone(), rec.clone(), input.clone());
                std::rc::Rc::new(
                    move |this: &mut Desktop, w: &mut Window, cx: &mut Context<Desktop>| {
                        this.instruct_child(&pg, &unit, &rec, &input, steer, w, cx)
                    },
                )
            };
            let (enter, click) = (send.clone(), send);
            foot = foot.child(
                div()
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .pl(px(12.))
                    .pr(px(6.))
                    .rounded(px(theme::R_CARD))
                    .bg(if disable { p.raised } else { p.panel })
                    .shadow(if focused && !disable {
                        // 入力中: アクセントの縁の外に淡い枠（css の composer-focus）。
                        let mut ring = p.shadow_field_focus();
                        ring.push(theme::edge(1., p.accent));
                        ring
                    } else {
                        p.shadow_card()
                    })
                    .child(
                        context::editor(div().flex_1().min_w_0(), input.clone(), disable)
                            .capture_action(cx.listener(move |this, e: &Enter, w, cx| {
                                if e.secondary == this.ctrl_enter {
                                    enter(this, w, cx);
                                    cx.stop_propagation();
                                }
                            }))
                            .child(
                                Input::new(&input)
                                    .appearance(false)
                                    .disabled(disable)
                                    .px_0()
                                    .f13(),
                            ),
                    )
                    .child(
                        Button::new("instruct-child")
                            .primary()
                            .small()
                            .rounded(px(7.))
                            .pl(px(10.))
                            .pr(px(8.))
                            .tab_stop(false)
                            .disabled(disable || empty)
                            .label(label)
                            .child(icon(
                                "arrowUp",
                                14.,
                                if disable || empty {
                                    p.ink4
                                } else {
                                    p.on_accent
                                },
                            ))
                            .on_click(cx.listener(move |this, _, w, cx| click(this, w, cx))),
                    ),
            );
        } else {
            foot = foot.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(4.))
                    .f12()
                    .text_color(p.ink3)
                    .child("この子の作業記録は閲覧のみです")
                    .when(!input.read(cx).value().is_empty(), |d| {
                        d.child(
                            Button::new("copy-child-draft")
                                .link()
                                .label("未送信の指示をコピー")
                                .on_click(move |_, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        input.read(cx).value().to_string(),
                                    ));
                                }),
                        )
                    }),
            );
        }
        root.child(head).child(body).child(foot)
    }
    /// 入力欄の指示を子に送る（割り込み・指示して再開）。変換中や送信中は何もしない。
    #[allow(clippy::too_many_arguments)]
    fn instruct_child(
        &mut self,
        pg: &Page,
        unit: &Child,
        rec: &Entity<Record>,
        input: &Entity<InputState>,
        steer: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = input.read(cx).value().to_string();
        if text.trim().is_empty()
            || !pg.visible(self)
            || rec.read(cx).busy
            || rec.read(cx).next_run.is_some()
            || !committed_input_matches(input, &text, w, cx)
        {
            return;
        }
        rec.update(cx, |r, cx| {
            r.busy = true;
            cx.notify()
        });
        let (pg, unit, rec, input) = (pg.clone(), unit.clone(), rec.clone(), input.clone());
        cx.spawn_in(w, async move |this, cx| {
            let r = pg
                .instruct(
                    unit.clone(),
                    if steer {
                        Instruction::Steer
                    } else {
                        Instruction::Resume
                    },
                    text.clone(),
                )
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                rec.update(cx, |r, cx| {
                    r.busy = false;
                    cx.notify()
                });
                match r {
                    Ok(sent) => {
                        let next = sent.new_run.clone();
                        this.accept_instruction(sent);
                        if pg.visible(this) {
                            if committed_input_matches(&input, &text, w, cx) {
                                input.update(cx, |s, cx| s.set_value("", w, cx))
                            }
                            rec.update(cx, |r, cx| {
                                r.next_run = next;
                                r.load(pg, unit, cx)
                            });
                        }
                    }
                    Err(e) if pg.visible(this) => {
                        this.notice = format!("指示の結果を確認できません: {e}")
                    }
                    _ => {}
                }
                cx.notify()
            });
        })
        .detach();
    }
}
/// 「考えた」の 1 行。押すと中身を開く。
fn thinking(
    p: &Colors,
    id: &SharedString,
    text: &SharedString,
    open: bool,
    rec: Entity<Record>,
) -> Div {
    let key = id.clone();
    div()
        .mt(px(8.))
        .flex()
        .flex_col()
        .items_start()
        .child(
            Button::new(id.clone())
                .link()
                .muted()
                .tab_stop(false)
                .h(px(24.))
                .gap(px(6.))
                .w4()
                .child(icon("bulb", 13., p.ink3))
                .child("考えた")
                .child(icon(
                    if open { "chevDown" } else { "chevRight" },
                    12.,
                    p.ink4,
                ))
                .on_click(move |_, _, cx| {
                    rec.update(cx, |r, cx| {
                        if !r.open.remove(&key) {
                            r.open.insert(key.clone());
                        }
                        cx.notify()
                    })
                }),
        )
        .when(open, |d| {
            d.child(
                div()
                    .pl(px(19.))
                    .pb(px(2.))
                    .f12()
                    .text_color(p.ink3)
                    .child(text.clone()),
            )
        })
}
/// ツールの並び。左のレールで 1 つの作業としてつなぐ（css の tool）。`live` は、最後の 1 つが実行中のとき
/// （中身はその経過時間。分からなければ `None`）。
fn tools(
    p: &Colors,
    list: &[Tool],
    open: &HashSet<SharedString>,
    live: Option<Option<SharedString>>,
    rec: Entity<Record>,
) -> Div {
    let mut col = div().relative().mt(px(6.)).flex().flex_col().child(
        div()
            .absolute()
            .left(px(6.5))
            .top(px(16.))
            .bottom(px(16.))
            .w(px(1.))
            .bg(p.line_strong),
    );
    for (i, tool) in list.iter().enumerate() {
        let shown = open.contains(&tool.id);
        let group = SharedString::from(format!("tool-{}", tool.id));
        let mark = match tool.failed {
            Some(true) => p.pixel(State::Fail),
            None if live.is_some() && i + 1 == list.len() => p.pixel(State::Run),
            // 済んだツールは小さな青い升（mock の toolState）。結果のないものは無彩色。
            done => div()
                .size(px(14.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .child(div().size(px(6.)).rounded(px(1.5)).bg(if done.is_some() {
                    p.run.opacity(if p.dark { 0.75 } else { 0.7 })
                } else {
                    p.idle
                })),
        };
        let (key, toggle) = (tool.id.clone(), rec.clone());
        let expandable = !tool.output.is_empty();
        col = col.child(
            div()
                .id(tool.id.clone())
                .group(group.clone())
                .h(px(30.))
                .flex_none()
                .flex()
                .items_center()
                .gap(px(9.))
                .ml(px(-5.))
                .mr(px(-8.))
                .pl(px(5.))
                .pr(px(8.))
                .rounded(px(theme::R_CONTROL))
                .mono()
                .f12()
                .text_color(p.ink3)
                .hover(|s| s.bg(p.hover_panel))
                .child(
                    // 印の後ろのレールを、面の色で切る。
                    div()
                        .py(px(2.))
                        .flex_none()
                        .bg(p.panel)
                        .group_hover(group, |s| s.bg(p.hover_panel))
                        .child(mark),
                )
                .child(
                    div()
                        .flex_none()
                        .w5()
                        .text_color(p.ink)
                        .child(tool.name.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(p.ink2)
                        .child(tool.arg.clone()),
                )
                .children(
                    live.clone()
                        .flatten()
                        .filter(|_| tool.failed.is_none() && i + 1 == list.len())
                        .map(|time| div().flex_none().pl(px(4.)).child(time)),
                )
                .children(tool.fact.clone().map(|fact| {
                    div()
                        .flex_none()
                        .pl(px(4.))
                        .text_color(if tool.failed == Some(true) {
                            p.fail_ink
                        } else {
                            p.ink3
                        })
                        .child(fact)
                }))
                .when(expandable, |d| {
                    d.child(icon(
                        if shown { "chevDown" } else { "chevRight" },
                        12.,
                        p.ink4,
                    ))
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                    .on_click(move |_, _, cx| {
                        toggle.update(cx, |r, cx| {
                            if !r.open.remove(&key) {
                                r.open.insert(key.clone());
                            }
                            cx.notify()
                        })
                    })
                }),
        );
        if shown && expandable {
            col = col.child(
                div()
                    .mt(px(2.))
                    .mb(px(6.))
                    .ml(px(23.))
                    .py(px(8.))
                    .px(px(11.))
                    .rounded(px(theme::R_ROW))
                    .bg(p.raised)
                    .border_1()
                    .border_color(p.line)
                    .overflow_hidden()
                    .mono()
                    .f(12., 19.)
                    .text_color(p.ink2)
                    .whitespace_nowrap()
                    .children(tool.output.lines().map(|l| {
                        div().child(if l.is_empty() {
                            " ".to_owned()
                        } else {
                            l.replace('\t', "    ")
                        })
                    })),
            );
        }
    }
    col
}
/// 子への指示（右寄せの面）と、その下の名前（css の me）。
fn bubble(p: &Colors, text: &SharedString, by: &'static str) -> Div {
    div()
        .mt(px(14.))
        .flex()
        .flex_col()
        .items_end()
        .child(
            div()
                .max_w(relative(0.86))
                .py(px(7.))
                .px(px(12.))
                .bg(p.raised)
                .border_1()
                .border_color(p.line)
                .rounded(px(12.))
                .rounded_br(px(3.))
                .prose()
                .f(13., 21.)
                .text_color(p.ink)
                .child(text.clone()),
        )
        .child(div().mt(px(4.)).f11().text_color(p.ink3).child(by))
}
#[cfg(test)]
mod tests {
    use super::{instruction, matches_scope, stop_key};
    #[test]
    fn request_preview_keeps_the_distinguishing_suffix() {
        assert_eq!(super::request_preview("短い依頼"), "短い依頼");
        let title = format!("{}固有の依頼", "同じ書き出し".repeat(12));
        let summary = super::request_preview(&title);
        assert!(summary.contains('…') && summary.ends_with("固有の依頼"));
    }
    #[test]
    fn picking_the_resumed_child_moves_only_an_existing_run_filter() {
        use super::{Child, Inspector};
        for filtered in [false, true] {
            let mut s = Inspector::default();
            s.run = filtered.then(|| "old".into());
            s.pick_child(Child {
                run: "next".into(),
                child: "unit".into(),
            });
            assert_eq!(s.run.as_deref(), filtered.then_some("next"));
            assert_eq!(s.child.unwrap().run, "next");
        }
    }
    #[test]
    fn child_stop_never_opens_or_keeps_a_parent_confirmation() {
        let shown = ("run", Some("child"), "stop_child");
        assert!(matches_scope(shown, shown));
        for changed in [
            ("run", Some("child"), "abort_parent"),
            ("run", None, "stop"),
            ("run", Some("other"), "stop_child"),
            ("next", Some("child"), "stop_child"),
        ] {
            assert!(!matches_scope(shown, changed));
            assert_ne!(stop_key(shown), stop_key(changed));
        }
    }
    #[test]
    fn stop_confirmation_names_what_it_affects() {
        use super::stop_effect;
        // 子だけを止めるときは、その子の名前と「ほかは動き続ける」ことを出す。
        let (label, warning) = stop_effect("stop_child", "正しさのレビュー", 3).unwrap();
        assert_eq!(label, "この子を停止");
        assert!(warning.contains("「正しさのレビュー」だけ") && warning.contains("動き続けます"));
        // 実行全体・親ごとの停止は、巻き込む子の数と親への影響を出す。
        for (action, expect) in [
            ("stop", "子 3 件がすべて停止"),
            ("interrupt", "子 3 件がすべて一時停止"),
            ("abort_parent", "親の Pi の作業中のターンも停止"),
        ] {
            let (_, warning) = stop_effect(action, "", 3).unwrap();
            assert!(warning.contains(expect), "{action}: {warning}");
        }
        assert!(stop_effect("resume", "", 0).is_none());
    }
    #[test]
    fn work_record_groups_tools_with_their_results() {
        use super::{Entry, entries};
        use serde_json::json;
        let items = [
            json!({"kind":"assistant","entryId":"a","text":"","thinking":"読む。","toolCalls":[
                {"id":"1","name":"ls","args":{"path":"src/auth/"}},
                {"id":"2","name":"read","args":{"path":"src/auth/session.ts"}}]}),
            json!({"kind":"tool_result","entryId":"r1","toolCallId":"1","toolName":"ls","text":"a\nb\n","isError":false}),
            json!({"kind":"tool_result","entryId":"r2","toolCallId":"2","toolName":"read","text":"x\ny\nz","isError":true}),
            json!({"kind":"assistant","entryId":"b","text":"`session.ts` を確認しました。","toolCalls":[]}),
            json!({"kind":"user","entryId":"u","text":"更新の競合を優先して"}),
            json!({"kind":"assistant","entryId":"c","text":"","toolCalls":[{"id":"3","name":"grep","args":{"pattern":"refreshPromise","path":"src/"}}]}),
            json!({"kind":"assistant","entryId":"d","text":"","toolCalls":[{"id":"4","name":"bash","args":{"command":"npm test\n-- auth"}}]}),
            json!({"kind":"tool_result","entryId":"r9","toolCallId":"gone","toolName":"read","text":"q","isError":false}),
            json!({"kind":"other","entryId":"o","label":"圧縮しました"}),
        ];
        let shown = entries(&items);
        let kinds: Vec<_> = shown
            .iter()
            .map(|e| match e {
                Entry::Thinking { .. } => "thinking",
                Entry::Text { .. } => "text",
                Entry::Tools(_) => "tools",
                Entry::User(_) => "user",
                Entry::Other(_) => "other",
            })
            .collect();
        // 続けて呼んだツールは 1 つの並びにまとまる（c・d と、呼び出しのない結果）。
        assert_eq!(
            kinds,
            ["thinking", "tools", "text", "user", "tools", "other"]
        );
        let Entry::Tools(first) = &shown[1] else {
            panic!()
        };
        let facts: Vec<_> = first
            .iter()
            .map(|t| {
                (
                    t.name.as_ref(),
                    t.arg.as_ref(),
                    t.failed,
                    t.fact.as_ref().map(|f| f.as_ref()),
                )
            })
            .collect();
        assert_eq!(
            facts,
            [
                ("ls", "src/auth/", Some(false), Some("2 件")),
                ("read", "src/auth/session.ts", Some(true), Some("失敗")),
            ]
        );
        let Entry::Tools(second) = &shown[4] else {
            panic!()
        };
        let facts: Vec<_> = second
            .iter()
            .map(|t| (t.name.as_ref(), t.arg.as_ref(), t.failed))
            .collect();
        assert_eq!(
            facts,
            [
                ("grep", "refreshPromise src/", None),
                ("bash", "npm test", None),
                ("read", "", Some(false)),
            ]
        );
    }
    #[test]
    fn elapsed_time_runs_only_while_the_child_does() {
        use super::{clock, elapsed};
        use serde_json::json;
        assert_eq!(clock(252_000), "4:12");
        assert_eq!(clock(3_852_000), "1:04:12");
        let now = 1_000_000;
        assert_eq!(
            elapsed(&json!({"state":"running","startedAt":now - 8_000}), now).as_deref(),
            Some("0:08")
        );
        assert_eq!(
            elapsed(
                &json!({"state":"complete","startedAt":now - 200_000,"endedAt":now - 40_000}),
                now
            )
            .as_deref(),
            Some("2:40")
        );
        // 止まっていて終わりの時刻がないものは、数え続けない。
        assert!(elapsed(&json!({"state":"paused","startedAt":1}), now).is_none());
        assert!(elapsed(&json!({"state":"running"}), now).is_none());
    }
    #[gpui::test]
    fn work_log_survives_in_flight_coalesced_and_failed_refreshes(cx: &mut gpui::TestAppContext) {
        use super::{Child, Entry, Record, Transcript};
        use gpui::prelude::*;
        let first = |r: &Record| match &r.shown.as_ref().unwrap().entries[0] {
            Entry::Other(text) => text.to_string(),
            _ => panic!(),
        };
        let view = cx.new(|_| Record {
            shown: Some(Transcript {
                task: Some("parent task".into()),
                entries: vec![Entry::Other("page one".into())],
                truncated: false,
                more: true,
            }),
            ..Default::default()
        });
        view.update(cx, |r, cx| {
            let page = crate::state::dummy_page();
            let child = Child {
                run: "r".into(),
                child: "c".into(),
            };
            for _ in 0..2 {
                r.load(page.clone(), child.clone(), cx);
                assert_eq!(first(r), "page one");
            }
            assert!(r.task.is_some() && r.again);
        });
        cx.run_until_parked();
        view.read_with(cx, |r, _| {
            assert!(r.error.is_some() && r.task.is_none());
            assert_eq!(first(r), "page one");
        });
    }
    use serde_json::json;
    #[test]
    fn while_running_only_steer() {
        assert!(
            instruction(&json!({"state":"running","actions":["resume","follow_up"]})).is_none()
        );
        assert_eq!(
            instruction(&json!({"state":"running","actions":["steer","resume"]})),
            Some(("割り込む", true))
        );
    }
}
