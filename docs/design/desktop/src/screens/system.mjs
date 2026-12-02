// デザインシステム: トークン（色・文字・寸法・角丸・影）と部品の状態。
import { icon, kbd, mark, me, meter, mi, pixel, piRow, plusMinus, seg, sep, slip, sw, tag, tool, tools, usageGlyph } from '../parts.mjs';
import { SIZE } from '../tokens.mjs';

const sheet = (t, w, h, inner) => `<div class="win x-pm ${t.dark ? 'x-d' : 'x-l'}" style="width: ${w}px; height: ${h}px; background: ${t.panel}; display: block">${inner}</div>`;
const H = (title, sub = '') => `<div class="rowb g10" style="margin-bottom: 14px"><h2 style="font-size: 18px; line-height: 26px; font-weight: 600; letter-spacing: -0.01em">${title}</h2>${sub ? `<span class="f12 c3">${sub}</span>` : ''}</div>`;
const G = (title) => `<div class="label" style="margin: 18px 0 8px">${title}</div>`;

// ── トークン ────────────────────────────────────────────
const swatch = (t, key, role, note = '') => `<div class="row g12" style="height: 40px">
	<span style="width: 28px; height: 28px; border-radius: 6px; background: ${t[key]}; box-shadow: inset 0 0 0 1px ${t.dark ? 'rgba(255,255,255,0.10)' : 'rgba(17,24,39,0.10)'}; flex: none"></span>
	<span class="col grow"><span class="f13 w5 c1" style="line-height: 17px">${role}</span><span class="f11 c3 trunc" style="line-height: 15px">${note}</span></span>
	<span class="mono c3 none" style="font-size: 11px">${key}</span>
	<span class="mono c2 none" style="font-size: 11.5px; width: 58px; text-align: right">${t[key]}</span>
</div>`;
const typeRow = (sample, spec, style) => `<div class="rowb g12" style="padding: 9px 0"><span class="grow trunc" style="${style}">${sample}</span><span class="mono c3 none" style="font-size: 11px">${spec}</span></div>`;
const dim = (t, label, value, note = '') => `<div class="col" style="padding: 10px 12px; border-radius: 8px; background: ${t.raised}; box-shadow: inset 0 0 0 1px ${t.line}"><span class="f11 c3">${label}</span><span class="row g6" style="margin-top: 2px"><span class="f15 w6 c1 tnum">${value}</span><span class="f11 c3">${note}</span></span></div>`;
const radius = (t, r, label) => `<div class="col g6" style="align-items: flex-start"><span style="width: 56px; height: 40px; border-radius: ${r}px; background: ${t.raised}; box-shadow: inset 0 0 0 1px ${t.lineStrong}"></span><span class="row g4"><span class="f13 w6 c1 tnum">${r}</span><span class="f11 c3">${label}</span></span></div>`;
const px = (t, state, label, note) => `<div class="row g10" style="height: 30px">${pixel(t, state)}<span class="f13 w5 c1" style="width: 76px">${label}</span><span class="f12 c3">${note}</span></div>`;
const shadow = (t, key, label, note) => `<div class="col g8 grow"><span style="height: 56px; border-radius: 10px; background: ${t.panel}; box-shadow: ${t[key]}"></span><span class="col"><span class="f12 w6 c1">${label}</span><span class="f11 c3">${note}</span></span></div>`;

