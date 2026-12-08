//! Element tags: a name for an element that the screenshot harness (and tests)
//! can resolve to the element's bounds in a real window.
//!
//! GPUI's `debug_selector` records bounds only where a test context can read
//! them; a real window has no public way to. [`Tag::tag`] records the same
//! bounds into a registry the harness reads. It is a pass-through (no wrapper
//! element, no recording) unless the crate is built for tests or with the
//! `shoot` feature, so the release exe is unaffected. Views that a scenario
//! drives or clips to call `.tag("name")` on the element, next to any
//! `debug_selector`.
//!
//! Rules for a tagged element:
//!
//! - `.tag("name")` is the **last** call in the builder chain (outermost), so
//!   the recorded bounds are the element's final bounds, not an inner box.
//! - A tag resolves only if its element was laid out in the **latest frame**.
//!   A frame starts when [`begin_frame`] runs, which the `Shell` does once per
//!   window draw before any of its children are laid out. An element that left
//!   the tree no longer resolves (`bounds` is `None`), so the harness reports
//!   "not found" instead of using stale coordinates. A view GPUI replays from
//!   its cache without redrawing records nothing for that frame; tagged
//!   elements must not sit inside a `cached` view. [`reset`] forgets
//!   everything (the harness calls it once per scenario).
//!   Consequences: a tag on the Shell's root, or on any ancestor of its tracker
//!   canvas, never resolves (it is laid out before the frame starts); the
//!   Shell must not be wrapped in a `cached` view; the counter is per thread,
//!   so a second window's draw invalidates the first window's tags; an element
//!   that is prepainted but not painted (list measurement, for example) can
//!   still resolve.
//! - [`frame`] is the counter [`begin_frame`] advances. It is monotonic
//!   ([`reset`] does not rewind it). The harness's tag waits force a redraw and
//!   accept only a frame begun after the wait (`frame` greater than at the
//!   call), so a step after a synchronous state change sees that state; a
//!   state reached on a worker still needs a wait on a tag only it draws.
//! - A widget that has a tooltip records it with [`tag_with_tooltip`];
//!   `tooltip(name)` reads it under the same latest-frame rule.
//! - [`record_control`] wraps a button's element and [`controls`] lists every
//!   one drawn in the latest draw, tagged or not, with its tooltip. The record
//!   is made at prepaint (like a tag), not while the button is built: views are
//!   rendered during layout, before the Shell's tracker runs [`begin_frame`] in
//!   prepaint, so a record made then would carry the previous frame's stamp.
//!   A draw is one effect cycle in which a control is prepainted: the first
//!   control of a draw clears the record, and a callback deferred on the app (so
//!   it runs even if the window closed in that cycle) re-arms that at the end
//!   of the cycle, so the record holds one draw at most and needs no
//!   `begin_frame` (tool view tests draw without the Shell). [`begin_frame`]
//!   also clears it. Limit: without `begin_frame`, a draw that prepaints no
//!   control leaves the previous draw's list in place; a test that asserts "no
//!   controls" calls `begin_frame()` before that draw. Two windows drawn in one
//!   effect cycle on a thread count as one draw.
//! - A widget whose element cannot write its accessible name (a `RenderOnce`
//!   component) passes it with [`tag_named`] / [`record_named_control`].
//! - The text a tagged element draws is recorded with [`tag_with_text`] /
//!   [`tagged_text`]; `text(name)` reads it under the same latest-frame rule.
//! - `debug_selector` is for `VisualTestContext` tests only; the harness cannot
//!   read it in a real window. Tag what a scenario drives.

use gpui::{IntoElement, SharedString};

#[cfg(any(test, feature = "test-support"))]
mod imp {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;

    use gpui::{
        A11ySubtreeBuilder, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
        IntoElement, LayoutId, Pixels, SharedString, Window,
    };

    thread_local! {
        /// Name -> (frame it was recorded in, bounds).
        static BOUNDS: RefCell<HashMap<SharedString, (u64, Bounds<Pixels>)>> = RefCell::default();
        /// Name -> (frame, accessible label) of tagged elements that have one.
        static LABELS: RefCell<HashMap<SharedString, (u64, String)>> = RefCell::default();
        /// Name -> (frame, tooltip text) of tagged elements that record one.
        static TOOLTIPS: RefCell<HashMap<SharedString, (u64, SharedString)>> = RefCell::default();
        /// Name -> (frame, drawn text) of tagged elements that record one.
        static TEXTS: RefCell<HashMap<SharedString, (u64, SharedString)>> = RefCell::default();
        /// (frame, control) in prepaint order.
        static CONTROLS: RefCell<Vec<(u64, super::Control)>> = const { RefCell::new(Vec::new()) };
        static FRAME: Cell<u64> = const { Cell::new(0) };
        /// A control was already prepainted in the current draw.
        static DRAW_OPEN: Cell<bool> = const { Cell::new(false) };
    }

