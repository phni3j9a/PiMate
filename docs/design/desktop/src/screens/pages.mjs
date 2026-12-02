// ページ: 新しい Pi、設定、マシン詳細、はじめての起動。会話のパネルを置き換える。
import { addHere, composer, esc, grp, ic, icon, kbd, lights, mark, modelChip, piRow, pixel, seg, sidebar, sw, tag, vr, win } from '../parts.mjs';

// ── 新しい Pi ───────────────────────────────────────────
// どこで（マシン・フォルダ）→ どう（信頼・質問ツール）→ 何を（最初のメッセージ）の順。
const machineTile = (t, { ic16, name, sub, on }) => `<button class="row g10 grow" style="height: 52px; padding: 0 12px; border-radius: 8px; ${on ? `background: ${t.panel}; box-shadow: 0 0 0 1px ${t.accent}, ${t.focusRing}` : `box-shadow: inset 0 0 0 1px ${t.line}`}">
	<span class="row center" style="width: 30px; height: 30px; border-radius: 7px; background: ${on ? t.accentSoft : t.raised}; color: ${on ? t.accentInk : t.ink2}">${icon(ic16, 16)}</span>
	<span class="col grow" style="text-align: left"><span class="f13 w5 c1">${name}</span><span class="f11 c3">${sub}</span></span>
	${on ? icon('check', 15, `color: ${t.accentInk}`) : ''}
</button>`;
const folderRow = (t, { path, note, trusted, sel }) => `<button class="row g10 ${sel ? 'lr-sel' : 'x-hp'}" style="height: 34px; padding: 0 10px; border-radius: 6px; width: 100%">
	<span class="c3">${icon('folder', 14)}</span>
	<span class="mono c1 trunc grow" style="font-size: 12.5px; text-align: left">${path}</span>
	${trusted ? `<span class="row g4 f11 c3 none">${icon('shield', 12)}信頼済み</span>` : ''}
	<span class="f11 c3 none" style="width: 92px; text-align: right">${note}</span>
</button>`;
export const NewPi = {
	name: 'New-Pi', title: '新しい Pi', group: 'page',
	render: (t) => win(t, `
		${sidebar(t, { page: 'new' })}
		<div class="stage"><main class="panel grow">
			<header class="head head-line"><h1 class="title">新しい Pi</h1><span class="grow"></span><span class="row g6 f11 c3" style="padding-right: 8px">${kbd('esc')}戻る</span></header>
			<div class="page" style="padding: 32px 24px 0">
				<div class="page-col" style="max-width: 640px; gap: 22px">
					<section class="col g8">
						<div class="label">マシン</div>
						<div class="row g8">
							${machineTile(t, { ic16: 'laptop', name: 'MacBook', sub: 'macOS · Pi 4 件', on: true })}
							${machineTile(t, { ic16: 'server', name: 'mini-server', sub: 'Linux · Pi 2 件' })}
						</div>
					</section>
					<section class="col g8">
						<div class="row"><span class="label grow">フォルダ</span><span class="row g6 f11 c3">${kbd('⇥')}補完</span></div>
						<div class="field field-focus mono" style="height: 36px; font-size: 13px">${icon('folder', 15, `color: ${t.ink3}`)}<span class="grow">~/work/w<span class="caret" style="height: 16px"></span><span class="c4">eb</span></span></div>
						<div class="group" style="padding: 4px">
							<div class="row f11 c3" style="height: 24px; padding: 0 10px"><span class="mono" style="font-size: 11px">~/work/</span>　の中</div>
							${folderRow(t, { path: '~/work/web', note: '3日前', trusted: true, sel: true })}
							${folderRow(t, { path: '~/work/web-old', note: '10/2' })}
							${folderRow(t, { path: '~/work/worker', note: '—' })}
							<div class="hr" style="margin: 4px 6px"></div>
							<div class="row f11 c3" style="height: 24px; padding: 0 10px">最近使ったフォルダ</div>
							${folderRow(t, { path: '~/code/demo', note: 'Pi 1 件実行中', trusted: true })}
							${folderRow(t, { path: '~/work/api', note: 'Pi 2 件実行中', trusted: true })}
						</div>
					</section>
					<section class="group">
						<label class="srow"><span class="col grow"><span class="f13 w5 c1">このフォルダを信頼する</span><span class="f12 c3">フォルダ内の設定と Extension を読み込みます。起動時の Pi の確認は省かれます。</span></span>${sw(true)}</label>
						<label class="srow srow-line"><span class="col grow"><span class="f13 w5 c1">質問ツール <span class="mono c3 w4" style="font-size: 12px">pimate_ask</span></span><span class="f12 c3">Pi が選択肢つきの質問を出せるようにします。次回の既定にもなります。</span></span>${sw(false)}</label>
					</section>
				</div>
			</div>
			<div class="dock">
				<div class="composer" style="max-width: 640px">
					<div class="composer-text" style="min-height: 68px"><span class="ph">最初のメッセージ（任意）　起動したらすぐに送ります</span></div>
					<div class="composer-bar">
						<button class="ib x-hp" aria-label="画像を添付">${icon('plus', 16)}</button>
						${modelChip(t)}
						<span class="f11 c3" style="margin-left: 4px">PC の既定</span>
						<span class="grow"></span>
						<button class="btn btn-primary btn-sm" style="gap: 8px">起動<span class="row g2"><span class="kbd ${t.dark ? 'kbd-on-accent-dark' : 'kbd-on-accent'}">⌘</span><span class="kbd ${t.dark ? 'kbd-on-accent-dark' : 'kbd-on-accent'}">↩</span></span></button>
					</div>
				</div>
				<div class="hint" style="max-width: 640px; justify-content: center">起動後は、PC のターミナルで <span class="mono" style="font-size: 11px">pimate attach</span> を実行すると、同じ Pi の画面につなげます。</div>
			</div>
		</main></div>`),
};

