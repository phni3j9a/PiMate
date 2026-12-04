//! Render the shared AST; never interpret message content as HTML.
//! 文とブロックの見た目は `screen/chat_text.rs`（トークンと共通部品を使う側）にある。
use crate::markdown_chunks::{GROUP, Measurement};
use crate::screen::chat_media::{Gallery, Media, Viewer};
use crate::screen::chat_text::block;
pub(crate) use crate::screen::chat_text::table;
use gpui::{AnyElement, App, Context, Entity, Task, Window, div, prelude::*, px};
use pimate_markdown::{Block, Content, Inline};
use std::rc::Rc;

use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
    time::Duration,
};

pub(crate) fn linked(spans: &[Inline]) -> bool {
    spans.iter().any(|s| match s {
        Inline::Text { style, .. } => style.href.is_some(),
        Inline::Image(_) => true,
    })
}
fn has_link(block: &Block) -> bool {
    match &block.content {
        Content::Paragraph(spans) | Content::Heading { spans, .. } => linked(spans),
        Content::List { items, .. }
        | Content::Item {
            children: items, ..
        }
        | Content::Quote(items) => items.iter().any(has_link),
        Content::Table(t) => std::iter::once(&t.header)
            .chain(&t.rows)
            .flatten()
            .any(|cell| linked(cell)),
        _ => false,
    }
}
struct Group {
    blocks: Rc<[Block]>,
    measure: Measurement,
    linked: bool,
}
#[derive(Default)]
struct Cached {
    latest: Arc<str>,
    published: Arc<str>,
    groups: Vec<Group>,
    images: Arc<[pimate_markdown::Image]>,
    files: bool,
    pending: Option<Task<()>>,
}
impl Cached {
    fn publish(&mut self, source: Arc<str>, doc: pimate_markdown::Document) {
        self.published = source;
        self.images = doc.images.into();
        let mut blocks = doc.blocks.into_iter().map(|b| (has_link(&b), b)).peekable();
        let mut i = 0;
        while let Some((linked, first)) = blocks.next() {
            // Linked paragraphs keep their tab stops even outside the viewport. Don't mount
            // unrelated paragraphs with them just because they happen to share a chunk.
            let mut next = vec![first];
            while !linked && next.len() < GROUP && blocks.peek().is_some_and(|(link, _)| !link) {
                next.push(blocks.next().unwrap().1);
            }
            let group = |blocks: Vec<Block>| Group {
                blocks: blocks.into(),
                measure: Measurement::default(),
                linked,
            };
            if let Some(slot) = self.groups.get_mut(i) {
                if *slot.blocks != next {
                    *slot = group(next);
                }
            } else {
                self.groups.push(group(next));
            }
            i += 1;
        }
        self.groups.truncate(i);
    }
}
fn sample(cache: &mut Cached, cx: &mut Context<Cached>, streaming: bool) {
    if cache.pending.is_some() || cache.latest == cache.published {
        return;
    }
    let files = cache.files;
    cache.pending = Some(cx.spawn(async move |this, cx| {
        if streaming {
            cx.background_executor()
                .timer(Duration::from_millis(125))
                .await;
        }
        let Ok(source) = this.read_with(cx, |c, _| c.latest.clone()) else {
            return;
        };
        let (source, doc) = cx
            .background_executor()
            .spawn(async move {
                let doc = pimate_markdown::parse(&source, files);
                (source, doc)
            })
            .await;
        let _ = this.update(cx, |c, cx| {
            c.publish(source, doc);
            c.pending = None;
            cx.notify();
        });
    }));
}
/// Keep recently visited messages measured when the virtual list unmounts a row.
/// The cache belongs to one editor; old sessions and their text are not retained.
#[derive(Default)]
pub struct Messages {
    mounted: HashMap<String, (bool, gpui::Entity<Cached>)>,
    offscreen: VecDeque<(String, gpui::Entity<Cached>)>,
}
pub(crate) enum DocumentControls<'a> {
    Chat(Option<(&'a Media, &'a str)>),
    TablesOnly(&'a Entity<Viewer>),
}
impl Messages {
    /// Layout decides which rows are visible. Only the unmounted pool is bounded.
    pub fn begin_frame(&mut self) {
        self.mounted.retain(|id, (seen, doc)| {
            if std::mem::take(seen) {
                return true;
            }
            self.offscreen.push_front((id.clone(), doc.clone()));
            false
        });
        self.offscreen.truncate(64);
    }
    fn take_offscreen(&mut self, id: &str) -> Option<gpui::Entity<Cached>> {
        let i = self.offscreen.iter().position(|(k, _)| k == id)?;
        self.offscreen.remove(i).map(|(_, doc)| doc)
    }
    pub fn finish_stream(&mut self, entry: Option<&str>) {
        let doc = self
            .mounted
            .remove("stream")
            .map(|(_, doc)| doc)
            .or_else(|| self.take_offscreen("stream"));
        if let (Some(doc), Some(id)) = (doc, entry) {
            self.mounted.insert(format!("entry:{id}"), (true, doc));
        }
    }
    pub fn view(
        &mut self,
        id: String,
        text: &str,
        streaming: bool,
        media: Option<(&Media, &str)>,
        w: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        self.render(id, text, streaming, DocumentControls::Chat(media), w, cx)
    }
    pub(crate) fn render(
        &mut self,
        id: String,
        text: &str,
        streaming: bool,
        controls: DocumentControls<'_>,
        w: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (viewer, media) = match controls {
            DocumentControls::Chat(media) => (media.map(|(m, _)| &m.viewer), media),
            DocumentControls::TablesOnly(viewer) => (Some(viewer), None),
        };
        let cache = if let Some((seen, doc)) = self.mounted.get_mut(&id) {
            *seen = true;
            doc.clone()
        } else {
            let doc = self.take_offscreen(&id).unwrap_or_else(|| {
                let doc = cx.new(|_| Cached::default());
                let view = w.current_view();
                cx.observe(&doc, move |_, cx| cx.notify(view)).detach();
                doc
            });
            self.mounted.insert(id, (true, doc.clone()));
            doc
        };
        // ブロックの間は 10px（mock の本文: 段落・表・コードの間）。
        let col = div().flex().flex_col().gap(px(10.)).min_w_0();
        let namespace = cache.entity_id().as_u64().to_string();
        cache.update(cx, |c, cx| {
            let files = media.is_some_and(|(m, _)| m.files);
            if files != c.files {
                c.files = files;
                c.published = Arc::default();
                c.pending = None;
            }
            if c.latest.as_ref() != text {
                c.latest = text.into();
            }
            if !streaming && c.published.is_empty() && !text.is_empty() {
                // The history list needs the real tail height on its very first layout.
                c.pending = None;
                c.publish(c.latest.clone(), pimate_markdown::parse(text, files));
            } else {
                sample(c, cx, streaming);
            }
            let gallery =
                media.map(|(m, id)| (m, Gallery::markdown(&m.page, id, c.images.clone())));
            col.children(c.groups.iter().map(|group| {
                let blocks = group.blocks.clone();
                let viewer = viewer.cloned();
                let media = gallery.as_ref().map(|(m, g)| ((*m).clone(), g.clone()));
                let namespace = namespace.clone();
                let render = move |w: &mut Window, cx: &mut App| {
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .children(blocks.iter().map(|b| {
                            block(
                                &namespace,
                                b,
                                viewer.as_ref(),
                                media.as_ref().map(|(m, g)| (m, g)),
                                w,
                                cx,
                            )
                        }))
                        .into_any_element()
                };
                group
                    .measure
                    .render(c.groups.len() > 1 && !group.linked, render)
            }))
            .into_any_element()
        })
    }
}

