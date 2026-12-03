//! The reference editor of an editable foreign-key field: the current label
//! (or "Not set"), **Change…** opening the object picker, and **Clear** for a
//! nullable reference that is set.
//!
//! The picker is a non-modal popover under Change…. Its state and queries are
//! the model's (`open_picker`, `picker_search`, `picker_more`, `pick`,
//! `close_picker`); this module draws them and sends the user's input. The
//! popover is controlled by the model: it is open while the model's picker is
//! open for the field. Its keys (Down and Up between the search input and the
//! rows, Enter, Escape) are handled on the panel, not in `keys.rs`.

use std::rc::Rc;

use fm_dbmanager::session::ObjectKey;
use gpui::prelude::*;
use gpui::{
    div, px, transparent_black, Anchor, AnyElement, App, Context, Entity, FocusHandle,
    Focusable as _, FontWeight, KeyDownEvent, Role, ScrollHandle, SharedString, Subscription,
    Window,
};
use gpui_component::dialog::Cancel;
use gpui_component::input::{Enter, Escape, InputEvent, InputState, MoveDown, MoveUp};
use gpui_component::popover::Popover;
use gpui_component::{h_flex, v_flex, ThemeStyled as _};

use super::values::{Editor, EditorKind, FieldData, FieldInputs, PickerData};
use super::DbmanagerView;
use crate::tools::dbmanager::model::DbmanagerModel;
use crate::tools::dbmanager::text;
use fm_ui::probe::{tag_with_tooltip, Tag as _};
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{FONT_SIZE_MD, RADIUS, REM, SPACE_2};
use fm_ui::widgets::button::tooltip_view;
use fm_ui::widgets::text::{muted, small};
use fm_ui::widgets::{button, icon, skeleton_bar, text_input, IconName};

/// The panel's width.
const WIDTH: f32 = 384.0;
/// A result row's height.
const ROW_HEIGHT: f32 = 32.0;
/// Share of the window height at which the panel stops growing.
const MAX_HEIGHT_SHARE: f32 = 0.6;

/// The picker's view state of one reference field: its search input and the
/// focus handles of its result rows.
pub struct PickerUi {
    search: Entity<InputState>,
    rows: Vec<FocusHandle>,
    scroll: ScrollHandle,
    _subscription: Subscription,
}

impl PickerUi {
    /// The search input of reference field `column`; typing searches through
    /// the model.
    pub fn new(column: &str, window: &mut Window, cx: &mut Context<DbmanagerView>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx));
        let column = column.to_owned();
        let subscription = cx.subscribe_in(
            &search,
            window,
            move |this, s, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    let typed = s.read(cx).value().to_string();
                    this.model.update(cx, |m, cx| {
                        if m.picker()
                            .is_some_and(|p| p.field == column && p.search != typed)
                        {
                            m.picker_search(&typed, cx);
                        }
                    });
                }
            },
        );
        Self {
            search,
            rows: Vec::new(),
            scroll: ScrollHandle::new(),
            _subscription: subscription,
        }
    }

    /// Makes at least `n` row handles.
    pub fn ensure_rows(&mut self, n: usize, cx: &mut Context<DbmanagerView>) {
        while self.rows.len() < n {
            self.rows.push(cx.focus_handle());
        }
    }

    /// Row `n`'s focus handle (tests read it).
    #[cfg(test)]
    #[must_use]
    pub fn row_handle(&self, n: usize) -> Option<FocusHandle> {
        self.rows.get(n).cloned()
    }

    /// The search input's state (tests read it).
    #[cfg(test)]
    #[must_use]
    pub fn search(&self) -> &Entity<InputState> {
        &self.search
    }
}

/// Runs `f` on the model of `entity`'s view.
fn with_model<R>(
    entity: &Entity<DbmanagerView>,
    cx: &mut App,
    f: impl FnOnce(&mut DbmanagerModel, &mut Context<DbmanagerModel>) -> R,
) -> R {
    entity.update(cx, |v, cx| v.model.update(cx, f))
}

