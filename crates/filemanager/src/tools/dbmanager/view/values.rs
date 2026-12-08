//! What a loaded object's sheet shows, as plain data read from the model (so
//! building the elements never borrows it), and the read-only inputs that
//! hold the text values.

use std::collections::HashMap;

use fm_dbmanager::config::{DurationUnit, FieldMode, TableMode};
use fm_dbmanager::model::{FieldView, TableView};
use fm_dbmanager::rules::FieldKind;
use fm_dbmanager::session::{ObjectKey, ObjectView, ValueProblem};
use fm_dbmanager::value::DbValue;
use gpui::Subscription;
use gpui::{AppContext as _, Context, Entity, FocusHandle, Window};
use gpui_component::input::{InputEvent, InputState, TextareaState};

use super::picker::PickerUi;
use super::DbmanagerView;
use crate::tools::dbmanager::draft::{Draft, EditorInput, Input, Pick};
use crate::tools::dbmanager::model::{DbmanagerModel, ObjectLoad, Place, PAGE_SIZE};
use crate::tools::dbmanager::text;
use fm_ui::widgets::CheckState;

/// The select value of "Not set" (no allowed value can be this).
pub const NOT_SET_VALUE: &str = "\u{0}not-set";

/// How an editable field is edited.
#[derive(Clone, Debug, PartialEq)]
pub enum EditorKind {
    /// A one-line input (see [`FieldInputs`]).
    Line { mono: bool },
    /// A multi-line input.
    Area,
    /// A select of `(title, value)` options.
    Select {
        options: Vec<(String, String)>,
        selected: Option<String>,
    },
    /// A checkbox; `clearable` shows the Clear button.
    Check {
        state: CheckState,
        nullable: bool,
        clearable: bool,
    },
    /// A reference (foreign key) changed through the object picker.
    Reference {
        /// The staged label once the field is changed (`None`: "Not set").
        staged: Option<String>,
        /// A nullable reference that is set shows Clear.
        clearable: bool,
        /// "Choose\u{2026}" rather than "Change\u{2026}": no object is set.
        choose: bool,
        /// The tooltip of the trigger.
        tooltip: String,
    },
}

/// The editor of one field, read from the model's draft.
#[derive(Clone, Debug, PartialEq)]
pub struct Editor {
    pub kind: EditorKind,
    /// The editor's text (inputs only).
    pub text: String,
    pub changed: bool,
    /// The issue sentences to show now.
    pub issues: Vec<String>,
    /// "n / max" for a text field with a length limit.
    pub counter: Option<String>,
    /// A save runs: the editor is read-only.
    pub read_only: bool,
    /// The open object picker of a reference field.
    pub picker: Option<PickerData>,
    /// The empty input's placeholder: "Database default" when the database
    /// fills the value in (a new object's field with a default it does not
    /// know).
    pub placeholder: Option<&'static str>,
    /// A select or checkbox of a new object, untouched, whose database
    /// default the app does not know: the sheet says the database fills it.
    pub database_default: bool,
}

/// One result row of the object picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerRow {
    pub key: ObjectKey,
    pub label: String,
    /// The field's current reference.
    pub current: bool,
}

/// The open picker of a reference field, read from the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerData {
    /// "Search <table>".
    pub placeholder: String,
    pub rows: Vec<PickerRow>,
    pub loading: bool,
    /// The sentence of a read that failed.
    pub error: Option<String>,
    /// The sentence shown instead of rows: none match, or the table is empty.
    pub empty: Option<String>,
    /// More rows remain to be read.
    pub more: bool,
    /// The search text the model holds.
    pub search: String,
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
    /// A new object's field with no editor: "Set automatically" or its known
    /// default, in muted text.
    Automatic(String),
}

/// One field's row.
#[derive(Clone, Debug, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent tags the row draws"
)]
pub struct FieldData {
    pub column: String,
    pub display_name: String,
    pub read_only_tag: bool,
    pub key_tag: bool,
    pub created_tag: bool,
    /// The field must be filled in to create the object.
    pub required_tag: bool,
    pub value: Value,
    pub hint: Option<String>,
    pub problem: Option<String>,
    /// Set when the field has an editor over the draft; it replaces `value`.
    pub editor: Option<Editor>,
    /// The config's `tooltip`: help shown on the label (hover) and while the
    /// field has focus.
    pub tooltip: Option<String>,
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
    /// The create form: the object is not saved yet.
    pub unsaved: bool,
    pub reason: Option<String>,
    pub fields: Vec<FieldData>,
    pub refs: Vec<RefData>,
}

