//! 右ペインの「GitHub」（mock の `GitHub`）。Issue と PR の一覧と、選んだものの詳細を 1 つのペインに出す。
//! 読み取り専用。「Pi に依頼」は下書きに参照を入れるだけで、送信はしない。
use super::chat_review::Inspector;
use super::*;
use pimate_protocol::GitHubQuery;
#[derive(Default)]
pub(super) struct Github {
    pub(super) query: Option<GitHubQuery>,
    pub(super) loaded: bool,
    pub(super) data: Option<Value>,
    pub(super) docs: markdown::Messages,
    pub(super) viewer: Option<Entity<chat_media::Viewer>>,
}
fn guidance(code: &str) -> &'static str {
    match code {
        "gh_missing" => {
            "PC に GitHub CLI（gh）をインストールし、gh auth login を実行してください。"
        }
        "gh_auth" => "PC のターミナルで gh auth login を実行してください。",
        "not_github" => "GitHub の remote があるフォルダで Pi を開いてください。",
        "not_found" => {
            "対象の Pi、Issue または PR が見つかりません。アクセス権も確認してください。"
        }
        _ => "PC との接続と Pi の状態を確認してください。",
    }
}
/// 文字の色の役割。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tone {
    Plain,
    Accent,
    Wait,
    Fail,
}
impl Tone {
    fn ink(self, p: &Colors) -> Hsla {
        match self {
            Self::Plain => p.ink3,
            Self::Accent => p.accent_ink,
            Self::Wait => p.wait_ink,
            Self::Fail => p.fail_ink,
        }
    }
}
/// PR のレビューの状態。レビューが要らないリポジトリ（空）や未提供は `None`。
fn review(v: &Value) -> Option<(&'static str, Tone)> {
    match v["reviewDecision"].as_str() {
        Some("APPROVED") => Some(("承認済み", Tone::Accent)),
        Some("CHANGES_REQUESTED") => Some(("修正の依頼", Tone::Wait)),
        Some("REVIEW_REQUIRED") => Some(("レビュー待ち", Tone::Plain)),
        _ => None,
    }
}
/// PR の CI のまとめ。件数が届いていない（未確認）ことと、チェックが 0 件のことは分ける。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ci {
    Unknown,
    Empty,
    Passed,
    Running { passed: u64, total: u64 },
    Failed,
}
fn ci(v: &Value) -> Ci {
    let c = &v["ci"];
    match (
        c["passed"].as_u64(),
        c["failed"].as_u64(),
        c["pending"].as_u64(),
    ) {
        (Some(_), Some(failed), Some(_)) if failed > 0 => Ci::Failed,
        (Some(passed), Some(_), Some(pending)) if pending > 0 => Ci::Running {
            passed,
            total: passed + pending,
        },
        (Some(0), Some(_), Some(_)) => Ci::Empty,
        (Some(_), Some(_), Some(_)) => Ci::Passed,
        _ => Ci::Unknown,
    }
}
/// 一覧の行に出す CI（印＋文字）。
fn ci_mark(p: &Colors, v: &Value) -> Option<Div> {
    let row = |mark: AnyElement, text: String, tone: Tone| {
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .text_color(tone.ink(p))
            .child(mark)
            .child(text)
    };
    Some(match ci(v) {
        Ci::Empty => return None,
        Ci::Unknown => div().flex_none().child("CI 未確認"),
        Ci::Passed => row(
            icon("check", 12., p.accent_ink).into_any_element(),
            "CI 成功".into(),
            Tone::Plain,
        ),
        Ci::Running { passed, total } => row(
            p.pixel(State::Run).into_any_element(),
            format!("CI {passed}/{total}"),
            Tone::Accent,
        ),
        Ci::Failed => row(
            p.pixel(State::Fail).into_any_element(),
            "CI 失敗".into(),
            Tone::Fail,
        ),
    })
}
/// 更新からの時間（`2時間前`・`昨日`・`3日前`）。読めない日時は出さない。
fn when(iso: &str, now_ms: u64) -> Option<String> {
    let then = chrono::DateTime::parse_from_rfc3339(iso)
        .map(|t| t.timestamp_millis())
        .ok()
        .or_else(|| {
            let day = chrono::NaiveDate::parse_from_str(iso, "%Y-%m-%d").ok()?;
            Some(day.and_hms_opt(0, 0, 0)?.and_utc().timestamp_millis())
        })?;
    let text = ago(now_ms, u64::try_from(then).ok()?);
    Some(if matches!(text.as_str(), "今" | "昨日") {
        text
    } else {
        format!("{text}前")
    })
}
fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}
/// 状態のチップの文字と、開いているか（開いているものだけアクセントの面）。
fn state_chip(v: &Value) -> (&'static str, bool) {
    match (v["isDraft"] == true, v["state"].as_str()) {
        (true, Some("OPEN")) => ("ドラフト", false),
        (_, Some("OPEN")) => ("オープン", true),
        (_, Some("MERGED")) => ("マージ済み", false),
        (_, Some("CLOSED")) => ("クローズ", false),
        _ => ("状態未確認", false),
    }
}
async fn load(page: state::Page, query: GitHubQuery) -> Result<Value, &'static str> {
    let mut reply = match page.github(query.clone()).await {
        Ok(reply) => reply,
        Err(Error::Rejected) => {
            let status = page.github_status().await.unwrap_or(Value::Null);
            return Err(status_note(&status["status"]));
        }
        Err(_) => return Err(guidance("")),
    };
    if reply["ok"] == false {
        return Err(guidance(reply["code"].as_str().unwrap_or_default()));
    }
    let data = reply["data"].take();
    let item = &data["item"];
    let valid = match query {
        GitHubQuery::List => data["issues"].is_array() && data["prs"].is_array(),
        GitHubQuery::Issue { number } => item["kind"] == "issue" && item["number"] == number,
        GitHubQuery::Pr { number } => item["kind"] == "pr" && item["number"] == number,
    };
    valid.then_some(data).ok_or("応答の形式を確認できません。")
}
fn status_note(v: &Value) -> &'static str {
    match (v["installed"].as_bool(), v["loggedIn"].as_bool()) {
        (Some(false), _) => guidance("gh_missing"),
        (Some(true), Some(false)) => guidance("gh_auth"),
        (Some(true), Some(true)) => {
            "現在の Pi が GitHub のリポジトリで動いているか、閲覧権限があるかを確認してください。"
        }
        _ => "GitHub から取得できませんでした。PC の gh の状態は未確認です。",
    }
}
fn check_note(v: &Value) -> Option<&'static str> {
    if v["checksTruncated"] == true {
        Some("CI チェックの一部を省略しています。")
    } else {
        match v["checks"].as_array() {
            None => Some("CI チェックの内訳は未提供です"),
            Some(a) if a.is_empty() => Some("チェックはありません"),
            _ => None,
        }
    }
}
impl Desktop {
    /// まだ読んでいなければ、PC から読む（1 つの Nav につき 1 回）。
    fn load_github(&self, n: &Navigation, w: &mut Window, cx: &mut Context<Self>) {
        let Some(query) = n.read(cx).github.query.clone() else {
            return;
        };
        if n.read(cx).github.loaded {
            return;
        }
        n.update(cx, |s, _| s.github.loaded = true);
        self.page_task(
            n,
            w,
            cx,
            move |page| load(page, query),
            |_, n, result, _, cx| {
                n.update(cx, |s, _| match result {
                    Ok(data) => s.github.data = Some(data),
                    Err(note) => s.note = note.into(),
                })
            },
        );
    }
    /// 上に一覧（プルリクエスト／Issue）、下に選んだものの詳細。選ぶ前は一覧だけをペインいっぱいに出す。
    pub(super) fn github_panel(
        &mut self,
        ins: &Entity<Inspector>,
        wide: bool,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let root = div().size_full().flex().flex_col();
        let message = |text: SharedString| {
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .px(px(24.))
                .f12()
                .text_color(p.ink3)
                .child(text)
        };
        let (current, list, issues) = {
            let s = ins.read(cx);
            (s.github.clone(), s.github_list.clone(), s.github_issues)
        };
        let Some(current) = current else {
            return root;
        };
        let Some(page) = current.read(cx).page.clone().filter(|p| p.visible(self)) else {
            return root.child(message(
                "Pi の接続先が変わりました。会話を選び直してください。".into(),
            ));
        };
        let query = current
            .read(cx)
            .github
            .query
            .clone()
            .unwrap_or(GitHubQuery::List);
        let detail = (query != GitHubQuery::List).then(|| current.clone());
        // 詳細だけを直接開いたときも、上に出す一覧を読む。
        let list = match (&detail, list) {
            (None, _) => current.clone(),
            (Some(_), Some(list)) => list,
            (Some(_), None) => {
                let list = cx.new(|_| settings::Nav {
                    page: Some(page.clone()),
                    github: Github {
                        query: Some(GitHubQuery::List),
                        ..Default::default()
                    },
                    ..Default::default()
                });
                ins.update(cx, |s, _| s.github_list = Some(list.clone()));
                list
            }
        };
        self.load_github(&list, w, cx);
        if let Some(detail) = &detail {
            self.load_github(detail, w, cx);
        }
        let now = now_ms();

        // ── 上の帯: プルリクエスト／Issue の切替、リポジトリ名、読み直し ──
        let (counts, repo) = {
            let data = list.read(cx).github.data.as_ref();
            (
                ["prs", "issues"].map(|k| data.and_then(|d| d[k].as_array()).map(Vec::len)),
                data.and_then(|d| d["repo"]["name"].as_str())
                    .unwrap_or_default()
                    .to_owned(),
            )
        };
        let mut segment = div()
            .flex()
            .flex_none()
            .p(px(2.))
            .gap(px(2.))
            .rounded(px(theme::R_CONTROL + 1.))
            .bg(p.sunken);
        for (label, value, count) in [
            ("プルリクエスト", false, counts[0]),
            ("Issue", true, counts[1]),
        ] {
            let on = issues == value;
            let pick = ins.clone();
            segment = segment.child(
                // 選んだ側の面はここで持つ（Button の bare はホバーで面を消すため）。
                div()
                    .rounded(px(theme::R_CONTROL - 1.))
                    .map(|d| {
                        if !on {
                            d.hover(|s| s.bg(p.hover_panel))
                        } else if p.dark {
                            d.bg(p.line_strong)
                        } else {
                            d.bg(p.panel).shadow(p.shadow_panel())
                        }
                    })
                    .child(
                        Button::new(label)
                            .bare()
                            .h(px(24.))
                            .px(px(10.))
                            .gap(px(5.))
                            .justify_center()
                            .rounded(px(theme::R_CONTROL - 1.))
                            .f12()
                            .w5()
                            .text_color(if on { p.ink } else { p.ink3 })
                            .child(label)
                            .children(
                                count.map(|n| div().w4().text_color(p.ink3).child(n.to_string())),
                            )
                            .on_click(move |_, _, cx| {
                                pick.update(cx, |s, cx| {
                                    if s.github_issues != value {
                                        s.github_issues = value;
                                        s.github = s.github_list.clone();
                                        cx.notify()
                                    }
                                })
                            }),
                    ),
            );
        }
        let reload = query.clone();
        let toolbar = div()
            .h(px(44.))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(12.))
            .pr(px(8.))
            .child(segment)
            .child(
                div().flex_1().min_w_0().flex().justify_end().child(
                    div()
                        .min_w_0()
                        .truncate()
                        .mono()
                        .f(11.5, 18.)
                        .text_color(p.ink3)
                        .child(repo),
                ),
            )
            .child(
                Button::icon("github-reload", "refresh")
                    .tooltip("読み直す")
                    .on_click(cx.listener(move |app, _, _, cx| {
                        // 一覧を読み直し、開いていた Issue・PR も読み直す。
                        app.select_github(GitHubQuery::List, cx);
                        if reload != GitHubQuery::List {
                            app.select_github(reload.clone(), cx);
                        }
                    })),
            );

