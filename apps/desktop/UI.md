# デスクトップの共通部品（v2）

画面は [docs/design/desktop](../../docs/design/desktop/README.md) のモックに合わせて作ります。色・寸法・文字・部品はここに書いたものだけを使い、画面のコードに色や角丸を直接書きません。

- **トークン:** `src/screen/theme.rs`（値の正本は `docs/design/desktop/src/tokens.mjs`）
- **部品:** `src/screen/ui.rs`、アイコンは `src/screen/ui/icons.rs`（形の正本は `docs/design/desktop/src/icons.mjs`。そのまま読むので、足す・直すのは icons.mjs だけ）
- **見本:** `cargo run -p pimate-desktop -- --gallery`。部品と状態を 1 枚に並べます（`Components`・`Tokens` と見比べる用）。`PIMATE_GALLERY=dark|light` で明暗を固定、Tab でフォーカスの枠を確かめられます。

## トークン（`theme.rs`）

`p: &Colors` を画面の関数が受け取ります（`Desktop::render` が毎回作る）。部品の中では `Colors::of(cx)` で読めます。

| 種類 | 名前 |
|---|---|
| 面 | `p.base`（ウィンドウ・サイドバー）`p.panel`（会話・右ペイン・浮く面）`p.raised`（カード・コード）`p.sunken`（溝・キー）|
| 線 | `p.line` `p.line_strong`（入力欄・ボタンの枠）|
| ホバー・選択 | `p.hover_base` `p.hover_panel` `p.sel_base`（サイドバーの白い札）`p.sel_panel`（パネルの中）。面で分けるときは `p.hover(on_base)` |
| 文字 | `p.ink` `p.ink2` `p.ink3` `p.ink4`（記号・無効だけ）|
| アクセント | `p.accent` `p.accent_hover` `p.on_accent` `p.accent_ink` `p.accent_soft` `p.accent_line` |
| 状態 | 印は `p.run` `p.idle` `p.wait` `p.fail`、文字と面は `p.wait_ink/_soft/_line` `p.fail_ink/_soft/_line` |
| 差分・コード | `p.add_bg/_ink/_hl/_bar` `p.del_bg/_ink/_hl/_bar` `p.syn_kw/_str/_num/_com/_fn` |
| 覆い・影 | `p.scrim`、`p.shadow_panel()` `p.shadow_card()` `p.shadow_pop()` `p.shadow_dialog()`（`.shadow(..)` に渡す）|
| 寸法 | `theme::SIDEBAR`(272) `SIDEBAR_RANGE` `INSPECTOR`(464) `INSPECTOR_RANGE` `GUTTER`(8) `COLUMN`(760) `HEADER`(48) |
| 角丸 | `theme::R_PANEL`(10) `R_CARD`(10) `R_ROW`(8) `R_CONTROL`(6) `R_CHIP`(4) `R_DIALOG`(12) `R_COMPOSER`(12) |

**文字**は `Type` の短いメソッドで付けます（名前は css.mjs のクラスと同じ）。

```rust
div().f13().w5().text_color(p.ink2)   // UI: 13px／行 20px・500
div().f12()                           // 補足 12/18。f10・f11・f14・f15・f16・f20 もある
div().prose()                         // 読む文: 14px／行 24px、字詰めなし
div().mono().f(11.5, 18.)             // 機械の言葉: JetBrains Mono。f(大きさ, 行の高さ)
div().label(p)                        // グループ名・欄の名前: 11px・600・弱い色
```

行の高さは文字に対する比で持つので、設定の「文字サイズ」（`Window::set_text_scale`）で一緒に伸び縮みします。高さを固定する部品（ボタン 28/32、メニューの行 30、ヘッダー 48）は 1 行だけにし、2 行になる行は `min_h` にします。

**GPUI での書き方の注意**

- 内側の縁（CSS の `inset 0 0 0 1px`）は `border_1().border_color(..)`。縁の 1px は中に取られるので、左右の余白から 1 引きます。
- 外側の縁（`0 0 0 Npx`）は `theme::edge(幅, 色)` を影として付けます（GPUI の影はぼかし 0 だと描かれません）。影の並びは CSS と逆順です。
- 親の角丸は子の面を切り取りません。角にかかる子に面を塗るときは、その子も丸めます（`dialog_foot()` がそうしています）。
- ホバーで文字の色は変えられません（GPUI 0.2.2 は文字の色を配置のときに決めるため）。面の色とアイコンの色は変えられます。
- svg は親の文字色を継ぎません。`ui::icon(名前, 大きさ, 色)` に必ず色を渡します。

## 部品（`ui.rs`）

### 押せるもの: `Button`

種類は作ったあとのメソッドで選びます。どれも Tab で止まり、Enter・Space で押せ、押してもフォーカスは奪いません。フォーカスの枠（アクセント 2px）はキーボードで動かしたときだけ出ます。

