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
use gpui::{div, px, App, Entity, FocusHandle, Focusable as _, SharedString, Subscription};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::{h_flex, v_flex};

use super::checklist::Section;
use super::editors::hint_row;
use super::field_row::{focus_scope, HelpLabel};
use super::picker::{reference_control, PickerUi, Spec, Target};
use super::reference::{reference_link, underlined};
use super::values::{picker_data, PickerData};
use super::DbmanagerView;
use crate::tools::dbmanager::draft::{
    field_has_editor, stored_input, stored_text, EditorInput, Input, LinkStage, StagedLink,
};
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
    /// A reference (foreign key) set through the object picker.
    Reference(Box<LinkReference>),
    /// No editor here: the value as text.
    Fixed(String),
}

/// A reference link field: its value and its picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkReference {
    /// The picked object's key and label; `None` is "Not set".
    pub value: Option<(ObjectKey, String)>,
    /// The table the reference points to.
    pub table: String,
    /// The label is a link to the object.
    pub navigable: bool,
    /// A nullable reference that is set shows Clear.
    pub clearable: bool,
    /// "Choose\u{2026}" rather than "Change\u{2026}": no object is set.
    pub choose: bool,
    /// The tooltip of Change\u{2026}.
    pub change_tooltip: String,
    pub picker: Option<PickerData>,
}

/// One link field of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkField {
    pub column: String,
    pub display_name: String,
    /// "<Field> for <label>".
    pub tooltip: String,
    /// The config's `tooltip` for the field: help on its label.
    pub help: Option<String>,
    pub editor: LinkEditor,
    pub edited: bool,
    pub required: bool,
    /// A create-only field of a link that exists.
    pub set_when_linked: bool,
    /// The issue sentences to show now.
    pub issues: Vec<String>,
    /// The hint line of a staged row's editable field.
    pub hint: Option<String>,
    /// "n / max" for a staged text field with a length limit.
    pub counter: Option<String>,
    /// "Was: <stored text>" on an edited field of a staged update.
    pub was: Option<String>,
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

/// The hint line and the length counter of a link field: the same words the
/// sheet's field rows show. `typed` is the text in the field's line input.
#[must_use]
pub fn link_hint(view: &FieldView, typed: &str) -> (Option<String>, Option<String>) {
    let hint = text::hint_line(&text::HintParts {
        duration_unit: view.rule.unit.map(DurationUnit::name),
        ..text::HintParts::read(view, true)
    });
    let counter = match (view.kind, view.rule.max_length) {
        (FieldKind::Text, Some(max)) => Some(text::char_counter(
            u32::try_from(typed.chars().count()).unwrap_or(u32::MAX),
            max,
        )),
        _ => None,
    };
    (hint, counter)
}

/// Where a link field's row is: the relation and the other object.
struct RowRef<'a> {
    model: &'a DbmanagerModel,
    relation: &'a str,
    other: &'a ObjectKey,
}

