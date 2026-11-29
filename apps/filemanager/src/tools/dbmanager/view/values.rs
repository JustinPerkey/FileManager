//! What a loaded object's sheet shows, as plain data read from the model (so
//! building the elements never borrows it), and the read-only inputs that
//! hold the text values.
//!
//! Copy that `text.rs` does not have yet (the Key and Set-when-created tag
//! words, the Referenced-by title) is defined here, marked, until the backend
//! implementer moves it.

use std::collections::HashMap;

use fm_dbmanager::config::{FieldMode, TableMode};
use fm_dbmanager::model::{FieldView, TableView};
use fm_dbmanager::rules::FieldKind;
use fm_dbmanager::session::{ObjectKey, ObjectView, ValueProblem};
use fm_dbmanager::value::DbValue;
use gpui::{AppContext as _, Context, Entity, Window};
use gpui_component::input::{InputState, TextareaState};

use super::DbmanagerView;
use crate::tools::dbmanager::model::{DbmanagerModel, ObjectLoad, PAGE_SIZE};
use crate::tools::dbmanager::text;

/// Tag word of a key field (gap: not in `text.rs`).
pub const KEY_TAG: &str = "Key";
/// Tag word of a create-only field (gap: not in `text.rs`).
pub const SET_WHEN_CREATED_TAG: &str = "Set when created";

/// "Books \u{b7} via Author \u{b7} 2" (gap: not in `text.rs`); `None` count is
/// "none".
#[must_use]
pub fn refby_title(table: &str, via: &str, count: u64) -> String {
    let sep = text::HINT_SEPARATOR;
    let count = if count == 0 {
        text::REFERENCED_BY_NONE.to_owned()
    } else {
        count.to_string()
    };
    format!("{table}{sep}via {via}{sep}{count}")
}

/// How one value is drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A read-only input holding `text` (see [`FieldInputs`]).
    Input {
        text: String,
        mono: bool,
        multiline: bool,
    },
    /// A checkbox that does not toggle, and its word.
    Check(bool),
    Bytes(String),
    NotSet,
    /// A followable reference.
    Reference {
        label: String,
        tooltip: String,
    },
    /// A reference that cannot be followed: just the label.
    Label(String),
    /// A stored reference to nothing: the value, "Missing object".
    Missing(String),
}

/// One field's row.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldData {
    pub column: String,
    pub display_name: String,
    pub read_only_tag: bool,
    pub key_tag: bool,
    pub created_tag: bool,
    pub value: Value,
    pub hint: Option<String>,
    pub problem: Option<String>,
}

/// One "Referenced by" entry.
#[derive(Clone, Debug, PartialEq)]
pub struct RefData {
    pub relation: String,
    pub title: String,
    pub count: u64,
    pub open: bool,
    pub table: String,
    pub table_display: String,
    pub items: Vec<(ObjectKey, String)>,
    pub loading: bool,
    /// The sentence of a read that failed.
    pub error: Option<String>,
    /// How many "Show more" adds.
    pub more: Option<u32>,
}

/// A loaded object's sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub eyebrow: String,
    pub title: String,
    pub read_only: bool,
    pub lookup: bool,
    pub reason: Option<String>,
    pub fields: Vec<FieldData>,
    pub refs: Vec<RefData>,
}