    #[cfg(test)]
    pub fn stored_controls_len() -> usize {
        CONTROLS.with(|c| c.borrow().len())
    }

    pub fn reset() {
        BOUNDS.with(|b| b.borrow_mut().clear());
        LABELS.with(|b| b.borrow_mut().clear());
        TOOLTIPS.with(|b| b.borrow_mut().clear());
        TEXTS.with(|b| b.borrow_mut().clear());
        CONTROLS.with(|c| c.borrow_mut().clear());
    }

    pub fn controls() -> Vec<super::Control> {
        let frame = FRAME.with(Cell::get);
        CONTROLS.with(|c| {
            c.borrow()
                .iter()
                .filter(|(stamp, _)| *stamp == frame)
                .map(|(_, control)| control.clone())
                .collect()
        })
    }

    /// The element `record_control` returns: draws as the inner element and
    /// records a control at prepaint.
    pub struct Recorded<E> {
        control: super::Control,
        inner: E,
    }

    impl<E> Recorded<E> {
        pub(super) fn new(control: super::Control, inner: E) -> Self {
            Self { control, inner }
        }
    }

    impl<E: Element> IntoElement for Recorded<E> {
        type Element = Self;

        fn into_element(self) -> Self {
            self
        }
    }

    impl<E: Element> Element for Recorded<E> {
        type RequestLayoutState = E::RequestLayoutState;
        type PrepaintState = E::PrepaintState;

        fn id(&self) -> Option<ElementId> {
            self.inner.id()
        }

        fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
            self.inner.source_location()
        }

        fn request_layout(
            &mut self,
            id: Option<&GlobalElementId>,
            inspector_id: Option<&InspectorElementId>,
            window: &mut Window,
            cx: &mut App,
        ) -> (LayoutId, Self::RequestLayoutState) {
            self.inner.request_layout(id, inspector_id, window, cx)
        }

        fn prepaint(
            &mut self,
            id: Option<&GlobalElementId>,
            inspector_id: Option<&InspectorElementId>,
            bounds: Bounds<Pixels>,
            request_layout: &mut Self::RequestLayoutState,
            window: &mut Window,
            cx: &mut App,
        ) -> Self::PrepaintState {
            let frame = FRAME.with(Cell::get);
            if !DRAW_OPEN.with(|f| f.replace(true)) {
                CONTROLS.with(|c| c.borrow_mut().clear());
                cx.defer(|_| DRAW_OPEN.with(|f| f.set(false)));
            }
            CONTROLS.with(|c| c.borrow_mut().push((frame, self.control.clone())));
            self.inner
                .prepaint(id, inspector_id, bounds, request_layout, window, cx)
        }

        fn paint(
            &mut self,
            id: Option<&GlobalElementId>,
            inspector_id: Option<&InspectorElementId>,
            bounds: Bounds<Pixels>,
            request_layout: &mut Self::RequestLayoutState,
            prepaint: &mut Self::PrepaintState,
            window: &mut Window,
            cx: &mut App,
        ) {
            self.inner.paint(
                id,
                inspector_id,
                bounds,
                request_layout,
                prepaint,
                window,
                cx,
            );
        }

        fn a11y_role(&self) -> Option<gpui::accesskit::Role> {
            self.inner.a11y_role()
        }

        fn write_a11y_info(&self, node: &mut gpui::accesskit::Node) {
            self.inner.write_a11y_info(node);
        }