fn editor_of(row: &RowRef<'_>, view: &FieldView, input: &Input) -> LinkEditor {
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
        Input::Reference(pick) => {
            let label = |p: &crate::tools::dbmanager::draft::Pick| {
                if p.label.is_empty() {
                    text::REFERENCE_UNNAMED.to_owned()
                } else {
                    p.label.clone()
                }
            };
            let Some(fk) = view.foreign_key.as_ref() else {
                return LinkEditor::Fixed(
                    pick.as_ref()
                        .map_or_else(|| text::NOT_SET.to_owned(), label),
                );
            };
            let target = row.model.table_view(&fk.table);
            let tooltip_for = if pick.is_none() {
                text::choose_reference_tooltip
            } else {
                text::change_reference_tooltip
            };
            let change_tooltip = tooltip_for(
                target.and_then(|t| t.object_name.as_deref()),
                target.map_or_else(
                    || fk.table_display_name.as_deref().unwrap_or(&fk.table),
                    |t| t.display_name.as_str(),
                ),
            );
            let value = pick.as_ref().map(|p| (p.key.clone(), label(p)));
            LinkEditor::Reference(Box::new(LinkReference {
                clearable: nullable && value.is_some(),
                choose: value.is_none(),
                picker: picker_data(
                    row.model,
                    view,
                    Some((row.relation, row.other)),
                    pick.as_ref().map(|p| &p.key),
                ),
                value,
                table: fk.table.clone(),
                navigable: fk.navigable,
                change_tooltip,
            }))
        }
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
    let issues: Vec<String> =
        staged.map_or_default(|l| l.link_issues().iter().map(|i| message(i, None)).collect());
    if views.is_empty() || stage == Some(LinkStage::Remove) {
        return (!issues.is_empty()).then_some(LinkRow {
            fields: Vec::new(),
            issues,
        });
    }
    let add = stage == Some(LinkStage::Add);
    let row = RowRef {
        model,
        relation,
        other,
    };
    let mut fields = Vec::new();
    for view in views {
        let value = stored.and_then(|s| s.iter().find(|v| v.column == view.column));
        let input = match staged {
            Some(l) => l.input(&view.column).cloned(),
            None => field_has_editor(view, false).then(|| stored_input(view, value)),
        };
        let editor = match &input {
            Some(input) => editor_of(&row, view, input),
            None if add || stored.is_none() => continue,
            None => LinkEditor::Fixed(stored_text(view, value)),
        };
        let fixed = matches!(editor, LinkEditor::Fixed(_));
        // Hints and the counter show on staged rows only.
        let (hint, counter) = if staged.is_some() && !fixed {
            let typed = match &editor {
                LinkEditor::Line { text, .. } => Some(text.as_str()),
                _ => None,
            };
            let (hint, counter) = link_hint(view, typed.unwrap_or_default());
            (hint, counter.filter(|_| typed.is_some()))
        } else {
            (None, None)
        };
        let edited = staged.is_some_and(|l| l.changed(&view.column));
        fields.push(LinkField {
            hint,
            counter,
            column: view.column.clone(),
            display_name: view.display_name.clone(),
            tooltip: text::link_field_label(&view.display_name, label),
            help: view.tooltip.clone(),
            edited,
            was: (stage == Some(LinkStage::Update) && edited)
                .then(|| text::was_value(&stored_text(view, value))),
            required: add && !fixed && view.required_on_create,
            set_when_linked: !add && fixed && view.mode == FieldMode::CreateOnly,
            issues: staged
                .map_or_default(|l| l.shown_issues(&view.column))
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
    /// A trigger and a picker per reference link field.
    refs: HashMap<(String, ObjectKey, String), RefEntry>,
    /// A focus handle (not a Tab stop) per link field with help: its label
    /// shows the focus tip while focus is inside the field's control.
    help: HashMap<(String, ObjectKey, String), HelpFocus>,
}

/// The Change\u{2026} button's focus handle and the picker of a reference link
/// field.
struct RefEntry {
    trigger: FocusHandle,
    ui: PickerUi,
}

/// A link field's help focus handle and the subscriptions that redraw the
/// view when focus moves in or out of the field.
struct HelpFocus {
    handle: FocusHandle,
    _subscriptions: [Subscription; 3],
}

struct Entry {
    state: Entity<InputState>,
    /// The text the model last gave this input, so a change it caused is not
    /// sent back.
    shown: Rc<RefCell<String>>,
    _subscriptions: Vec<Subscription>,
}

impl LinkInputs {
    /// A trigger and a picker for each of `wanted` (relation, other, field,
    /// result rows), and no others.
    pub fn sync_refs(
        &mut self,
        wanted: &[(String, ObjectKey, String, usize)],
        window: &mut gpui::Window,
        cx: &mut gpui::Context<DbmanagerView>,
    ) {
        self.refs.retain(|(r, k, c), _| {
            wanted
                .iter()
                .any(|(wr, wk, wc, _)| wr == r && wk == k && wc == c)
        });
        for (relation, key, field, rows) in wanted {
            let id = (relation.clone(), key.clone(), field.clone());
            let entry = self.refs.entry(id).or_insert_with(|| RefEntry {
                trigger: cx.focus_handle(),
                ui: PickerUi::new(Target::link(relation, key, field), window, cx),
            });
            entry.ui.ensure_rows(*rows, cx);
        }
    }

    /// The focus handle of a link field with help.
    fn help_focus(&self, relation: &str, other: &ObjectKey, field: &str) -> Option<&FocusHandle> {
        self.help
            .get(&(relation.to_owned(), other.clone(), field.to_owned()))
            .map(|h| &h.handle)
    }

    /// A focus handle for each link field with help in `sections`, and none
    /// for the others.
    pub fn sync_help(
        &mut self,
        sections: &[Section],
        window: &mut gpui::Window,
        cx: &mut gpui::Context<DbmanagerView>,
    ) {
        let mut wanted = Vec::new();
        for s in sections {
            let rows = s.rows.iter().map(|r| (&r.key, &r.link));
            let staged = s.off_page.iter().map(|r| (&r.key, &r.link));
            for (key, link) in rows.chain(staged) {
                for f in link.iter().flat_map(|l| &l.fields) {
                    if f.help.is_some() {
                        wanted.push((s.relation.clone(), key.clone(), f.column.clone()));
                    }
                }
            }
        }
        self.help.retain(|id, _| wanted.contains(id));
        for id in wanted {
            if self.help.contains_key(&id) {
                continue;
            }
            let handle = cx.focus_handle();
            let subscriptions = [
                cx.on_focus_in(&handle, window, |_, _, cx| cx.notify()),
                cx.on_focus_out(&handle, window, |_, _, _, cx| cx.notify()),
                // A click on blank space focuses the wrapper itself: focus
                // goes on to the root, as for any blank space.
                cx.on_focus(&handle, window, |this, window, cx| {
                    this.focus.clone().focus(window, cx);
                }),
            ];
            self.help.insert(
                id,
                HelpFocus {
                    handle,
                    _subscriptions: subscriptions,
                },
            );
        }
    }

    /// How many link fields have a help focus handle (tests).
    #[cfg(test)]
    pub(super) fn help_len(&self) -> usize {
        self.help.len()
    }

    /// The Change\u{2026} button's focus handle of a reference link field.
    #[must_use]
    pub fn trigger(&self, relation: &str, other: &ObjectKey, field: &str) -> Option<&FocusHandle> {
        self.refs
            .get(&(relation.to_owned(), other.clone(), field.to_owned()))
            .map(|e| &e.trigger)
    }

    /// The picker of a reference link field (tests read it).
    #[must_use]
    pub fn picker(&self, relation: &str, other: &ObjectKey, field: &str) -> Option<&PickerUi> {
        self.refs
            .get(&(relation.to_owned(), other.clone(), field.to_owned()))
            .map(|e| &e.ui)
    }

    /// Focus is inside some link picker's popover.
    #[must_use]
    pub fn picker_has_focus(&self, window: &gpui::Window, cx: &App) -> bool {
        self.refs.values().any(|e| e.ui.has_focus(window, cx))
    }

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
#[expect(clippy::too_many_arguments, reason = "one control's inputs")]
fn control(
    entity: &Entity<DbmanagerView>,
    id: &RowId<'_>,
    other: &ObjectKey,
    f: &LinkField,
    inputs: &LinkInputs,
    saving: bool,
    name: &str,
    cx: &App,
) -> gpui::AnyElement {
    let invalid = !f.issues.is_empty();
    match &f.editor {
        LinkEditor::Reference(r) => reference(entity, id, other, f, r, inputs, saving, name, cx),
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

/// A reference link field: the label as a link to the object (or "Not set"),
/// Change\u{2026} or Choose\u{2026}, and Clear. Change\u{2026} is the field's control
/// and carries its tag.
#[expect(clippy::too_many_arguments, reason = "one control's inputs")]
fn reference(
    entity: &Entity<DbmanagerView>,
    id: &RowId<'_>,
    other: &ObjectKey,
    f: &LinkField,
    r: &LinkReference,
    inputs: &LinkInputs,
    saving: bool,
    name: &str,
    cx: &App,
) -> gpui::AnyElement {
    let shown = match &r.value {
        None => div()
            .w(px(CONTROL_WIDTH))
            .min_w_0()
            .truncate()
            .child(body(text::NOT_SET))
            .into_any_element(),
        Some((_, label)) if !r.navigable => div()
            .w(px(CONTROL_WIDTH))
            .min_w_0()
            .truncate()
            .child(body(label.clone()))
            .into_any_element(),
        Some((key, label)) => {
            let follow = format!("{name}-follow");
            let (entity, table, key) = (entity.clone(), r.table.clone(), key.clone());
            let box_name = format!("{follow}-box");
            div()
                .w(px(CONTROL_WIDTH))
                .min_w_0()
                .debug_selector(move || box_name.clone())
                .child(underlined(
                    reference_link(
                        SharedString::from(follow.clone()),
                        label.clone(),
                        f.tooltip.clone(),
                    )
                    .shrink()
                    .disabled(saving)
                    .reason(saving.then_some(text::REASON_SAVING))
                    .debug_selector(follow.clone())
                    .on_click(move |_, _, cx| {
                        let (table, key) = (table.clone(), key.clone());
                        entity.update(cx, |v, cx| {
                            v.model.update(cx, |m, cx| m.open_object(&table, key, cx));
                        });
                    })
                    .tag(follow),
                ))
                .into_any_element()
        }
    };
    let (Some(trigger), Some(ui)) = (
        inputs.trigger(id.relation, other, &f.column),
        inputs.picker(id.relation, other, &f.column),
    ) else {
        return shown;
    };
    let spec = Spec {
        target: Target::link(id.relation, other, &f.column),
        name: name.to_owned(),
        clear_tip: text::clear_field(&f.display_name),
        trigger,
        ui,
        choose: r.choose,
        clearable: r.clearable,
        read_only: saving,
        tooltip: r.change_tooltip.clone(),
        picker: r.picker.clone(),
        wide: false,
    };
    reference_control(entity, &spec, &format!("{name}-clear"), shown, cx)
}

/// The plain label of a link field with no help, tagged `id` as a help
/// label is.
fn label_tagged(label: impl IntoElement, id: String) -> impl IntoElement {
    div().child(label).tag(id)
}

/// One link field: its label, control and tags.
fn field(
    entity: &Entity<DbmanagerView>,
    id: &RowId<'_>,
    other: &ObjectKey,
    f: &LinkField,
    inputs: &LinkInputs,
    saving: bool,
    cx: &App,
) -> gpui::AnyElement {
    let name = id.name(&f.column);
    let selector = {
        let name = name.clone();
        move || name.clone()
    };
    let control = control(entity, id, other, f, inputs, saving, &name, cx);
    let focus = f
        .help
        .as_ref()
        .and_then(|_| inputs.help_focus(id.relation, other, &f.column));
    let is_check = matches!(f.editor, LinkEditor::Check { .. });
    let boxed = if matches!(f.editor, LinkEditor::Reference(_)) {
        // Change\u{2026} inside carries the tag and the tooltip.
        control
    } else if let (true, Some(help), Some(focus)) = (is_check, &f.help, &focus) {
        // No label of its own: the box says what the field is and what it
        // means, in two lines.
        let both = SharedString::from(format!("{}\n{help}", f.tooltip));
        HelpLabel::new(name.clone(), control, help.clone(), focus)
            .boxed(both)
            .into_any_element()
    } else {
        let boxed = div()
            .id(SharedString::from(name.clone()))
            .tooltip(tooltip_view(SharedString::from(f.tooltip.clone())))
            .child(control)
            .debug_selector(selector);
        tag_with_tooltip(
            boxed,
            name.clone(),
            Some(SharedString::from(f.tooltip.clone())),
        )
        .into_any_element()
    };
    let boxed = match &focus {
        Some(focus) => focus_scope(focus).child(boxed).into_any_element(),
        None => boxed,
    };
    h_flex()
        .items_center()
        .gap(px(SPACE_1))
        .when(!is_check, |d| {
            let label = small_muted(f.display_name.clone());
            d.child(if let (Some(help), Some(focus)) = (&f.help, &focus) {
                HelpLabel::new(format!("{name}-label"), label, help.clone(), focus)
                    .into_any_element()
            } else {
                label_tagged(label, format!("{name}-label")).into_any_element()
            })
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
    cx: &App,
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
                    .map(|f| field(entity, id, other, f, inputs, saving, cx)),
            )
            .into_any_element()
    })
}

/// The hint and counter lines of a staged row's fields: the field's name,
/// its hint and the length counter. They are not focusable.
#[must_use]
pub fn hints(id: &RowId<'_>, row: &LinkRow) -> Option<gpui::AnyElement> {
    let lines: Vec<&LinkField> = row
        .fields
        .iter()
        .filter(|f| f.was.is_some() || f.hint.is_some() || f.counter.is_some())
        .collect();
    if lines.is_empty() {
        return None;
    }
    Some(
        v_flex()
            .gap(px(SPACE_1))
            .pb(px(SPACE_1))
            .children(lines.into_iter().map(|f| {
                let name = id.name(&format!("{}-hint", f.column));
                h_flex()
                    .w_full()
                    .items_start()
                    .gap(px(SPACE_1))
                    .child(div().flex_none().child(small(f.display_name.clone())))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .children(f.was.clone().map(small_muted))
                            .children(hint_row(f.hint.as_ref(), f.counter.as_ref())),
                    )
                    .debug_selector({
                        let name = name.clone();
                        move || name.clone()
                    })
                    .tag(name)
            }))
            .into_any_element(),
    )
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
