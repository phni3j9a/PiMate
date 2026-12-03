// 会話の本文の見え方: 表・コード・画像・添付、コマンドの候補。
import { chatHead, composer, ic, icon, kbd, mark, me, mention, meta, pixel, plusMinus, sidebar, sum, tag, tool, tools, win } from '../parts.mjs';
import { transcript, turnDone, turnRunning } from './chat.mjs';

// 画面の写真の見本（小さな Web ページ）。broken: 見出しの下が空きすぎている
const shot = (t, { w, h, broken = false, label }) => {
	const c = t.dark ? { bg: '#1E232B', bar: '#2A303A', ink: '#5B6472', hi: t.accent } : { bg: '#FFFFFF', bar: '#EEF0F3', ink: '#C3C8D0', hi: t.accent };
	const k = w / 208;
	return `<span class="tile" role="img" aria-label="${label}" style="width: ${w}px; height: ${h}px; display: flex; flex-direction: column; background: ${c.bg}">
		<span style="height: ${Math.round(14 * k)}px; background: ${c.bar}; display: flex; align-items: center; gap: ${3 * k}px; padding: 0 ${6 * k}px"><span style="width: ${18 * k}px; height: ${4 * k}px; border-radius: 1px; background: ${c.ink}"></span><span style="flex: 1"></span><span style="width: ${10 * k}px; height: ${4 * k}px; border-radius: 1px; background: ${c.ink}"></span><span style="width: ${10 * k}px; height: ${4 * k}px; border-radius: 1px; background: ${c.ink}"></span></span>
		<span style="flex: 1; display: flex; flex-direction: column; align-items: center; padding-top: ${14 * k}px">
			<span style="width: 56%; height: ${9 * k}px; border-radius: 2px; background: ${c.ink}"></span>
			<span style="height: ${(broken ? 30 : 9) * k}px; align-self: stretch; ${broken ? `background: repeating-linear-gradient(135deg, transparent 0 4px, ${t.failSoft} 4px 8px); box-shadow: inset 0 1px 0 ${t.failLine}, inset 0 -1px 0 ${t.failLine}; margin: ${4 * k}px 0` : ''}"></span>
			<span style="width: 70%; height: ${4 * k}px; border-radius: 1px; background: ${c.ink}; opacity: 0.6"></span>
			<span style="width: 48%; height: ${4 * k}px; border-radius: 1px; background: ${c.ink}; opacity: 0.6; margin-top: ${4 * k}px"></span>
			<span style="width: ${34 * k}px; height: ${11 * k}px; border-radius: ${3 * k}px; background: ${c.hi}; margin-top: ${9 * k}px"></span>
		</span>
	</span>`;
};

const table = (t) => {
	const th = (s) => `<div class="th">${s}</div>`;
	const td = (s, style = '') => `<div class="td" style="${style}">${s}</div>`;
	return `<div style="display: grid; grid-template-columns: minmax(0, 1.25fr) minmax(0, 0.5fr) minmax(0, 2fr); border-radius: 8px; overflow: hidden; box-shadow: inset 0 0 0 1px ${t.line}; margin-top: 12px">
		${th('ファイル')}${th('変更')}${th('理由')}
		${td(ic('styles/hero.css'))}${td(`<span class="row g6 f12" style="height: 20px">${plusMinus(4, 6)}</span>`)}${td(`${ic('margin')} と ${ic('gap')} が二重にかかっていた`)}
		${td(ic('components/Hero.tsx'))}${td(`<span class="row g6 f12" style="height: 20px">${plusMinus(2, 1)}</span>`)}${td('モバイル用のクラスが重複していた')}
	</div>`;
};
const codeBlock = (t) => `<div class="out" style="margin: 12px 0 0">
	<div class="out-head"><span>css</span><span class="c4">·</span><span class="c2">styles/hero.css</span><span class="grow"></span><button class="gb x-hp" style="height: 24px; font-family: inherit; font-size: 11.5px; padding: 0 6px">${icon('copy', 13)}コピー</button></div>
	<div class="out-body" style="color: ${t.ink}; line-height: 20px"><span class="kw">@media</span> (max-width: <span class="num">768px</span>) {
  .hero { gap: <span class="num">24px</span>; }        <span class="com">/* margin-top は外した */</span>
}</div>
</div>`;

