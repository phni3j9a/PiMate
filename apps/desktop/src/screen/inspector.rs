//! 右ペイン（インスペクター）の枠: 変更・サブエージェント・GitHub のタブ、幅、並べる／重ねる。
//! 中身は `chat_review.rs`・`chat_agents.rs`・`github.rs`。
use super::*;
use pimate_protocol::GitHubQuery;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Tab {
    Review,
    Agents,
    Github,
}

/// 並べるとき、会話に残す幅。既定の幅（サイドバー 272・右ペイン 464）で 1080px のとき会話は 328px。
const CHAT_MIN: f32 = 320.;
/// 重ねるときの幅（mock の `Medium`）。
const OVERLAY: f32 = 440.;
/// ヘッダーに置く GNOME のウィンドウの操作の幅（`ui::window_controls`: 余白 8＋24×3＋間 6×2＋右 4）。
const WINDOW_CONTROLS: f32 = 96.;

/// 幅が足りないときのタブの畳み方。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fold {
    /// 全部のタブに名前と件数を出す。
    None,
    /// 開いているタブだけ名前と件数、ほかはアイコンだけ。
    Others,
    /// 全部アイコンだけ。
    All,
}
/// タブ 1 つの幅の見積もり（12px の文字。`label` は名前の幅、件数は 1 桁 7.5px）。
fn tab_width(label: f32, count: usize, scale: f32) -> f32 {
    let digits = if count == 0 {
        0.
    } else {
        6. + count.to_string().len() as f32 * 7.5 * scale
    };
    // 左右の余白 8＋アイコン 14＋間 6。
    36. + label * scale + digits
}
/// アイコンだけのタブの幅（左右の余白 8＋アイコン 14）。
const ICON_TAB: f32 = 30.;
/// タブに使える幅 `room` に収まる、いちばん畳まない並べ方。`tabs` は（名前の幅、件数）、`open` は開いているタブ。
fn fold(room: f32, tabs: [(f32, usize); 3], open: usize, scale: f32) -> Fold {
    let gaps = 2. * 2.;
    let full: f32 = tabs.iter().map(|(l, n)| tab_width(*l, *n, scale)).sum();
    let (label, count) = tabs[open];
    if full + gaps <= room {
        Fold::None
    } else if tab_width(label, count, scale) + ICON_TAB * 2. + gaps <= room {
        Fold::Others
    } else {
        Fold::All
    }
}
/// 右ペインの表示する幅。`setting` は覚えている幅、`stage` は会話とペインを置ける幅。
/// 並べるときは会話に `CHAT_MIN` を残し（設定した幅は変えない）、重ねるときは `OVERLAY` まで。
fn shown_width(setting: f32, stage: f32, wide: bool) -> f32 {
    let (min, max) = theme::INSPECTOR_RANGE;
    let limit = if wide {
        (stage - theme::GUTTER - CHAT_MIN).clamp(min, max)
    } else {
        OVERLAY.min(stage)
    };
    setting.clamp(min, max).min(limit)
}

