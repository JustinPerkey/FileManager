//! The link-field editors of a many-to-many checklist row (U10): the values
//! stored on the link itself ("Role", "Position"). They appear on linked rows
//! and on staged adds, with the field editors' controls; the model owns the
//! staging, the defaults and the validation. This module reads what a row
//! shows into plain data, keeps the text inputs, and draws both.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use fm_dbmanager::config::{DurationUnit, FieldMode};
use fm_dbmanager::model::FieldView;
use fm_dbmanager::rules::FieldKind;
use fm_dbmanager::session::{FieldValue, ObjectKey};
use fm_dbmanager::value::DbValue;
use gpui::prelude::*;
use gpui::{div, px, App, Entity, Focusable as _, SharedString, Subscription};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::{h_flex, v_flex};

use super::DbmanagerView;
use crate::tools::dbmanager::draft::{EditorInput, Input, LinkStage, StagedLink};
use crate::tools::dbmanager::model::DbmanagerModel;
use crate::tools::dbmanager::text;
use fm_ui::probe::{tag_with_tooltip, Tag as _};
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{SPACE_1, SPACE_2, SPACE_3};
use fm_ui::widgets::button::tooltip_view;
use fm_ui::widgets::text::{body, small, small_muted};
use fm_ui::widgets::{checkbox, icon, select, tabular, tag, text_input, CheckState, IconName};

/// The width of a link field's control.
const CONTROL_WIDTH: f32 = 160.0;

/// The value of the select option "Not set" (no allowed value can be this).
const NOT_SET_VALUE: &str = "\u{0}not-set";

/// How one link field is drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkEditor {
    /// A one-line input (see [`LinkInputs`]).
    Line {
        text: String,
        mono: bool,
    },
    Select {
        options: Vec<(String, String)>,
        selected: Option<String>,
    },
    Check {
        state: CheckState,
        nullable: bool,
    },
    /// No editor here: the value as text.
    Fixed(String),
}

/// One link field of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkField {
    pub column: String,
    pub display_name: String,
    /// "<Field> for <label>".
    pub tooltip: String,
    pub editor: LinkEditor,
    pub edited: bool,
    pub required: bool,
    /// A create-only field of a link that exists.
    pub set_when_linked: bool,
    /// The issue sentences to show now.
    pub issues: Vec<String>,
}

/// The link fields of one row, and the issues of the link itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkRow {
    pub fields: Vec<LinkField>,
    pub issues: Vec<String>,
}

fn plain(value: &DbValue) -> Option<&str> {
    match value {
        DbValue::Integer(s) | DbValue::Real(s) | DbValue::Text(s) | DbValue::Duration(s) => Some(s),
        DbValue::Null | DbValue::Blob { .. } => None,
    }
}

/// A field of a stored link has an editor (create-only ones only on an add).
fn stored_has_editor(view: &FieldView) -> bool {
    view.mode == FieldMode::Editable
        && !matches!(view.kind, FieldKind::Blob | FieldKind::Any)
        && view.foreign_key.is_none()
}

/// The editor state of a stored value.
fn stored_input(view: &FieldView, value: Option<&FieldValue>) -> Input {
    let raw = value.map_or(&DbValue::Null, |v| &v.value);
    if view.kind == FieldKind::Bool {
        return Input::Bool(match raw {
            DbValue::Integer(s) if s == "1" => Some(true),
            DbValue::Integer(s) if s == "0" => Some(false),
            _ => None,
        });
    }
    if view.rule.allowed.is_some() {
        return Input::Choice(plain(raw).map(str::to_owned));
    }
    Input::Text(plain(raw).unwrap_or_default().to_owned())
}

/// A stored value as the user reads it.
fn stored_text(view: &FieldView, value: Option<&FieldValue>) -> String {
    let Some(v) = value else {
        return text::NOT_SET.to_owned();
    };
    if let DbValue::Blob { size } = &v.value {
        return text::bytes(*size);
    }
    if let Some(link) = v.link.as_ref().and_then(|l| l.label.clone()) {
        return link;
    }
    match stored_input(view, value) {
        Input::Bool(Some(true)) => text::YES.to_owned(),
        Input::Bool(Some(false)) => text::NO.to_owned(),
        Input::Bool(None) | Input::Choice(None) | Input::Reference(_) => text::NOT_SET.to_owned(),
        Input::Choice(Some(c)) => view
            .rule
            .allowed
            .iter()
            .flatten()
            .find(|a| plain(&a.value) == Some(c.as_str()))
            .map_or(c, |a| a.label.clone()),
        Input::Text(t) if t.is_empty() => text::NOT_SET.to_owned(),
        Input::Text(t) => t,
    }
}