const turnRich = (t) => `
<div class="me" style="margin-top: 0; padding: 8px 8px 8px 8px">
	<div class="row g6">${shot(t, { w: 126, h: 84, label: '直す前の画面' })}${shot(t, { w: 126, h: 84, broken: true, label: '崩れている画面' })}</div>
	<div style="padding: 6px 5px 0">この 2 枚を見比べて、崩れているところを直して</div>
</div>
<div style="margin-top: 14px">${sum(t, '1分12秒 作業 · ツール 9 回 · 2 ファイル編集')}</div>
<div class="prose" style="margin-top: 4px">幅 768px 以下で、見出しの下の余白が 2 倍になっていました。原因は 2 か所です。</div>
${table(t)}
${codeBlock(t)}
<div class="prose" style="margin-top: 12px">直したあとの表示です。</div>
<div class="row g8" style="margin-top: 8px">${shot(t, { w: 184, h: 116, label: '直したあとの画面' })}</div>
${meta('claude-opus-5-5 · 31k in · 890 out')}`;

const attachments = (t) => `<div class="row g8" style="padding: 10px 12px 0">
	<span class="rel" style="display: flex">${shot(t, { w: 84, h: 56, label: '添付した画像' })}<button class="abs row center" aria-label="添付を外す" style="right: -6px; top: -6px; width: 18px; height: 18px; border-radius: 50%; background: ${t.ink}; color: ${t.panel}">${icon('x', 10)}</button></span>
	<span class="col" style="justify-content: flex-end"><span class="f11 c3">1 / 4 枚 · 212 KB</span></span>
</div>`;

export const Rich = {
	name: 'Rich', title: '会話 — 表・コード・画像・添付', group: 'chat',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'readme', patch: { readme: { time: '今' } } })}
		<div class="stage"><main class="panel grow">
			${chatHead(t, { title: 'README の整理', path: '~/code/website', agents: 0, changes: { files: 2, add: 6, del: 7 }, status: `<span class="chip">${pixel(t, 'idle')}待機</span>` })}
			${transcript(turnRich(t), { pb: 16 })}
			${composer(t, { focus: true, attachments: attachments(t), text: 'タブレットの幅でも確かめて<span class="caret"></span>', usage: [28, 12, 100], ctx: '28%' })}
		</main></div>`),
};

// ── コマンドの候補（/ を打つと出る） ────────────────────
const cmdRow = (t, { name, desc, src, sel }) => `<button class="mi ${sel ? 'mi-sel' : 'x-hp'}" style="height: 34px">
	<span class="mono w5" style="font-size: 12.5px; width: 132px; text-align: left; flex: none">${name}</span>
	<span class="f12 c3 trunc grow" style="text-align: left">${desc}</span>
	<span class="f11 c3 none">${src}</span>
</button>`;
const commandPop = (t) => `<div class="pop" role="listbox" aria-label="コマンドの候補" style="bottom: calc(100% + 6px); left: 0; width: 520px">
	${cmdRow(t, { name: '/resume', desc: '過去のセッションを開く', src: '組み込み', sel: true })}
	${cmdRow(t, { name: '/reload', desc: 'Extension・Skill・設定を読み直す', src: '組み込み' })}
	${cmdRow(t, { name: '/review', desc: '変更を観点ごとにレビューする', src: 'Skill' })}
	${cmdRow(t, { name: '/release-notes', desc: 'リリースノートの下書きを作る', src: 'Extension' })}
	<div class="sep"></div>
	<div class="row g16 f11 c3" style="height: 24px; padding: 0 8px">
		<span class="row g6">${kbd('↑', '↓')}選ぶ</span><span class="row g6">${kbd('⇥')}補完</span><span class="row g6">${kbd('↩')}実行</span>
		<span class="grow"></span><span>選んでも自動では送信しません</span>
	</div>
