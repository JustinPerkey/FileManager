//! The keyboard-shortcuts help: a quiet "Keyboard shortcuts" button opening a
//! non-modal popover with a table of the keys.
//!
//! The popover is gpui-component's `Popover`, which owns Escape (it closes and
//! focus returns to the button), the click outside and the anchoring. Each tool
//! supplies its own rows. [`ShortcutsHelp::on_open_change`] tells the view when
//! the popover is open, so a tool's Escape key does not also dismiss its result.

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, Anchor, App, ElementId, Role, ScrollHandle, SharedString, Window};
use gpui_component::popover::Popover;
use gpui_component::scroll::{Scrollbar, ScrollbarMode};
use gpui_component::{v_flex, ThemeStyled as _};

use super::button::button;
use super::icon::IconName;
use super::kbd::{alternatives, Alternatives};
use super::text::{h2, small, small_muted};
use crate::probe::Tag as _;
use crate::theme::palette;
use crate::theme::tokens::{RADIUS, SPACE_1, SPACE_2, SPACE_3, SPACE_4};

/// The widest the popover gets.
const MAX_WIDTH: f32 = 576.0;
/// Share of the window height at which the table scrolls.
const MAX_HEIGHT_SHARE: f32 = 0.7;
/// Room kept on the right of the rows for the scrollbar's track (the width
/// of gpui-component's scrollbar, which overlays its region), only while the
/// table overflows.
const SCROLLBAR_ROOM: f32 = 16.0;

/// One line of the table.
#[derive(Clone, Debug)]
pub struct ShortcutRow {
    /// Alternative chords, each a list of key names: `[["Ctrl", "O"]]`.
    pub keys: Vec<Vec<&'static str>>,
    pub action: SharedString,
    /// Where it applies ("In the table", "Always").
    pub when: SharedString,
}

type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The help button and its popover. Build it with [`ShortcutsHelp::new`].
#[derive(IntoElement)]
pub struct ShortcutsHelp {
    id: ElementId,
    rows: Vec<ShortcutRow>,
    on_open_change: Option<OpenChange>,
}

impl ShortcutsHelp {
    /// The help for `rows`. `id` is the tag of the button; `<id>-popover` is
    /// the tag of the open popover.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, rows: Vec<ShortcutRow>) -> Self {
        Self {
            id: id.into(),
            rows,
            on_open_change: None,
        }
    }

    /// Runs with `true` when the popover opens and `false` when it closes, by
    /// Escape, a click outside or the button.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

fn chords(keys: &[Vec<&'static str>]) -> Alternatives {
    let refs: Vec<&[&str]> = keys.iter().map(Vec::as_slice).collect();
    alternatives(&refs)
}

/// The table's cells, row by row.
fn cells(id: &ElementId, rows: &[ShortcutRow]) -> Vec<gpui::AnyElement> {
    // One grid, cells row by row: each column is as wide as
    // its widest cell. A row's alternatives wrap after an "or" (a chord
    // never breaks); the action wraps.
    rows.iter()
        .enumerate()
        .flat_map(|(i, row)| {
            let (keys_id, action_id) = (format!("{id}-keys-{i}"), format!("{id}-action-{i}"));
            [
                div()
                    .min_w_0()
                    .whitespace_nowrap()
                    .py(px(SPACE_1))
                    .child(chords(&row.keys).last_key_selector(format!("{id}-last-key-{i}")))
                    .debug_selector(move || keys_id.clone())
                    .into_any_element(),
                div()
                    .py(px(SPACE_1))
                    .child(small(row.action.clone()))
                    .debug_selector(move || action_id.clone())
                    .into_any_element(),
                div()
                    .py(px(SPACE_1))
                    .child(small_muted(row.when.clone()))
                    .into_any_element(),
            ]
        })
        .collect()
}

/// The rows region's scroll handle, and whether it overflowed in the last
/// frame. The handle knows its overflow only after a layout, so the room for
/// the bar follows the last frame and one more frame is asked for when it
/// changes.
fn rows_scroll(id: &ElementId, window: &mut Window, cx: &mut App) -> (ScrollHandle, bool) {
    let scroll = window
        .use_keyed_state(
            SharedString::from(format!("{id}-rows-scroll")),
            cx,
            |_, _| ScrollHandle::default(),
        )
        .read(cx)
        .clone();
    let overflows = scroll.max_offset().y > px(0.0);
    window.on_next_frame({
        let scroll = scroll.clone();
        move |window, _| {
            if (scroll.max_offset().y > px(0.0)) != overflows {
                window.refresh();
            }
        }
    });
    (scroll, overflows)
}

impl RenderOnce for ShortcutsHelp {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let rows = Rc::new(self.rows);
        let on_open_change = self.on_open_change;
        let max_height = window.viewport_size().height * MAX_HEIGHT_SHARE;
        let trigger = button(id.clone(), "Keyboard shortcuts")
            .quiet()
            .icon(IconName::Keyboard)
            .tooltip(crate::text::SHORTCUTS_TOOLTIP)
            .into_button(cx);

        let popover = Popover::new(SharedString::from(format!("{id}-popover-state")))
            .appearance(false)
            .anchor(Anchor::TopRight)
            .trigger(trigger)
            .when_some(on_open_change, |p, handler| {
                p.on_open_change(move |open, window, cx| handler(*open, window, cx))
            })
            .content({
                let id = id.clone();
                move |_, window, cx| {
                    let p = *palette(cx);
                    let (scroll, overflows) = rows_scroll(&id, window, cx);
                    let cells = cells(&id, &rows);
                    v_flex()
                        .popover_style(cx)
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.border)
                        .rounded(px(RADIUS))
                        .py(px(SPACE_3))
                        .px(px(SPACE_4))
                        .max_w(px(MAX_WIDTH))
                        .max_h(max_height)
                        .id(SharedString::from(format!("{id}-panel")))
                        .role(Role::Dialog)
                        .aria_label("Keyboard shortcuts")
                        .child(h2("Keyboard shortcuts").mb(px(SPACE_2)))
                        .child(
                            div()
                                .relative()
                                .min_h_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .id(SharedString::from(format!("{id}-rows")))
                                        .grid()
                                        .grid_cols_max_content(3)
                                        .gap_x(px(SPACE_3))
                                        .when(overflows, |rows| rows.pr(px(SCROLLBAR_ROOM)))
                                        .overflow_y_scroll()
                                        .track_scroll(&scroll)
                                        .children(cells)
                                        .debug_selector({
                                            let name = format!("{id}-rows");
                                            move || name.clone()
                                        }),
                                )
                                .when(overflows, |wrap| {
                                    wrap.child(
                                        div()
                                            .absolute()
                                            .inset_0()
                                            .child(
                                                Scrollbar::vertical(&scroll)
                                                    .id(SharedString::from(format!("{id}-bar")))
                                                    .mode(ScrollbarMode::Always)
                                                    .viewport_from_layout(),
                                            )
                                            .debug_selector({
                                                let name = format!("{id}-scrollbar");
                                                move || name.clone()
                                            }),
                                    )
                                }),
                        )
                        .debug_selector({
                            let name = format!("{id}-popover");
                            move || name.clone()
                        })
                        .tag(format!("{id}-popover"))
                }
            });

        let element = div().child(popover).debug_selector({
            let name = id.to_string();
            move || name.clone()
        });
        let tooltip: SharedString = crate::text::SHORTCUTS_TOOLTIP.into();
        let element = crate::probe::record_control(element, id.to_string(), Some(tooltip.clone()));
        crate::probe::tag_with_tooltip(element, id.to_string(), Some(tooltip))
    }
}
