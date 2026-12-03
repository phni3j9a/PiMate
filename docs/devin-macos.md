# Devin Cloud の macOS VM を Linux から使う

開発機（Mac mini 2018 / Ubuntu）では Xcode 26.4 以降を動かせません。そのため iOS・macOS のビルドと確認には、Devin Cloud の macOS VM を使います。Linux 側で実装し、VM には ssh で入ってビルドと確認だけを行います。そのための道具が [`scripts/devin-mac/`](../scripts/devin-mac/devin-mac) にあります。

実装・判断は Linux 側で行います。セッション内の Devin（SWE2）には、待機や手順を指定した画面操作・確認の補助だけを頼み、実装はさせません。個人の資格情報や実運用のペアリングリンク・トークンは VM に送りません。

## できること・できないこと

2026-11-22 時点の検証結果です。

| 項目 | 結果 |
|---|---|
| VM | macOS 26.6.2（Apple Silicon の VM）、12 コア・16 GB。Xcode 26.6 と Xcode 27 RC、iOS 26.5 / 27.0 のシミュレーター、Rust、Node 24、Homebrew が最初から入っている |
| ssh・rsync・scp | `devin forward` で VM の sshd を手元に転送し、普通の ssh で入る。接続を使い回すので、2回目以降のコマンドは1秒未満 |
| VM が眠る条件 | **Devin が5分間何もしないと眠る。ssh の接続や操作、`devin cloud drs run` は「作業」と見なされない。** 待機を頼んでいないと、起こしてから5分経たずに眠ることもあった |
| 起き直したとき | 再起動になる（約30秒）。実行中のプロセスと `/tmp` は消える。`~/.ssh/authorized_keys` は Devin の鍵だけに戻される（`devin-mac` が毎回登録し直す）。ホームのそれ以外（ビルドのキャッシュ、ツール）とアクセシビリティの許可は残る |
| 起こしたままにする | VM を使うコマンドが自動で Devin に待機を頼み、その間は起きたまま（20分と45分で確認） |
| iOS シミュレーター | 起動・インストール・起動したアプリのスクリーンショット（`simctl`）・VNC からのタップができる。Rust を UniFFI で呼ぶ SwiftUI アプリが動くことも確認 |
| macOS アプリ | GPUI（Zed の UI フレームワーク）のアプリが描画され、日本語も表示された。ssh から起動できる |
| 画面の取得 | `screencapture` は macOS のアクセス許可（TCC）で失敗する。代わりに Devin の VNC（6080 番ポート、WebSocket）を転送して取得する |
| 日本語 IME | `devin-mac key`（物理キー）で送れば、macOS の日本語入力を通り、変換中の表示・候補ウィンドウ・確定まで確かめられる。VNC の英字キーも IME を通るが、VNC の Return では確定しなかった。VNC で送れるのは ASCII だけ（ほかの文字は「a」のキーになる） |
| 逆向きの転送（`ssh -R`） | Devin の中継サーバーに拒否される。VM から手元の Host にはつなげない |
| 実機 | USB でつなげないので、実機での確認は TestFlight で行う。性能の計測（Instruments）は VM なので参考にならない |

## 前提

- Devin の Pro / Teams のプラン（macOS のセッションが使える）と、ログイン済みの `devin` CLI（`devin auth status`）
- `create` を使う場合は、リポジトリの Devin blueprint が `runs-on: macos` であること（設定済みは TS 版の旧リポジトリ（現 PiMate-ts、アーカイブ）だけ。このリポジトリは TS 版で作ったセッションを `use` で使い回し、VM の上で `sync` する）
- Linux 側に `script`（util-linux）、`rsync`、`python3`（venv が作れること）

## 初回

```sh
scripts/devin-mac/devin-mac create   # サンドボックスのセッションを作り、ID を保存する（OS が macOS かも確認）
scripts/devin-mac/devin-mac setup    # ssh 鍵の登録・転送の開始・IME 用ツールのビルド・VNC クライアントの準備
```

既存のセッションを使う場合は、`create` の代わりに `devin-mac use <セッションID または URL>` を実行します。

- 状態は `~/.cache/pimate-devin-mac/` に、鍵は `~/.ssh/pimate_devin_mac_ed25519` に置きます。
- **新しいセッションは blueprint から作り直した別の VM** なので、`setup` とアクセシビリティの許可をやり直す必要があります。

## セッションを選ぶ

セットアップ済みの2台から空いている VM を自動で確保し、同じ worktree は `down` まで同じ VM を使います。両方使用中なら待たずに終了します。コマンドの実行中はロックし、放置された予約は2時間で失効します。VM 2 を指定するには `DEVIN_MAC_STATE_DIR="$HOME/.cache/pimate-devin-mac-2"` だけで SSH 2223・VNC 16081 になります。別スロットであってもセッション ID やポートが使用中なら予約できません。既存 VM の `create`・`use`・`setup` は不要です。