</div>`;
export const Commands = {
	name: 'Commands', title: '会話 — コマンドの候補', group: 'chat',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'shout' })}
		<div class="stage"><main class="panel grow">
			${chatHead(t, { agents: 0, status: `<span class="chip">${pixel(t, 'idle')}待機</span>`, })}
			${transcript(turnDone(t))}
			${composer(t, { focus: true, above: commandPop(t), text: `<span class="mono" style="font-size: 13px">/re</span><span class="caret"></span>` })}
		</main></div>`),
};

// ── 画像のドロップ（入力欄に重ねて受け口を出す） ─────────
const dropZone = (t) => `<div class="abs col center" style="inset: 0; z-index: 3; border-radius: 12px; background: ${t.accentSoft}; box-shadow: inset 0 0 0 1.5px ${t.accent}; align-items: center; gap: 4px">
	<span class="row g8 f14 w6 ca">${icon('image', 18)}ここに画像をドロップ</span>
	<span class="f12 ca" style="opacity: 0.86">あと 3 枚 · 1 枚 512 KB まで（大きい画像は縮めて添付します）</span>
</div>`;
export const Drop = {
	name: 'Drop', title: '会話 — 画像をドロップ', group: 'chat',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'readme', patch: { readme: { time: '今' } } })}
		<div class="stage"><main class="panel grow">
			${chatHead(t, { title: 'README の整理', path: '~/code/website', agents: 0, changes: { files: 2, add: 6, del: 7 }, status: `<span class="chip">${pixel(t, 'idle')}待機</span>` })}
			${transcript(turnRich(t), { pb: 16 })}
			${composer(t, { attachments: attachments(t), above: dropZone(t), text: 'タブレットの幅でも確かめて', usage: [28, 12, 100], ctx: '28%' })}
		</main></div>`),
};

// ── 画像を大きく見る ────────────────────────────────────
export const Viewer = {
	name: 'Viewer', title: '画像を大きく見る', group: 'float',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'readme', patch: { readme: { time: '今' } } })}
		<div class="stage"><main class="panel grow">
			${chatHead(t, { title: 'README の整理', path: '~/code/website', agents: 0, changes: { files: 2, add: 6, del: 7 }, status: `<span class="chip">${pixel(t, 'idle')}待機</span>` })}
			${transcript(turnRich(t), { pb: 16 })}
			${composer(t, { text: 'タブレットの幅でも確かめて', usage: [28, 12, 100], ctx: '28%' })}
		</main></div>
		<div class="scrim col" role="dialog" aria-label="画像" style="background: ${t.dark ? 'rgba(5,6,8,0.92)' : 'rgba(17,21,28,0.90)'}; justify-content: flex-start; align-items: stretch">
			<div class="row g8" style="height: 52px; padding: 0 12px 0 88px; color: #E9ECF1">
				<span class="f13 w6">直したあとの画面</span><span class="f12" style="color: #AEB5C0">3 / 3 · Pi の回答</span>
				<span class="grow"></span>
				<span class="row g2" style="background: rgba(255,255,255,0.10); border-radius: 7px; padding: 2px">
					<button class="ib" aria-label="縮小" style="color: #E9ECF1">${icon('minus', 15)}</button>
					<span class="mono" style="font-size: 11.5px; width: 44px; text-align: center; color: #E9ECF1">100%</span>
					<button class="ib" aria-label="拡大" style="color: #E9ECF1">${icon('plus', 15)}</button>
				</span>
				<button class="ib" aria-label="閉じる" style="color: #E9ECF1; margin-left: 4px">${icon('x', 16)}</button>
			</div>
			<div class="row center" style="flex: 1 1 0; min-height: 0; gap: 20px; padding: 0 20px">
				<button class="ib" aria-label="前の画像" style="width: 36px; height: 36px; border-radius: 50%; background: rgba(255,255,255,0.10); color: #E9ECF1">${icon('chevLeft', 18)}</button>
				<span style="display: flex; box-shadow: 0 24px 72px rgba(0,0,0,0.5); border-radius: 8px">${shot(t, { w: 880, h: 556, label: '直したあとの画面' })}</span>
				<span class="ib" aria-hidden="true" style="width: 36px; height: 36px; border-radius: 50%; background: rgba(255,255,255,0.05); color: #535A66">${icon('chevRight', 18)}</span>
			</div>
			<div class="row center g8" style="height: 92px">
				<span style="display: flex; opacity: 0.6">${shot(t, { w: 78, h: 52, label: '直す前の画面' })}</span>
				<span style="display: flex; opacity: 0.6">${shot(t, { w: 78, h: 52, broken: true, label: '崩れている画面' })}</span>
				<span style="display: flex; border-radius: 9px; box-shadow: 0 0 0 2px #FFFFFF">${shot(t, { w: 78, h: 52, label: '直したあとの画面' })}</span>
			</div>
			<div class="row center g16 f11" style="height: 32px; color: #AEB5C0; padding-bottom: 12px">${[[['←', '→'], '前後'], [['⌘', '+'], '拡大'], [['esc'], '閉じる']].map(([keys, label]) => `<span class="row g6"><span class="kbds">${keys.map((k) => `<span class="kbd" style="background: rgba(255,255,255,0.14); color: #E9ECF1">${k}</span>`).join('')}</span>${label}</span>`).join('')}</div>
		</div>`),
};

