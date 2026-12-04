//! デザイントークン。値の正本は docs/design/desktop/src/tokens.mjs（ライト＝Paper、ダーク＝Ink）。
//! 画面のコードでは色・角丸・影・文字の大きさを直接書かず、ここの役割名で参照する。
//! 部品は `ui.rs`、使い方は apps/desktop/UI.md。
use super::*;

pub(super) const FONT_UI: &str = "Inter";
pub(super) const FONT_MONO: &str = "JetBrains Mono";
/// Inter・JetBrains Mono にない文字（日本語）を任せる OS のフォント。先頭から探す。
/// Linux は vendor/gpui の text_system がこの順で選ぶ（PATCH.md「フォントのフォールバック」）。
pub(super) const FONT_FALLBACKS: &[&str] = &[
    "Noto Sans CJK JP",
    "Noto Sans JP",
    "Hiragino Sans",
    "IPAexGothic",
    "IPAGothic",
    "VL Gothic",
    "TakaoGothic",
];

// 寸法（px）。tokens.mjs の SIZE。
pub(super) const SIDEBAR: f32 = 272.;
pub(super) const SIDEBAR_RANGE: (f32, f32) = (232., 360.);
pub(crate) const INSPECTOR: f32 = 464.;
pub(super) const INSPECTOR_RANGE: (f32, f32) = (380., 720.);
/// ベースとパネルの間・パネル同士の間。ドラッグの持ち手でもある。
pub(super) const GUTTER: f32 = 8.;
/// 会話の列の最大幅。
pub(super) const COLUMN: f32 = 760.;
pub(super) const HEADER: f32 = 48.;
// 角丸。カプセル型は使わない。
pub(super) const R_PANEL: f32 = 10.;
pub(super) const R_CARD: f32 = 10.;
pub(super) const R_ROW: f32 = 8.;
pub(super) const R_CONTROL: f32 = 6.;
pub(super) const R_CHIP: f32 = 4.;
pub(super) const R_DIALOG: f32 = 12.;
/// 入力欄（css.mjs の composer）。
pub(super) const R_COMPOSER: f32 = 12.;

/// ウィンドウの幅ごとの並べ方（README「並べ方」）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Layout {
    /// 1080px 以上: サイドバー＋会話＋右ペイン。
    Wide,
    /// 760〜1079px: サイドバー＋会話。右ペインは重ねる。
    Medium,
    /// 760px 未満: 会話だけ。サイドバーは重ねて出す。
    Narrow,
}
impl Layout {
    pub(super) fn of(width: Pixels) -> Self {
        if width >= px(1080.) {
            Self::Wide
        } else if width >= px(760.) {
            Self::Medium
        } else {
            Self::Narrow
        }
    }
}