        fn a11y_synthetic_children(
            &mut self,
            prepaint: &mut Self::PrepaintState,
            builder: &mut A11ySubtreeBuilder,
        ) {
            self.inner.a11y_synthetic_children(prepaint, builder);
        }
    }

    pub fn begin_frame() {
        FRAME.with(|f| f.set(f.get() + 1));
        CONTROLS.with(|c| c.borrow_mut().clear());
    }

    pub fn frame() -> u64 {
        FRAME.with(Cell::get)
    }

    pub fn bounds(name: &str) -> Option<Bounds<Pixels>> {
        let frame = FRAME.with(Cell::get);
        BOUNDS.with(|b| {
            b.borrow()
                .get(name)
                .filter(|(stamp, _)| *stamp == frame)
                .map(|(_, bounds)| *bounds)
        })
    }

    pub fn a11y_label(name: &str) -> Option<String> {
        let frame = FRAME.with(Cell::get);
        LABELS.with(|l| {
            l.borrow()
                .get(name)
                .filter(|(stamp, _)| *stamp == frame)
                .map(|(_, label)| label.clone())
        })
    }

    pub fn tooltip(name: &str) -> Option<String> {
        let frame = FRAME.with(Cell::get);
        TOOLTIPS.with(|t| {
            t.borrow()
                .get(name)
                .filter(|(stamp, _)| *stamp == frame)
                .map(|(_, text)| text.to_string())
        })
    }

    pub fn text(name: &str) -> Option<String> {
        let frame = FRAME.with(Cell::get);
        TEXTS.with(|t| {
            t.borrow()
                .get(name)
                .filter(|(stamp, _)| *stamp == frame)
                .map(|(_, text)| text.to_string())
        })
    }

    /// The element `tag` returns: draws as the inner element and records its
    /// bounds.
    pub struct Tagged<E> {
        name: SharedString,
        inner: E,
        tooltip: Option<SharedString>,
        accessible_name: Option<SharedString>,
        text: Option<SharedString>,
    }

    impl<E> Tagged<E> {
        pub(super) fn new(
            name: SharedString,
            inner: E,
            tooltip: Option<SharedString>,
            accessible_name: Option<SharedString>,
            text: Option<SharedString>,
        ) -> Self {
            Self {
                name,
                inner,
                tooltip,
                accessible_name,
                text,
            }
        }
    }

    impl<E: Element> IntoElement for Tagged<E> {
        type Element = Self;

        fn into_element(self) -> Self {
            self
        }
    }

    impl<E: Element> Element for Tagged<E> {
        type RequestLayoutState = E::RequestLayoutState;
        type PrepaintState = E::PrepaintState;

        fn id(&self) -> Option<ElementId> {
            self.inner.id()
        }

        fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
            self.inner.source_location()
        }

        fn request_layout(
            &mut self,
            id: Option<&GlobalElementId>,
            inspector_id: Option<&InspectorElementId>,
            window: &mut Window,
            cx: &mut App,
        ) -> (LayoutId, Self::RequestLayoutState) {
            self.inner.request_layout(id, inspector_id, window, cx)
        }

        fn prepaint(
            &mut self,
            id: Option<&GlobalElementId>,
            inspector_id: Option<&InspectorElementId>,
            bounds: Bounds<Pixels>,
            request_layout: &mut Self::RequestLayoutState,
            window: &mut Window,
            cx: &mut App,
        ) -> Self::PrepaintState {
            let frame = FRAME.with(Cell::get);
            BOUNDS.with(|b| b.borrow_mut().insert(self.name.clone(), (frame, bounds)));
            if let Some(text) = &self.tooltip {
                TOOLTIPS.with(|t| {
                    t.borrow_mut()
                        .insert(self.name.clone(), (frame, text.clone()));
                });
            }
            if let Some(text) = &self.text {
                TEXTS.with(|t| {
                    t.borrow_mut()
                        .insert(self.name.clone(), (frame, text.clone()));
                });
            }
            // The live accessibility tree is empty in tests: ask the element.
            if let Some(given) = &self.accessible_name {
                LABELS.with(|l| {
                    l.borrow_mut()
                        .insert(self.name.clone(), (frame, given.to_string()));
                });
            } else {
                let mut node = gpui::accesskit::Node::new(
                    self.inner
                        .a11y_role()
                        .unwrap_or(gpui::accesskit::Role::GenericContainer),
                );
                self.inner.write_a11y_info(&mut node);
                if let Some(label) = node.label() {
                    LABELS.with(|l| {
                        l.borrow_mut()
                            .insert(self.name.clone(), (frame, label.to_owned()));
                    });
                }
            }
            self.inner
                .prepaint(id, inspector_id, bounds, request_layout, window, cx)
        }

        fn paint(
            &mut self,
            id: Option<&GlobalElementId>,
            inspector_id: Option<&InspectorElementId>,
            bounds: Bounds<Pixels>,
            request_layout: &mut Self::RequestLayoutState,
            prepaint: &mut Self::PrepaintState,
            window: &mut Window,
            cx: &mut App,
        ) {
            self.inner.paint(
                id,
                inspector_id,
                bounds,
                request_layout,
                prepaint,
                window,
                cx,
            );
        }

        fn a11y_role(&self) -> Option<gpui::accesskit::Role> {
            self.inner.a11y_role()
        }

        fn write_a11y_info(&self, node: &mut gpui::accesskit::Node) {
            self.inner.write_a11y_info(node);
        }

        fn a11y_synthetic_children(
            &mut self,
            prepaint: &mut Self::PrepaintState,
            builder: &mut A11ySubtreeBuilder,
        ) {
            self.inner.a11y_synthetic_children(prepaint, builder);
        }
    }
}