        // ── 一覧 ──
        let rows = {
            let n = list.read(cx);
            match &n.github.data {
                None if n.note.is_empty() => Err(message("PC から読み込み中…".into())),
                None => Err(message(n.note.clone().into()).child(
                    Button::new("github-list-retry")
                        .small()
                        .label("再読み込み")
                        .on_click(
                            cx.listener(|app, _, _, cx| app.select_github(GitHubQuery::List, cx)),
                        ),
                )),
                Some(data) => {
                    let key = if issues { "issues" } else { "prs" };
                    let mut col = div().flex().flex_col().px(px(6.)).pb(px(6.));
                    let items = data[key].as_array().map(Vec::as_slice).unwrap_or_default();
                    if items.is_empty() {
                        col = col.child(
                            div()
                                .py(px(20.))
                                .flex()
                                .justify_center()
                                .f12()
                                .text_color(p.ink3)
                                .child(if issues {
                                    "オープンな Issue はありません"
                                } else {
                                    "オープンなプルリクエストはありません"
                                }),
                        );
                    }
                    for row in items {
                        let Ok(item) = page.github_item(row) else {
                            continue;
                        };
                        let number = item.number;
                        let target = if issues {
                            GitHubQuery::Issue { number }
                        } else {
                            GitHubQuery::Pr { number }
                        };
                        let shown = page.clone();
                        let author = row["author"].as_str().unwrap_or_default();
                        let labels = row["labels"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>()
                            .join(" · ");
                        let mut facts = div()
                            .mt(px(2.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .f11()
                            .text_color(p.ink3)
                            .child(
                                div()
                                    .flex_shrink()
                                    .min_w_0()
                                    .truncate()
                                    .child(author.to_owned()),
                            );
                        if !labels.is_empty() {
                            facts =
                                facts.child(div().flex_shrink().min_w_0().truncate().child(labels));
                        }
                        if !issues {
                            if row["isDraft"] == true {
                                facts = facts.child(div().flex_none().child("ドラフト"));
                            }
                            if let Some((text, tone)) = review(row) {
                                facts = facts
                                    .child(div().flex_none().text_color(tone.ink(p)).child(text));
                            }
                            facts = facts.children(ci_mark(p, row));
                        }
                        facts = facts.child(div().flex_1()).children(
                            row["updatedAt"]
                                .as_str()
                                .and_then(|t| when(t, now))
                                .map(|t| div().flex_none().child(t)),
                        );
                        col = col.child(
                            Button::new(SharedString::from(format!("{key}:{number}")))
                                .row()
                                .selected(query == target)
                                .tooltip(item.title.clone())
                                .items_start()
                                .gap(px(9.))
                                .py(px(8.))
                                .px(px(10.))
                                .child(div().mt(px(2.)).flex_none().child(icon(
                                    if issues { "issue" } else { "pr" },
                                    15.,
                                    p.accent_ink,
                                )))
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
                                                .gap(px(6.))
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .whitespace_normal()
                                                        .line_clamp(2)
                                                        .text_ellipsis()
                                                        .w5()
                                                        .text_color(p.ink)
                                                        .child(item.title.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .flex_none()
                                                        .mono()
                                                        .f(11., 20.)
                                                        .text_color(p.ink3)
                                                        .child(format!("#{number}")),
                                                ),
                                        )
                                        .child(facts),
                                )
                                .on_click(cx.listener(move |app, _, _, cx| {
                                    if shown.visible(app) {
                                        app.select_github(target.clone(), cx);
                                    }
                                })),
                        );
                    }
                    Ok(col)
                }
            }
        };
        let root = root.child(toolbar);
        let list_scroll = list.read(cx).scroll.clone();
        let rows = match rows {
            Ok(rows) => div()
                .relative()
                .flex()
                .flex_col()
                .min_h_0()
                .map(|d| {
                    // 詳細を開いている間は 4 行ぶんまで（選んだ行の前後が見える）。選ぶ前はペインいっぱい。
                    if detail.is_some() {
                        d.flex_none().max_h(px(54. * 4. + 6.))
                    } else {
                        d.flex_1()
                    }
                })
                .child(
                    div()
                        .id("github-list")
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&list_scroll)
                        .child(rows),
                )
                .vertical_scrollbar(&list_scroll),
            // 一覧を読めなくても、開いている Issue・PR の詳細は出す（一覧の場所に理由を出す）。
            Err(state) if detail.is_some() => div().flex().flex_none().h(px(96.)).child(state),
            Err(state) => return root.child(state),
        };
        let Some(detail) = detail else {
            return root.child(rows);
        };
        let root = root
            .child(rows)
            .child(div().h(px(1.)).flex_none().bg(p.line));