/// What the picker's handlers act on.
struct Ctx {
    entity: Entity<DbmanagerView>,
    column: String,
    trigger: FocusHandle,
    search: Entity<InputState>,
    search_focus: FocusHandle,
    rows: Vec<FocusHandle>,
    keys: Vec<ObjectKey>,
    scroll: ScrollHandle,
}

impl Ctx {
    fn is_open(m: &DbmanagerModel, column: &str) -> bool {
        m.picker().is_some_and(|p| p.field == column)
    }

    /// Closes the picker and returns focus to Change….
    fn close(&self, window: &mut Window, cx: &mut App) {
        let was_open = with_model(&self.entity, cx, |m, cx| {
            let open = Self::is_open(m, &self.column);
            if open {
                m.close_picker(cx);
                // Acted on here: focus goes to the trigger now.
                m.take_focus_hint();
            }
            open
        });
        if was_open {
            self.trigger.focus(window, cx);
        }
    }

    /// Picks row `ix`; focus returns to Change….
    fn pick(&self, ix: usize, window: &mut Window, cx: &mut App) {
        let Some(key) = self.keys.get(ix).cloned() else {
            return;
        };
        let was_open = with_model(&self.entity, cx, |m, cx| {
            let open = Self::is_open(m, &self.column);
            if open {
                m.pick(key, cx);
                m.take_focus_hint();
            }
            open
        });
        if was_open {
            self.trigger.focus(window, cx);
        }
    }

    /// The row that has focus.
    fn focused_row(&self, window: &Window) -> Option<usize> {
        self.rows
            .iter()
            .take(self.keys.len())
            .position(|h| h.is_focused(window))
    }

    fn focus_row(&self, ix: usize, window: &mut Window, cx: &mut App) {
        if let Some(h) = self.rows.get(ix) {
            self.scroll.scroll_to_item(ix);
            h.focus(window, cx);
        }
    }

    /// Down, Up and Enter while a row has focus, and Down from the search
    /// input. Returns whether the key was used.
    fn key(&self, key: &str, window: &mut Window, cx: &mut App) -> bool {
        let row = self.focused_row(window);
        let in_search = self.search_focus.is_focused(window);
        match key {
            "down" if in_search && !self.keys.is_empty() => self.focus_row(0, window, cx),
            "down" | "up" if in_search => {}
            "down" => match row {
                Some(i) if i + 1 < self.keys.len() => self.focus_row(i + 1, window, cx),
                Some(_) => {}
                None => return false,
            },
            "up" => match row {
                Some(0) => self.search_focus.focus(window, cx),
                Some(i) => self.focus_row(i - 1, window, cx),
                None => return false,
            },
            "enter" => match row {
                Some(i) => self.pick(i, window, cx),
                None if in_search && !self.keys.is_empty() => self.pick(0, window, cx),
                None => return false,
            },
            _ => return false,
        }
        true
    }
}