// ── 設定 ────────────────────────────────────────────────
// 設定を開くと、サイドバーが設定の項目に替わる（← で戻る）。
const settingsNav = (t, sel) => {
	const item = (id, ic16, label, right = '') => `<button class="nav ${sel === id ? '' : 'x-hb'}"${sel === id ? ` style="background: ${t.selBase}; color: ${t.ink}; box-shadow: ${t.shadowPanel}"` : ''}>${ic16}<span class="grow trunc" style="text-align: left">${label}</span>${right}</button>`;
	return `<nav class="side" aria-label="設定の項目">
	<div class="side-top">${lights()}<span class="grow"></span><button class="ib x-hb" aria-label="サイドバーを隠す">${icon('sidebar', 16)}</button></div>
	<div class="side-acts"><button class="nav x-hb" style="color: ${t.ink}">${icon('arrowLeft', 15)}<span class="grow w6" style="text-align: left">設定</span>${kbd('esc')}</button></div>
	<div class="side-list" style="gap: 2px">
		<div class="grp" style="margin-top: 4px">アプリ</div>
		${item('general', icon('settings', 15), '一般')}
		${item('about', icon('info', 15), '情報')}
		<div class="grp">マシン</div>
		${item('macbook', icon('laptop', 15), 'MacBook', pixel(t, 'done', 12))}
		${item('mini', icon('server', 15), 'mini-server', pixel(t, 'done', 12))}
		<button class="nav x-hb" style="color: ${t.accentInk}">${icon('plus', 15)}<span class="grow" style="text-align: left">マシンを追加</span></button>
	</div>
	<div class="side-foot"><span class="row g8 f11 c3" style="padding-left: 9px">${mark(t, 14)}PiMate 0.4.0</span></div>
</nav>`;
};
// テーマの見本（小さなウィンドウ）
const themeCard = (t, kind, label, on) => {
	const L = { base: '#F0F1F3', panel: '#FFFFFF', line: '#E3E5E9', ink: '#A2A9B4', accent: '#156FA8' };
	const D = { base: '#0C0E12', panel: '#14171C', line: '#242830', ink: '#535A66', accent: '#3D9FF2' };
	const mini = (c, style = '') => `<span style="display: flex; gap: 3px; padding: 5px; background: ${c.base}; ${style}">
		<span style="width: 26px; display: flex; flex-direction: column; gap: 3px; padding-top: 8px"><span style="height: 4px; border-radius: 1px; background: ${c.ink}; opacity: 0.6"></span><span style="height: 4px; border-radius: 1px; background: ${c.ink}; opacity: 0.35"></span><span style="height: 4px; border-radius: 1px; background: ${c.ink}; opacity: 0.35"></span></span>
		<span style="flex: 1; border-radius: 3px; background: ${c.panel}; box-shadow: inset 0 0 0 1px ${c.line}; display: flex; flex-direction: column; justify-content: flex-end; gap: 3px; padding: 5px"><span style="height: 4px; width: 60%; border-radius: 1px; background: ${c.ink}; opacity: 0.45"></span><span style="height: 4px; width: 80%; border-radius: 1px; background: ${c.ink}; opacity: 0.45"></span><span style="height: 9px; border-radius: 2px; box-shadow: inset 0 0 0 1px ${c.accent}"></span></span>
	</span>`;
	const preview = kind === 'system'
		? `<span style="display: flex; height: 72px; border-radius: 6px; overflow: hidden">${mini(L, 'flex: 1')}${mini(D, 'flex: 1')}</span>`
		: `<span style="display: flex; height: 72px; border-radius: 6px; overflow: hidden">${mini(kind === 'light' ? L : D, 'flex: 1')}</span>`;
	return `<button class="col g8 grow" style="padding: 6px 6px 8px; border-radius: 10px; ${on ? `box-shadow: 0 0 0 1px ${t.accent}, ${t.focusRing}` : `box-shadow: inset 0 0 0 1px ${t.line}`}">
		<span style="box-shadow: 0 0 0 1px ${t.line}; border-radius: 6px">${preview}</span>
		<span class="row g6" style="padding: 0 4px"><span class="radio ${on ? 'radio-on' : ''}" style="width: 14px; height: 14px"></span><span class="f13 ${on ? 'w6 c1' : 'c2'}">${label}</span></span>
	</button>`;
};
export const Settings = {
	name: 'Settings', title: '設定 — 一般', group: 'page',
	render: (t) => win(t, `
		${settingsNav(t, 'general')}
		<div class="stage"><main class="panel grow">
			<header class="head head-line"><h1 class="title">一般</h1></header>
			<div class="page" style="padding: 28px 24px 0">
				<div class="page-col" style="max-width: 640px; gap: 26px">
					<section class="col g10">
						<h2 class="h2">表示</h2>
						<div class="row g10">
							${themeCard(t, 'system', 'システムに合わせる', true)}
							${themeCard(t, 'light', 'ライト', false)}
							${themeCard(t, 'dark', 'ダーク', false)}
						</div>
						<div class="group" style="margin-top: 4px">
							<div class="srow"><span class="col grow"><span class="f13 w5 c1">文字サイズ</span><span class="f12 c3">${kbd('⌘', '+')}<span style="margin: 0 4px">／</span>${kbd('⌘', '−')}でも変えられます</span></span>${seg([`<span style="font-size: 11px">小</span>`, '標準', `<span style="font-size: 14px">大</span>`], 1)}</div>
						</div>
					</section>
					<section class="col g10">
						<h2 class="h2">キーボード</h2>
						<div class="group">
							<div class="srow"><span class="col grow"><span class="f13 w5 c1">送信のキー</span><span class="f12 c3">日本語の変換中の ↩ は確定だけで、送信しません。</span></span>${seg([`${kbd('↩')}で送信`, `${kbd('⌘', '↩')}で送信`], 0)}</div>
							<button class="srow srow-line x-hp" style="width: 100%; border-radius: 0 0 10px 10px"><span class="f13 w5 c1 grow" style="text-align: left">ショートカットの一覧</span>${kbd('⌘', '/')}${icon('chevRight', 14, `color: ${t.ink4}`)}</button>
						</div>
					</section>
					<section class="col g10">
						<h2 class="h2">新しい Pi の既定</h2>
						<div class="group">
							<label class="srow"><span class="col grow"><span class="f13 w5 c1">質問ツール <span class="mono c3 w4" style="font-size: 12px">pimate_ask</span></span><span class="f12 c3">Pi が選択肢つきの質問を出せるようにします。起動するときにも切り替えられます。</span></span>${sw(false)}</label>
						</div>
					</section>
					<section class="col g10">
						<h2 class="h2">要対応の知らせ方</h2>
						<div class="group">
							<div class="srow"><span class="row center none" style="width: 30px; height: 30px; border-radius: 7px; background: ${t.waitSoft}; box-shadow: inset 0 0 0 1px ${t.waitLine}">${pixel(t, 'wait')}</span><span class="col grow"><span class="f13 w5 c1">ウィンドウのタイトルとサイドバーに出します</span><span class="f12 c3">入力待ちと失敗の件数を「(2) --shout フラグを追加 — PiMate」のように示します。OS の通知は出しません。</span></span></div>
						</div>
					</section>
				</div>
			</div>
		</main></div>`),
};

