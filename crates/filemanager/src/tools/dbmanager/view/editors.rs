//! The editors of an editable field: they replace the read-only value in the
//! field's row and send the user's input to the model's draft. Nothing is
//! validated or converted here.

use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Entity, KeyDownEvent, SharedString, Styled};
use gpui_component::dialog::Cancel;
use gpui_component::input;
use gpui_component::{h_flex, v_flex};

use super::values::{Editor, EditorKind, FieldData, FieldInput, FieldInputs, NOT_SET_VALUE};
use super::DbmanagerView;
use crate::tools::dbmanager::draft::EditorInput;
use crate::tools::dbmanager::text;
use fm_ui::probe::{tag_with_text, Tag as _};
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{SPACE_1, SPACE_2};
use fm_ui::widgets::text::{small, small_muted};
use fm_ui::widgets::{
    button, checkbox, icon, select, tabular, text_area, text_input, CheckState, IconName,
};

/// The key context of an editor's row part (it carries the Escape handler).
const CONTEXT: &str = "DbEditor";

/// Makes Tab and Shift+Tab in a multi-line field move focus on instead of
/// indenting, so the field is no keyboard trap.
pub fn tab_leaves<E: InteractiveElement>(element: E) -> E {
    element
        .capture_action(|_: &gpui_component::input::IndentInline, window, cx| {
            window.focus_next(cx);
            cx.stop_propagation();
        })
        .capture_action(|_: &gpui_component::input::OutdentInline, window, cx| {
            window.focus_prev(cx);
            cx.stop_propagation();
        })
}

/// Sends `input` for `column` to the model.
fn send(entity: &Entity<DbmanagerView>, column: &str, input: EditorInput, cx: &mut App) {
    entity.update(cx, |v, cx| {
        v.model.update(cx, |m, cx| m.edit(column, input, cx));
    });
}

/// Escape in field `column`: puts the stored value back when the field is
/// changed. Returns whether the field was changed, so the key stops here even
/// while a save runs (the model refuses the revert then).
pub(super) fn escape_revert(entity: &Entity<DbmanagerView>, column: &str, cx: &mut App) -> bool {
    entity.update(cx, |v, cx| {
        v.model.update(cx, |m, cx| {
            let changed = m.draft().is_some_and(|d| d.changed(column));
            if changed {
                m.revert_field(column, cx);
            }
            changed
        })
    })
}

/// The editor of `f`, with its Clear button when it has one. Escape in a
/// changed field puts the stored value back, in one press: the text input's
/// Escape and the select popup's Cancel are caught before they act (the
/// popup still closes), and any other control's Escape is caught when it
/// arrives as a key.
pub fn editor(
    entity: &Entity<DbmanagerView>,
    f: &FieldData,
    e: &Editor,
    inputs: &FieldInputs,
) -> AnyElement {
    let (revert, column) = (entity.clone(), f.column.clone());
    let (input_revert, input_column) = (entity.clone(), f.column.clone());
    let (popup_revert, popup_column) = (entity.clone(), f.column.clone());
    // Set by the popup's Cancel when it reverted: the key then stops here
    // too, as the text input's does.
    let popup_reverted = Rc::new(Cell::new(false));
    let popup_flag = popup_reverted.clone();
    // Whether this Cancel reverted the field (reset by each Cancel).
    let cancel_reverted = Rc::new(Cell::new(false));
    let cancel_flag = cancel_reverted.clone();
    let wide = matches!(e.kind, EditorKind::Line { .. } | EditorKind::Area);
    h_flex()
        .w_full()
        .gap(px(SPACE_2))
        .items_center()
        .key_context(CONTEXT)
        .capture_action(move |_: &input::Escape, _, cx| {
            if escape_revert(&input_revert, &input_column, cx) {
                cx.stop_propagation();
            }
        })
        .capture_action(move |_: &Cancel, _, cx| {
            // Not stopped here: an open select popup closes on this Cancel.
            let reverted = escape_revert(&popup_revert, &popup_column, cx);
            cancel_flag.set(reverted);
            if reverted {
                popup_flag.set(true);
            }
        })
        // A Cancel the popup did not take (it was closed) stops at the field
        // that reverted, as the text input's Escape does.
        .on_action(move |_: &Cancel, _, cx| {
            if !cancel_reverted.get() {
                cx.propagate();
            }
        })
        .on_key_down(move |event: &KeyDownEvent, _, cx| {
            if event.keystroke.key != "escape" || event.keystroke.modifiers.modified() {
                return;
            }
            let was_popup = popup_reverted.take();
            if escape_revert(&revert, &column, cx) || was_popup {
                cx.stop_propagation();
            }
        })
        .child(
            div()
                .when(wide, |d| d.flex_1().min_w_0())
                .when(!wide, Styled::flex_none)
                .child(control(entity, f, e, inputs)),
        )
        .children(clear(entity, f, e))
        .into_any_element()
}