| 書き方 | 見た目 |
|---|---|
| `Button::new(id).label("標準")` | 枠つき 32px。`.small()` で 28px |
| `.primary()` | 塗りの主ボタン。1 つの面に 1 つ |
| `.quiet()` | 枠なし（キャンセルなど）|
| `.danger()` | 終了・削除・停止。標準ボタンはコーラルの枠、`.link()`・`.menu()` と組むとコーラルの文字 |
| `.ghost().lead("diff").label("3")` | 文字つきの控えめなボタン 28px（ヘッダーの統計・タブ・ツールバー）|
| `Button::icon(id, "more").tooltip("…")` | アイコンだけ 28px（`.small()` で 22px）。ツールチップ必須 |
| `.link()` | 文字だけ。`.muted()` で弱い色 |
| `.nav()` | サイドバーの 1 行の操作 32px。`.selected(true)` で白い札 |
| `.row()` | 一覧の行。高さと中身は呼ぶ側（`.h(..).px(..).child(..)`）|
| `.menu().lead("history").label("…")` | メニューの行 30px。右に `.child(p.kbd([..]))` |
| `.bare()` | 見た目なしの押せる面（スイッチやタイルを包む）|

共通: `.selected(bool)`（開いている・選択中。`.accent()` を足すと青みの面＝右ペインに表示中）、`.disabled(bool)`、`.on_base()`（サイドバーの上に置くとき）、`.lead(アイコン名)`、`.tooltip(..)`、`.tab_stop(false)`、`.on_click(..)`、`.show_focus()`（確認ダイアログのボタン。マウスで開いても、既定のフォーカス＝キャンセルに枠を出す）。メニューを開くボタンは、開いている間 `.tooltip` を付けないでください（ツールチップがメニューに重なり、Enter・Esc を先に取ります）。`Styled` なので `.w_full()` `.max_w(..)` などで上書きできます。

### 状態と数

| 書き方 | 内容 |
|---|---|
| `p.pixel(State::Run)` | 状態の印（14px の枠）。`Run` は 2×2 の升が時計回り、`Wait`=黄、`Fail`=コーラル、`Done`=青、`Idle`=小さい無彩色、`Off`=枠だけ |
| `p.chip(State::Run, "作業中", Some("1:04".into()))` | 状態のチップ（印＋文字＋等幅の時間）|
| `p.meter(41.)` / `p.meter_with(%, 升の数, 幅, 高さ)` | 升目のメーター。80% から黄、100% でコーラル |
| `p.usage_glyph(&[Some(41.), None, Some(100.)])` | 入力欄の使用状況の印（縦 4 升 × 本数）|
| `p.count(2, true)` | 件数のバッジ（`true` は要対応の黄）|
| `p.tag("reviewer")` | 等幅のタグ |
| `p.kbd([ui::MOD, "K"])` / `p.kbd_base([..])` | キー。`ui::MOD` は macOS で ⌘、ほかは Ctrl。ベース面の上では `kbd_base` |
| `ui::icon("search", 16., p.ink3)` / `ui::mark(p, 16.)` | アイコン（icons.mjs の名前）／Mt マーク |

作業中の印はアクティブなウィンドウで見えている間だけ、0.5 秒ごとに進みます。別のウィンドウに移ると印とツール出力末尾の縦線は静止し、印の周期更新は 1 分ごとになります。印や縦線のために本文を組み立て直しません。

### 面と枠

| 書き方 | 内容 |
|---|---|
| `p.panel()` | パネル（角丸 10・縁の影）|
| `p.header()` / `p.title("…")` | パネルのヘッダー 48px／タイトル。会話やページでは `Desktop::panel_header(..)`（持ち手・信号ボタンの場所・サイドバーを開くボタンつき）を使う |
| `p.card()` / `p.group()` | 持ち上げたカード／パネルと同じ面の枠（設定）|
| `p.popover()` + `p.separator()` + `p.pop_label("…")` | メニュー・ポップオーバーの外枠。置く場所は `anchored()` などで呼ぶ側が決める |
| `p.scrim().items_center().justify_center().child(p.dialog().w(px(400.)) …)` | 覆いとダイアログの外枠。`p.dialog_title("…")`、下端は `p.dialog_foot()` |
| `p.field(focused)` / `Field::new(&input)` | 入力欄の枠 32px／gpui-component の `Input` を枠に入れたもの（`.lead("search")` `.mono()` `.disabled(..)`）|
| `p.segment(id, ["このターン", "全体"], 選択, \|i, w, cx\| …)` | セグメント |
| `p.switch(on)` / `p.radio(on)` | 見た目だけ。押す面は `Button::new(id).bare()` で包む |
| `p.pi_row(id, state, 名前, 時刻または「作業中」, 補足)` / `p.group_head(アイコン, 名前)` | サイドバーの行と見出し |
| `p.focus_ring(el, 元の影)` / `p.focus_ring_always(..)` | 自前の要素にフォーカスの枠を付ける（`track_focus` が要る）。前者はキーボードで動かしたときだけ |
| `ui::tooltip("…")` | `div().id(..).tooltip(ui::tooltip("…"))` |
| `ui::column(中身)` | 会話の列（760px を中央）|