/// 色（役割名は tokens.mjs と同じ）と、描画のたびに変わる 2 つの状態。
/// `Desktop::render` が毎回作って `cx` の Global にも置く（`Colors::of(cx)`）。
#[derive(Clone, Copy, PartialEq)]
#[allow(dead_code)] // 差分・コードの色などは段階2以降の画面で使う。
pub(super) struct Colors {
    pub dark: bool,
    /// キーボードで動かしている間だけ true。フォーカスの枠はこのときだけ出す。
    pub keyboard_focus: bool,
    // 面
    /// ウィンドウとサイドバー。
    pub base: Hsla,
    /// 会話・右ペイン・浮く面。
    pub panel: Hsla,
    /// パネル上のカード（コード・出力・質問）。
    pub raised: Hsla,
    /// くぼみ（セグメントの溝・kbd・メーターの空）。
    pub sunken: Hsla,
    pub line: Hsla,
    pub line_strong: Hsla,
    pub hover_base: Hsla,
    pub hover_panel: Hsla,
    /// サイドバーの選択（白い札）。
    pub sel_base: Hsla,
    /// パネルの中の選択（青みの面）。
    pub sel_panel: Hsla,
    // 文字
    pub ink: Hsla,
    pub ink2: Hsla,
    pub ink3: Hsla,
    /// 記号・無効。文字には使わない。
    pub ink4: Hsla,
    // アクセント（Pi Blue）
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub on_accent: Hsla,
    pub accent_ink: Hsla,
    pub accent_soft: Hsla,
    pub accent_line: Hsla,
    // 状態。印は run/idle/wait/fail、文字は *_ink。
    pub run: Hsla,
    pub idle: Hsla,
    pub wait: Hsla,
    pub wait_ink: Hsla,
    pub wait_soft: Hsla,
    pub wait_line: Hsla,
    pub fail: Hsla,
    pub fail_ink: Hsla,
    pub fail_soft: Hsla,
    pub fail_line: Hsla,
    // 差分（追加＝青、削除＝コーラル）
    pub add_bg: Hsla,
    pub add_ink: Hsla,
    pub add_hl: Hsla,
    pub add_bar: Hsla,
    pub del_bg: Hsla,
    pub del_ink: Hsla,
    pub del_hl: Hsla,
    pub del_bar: Hsla,
    // コードの色
    pub syn_kw: Hsla,
    pub syn_str: Hsla,
    pub syn_num: Hsla,
    pub syn_com: Hsla,
    pub syn_fn: Hsla,
    /// ダイアログの背景を暗くする覆い。
    pub scrim: Hsla,
    // マーク
    pub mark_blue: Hsla,
    pub mark_coral: Hsla,
    pub mark_yellow: Hsla,
}
impl Global for Colors {}
impl Colors {
    pub(super) fn new(dark: bool) -> Self {
        let c = |light: u32, d: u32| -> Hsla { rgb(if dark { d } else { light }).into() };
        Self {
            dark,
            keyboard_focus: false,
            base: c(0xF0F1F3, 0x0C0E12),
            panel: c(0xFFFFFF, 0x14171C),
            raised: c(0xF6F7F9, 0x1A1E25),
            sunken: c(0xECEEF1, 0x0F1216),
            line: c(0xE3E5E9, 0x242830),
            line_strong: c(0xD2D6DC, 0x323743),
            hover_base: c(0xE5E7EB, 0x171A20),
            hover_panel: c(0xF1F2F5, 0x1B1F26),
            sel_base: c(0xFFFFFF, 0x1C2028),
            sel_panel: c(0xEAF2F8, 0x152535),
            ink: c(0x14171C, 0xE9ECF1),
            ink2: c(0x48505C, 0xAEB5C0),
            ink3: c(0x5C6470, 0x858D9A),
            ink4: c(0xA2A9B4, 0x535A66),
            accent: c(0x156FA8, 0x3D9FF2),
            accent_hover: c(0x0F6299, 0x5AAEF5),
            on_accent: c(0xFFFFFF, 0x04121F),
            accent_ink: c(0x0E5E92, 0x72BDF8),
            accent_soft: c(0xE7F1F8, 0x11263A),
            accent_line: c(0xBCD7E9, 0x1F4463),
            run: c(0x2389D7, 0x3D9FF2),
            idle: c(0xA9B0BA, 0x4E5561),
            wait: c(0xE0A01A, 0xF2BE3E),
            wait_ink: c(0x85560A, 0xF3C75C),
            wait_soft: c(0xFCF4E0, 0x2B2410),
            wait_line: c(0xEDD59B, 0x51421A),
            fail: c(0xE4604E, 0xF5786A),
            fail_ink: c(0xAD3829, 0xFF968A),
            fail_soft: c(0xFDEEEB, 0x311A19),
            fail_line: c(0xF2C6BF, 0x5A2C29),
            add_bg: c(0xEAF3FB, 0x10273A),
            add_ink: c(0x0E5A8C, 0xA3D3F8),
            add_hl: c(0xC4DDF2, 0x1B4667),
            add_bar: c(0x5BA6DE, 0x3D9FF2),
            del_bg: c(0xFDEFEC, 0x321C1B),
            del_ink: c(0xA5382A, 0xFFB0A6),
            del_hl: c(0xF8D2CB, 0x5C2B28),
            del_bar: c(0xEC8E81, 0xF5786A),
            syn_kw: c(0x0E5E92, 0x72BDF8),
            syn_str: c(0x85560A, 0xF3C75C),
            syn_num: c(0xAD3829, 0xFF968A),
            syn_com: c(0x5C6470, 0x8C94A1),
            syn_fn: c(0x14171C, 0xE9ECF1),
            scrim: if dark {
                gpui::black().opacity(0.56)
            } else {
                Hsla::from(rgb(0x11151C)).opacity(0.36)
            },
            mark_blue: c(0x4C93BC, 0x329DFD),
            mark_coral: c(0xF38C7B, 0xFC7466),
            mark_yellow: c(0xF5C15E, 0xFDCA3D),
        }
    }
    /// いまのテーマ。部品（`Button` など）が描くときに読む。試験で未設定ならライト。
    pub(super) fn of(cx: &App) -> Self {
        cx.try_global::<Self>()
            .copied()
            .unwrap_or_else(|| Self::new(false))
    }
    /// 押している間の面。ホバーより一段濃い。
    pub(super) fn press(&self, on_base: bool) -> Hsla {
        if on_base { self.line_strong } else { self.line }
    }
    pub(super) fn hover(&self, on_base: bool) -> Hsla {
        if on_base {
            self.hover_base
        } else {
            self.hover_panel
        }
    }

