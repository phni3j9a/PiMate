//! アイコン。形の正本は docs/design/desktop/src/icons.mjs（24px の格子・線 1.75px）。
//! その表をそのまま読むので、アイコンを足す・直すときは icons.mjs だけを編集する。
use super::*;
use std::borrow::Cow;

const SOURCE: &str = include_str!("../../../../../docs/design/desktop/src/icons.mjs");
/// icons.mjs にない形。gpui-component の部品（入力欄の消去・最大化の解除）が名前で引く。
const EXTRA: &[(&str, &str)] = &[
    (
        "circle-x",
        r#"<circle cx="12" cy="12" r="8.5"/><path d="m9.5 9.5 5 5M14.5 9.5l-5 5"/>"#,
    ),
    (
        "window-restore",
        r#"<rect x="5.5" y="8.5" width="10" height="10" rx="1.5"/><path d="M8.5 8.5v-3h10v10h-3"/>"#,
    ),
];
/// gpui-component が使う名前 → icons.mjs の名前。
const ALIASES: &[(&str, &str)] = &[
    ("close", "x"),
    ("window-close", "x"),
    ("window-minimize", "minus"),
    ("window-maximize", "square"),
    ("chevron-right", "chevRight"),
    ("chevron-left", "chevLeft"),
    ("chevron-down", "chevDown"),
    ("chevron-up", "chevUp"),
    ("triangle-alert", "alert"),
    ("external-link", "external"),
    ("circle-check", "check"),
];
/// PiMate の Mt マークの 3 色（docs/design/icon-kit/source/geometry.json と同じ形）。
const MARK: [(&str, &str); 3] = [
    (
        "mark-blue",
        "M0,0L101,0L204,107L204,224L175,224L112,180L112,361L0,361ZM204,224L300,224L300,332L204,332Z",
    ),
    (
        "mark-coral",
        "M204,107L313,0L388,0L388,224L300,224L300,134L204,134Z",
    ),
    (
        "mark-yellow",
        "M388,134L460,134L460,224L388,224ZM300,224L388,224L388,320L460,320L460,408L300,408Z",
    ),
];

fn table() -> impl Iterator<Item = (&'static str, &'static str)> {
    let rows = SOURCE
        .split_once("const P = {")
        .and_then(|(_, rest)| rest.split_once("\n};"))
        .map_or("", |(rows, _)| rows);
    rows.lines().filter_map(|line| {
        let (name, body) = line.trim().split_once(": '")?;
        Some((name, body.strip_suffix("',")?))
    })
}
fn body(name: &str) -> Option<&'static str> {
    let name = ALIASES
        .iter()
        .find(|(alias, _)| *alias == name)
        .map_or(name, |(_, to)| to);
    table()
        .chain(EXTRA.iter().copied())
        .find(|(n, _)| *n == name)
        .map(|(_, body)| body)
}

/// アイコン。`name` は icons.mjs の名前（`search`・`chevRight` など）。
/// svg は親の文字色を継がないので、色は必ず渡す。線は mock と同じく 13px 以下で 2、20px 以上で 1.6。
pub(in crate::screen) fn icon(name: &'static str, size: f32, color: Hsla) -> Svg {
    debug_assert!(
        body(name).is_some() || BRANDS.iter().any(|(n, _)| *n == name),
        "未定義のアイコン: {name}"
    );
    let stroke = if size <= 13. {
        "@2"
    } else if size >= 20. {
        "@1.6"
    } else {
        ""
    };
    svg()
        .path(format!("icons/{name}{stroke}.svg"))
        .size(px(size))
        .flex_none()
        .text_color(color)
}
/// Mt マーク（3 色）。`size` は幅。
pub(in crate::screen) fn mark(p: &Colors, size: f32) -> Div {
    let layer = |name: &str, color: Hsla| {
        svg()
            .path(format!("icons/{name}.svg"))
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .text_color(color)
    };
    div()
        .relative()
        .flex_none()
        .w(px(size))
        .h(px(size * 408. / 460.))
        .child(layer("mark-blue", p.mark_blue))
        .child(layer("mark-coral", p.mark_coral))
        .child(layer("mark-yellow", p.mark_yellow))
}

/// 線画ではない印（単色の塗り）。
const BRANDS: &[(&str, &[u8])] = &[
    (
        "pimate-mark",
        include_bytes!("../../../../../docs/design/icon-kit/source/mark-black.svg"),
    ),
    (
        "github-mark",
        include_bytes!("../../../../ios/App/Assets.xcassets/github-mark.imageset/github-mark.svg"),
    ),
    (
        "grok-bot",
        include_bytes!("../../../../ios/App/Assets.xcassets/grok-bot.imageset/grok-bot.svg"),
    ),
];

pub(crate) struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let Some(name) = path
            .strip_prefix("icons/")
            .and_then(|s| s.strip_suffix(".svg"))
        else {
            return Ok(None);
        };
        let (name, stroke) = name.split_once('@').unwrap_or((name, "1.75"));
        if let Some((_, bytes)) = BRANDS.iter().find(|(n, _)| *n == name) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        if let Some((_, d)) = MARK.iter().find(|(n, _)| *n == name) {
            return Ok(Some(
                format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 408"><path d="{d}"/></svg>"#)
                    .into_bytes()
                    .into(),
            ));
        }
        Ok(body(name).map(|body| {
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="{stroke}" stroke-linecap="round" stroke-linejoin="round">{}</svg>"#,
                body.replace("currentColor", "black")
            )
            .into_bytes()
            .into()
        }))
    }
    fn list(&self, _: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(table()
            .chain(EXTRA.iter().copied())
            .map(|(n, _)| n)
            .chain(BRANDS.iter().map(|(n, _)| *n))
            .chain(MARK.iter().map(|(n, _)| *n))
            .map(|n| format!("icons/{n}.svg").into())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::{ALIASES, Assets, body, table};
    use gpui::AssetSource;
    #[test]
    fn every_icon_in_the_mock_table_is_served_as_svg() {
        let names: Vec<_> = table().map(|(n, _)| n).collect();
        // 表の読み取りが壊れたら（icons.mjs の書き方が変わったら）ここで気づく。
        assert!(names.len() >= 70, "{}", names.len());
        for name in names
            .iter()
            .copied()
            .chain(["circle-x", "pimate-mark", "mark-blue"])
        {
            for stroke in ["", "@2"] {
                let svg = Assets
                    .load(&format!("icons/{name}{stroke}.svg"))
                    .unwrap()
                    .unwrap_or_else(|| panic!("{name}"));
                assert!(
                    svg.starts_with(b"<svg") && svg.ends_with(b"</svg>"),
                    "{name}"
                );
                assert!(!svg.windows(12).any(|w| w == b"currentColor"), "{name}");
            }
        }
        for (alias, to) in ALIASES {
            assert!(body(to).is_some() && body(alias).is_some(), "{alias}");
        }
        assert!(Assets.load("icons/unknown.svg").unwrap().is_none());
    }
}