/// The sheet of the loaded current object; `None` otherwise.
#[must_use]
pub fn read_body(model: &DbmanagerModel) -> Option<Body> {
    let Some(ObjectLoad::Loaded(view)) = model.object() else {
        return None;
    };
    let table = model.table_view(&view.table)?;
    let reason = model.table_read_only_reason(&view.table);
    let editable_table = reason.is_none();
    let mut first_problem = true;
    let fields = table
        .fields
        .iter()
        .filter_map(|f| {
            let value = view.fields.iter().find(|v| v.column == f.column)?;
            Some(field_data(f, value, editable_table, &mut first_problem))
        })
        .collect();
    let refs = table
        .referenced_by
        .iter()
        .map(|r| {
            let count = view
                .referenced_by
                .iter()
                .find(|c| c.relation == r.relation)
                .map_or(0, |c| c.count);
            let list = model.referenced_by(&r.relation);
            let items: Vec<(ObjectKey, String)> = list.map_or_else(Vec::new, |l| {
                l.items
                    .iter()
                    .map(|i| (i.key.clone(), i.label.clone()))
                    .collect()
            });
            let loading = list.is_some_and(|l| l.loading);
            let error = list
                .is_some_and(|l| l.open && !l.loading && l.items.is_empty())
                .then(|| {
                    model
                        .error()
                        .map(crate::tools::dbmanager::model::ViewError::copy)
                })
                .flatten();
            let more = list.and_then(|l| {
                let left = l.total.saturating_sub(l.items.len() as u64);
                (l.open && left > 0 && !l.items.is_empty())
                    .then(|| u32::try_from(left.min(u64::from(PAGE_SIZE))).unwrap_or(PAGE_SIZE))
            });
            RefData {
                relation: r.relation.clone(),
                title: refby_title(&r.table_display_name, &r.via, count),
                count,
                open: list.is_some_and(|l| l.open),
                table: r.table.clone(),
                table_display: r.table_display_name.clone(),
                items,
                loading,
                error,
                more,
            }
        })
        .collect();
    Some(Body {
        eyebrow: table.display_name.clone(),
        title: title(view, table),
        read_only: reason.is_some() && table.mode != TableMode::Pickable,
        lookup: table.mode == TableMode::Pickable,
        reason,
        fields,
        refs,
    })
}

fn title(view: &ObjectView, table: &TableView) -> String {
    if view.label.is_empty() {
        table.display_name.clone()
    } else {
        view.label.clone()
    }
}

fn raw_text(v: &DbValue) -> String {
    match v {
        DbValue::Integer(s) | DbValue::Real(s) | DbValue::Text(s) | DbValue::Duration(s) => {
            s.clone()
        }
        DbValue::Null => String::new(),
        DbValue::Blob { size } => text::bytes(*size),
    }
}

fn field_data(
    f: &FieldView,
    v: &fm_dbmanager::session::FieldValue,
    editable_table: bool,
    first_problem: &mut bool,
) -> FieldData {
    let raw = raw_text(&v.value);
    let mono_kind = matches!(f.kind, FieldKind::Integer | FieldKind::Real);
    let input = |text: String| Value::Input {
        text,
        mono: mono_kind,
        multiline: f.multiline && f.kind == FieldKind::Text,
    };
    let value = match (&v.value, v.problem) {
        (_, Some(ValueProblem::DanglingReference)) => Value::Missing(raw.clone()),
        (DbValue::Null, _) => Value::NotSet,
        (DbValue::Blob { size }, _) => Value::Bytes(text::bytes(*size)),
        _ if f.kind == FieldKind::Bool && v.checked.is_some() => {
            Value::Check(v.checked == Some(true))
        }
        _ => {
            if let (Some(link), None) = (&v.link, v.problem) {
                match (&link.label, link.navigable && link.key.is_some()) {
                    (Some(label), true) => Value::Reference {
                        label: label.clone(),
                        tooltip: text::open_object_label(
                            label,
                            f.foreign_key
                                .as_ref()
                                .and_then(|k| k.table_display_name.as_deref())
                                .unwrap_or(&link.table),
                        ),
                    },
                    (Some(label), false) => Value::Label(label.clone()),
                    (None, _) => input(raw.clone()),
                }
            } else {
                let label = f
                    .rule
                    .allowed
                    .as_ref()
                    .and_then(|a| a.iter().find(|a| a.value == v.value))
                    .map(|a| a.label.clone());
                input(label.unwrap_or_else(|| raw.clone()))
            }
        }
    };
    let problem = v.problem.map(|p| {
        let mut line = text::problem_message(p, f.kind, &raw);
        if std::mem::take(first_problem) && editable_table {
            line.push(' ');
            line.push_str(text::OTHER_FIELDS_CAN_BE_SAVED);
        }
        line
    });
    FieldData {
        column: f.column.clone(),
        display_name: f.display_name.clone(),
        read_only_tag: editable_table && f.mode == FieldMode::ReadOnly,
        key_tag: f.is_key,
        created_tag: editable_table && f.mode == FieldMode::CreateOnly,
        value,
        hint: hint(f, editable_table),
        problem,
    }
}