## 毎回の流れ

```sh
D=scripts/devin-mac/devin-mac
$D sync                     # 自動で起こして待機を頼み、~/work/<checkout 名> に同期
$D ssh 'cd ~/work/<checkout 名> && …'
$D vnc "shot /tmp/s.png"     # デスクトップ全体
$D status                   # VM のディスク容量と待機の最新記録
$D down                     # この予約の待機とトンネルを止めて解放
```

- 接続時に ssh の鍵を登録し直します。起動・転送の接続待ちの上限はそれぞれ約90秒です。
- 新しい待機は VM 上で専用の時刻が更新されるまで確認し、60秒で始まらなければ作業前に失敗します。前の依頼が終わってから再実行してください。各操作で待機期限を60分先まで延ばします。単独で60分を超える処理の前には `$D keepalive 120` で延長できます。手元の `devin` を `pkill -f` で探して止める必要はありません。
- `sync` の宛先では大文字・小文字を区別しません。VM の管理領域（`DerivedData`・`Library`・隠しディレクトリ）は宛先に指定できません。`sync` は `.gitignore` に従います。**無視されていない未追跡ファイルも送る**ので個人の鍵や実際のリンクを作業ディレクトリに置かないでください。
- `vnc` の座標はスクリーンショットの画素（1600x1200）です。操作は `"click X Y"`、`"type TEXT"`（ASCII のみ）、`"key Return"`、`"sleep 0.5"` を並べて書けます。日本語の入力を試すときは、次の節の `devin-mac key` を使います。

## Host の LaunchAgent を確認する

1. `$D sync`。同期先はリポジトリ名でなく **worktree のディレクトリ名**です。`$D ssh 'cd ~/work/<同期先名> && cargo build --locked -p pimate-host'` で arm64 の Host を作り、同じツリーの `packages/pimate` で `npm ci && npm run build`。#45 の VM では debug ビルドは約20秒、同期から試験・片付けまでは数分でした（キャッシュ・通信状態で変動）。開発途中は VM で確認し、最後の検証に CI を使います。
2. VM に短い `lab=$(mktemp -d /tmp/p45.XXXXXX)` を作り、その配下に `PIMATE_RUN_DIR`・`PIMATE_CONFIG_DIR`・`PI_CODING_AGENT_DIR`・`XDG_CONFIG_HOME` を指定。macOS の既定の一時パスは長く、Unix socket の上限に注意。未使用の `PIMATE_SERVICE_PORT`（例: 47845）を指定します。Pi は `npm install --prefix "$lab/pi" @earendil-works/pi-coding-agent@1.6.0`。`PIMATE_EXTENSION` はビルドした `dist/extension.js`、`PIMATE_PI` は `PI_OFFLINE=1` と `-e <同期先>/packages/pimate/test/fixtures/faux.ts` を追加する一時ラッパーを絶対パスで指定し、モデルは `pimate-faux/scripted` に限定します。
3. **GUI ユーザーのジョブ名は一つだけ**です。`service status` で未登録・非稼働、plist 不在を確認してから `service install`。`plutil -p` で実行ファイル・引数・環境・`StandardErrorPath` を照合し、`launchctl print gui/$(id -u)/dev.pimate.rs.host` の PID と `/health` の PID を突き合わせます。隔離 Host に一時クライアントをペアリングし WS `spawn` → `attach` → Ctrl+\ で切り離し。**異常終了からの復帰**はこの Host PID だけを `kill -KILL` して検査します。`SIGTERM` は正常終了扱いで、`KeepAlive.SuccessfulExit=false` の検査にはなりません。新 PID の health、同じ Pi PID・Instance の再発見、faux 応答、再 attach、RC `shutdown` とソケット消失を確認します。
4. 再 `install` 後も plist が同一で health が成功することを確認。`service uninstall` → ジョブ・PID・plist・待受の消失を確かめ、試験プロセス・一時ディレクトリを片付けます。`$D down` で待機とトンネルを止めて解放します。

## iOS（SwiftUI）

```sh
$D ios build                         # sync → prepare → ビルド
$D ios test                          # XCTest（模擬 Host 必須の統合試験はスキップ）
$D ios test -only-testing:PiMateTests/FoundationTests
$D ios ui AgentReviewJourney/testChatPages  # 指定の UI 試験だけ、VM 内に模擬 Host を作る
$D ios shot /tmp/ios.png             # 画面を手元へ取得
$D ios clean                         # この作業の専用端末と DerivedData を削除
$D down
```

同期先名ごとにシミュレーターを作り、記録した UDID を使い回します。最初の同期時に手元の絶対パスを識別子として記録します。別の親ディレクトリにある同名の checkout からの同期・端末操作は拒否するので、異なる名前を使ってください。DerivedData は同期先の外の `~/DerivedData/devin-mac/<名前>`。初回は Rust の3ターゲット・XcodeGen が必要です。UI 試験中に接続が切れたら、`ios clean` でその試験の模擬 Host も片付けてから再開します。全 fixture を使う最終試験は CI の `apps/ios/test-disposable.sh` に任せます。

