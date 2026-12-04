crates.io `gpui 0.2.2` の Wayland 修正。`gpui-text-input.patch` は [zed#46560](https://github.com/zed-industries/zed/pull/46560)（d92f477）の試作バックポートで、二重確定の原因だった古い text_input を破棄して作り直す。

本 vendor はその対策を拡張し、同じ seat の keyboard 能力が継続する通知では keyboard と text_input の双方を再利用する。マウスを追加しただけで進行中の変換を取り消さない。keyboard 能力を失うか seat を交換する際には解放し、入力欄の marked range も取り消す。喪失時は Shift などの押下状態も解除する。登録された各 seat の keyboard 能力を記録し、列挙順が最後の seat に限定せず、現在の keyboard seat が使える限り維持してから別の候補に切り替える。ポインター・クリップボードを含む全面的なマルチ seat 対応ではない。古いオブジェクトからの遅着イベントは無視する。macOS のコードは変更しない。

修正済みの公式 gpui と型互換な gpui-component が公開され、Wayland の変換中の機器追加と macOS の IME/ACK 試験が通ったら vendor を外す。

## 明暗切り替えと再描画（#58）

Wayland の XDG portal の `WindowAppearance` を配送するとき、対象ウィンドウのハンドルだけ複製し `client.borrow_mut()` を解放してから通知する。選択・逐次表示中に GNOME の明暗を変えると、通知から描画・`set_cursor_style` に再入し、旧実装では `RefCell already borrowed` で終了した。`apps/desktop/tests/linux-session.sh check` / `hotplug` は独立した実 portal と仮想モニターで、この切り替えと部分選択を検査する。

独自の修正。[確認した上流の Wayland client](https://github.com/zed-industries/zed/blob/2664a0aa1eae5dabf8f8273c03f88d53061ca7dc/crates/gpui_linux/src/linux/wayland/client.rs#L1162-L1184) でも appearance を借用中に配送しており、同じ修正の PR は見つからなかった。

既知の同種の危険: 上流の隣接する `ButtonLayout` も借用中にウィンドウへ通知する（この vendor にはそのイベントなし）。この版の同じ portal の他の通知はカーソルのテーマ・サイズだけで、ウィンドウへのコールバックは発火しない。keyboard のフォーカス・レイアウト変更、pointer の enter/leave は配送前に既に借用を解放する。今回はこれらを変更していない。

## ツールチップと Esc（#73）

`Window::tooltip_visible` はそのフレームで描画したものだけを返す。`dismiss_tooltip` は現在のツールチップの view を次の描画から除外し、同じ場所にポインターを置いたまま Esc を押しても再表示しない。依存を更新・vendor を外すときは、`tooltip_owns_escape_before_turn_stop` で実際のホバー・閉じる操作・次の Esc を確認する。

## モーダルとキーボード（#73）

`KeystrokeEvent` に元の `KeyDownEvent::is_held` を渡し、アクション解決前に Esc のリピートを判別できるようにした。`Window::cycle_focus_within` は既存のタブ順から指定ペイン内の移動先だけを選ぶ。Linux のフォールバック確認は背景を occlude し、明示したキャンセルを Esc で選べる。`has_rendered_prompt` はこのウィンドウ内確認の表示をアプリに知らせる（OS が表示するネイティブ確認は含まない）。更新時は desktop の `key_tests` を実行する。

## ウィンドウ単位のキー解放（#84）

`Window::set_key_release_listener` はフォーカス先の dispatch tree より先に KeyUp を通知します。確認の表示でフォーカスが変わっても、背景で消費したキーを離した時点でラッチを解除します。

## 画像の貼り付け（#94）

`App::clipboard_image_reader` は形式だけを調べ、画像本体の取得を遅延します。添付枠の確認後、呼び出し側がバイト上限を指定してバックグラウンドで読みます。Wayland は提供元の FD から上限 + 1 バイトまで、macOS は pasteboard の世代と NSData の長さを検査してから Rust 側にコピーします。AppKit はサイズを問い合わせて部分的に読み出す API を提供しておらず、OS 側の NSData の準備量までは制御しません。更新時は desktop の `stage5_external_image_and_image_paste_both_attach` と隔離 Wayland の `linux-session.sh check` で確認します。

Wayland の上限付き画像読み込みは転送開始から合計10秒を期限とし、期限切れのエラーでも添付枠を解放します。文字の回帰試験は `linux-session.sh check`（Wayland）、macOS CI の `clipboard_text_probe` です。

## 文字だけの倍率（#73）

`src/window.rs` の `Window::set_text_scale` は `text_style` の解決時に文字サイズだけに倍率を掛け、rem（余白・幅など）は変えない。既定は 1。上流更新時は設定画面の倍率変更試験と `panes_follow_the_window_width` を確認する。

## フォーカスのスクロール追従（#101）

`ScrollHandle::reveal_focus` は次のレイアウトで、本文内のフォーカス先が見える分だけ縦にスクロールする。「新しい Pi」の Tab 移動後だけ要求し、本文外のフッターや手動スクロールには干渉しない。更新時は `tab_reveals_the_message_and_shift_tab_scrolls_back` を確認する。

## フォントのフォールバックとグリフの位置（#114）

日本語のフォールバック選択は `src/platform/linux/text_system.rs` の修正で、macOS（CoreText）の選択は変更しない。デスクトップは Inter と JetBrains Mono を同梱し、日本語は OS のフォントに任せる。元の実装は要求フォントにない文字を cosmic-text のフォールバックに任せるが、次の問題があった。

- 同じ太さの面がある系統しか選ばれない。太さ 600 は Noto Sans CJK（400/500/700）を飛ばし、600 を持つ明朝体（Noto Serif CJK）になった。
- 漢字の字形はロケールが厳密に `ja` のときだけ日本、`ja-JP` や `C` では簡体字（Noto Sans CJK SC）になる。
- `Font::fallbacks` を Linux では見ていなかった。

修正後は、`Font::fallbacks` が指定されたフォントについて、要求フォントの charmap にない文字（空白を除く）を、fallbacks の順で最初にその文字を持つ系統の「太さが最も近い面」（同じ差なら太い方。CSS と同じ）で描く。面は系統と太さを明示して cosmic-text に渡すので、上の 2 つの選び方を通らない。fallbacks を指定しないフォントの動きは元のまま。

あわせて、cosmic-text が返すグリフの `x_offset`・`y_offset`（GPOS の位置ずらし）を描画に反映する。元は捨てていたため、`palt`（日本語の字詰め）で左に寄せる「（」などが次の字と重なった。

上流を更新するときは、隔離 GNOME（`apps/desktop/tests/linux-session.sh shots`）で `pimate-desktop --gallery` を開き、「文字」の節で太さ 400/500/600/700 の「直認誤画骨」がゴシック体の日本の字形で出ること、最初の画面の「PC（この PC でも…」でかっこが重ならないことを確認する。

## 字詰めの描画と文字境界（#114）

Linux の `ShapedGlyph.position` は advance による論理座標とし、GPOS のずれは `paint_offset` としてグリフを描くときだけ足す。これで `palt` の「漢（」のキャレットやクリック位置に「（」の負のオフセットが混入しない。隔離 GNOME で入力欄に「漢（テスト）」を貼り、Home・→・→ で「漢」の全幅、次に詰まったかっこの幅だけキャレットが進むことを確認する。「漢」の右端すぐ後ろをクリックし、Shift+→ で「（」だけを選べることも確かめる。

## macOS のフォントとカスタムヘッダー（#114）

`open_type.rs` はタグと数値の所有者を辞書生成まで保持する。`as_CFTypeRef` は借用で、解放は Rust の所有者に任せる。辞書が retain した Create 規則の配列は生成側の参照を解放する。

透明なタイトルバーだけではその下のカスタムヘッダー全体を移動に使えない。`MacWindow::start_window_move` は [performWindowDragWithEvent:](https://developer.apple.com/documentation/appkit/nswindow/performdrag(with:)) に元の押下イベントを渡す。ダブルクリックには既存の `titlebar_double_click` を使い、macOS の設定に従う。

## 可視のアニメーション（#130）

`Hitbox::allows_animation` は paint 時に prepaint 済みの hitbox 順とクリップを参照する。後から重なる入力を遮断する不透明なパネル（透明な scrim は除く）の下で、状態印・出力カーソルのタイマーを再予約しない。

`Window::register_tab_stop` は仮想化で要素を組み立てないフレームでも、元の paint 順に既存の FocusHandle を登録する。フォーカスが移ると実際の要素を復元するのは呼び出し側の責任。

角丸パネルは、描画用にクランプした最大角半径を使い、縦または横だけを縮めた2つの矩形で完全遮蔽を判定する。直線の縁に隠れた印は停止し、角付近の見える印は停止させない。
`mark_paint_bounds` と `marked_paint_bounds` は、そのフレームに再利用した本文を含め、クリップ付きの位置を兄弟オーバーレイへ渡す。出力カーソルの通知を本文の祖先に送らずに点滅を描くために使用する。

## Wayland の最大化解除（#130）

解除時は `xdg_toplevel.configure` が指定した大きさを優先する。`0×0`（クライアントに任せる）なら、保存した大きさが最新の `configure_bounds` を超えるときだけ縮める。作業領域が通知されないコンポジタでは直前の最大化サイズを上限にする。起動時にはまだ `wl_output` が届いていない場合があり、ディスプレイ一覧からこの上限は決められない。更新時は `linux-session.sh check` と実 GNOME の最大化・解除で確認する。
