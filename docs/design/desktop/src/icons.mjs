// アイコン（24px の格子、線 1.7px、角は丸）。Lucide（ISC）の作法に合わせた自前の形。
// 塗りの記号は fill: currentColor を個別に指定する。

const P = {
	search: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.6-3.6"/>',
	plus: '<path d="M12 5v14M5 12h14"/>',
	x: '<path d="M6 6l12 12M18 6 6 18"/>',
	check: '<path d="m5 12.5 4.5 4.5L19 7.5"/>',
	chevDown: '<path d="m6 9 6 6 6-6"/>',
	chevUp: '<path d="m6 15 6-6 6 6"/>',
	chevRight: '<path d="m9 6 6 6-6 6"/>',
	chevLeft: '<path d="m15 6-6 6 6 6"/>',
	chevsUpDown: '<path d="m8 15 4 4 4-4M8 9l4-4 4 4"/>',
	more: '<circle cx="5" cy="12" r="1.3" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="1.3" fill="currentColor" stroke="none"/><circle cx="19" cy="12" r="1.3" fill="currentColor" stroke="none"/>',
	arrowUp: '<path d="M12 19V5M6 11l6-6 6 6"/>',
	arrowDown: '<path d="M12 5v14M6 13l6 6 6-6"/>',
	arrowRight: '<path d="M5 12h14M13 6l6 6-6 6"/>',
	arrowLeft: '<path d="M19 12H5M11 6l-6 6 6 6"/>',
	external: '<path d="M8 16 17 7M9 7h8v8"/>',
	enter: '<path d="M20 5v6a4 4 0 0 1-4 4H5M9 11l-4 4 4 4"/>',
	sidebar: '<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M9 4v16"/>',
	panelRight: '<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M15 4v16"/>',
	folder: '<path d="M3 7.5A2.5 2.5 0 0 1 5.500 5H9l2.500 2.500h7A2.500 2.500 0 0 1 21 10v7a2.500 2.500 0 0 1-2.500 2.500h-13A2.500 2.500 0 0 1 3 17z"/>',
	file: '<path d="M14 3H7.500A2.500 2.500 0 0 0 5 5.500v13A2.500 2.500 0 0 0 7.500 21h9a2.500 2.500 0 0 0 2.500-2.500V8zM14 3v5h5"/>',
	diff: '<path d="M14 3H7.500A2.500 2.500 0 0 0 5 5.500v13A2.500 2.500 0 0 0 7.500 21h9a2.500 2.500 0 0 0 2.500-2.500V8zM14 3v5h5M9.500 12.500h5M12 10v5M9.500 17.500h5"/>',
	copy: '<rect x="9" y="9" width="11" height="11" rx="2.500"/><path d="M5 15V6.500A2.500 2.500 0 0 1 7.500 4H15"/>',
	laptop: '<rect x="4.500" y="5" width="15" height="10.500" rx="2"/><path d="M2.500 19h19"/>',
	server: '<rect x="4" y="4" width="16" height="7" rx="2"/><rect x="4" y="13" width="16" height="7" rx="2"/><path d="M8 7.500h.01M8 16.500h.01"/>',
	phone: '<rect x="7" y="3" width="10" height="18" rx="2.500"/><path d="M11 17.500h2"/>',
	bot: '<rect x="5" y="8" width="14" height="11" rx="3"/><path d="M12 4v4M9.500 13v1.500M14.500 13v1.500M2.500 13v2M21.500 13v2"/>',
	agents: '<rect x="9" y="3" width="6" height="6" rx="1.500"/><rect x="3" y="15" width="6" height="6" rx="1.500"/><rect x="15" y="15" width="6" height="6" rx="1.500"/><path d="M12 9v3M6 15v-.500A2.500 2.500 0 0 1 8.500 12h7a2.500 2.500 0 0 1 2.500 2.500v.500"/>',
	pr: '<circle cx="6" cy="6" r="2.500"/><circle cx="6" cy="18" r="2.500"/><circle cx="18" cy="18" r="2.500"/><path d="M6 8.500v7M18 15.500V10a4 4 0 0 0-4-4h-2.500M14 3.500 11.500 6 14 8.500"/>',
	issue: '<circle cx="12" cy="12" r="8.500"/><circle cx="12" cy="12" r="1.600" fill="currentColor" stroke="none"/>',
	branch: '<circle cx="6" cy="5.500" r="2.500"/><circle cx="6" cy="18.500" r="2.500"/><circle cx="18" cy="8" r="2.500"/><path d="M6 8v8M18 10.500a6 6 0 0 1-6 6H8.500"/>',
	fork: '<circle cx="6" cy="5.500" r="2.500"/><circle cx="18" cy="5.500" r="2.500"/><circle cx="12" cy="18.500" r="2.500"/><path d="M6 8v1.500a3 3 0 0 0 3 3h6a3 3 0 0 0 3-3V8M12 12.500V16"/>',
	stop: '<rect x="6.500" y="6.500" width="11" height="11" rx="2.500" fill="currentColor" stroke="none"/>',
	pause: '<path d="M9 6v12M15 6v12"/>',
	play: '<path d="M8 5.500v13l10.500-6.500z"/>',
	settings: '<path d="M12.220 2h-.440a2 2 0 0 0-2 2v.180a2 2 0 0 1-1 1.730l-.430.250a2 2 0 0 1-2 0l-.150-.080a2 2 0 0 0-2.730.730l-.220.380a2 2 0 0 0 .730 2.730l.150.100a2 2 0 0 1 1 1.720v.510a2 2 0 0 1-1 1.740l-.150.090a2 2 0 0 0-.730 2.730l.220.380a2 2 0 0 0 2.730.730l.150-.080a2 2 0 0 1 2 0l.430.250a2 2 0 0 1 1 1.730V20a2 2 0 0 0 2 2h.440a2 2 0 0 0 2-2v-.180a2 2 0 0 1 1-1.730l.430-.250a2 2 0 0 1 2 0l.150.080a2 2 0 0 0 2.730-.730l.220-.390a2 2 0 0 0-.730-2.730l-.150-.080a2 2 0 0 1-1-1.740v-.500a2 2 0 0 1 1-1.740l.150-.090a2 2 0 0 0 .730-2.730l-.220-.380a2 2 0 0 0-2.730-.730l-.150.080a2 2 0 0 1-2 0l-.430-.250a2 2 0 0 1-1-1.730V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/>',
	bell: '<path d="M6 16.500V11a6 6 0 1 1 12 0v5.500l1.500 2h-15zM10 21h4"/>',
	alert: '<path d="M12 4 2.800 19.500h18.400zM12 10v4.500M12 17.200h.01"/>',
	info: '<circle cx="12" cy="12" r="8.500"/><path d="M12 11v5M12 7.800h.01"/>',
	pencil: '<path d="M4 20h4L19.500 8.500l-4-4L4 16zM13.500 6.500l4 4"/>',
	star: '<path d="m12 3.500 2.600 5.400 5.900.800-4.300 4.100 1 5.800-5.200-2.800-5.200 2.800 1-5.800L3.500 9.700l5.900-.800z"/>',
	bulb: '<path d="M9 18h6M10 21h4M12 3a6 6 0 0 0-3.600 10.800c.700.500 1.100 1.300 1.100 2.200h5c0-.900.400-1.700 1.100-2.200A6 6 0 0 0 12 3z"/>',
	terminal: '<rect x="3" y="4.500" width="18" height="15" rx="2.500"/><path d="m7.500 9.500 3 2.500-3 2.500M13 15h3.500"/>',
	image: '<rect x="3.500" y="4.500" width="17" height="15" rx="2.500"/><circle cx="9" cy="10" r="1.700"/><path d="m5 18 5-5 3 3 2.500-2.500 4 4"/>',
	clip: '<path d="M20 11.500 12.500 19a5 5 0 0 1-7-7L13 4.500a3.300 3.300 0 0 1 4.700 4.700L10 17a1.700 1.700 0 0 1-2.400-2.400l7-7"/>',
	refresh: '<path d="M20 12a8 8 0 0 1-13.700 5.700L4 15.500M4 12a8 8 0 0 1 13.700-5.700L20 8.500M20 4v4.500h-4.500M4 20v-4.500h4.500"/>',
	link: '<path d="M10 14a4.500 4.500 0 0 0 6.400 0l3-3a4.500 4.500 0 0 0-6.400-6.400l-1.200 1.200M14 10a4.500 4.500 0 0 0-6.400 0l-3 3a4.500 4.500 0 0 0 6.400 6.400l1.200-1.200"/>',
	trash: '<path d="M4 7h16M9.500 7V4.500h5V7M6.500 7l1 12.500h9l1-12.500"/>',
	clock: '<circle cx="12" cy="12" r="8.500"/><path d="M12 7.500V12l3 2"/>',
	offline: '<path d="M3 3l18 18M8.500 16.500a5 5 0 0 1 7 0M5 13a10 10 0 0 1 4-2.600M19 13a10 10 0 0 0-5.500-3M12 20h.01"/>',
	history: '<path d="M4 12a8 8 0 1 0 2.600-5.900L4 8.500M4 4v4.500h4.500M12 8v4.500l3 1.500"/>',
	compact: '<path d="M4 9.500h16M4 14.500h16M9 3.500l3 3 3-3M9 20.500l3-3 3 3"/>',
	keyboard: '<rect x="2.500" y="6" width="19" height="12" rx="2.500"/><path d="M6.500 10h.01M10 10h.01M13.500 10h.01M17.500 10h.01M7 14h10"/>',
	sun: '<circle cx="12" cy="12" r="3.500"/><path d="M12 3v2M12 19v2M3 12h2M19 12h2M5.600 5.600 7 7M17 17l1.400 1.400M5.600 18.400 7 17M17 7l1.400-1.400"/>',
	moon: '<path d="M20 14.500A8 8 0 0 1 9.500 4a8 8 0 1 0 10.500 10.500z"/>',
	monitor: '<rect x="3" y="4.500" width="18" height="12" rx="2"/><path d="M8.500 20h7M12 16.500V20"/>',
	download: '<path d="M12 4v11M7 10.500l5 5 5-5M5 20h14"/>',
	at: '<circle cx="12" cy="12" r="3.500"/><path d="M15.500 8.500v5a2.500 2.500 0 0 0 5 0V12a8.500 8.500 0 1 0-3.300 6.700"/>',
	shield: '<path d="M12 3.500 5 6v5.500c0 4.300 2.900 7.500 7 9 4.100-1.500 7-4.700 7-9V6zM9 12l2.200 2.200L15.200 10"/>',
	globe: '<circle cx="12" cy="12" r="8.500"/><path d="M3.500 12h17M12 3.500c2.500 2.700 3.500 5.500 3.500 8.500s-1 5.800-3.500 8.500c-2.500-2.700-3.500-5.500-3.500-8.500s1-5.800 3.500-8.500z"/>',
	expand: '<path d="M14 4h6v6M10 20H4v-6M20 4l-7 7M4 20l7-7"/>',
	message: '<path d="M4 6.500A2.500 2.500 0 0 1 6.500 4h11A2.500 2.500 0 0 1 20 6.500v8a2.500 2.500 0 0 1-2.500 2.500H10l-4.500 3.500V17A2.500 2.500 0 0 1 4 14.500z"/>',
	zap: '<path d="M13 3 5 13.500h6L10 21l8-10.500h-6z"/>',
	power: '<path d="M12 3.500v8M7 6.800a7.500 7.500 0 1 0 10 0"/>',
	logout: '<path d="M14 4h3.500A2.500 2.500 0 0 1 20 6.500v11a2.500 2.500 0 0 1-2.500 2.500H14M10 8l-4 4 4 4M6 12h9"/>',
	tree: '<circle cx="6" cy="5.500" r="2.500"/><circle cx="6" cy="18.500" r="2.500"/><circle cx="17.500" cy="12" r="2.500"/><path d="M6 8v8M6 12h9"/>',
	slash: '<rect x="3.500" y="3.500" width="17" height="17" rx="3"/><path d="m10 16 4-8"/>',
	reply: '<path d="M9 8 4.500 12.500 9 17M5 12.500h9a5.500 5.500 0 0 1 5.500 5.500"/>',
	eye: '<path d="M2.500 12S6 5.500 12 5.500 21.500 12 21.500 12 18 18.500 12 18.500 2.500 12 2.500 12z"/><circle cx="12" cy="12" r="3"/>',
	minus: '<path d="M5 12h14"/>',
	square: '<rect x="5.500" y="5.500" width="13" height="13" rx="1.500"/>',
	quote: '<path d="M5 6v12M9.500 8.500h9M9.500 12h9M9.500 15.500h5.500"/>',
	box: '<path d="m12 3 8 4.500v9L12 21l-8-4.500v-9zM4 7.500l8 4.500 8-4.500M12 12v9"/>',
	lock: '<rect x="5" y="10.500" width="14" height="10" rx="2.500"/><path d="M8.500 10.500V8a3.500 3.500 0 0 1 7 0v2.500"/>',
	command: '<path d="M9 9V6.500A2.500 2.500 0 1 0 6.500 9zm0 0v6m0-6h6m-6 6H6.500A2.500 2.500 0 1 0 9 17.500zm0 0h6m0 0v2.500a2.500 2.500 0 1 0 2.500-2.500zm0 0V9m0 0V6.500A2.500 2.500 0 1 1 17.500 9z"/>',
};
// 上の定義は小数を 3 桁で書いている箇所がある（.500 など）。出力時に整える。
const clean = (s) => s.replace(/(\d)\.(\d*?)0+(?=[^\d]|$)/g, (m, a, b) => (b ? `${a}.${b}` : a));