export const Tokens = {
	name: 'Tokens', title: 'デザイントークン', group: 'system', w: 1440, h: 1150, radius: 0,
	render: (t) => sheet(t, 1440, 1150, `
	<div class="row g12" style="padding: 44px 56px 0">${mark(t, 26)}<span style="font-size: 22px; line-height: 30px; font-weight: 700; letter-spacing: -0.02em">PiMate デスクトップ</span><span class="f14 c3" style="margin-left: 4px">デザイントークン — ${t.label}</span><span class="grow"></span><span class="f12 c3">面の濃淡で区切り、影は浮く面にだけ。色は青 1 色と、マークの黄・コーラル。</span></div>
	<div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 56px; padding: 30px 56px 0">
		<section>
			${H('色')}
			${G('面')}
			${swatch(t, 'base', 'ベース', 'ウィンドウとサイドバー')}
			${swatch(t, 'panel', 'パネル', '会話・右ペイン・浮く面')}
			${swatch(t, 'raised', '持ち上げ', 'カード・コード・出力')}
			${swatch(t, 'sunken', 'くぼみ', 'セグメントの溝・キー')}
			${swatch(t, 'line', '線', '面の縁（1px）')}
			${swatch(t, 'lineStrong', '線（濃）', '入力欄・ボタンの枠')}
			${G('文字')}
			${swatch(t, 'ink', '本文', '本文・見出し')}
			${swatch(t, 'ink2', '補助', '説明・ツールの引数')}
			${swatch(t, 'ink3', '弱', '時刻・メタ・プレースホルダー')}
			${swatch(t, 'ink4', '飾り', '記号・無効（文字には使わない）')}
			${G('アクセント（Pi Blue）')}
			${swatch(t, 'accent', 'アクセント', '主ボタン・選択・フォーカス')}
			${swatch(t, 'accentInk', 'アクセント文字', 'リンク・文字ボタン・メンション')}
			${swatch(t, 'accentSoft', 'アクセント淡', '作業中のチップ・参照')}
			${G('状態（マークの 3 色）')}
			${swatch(t, 'run', '作業中・完了', '青。印だけに使う')}
			${swatch(t, 'wait', '入力待ち', '黄。文字は waitInk')}
			${swatch(t, 'fail', '失敗', 'コーラル。文字は failInk')}
			${swatch(t, 'idle', '待機', '無彩色')}
			${G('差分（緑は使わない）')}
			${swatch(t, 'addBg', '追加', `文字 ${t.addInk}`)}
			${swatch(t, 'delBg', '削除', `文字 ${t.delInk}`)}
		</section>
		<section>
			${H('文字')}
			<div class="col" style="border-radius: 10px; box-shadow: inset 0 0 0 1px ${t.line}; padding: 6px 16px">
				${typeRow('ページの見出し', '20 / 28 · 600', 'font-size: 20px; line-height: 28px; font-weight: 600; letter-spacing: -0.01em')}
				${typeRow('ダイアログの見出し', '16 / 24 · 600', 'font-size: 16px; line-height: 24px; font-weight: 600')}
				${typeRow('パネルのタイトル', '14 / 20 · 600', 'font-size: 14px; line-height: 20px; font-weight: 600')}
				${typeRow('本文 — Pi の回答と自分の発言', '14 / 24 · 400', `font-size: 14px; line-height: 24px; font-feature-settings: 'palt' 0`)}
				${typeRow('UI — 一覧・ボタン・メニュー', '13 / 20 · 400–500', 'font-size: 13px; line-height: 20px; font-weight: 500')}
				${typeRow('補足 — 説明・ターンの要約', '12 / 18 · 400', `font-size: 12px; line-height: 18px; color: ${t.ink2}`)}
				${typeRow('ラベル — グループ名・欄の名前', '11 / 16 · 600', `font-size: 11px; line-height: 16px; font-weight: 600; color: ${t.ink3}; letter-spacing: 0.02em`)}
				${typeRow('~/code/demo · npm test · +6 −2', 'Mono 12 / 18', `font-family: 'JetBrains Mono', monospace; font-size: 12px; line-height: 18px; font-feature-settings: 'palt' 0`)}
			</div>
			<p class="f12 c3" style="margin-top: 10px; line-height: 19px">UI は Inter と Noto Sans JP（OS の標準フォントでも可）。パス・コマンド・件数・時間・キーは JetBrains Mono。日本語の UI ラベルは字間を詰め（palt）、本文は詰めない。</p>
			<div style="height: 26px"></div>
			${H('寸法', 'px')}
			<div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px">
				${dim(t, 'ウィンドウ', `${SIZE.window[0]}×${SIZE.window[1]}`, '最小 480')}
				${dim(t, 'サイドバー', SIZE.sidebar, `${SIZE.sidebarRange[0]}–${SIZE.sidebarRange[1]}`)}
				${dim(t, '右ペイン', SIZE.inspector, `${SIZE.inspectorRange[0]}–${SIZE.inspectorRange[1]}`)}
				${dim(t, '会話の列', SIZE.column, '最大')}
				${dim(t, 'すき間', SIZE.gutter, 'パネルの間')}
				${dim(t, 'ヘッダー', SIZE.header)}
				${dim(t, 'Pi の行', 48, '2 行')}
				${dim(t, 'ツール・メニュー', 30, '1 行')}
				${dim(t, 'ボタン', '28 / 32', '小 / 標準')}
			</div>
			<div style="height: 26px"></div>
			${H('角丸', 'やわらかい四角。カプセル型は使わない')}
			<div class="row" style="gap: 18px">
				${radius(t, SIZE.rChip, 'チップ・キー')}${radius(t, SIZE.rControl, 'ボタン')}${radius(t, SIZE.rRow, '行')}${radius(t, SIZE.rCard, 'パネル')}${radius(t, SIZE.rDialog, 'ダイアログ')}
			</div>
		</section>
		<section>
			${H('状態の印', '丸ではなく四角（マークのピクセル）')}
			<div class="col" style="border-radius: 10px; box-shadow: inset 0 0 0 1px ${t.line}; padding: 8px 14px">
				${px(t, 'run', '作業中', '2×2 の升が時計回りに明るくなる')}
				${px(t, 'wait', '入力待ち', '質問・PC での操作待ち')}
				${px(t, 'fail', '失敗', '理由を横に書く')}
				${px(t, 'done', '完了・接続中', 'サブエージェント・マシン')}
				${px(t, 'idle', '待機', '目立たせない')}
				${px(t, 'off', 'オフライン', '枠だけ')}
			</div>
			<p class="f12 c3" style="margin-top: 10px; line-height: 19px">状態は色だけでなく、文字でも必ず示す。</p>
			<div style="height: 24px"></div>
			${H('メーター', '升目で使用量を示す')}
			<div class="col g10" style="border-radius: 10px; box-shadow: inset 0 0 0 1px ${t.line}; padding: 14px">
				<div class="row g10">${meter(t, 41, { n: 24, w: 6, h: 8 })}<span class="grow"></span><span class="mono c1" style="font-size: 11.5px">41%</span></div>
				<div class="row g10">${meter(t, 84, { n: 24, w: 6, h: 8 })}<span class="grow"></span><span class="mono cw" style="font-size: 11.5px">84%</span><span class="f11 c3">80% から黄</span></div>
				<div class="row g10">${meter(t, 100, { n: 24, w: 6, h: 8 })}<span class="grow"></span><span class="mono cf" style="font-size: 11.5px">100%</span><span class="f11 c3">上限はコーラル</span></div>
				<div class="row g10" style="margin-top: 2px">${usageGlyph(t, [41, 12, 100])}<span class="f12 c3">入力欄の印。左からコンテキスト・Claude・Codex</span></div>
			</div>
			<div style="height: 26px"></div>
			${H('影', '浮く面だけ')}
			<div class="row g16" style="padding: 18px 16px 14px; border-radius: 10px; background: ${t.base}">
				${shadow(t, 'shadowPanel', 'パネル', '縁の 1px')}
				${shadow(t, 'shadowCard', '入力欄', '弱い影')}
				${shadow(t, 'shadowPop', 'メニュー', 'ポップオーバー')}
				${shadow(t, 'shadowDialog', 'ダイアログ', 'パレット')}
			</div>
			<div style="height: 26px"></div>
			${H('層')}
			<div style="border-radius: 10px; background: ${t.base}; padding: 14px; box-shadow: inset 0 0 0 1px ${t.line}">
				<span class="f11 c3">ベース — サイドバー</span>
				<div style="margin-top: 8px; border-radius: 10px; background: ${t.panel}; box-shadow: ${t.shadowPanel}; padding: 12px">
					<span class="f11 c3">パネル — 会話・右ペイン</span>
					<div class="row g8" style="margin-top: 8px">
						<span class="f11 c2 grow" style="padding: 9px 10px; border-radius: 8px; background: ${t.raised}; box-shadow: inset 0 0 0 1px ${t.line}">持ち上げ — カード・コード</span>
						<span class="f11 c2 grow" style="padding: 9px 10px; border-radius: 8px; background: ${t.sunken}">くぼみ — 溝・キー</span>
					</div>
				</div>
			</div>
		</section>
	</div>`),
};

