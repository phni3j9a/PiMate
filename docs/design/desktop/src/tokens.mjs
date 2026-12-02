// デザイントークン。色はここだけに書く（画面の部品は役割の名前で参照する）。
// ライト＝Paper、ダーク＝Ink。状態の3色は Mt マークの黄・コーラル・青。

export const FONT_UI = "'Inter', 'Noto Sans JP', -apple-system, BlinkMacSystemFont, 'Hiragino Sans', system-ui, sans-serif";
export const FONT_MONO = "'JetBrains Mono', 'Noto Sans JP', ui-monospace, Menlo, monospace";
export const FONT_LINK = 'https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500;700&family=Noto+Sans+JP:wght@400;500;700&display=swap';

// 寸法（px）。README の「寸法」と Tokens ボードはここから作る。
export const SIZE = {
	window: [1440, 900],
	sidebar: 272, sidebarRange: [232, 360],
	inspector: 464, inspectorRange: [380, 720],
	gutter: 8, // ベース面とパネルの間・パネル同士の間
	column: 760, // 会話の列の最大幅
	header: 48,
	rPanel: 10, rCard: 10, rRow: 8, rControl: 6, rChip: 4, rDialog: 12,
};

export const themes = {
	light: {
		id: 'light', dark: false, label: 'ライト',
		// 面
		base: '#F0F1F3', // ウィンドウとサイドバー
		panel: '#FFFFFF', // 会話・インスペクター・浮く面
		raised: '#F6F7F9', // パネル上のカード（コード・出力・質問）
		sunken: '#ECEEF1', // くぼみ（セグメントの溝・kbd・メーターの空）
		line: '#E3E5E9', lineStrong: '#D2D6DC',
		hoverBase: '#E5E7EB', hoverPanel: '#F1F2F5',
		selBase: '#FFFFFF', selPanel: '#EAF2F8',
		// 文字
		ink: '#14171C', ink2: '#48505C', ink3: '#5C6470', ink4: '#A2A9B4',
		// アクセント（Pi Blue）
		accent: '#156FA8', accentHover: '#0F6299', onAccent: '#FFFFFF', accentInk: '#0E5E92',
		accentSoft: '#E7F1F8', accentLine: '#BCD7E9',
		// 状態
		run: '#2389D7', idle: '#A9B0BA',
		wait: '#E0A01A', waitInk: '#85560A', waitSoft: '#FCF4E0', waitLine: '#EDD59B',
		fail: '#E4604E', failInk: '#AD3829', failSoft: '#FDEEEB', failLine: '#F2C6BF',
		// 差分（追加＝青、削除＝コーラル。緑は使わない）
		addBg: '#EAF3FB', addInk: '#0E5A8C', addHl: '#C4DDF2', addBar: '#5BA6DE',
		delBg: '#FDEFEC', delInk: '#A5382A', delHl: '#F8D2CB', delBar: '#EC8E81',
		// コードの色（3色＋無彩色）
		synKw: '#0E5E92', synStr: '#85560A', synNum: '#AD3829', synCom: '#5C6470', synFn: '#14171C',
		// 影と覆い
		scrim: 'rgba(17, 21, 28, 0.36)',
		shadowPanel: '0 0 0 1px rgba(17, 24, 39, 0.07), 0 1px 2px rgba(17, 24, 39, 0.04)',
		shadowCard: '0 0 0 1px rgba(17, 24, 39, 0.08), 0 1px 2px rgba(17, 24, 39, 0.05), 0 4px 12px rgba(17, 24, 39, 0.04)',
		shadowPop: '0 0 0 1px rgba(17, 24, 39, 0.09), 0 2px 6px rgba(17, 24, 39, 0.06), 0 12px 32px rgba(17, 24, 39, 0.14)',
		shadowDialog: '0 0 0 1px rgba(17, 24, 39, 0.09), 0 8px 20px rgba(17, 24, 39, 0.10), 0 32px 72px rgba(17, 24, 39, 0.24)',
		focusRing: '0 0 0 3px rgba(21, 111, 168, 0.20)',
		// マーク
		markBlue: '#4C93BC', markCoral: '#F38C7B', markYellow: '#F5C15E',
		board: '#D8DBE0', // 書き出し画像の背景
	},
	dark: {
		id: 'dark', dark: true, label: 'ダーク',
		base: '#0C0E12',
		panel: '#14171C',
		raised: '#1A1E25',
		sunken: '#0F1216',
		line: '#242830', lineStrong: '#323743',
		hoverBase: '#171A20', hoverPanel: '#1B1F26',
		selBase: '#1C2028', selPanel: '#152535',
		ink: '#E9ECF1', ink2: '#AEB5C0', ink3: '#858D9A', ink4: '#535A66',
		accent: '#3D9FF2', accentHover: '#5AAEF5', onAccent: '#04121F', accentInk: '#72BDF8',
		accentSoft: '#11263A', accentLine: '#1F4463',
		run: '#3D9FF2', idle: '#4E5561',
		wait: '#F2BE3E', waitInk: '#F3C75C', waitSoft: '#2B2410', waitLine: '#51421A',
		fail: '#F5786A', failInk: '#FF968A', failSoft: '#311A19', failLine: '#5A2C29',
		addBg: '#10273A', addInk: '#A3D3F8', addHl: '#1B4667', addBar: '#3D9FF2',
		delBg: '#321C1B', delInk: '#FFB0A6', delHl: '#5C2B28', delBar: '#F5786A',
		synKw: '#72BDF8', synStr: '#F3C75C', synNum: '#FF968A', synCom: '#8C94A1', synFn: '#E9ECF1',
		scrim: 'rgba(0, 0, 0, 0.56)',
		shadowPanel: '0 0 0 1px rgba(255, 255, 255, 0.06)',
		shadowCard: '0 0 0 1px rgba(255, 255, 255, 0.08), 0 2px 8px rgba(0, 0, 0, 0.30)',
		shadowPop: '0 0 0 1px rgba(255, 255, 255, 0.10), 0 4px 12px rgba(0, 0, 0, 0.36), 0 16px 40px rgba(0, 0, 0, 0.50)',
		shadowDialog: '0 0 0 1px rgba(255, 255, 255, 0.10), 0 12px 28px rgba(0, 0, 0, 0.45), 0 40px 88px rgba(0, 0, 0, 0.60)',
		focusRing: '0 0 0 3px rgba(61, 159, 242, 0.28)',
		markBlue: '#329DFD', markCoral: '#FC7466', markYellow: '#FDCA3D',
		board: '#050608',
	},
};