export const icon = (name, size = 16, style = '') => {
	if (!P[name]) throw new Error(`未定義のアイコン: ${name}`);
	return `<svg width="${size}" height="${size}" viewBox="0 0 24 24" aria-hidden="true" style="flex: none; display: block; fill: none; stroke: currentColor; stroke-width: ${size <= 13 ? 2 : size >= 20 ? 1.6 : 1.75}; stroke-linecap: round; stroke-linejoin: round; ${style}">${clean(P[name])}</svg>`;
};
export const iconNames = Object.keys(P);

// PiMate の Mt マーク（icon-kit/source/geometry.json と同じ形）。
export const mark = (t, size = 20) => `<svg width="${size}" height="${Math.round(size * 408 / 460 * 100) / 100}" viewBox="0 0 460 408" role="img" aria-label="PiMate" style="flex: none; display: block"><path fill="${t.markBlue}" d="M0,0L101,0L204,107L204,224L175,224L112,180L112,361L0,361ZM204,224L300,224L300,332L204,332Z"/><path fill="${t.markCoral}" d="M204,107L313,0L388,0L388,224L300,224L300,134L204,134Z"/><path fill="${t.markYellow}" d="M388,134L460,134L460,224L388,224ZM300,224L388,224L388,320L460,320L460,408L300,408Z"/></svg>`;

