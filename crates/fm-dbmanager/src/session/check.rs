//! A read-only check of every row against the limits the config gives.
//!
//! Nothing here writes: the database is opened read-only, and every finding
//! goes to the caller's sink the moment it is found, so memory does not grow
//! with the number of violations.

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};

use rusqlite::types::Value;
use rusqlite::{params_from_iter, Connection, ErrorCode};

use super::cell::{Cell, Row};
use super::key::{identity_idents, key_of, key_text};
use super::label::{as_input, fits, identity_hidden, read_value, template};
use super::read::Reader;
use super::sql::{Filter, Select};
use crate::config::{ConfigDiagnostic, ConfigStatus, DiagnosticSeverity, LoadedConfig};
use crate::db::{Database, OpenError};
use crate::model::{resolve, Model, ResolvedField, ResolvedTable};
use crate::rules::{validate, FieldIssue, FieldIssueCode, FieldKind};
use crate::schema::{introspect, Identity, Table};
use crate::value::DbValue;

/// The longest `value` or label text in a [`Violation`], in characters.
const CUT: usize = 60;

/// One thing the check found, in the order the sink receives them.
#[derive(Clone, Debug, PartialEq)]
pub enum Finding {
    /// A resolved-model diagnostic of Error severity. All of them come
    /// before the first `Violation`, in the model's order.
    ConfigError(ConfigDiagnostic),
    Violation(Violation),
}

/// Counts only: the findings themselves went to the sink.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckReport {
    /// Tables and junctions checked.
    pub tables: u32,
    /// Rows read, junction rows included.
    pub rows: u64,
    /// `Finding::ConfigError`s passed to the sink.
    pub config_errors: u64,
    /// `Finding::Violation`s passed to the sink.
    pub violations: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    /// Names the row. Escaped.
    pub object: String,
    /// The field's display name. Escaped, not cut.
    pub field: String,
    pub issue: FieldIssue,
    /// The stored value as text, escaped and at most 60 characters; `None`
    /// when the stored value is NULL.
    pub value: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckError {
    /// `LoadedConfig::location_unknown()`.
    ConfigLocationUnknown,
    /// The config file does not exist (`ConfigStatus::Missing`).
    ConfigMissing(PathBuf),
    /// The config cannot be used; its fail-closed reason.
    ConfigFailClosed(String),
    /// The database could not be opened.
    Open(OpenError),
    /// A database error after opening. Nothing more was checked.
    Interrupted {
        message: String,
        tables_checked: u32,
        tables_total: u32,
    },
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckError::ConfigLocationUnknown => f.write_str(
                "The config location could not be determined, so there are no limits to check.",
            ),
            CheckError::ConfigMissing(p) => write!(
                f,
                "The config file {} does not exist, so there are no limits to check.",
                p.display()
            ),
            CheckError::ConfigFailClosed(reason) => {
                write!(f, "The config cannot be used: {reason}.")
            }
            CheckError::Open(e) => e.fmt(f),
            CheckError::Interrupted {
                message,
                tables_checked,
                tables_total,
            } => write!(
                f,
                "The check stopped after {tables_checked} of {tables_total} tables: {message}"
            ),
        }
    }
}

impl std::error::Error for CheckError {}

/// `text` with `\` -> `\\`, CR -> `\r`, LF -> `\n`, TAB -> `\t`, and any other
/// control character (`char::is_control`) -> `\u{XX}` (lower-case hex, as
/// `char::escape_unicode` writes it). Everything else is unchanged.
#[must_use]
pub fn escape_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\r' => out.push_str("\\r"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.extend(c.escape_unicode()),
            c => out.push(c),
        }
    }
    out
}

/// Escaped, then cut to [`CUT`] characters (longer: the first 59 and `…`).
fn escaped_cut(text: &str) -> String {
    let escaped = escape_text(text);
    if escaped.chars().count() <= CUT {
        return escaped;
    }
    let mut out: String = escaped.chars().take(CUT - 1).collect();
    out.push('…');
    out
}

