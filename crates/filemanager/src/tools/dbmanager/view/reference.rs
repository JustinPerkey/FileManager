//! A reference link: a quiet button with the object's label underlined and an
//! arrow, used for a field's reference and for the Referenced-by items.

use gpui::prelude::*;
use gpui::SharedString;
use gpui_component::h_flex;

use fm_ui::widgets::{button, FmButton, IconName};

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

/// Underlines the label text of what it wraps (text style is inherited). The
/// wrapper is a row, so the link is as wide as its content and starts at the
/// left of its cell, not stretched and centred across it.
pub fn underlined(link: impl IntoElement) -> gpui::Div {
    h_flex().min_w_0().underline().child(link)
}
