use super::*;
use image::ImageDecoder;
use pimate_markdown::Image as MarkdownImage;
use state::{
    Page,
    images::{Source, history_count, history_source},
};
use std::io::Cursor;
type OnViewerClose = std::rc::Rc<dyn Fn(&mut Window, &mut App)>;

/// タイルの高さ（mock の Rich）。幅は画像の縦横比で決める。
pub(crate) const TILE_ANSWER: f32 = 116.;
/// 自分の発言・ツールの結果の画像。
pub(super) const TILE_MESSAGE: f32 = 84.;
/// 入力欄の添付。
const TILE_ATTACHMENT: f32 = 56.;
/// 大きく見るときの、下の小さい一覧。
const TILE_THUMB: f32 = 52.;

#[derive(Clone)]
pub(crate) struct Media {
    pub page: Page,
    pub files: bool,
    pub viewer: Entity<Viewer>,
}
#[derive(Clone)]
pub(crate) struct Gallery {
    page: Page,
    source: GallerySource,
}
#[derive(Clone)]
enum GallerySource {
    History {
        entry: String,
        row: Arc<Value>,
        fetch: bool,
    },
    Markdown {
        entry: String,
        images: Arc<[MarkdownImage]>,
    },
}
impl Gallery {
    pub(crate) fn http_link(&self, index: u64, id: String) -> Option<Button> {
        let GallerySource::Markdown { images, .. } = &self.source else {
            return None;
        };
        let image = images.get(index as usize)?;
        let url = &image.src;
        if !url
            .get(..7)
            .is_some_and(|s| s.eq_ignore_ascii_case("http://"))
        {
            return None;
        }
        let url = url.clone();
        Some(
            Button::new(SharedString::from(id))
                .small()
                .lead("external")
                .label(format!(
                    "リンク: {}",
                    if image.alt.is_empty() {
                        &url
                    } else {
                        image.alt.as_str()
                    }
                ))
                .on_click(move |_, _, cx| cx.open_url(&url)),
        )
    }
    pub(crate) fn markdown(page: &Page, entry: &str, images: Arc<[MarkdownImage]>) -> Self {
        Self {
            page: page.clone(),
            source: GallerySource::Markdown {
                entry: entry.into(),
                images,
            },
        }
    }
    fn count(&self) -> u64 {
        match &self.source {
            GallerySource::History { row, .. } => history_count(row),
            GallerySource::Markdown { images, .. } => images.len() as u64,
        }
    }
    fn label(&self, i: u64) -> String {
        if let GallerySource::Markdown { images, .. } = &self.source
            && let Some(v) = images.get(i as usize)
            && !v.alt.is_empty()
        {
            return v.alt.clone();
        }
        format!("画像 {} / {}", i + 1, self.count())
    }
    /// 大きく見るときの見出し（代替テキストがあればそれ）。
    fn title(&self, i: u64) -> String {
        match &self.source {
            GallerySource::Markdown { images, .. } => images
                .get(i as usize)
                .map(|v| v.alt.clone())
                .filter(|alt| !alt.is_empty()),
            GallerySource::History { .. } => None,
        }
        .unwrap_or_else(|| "画像".into())
    }
    /// どこにある画像か。
    fn origin(&self) -> &'static str {
        match &self.source {
            GallerySource::History { row, .. } => match row["kind"].as_str() {
                Some("user") => "あなたの発言",
                Some("tool_result") => "ツールの結果",
                _ => "Pi の回答",
            },
            GallerySource::Markdown { .. } => "Pi の回答",
        }
    }
    fn source(&self, index: u64, thumb: bool) -> Option<Source<'_>> {
        match &self.source {
            GallerySource::History { entry, row, fetch } => {
                history_source(entry, row, index, thumb, *fetch)
            }
            GallerySource::Markdown { entry, images } => {
                Source::markdown(images.get(index as usize)?, entry).ok()
            }
        }
    }
}
#[derive(Default)]
pub(crate) struct Viewer {
    pub table: Option<(chat_text::TableData, Option<Gallery>)>,
    photo: Option<(Gallery, u64)>,
}
#[derive(Default)]
struct Tile {
    task: Option<Task<()>>,
    image: Option<Result<Arc<RenderImage>, Error>>,
}
fn decode(bytes: &[u8], thumb: bool) -> Result<Arc<RenderImage>, Error> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| Error::InvalidMessage)?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(64 << 20);
    reader.limits(limits);
    let mut d = reader.into_decoder().map_err(|_| Error::InvalidMessage)?;
    if d.total_bytes() > 64 << 20 {
        return Err(Error::BadRequest);
    }
    let orientation = d.orientation().map_err(|_| Error::InvalidMessage)?;
    let mut im = image::DynamicImage::from_decoder(d).map_err(|_| Error::InvalidMessage)?;
    im.apply_orientation(orientation);
    let edge = if thumb { 256 } else { 2560 };
    if im.width().max(im.height()) > edge {
        im = im.thumbnail(edge, edge)
    }
    let mut data = im.into_rgba8();
    for p in data.pixels_mut() {
        p.0.swap(0, 2)
    }
    Ok(Arc::new(RenderImage::new([image::Frame::new(data)])))
}
#[derive(Default)]
struct Zoom {
    scale: Option<f32>,
    offset: Point<Pixels>,
    drag: Option<Point<Pixels>>,
    /// 最後に描いた倍率（ヘッダーの「100%」）。
    shown: f32,
}
impl Zoom {
    fn geometry(
        &self,
        view: Size<Pixels>,
        native: Size<Pixels>,
    ) -> (f32, Point<Pixels>, Size<Pixels>) {
        let scale = self.scale.unwrap_or_else(|| {
            (view.width / native.width)
                .min(view.height / native.height)
                .min(1.)
        });
        let scaled = size(native.width * scale, native.height * scale);
        let axis = |available: Pixels, length: Pixels, offset: Pixels| {
            let center = (available - length) * 0.5;
            if center >= px(0.) {
                center
            } else {
                (center + offset).clamp(center * 2., px(0.))
            }
        };
        (
            scale,
            point(
                axis(view.width, scaled.width, self.offset.x),
                axis(view.height, scaled.height, self.offset.y),
            ),
            scaled,
        )
    }
    /// いまの倍率から `factor` 倍にする（ボタンと ⌘+・⌘−）。
    fn step(&mut self, factor: f32) {
        self.scale = Some((self.shown.max(0.02) * factor).clamp(0.02, 16.));
    }
}
fn zoomed(state: &Entity<Zoom>, im: Arc<RenderImage>, w: &mut Window) -> AnyElement {
    let viewport = std::rc::Rc::new(std::cell::Cell::new(Size::<Pixels>::default()));
    let dimensions = viewport.clone();
    let native = im
        .size(0)
        .map(|d| px(u32::from(d) as f32 / w.scale_factor()));
    let view = state.clone();
    let shown = state.clone();
    let scroll = state.clone();
    let press = state.clone();
    let drag = state.clone();
    let area = viewport.clone();
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .on_scroll_wheel(move |e, _, cx| {
            let dy = f32::from(e.delta.pixel_delta(px(36.)).y);
            scroll.update(cx, |z, cx| {
                let (old, _, _) = z.geometry(viewport.get(), native);
                z.scale = Some((old * (dy / 240.).exp()).clamp(0.02, 16.));
                cx.notify()
            });
            cx.stop_propagation();
        })
        .on_mouse_down(MouseButton::Left, move |e, _, cx| {
            press.update(cx, |z, _| z.drag = Some(e.position))
        })
        .on_mouse_move(move |e, _, cx| {
            drag.update(cx, |z, cx| {
                if e.pressed_button != Some(MouseButton::Left) {
                    z.drag = None;
                    return;
                }
                if let Some(previous) = z.drag {
                    z.drag = Some(e.position);
                    let (_, origin, scaled) = z.geometry(area.get(), native);
                    let center = point(
                        (area.get().width - scaled.width) * 0.5,
                        (area.get().height - scaled.height) * 0.5,
                    );
                    z.offset = origin - center + (e.position - previous);
                    cx.notify();
                }
            })
        })
        .child(
            canvas(
                move |bounds, _, cx| {
                    dimensions.set(bounds.size);
                    let scale = shown.read(cx).geometry(bounds.size, native).0;
                    if shown.read(cx).shown != scale {
                        shown.update(cx, |z, cx| {
                            z.shown = scale;
                            cx.notify()
                        });
                    }
                },
                move |bounds, _, w, cx| {
                    let (_, origin, size) = view.read(cx).geometry(bounds.size, native);
                    let image = Bounds::new(bounds.origin + origin, size);
                    let radius = Corners::all(px(theme::R_ROW));
                    // 暗い覆いの上で浮かせる（mock の Viewer: 0 24px 72px）。
                    w.paint_shadows(
                        image,
                        radius,
                        &[BoxShadow {
                            color: gpui::black().opacity(0.5),
                            offset: point(px(0.), px(24.)),
                            blur_radius: px(36.),
                            spread_radius: px(0.),
                        }],
                    );
                    let _ = w.paint_image(image, radius, im, 0, false);
                },
            )
            .size_full(),
        )
        .into_any_element()
}
/// 画像 1 枚。`tile` はタイルの高さ（幅は縦横比で決める）、None は大きく見るときの拡大できる表示。
fn photo(
    id: SharedString,
    gallery: Gallery,
    index: u64,
    tile: Option<f32>,
    zoom: Option<&Entity<Zoom>>,
    w: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let p = Colors::of(cx);
    let thumb = tile.is_some();
    let slot = w.use_keyed_state(id.clone(), cx, |_, cx| {
        cx.on_release(|t: &mut Tile, cx| {
            if let Some(Ok(im)) = t.image.take() {
                cx.drop_image(im, None)
            }
        })
        .detach();
        Tile::default()
    });
    let note = |text: String| {
        div()
            .f12()
            .px(px(6.))
            .text_color(p.ink2)
            .child(text)
            .into_any_element()
    };
    // タイルの幅。読み込む前は mock の比（184:116）、読み込んだら画像の比（極端な比は切り取る）。
    let mut aspect = 184. / 116.;
    let content = match (&slot.read(cx).image, zoom) {
        (Some(Ok(im)), Some(zoom)) => zoomed(zoom, im.clone(), w),
        (Some(Ok(im)), None) => {
            let native = im.size(0).map(|d| u32::from(d) as f32);
            if native.height > 0. {
                aspect = (native.width / native.height).clamp(0.75, 2.2);
            }
            img(im.clone())
                .object_fit(ObjectFit::Cover)
                .size_full()
                .rounded(px(theme::R_ROW - 1.))
                .into_any_element()
        }
        (Some(Err(_)), _) if tile.is_some_and(|h| h < TILE_MESSAGE) => {
            icon("image", 16., p.ink4).into_any_element()
        }
        (Some(Err(_)), _) => note(format!(
            "{}：この画像は PC の会話で確認してください。",
            gallery.label(index)
        )),
        (None, _) if thumb => icon("image", 16., p.ink4).into_any_element(),
        (None, _) => note("読み込み中…".into()),
    };
    let frame = match tile {
        Some(height) => div()
            .h(px(height))
            .w(px((height * aspect).round()))
            .flex_none()
            .rounded(px(theme::R_ROW))
            .bg(p.raised)
            .border_1()
            .border_color(p.line)
            .overflow_hidden(),
        None => div().size_full(),
    };
    frame
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .child(content)
        .child(
            canvas(
                move |bounds, w, cx| {
                    let visible = bounds.intersects(&w.content_mask().bounds);
                    slot.update(cx, |t, cx| {
                        if !visible {
                            t.task.take();
                            if let Some(im) = t.image.take() {
                                if let Ok(im) = im {
                                    cx.drop_image(im, Some(w))
                                }
                                cx.notify()
                            }
                            return;
                        }
                        if t.task.is_some() || t.image.is_some() {
                            return;
                        }
                        t.task = Some(cx.spawn(async move |this, cx| {
                            let r = cx
                                .background_executor()
                                .spawn(async move {
                                    let s =
                                        gallery.source(index, thumb).ok_or(Error::Unsupported)?;
                                    let bytes = gallery.page.image(s, thumb).await?;
                                    decode(&bytes, thumb)
                                })
                                .await;
                            let _ = this.update(cx, |t, cx| {
                                t.image = Some(r);
                                cx.notify()
                            });
                        }));
                    });
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}
impl Media {
    /// 画像のタイル（mock の tile）。押すと大きく開く。右クリックでも開ける。
    pub(crate) fn tile(
        &self,
        id: &str,
        gallery: Gallery,
        i: u64,
        height: f32,
        w: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let open = {
            let (viewer, gallery) = (self.viewer.clone(), gallery.clone());
            move |cx: &mut App| {
                viewer.update(cx, |s, cx| {
                    s.photo = Some((gallery.clone(), i));
                    cx.notify()
                })
            }
        };
        let menu = open.clone();
        context::on_right_click(
            div()
                .flex_none()
                .debug_selector(|| format!("gallery-tile-{i}"))
                .child(
                    Button::new(SharedString::from(format!("open:{id}")))
                        .bare()
                        .rounded(px(theme::R_ROW))
                        .tooltip(gallery.label(i))
                        .child(photo(
                            id.to_owned().into(),
                            gallery,
                            i,
                            Some(height),
                            None,
                            w,
                            cx,
                        ))
                        .on_click(move |_, _, cx| {
                            // 発言の札やツールの行には伝えない。
                            cx.stop_propagation();
                            open(cx)
                        }),
                ),
            move |m| {
                let open = menu.clone();
                m.item(
                    gpui_component::menu::PopupMenuItem::new("画像を開く")
                        .on_click(move |_, _, cx| open(cx)),
                )
            },
        )
        .into_any_element()
    }
    pub(super) fn history(
        &self,
        id: &str,
        v: &Value,
        fetch: bool,
        height: f32,
        w: &mut Window,
        cx: &mut App,
    ) -> Div {
        let p = Colors::of(cx);
        let gallery = Gallery {
            page: self.page.clone(),
            source: GallerySource::History {
                entry: id.into(),
                row: Arc::new(v.clone()),
                fetch,
            },
        };
        let count = gallery.count();
        div()
            .flex()
            .flex_wrap()
            .items_end()
            .gap(px(6.))
            .children((0..count.min(4)).map(|i| {
                self.tile(
                    &format!("history:{id}:{i}"),
                    gallery.clone(),
                    i,
                    height,
                    w,
                    cx,
                )
            }))
            .when(count > 4, |b| {
                b.child(
                    div()
                        .f11()
                        .text_color(p.ink3)
                        .child(format!("ほか {} 枚", count - 4)),
                )
            })
    }
    /// 表を大きく見る（会話のパネルの中に出す）。
    pub(super) fn panel(&self, p: &Colors, w: &mut Window, cx: &mut App) -> Option<AnyElement> {
        Viewer::panel(&self.viewer, Some(self), p, w, cx)
    }
}
/// 暗い覆いの上のアイコンのボタン（テーマによらず明るい線）。
fn glass(id: &'static str, name: &'static str, tip: &'static str, enabled: bool) -> Stateful<Div> {
    let on = Colors::new(true);
    div()
        .id(id)
        .size(px(28.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(theme::R_CONTROL))
        .when(enabled, |b| {
            b.hover(|s| s.bg(on.ink.opacity(0.12)))
                .active(|s| s.bg(on.ink.opacity(0.2)))
        })
        .tooltip(ui::tooltip(tip))
        .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
        .child(icon(name, 15., if enabled { on.ink } else { on.ink4 }))
}
impl Viewer {
    /// 画像を開いているか（ウィンドウ全体に重ねる）。
    pub(super) fn has_photo(&self) -> bool {
        self.photo.is_some()
    }
    pub(super) fn close(&mut self) {
        if self.photo.take().is_none() {
            self.table = None
        }
    }
    /// 表を大きく見る。会話のパネルを置き換える（画像は `photo` がウィンドウ全体に重ねる）。
    pub(super) fn panel(
        viewer: &Entity<Self>,
        media: Option<&Media>,
        p: &Colors,
        w: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let (t, g) = viewer.read(cx).table.clone()?;
        let dismiss = viewer.clone();
        let text = t.table.clone();
        let head = ui::window_drag(p.header().id("viewer-header"))
            .child(p.title("表"))
            .child(div().flex_1())
            .child(
                Button::new("copy-table")
                    .ghost()
                    .lead("copy")
                    .label("Markdown をコピー")
                    .debug_selector(|| "copy-table".into())
                    .on_click(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(text.markdown.clone()))
                    }),
            )
            .child(
                Button::icon("close-media", "x")
                    .tooltip("表を閉じる")
                    .debug_selector(|| "close-media".into())
                    .on_click(move |_, _, cx| {
                        dismiss.update(cx, |s, cx| {
                            s.close();
                            cx.notify()
                        })
                    }),
            )
            .children(ui::window_controls(p, w));
        Some(
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(head)
                .child(
                    div().min_h_0().flex_1().child(
                        div()
                            .id("full-table")
                            .size_full()
                            .p(px(16.))
                            .child(markdown::table(
                                "full",
                                &t,
                                None,
                                super::chat_text::TableMode::Viewer,
                                media.zip(g.as_ref()),
                                w,
                                cx,
                            )),
                    ),
                )
                .into_any_element(),
        )
    }
    /// 画像を大きく見る（mock の Viewer）。ウィンドウ全体を暗い覆いで覆い、← → で前後、
    /// ⌘+・⌘−（とホイール）で拡大、ドラッグで動かす。閉じたあとの後始末は `closed` に任せる。
    pub(super) fn photo(
        viewer: &Entity<Self>,
        focus: &FocusHandle,
        closed: OnViewerClose,
        p: &Colors,
        w: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let (g, i) = viewer.read(cx).photo.clone()?;
        let count = g.count();
        // 覆いの上は、テーマによらず明るい文字と線にする。
        let on = Colors::new(true);
        let zoom = w.use_keyed_state(SharedString::from(format!("zoom:full:{i}")), cx, |_, _| {
            Zoom::default()
        });
        let go = |to: Option<u64>| {
            let viewer = viewer.clone();
            move |cx: &mut App| {
                if let Some(to) = to {
                    viewer.update(cx, |s, cx| {
                        if let Some((_, i)) = &mut s.photo {
                            *i = to;
                            cx.notify()
                        }
                    })
                }
            }
        };
        let (prev, next) = (i.checked_sub(1), Some(i + 1).filter(|n| *n < count));
        let scale = |factor: Option<f32>| {
            let zoom = zoom.clone();
            move |cx: &mut App| {
                zoom.update(cx, |z, cx| {
                    match factor {
                        Some(factor) => z.step(factor),
                        // 等倍と、全体が収まる大きさを行き来する。
                        None if z.scale == Some(1.) => *z = Zoom::default(),
                        None => {
                            *z = Zoom {
                                scale: Some(1.),
                                ..Zoom::default()
                            }
                        }
                    }
                    cx.notify()
                })
            }
        };
        let close = {
            let (viewer, closed) = (viewer.clone(), closed.clone());
            move |w: &mut Window, cx: &mut App| {
                viewer.update(cx, |s, cx| {
                    s.close();
                    cx.notify()
                });
                closed(w, cx)
            }
        };
        let arrow = |id: &'static str, name: &'static str, to: Option<u64>| {
            let go = go(to);
            div()
                .id(id)
                .debug_selector(|| id.to_owned())
                .size(px(36.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(18.))
                .bg(on.ink.opacity(if to.is_some() { 0.10 } else { 0.05 }))
                .when(to.is_some(), |b| b.hover(|s| s.bg(on.ink.opacity(0.18))))
                .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                .on_click(move |_, _, cx| go(cx))
                .child(icon(name, 18., if to.is_some() { on.ink } else { on.ink4 }))
        };
        let percent = (zoom.read(cx).shown * 100.).round();
        let (zoom_in, zoom_out, zoom_reset) = (scale(Some(1.25)), scale(Some(0.8)), scale(None));
        let head = ui::window_drag(div().id("viewer-header"))
            .h(px(52.))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            // macOS は信号ボタンの場所を空ける。
            .pl(px(if cfg!(target_os = "macos") { 88. } else { 16. }))
            .pr(px(12.))
            .text_color(on.ink)
            .child(div().f13().w6().truncate().child(g.title(i)))
            .child(div().flex_none().f12().text_color(on.ink2).child(format!(
                "{} / {count} · {}",
                i + 1,
                g.origin()
            )))
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(2.))
                    .p(px(2.))
                    .rounded(px(theme::R_CONTROL + 1.))
                    .bg(on.ink.opacity(0.10))
                    .child(
                        glass("zoom-out", "minus", "縮小", true)
                            .on_click(move |_, _, cx| zoom_out(cx)),
                    )
                    .child(
                        div()
                            .id("zoom-reset")
                            .w(px(44.))
                            .flex()
                            .justify_center()
                            .mono()
                            .f(11.5, 18.)
                            .tooltip(ui::tooltip("等倍／全体を表示"))
                            .on_click(move |_, _, cx| zoom_reset(cx))
                            .child(if percent > 0. {
                                format!("{percent:.0}%")
                            } else {
                                String::new()
                            }),
                    )
                    .child(
                        glass("zoom-in", "plus", "拡大", true)
                            .on_click(move |_, _, cx| zoom_in(cx)),
                    ),
            )
            .child({
                let close = close.clone();
                glass("close-media", "x", "閉じる", true)
                    .ml(px(4.))
                    .debug_selector(|| "close-media".into())
                    .on_click(move |_, w, cx| close(w, cx))
            })
            .children(ui::window_controls(&on, w));
        let body = if let Some(link) = g.http_link(i, "full-link".into()) {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(link.debug_selector(|| "gallery-http".into()))
                .into_any_element()
        } else {
            photo(
                format!("full:{i}").into(),
                g.clone(),
                i,
                None,
                Some(&zoom),
                w,
                cx,
            )
        };
        // 小さい一覧は、いまの 1 枚の前後 9 枚まで。
        let first = i.saturating_sub(4).min(count.saturating_sub(9));
        let strip = (count > 1).then(|| {
            div()
                .h(px(92.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .children((first..count.min(first + 9)).map(|j| {
                    let go = go(Some(j));
                    div()
                        .id(("viewer-thumb", j as usize))
                        .rounded(px(theme::R_ROW + 1.))
                        .map(|d| {
                            if j == i {
                                d.shadow(vec![theme::edge(2., on.ink)])
                            } else {
                                d.opacity(0.6).hover(|s| s.opacity(0.9))
                            }
                        })
                        .on_click(move |_, _, cx| go(cx))
                        .child(photo(
                            format!("thumb:{j}").into(),
                            g.clone(),
                            j,
                            Some(TILE_THUMB),
                            None,
                            w,
                            cx,
                        ))
                }))
        });
        let key = |keys: &[&'static str], label: &'static str| {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(div().flex().gap(px(2.)).children(keys.iter().map(|key| {
                    div()
                        .min_w(px(18.))
                        .h(px(18.))
                        .px(px(5.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(theme::R_CHIP))
                        .bg(on.ink.opacity(0.14))
                        .text_color(on.ink)
                        .f(11., 11.)
                        .w5()
                        .child(*key)
                })))
                .child(label)
        };
        let (left, right) = (go(prev), go(next));
        let (more, less, reset) = (scale(Some(1.25)), scale(Some(0.8)), scale(None));
        let (plus, minus) = (scale(Some(1.25)), scale(Some(0.8)));
        // 下の画面がわずかに透ける濃さ（mock: ライト 0.90・ダーク 0.92）。
        let veil = Hsla {
            a: if p.dark { 0.92 } else { 0.9 },
            ..p.scrim
        };
        Some(
            div()
                .absolute()
                .inset_0()
                .id("photo-viewer")
                .debug_selector(|| "photo-viewer".into())
                .track_focus(focus)
                .occlude()
                .size_full()
                .flex()
                .flex_col()
                .bg(veil)
                .font(theme::ui_font())
                .f13()
                // ⌘+・⌘−・⌘0 は、開いている間は画像の拡大に使う（文字の大きさは変えない）。
                .on_action(move |_: &keys::Larger, _, cx| more(cx))
                .on_action(move |_: &keys::Smaller, _, cx| less(cx))
                .on_action(move |_: &keys::ResetSize, _, cx| reset(cx))
                .on_key_down(move |e, _, cx| {
                    let m = e.keystroke.modifiers;
                    if m.control || m.platform || m.alt {
                        return;
                    }
                    match e.keystroke.key.as_str() {
                        "left" => left(cx),
                        "right" => right(cx),
                        "+" | "=" => plus(cx),
                        "-" => minus(cx),
                        _ => return,
                    }
                    cx.stop_propagation()
                })
                .child(head)
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .items_center()
                        .gap(px(20.))
                        .px(px(20.))
                        .child(arrow("前へ", "chevLeft", prev))
                        .child(div().flex_1().min_w_0().h_full().child(body))
                        .child(arrow("次へ", "chevRight", next)),
                )
                .children(strip)
                .child(
                    div()
                        .h(px(32.))
                        .pb(px(12.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(16.))
                        .f11()
                        .text_color(on.ink2)
                        .child(key(&["←", "→"], "前後"))
                        .child(key(&[ui::MOD, "+"], "拡大"))
                        .child(key(&["esc"], "閉じる")),
                )
                .into_any_element(),
        )
    }
}
fn image_count_error(count: usize, room: Option<usize>, limit: usize) -> Option<String> {
    room.filter(|room| count > *room)
        .map(|_| format!("画像は {limit} 枚までです。"))
}
pub(super) enum ImageInput {
    Files(Vec<std::path::PathBuf>),
    Clipboard(ClipboardImageReader),
}
impl Desktop {
    pub(super) fn add_images(
        &mut self,
        page: &Page,
        source: ImageInput,
        w: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.overlay_open(w, cx) || !page.visible(self) {
            return;
        }
        let count = match &source {
            ImageInput::Files(paths) => paths.len(),
            ImageInput::Clipboard(_) => 1,
        };
        if let Ok(key) = page.editor()
            && let Some(reason) =
                image_count_error(count, self.image_room(key), self.image_limit(key))
        {
            self.notice = reason;
            cx.notify();
            return;
        }
        let ticket = match self.start_picker(page) {
            Ok(t) => t,
            Err(e) => {
                self.notice = format!("画像を追加できません: {e}");
                cx.notify();
                return;
            }
        };
        let page = page.clone();
        cx.spawn(async move |app, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let encoded = match source {
                        ImageInput::Files(paths) => ticket.encode(&paths),
                        ImageInput::Clipboard(read) => read(state::images::SOURCE as usize)
                            .map_err(|_| Error::BadRequest)
                            .and_then(|bytes| ticket.clipboard(&[bytes])),
                    };
                    encoded.map(|v| (ticket, v))
                })
                .await;
            let _ = app.update(cx, |app, cx| {
                if page.visible(app)
                    && let Err(e) = result.and_then(|(t, v)| app.finish_picker(t, v))
                {
                    app.notice = format!("画像を追加できません: {e}");
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn image_limit(&self, key: &EditorKey) -> usize {
        self.machines[&key.host]
            .rows
            .get("view", "promptImageLimit")
            .as_u64()
            .unwrap_or(1)
            .min(4) as usize
    }
    /// あと何枚添付できるか（ドロップの受け口に出す）。画像を受け取れない Pi は None。
    pub(super) fn image_room(&self, key: &EditorKey) -> Option<usize> {
        (self.machines[&key.host].rows.get("view", "promptImages") == true).then(|| {
            self.image_limit(key)
                .saturating_sub(self.state.attachments.images(key).len())
        })
    }
    /// 入力欄の「＋」。画像を選んで添付する。
    pub(super) fn attach_button(
        &self,
        key: &EditorKey,
        page: &Page,
        locked: bool,
        cx: &mut Context<Self>,
    ) -> Button {
        let room = self.image_room(key);
        let limit = self.image_limit(key);
        let pg = page.clone();
        Button::icon("pick-images", "plus")
            .debug_selector(|| "pick-images".into())
            .tooltip(match room {
                None => "この Pi の RC は画像添付に対応していません。PC で拡張を更新してください。"
                    .to_owned(),
                Some(0) => format!("画像は {} 枚まで添付できます", self.image_limit(key)),
                Some(_) => "画像を添付".into(),
            })
            .disabled(
                locked
                    || room.is_none_or(|n| n == 0)
                    || self.state.attachments.busy()
                    || self.sending,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let Ok(ticket) = this.start_picker(&pg) else {
                    return;
                };
                let paths = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: true,
                    prompt: Some("添付する画像を選択".into()),
                });
                let pg = pg.clone();
                cx.spawn(async move |this, cx| {
                    let mut limit_error = None;
                    let result = match paths.await {
                        Ok(Ok(Some(paths))) => {
                            limit_error = image_count_error(paths.len(), room, limit);
                            if limit_error.is_some() {
                                Err(Error::Blocked)
                            } else {
                                cx.background_executor()
                                    .spawn(
                                        async move { ticket.encode(&paths).map(|v| (ticket, v)) },
                                    )
                                    .await
                                    .map(Some)
                            }
                        }
                        Ok(Ok(None)) => Ok(None),
                        _ => Err(Error::Unsupported),
                    };
                    let _ = this.update(cx, |this, cx| {
                        if pg.visible(this)
                            && let Err(e) = result.and_then(|r| {
                                r.map_or(Ok(()), |(ticket, v)| this.finish_picker(ticket, v))
                            })
                        {
                            this.notice =
                                limit_error.unwrap_or_else(|| format!("画像を追加できません: {e}"))
                        }
                        cx.notify()
                    });
                })
                .detach();
                cx.notify();
            }))
    }
    /// 添付した画像の並び（mock の Rich: 入力欄の上の段）。タイルの右上の × で外す。
    pub(super) fn attachments(
        &self,
        key: &EditorKey,
        page: &Page,
        p: &Colors,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let shown = Arc::new(self.state.attachments.images(key).to_vec());
        if shown.is_empty() {
            return None;
        }
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_end()
            .gap(px(8.))
            .pt(px(10.))
            .px(px(12.));
        for i in 0..shown.len() {
            let imgs = shown.clone();
            let pg = page.clone();
            let asset = w.use_keyed_state(("draft-photo", i), cx, |_, _| {
                None::<(String, Arc<Image>, f32)>
            });
            if asset
                .read(cx)
                .as_ref()
                .is_none_or(|(s, _, _)| s != &imgs[i].data)
            {
                use base64::Engine;
                let im = base64::engine::general_purpose::STANDARD
                    .decode(&imgs[i].data)
                    .ok()
                    .and_then(|data| {
                        // Restored drafts can originate on another client. Reject unbounded dimensions before GPUI decodes them.
                        let reader = image::ImageReader::new(Cursor::new(&data))
                            .with_guessed_format()
                            .ok()?;
                        let format = match reader.format()? {
                            image::ImageFormat::Jpeg => ImageFormat::Jpeg,
                            image::ImageFormat::Png => ImageFormat::Png,
                            image::ImageFormat::WebP => ImageFormat::Webp,
                            _ => return None,
                        };
                        let (w, h) = reader.into_dimensions().ok()?;
                        if w.max(h) > 4096 || u64::from(w) * u64::from(h) > 4_000_000 {
                            return None;
                        }
                        Some((
                            Arc::new(Image::from_bytes(format, data)),
                            w as f32 / h.max(1) as f32,
                        ))
                    });
                asset.update(cx, |s, _| {
                    *s = im.map(|(im, aspect)| (imgs[i].data.clone(), im, aspect))
                });
            }
            let preview = asset.read(cx).clone();
            let aspect = preview
                .as_ref()
                .map_or(1.5, |(_, _, aspect)| aspect.clamp(0.75, 2.2));
            row = row.child(
                div()
                    .relative()
                    .flex_none()
                    .child(
                        div()
                            .h(px(TILE_ATTACHMENT))
                            .w(px((TILE_ATTACHMENT * aspect).round()))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(theme::R_ROW))
                            .bg(p.raised)
                            .border_1()
                            .border_color(p.line)
                            .overflow_hidden()
                            .child(match preview {
                                Some((_, im, _)) => img(im)
                                    .size_full()
                                    .object_fit(ObjectFit::Cover)
                                    .rounded(px(theme::R_ROW - 1.))
                                    .into_any_element(),
                                None => icon("image", 16., p.ink4).into_any_element(),
                            }),
                    )
                    .child(
                        Button::new(("remove-image", i))
                            .bare()
                            .debug_selector(move || format!("remove-image-{i}"))
                            .absolute()
                            .top(px(-6.))
                            .right(px(-6.))
                            .size(px(18.))
                            .justify_center()
                            .rounded(px(9.))
                            .bg(p.ink)
                            .tooltip(format!("画像 {} を外す", i + 1))
                            .child(icon("x", 10., p.panel))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if pg.visible(this) {
                                    if let Err(e) = this.state.attachments.remove(&pg, &imgs, i) {
                                        this.notice = format!("変更できません: {e}")
                                    }
                                    cx.notify()
                                }
                            })),
                    ),
            )
        }
        // 添付は JPEG に縮めてある。大きさは送る中身（base64 を戻した長さ）。
        let bytes: usize = shown.iter().map(|im| im.data.len() / 4 * 3).sum();
        Some(row.child(div().f11().text_color(p.ink3).child(format!(
            "{} / {} 枚 · {} KB",
            shown.len(),
            self.image_limit(key),
            bytes.div_ceil(1024)
        ))))
    }
}
#[cfg(test)]
mod tests {
    use super::decode;
    #[test]
    fn fitted_zoom_and_pan_stay_inside_the_image() {
        use super::*;
        let view = size(px(200.), px(120.));
        let native = size(px(400.), px(100.));
        assert_eq!(
            Zoom::default().geometry(view, native),
            (0.5, point(px(0.), px(35.)), size(px(200.), px(50.)))
        );
        let mut z = Zoom {
            scale: Some(1.),
            offset: point(px(45.), px(0.)),
            ..Zoom::default()
        };
        assert_eq!(z.geometry(view, native).1, point(px(-55.), px(10.)));
        z.offset = point(px(-500.), px(500.));
        assert_eq!(z.geometry(view, native).1, point(px(-200.), px(10.)));
        // ボタンと ⌘+・⌘− は、いま見えている倍率から変える（収まる大きさのときも）。
        let mut fitted = Zoom {
            shown: 0.5,
            ..Zoom::default()
        };
        fitted.step(1.25);
        assert_eq!(fitted.scale, Some(0.625));
    }
    #[test]
    fn invalid_image_fails_without_rendering() {
        assert!(decode(b"not an image", false).is_err())
    }
}

