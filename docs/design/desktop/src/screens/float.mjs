// 重ねる面: コマンドパレット、ポップオーバー（モデル・使用状況）、メニュー、ダイアログ。
// 浮く面にだけ影を使う。ダイアログは背景を薄く暗くする。
import { chatHead, composer, esc, ic, icon, kbd, me, mention, meta, meter, mi, pixel, PIS, sep, sidebar, seg, statusChip, sum, tag, vr, win } from '../parts.mjs';
import { chatPanel, transcript, turnDone, turnRunning } from './chat.mjs';

const base = (t, o = {}) => `${sidebar(t, { sel: 'shout', ...o.side })}<div class="stage">${chatPanel(t, { head: { agents: 0, ...o.head }, composer: o.composer, over: o.over })}</div>`;
const scrim = (inner, style = '') => `<div class="scrim" style="${style}">${inner}</div>`;
const hintKeys = (pairs) => pairs.map(([k, label]) => `<span class="row g6">${kbd(...k)}${label}</span>`).join('');

// ── コマンドパレット（⌘K） ──────────────────────────────
const pRow = (t, { lead, title, sub, right = '', sel }) => `<button class="pr ${sel ? 'pr-sel' : 'x-hp'}">
	<span style="width: 16px; display: flex; justify-content: center; color: ${t.ink3}">${lead}</span>
	<span class="w5 trunc" style="max-width: 46%">${title}</span>
	<span class="f12 c3 trunc grow" style="text-align: left">${sub ?? ''}</span>
	<span class="row g8 f12 c3 none">${right}</span>
</button>`;
const piRowP = (t, id, machine, right, sel) => {
	const p = PIS[id];
	const sub = p.state === 'wait' ? `<span class="cw">質問 · ${esc(p.note)}</span>` : p.state === 'fail' ? `<span class="cf">失敗 · ${esc(p.note)}</span>` : `<span class="mono" style="font-size: 11.5px">${p.cwd}</span>`;
	return pRow(t, { lead: pixel(t, p.state), title: esc(p.name), sub, right: `${machine}${right ? `<span style="width: 34px; display: flex; justify-content: flex-end">${right}</span>` : ''}`, sel });
};
export const Palette = {
	name: 'Palette', title: 'コマンドパレット', group: 'float',
	render: (t) => win(t, `${base(t, { side: { searchFocus: false } })}
		${scrim(`<div class="dlg" role="dialog" aria-label="コマンドパレット" style="width: 640px">
			<div class="row g10 none" style="height: 52px; padding: 0 14px 0 16px">
				<span class="c3">${icon('search', 18)}</span>
				<span class="grow f15 c3" style="font-feature-settings: 'palt' 0"><span class="caret" style="margin: 0 1px 0 0; height: 19px; vertical-align: -4px"></span>Pi・コマンド・設定を検索</span>
				${kbd('esc')}
			</div>
			<div class="hr"></div>
			<div class="col" style="padding: 6px">
				<div class="pop-label" style="padding-left: 10px">要対応</div>
				${piRowP(t, 'login', 'MacBook', kbd('⌘', '1'), true)}
				${piRowP(t, 'deps', 'mini-server', kbd('⌘', '2'))}
				<div class="pop-label" style="padding-left: 10px; margin-top: 4px">Pi</div>
				${piRowP(t, 'shout', 'MacBook', kbd('⌘', '3'))}
				${piRowP(t, 'auth', 'MacBook', kbd('⌘', '4'))}
				${piRowP(t, 'api', 'MacBook', kbd('⌘', '5'))}
				<div class="pop-label" style="padding-left: 10px; margin-top: 4px">コマンド</div>
				${pRow(t, { lead: icon('plus', 15), title: '新しい Pi', right: kbd('⌘', 'N') })}
				${pRow(t, { lead: icon('diff', 15), title: '変更を開く', sub: '--shout フラグを追加', right: kbd('⌘', '⇧', 'D') })}
				${pRow(t, { lead: icon('bulb', 15), title: 'モデル・Thinking を変える', sub: 'Opus 5.5 · high', right: kbd('⌘', '⇧', 'M') })}
				${pRow(t, { lead: icon('history', 15), title: '過去のセッションを開く', right: `<span class="mono" style="font-size: 11.5px">/resume</span>` })}
				${pRow(t, { lead: icon('settings', 15), title: '設定', right: kbd('⌘', ',') })}
			</div>
			<div class="dlg-foot" style="height: 40px; gap: 16px; padding: 0 16px" >
				<span class="row g16 f11 c3">${hintKeys([[['↑', '↓'], '移動'], [['↩'], '開く'], [['⌘', '↩'], '右ペインで開く']])}</span>
				<span class="grow"></span>
				<span class="f11 c3">名前・フォルダ・コマンド名で絞り込めます</span>
			</div>
		</div>`, 'align-items: flex-start; padding-top: 96px')}`),
};

