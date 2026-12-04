//! 会話のコード・差分と変更レビューで共用する字句解析。
use std::ops::Range;
/// コメントの書き方で分けた言語の種類。知らない言語は色づけしない。
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Lang {
    None,
    /// `//` と `/* */`（TypeScript・Go・CSS・JSON など）。
    Slash,
    /// Slash と同じコメント。単引用符ではライフタイムと文字リテラルを区別する。
    Rust,
    /// C++ と C23: 数値内で単引用符を桁区切りに使える。
    Cpp,
    /// `#`（Python・シェル・YAML・TOML など）。
    Hash,
    /// `--`（SQL・Lua）。
    Dash,
    /// 統合差分。行頭の `+` `-` `@@` で色を分ける。
    Diff,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Token {
    Keyword,
    Text,
    Number,
    Comment,
    Added,
    Removed,
}
impl Token {
    pub(super) fn color(self, p: &super::Colors) -> gpui::Hsla {
        match self {
            Token::Keyword => p.syn_kw,
            Token::Text => p.syn_str,
            Token::Number => p.syn_num,
            Token::Comment => p.syn_com,
            Token::Added => p.add_ink,
            Token::Removed => p.del_ink,
        }
    }
}
/// コードブロックの言語名、またはファイルの拡張子から。
pub(super) fn lang(name: &str) -> Lang {
    let name = name.rsplit(['.', '/']).next().unwrap_or(name);
    match name.to_ascii_lowercase().as_str() {
        "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "typescript" | "javascript" | "json"
        | "jsonc" | "json5" | "go" | "java" | "kt" | "kts" | "kotlin" | "swift" | "cs" | "css"
        | "scss" | "less" | "php" | "dart" | "zig" | "scala" | "groovy" | "gradle" | "proto"
        | "m" | "mm" | "vue" | "svelte" => Lang::Slash,
        "rs" | "rust" => Lang::Rust,
        "c" | "h" | "cc" | "cpp" | "c++" | "cxx" | "hh" | "hpp" | "hxx" => Lang::Cpp,
        "py" | "python" | "sh" | "bash" | "zsh" | "fish" | "shell" | "rb" | "ruby" | "yaml"
        | "yml" | "toml" | "pl" | "r" | "ps1" | "dockerfile" | "makefile" | "mk" | "conf"
        | "ini" | "nix" | "ex" | "exs" | "tf" | "hcl" => Lang::Hash,
        "sql" | "lua" => Lang::Dash,
        "diff" | "patch" => Lang::Diff,
        _ => Lang::None,
    }
}
pub(super) const KEYWORDS: &[&str] = &[
    "False",
    "None",
    "Self",
    "True",
    "abstract",
    "and",
    "as",
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "def",
    "default",
    "defer",
    "del",
    "delete",
    "describe",
    "do",
    "elif",
    "else",
    "enum",
    "except",
    "export",
    "extends",
    "extern",
    "false",
    "final",
    "finally",
    "fn",
    "for",
    "from",
    "fun",
    "func",
    "function",
    "global",
    "if",
    "impl",
    "implements",
    "import",
    "in",
    "instanceof",
    "interface",
    "is",
    "it",
    "lambda",
    "let",
    "loop",
    "match",
    "mod",
    "mut",
    "namespace",
    "new",
    "nil",
    "not",
    "null",
    "of",
    "or",
    "override",
    "package",
    "pass",
    "private",
    "protected",
    "pub",
    "public",
    "raise",
    "readonly",
    "ref",
    "return",
    "self",
    "static",
    "struct",
    "super",
    "switch",
    "this",
    "throw",
    "trait",
    "true",
    "try",
    "type",
    "typeof",
    "undefined",
    "unsafe",
    "use",
    "val",
    "var",
    "void",
    "where",
    "while",
    "with",
    "yield",
];
/// 依存を増やさない最小限の字句解析（mock の `tokenize` と同じ粒度）: コメント・文字列・数値・キーワード。
pub(super) fn tokenize(code: &str, lang: Lang) -> Vec<(Range<usize>, Token)> {
    let mut out = Vec::new();
    if lang == Lang::Diff {
        let mut at = 0;
        for l in code.split_inclusive('\n') {
            let body = l.trim_end_matches('\n');
            let token = match body.as_bytes().first() {
                Some(b'+') if !body.starts_with("+++") => Some(Token::Added),
                Some(b'-') if !body.starts_with("---") => Some(Token::Removed),
                Some(b'@') => Some(Token::Comment),
                _ => None,
            };
            if let Some(token) = token.filter(|_| !body.is_empty()) {
                out.push((at..at + body.len(), token));
            }
            at += l.len();
        }
        return out;
    }
    if lang == Lang::None {
        return out;
    }
    let b = code.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    let line_end = |from: usize| code[from..].find('\n').map_or(b.len(), |n| from + n);
    let mut i = 0;
    let mut unmatched_single_end = 0;
    while i < b.len() {
        let c = b[i];
        let rest = &code[i..];
        let comment = match lang {
            Lang::Slash | Lang::Rust | Lang::Cpp if rest.starts_with("//") => Some(line_end(i)),
            Lang::Slash | Lang::Rust | Lang::Cpp if rest.starts_with("/*") => {
                Some(rest[2..].find("*/").map_or(b.len(), |n| i + n + 4))
            }
            Lang::Hash if c == b'#' => Some(line_end(i)),
            Lang::Dash if rest.starts_with("--") => Some(line_end(i)),
            _ => None,
        };
        if let Some(end) = comment {
            out.push((i..end, Token::Comment));
            i = end;
        } else if matches!(c, b'"' | b'\'' | b'`') {
            // 1 行の中で閉じる文字列だけ（バッククォートは複数行）。Rust のライフタイムは文字列にしない。
            if c == b'\'' && i < unmatched_single_end {
                i += 1;
                continue;
            }
            if c == b'\''
                && lang == Lang::Rust
                && rest[1..].chars().next().is_some_and(|ch| {
                    (ch.is_alphabetic() || ch == '_')
                        && !rest[1 + ch.len_utf8()..].starts_with('\'')
                })
            {
                i += 1;
                continue;
            }
            let start = i;
            let mut closed = false;
            i += 1;
            while i < b.len() && (b[i] != b'\n' || c == b'`') {
                let ch = b[i];
                i += 1;
                if ch == c {
                    closed = true;
                    out.push((start..i, Token::Text));
                    break;
                }
                if ch == b'\\' && i < b.len() && (b[i] != b'\n' || c == b'`') {
                    i += 1;
                }
            }
            // it's のような閉じない引用符の後も読む。同じ行末まで繰り返し探さない。
            if !closed && c == b'\'' {
                unmatched_single_end = i;
                i = start + 1;
            }
        } else if c.is_ascii_digit() {
            let digit = if rest.starts_with("0x") || rest.starts_with("0X") {
                u8::is_ascii_hexdigit
            } else {
                u8::is_ascii_digit
            };
            let mut j = i + 1;
            while j < b.len()
                && (b[j].is_ascii_alphanumeric()
                    || matches!(b[j], b'_' | b'%')
                    || (lang == Lang::Cpp
                        && b[j] == b'\''
                        && digit(&b[j - 1])
                        && b.get(j + 1).is_some_and(digit))
                    || (b[j] == b'.' && b.get(j + 1).is_some_and(u8::is_ascii_digit)))
            {
                j += 1;
            }
            out.push((i..j, Token::Number));
            i = j;
        } else if word(c) || (c == b'@' && b.get(i + 1).is_some_and(|c| c.is_ascii_alphabetic())) {
            let mut j = i + 1;
            while j < b.len() && (word(b[j]) || (c == b'@' && b[j] == b'-')) {
                j += 1;
            }
            if c == b'@' || KEYWORDS.binary_search(&&code[i..j]).is_ok() {
                out.push((i..j, Token::Keyword));
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}
