// 右ペイン（インスペクター）: 変更・サブエージェント・GitHub。会話を隠さずに横で見比べる。
import { chatHead, composer, diffLines, esc, ic, icon, inspector, kbd, me, mention, meta, pixel, plusMinus, seg, sidebar, slip, statusChip, sum, tag, tool, tools, vr, win } from '../parts.mjs';
import { GREET_DIFF, transcript, turnDone, turnRunning } from './chat.mjs';

// ── 変更レビュー ────────────────────────────────────────
const TEST_DIFF = [
	['+', null, 1, 'import { describe, expect, it } from "vitest";'],
	['+', null, 2, 'import { greet } from "./greet";'],
	['+', null, 3, ''],
	['+', null, 4, 'describe("greet", () => {'],
	['+', null, 5, '  it("名前を入れてあいさつする", () => {'],
	['+', null, 6, '    expect(greet("Pi")).toBe("Hello, Pi!");'],
	['+', null, 7, '  });'],
	['+', null, 8, ''],
	['+', null, 9, '  it("--shout で大文字にする", () => {'],
	['+', null, 10, '    const loud = greet("Pi", { shout: true });'],
	['+', null, 11, '    expect(loud).toBe("HELLO, PI!");'],
	['+', null, 12, '  });'],
];
export const fileHead = (t, { st, dir = '', name, add, del, open, note }) => `<div class="fh">
	${icon(open ? 'chevDown' : 'chevRight', 12, `color: ${t.ink3}`)}
	<span class="fbadge ${st === 'M' ? '' : `fbadge-${st}`}">${st}</span>
	<span class="mono trunc grow"><span class="c3">${dir}</span><span class="c1 w5">${name}</span></span>
	${note ? `<span class="f11 c3 nowrap">${note}</span>` : ''}
	<span class="row g6 f11 none">${plusMinus(add, del)}</span>
</div>`;

export const reviewBody = (t) => `
	<div class="row g8 none" style="height: 44px; padding: 0 12px">
		${seg(['このターン', 'セッション全体'], 0)}
		<span class="grow"></span>
		<span class="f12 c3 nowrap">3 ファイル</span><span class="row g6 f11">${plusMinus(26, 2)}</span>
		<button class="ib x-hp" aria-label="すべて畳む" style="margin-left: 2px">${icon('compact', 15)}</button>
	</div>
	<div class="fill clip col">
		${fileHead(t, { st: 'M', dir: 'src/', name: 'greet.ts', add: 6, del: 2, open: true })}
		<div class="diff rel" style="padding: 0 0 6px">
			${diffLines(t, GREET_DIFF, { sel: [7, 8] })}
			<span class="abs row" style="right: 10px; top: ${26 + 8 * 20 + 4}px; z-index: 2">
				<button class="btn btn-sm" style="height: 26px; font-family: inherit; gap: 5px; padding: 0 8px; box-shadow: ${t.shadowPop}; color: ${t.accentInk}; font-weight: 600">${icon('quote', 13)}下書きに引用</button>
			</span>
		</div>
		${fileHead(t, { st: 'A', dir: 'src/', name: 'greet.test.ts', add: 18, open: true, note: '新規' })}
		<div class="diff" style="padding: 0 0 6px">${diffLines(t, TEST_DIFF.map(([k, , b, c]) => [k, '', b, c]))}</div>
		${fileHead(t, { st: 'M', name: 'README.md', add: 2 })}
	</div>
	<footer class="row g8 none" style="height: 52px; padding: 0 10px 0 14px; box-shadow: inset 0 1px 0 ${t.line}">
		<span class="f12 c3 grow">行を選ぶと、その行を下書きに引用できます</span>
		<button class="btn btn-sm">この変更について依頼</button>
	</footer>`;

export const Review = {
	name: 'Review', title: '変更レビュー', group: 'inspector',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'shout' })}
		<div class="stage">
			<main class="panel grow">
				${chatHead(t, { on: 'diff', agents: 0 })}
				${transcript(turnDone(t) + turnRunning(t, {}))}
				${composer(t, { running: true, focus: true, text: `<span class="ref">${icon('quote', 12)}src/greet.ts:5-6</span>この 2 行は 1 行にまとめられる？<span class="caret"></span>` })}
			</main>
			${inspector(t, 0, reviewBody(t))}
		</div>`),
};

// ── サブエージェント ────────────────────────────────────
const child = (t, { state, title, agent, sub, time, sel }) => `<button class="lr ${sel ? 'lr-sel' : 'x-hp'}" style="padding: 7px 10px">
	<span style="margin-top: 2px; display: flex">${pixel(t, state)}</span>
	<span class="col grow">
		<span class="row g6"><span class="f13 w5 c1 trunc">${title}</span>${tag(agent)}<span class="grow"></span><span class="mono c3 none" style="font-size: 11px">${time}</span></span>
		<span class="f12 trunc" style="margin-top: 1px">${sub}</span>
	</span>