// ── モデル・Thinking（入力欄から開くポップオーバー） ─────
const modelRow = (t, { name, id, ctx, fav, sel }) => `<button class="mi ${sel ? 'mi-sel' : 'x-hp'}" style="height: 44px">
	<span class="col grow" style="text-align: left"><span class="row g6"><span class="w5">${name}</span></span><span class="mono c3 trunc" style="font-size: 11px; line-height: 15px">${id} · ${ctx}</span></span>
	${sel ? icon('check', 15, `color: ${t.accentInk}`) : ''}
	<span style="color: ${fav ? t.wait : t.ink4}; display: flex; margin-left: 4px">${icon('star', 14, fav ? `fill: ${t.wait}` : '')}</span>
</button>`;
const modelPop = (t) => `<div class="pop" role="dialog" aria-label="モデルと Thinking" style="bottom: 44px; left: 30px; width: 348px; padding: 0">
	<div class="row g8 none" style="height: 42px; padding: 0 12px">${icon('search', 15, `color: ${t.ink3}`)}<input aria-label="モデルを検索" placeholder="モデルを検索" style="flex: 1; font-size: 13px"><span class="f11 c3 nowrap">PC の Pi にも反映</span></div>
	<div class="hr"></div>
	<div class="col" style="padding: 5px">
		<div class="pop-label">お気に入り</div>
		${modelRow(t, { name: 'Claude Opus 5.5', id: 'anthropic/claude-opus-5-5', ctx: '200K', fav: true, sel: true })}
		${modelRow(t, { name: 'GPT-5 Codex', id: 'openai/gpt-5-codex', ctx: '400K', fav: true })}
		<div class="pop-label" style="margin-top: 2px">Anthropic</div>
		${modelRow(t, { name: 'Claude Sonnet 5.5', id: 'anthropic/claude-sonnet-5-5', ctx: '1M' })}
		${modelRow(t, { name: 'Claude Haiku 5.5', id: 'anthropic/claude-haiku-5-5', ctx: '200K' })}
	</div>
	<div class="hr"></div>
	<div class="col g8" style="padding: 10px 12px 12px">
		<div class="row"><span class="f12 w6 c1">Thinking</span><span class="grow"></span><span class="f11 c3">このモデルで使えるレベル</span></div>
		${seg(['off', 'min', 'low', 'med', 'high', 'xhigh'], 4, 'display: flex').replace(/class="seg-i/g, 'style="flex: 1" class="seg-i mono')}
	</div>
</div>`;
export const Model = {
	name: 'Model', title: 'モデル・Thinking', group: 'float',
	render: (t) => win(t, base(t, { composer: { on: 'model', above: modelPop(t) } })),
};