/// The element [`Tag::tag`] returns.
#[cfg(any(test, feature = "test-support"))]
pub use imp::Tagged;

/// The element [`record_control`] returns.
#[cfg(any(test, feature = "test-support"))]
pub use imp::Recorded;

/// One button drawn in the latest frame.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    pub id: String,
    pub tooltip: Option<String>,
    /// The accessible name given through [`record_named_control`].
    pub accessible_name: Option<String>,
}

/// `element`, recorded at prepaint as a control with `id` and `tooltip`
/// (test and `test-support` builds).
#[cfg(any(test, feature = "test-support"))]
pub fn record_control<E: IntoElement>(
    element: E,
    id: impl Into<SharedString>,
    tooltip: Option<SharedString>,
) -> Recorded<E::Element> {
    record_named_control(element, id, tooltip, None)
}

/// `element`, unchanged (release builds).
#[cfg(not(any(test, feature = "test-support")))]
pub fn record_control<E: IntoElement>(
    element: E,
    id: impl Into<SharedString>,
    tooltip: Option<SharedString>,
) -> E::Element {
    record_named_control(element, id, tooltip, None)
}

/// Like [`record_control`], also recording the control's `accessible_name`
/// (test and `test-support` builds).
#[cfg(any(test, feature = "test-support"))]
pub fn record_named_control<E: IntoElement>(
    element: E,
    id: impl Into<SharedString>,
    tooltip: Option<SharedString>,
    accessible_name: Option<SharedString>,
) -> Recorded<E::Element> {
    let id: SharedString = id.into();
    Recorded::new(
        Control {
            id: id.to_string(),
            tooltip: tooltip.map(|t| t.to_string()),
            accessible_name: accessible_name.map(|t| t.to_string()),
        },
        element.into_element(),
    )
}

/// `element`, unchanged (release builds).
#[cfg(not(any(test, feature = "test-support")))]
pub fn record_named_control<E: IntoElement>(
    element: E,
    _id: impl Into<SharedString>,
    _tooltip: Option<SharedString>,
    _accessible_name: Option<SharedString>,
) -> E::Element {
    element.into_element()
}

/// Every control recorded in the latest draw, in prepaint order.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn controls() -> Vec<Control> {
    imp::controls()
}

/// Forgets every recorded bound.
#[cfg(any(test, feature = "test-support"))]
pub use imp::reset;

/// Starts a frame: tags recorded before this call no longer resolve unless
/// drawn again. A no-op outside test and `shoot` builds.
#[cfg(any(test, feature = "test-support"))]
pub use imp::begin_frame;

/// Starts a frame (no-op: tags are recorded only in test and harness builds).
#[cfg(not(any(test, feature = "test-support")))]
pub fn begin_frame() {}

/// The frame counter [`begin_frame`] advances: monotonic, not rewound by
/// [`reset`]. A wait that must see a frame drawn after it began compares it.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn frame() -> u64 {
    imp::frame()
}

/// The bounds `name` had in the latest frame (window coordinates, logical px),
/// or `None` if it was not drawn in it.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn bounds(name: &str) -> Option<gpui::Bounds<gpui::Pixels>> {
    imp::bounds(name)
}

/// The accessible name of the tagged element `name` in the latest frame: the
/// explicit name of a [`tag_named`] element, else what the element wrote; `None`
/// if it was not drawn or has none.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn a11y_label(name: &str) -> Option<String> {
    imp::a11y_label(name)
}

/// The tooltip text the tagged element `name` recorded in the latest frame
/// (through [`tag_with_tooltip`]), or `None` if it was not drawn, has none, or
/// was tagged with the plain `.tag`.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn tooltip(name: &str) -> Option<String> {
    imp::tooltip(name)
}