// ── マシン詳細 ──────────────────────────────────────────
const line = (t, { title, sub, right, first }) => `<div class="srow${first ? '' : ' srow-line'}"><span class="col grow"><span class="f13 w5 c1">${title}</span>${sub ? `<span class="f12 c3">${sub}</span>` : ''}</span>${right}</div>`;
export const Machine = {
	name: 'Machine', title: '設定 — マシン詳細', group: 'page',
	render: (t) => win(t, `
		${settingsNav(t, 'mini')}
		<div class="stage"><main class="panel grow">
			<header class="head head-line"><h1 class="title">mini-server</h1><span class="crumb" style="margin-left: 4px">マシン</span></header>
			<div class="page" style="padding: 24px 24px 0">
				<div class="page-col" style="max-width: 640px; gap: 22px">
					<section class="row" style="gap: 14px">
						<span class="row center none" style="width: 48px; height: 48px; border-radius: 11px; background: ${t.raised}; box-shadow: inset 0 0 0 1px ${t.line}; color: ${t.ink2}">${icon('server', 22)}</span>
						<span class="col grow">
							<span class="row g8"><span class="h1" style="font-size: 18px; line-height: 26px">mini-server</span><span class="chip chip-run">${pixel(t, 'done')}接続中</span></span>
							<span class="row g8 f12 c3"><span>Linux</span><span class="c4">·</span><span>Pi 2 件</span><span class="c4">·</span><span class="mono" style="font-size: 11.5px">100.101.102.103:8787</span><span class="c4">·</span><span>2026/11/8 にペアリング</span></span>
						</span>
					</section>
					<section class="col g8">
						<div class="label">PC の PiMate</div>
						<div class="group">
							${line(t, { first: true, title: `バージョン <span class="mono w4 c2" style="font-size: 12.5px; margin-left: 4px">0.2.1</span>`, sub: `<span class="ca">0.2.2 に更新できます。</span>更新すると Host は再起動します。実行中の Pi はそのまま動き続けます。`, right: `<button class="btn btn-sm">更新…</button>` })}
							${line(t, { title: 'Host', sub: '常駐（systemd の user service）', right: `<button class="btn btn-sm btn-quiet" style="box-shadow: inset 0 0 0 1px ${t.lineStrong}">再起動…</button>` })}
						</div>
					</section>
					<section class="col g8">
						<div class="label">ログイン</div>
						<div class="group">
							${line(t, { first: true, title: 'Anthropic', sub: 'Claude Pro / Max でログイン中', right: `<button class="tb tb-quiet">ログアウト…</button>` })}
							${line(t, { title: 'OpenAI', sub: `<span class="cw">未ログイン</span>`, right: `<button class="btn btn-sm">ログイン</button>` })}
							${line(t, { title: `GitHub <span class="mono w4 c3" style="font-size: 12px; margin-left: 4px">gh</span>`, sub: 'demo でログイン中 · Issue と PR の表示に使います', right: `<button class="tb tb-quiet">再確認</button>` })}
						</div>
					</section>
					<section class="col g8">
						<div class="label">ペアリング済みの端末</div>
						<div class="group">
							${line(t, { first: true, title: `PiMate Desktop <span class="chip" style="height: 18px; padding: 0 6px; font-size: 11px; margin-left: 6px; vertical-align: 1px">この端末</span>`, sub: 'macOS · 最終接続 今', right: '' })}
							${line(t, { title: 'Pixel 9', sub: 'Android · 最終接続 12/1', right: `<button class="tb tb-danger">取り消し…</button>` })}
						</div>
					</section>
					<section class="row g12" style="gap: 12px; padding: 0 2px">
						<span class="col grow"><span class="f13 w5 c1">このマシンを削除</span><span class="f12 c3">PC 側のこの端末の登録を取り消してから、手元の接続情報と下書きを消します。</span></span>
						<button class="btn btn-sm btn-danger">削除…</button>
					</section>
				</div>
			</div>
		</main></div>`),
};

