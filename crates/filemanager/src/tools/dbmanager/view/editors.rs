//! The editors of an editable field: they replace the read-only value in the
//! field's row and send the user's input to the model's draft. Nothing is
//! validated or converted here.

use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Entity, KeyDownEvent, SharedString, Styled};
use gpui_component::{h_flex, v_flex};

use super::values::{Editor, EditorKind, FieldData, FieldInput, FieldInputs, NOT_SET_VALUE};
use super::DbmanagerView;
use crate::tools::dbmanager::draft::EditorInput;
use crate::tools::dbmanager::text;
use fm_ui::probe::Tag as _;
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{FONT_SIZE_SM, REM, SPACE_1, SPACE_2};
use fm_ui::widgets::text::{small, small_muted};
use fm_ui::widgets::{
    button, checkbox, icon, select, tabular, text_area, text_input, CheckState, IconName,
};

/// The key context of an editor's row part (it carries the Escape handler).
const CONTEXT: &str = "DbEditor";

/// Sends `input` for `column` to the model.
fn send(entity: &Entity<DbmanagerView>, column: &str, input: EditorInput, cx: &mut App) {
    entity.update(cx, |v, cx| {
        v.model.update(cx, |m, cx| m.edit(column, input, cx));
    });
}

/// The editor of `f`, with its Clear button when it has one. Escape in a
/// changed field puts the stored value back.
pub fn editor(
    entity: &Entity<DbmanagerView>,
    f: &FieldData,
    e: &Editor,
    inputs: &FieldInputs,
) -> AnyElement {
    let (revert, column) = (entity.clone(), f.column.clone());
    let wide = matches!(e.kind, EditorKind::Line { .. } | EditorKind::Area);
    h_flex()
        .w_full()
        .gap(px(SPACE_2))
        .items_center()
        .key_context(CONTEXT)
        .on_key_down(move |event: &KeyDownEvent, _, cx| {
            if event.keystroke.key != "escape" || event.keystroke.modifiers.modified() {
                return;
            }
            let reverted = revert.update(cx, |v, cx| {
                v.model.update(cx, |m, cx| {
                    let changed = m.draft().is_some_and(|d| d.changed(&column));
                    if changed {
                        m.revert_field(&column, cx);
                    }
                    changed
                })
            });
            if reverted {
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
            Some(FieldInput::Area(s)) => div()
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
        EditorKind::Check {
            state, nullable, ..
        } => {
            let (entity, column, nullable) = (entity.clone(), f.column.clone(), *nullable);
            div()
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
    if hint.is_none() && counter.is_none() {
        return None;
    }
    Some(
        h_flex()
            .w_full()
            .items_start()
            .gap(px(SPACE_2))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .children(hint.cloned().map(small_muted)),
            )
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
                    .child(
                        div()
                            .min_w_0()
                            .text_size(px(FONT_SIZE_SM * REM))
                            .child(small(message.clone())),
                    )
            }))
            .debug_selector({
                let name = name.clone();
                move || name.clone()
            })
            .tag(name)
            .into_any_element(),
    )
}