// ── 使用状況（入力欄から開くポップオーバー） ─────────────
const quota = (t, label, pct, note) => `<div class="col g4">
	<div class="row g8"><span class="f12 c2" style="width: 44px">${label}</span>${meter(t, pct, { n: 24, w: 6, h: 8, gap: 2 })}<span class="grow"></span><span class="mono ${pct >= 100 ? 'cf' : pct >= 80 ? 'cw' : 'c1'}" style="font-size: 11.5px">${pct}%</span></div>
	<div class="f11 c3" style="padding-left: 52px">${note}</div>
</div>`;
const usagePop = (t) => `<div class="pop" role="dialog" aria-label="使用状況" style="bottom: 44px; right: 38px; width: 372px; padding: 0">
	<div class="col g8" style="padding: 14px 14px 12px">
		<div class="row g8"><span class="f13 w6 c1">コンテキスト</span><span class="grow"></span><span class="mono c3" style="font-size: 11.5px">82K / 200K</span><span class="mono c1 w5" style="font-size: 12px">41%</span></div>
		${meter(t, 41, { n: 43, w: 6, h: 10, gap: 2 })}
		<div class="row g8" style="margin-top: 2px"><span class="f12 c3">このセッション · 24 メッセージ</span><span class="grow"></span><button class="tb">圧縮する<span class="mono c3" style="font-size: 11px; font-weight: 400">/compact</span></button></div>
	</div>
	<div class="hr"></div>
	<div class="col g10" style="padding: 12px 14px">
		<div class="row g8"><span class="f13 w6 c1">Claude</span><span class="grow"></span><span class="f11 c3">8:52 に取得</span></div>
		${quota(t, '5時間', 12, '13:52 にリセット（あと 3 時間）')}
		${quota(t, '週間', 67, '12/6 9:00 にリセット（あと 2 日 23 時間）')}
	</div>
	<div class="hr"></div>
	<div class="col g10" style="padding: 12px 14px">
		<div class="row g8"><span class="f13 w6 c1">Codex</span><span class="grow"></span><span class="f11 c3">10:51 に取得</span></div>
		${quota(t, '5時間', 12, '13:52 にリセット（あと 3 時間）')}
		${quota(t, '週間', 100, '12/8 10:52 にリセット（あと 5 日）')}
	</div>
	<div class="f11 c3" style="padding: 10px 14px 12px; background: ${t.raised}; box-shadow: inset 0 1px 0 ${t.line}; line-height: 17px; border-radius: 0 0 10px 10px">利用枠は、この PC の Pi の最新の応答から読み取った値です。ほかの端末での利用は、次の応答まで反映されません。</div>
</div>`;
export const Usage = {
	name: 'Usage', title: '使用状況', group: 'float',
	render: (t) => win(t, base(t, { composer: { on: 'usage', above: usagePop(t) } })),
};

// ── セッションのメニュー（⋯） ───────────────────────────
const sessionMenu = (t) => `<div class="pop" role="menu" style="top: 42px; right: 8px; width: 296px">
	<div class="pop-label">セッション</div>
	${mi(t, { icon: 'plus', label: '新しいセッション', cmd: '/new' })}
	${mi(t, { icon: 'history', label: '過去のセッションを開く…', cmd: '/resume', on: true })}
	${mi(t, { icon: 'tree', label: 'セッションツリー…', cmd: '/tree' })}
	${mi(t, { icon: 'fork', label: 'ここから分岐…', cmd: '/fork' })}
	${mi(t, { icon: 'compact', label: 'コンテキストを圧縮', cmd: '/compact' })}
	${mi(t, { icon: 'refresh', label: '再読み込み', cmd: '/reload' })}
	${sep()}
	<div class="pop-label">この Pi</div>
	<div class="row g8 f12" style="height: 26px; padding: 0 8px"><span class="c3">起動元</span><span class="grow"></span><span class="c1">PC のターミナル</span></div>
	<div class="row g8 f12" style="height: 26px; padding: 0 8px"><span class="c3">メッセージ</span><span class="grow"></span><span class="c1 tnum">24</span><span class="c4">·</span><span class="c3">トークン</span><span class="c1 tnum">182K</span></div>
	<div class="cmd" style="margin: 4px 3px 2px; height: 32px"><span class="c3">$</span><span class="grow trunc">pimate attach demo-4f2a</span><button class="ib x-hp" aria-label="コピー" style="width: 24px; height: 24px">${icon('copy', 13)}</button></div>
	<div class="f11 c3" style="padding: 2px 8px 4px; line-height: 16px">PC のターミナルから、同じ Pi の画面につなげます。</div>
	${sep()}
	${mi(t, { icon: 'power', label: 'この Pi を終了…', danger: true })}
</div>`;
export const Menu = {
	name: 'Menu', title: 'セッションのメニュー（⋯）', group: 'float',
	render: (t) => win(t, base(t, { head: { on: 'more' }, over: sessionMenu(t) })),
};

// ── 右クリックのメニュー ────────────────────────────────
const contextMenu = (t) => `<div class="pop" role="menu" style="left: 176px; top: 392px; width: 248px">
	${mi(t, { icon: 'arrowRight', label: '開く', keys: kbd('↩') })}
	${mi(t, { icon: 'diff', label: '変更を開く', keys: kbd('⌘', '⇧', 'D'), on: true })}
	${mi(t, { icon: 'agents', label: 'サブエージェント', keys: kbd('⌘', '⇧', 'S') })}
	${mi(t, { icon: 'pr', label: 'Issue と PR', keys: kbd('⌘', '⇧', 'G') })}
	${sep()}
	${mi(t, { icon: 'folder', label: 'フォルダのパスをコピー' })}
	${mi(t, { icon: 'terminal', label: 'attach のコマンドをコピー' })}
	${mi(t, { icon: 'plus', label: '同じフォルダで新しい Pi' })}
	${sep()}
	${mi(t, { icon: 'power', label: 'この Pi を終了…', danger: true })}
</div>`;
export const Context = {
	name: 'Context', title: '右クリックのメニュー', group: 'float',
	render: (t) => win(t, `${base(t, { side: { sel: 'shout', hover: 'auth' } })}${contextMenu(t)}`),
};