fn editor_of(view: &FieldView, input: &Input) -> LinkEditor {
    let nullable = view.rule.nullable;
    match input {
        Input::Text(t) => LinkEditor::Line {
            text: t.clone(),
            mono: matches!(
                view.kind,
                FieldKind::Integer | FieldKind::Real | FieldKind::Duration
            ),
        },
        Input::Bool(b) => LinkEditor::Check {
            state: match b {
                Some(true) => CheckState::Checked,
                Some(false) => CheckState::Unchecked,
                None => CheckState::NotSet,
            },
            nullable,
        },
        Input::Choice(c) => {
            let mut options: Vec<(String, String)> = Vec::new();
            if nullable {
                options.push((text::NOT_SET.to_owned(), NOT_SET_VALUE.to_owned()));
            }
            for a in view.rule.allowed.iter().flatten() {
                if let Some(v) = plain(&a.value) {
                    options.push((a.label.clone(), v.to_owned()));
                }
            }
            if let Some(c) = c {
                if !options.iter().any(|(_, v)| v == c) {
                    options.push((text::stored_not_allowed(c), c.clone()));
                }
            }
            let selected = match c {
                Some(c) => Some(c.clone()),
                None => nullable.then(|| NOT_SET_VALUE.to_owned()),
            };
            LinkEditor::Select { options, selected }
        }
        Input::Reference(pick) => LinkEditor::Fixed(pick.as_ref().map_or_else(
            || text::NOT_SET.to_owned(),
            |p| {
                if p.label.is_empty() {
                    text::REFERENCE_UNNAMED.to_owned()
                } else {
                    p.label.clone()
                }
            },
        )),
    }
}

fn message(issue: &fm_dbmanager::rules::FieldIssue, view: Option<&FieldView>) -> String {
    text::issue_message(
        issue,
        &text::IssueContext {
            reference: false,
            link_level: true,
            unit: view.and_then(|v| v.rule.unit).map(DurationUnit::name),
            pattern_help: view.and_then(|v| v.help.as_deref()),
        },
    )
}

/// What one checklist row shows for its link fields. `stored` is the values
/// of the link as stored (`None`: the link is not stored, or they are not
/// known). `None` when the row has nothing to show: not linked or staged, a
/// staged removal, or a relation without link fields.
#[must_use]
pub fn read_row(
    model: &DbmanagerModel,
    relation: &str,
    other: &ObjectKey,
    label: &str,
    views: &[FieldView],
    stored: Option<&[FieldValue]>,
) -> Option<LinkRow> {
    let staged: Option<&StagedLink> = model.staged_link(relation, other);
    let stage = staged.map(StagedLink::stage);
    if staged.is_none() && stored.is_none() {
        return None;
    }
    // The link's own issues show whether or not it has fields to edit.
    let issues: Vec<String> = staged
        .map(|l| l.link_issues().iter().map(|i| message(i, None)).collect())
        .unwrap_or_default();
    if views.is_empty() || stage == Some(LinkStage::Remove) {
        return (!issues.is_empty()).then_some(LinkRow {
            fields: Vec::new(),
            issues,
        });
    }
    let add = stage == Some(LinkStage::Add);
    let mut fields = Vec::new();
    for view in views {
        let value = stored.and_then(|s| s.iter().find(|v| v.column == view.column));
        let input = match staged {
            Some(l) => l.input(&view.column).cloned(),
            None => stored_has_editor(view).then(|| stored_input(view, value)),
        };
        let editor = match &input {
            Some(input) => editor_of(view, input),
            None if add || stored.is_none() => continue,
            None => LinkEditor::Fixed(stored_text(view, value)),
        };
        let fixed = matches!(editor, LinkEditor::Fixed(_));
        fields.push(LinkField {
            column: view.column.clone(),
            display_name: view.display_name.clone(),
            tooltip: text::link_field_label(&view.display_name, label),
            edited: staged.is_some_and(|l| l.changed(&view.column)),
            required: add && !fixed && view.required_on_create,
            set_when_linked: !add && fixed && view.mode == FieldMode::CreateOnly,
            issues: staged
                .map(|l| l.shown_issues(&view.column))
                .unwrap_or_default()
                .iter()
                .map(|i| message(i, Some(view)))
                .collect(),
            editor,
        });
    }
    (!fields.is_empty() || !issues.is_empty()).then_some(LinkRow { fields, issues })
}

/// The line inputs of the link fields, one per (relation, other object,
/// column).
#[derive(Default)]
pub struct LinkInputs {
    map: HashMap<(String, ObjectKey, String), Entry>,
}

struct Entry {
    state: Entity<InputState>,
    /// The text the model last gave this input, so a change it caused is not
    /// sent back.
    shown: Rc<RefCell<String>>,
    _subscriptions: Vec<Subscription>,
}

