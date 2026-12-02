// 会話の画面（作業中・入力待ち）。会話の中身は他の画面でも使う。
import { chatHead, composer, diffLines, ic, icon, kbd, me, mention, meta, pixel, plusMinus, sidebar, slip, sum, tool, tools, win } from '../parts.mjs';

// `src/greet.ts` の変更（+6 −2）。Main のその場の差分と Review で同じものを使う。
export const GREET_DIFF = [
	['@', null, null, '@@ -1,6 +1,10 @@ export function greet'],
	['-', 1, null, 'export function greet([[name: string]]) {'],
	['+', null, 1, 'export function greet('],
	['+', null, 2, '  name: string,'],
	['+', null, 3, '  opts: { shout?: boolean } = {},'],
	['+', null, 4, ') {'],
	['-', 2, null, '  [[return]] `Hello, ${name}!`;'],
	['+', null, 5, '  [[const s =]] `Hello, ${name}!`;'],
	['+', null, 6, '  return opts.shout ? s.toUpperCase() : s;'],
	[' ', 3, 7, '}'],
	[' ', 4, 8, ''],
	[' ', 5, 9, 'export const VERSION = "0.2.0";'],
];

// 1つめのターン（完了。作業は要約に畳む）
export const turnDone = (t) => `
${me('プロジェクトの構成を説明して', { mt: 0 })}
<div style="margin-top: 14px">${sum(t, '18秒 作業 · ツール 4 回')}</div>
<div class="prose" style="margin-top: 4px">CLI の入口は ${ic('src/cli.ts')}、あいさつ文の生成は ${ic('src/greet.ts')} にまとまっています。</div>
${meta('claude-opus-5-5 · 6.2k in · 210 out')}`;

// 2つめのターン（作業中）
export const turnRunning = (t, o = {}) => `
${me(`${mention('@src/greet.ts')} に --shout フラグを追加して。テストも書いて`)}
<div style="margin-top: 14px">${sum(t, '4秒 考えた', { icon: icon('bulb', 13) })}</div>
<div class="prose" style="margin-top: 4px">${ic('greet()')} にオプションの引数を足して、CLI から渡します。</div>
${tools(t, `
	${tool(t, { name: 'read', arg: 'src/greet.ts', fact: '42 行' })}
	${tool(t, { name: 'edit', arg: 'src/greet.ts', hover: o.hover, open: o.diff, actions: o.hover ? `<button class="tb" style="font-family: inherit">差分を開く</button><button class="ib" aria-label="パスをコピー" style="width: 22px; height: 22px">${icon('copy', 13)}</button>` : '', fact: `<span class="row g6">${plusMinus(6, 2)}</span>` })}
	${o.diff ? `<div class="out" style="position: relative; z-index: 1"><div class="diff" style="padding: 4px 0">${diffLines(t, GREET_DIFF.slice(1, 9), { nums: false })}</div></div>` : ''}
	${tool(t, { name: 'write', arg: 'src/greet.test.ts', fact: `<span class="row g6">${plusMinus(18, 0)}</span>` })}
	${tool(t, { name: 'bash', arg: 'npm test', state: 'run', open: true, fact: '<span>12s</span>' })}
	<div class="out" style="position: relative; z-index: 1; margin-bottom: 0"><div class="out-body"><span class="c3">&gt; vitest run</span>
 <span class="ca">✓</span> src/greet.test.ts <span class="c3">(3 tests) 4ms</span>
 <span class="ca">⠹</span> src/cli.test.ts<span class="caret" style="height: 13px; vertical-align: -2px; margin-left: 6px"></span></div></div>
`)}`;

const queued = (t) => slip(t, {
	lead: `<span class="row g6 none c3">${icon('reply', 13)}割り込み待ち</span>`,
	body: `<span class="c1">README の使い方にも --shout の例を足して</span>`,
	actions: `<span class="c3 nowrap" style="font-size: 11px; padding-right: 6px">次の区切りで反映</span>`,
});

export const transcript = (inner, { pb = 18 } = {}) => `<div class="scroll"><div class="column" style="padding-bottom: ${pb}px">${inner}</div></div>`;

export const chatPanel = (t, o = {}) => `<main class="panel grow">
	${chatHead(t, o.head)}
	${transcript(o.body ?? turnDone(t) + turnRunning(t, o))}
	${composer(t, { running: true, tray: queued(t), ...o.composer })}
	${o.over ?? ''}
</main>`;

