//! The sheet's header: eyebrow, the heading (focusable), tags and the reason.

use gpui::prelude::*;
use gpui::{div, px, FocusHandle, Role};
use gpui_component::{h_flex, v_flex};

use super::values::Body;
use crate::app::probe::Tag as _;
use crate::theme::tokens::{FONT_SIZE_XL, REM, SPACE_1, SPACE_2};
use crate::tools::dbmanager::text;
use crate::widgets::text::{small_muted, Typo};
use crate::widgets::{h2, tag, IconName};

/// The header of a loaded object (`title` and `eyebrow` from `body`).
/// `heading` is the handle the `SheetHeading` focus hint targets.
pub fn sheet_header(body: &Body, heading: &FocusHandle) -> impl IntoElement {
    let title: Typo = h2(body.title.clone());
    v_flex()
        .w_full()
        .gap(px(SPACE_1))
        .child(small_muted(body.eyebrow.clone()))
        .child(
            div()
                .id("db-sheet-title")
                .role(Role::Heading)
                .aria_label(body.title.clone())
                .track_focus(heading)
                .child(
                    title
                        .text_size(px(FONT_SIZE_XL * REM))
                        .font_weight(gpui::FontWeight::SEMIBOLD),
                )
                .debug_selector(|| "db-sheet-title".to_string())
                .tag("db-sheet-title"),
        )
        .when(body.read_only || body.lookup, |col| {
            col.child(
                h_flex()
                    .gap(px(SPACE_2))
                    .flex_wrap()
                    .when(body.read_only, |r| {
                        r.child(tag(text::READ_ONLY, Some(IconName::Lock)))
                    })
                    .when(body.lookup, |r| r.child(tag(text::LOOKUP_TABLE, None))),
            )
        })
        .children(body.reason.clone().map(small_muted))
}
