// 画面をまたいで使う部品。どの関数もテーマ t を受け取り、クラスつきの HTML を返す。
import { icon, mark, meter, pixel, usageGlyph } from './icons.mjs';
import { esc } from './inline.mjs';
import { SIZE } from './tokens.mjs';

export { esc, icon, mark, meter, pixel, usageGlyph };

// ── 小さな部品 ──────────────────────────────────────────
export const kbd = (...keys) => `<span class="kbds">${keys.map((k) => `<span class="kbd">${k}</span>`).join('')}</span>`;
export const kbdBase = (t, ...keys) => `<span class="kbds">${keys.map((k) => `<span class="kbd" style="background: ${t.hoverBase}">${k}</span>`).join('')}</span>`;
export const sw = (on) => `<span class="sw ${on ? 'sw-on' : ''}" aria-hidden="true"><span class="sw-k ${on ? 'sw-k-on' : ''}"></span></span>`;
export const seg = (items, on, style = '') => `<span class="seg" style="${style}">${items.map((s, i) => `<span class="seg-i ${i === on ? 'seg-on' : ''}">${s}</span>`).join('')}</span>`;
export const vr = (t, h = 16) => `<span aria-hidden="true" style="width: 1px; height: ${h}px; background: ${t.line}; flex: none; margin: 0 4px"></span>`;
export const lights = () => `<div class="lights" aria-hidden="true"><span class="light" style="background: #FF5F57"></span><span class="light" style="background: #FEBC2E"></span><span class="light" style="background: #28C840"></span></div>`;
export const ic = (s) => `<code class="ic">${esc(s)}</code>`;
export const mention = (s) => `<span class="mention">${esc(s)}</span>`;
export const tag = (s) => `<span class="tag">${esc(s)}</span>`;
export const plusMinus = (add, del) => `${add ? `<span class="mono cadd">+${add}</span>` : ''}${del ? `<span class="mono cdel">−${del}</span>` : ''}`;

// ── ウィンドウ ──────────────────────────────────────────
export const win = (t, inner, { w = SIZE.window[0], h = SIZE.window[1] } = {}) =>
	`<div class="win x-pm ${t.dark ? 'x-d' : 'x-l'}" style="width: ${w}px; height: ${h}px">${inner}</div>`;

// ── サイドバー ──────────────────────────────────────────
// 一覧の単位は実行中の Pi。要対応を最上段に集め、その下にマシンごと。
export const PIS = {
	login: { state: 'wait', name: 'ログイン画面の改修', cwd: '~/work/web', note: 'メールリンクの実装方式は？', time: '今' },
	deps: { state: 'fail', name: '依存パッケージの更新', cwd: '~/work/api', note: 'npm ci が終了コード 1', time: '3時間' },
	shout: { state: 'run', name: '--shout フラグを追加', cwd: '~/code/demo', time: '1:04' },
	auth: { state: 'run', name: '認証まわりのレビュー', cwd: '~/work/api', agents: 2, time: '5分' },
	api: { state: 'idle', name: 'API クライアントのリファクタ', cwd: '~/work/api', time: '12分' },
	readme: { state: 'idle', name: 'README の整理', cwd: '~/code/website', origin: 'phone', time: '1時間' },
	poc: { state: 'idle', name: 'PiMate PoC', cwd: '~/projects/PiMate', time: '昨日' },
	batch: { state: 'idle', name: '夜間バッチの調査', cwd: '~/ops/batch', origin: 'bot', time: '2日' },
};
export const piRow = (t, id, o = {}) => {
	const p = { ...PIS[id], ...(o.patch?.[id] ?? {}) };
	const sel = o.sel === id;
	const hover = o.hover === id;
	let sub;
	if (p.subHtml) sub = p.subHtml;
	else if (p.state === 'wait') sub = `<span class="cw">質問 · ${esc(p.note)}</span>`;
	else if (p.state === 'fail') sub = `<span class="cf">失敗 · ${esc(p.note)}</span>`;
	else {
		sub = `<span class="mono" style="font-size: 11px">${esc(p.cwd)}</span>`;
		if (p.origin === 'phone') sub += `<span class="c4"> · </span>スマホで起動`;
		if (p.origin === 'bot') sub += `<span class="c4"> · </span>Grok Bot`;
		if (p.agents) sub += `<span class="c4"> · </span>子 ${p.agents} 実行中`;
	}
	const strong = p.state === 'wait' || p.state === 'fail';
	return `<button class="pi ${sel ? 'pi-sel' : hover ? 'pi-hover' : 'x-hb'}${o.focus === id ? ' focus' : ''}">
	<span style="margin-top: 2px; display: flex">${pixel(t, p.state)}</span>
	<span class="col grow">
		<span class="row g8"><span class="pi-name trunc grow"${strong ? ' style="font-weight: 600"' : ''}>${esc(p.name)}</span><span class="pi-time">${p.state === 'run' && !p.agents ? `<span class="mono" style="font-size: 11px">${p.time}</span>` : p.time}</span></span>
		<span class="pi-sub trunc">${sub}</span>
	</span>
</button>`;
};
export const grp = (t, ic16, name, right = '') => `<div class="grp">${ic16}<span class="grow trunc">${name}</span>${right}</div>`;
export const addHere = (t) => `<button class="ib x-hb" aria-label="このマシンで新しい Pi" style="width: 22px; height: 22px; margin-right: -4px; color: ${t.ink3}">${icon('plus', 13)}</button>`;