// ── 過去のセッションを開く（/resume） ───────────────────
const sRow = (t, { title, first, n, time, current, sel }) => `<button class="lr ${sel ? 'lr-sel' : 'x-hp'}" style="padding: 9px 12px; align-items: center">
	<span class="col grow">
		<span class="row g8"><span class="f13 w5 c1 trunc">${title}</span>${current ? `<span class="chip chip-run" style="height: 18px; padding: 0 6px; font-size: 11px">開いています</span>` : ''}</span>
		<span class="f12 c3 trunc" style="margin-top: 1px; font-feature-settings: 'palt' 0">${first}</span>
	</span>
	<span class="col none" style="align-items: flex-end"><span class="f12 c2 tnum">${time}</span><span class="f11 c3 tnum">${n} メッセージ</span></span>
</button>`;
export const Resume = {
	name: 'Resume', title: '過去のセッションを開く（/resume）', group: 'float',
	render: (t) => win(t, `${base(t)}
		${scrim(`<div class="dlg" role="dialog" aria-label="過去のセッションを開く" style="width: 640px">
			<div class="dlg-head"><h2 class="dlg-title">過去のセッションを開く</h2><span class="mono c3" style="font-size: 12px">/resume</span><span class="grow"></span><span class="crumb">${icon('folder', 13)}<span class="mono" style="font-size: 11.5px">~/code/demo</span></span></div>
			<div style="padding: 0 16px 10px"><div class="field field-focus">${icon('search', 15, `color: ${t.ink3}`)}<input aria-label="セッションを検索" placeholder="名前・最初のメッセージで検索" style="flex: 1"></div></div>
			<div class="col" style="padding: 0 8px 8px">
				${sRow(t, { title: '--shout フラグを追加', first: 'プロジェクトの構成を説明して', n: 24, time: '今', current: true })}
				${sRow(t, { title: 'CLI の引数の読み方を整理', first: 'process.argv を直接読んでいるところを、小さな関数にまとめて', n: 41, time: '昨日 18:20', sel: true })}
				${sRow(t, { title: 'vitest を入れる', first: 'テストの仕組みがないので、vitest を入れて最初の 1 件を書いて', n: 18, time: '11/28' })}
				${sRow(t, { title: 'README の英語を直す', first: 'README.md の英語を、意味を変えずに自然にして', n: 9, time: '11/25' })}
				${sRow(t, { title: '（名前なし）', first: 'npm publish の前に確認することを一覧にして', n: 6, time: '11/21' })}
			</div>
			<div class="dlg-foot">
				<span class="row g16 f11 c3">${hintKeys([[['↑', '↓'], '選ぶ'], [['esc'], '閉じる']])}</span>
				<span class="grow"></span>
				<button class="btn btn-quiet">キャンセル</button>
				<button class="btn btn-primary">このセッションを開く${icon('enter', 14)}</button>
			</div>
		</div>`)}`),
};

