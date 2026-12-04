use super::*;
use crate::state::{Appearance, FontSize, Page, Settings};
use gpui_component::{Theme, ThemeMode};

#[derive(Default, Clone, PartialEq)]
pub(super) enum Route {
    #[default]
    Home,
    Settings,
    Tailscale,
    SetupPc,
    First(String),
    New(String),
    Machine(String),
    Providers(String),
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Section {
    Add,
    #[default]
    Display,
    About,
}
#[derive(Default)]
pub(super) enum Release {
    #[default]
    Idle,
    Checking,
    Unknown,
    Latest,
    Available(String),
}

pub(super) fn version_cmp(a: &str, b: &str) -> Option<std::cmp::Ordering> {
    fn parts(s: &str) -> Option<[(usize, &str); 3]> {
        let mut it = s.split('.');
        let mut parts = [(0, ""); 3];
        for part in &mut parts {
            let raw = it.next()?;
            if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let n = raw.trim_start_matches('0');
            *part = (n.len(), n);
        }
        it.next().is_none().then_some(parts)
    }
    Some(parts(a)?.cmp(&parts(b)?))
}
const PAGE_SIZE: usize = 100;
async fn desktop_release(mut fetch: impl AsyncFnMut(u32) -> Option<Vec<Value>>) -> Option<Release> {
    let mut latest: Option<String> = None;
    for page in 1.. {
        let rows = fetch(page).await?;
        for version in rows
            .iter()
            .filter(|v| v["draft"] == false && v["prerelease"] == false)
            .filter_map(|v| v["tag_name"].as_str()?.strip_prefix("desktop-v"))
        {
            if version_cmp(version, latest.as_deref().unwrap_or("0.0.0"))
                .is_some_and(|cmp| latest.is_none() || cmp.is_gt())
            {
                latest = Some(version.to_owned());
            }
        }
        if rows.len() < PAGE_SIZE {
            break;
        }
    }
    Some(match latest {
        Some(v) if version_cmp(&v, env!("CARGO_PKG_VERSION")).is_some_and(|cmp| cmp.is_gt()) => {
            Release::Available(v)
        }
        Some(_) => Release::Latest,
        None => Release::Unknown,
    })
}
fn query_release() -> Option<Release> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?
        .block_on(async {
            let client = reqwest::Client::builder()
                .user_agent("PiMate Desktop")
                .build()
                .ok()?;
            let query = desktop_release(async |page| {
                let mut response = client
                    .get("https://api.github.com/repos/phni3j9a/PiMate/releases")
                    .query(&[("per_page", PAGE_SIZE as u32), ("page", page)])
                    .send()
                    .await
                    .ok()?
                    .error_for_status()
                    .ok()?;
                let mut bytes = Vec::new();
                while let Some(part) = response.chunk().await.ok()? {
                    if bytes.len() + part.len() > 2_000_000 {
                        return None;
                    }
                    bytes.extend_from_slice(&part);
                }
                serde_json::from_slice(&bytes).ok()
            });
            tokio::time::timeout(std::time::Duration::from_secs(20), query)
                .await
                .ok()?
        })
}
#[derive(Default)]
pub(crate) struct Nav {
    pub(super) route: Route,
    pub(super) section: Section,
    pub(super) release: Release,
    pub(super) page: Option<Page>,
    pub(super) note: String,
    pub(super) pref_error: bool,
    pub(super) machine: super::machine::MachineData,
    pub(super) providers: super::providers::ProviderData,
    pub(super) github: super::github::Github,
    pub(super) initial_folder: Option<String>,
    pub(super) spawn_drafts: HashMap<String, super::new_pi::SpawnDraft>,
    pub(super) spawn: Option<super::new_pi::Fields>,
    pub(super) focus_new_pi: bool,
    pub(super) back: Route,
    pub(super) generation: Arc<()>,
    pub(super) scroll: ScrollHandle,
    pub(super) tasks: Vec<Task<()>>,
}
pub(crate) type Navigation = Entity<Nav>;
/// 設定のページ（設定・マシン詳細・ログイン）。この間はサイドバーが設定の項目に替わる。
pub(super) fn in_settings(route: &Route) -> bool {
    matches!(
        route,
        Route::Settings | Route::Machine(_) | Route::Providers(_)
    )
}
/// 見出しつきの枠（パネルと同じ面に 1px の縁）。
pub(super) fn group(title: impl Into<SharedString>, p: &Colors) -> Div {
    p.group()
        .gap(px(8.))
        .p(px(14.))
        .child(div().label(p).text_color(p.accent_ink).child(title.into()))
}
pub(super) fn section(title: impl Into<SharedString>, p: &Colors) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(div().f16().w6().text_color(p.ink).child(title.into()))
}
pub(super) fn setting_row(
    p: &Colors,
    title: impl Into<SharedString>,
    sub: impl Into<SharedString>,
) -> Div {
    div()
        .flex()
        .w_full()
        .min_w_0()
        .min_h(px(54.))
        .items_center()
        .gap(px(12.))
        .px(px(14.))
        .py(px(10.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().f13().w5().child(title.into()))
                .child(p.caption(sub)),
        )
}
fn theme_sample(dark: bool) -> Div {
    let c = Colors::new(dark);
    let bar = |width: f32| {
        div()
            .w(relative(width))
            .h(px(4.))
            .rounded(px(1.))
            .bg(c.ink4)
    };
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .gap(px(3.))
        .p(px(5.))
        .bg(c.base)
        .child(
            div()
                .w(relative(0.24))
                .pt(px(8.))
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(bar(1.))
                .child(bar(0.8))
                .child(bar(0.8)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .p(px(5.))
                .border_1()
                .border_color(c.line)
                .rounded(px(theme::R_CHIP))
                .bg(c.panel)
                .flex()
                .flex_col()
                .justify_end()
                .gap(px(3.))
                .child(bar(0.6))
                .child(bar(0.8))
                .child(
                    div()
                        .h(px(9.))
                        .rounded(px(2.))
                        .border_1()
                        .border_color(c.accent),
                ),
        )
}
pub(super) fn line() -> Div {
    div().flex().flex_wrap().items_center().gap(px(8.))
}
pub(super) fn link(id: &'static str, title: &'static str, url: &'static str) -> Button {
    Button::new(id)
        .label(title)
        .on_click(move |_, _, cx| cx.open_url(url))
}
impl Desktop {
    pub(super) fn init_navigation(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Navigation {
        let pref_error = self.pref_error;
        w.use_keyed_state("desktop-other-navigation", cx, |_, _| Nav {
            pref_error,
            ..Default::default()
        })
    }
    pub(super) fn palette(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let size = match self.state.settings.font_size {
            FontSize::Small => 14.,
            FontSize::Standard => 16.,
            FontSize::Large => 19.,
        };
        if self.size != size {
            self.size = size;
            if let Some(h) = &self.history {
                h.scroll.reset(h.scroll.item_count());
            }
        }
        let dark = match self.state.settings.appearance {
            Appearance::System => matches!(
                w.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
            Appearance::Dark => true,
            Appearance::Light => false,
        };
        if Theme::global(cx).mode.is_dark() != dark {
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                Some(w),
                cx,
            );
        }
        dark
    }
    pub(super) fn navigate(
        &mut self,
        n: &Navigation,
        route: Route,
        cx: &mut Context<Self>,
    ) -> bool {
        if n.read(cx).spawn.as_ref().is_some_and(|f| f.submitting)
            && n.read(cx)
                .page
                .as_ref()
                .is_some_and(|page| page.visible(self))
        {
            return false;
        }
        if matches!(route, Route::New(_)) {
            self.sidebar_open = false;
            self.context_menu = None;
        }
        if route != Route::Home {
            self.push_overlay(keys::Overlay::Route);
        }
        self.remember_spawn(n, cx);
        let previous = &n.read(cx).route;
        if previous != &route {
            self.clear_pair_success();
        }
        let back = match (&route, previous) {
            (Route::Providers(_), Route::Machine(_))
            | (Route::New(_), Route::First(_))
            | (Route::SetupPc, Route::Machine(_))
            | (Route::SetupPc, Route::Settings)
            | (Route::Tailscale, Route::Settings) => previous.clone(),
            (Route::Providers(id), Route::Providers(previous)) if id == previous => {
                n.read(cx).back.clone()
            }
            (Route::New(_), Route::New(_)) => n.read(cx).back.clone(),
            (Route::Tailscale, Route::SetupPc) if n.read(cx).section == Section::Add => {
                Route::Settings
            }
            (Route::SetupPc, _) => Route::Tailscale,
            _ => Route::Home,
        };
        self.row_action = None;
        // A New Pi form overlays Home; it owns its requests, not the conversation's inspector.
        match (previous, &route) {
            (Route::Home | Route::New(_), Route::New(_)) | (Route::New(_), Route::Home) => {
                self.state.sheet = None
            }
            _ => self.state.close_page(),
        }
        let generation = Arc::new(());
        let page = match &route {
            Route::New(id) => self.modal_machine(id, &generation),
            Route::Machine(id) | Route::Providers(id) => self.open_machine(id).ok(),
            _ => None,
        };
        n.update(cx, |s, _| {
            let section = if matches!(route, Route::Settings | Route::Tailscale | Route::SetupPc) {
                s.section
            } else {
                Section::default()
            };
            *s = Nav {
                section,
                focus_new_pi: matches!(route, Route::New(_)),
                route,
                generation,
                back,
                page,
                pref_error: s.pref_error,
                spawn_drafts: std::mem::take(&mut s.spawn_drafts),
                ..Default::default()
            }
        });
        cx.notify();
        true
    }
    pub(super) fn page_task<T: 'static, F: Future<Output = T> + 'static>(
        &self,
        n: &Navigation,
        w: &mut Window,
        cx: &mut Context<Self>,
        run: impl FnOnce(Page) -> F + 'static,
        done: impl FnOnce(&mut Desktop, &Navigation, T, &mut Window, &mut Context<Desktop>) + 'static,
    ) {
        let Some(page) = n.read(cx).page.clone().filter(|p| p.visible(self)) else {
            return;
        };
        let nav = n.downgrade();
        let task = cx.spawn_in(w, async move |app, cx| {
            let result = run(page.clone()).await;
            let _ = app.update_in(cx, |app, w, cx| {
                if page.visible(app)
                    && let Some(n) = nav.upgrade()
                {
                    done(app, &n, result, w, cx);
                    cx.notify();
                }
            });
        });
        n.update(cx, |s, _| s.tasks.push(task));
        cx.notify();
    }
    pub(super) fn nav_button(
        &self,
        n: &Navigation,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        r: Route,
        cx: &Context<Self>,
    ) -> Button {
        let n = n.clone();
        let id = id.into();
        Button::new(id.clone())
            .debug_selector(|| format!("nav-{id}"))
            .label(label)
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.navigate(&n, r.clone(), cx) {
                    this.sidebar_open = false;
                }
            }))
    }
    pub(super) fn host_label(&self, h: &Host) -> String {
        if self.hosts.iter().filter(|x| x.name == h.name).count() > 1 {
            format!("{} · {}", h.name, h.address)
        } else {
            h.name.clone()
        }
    }
    pub(super) fn new_route(&self) -> Route {
        Route::New(
            self.selected
                .as_ref()
                .map(|v| v.0.clone())
                .or_else(|| self.hosts.first().map(|h| h.id.clone()))
                .unwrap_or_default(),
        )
    }
    fn preference(
        &self,
        n: &Navigation,
        id: &'static str,
        apply: fn(&mut Settings),
        cx: &Context<Self>,
    ) -> Button {
        let n = n.clone();
        Button::new(id)
            .debug_selector(move || format!("pref-{id}"))
            .on_click(cx.listener(move |this, _, _, cx| {
                apply(&mut this.state.settings);
                let failed = this
                    .settings_path
                    .as_ref()
                    .is_none_or(|p| this.state.settings.save(p).is_err());
                n.update(cx, |s, _| s.pref_error = failed);
                cx.notify();
            }))
    }
    /// 設定の項目。設定を開いている間、サイドバーの Pi の一覧と入れ替わる（mock の `Settings`）。
    pub(super) fn settings_nav(&self, n: &Navigation, p: &Colors, cx: &Context<Self>) -> Div {
        let nav = n.read(cx);
        let label = |text: &'static str, top: f32| {
            div()
                .h(px(28.))
                .mt(px(top))
                .px(px(9.))
                .flex()
                .flex_none()
                .items_center()
                .label(p)
                .child(text)
        };
        let mut items = div()
            .id("settings-items")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .gap(px(2.))
            .px(px(10.))
            .child(label("アプリ", 4.));
        for (section, id, icon_name, title) in [
            (Section::Display, "display", "settings", "一般"),
            (Section::About, "about", "info", "情報"),
        ] {
            items = items.child(
                self.section_button(n, section, id, cx)
                    .lead(icon_name)
                    .label(title),
            );
        }
        items = items.child(label("マシン", 10.));
        for h in &self.hosts {
            let on = matches!(&nav.route, Route::Machine(id) | Route::Providers(id) if id == &h.id);
            let online = self
                .machines
                .get(&h.id)
                .is_some_and(|m| m.rows.get("host", "connection") == "connected");
            items = items.child(
                self.nav_button(
                    n,
                    SharedString::from(format!("settings-{}", h.id)),
                    self.host_label(h),
                    Route::Machine(h.id.clone()),
                    cx,
                )
                .nav()
                .lead("laptop")
                .selected(on)
                .child(p.pixel(if online { State::Done } else { State::Off })),
            );
        }
        items = items
            .child(
                self.section_button(n, Section::Add, "register-machine", cx)
                    .lead("plus")
                    .label("マシンを追加")
                    .text_color(p.accent_ink),
            )
            .child(
                div().px(px(9.)).py(px(8.)).child(
                    self.reload_button("settings-reload", "登録を読み直す", cx)
                        .muted()
                        .debug_selector(|| "settings-reload".into()),
                ),
            );
        div()
            .debug_selector(|| "settings-rail".into())
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(
                div().flex_none().pt(px(2.)).px(px(10.)).pb(px(8.)).child(
                    self.nav_button(n, "back", "設定", Route::Home, cx)
                        .nav()
                        .lead("arrowLeft")
                        .text_color(p.ink)
                        .w6()
                        .child(p.kbd(["esc"])),
                ),
            )
            .child(items)
            .child(
                div()
                    .h(px(44.))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .px(px(19.))
                    .f11()
                    .text_color(p.ink3)
                    .child(ui::mark(p, 14.))
                    .child(format!("PiMate {}", env!("CARGO_PKG_VERSION"))),
            )
    }
    /// 設定の中の 1 つの節へ移る項目。
    fn section_button(
        &self,
        n: &Navigation,
        section: Section,
        id: &'static str,
        cx: &Context<Self>,
    ) -> Button {
        let nav = n.read(cx);
        let n = n.clone();
        Button::new(id)
            .nav()
            .selected(nav.route == Route::Settings && section == nav.section)
            .debug_selector(move || format!("settings-{id}"))
            .on_click(cx.listener(move |app, _, _, cx| {
                app.sidebar_open = false;
                if n.read(cx).route != Route::Settings {
                    app.navigate(&n, Route::Settings, cx);
                }
                if n.read(cx).section != section {
                    app.clear_pair_success();
                }
                n.update(cx, |s, _| {
                    s.section = section;
                    s.note.clear();
                    s.scroll.scroll_to_top_of_item(0);
                });
                if section == Section::About && matches!(n.read(cx).release, Release::Idle) {
                    app.check_release(&n, cx);
                }
                cx.notify();
            }))
    }
    fn check_release(&self, n: &Navigation, cx: &mut Context<Self>) {
        let nav = n.clone();
        let generation = nav.read(cx).generation.clone();
        nav.update(cx, |s, _| s.release = Release::Checking);
        let query = cx
            .background_executor()
            .spawn(async { query_release().unwrap_or(Release::Unknown) });
        let task = cx.spawn(async move |app, cx| {
            let release = query.await;
            let _ = app.update(cx, |_, cx| {
                if Arc::ptr_eq(&generation, &nav.read(cx).generation) {
                    nav.update(cx, |s, _| s.release = release);
                    cx.notify();
                }
            });
        });
        n.update(cx, |s, _| s.tasks.push(task));
    }
    fn settings_view(&self, n: &Navigation, p: &Colors, cx: &Context<Self>) -> Div {
        let s = &self.state.settings;
        match n.read(cx).section {
            Section::Add => {
                section("マシンを追加", p)
                    .child(p.caption(
                        "PC の Pi で /pimate pair を実行し、ペアリングリンクをコピーします。",
                    ))
                    .child(
                        Button::new("add-paste")
                            .primary()
                            .label("リンクを貼り付ける")
                            .disabled(self.pairing)
                            .on_click(cx.listener(|app, _, _, cx| app.paste(cx))),
                    )
                    .child(self.nav_button(n, "setup", "接続方法", Route::Tailscale, cx))
            }
            Section::Display => {
                let mut themes = div().flex().gap(px(10.));
                for (id, label, kind, apply) in [
                    (
                        "system",
                        "システム",
                        Appearance::System,
                        (|s: &mut Settings| s.appearance = Appearance::System) as fn(&mut Settings),
                    ),
                    ("light", "ライト", Appearance::Light, |s| {
                        s.appearance = Appearance::Light
                    }),
                    ("dark", "ダーク", Appearance::Dark, |s| {
                        s.appearance = Appearance::Dark
                    }),
                ] {
                    let on = s.appearance == kind;
                    let preview = div()
                        .flex()
                        .w_full()
                        .h(px(72.))
                        .overflow_hidden()
                        .rounded(px(theme::R_CONTROL))
                        .when(kind != Appearance::Dark, |d| d.child(theme_sample(false)))
                        .when(kind != Appearance::Light, |d| d.child(theme_sample(true)));
                    themes = themes.child(
                        self.preference(n, id, apply, cx)
                            .bare()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .items_start()
                            .gap(px(8.))
                            .p(px(6.))
                            .rounded(px(theme::R_CARD))
                            .border_1()
                            .border_color(if on { p.accent } else { p.line })
                            .child(preview)
                            .child(line().px(px(4.)).pb(px(2.)).child(p.radio(on)).child(label)),
                    );
                }
                let mut sizes = line()
                    .gap(px(2.))
                    .rounded(px(theme::R_CONTROL))
                    .p(px(2.))
                    .bg(p.sunken);
                for (id, label, size, apply) in [
                    (
                        "small",
                        "小",
                        FontSize::Small,
                        (|s: &mut Settings| s.font_size = FontSize::Small) as fn(&mut Settings),
                    ),
                    ("standard", "標準", FontSize::Standard, |s| {
                        s.font_size = FontSize::Standard
                    }),
                    ("large", "大", FontSize::Large, |s| {
                        s.font_size = FontSize::Large
                    }),
                ] {
                    sizes = sizes.child(
                        self.preference(n, id, apply, cx)
                            .quiet()
                            .small()
                            .label(label)
                            .when(s.font_size == size, |b| b.bg(p.panel).w6()),
                    );
                }
                let nav = n.clone();
                let send = p.segment(
                    "send-key",
                    ["↩ で送信".to_string(), format!("{} ↩ で送信", ui::MOD)],
                    usize::from(self.ctrl_enter),
                    {
                        let app = cx.weak_entity();
                        move |i, _, cx| {
                            let _ = app.update(cx, |this, cx| {
                                this.ctrl_enter = i == 1;
                                let failed = this.settings_path.as_ref().is_none_or(|p| {
                                    state::save_send_key(p, this.ctrl_enter).is_err()
                                });
                                nav.update(cx, |s, _| s.pref_error = failed);
                                cx.notify();
                            });
                        }
                    },
                );
                div()
                    .flex()
                    .flex_col()
                    .gap(px(26.))
                    .child(
                        section("表示", p).child(themes).child(
                            p.group().child(
                                setting_row(
                                    p,
                                    "文字サイズ",
                                    "会話と画面の文字の大きさを変えます。",
                                )
                                .child(sizes),
                            ),
                        ),
                    )
                    .child(
                        section("キーボード", p).child(
                            p.group()
                                .child(setting_row(p, "送信のキー", "日本語の変換中の ↩ は確定だけで、送信しません。").child(send))
                                .child(p.separator())
                                .child(
                                    Button::new("shortcut-list")
                                        .row()
                                        .px(px(14.))
                                        .h(px(44.))
                                        .label("ショートカットの一覧")
                                        .child(p.kbd([ui::MOD, "/"]))
                                        .child(icon("chevRight", 14., p.ink4))
                                        .on_click(cx.listener(|app, _, w, cx| {
                                            app.open_palette(true, w, cx)
                                        })),
                                ),
                        ),
                    )
                    .child(
                        section("新しい Pi の既定", p).child(
                            p.group().child(
                                self.preference(n, "ask", |s| s.ask_tool = !s.ask_tool, cx)
                                    .row()
                                    .child(
                                        setting_row(p, "質問ツール　pimate_ask", "Pi が選択肢つきの質問を出せるようにします。起動するときにも切り替えられます。").child(p.switch(s.ask_tool)),
                                    ),
                            ),
                        ),
                    )
                    .child(
                        section("要対応の知らせ方", p).child(
                            p.group().child(
                                line()
                                    .flex_nowrap()
                                    .px(px(14.))
                                    .child(p.pixel(State::Wait))
                                    .child(setting_row(p, "ウィンドウのタイトルとサイドバーに出します", "入力待ちと失敗の件数を表示します。OS の通知は出しません。")),
                            ),
                        ),
                    )
            }
            Section::About => section("情報", p)
                .child(
                    line()
                        .child(icon("pimate-mark", 24., p.ink))
                        .child(format!("PiMate Desktop　{}", env!("CARGO_PKG_VERSION"))),
                )
                .child({
                    let nav = n.clone();
                    match &n.read(cx).release {
                        Release::Available(v) => {
                            let url = format!(
                                "https://github.com/phni3j9a/PiMate/releases/tag/desktop-v{v}"
                            );
                            line().child(
                                Button::new("release-page")
                                    .label(format!("{v} に更新できます ↗"))
                                    .on_click(move |_, _, cx| cx.open_url(&url)),
                            )
                        }
                        Release::Checking => line().child(p.caption("公開版を確認中…")),
                        Release::Latest => line().child(p.caption("最新です")),
                        _ => line()
                            .child(p.caption("公開版を確認できませんでした"))
                            .child(Button::new("release-retry").label("再確認").on_click(
                                cx.listener(move |app, _, _, cx| {
                                    app.check_release(&nav, cx);
                                    cx.notify();
                                }),
                            )),
                    }
                })
                .child(
                    line()
                        .child(
                            link("repo", "GitHub ↗", "https://github.com/phni3j9a/PiMate")
                                .child(icon("github-mark", 16., p.ink)),
                        )
                        .child(link(
                            "bug",
                            "不具合を報告 ↗",
                            "https://github.com/phni3j9a/PiMate/issues/new",
                        )),
                ),
        }
    }
    /// 会話パネルを置き換えるページ。知らせはヘッダーの下に出す。
    pub(super) fn other_panel(
        &mut self,
        n: &Navigation,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let r = n.read(cx).route.clone();
        let (title, body) = match &r {
            Route::Home => return None,
            Route::Providers(id) => (
                "プロバイダーのログイン",
                self.providers_view(n, p, id, w, cx),
            ),
            Route::Machine(id) => ("マシン詳細", self.machine_view(n, p, id, w, cx)),
            Route::New(id) => ("新しい Pi", self.new_pi(n, p, id, w, cx)),
            Route::Settings => (
                match n.read(cx).section {
                    Section::Add => "マシンを追加",
                    Section::Display => "一般",
                    Section::About => "情報",
                },
                self.settings_view(n, p, cx),
            ),
            Route::First(id) => ("最初の Pi", self.first_step(n, p, id, cx)),
            Route::Tailscale => ("Tailscale でつなぐ", self.guide(n, p, false, cx)),
            Route::SetupPc => ("PC に PiMate を入れる", self.guide(n, p, true, cx)),
        };
        let settings = in_settings(&r);
        let back = n.read(cx).back.clone();
        let back = self
            .nav_button(n, "back", "戻る", back, cx)
            .quiet()
            .small()
            .disabled(
                n.read(cx).spawn.as_ref().is_some_and(|f| f.submitting)
                    && n.read(cx)
                        .page
                        .as_ref()
                        .is_some_and(|page| page.visible(self)),
            );
        let machine_name = if let Route::Machine(id) = &r {
            self.hosts
                .iter()
                .find(|h| &h.id == id)
                .map(|h| self.host_label(h))
        } else {
            None
        };
        let header = self
            .panel_header("page-header", p, w, cx)
            .child(p.title(machine_name.clone().unwrap_or_else(|| title.to_owned())))
            .when(machine_name.is_some(), |d| d.child(p.caption("マシン")))
            .child(div().flex_1())
            .when(!settings || matches!(r, Route::Providers(_)), |d| {
                d.child(back)
            })
            .children(ui::window_controls(p, w));
        let scroll = n.read(cx).scroll.clone();
        let footer = self.spawn_footer(n, p, w, cx);
        let body = div()
            .mx_auto()
            .w_full()
            .max_w(px(if matches!(r, Route::First(_)) {
                528.
            } else {
                688.
            }))
            .px(px(24.))
            .py(px(28.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .when(n.read(cx).pref_error, |v| {
                v.child(p.caption("設定ファイルを読み書きできません。この起動中のみ反映します。"))
            })
            .when(
                footer.is_none()
                    && !n.read(cx).note.is_empty()
                    && n.read(cx)
                        .page
                        .as_ref()
                        .is_none_or(|page| page.visible(self)),
                |v| {
                    v.child(
                        p.card()
                            .px(px(12.))
                            .py(px(8.))
                            .f12()
                            .text_color(p.ink2)
                            .child(n.read(cx).note.clone()),
                    )
                },
            )
            .child(body);
        let content = div()
            .id("other-scroll")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .when(matches!(r, Route::First(_)), |d| d.flex().flex_col())
            .child(body.my_auto().flex_none());
        Some(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .child(header)
                .children(
                    self.registration_notice(p, cx)
                        .map(|n| n.mx(px(16.)).mt(px(10.))),
                )
                .child(
                    div()
                        .min_w_0()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .child(content)
                        .vertical_scrollbar(&scroll),
                )
                .children(footer),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{FontSize, Release, desktop_release, version_cmp};
    use std::cmp::Ordering::*;
    #[test]
    fn release_numbers_compare_only_stable_triples() {
        for (latest, current, expected) in [
            ("1.10.0", "1.9.99", Some(Greater)),
            ("1.02.0", "1.2.0", Some(Equal)),
            ("0.2.0", "0.3.0", Some(Less)),
            ("0.2.1-beta", "0.1.0", None),
            ("", "1.0.0", None),
            ("1.0.1", "dev", None),
        ] {
            assert_eq!(version_cmp(latest, current), expected);
        }
    }
    #[tokio::test]
    async fn newest_desktop_release_can_be_on_a_later_page() {
        let other = serde_json::json!({"tag_name":"app-v999.9.9","draft":false,"prerelease":false});
        let stable =
            |tag: &str| serde_json::json!({"tag_name":tag,"draft":false,"prerelease":false});
        let mut first = vec![other; super::PAGE_SIZE];
        assert!(matches!(
            desktop_release(async |_| Some(vec![first[0].clone(), stable("desktop-v1.0.0-beta")]))
                .await,
            Some(Release::Unknown)
        ));
        first[0] = stable("desktop-v0.0.1");
        let mut second = vec![stable("desktop-v999.1.0"), stable("desktop-v999.2.0")];
        second[1]["draft"] = true.into();
        let release = desktop_release(async |p| match p {
            1 => Some(first.clone()),
            2 => Some(second.clone()),
            _ => panic!("unexpected page"),
        })
        .await;
        assert!(matches!(release,Some(Release::Available(v)) if v=="999.1.0"));
        assert!(
            desktop_release(async |p| (p == 1).then(|| first.clone()))
                .await
                .is_none()
        );
        assert!(matches!(
            desktop_release(async |_| Some(vec![stable("desktop-v0.0.1")])).await,
            Some(Release::Latest)
        ));
    }
    #[gpui::test]
    fn refreshing_providers_preserves_both_return_paths(cx: &mut gpui::TestAppContext) {
        use super::Route;
        let (app, w, _socket) = super::super::tests::open_chat(cx);
        w.update(|_, cx| super::super::keys::init(cx));
        let machine = Route::Machine("fixture".into());
        let login = Route::Providers("fixture".into());
        for escape in [false, true] {
            app.update(w, |d, cx| {
                let n = d.navigation.clone().unwrap();
                d.navigate(&n, machine.clone(), cx);
                d.navigate(&n, login.clone(), cx);
                d.navigate(&n, login.clone(), cx);
            });
            w.run_until_parked();
            if escape {
                w.simulate_keystrokes("escape");
            } else {
                let pos = w.debug_bounds("nav-back").unwrap().center();
                w.simulate_click(pos, Default::default());
            }
            w.run_until_parked();
            assert!(
                app.read_with(w, |d, cx| d.navigation.as_ref().unwrap().read(cx).route
                    == machine)
            );
        }
    }
    #[gpui::test]
    fn additional_pairing_success_is_visible_until_leaving_the_form(cx: &mut gpui::TestAppContext) {
        let (app, w, _socket) = super::super::tests::open_chat(cx);
        for id in ["nav-settings", "settings-register-machine"] {
            let pos = w.debug_bounds(id).unwrap().center();
            w.simulate_click(pos, Default::default());
            w.run_until_parked();
        }
        app.update(w, |d, cx| d.finish_pair(Ok(d.hosts[0].clone()), false, cx));
        w.run_until_parked();
        assert!(w.debug_bounds("registration-notice").is_some());
        for id in ["settings-display", "settings-register-machine"] {
            let pos = w.debug_bounds(id).unwrap().center();
            w.simulate_click(pos, Default::default());
            w.run_until_parked();
            app.update(w, |d, cx| {
                assert!(d.registration_notice(&super::Colors::of(cx), cx).is_none())
            });
        }
    }
    #[gpui::test]
    fn connection_guide_returns_to_add_machine(cx: &mut gpui::TestAppContext) {
        let (app, w, _socket) = super::super::tests::open_chat(cx);
        for id in [
            "nav-settings",
            "settings-register-machine",
            "nav-setup",
            "nav-guide-next",
            "nav-back",
            "nav-back",
        ] {
            let at = w.debug_bounds(id).unwrap().center();
            w.simulate_click(at, Default::default());
            w.run_until_parked();
        }
        app.read_with(w, |d, cx| {
            let nav = d.navigation.as_ref().unwrap().read(cx);
            assert!(nav.route == super::Route::Settings && nav.section == super::Section::Add);
        });
    }
    #[gpui::test]
    fn settings_click_changes_text_not_layout(cx: &mut gpui::TestAppContext) {
        let (desktop, w, _socket) = super::super::tests::open_chat(cx);
        let click = |w: &mut gpui::VisualTestContext, id| {
            let pos = w.debug_bounds(id).unwrap().center();
            w.simulate_click(pos, Default::default());
            w.run_until_parked();
        };
        click(w, "nav-settings");
        click(w, "pref-small");
        let metrics = |w: &mut gpui::VisualTestContext| {
            (
                w.debug_bounds("sidebar").unwrap().size.width,
                w.debug_bounds("settings-rail").unwrap().size.width,
                w.update(|w, _| {
                    (
                        w.rem_size(),
                        w.text_style().font_size.to_pixels(w.rem_size()),
                    )
                }),
            )
        };
        let small = metrics(w);
        click(w, "pref-large");
        let large = metrics(w);
        assert_eq!((small.0, small.1, small.2.0), (large.0, large.1, large.2.0));
        assert!(large.2.1 > small.2.1);
        desktop.read_with(w, |d, _| {
            assert!(d.state.settings.font_size == FontSize::Large)
        });
    }
}
