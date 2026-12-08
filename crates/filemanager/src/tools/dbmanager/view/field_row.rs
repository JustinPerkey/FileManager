//! One row of the property sheet: label and tags, the value, the hint and the
//! stored-value problem.

use gpui::prelude::*;
use gpui::{div, px, AnyElement, ElementId, Entity, FocusHandle, FontWeight, SharedString};
use gpui_component::{h_flex, v_flex};

use super::editors::{editor, hint_row_tagged, issues};
use super::picker::reference_editor;
use super::reference::{in_value_cell, reference_link, PLAIN_INSET};
use super::values::{Editor, EditorKind, FieldData, FieldInput, FieldInputs, Value};
use super::DbmanagerView;
use crate::tools::dbmanager::text;
use fm_ui::probe::{tag_with_tooltip, Tag as _};
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{FONT_SIZE_MD, FONT_SIZE_SM, REM, SPACE_1, SPACE_2};
use fm_ui::widgets::text::{body, mono, muted, small, small_muted};
use fm_ui::widgets::{
    checkbox, help_tooltip, icon, tabular, tag, text_area, text_input, CheckState, FocusTip,
    IconName,
};

/// Label column width when the sheet is wide enough.
pub const LABEL_WIDTH: f32 = 176.0;
/// The sheet width from which label and value sit side by side.
pub const TWO_COLUMNS_FROM: f32 = 576.0;

/// The label, its tags, the value, the hint and the problem line.
pub fn field_row(
    entity: &Entity<DbmanagerView>,
    f: &FieldData,
    inputs: &FieldInputs,
    two_columns: bool,
    saving: bool,
    created: bool,
    cx: &gpui::App,
) -> impl IntoElement {
    let p = *palette(cx);
    let label = v_flex()
        .gap(px(SPACE_1))
        .min_w_0()
        .when(two_columns, |d| d.w(px(LABEL_WIDTH)).flex_none())
        .child({
            let name = div()
                .text_size(px(FONT_SIZE_MD * REM))
                .font_weight(FontWeight::SEMIBOLD)
                .child(f.display_name.clone());
            match (&f.tooltip, inputs.help_focus(&f.column)) {
                (Some(help), Some(focus)) => HelpLabel::new(
                    SharedString::from(format!("db-field-help-{}", f.column)),
                    name,
                    help,
                    focus,
                )
                .into_any_element(),
                _ => name.into_any_element(),
            }
        })
        .child(
            h_flex()
                .flex_wrap()
                .gap(px(SPACE_1))
                .when(f.read_only_tag, |r| {
                    r.child(tag(text::READ_ONLY, Some(IconName::Lock)))
                })
                .when(f.key_tag, |r| r.child(tag(text::KEY_TAG, None)))
                .when(f.created_tag, |r| {
                    r.child(tag(text::SET_WHEN_CREATED_TAG, None))
                })
                .when(f.required_tag, |r| r.child(tag(text::REQUIRED, None)))
                .when(f.editor.as_ref().is_some_and(|e| e.changed), |r| {
                    r.child(tag(text::EDITED, Some(IconName::Pencil)))
                }),
        )
        .debug_selector({
            let column = f.column.clone();
            move || format!("db-field-label-{column}")
        });
    let value = v_flex()
        .gap(px(SPACE_1))
        .min_w_0()
        .when(two_columns, gpui::Styled::flex_1)
        .w_full()
        .when_some(inputs.help_focus(&f.column), |d, focus| {
            // Tracks focus for the label's tip; not a Tab stop.
            d.track_focus(focus)
        })
        .child(match &f.editor {
            Some(e) => match &e.kind {
                EditorKind::Reference { staged, .. } => {
                    // The staged label once changed, else the stored value
                    // (a link to follow, "Not set").
                    let shown = match (e.changed, staged) {
                        (false, _) => value(entity, f, inputs, saving),
                        // The create form shows the new label alone.
                        (true, Some(label)) if created => {
                            plain(&f.column, body(label.clone()).into_any_element())
                        }
                        (true, None) if created => {
                            plain(&f.column, muted(text::NOT_SET).into_any_element())
                        }
                        (true, staged) => plain(&f.column, old_to_new(f, staged.as_deref(), cx)),
                    };
                    reference_editor(entity, f, e, inputs, shown, cx)
                }
                _ => editor(entity, f, e, inputs),
            },
            None => value(entity, f, inputs, saving),
        })
        .children(match &f.editor {
            Some(e) => editor_hint_row(f, e),
            None => plain_hint(f),
        })
        .children(f.editor.as_ref().and_then(|e| issues(f, e, cx)))
        .children(f.problem.clone().map(|line| {
            h_flex()
                .gap(px(SPACE_2))
                .items_start()
                .child(icon(IconName::AlertTriangle).text_color(p.warn))
                .child(
                    div()
                        .min_w_0()
                        .text_size(px(FONT_SIZE_SM * REM))
                        .child(small(line)),
                )
        }))
        .debug_selector({
            let column = f.column.clone();
            move || format!("db-field-value-{column}")
        });
    let column = f.column.clone();
    let row = if two_columns {
        h_flex().items_start().gap(px(SPACE_2))
    } else {
        v_flex().gap(px(SPACE_1))
    };
    row.w_full()
        .child(label)
        .child(value)
        .debug_selector(move || format!("db-field-{column}"))
        .tag(format!("db-field-{}", f.column))
}