</button>`;

const agentsBody = (t) => `
	<div class="col none" style="padding: 6px 6px 8px">
		<div class="sect" style="padding: 0 6px 0 10px"><span>並列レビュー</span>${tag('pi-subagents')}<span class="c3 w4">バックグラウンド</span><span class="grow"></span><button class="tb tb-danger" style="height: 24px; padding: 0 6px">すべて停止…</button></div>
		${child(t, { state: 'run', title: '正しさのレビュー', agent: 'reviewer', sub: `<span class="mono c3">read src/api/client.ts</span>`, time: '4:12', sel: true })}
		${child(t, { state: 'run', title: 'テストのレビュー', agent: 'reviewer', sub: `<span class="mono c3">bash npm test -- auth</span>`, time: '4:12' })}
		${child(t, { state: 'done', title: '複雑さのレビュー', agent: 'reviewer', sub: `<span class="c3">完了 · 指摘 2 件</span>`, time: '2:40' })}
		<button class="sect x-hp" style="padding: 0 6px 0 10px; border-radius: 6px; margin-top: 2px; width: 100%">${icon('chevRight', 12)}<span>以前の実行</span><span class="count" style="height: 16px; min-width: 16px">2</span></button>
	</div>
	<div class="hr"></div>
	<div class="row g8 none" style="height: 46px; padding: 0 8px 0 14px">
		<span class="f14 w6 c1 trunc">正しさのレビュー</span>
		<span class="f12 c3 nowrap">reviewer · Sonnet 5.5</span>
		<span class="grow"></span>
		${statusChip(t, 'run', '作業中', '4:12')}
		<button class="ib x-hp" aria-label="一時停止">${icon('pause', 15)}</button>
		<button class="ib x-hp" aria-label="このサブエージェントを停止" style="color: ${t.failInk}">${icon('stop', 15)}</button>
	</div>
	<div class="fill clip col" style="justify-content: flex-end; padding: 0 14px">
		<div class="col" style="padding-bottom: 12px">
			<section class="card" style="padding: 10px 12px 11px">
				<div class="label">親の Pi からの依頼</div>
				<p class="f13 c1" style="margin-top: 4px; line-height: 21px; font-feature-settings: 'palt' 0">${ic('src/auth/')} 以下を正しさの観点でレビューしてください。期限切れの判定、トークン更新、エラー時の扱いを重点的に見て、指摘は重要度順に。</p>
			</section>
			<div style="margin-top: 10px">${sum(t, '5秒 考えた', { icon: icon('bulb', 13) })}</div>
			${tools(t, `
				${tool(t, { name: 'ls', arg: 'src/auth/', fact: '6 件' })}
				${tool(t, { name: 'read', arg: 'src/auth/session.ts', fact: '128 行' })}
				${tool(t, { name: 'read', arg: 'src/auth/refresh.ts', fact: '96 行' })}
				${tool(t, { name: 'grep', arg: 'expiresAt src/', fact: '7 件' })}
			`)}
			<p class="f13 c1" style="margin-top: 8px; line-height: 21px; font-feature-settings: 'palt' 0">${ic('session.ts')} は期限の判定に端末の時刻を使っています。サーバーと時刻がずれていると、期限切れのトークンを有効と判定するおそれがあります。</p>
			${me('トークンの更新が同時に走るケースを優先して見て', { mt: 14, style: 'font-size: 13px; line-height: 21px; max-width: 86%' })}
			<div class="f11 c3" style="align-self: flex-end; margin-top: 4px">あなた · 割り込み</div>
			${tools(t, `
				${tool(t, { name: 'grep', arg: 'refreshPromise src/', fact: '3 件' })}
				${tool(t, { name: 'read', arg: 'src/api/client.ts', state: 'run', fact: '<span>8s</span>' })}
			`)}
		</div>
	</div>
	<footer class="none" style="padding: 0 10px 10px">
		<div class="composer" style="border-radius: 10px">
			<div class="row g6" style="height: 40px; padding: 0 6px 0 12px">
				<span class="grow ph f13">このサブエージェントに指示…</span>
				<span class="send send-wide send-off" aria-hidden="true">割り込む${icon('arrowUp', 14)}</span>
			</div>
		</div>
	</footer>`;

const turnAgents = (t) => `
${me('正しさ・テスト・複雑さの 3 つの観点で、並列にレビューして。バックグラウンドでいいよ', { mt: 0 })}
<div style="margin-top: 14px">${sum(t, '6秒 作業 · ツール 1 回', { open: true })}</div>
${tools(t, tool(t, { name: 'subagent', arg: 'reviewer × 3 · 並列', state: 'run', fact: `<span class="ca" style="font-family: inherit">2 実行中 · 1 完了</span>` }))}
<div class="prose" style="margin-top: 8px">レビュアーを 3 人、バックグラウンドで起動しました。終わりしだい、指摘を重要度順にまとめて報告します。</div>
${meta('claude-opus-5-5 · 15k in · 120 out')}`;

export const agentsSlip = (t, { open = true } = {}) => slip(t, {
	lead: `<span class="row g8 none c1 w5">${pixel(t, 'run')}サブエージェント</span>`,
	body: `<span class="c3">2 実行中 · 1 完了</span>`,
	actions: open ? `<span class="f12 c3 nowrap" style="padding-right: 6px">右に表示中</span>` : `<button class="tb" style="padding: 0 6px">開く${icon('chevRight', 12)}</button>`,
});

export const Subagents = {
	name: 'Subagents', title: 'サブエージェント', group: 'inspector',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'auth' })}
		<div class="stage">
			<main class="panel grow">
				${chatHead(t, { title: '認証まわりのレビュー', path: '~/work/api', on: 'agents', agents: 2, changes: null, status: `<span class="chip">${pixel(t, 'idle')}待機</span>` })}
				${transcript(turnAgents(t))}
				${composer(t, { tray: agentsSlip(t), usage: [34, 12, 100], ctx: '34%' })}
			</main>
			${inspector(t, 1, agentsBody(t), { counts: ['', '2', ''] })}
		</div>`),
};