/// The reference editor: `shown` (the label or "Not set") with Change… and
/// Clear beside it.
pub fn reference_editor(
    entity: &gpui::Entity<DbmanagerView>,
    f: &FieldData,
    e: &Editor,
    inputs: &FieldInputs,
    shown: AnyElement,
    cx: &App,
) -> AnyElement {
    let EditorKind::Reference {
        clearable,
        choose,
        tooltip,
        ..
    } = &e.kind
    else {
        return shown;
    };
    let (Some(trigger), Some(ui)) = (inputs.trigger(&f.column), inputs.picker(&f.column)) else {
        return shown;
    };
    let name = format!("db-change-{}", f.column);
    let change = button(
        SharedString::from(name.clone()),
        if *choose { text::CHOOSE } else { text::CHANGE },
    )
    .tooltip(tooltip.clone())
    .disabled(e.read_only)
    .track_focus(trigger);
    let tip = change.tooltip_text();
    let ctx = Rc::new(Ctx {
        entity: entity.clone(),
        column: f.column.clone(),
        trigger: trigger.clone(),
        search: ui.search.clone(),
        search_focus: ui.search.read(cx).focus_handle(cx),
        rows: ui.rows.clone(),
        keys: e
            .picker
            .iter()
            .flat_map(|p| p.rows.iter().map(|r| r.key.clone()))
            .collect(),
        scroll: ui.scroll.clone(),
    });
    let data = Rc::new(e.picker.clone());
    let popover = Popover::new(SharedString::from(format!("{name}-popover")))
        .appearance(false)
        .anchor(Anchor::TopLeft)
        .open(e.picker.is_some())
        .track_focus(&ctx.search_focus)
        .trigger(change.into_button(cx))
        .on_open_change({
            let ctx = ctx.clone();
            move |open, window, cx| {
                if *open {
                    let column = ctx.column.clone();
                    with_model(&ctx.entity, cx, |m, cx| m.open_picker(&column, cx));
                    // A fresh search each time it opens.
                    ctx.search
                        .update(cx, |s, cx| s.set_value(String::new(), window, cx));
                } else {
                    ctx.close(window, cx);
                }
            }
        })
        .content({
            let ctx = ctx.clone();
            move |_, window, cx| match &*data {
                Some(d) => panel(&ctx, d, window, cx),
                None => div().into_any_element(),
            }
        });
    let change = tag_with_tooltip(
        div().child(popover).debug_selector({
            let name = name.clone();
            move || name.clone()
        }),
        name,
        tip,
    );
    let clear = clearable.then(|| {
        let (ctx, name) = (ctx.clone(), format!("db-clear-{}", f.column));
        div()
            .child(
                button(SharedString::from(name.clone()), text::CLEAR)
                    .quiet()
                    .tooltip(text::clear_field(&f.display_name))
                    .disabled(e.read_only)
                    .on_click(move |_, window, cx| {
                        let column = ctx.column.clone();
                        with_model(&ctx.entity, cx, |m, cx| m.clear_reference(&column, cx));
                        // The button goes: focus rests on Change….
                        ctx.trigger.focus(window, cx);
                    }),
            )
            .debug_selector({
                let name = name.clone();
                move || name.clone()
            })
            .tag(name)
    });
    h_flex()
        .w_full()
        .gap(px(SPACE_2))
        .items_center()
        .child(div().flex_1().min_w_0().child(shown))
        .child(change)
        .children(clear)
        .into_any_element()
}