// ── はじめての起動（マシンが 1 台もない） ───────────────
// QR の代わりに、PC の Pi に出るリンクを貼り付ける。
const qr = (t) => {
	// 見本の QR（位置合わせの 3 つの四角と、決まった並びの点）
	const N = 21;
	let cells = '';
	const finder = (r, c) => (r < 7 && c < 7) || (r < 7 && c >= N - 7) || (r >= N - 7 && c < 7);
	const finderOn = (r, c) => {
		const rr = r >= N - 7 ? r - (N - 7) : r;
		const cc = c >= N - 7 ? c - (N - 7) : c;
		return rr === 0 || rr === 6 || cc === 0 || cc === 6 || (rr >= 2 && rr <= 4 && cc >= 2 && cc <= 4);
	};
	for (let r = 0; r < N; r++) for (let c = 0; c < N; c++) {
		const on = finder(r, c) ? finderOn(r, c) : ((r * 7 + c * 13 + ((r * c) % 5) * 3 + (r ^ c)) % 3 === 0) && !((r === 7 && c < 8) || (c === 7 && r < 8) || (r === 7 && c > N - 9) || (c === 7 && r > N - 9) || (r === N - 8 && c < 8) || (c === N - 8 && r < 8));
		cells += `<span style="background: ${on ? (t.dark ? '#E9ECF1' : '#14171C') : 'transparent'}"></span>`;
	}
	return `<span aria-hidden="true" style="display: grid; grid-template-columns: repeat(${N}, 5px); grid-auto-rows: 5px; flex: none">${cells}</span>`;
};
const stepRow = (t, n, title, body) => `<div class="rowt" style="gap: 14px">
	<span class="step" style="margin-top: 1px">${n}</span>
	<div class="col grow g8"><div class="f14 w6 c1">${title}</div>${body}</div>
</div>`;
export const Pair = {
	name: 'Pair', title: 'はじめての起動 — PC の Pi とつなぐ', group: 'page',
	render: (t) => win(t, `
		<div class="col" style="width: 600px; flex: none; padding: 0 0 0 0">
			<div class="side-top">${lights()}</div>
			<div class="col" style="flex: 1 1 0; min-height: 0; justify-content: center; padding: 0 56px 44px 64px">
				${mark(t, 40)}
				<h1 style="font-size: 30px; line-height: 40px; font-weight: 700; letter-spacing: -0.02em; margin-top: 26px; color: ${t.ink}">PC の Pi とつなぐ</h1>
				<p class="f15 c2" style="margin-top: 10px; line-height: 26px; font-feature-settings: 'palt' 0">PC で動いている Pi を、このアプリから見て、指示できます。Pi はいつもどおり PC のターミナルで動き続けます。</p>
				<div class="col" style="margin-top: 36px; border-radius: 12px; background: ${t.dark ? '#090B0E' : '#14171C'}; box-shadow: ${t.dark ? `inset 0 0 0 1px ${t.line}` : '0 12px 32px rgba(17,24,39,0.18)'}; overflow: hidden">
					<div class="row g6" style="height: 30px; padding: 0 12px; box-shadow: inset 0 -1px 0 rgba(255,255,255,0.07)"><span class="mono" style="font-size: 11px; color: #858D9A">pi — ~/code/demo</span></div>
					<div class="rowt" style="gap: 20px; padding: 18px 20px 20px">
						<span style="padding: 10px; border-radius: 6px; background: ${t.dark ? '#14171C' : '#FFFFFF'}; display: flex">${qr(t)}</span>
						<div class="col mono grow" style="font-size: 12px; line-height: 20px; color: #AEB5C0">
							<span style="color: #E9ECF1; font-weight: 700">PiMate とペアリング</span>
							<span>スマホは「QR コードを読み取る」、</span>
							<span>デスクトップはこのリンクを貼り付け:</span>
							<span style="margin-top: 8px; padding: 5px 8px; border-radius: 5px; background: rgba(61,159,242,0.16); color: #72BDF8; align-self: flex-start">pimate://pair?h=100.64.0.12…</span>
							<span style="margin-top: 8px; color: #858D9A">10 分間・1 回だけ使えます</span>
						</div>
					</div>
				</div>
				<div class="f12 c3" style="margin-top: 12px">PC の Pi で <span class="mono" style="font-size: 11.5px">/pimate setup</span> を実行すると、この画面が出ます。</div>
			</div>
		</div>
		<div class="stage"><main class="panel grow" style="justify-content: center; padding: 0 64px">
			<div class="col" style="gap: 28px; max-width: 560px">
				${stepRow(t, '1', 'PC に PiMate を入れる', `<div class="cmd"><span class="c3">$</span><span class="grow trunc">pi install npm:@phni3j9a/pimate</span><button class="ib x-hp" aria-label="コピー">${icon('copy', 14)}</button></div><div class="f12 c3">Pi を動かしている PC のターミナルで実行します。</div>`)}
				${stepRow(t, '2', 'Pi の入力欄で setup を実行する', `<div class="cmd"><span class="ca">›</span><span class="grow trunc">/pimate setup</span><button class="ib x-hp" aria-label="コピー">${icon('copy', 14)}</button></div><div class="f12 c3">常駐の登録を聞かれます（任意）。最後にリンクが表示されます。</div>`)}
				${stepRow(t, '3', '表示されたリンクを貼り付ける', `<div class="row g8"><div class="field field-focus mono grow" style="height: 36px; font-size: 12.5px">${icon('link', 15, `color: ${t.ink3}`)}<span class="grow c3"><span class="caret" style="margin: 0 1px 0 0; height: 16px"></span>pimate://pair?…</span>${kbd('⌘', 'V')}</div><span class="btn btn-off" style="height: 36px">つなぐ</span></div><div class="f12 c3">クリップボードにリンクがあれば、このウィンドウに戻ったときに自動で入ります。</div>`)}
				<div class="hr"></div>
				<div class="rowt g12" style="gap: 12px">
					<span class="c3" style="margin-top: 2px">${icon('globe', 16)}</span>
					<div class="col grow g4"><div class="f13 w5 c1">別の PC とつなぐとき</div><div class="f12 c3" style="line-height: 19px">この PC と相手の PC を、同じアカウントの Tailscale に入れてください。PiMate は Tailscale でつないだ PC とだけ通信し、インターネットには公開しません。この PC の Pi とつなぐだけなら不要です。</div><button class="tb" style="align-self: flex-start; margin-top: 2px">Tailscale の入れ方${icon('external', 13)}</button></div>
				</div>
			</div>
		</main></div>`),
};

// 接続先の確認（リンクを貼り付けた直後）
export const PairConfirm = {
	name: 'Pair-Confirm', title: 'はじめての起動 — 接続先を確認', group: 'page',
	render: (t) => win(t, `${Pair.render(t).replace(/^<div class="win[^>]*>/, '').replace(/<\/div>$/, '')}
		<div class="scrim"><div class="dlg" role="dialog" aria-label="接続先を確認" style="width: 420px">
			<div class="col" style="padding: 20px 20px 18px">
				<div class="row g10">
					<span class="row center" style="width: 36px; height: 36px; border-radius: 9px; background: ${t.raised}; box-shadow: inset 0 0 0 1px ${t.line}; color: ${t.ink2}">${icon('monitor', 18)}</span>
					<span class="row g4" aria-hidden="true">${[0.25, 0.5, 1, 0.5, 0.25].map((o) => `<span style="width: 4px; height: 4px; border-radius: 1px; background: ${t.run}; opacity: ${o}"></span>`).join('')}</span>
					<span class="row center" style="width: 36px; height: 36px; border-radius: 9px; background: ${t.accentSoft}; box-shadow: inset 0 0 0 1px ${t.accentLine}; color: ${t.accentInk}">${icon('laptop', 18)}</span>
				</div>
				<h2 class="f16 w6 c1" style="margin-top: 14px">この PC とつなぎますか？</h2>
				<p class="f13 c2" style="margin-top: 6px; line-height: 21px; font-feature-settings: 'palt' 0">つなぐと、この PC で動いている Pi の会話を読み、指示を送れるようになります。</p>
				<div class="group" style="margin-top: 14px">
					<div class="srow" style="min-height: 40px"><span class="f12 c3" style="width: 64px">名前</span><span class="f13 w5 c1">MacBook</span></div>
					<div class="srow srow-line" style="min-height: 40px"><span class="f12 c3" style="width: 64px">アドレス</span><span class="mono c1" style="font-size: 12.5px">100.64.0.12:47800</span></div>
				</div>
			</div>
			<div class="dlg-foot" style="justify-content: flex-end">
				<span class="grow"></span>
				<button class="btn btn-quiet">キャンセル</button>
				<button class="btn btn-primary">この PC を登録${icon('enter', 14)}</button>
			</div>
		</div></div>`),
};

// ── 最初のペアリング直後 ────────────────────────────────
const openRow = (t, { state, name, sub, time, first }) => `<button class="row g10 x-hp${first ? '' : ' srow-line'}" style="min-height: 54px; padding: 0 14px; width: 100%">
	${pixel(t, state)}
	<span class="col grow" style="text-align: left"><span class="f13 w5 c1 trunc">${name}</span><span class="f12 trunc">${sub}</span></span>
	<span class="f11 c3 none">${time}</span>${icon('chevRight', 14, `color: ${t.ink4}`)}
</button>`;
export const FirstStep = {
	name: 'First-Step', title: '最初のペアリング直後', group: 'page',
	render: (t) => win(t, `
		${sidebar(t, { list: `${grp(t, icon('laptop', 13), 'MacBook', addHere(t))}${piRow(t, 'login')}${piRow(t, 'shout')}${piRow(t, 'api')}` })}
		<div class="stage"><main class="panel grow" style="align-items: center; justify-content: center">
			<div class="col" style="width: 480px">
				<div class="row g10">
					<span class="row center" style="width: 40px; height: 40px; border-radius: 10px; background: ${t.raised}; box-shadow: inset 0 0 0 1px ${t.line}; color: ${t.ink2}">${icon('monitor', 20)}</span>
					<span class="row g4" aria-hidden="true">${[1, 1, 1, 1, 1].map(() => `<span style="width: 4px; height: 4px; border-radius: 1px; background: ${t.run}"></span>`).join('')}</span>
					<span class="row center" style="width: 40px; height: 40px; border-radius: 10px; background: ${t.accentSoft}; box-shadow: inset 0 0 0 1px ${t.accentLine}; color: ${t.accentInk}">${icon('laptop', 20)}</span>
				</div>
				<h1 class="h1" style="margin-top: 18px; font-size: 22px; line-height: 30px">MacBook とつながりました</h1>
				<p class="f14 c2" style="margin-top: 6px; font-feature-settings: 'palt' 0">開く Pi を選ぶか、新しい Pi を起動します。</p>
				<div class="label" style="margin-top: 22px">起動中の Pi</div>
				<div class="group" style="margin-top: 8px; overflow: hidden">
					${openRow(t, { first: true, state: 'wait', name: 'ログイン画面の改修', sub: `<span class="cw">質問 · メールリンクの実装方式は？</span>`, time: '今' })}
					${openRow(t, { state: 'run', name: '--shout フラグを追加', sub: `<span class="mono c3" style="font-size: 11.5px">~/code/demo</span>`, time: '作業中' })}
					${openRow(t, { state: 'idle', name: 'API クライアントのリファクタ', sub: `<span class="mono c3" style="font-size: 11.5px">~/work/api</span>`, time: '12分' })}
				</div>
				<div class="row g8" style="margin-top: 16px">
					<button class="btn btn-primary">${icon('plus', 15)}新しい Pi を起動</button>
					<span class="grow"></span>
					<span class="f12 c3">PC のターミナルで起動した Pi も、左の一覧に出ます</span>
				</div>
			</div>
		</main></div>`),
};
