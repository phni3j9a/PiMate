// ボードの一覧と並べ方。ここに足すと、キャンバス・HTML・一覧に出る。
import { SIZE } from './tokens.mjs';
import { Main, Waiting } from './screens/chat.mjs';
import { GitHub, Review, Subagents } from './screens/inspector.mjs';
import { FirstStep, Machine, NewPi, Pair, PairConfirm, Settings } from './screens/pages.mjs';
import { Commands, Drop, Empty, Failed, Rich, Viewer } from './screens/rich.mjs';
import { Attach, Compact, Linux, Medium, Reconnect } from './screens/states.mjs';
import { Components, Tokens } from './screens/system.mjs';
import { Confirm, Context, Menu, Model, Palette, Resume, Shortcuts, Tree, Usage } from './screens/float.mjs';

export const GROUPS = [
	{ id: 'chat', title: '会話' },
	{ id: 'inspector', title: '右ペイン — 変更・サブエージェント・GitHub' },
	{ id: 'float', title: '重ねる面 — パレット・メニュー・ポップオーバー・ダイアログ' },
	{ id: 'page', title: 'ページ — 新しい Pi・設定・はじめての起動' },
	{ id: 'state', title: '状態 — 再接続・PC で操作・狭いウィンドウ・Linux' },
	{ id: 'system', title: 'デザインシステム' },
];

const [W, H] = SIZE.window;
export const BOARDS = [Main, Waiting, Failed, Rich, Commands, Drop, Empty, Review, Subagents, GitHub, Palette, Model, Usage, Menu, Context, Resume, Tree, Confirm, Viewer, Shortcuts, NewPi, Settings, Machine, Pair, PairConfirm, FirstStep, Reconnect, Attach, Medium, Compact, Linux, Tokens, Components].map((b) => ({ w: W, h: H, radius: 12, ...b }));