/// Whether `config` gives limits to check against.
///
/// # Errors
///
/// `ConfigLocationUnknown`, `ConfigMissing` or `ConfigFailClosed`.
pub fn check_config(config: &LoadedConfig) -> Result<(), CheckError> {
    if !config.location_known() {
        return Err(CheckError::ConfigLocationUnknown);
    }
    match config.status() {
        ConfigStatus::Loaded => Ok(()),
        ConfigStatus::Missing => Err(CheckError::ConfigMissing(config.path().to_path_buf())),
        ConfigStatus::FailClosed => Err(CheckError::ConfigFailClosed(
            config
                .fail_closed_reason()
                .unwrap_or("the config is unusable")
                .to_owned(),
        )),
    }
}

/// Checks every row and calls `sink` once per finding, in check order: first
/// the config errors, then the violations. Nothing is collected.
///
/// # Errors
///
/// See [`CheckError`]. Findings already passed to `sink` stay passed; the
/// caller discards them on `Err`.
pub fn check_database(
    database: &Path,
    config: &LoadedConfig,
    sink: &mut dyn FnMut(Finding),
) -> Result<CheckReport, CheckError> {
    check_config(config)?;
    let db = Database::open_read_only(database).map_err(CheckError::Open)?;
    let schema = introspect(&db).map_err(|e| CheckError::Interrupted {
        message: describe(&e),
        tables_checked: 0,
        tables_total: 0,
    })?;
    let model = resolve(&schema, config.report());
    let mut checker = Checker {
        conn: db.conn(),
        model: &model,
        sink,
        report: CheckReport {
            tables: 0,
            rows: 0,
            config_errors: 0,
            violations: 0,
        },
        lookups: HashMap::new(),
    };
    for d in model.diagnostics() {
        if d.severity == DiagnosticSeverity::Error {
            checker.report.config_errors += 1;
            (checker.sink)(Finding::ConfigError(d.clone()));
        }
    }
    let units = units(&model);
    let total = u32::try_from(units.len()).unwrap_or(u32::MAX);
    checker.run(&units).map_err(|e| CheckError::Interrupted {
        message: describe(&e),
        tables_checked: checker.report.tables,
        tables_total: total,
    })?;
    Ok(checker.report)
}

fn describe(e: &rusqlite::Error) -> String {
    match e {
        rusqlite::Error::SqliteFailure(f, _)
            if matches!(f.code, ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) =>
        {
            "the database is in use by another program".to_owned()
        }
        _ => e.to_string(),
    }
}

/// One table or junction to check.
struct Unit<'a> {
    /// The table's schema index.
    index: usize,
    schema: &'a Table,
    /// `Some` for a listed table (it has a label), `None` for a junction.
    table: Option<&'a ResolvedTable>,
    display: &'a str,
    fields: Vec<&'a ResolvedField>,
}

/// Every listed table in model order, then each junction a listed table
/// names, once, in schema order.
fn units(model: &Model) -> Vec<Unit<'_>> {
    let schema = model.schema();
    let mut out: Vec<Unit<'_>> = model
        .tables()
        .map(|t| Unit {
            index: t.schema_index,
            schema: &schema.tables[t.schema_index],
            table: Some(t),
            display: &t.display_name,
            fields: t.fields.iter().collect(),
        })
        .collect();
    let mut junctions: Vec<(usize, &[ResolvedField])> = Vec::new();
    for side in model.tables().flat_map(|t| &t.many_to_many) {
        // A junction that is itself listed was checked as a table.
        if model.table_at(side.junction).is_none()
            && !junctions.iter().any(|(j, _)| *j == side.junction)
        {
            junctions.push((side.junction, &side.link_fields));
        }
    }
    junctions.sort_by_key(|(j, _)| *j);
    for (j, link_fields) in junctions {
        out.push(Unit {
            index: j,
            schema: &schema.tables[j],
            table: None,
            display: &model.facts(j).display_name,
            fields: link_fields
                .iter()
                .filter(|f| f.mode != crate::config::FieldMode::Hidden)
                .collect(),
        });
    }
    out
}