/// The sheet of the loaded current object; `None` otherwise.
#[must_use]
pub fn read_body(model: &DbmanagerModel) -> Option<Body> {
    if matches!(model.place(), Place::New { .. }) {
        return read_new_body(model);
    }
    let Some(ObjectLoad::Loaded(view)) = model.object() else {
        return None;
    };
    let table = model.table_view(&view.table)?;
    let reason = model.table_read_only_reason(&view.table);
    let editable_table = reason.is_none();
    let mut first_problem = true;
    let draft = model.draft().filter(|d| draft_matches(d, view));
    let saving = model.saving();
    let fields = table
        .fields
        .iter()
        .filter_map(|f| {
            let value = view.fields.iter().find(|v| v.column == f.column)?;
            let editor = draft.and_then(|d| editor_data(model, f, &value.value, d, saving));
            Some(field_data(
                f,
                value,
                editable_table,
                editor,
                &mut first_problem,
            ))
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
                .and_then(|l| l.error.as_ref())
                .map(crate::tools::dbmanager::model::ViewError::copy);
            let more = list.and_then(|l| {
                let left = l.total.saturating_sub(l.items.len() as u64);
                (l.open && left > 0 && !l.items.is_empty())
                    .then(|| u32::try_from(left.min(u64::from(PAGE_SIZE))).unwrap_or(PAGE_SIZE))
            });
            RefData {
                relation: r.relation.clone(),
                title: text::refby_title(&r.table_display_name, &r.via, count),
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
        unsaved: false,
        reason,
        fields,
        refs,
    })
}

/// The draft is of the object `view` shows (not a new object's, and not
/// another object's of the same table), so its edits may be drawn over it.
pub(super) fn draft_matches(draft: &Draft, view: &ObjectView) -> bool {
    draft.table() == view.table && !draft.is_new() && draft.key() == Some(&view.key)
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
    editor: Option<Editor>,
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
    // A stored-value problem stays until the field is edited.
    let edited = editor.as_ref().is_some_and(|e| e.changed);
    let problem = v.problem.filter(|_| !edited).map(|p| {
        text::problem_line(
            p,
            f.kind,
            &raw,
            std::mem::take(first_problem) && editable_table,
        )
    });
    FieldData {
        column: f.column.clone(),
        display_name: f.display_name.clone(),
        read_only_tag: editable_table && f.mode == FieldMode::ReadOnly,
        key_tag: f.is_key,
        created_tag: editable_table && f.mode == FieldMode::CreateOnly,
        required_tag: false,
        value,
        hint: hint(f, editable_table, editor.is_some()),
        problem,
        editor,
        tooltip: f.tooltip.clone(),
    }
}

/// The hint line under field `f`; an editor adds the duration unit. A value
/// without an editor cannot be typed into, so it keeps the config's help and
/// drops the bounds.
fn hint(f: &FieldView, editable_table: bool, editor: bool) -> Option<String> {
    let parts = text::HintParts::read(f, editable_table);
    text::hint_line(&if editor {
        text::HintParts {
            duration_unit: f.rule.unit.map(DurationUnit::name),
            ..parts
        }
    } else {
        text::HintParts {
            min: None,
            max: None,
            max_length: None,
            leave_empty: false,
            ..parts
        }
    })
}

/// The create form of the current `Place::New`: the draft's editors, and the
/// fields without one as "Set automatically" (or their known default).
fn read_new_body(model: &DbmanagerModel) -> Option<Body> {
    let Place::New { table } = model.place() else {
        return None;
    };
    let table = model.table_view(table)?;
    let draft = model
        .draft()
        .filter(|d| d.is_new() && d.table() == table.name)?;
    let saving = model.saving();
    let fields = table
        .fields
        .iter()
        .map(|f| {
            let stored = f.default_value.clone().unwrap_or(DbValue::Null);
            let editor = editor_data(model, f, &stored, draft, saving);
            let value = match (&editor, &f.default_value) {
                (Some(_), _) => Value::NotSet,
                (None, Some(v)) if !matches!(v, DbValue::Null) => {
                    Value::Automatic(default_text(f, v))
                }
                (None, _) => Value::Automatic(text::SET_AUTOMATICALLY.to_owned()),
            };
            FieldData {
                column: f.column.clone(),
                display_name: f.display_name.clone(),
                read_only_tag: false,
                key_tag: f.is_key,
                created_tag: false,
                required_tag: f.required_on_create && editor.is_some(),
                value,
                hint: hint(f, true, editor.is_some()),
                problem: None,
                editor,
                tooltip: f.tooltip.clone(),
            }
        })
        .collect();
    Some(Body {
        eyebrow: table.display_name.clone(),
        title: text::new_title(table.object_name.as_deref()),
        read_only: false,
        lookup: false,
        unsaved: true,
        reason: None,
        fields,
        refs: Vec::new(),
    })
}

/// A known default in the words the read view uses for the same value: Yes
/// or No for a bool, an allowed value's label, else the stored text.
pub(super) fn default_text(f: &FieldView, v: &DbValue) -> String {
    if f.kind == FieldKind::Bool {
        if let DbValue::Integer(n) = v {
            if let Ok(n) = n.trim().parse::<i128>() {
                return if n == 0 { text::NO } else { text::YES }.to_owned();
            }
        }
    }
    f.rule
        .allowed
        .as_ref()
        .and_then(|a| a.iter().find(|a| a.value == *v))
        .map_or_else(|| raw_text(v), |a| a.label.clone())
}

/// The editor of reference field `f` with `pick` staged.
fn reference_kind(model: &DbmanagerModel, f: &FieldView, pick: Option<&Pick>) -> EditorKind {
    let nullable = f.rule.nullable;
    let (tooltip, staged) = match f.foreign_key.as_ref() {
        Some(fk) => {
            let target = model.table_view(&fk.table);
            let tooltip_for = if pick.is_none() {
                text::choose_reference_tooltip
            } else {
                text::change_reference_tooltip
            };
            let tooltip = tooltip_for(
                target.and_then(|t| t.object_name.as_deref()),
                target.map_or_else(
                    || fk.table_display_name.as_deref().unwrap_or(&fk.table),
                    |t| t.display_name.as_str(),
                ),
            );
            let staged = pick.map(|p| {
                if p.label.is_empty() {
                    text::REFERENCE_UNNAMED.to_owned()
                } else {
                    p.label.clone()
                }
            });
            (tooltip, staged)
        }
        None => (String::new(), None),
    };
    EditorKind::Reference {
        clearable: nullable && pick.is_some(),
        choose: pick.is_none(),
        staged,
        tooltip,
    }
}

/// The open picker of the reference field `f`, when it is open.
pub(super) fn picker_data(
    model: &DbmanagerModel,
    f: &FieldView,
    link: Option<(&str, &ObjectKey)>,
    current: Option<&ObjectKey>,
) -> Option<PickerData> {
    let picker = model
        .picker()
        .filter(|p| p.field == f.column && p.link.as_ref().map(|(r, k)| (r.as_str(), k)) == link)?;
    let rows: Vec<PickerRow> = picker
        .items
        .iter()
        .map(|i| PickerRow {
            key: i.key.clone(),
            label: i.label.clone(),
            current: current == Some(&i.key),
        })
        .collect();
    let display = model
        .table_view(&picker.table)
        .map_or_else(|| picker.table.clone(), |t| t.display_name.clone());
    let error = picker
        .error
        .as_ref()
        .map(crate::tools::dbmanager::model::ViewError::copy);
    let empty = (rows.is_empty() && !picker.loading && error.is_none()).then(|| {
        if picker.search.is_empty() {
            text::table_empty(&display)
        } else {
            text::PICKER_NO_MATCH.to_owned()
        }
    });
    Some(PickerData {
        placeholder: text::search_placeholder(&display),
        more: error.is_none() && !rows.is_empty() && (rows.len() as u64) < picker.total,
        rows,
        loading: picker.loading,
        error,
        empty,
        search: picker.search.clone(),
    })
}

/// The editor of `f` over `draft`; `None` when the field has none here
/// (read-only, blob).
fn editor_data(
    model: &DbmanagerModel,
    f: &FieldView,
    stored: &DbValue,
    draft: &Draft,
    saving: bool,
) -> Option<Editor> {
    let input = draft.input(&f.column)?;
    let nullable = f.rule.nullable;
    let (kind, text) = match input {
        Input::Text(t) => {
            let kind = if f.multiline && f.kind == FieldKind::Text {
                EditorKind::Area
            } else {
                EditorKind::Line {
                    mono: matches!(
                        f.kind,
                        FieldKind::Integer | FieldKind::Real | FieldKind::Duration
                    ),
                }
            };
            (kind, t.clone())
        }
        Input::Bool(b) => {
            let state = match b {
                Some(true) => CheckState::Checked,
                Some(false) => CheckState::Unchecked,
                None => CheckState::NotSet,
            };
            (
                EditorKind::Check {
                    state,
                    nullable,
                    clearable: nullable && b.is_some(),
                },
                String::new(),
            )
        }
        Input::Choice(c) => {
            let mut options: Vec<(String, String)> = Vec::new();
            if nullable {
                options.push((text::NOT_SET.to_owned(), NOT_SET_VALUE.to_owned()));
            }
            for a in f.rule.allowed.iter().flatten() {
                options.push((a.label.clone(), raw_text(&a.value)));
            }
            if !matches!(stored, DbValue::Null) {
                let stored = raw_text(stored);
                if !options.iter().any(|(_, value)| *value == stored) {
                    options.push((text::stored_not_allowed(&stored), stored));
                }
            }
            let selected = match c {
                Some(s) => Some(s.clone()),
                None => nullable.then(|| NOT_SET_VALUE.to_owned()),
            };
            (EditorKind::Select { options, selected }, String::new())
        }
        Input::Reference(pick) => (reference_kind(model, f, pick.as_ref()), String::new()),
    };
    let current = match input {
        Input::Reference(Some(p)) => Some(&p.key),
        _ => None,
    };
    let ctx = text::IssueContext {
        reference: f.foreign_key.is_some(),
        link_level: false,
        unit: f.rule.unit.map(DurationUnit::name),
        pattern_help: f.help.as_deref(),
    };
    let counter = match (&kind, f.rule.max_length) {
        (EditorKind::Line { .. } | EditorKind::Area, Some(max)) if f.kind == FieldKind::Text => {
            Some(text::char_counter(
                u32::try_from(text.chars().count()).unwrap_or(u32::MAX),
                max,
            ))
        }
        _ => None,
    };
    let placeholder = (draft.is_new()
        && f.has_default
        && f.default_value.is_none()
        && matches!(kind, EditorKind::Line { .. } | EditorKind::Area))
    .then_some(text::DATABASE_DEFAULT);
    let database_default = draft.is_new()
        && f.has_default
        && f.default_value.is_none()
        && !draft.changed(&f.column)
        && matches!(kind, EditorKind::Select { .. } | EditorKind::Check { .. });
    Some(Editor {
        kind,
        text,
        database_default,
        changed: draft.changed(&f.column),
        issues: draft
            .shown_issues(&f.column)
            .iter()
            .map(|i| text::issue_message(i, &ctx))
            .collect(),
        counter,
        read_only: saving,
        picker: picker_data(model, f, None, current),
        placeholder,
    })
}

/// A read-only input's state.
#[derive(Clone)]
pub enum FieldInput {
    Line(Entity<InputState>),
    Area(Entity<TextareaState>),
}

impl FieldInput {
    /// Shows `placeholder` in the empty input.
    fn set_placeholder(
        &self,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<DbmanagerView>,
    ) {
        match self {
            FieldInput::Line(s) => s.update(cx, |s, cx| {
                s.set_placeholder(placeholder.to_owned(), window, cx);
            }),
            FieldInput::Area(s) => s.update(cx, |s, cx| {
                s.set_placeholder(placeholder.to_owned(), window, cx);
            }),
        }
    }
}

struct Entry {
    input: FieldInput,
    /// The placeholder the input shows now.
    placeholder: String,
    _subscriptions: Vec<Subscription>,
}

/// The inputs of the sheet's text values, by column. An editable field's
/// input holds the draft's text and sends what is typed to the model; the
/// others are read-only.
#[derive(Default)]
pub struct FieldInputs {
    map: HashMap<String, Entry>,
    /// A focus handle per select or checkbox editor: a summary item moves
    /// focus here, then on to the control inside.
    handles: HashMap<String, FocusHandle>,
    /// A reference field's Change\u{2026} button: the model's focus hint and a
    /// summary item move focus here.
    triggers: HashMap<String, FocusHandle>,
    /// A reference field's picker: its search input and row handles.
    pickers: HashMap<String, PickerUi>,
    /// A focus handle per field with help (not a Tab stop), wrapped around
    /// its value area: the label shows the focus tip while focus is inside.
    help: HashMap<String, HelpFocus>,
}

/// The focus handle of a field with help, and the subscriptions that redraw
/// the view when focus moves in or out of the field.
struct HelpFocus {
    handle: FocusHandle,
    _subscriptions: [Subscription; 3],
}

/// What the user typed into `column`: the model's draft takes it when it
/// differs from what the draft holds (a field without an editor ignores it).
fn typed(view: &DbmanagerView, column: &str, text: String, cx: &mut Context<DbmanagerView>) {
    view.model.update(cx, |m, cx| {
        let differs = m
            .draft()
            .and_then(|d| d.input(column))
            .is_some_and(|i| matches!(i, Input::Text(t) if *t != text));
        if differs {
            m.edit(column, EditorInput::Text(text), cx);
        }
    });
}

/// Leaving an input commits it (`InputEvent::Blur` does not fire reliably;
/// the focus handle's focus-out does).
fn focus_out(
    state: &Entity<impl gpui::Focusable>,
    column: &str,
    window: &mut Window,
    cx: &mut Context<DbmanagerView>,
) -> Subscription {
    let handle = state.read(cx).focus_handle(cx);
    let column = column.to_owned();
    cx.on_focus_out(&handle, window, move |this, _, _, cx| {
        left(this, &column, cx);
    })
}

/// The input of `column` lost focus.
fn left(view: &DbmanagerView, column: &str, cx: &mut Context<DbmanagerView>) {
    view.model.update(cx, |m, cx| {
        if m.draft().is_some_and(|d| d.input(column).is_some()) {
            m.blur(column, cx);
        }
    });
}

impl FieldInputs {
    /// The input of `column`.
    #[must_use]
    pub fn get(&self, column: &str) -> Option<&FieldInput> {
        self.map.get(column).map(|e| &e.input)
    }

    /// The focus handle wrapped around the select or checkbox editor of
    /// `column`.
    #[must_use]
    pub fn handle(&self, column: &str) -> Option<&FocusHandle> {
        self.handles.get(column)
    }

    /// The focus handle of field `column`'s value area; only fields with help
    /// have one.
    #[must_use]
    pub fn help_focus(&self, column: &str) -> Option<&FocusHandle> {
        self.help.get(column).map(|h| &h.handle)
    }

    /// The Change\u{2026} button's focus handle of reference field `column`.
    #[must_use]
    pub fn trigger(&self, column: &str) -> Option<&FocusHandle> {
        self.triggers.get(column)
    }

    /// The picker's inputs of reference field `column`.
    #[must_use]
    pub fn picker(&self, column: &str) -> Option<&PickerUi> {
        self.pickers.get(column)
    }

    /// A focus handle per field with help, and none for the others.
    fn sync_help(
        &mut self,
        body: Option<&Body>,
        window: &mut Window,
        cx: &mut Context<DbmanagerView>,
    ) {
        let helped: Vec<&str> = body
            .into_iter()
            .flat_map(|b| &b.fields)
            .filter(|f| f.tooltip.is_some())
            .map(|f| f.column.as_str())
            .collect();
        self.help
            .retain(|column, _| helped.contains(&column.as_str()));
        for column in helped {
            if !self.help.contains_key(column) {
                let handle = cx.focus_handle();
                let subscriptions = [
                    cx.on_focus_in(&handle, window, |_, _, cx| cx.notify()),
                    cx.on_focus_out(&handle, window, |_, _, _, cx| cx.notify()),
                    // A click on blank space focuses the wrapper itself:
                    // focus goes on to the root, as for any blank space.
                    cx.on_focus(&handle, window, |this, window, cx| {
                        this.focus.clone().focus(window, cx);
                    }),
                ];
                self.help.insert(
                    column.to_owned(),
                    HelpFocus {
                        handle,
                        _subscriptions: subscriptions,
                    },
                );
            }
        }
    }

    /// A trigger and a picker per reference editor.
    fn sync_references(
        &mut self,
        body: Option<&Body>,
        window: &mut Window,
        cx: &mut Context<DbmanagerView>,
    ) {
        let references: Vec<(&str, usize)> = body
            .into_iter()
            .flat_map(|b| &b.fields)
            .filter_map(|f| {
                let e = f.editor.as_ref()?;
                matches!(e.kind, EditorKind::Reference { .. }).then(|| {
                    (
                        f.column.as_str(),
                        e.picker.as_ref().map_or(0, |p| p.rows.len()),
                    )
                })
            })
            .collect();
        self.triggers
            .retain(|column, _| references.iter().any(|(c, _)| c == column));
        self.pickers
            .retain(|column, _| references.iter().any(|(c, _)| c == column));
        for (column, rows) in references {
            if !self.triggers.contains_key(column) {
                self.triggers.insert(column.to_owned(), cx.focus_handle());
            }
            let ui = match self.pickers.entry(column.to_owned()) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => e.insert(PickerUi::new(
                    super::picker::Target::field(column),
                    window,
                    cx,
                )),
            };
            ui.ensure_rows(rows, cx);
        }
    }

    /// Makes the inputs match the sheet: one per text value, holding its text
    /// (the draft's, for an editor).
    #[expect(
        clippy::too_many_lines,
        reason = "one pass that makes or updates each kind of input"
    )]
    pub fn sync(
        &mut self,
        body: Option<&Body>,
        window: &mut Window,
        cx: &mut Context<DbmanagerView>,
    ) {
        let wanted: Vec<(&str, &str, bool, &str)> = body
            .into_iter()
            .flat_map(|b| &b.fields)
            .filter_map(|f| match (&f.editor, &f.value) {
                (Some(e), _) => match e.kind {
                    EditorKind::Line { .. } => Some((
                        f.column.as_str(),
                        e.text.as_str(),
                        false,
                        e.placeholder.unwrap_or_default(),
                    )),
                    EditorKind::Area => Some((
                        f.column.as_str(),
                        e.text.as_str(),
                        true,
                        e.placeholder.unwrap_or_default(),
                    )),
                    _ => None,
                },
                (
                    None,
                    Value::Input {
                        text, multiline, ..
                    },
                ) => Some((f.column.as_str(), text.as_str(), *multiline, "")),
                _ => None,
            })
            .collect();
        self.map
            .retain(|column, _| wanted.iter().any(|(c, _, _, _)| c == column));
        let others: Vec<&str> = body
            .into_iter()
            .flat_map(|b| &b.fields)
            .filter(|f| {
                f.editor.as_ref().is_some_and(|e| {
                    matches!(e.kind, EditorKind::Select { .. } | EditorKind::Check { .. })
                })
            })
            .map(|f| f.column.as_str())
            .collect();
        self.sync_references(body, window, cx);
        self.sync_help(body, window, cx);
        self.handles
            .retain(|column, _| others.contains(&column.as_str()));
        for column in others {
            if !self.handles.contains_key(column) {
                self.handles.insert(column.to_owned(), cx.focus_handle());
            }
        }
        for (column, text, multiline, placeholder) in wanted {
            let entry = self.map.get(column).filter(|e| {
                matches!(
                    (&e.input, multiline),
                    (FieldInput::Area(_), true) | (FieldInput::Line(_), false)
                )
            });
            if let Some(e) = entry {
                match &e.input {
                    FieldInput::Line(s) => {
                        if s.read(cx).value() != text {
                            s.update(cx, |s, cx| s.set_value(text.to_owned(), window, cx));
                        }
                    }
                    FieldInput::Area(s) => {
                        if s.read(cx).value() != text {
                            s.update(cx, |s, cx| s.set_value(text.to_owned(), window, cx));
                        }
                    }
                }
                if e.placeholder != placeholder {
                    e.input.set_placeholder(placeholder, window, cx);
                    if let Some(e) = self.map.get_mut(column) {
                        placeholder.clone_into(&mut e.placeholder);
                    }
                }
                continue;
            }
            let name = column.to_owned();
            let (input, subscriptions) = if multiline {
                let s =
                    cx.new(|cx| TextareaState::new(window, cx).placeholder(placeholder.to_owned()));
                s.update(cx, |s, cx| s.set_value(text.to_owned(), window, cx));
                let sub = cx.subscribe_in(&s, window, move |this, s, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        let t = s.read(cx).value().to_string();
                        typed(this, &name, t, cx);
                    }
                });
                let out = focus_out(&s, column, window, cx);
                (FieldInput::Area(s), vec![sub, out])
            } else {
                let s =
                    cx.new(|cx| InputState::new(window, cx).placeholder(placeholder.to_owned()));
                s.update(cx, |s, cx| s.set_value(text.to_owned(), window, cx));
                let sub = cx.subscribe_in(&s, window, move |this, s, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        let t = s.read(cx).value().to_string();
                        typed(this, &name, t, cx);
                    }
                });
                let out = focus_out(&s, column, window, cx);
                (FieldInput::Line(s), vec![sub, out])
            };
            self.map.insert(
                column.to_owned(),
                Entry {
                    input,
                    placeholder: placeholder.to_owned(),
                    _subscriptions: subscriptions,
                },
            );
        }
    }
}