/// `element` tagged `name`, recording `tooltip` with it (test and
/// `test-support` builds); `element` unchanged otherwise.
#[cfg(any(test, feature = "test-support"))]
pub fn tag_with_tooltip<E: IntoElement>(
    element: E,
    name: impl Into<SharedString>,
    tooltip: Option<SharedString>,
) -> Tagged<E::Element> {
    tag_named(element, name, tooltip, None)
}

/// `element`, unchanged (tags are recorded only in test and harness builds).
#[cfg(not(any(test, feature = "test-support")))]
pub fn tag_with_tooltip<E: IntoElement>(
    element: E,
    name: impl Into<SharedString>,
    tooltip: Option<SharedString>,
) -> E::Element {
    tag_named(element, name, tooltip, None)
}

/// `element` tagged `name`, recording `tooltip` and an explicit
/// `accessible_name` with it (test and `test-support` builds).
#[cfg(any(test, feature = "test-support"))]
pub fn tag_named<E: IntoElement>(
    element: E,
    name: impl Into<SharedString>,
    tooltip: Option<SharedString>,
    accessible_name: Option<SharedString>,
) -> Tagged<E::Element> {
    Tagged::new(
        name.into(),
        element.into_element(),
        tooltip,
        accessible_name,
        None,
    )
}

/// `element`, unchanged (tags are recorded only in test and harness builds).
#[cfg(not(any(test, feature = "test-support")))]
pub fn tag_named<E: IntoElement>(
    element: E,
    _name: impl Into<SharedString>,
    _tooltip: Option<SharedString>,
    _accessible_name: Option<SharedString>,
) -> E::Element {
    element.into_element()
}

/// The text the element tagged `name` recorded in the latest frame (through
/// [`tag_with_text`] or [`tagged_text`]), or `None` if it was not drawn,
/// recorded none, or was tagged another way.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn text(name: &str) -> Option<String> {
    imp::text(name)
}

/// `element` tagged `name`, recording `text` as the text it draws (test and
/// `test-support` builds); `element` unchanged otherwise. For a widget that
/// draws a string itself (a Tag, a Button): pass the same string you give it.
#[cfg(any(test, feature = "test-support"))]
pub fn tag_with_text<E: IntoElement>(
    element: E,
    name: impl Into<SharedString>,
    text: impl Into<SharedString>,
) -> Tagged<E::Element> {
    Tagged::new(
        name.into(),
        element.into_element(),
        None,
        None,
        Some(text.into()),
    )
}

/// `element`, unchanged (tags are recorded only in test and harness builds).
#[cfg(not(any(test, feature = "test-support")))]
pub fn tag_with_text<E: IntoElement>(
    element: E,
    _name: impl Into<SharedString>,
    _text: impl Into<SharedString>,
) -> E::Element {
    element.into_element()
}

/// An element that draws `text` (as a plain string child, in the text style
/// it inherits) and, in test and `test-support` builds, records it under
/// `name`. The recorded text is the drawn text by construction.
#[cfg(any(test, feature = "test-support"))]
pub fn tagged_text(
    name: impl Into<SharedString>,
    text: impl Into<SharedString>,
) -> impl IntoElement {
    let text: SharedString = text.into();
    tag_with_text(text.clone(), name, text)
}

/// The string's element (tags are recorded only in test and harness builds).
#[cfg(not(any(test, feature = "test-support")))]
pub fn tagged_text(
    _name: impl Into<SharedString>,
    text: impl Into<SharedString>,
) -> impl IntoElement {
    let text: SharedString = text.into();
    text
}

/// Names an element for the harness. See the module documentation.
pub trait Tag: IntoElement {
    /// The element, recorded under `name` when the crate is built for tests or
    /// the harness; unchanged otherwise.
    #[cfg(any(test, feature = "test-support"))]
    fn tag(self, name: impl Into<SharedString>) -> Tagged<Self::Element> {
        Tagged::new(name.into(), self.into_element(), None, None, None)
    }

    /// The element, unchanged (tags are recorded only in test and harness
    /// builds).
    #[cfg(not(any(test, feature = "test-support")))]
    fn tag(self, _name: impl Into<SharedString>) -> Self::Element {
        self.into_element()
    }
}