        // ── 詳細 ──
        let label = |text: &'static str| div().label(p).child(text);
        let n = detail.read(cx);
        let Some(data) = n.github.data.as_ref() else {
            return root.child(if n.note.is_empty() {
                message("PC から読み込み中…".into())
            } else {
                let again = query.clone();
                message(n.note.clone().into()).child(
                    Button::new("github-retry")
                        .small()
                        .label("再読み込み")
                        .on_click(
                            cx.listener(move |app, _, _, cx| app.select_github(again.clone(), cx)),
                        ),
                )
            });
        };
        let v = &data["item"];
        let Ok(item) = page.github_item(v) else {
            return root.child(message("項目を確認できません。".into()));
        };
        let pr = v["kind"] == "pr";
        let (state, open) = state_chip(v);
        let head = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .h(px(22.))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(5.))
                    .px(px(7.))
                    .rounded(px(theme::R_CHIP + 1.))
                    .f(11.5, 16.)
                    .w5()
                    .map(|d| {
                        let (bg, ink) = if open {
                            (p.accent_soft, p.accent_ink)
                        } else {
                            (p.sunken, p.ink2)
                        };
                        d.bg(bg).text_color(ink).child(icon(
                            if pr { "pr" } else { "issue" },
                            12.,
                            ink,
                        ))
                    })
                    .child(state),
            )
            .child(
                div()
                    .flex_none()
                    .mono()
                    .f12()
                    .text_color(p.ink3)
                    .child(format!("#{}", item.number)),
            )
            .child(div().flex_1())
            .child(
                div().min_w_0().truncate().f12().text_color(p.ink3).child(
                    [
                        v["author"].as_str().map(str::to_owned),
                        v["updatedAt"].as_str().and_then(|t| when(t, now)),
                    ]
                    .into_iter()
                    .flatten()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · "),
                ),
            );
        let title = div()
            .mt(px(8.))
            .f16()
            .w6()
            .text_color(p.ink)
            .child(item.title.clone());
        // ブランチと変更量（PR）、ラベル。
        let mut facts = div()
            .mt(px(6.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .f12()
            .text_color(p.ink3);
        if let (Some(head), Some(base)) = (
            v["headRefName"].as_str().filter(|s| !s.is_empty()),
            v["baseRefName"].as_str().filter(|s| !s.is_empty()),
        ) {
            facts = facts
                .child(p.tag(head.to_owned()).flex_shrink().min_w_0().truncate())
                .child(icon("arrowRight", 12., p.ink3))
                .child(p.tag(base.to_owned()));
        }
        for name in v["labels"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            facts = facts.child(p.tag(name.to_owned()));
        }
        facts = facts.child(div().flex_1());
        if let (Some(files), Some(added), Some(deleted)) = (
            v["changedFiles"].as_u64(),
            v["additions"].as_u64(),
            v["deletions"].as_u64(),
        ) {
            facts = facts
                .child(div().flex_none().child(format!("{files} ファイル")))
                .child(diff_view::plus_minus(p, added as usize, deleted as usize));
        }
        let entry = |mark: AnyElement, name: Div, note: Option<(&'static str, Tone)>| {
            div()
                .h(px(28.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .w(px(14.))
                        .flex()
                        .flex_none()
                        .justify_center()
                        .child(mark),
                )
                .child(name.flex_1().min_w_0().truncate().text_color(p.ink))
                .children(note.map(|(text, tone)| {
                    div().flex_none().f11().text_color(tone.ink(p)).child(text)
                }))
        };
        let mut status = div().flex().flex_col();
        if pr {
            status = status.child(label("チェック").mt(px(16.)));
            let mut checks = div().mt(px(4.)).flex().flex_col();
            for c in v["checks"].as_array().into_iter().flatten() {
                let name = div()
                    .mono()
                    .f12()
                    .child(c["name"].as_str().unwrap_or("チェック").to_owned());
                checks = checks.child(match c["state"].as_str() {
                    Some("passed") => entry(
                        icon("check", 13., p.accent_ink).into_any_element(),
                        name,
                        Some(("成功", Tone::Plain)),
                    ),
                    Some("failed") => entry(
                        p.pixel(State::Fail).into_any_element(),
                        name,
                        Some(("失敗", Tone::Fail)),
                    ),
                    Some("pending") => entry(
                        p.pixel(State::Run).into_any_element(),
                        name,
                        Some(("実行中", Tone::Accent)),
                    ),
                    _ => entry(
                        p.pixel(State::Off).into_any_element(),
                        name,
                        Some(("未確認", Tone::Plain)),
                    ),
                });
            }
            if let Some(note) = check_note(v) {
                checks = checks.child(p.caption(note).py(px(5.)));
            }
            status = status
                .child(checks)
                .child(label("レビュー").mt(px(14.)))
                .child(
                    div().mt(px(4.)).child(match review(v) {
                        Some((text, tone)) => entry(
                            p.pixel(match tone {
                                Tone::Accent => State::Done,
                                _ => State::Wait,
                            })
                            .into_any_element(),
                            div().f13().child(text),
                            None,
                        ),
                        None => p.caption("レビューの状態は未確認です").py(px(5.)),
                    }),
                );
        }
        // 本文とコメントは Markdown。下で `detail` を書き換えて描くので、先に文字だけ取り出す。
        let body = v["body"].as_str().unwrap_or("").to_owned();
        let comments: Vec<(String, String)> = v["comments"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|c| {
                (
                    [
                        c["author"].as_str().map(str::to_owned),
                        c["createdAt"].as_str().and_then(|t| when(t, now)),
                    ]
                    .into_iter()
                    .flatten()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · "),
                    c["body"].as_str().unwrap_or("").to_owned(),
                )
            })
            .collect();
        let latest_only = v["commentsTruncated"] == true;
        let partial = latest_only
            || v["bodyTruncated"] == true
            || v["comments"]
                .as_array()
                .is_some_and(|a| a.iter().any(|c| c["bodyTruncated"] == true));
        let scroll = n.scroll.clone();
        let viewer = n.github.viewer.clone().unwrap_or_else(|| {
            let viewer = cx.new(|_| chat_media::Viewer::default());
            cx.observe(&viewer, |_, _, cx| cx.notify()).detach();
            detail.update(cx, |s, _| s.github.viewer = Some(viewer.clone()));
            viewer
        });
        let content = detail.update(cx, |s, cx| {
            s.github.docs.begin_frame();
            let mut text = |id: String, source: &str| {
                div()
                    .prose()
                    .f(13., 21.)
                    .text_color(p.ink)
                    .child(s.github.docs.render(
                        id,
                        source,
                        false,
                        markdown::DocumentControls::TablesOnly(&viewer),
                        w,
                        cx,
                    ))
            };
            let mut col = div()
                .flex()
                .flex_col()
                .pt(px(14.))
                .px(px(16.))
                .pb(px(16.))
                .child(head)
                .child(title)
                .child(facts)
                .child(if body.is_empty() {
                    p.caption("本文はありません").mt(px(12.))
                } else {
                    text("github-0".into(), &body).mt(px(12.))
                })
                .child(status);
            if !comments.is_empty() {
                col = col.child(label("コメント").mt(px(14.)));
            }
            for (i, (by, source)) in comments.iter().enumerate() {
                col = col.child(p.caption(by.clone()).mt(px(if i == 0 { 6. } else { 12. })));
                col = col.child(if source.is_empty() {
                    p.caption("本文はありません")
                } else {
                    text(format!("github-{}", i + 1), source).mt(px(2.))
                });
            }
            if latest_only {
                col = col.child(p.caption("最新のコメントのみ表示しています").mt(px(10.)));
            }
            if partial {
                col = col.child(div().mt(px(10.)).f11().text_color(p.ink3).child(
                    "本文とコメントは一部だけ表示しています。全文は GitHub で確認できます。",
                ));
            }
            col
        });
        let mut foot = div()
            .h(px(52.))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(14.))
            .pr(px(10.))
            .border_t_1()
            .border_color(p.line);
        if let Some(url) = item.url.clone() {
            foot = foot.child(
                Button::new("github-open")
                    .link()
                    .label("GitHub で開く")
                    .child(icon("external", 13., p.accent_ink))
                    .on_click(move |_, _, cx| cx.open_url(url.as_str())),
            );
        }
        let nav = detail.clone();
        foot = foot.child(div().flex_1()).child(
            Button::new("ask")
                .small()
                .debug_selector(|| "github-ask".into())
                .label("Pi に依頼")
                .on_click(cx.listener(move |app, _, w, cx| {
                    if item.ask_about(app, w, cx).is_ok() {
                        // 重ねて出しているときは下書きが隠れるので閉じる。並べているときは見比べられるよう残す。
                        if !wide && let Some((_, ins)) = &app.chat_keys {
                            ins.update(cx, |s, cx| {
                                s.tab = None;
                                cx.notify();
                            });
                        }
                        app.focus_draft(w, cx);
                    } else {
                        nav.update(cx, |s, _| {
                            s.note = "送信先が変わりました。下書きは変更していません。".into()
                        });
                    }
                    cx.notify();
                })),
        );
        let note = detail.read(cx).note.clone();
        root.child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .child(
                    div()
                        .id("github-inspector-body")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&scroll)
                        .child(content),
                )
                .vertical_scrollbar(&scroll),
        )
        .when(!note.is_empty(), |d| {
            d.child(
                div()
                    .px(px(14.))
                    .py(px(6.))
                    .f12()
                    .text_color(p.wait_ink)
                    .child(note),
            )
        })
        .child(foot)
    }
}
#[cfg(test)]
mod tests {
    use super::check_note;
    #[test]
    fn updated_time_is_relative_and_never_guessed() {
        use super::{state_chip, when};
        use serde_json::json;
        let now = chrono::DateTime::parse_from_rfc3339("2026-12-04T12:00:00Z")
            .unwrap()
            .timestamp_millis() as u64;
        for (iso, expect) in [
            ("2026-12-04T10:00:00Z", Some("2時間前")),
            ("2026-12-04T19:30:00+09:00", Some("1時間前")),
            ("2026-12-03T09:00:00Z", Some("昨日")),
            ("2026-12-01T12:00:00Z", Some("3日前")),
            ("2026-12-04T11:59:40Z", Some("今")),
            ("2026-11-20", Some("14日前")),
            ("", None),
            ("yesterday", None),
        ] {
            assert_eq!(when(iso, now).as_deref(), expect, "{iso}");
        }
        assert_eq!(state_chip(&json!({"state":"OPEN"})), ("オープン", true));
        assert_eq!(
            state_chip(&json!({"state":"OPEN","isDraft":true})),
            ("ドラフト", false)
        );
        assert_eq!(
            state_chip(&json!({"state":"MERGED"})),
            ("マージ済み", false)
        );
        assert_eq!(state_chip(&json!({})), ("状態未確認", false));
    }
    #[gpui::test]
    fn opens_and_copies_table_without_an_image_gallery(cx: &mut gpui::TestAppContext) {
        use crate::{
            markdown::{DocumentControls, Messages},
            screen::{Colors, chat_media::Viewer},
        };
        use gpui::{Context, Entity, Window, prelude::*};
        const TABLE: &str = "| Web | PC |\n| :- | -: |\n| ![remote](https://example.invalid/a.png) | ![local](/tmp/private.png) |";
        struct Article {
            docs: Messages,
            viewer: Entity<Viewer>,
        }
        impl Render for Article {
            fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                Viewer::panel(&self.viewer, None, &Colors::new(false), w, cx).unwrap_or_else(|| {
                    self.docs.render(
                        "comment".into(),
                        TABLE,
                        false,
                        DocumentControls::TablesOnly(&self.viewer),
                        w,
                        cx,
                    )
                })
            }
        }
        cx.update(gpui_component::init);
        let (article, w) = cx.add_window_view(|_, cx| {
            let viewer = cx.new(|_| Viewer::default());
            cx.observe(&viewer, |_, _, cx| cx.notify()).detach();
            Article {
                docs: Messages::default(),
                viewer,
            }
        });
        for button in ["open-markdown-table", "copy-table", "close-media"] {
            let center = w.debug_bounds(button).unwrap().center();
            w.simulate_click(center, Default::default());
            article.read_with(w, |a, cx| {
                let shown = &a.viewer.read(cx).table;
                if button == "close-media" {
                    assert!(shown.is_none())
                } else {
                    let (table, gallery) = shown.as_ref().unwrap();
                    assert!(gallery.is_none());
                    assert_eq!(table.table.markdown, TABLE);
                }
            });
        }
        assert_eq!(
            cx.read_from_clipboard().and_then(|c| c.text()).as_deref(),
            Some(TABLE)
        );
        assert!(cx.opened_url().is_none());
    }
    #[test]
    fn pr_summary_and_status_guidance_distinguish_missing_from_zero() {
        use super::{Ci, Tone, ci, review};
        use serde_json::json;
        let rich = json!({"kind":"pr","labels":["docs"],"reviewDecision":"APPROVED","ci":{"passed":1,"failed":0,"pending":2}});
        assert_eq!(review(&rich), Some(("承認済み", Tone::Accent)));
        assert_eq!(
            ci(&rich),
            Ci::Running {
                passed: 1,
                total: 3
            }
        );
        // 届いていない（未確認）と、チェックが 0 件・全部成功・失敗ありは別の表示。
        assert_eq!(ci(&json!({"kind":"pr"})), Ci::Unknown);
        for (passed, failed, pending, expect) in [
            (0, 0, 0, Ci::Empty),
            (3, 0, 0, Ci::Passed),
            (2, 1, 1, Ci::Failed),
        ] {
            let v = json!({"ci":{"passed":passed,"failed":failed,"pending":pending}});
            assert_eq!(ci(&v), expect);
        }
        assert_eq!(
            review(&json!({"reviewDecision":"CHANGES_REQUESTED"})),
            Some(("修正の依頼", Tone::Wait))
        );
        assert_eq!(review(&json!({"reviewDecision":""})), None);
        assert_eq!(review(&json!({})), None);
        for (status, reason) in [
            (json!({"installed":false}), "gh_missing"),
            (json!({"installed":true,"loggedIn":false}), "gh_auth"),
        ] {
            assert_eq!(super::status_note(&status), super::guidance(reason));
        }
    }
    #[test]
    fn missing_checks_are_not_empty() {
        assert_ne!(
            check_note(&serde_json::json!({})),
            check_note(&serde_json::json!({"checks":[]}))
        );
        assert_eq!(
            check_note(&serde_json::json!({"checks":[],"checksTruncated":true})),
            Some("CI チェックの一部を省略しています。")
        );
    }
}
