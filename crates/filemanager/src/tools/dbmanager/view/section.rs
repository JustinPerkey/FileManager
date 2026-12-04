//! The section frame of the object sheet: a full-width rule, a heading, an
//! optional summary and an optional change chip, then the content. A section
//! is a chapter of the sheet; the Fields section uses it today.

use gpui::prelude::*;
use gpui::{div, px};
use gpui_component::{h_flex, v_flex};

use fm_ui::theme::palette;
use fm_ui::theme::tokens::{SPACE_2, SPACE_3};
use fm_ui::widgets::text::{h2, small_muted};
use fm_ui::widgets::{tabular, tag, IconName};

/// The section `name` (selectors `db-section-<name>` and
/// `db-section-<name>-chip`): 1 px `border` rule on top, `SPACE_3` below it, the header row
/// (`title` as `h2`, `summary` small and muted, the `chip` as a strong
/// pencil tag), `SPACE_3`, then `content`.
pub fn section(
    name: &str,
    title: impl Into<gpui::SharedString>,
    summary: Option<String>,
    chip: Option<String>,
    content: impl IntoElement,
    cx: &gpui::App,
) -> gpui::Div {
    let header = h_flex()
        .flex_wrap()
        .items_center()
        .gap(px(SPACE_2))
        .child(h2(title))
        .children(summary.map(|s| tabular(small_muted(s))))
        .children(chip.map(|c| {
            div()
                .child(tag(c, Some(IconName::Pencil)).strong())
                .debug_selector({
                    let id = format!("db-section-{name}-chip");
                    move || id.clone()
                })
        }));
    let frame = format!("db-section-{name}");
    v_flex()
        .w_full()
        .gap(px(SPACE_3))
        .pt(px(SPACE_3))
        .border_t_1()
        .border_color(palette(cx).border)
        .child(header)
        .child(content)
        .debug_selector(move || frame.clone())
}
