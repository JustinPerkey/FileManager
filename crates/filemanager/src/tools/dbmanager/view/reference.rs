//! A reference link: a quiet button with the object's label underlined and an
//! arrow, used for a field's reference and for the Referenced-by items.

use gpui::prelude::*;
use gpui::{div, SharedString};

use crate::widgets::{button, FmButton, IconName};

/// A reference-style button. The caller adds `on_click`, a selector and a tag.
#[must_use]
pub fn reference_link(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    tooltip: impl Into<SharedString>,
) -> FmButton {
    button(id, label)
        .quiet()
        .trailing_icon(IconName::ArrowRight)
        .tooltip(tooltip)
}

/// Underlines the label text of what it wraps (text style is inherited).
pub fn underlined(link: impl IntoElement) -> gpui::Div {
    div().underline().child(link)
}