struct Checker<'a, 's> {
    conn: &'a Connection,
    model: &'a Model,
    sink: &'s mut dyn FnMut(Finding),
    report: CheckReport,
    /// The SQL of each foreign key's target lookup, by (table, fk index).
    lookups: HashMap<(usize, usize), String>,
}

impl Checker<'_, '_> {
    fn run(&mut self, units: &[Unit<'_>]) -> rusqlite::Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        for unit in units {
            self.check_unit(unit)?;
            self.report.tables += 1;
        }
        tx.commit()
    }

    fn check_unit(&mut self, unit: &Unit<'_>) -> rusqlite::Result<()> {
        let st = unit.schema;
        // The columns the check reads: fields, label, identity, foreign keys.
        let mut columns: Vec<usize> = unit.fields.iter().map(|f| f.column).collect();
        if let Some(t) = unit.table {
            columns.extend(t.label.columns());
            if let Some(sl) = &t.side_label {
                columns.extend(sl.sides.iter().map(|side| side.column));
            }
        }
        if let Identity::PrimaryKey { columns: pk } = &st.identity {
            columns.extend(pk);
        }
        for f in &unit.fields {
            if let Some(fk) = &f.foreign_key {
                columns.extend(&st.foreign_keys[fk.fk_index].from);
            }
        }
        let mut seen = Vec::new();
        columns.retain(|c| {
            let new = !seen.contains(c);
            seen.push(*c);
            new
        });
        let with_rowid = matches!(st.identity, Identity::Rowid { .. });
        let mut select = Select::new(&st.name);
        select.columns = columns.iter().map(|&c| &st.columns[c].name).collect();
        if let Identity::Rowid { accessor, .. } = &st.identity {
            select.columns.push(accessor);
        }
        select.order = identity_idents(st)
            .into_iter()
            .map(|i| (i, false))
            .collect();
        let q = select.rows();

        let mut stmt = self.conn.prepare(&q.sql)?;
        let n = stmt.column_count();
        let mut rows = stmt.query(params_from_iter(q.params.iter()))?;
        let mut position = 0u64;
        while let Some(r) = rows.next()? {
            position += 1;
            self.report.rows += 1;
            let cells = (0..n)
                .map(|i| r.get_ref(i).map(Cell::from))
                .collect::<Result<Vec<_>, _>>()?;
            let row = Row::new(st.columns.len(), &columns, with_rowid, &cells);
            let mut object: Option<String> = None;
            for field in &unit.fields {
                let issues = self.field_issues(unit, field, &row)?;
                if issues.is_empty() {
                    continue;
                }
                if object.is_none() {
                    object = Some(self.name_row(unit, &row, position)?);
                }
                let object = object.as_ref().expect("named above");
                let cell = row.cell(field.column);
                let value = shown_text(field, cell);
                for issue in issues {
                    self.report.violations += 1;
                    (self.sink)(Finding::Violation(Violation {
                        object: object.clone(),
                        field: escape_text(&field.display_name),
                        issue,
                        value: value.clone(),
                    }));
                }
            }
        }
        Ok(())
    }

    fn field_issues(
        &mut self,
        unit: &Unit<'_>,
        field: &ResolvedField,
        row: &Row,
    ) -> rusqlite::Result<Vec<FieldIssue>> {
        let cell = row.cell(field.column);
        if cell.is_null() {
            return Ok(validate(&field.rule, &DbValue::Null)
                .err()
                .into_iter()
                .flatten()
                .filter(|i| i.code == FieldIssueCode::Required)
                .collect());
        }
        let mut issues = Vec::new();
        // Blob and Any take no type check and no rule; a reference is still checked.
        if !matches!(field.kind, FieldKind::Blob | FieldKind::Any) {
            if fits(field.kind, cell) {
                let (shown, _, _) = read_value(field, cell);
                if let Err(found) = validate(&field.rule, &as_input(field, cell, &shown)) {
                    issues.extend(found);
                }
            } else {
                issues.push(FieldIssue {
                    code: FieldIssueCode::WrongType,
                    message: "The value has the wrong type.".to_owned(),
                    limit: None,
                });
            }
        }
        if let Some(missing) = self.dangling(unit, field, row)? {
            issues.push(missing);
        }
        Ok(issues)
    }