/// The hint under a value with no editor, tagged `db-hint-<column>`.
fn plain_hint(f: &FieldData) -> Option<AnyElement> {
    f.hint.clone().map(|h| {
        div()
            .child(small_muted(h))
            .debug_selector({
                let name = format!("db-hint-{}", f.column);
                move || name.clone()
            })
            .into_any_element()
    })
}

/// The hint under an editor. A select or checkbox the database fills in says
/// so ("Database default"), ahead of the other hints; the text is tagged
/// `db-default-cue-<column>`.
fn editor_hint_row(f: &FieldData, e: &Editor) -> Option<AnyElement> {
    if !e.database_default {
        return hint_row_tagged(f.hint.as_ref(), e.counter.as_ref(), None);
    }
    let cue = f.hint.as_ref().map_or_else(
        || text::DATABASE_DEFAULT.to_owned(),
        |h| format!("{}{}{h}", text::DATABASE_DEFAULT, text::HINT_SEPARATOR),
    );
    hint_row_tagged(
        Some(&cue),
        e.counter.as_ref(),
        Some(format!("db-default-cue-{}", f.column)),
    )
}

/// A div that tracks `focus` (not a Tab stop) so a label can tell that focus
/// is inside it. A click on its empty space focuses it; the subscription made
/// with the handle (`on_focus`) moves that focus on to the view's root, as a
/// click on any other blank space does, so it shows no tip.
pub fn focus_scope(focus: &FocusHandle) -> gpui::Div {
    div().track_focus(focus)
}

/// Something that carries a field's help: its text, or its control (a
/// checkbox link field's box). Hover shows `tooltip`; while focus is anywhere
/// in the field (`focus`) the help floats above it as a focus tip instead, so
/// the text is never shown twice.
#[derive(IntoElement)]
pub struct HelpLabel {
    id: SharedString,
    content: AnyElement,
    tooltip: SharedString,
    tip: SharedString,
    focus: FocusHandle,
    underline: bool,
}

impl HelpLabel {
    /// A label's text with `help`: a dashed `text_muted` underline marks it.
    /// `id` is its id and its tag.
    pub fn new(
        id: impl Into<SharedString>,
        content: impl IntoElement,
        help: impl Into<SharedString>,
        focus: &FocusHandle,
    ) -> Self {
        let help = help.into();
        Self {
            id: id.into(),
            content: content.into_any_element(),
            tooltip: help.clone(),
            tip: help,
            focus: focus.clone(),
            underline: true,
        }
    }

    /// A control with no label of its own: no underline, and `tooltip` (which
    /// may say more than the help) on hover.
    #[must_use]
    pub fn boxed(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = tooltip.into();
        self.underline = false;
        self
    }
}

impl RenderOnce for HelpLabel {
    fn render(self, window: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let p = *palette(cx);
        let focused = self.focus.contains_focused(window, cx);
        let name = self.id.clone();
        // The underline is the content's own 1 px border, taken back by a
        // negative margin so the label is as high as one without help.
        let content = if self.underline {
            div()
                .border_b_1()
                .border_dashed()
                .border_color(p.text_muted)
                .mb(px(-1.0))
                .child(self.content)
        } else {
            div().child(self.content)
        };
        let label = div()
            .id(ElementId::Name(self.id))
            .relative()
            .self_start()
            .debug_selector({
                let name = name.clone();
                move || name.to_string()
            })
            .when(focused, |d| {
                d.child(FocusTip::new(self.tip.clone()).tag(format!("{name}-tip")))
            })
            .when(!focused, |d| d.tooltip(help_tooltip(self.tooltip.clone())))
            .child(content);
        let recorded = (!focused).then(|| self.tooltip.clone());
        tag_with_tooltip(label, name, recorded)
    }
}