/// The open picker: the search input and the results.
#[expect(clippy::too_many_lines, reason = "one panel: rows, states, keys")]
fn panel(ctx: &Rc<Ctx>, d: &PickerData, window: &mut Window, cx: &App) -> AnyElement {
    let p = *palette(cx);
    let max_height = window.viewport_size().height * MAX_HEIGHT_SHARE;
    let rows = d.rows.iter().enumerate().map(|(ix, r)| {
        let handle = ctx.rows[ix].clone();
        let ring = handle.is_focused(window);
        let on_click = ctx.clone();
        let name = format!("db-picker-row-{ix}");
        h_flex()
            .id(SharedString::from(name.clone()))
            .track_focus(&handle)
            .role(Role::ListBoxOption)
            .aria_label(r.label.clone())
            .w_full()
            .flex_none()
            .h(px(ROW_HEIGHT))
            .px(px(SPACE_2))
            .gap(px(SPACE_2))
            .items_center()
            .rounded(px(RADIUS))
            .border_1()
            .border_color(if ring {
                p.focus_ring
            } else {
                transparent_black()
            })
            .text_size(px(FONT_SIZE_MD * REM))
            .cursor_pointer()
            .when(ring, |d| d.bg(p.surface_sunken))
            .when(r.current, |d| d.font_weight(FontWeight::SEMIBOLD))
            .hover(|d| d.bg(p.surface_sunken))
            .tooltip(tooltip_view(r.label.clone().into()))
            .child(div().flex_1().min_w_0().truncate().child(r.label.clone()))
            .child(
                div()
                    .flex_none()
                    .w(px(16.0))
                    .when(r.current, |d| d.child(icon(IconName::Check))),
            )
            .on_click(move |_, window, cx| on_click.pick(ix, window, cx))
            .debug_selector({
                let name = name.clone();
                move || name.clone()
            })
            .tag(name)
    });
    let list = (!d.rows.is_empty()).then(|| {
        v_flex()
            .id("db-picker-list")
            .role(Role::ListBox)
            .aria_label(d.placeholder.clone())
            .track_scroll(&ctx.scroll)
            .min_h_0()
            .overflow_y_scroll()
            .children(rows)
    });
    let skeleton = (d.loading && d.rows.is_empty()).then(|| {
        v_flex()
            .id("db-picker-loading")
            .role(Role::Status)
            .aria_label(text::LOADING_MORE)
            .debug_selector(|| "db-picker-loading".to_string())
            .w_full()
            .gap(px(SPACE_2))
            .p(px(SPACE_2))
            .child(skeleton_bar(0.6, false))
            .child(skeleton_bar(0.4, false))
            .child(muted(text::LOADING_MORE))
    });
    let empty = d.empty.clone().map(|line| {
        div()
            .p(px(SPACE_2))
            .child(muted(line))
            .debug_selector(|| "db-picker-empty".to_string())
    });
    let error = d.error.clone().map(|line| {
        let retry = ctx.clone();
        let more = !d.rows.is_empty();
        v_flex()
            .gap(px(SPACE_2))
            .p(px(SPACE_2))
            .child(small(line))
            .child(
                div()
                    .child(
                        button("db-picker-retry", text::TRY_AGAIN).on_click(move |_, _, cx| {
                            with_model(&retry.entity, cx, |m, cx| {
                                if more {
                                    m.picker_more(cx);
                                } else {
                                    let search =
                                        m.picker().map(|p| p.search.clone()).unwrap_or_default();
                                    m.picker_search(&search, cx);
                                }
                            });
                        }),
                    )
                    .debug_selector(|| "db-picker-retry".to_string())
                    .tag("db-picker-retry"),
            )
            .debug_selector(|| "db-picker-error".to_string())
    });
    let more = d.more.then(|| {
        let more = ctx.clone();
        div()
            .p(px(SPACE_2))
            .child(
                button("db-picker-more", text::SHOW_MORE)
                    .quiet()
                    .busy(d.loading)
                    .on_click(move |_, _, cx| {
                        with_model(&more.entity, cx, DbmanagerModel::picker_more);
                    })
                    .debug_selector("db-picker-more")
                    .tag("db-picker-more"),
            )
            .debug_selector(|| "db-picker-more-slot".to_string())
    });
    let (down, up, enter, escape, cancel, keys) = (
        ctx.clone(),
        ctx.clone(),
        ctx.clone(),
        ctx.clone(),
        ctx.clone(),
        ctx.clone(),
    );
    v_flex()
        .popover_style(cx)
        .bg(p.surface)
        .border_1()
        .border_color(p.border)
        .rounded(px(RADIUS))
        .p(px(SPACE_2))
        .gap(px(SPACE_2))
        .w(px(WIDTH))
        .max_h(max_height)
        .id("db-picker")
        .capture_action(move |_: &MoveDown, window, cx| {
            if down.key("down", window, cx) {
                cx.stop_propagation();
            }
        })
        .capture_action(move |_: &MoveUp, window, cx| {
            if up.key("up", window, cx) {
                cx.stop_propagation();
            }
        })
        .capture_action(move |_: &Enter, window, cx| {
            if enter.key("enter", window, cx) {
                cx.stop_propagation();
            }
        })
        .capture_action(move |_: &Escape, window, cx| {
            escape.close(window, cx);
            cx.stop_propagation();
        })
        .capture_action(move |_: &Cancel, window, cx| {
            cancel.close(window, cx);
            cx.stop_propagation();
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            if keys.key(event.keystroke.key.as_str(), window, cx) {
                window.prevent_default();
                cx.stop_propagation();
            }
        })
        .child(
            div()
                .child(
                    text_input(&ctx.search)
                        .label(d.placeholder.clone())
                        .prefix(div().child(icon(IconName::Search))),
                )
                .debug_selector(|| "db-picker-search".to_string())
                .tag("db-picker-search"),
        )
        .children(list)
        .children(skeleton)
        .children(error)
        .children(empty)
        .children(more)
        .debug_selector(|| "db-picker".to_string())
        .tag("db-picker")
        .into_any_element()
}