export const sidebar = (t, o = {}) => `<nav class="side" aria-label="Pi の一覧"${o.style ? ` style="${o.style}"` : ''}>
	<div class="side-top">${o.linux ? `<span class="row g8" style="margin-left: -4px">${mark(t, 16)}<span class="f13 w6 c1">PiMate</span></span>` : lights()}<span class="grow"></span><button class="ib x-hb" aria-label="サイドバーを隠す">${icon('sidebar', 16)}</button></div>
	<div class="side-acts">
		<button class="nav ${o.page === 'new' ? '' : 'nav-primary'}"${o.page === 'new' ? ` style="background: ${t.selBase}; color: ${t.ink}; box-shadow: 0 0 0 1px ${t.accent}, ${t.focusRing}"` : ''}>${icon('plus', 15)}<span class="grow" style="text-align: left">新しい Pi</span>${kbd(o.linux ? 'Ctrl' : '⌘', 'N')}</button>
		<button class="nav x-hb${o.searchFocus ? ' focus' : ''}">${icon('search', 15)}<span class="grow" style="text-align: left">検索</span>${kbdBase(t, o.linux ? 'Ctrl' : '⌘', 'K')}</button>
	</div>
	<div class="side-list">
		${o.list ?? `${grp(t, icon('bell', 13, `color: ${t.waitInk}`), `<span class="cw">要対応</span>`, `<span class="count count-wait">2</span>`)}
		${piRow(t, 'login', o)}${piRow(t, 'deps', o)}
		${grp(t, icon('laptop', 13), 'MacBook', addHere(t))}
		${piRow(t, 'shout', o)}${piRow(t, 'auth', o)}${piRow(t, 'api', o)}${piRow(t, 'readme', o)}
		${grp(t, icon('server', 13), 'mini-server', o.offline ? `<span class="row g6 cw" style="font-weight: 500">${pixel(t, 'run', 12)}再接続中</span>` : addHere(t))}
		${piRow(t, 'poc', o)}${piRow(t, 'batch', o)}`}
	</div>
	<div class="side-foot">
		<button class="gb x-hb${o.page === 'settings' ? ' gb-on' : ''}">${icon('settings', 15)}設定</button>
		<span class="grow"></span>
		<button class="ib x-hb" aria-label="キーボードショートカット">${icon('keyboard', 16)}</button>
	</div>
</nav>`;