    // ── 影（tokens.mjs の shadow*）。浮く面だけに使う。CSS と逆順（後のものが上）。──
    fn tint(&self, light: f32, dark: f32) -> Hsla {
        if self.dark {
            gpui::white().opacity(dark)
        } else {
            Hsla::from(rgb(0x111827)).opacity(light)
        }
    }
    fn drop(&self, y: f32, blur: f32, light: f32, dark: f32) -> BoxShadow {
        BoxShadow {
            color: if self.dark {
                gpui::black().opacity(dark)
            } else {
                Hsla::from(rgb(0x111827)).opacity(light)
            },
            offset: point(px(0.), px(y)),
            // GPUI のぼかしは標準偏差、CSS はその 2 倍。
            blur_radius: px(blur / 2.),
            spread_radius: px(0.),
        }
    }
    /// パネル: 縁の 1px。
    pub(super) fn shadow_panel(&self) -> Vec<BoxShadow> {
        if self.dark {
            vec![edge(1., self.tint(0., 0.06))]
        } else {
            vec![self.drop(1., 2., 0.04, 0.), edge(1., self.tint(0.07, 0.))]
        }
    }
    /// 入力欄・パネル上のカード: 弱い影。
    pub(super) fn shadow_card(&self) -> Vec<BoxShadow> {
        if self.dark {
            vec![self.drop(2., 8., 0., 0.30), edge(1., self.tint(0., 0.08))]
        } else {
            vec![
                self.drop(4., 12., 0.04, 0.),
                self.drop(1., 2., 0.05, 0.),
                edge(1., self.tint(0.08, 0.)),
            ]
        }
    }
    /// メニュー・ポップオーバー。
    pub(super) fn shadow_pop(&self) -> Vec<BoxShadow> {
        if self.dark {
            vec![
                self.drop(16., 40., 0., 0.50),
                self.drop(4., 12., 0., 0.36),
                edge(1., self.tint(0., 0.10)),
            ]
        } else {
            vec![
                self.drop(12., 32., 0.14, 0.),
                self.drop(2., 6., 0.06, 0.),
                edge(1., self.tint(0.09, 0.)),
            ]
        }
    }
    /// ダイアログ・パレット・重ねたペイン。
    pub(super) fn shadow_dialog(&self) -> Vec<BoxShadow> {
        if self.dark {
            vec![
                self.drop(40., 88., 0., 0.60),
                self.drop(12., 28., 0., 0.45),
                edge(1., self.tint(0., 0.10)),
            ]
        } else {
            vec![
                self.drop(32., 72., 0.24, 0.),
                self.drop(8., 20., 0.10, 0.),
                edge(1., self.tint(0.09, 0.)),
            ]
        }
    }
    /// キーボードのフォーカス枠: 面の色 2px を空けてアクセント 2px。
    pub(super) fn shadow_focus(&self) -> Vec<BoxShadow> {
        vec![edge(4., self.accent), edge(2., self.panel)]
    }
    /// 入力中の欄: アクセントの縁の外に淡い 3px。
    pub(super) fn shadow_field_focus(&self) -> Vec<BoxShadow> {
        vec![edge(
            3.,
            self.accent.opacity(if self.dark { 0.28 } else { 0.20 }),
        )]
    }
}
/// 要素の外側に付ける幅 `width` の縁（CSS の `0 0 0 Npx`）。
/// GPUI の影はぼかし 0 だと描かれないので、ごく小さいぼかしを付ける。
pub(super) fn edge(width: f32, color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.25),
        spread_radius: px(width),
    }
}

