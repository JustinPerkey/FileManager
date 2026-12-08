//! The driver: matches config entries to tables, then resolves modes, fields,
//! relations and tables in dependency order.

use super::fields::{resolve_field, source_hidden, Env, Source, TableCtx};
use super::labels::{display_order, resolve_label, resolve_order, search_columns};
use super::m2m::{build, detect, relation_mode, Junction, Relation};
use super::{
    diag, JunctionFacts, LabelSide, LinkTable, M2mSide, Model, ResolvedField, ResolvedTable,
    ReverseRelation, SideLabel, TableFacts,
};
use crate::config::{
    At, ConfigDiagnostic, ConfigReport, DiagnosticSeverity, FieldEntry, FieldMode, Located,
    RelationMode, TableConfig, TableEntry, TableMode,
};
use crate::schema::{Schema, SkipReason};

/// What a table's mode comes to, once junctions are known.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts about one table, read field by field"
)]
pub(super) struct TableInfo {
    pub mode: TableMode,
    /// Shown as a table of its own (or a pickable one). False for a junction
    /// used as many-to-many unless its entry lists it or its rows carry data,
    /// and for hidden tables.
    pub listed: bool,
    pub read_only_fields: bool,
    pub warn_read_only: bool,
    /// A junction listed because its rows carry data, not by its entry's
    /// `mode`.
    pub listed_by_default: bool,
}

/// A warning for a config entry that names nothing usable in the database.
pub(super) fn unmatched(schema: &Schema, what: &str, name: &str, at: At) -> ConfigDiagnostic {
    let message = match schema
        .skipped
        .iter()
        .find(|s| s.name.eq_ignore_ascii_case(name))
    {
        Some(s) => {
            let kind = match s.reason {
                SkipReason::View => "a view",
                SkipReason::Virtual => "a virtual table",
                SkipReason::Shadow => "a shadow table",
                SkipReason::Internal => "an internal table",
                SkipReason::NoIdentity => "a table with no usable identity",
            };
            format!("{what} `{name}` is {kind}, which is not managed; the entry is ignored")
        }
        None => format!("unknown {what} `{name}`; the entry is ignored"),
    };
    diag(
        DiagnosticSeverity::Warning,
        message,
        Some(at),
        Some(name),
        None,
    )
}

fn entry_name(e: &TableEntry) -> (&str, At) {
    match e {
        TableEntry::Valid(t) => (&t.name, t.at),
        TableEntry::Rejected { name, at, .. } => (name, *at),
    }
}

fn valid(e: Option<&TableEntry>) -> Option<&TableConfig> {
    match e {
        Some(TableEntry::Valid(t)) => Some(t),
        _ => None,
    }
}

fn table_info(
    entry: Option<&TableEntry>,
    junction: bool,
    default_mode: TableMode,
    diags: &mut Vec<ConfigDiagnostic>,
    table: &str,
) -> TableInfo {
    let explicit: Option<&Located<TableMode>> = valid(entry).and_then(|t| t.mode.as_ref());
    let hidden_rejected = matches!(entry, Some(TableEntry::Rejected { hidden: true, .. }));
    if junction {
        let (mode, listed) = match (entry, explicit) {
            (Some(TableEntry::Rejected { hidden: true, .. }), _) => (TableMode::Hidden, false),
            (Some(TableEntry::Rejected { .. }) | None, _) | (_, None) => {
                (TableMode::Editable, false)
            }
            (_, Some(l)) => match l.value {
                TableMode::Hidden => (TableMode::Hidden, false),
                TableMode::Pickable => {
                    diags.push(diag(
                        DiagnosticSeverity::Warning,
                        format!(
                            "table `{table}` is used as many-to-many; `pickable` only means it is not listed"
                        ),
                        Some(l.at),
                        Some(table),
                        None,
                    ));
                    (TableMode::Editable, false)
                }
                m @ (TableMode::Editable | TableMode::ReadOnly) => (m, true),
            },
        };
        let ro = explicit.is_some_and(|l| l.value == TableMode::ReadOnly);
        return TableInfo {
            mode,
            listed,
            read_only_fields: ro,
            warn_read_only: ro,
            listed_by_default: false,
        };
    }
    let mode = match entry {
        Some(TableEntry::Rejected { .. }) => {
            if hidden_rejected {
                TableMode::Hidden
            } else {
                TableMode::ReadOnly
            }
        }
        _ => explicit.map_or(default_mode, |l| l.value),
    };
    TableInfo {
        mode,
        listed: mode != TableMode::Hidden,
        read_only_fields: mode != TableMode::Editable,
        warn_read_only: matches!(mode, TableMode::ReadOnly | TableMode::Pickable)
            && !matches!(entry, Some(TableEntry::Rejected { .. })),
        listed_by_default: false,
    }
}

