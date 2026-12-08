//! The section frame of the object sheet: a full-width rule, a heading row
//! (the title, an optional summary and change chip, and a trailing control),
//! then the content. A section is a chapter of the sheet: Fields and Linked
//! objects.

use gpui::prelude::*;
use gpui::{div, px, AnyElement, FocusHandle, Role, ScrollAnchor, SharedString};
use gpui_component::{h_flex, v_flex};

use super::units::{record_heading, Units as _};
use fm_ui::probe::{tag_with_text, Tag as _};
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{RADIUS, SPACE_1, SPACE_2, SPACE_3};
use fm_ui::widgets::text::{body, h2, small_muted};
use fm_ui::widgets::{tabular, tag, IconName};

/// What a section can carry besides its title and content.
#[derive(Default)]
pub struct SectionOpts<'a> {
    /// A small muted summary after the title.
    pub summary: Option<String>,
    /// The "n edited" chip (a strong pencil tag).
    pub chip: Option<String>,
    /// Makes the header row a focusable heading (Tab never lands on it).
    pub heading_focus: Option<&'a FocusHandle>,
    /// The scroll target of the section's top (a save bar jump link).
    pub anchor: Option<ScrollAnchor>,
    /// A control at the right of the header row, after a spacer.
    pub trailing: Option<AnyElement>,
}

/// The width of a focusable heading's focus ring (its border).
const RING: f32 = 2.0;

/// A heading that can take focus (never by Tab): the focus hint and the save
/// bar's jump links land on it. It always carries a 2 px border, transparent
/// until focused, with a negative margin of its padding plus that border, so its text
/// starts at the column's edge and focusing it moves nothing. `id` is also its tag and debug selector; `name` is its accessible
/// name.
pub fn focusable_heading(
    id: &str,
    name: impl Into<SharedString>,
    handle: &FocusHandle,
    anchor: Option<&ScrollAnchor>,
    cx: &gpui::App,
    row: gpui::Div,
) -> impl IntoElement {
    let ring = palette(cx).focus_ring;
    let selector = id.to_owned();
    div()
        .on_children_prepainted(record_heading(id.to_owned()))
        .id(SharedString::from(id.to_owned()))
        .role(Role::Heading)
        .aria_label(name)
        .track_focus(handle)
        .border(px(RING))
        .border_color(gpui::transparent_black())
        .focus(move |s| s.border_color(ring))
        .rounded(px(RADIUS))
        .p(px(SPACE_1))
        .mx(px(-(SPACE_1 + RING)))
        .my(px(-(SPACE_1 + RING)))
        .child(row)
        .anchor_scroll(anchor.cloned())
        .debug_selector(move || selector.clone())
        .tag(id.to_owned())
}

/// The heading of an editing group: the relation's heading in body text,
/// semibold.
pub fn group_title(text: impl Into<SharedString>) -> impl IntoElement {
    body(text).font_weight(gpui::FontWeight::SEMIBOLD)
}

/// The section `name` (selectors `db-section-<name>` and
/// `db-section-<name>-chip`): 1 px `border` rule on top, `SPACE_3` below it, the header row
/// (`title` as `h2`, the summary small and muted, the chip as a strong
/// pencil tag), `SPACE_3`, then `content`.
pub fn section(
    name: &str,
    title: impl Into<gpui::SharedString>,
    opts: SectionOpts,
    content: impl IntoElement,
    cx: &gpui::App,
) -> gpui::Stateful<gpui::Div> {
    let title: SharedString = title.into();
    let mut header = h_flex()
        .flex_wrap()
        .items_center()
        .gap(px(SPACE_2))
        .child({
            let id = format!("db-section-{name}-title");
            div()
                .child(h2(title.clone()))
                .debug_selector({
                    let id = id.clone();
                    move || id.clone()
                })
                .tag(id)
        })
        .children(opts.summary.map(|s| tabular(small_muted(s))))
        .children(opts.chip.map(|c| {
            let id = format!("db-section-{name}-chip");
            tag_with_text(
                div()
                    .child(tag(c.clone(), Some(IconName::Pencil)).strong())
                    .debug_selector({
                        let id = id.clone();
                        move || id.clone()
                    }),
                id,
                c,
            )
        }));
    if let Some(trailing) = opts.trailing {
        header = header.child(div().flex_1().min_w_0()).child(trailing);
    }
    let header = match opts.heading_focus {
        Some(handle) => focusable_heading(
            &format!("db-section-{name}-heading"),
            title,
            handle,
            None,
            cx,
            header,
        )
        .into_any_element(),
        None => header.into_any_element(),
    };
    let frame = format!("db-section-{name}");
    let id = SharedString::from(frame.clone());
    v_flex()
        .units()
        .id(id)
        .w_full()
        .gap(px(SPACE_3))
        .pt(px(SPACE_3))
        .border_t_1()
        .border_color(palette(cx).border)
        .child(header)
        .child(content)
        .anchor_scroll(opts.anchor)
        .debug_selector(move || frame.clone())
}