impl LinkInputs {
    /// Makes the inputs match `wanted` (relation, other, column, text), and
    /// each show the model's text.
    pub fn sync(
        &mut self,
        wanted: &[(String, ObjectKey, String, String)],
        window: &mut gpui::Window,
        cx: &mut gpui::Context<DbmanagerView>,
    ) {
        self.map.retain(|(r, k, c), _| {
            wanted
                .iter()
                .any(|(wr, wk, wc, _)| wr == r && wk == k && wc == c)
        });
        for (relation, key, column, shown_text) in wanted {
            let id = (relation.clone(), key.clone(), column.clone());
            if let Some(e) = self.map.get(&id) {
                if e.state.read(cx).value().as_ref() != shown_text.as_str() {
                    shown_text.clone_into(&mut e.shown.borrow_mut());
                    let text = shown_text.clone();
                    e.state.update(cx, |s, cx| s.set_value(text, window, cx));
                }
                continue;
            }
            let state = cx.new(|cx| InputState::new(window, cx));
            let shown = Rc::new(RefCell::new(shown_text.clone()));
            let text = shown_text.clone();
            state.update(cx, |s, cx| s.set_value(text, window, cx));
            let change = {
                let (relation, key, column, shown) =
                    (relation.clone(), key.clone(), column.clone(), shown.clone());
                cx.subscribe_in(&state, window, move |this, s, event: &InputEvent, _, cx| {
                    if !matches!(event, InputEvent::Change) {
                        return;
                    }
                    let typed = s.read(cx).value().to_string();
                    if *shown.borrow() == typed {
                        return;
                    }
                    typed.clone_into(&mut shown.borrow_mut());
                    this.model.update(cx, |m, cx| {
                        m.edit_link_field(&relation, &key, &column, EditorInput::Text(typed), cx);
                    });
                })
            };
            // Leaving the input shows its issues (`InputEvent::Blur` does not
            // fire reliably; the focus handle's focus-out does).
            let out = {
                let handle = state.read(cx).focus_handle(cx);
                let (relation, key, column) = (relation.clone(), key.clone(), column.clone());
                cx.on_focus_out(&handle, window, move |this, _, _, cx| {
                    this.model.update(cx, |m, cx| {
                        m.blur_link_field(&relation, &key, &column, cx);
                    });
                })
            };
            self.map.insert(
                id,
                Entry {
                    state,
                    shown,
                    _subscriptions: vec![change, out],
                },
            );
        }
    }
}

/// Where a row's elements are named: `db-link-<relation>-<n>`.
pub struct RowId<'a> {
    pub relation: &'a str,
    /// The row's index on the page, or `staged-<n>` off it.
    pub n: &'a str,
}

impl RowId<'_> {
    fn name(&self, rest: &str) -> String {
        format!("db-link-{}-{}-{rest}", self.relation, self.n)
    }
}

fn send(
    entity: &Entity<DbmanagerView>,
    relation: &str,
    other: &ObjectKey,
    column: &str,
    input: EditorInput,
    cx: &mut App,
) {
    entity.update(cx, |v, cx| {
        v.model.update(cx, |m, cx| {
            m.edit_link_field(relation, other, column, input, cx);
            // A pick or a toggle is done: its issues show now.
            m.blur_link_field(relation, other, column, cx);
        });
    });
}

/// The control of one link field.
fn control(
    entity: &Entity<DbmanagerView>,
    id: &RowId<'_>,
    other: &ObjectKey,
    f: &LinkField,
    inputs: &LinkInputs,
    saving: bool,
    name: &str,
) -> gpui::AnyElement {
    let invalid = !f.issues.is_empty();
    match &f.editor {
        LinkEditor::Line { mono, .. } => {
            match inputs
                .map
                .get(&(id.relation.to_owned(), other.clone(), f.column.clone()))
            {
                Some(e) => {
                    let input = text_input(&e.state)
                        .read_only(saving)
                        .invalid(invalid)
                        .label(f.tooltip.clone());
                    let input = if *mono { input.mono() } else { input };
                    tabular(div().w(px(CONTROL_WIDTH)).child(input)).into_any_element()
                }
                None => div().into_any_element(),
            }
        }
        LinkEditor::Select { options, selected } => {
            let (entity, relation, other, column) = (
                entity.clone(),
                id.relation.to_owned(),
                other.clone(),
                f.column.clone(),
            );
            let options = options
                .iter()
                .map(|(t, v)| (SharedString::from(t.clone()), SharedString::from(v.clone())))
                .collect();
            div()
                .w(px(CONTROL_WIDTH))
                .child(
                    select(
                        SharedString::from(format!("db-link-select-{name}")),
                        f.tooltip.clone(),
                        options,
                        selected.clone().map(SharedString::from),
                    )
                    .width(px(CONTROL_WIDTH))
                    .disabled(saving)
                    .on_pick(move |value, _, cx| {
                        let choice = (value.as_ref() != NOT_SET_VALUE).then(|| value.to_string());
                        send(
                            &entity,
                            &relation,
                            &other,
                            &column,
                            EditorInput::Choice(choice),
                            cx,
                        );
                    }),
                )
                .into_any_element()
        }
        LinkEditor::Check { state, nullable } => {
            let (entity, relation, other, column, nullable) = (
                entity.clone(),
                id.relation.to_owned(),
                other.clone(),
                f.column.clone(),
                *nullable,
            );
            div()
                .child(
                    checkbox(
                        SharedString::from(format!("db-link-check-{name}")),
                        f.display_name.clone(),
                        *state,
                    )
                    .disabled(saving)
                    .on_change(move |next, _, cx| {
                        // A field that cannot be null skips "Not set".
                        let value = match (next, nullable) {
                            (CheckState::Checked, _) => Some(true),
                            (CheckState::NotSet, true) => None,
                            _ => Some(false),
                        };
                        send(
                            &entity,
                            &relation,
                            &other,
                            &column,
                            EditorInput::Bool(value),
                            cx,
                        );
                    }),
                )
                .into_any_element()
        }
        LinkEditor::Fixed(value) => div().child(body(value.clone())).into_any_element(),
    }
}

