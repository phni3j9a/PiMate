# PiMate Desktop 0.4.0（Linux・macOS）

画面を新しい設計（[docs/design/desktop](../design/desktop/README.md)）に合わせて作り直しました。配布の形も、Linux は .deb、macOS は .dmg に変えました。

## 画面
- ウィンドウとサイドバーを下の面に、会話と右ペインを角丸のパネルにしました。状態の印は四角で、作業中の印は 2×2 の升が回ります。文字は Inter と JetBrains Mono（同梱）、日本語は OS のフォントで描きます。
- **会話**
  - ターンのまとめ、ツールの行、その場の差分（語単位の強調・コードの色づけ）、実行中の出力をまとめて読めます。
  - Pi からの質問には、会話の中のカードで、数字・↑↓・Ctrl+Enter で答えられます。
- **右ペイン**
  - 変更: 行番号付きの差分を出します。行を選んで下書きに引用できます（キーボードでも）。
  - サブエージェント: 子の依頼・作業記録・指示を 1 つのペインで見られます。
  - GitHub: PR・Issue の詳細を見られます。
- **パレット（Ctrl+K）**: 要対応・Pi・コマンドをまとめて検索できます。Ctrl+1〜9 で Pi を選び、Ctrl+Enter で右ペインに開きます。
- **ポップオーバー・メニュー・確認**
  - モデル・Thinking と使用状況は、入力欄のそばに開きます。
  - ⋯ と右クリックのメニューは、押した場所のそばに開きます。
  - 終了・停止・削除などの確認は、最初にキャンセルが選ばれています。
- **ページ**
  - 新しい Pi は、マシン → フォルダ → 最初のメッセージの順に選ぶページになりました。
  - 設定を開くと、サイドバーが設定の項目に替わります。
  - はじめての起動では、PC の画面の見本を見ながらペアリングできます。
- 幅 1080px 未満では右ペインを会話に重ね、760px 未満ではサイドバーを重ねて出します。

## 配布
- **Linux（Ubuntu 24.04、amd64・arm64）**: `PiMate-Desktop-0.4.0-linux-<arch>.deb` をダウンロードします。`sudo apt install ./PiMate-Desktop-0.4.0-linux-<arch>.deb` で入れると、アプリ一覧に **PiMate Desktop** が出ます。削除は `sudo apt remove pimate-desktop` です。
  - 0.3.x の tar.gz を `~/.local` に置いていた場合は、`~/.local/bin/pimate-desktop`、`~/.local/share/applications/pimate-desktop.desktop`、`~/.local/share/icons/hicolor/256x256/apps/pimate-desktop.png` を消してください（PATH で古い方が先に見つかるため）。設定と登録は消さなくてかまいません。
- **macOS（Apple Silicon・Intel）**: `PiMate-Desktop-0.4.0-macos-<arm64|x86_64>.dmg` を開き、`PiMate Desktop.app` を「アプリケーション」にドラッグします。
  - この版は **ad-hoc 署名で、公証していません**。初めて開くときに警告が出たら、出所を確かめたうえで「システム設定 → プライバシーとセキュリティ → このまま開く」で、このアプリだけを許可してください（[Apple の手順](https://support.apple.com/102445)）。

## 既知の制限
- X11 で画像を添付するときは、貼り付けではなくドラッグ＆ドロップを使ってください。
- OS の通知は出しません。要対応の件数は、ウィンドウのタイトルとサイドバーで確かめてください。
- スクリーンリーダーには対応していません。