// ── 部品 ────────────────────────────────────────────────
const box = (t, title, inner, style = '') => `<section class="col" style="${style}"><div class="label" style="margin-bottom: 10px">${title}</div>${inner}</section>`;
const note = (s) => `<span class="f11 c3">${s}</span>`;
const stateCol = (label, inner) => `<div class="col g6" style="align-items: flex-start">${inner}${note(label)}</div>`;

export const Components = {
	name: 'Components', title: '部品と状態', group: 'system', w: 1440, h: 790, radius: 0,
	render: (t) => sheet(t, 1440, 790, `
	<div class="row g12" style="padding: 44px 56px 0">${mark(t, 26)}<span style="font-size: 22px; line-height: 30px; font-weight: 700; letter-spacing: -0.02em">PiMate デスクトップ</span><span class="f14 c3" style="margin-left: 4px">部品と状態 — ${t.label}</span><span class="grow"></span><span class="f12 c3">塗りの主ボタンは 1 つの面に 1 つ。終了・削除・停止はコーラルの文字か枠で、押すと確認を出す。</span></div>
	<div style="display: grid; grid-template-columns: minmax(0, 1fr) 320px minmax(0, 1.15fr); gap: 56px; padding: 30px 56px 0">
		<div class="col" style="gap: 28px">
			${box(t, 'ボタン（32 / 28）', `<div class="row g8 wrap">
				<button class="btn btn-primary">主操作</button><button class="btn">標準</button><button class="btn btn-quiet">控えめ</button><button class="btn btn-danger">終了する</button><span class="btn btn-off">無効</span>
			</div>
			<div class="row g8 wrap" style="margin-top: 10px">
				<button class="btn btn-primary btn-sm">回答する${kbd('↩').replace(/class="kbd"/g, `class="kbd ${t.dark ? 'kbd-on-accent-dark' : 'kbd-on-accent'}"`)}</button><button class="btn btn-sm">更新…</button><button class="btn btn-sm focus">フォーカス</button>
			</div>`)}
			${box(t, 'アイコン・統計のボタン（28）', `<div class="row" style="gap: 22px">
				${stateCol('標準', `<button class="ib">${icon('more', 16)}</button>`)}
				${stateCol('ホバー', `<button class="ib" style="background: ${t.hoverPanel}; color: ${t.ink}">${icon('more', 16)}</button>`)}
				${stateCol('開いている', `<button class="ib ib-on">${icon('more', 16)}</button>`)}
				${stateCol('統計つき', `<button class="gb">${icon('diff', 15)}<span class="tnum">3</span><span class="row g4" style="font-size: 11px">${plusMinus(26, 2)}</span></button>`)}
				${stateCol('右ペインに表示中', `<button class="gb gb-on">${icon('agents', 15)}<span class="tnum">2</span></button>`)}
			</div>`)}
			${box(t, '文字のボタン', `<div class="row" style="gap: 22px"><button class="tb">差分を開く</button><button class="tb">GitHub で開く${icon('external', 13)}</button><button class="tb tb-quiet">再確認</button><button class="tb tb-danger">取り消し…</button></div>`)}
			${box(t, 'キー', `<div class="row g12">${kbd('⌘', 'K')}${kbd('⌘', '⇧', 'D')}${kbd('↩')}${kbd('⇧', '↩')}${kbd('esc')}${kbd('⇥')}${kbd('Ctrl', 'K')}</div>`)}
			${box(t, 'チップ・タグ・件数', `<div class="row g8 wrap">
				<span class="chip chip-run">${pixel(t, 'run')}作業中<span class="mono" style="font-size: 11px; opacity: 0.86">1:04</span></span>
				<span class="chip chip-wait">${pixel(t, 'wait')}入力待ち</span>
				<span class="chip chip-fail">${pixel(t, 'fail')}失敗</span>
				<span class="chip">${pixel(t, 'idle')}待機</span>
			</div>
			<div class="row g8 wrap" style="margin-top: 10px">
				${tag('reviewer')}${tag('fix/refresh-race')}
				<span class="ref" style="margin: 0">${icon('quote', 12)}src/greet.ts:5-6</span>
				<span class="fbadge">M</span><span class="fbadge fbadge-A">A</span><span class="fbadge fbadge-D">D</span>
				<span class="count">3</span><span class="count count-wait">2</span>
			</div>`)}
			${box(t, '入力', `<div class="col g10">
				<div class="row g10"><div class="field grow">${icon('search', 15, `color: ${t.ink3}`)}<span class="c3">名前・フォルダで検索</span></div><div class="field field-focus grow mono" style="font-size: 12.5px">~/work/w<span class="caret" style="height: 15px"></span></div></div>
				<div class="row" style="gap: 20px">${seg(['このターン', 'セッション全体'], 0)}<span class="row g8">${sw(true)}${sw(false)}</span><span class="row g8"><span class="radio radio-on"></span><span class="radio"></span></span></div>
			</div>`)}
		</div>
		<div class="col" style="gap: 28px">
			${box(t, 'サイドバーの行', `<div class="col g4" style="background: ${t.base}; border-radius: 10px; padding: 8px; box-shadow: inset 0 0 0 1px ${t.line}">
				${piRow(t, 'api')}
				${piRow(t, 'readme', { hover: 'readme' })}
				${piRow(t, 'shout', { sel: 'shout' })}
				${piRow(t, 'auth', { focus: 'auth' })}
				${piRow(t, 'login')}
				${piRow(t, 'deps')}
			</div>
			<div class="f11 c3" style="margin-top: 8px; line-height: 17px">上から 標準・ホバー・選択・キーボードのフォーカス・入力待ち・失敗。フォーカスの枠はキーボードで動かしたときだけ出す。</div>`)}
			${box(t, 'メニューの行（30）', `<div class="col" style="background: ${t.panel}; border-radius: 10px; padding: 5px; box-shadow: ${t.shadowPop}">
				${mi(t, { icon: 'history', label: '過去のセッションを開く…', cmd: '/resume' })}
				${mi(t, { icon: 'diff', label: '変更を開く', keys: kbd('⌘', '⇧', 'D'), on: true })}
				${mi(t, { icon: 'check', label: '選択中の項目', sel: true })}
				${sep()}
				${mi(t, { icon: 'power', label: 'この Pi を終了…', danger: true })}
			</div>`)}
		</div>
		<div class="col" style="gap: 28px">
			${box(t, 'ツールの行（30）', tools(t, `
				${tool(t, { name: 'read', arg: 'src/greet.ts', fact: '42 行' })}
				${tool(t, { name: 'edit', arg: 'src/greet.ts', hover: true, actions: `<button class="tb" style="font-family: inherit">差分を開く</button>`, fact: `<span class="row g6">${plusMinus(6, 2)}</span>` })}
				${tool(t, { name: 'bash', arg: 'npm ci', state: 'fail', fact: `<span class="cf">終了コード 1</span>` })}
				${tool(t, { name: 'bash', arg: 'npm test', state: 'run', fact: '<span>12s</span>' })}
			`) + `<div class="f11 c3" style="margin-top: 8px; line-height: 17px">完了・ホバー（操作が出る）・失敗・実行中。左のレールで 1 つの作業としてつなぐ。押すと引数と出力を開く。</div>`)}
			${box(t, '入力欄の上の 1 行', `<div class="col g6">
				${slip(t, { lead: `<span class="row g6 none c3">${icon('reply', 13)}割り込み待ち</span>`, body: `<span class="c1">README の使い方にも --shout の例を足して</span>`, actions: `<span class="c3 nowrap" style="font-size: 11px; padding-right: 6px">次の区切りで反映</span>` })}
				${slip(t, { lead: `<span class="row g8 none c1 w5">${pixel(t, 'run')}サブエージェント</span>`, body: `<span class="c3">2 実行中 · 1 完了</span>`, actions: `<button class="tb" style="padding: 0 6px">開く${icon('chevRight', 12)}</button>` })}
				${slip(t, { kind: 'wait', lead: `<span class="row g6 none w6">${icon('alert', 13)}送信先が変わりました</span>`, body: 'この下書きは「エラー処理の見直し」に送られます', actions: `<button class="btn btn-sm" style="height: 24px">確認する</button>` })}
				${slip(t, { kind: 'fail', lead: `<span class="row g6 none w6">${icon('alert', 13)}送れませんでした</span>`, body: '画像が 512 KB を超えています', actions: `<button class="tb tb-danger" style="padding: 0 6px">外す</button>` })}
			</div>`)}
			${box(t, '発言と本文', `<div class="col">
				${me('テストは vitest の書き方に合わせて', { mt: 0 })}
				<div class="prose" style="margin-top: 10px">本文は左寄せで、面を敷かない。<code class="ic">src/greet.ts</code> のようなコードは等幅で、薄い面に載せる。<span class="mention">@src/cli.ts</span> と <span class="ca">リンク</span> はアクセントの文字。</div>
			</div>`)}
		</div>
	</div>`),
};