// 状態の印。丸ではなく四角（マークのピクセル）で示す。14px の枠の中央に置く。
//   run   作業中: 2×2 のピクセルが順に明るくなる
//   wait  入力待ち: 黄の四角
//   fail  失敗: コーラルの四角
//   idle  待機: 小さな無彩色の四角
//   done  完了: 青の四角
//   off   オフライン: 枠だけ
export const pixel = (t, state, box = 14) => {
	const wrap = (inner) => `<span aria-hidden="true" style="width: ${box}px; height: ${box}px; flex: none; display: inline-flex; align-items: center; justify-content: center">${inner}</span>`;
	if (state === 'run') {
		const cell = (delay, o) => `<span style="width: 4px; height: 4px; border-radius: 1px; background: ${t.run}; opacity: ${o}; animation: pm-cell 1s steps(4, end) ${delay}s infinite"></span>`;
		// 時計回りに 左上 → 右上 → 右下 → 左下
		return wrap(`<span style="width: 10px; height: 10px; display: grid; grid-template-columns: 4px 4px; gap: 2px">${cell(0, 1)}${cell(-0.75, 0.7)}${cell(-0.25, 0.2)}${cell(-0.5, 0.42)}</span>`);
	}
	const sq = (size, css) => wrap(`<span style="width: ${size}px; height: ${size}px; border-radius: 2px; ${css}"></span>`);
	if (state === 'wait') return sq(8, `background: ${t.wait}`);
	if (state === 'fail') return sq(8, `background: ${t.fail}`);
	if (state === 'done') return sq(8, `background: ${t.run}`);
	if (state === 'off') return sq(8, `box-shadow: inset 0 0 0 1.5px ${t.ink4}`);
	if (state === 'idle') return sq(6, `background: ${t.idle}; border-radius: 1.5px`);
	throw new Error(`未定義の状態: ${state}`);
};