#[cfg(test)]
#[gpui::test]
fn publishes_while_fifty_ms_deltas_are_still_arriving(cx: &mut gpui::TestAppContext) {
    let cache = cx.new(|_| Cached::default());
    for n in 0..6 {
        cache.update(cx, |c, cx| {
            c.latest = format!("stable\n\ndelta {n}").into();
            sample(c, cx, true)
        });
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(50));
    }
    cx.run_until_parked();
    cache.read_with(cx, |c, _| {
        assert_eq!(c.groups[0].blocks[0].id, 0);
        assert!(c.groups[0].blocks[1].plain_text().starts_with("delta"));
        assert_ne!(c.published.as_ref(), "stable\n\ndelta 0");
    });
}

#[cfg(test)]
#[gpui::test]
fn tall_viewport_keeps_every_mounted_document(cx: &mut gpui::TestAppContext) {
    use gpui::{Entity, ListAlignment, ListOffset, ListState, list, size};
    struct History {
        docs: Entity<Messages>,
        scroll: ListState,
    }
    impl Render for History {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.docs.update(cx, |docs, _| docs.begin_frame());
            let docs = self.docs.clone();
            list(self.scroll.clone(), move |i, w, cx| {
                div()
                    .h(px(24.))
                    .child(docs.update(cx, |docs, cx| {
                        docs.view(i.to_string(), "short", false, None, w, cx)
                    }))
                    .into_any_element()
            })
            .size_full()
        }
    }
    cx.update(gpui_component::init);
    let (history, w) = cx.add_window_view(|_, cx| History {
        docs: cx.new(|_| Messages::default()),
        scroll: ListState::new(500, ListAlignment::Top, px(0.)),
    });
    w.simulate_resize(size(px(600.), px(2400.)));
    w.run_until_parked();
    let (docs, scroll) = history.read_with(w, |h, _| (h.docs.clone(), h.scroll.clone()));
    let mounted = |w: &gpui::VisualTestContext| {
        docs.read_with(w, |d, cx| {
            d.mounted
                .iter()
                .filter(|(_, (seen, _))| *seen)
                .map(|(id, (_, doc))| {
                    assert_eq!(doc.read(cx).published.as_ref(), "short");
                    (id.clone(), doc.entity_id())
                })
                .collect::<HashMap<_, _>>()
        })
    };
    let initial = mounted(w);
    assert!(initial.len() > 64, "only {} rows mounted", initial.len());
    history.update(w, |_, cx| cx.notify());
    w.run_until_parked();
    assert_eq!(initial, mounted(w));
    scroll.scroll_to(ListOffset {
        item_ix: 250,
        offset_in_item: px(0.),
    });
    history.update(w, |_, cx| cx.notify());
    w.run_until_parked();
    history.update(w, |_, cx| cx.notify());
    w.run_until_parked();
    let later = mounted(w);
    assert!(later.len() > 64 && initial.keys().all(|id| !later.contains_key(id)));
    docs.read_with(w, |d, _| assert_eq!(d.offscreen.len(), 64));
}