    /// `ReferenceMissing` when the field's foreign key points at no row.
    fn dangling(
        &mut self,
        unit: &Unit<'_>,
        field: &ResolvedField,
        row: &Row,
    ) -> rusqlite::Result<Option<FieldIssue>> {
        let Some(fk) = &field.foreign_key else {
            return Ok(None);
        };
        let from = &unit.schema.foreign_keys[fk.fk_index].from;
        if from.iter().any(|&c| row.cell(c).is_null()) {
            return Ok(None);
        }
        let params: Vec<Value> = from.iter().map(|&c| row.cell(c).param()).collect();
        let model = self.model;
        let sql = self
            .lookups
            .entry((unit.index, fk.fk_index))
            .or_insert_with(|| lookup_sql(model, fk, &params));
        let mut stmt = self.conn.prepare_cached(sql)?;
        let found = stmt.exists(params_from_iter(params.iter()))?;
        if found {
            return Ok(None);
        }
        let target = fk.table_display_name.as_deref().unwrap_or(&fk.table_name);
        Ok(Some(FieldIssue {
            code: FieldIssueCode::ReferenceMissing,
            message: format!("The referenced {target} does not exist."),
            limit: None,
        }))
    }
}

/// The SQL that finds a foreign key's target row.
fn lookup_sql(model: &Model, fk: &crate::model::ResolvedForeignKey, params: &[Value]) -> String {
    let target = &model.schema().tables[fk.table];
    let mut select = Select::new(&target.name);
    select.columns = fk
        .columns
        .iter()
        .map(|&c| &target.columns[c].name)
        .collect();
    select.filters = fk
        .columns
        .iter()
        .zip(params)
        .map(|(&c, v)| Filter::Eq(&target.columns[c].name, v.clone()))
        .collect();
    select.rows().sql
}

/// The stored value as text, escaped and cut; `None` for NULL.
fn shown_text(field: &ResolvedField, cell: &Cell) -> Option<String> {
    let (shown, _, _) = read_value(field, cell);
    let text = match shown {
        DbValue::Null => return None,
        DbValue::Integer(s) | DbValue::Real(s) | DbValue::Text(s) | DbValue::Duration(s) => s,
        DbValue::Blob { size } => format!("binary, {size} bytes"),
    };
    Some(escaped_cut(&text))
}

impl Checker<'_, '_> {
    /// The row's name in a finding; `position` is its 1-based place in the
    /// check's order for the table. A listed junction's row is named by the
    /// two objects it links (two point lookups, only for a row with a finding).
    fn name_row(&self, unit: &Unit<'_>, row: &Row, position: u64) -> rusqlite::Result<String> {
        let display = escape_text(unit.display);
        let key = || key_text(&key_of(unit.schema, row));
        let Some(table) = unit.table else {
            return Ok(format!("{display} #{}", key()));
        };
        let mut label = template(table, row);
        if label.is_empty() && table.side_label.is_some() {
            let reader = Reader {
                conn: self.conn,
                model: self.model,
            };
            label = reader
                .side_labels(table, &[row])?
                .pop()
                .flatten()
                .unwrap_or_default();
        }
        let hidden = identity_hidden(table);
        Ok(match (label.is_empty(), hidden) {
            (false, false) => format!("{display} \"{}\" (#{})", escaped_cut(&label), key()),
            (true, false) => format!("{display} #{}", key()),
            (false, true) => format!("{display} \"{}\" (row {position})", escaped_cut(&label)),
            (true, true) => format!("{display} row {position}"),
        })
    }
}
