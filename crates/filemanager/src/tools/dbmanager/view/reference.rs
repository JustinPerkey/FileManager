//! A reference link: a quiet button with the object's label underlined and an
//! arrow, used for a field's reference and for the Referenced-by items.

use gpui::prelude::*;
use gpui::{px, SharedString};
use gpui_component::h_flex;

use fm_ui::theme::tokens::{SPACE_2, SPACE_3};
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

/// How far a reference link's label sits right of an input's text: the
/// button's padding (`SPACE_3`) less the input's (`SPACE_2`); the 1 px
/// borders on both cancel.
pub const REFERENCE_INSET: f32 = SPACE_3 - SPACE_2;

/// How far a reference link's label text sits right of the link's left edge:
/// the button's 1 px border plus its `SPACE_3` padding. A line drawn under the
/// link (the values of a linked object) starts here, under the label.
pub const LINK_TEXT_INSET: f32 = 1.0 + SPACE_3;

/// How far a plain value's text sits right of its cell edge so it starts where
/// an input's text starts: the input's 1 px left border plus its `SPACE_2`
/// text padding (a reference link's border and padding net out to the same
/// x, see `REFERENCE_INSET`). It is 9, not the 8 the critique measured
/// between the cell edge and an input's text: the 8 compared the left edges
/// of different glyphs, whose side bearings differ; the boxes are 9 px
/// apart.
pub const PLAIN_INSET: f32 = 1.0 + SPACE_2;

/// `underlined`, pulled left by `REFERENCE_INSET`, so in a value cell the
/// label starts where the text of an input in the same column starts.
pub fn in_value_cell(link: impl IntoElement) -> gpui::Div {
    underlined(link).ml(px(-REFERENCE_INSET))
}