impl<T: IntoElement> Tag for T {}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{
        canvas, div, point, px, size, Bounds, Context, IntoElement, ParentElement as _, Render,
        Styled as _, TestAppContext, VisualTestContext, Window,
    };

    use super::*;

    /// A `RenderOnce` component: its element writes no accessible label.
    #[derive(IntoElement)]
    struct Component;

    impl gpui::RenderOnce for Component {
        fn render(self, _w: &mut Window, _cx: &mut gpui::App) -> impl IntoElement {
            div().w(px(10.0)).h(px(10.0))
        }
    }

    /// Draws a tagged box at `x` when `shown`; always marks the frame start.
    struct Frame {
        shown: Rc<Cell<bool>>,
        x: Rc<Cell<f32>>,
    }

    impl Render for Frame {
        fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let tracker = canvas(|_, _, _| begin_frame(), |_, (), _, _| ())
                .absolute()
                .size_full();
            let root = div().size_full().child(tracker);
            if self.shown.get() {
                root.child(
                    div()
                        .absolute()
                        .left(px(self.x.get()))
                        .top(px(5.0))
                        .w(px(30.0))
                        .h(px(20.0))
                        .tag("box"),
                )
                .child(tag_with_tooltip(
                    div().w(px(10.0)).h(px(10.0)),
                    "tipped",
                    Some("Open (Ctrl+O)".into()),
                ))
                .child(tag_with_tooltip(
                    div().w(px(10.0)).h(px(10.0)),
                    "bare",
                    None,
                ))
                .child(record_control(
                    div().w(px(10.0)).h(px(10.0)),
                    "first",
                    Some("First tip".into()),
                ))
                .child(record_control(
                    div().w(px(10.0)).h(px(10.0)),
                    "second",
                    None,
                ))
                .child(
                    record_control(
                        div().w(px(12.0)).h(px(12.0)),
                        "inner",
                        Some("Inner tip".into()),
                    )
                    .tag("outer"),
                )
                .child(tag_named(
                    div().w(px(10.0)).h(px(10.0)),
                    "named",
                    None,
                    Some("Next page".into()),
                ))
                .child(tag_named(
                    Component,
                    "component-named",
                    None,
                    Some("Dismiss".into()),
                ))
                .child(tag_named(Component, "component-bare", None, None))
                .child(tag_with_text(
                    div().w(px(10.0)).h(px(10.0)),
                    "texted",
                    "3 edited",
                ))
                .child(tagged_text("drawn", "Hello"))
            } else {
                root
            }
        }
    }

    fn open(cx: &mut TestAppContext) -> (Rc<Cell<bool>>, Rc<Cell<f32>>, &mut VisualTestContext) {
        reset();
        let shown = Rc::new(Cell::new(true));
        let x = Rc::new(Cell::new(10.0));
        let (s, xx) = (shown.clone(), x.clone());
        let window = cx.add_window(move |_, _| Frame { shown: s, x: xx });
        let vcx = VisualTestContext::from_window(window.into(), cx).into_mut();
        vcx.run_until_parked();
        (shown, x, vcx)
    }

    #[test]
    fn frame_counts_begin_frame_and_reset_does_not_rewind_it() {
        let start = frame();
        begin_frame();
        begin_frame();
        assert_eq!(frame(), start + 2);
        reset();
        assert_eq!(frame(), start + 2);
        begin_frame();
        assert_eq!(frame(), start + 3);
    }

    #[gpui::test]
    fn tag_not_drawn_in_latest_frame_does_not_resolve(cx: &mut TestAppContext) {
        let (shown, _, vcx) = open(cx);
        assert_eq!(
            bounds("box"),
            Some(Bounds::new(
                point(px(10.0), px(5.0)),
                size(px(30.0), px(20.0))
            ))
        );
        shown.set(false);
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert_eq!(bounds("box"), None);
    }

    #[gpui::test]
    fn tag_drawn_again_resolves_to_new_bounds(cx: &mut TestAppContext) {
        let (shown, x, vcx) = open(cx);
        shown.set(false);
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert_eq!(bounds("box"), None);
        shown.set(true);
        x.set(50.0);
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert_eq!(
            bounds("box"),
            Some(Bounds::new(
                point(px(50.0), px(5.0)),
                size(px(30.0), px(20.0))
            ))
        );
    }

    #[gpui::test]
    fn tooltip_of_drawn_tag_resolves(cx: &mut TestAppContext) {
        let _ = open(cx);
        assert_eq!(tooltip("tipped").as_deref(), Some("Open (Ctrl+O)"));
    }

    #[gpui::test]
    fn tooltip_of_undrawn_tag_does_not_resolve(cx: &mut TestAppContext) {
        let (shown, _, vcx) = open(cx);
        assert!(tooltip("tipped").is_some());
        shown.set(false);
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert_eq!(tooltip("tipped"), None);
    }

    #[gpui::test]
    fn plain_tag_has_no_tooltip(cx: &mut TestAppContext) {
        let _ = open(cx);
        assert_eq!(tooltip("box"), None);
        assert!(bounds("box").is_some());
    }

    #[gpui::test]
    fn reset_forgets_tooltips(cx: &mut TestAppContext) {
        let _ = open(cx);
        assert!(tooltip("tipped").is_some());
        reset();
        assert_eq!(tooltip("tipped"), None);
    }

    #[gpui::test]
    fn tag_with_none_records_bounds_only(cx: &mut TestAppContext) {
        let _ = open(cx);
        assert_eq!(tooltip("bare"), None);
        assert!(bounds("bare").is_some());
    }

    #[gpui::test]
    fn text_recorded_in_latest_frame(cx: &mut TestAppContext) {
        let _ = open(cx);
        assert_eq!(text("texted").as_deref(), Some("3 edited"));
    }

    #[gpui::test]
    fn tagged_text_draws_and_records(cx: &mut TestAppContext) {
        let _ = open(cx);
        assert_eq!(text("drawn").as_deref(), Some("Hello"));
        assert!(bounds("drawn").is_some_and(|b| b.size.width > px(0.0)));
    }

    #[gpui::test]
    fn text_not_drawn_in_latest_frame_does_not_resolve(cx: &mut TestAppContext) {
        let (shown, _, vcx) = open(cx);
        assert!(text("texted").is_some());
        shown.set(false);
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert_eq!(text("texted"), None);
        assert_eq!(text("drawn"), None);
    }

    #[gpui::test]
    fn plain_tag_records_no_text(cx: &mut TestAppContext) {
        let _ = open(cx);
        assert_eq!(text("box"), None);
        assert_eq!(text("tipped"), None);
    }

    #[gpui::test]
    fn reset_forgets_texts(cx: &mut TestAppContext) {
        let _ = open(cx);
        assert!(text("texted").is_some());
        reset();
        assert_eq!(text("texted"), None);
    }

    fn ids() -> Vec<String> {
        controls().into_iter().map(|c| c.id).collect()
    }

    #[gpui::test]
    fn controls_lists_untagged_in_draw_order(cx: &mut TestAppContext) {
        let _ = open(cx);
        let all = controls();
        assert_eq!(ids(), ["first", "second", "inner"]);
        assert_eq!(all[0].tooltip.as_deref(), Some("First tip"));
        assert_eq!(all[1].tooltip, None);
    }

    #[gpui::test]
    fn controls_follow_latest_frame(cx: &mut TestAppContext) {
        let (shown, _, vcx) = open(cx);
        assert_eq!(controls().len(), 3);
        shown.set(false);
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert_eq!(controls(), []);
        shown.set(true);
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert_eq!(ids(), ["first", "second", "inner"]);
    }

    /// Like `Frame` but without the tracker: never calls `begin_frame`.
    struct Bare {
        shown: Rc<Cell<bool>>,
    }

    impl Render for Bare {
        fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let root = div().size_full().child(record_control(
                div().w(px(10.0)).h(px(10.0)),
                "first",
                None,
            ));
            if self.shown.get() {
                root.child(record_control(
                    div().w(px(10.0)).h(px(10.0)),
                    "second",
                    None,
                ))
                .child(record_control(
                    div().w(px(12.0)).h(px(12.0)),
                    "inner",
                    None,
                ))
            } else {
                root
            }
        }
    }

    fn open_bare(cx: &mut TestAppContext) -> (Rc<Cell<bool>>, &mut VisualTestContext) {
        reset();
        let shown = Rc::new(Cell::new(true));
        let s = shown.clone();
        let window = cx.add_window(move |_, _| Bare { shown: s });
        let vcx = VisualTestContext::from_window(window.into(), cx).into_mut();
        (shown, vcx)
    }

    fn draw_bare(vcx: &mut VisualTestContext) {
        vcx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        vcx.run_until_parked();
    }

    #[gpui::test]
    fn controls_without_begin_frame_list_latest_draw(cx: &mut TestAppContext) {
        let (_, vcx) = open_bare(cx);
        for _ in 0..3 {
            draw_bare(vcx);
        }
        assert_eq!(ids(), ["first", "second", "inner"]);
    }

    #[gpui::test]
    fn controls_without_begin_frame_follow_changes(cx: &mut TestAppContext) {
        let (shown, vcx) = open_bare(cx);
        draw_bare(vcx);
        shown.set(false);
        draw_bare(vcx);
        assert_eq!(ids(), ["first"]);
    }

    #[gpui::test]
    fn control_record_does_not_grow(cx: &mut TestAppContext) {
        let (_, vcx) = open_bare(cx);
        for _ in 0..50 {
            draw_bare(vcx);
        }
        assert_eq!(imp::stored_controls_len(), 3);
    }

    #[gpui::test]
    fn begin_frame_then_parked_redraws_do_not_duplicate(cx: &mut TestAppContext) {
        let (shown, vcx) = open_bare(cx);
        begin_frame();
        for _ in 0..3 {
            vcx.update(|window, _| window.refresh());
            vcx.run_until_parked();
        }
        assert_eq!(ids(), ["first", "second", "inner"]);
        shown.set(false);
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert_eq!(ids(), ["first"]);
    }

    #[gpui::test]
    fn draw_flag_clears_when_window_closes_in_its_draw_cycle(cx: &mut TestAppContext) {
        let (_, vcx) = open_bare(cx);
        vcx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            window.remove_window();
        });
        vcx.run_until_parked();
        let shown = Rc::new(Cell::new(false));
        let s = shown.clone();
        let window = cx.add_window(move |_, _| Bare { shown: s });
        let vcx = VisualTestContext::from_window(window.into(), cx).into_mut();
        draw_bare(vcx);
        assert_eq!(ids(), ["first"]);
        assert_eq!(imp::stored_controls_len(), 1);
    }

    #[gpui::test]
    fn reset_forgets_controls(cx: &mut TestAppContext) {
        let _ = open(cx);
        assert_ne!(controls(), []);
        reset();
        assert_eq!(controls(), []);
    }

    #[gpui::test]
    fn control_inside_tag_keeps_tag(cx: &mut TestAppContext) {
        let _ = open(cx);
        let b = bounds("outer").expect("outer resolves");
        assert_eq!(b.size, size(px(12.0), px(12.0)));
        assert!(ids().contains(&"inner".to_string()));
    }

    #[gpui::test]
    fn named_tag_records_its_accessible_name(cx: &mut TestAppContext) {
        let (shown, _, vcx) = open(cx);
        assert_eq!(a11y_label("named").as_deref(), Some("Next page"));
        shown.set(false);
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert_eq!(a11y_label("named"), None);
        shown.set(true);
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert_eq!(a11y_label("named").as_deref(), Some("Next page"));
        reset();
        assert_eq!(a11y_label("named"), None);
    }

    #[gpui::test]
    fn named_tag_over_a_component_records_the_name(cx: &mut TestAppContext) {
        let _ = open(cx);
        assert_eq!(a11y_label("component-named").as_deref(), Some("Dismiss"));
    }

    #[gpui::test]
    fn unnamed_tag_asks_the_element(cx: &mut TestAppContext) {
        let _ = open(cx);
        assert_eq!(a11y_label("component-bare"), None);
        assert!(bounds("component-bare").is_some());
    }

    #[gpui::test]
    fn named_control_records_its_accessible_name(cx: &mut TestAppContext) {
        reset();
        let window = cx.add_window(|_, _| Named);
        let vcx = VisualTestContext::from_window(window.into(), cx).into_mut();
        vcx.run_until_parked();
        let all = controls();
        assert_eq!(ids(), ["named", "plain"]);
        assert_eq!(all[0].accessible_name.as_deref(), Some("Previous page"));
        assert_eq!(all[0].tooltip.as_deref(), Some("Prev"));
        assert_eq!(all[1].accessible_name, None);
    }

    struct Named;

    impl Render for Named {
        fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(record_named_control(
                    div().w(px(10.0)).h(px(10.0)),
                    "named",
                    Some("Prev".into()),
                    Some("Previous page".into()),
                ))
                .child(record_control(div().w(px(10.0)).h(px(10.0)), "plain", None))
        }
    }
}