#[cfg(test)]
mod gallery_tests {
    use super::{Colors, Gallery, Media, Viewer};
    use gpui::{Context, Window, prelude::*};
    #[gpui::test]
    fn mixed_gallery_opens_http_only_after_next_and_explicit_link_click(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Photos(Media, gpui::FocusHandle);
        impl Render for Photos {
            fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let closed = std::rc::Rc::new(|_: &mut Window, _: &mut gpui::App| {});
                Viewer::photo(&self.0.viewer, &self.1, closed, &Colors::new(false), w, cx).unwrap()
            }
        }
        let url = "http://example.org/b.png";
        cx.update(gpui_component::init);
        let (_, w) = cx.add_window_view(|_, cx| {
            let page = crate::state::dummy_page();
            let images = pimate_markdown::parse(&format!("![a](a.png) ![b]({url})"), true).images;
            let g = Gallery::markdown(&page, "answer", images.into());
            let viewer = cx.new(|_| Viewer {
                photo: Some((g, 0)),
                table: None,
            });
            cx.observe(&viewer, |_, _, cx| cx.notify()).detach();
            Photos(
                Media {
                    page,
                    files: true,
                    viewer,
                },
                cx.focus_handle(),
            )
        });
        assert!(w.debug_bounds("gallery-http").is_none());
        let next = w.debug_bounds("次へ").unwrap().center();
        w.simulate_click(next, Default::default());
        w.run_until_parked();
        let link = w.debug_bounds("gallery-http").unwrap().center();
        w.simulate_click(link, Default::default());
        w.run_until_parked();
        assert_eq!(cx.opened_url().as_deref(), Some(url));
    }
}