// ── 会話のヘッダー ──────────────────────────────────────
// 左に名前とマシン／フォルダ、右に状態と右ペインの入口（変更・サブエージェント・GitHub）、⋯。
export const statusChip = (t, state, label, time) => {
	const cls = state === 'run' ? 'chip-run' : state === 'wait' ? 'chip-wait' : state === 'fail' ? 'chip-fail' : '';
	return `<span class="chip ${cls}">${pixel(t, state)}${label}${time ? `<span class="mono" style="font-size: 11px; opacity: 0.86">${time}</span>` : ''}</span>`;
};
export const chatHead = (t, o = {}) => {
	const on = o.on;
	const changes = o.changes === undefined ? { files: 3, add: 26, del: 2 } : o.changes;
	return `<header class="head${o.line === false ? '' : ' head-line'}">
	${o.narrow ? `<span style="width: 62px; flex: none; margin-left: -6px; display: flex">${lights()}</span><button class="ib x-hp" aria-label="サイドバーを開く" style="margin-left: -8px">${icon('sidebar', 16)}</button>` : ''}
	<h1 class="title trunc" style="max-width: ${o.narrow ? 60 : 46}%">${esc(o.title ?? '--shout フラグを追加')}</h1>
	<div class="crumb" style="margin-left: 4px${o.narrow ? '; display: none' : ''}">${icon(o.machineIcon ?? 'laptop', 13)}<span class="nowrap">${o.machine ?? 'MacBook'}</span><span class="c4">/</span><span class="mono trunc" style="font-size: 11.5px">${esc(o.path ?? '~/code/demo')}</span></div>
	<span class="grow"></span>
	${o.status ?? statusChip(t, 'run', '作業中', '1:04')}
	${o.compact ? '' : `${vr(t)}
	<button class="gb ${on === 'diff' ? 'gb-on' : 'x-hp'}" aria-label="変更">${icon('diff', 15)}${changes ? `<span class="tnum">${changes.files}</span><span class="row g4" style="font-size: 11px">${plusMinus(changes.add, changes.del)}</span>` : ''}</button>
	<button class="gb ${on === 'agents' ? 'gb-on' : 'x-hp'}" aria-label="サブエージェント">${icon('agents', 15)}${o.agents ? `<span class="tnum">${o.agents}</span>` : ''}</button>
	<button class="ib ${on === 'github' ? 'ib-on-accent' : 'x-hp'}" aria-label="GitHub の Issue と PR">${icon('pr', 15)}</button>`}
	<button class="ib ${on === 'more' ? 'ib-on' : 'x-hp'}" aria-label="セッションのメニュー">${icon('more', 16)}</button>
	${o.linuxControls ?? ''}
</header>`;
};

// ── 会話の部品 ──────────────────────────────────────────
export const me = (html, { mt = 26, style = '' } = {}) => `<div class="me" style="margin-top: ${mt}px; ${style}">${html}</div>`;
export const sum = (t, text, { open = false, icon: ic16 = '' } = {}) => `<button class="sum x-hi">${ic16}${text}${icon(open ? 'chevDown' : 'chevRight', 12, `color: ${t.ink4}`)}</button>`;
export const meta = (text) => `<div class="meta" style="margin-top: 8px">${text}</div>`;

// ツールの行。state: ok / run / fail / wait
const toolState = (t, state) => state === 'ok'
	? `<span aria-hidden="true" style="width: 14px; height: 14px; flex: none; display: inline-flex; align-items: center; justify-content: center"><span style="width: 6px; height: 6px; border-radius: 1.5px; background: ${t.run}; opacity: ${t.dark ? 0.75 : 0.7}"></span></span>`
	: pixel(t, state);
export const tool = (t, o) => `<div class="tool ${o.hover ? 'tool-hover' : 'x-hp'}">
	<span style="display: flex; position: relative; z-index: 1; background: ${o.hover ? t.hoverPanel : (o.bg ?? t.panel)}; padding: 2px 0">${toolState(t, o.state ?? 'ok')}</span>
	<span class="tool-name">${o.name}</span><span class="tool-arg trunc">${o.arg ?? ''}</span>
	<span class="tool-fact">${o.actions ?? ''}${o.fact ?? ''}${icon(o.open ? 'chevDown' : 'chevRight', 12, `color: ${t.ink4}`)}</span>
</div>`;
// ツールの並び。左のレールで1つの作業としてつなぐ。
export const tools = (t, inner, { bg } = {}) => `<div class="col rel" style="margin-top: 6px">
	<span aria-hidden="true" style="position: absolute; left: 6.5px; top: 16px; bottom: 16px; width: 1px; background: ${t.lineStrong}"></span>
	${inner}
</div>`;