fn table_asks_hidden(e: &TableEntry) -> bool {
    match e {
        TableEntry::Valid(t) => t
            .mode
            .as_ref()
            .is_some_and(|m| m.value == TableMode::Hidden),
        TableEntry::Rejected { hidden, .. } => *hidden,
    }
}

fn field_asks_hidden(e: &FieldEntry) -> bool {
    match e {
        FieldEntry::Valid(c) => c
            .mode
            .as_ref()
            .is_some_and(|m| m.value == FieldMode::Hidden),
        FieldEntry::Rejected { hidden, .. } => *hidden,
    }
}

/// Several entries for one table. Each one after the first gets a warning.
/// The result is hidden if any of them asks for it, and otherwise a rejected
/// entry (a read-only table); it keeps every field entry so hidden fields
/// stay hidden.
fn merge_table_entries(
    table: &str,
    group: &[&TableEntry],
    diags: &mut Vec<ConfigDiagnostic>,
) -> TableEntry {
    for e in &group[1..] {
        diags.push(diag(
            DiagnosticSeverity::Warning,
            format!(
                "table `{table}` is configured more than once; the table is hidden if any entry hides it, and read-only otherwise"
            ),
            Some(entry_name(e).1),
            Some(table),
            None,
        ));
    }
    let (name, at) = entry_name(group[0]);
    TableEntry::Rejected {
        name: name.to_owned(),
        at,
        hidden: group.iter().any(|e| table_asks_hidden(e)),
        fields: group
            .iter()
            .flat_map(|e| match e {
                TableEntry::Valid(t) => t.fields.clone(),
                TableEntry::Rejected { fields, .. } => fields.clone(),
            })
            .collect(),
    }
}

/// One source per column of table `ti`, and the unknown-field warnings.
fn field_sources<'a>(
    schema: &Schema,
    ti: usize,
    entry: Option<&'a TableEntry>,
    diags: &mut Vec<ConfigDiagnostic>,
) -> Vec<Source<'a>> {
    let table = &schema.tables[ti];
    let n = table.columns.len();
    match entry {
        Some(TableEntry::Rejected { fields, .. }) => {
            let mut hidden = vec![false; n];
            for f in fields {
                let (name, h) = match f {
                    FieldEntry::Valid(c) => (
                        &c.name,
                        c.mode
                            .as_ref()
                            .is_some_and(|m| m.value == FieldMode::Hidden),
                    ),
                    FieldEntry::Rejected { name, hidden, .. } => (name, *hidden),
                };
                if let (Some(i), true) = (table.column(name), h) {
                    hidden[i] = true;
                }
            }
            hidden
                .into_iter()
                .map(|hidden| Source::Narrowed { hidden })
                .collect()
        }
        Some(TableEntry::Valid(t)) => {
            let mut groups: Vec<Vec<&'a FieldEntry>> = vec![Vec::new(); n];
            for f in &t.fields {
                let (name, at) = match f {
                    FieldEntry::Valid(c) => (&c.name, c.at),
                    FieldEntry::Rejected { name, at, .. } => (name, *at),
                };
                match table.column(name) {
                    Some(i) => groups[i].push(f),
                    None => diags.push(diag(
                        DiagnosticSeverity::Warning,
                        format!(
                            "table `{}` has no column `{name}`; the entry is ignored",
                            table.name
                        ),
                        Some(at),
                        Some(table.name.as_str()),
                        Some(name),
                    )),
                }
            }
            groups
                .into_iter()
                .enumerate()
                .map(|(i, g)| match g.as_slice() {
                    [] => Source::Config(None),
                    [FieldEntry::Valid(c)] => Source::Config(Some(c)),
                    [FieldEntry::Rejected { hidden, .. }] => Source::Narrowed { hidden: *hidden },
                    many => {
                        let column = table.columns[i].name.as_str();
                        for f in &many[1..] {
                            let at = match f {
                                FieldEntry::Valid(c) => c.at,
                                FieldEntry::Rejected { at, .. } => *at,
                            };
                            diags.push(diag(
                                DiagnosticSeverity::Warning,
                                format!(
                                    "table `{}`, field `{column}` is configured more than once; the field is hidden if any entry hides it, and read-only otherwise",
                                    table.name
                                ),
                                Some(at),
                                Some(table.name.as_str()),
                                Some(column),
                            ));
                        }
                        Source::Narrowed {
                            hidden: many.iter().any(|f| field_asks_hidden(f)),
                        }
                    }
                })
                .collect()
        }
        None => (0..n).map(|_| Source::Config(None)).collect(),
    }
}