/// 文字の大きさ・行の高さ・太さ。名前は css.mjs のクラス（f13・w5・mono）と同じ。
/// 行の高さは文字に対する比で持つので、設定の「文字サイズ」で一緒に伸び縮みする。
#[allow(dead_code)] // 使っていない大きさは段階2以降の画面で使う。
pub(super) trait Type: Styled + Sized {
    fn f(self, size: f32, line: f32) -> Self {
        self.text_size(px(size)).line_height(relative(line / size))
    }
    fn f10(self) -> Self {
        self.f(10., 14.)
    }
    /// ラベル・時刻・件数。
    fn f11(self) -> Self {
        self.f(11., 16.)
    }
    /// 補足・小さいボタン。
    fn f12(self) -> Self {
        self.f(12., 18.)
    }
    /// UI の標準（一覧・ボタン・メニュー）。
    fn f13(self) -> Self {
        self.f(13., 20.)
    }
    /// パネルのタイトル。
    fn f14(self) -> Self {
        self.f(14., 20.)
    }
    /// ダイアログの見出し。
    fn f15(self) -> Self {
        self.f(15., 22.)
    }
    fn f16(self) -> Self {
        self.f(16., 24.)
    }
    /// ページの見出し。
    fn f20(self) -> Self {
        self.f(20., 28.)
    }
    /// 読む文（Pi の回答と自分の発言）。字詰めはしない。
    fn prose(mut self) -> Self {
        self.text_style()
            .get_or_insert_with(Default::default)
            .font_features = Some(FontFeatures(Arc::new(vec![("palt".into(), 0)])));
        self.f(14., 24.)
    }
    /// 機械の言葉（パス・コマンド・件数・経過時間・キー・モデルの ID）。合字は使わない。
    fn mono(mut self) -> Self {
        let text = self.text_style().get_or_insert_with(Default::default);
        text.font_family = Some(FONT_MONO.into());
        text.font_features = Some(FontFeatures(Arc::new(vec![
            ("palt".into(), 0),
            ("calt".into(), 0),
        ])));
        self
    }
    fn w4(self) -> Self {
        self.font_weight(FontWeight::NORMAL)
    }
    fn w5(self) -> Self {
        self.font_weight(FontWeight::MEDIUM)
    }
    fn w6(self) -> Self {
        self.font_weight(FontWeight::SEMIBOLD)
    }
    fn w7(self) -> Self {
        self.font_weight(FontWeight::BOLD)
    }
    /// グループ名・欄の名前（11px・600・弱い文字）。
    fn label(self, p: &Colors) -> Self {
        self.f11().w6().text_color(p.ink3)
    }
}
impl<T: Styled> Type for T {}

/// UI の文字: Inter 13px／行 20px、日本語は字詰め（palt）。ウィンドウの根に一度だけ付ける。
pub(super) fn ui_font() -> Font {
    Font {
        family: FONT_UI.into(),
        features: FontFeatures(Arc::new(vec![("palt".into(), 1)])),
        fallbacks: Some(FontFallbacks::from_fonts(
            FONT_FALLBACKS.iter().map(|s| (*s).into()).collect(),
        )),
        weight: FontWeight::NORMAL,
        style: FontStyle::Normal,
    }
}

/// 同梱フォントを登録する（起動時に 1 回）。置き場所とライセンスは assets/fonts/。
pub(crate) fn register_fonts(cx: &mut App) {
    macro_rules! font {
        ($($name:literal),*) => {
            vec![$(std::borrow::Cow::Borrowed(
                include_bytes!(concat!("../../assets/fonts/", $name, ".ttf")).as_slice(),
            )),*]
        };
    }
    cx.text_system()
        .add_fonts(font![
            "Inter-Regular",
            "Inter-Medium",
            "Inter-SemiBold",
            "Inter-Bold",
            "JetBrainsMono-Regular",
            "JetBrainsMono-Medium",
            "JetBrainsMono-Bold"
        ])
        .expect("register bundled fonts");
}