// ── 空のセッション ──────────────────────────────────────
const hintCard = (t, key, title, body) => `<div class="col g6 grow" style="padding: 12px 14px 13px; border-radius: 10px; box-shadow: inset 0 0 0 1px ${t.line}">
	<span class="row g8"><span class="kbd" style="height: 20px; min-width: 20px">${key}</span><span class="f13 w6 c1">${title}</span></span>
	<span class="f12 c3" style="line-height: 18px">${body}</span>
</div>`;
export const Empty = {
	name: 'Empty', title: '会話 — 空のセッション', group: 'chat',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'api', patch: { api: { name: '新しいセッション', cwd: '~/work/web', time: '今' } } })}
		<div class="stage"><main class="panel grow">
			${chatHead(t, { title: '新しいセッション', path: '~/work/web', agents: 0, changes: null, status: `<span class="chip">${pixel(t, 'idle')}待機</span>` })}
			<div class="col center" style="flex: 1 1 0; min-height: 0; align-items: center; padding: 0 24px">
				<div class="col" style="width: 100%; max-width: 640px; align-items: flex-start">
					${mark(t, 34)}
					<h2 class="h1" style="margin-top: 18px">何から始めますか？</h2>
					<p class="f14 c2" style="margin-top: 6px; font-feature-settings: 'palt' 0"><span class="mono" style="font-size: 13px">~/work/web</span> の Pi が待機しています。PC のターミナルの Pi と、同じ会話です。</p>
					<div class="row g10" style="margin-top: 22px; align-self: stretch; align-items: stretch">
						${hintCard(t, '/', 'コマンド', `<span class="mono" style="font-size: 11.5px">/resume</span> で過去のセッションを開く、<span class="mono" style="font-size: 11.5px">/tree</span> で途中へ戻る`)}
						${hintCard(t, '@', 'ファイル', 'ファイル名を書くと、Pi がその中身を読んで答えます')}
						${hintCard(t, icon('image', 12), '画像', 'ドラッグ＆ドロップか貼り付けで、4 枚まで添付できます')}
					</div>
				</div>
			</div>
			${composer(t, { focus: true, text: '<span class="caret" style="margin: 0 1px 0 0"></span><span class="ph">Pi に指示…　/ でコマンド　@ でファイル</span>', usage: [0, 12, 100], ctx: '0%', empty: true })}
		</main></div>`),
};

// ── 失敗で終わったターン ────────────────────────────────
const turnFailed = (t) => `
${me('依存パッケージを最新にして、テストが通るか確かめて', { mt: 0 })}
<div style="margin-top: 14px">${sum(t, '2分08秒 作業 · ツール 4 回 · 1 ファイル編集', { open: true })}</div>
${tools(t, `
	${tool(t, { name: 'bash', arg: 'npm outdated', fact: '6 件' })}
	${tool(t, { name: 'edit', arg: 'package.json', fact: `<span class="row g6">${plusMinus(6, 6)}</span>` })}
	${tool(t, { name: 'bash', arg: 'npm ci', state: 'fail', open: true, fact: `<span class="cf">終了コード 1</span><span>48s</span>` })}
	<div class="out" style="position: relative; z-index: 1; margin-bottom: 0; box-shadow: inset 0 0 0 1px ${t.failLine}"><div class="out-body"><span class="c3">npm error code ERESOLVE</span>
<span class="cf">npm error ERESOLVE could not resolve</span>
<span class="c3">npm error While resolving: </span>eslint-plugin-react@7.37.2
<span class="c3">npm error Found: </span>eslint@10.1.0
<span class="c3">npm error Could not resolve dependency:</span>
<span class="c3">npm error peer eslint@"^8 || ^9" from </span>eslint-plugin-react@7.37.2</div>
		<div class="row g8" style="height: 30px; padding: 0 6px 0 12px; box-shadow: inset 0 1px 0 ${t.line}; color: ${t.ink3}; font-family: inherit; font-size: 11.5px"><span>全 42 行のうち 6 行</span><span class="grow"></span><button class="tb" style="font-family: 'Inter', 'Noto Sans JP', sans-serif; padding: 0 6px">すべて表示</button><button class="ib x-hp" aria-label="出力をコピー" style="width: 24px; height: 24px">${icon('copy', 13)}</button></div>
	</div>
`)}
<section class="row g10" style="margin-top: 14px; padding: 12px 12px 12px 14px; border-radius: 10px; background: ${t.failSoft}; box-shadow: inset 0 0 0 1px ${t.failLine}" aria-label="失敗">
	<span style="display: flex; margin-top: 3px; align-self: flex-start">${pixel(t, 'fail')}</span>
	<span class="col grow"><span class="f13 w6 cf">このターンは失敗で終わりました</span><span class="f12 cf" style="opacity: 0.9">npm ci が終了コード 1 · eslint-plugin-react が eslint 10 に対応していません</span></span>
	<button class="btn btn-sm" style="align-self: center">変更を見る</button>
</section>
${meta('3時間前 · claude-sonnet-5-5 · 12k in · 410 out')}`;
export const Failed = {
	name: 'Failed', title: '会話 — 失敗で終わったターン', group: 'chat',
	render: (t) => win(t, `
		${sidebar(t, { sel: 'deps' })}
		<div class="stage"><main class="panel grow">
			${chatHead(t, { title: '依存パッケージの更新', path: '~/work/api', machine: 'mini-server', machineIcon: 'server', agents: 0, changes: { files: 1, add: 6, del: 6 }, status: `<span class="chip chip-fail">${pixel(t, 'fail')}失敗</span>` })}
			${transcript(turnFailed(t), { pb: 18 })}
			${composer(t, { focus: true, model: 'Sonnet 5.5', thinking: 'medium', usage: [22, 12, 100], ctx: '22%', text: 'eslint は 9 系にとどめて、もう一度<span class="caret"></span>' })}
		</main></div>`),
};
