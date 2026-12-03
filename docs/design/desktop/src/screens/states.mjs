// 状態: 再接続・未確認・送信先の変更、PC で操作が必要、狭いウィンドウ、Linux。
import { chatHead, composer, ic, icon, inspector, kbd, me, mention, meta, pixel, sidebar, slip, sum, tool, tools, win } from '../parts.mjs';
import { chatPanel, transcript, turnDone, turnRunning } from './chat.mjs';
import { reviewBody } from './inspector.mjs';

// ── 再接続・未確認・PC 側でのセッション切り替え ─────────
const turnsEdge = (t) => `
${me('タイムアウトしたときの再試行をまとめて', { mt: 0 })}
<div style="margin-top: 14px">${sum(t, '41秒 作業 · ツール 6 回 · 3 ファイル編集')}</div>
<div class="prose" style="margin-top: 4px">再試行の処理を ${ic('withRetry()')} に共通化しました。タイムアウトしたときは、最大 3 回までやり直します。</div>
${meta('claude-sonnet-5-5 · 18.4k in · 640 out')}
${me('lint のエラーも直して', { style: `background: transparent; box-shadow: inset 0 0 0 1px ${t.waitLine}; color: ${t.ink2}` })}
<div class="row g8 f12" style="align-self: flex-end; margin-top: 6px">
	<span class="row g6 cw">${icon('clock', 13)}届いたか未確認</span>
	<span class="c3">自動では送り直しません。つながったら履歴で確かめます。</span>
	<span class="c4">下書きへ戻す</span>
</div>
<div class="row g10" style="margin-top: 26px">
	<span class="hr" style="flex: 1 1 0"></span>
	<span class="row g6 f12 c3 none">${icon('terminal', 13)}PC のターミナルで <span class="mono" style="font-size: 11.5px">/resume</span> されました</span>
	<span class="hr" style="flex: 1 1 0"></span>
</div>
<div class="row g8 f12 center" style="margin-top: 6px"><span class="c3">API クライアントのリファクタ</span>${icon('arrowRight', 12, `color: ${t.ink4}`)}<span class="c1 w6">エラー処理の見直し</span></div>
<div class="prose" style="margin-top: 22px">エラーメッセージを ${ic('errors.ts')} にまとめ、文言を日本語にそろえました。</div>
${meta('昨日 · claude-sonnet-5-5 · 9.1k in · 380 out')}`;

export const Reconnect = {
	name: 'Reconnect', title: '再接続・未確認・送信先の変更', group: 'state',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'poc', offline: true, patch: { poc: { name: 'エラー処理の見直し', cwd: '~/work/api', time: '4分' } } })}
		<div class="stage"><main class="panel grow">
			${chatHead(t, { title: 'エラー処理の見直し', path: '~/work/api', machine: 'mini-server', machineIcon: 'server', agents: 0, changes: { files: 3, add: 48, del: 31 }, status: `<span class="chip chip-wait">${pixel(t, 'run')}再接続中</span>` })}
			<div class="row g10 none" style="height: 36px; padding: 0 10px 0 16px; background: ${t.waitSoft}; box-shadow: inset 0 -1px 0 ${t.waitLine}">
				<span class="cw" style="display: flex">${icon('offline', 14)}</span>
				<span class="f12 cw w5">mini-server につなぎ直しています</span>
				<span class="f12 cw" style="opacity: 0.86">直前の会話を表示しています。つながるまで送信できません。</span>
				<span class="grow"></span>
				<button class="btn btn-sm" style="height: 24px">今すぐつなぎ直す</button>
			</div>
			${transcript(turnsEdge(t))}
			${composer(t, {
				model: 'Sonnet 5.5', thinking: 'medium', usage: [62, 12, 100], ctx: '62%', empty: true,
				text: '型エラーも合わせて直して',
				tray: slip(t, { kind: 'wait', lead: `<span class="row g6 none w6">${icon('alert', 13)}送信先が変わりました</span>`, body: `この下書きは「エラー処理の見直し」に送られます`, actions: `<button class="btn btn-sm" style="height: 24px">確認する</button>` }),
			})}
		</main></div>`),
};

// ── PC で操作が必要（アプリから操作できない Extension の画面） ─
const turnsAttach = (t) => `
${me('ローカルのブランチを一覧にして', { mt: 0 })}
<div style="margin-top: 14px">${sum(t, '6秒 作業 · ツール 1 回')}</div>
<div class="prose" style="margin-top: 4px">ブランチは 14 本あり、そのうち 6 本は ${ic('main')} にマージ済みです。</div>
${meta('claude-sonnet-5-5 · 4.8k in · 160 out')}
${me('コミット履歴を見ながら、不要なブランチを整理して')}
<div style="margin-top: 14px">${sum(t, '9秒 作業 · ツール 2 回')}</div>
<div class="prose" style="margin-top: 4px">グラフを開きました。削除するブランチを選んでください。</div>
<section class="card" style="margin-top: 14px; padding: 16px" aria-label="PC で操作が必要">
	<div class="row g10">
		<span class="row center none" style="width: 32px; height: 32px; border-radius: 8px; background: ${t.waitSoft}; box-shadow: inset 0 0 0 1px ${t.waitLine}; color: ${t.waitInk}">${icon('terminal', 16)}</span>
		<span class="col grow"><span class="f14 w6 c1">PC のターミナルで操作が必要です</span><span class="f12 c3">Extension「git-graph」の画面</span></span>
	</div>
	<p class="f13 c2" style="margin-top: 12px; line-height: 21px; font-feature-settings: 'palt' 0">この画面は、アプリからは操作できません。PC で操作が終わるまで、Pi はこのまま待ちます。</p>
	<div class="cmd" style="margin-top: 12px; background: ${t.panel}"><span class="c3">$</span><span class="grow trunc">pimate attach ops-91c2</span><button class="gb x-hp" style="font-family: inherit">${icon('copy', 14)}コピー</button></div>
	<div class="f12 c3" style="margin-top: 8px">PC のターミナルで実行すると、同じ Pi の画面が開きます。<span class="mono" style="font-size: 11.5px">Ctrl+\\</span> で切り離しても、Pi は動き続けます。</div>
