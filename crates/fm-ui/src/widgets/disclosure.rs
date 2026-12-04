//! A disclosure: a quiet button with a chevron that shows or hides content.

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{px, AnyElement, App, ElementId, FocusHandle, SharedString, Window};
use gpui_component::v_flex;

use super::button::{self, button};
use super::icon::IconName;
use crate::theme::tokens::SPACE_1;

type ToggleHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A disclosure. The view owns `open`: the toggle asks for the opposite
/// through [`Disclosure::on_toggle`] and the view re-renders with it.
#[derive(IntoElement)]
pub struct Disclosure {
    id: ElementId,
    summary: SharedString,
    open: bool,
    on_toggle: Option<ToggleHandler>,
    debug_selector: Option<SharedString>,
    what: Option<SharedString>,
    tag: Option<SharedString>,
    focus: Option<FocusHandle>,
    content: Vec<AnyElement>,
}

impl Disclosure {
    /// A closed disclosure. `summary` is the text of the toggle.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, summary: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            summary: summary.into(),
            open: false,
            on_toggle: None,
            debug_selector: None,
            what: None,
            tag: None,
            focus: None,
            content: Vec::new(),
        }
    }

    /// Whether the content shows. The chevron points up while it does.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called with the state the toggle asks for, on a click, Enter or Space.
    #[must_use]
    pub fn on_toggle(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl Disclosure {
    /// What the disclosure shows: the toggle's tooltip is "Show {what}" while
    /// closed and "Hide {what}" while open.
    #[must_use]
    pub fn tooltip_what(mut self, what: impl Into<SharedString>) -> Self {
        self.what = Some(what.into());
        self
    }

    /// Names the toggle for the harness and tests, recording its tooltip, so
    /// `probe::tooltip(name)` reads it. Shadows the blanket `Tag::tag`.
    #[must_use]
    pub fn tag(mut self, name: impl Into<SharedString>) -> Self {
        // Recorded only in test and `test-support` builds.
        if cfg!(any(test, feature = "test-support")) {
            self.tag = Some(name.into());
        }
        self
    }

    /// Names the toggle for `VisualTestContext::debug_bounds` (debug builds
    /// only).
    #[must_use]
    pub fn debug_selector(mut self, name: impl Into<SharedString>) -> Self {
        self.debug_selector = Some(name.into());
        self
    }
}

impl Disclosure {
    /// Puts `handle` on the toggle, so a caller can focus it.
    #[must_use]
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }
}

impl ParentElement for Disclosure {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for Disclosure {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let open = self.open;
        let tip = self
            .what
            .as_deref()
            .map(|what| crate::text::disclosure_tooltip(open, what));
        let toggle = button(self.id, self.summary)
            .quiet()
            .when_some(tip, button::FmButton::tooltip)
            .icon(IconName::ChevronDown)
            .icon_flip(open)
            .when_some(self.focus, |b, h| b.track_focus(&h))
            .when_some(self.debug_selector, button::FmButton::debug_selector)
            .when_some(self.on_toggle, |b, handler| {
                b.on_click(move |_, window, cx| handler(!open, window, cx))
            });
        let toggle = match self.tag {
            Some(name) => toggle.tag(name).into_any_element(),
            None => toggle.into_any_element(),
        };
        v_flex()
            .items_start()
            .gap(px(SPACE_1))
            .child(toggle)
            .when(open, |col| col.children(self.content))
    }
}