#[cfg(test)]
#[gpui::test]
fn offscreen_links_remain_in_tab_order_between_measured_chunks(cx: &mut gpui::TestAppContext) {
    struct Reader(Messages, String);
    impl Render for Reader {
        fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.0.begin_frame();
            div()
                .id("scroll")
                .size_full()
                .overflow_y_scroll()
                .child(self.0.view("doc".into(), &self.1, false, None, w, cx))
        }
    }
    cx.update(gpui_component::init);
    let (reader, w) = cx.add_window_view(|_, _| {
        Reader(
            Messages::default(),
            format!(
                "[first](https://example.org/)\n\n{}[last](https://example.org/)",
                "paragraph\n\n".repeat(100)
            ),
        )
    });
    w.simulate_resize(gpui::size(px(500.), px(200.)));
    reader.update(w, |_, cx| cx.notify());
    w.run_until_parked();
    for expected in ["first", "last"] {
        w.update(|w, _| w.focus_next());
        w.simulate_keystrokes(if cfg!(target_os = "macos") {
            "right cmd-c"
        } else {
            "right ctrl-c"
        });
        assert_eq!(
            w.update(|_, cx| cx.read_from_clipboard())
                .and_then(|c| c.text())
                .as_deref(),
            Some(expected)
        );
    }
}