// ── GitHub（Issue と PR。読み取り専用） ─────────────────
const ci = (t, state, label) => `<span class="row g4 none f11 ${state === 'fail' ? 'cf' : state === 'run' ? 'ca' : 'c3'}">${state === 'ok' ? icon('check', 12, `color: ${t.accentInk}`) : pixel(t, state, 12)}${label}</span>`;
const prRow = (t, { n, title, branch, time, review, reviewCls = 'c3', ciState, ciLabel, sel }) => `<button class="lr ${sel ? 'lr-sel' : 'x-hp'}" style="padding: 8px 10px">
	<span style="margin-top: 2px; color: ${t.accentInk}; display: flex">${icon('pr', 15)}</span>
	<span class="col grow">
		<span class="row g6"><span class="f13 w5 c1 trunc grow">${title}</span><span class="mono c3 none" style="font-size: 11px">#${n}</span></span>
		<span class="row g8 f11 c3" style="margin-top: 2px"><span class="mono trunc" style="font-size: 11px">${branch}</span><span class="${reviewCls} nowrap">${review}</span>${ci(t, ciState, ciLabel)}<span class="grow"></span><span class="nowrap">${time}</span></span>
	</span>
</button>`;
const check = (t, state, name, note) => `<div class="row g8" style="height: 28px"><span style="width: 14px; display: flex; justify-content: center">${state === 'ok' ? icon('check', 13, `color: ${t.accentInk}`) : pixel(t, state)}</span><span class="mono c1" style="font-size: 12px">${name}</span><span class="grow"></span><span class="f11 ${state === 'run' ? 'ca' : 'c3'}">${note}</span></div>`;

