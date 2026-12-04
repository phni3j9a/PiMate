use super::*;
use gpui_component::menu::{PopupMenu, PopupMenuItem};

pub(crate) struct OpenMenu {
    position: Point<Pixels>,
    menu: Entity<PopupMenu>,
    _dismiss: Subscription,
}
pub(super) fn menu_item(
    label: impl Into<SharedString>,
    lead: &'static str,
    cmd: &'static str,
) -> gpui_component::menu::PopupMenuItem {
    let label = label.into();
    PopupMenuItem::element(move |_, cx| {
        let p = Colors::of(cx);
        div()
            .w_full()
            .h(px(28.))
            .flex()
            .items_center()
            .gap(px(8.))
            .when(lead == "power", |d| d.text_color(p.fail_ink))
            .f13()
            .child(icon(
                lead,
                15.,
                if lead == "power" { p.fail_ink } else { p.ink3 },
            ))
            .child(div().min_w_0().flex_1().truncate().child(label.clone()))
            .child(div().flex_none().mono().f11().text_color(p.ink3).child(cmd))
    })
}
pub(crate) fn copy(label: &'static str, text: String) -> PopupMenuItem {
    menu_item(
        label,
        match label {
            "フォルダのパスをコピー" => "folder",
            "pimate attach をコピー" => "terminal",
            _ => "copy",
        },
        "",
    )
    .on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(text.clone())))
}
// One popup per window: a code block nested inside a message must not open two menus.
pub(crate) fn on_right_click(row: Div, build: impl Fn(PopupMenu) -> PopupMenu + 'static) -> Div {
    let show = std::rc::Rc::new(
        move |position: Point<Pixels>, w: &mut Window, cx: &mut App| {
            let Some(root) = w.root::<Root>().flatten() else {
                return;
            };
            let Ok(app) = root.read(cx).view().clone().downcast::<Desktop>() else {
                return;
            };
            cx.stop_propagation();
            let previous = w.focused(cx);
            let menu = PopupMenu::build(w, cx, |m, w, _| {
                build(
                    m.min_w(px(248.))
                        .max_h(w.viewport_size().height - px(16.))
                        .scrollable(true)
                        .when_some(previous, |m, focus| m.action_context(focus)),
                )
            });
            app.update(cx, |app, cx| app.show_context(menu, position, w, cx));
        },
    );
    let keys = show.clone();
    let anchor = std::rc::Rc::new(std::cell::Cell::new(Point::<Pixels>::default()));
    let read = anchor.clone();
    row.key_context("ContextTarget")
        .on_children_prepainted(move |bounds, _, _| {
            if let Some(b) = bounds.first() {
                anchor.set(b.bottom_left());
            }
        })
        .on_action(move |_: &super::keys::OpenContext, w, cx| keys(read.get(), w, cx))
        .on_mouse_down(MouseButton::Right, move |e, w, cx| show(e.position, w, cx))
}
impl Desktop {
    pub(super) fn show_context(
        &mut self,
        menu: Entity<PopupMenu>,
        position: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let app = cx.weak_entity();
        let dismiss = w.subscribe(&menu, cx, move |menu, _: &DismissEvent, w, cx| {
            let _ = app.update(cx, |app, cx| {
                if app.context_menu.as_ref().is_some_and(|v| v.menu == menu) {
                    app.context_menu = None;
                    app.restore_input(w, cx);
                    cx.notify();
                }
            });
        });
        menu.focus_handle(cx).focus(w);
        self.push_overlay(crate::screen::keys::Overlay::Menu);
        self.context_menu = Some(OpenMenu {
            position,
            menu,
            _dismiss: dismiss,
        });
        cx.notify();
    }
}
// InputState's built-in mouse menu leaves focus in the editor. Use the same focused
// popup as the rest of the window, before the input's right-click listener runs.
pub(super) fn editor(row: Div, input: Entity<InputState>, disabled: bool) -> Div {
    row.capture_any_mouse_down(move |e, w, cx| {
        if e.button != MouseButton::Right {
            return;
        }
        let Some(app) = w
            .root::<Root>()
            .flatten()
            .and_then(|root| root.read(cx).view().clone().downcast::<Desktop>().ok())
        else {
            return;
        };
        cx.stop_propagation();
        w.prevent_default();
        let selected = input.update(cx, |s, cx| {
            s.selected_text_range(false, w, cx)
                .is_some_and(|r| !r.range.is_empty())
        });
        let focus = input.focus_handle(cx);
        let owner = app.downgrade();
        let menu = PopupMenu::build(w, cx, |m, _, _| {
            use gpui_component::input::*;
            m.min_w(px(200.))
                .action_context(focus.clone())
                .menu_with_enable("切り取り", Box::new(Cut), selected && !disabled)
                .menu_with_enable("コピー", Box::new(Copy), selected)
                .item(
                    menu_item("貼り付け", "copy", "")
                        .disabled(disabled)
                        .on_click(move |_, w, cx| {
                            let _ = owner.update(cx, |d, cx| {
                                if d.front(w, cx) != Some(keys::Overlay::Menu) {
                                    return;
                                }
                                d.context_menu = None;
                                focus.focus(w);
                                w.dispatch_action(Box::new(Paste), cx);
                                cx.notify();
                            });
                        }),
                )
                .separator()
                .menu("すべてを選択", Box::new(SelectAll))
        });
        app.update(cx, |app, cx| app.show_context(menu, e.position, w, cx));
    })
}
pub(super) fn field(input: &Entity<InputState>, disabled: bool) -> Div {
    // 枠の色・角丸は theme::sync_component_theme。1 行だけの欄を新しく作るなら ui::Field を使う。
    editor(div(), input.clone(), disabled)
        .child(Input::new(input).disabled(disabled).text_size(px(13.)))
}
impl OpenMenu {
    pub(super) fn layer(&self) -> AnyElement {
        deferred(
            anchored()
                .position(self.position)
                .snap_to_window_with_margin(px(8.))
                .child(self.menu.clone()),
        )
        .with_priority(1)
        .into_any_element()
    }
}