// ── セッションツリー（/tree） ───────────────────────────
// rails: 各段の縦線の有無。kind: u=自分 a=Pi
const node = (t, { depth = 0, rails = [], elbow, kind, text, time = '', label, on, cur, sel }) => {
	const cell = (i) => {
		const isElbow = elbow && i === depth - 1;
		const line = rails[i] || isElbow;
		return `<span aria-hidden="true" style="width: 22px; align-self: stretch; flex: none; position: relative">${line ? `<span style="position: absolute; left: 10px; top: 0; ${isElbow === 'last' ? 'height: 50%' : 'bottom: 0'}; width: 1px; background: ${t.lineStrong}"></span>` : ''}${isElbow ? `<span style="position: absolute; left: 10px; top: 50%; width: 10px; height: 1px; background: ${t.lineStrong}"></span>` : ''}</span>`;
	};
	let cells = '';
	for (let i = 0; i < depth; i++) cells += cell(i === depth - 1 && elbow === 'last' ? i : i);
	const dot = cur
		? `<span style="width: 10px; height: 10px; border-radius: 2.5px; background: ${t.accent}; box-shadow: 0 0 0 3px ${t.accentSoft}"></span>`
		: `<span style="width: 8px; height: 8px; border-radius: 2px; ${on ? `background: ${kind === 'u' ? t.ink2 : t.run}` : `box-shadow: inset 0 0 0 1.5px ${t.ink4}`}"></span>`;
	return `<button class="row ${sel ? 'lr-sel' : 'x-hp'}" style="height: 34px; padding: 0 10px 0 6px; border-radius: 8px; width: 100%; gap: 0">
		${cells}
		<span style="width: 22px; height: 100%; flex: none; display: flex; align-items: center; justify-content: center; position: relative">${dot}</span>
		<span class="f11 w6 none ${on ? 'c2' : 'c3'}" style="width: 30px; margin-left: 4px; text-align: left">${kind === 'u' ? '自分' : 'Pi'}</span>
		<span class="f13 trunc grow ${on ? 'c1' : 'c3'}" style="text-align: left; font-feature-settings: 'palt' 0">${text}</span>
		${label ? `<span class="tag" style="margin-left: 8px; font-family: inherit; background: ${t.waitSoft}; color: ${t.waitInk}; box-shadow: inset 0 0 0 1px ${t.waitLine}">${label}</span>` : ''}
		${cur ? `<span class="chip chip-run" style="height: 18px; padding: 0 6px; font-size: 11px; margin-left: 8px">いまここ</span>` : ''}
		<span class="mono c3 none" style="font-size: 11px; width: 44px; text-align: right">${time}</span>
	</button>`;
};
export const Tree = {
	name: 'Tree', title: 'セッションツリー（/tree）', group: 'float',
	render: (t) => win(t, `${base(t)}
		${scrim(`<div class="dlg" role="dialog" aria-label="セッションツリー" style="width: 720px">
			<div class="dlg-head"><h2 class="dlg-title">セッションツリー</h2><span class="mono c3" style="font-size: 12px">/tree</span><span class="grow"></span><span class="f12 c3">選んだところへ戻り、そこから続けます</span></div>
			<div class="hr"></div>
			<div class="col" style="padding: 8px">
				${node(t, { kind: 'u', text: 'プロジェクトの構成を説明して', time: '10:02', on: true })}
				${node(t, { kind: 'a', text: 'CLI の入口は src/cli.ts、あいさつ文の生成は src/greet.ts にまとまっています。', time: '10:02', on: true })}
				${node(t, { kind: 'u', text: '@src/greet.ts に --shout フラグを追加して。テストも書いて', time: '10:05', on: true })}
				${node(t, { depth: 1, elbow: 'mid', kind: 'a', text: 'greet() にオプションの引数を足して、CLI から渡します。', time: '10:05', on: true })}
				${node(t, { depth: 1, rails: [true], kind: 'u', text: 'テストは vitest の書き方に合わせて', time: '10:06', on: true, cur: true })}
				${node(t, { depth: 1, elbow: 'last', kind: 'a', text: 'フラグの名前を --loud にして、短い形 -l も足しました。', time: '昨日', label: '別の案', sel: true })}
				${node(t, { depth: 1, rails: [false], kind: 'u', text: '短い形はいらない。--loud だけにして', time: '昨日' })}
				${node(t, { depth: 1, rails: [false], kind: 'a', text: '-l を外して、--loud だけにしました。テストは 3 件とも通ります。', time: '昨日' })}
			</div>
			<div class="dlg-foot">
				<span class="row g12 f11 c3"><span class="row g6"><span style="width: 8px; height: 8px; border-radius: 2px; background: ${t.ink2}"></span>いまの枝</span><span class="row g6"><span style="width: 8px; height: 8px; border-radius: 2px; box-shadow: inset 0 0 0 1.5px ${t.ink4}"></span>ほかの枝</span></span>
				<span class="grow"></span>
				<button class="btn btn-quiet">ラベルを付ける</button>
				<button class="btn">ここから分岐</button>
				<button class="btn btn-primary">ここへ移る${icon('enter', 14)}</button>
			</div>
		</div>`)}`),
};