/// gpui-component の部品（Input・メニュー・確認ダイアログ・スクロールバー）の既定の色・角丸・フォントを
/// トークンに合わせる。`Theme::change` が既定値へ戻すので、ずれていたら描画の前に掛け直す。
pub(super) fn sync_component_theme(p: &Colors, cx: &mut App) {
    use gpui_component::Theme;
    let t = Theme::global(cx);
    if t.font_family == FONT_UI && t.background == p.panel && t.ring == p.accent {
        return;
    }
    let t = Theme::global_mut(cx);
    t.font_family = FONT_UI.into();
    t.mono_font_family = FONT_MONO.into();
    t.mono_font_size = px(12.);
    t.radius = px(R_CONTROL);
    t.radius_lg = px(R_DIALOG);
    t.shadow = false;
    t.background = p.panel;
    t.foreground = p.ink;
    t.border = p.line;
    t.input = p.line_strong;
    t.ring = p.accent;
    t.caret = p.accent;
    t.selection = p.accent.opacity(if p.dark { 0.36 } else { 0.22 });
    t.muted = p.raised;
    t.muted_foreground = p.ink3;
    t.popover = p.panel;
    t.popover_foreground = p.ink;
    t.accent = p.hover_panel;
    t.accent_foreground = p.ink;
    t.primary = p.accent;
    t.primary_hover = p.accent_hover;
    t.primary_active = p.accent_hover;
    t.primary_foreground = p.on_accent;
    t.secondary = p.sunken;
    t.secondary_hover = p.hover_panel;
    t.secondary_active = p.line;
    t.secondary_foreground = p.ink;
    t.danger = p.fail_ink;
    t.danger_hover = p.fail_ink;
    t.danger_active = p.fail_ink;
    t.danger_foreground = p.panel;
    t.link = p.accent_ink;
    t.link_hover = p.accent_ink;
    t.link_active = p.accent_ink;
    t.list = p.panel;
    t.list_hover = p.hover_panel;
    t.list_active = p.sel_panel;
    t.list_active_border = p.accent;
    t.scrollbar = gpui::transparent_black();
    t.scrollbar_thumb = p.ink4.opacity(0.5);
    t.scrollbar_thumb_hover = p.ink3.opacity(0.7);
    t.switch = p.line_strong;
    t.title_bar = p.base;
    t.title_bar_border = p.base;
    t.window_border = p.line_strong;
    t.overlay = p.scrim;
}

#[cfg(test)]
mod tests {
    use super::{Colors, Layout};
    use gpui::{Hsla, Rgba, px};
    #[test]
    fn layout_breaks_at_1080_and_760() {
        for (width, layout) in [
            (1280., Layout::Wide),
            (1080., Layout::Wide),
            (1079., Layout::Medium),
            (760., Layout::Medium),
            (759., Layout::Narrow),
            (480., Layout::Narrow),
        ] {
            assert_eq!(Layout::of(px(width)), layout, "{width}");
        }
    }
    /// tokens.mjs の PAIRS と同じ検査: 文字と背景の組み合わせは 4.5:1 以上。
    #[test]
    fn text_on_its_surfaces_keeps_contrast() {
        fn lum(c: Hsla) -> f32 {
            let c = Rgba::from(c);
            let f = |v: f32| {
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
        }
        for dark in [false, true] {
            let p = Colors::new(dark);
            for (name, fg, bg) in [
                ("ink/panel", p.ink, p.panel),
                ("ink/base", p.ink, p.base),
                ("ink2/panel", p.ink2, p.panel),
                ("line number/add", p.ink2, p.add_bg),
                ("line number/del", p.ink2, p.del_bg),
                ("line number/selected", p.ink2, p.sel_panel),
                ("ink2/base", p.ink2, p.base),
                ("ink3/panel", p.ink3, p.panel),
                ("ink3/base", p.ink3, p.base),
                ("ink3/hover_base", p.ink3, p.hover_base),
                ("ink3/sunken", p.ink3, p.sunken),
                ("on_accent/accent", p.on_accent, p.accent),
                ("accent_ink/accent_soft", p.accent_ink, p.accent_soft),
                ("wait_ink/wait_soft", p.wait_ink, p.wait_soft),
                ("wait_ink/base", p.wait_ink, p.base),
                ("fail_ink/fail_soft", p.fail_ink, p.fail_soft),
                ("fail_ink/base", p.fail_ink, p.base),
                ("add_ink/add_bg", p.add_ink, p.add_bg),
                ("del_ink/del_bg", p.del_ink, p.del_bg),
            ] {
                let (a, b) = (lum(fg), lum(bg));
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(ratio >= 4.5, "{name} dark={dark}: {ratio:.2}");
            }
        }
    }
}
