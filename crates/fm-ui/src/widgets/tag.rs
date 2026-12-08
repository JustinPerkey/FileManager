//! A tag: a small outlined label, optionally with an icon.

use gpui::prelude::*;
use gpui::{div, px, App, FontWeight, Hsla, SharedString, Window};
use gpui_component::h_flex;

use super::icon::{icon, IconName};
use crate::theme::tokens::{FONT_SIZE_SM, RADIUS, REM, SPACE_1};
use crate::theme::{palette, Palette};

/// A tag. Build it with [`tag`].
#[derive(IntoElement)]
pub struct Tag {
    label: SharedString,
    icon: Option<IconName>,
    strong: bool,
}

/// A 13 px muted label in a 1 px `border` outline, with an optional icon
/// before it.
#[must_use]
pub fn tag(label: impl Into<SharedString>, icon: Option<IconName>) -> Tag {
    Tag {
        label: label.into(),
        icon,
        strong: false,
    }
}

impl Tag {
    /// Label and icon in `text` at weight 600 instead of `text_muted`; the
    /// outline, radius, padding and size are unchanged. For a change chip.
    #[must_use]
    pub fn strong(mut self) -> Self {
        self.strong = true;
        self
    }

    /// The weight of the label: its own, never its row's.
    pub(crate) fn weight(&self) -> FontWeight {
        if self.strong {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        }
    }

    /// The colour of the label and icon.
    pub(crate) fn label_color(&self, p: &Palette) -> Hsla {
        if self.strong {
            p.text
        } else {
            p.text_muted
        }
    }
}

impl RenderOnce for Tag {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = palette(cx);
        h_flex()
            .gap(px(SPACE_1))
            .items_center()
            .px(px(SPACE_1))
            .text_size(px(FONT_SIZE_SM * REM))
            .text_color(self.label_color(p))
            .font_weight(self.weight())
            .border_1()
            .border_color(p.border)
            .rounded(px(RADIUS))
            .when_some(self.icon, |row, name| row.child(icon(name)))
            .child(div().whitespace_nowrap().child(self.label))
    }
}