// ── 確認（終了・削除・停止）。既定のフォーカスはキャンセル ─
export const Confirm = {
	name: 'Confirm', title: '確認 — この Pi を終了', group: 'float',
	render: (t) => win(t, `${base(t)}
		${scrim(`<div class="dlg" role="alertdialog" aria-label="この Pi を終了" style="width: 440px">
			<div class="col" style="padding: 20px 20px 18px">
				<span class="row center" style="width: 36px; height: 36px; border-radius: 9px; background: ${t.failSoft}; color: ${t.failInk}; box-shadow: inset 0 0 0 1px ${t.failLine}">${icon('power', 18)}</span>
				<h2 class="f16 w6 c1" style="margin-top: 14px">この Pi を終了しますか？</h2>
				<p class="f13 c2" style="margin-top: 6px; line-height: 21px; font-feature-settings: 'palt' 0">作業中です。終了すると、いまの作業は途中で止まります。会話の履歴は PC に残り、あとで <span class="mono" style="font-size: 12px">/resume</span> から開けます。</p>
				<div class="card row g10" style="margin-top: 14px; padding: 10px 12px">
					${pixel(t, 'run')}
					<span class="col grow"><span class="f13 w5 c1 trunc">--shout フラグを追加</span><span class="f12 c3 trunc"><span class="mono" style="font-size: 11.5px">~/code/demo</span> · MacBook</span></span>
					<span class="mono c3" style="font-size: 11px">1:04</span>
				</div>
			</div>
			<div class="dlg-foot" style="justify-content: flex-end">
				<span class="f11 c3">${kbd('⇥')}</span><span class="f11 c3 grow">で「終了する」へ</span>
				<button class="btn focus">キャンセル</button>
				<button class="btn btn-danger">終了する</button>
			</div>
		</div>`)}`),
};

// ── キーボードショートカット（⌘/） ──────────────────────
const sc = (label, ...keys) => `<div class="row g8" style="height: 30px"><span class="f13 c1 grow trunc">${label}</span>${keys.map((k) => kbd(...k)).join('<span class="f11 c4" style="margin: 0 1px">/</span>')}</div>`;
const scGroup = (title, rows) => `<div class="col"><div class="label" style="margin-bottom: 4px">${title}</div>${rows.join('')}</div>`;
export const Shortcuts = {
	name: 'Shortcuts', title: 'キーボードショートカット', group: 'float',
	render: (t) => win(t, `${base(t)}
		${scrim(`<div class="dlg" role="dialog" aria-label="キーボードショートカット" style="width: 760px">
			<div class="dlg-head" style="padding-bottom: 14px"><h2 class="dlg-title">キーボードショートカット</h2><span class="grow"></span><button class="ib x-hp" aria-label="閉じる">${icon('x', 15)}</button></div>
			<div class="hr"></div>
			<div style="display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 22px 40px; padding: 18px 20px 20px">
				${scGroup('会話', [sc('送信', ['↩']), sc('改行', ['⇧', '↩']), sc('停止（作業中）', ['esc']), sc('入力欄へ', ['⌘', 'L']), sc('会話の末尾へ', ['⌘', 'End'])])}
				${scGroup('移動', [sc('Pi・コマンドを検索', ['⌘', 'K']), sc('新しい Pi', ['⌘', 'N']), sc('前の Pi ／ 次の Pi', ['⌘', '↑'], ['⌘', '↓']), sc('番号で Pi を選ぶ', ['⌘', '1'], ['⌘', '9']), sc('次の要対応へ', ['⌘', '⇧', 'A'])])}
				${scGroup('右ペイン', [sc('変更', ['⌘', '⇧', 'D']), sc('サブエージェント', ['⌘', '⇧', 'S']), sc('GitHub', ['⌘', '⇧', 'G']), sc('モデル・Thinking', ['⌘', '⇧', 'M']), sc('手前の面を閉じる', ['esc'])])}
				${scGroup('ウィンドウ', [sc('サイドバーを出す／隠す', ['⌘', 'B']), sc('次のペインへ', ['F6']), sc('文字を大きく／小さく', ['⌘', '+'], ['⌘', '−']), sc('設定', ['⌘', ',']), sc('この一覧', ['⌘', '/'])])}
			</div>
			<div class="dlg-foot" style="height: 44px"><span class="f12 c3">日本語の変換中の ↩ は確定だけで、送信しません。送信のキーは「設定 → 一般」で変えられます。</span></div>
		</div>`)}`),
};