// ── ボード ──────────────────────────────────────────────
export const Main = {
	name: 'Main', title: '会話 — 作業中', group: 'chat',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'shout', hover: 'api' })}
		<div class="stage">${chatPanel(t, { hover: true, diff: true, head: { agents: 0 }, composer: { focus: true, text: 'テストは vitest の書き方に合わせて<span class="caret"></span>' } })}</div>`),
};

// 入力待ち: Pi からの質問は会話の中に出す（モーダルにしない）
const option = (t, n, title, desc, on) => `<label class="rowt g10" style="padding: 9px 12px; border-radius: 8px; ${on ? `background: ${t.panel}; box-shadow: 0 0 0 1px ${t.accent}, ${t.focusRing}` : ''}">
	<span class="radio ${on ? 'radio-on' : ''}" style="margin-top: 3px"></span>
	<span class="col grow"><span class="f13 w5 c1">${title}</span><span class="f12 c3">${desc}</span></span>
	<span class="kbd" style="margin-top: 2px; ${on ? '' : `background: ${t.panel}; box-shadow: inset 0 0 0 1px ${t.line}`}">${n}</span>
</label>`;
export const questionCard = (t) => `<section class="card" style="margin-top: 14px; padding: 14px 6px 6px" aria-label="Pi からの質問">
	<div class="row g8" style="padding: 0 12px">
		${pixel(t, 'wait')}<span class="f12 w6 cw">Pi からの質問</span>
		<span class="grow"></span>
		<span class="f11 c3">1 / 1</span>
	</div>
	<h2 class="f15 w6 c1" style="padding: 8px 12px 10px">メールリンクの実装方式は？</h2>
	<div class="col g2">
		${option(t, 1, '既存の認証 API を拡張', '変更は 3 ファイル程度', true)}
		${option(t, 2, '外部の Magic Link サービスを使う', 'SDK の追加と環境変数が必要', false)}
		${option(t, 3, '今回は UI の整理だけ', '認証方式は変更しない', false)}
		<label class="row g10" style="padding: 6px 12px 6px 12px">
			<span class="radio" ></span>
			<span class="field grow" style="height: 30px"><input aria-label="その他" placeholder="その他（自由に入力）" style="flex: 1; color: ${t.ink}"></span>
			<span class="kbd" style="background: ${t.panel}; box-shadow: inset 0 0 0 1px ${t.line}">4</span>
		</label>
	</div>
	<div class="row g8" style="padding: 10px 8px 6px 12px">
		<span class="row g6 f11 c3">${kbd('↑', '↓')}選ぶ</span>
		<span class="grow"></span>
		<button class="btn btn-quiet btn-sm">キャンセル<span class="kbd" style="margin-left: 2px">esc</span></button>
		<button class="btn btn-primary btn-sm">回答する<span class="row g2" style="margin-left: 2px"><span class="kbd ${t.dark ? 'kbd-on-accent-dark' : 'kbd-on-accent'}">⌘</span><span class="kbd ${t.dark ? 'kbd-on-accent-dark' : 'kbd-on-accent'}">↩</span></span></button>
	</div>
</section>`;
export const turnWaiting = (t) => `
${me('ログイン画面をメールリンク認証に対応させて', { mt: 0 })}
<div style="margin-top: 14px">${sum(t, '52秒 作業 · ツール 7 回 · 読み取りのみ')}</div>
<div class="prose" style="margin-top: 4px">現状の構成を確認しました。</div>
<ul class="prose col g2" style="margin-top: 6px; padding-left: 4px">
	<li class="row g10"><span class="c4">–</span><span>${ic('LoginForm.tsx')} はパスワード入力のみ</span></li>
	<li class="row g10"><span class="c4">–</span><span>認証は ${ic('/api/session')} に集約</span></li>
</ul>
<div class="prose" style="margin-top: 10px">実装方針を選んでください。</div>
${questionCard(t)}`;

export const Waiting = {
	name: 'Waiting', title: '会話 — 入力待ち（Pi からの質問）', group: 'chat',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'login' })}
		<div class="stage"><main class="panel grow">
			${chatHead(t, { title: 'ログイン画面の改修', path: '~/work/web', status: `<span class="chip chip-wait">${pixel(t, 'wait')}入力待ち</span>`, changes: null })}
			${transcript(turnWaiting(t), { pb: 20 })}
			${composer(t, { locked: true, placeholder: '上の質問に回答すると入力できます', usage: [18, 12, 100], ctx: '18%' })}
		</main></div>`),
};