</section>`;

export const Attach = {
	name: 'Attach', title: 'PC で操作が必要', group: 'state',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'login', patch: { login: { name: 'ブランチの整理', subHtml: `<span class="cw">PC で操作待ち · git-graph</span>`, time: '2分' } } })}
		<div class="stage"><main class="panel grow">
			${chatHead(t, { title: 'ブランチの整理', path: '~/work/api', agents: 0, changes: null, status: `<span class="chip chip-wait">${pixel(t, 'wait')}PC で操作待ち</span>` })}
			${transcript(turnsAttach(t), { pb: 20 })}
			${composer(t, { locked: true, placeholder: 'PC での操作が終わると入力できます', model: 'Sonnet 5.5', thinking: 'medium', usage: [24, 12, 100], ctx: '24%' })}
		</main></div>`),
};

// ── 狭いウィンドウ ──────────────────────────────────────
// 1080px 未満: 右ペインは会話の上に重ねる（会話の下書きは残る）
export const Medium = {
	name: 'Medium', title: '幅 1080px 未満 — 右ペインを重ねる', group: 'state', w: 1000, h: 720,
	render: (t) => win(t, `
		${sidebar(t, { sel: 'shout', style: 'width: 248px' })}
		<div class="stage rel">
			<main class="panel grow">
				${chatHead(t, { on: 'diff', agents: 0 })}
				${transcript(turnDone(t) + turnRunning(t, {}))}
				${composer(t, { running: true, text: 'テストは vitest の書き方に合わせて' })}
			</main>
			${inspector(t, 0, reviewBody(t), { w: 440, style: `position: absolute; top: 8px; right: 8px; bottom: 8px; z-index: 10; box-shadow: ${t.shadowDialog}` })}
		</div>`, { w: 1000, h: 720 }),
};
// 760px 未満: 会話だけ。サイドバーはボタンか ⌘B で重ねて出す
export const Compact = {
	name: 'Compact', title: '幅 760px 未満 — サイドバーを重ねる', group: 'state', w: 600, h: 720,
	render: (t) => win(t, `
		<div class="stage" style="padding-left: 8px">
			<main class="panel grow">
				${chatHead(t, { narrow: true, compact: true })}
				${transcript(turnRunning(t, {}))}
				${composer(t, { running: true, text: 'テストは vitest の書き方に合わせて', hint: false })}
			</main>
		</div>
		<div class="scrim" style="justify-content: flex-start; align-items: stretch; padding: 8px">
			<div style="display: flex; background: ${t.base}; border-radius: 10px; box-shadow: ${t.shadowDialog}; overflow: hidden">${sidebar(t, { sel: 'shout' })}</div>
		</div>`, { w: 600, h: 720 }),
};

// ── Linux（GNOME）。ウィンドウの操作は右上、修飾キーは Ctrl ─
const winControls = (t) => `<span class="row g6 none" style="margin-left: 8px; padding-right: 4px">${['minus', 'square', 'x'].map((n) => `<span class="row center" style="width: 24px; height: 24px; border-radius: 50%; background: ${t.sunken}; color: ${t.ink2}">${icon(n, 12)}</span>`).join('')}</span>`;
export const Linux = {
	name: 'Linux', title: 'Linux（GNOME）— タイトルバーなしのウィンドウ', group: 'state', w: 1280, h: 800,
	render: (t) => win(t, `
		${sidebar(t, { sel: 'shout', linux: true })}
		<div class="stage">${chatPanel(t, { head: { agents: 0, linuxControls: winControls(t) }, composer: { linux: true } })}</div>`, { w: 1280, h: 800 }),
};