/// The control itself, tagged `db-edit-<field>`.
fn control(
    entity: &Entity<DbmanagerView>,
    f: &FieldData,
    e: &Editor,
    inputs: &FieldInputs,
) -> AnyElement {
    let name = format!("db-edit-{}", f.column);
    let selector = {
        let name = name.clone();
        move || name.clone()
    };
    match &e.kind {
        EditorKind::Line { mono } => match inputs.get(&f.column) {
            Some(FieldInput::Line(s)) => {
                let input = text_input(s)
                    .read_only(e.read_only)
                    .invalid(!e.issues.is_empty())
                    .label(f.display_name.clone());
                let input = if *mono { input.mono() } else { input };
                tabular(div().w_full().child(input))
                    .debug_selector(selector)
                    .tag(name)
                    .into_any_element()
            }
            _ => div().into_any_element(),
        },
        EditorKind::Area => match inputs.get(&f.column) {
            Some(FieldInput::Area(s)) => tab_leaves(div())
                .w_full()
                .child(
                    text_area(s)
                        .read_only(e.read_only)
                        .invalid(!e.issues.is_empty())
                        .multiline(4)
                        .label(f.display_name.clone()),
                )
                .debug_selector(selector)
                .tag(name)
                .into_any_element(),
            _ => div().into_any_element(),
        },
        EditorKind::Select { options, selected } => {
            let on_pick = {
                let (entity, column) = (entity.clone(), f.column.clone());
                move |value: &SharedString, _: &mut gpui::Window, cx: &mut App| {
                    let choice = (value.as_ref() != NOT_SET_VALUE).then(|| value.to_string());
                    send(&entity, &column, EditorInput::Choice(choice), cx);
                }
            };
            let options = options
                .iter()
                .map(|(t, v)| (SharedString::from(t.clone()), SharedString::from(v.clone())))
                .collect();
            div()
                .when_some(
                    inputs.handle(&f.column),
                    gpui::InteractiveElement::track_focus,
                )
                .child(
                    select(
                        SharedString::from(format!("db-select-{}", f.column)),
                        f.display_name.clone(),
                        options,
                        selected.clone().map(SharedString::from),
                    )
                    .disabled(e.read_only)
                    .on_pick(on_pick),
                )
                .debug_selector(selector)
                .tag(name)
                .into_any_element()
        }
        // Drawn by the picker (`picker::reference_editor`), never here.
        EditorKind::Reference { .. } => div().into_any_element(),
        EditorKind::Check {
            state, nullable, ..
        } => {
            let (entity, column, nullable) = (entity.clone(), f.column.clone(), *nullable);
            div()
                .when_some(
                    inputs.handle(&f.column),
                    gpui::InteractiveElement::track_focus,
                )
                .child(
                    checkbox(
                        SharedString::from(format!("db-check-{}", f.column)),
                        f.display_name.clone(),
                        *state,
                    )
                    .disabled(e.read_only)
                    .on_change(move |next, _, cx| {
                        // A field that cannot be null skips "Not set".
                        let value = match (next, nullable) {
                            (CheckState::Checked, _) => Some(true),
                            (CheckState::NotSet, true) => None,
                            _ => Some(false),
                        };
                        send(&entity, &column, EditorInput::Bool(value), cx);
                    }),
                )
                .debug_selector(selector)
                .tag(name)
                .into_any_element()
        }
    }
}

/// A nullable boolean's Clear button, shown while it holds a value.
fn clear(entity: &Entity<DbmanagerView>, f: &FieldData, e: &Editor) -> Option<AnyElement> {
    let EditorKind::Check {
        clearable: true, ..
    } = &e.kind
    else {
        return None;
    };
    let (entity, column) = (entity.clone(), f.column.clone());
    let name = format!("db-clear-{}", f.column);
    let selector = {
        let name = name.clone();
        move || name.clone()
    };
    Some(
        div()
            .child(
                button(SharedString::from(name.clone()), text::CLEAR)
                    .quiet()
                    .tooltip(text::clear_field(&f.display_name))
                    .reason(e.read_only.then_some(text::REASON_SAVING))
                    .disabled(e.read_only)
                    .on_click(move |_, _, cx| {
                        send(&entity, &column, EditorInput::Bool(None), cx);
                    }),
            )
            .debug_selector(selector)
            .tag(name)
            .into_any_element(),
    )
}

/// The hint, with the length counter right of it.
pub fn hint_row(hint: Option<&String>, counter: Option<&String>) -> Option<AnyElement> {
    hint_row_tagged(hint, counter, None)
}

/// `hint_row`, with the hint text tagged `tag_name` (probe tag and debug
/// selector) when it is given.
pub fn hint_row_tagged(
    hint: Option<&String>,
    counter: Option<&String>,
    tag_name: Option<String>,
) -> Option<AnyElement> {
    if hint.is_none() && counter.is_none() {
        return None;
    }
    let text = div()
        .flex_1()
        .min_w_0()
        .children(hint.cloned().map(small_muted));
    let text = match tag_name {
        Some(name) => tag_with_text(
            text.debug_selector({
                let name = name.clone();
                move || name.clone()
            }),
            name,
            hint.cloned().unwrap_or_default(),
        )
        .into_any_element(),
        None => text.into_any_element(),
    };
    Some(
        h_flex()
            .w_full()
            .items_start()
            .gap(px(SPACE_2))
            .child(text)
            .children(
                counter
                    .cloned()
                    .map(|c| tabular(div().flex_none().child(small_muted(c)))),
            )
            .into_any_element(),
    )
}

/// The issues to show under the hint.
pub fn issues(f: &FieldData, e: &Editor, cx: &App) -> Option<AnyElement> {
    if e.issues.is_empty() {
        return None;
    }
    let p = *palette(cx);
    let name = format!("db-issue-{}", f.column);
    Some(
        v_flex()
            .gap(px(SPACE_1))
            .children(e.issues.iter().map(|message| {
                h_flex()
                    .gap(px(SPACE_2))
                    .items_start()
                    .text_color(p.danger)
                    .child(icon(IconName::XCircle).text_color(p.danger))
                    .child(div().min_w_0().child(small(message.clone())))
            }))
            .debug_selector({
                let name = name.clone();
                move || name.clone()
            })
            .tag(name)
            .into_any_element(),
    )
}