### iOS の作業の進め方（2026-11 の運用）

iOS の作業中は、VM を手元の速いビルド・試験の場として使い、最後の確認だけを CI で1回行います。GitHub Actions の macOS ランナーでの iOS の試験は1回30〜40分かかり、Linux では Swift をコンパイルできないため、CI だけで回すと修正1回ごとに30分以上待つことになります。

| 作業（PR #44 での実測、VM 1） | 時間 |
|---|---|
| Xcode のビルド（初回） | 約25秒 |
| Xcode の差分ビルド | 2〜5秒 |
| XCTest 40件 | 約14秒 |
| シートの UI 試験 | 約57秒 |
| CI の iOS の試験（参考） | 30〜40分 |

- CI の UI 試験は共有ランナーで遅くなることがあります。CI では `TEST_RUNNER_PIMATE_SLOW_UI=1` を渡して XCTest の UI 状態待ちの上限を通常の3倍にします。条件を満たせばすぐ進み、失敗した操作は再タップしません。VM では通常の上限を使います。

## macOS アプリ（GPUI など）

ssh から起動すれば、ウィンドウが VM のデスクトップに出ます。`vnc "shot …"` で確かめます。

```sh
$D ssh 'cd ~/work/app && cargo build && (nohup ./target/debug/app >/tmp/app.log 2>&1 &)'
```

キャッシュなしのビルド時間は、gpui 0.2.2 の最小アプリで約4分、gpui-kit 0.10 の入力欄アプリで約1分でした。

## 日本語 IME の確認

1. **アクセシビリティの許可（新しいセッションごとに1回）**
   - `$D key a` を実行すると、「"sshd-keygen-wrapper" would like to control this computer…」というダイアログが出ます。
   - `$D vnc "shot /tmp/s.png"` で画面を見ながら、`vnc "click X Y"` で次の順に操作します。
     1. **Open System Settings** を押す
     2. 一覧の **sshd-keygen-wrapper** のスイッチを入れる
     3. パスワード欄に `type devin` で入力し、`key Return` を送る
   - 許可は ssh から起動したすべてのプロセスに効きます。VM は使い捨てなので問題ありません。
2. `$D input-source` で、日本語（ローマ字入力）に切り替えます。他の入力ソースは ID を引数で指定します。
3. 入力欄にフォーカスを当てて、キーを送ります。

   ```sh
   $D key nihongo          # 変換中（ライブ変換）
   $D key :return          # 確定
   $D key nihongo :space   # 候補ウィンドウ
   ```

   使える特殊キーは `:space`、`:return`、`:escape`、`:delete`、`:tab`、`:left`、`:right`、`:up`、`:down`、`:eisu`、`:kana` です。

**未解決の事項**: gpui-kit 0.10 の Textarea で次の差が出ました。
- `nihongo :return` は TextEdit と同じく確定した。
- `nihongo :space :return :return`（候補ウィンドウを出してから Return）は、TextEdit なら2回目の Return で確定するのに、GPUI では変換中のままだった。

人工的に送ったキーのタイミングのせいかもしれず、実際に手で打った場合の挙動は確認していません。

## Host との接続

`ssh -R` が使えないので、VM から手元の PC の Host にはつなげません。シミュレーターでの画面確認には、VM の上で模擬 Host（[README の「Android 開発版と模擬 Host」](../README.md) と同じ `scripts/android-demo.py`。模擬 RC と Rust Host を一時ディレクトリで動かす）を動かします。実際の Pi との接続は、TestFlight の実機で確かめます。VM を Tailscale につなぐ方法は、安全面の判断が必要なため試していません。

## 注意

- VM は Devin（Cognition）のクラウド上にあります。ペアリング用リンク・トークンや個人の認証情報は置かないでください。TestFlight 用のキーは Devin の secret で渡します（[Devin の TestFlight 手順](https://docs.devin.ai/onboard-devin/environment/testflight)）。
- 利用料は Devin の作業量で決まり、VM の稼働時間はその一部です。`keepalive` は Devin に1回分の作業をさせて待たせます。実際の消費量はセッションページの Session Insights で確認してください。macOS のセッションは現在 Linux と同じ料金ですが、これは発売記念の価格で、変わる可能性があります（[Usage](https://docs.devin.ai/admin/billing/usage)）。
- 手元の `ssh` は `StrictHostKeyChecking=no` で、専用の `known_hosts` を使います。転送先は `devin forward` が認証したセッションだけですが、セッションごとに VM のホスト鍵が変わるためです。
- セッションが不要になったら、Devin の Web 画面で終了・削除してください。
