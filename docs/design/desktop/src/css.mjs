// スタイル表。クラス1つ = 宣言の並び。後に書いたクラスが勝つ（inline.mjs）。
// 色は必ずトークン（t.*）から取る。
import { FONT_MONO, FONT_UI, SIZE } from './tokens.mjs';

export const css = (t) => ({
	// ── 並べ方 ─────────────────────────────────────────────
	row: 'display:flex;align-items:center',
	rowt: 'display:flex;align-items:flex-start',
	rowb: 'display:flex;align-items:baseline',
	col: 'display:flex;flex-direction:column',
	grow: 'flex:1 1 0;min-width:0',
	fill: 'flex:1 1 0;min-height:0',
	none: 'flex:none',
	wrap: 'flex-wrap:wrap',
	center: 'justify-content:center',
	between: 'justify-content:space-between',
	end: 'justify-content:flex-end',
	rel: 'position:relative',
	abs: 'position:absolute',
	clip: 'overflow:hidden',
	g2: 'gap:2px', g4: 'gap:4px', g6: 'gap:6px', g8: 'gap:8px', g10: 'gap:10px', g12: 'gap:12px', g16: 'gap:16px', g20: 'gap:20px', g24: 'gap:24px', g32: 'gap:32px',
	mla: 'margin-left:auto',

	// ── 文字 ───────────────────────────────────────────────
	trunc: 'overflow:hidden;text-overflow:ellipsis;white-space:nowrap',
	nowrap: 'white-space:nowrap',
	mono: `font-family:${FONT_MONO};font-feature-settings:'palt' 0, 'calt' 0`,
	tnum: 'font-variant-numeric:tabular-nums',
	f10: 'font-size:10px;line-height:14px', f11: 'font-size:11px;line-height:16px', f12: 'font-size:12px;line-height:18px',
	f13: 'font-size:13px;line-height:20px', f14: 'font-size:14px;line-height:22px', f15: 'font-size:15px;line-height:22px',
	f16: 'font-size:16px;line-height:24px', f18: 'font-size:18px;line-height:26px', f20: 'font-size:20px;line-height:28px',
	f24: 'font-size:24px;line-height:32px', f28: 'font-size:28px;line-height:38px',
	w4: 'font-weight:400', w5: 'font-weight:500', w6: 'font-weight:600', w7: 'font-weight:700',
	c1: `color:${t.ink}`, c2: `color:${t.ink2}`, c3: `color:${t.ink3}`, c4: `color:${t.ink4}`,
	ca: `color:${t.accentInk}`, cw: `color:${t.waitInk}`, cf: `color:${t.failInk}`,
	cadd: `color:${t.addInk}`, cdel: `color:${t.delInk}`,
	// 見出しの小さなラベル（グループ名・欄の名前）
	label: `font-size:11px;line-height:16px;font-weight:600;color:${t.ink3};letter-spacing:0.02em`,

	// ── ウィンドウ ─────────────────────────────────────────
	win: `position:relative;display:flex;overflow:hidden;background:${t.base};color:${t.ink};font-family:${FONT_UI};font-size:13px;line-height:20px;font-feature-settings:'palt' 1, 'calt' 1;-webkit-font-smoothing:antialiased;text-rendering:optimizeLegibility;word-break:auto-phrase;cursor:default`,
	// macOS の信号ボタン（位置の目安。実物は OS が描く）
	lights: 'display:flex;gap:8px;align-items:center',
	light: 'width:12px;height:12px;border-radius:50%;box-shadow:inset 0 0 0 0.5px rgba(0,0,0,0.14)',

	// ── サイドバー（ベース面） ──────────────────────────────
	side: `width:${SIZE.sidebar}px;flex:none;display:flex;flex-direction:column;min-height:0`,
	'side-top': 'height:44px;flex:none;display:flex;align-items:center;padding:0 10px 0 18px',
	'side-acts': 'display:flex;flex-direction:column;gap:2px;padding:2px 10px 8px',
	'side-list': 'flex:1 1 0;min-height:0;overflow:hidden;display:flex;flex-direction:column;padding:0 10px',
	'side-foot': 'height:44px;flex:none;display:flex;align-items:center;gap:2px;padding:0 10px',
	// サイドバーの1行の操作（新しい Pi・検索）
	nav: `height:32px;display:flex;align-items:center;gap:9px;padding:0 9px;border-radius:${SIZE.rRow}px;color:${t.ink2};font-weight:500;width:100%`,
	'nav-primary': `background:${t.selBase};color:${t.ink};box-shadow:${t.shadowPanel}`,
	// グループの見出し（要対応・マシン）
	grp: `height:28px;flex:none;display:flex;align-items:center;gap:7px;padding:0 9px;margin-top:10px;color:${t.ink3};font-size:11px;line-height:16px;font-weight:600;letter-spacing:0.02em`,
	'grp-sub': `height:24px;flex:none;display:flex;align-items:center;gap:7px;padding:0 9px 0 30px;color:${t.ink3};font-size:11px;line-height:16px;font-weight:500`,
	// Pi の行（2行: 名前／補足）
	pi: `display:flex;align-items:flex-start;gap:8px;padding:7px 9px 8px;border-radius:${SIZE.rRow}px;min-height:48px;width:100%`,
	'pi-sel': `background:${t.selBase};box-shadow:${t.shadowPanel}`,
	'pi-hover': `background:${t.hoverBase}`,
	'pi-name': `font-size:13px;line-height:18px;font-weight:500;color:${t.ink}`,
	'pi-sub': `font-size:11.5px;line-height:16px;color:${t.ink3};margin-top:1px`,
	'pi-time': `font-size:11px;line-height:18px;color:${t.ink3};flex:none;font-variant-numeric:tabular-nums`,
	// 件数の小さなバッジ
	count: `min-width:18px;height:18px;padding:0 5px;border-radius:9px;display:inline-flex;align-items:center;justify-content:center;font-size:11px;line-height:1;font-weight:600;font-variant-numeric:tabular-nums;background:${t.sunken};color:${t.ink2}`,
	'count-wait': `background:${t.waitSoft};color:${t.waitInk};box-shadow:inset 0 0 0 1px ${t.waitLine}`,

	// ── パネル（会話・インスペクター） ──────────────────────
	stage: `flex:1 1 0;min-width:0;display:flex;gap:${SIZE.gutter}px;padding:${SIZE.gutter}px ${SIZE.gutter}px ${SIZE.gutter}px 0`,
	panel: `position:relative;display:flex;flex-direction:column;min-width:0;background:${t.panel};border-radius:${SIZE.rPanel}px;box-shadow:${t.shadowPanel};overflow:hidden`,
	head: `height:${SIZE.header}px;flex:none;display:flex;align-items:center;gap:8px;padding:0 8px 0 16px`,
	'head-line': `box-shadow:inset 0 -1px 0 ${t.line}`,
	title: `font-size:14px;line-height:20px;font-weight:600;color:${t.ink}`,
	crumb: `display:flex;align-items:center;gap:6px;font-size:12px;line-height:18px;color:${t.ink3};min-width:0`,

	// ── ボタン ─────────────────────────────────────────────
	// アイコンだけ（28px）
	ib: `width:28px;height:28px;flex:none;display:inline-flex;align-items:center;justify-content:center;border-radius:${SIZE.rControl}px;color:${t.ink3}`,
	'ib-on': `background:${t.sunken};color:${t.ink}`,
	'ib-on-accent': `background:${t.accentSoft};color:${t.accentInk}`,
	// 文字つきの控えめなボタン（28px）。ヘッダーの統計・ツールバー
	gb: `height:28px;display:inline-flex;align-items:center;gap:6px;padding:0 8px;border-radius:${SIZE.rControl}px;color:${t.ink2};font-size:12px;line-height:18px;font-weight:500;white-space:nowrap;flex:none`,
	'gb-on': `background:${t.accentSoft};color:${t.accentInk}`,
	// 枠つきのボタン（32px）
	btn: `height:32px;display:inline-flex;align-items:center;justify-content:center;gap:6px;padding:0 12px;border-radius:${SIZE.rControl}px;font-size:13px;line-height:20px;font-weight:500;white-space:nowrap;flex:none;color:${t.ink};background:${t.panel};box-shadow:inset 0 0 0 1px ${t.lineStrong}`,
	'btn-sm': 'height:28px;padding:0 10px;font-size:12px;line-height:18px',
	'btn-primary': `background:${t.accent};color:${t.onAccent};box-shadow:none;font-weight:600`,
	'btn-quiet': `background:transparent;box-shadow:none;color:${t.ink2}`,
	'btn-danger': `background:transparent;box-shadow:inset 0 0 0 1px ${t.failLine};color:${t.failInk}`,
	'btn-off': `background:${t.sunken};color:${t.ink4};box-shadow:none`,
	// 文字だけ
	tb: `display:inline-flex;align-items:center;gap:5px;font-size:12px;line-height:18px;font-weight:500;color:${t.accentInk};white-space:nowrap;flex:none`,
	'tb-danger': `color:${t.failInk}`,
	'tb-quiet': `color:${t.ink3}`,
	kbd: `display:inline-flex;align-items:center;justify-content:center;min-width:18px;height:18px;padding:0 5px;border-radius:${SIZE.rChip}px;background:${t.sunken};color:${t.ink3};font-family:${FONT_UI};font-size:11px;line-height:1;font-weight:500;font-feature-settings:'palt' 0;white-space:nowrap;flex:none`,
	kbds: 'display:inline-flex;align-items:center;gap:2px;flex:none;vertical-align:middle',
	'kbd-on-accent': `background:rgba(255,255,255,0.18);color:${t.onAccent}`,
	'kbd-on-accent-dark': `background:rgba(4,18,31,0.14);color:${t.onAccent}`,
	focus: `box-shadow:0 0 0 2px ${t.panel}, 0 0 0 4px ${t.accent}`,

	// ── 状態のチップ（文字＋四角の印。塗りは薄く） ──────────
	chip: `height:22px;display:inline-flex;align-items:center;gap:5px;padding:0 7px 0 5px;border-radius:${SIZE.rChip + 1}px;font-size:11.5px;line-height:16px;font-weight:500;white-space:nowrap;flex:none;color:${t.ink2};background:${t.sunken}`,
	'chip-run': `background:${t.accentSoft};color:${t.accentInk}`,
	'chip-wait': `background:${t.waitSoft};color:${t.waitInk}`,
	'chip-fail': `background:${t.failSoft};color:${t.failInk}`,
	tag: `height:18px;display:inline-flex;align-items:center;padding:0 5px;border-radius:${SIZE.rChip}px;font-family:${FONT_MONO};font-feature-settings:'palt' 0;font-size:11px;line-height:1;color:${t.ink2};background:${t.sunken};white-space:nowrap;flex:none`,

	// ── 会話 ───────────────────────────────────────────────
	scroll: 'flex:1 1 0;min-height:0;overflow:hidden;display:flex;flex-direction:column;justify-content:flex-end;padding:0 24px',
	column: `width:100%;max-width:${SIZE.column}px;margin:0 auto;display:flex;flex-direction:column`,
	// 自分の発言（右寄せの面）
	me: `align-self:flex-end;max-width:76%;background:${t.raised};box-shadow:inset 0 0 0 1px ${t.line};border-radius:12px 12px 3px 12px;padding:8px 13px;font-size:14px;line-height:23px;color:${t.ink};font-feature-settings:'palt' 0`,
	// Pi の本文
	prose: `font-size:14px;line-height:24px;color:${t.ink};font-feature-settings:'palt' 0, 'calt' 1`,
	ic: `font-family:${FONT_MONO};font-feature-settings:'palt' 0, 'calt' 0;font-size:12.5px;padding:1.5px 5px;border-radius:${SIZE.rChip}px;background:${t.raised};box-shadow:inset 0 0 0 1px ${t.line};color:${t.ink}`,
	mention: `font-family:${FONT_MONO};font-feature-settings:'palt' 0, 'calt' 0;font-size:12.5px;color:${t.accentInk}`,
	// ターンの要約・メタ
	sum: `display:inline-flex;align-items:center;gap:6px;height:24px;font-size:12px;line-height:18px;color:${t.ink3};align-self:flex-start`,
	meta: `font-family:${FONT_MONO};font-feature-settings:'palt' 0;font-size:11px;line-height:16px;color:${t.ink3}`,
	// ツールの行（等幅。左に状態の印とレール）
	tool: `height:30px;display:flex;align-items:center;gap:9px;padding:0 8px 0 5px;margin:0 -8px 0 -5px;border-radius:${SIZE.rControl}px;font-family:${FONT_MONO};font-feature-settings:'palt' 0, 'calt' 0;font-size:12px;line-height:18px;color:${t.ink3}`,
	'tool-hover': `background:${t.hoverPanel}`,
	'tool-name': `color:${t.ink};font-weight:500`,
	'tool-arg': `color:${t.ink2}`,
	'tool-fact': `margin-left:auto;display:flex;align-items:center;gap:8px;color:${t.ink3};flex:none;padding-left:12px`,
	// ツールの出力（端末）と、その場の差分
	out: `margin:2px 0 6px 23px;background:${t.raised};box-shadow:inset 0 0 0 1px ${t.line};border-radius:8px;font-family:${FONT_MONO};font-feature-settings:'palt' 0, 'calt' 0;font-size:12px;line-height:19px;color:${t.ink2};overflow:hidden`,
	'out-body': 'padding:9px 12px;white-space:pre;overflow:hidden',
	'out-head': `height:30px;display:flex;align-items:center;gap:8px;padding:0 6px 0 12px;box-shadow:inset 0 -1px 0 ${t.line};color:${t.ink3};font-size:11.5px`,

	// ── 差分 ───────────────────────────────────────────────
	diff: `font-family:${FONT_MONO};font-feature-settings:'palt' 0, 'calt' 0;font-size:12px;line-height:20px;color:${t.ink}`,
	dl: 'display:flex;white-space:pre;height:20px',
	'dl-add': `background:${t.addBg}`,
	'dl-del': `background:${t.delBg}`,
	'dl-sel': `background:${t.selPanel}`,
	'dl-hunk': `color:${t.ink3};background:${t.raised};height:26px;align-items:center;font-size:11.5px`,
	dn: `width:34px;flex:none;text-align:right;padding-right:8px;color:${t.ink4};font-size:11px;font-variant-numeric:tabular-nums;user-select:none`,
	dm: 'width:18px;flex:none;text-align:center;user-select:none',
	dc: 'flex:1 1 0;min-width:0;overflow:hidden',
	kw: `color:${t.synKw}`, str: `color:${t.synStr}`, num: `color:${t.synNum}`, com: `color:${t.synCom};font-style:italic`,
	'hl-add': `background:${t.addHl};border-radius:2px`,
	'hl-del': `background:${t.delHl};border-radius:2px`,

	// 参照のチップ（差分の行・Issue・PR を下書きに入れたもの）
	ref: `display:inline-flex;align-items:center;gap:5px;height:22px;padding:0 7px 0 6px;margin-right:6px;vertical-align:middle;border-radius:${SIZE.rChip + 1}px;background:${t.accentSoft};box-shadow:inset 0 0 0 1px ${t.accentLine};color:${t.accentInk};font-family:${FONT_MONO};font-feature-settings:'palt' 0;font-size:11.5px;line-height:1;white-space:nowrap`,
	// ファイルの見出し（差分）
	fh: `height:34px;flex:none;display:flex;align-items:center;gap:8px;padding:0 12px 0 10px;background:${t.raised};box-shadow:inset 0 1px 0 ${t.line}, inset 0 -1px 0 ${t.line};font-size:12px;line-height:18px`,
	fbadge: `width:16px;height:16px;flex:none;display:inline-flex;align-items:center;justify-content:center;border-radius:4px;font-family:${FONT_MONO};font-feature-settings:'palt' 0;font-size:10px;line-height:1;font-weight:700;background:${t.sunken};color:${t.ink2};box-shadow:inset 0 0 0 1px ${t.line}`,
	'fbadge-A': `background:${t.accentSoft};color:${t.accentInk};box-shadow:inset 0 0 0 1px ${t.accentLine}`,
	'fbadge-D': `background:${t.failSoft};color:${t.failInk};box-shadow:inset 0 0 0 1px ${t.failLine}`,
	// 行（右ペインの一覧）
	lr: `display:flex;align-items:flex-start;gap:9px;padding:8px 12px;border-radius:${SIZE.rRow}px;width:100%`,
	'lr-sel': `background:${t.selPanel}`,
	sect: `height:30px;flex:none;display:flex;align-items:center;gap:8px;padding:0 12px;font-size:11px;line-height:16px;font-weight:600;color:${t.ink3};letter-spacing:0.02em`,

	// ── 入力欄 ─────────────────────────────────────────────
	dock: 'flex:none;padding:0 24px 10px;display:flex;flex-direction:column;align-items:center',
	composer: `width:100%;max-width:${SIZE.column}px;background:${t.panel};border-radius:12px;box-shadow:${t.shadowCard};display:flex;flex-direction:column`,
	'composer-focus': `box-shadow:0 0 0 1px ${t.accent}, ${t.focusRing}, 0 4px 12px rgba(17,24,39,0.05)`,
	'composer-off': `background:${t.raised};box-shadow:inset 0 0 0 1px ${t.line}`,
	'composer-text': `min-height:44px;padding:12px 14px 4px;font-size:14px;line-height:23px;color:${t.ink};font-feature-settings:'palt' 0`,
	'composer-bar': 'height:40px;display:flex;align-items:center;gap:2px;padding:0 6px 0 6px',
	ph: `color:${t.ink3}`,
	caret: `display:inline-block;width:2px;height:17px;background:${t.accent};vertical-align:-3px;margin-left:1px;border-radius:1px;animation:pm-blink 1.1s step-end infinite`,
	send: `width:28px;height:28px;flex:none;display:inline-flex;align-items:center;justify-content:center;border-radius:7px;background:${t.accent};color:${t.onAccent}`,
	'send-wide': 'width:auto;padding:0 8px 0 10px;gap:6px;font-size:12px;font-weight:600',
	'send-off': `background:${t.sunken};color:${t.ink4}`,
	hint: `width:100%;max-width:${SIZE.column}px;display:flex;align-items:center;gap:14px;padding:7px 4px 0;font-size:11px;line-height:16px;color:${t.ink3}`,
	// 入力欄の上の1行（送信待ち・サブエージェント・知らせ）
	tray: `width:100%;max-width:${SIZE.column}px;display:flex;flex-direction:column;gap:4px;margin-bottom:6px`,
	slip: `min-height:32px;display:flex;align-items:center;gap:8px;padding:0 6px 0 10px;border-radius:8px;background:${t.raised};box-shadow:inset 0 0 0 1px ${t.line};font-size:12px;line-height:18px;color:${t.ink2}`,
	'slip-wait': `background:${t.waitSoft};box-shadow:inset 0 0 0 1px ${t.waitLine};color:${t.waitInk}`,
	'slip-fail': `background:${t.failSoft};box-shadow:inset 0 0 0 1px ${t.failLine};color:${t.failInk}`,
	'slip-accent': `background:${t.accentSoft};box-shadow:inset 0 0 0 1px ${t.accentLine};color:${t.accentInk}`,

	// ── 浮く面（メニュー・ポップオーバー・ダイアログ） ─────
	pop: `position:absolute;z-index:20;background:${t.panel};border-radius:${SIZE.rCard}px;box-shadow:${t.shadowPop};padding:5px;display:flex;flex-direction:column`,
	mi: `height:30px;display:flex;align-items:center;gap:9px;padding:0 8px;border-radius:${SIZE.rControl}px;font-size:13px;line-height:20px;color:${t.ink};white-space:nowrap;width:100%`,
	'mi-on': `background:${t.hoverPanel}`,
	'mi-sel': `background:${t.selPanel}`,
	'mi-danger': `color:${t.failInk}`,
	'mi-k': `margin-left:auto;padding-left:20px;display:flex;align-items:center;gap:3px;color:${t.ink3};font-size:11.5px`,
	'mi-cmd': `margin-left:auto;padding-left:20px;font-family:${FONT_MONO};font-feature-settings:'palt' 0;font-size:11.5px;color:${t.ink3}`,
	sep: `height:1px;flex:none;background:${t.line};margin:5px 3px`,
	'pop-label': `padding:6px 8px 3px;font-size:11px;line-height:16px;font-weight:600;color:${t.ink3};letter-spacing:0.02em`,
	scrim: `position:absolute;inset:0;z-index:30;background:${t.scrim};display:flex;align-items:center;justify-content:center`,
	dlg: `background:${t.panel};border-radius:${SIZE.rDialog}px;box-shadow:${t.shadowDialog};display:flex;flex-direction:column;overflow:hidden`,
	'dlg-title': `font-size:15px;line-height:22px;font-weight:600;color:${t.ink}`,
	'dlg-foot': `height:52px;flex:none;display:flex;align-items:center;gap:8px;padding:0 14px 0 16px;box-shadow:inset 0 1px 0 ${t.line};background:${t.raised}`,

	// ── フォーム ───────────────────────────────────────────
	field: `height:32px;display:flex;align-items:center;gap:8px;padding:0 10px;border-radius:${SIZE.rControl}px;background:${t.panel};box-shadow:inset 0 0 0 1px ${t.lineStrong};font-size:13px;line-height:20px;color:${t.ink}`,
	'field-base': `background:${t.dark ? t.hoverBase : t.hoverBase};box-shadow:none`,
	'field-focus': `box-shadow:inset 0 0 0 1px ${t.accent}, ${t.focusRing}`,
	seg: `display:inline-flex;padding:2px;gap:2px;border-radius:${SIZE.rControl + 1}px;background:${t.sunken};flex:none`,
	'seg-i': `height:24px;display:inline-flex;align-items:center;justify-content:center;gap:5px;padding:0 10px;border-radius:${SIZE.rControl - 1}px;font-size:12px;line-height:18px;font-weight:500;color:${t.ink3};white-space:nowrap`,
	'seg-on': `background:${t.dark ? t.lineStrong : t.panel};color:${t.ink};box-shadow:${t.dark ? 'none' : '0 0 0 1px rgba(17,24,39,0.06), 0 1px 2px rgba(17,24,39,0.08)'}`,
	sw: `width:32px;height:18px;border-radius:9px;background:${t.lineStrong};flex:none;display:flex;align-items:center;padding:2px`,
	'sw-on': `background:${t.accent};justify-content:flex-end`,
	'sw-k': `width:14px;height:14px;border-radius:50%;background:${t.dark ? '#E9ECF1' : '#FFFFFF'};box-shadow:0 1px 2px rgba(0,0,0,0.2)`,
	'sw-k-on': `background:${t.dark ? '#04121F' : '#FFFFFF'}`,
	radio: `width:16px;height:16px;border-radius:50%;flex:none;box-shadow:inset 0 0 0 1.5px ${t.ink4}`,
	'radio-on': `box-shadow:inset 0 0 0 5px ${t.accent}`,

	// ── パレット・一覧のダイアログ ─────────────────────────
	pr: `height:38px;display:flex;align-items:center;gap:10px;padding:0 10px;border-radius:${SIZE.rRow}px;width:100%;font-size:13px;line-height:20px;color:${t.ink}`,
	'pr-sel': `background:${t.selPanel}`,
	'dlg-head': `flex:none;display:flex;align-items:center;gap:10px;padding:14px 16px 10px`,
	// ── ページ（新しい Pi・設定） ───────────────────────────
	page: `flex:1 1 0;min-height:0;overflow:hidden;display:flex;flex-direction:column;align-items:center`,
	'page-col': 'width:100%;max-width:680px;display:flex;flex-direction:column',
	h1: `font-size:20px;line-height:28px;font-weight:600;color:${t.ink};letter-spacing:-0.01em`,
	h2: `font-size:13px;line-height:20px;font-weight:600;color:${t.ink}`,
	group: `border-radius:${SIZE.rCard}px;box-shadow:inset 0 0 0 1px ${t.line};background:${t.panel};display:flex;flex-direction:column`,
	srow: `min-height:48px;display:flex;align-items:center;gap:12px;padding:8px 14px`,
	'srow-line': `box-shadow:inset 0 1px 0 ${t.line}`,
	// コマンドの1行（等幅。$ はシェル、> は Pi の入力欄）
	cmd: `height:36px;display:flex;align-items:center;gap:10px;padding:0 6px 0 12px;border-radius:${SIZE.rRow}px;background:${t.raised};box-shadow:inset 0 0 0 1px ${t.line};font-family:${FONT_MONO};font-feature-settings:'palt' 0, 'calt' 0;font-size:12.5px;line-height:18px;color:${t.ink}`,
	step: `width:22px;height:22px;flex:none;display:inline-flex;align-items:center;justify-content:center;border-radius:6px;background:${t.sunken};color:${t.ink2};font-family:${FONT_MONO};font-feature-settings:'palt' 0;font-size:11px;font-weight:700`,
	// 表・コードブロック（会話の本文）
	th: `padding:7px 12px;text-align:left;font-size:12px;line-height:18px;font-weight:600;color:${t.ink2};background:${t.raised}`,
	td: `padding:7px 12px;font-size:13px;line-height:20px;color:${t.ink};box-shadow:inset 0 1px 0 ${t.line}`,
	// 画像のタイル
	tile: `border-radius:8px;overflow:hidden;box-shadow:inset 0 0 0 1px ${t.line};background:${t.raised};position:relative;flex:none`,

	// ── カード・一覧 ───────────────────────────────────────
	card: `background:${t.raised};border-radius:${SIZE.rCard}px;box-shadow:inset 0 0 0 1px ${t.line}`,
	'card-panel': `background:${t.panel};border-radius:${SIZE.rCard}px;box-shadow:${t.shadowCard}`,
	hr: `height:1px;flex:none;background:${t.line}`,
	li: `display:flex;align-items:center;gap:10px;min-height:44px;padding:0 14px`,
	'li-line': `box-shadow:inset 0 -1px 0 ${t.line}`,
});

// ホバー・動き。インラインにできないものだけをここに置く（テーマごとに範囲を分ける）。
export const helmetCss = (t) => {
	const s = t.dark ? '.x-d' : '.x-l';
	return `body{margin:0}
${s} .x-hb:hover{background:${t.hoverBase}}
${s} .x-hp:hover{background:${t.hoverPanel}}
${s} .x-hi:hover{color:${t.ink}}
@keyframes pm-cell { from { opacity: 1 } to { opacity: .12 } }
@keyframes pm-blink { 50% { opacity: 0 } }`;
};
