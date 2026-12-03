// クラスで書いたマークアップを、インラインの style に直す。
// デザインキャンバスのプロパティパネルはインラインの style を編集するため、
// 書き出す .dc.html にはクラスを残さない（ホバー用の x- で始まるクラスだけ残す）。
//
// 決まり: ルールは「クラス1つ = 宣言の並び」だけ。子孫セレクターは使わない。
// 同じプロパティは、スタイル表で後に定義したクラスが勝ち、最後に要素自身の style が勝つ。

const VOID = new Set(['img', 'input', 'br', 'hr', 'meta', 'link', 'source', 'wbr']);
const TAG_BASE = {
	button: 'appearance:none;border:0;background:transparent;padding:0;margin:0;font:inherit;color:inherit;text-align:inherit;cursor:pointer',
	input: 'appearance:none;border:0;outline:0;background:transparent;padding:0;margin:0;font:inherit;color:inherit;min-width:0',
	a: 'color:inherit;text-decoration:none',
	p: 'margin:0', h1: 'margin:0;font:inherit', h2: 'margin:0;font:inherit', h3: 'margin:0;font:inherit',
	ul: 'margin:0;padding:0;list-style:none', ol: 'margin:0;padding:0;list-style:none',
	pre: 'margin:0;font:inherit;white-space:pre', code: 'font:inherit', label: 'display:block',
};
const BOXED = /^(padding|border(-(top|right|bottom|left|width))?)$/;

const parseDecls = (text, into) => {
	for (const part of text.split(';')) {
		const i = part.indexOf(':');
		if (i < 0) continue;
		const prop = part.slice(0, i).trim();
		const value = part.slice(i + 1).trim();
		if (!prop || !value) continue;
		into.delete(prop); // 後から書いたものを後ろに置く（shorthand と longhand の順を保つ）
		into.set(prop, value.replace(/"/g, "'")); // style 属性は二重引用符で囲むので、値の中は一重にする
	}
};

export function inline(html, rules) {
	const order = new Map(Object.keys(rules).map((k, i) => [k, i]));
	let out = '';
	let i = 0;
	while (i < html.length) {
		const lt = html.indexOf('<', i);
		if (lt < 0) { out += html.slice(i); break; }
		out += html.slice(i, lt);
		if (html.startsWith('<!--', lt)) {
			const end = html.indexOf('-->', lt);
			i = end + 3;
			continue; // コメントは落とす
		}
		if (html[lt + 1] === '/') {
			const gt = html.indexOf('>', lt);
			out += html.slice(lt, gt + 1);
			i = gt + 1;
			continue;
		}
		// 開始タグ: 名前と属性を読む（引用符の中の > を読み飛ばす）
		let j = lt + 1;
		while (/[\w-]/.test(html[j])) j++;
		const tag = html.slice(lt + 1, j);
		if (!tag) throw new Error(`タグとして読めない "<": ${JSON.stringify(html.slice(Math.max(0, lt - 40), lt + 40))}`);
		const attrs = [];
		let selfClose = false;
		for (;;) {
			while (/\s/.test(html[j])) j++;
			if (html[j] === '>') { j++; break; }
			if (html[j] === '/' && html[j + 1] === '>') { selfClose = true; j += 2; break; }
			let k = j;
			while (/[^\s=>/]/.test(html[k])) k++;
			const name = html.slice(j, k);
			if (!name) throw new Error(`属性を読めない: ${JSON.stringify(html.slice(lt, lt + 120))}`);
			let value = null;
			if (html[k] === '=') {
				const q = html[k + 1];
				if (q !== '"' && q !== "'") throw new Error(`属性は引用符で囲む: ${JSON.stringify(html.slice(lt, lt + 120))}`);
				const end = html.indexOf(q, k + 2);
				value = html.slice(k + 2, end);
				k = end + 1;
			}
			attrs.push([name, value]);
			j = k;
		}
		const style = new Map();
		if (TAG_BASE[tag]) parseDecls(TAG_BASE[tag], style);
		const kept = [];
		const classAttr = attrs.find(([n]) => n === 'class');
		if (classAttr) {
			const names = classAttr[1].split(/\s+/).filter(Boolean);
			for (const n of names) {
				if (n.startsWith('x-')) kept.push(n);
				else if (!order.has(n)) throw new Error(`未定義のクラス "${n}": ${JSON.stringify(html.slice(lt, lt + 160))}`);
			}
			for (const n of names.filter((n) => order.has(n)).sort((a, b) => order.get(a) - order.get(b))) parseDecls(rules[n], style);
		}
		const own = attrs.find(([n]) => n === 'style');
		if (own) parseDecls(own[1], style);
		if ([...style.keys()].some((p) => BOXED.test(p)) && !style.has('box-sizing')) style.set('box-sizing', 'border-box');
		const rest = attrs.filter(([n]) => n !== 'class' && n !== 'style');
		let s = `<${tag}`;
		if (kept.length) s += ` class="${kept.join(' ')}"`;
		for (const [n, v] of rest) s += v === null ? ` ${n}` : ` ${n}="${v}"`;
		if (style.size) s += ` style="${[...style].map(([p, v]) => `${p}: ${v}`).join('; ')}"`;
		s += '>';
		if (selfClose && !VOID.has(tag)) s += `</${tag}>`;
		out += s;
		i = j;
	}
	if (out.includes('{{')) throw new Error('本文に "{{" がある（キャンバスが式として読む）');
	return out;
}

export const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