// ピクセルのメーター。n 個の升のうち pct 分を塗る。80% 以上は黄、100% 以上はコーラル。
export const meter = (t, pct, { n = 20, w = 5, h = 10, gap = 2, color } = {}) => {
	const on = Math.max(pct > 0 ? 1 : 0, Math.round((Math.min(pct, 100) / 100) * n));
	const fill = color ?? (pct >= 100 ? t.fail : pct >= 80 ? t.wait : t.accent);
	let cells = '';
	for (let i = 0; i < n; i++) cells += `<span style="width: ${w}px; height: ${h}px; border-radius: 1px; background: ${i < on ? fill : t.dark ? t.lineStrong : t.lineStrong}; opacity: ${i < on ? 1 : t.dark ? 0.7 : 0.6}"></span>`;
	return `<span aria-hidden="true" style="display: inline-flex; gap: ${gap}px; flex: none">${cells}</span>`;
};

// 入力欄に置く小さな使用状況の印: 縦 4 升 × 3 本（コンテキスト・Claude・Codex）。
export const usageGlyph = (t, pcts) => {
	const colEl = (pct) => {
		const on = Math.max(pct > 0 ? 1 : 0, Math.round((Math.min(pct, 100) / 100) * 4));
		const fill = pct >= 100 ? t.fail : pct >= 80 ? t.wait : t.ink2;
		let cells = '';
		for (let i = 3; i >= 0; i--) cells += `<span style="width: 3px; height: 3px; border-radius: 0.5px; background: ${i < on ? fill : t.lineStrong}"></span>`;
		return `<span style="display: flex; flex-direction: column; gap: 1px">${cells}</span>`;
	};
	return `<span aria-hidden="true" style="display: inline-flex; gap: 2px; flex: none">${pcts.map(colEl).join('')}</span>`;
};