/// The hint line: the config's help, then the limits, joined with " \u{b7} ".
fn hint(f: &FieldView, editable_table: bool) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(help) = f.help.as_deref().map(str::trim).filter(|h| !h.is_empty()) {
        parts.push(help.to_owned());
    }
    match (&f.rule.min, &f.rule.max) {
        (Some(min), Some(max)) => parts.push(text::hint_range(min, max)),
        (Some(min), None) => parts.push(text::hint_at_least(min)),
        (None, Some(max)) => parts.push(text::hint_at_most(max)),
        (None, None) => {}
    }
    if let Some(n) = f.rule.max_length {
        parts.push(text::hint_up_to_chars(n));
    }
    let leave_empty = editable_table
        && f.mode == FieldMode::Editable
        && f.rule.nullable
        && f.foreign_key.is_none()
        && !matches!(f.kind, FieldKind::Bool | FieldKind::Blob);
    if leave_empty {
        parts.push(text::HINT_LEAVE_EMPTY.to_owned());
    }
    (!parts.is_empty()).then(|| parts.join(text::HINT_SEPARATOR))
}

/// A read-only input's state.
#[derive(Clone)]
pub enum FieldInput {
    Line(Entity<InputState>),
    Area(Entity<TextareaState>),
}

struct Entry {
    input: FieldInput,
    shown: String,
}

/// The inputs of the sheet's text values, by column.
#[derive(Default)]
pub struct FieldInputs {
    map: HashMap<String, Entry>,
}

impl FieldInputs {
    /// The input of `column`.
    #[must_use]
    pub fn get(&self, column: &str) -> Option<&FieldInput> {
        self.map.get(column).map(|e| &e.input)
    }

    /// Makes the inputs match the sheet: one per text value, holding its text.
    pub fn sync(
        &mut self,
        body: Option<&Body>,
        window: &mut Window,
        cx: &mut Context<DbmanagerView>,
    ) {
        let wanted: Vec<(&str, &str, bool)> = body
            .into_iter()
            .flat_map(|b| &b.fields)
            .filter_map(|f| match &f.value {
                Value::Input {
                    text, multiline, ..
                } => Some((f.column.as_str(), text.as_str(), *multiline)),
                _ => None,
            })
            .collect();
        self.map
            .retain(|column, _| wanted.iter().any(|(c, _, _)| c == column));
        for (column, text, multiline) in wanted {
            let entry = self.map.get_mut(column).filter(|e| {
                matches!(
                    (&e.input, multiline),
                    (FieldInput::Area(_), true) | (FieldInput::Line(_), false)
                )
            });
            if let Some(e) = entry {
                if e.shown != text {
                    match &e.input {
                        FieldInput::Line(s) => {
                            s.update(cx, |s, cx| s.set_value(text.to_owned(), window, cx));
                        }
                        FieldInput::Area(s) => {
                            s.update(cx, |s, cx| s.set_value(text.to_owned(), window, cx));
                        }
                    }
                    text.clone_into(&mut e.shown);
                }
            } else {
                let input = if multiline {
                    let s = cx.new(|cx| TextareaState::new(window, cx));
                    s.update(cx, |s, cx| s.set_value(text.to_owned(), window, cx));
                    FieldInput::Area(s)
                } else {
                    let s = cx.new(|cx| InputState::new(window, cx));
                    s.update(cx, |s, cx| s.set_value(text.to_owned(), window, cx));
                    FieldInput::Line(s)
                };
                self.map.insert(
                    column.to_owned(),
                    Entry {
                        input,
                        shown: text.to_owned(),
                    },
                );
            }
        }
    }
}
