#!/usr/bin/env node
// html/*.html を PNG（2 倍の解像度）に書き出す。画像は Git に入れない（png/ は .gitignore）。
// 使い方: node docs/design/desktop/export.mjs [出力先] [名前…]   （Chrome / Chromium が必要。CHROME で指定できる）
// 先に node docs/design/desktop/build.mjs で html/ を作り直しておく。
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = dirname(fileURLToPath(import.meta.url));
const [outArg, ...only] = process.argv.slice(2);
const out = resolve(outArg ?? join(root, 'png'));
const chrome = process.env.CHROME ?? ['google-chrome-stable', 'google-chrome', 'chromium', 'chromium-browser',
	'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'].find((c) => {
	try { execFileSync(c, ['--version'], { stdio: 'ignore' }); return true; } catch { return false; }
});
if (!chrome) {
	console.error('Chrome / Chromium が見つかりません。CHROME=<実行ファイル> を指定してください。');
	process.exit(1);
}
const canvas = JSON.parse(readFileSync(join(root, 'mock', 'canvas.json'), 'utf8'));
const profile = join(tmpdir(), `pimate-desktop-export-${process.pid}`);
mkdirSync(out, { recursive: true });
for (const file of canvas.order) {
	const name = file.replace(/\.dc\.html$/, '');
	if (only.length && !only.includes(name)) continue;
	const { w, h } = canvas.boards[file];
	// HTML はウィンドウの周りに 40px の余白を付けている
	execFileSync(chrome, ['--headless=new', '--disable-gpu', '--hide-scrollbars', '--no-first-run',
		`--user-data-dir=${profile}`, '--virtual-time-budget=4000', `--window-size=${w + 80},${h + 80}`, '--force-device-scale-factor=2',
		`--screenshot=${join(out, `${name}.png`)}`, pathToFileURL(join(root, 'html', `${name}.html`)).href], { stdio: 'ignore' });
	console.log(`${name}  ${w}×${h}`);
}
rmSync(profile, { recursive: true, force: true });