### 入力欄・確認・差分

- 会話と新しい Pi の入力欄は `p.composer(focused)`（枠・角丸・フォーカスの影）にエディタと操作を置きます。`p.model_button(id, name, thinking)` は表示名、補助色の Thinking、下向き矢印。会話を開いたときに未取得のモデル一覧を照会し、応答までは ID を使います。
- 停止・終了・更新・再起動・登録の削除・ログアウトには `Desktop::confirm_action`。対象と影響を明記し、最初のフォーカスはキャンセル、実行ボタンはコーラルです。ペアリングは接続先を示す専用の登録確認です。
- 差分の色づけは `screen/syntax.rs`、語の強調と `+n −m` は `screen/diff_view.rs`。右ペインは見えている行だけを描き、会話内ではテキストの部分選択を保ちます。回答欄などで変換中なら、行をクリックしても差分にフォーカスを移しません。
- 会話の受付・失敗の知らせと、ページ固有の操作結果を混ぜません。通常送信の再送前の警告は、同じ会話・起動時刻の未確認分が残る間だけ表示します。一致する履歴が届くか、未確認分を入力欄に戻すとその分は解除されます。モデルの選択画面を開くだけでは解除しません。切断で送信前に取り消された要求は「結果不明」とは区別し、元の会話に未送信と知らせ、入力欄の下書きは消しません。新しい Pi の起動結果はスクロールしないフッターに置きます。

### ウィンドウ

- 2 つの層: ウィンドウとサイドバーがベース、会話・右ペイン・ページがパネル。パネルの周りとパネルの間は `GUTTER`(8px)、サイドバーの右はすぐパネルです。右ペインとのすき間がドラッグの持ち手です。
- 並べ方は `Layout::of(幅)`: 1080 以上＝右ペインを並べる、760〜1079＝右ペインを会話に重ねる、760 未満＝サイドバーも重ねる。
- `ui::window_drag(div().id(..))` で包んだところ（サイドバーの上端・パネルのヘッダー）がウィンドウを動かす持ち手です。ダブルクリックで最大化（macOS はシステムのタイトルバー設定に従います）。中の `Button` は普通に押せます。
- Linux の GNOME（OS がタイトルバーを描かない）では `ui::window_controls(p, w)` を、いちばん右のパネルのヘッダーの右端に置きます（会話のヘッダー、右ペインを開いている間は右ペインのヘッダー、画像・表を開いている間はビューアのヘッダー）。ほかの環境では `None` です。
- macOS はタイトルバーを透明にし、信号ボタンをサイドバーの左上に置きます（`main.rs` の `TitlebarOptions`）。サイドバーが横にないときは `panel_header` が左に場所を空けます。
- 幅 760px 未満の会話では名前とウィンドウ操作を上段、状態と右ペインの入口を下段に置きます。初回の接続手順では狭い幅に QR の見本を出しません。
- 設定（設定・マシン詳細・ログイン）を開いている間は、サイドバーが `settings_nav` に替わります（`settings::in_settings`）。

## gpui-component の部品

`theme::sync_component_theme` が、gpui-component の色・角丸・フォントをトークンに合わせます（右クリックのメニュー、確認ダイアログ、`Input`、スクロールバー）。新しく作る画面では上の部品を使い、gpui-component の `Button`・`Tooltip` は使いません。

## フォント

Inter（400/500/600/700）と JetBrains Mono（400/500/700）の静的 TTF を `assets/fonts/` に置き、バイナリに埋め込んで起動時に登録します（`theme::register_fonts`）。出どころとライセンスは [assets/fonts/SOURCE.md](assets/fonts/SOURCE.md)。配布物にはライセンス文（`Inter-LICENSE.txt`・`JetBrainsMono-OFL.txt`）を同梱してください。

日本語は OS のフォントで描きます（`theme::FONT_FALLBACKS` の順。Linux は Noto Sans CJK JP、macOS はヒラギノ）。Linux の GPUI 0.2.2 はそのままだと、太さ 600 の日本語が明朝体になり、漢字が中国の字形になり、字詰め（palt）でかっこが重なるので、`vendor/gpui` を直しています（`vendor/gpui/PATCH.md`「フォントのフォールバック」）。太さ 600 の日本語は、Noto Sans CJK に 600 がないので 700 で描かれます（モックのブラウザと同じ）。
