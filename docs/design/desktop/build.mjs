#!/usr/bin/env node
// デスクトップ版の画面モックを作り直す。依存パッケージなし（Node 22 以上）。
//   node docs/design/desktop/build.mjs
// src/ の部品から、次のものを書き出す。
//   mock/*.dc.html, mock/canvas.json … デザインキャンバス用（ライトと -Dark）
//   html/*.html                      … ブラウザで直接開ける HTML
//   index.html                       … 一覧
import { mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { css, helmetCss } from './src/css.mjs';
import { esc, inline } from './src/inline.mjs';
import { checkContrast, FONT_LINK, themes } from './src/tokens.mjs';
import { BOARDS, GROUPS } from './src/boards.mjs';

const root = dirname(fileURLToPath(import.meta.url));
const mockDir = join(root, 'mock');
const htmlDir = join(root, 'html');
const only = process.argv.slice(2).filter((a) => !a.startsWith('-'));

const bad = checkContrast();
if (bad.length) {
	console.error(`コントラスト比が 4.5 未満:\n  ${bad.join('\n  ')}`);
	if (!process.argv.includes('--loose')) process.exit(1);
}

const fontLink = `<link href="${FONT_LINK.replace(/&/g, '&amp;')}" rel="stylesheet">`;
const fileOf = (b, t) => `${b.name}${t.dark ? '-Dark' : ''}`;

const dc = (b, t, body) => `<!doctype html>
<html lang="ja">
<head>
<meta charset="utf-8">
<title>${esc(b.title)}${t.dark ? '（ダーク）' : ''}</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
${fontLink}
<style>
${helmetCss(t)}
</style>
</helmet>
${body}
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":${b.w},"height":${b.h}}}'>
class Component extends DCLogic {
  renderVals() {
    return {};
  }
}
</script>
</body>
</html>
`;

const standalone = (b, t, body) => `<!DOCTYPE html>
<html lang="ja">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=${b.w + 80}">
<title>${esc(b.title)}${t.dark ? '（ダーク）' : ''} — PiMate デスクトップ</title>
<!-- build.mjs が生成するファイル。直接編集しない -->
${fontLink}
<style>
html{background:${t.board}}
body{margin:0;padding:40px;width:${b.w}px}
.frame{width:${b.w}px;height:${b.h}px;border-radius:${b.radius}px;overflow:hidden;box-shadow:0 0 0 1px ${t.dark ? 'rgba(255,255,255,.10)' : 'rgba(17,24,39,.10)'},0 24px 60px ${t.dark ? 'rgba(0,0,0,.6)' : 'rgba(17,24,39,.22)'}}
${helmetCss(t).replace('body{margin:0}\n', '')}
</style>
</head>
<body>
<div class="frame">
${body}
</div>
</body>
</html>
`;

if (!only.length) {
	for (const dir of [mockDir, htmlDir]) {
		mkdirSync(dir, { recursive: true });
		for (const f of readdirSync(dir)) if (f.endsWith('.html') || f === 'canvas.json') rmSync(join(dir, f));
	}
}

const sheets = Object.fromEntries(Object.values(themes).map((t) => [t.id, css(t)]));
let count = 0;
for (const b of BOARDS) {
	if (only.length && !only.includes(b.name)) continue;
	for (const t of Object.values(themes)) {
		if (b.themes && !b.themes.includes(t.id)) continue;
		let body;
		try {
			body = inline(b.render(t).trim(), sheets[t.id]);
		} catch (e) {
			console.error(`${b.name}（${t.id}）: ${e.message}`);
			process.exit(1);
		}
		writeFileSync(join(mockDir, `${fileOf(b, t)}.dc.html`), dc(b, t, body));
		writeFileSync(join(htmlDir, `${fileOf(b, t)}.html`), standalone(b, t, body));
		count++;
	}
}

// キャンバスの配置。ページ = ライト／ダーク。グループごとに見出しを置き、1 段に 4 枚まで並べる。
const GAP_X = 80, GAP_ROW = 120, GAP_GROUP = 420, TITLE_UP = 260, PER_ROW = 4;
const canvas = {
	v: 3,
	createdOnFiles: { v: 1, at: '2026-12-02T14:00:00Z' },
	title: 'PiMate デスクトップ モック v2',
	launch: { view: 'canvas', page: 'light' },
	pages: [{ id: 'light', name: 'ライト' }, { id: 'dark', name: 'ダーク' }],
	boards: {}, order: [], notes: {}, designSystems: [],
};
for (const t of Object.values(themes)) {
	let y = 0;
	for (const g of GROUPS) {
		const list = BOARDS.filter((b) => b.group === g.id && (!b.themes || b.themes.includes(t.id)));
		if (!list.length) continue;
		let maxW = 0;
		const top = y;
		for (let i = 0; i < list.length; i += PER_ROW) {
			const row = list.slice(i, i + PER_ROW);
			let x = 0;
			for (const b of row) {
				const file = `${fileOf(b, t)}.dc.html`;
				canvas.boards[file] = { x, y, w: b.w, h: b.h, title: b.title, radius: b.radius, page: t.id };
				canvas.order.push(file);
				x += b.w + GAP_X;
			}
			maxW = Math.max(maxW, x - GAP_X);
			y += Math.max(...row.map((b) => b.h)) + GAP_ROW;
		}
		canvas.notes[`${t.id}-${g.id}`] = { x: 0, y: top - TITLE_UP, text: g.title, kind: 'title1', maxW, page: t.id };
		y += GAP_GROUP - GAP_ROW;
	}
}
// 入口は Main.dc.html
canvas.order.sort((a, b) => (a === 'Main.dc.html' ? -1 : b === 'Main.dc.html' ? 1 : 0));
if (!only.length) writeFileSync(join(mockDir, 'canvas.json'), `${JSON.stringify(canvas, null, '\t')}\n`);

// 一覧ページ。画像は置かず、HTML を縮めて埋め込む。
if (!only.length) {
	const light = themes.light;
	const card = (b) => {
		const s = 320 / b.w;
		const has = (id) => !b.themes || b.themes.includes(id);
		const first = has('light') ? b.name : `${b.name}-Dark`;
		return `    <div class="card">
      <a class="thumb" href="html/${first}.html" style="height:${Math.round(b.h * s)}px"><iframe src="html/${first}.html" loading="lazy" tabindex="-1" style="width:${b.w + 80}px;height:${b.h + 80}px;transform:scale(${s.toFixed(4)});margin:${-40 * s}px 0 0 ${-40 * s}px"></iframe></a>
      <span class="title">${esc(b.title)}</span>
      <span class="file">${b.name}${has('light') ? ` · <a href="html/${b.name}.html">ライト</a>` : ''}${has('dark') ? ` · <a href="html/${b.name}-Dark.html">ダーク</a>` : ''}</span>
    </div>`;
	};
	writeFileSync(join(root, 'index.html'), `<!DOCTYPE html>
<html lang="ja">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>PiMate デスクトップ 画面モック</title>
<!-- build.mjs が生成するファイル。直接編集しない -->
<style>
html{background:${light.base}}
body{margin:0;padding:40px 24px 72px;color:${light.ink};font-family:-apple-system,BlinkMacSystemFont,'Hiragino Sans','Noto Sans JP',system-ui,sans-serif;font-size:14px;line-height:1.6}
main{max-width:1060px;margin:0 auto}
h1{margin:0;font-size:22px;font-weight:600}
.lead{margin:8px 0 0;color:${light.ink2}}
a{color:${light.accentInk}}
h2{margin:44px 0 14px;font-size:15px;font-weight:600}
.grid{display:flex;flex-wrap:wrap;gap:28px 20px}
.card{display:flex;flex-direction:column;gap:2px;width:320px}
.thumb{display:block;width:320px;overflow:hidden;border-radius:6px;background:${light.panel};box-shadow:0 0 0 1px ${light.lineStrong};margin-bottom:8px}
.thumb iframe{border:0;transform-origin:0 0;pointer-events:none;display:block}
.title{font-size:13px;font-weight:600}
.file{font-size:12px;color:${light.ink3};font-family:'JetBrains Mono',ui-monospace,Menlo,monospace}
</style>
</head>
<body>
<main>
  <h1>PiMate デスクトップ 画面モック</h1>
  <p class="lead">画面を選ぶと、実寸の HTML を開きます。使い方と設計の決まりは <a href="README.md">README.md</a>、仕様の正本は <a href="../../SPEC.md">docs/SPEC.md</a> です。</p>
${GROUPS.map((g) => {
		const list = BOARDS.filter((b) => b.group === g.id);
		return list.length ? `  <h2>${esc(g.title)}</h2>\n  <div class="grid">\n${list.map(card).join('\n')}\n  </div>` : '';
	}).filter(Boolean).join('\n')}
</main>
</body>
</html>
`);
}
console.log(`${count} 枚を書き出しました`);
