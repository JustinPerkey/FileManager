//! Labels and field values as the session reads them.

use super::cell::{Cell, Row};
use super::key::key_text;
use super::types::{ObjectKey, ValueProblem};
use crate::model::{ResolvedField, ResolvedLabelPart, ResolvedTable};
use crate::rules::{duration, validate, FieldIssueCode, FieldKind};
use crate::schema::Identity;
use crate::value::DbValue;

/// A cell as label text.
fn text_of(field: Option<&ResolvedField>, cell: &Cell) -> String {
    let kind = field.map(|f| f.kind);
    match cell {
        Cell::Null | Cell::Blob(_) => String::new(),
        Cell::Integer(n) => match (kind, field.and_then(|f| f.rule.unit)) {
            (Some(FieldKind::Bool), _) if *n == 0 || *n == 1 => (*n == 1).to_string(),
            (Some(FieldKind::Duration), Some(unit)) => duration::format(*n, unit),
            _ => n.to_string(),
        },
        Cell::Real(x) => x.to_string(),
        Cell::Text(t) => String::from_utf8_lossy(t).into_owned(),
    }
}

/// The label template filled in for a row; empty when the table has none or
/// every part renders empty.
pub(super) fn template(table: &ResolvedTable, row: &Row) -> String {
    let mut out = String::new();
    for part in &table.label.parts {
        match part {
            ResolvedLabelPart::Literal(s) => out.push_str(s),
            ResolvedLabelPart::Column(c) => {
                out.push_str(&text_of(table.field(*c), row.cell(*c)));
            }
        }
    }
    out
}

/// The table's label for a row, or `"<display name> #<key>"`.
pub(super) fn render(table: &ResolvedTable, key: &ObjectKey, row: &Row) -> String {
    let out = template(table, row);
    if !out.is_empty() {
        out
    } else if identity_hidden(table) {
        table.display_name.clone()
    } else {
        format!("{} #{}", table.display_name, key_text(key))
    }
}

/// What joins the two side labels of a listed junction's row: a space, U+00B7
/// MIDDLE DOT, a space.
pub(super) const SIDE_SEPARATOR: &str = " \u{b7} ";

/// One side's part of a listed junction's label. `label` is the template of
/// the referenced row when it was found; `value` is the junction's relation
/// value as text; `hidden_as` is the side table's display name when the
/// value must not show (the relation column or the side table's identity is
/// hidden). `name` is the side table's display name, which prefixes the key
/// (`<name> #<value>`) when there is no label.
pub(super) fn side_part(
    label: Option<&str>,
    value: &str,
    hidden_as: Option<&str>,
    name: &str,
) -> String {
    match (label.filter(|l| !l.is_empty()), hidden_as) {
        (Some(l), _) => l.to_owned(),
        (None, Some(name)) => name.to_owned(),
        (None, None) => format!("{name} #{value}"),
    }
}

/// The two parts joined by [`SIDE_SEPARATOR`], leaving out a side whose
/// relation column is NULL (`None`); `None` when both are.
pub(super) fn join_sides(parts: [Option<String>; 2]) -> Option<String> {
    let [a, b] = parts;
    match (a, b) {
        (Some(a), Some(b)) => Some(format!("{a}{SIDE_SEPARATOR}{b}")),
        (Some(x), None) | (None, Some(x)) => Some(x),
        (None, None) => None,
    }
}

/// True if any identity column is hidden, so the key must not show in a label.
/// A rowid without an alias column is not a column and cannot be hidden.
pub(super) fn identity_hidden(table: &ResolvedTable) -> bool {
    let hidden = |c: &usize| table.hidden_columns.contains(c);
    match &table.identity {
        Identity::Rowid { alias_column, .. } => alias_column.iter().any(hidden),
        Identity::PrimaryKey { columns } => columns.iter().any(hidden),
    }
}

pub(super) fn fits(kind: FieldKind, cell: &Cell) -> bool {
    match (kind, cell) {
        (_, Cell::Null)
        | (FieldKind::Blob | FieldKind::Any, _)
        | (
            FieldKind::Integer | FieldKind::Bool | FieldKind::Duration | FieldKind::Real,
            Cell::Integer(_),
        )
        | (FieldKind::Text, Cell::Text(_)) => true,
        (FieldKind::Real, Cell::Real(x)) => x.is_finite(),
        _ => false,
    }
}

const BOUND_CODES: [FieldIssueCode; 7] = [
    FieldIssueCode::BelowMin,
    FieldIssueCode::AboveMax,
    FieldIssueCode::TooShort,
    FieldIssueCode::TooLong,
    FieldIssueCode::PatternMismatch,
    FieldIssueCode::NotAllowed,
    FieldIssueCode::Required,
];

/// A stored value in the form `validate` takes.
pub(super) fn as_input(field: &ResolvedField, cell: &Cell, shown: &DbValue) -> DbValue {
    match (field.kind, cell) {
        (FieldKind::Real, Cell::Integer(n)) => DbValue::Real(n.to_string()),
        _ => shown.clone(),
    }
}

/// The value as shown, whether a bool is ticked, and the one problem it has.
pub(super) fn read_value(
    field: &ResolvedField,
    cell: &Cell,
) -> (DbValue, Option<bool>, Option<ValueProblem>) {
    let shown = match (field.kind, cell, field.rule.unit) {
        (FieldKind::Duration, Cell::Integer(n), Some(unit)) => {
            DbValue::Duration(duration::format(*n, unit))
        }
        _ => cell.db_value(),
    };
    let problem = if !fits(field.kind, cell) {
        Some(ValueProblem::WrongType)
    } else if field.kind == FieldKind::Bool
        && matches!(cell, Cell::Integer(n) if *n != 0 && *n != 1)
    {
        Some(ValueProblem::NotBool)
    } else if matches!(
        field.kind,
        FieldKind::Integer
            | FieldKind::Real
            | FieldKind::Text
            | FieldKind::Bool
            | FieldKind::Duration
    ) && validate(&field.rule, &as_input(field, cell, &shown))
        .is_err_and(|issues| issues.iter().any(|i| BOUND_CODES.contains(&i.code)))
    {
        Some(ValueProblem::OutOfBounds)
    } else {
        None
    };
    let checked = match (field.kind, cell, problem) {
        (FieldKind::Bool, Cell::Integer(n), None) => Some(*n == 1),
        _ => None,
    };
    (shown, checked, problem)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_part_prefers_label_then_hidden_name_then_key() {
        assert_eq!(side_part(Some("Okafor"), "2", None, "book"), "Okafor");
        assert_eq!(
            side_part(Some("Okafor"), "2", Some("Author"), "author"),
            "Okafor"
        );
        assert_eq!(side_part(None, "9", None, "book"), "book #9");
        assert_eq!(side_part(Some(""), "9", None, "book"), "book #9");
        assert_eq!(side_part(Some(""), "9", Some("Author"), "author"), "Author");
        assert_eq!(side_part(None, "9", Some("Author"), "author"), "Author");
    }

    #[test]
    fn join_sides_uses_the_separator_and_skips_null_sides() {
        let some = |s: &str| Some(s.to_owned());
        assert_eq!(
            join_sides([some("Harbour"), some("Okafor, Tomas")]).as_deref(),
            Some("Harbour \u{b7} Okafor, Tomas")
        );
        assert_eq!(join_sides([None, some("B")]).as_deref(), Some("B"));
        assert_eq!(join_sides([some("A"), None]).as_deref(), Some("A"));
        assert_eq!(join_sides([None, None]), None);
    }
}