#[derive(Clone)]
struct DragInspector;
impl Render for DragInspector {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}
impl Desktop {
    pub(super) fn select_github(&mut self, query: GitHubQuery, cx: &mut Context<Self>) {
        let Some((page, ins)) = &self.chat_keys else {
            return;
        };
        if !page.visible(self) {
            return;
        }
        Self::open_github_query(page, ins, query, cx);
    }
    pub(super) fn open_github_query(
        page: &state::Page,
        ins: &Entity<Inspector>,
        query: GitHubQuery,
        cx: &mut Context<Self>,
    ) {
        // 各リクエストを独立した Nav に束縛し、古い応答が次の項目を上書きしないようにする。
        let list = query == GitHubQuery::List;
        let issues = matches!(query, GitHubQuery::Issue { .. });
        let n = cx.new(|_| settings::Nav {
            page: Some(page.clone()),
            github: github::Github {
                query: Some(query),
                ..Default::default()
            },
            ..Default::default()
        });
        ins.update(cx, |s, cx| {
            s.tab = Some(Tab::Github);
            // 一覧は、詳細を開いている間も上に出すので別に持つ（読み直したら入れ替える）。
            if list {
                s.github_list = Some(n.clone());
            } else {
                s.github_issues = issues;
            }
            s.github = Some(n);
            cx.notify();
        });
        cx.notify();
    }
    /// 会話のパネルの右に、右ペイン（変更・サブエージェント・GitHub）を置く。1080px 以上は 8px の
    /// すき間を空けて並べ（すき間がドラッグの持ち手）、それ未満では会話の上に重ねる（下書きは残る）。
    pub(super) fn with_inspector(
        &mut self,
        chat: Div,
        page: &state::Page,
        ins: &Entity<Inspector>,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let row = div()
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(chat);
        let Ok(key) = page.editor() else { return row };
        // ヘッダーの入口の件数（このターン）は、右ペインを閉じていても出す。数えるのは背景。
        chat_review::refresh_stats(page, &self.machines[&key.host].rows, w, cx);
        let Some(tab) = ins.read(cx).tab else {
            return row;
        };
        let rows = &self.machines[&key.host].rows;
        let running = rows.subagent_counts().get("running").copied().unwrap_or(0);
        let files = chat_review::change_stats(rows, w, cx).map_or(0, |s| s.0);
        let github = github_available(rows, &key.host, &key.instance);

        let viewport = w.viewport_size().width;
        let wide = Layout::of(viewport) == Layout::Wide;
        // 会話とペインを置ける幅: ウィンドウから、サイドバー（なければ左の余白）と右の余白を引く。
        let stage = f32::from(viewport)
            - if self.sidebar_docked(w, cx) {
                self.sidebar_width()
            } else {
                theme::GUTTER
            }
            - theme::GUTTER;
        let width = shown_width(self.inspector_width, stage, wide);

        // ── ヘッダー: タブ・閉じる・（GNOME では）ウィンドウの操作 ──
        // 右端の操作の幅を先に取り、残りに収まるようにタブの名前と件数を畳む。
        let scale = self.size / 16.;
        let controls = ui::window_controls(p, w);
        let room = width
            - 6.
            - 4.
            - 2.
            - 28.
            - 8.
            - if controls.is_some() {
                WINDOW_CONTROLS
            } else {
                0.
            };
        let tabs = [
            (Tab::Review, "変更", "diff", 24., files),
            (Tab::Agents, "サブエージェント", "agents", 100., running),
            (Tab::Github, "GitHub", "pr", 42., 0),
        ];
        let open = tabs.iter().position(|t| t.0 == tab).unwrap_or(0);
        let fold = fold(room, tabs.map(|t| (t.3, t.4)), open, scale);
        // フォーカスの枠（外側 4px）が切れないよう、タブの並びは左に 4px 空けてヘッダーの高さいっぱいに取る。
        let mut strip = div()
            .h_full()
            .flex()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .items_center()
            .gap(px(2.))
            .pl(px(4.));
        for (i, (t, label, icon_name, _, count)) in tabs.into_iter().enumerate() {
            let on = tab == t;
            let named = fold == Fold::None || (fold == Fold::Others && i == open);
            let off = t == Tab::Github && !github;
            let color = if off {
                p.ink4
            } else if on {
                p.ink
            } else {
                p.ink3
            };
            let ins = ins.clone();
            let pg = page.clone();
            strip = strip.child(
                Button::new(label)
                    .ghost()
                    .selected(on)
                    .disabled(off)
                    .text_color(color)
                    .child(icon(icon_name, 14., color))
                    .when(named, |b| {
                        b.child(label).children(
                            Some(count)
                                .filter(|n| *n > 0)
                                .map(|n| div().w5().text_color(p.ink3).child(n.to_string())),
                        )
                    })
                    .when(!named, |b| {
                        // 畳んだタブは、名前と件数をツールチップで出す。
                        b.tooltip(match (t, count) {
                            (_, 0) => label.to_owned(),
                            (Tab::Agents, n) => format!("{label}（実行中 {n}）"),
                            (_, n) => format!("{label}（{n} ファイル）"),
                        })
                    })
                    .when(off, |b| {
                        b.tooltip("この Pi のフォルダでは GitHub を使えません")
                    })
                    .on_click(cx.listener(move |app, _, _, cx| {
                        if !pg.visible(app) {
                            return;
                        }
                        if t == Tab::Github {
                            // 開いていた Issue・PR はそのままにし、初めてのときだけ一覧を読む。
                            let known = ins.read(cx).github.is_some();
                            if known {
                                ins.update(cx, |s, cx| {
                                    s.tab = Some(t);
                                    cx.notify()
                                })
                            } else {
                                app.select_github(GitHubQuery::List, cx)
                            }
                        } else {
                            ins.update(cx, |s, cx| {
                                if t == Tab::Review {
                                    if s.review.is_some() {
                                        s.tab = Some(t);
                                        cx.notify()
                                    } else {
                                        s.load(pg.clone(), None, true, cx)
                                    }
                                } else {
                                    s.tab = Some(t);
                                    cx.notify()
                                }
                            })
                        }
                    })),
            );
        }
        let close = ins.clone();
        let header = ui::window_drag(p.header().id("inspector-header"))
            .pl(px(6.))
            .gap(px(2.))
            .child(strip)
            .child(
                Button::icon("close-inspector", "x")
                    .tooltip("右ペインを閉じる")
                    .on_click(cx.listener(move |app, _, w, cx| {
                        close.update(cx, |s, cx| {
                            s.tab = None;
                            cx.notify()
                        });
                        app.restore_input(w, cx)
                    })),
            )
            .children(controls);
        let body = match tab {
            Tab::Review => self.review_panel(key, page, ins, width, wide, p, w, cx),
            Tab::Agents => self.agent_panel(key, page, ins, p, w, cx),
            Tab::Github => self.github_panel(ins, wide, p, w, cx),
        };
        let (min, _) = theme::INSPECTOR_RANGE;
        let pane = p
            .pane_ring(
                p.panel().id("inspector").track_focus(&self.inspector_focus),
                if wide {
                    p.shadow_panel()
                } else {
                    p.shadow_dialog()
                },
            )
            .debug_selector(|| "inspector".into())
            .occlude()
            .flex_none()
            .w(px(width))
            .max_w_full()
            .h_full()
            .child(header)
            .child(div().flex().flex_1().min_h_0().child(body));
        if !wide {
            // 重ねるときは会話の右端に合わせ、強い影で浮かせる。
            return row.child(pane.absolute().right_0().top_0().shadow(p.shadow_dialog()));
        }
        // ドラッグで変えられるのは、会話に CHAT_MIN を残せる幅まで（見えている幅と覚える幅をそろえる）。
        let limit = shown_width(f32::MAX, stage, true);
        row.on_drag_move(
            cx.listener(move |app, e: &DragMoveEvent<DragInspector>, _, cx| {
                // 持ち手（8px のすき間）の中央をポインターに合わせる。
                app.inspector_width = (f32::from(e.bounds.right() - e.event.position.x)
                    - theme::GUTTER / 2.)
                    .clamp(min, limit);
                cx.notify()
            }),
        )
        .child(
            div()
                .id("inspector-resize")
                .flex_none()
                .w(px(theme::GUTTER))
                .h_full()
                .cursor_col_resize()
                .on_drag(DragInspector, |d, _, _, cx| {
                    cx.stop_propagation();
                    cx.new(|_| d.clone())
                }),
        )
        .child(pane)
    }
}
#[cfg(test)]
mod tests {
    use super::{CHAT_MIN, Fold, ICON_TAB, WINDOW_CONTROLS, fold, shown_width, tab_width};
    #[test]
    fn docked_pane_leaves_room_for_the_conversation() {
        // 1080px・サイドバー 360px: 設定が 720px でも、会話に 320px を残す。
        let stage = 1080. - 360. - 8.;
        let shown = shown_width(720., stage, true);
        assert_eq!(shown, 384.);
        assert_eq!(stage - 8. - shown, CHAT_MIN);
        // 余裕があれば設定どおり。範囲（380〜720）は守る。
        assert_eq!(shown_width(720., 1920. - 272. - 8., true), 720.);
        assert_eq!(shown_width(464., 1080. - 272. - 8., true), 464.);
        assert_eq!(shown_width(100., 2000., true), 380.);
        assert_eq!(shown_width(9999., 2000., true), 720.);
        // 重ねるときは mock の Medium の 440px まで。会話より広くはしない。
        assert_eq!(shown_width(720., 1000. - 248. - 8., false), 440.);
        assert_eq!(shown_width(400., 744., false), 400.);
        assert_eq!(shown_width(464., 480. - 16. - 30., false), 434.);
    }
    #[test]
    fn tabs_fold_before_they_push_out_the_window_controls() {
        // 名前の幅（変更 24・サブエージェント 100・GitHub 42）と件数。
        let tabs = [(24., 3), (100., 2), (42., 0)];
        // 既定の 464px・GNOME のウィンドウの操作あり: 全部出せる。
        let room =
            |width: f32, controls: bool| width - 48. - if controls { WINDOW_CONTROLS } else { 0. };
        assert_eq!(fold(room(464., true), tabs, 0, 1.), Fold::None);
        // 最小の 380px: 開いているタブだけ名前を出す。文字サイズ「大」でも収まる。
        for open in 0..3 {
            assert_eq!(fold(room(380., true), tabs, open, 1.), Fold::Others);
            assert_eq!(fold(room(380., true), tabs, open, 19. / 16.), Fold::Others);
        }
        // ウィンドウの操作がなければ（macOS・OS のタイトルバー）、380px でも全部出せる。
        assert_eq!(fold(room(380., false), tabs, 1, 1.), Fold::None);
        assert_eq!(fold(room(380., false), tabs, 1, 19. / 16.), Fold::Others);
        // 件数の桁が増えて収まらなければ、全部アイコンだけにする。
        let many = [(24., 120), (100., 12345678), (42., 0)];
        assert_eq!(fold(room(380., true), many, 1, 19. / 16.), Fold::All);
        // どの畳み方でも、見積もった幅は使える幅を超えない。
        for (width, controls, scale) in
            [(380., true, 19. / 16.), (380., true, 1.), (464., true, 1.)]
        {
            let room = room(width, controls);
            for open in 0..3 {
                let used = match fold(room, tabs, open, scale) {
                    Fold::None => tabs.iter().map(|t| tab_width(t.0, t.1, scale)).sum::<f32>(),
                    Fold::Others => tab_width(tabs[open].0, tabs[open].1, scale) + ICON_TAB * 2.,
                    Fold::All => ICON_TAB * 3.,
                } + 4.;
                assert!(used <= room, "{width} {open} {scale}: {used} > {room}");
            }
        }
    }
}