// WCAG のコントラスト比（ビルド時の検査用）
const lum = (hex) => {
	const n = parseInt(hex.slice(1), 16);
	const c = [n >> 16, (n >> 8) & 255, n & 255].map((v) => {
		const s = v / 255;
		return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
	});
	return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
};
export const contrast = (a, b) => {
	const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
	return (x + 0.05) / (y + 0.05);
};

// 文字と背景の組み合わせ。どれも 4.5:1 以上にする。
export const PAIRS = [
	['ink', 'panel'], ['ink', 'base'], ['ink2', 'panel'], ['ink2', 'base'], ['ink2', 'raised'],
	['ink3', 'panel'], ['ink3', 'base'], ['ink3', 'raised'], ['ink3', 'sunken'], ['ink3', 'selBase'], ['ink3', 'hoverBase'],
	['onAccent', 'accent'], ['accentInk', 'panel'], ['accentInk', 'base'], ['accentInk', 'accentSoft'], ['accentInk', 'raised'], ['accentInk', 'selPanel'],
	['waitInk', 'panel'], ['waitInk', 'base'], ['waitInk', 'waitSoft'], ['waitInk', 'selBase'], ['waitInk', 'raised'],
	['failInk', 'panel'], ['failInk', 'base'], ['failInk', 'failSoft'], ['failInk', 'selBase'], ['failInk', 'raised'],
	['addInk', 'addBg'], ['delInk', 'delBg'], ['addInk', 'addHl'], ['delInk', 'delHl'],
	['synKw', 'raised'], ['synStr', 'raised'], ['synNum', 'raised'], ['synCom', 'raised'], ['synCom', 'panel'],
	['synKw', 'addBg'], ['synStr', 'addBg'], ['synCom', 'addBg'], ['synStr', 'delBg'], ['synKw', 'delBg'],
];
export function checkContrast() {
	const bad = [];
	for (const t of Object.values(themes)) {
		for (const [fg, bg] of PAIRS) {
			const r = contrast(t[fg], t[bg]);
			if (r < 4.5) bad.push(`${t.id}: ${fg} on ${bg} = ${r.toFixed(2)}`);
		}
	}
	return bad;
}