const githubBody = (t) => `
	<div class="row g8 none" style="height: 44px; padding: 0 8px 0 12px">
		${seg([`プルリクエスト <span class="c3 tnum" style="font-weight: 400">3</span>`, `Issue <span class="c3 tnum" style="font-weight: 400">12</span>`], 0)}
		<span class="grow"></span>
		<span class="mono c3 trunc" style="font-size: 11.5px">demo/api</span>
		<button class="ib x-hp" aria-label="読み直す">${icon('refresh', 14)}</button>
	</div>
	<div class="col none" style="padding: 0 6px 6px">
		${prRow(t, { n: 128, title: 'トークン更新の競合を直す', branch: 'fix/refresh-race', time: '2時間前', review: 'レビュー待ち', ciState: 'run', ciLabel: 'CI 2/3', sel: true })}
		${prRow(t, { n: 126, title: 'API クライアントを fetch に移す', branch: 'refactor/fetch-client', time: '昨日', review: '承認済み', reviewCls: 'ca', ciState: 'ok', ciLabel: 'CI 成功' })}
		${prRow(t, { n: 121, title: '依存パッケージの更新', branch: 'chore/deps', time: '3日前', review: '修正の依頼', reviewCls: 'cw', ciState: 'fail', ciLabel: 'CI 失敗' })}
	</div>
	<div class="hr"></div>
	<div class="fill clip col" style="padding: 14px 16px 0">
		<div class="row g8"><span class="chip chip-run" style="padding: 0 7px">${icon('pr', 12)}オープン</span><span class="mono c3" style="font-size: 12px">#128</span><span class="grow"></span><span class="f12 c3">mika · 2時間前</span></div>
		<h2 class="f16 w6 c1" style="margin-top: 8px">トークン更新の競合を直す</h2>
		<div class="row g6 f12 c3" style="margin-top: 6px">${tag('fix/refresh-race')}${icon('arrowRight', 12)}${tag('main')}<span class="grow"></span><span>4 ファイル</span><span class="row g6 f11">${plusMinus(84, 31)}</span></div>
		<p class="f13 c1" style="margin-top: 12px; line-height: 21px; font-feature-settings: 'palt' 0">複数のリクエストが同時に 401 を受けると、更新が重複して走っていました。${ic('refreshPromise')} を共有して、更新を 1 回にまとめます。</p>
		<ul class="col g2 f13 c1" style="margin-top: 6px; line-height: 21px; font-feature-settings: 'palt' 0">
			<li class="row g8"><span class="c4">–</span>${ic('client.ts')} の再試行を 1 か所に集約</li>
			<li class="row g8"><span class="c4">–</span>同時実行のテストを追加</li>
		</ul>
		<div class="label" style="margin-top: 16px">チェック</div>
		<div class="col" style="margin-top: 4px">
			${check(t, 'ok', 'build', '1分12秒')}
			${check(t, 'run', 'test', '実行中')}
			${check(t, 'ok', 'lint', '18秒')}
		</div>
		<div class="label" style="margin-top: 14px">レビュー</div>
		<div class="row g8 f13 c1" style="height: 28px; margin-top: 4px"><span style="width: 14px; display: flex; justify-content: center">${pixel(t, 'wait')}</span>sota<span class="grow"></span><span class="f11 cw">レビュー待ち</span></div>
		<div class="f11 c3" style="margin-top: 10px">本文とコメントは一部だけ表示しています。全文は GitHub で確認できます。</div>
	</div>
	<footer class="row g8 none" style="height: 52px; padding: 0 10px 0 14px; box-shadow: inset 0 1px 0 ${t.line}">
		<button class="tb">GitHub で開く${icon('external', 13)}</button>
		<span class="grow"></span>
		<button class="btn btn-sm">Pi に依頼</button>
	</footer>`;

const turnApi = (t) => `
${me(`${mention('@src/api/client.ts')} の再試行をまとめたい。いまの流れを教えて`, { mt: 0 })}
<div style="margin-top: 14px">${sum(t, '24秒 作業 · ツール 5 回 · 読み取りのみ')}</div>
<div class="prose" style="margin-top: 4px">再試行は 2 か所にあります。${ic('request()')} の中と、${ic('withAuth()')} の 401 の処理です。後者はトークンを更新してから 1 回だけやり直します。</div>
<div class="prose" style="margin-top: 10px">同じ問題を扱う PR が開いています。重ならないよう、先に確認するのがよさそうです。</div>
${meta('claude-opus-5-5 · 21k in · 340 out')}`;

export const GitHub = {
	name: 'GitHub', title: 'GitHub — Issue と PR', group: 'inspector',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'api' })}
		<div class="stage">
			<main class="panel grow">
				${chatHead(t, { title: 'API クライアントのリファクタ', path: '~/work/api', on: 'github', agents: 0, changes: null, status: `<span class="chip">${pixel(t, 'idle')}待機</span>` })}
				${transcript(turnApi(t))}
				${composer(t, { focus: true, usage: [52, 12, 100], ctx: '52%', text: `<span class="ref">${icon('pr', 12)}#128 トークン更新の競合を直す</span>この PR と重ならないように進めて<span class="caret"></span>` })}
			</main>
			${inspector(t, 2, githubBody(t), { counts: ['', '', ''] })}
		</div>`),
};