fn foreign_key_warnings(
    schema: &Schema,
    ti: usize,
    fields: &[ResolvedField],
    diags: &mut Vec<ConfigDiagnostic>,
) {
    let table = &schema.tables[ti];
    for fk in &table.foreign_keys {
        let Some(&first) = fk.from.first() else {
            continue;
        };
        if fields[first].mode == FieldMode::Hidden {
            continue;
        }
        let column = table.columns[first].name.as_str();
        let parent = if fk.to_columns.is_empty() {
            fk.to_table.clone()
        } else {
            format!("{}({})", fk.to_table, fk.to_columns.join(", "))
        };
        let message = match &fk.target {
            None => format!(
                "the foreign key from `{}.{column}` to `{parent}` refers to a table or column that does not exist; `{column}` is a plain field",
                table.name
            ),
            Some(t) if !t.is_key => format!(
                "the foreign key from `{}.{column}` to `{parent}` does not reference a primary or unique key; SQLite will refuse changes that touch it",
                table.name
            ),
            Some(_) => continue,
        };
        diags.push(diag(
            DiagnosticSeverity::Warning,
            message,
            None,
            Some(table.name.as_str()),
            Some(column),
        ));
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one pass per stage over the same tables; the stages share many locals"
)]
/// Lays the config over the schema. Never fails: every mismatch is a
/// diagnostic, and an error never leaves anything more editable than its
/// entry would have.
#[must_use]
pub fn resolve(schema: &Schema, report: &ConfigReport) -> Model {
    let config = &report.config;
    let mut diags: Vec<ConfigDiagnostic> = report.diagnostics.clone();
    let n = schema.tables.len();

    // Config entries to tables. Entries that name the same table (SQLite
    // matches names without case) are merged, failing closed.
    let mut groups: Vec<Vec<&TableEntry>> = vec![Vec::new(); n];
    for e in &config.tables {
        let (name, at) = entry_name(e);
        match schema.table_index(name) {
            Some(i) => groups[i].push(e),
            None => diags.push(unmatched(schema, "table", name, at)),
        }
    }
    let merged: Vec<Option<TableEntry>> = groups
        .iter()
        .enumerate()
        .map(|(i, g)| {
            (g.len() > 1)
                .then(|| merge_table_entries(schema.tables[i].name.as_str(), g, &mut diags))
        })
        .collect();
    let entries: Vec<Option<&TableEntry>> = (0..n)
        .map(|i| merged[i].as_ref().or_else(|| groups[i].first().copied()))
        .collect();
    let (junctions, forced_read_only) = detect(schema, config, &mut diags);

    // One source per column, computed once (it emits diagnostics).
    let sources: Vec<Vec<Source<'_>>> = (0..n)
        .map(|ti| field_sources(schema, ti, entries[ti], &mut diags))
        .collect();

    // Modes and names.
    let mut infos: Vec<TableInfo> = (0..n)
        .map(|i| {
            let mut info = table_info(
                entries[i],
                junctions[i].is_some(),
                config.defaults.table_mode,
                &mut diags,
                schema.tables[i].name.as_str(),
            );
            // A rejected junction entry: an ordinary table, read-only.
            if forced_read_only[i] && info.mode == TableMode::Editable {
                info.mode = TableMode::ReadOnly;
                info.read_only_fields = true;
            }
            info
        })
        .collect();
    // A junction whose rows carry data, and whose entry sets no mode, is
    // listed read-only. Judged from the infos without default listing.
    let side_viewable: Vec<bool> = infos
        .iter()
        .map(|i| i.listed && i.mode != TableMode::Hidden)
        .collect();
    for (ti, info) in infos.iter_mut().enumerate() {
        let Some(j) = &junctions[ti] else { continue };
        let explicit_mode = valid(entries[ti]).is_some_and(|t| t.mode.is_some());
        if info.listed || info.mode != TableMode::Editable || explicit_mode {
            continue;
        }
        let t = &schema.tables[ti];
        let shows_data = (0..t.columns.len()).any(|c| {
            c != j.a.column
                && c != j.b.column
                && !t.columns[c].is_rowid_alias
                && t.columns[c].pk_position.is_none()
                && !source_hidden(&sources[ti][c], config.defaults)
        });
        if shows_data
            && relation_mode(j.entry.as_deref(), config.defaults).0 != RelationMode::Hidden
            && side_viewable[j.a.table]
            && side_viewable[j.b.table]
            && config.defaults.table_mode != TableMode::Hidden
        {
            info.listed = true;
            info.mode = TableMode::ReadOnly;
            info.listed_by_default = true;
        }
    }
    let hidden_tables: Vec<bool> = infos.iter().map(|i| i.mode == TableMode::Hidden).collect();
    // Has a `TableView`: listed or pickable, never hidden.
    let viewable: Vec<bool> = infos
        .iter()
        .map(|i| i.listed && i.mode != TableMode::Hidden)
        .collect();
    let display_names: Vec<String> = (0..n)
        .map(|i| {
            valid(entries[i])
                .and_then(|t| t.display_name.clone())
                .unwrap_or_else(|| schema.tables[i].name.as_str().to_owned())
        })
        .collect();

    // Fields: every column of every table.
    let env = Env {
        schema,
        defaults: config.defaults,
        viewable: &viewable,
        display_names: &display_names,
    };
    let all_fields: Vec<Vec<ResolvedField>> = (0..n)
        .map(|ti| {
            let tctx = TableCtx {
                read_only: infos[ti].read_only_fields,
                warn_read_only: infos[ti].warn_read_only,
            };
            sources[ti]
                .iter()
                .enumerate()
                .map(|(ci, s)| resolve_field(&env, ti, ci, s, &tctx, &mut diags))
                .collect()
        })
        .collect();

    let relations: Vec<Relation> = build(schema, config, &junctions, &all_fields, &mut diags);

    // Tables.
    let mut tables: Vec<Option<ResolvedTable>> = Vec::with_capacity(n);
    for ti in 0..n {
        let table = &schema.tables[ti];
        let info = &infos[ti];
        let tcfg = valid(entries[ti]);
        let editable = info.mode == TableMode::Editable;
        if let (Some(c), false) = (tcfg, editable) {
            for (key, l) in [
                ("allow_create", &c.allow_create),
                ("allow_delete", &c.allow_delete),
            ] {
                if let Some(l) = l {
                    diags.push(diag(
                        DiagnosticSeverity::Warning,
                        format!(
                            "table `{}`: `{key}` is ignored because the table is not editable",
                            table.name
                        ),
                        Some(l.at),
                        Some(table.name.as_str()),
                        None,
                    ));
                }
            }
        }
        if !info.listed || info.mode == TableMode::Hidden {
            tables.push(None);
            continue;
        }
        let fields = &all_fields[ti];
        foreign_key_warnings(schema, ti, fields, &mut diags);

        let label = resolve_label(table, tcfg, fields, junctions[ti].is_some(), &mut diags);
        let search = search_columns(&label, fields);
        let order = resolve_order(table, tcfg, fields, &label, &mut diags);
        let display = display_order(table, tcfg, fields, &mut diags);

        let allow_create = tcfg.and_then(|c| c.allow_create.as_ref());
        let mut can_create = editable && allow_create.is_none_or(|l| l.value);
        if can_create {
            let blocking = fields.iter().find(|f| {
                f.required_on_create
                    && !matches!(f.mode, FieldMode::Editable | FieldMode::CreateOnly)
            });
            if let Some(f) = blocking {
                can_create = false;
                let (severity, at) = match allow_create {
                    Some(l) => (DiagnosticSeverity::Error, Some(l.at)),
                    None => (DiagnosticSeverity::Warning, tcfg.map(|c| c.at)),
                };
                diags.push(diag(
                    severity,
                    format!(
                        "table `{}`: creating objects is disabled because `{}` is NOT NULL, has no default and is not editable or create-only",
                        table.name, f.name
                    ),
                    at,
                    Some(table.name.as_str()),
                    Some(f.name.as_str()),
                ));
            }
        }
        if can_create {
            let blocked = table
                .required_key_columns()
                .into_iter()
                .find(|&c| !matches!(fields[c].mode, FieldMode::Editable | FieldMode::CreateOnly));
            if let Some(c) = blocked {
                can_create = false;
                let name = fields[c].name.as_str();
                let why = if table.columns[c].generated {
                    "generated"
                } else if fields[c].mode == FieldMode::Hidden {
                    "hidden"
                } else {
                    "read-only"
                };
                let at = tcfg
                    .and_then(|t| {
                        t.fields.iter().find_map(|e| match e {
                            FieldEntry::Valid(f) if f.name == name => Some(f.at),
                            FieldEntry::Rejected { name: n, at, .. } if n == name => Some(*at),
                            _ => None,
                        })
                    })
                    .or_else(|| tcfg.map(|t| t.at));
                diags.push(diag(
                    DiagnosticSeverity::Warning,
                    format!(
                        "table `{}`: creating objects is off: primary key column `{name}` is {why}; make it editable or create-only to allow creating",
                        table.name
                    ),
                    at,
                    Some(table.name.as_str()),
                    Some(name),
                ));
            }
        }
        let can_delete = editable
            && tcfg
                .and_then(|c| c.allow_delete.as_ref())
                .is_some_and(|l| l.value);

        let referenced_by = reverse_relations(
            schema,
            ti,
            &junctions,
            &hidden_tables,
            &all_fields,
            &display_names,
        );
        let many_to_many = sides(
            schema,
            ti,
            &relations,
            &hidden_tables,
            &infos,
            &display_names,
        );

        tables.push(Some(ResolvedTable {
            schema_index: ti,
            name: table.name.as_str().to_owned(),
            display_name: display_names[ti].clone(),
            description: tcfg.and_then(|c| c.description.clone()),
            object_name: tcfg.and_then(|c| c.object_name.clone()),
            mode: info.mode,
            can_create,
            can_delete,
            has_triggers: table.has_triggers,
            identity: table.identity.clone(),
            fields: display
                .iter()
                .map(|&c| {
                    let mut f = fields[c].clone();
                    if info.listed_by_default
                        && matches!(f.mode, FieldMode::Editable | FieldMode::CreateOnly)
                    {
                        f.mode = FieldMode::ReadOnly;
                    }
                    f
                })
                .collect(),
            hidden_columns: (0..fields.len())
                .filter(|&c| fields[c].mode == FieldMode::Hidden)
                .collect(),
            label,
            search,
            order,
            referenced_by,
            many_to_many,
            link_table: junctions[ti].as_ref().map(|j| {
                let mut ends = [j.a, j.b];
                ends.sort_by_key(|s| s.column);
                LinkTable {
                    sides: [ends[0].table, ends[1].table],
                    side_names: [
                        display_names[ends[0].table].clone(),
                        display_names[ends[1].table].clone(),
                    ],
                    side_headings: [String::new(), String::new()],
                    listed_by_default: info.listed_by_default,
                }
            }),
            side_label: junctions[ti].as_ref().map(|j| {
                let mut ends = [j.a, j.b];
                ends.sort_by_key(|s| s.column);
                SideLabel {
                    sides: ends.map(|s| LabelSide {
                        table: s.table,
                        column: s.column,
                        target: s.key,
                        hidden: fields[s.column].mode == FieldMode::Hidden,
                        searchable: false,
                    }),
                }
            }),
        }));
    }
    // A side may come later in the schema than its junction.
    let searchable: Vec<bool> = tables
        .iter()
        .map(|t| t.as_ref().is_some_and(|t| !t.search.is_empty()))
        .collect();
    for t in tables.iter_mut().flatten() {
        if let Some(sl) = &mut t.side_label {
            for side in &mut sl.sides {
                side.searchable = searchable[side.table];
            }
        }
    }

    // The headings are on the side tables' M2mSides, which exist only once
    // every table is resolved.
    let headings: Vec<[String; 2]> = tables
        .iter()
        .map(|t| {
            let Some((t, l)) = t.as_ref().and_then(|t| Some((t, t.link_table.as_ref()?))) else {
                return [String::new(), String::new()];
            };
            let relation = format!("m2m:{}", schema.tables[t.schema_index].name.as_str());
            let heading = |k: usize| {
                tables[l.sides[k]]
                    .as_ref()
                    .and_then(|s| s.many_to_many.iter().find(|m| m.relation == relation))
                    .map_or_else(
                        || display_names[l.sides[1 - k]].clone(),
                        |m| m.heading.clone(),
                    )
            };
            [heading(0), heading(1)]
        })
        .collect();
    for (t, h) in tables.iter_mut().zip(headings) {
        if let Some(l) = t.as_mut().and_then(|t| t.link_table.as_mut()) {
            l.side_headings = h;
        }
    }

    diags.sort_by(|a, b| {
        (a.line.is_none(), a.line, &a.table, &a.column).cmp(&(
            b.line.is_none(),
            b.line,
            &b.table,
            &b.column,
        ))
    });
    let facts: Vec<TableFacts> = (0..n)
        .map(|ti| TableFacts {
            display_name: display_names[ti].clone(),
            hidden: hidden_tables[ti],
            junction: junctions[ti].as_ref().map(|j| JunctionFacts {
                columns: [j.a.column, j.b.column],
                relation_hidden: relations
                    .iter()
                    .any(|r| r.junction == ti && r.mode == RelationMode::Hidden),
                link_data: !j.extra.is_empty(),
            }),
            column_names: all_fields[ti]
                .iter()
                .zip(&schema.tables[ti].columns)
                .map(|(f, c)| {
                    if f.mode == FieldMode::Hidden {
                        c.name.as_str().to_owned()
                    } else {
                        f.display_name.clone()
                    }
                })
                .collect(),
        })
        .collect();
    Model {
        schema: schema.clone(),
        tables,
        facts,
        diagnostics: diags,
    }
}