// コードの色づけ（TypeScript 風の最小限）。[[ ]] で囲んだ部分は語単位の強調。
const KW = new Set(['export', 'function', 'const', 'return', 'import', 'from', 'let', 'if', 'else', 'async', 'await', 'new', 'type', 'interface', 'true', 'false', 'null', 'undefined', 'describe', 'it']);
const tokenize = (code) => {
	let out = '';
	const re = /(\/\/.*$)|(`(?:[^`\\]|\\.)*`|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')|(\b\d+(?:\.\d+)?\b)|([A-Za-z_$][\w$]*)|([\s\S])/gm;
	for (const m of code.matchAll(re)) {
		if (m[1]) out += `<span class="com">${esc(m[1])}</span>`;
		else if (m[2]) out += `<span class="str">${esc(m[2])}</span>`;
		else if (m[3]) out += `<span class="num">${esc(m[3])}</span>`;
		else if (m[4]) out += KW.has(m[4]) ? `<span class="kw">${esc(m[4])}</span>` : esc(m[4]);
		else out += esc(m[5]);
	}
	return out;
};
export const hl = (code, mark = '') => code.split(/(\[\[[\s\S]*?\]\])/).map((part) => part.startsWith('[[')
	? `<span class="${mark}">${tokenize(part.slice(2, -2))}</span>`
	: tokenize(part)).join('');

// 差分の行。spec: [種類, 旧行, 新行, コード]。種類は ' ' / '+' / '-' / '@'
export const diffLines = (t, spec, { nums = true, sel = [], plain = false } = {}) => spec.map(([kind, a, b, code], i) => {
	if (kind === '@') return `<div class="dl dl-hunk">${nums ? '<span class="dn"></span><span class="dn"></span>' : ''}<span class="dm"></span><span class="dc">${esc(code)}</span></div>`;
	const cls = kind === '+' ? 'dl-add' : kind === '-' ? 'dl-del' : '';
	const ink = kind === '+' ? t.addInk : kind === '-' ? t.delInk : t.ink3;
	const bar = sel.includes(i) ? `box-shadow: inset 2px 0 0 ${t.accent}` : kind === '+' ? `box-shadow: inset 2px 0 0 ${t.addBar}` : kind === '-' ? `box-shadow: inset 2px 0 0 ${t.delBar}` : '';
	const body = plain ? esc(code.replace(/\[\[|\]\]/g, '')) : hl(code, kind === '+' ? 'hl-add' : 'hl-del');
	return `<div class="dl ${cls}${sel.includes(i) ? ' dl-sel' : ''}" style="${bar}">${nums ? `<span class="dn">${a ?? ''}</span><span class="dn">${b ?? ''}</span>` : ''}<span class="dm" style="color: ${ink}">${kind === ' ' ? '' : kind === '-' ? '−' : '+'}</span><span class="dc">${body}</span></div>`;
}).join('');

// ── 入力欄 ──────────────────────────────────────────────
export const modelChip = (t, o = {}) => `<button class="gb ${o.on === 'model' ? 'ib-on' : 'x-hp'}" style="gap: 5px">${o.model ?? 'Opus 5.5'}<span class="c3" style="font-weight: 400">${o.thinking ?? 'high'}</span>${icon('chevDown', 12, `color: ${t.ink3}`)}</button>`;
export const usageChip = (t, o = {}) => `<button class="gb ${o.on === 'usage' ? 'ib-on' : 'x-hp'}" aria-label="使用状況" style="gap: 7px">${usageGlyph(t, o.usage ?? [41, 12, 100])}<span class="mono c3" style="font-size: 11px">${o.ctx ?? '41%'}</span></button>`;
export const composer = (t, o = {}) => {
	const mod = o.linux ? 'Ctrl' : '⌘';
	const send = o.locked
		? `<span class="send send-off" aria-hidden="true">${icon('arrowUp', 15)}</span>`
		: o.running
			? `<button class="send send-wide${o.empty ? ' send-off' : ''}">割り込む${icon('arrowUp', 14)}</button>`
			: `<button class="send${o.empty ? ' send-off' : ''}" aria-label="送信">${icon('arrowUp', 15)}</button>`;
	return `<div class="dock">
	${o.tray ? `<div class="tray">${o.tray}</div>` : ''}
	<div class="composer${o.focus ? ' composer-focus' : ''}${o.locked ? ' composer-off' : ''} rel">
		${o.above ?? ''}
		${o.attachments ?? ''}
		<div class="composer-text">${o.text ?? `<span class="ph">${o.placeholder ?? 'Pi に指示…　/ でコマンド　@ でファイル'}</span>`}</div>
		<div class="composer-bar">
			<button class="ib x-hp" aria-label="画像を添付"${o.locked ? ` style="color: ${t.ink4}"` : ''}>${icon('plus', 16)}</button>
			${modelChip(t, o)}
			<span class="grow"></span>
			${usageChip(t, o)}
			${o.running ? `<button class="gb x-hp" style="color: ${t.ink}; padding: 0 8px 0 6px; box-shadow: inset 0 0 0 1px ${t.lineStrong}; margin: 0 6px 0 2px">${icon('stop', 14)}停止<span class="kbd" style="height: 16px; margin-left: 1px">esc</span></button>` : '<span style="width: 4px"></span>'}
			${send}
		</div>
	</div>
	${o.hint === false ? '' : `<div class="hint">
		<span class="row g6">${kbd(o.linux ? 'Enter' : '↩')}送信</span><span class="row g6">${kbd(o.linux ? 'Shift' : '⇧', o.linux ? 'Enter' : '↩')}改行</span>
		<span class="grow"></span>
		<span class="row g6">${kbd(mod, 'K')}コマンド</span>
	</div>`}