/// One link field: its label, control and tags.
fn field(
    entity: &Entity<DbmanagerView>,
    id: &RowId<'_>,
    other: &ObjectKey,
    f: &LinkField,
    inputs: &LinkInputs,
    saving: bool,
) -> gpui::AnyElement {
    let name = id.name(&f.column);
    let selector = {
        let name = name.clone();
        move || name.clone()
    };
    let control = control(entity, id, other, f, inputs, saving, &name);
    let boxed = div()
        .id(SharedString::from(name.clone()))
        .tooltip(tooltip_view(SharedString::from(f.tooltip.clone())))
        .child(control)
        .debug_selector(selector);
    let boxed = tag_with_tooltip(boxed, name, Some(SharedString::from(f.tooltip.clone())));
    h_flex()
        .items_center()
        .gap(px(SPACE_1))
        .when(!matches!(f.editor, LinkEditor::Check { .. }), |d| {
            d.child(small_muted(f.display_name.clone()))
        })
        .child(boxed)
        .when(f.edited, |d| d.child(tag(text::EDITED, None)))
        .when(f.required, |d| d.child(tag(text::REQUIRED, None)))
        .when(f.set_when_linked, |d| {
            d.child(tag(text::SET_WHEN_LINKED, None))
        })
        .into_any_element()
}

/// The link fields of a row, in the order of the link-field list; they wrap
/// when the sheet is narrow.
#[must_use]
pub fn fields(
    entity: &Entity<DbmanagerView>,
    id: &RowId<'_>,
    other: &ObjectKey,
    row: &LinkRow,
    inputs: &LinkInputs,
    saving: bool,
) -> Option<gpui::AnyElement> {
    (!row.fields.is_empty()).then(|| {
        h_flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(SPACE_3))
            .gap_y(px(SPACE_1))
            .children(
                row.fields
                    .iter()
                    .map(|f| field(entity, id, other, f, inputs, saving)),
            )
            .into_any_element()
    })
}

/// The issues under a row: each field's, then the link's own.
#[must_use]
pub fn issues(id: &RowId<'_>, row: &LinkRow, cx: &App) -> Option<gpui::AnyElement> {
    if row.fields.iter().all(|f| f.issues.is_empty()) && row.issues.is_empty() {
        return None;
    }
    let p = *palette(cx);
    let line = |message: &String| {
        h_flex()
            .gap(px(SPACE_2))
            .items_start()
            .text_color(p.danger)
            .child(icon(IconName::XCircle).text_color(p.danger))
            .child(div().min_w_0().child(small(message.clone())))
    };
    let link_name = id.name("issue");
    Some(
        v_flex()
            .gap(px(SPACE_1))
            .pb(px(SPACE_1))
            .children(row.fields.iter().filter(|f| !f.issues.is_empty()).map(|f| {
                let name = id.name(&format!("{}-issue", f.column));
                v_flex()
                    .gap(px(SPACE_1))
                    .children(f.issues.iter().map(&line))
                    .debug_selector({
                        let name = name.clone();
                        move || name.clone()
                    })
                    .tag(name)
            }))
            .children((!row.issues.is_empty()).then(|| {
                v_flex()
                    .gap(px(SPACE_1))
                    .children(row.issues.iter().map(&line))
                    .debug_selector({
                        let name = link_name.clone();
                        move || name.clone()
                    })
                    .tag(link_name.clone())
            }))
            .into_any_element(),
    )
}
