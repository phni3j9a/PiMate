use super::*;
use pimate_protocol::GitHubQuery;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    Review,
    Agents,
    Github,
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
        // 各リクエストを独立した Nav に束縛し、古い応答が次の項目を上書きしないようにする。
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
        let Some(tab) = ins.read(cx).tab else {
            return row;
        };
        let Ok(key) = page.editor() else { return row };
        let rows = &self.machines[&key.host].rows;
        let running = rows.subagent_counts().get("running").copied().unwrap_or(0);
        let files = super::chat_review::change_stats(rows, w, cx).map(|s| s.0);
        let mut tabs = ui::window_drag(p.header().id("inspector-header"))
            .pl(px(10.))
            .gap(px(2.));
        for (t, label, icon_name, count) in [
            (Tab::Review, "変更", "diff", files),
            (Tab::Agents, "サブエージェント", "agents", Some(running)),
            (Tab::Github, "GitHub", "pr", None),
        ] {
            let ins = ins.clone();
            let pg = page.clone();
            tabs = tabs.child(
                Button::new(label)
                    .ghost()
                    .lead(icon_name)
                    .label(label)
                    .selected(tab == t)
                    .when(tab != t, |b| b.text_color(p.ink3))
                    .children(
                        count
                            .filter(|n| *n > 0)
                            .map(|n| div().w5().text_color(p.ink3).child(n.to_string())),
                    )
                    .disabled(
                        t == Tab::Github
                            && !github_available(
                                &self.machines[&key.host].rows,
                                &key.host,
                                &key.instance,
                            ),
                    )
                    .on_click(cx.listener(move |app, _, _, cx| {
                        if !pg.visible(app) {
                            return;
                        }
                        if t == Tab::Github {
                            app.select_github(GitHubQuery::List, cx)
                        } else {
                            ins.update(cx, |s, cx| {
                                if t == Tab::Review {
                                    s.load(pg.clone(), None, true, cx)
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
        tabs = tabs
            .child(div().flex_1())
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
            .children(ui::window_controls(p, w));
        let body = match tab {
            Tab::Review => self.review_panel(key, page, ins, p, w, cx),
            Tab::Agents => self.agent_panel(key, page, ins, p, w, cx),
            Tab::Github => {
                let n = ins.read(cx).github.clone().unwrap();
                let q = n.read(cx).github.query.clone().unwrap();
                let mut body = div().flex().flex_col().min_h_0().flex_1();
                if q != GitHubQuery::List {
                    body = body.child(
                        div().px(px(12.)).pt(px(8.)).child(
                            Button::new("github-list")
                                .link()
                                .lead("arrowLeft")
                                .label("一覧に戻る")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.select_github(GitHubQuery::List, cx)
                                })),
                        ),
                    )
                };
                body.child(
                    div()
                        .id("github-inspector-body")
                        .overflow_y_scroll()
                        .child(self.github_view(&n, p, &q, w, cx)),
                )
            }
        };
        let wide = Layout::of(w.viewport_size().width) == Layout::Wide;
        let (min, max) = theme::INSPECTOR_RANGE;
        let width = self.inspector_width.clamp(min, max);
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
            .child(tabs)
            .child(div().flex().flex_1().min_h_0().child(body));
        if !wide {
            // 重ねるときは会話の右端に合わせ、強い影で浮かせる。
            return row.child(pane.absolute().right_0().top_0().shadow(p.shadow_dialog()));
        }
        row.on_drag_move(
            cx.listener(move |app, e: &DragMoveEvent<DragInspector>, _, cx| {
                // 持ち手（8px のすき間）の中央をポインターに合わせる。
                app.inspector_width = (f32::from(e.bounds.right() - e.event.position.x)
                    - theme::GUTTER / 2.)
                    .clamp(min, max);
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