</div>`;
};
// 入力欄の上の1行
export const slip = (t, { kind = '', lead, body, actions = '' }) => `<div class="slip ${kind ? `slip-${kind}` : ''}">${lead}<span class="grow trunc">${body}</span>${actions}</div>`;

// ── 右ペイン（インスペクター）の枠 ───────────────────────
export const inspector = (t, tab, body, o = {}) => {
	const tabs = [['変更', 'diff', o.counts?.[0] ?? '3'], ['サブエージェント', 'agents', o.counts?.[1] ?? ''], ['GitHub', 'pr', o.counts?.[2] ?? '']];
	return `<aside class="panel" aria-label="インスペクター" style="width: ${o.w ?? SIZE.inspector}px; flex: none; ${o.style ?? ''}">
	<header class="head head-line" style="padding: 0 8px 0 10px; gap: 2px">
		${tabs.map(([label, ic16, n], i) => `<button class="gb ${i === tab ? '' : 'x-hp'}" style="${i === tab ? `color: ${t.ink}; background: ${t.sunken}; font-weight: 600` : `color: ${t.ink3}`}">${icon(ic16, 14)}${label}${n ? `<span class="tnum" style="font-weight: 500; color: ${t.ink3}">${n}</span>` : ''}</button>`).join('')}
		<span class="grow"></span>
		<button class="ib x-hp" aria-label="右ペインを閉じる">${icon('x', 15)}</button>
		${o.linuxControls ?? ''}
	</header>
	${body}
</aside>`;
};

// ── メニュー ────────────────────────────────────────────
export const mi = (t, o) => `<button class="mi ${o.on ? 'mi-on' : o.sel ? 'mi-sel' : 'x-hp'}${o.danger ? ' mi-danger' : ''}"${o.style ? ` style="${o.style}"` : ''}>${o.icon ? icon(o.icon, 15, o.danger ? '' : `color: ${t.ink3}`) : o.lead ?? ''}<span class="${o.grow === false ? '' : 'grow trunc'}" style="text-align: left">${o.label}</span>${o.cmd ? `<span class="mi-cmd">${o.cmd}</span>` : ''}${o.keys ? `<span class="mi-k">${o.keys}</span>` : ''}${o.right ?? ''}</button>`;
export const sep = () => '<div class="sep"></div>';