/// Foreign keys into table `ti` from visible tables, except those of
/// junctions. A key whose referencing column is hidden is left out, so its
/// name cannot leak.
fn reverse_relations(
    schema: &Schema,
    ti: usize,
    junctions: &[Option<Junction<'_>>],
    hidden_tables: &[bool],
    fields: &[Vec<ResolvedField>],
    display_names: &[String],
) -> Vec<ReverseRelation> {
    schema
        .referencing(ti)
        .filter(|(ri, fk)| {
            junctions[*ri].is_none()
                && !hidden_tables[*ri]
                && fk
                    .from
                    .iter()
                    .all(|&c| fields[*ri][c].mode != FieldMode::Hidden)
        })
        .map(|(ri, fk)| {
            let t = &schema.tables[ri];
            ReverseRelation {
                relation: format!("fk:{}:{}", t.name, fk.id),
                table: ri,
                table_name: t.name.as_str().to_owned(),
                table_display_name: display_names[ri].clone(),
                fk_index: t
                    .foreign_keys
                    .iter()
                    .position(|f| f.id == fk.id)
                    .unwrap_or(0),
                columns: fk.from.clone(),
                via: fk
                    .from
                    .iter()
                    .map(|&c| fields[ri][c].display_name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            }
        })
        .collect()
}

/// The checklists shown on table `ti`.
fn sides(
    schema: &Schema,
    ti: usize,
    relations: &[Relation],
    hidden_tables: &[bool],
    infos: &[TableInfo],
    display_names: &[String],
) -> Vec<M2mSide> {
    let mut out = Vec::new();
    for r in relations {
        if r.mode == RelationMode::Hidden {
            continue;
        }
        for (this, other) in [(r.a, r.b), (r.b, r.a)] {
            if this.table != ti || hidden_tables[other.table] {
                continue;
            }
            let editable = r.mode == RelationMode::Editable
                && r.can_add
                && infos[ti].mode == TableMode::Editable;
            let mut link_fields = r.link_fields.clone();
            if !editable {
                for f in &mut link_fields {
                    if f.mode != FieldMode::Hidden {
                        f.mode = FieldMode::ReadOnly;
                    }
                }
            }
            let junction = &schema.tables[r.junction];
            out.push(M2mSide {
                relation: format!("m2m:{}", junction.name),
                junction: r.junction,
                junction_name: junction.name.as_str().to_owned(),
                junction_identity: junction.identity.clone(),
                this_column: this.column,
                this_key: this.key,
                other_column: other.column,
                other_key: other.key,
                other_table: other.table,
                other_table_name: schema.tables[other.table].name.as_str().to_owned(),
                heading: r
                    .headings
                    .iter()
                    .find(|(t, _)| *t == ti)
                    .map_or_else(|| display_names[other.table].clone(), |(_, h)| h.clone()),
                mode: if editable {
                    RelationMode::Editable
                } else {
                    RelationMode::ReadOnly
                },
                can_add: r.can_add,
                link_fields,
            });
        }
    }
    out
}
