//! A measured chunk uses the transcript's clip, not a second vertical scroll container.
use gpui::{
    AnyElement, App, AvailableSpace, FocusHandle, IntoElement, Pixels, Size, Window, canvas, div,
    prelude::*, size,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

pub(crate) const GROUP: usize = 16;
#[derive(Default, Clone)]
pub(crate) struct Measurement(Rc<Metrics>);
#[derive(Default)]
struct Metrics {
    size: Cell<Option<Size<Pixels>>>,
    font: Cell<Pixels>,
    clip_width: Cell<Pixels>,
    focused: RefCell<Option<FocusHandle>>,
}

// Build the actual elements in the same element-ID namespace on both paths. Selection
// and keyboard focus belong to those elements, not to a disposable layout pass.
#[derive(IntoElement)]
struct Chunk<F: FnOnce(&mut Window, &mut App) -> AnyElement + 'static>(
    Measurement,
    F,
    bool,
    Rc<[FocusHandle]>,
);
impl<F: FnOnce(&mut Window, &mut App) -> AnyElement + 'static> RenderOnce for Chunk<F> {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self(Measurement(measure), render, cull, stops) = self;
        let font = w.text_style().font_size.to_pixels(w.rem_size());
        let prev = measure
            .size
            .get()
            .filter(|_| measure.font.replace(font) == font);
        let Some(previous) = prev.filter(|_| cull) else {
            measure.font.set(font);
            return div()
                .w_full()
                .child(render(w, cx))
                .on_children_prepainted(move |bounds, w, _| {
                    measure.clip_width.set(w.content_mask().bounds.size.width);
                    measure.size.set(bounds.first().map(|b| b.size));
                })
                .into_any_element();
        };
        let retained = stops.clone();
        canvas(
            move |bounds, w, cx| {
                let clip = w.content_mask().bounds;
                let width_changed = measure.clip_width.get() != clip.size.width;
                if width_changed {
                    // Re-measure intrinsically next frame, not at the old bubble width.
                    measure.size.set(None);
                    w.defer(cx, |w, _| w.refresh());
                }
                if (width_changed || previous.width == bounds.size.width)
                    && !bounds.intersects(&clip)
                    && !retained.iter().any(|f| f.is_focused(w))
                    && !measure
                        .focused
                        .borrow()
                        .as_ref()
                        .is_some_and(|f| f.is_focused(w))
                {
                    return None;
                }
                let mut child = render(w, cx);
                let actual = child.layout_as_root(
                    size(bounds.size.width.into(), AvailableSpace::MinContent),
                    w,
                    cx,
                );
                if !width_changed && actual != previous {
                    measure.size.set(Some(actual));
                    w.defer(cx, |w, _| w.refresh());
                }
                *measure.focused.borrow_mut() = child.prepaint_at(bounds.origin, w, cx);
                Some(child)
            },
            move |_, child, w, cx| {
                if let Some(mut child) = child {
                    child.paint(w, cx)
                } else {
                    for f in stops.iter() {
                        w.register_tab_stop(f);
                    }
                }
            },
        )
        // Supply an intrinsic width for shrink-to-fit bubbles; stretch/clamp to the
        // current parent width once it is definite. An empty 100%-wide canvas can collapse.
        .w(previous.width)
        .min_w_full()
        .max_w_full()
        .h(previous.height)
        .into_any_element()
    }
}
impl Measurement {
    pub(crate) fn render(
        &self,
        cull: bool,
        render: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> AnyElement {
        self.with_stops(cull, Rc::default(), render)
    }
    pub(crate) fn with_stops(
        &self,
        cull: bool,
        stops: Rc<[FocusHandle]>,
        render: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> AnyElement {
        Chunk(self.clone(), render, cull, stops).into_any_element()
    }
}

#[cfg(test)]
#[gpui::test]
fn steady_frames_only_build_visible_chunks(cx: &mut gpui::TestAppContext) {
    use gpui::{Context, ScrollHandle, point, px};
    struct Document {
        chunks: Vec<Measurement>,
        built: Rc<RefCell<Vec<usize>>>,
        scroll: ScrollHandle,
    }
    impl Render for Document {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .id("viewport")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .children(self.chunks.iter().enumerate().map(|(i, chunk)| {
                    let built = self.built.clone();
                    chunk.render(true, move |_, _| {
                        built.borrow_mut().push(i);
                        div().h(px(80.)).w_full().into_any_element()
                    })
                }))
        }
    }
    let (doc, w) = cx.add_window_view(|_, _| Document {
        chunks: vec![(); 100]
            .into_iter()
            .map(|_| Measurement::default())
            .collect(),
        built: Default::default(),
        scroll: ScrollHandle::new(),
    });
    w.simulate_resize(size(px(500.), px(400.)));
    w.run_until_parked();
    doc.update(w, |doc, cx| {
        doc.scroll.set_offset(point(px(0.), px(-7600.)));
        doc.built.borrow_mut().clear();
        cx.notify();
    });
    w.run_until_parked();
    doc.read_with(w, |doc, _| {
        assert!(doc.scroll.offset().y <= px(-7500.));
        assert!(
            (5..=7).contains(&doc.built.borrow().len()),
            "built {}",
            doc.built.borrow().len()
        );
    });
    doc.read_with(w, |doc, _| doc.built.borrow_mut().clear());
    w.simulate_resize(size(px(320.), px(400.)));
    w.run_until_parked();
    doc.read_with(w, |doc, _| {
        assert_eq!(
            doc.built.borrow().iter().filter(|&&i| i == 0).count(),
            1,
            "the offscreen first chunk should only be built at the new intrinsic measurement"
        );
        assert_eq!(doc.chunks[0].0.size.get().unwrap().width, px(320.));
    });
}
