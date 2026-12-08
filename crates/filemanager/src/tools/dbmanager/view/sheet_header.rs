//! The sheet's header: eyebrow, the heading (focusable), tags and the reason.

use gpui::prelude::*;
use gpui::{div, px, AnyElement, FocusHandle, Role};
use gpui_component::{h_flex, v_flex};

use super::values::Body;
use crate::tools::dbmanager::text;
use fm_ui::probe::Tag as _;
use fm_ui::theme::tokens::{FONT_SIZE_XL, REM, SPACE_1, SPACE_2};
use fm_ui::widgets::text::{small_muted, Typo};
use fm_ui::widgets::{h2, tag, IconName};

/// The header of a loaded object (`title` and `eyebrow` from `body`).
/// `heading` is the handle the `SheetHeading` focus hint targets.
pub fn sheet_header(
    body: &Body,
    heading: &FocusHandle,
    delete: Option<AnyElement>,
) -> impl IntoElement {
    let left = v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(SPACE_1))
        .child(small_muted(body.eyebrow.clone()))
        .child(heading_title(&body.title, heading))
        .when(body.read_only || body.lookup || body.unsaved, |col| {
            col.child(
                h_flex()
                    .gap(px(SPACE_2))
                    .flex_wrap()
                    .when(body.unsaved, |r| {
                        r.child(
                            div()
                                .child(tag(text::NOT_SAVED_YET, None))
                                .debug_selector(|| "db-new-unsaved".to_string())
                                .tag("db-new-unsaved"),
                        )
                    })
                    .when(body.read_only, |r| {
                        r.child(tag(text::READ_ONLY, Some(IconName::Lock)))
                    })
                    .when(body.lookup, |r| {
                        r.child(
                            div()
                                .child(tag(text::LOOKUP_TABLE, None))
                                .debug_selector(|| "db-sheet-lookup".to_string())
                                .tag("db-sheet-lookup"),
                        )
                    }),
            )
        })
        .children(body.reason.clone().map(small_muted));
    h_flex()
        .w_full()
        .items_start()
        .justify_between()
        .gap(px(SPACE_2))
        .child(left)
        .children(delete.map(|d| div().flex_none().child(d)))
}

/// The heading of a new-object place that has no draft: the eyebrow and the
/// focusable title, with no tags and no actions.
pub fn closed_header(
    eyebrow: Option<&str>,
    title: &str,
    heading: &FocusHandle,
) -> impl IntoElement {
    v_flex()
        .w_full()
        .min_w_0()
        .gap(px(SPACE_1))
        .children(eyebrow.map(|e| small_muted(e.to_owned())))
        .child(heading_title(title, heading))
}

/// The focusable h2 both headers share: the `SheetHeading` focus hint's
/// target.
fn heading_title(title: &str, heading: &FocusHandle) -> impl IntoElement {
    let text: Typo = h2(title.to_owned());
    div()
        .id("db-sheet-title")
        .role(Role::Heading)
        .aria_label(title.to_owned())
        .track_focus(heading)
        .child(
            text.text_size(px(FONT_SIZE_XL * REM))
                .font_weight(gpui::FontWeight::SEMIBOLD),
        )
        .debug_selector(|| "db-sheet-title".to_string())
        .tag("db-sheet-title")
}