/// A plain value: inset to where an input's text starts, tagged
/// `db-value-<column>`.
fn plain(column: &str, content: AnyElement) -> AnyElement {
    let name = format!("db-value-{column}");
    div()
        .pl(px(PLAIN_INSET))
        .min_w_0()
        .child(
            // The text's own box: its left is where the text starts.
            div().min_w_0().child(content).debug_selector({
                let text = format!("db-value-text-{column}");
                move || text.clone()
            }),
        )
        .debug_selector({
            let name = name.clone();
            move || name.clone()
        })
        .tag(name)
        .into_any_element()
}

/// A changed reference: the stored value struck, an arrow, the staged one.
fn old_to_new(f: &FieldData, staged: Option<&str>, cx: &gpui::App) -> gpui::AnyElement {
    let p = *palette(cx);
    let struck = |t: String| div().min_w_0().child(muted(t).line_through());
    let old = match &f.value {
        Value::Reference { label, .. } | Value::Label(label) => {
            struck(label.clone()).into_any_element()
        }
        Value::NotSet => muted(text::NOT_SET).into_any_element(),
        Value::Missing(raw) => h_flex()
            .gap(px(SPACE_1))
            .items_baseline()
            .flex_wrap()
            .child(mono(raw.clone()).line_through())
            .child(muted(text::MISSING_OBJECT))
            .into_any_element(),
        Value::Bytes(t) | Value::Automatic(t) => struck(t.clone()).into_any_element(),
        Value::Input { text, .. } => struck(text.clone()).into_any_element(),
        Value::Check(on) => {
            struck(if *on { text::YES } else { text::NO }.to_owned()).into_any_element()
        }
    };
    let was = format!("db-ref-was-{}", f.column);
    let now = format!("db-ref-now-{}", f.column);
    let new = div().min_w_0().child(
        body(staged.map_or_else(|| text::NOT_SET.to_owned(), str::to_owned))
            .font_weight(FontWeight::SEMIBOLD),
    );
    h_flex()
        .flex_wrap()
        .items_center()
        .gap(px(SPACE_1))
        .child(
            div()
                .child(old)
                .debug_selector({
                    let was = was.clone();
                    move || was.clone()
                })
                .tag(was),
        )
        .child(icon(IconName::ArrowRight).text_color(p.text_muted))
        .child(
            div()
                .child(new)
                .debug_selector({
                    let now = now.clone();
                    move || now.clone()
                })
                .tag(now),
        )
        .into_any_element()
}

fn value(
    entity: &Entity<DbmanagerView>,
    f: &FieldData,
    inputs: &FieldInputs,
    saving: bool,
) -> gpui::AnyElement {
    match &f.value {
        Value::Input {
            mono: is_mono,
            multiline,
            ..
        } => match inputs.get(&f.column) {
            Some(FieldInput::Line(s)) => {
                let input = text_input(s).read_only(true).label(f.display_name.clone());
                let input = if *is_mono { input.mono() } else { input };
                tabular(div().w_full().child(input)).into_any_element()
            }
            Some(FieldInput::Area(s)) => {
                let input = text_area(s)
                    .read_only(true)
                    .multiline(if *multiline { 4 } else { 1 })
                    .label(f.display_name.clone());
                super::editors::tab_leaves(div())
                    .w_full()
                    .child(input)
                    .into_any_element()
            }
            None => div().into_any_element(),
        },
        Value::Check(on) => checkbox(
            SharedString::from(format!("db-check-{}", f.column)),
            if *on { text::YES } else { text::NO },
            if *on {
                CheckState::Checked
            } else {
                CheckState::Unchecked
            },
        )
        .into_any_element(),
        Value::Bytes(t) | Value::Label(t) => plain(&f.column, body(t.clone()).into_any_element()),
        Value::NotSet => plain(&f.column, muted(text::NOT_SET).into_any_element()),
        Value::Reference { label, tooltip } => {
            let (entity, column) = (entity.clone(), f.column.clone());
            let name = format!("db-follow-{}", f.column);
            in_value_cell(
                reference_link(
                    SharedString::from(name.clone()),
                    label.clone(),
                    tooltip.clone(),
                )
                // Nothing navigates while a save runs.
                .disabled(saving)
                .reason(saving.then_some(text::REASON_SAVING))
                .debug_selector(name.clone())
                .on_click(move |_, _, cx| {
                    let column = column.clone();
                    entity.update(cx, |v, cx| {
                        v.model.update(cx, |m, cx| m.follow(&column, cx));
                    });
                })
                .tag(name),
            )
            .into_any_element()
        }
        Value::Automatic(t) => plain(&f.column, muted(t.clone()).into_any_element()),
        Value::Missing(raw) => plain(
            &f.column,
            h_flex()
                .gap(px(SPACE_2))
                .items_baseline()
                .child(mono(raw.clone()))
                .child(muted(text::MISSING_OBJECT))
                .into_any_element(),
        ),
    }
}
