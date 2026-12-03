# 同梱フォント

どちらも SIL Open Font License 1.1 です。公式の配布物から静的 TTF をそのまま取り出しています（改変なし）。アプリには `include_bytes!` で埋め込みます（`src/screen/theme.rs` の `register_fonts`）。

| ファイル | 出どころ | ライセンス文 |
|---|---|---|
| `Inter-{Regular,Medium,SemiBold,Bold}.ttf` | [rsms/inter v4.1](https://github.com/rsms/inter/releases/tag/v4.1) の `Inter-4.1.zip`（`extras/ttf/`）。SHA-256 `9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e` | `Inter-LICENSE.txt` |
| `JetBrainsMono-{Regular,Medium,Bold}.ttf` | [JetBrains/JetBrainsMono v2.304](https://github.com/JetBrains/JetBrainsMono/releases/tag/v2.304) の `JetBrainsMono-2.304.zip`（`fonts/ttf/`）。SHA-256 `6f6376c6ed2960ea8a963cd7387ec9d76e3f629125bc33d1fdcd7eb7012f7bbf` | `JetBrainsMono-OFL.txt` |

配布物（tar.gz・zip・.deb・.dmg）には、この 2 つのライセンス文を同梱してください。日本語のフォントは同梱せず、OS のもの（Linux は Noto Sans CJK JP、macOS はヒラギノ）を使います。
