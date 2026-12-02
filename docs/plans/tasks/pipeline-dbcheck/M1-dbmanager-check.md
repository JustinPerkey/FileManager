# M1 — fm-dbmanager: a read-only check of every row against the config's limits

Status: awaiting approval
Project: pipeline-dbcheck   Depends on: layout L3 (landed)

## Goal

Add to `fm-dbmanager` a read-only database open and a function that checks
every row of every configured table against the rules the config gives, and
returns the violations in a fixed order, so the Pipeline (a later task) can
report them.

## Context

Layout (amended 2026-12-02 for the layout milestones L1–L3, which run first): the app is `crates/filemanager` (package and binary `filemanager`, lib `fm_app`); the shared UI (theme, widgets, platform, jobs, probe, `clean_path`) is `crates/fm-ui` (`fm_ui::…`); the screenshot harness is `crates/fm-shoot` (bin `filemanager-shoot`, scenarios in `crates/fm-shoot/src/scenarios/`); the app's test feature is `test-support` (was `shoot`). Workspace-wide cargo runs exclude the harness: `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`, `cargo test --workspace --exclude fm-shoot`, plus `cargo clippy -p fm-shoot --all-targets -- -D warnings` and `cargo test -p fm-shoot`. Windows CI may still be down: list in the PR what only Windows can confirm.

FileManager's Database Manager edits a user's SQLite file through a TOML
config overlay (`docs/dbmanager-config.md` is the format's reference). The
config sets limits (kinds, required, min/max, lengths, patterns, allowed
values, durations); SQLite does not enforce them, so a database edited by
other programs can break them. The Pipeline tool will gain a step, "Check
database", that runs this check over the database in the folder it
processes, before it packs archives. This task builds the check; it does not
touch `fm-pipeline` or the app.

### What exists (read these)

- `src/db.rs`: `Database::open` opens read-write when it can, falls back to
  read-only, and creates a probe temp file beside the database
  (`folder_is_read_only`). Connection setup: busy timeout (`BUSY_TIMEOUT`,
  3 s), `foreign_keys`, `trusted_schema = off`, `SQLITE_DBCONFIG_DEFENSIVE`;
  failures are classified by `classify` into `OpenError`.
- `src/schema/mod.rs`: `introspect(&Database) -> rusqlite::Result<Schema>`.
- `src/config/load.rs`: `LoadedConfig::load(path)`, `status()`
  (`Loaded`, `Missing`, `FailClosed`), `fail_closed_reason()`, `report()`,
  `location_unknown()`.
- `src/model/`: `resolve(&Schema, &ConfigReport) -> Model`;
  `Model::tables()` (listed tables in schema order; hidden tables and
  unlisted junctions are absent), `Model::diagnostics()` (config plus
  schema-dependent, with `severity`), `Model::facts(i).display_name`;
  `ResolvedTable { fields (visible, display order), identity, label,
  hidden_columns, many_to_many: Vec<M2mSide>, display_name, .. }`;
  `ResolvedField { column, display_name, kind, rule: FieldRule,
  foreign_key: Option<ResolvedForeignKey>, mode, .. }`;
  `M2mSide { junction, link_fields, .. }` (hidden link fields have
  `mode == FieldMode::Hidden`).
- `src/rules/`: `validate(&FieldRule, &DbValue) -> Result<DbValue, Vec<FieldIssue>>`
  (pure, never returns a database-dependent code), `FieldIssue { code,
  message, limit }`, `FieldIssueCode` (including `WrongType`,
  `ReferenceMissing`).
- `src/session/` (crate-private pieces this task reuses):
  - `cell.rs`: `Cell` (a stored value; `db_value()`), `Row`.
  - `label.rs`: `fits(kind, &Cell)`, `as_input(field, &Cell, &shown)`,
    `read_value` (how a stored duration becomes `DbValue::Duration` via
    `duration::format`), `render(table, key, row)` (the row's label, or
    `"<display name> #<key>"`), `identity_hidden(table)`.
  - `key.rs`: `identity_idents`, `key_of`, `key_text`, `conditions`.
  - `sql.rs`: `Select`, `Filter`, `Query`: **the only module that assembles
    SQL text.**
  - `read.rs`: `Reader::link` shows how a foreign key's target row is looked
    up (full foreign key: `schema.tables[i].foreign_keys[fk_index]`, `from`
    and `target.columns`).
  - `tests/mod.rs`: `Fixture::new(sql, toml)`, `Fixture::example()`, the
    `SCHEMA` and `EXAMPLE` constants (from `examples/dbmanager/`).
- `crates/filemanager/src/tools/dbmanager/model.rs` filters its open dialog to
  `*.db`, `*.sqlite`, `*.sqlite3`, `*.db3`.

### Rules that bind this task

1. **Read-only.** The check never writes the database, never takes a backup,
   never opens read-write, and creates no probe file. SQLite may create a WAL
   database's `-shm`/`-wal` side files while reading; the database file's
   bytes never change.
2. **No rule is re-implemented.** Use `rules::validate`, `fits` and
   `as_input`; make them reachable from the new module (widen visibility to
   `pub(super)` within `session`, or move them within `session`), do not copy
   them. SQL text is assembled only in `session/sql.rs`; add a builder there
   if a needed query shape is missing.
3. Tests that touch the filesystem run in a `tempfile::tempdir()`; no test
   reads a real config or a real user file.
4. Paths are `Path`/`PathBuf`; nothing assumes a path is UTF-8.
5. `cargo fmt` clean; clippy with `pedantic`, `-D warnings`; silence only
   with a scoped `#[expect(clippy::..., reason = "...")]`.
6. The new types are plain Rust: no `ts_rs::TS`, no `Serialize`.

### What to build

**`Database::open_read_only(path: &Path) -> Result<Database, OpenError>`** in
`db.rs`: the same path checks as `open` (Unicode, absolute, is a file), opened
with `SQLITE_OPEN_READ_ONLY | SQLITE_OPEN_NO_MUTEX` only (no read-write
attempt, no probe), the same busy timeout, the same `sqlite_schema` read and
`classify`, the same connection settings. `read_only_reason()` returns
`Some("opened read-only")`. Share code with `open` rather than copying it.

**Constants.**

- `config::FILE_NAME: &str = "dbmanager.toml"` (re-exported from `config`).
- `DATABASE_EXTENSIONS: [&str; 4] = ["db", "sqlite", "sqlite3", "db3"]` at the
  crate root, documented as "the extensions treated as SQLite databases,
  without the dot, compared ignoring ASCII case". Do not edit the GPUI
  dbmanager model to use it (other work is in flight there).

**`session/check.rs`**, re-exported from `session` and from the crate root:

```rust
pub fn check_database(
    database: &Path,
    config: &LoadedConfig,
    max_listed: usize,
) -> Result<CheckReport, CheckError>;

#[derive(Clone, Debug, PartialEq)]
pub struct CheckReport {
    /// Tables and junctions checked.
    pub tables: u32,
    /// Rows read, junction rows included.
    pub rows: u64,
    /// The first `max_listed` violations, in check order.
    pub violations: Vec<Violation>,
    /// Every violation found (>= violations.len()).
    pub total: u64,
    /// The resolved model's diagnostics of Error severity, in its order.
    pub config_errors: Vec<ConfigDiagnostic>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    /// Names the row: see "Naming a row".
    pub object: String,
    /// The field's display name.
    pub field: String,
    pub issue: FieldIssue,
    /// The stored value as text, at most 60 characters (longer: the first
    /// 59 and "…"); `None` when the stored value is NULL.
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
    Interrupted { message: String, tables_checked: u32, tables_total: u32 },
}
```

(Implement `Display` and `std::error::Error` for `CheckError`.)

Also public, and called first by `check_database`:

```rust
/// Whether `config` gives limits to check against.
///
/// # Errors
/// `ConfigLocationUnknown`, `ConfigMissing` or `ConfigFailClosed`.
pub fn check_config(config: &LoadedConfig) -> Result<(), CheckError>;
```

(The Pipeline calls it on its own to report a config problem even when it
found no database to check.)

Behaviour, in order:

1. Config first, before touching the database (`check_config`): a config
   whose location is unknown (built by `LoadedConfig::location_unknown`; add
   an accessor on `LoadedConfig` if needed rather than inferring from text),
   `Missing`, or `FailClosed` returns the matching `CheckError`. `Missing` is
   an error here even though the Database Manager treats it as built-in
   defaults: there are no limits to verify.
2. `Database::open_read_only`, `introspect`, `resolve(&schema, config.report())`.
   `OpenError` → `CheckError::Open`; an `introspect` error → `Interrupted`
   with `tables_checked: 0`.
3. One read transaction around everything below (a consistent snapshot).
4. **Tables:** each `Model::tables()` entry in order (editable, read-only and
   pickable alike). One `SELECT` per table, through `sql::Select`, of the
   visible fields' columns, the label columns and the identity, ordered by
   the identity (`identity_idents`), streamed row by row (never collect a
   whole table). Per row, per visible field in display order:
   - stored NULL: `validate(&rule, &DbValue::Null)`; its `Required` issue if
     any;
   - kind `Blob` or `Any`: nothing more;
   - `!fits(kind, cell)`: one `FieldIssue { code: WrongType, message: "The
     value has the wrong type.", limit: None }`;
   - otherwise: the shown value as `read_value` makes it (durations
     formatted), then `validate(&rule, &as_input(..))`; every issue it
     returns, in its order;
   - then, for a field with `foreign_key` and every referencing column
     non-NULL, look up the target row (as `Reader::link` does, with a cached
     prepared statement per foreign key); if none: `FieldIssue { code:
     ReferenceMissing, message: "The referenced <target display name> does
     not exist.", limit: None }` (target display name: the
     `ResolvedForeignKey::table_display_name`, else its `table_name`).
5. **Junctions:** after the tables, each junction that some listed table's
   `many_to_many` names, once, in schema order: every row, ordered by the
   junction's identity, its link fields with `mode != Hidden`, checked as in
   step 4.
6. Count every violation in `total`; keep the first `max_listed` in
   `violations`. `config_errors` is every `Model::diagnostics()` entry with
   `DiagnosticSeverity::Error`.
7. Any SQLite error after opening → `Interrupted` (message: SQLite's text;
   busy or locked says "the database is in use by another program"),
   `tables_checked` = tables and junctions finished, `tables_total` = all to
   check.

**Naming a row** (`Violation::object`), with `label` = `render(..)`'s label
for a table (for a junction: none) and `key` = `key_text(key_of(..))`:

| Case | `object` |
|---|---|
| table has a label template that renders non-empty, identity visible | `{table display} "{label}" (#{key})` → `Books "Dune" (#12)` |
| no label (render gives the key label), identity visible | `{table display} #{key}` → `Books #12` |
| identity hidden (`identity_hidden`), label non-empty | `{table display} "{label}" (row {n})` |
| identity hidden, no label | `{table display} row {n}` |
| junction row | `{junction display} #{key}` (display name from `Model::facts(junction).display_name`) |

`n` is the row's 1-based position in the check's order for that table.

**`value`:** the shown value as text: integers and reals as stored, text as
stored (lossy UTF-8), durations as `duration::format` gives them, bools as
the stored integer, blobs as `binary, {n} bytes`; cut to 60 characters as
above; `None` for NULL.

## Files

Create: `crates/fm-dbmanager/src/session/check.rs`,
`crates/fm-dbmanager/src/session/tests/check.rs`.

Edit: `crates/fm-dbmanager/src/{lib.rs, db.rs, config/mod.rs, config/load.rs
(only if an accessor is needed), session/mod.rs, session/label.rs,
session/key.rs, session/sql.rs (only for a missing query shape),
session/tests/mod.rs}`; `CLAUDE.md` (the `fm-dbmanager` lines of the Layout:
add `check.rs`, "check_database: read-only, every row of every listed table
and junction against the rules; no writes, no backup", and
`Database::open_read_only` in `db.rs`'s line).

Do not touch: `crates/fm-pipeline`, `apps/`, `docs/` other than `CLAUDE.md`,
`examples/`.

## Acceptance criteria

- `Database::open_read_only` opens an existing database without creating any
  file in its folder (rollback-journal database: the folder listing is
  identical before and after, while open and after drop), never creates a
  missing file, and returns the same `OpenError` kinds as `open` for a
  relative path, a missing file, a directory and a non-database.
- `check_database` on a database built from `examples/dbmanager/schema.sql`
  with the example config leaves the database file's bytes identical and
  creates no `.bak` file and no probe file.
- Each limit kind produces its issue with the right `object`, `field`, `code`
  and `value`: `Required`, `WrongType` (text in an integer column),
  `NotBool`, `BelowMin`/`AboveMax` on an integer, a real and a duration,
  `DurationPrecision`, `TooShort`/`TooLong`, `PatternMismatch`, `NotAllowed`,
  `ReferenceMissing` (a dangling foreign key, inserted with
  `PRAGMA foreign_keys = OFF` in the fixture), and a link-field violation on a
  junction row.
- Hidden tables and hidden columns produce no violations even when their
  values break what their entries say; a read-only table's violations are
  reported.
- The order is tables in model order, then junctions; rows in identity order;
  fields in display order; issues in `validate`'s order.
- With `max_listed = 2` and 5 violations: `violations.len() == 2`, `total == 5`,
  and the two are the first two in check order.
- A config with an error diagnostic (for example an unknown column) returns
  it in `config_errors` and still checks the rows; warnings are not in
  `config_errors`.
- `check_config`, and `check_database` before anything else: `Missing`,
  fail-closed and location-unknown configs return the matching
  `CheckError` without opening the database (the database path may be
  missing in those tests and the error is still the config's).
- A database locked by a writer (`BEGIN EXCLUSIVE` on another connection)
  yields `CheckError::Open(OpenError::Busy(_))` or `Interrupted` naming the
  lock, within the busy timeout; the test may use the crate's existing
  shorter-timeout helper if one exists.
- A table of 10 000 generated rows is checked (rows streamed; no assertion on
  time).
- The example database with the example config: run it and **report** the
  result to the reviewer. If it has violations, do not change the example to
  hide them; list them in the hand-off.
- `cargo fmt --all --check`, `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D
  warnings` and `cargo test -p fm-dbmanager` pass.

## Tests proving completion

In `crates/fm-dbmanager/src/session/tests/check.rs` (named so a reviewer
finds them): `check_leaves_database_untouched`,
`open_read_only_creates_no_files`, `open_read_only_errors_match_open`,
`check_reports_each_limit_kind`, `check_reports_dangling_reference`,
`check_reports_link_field_on_junction`, `check_skips_hidden_tables_and_columns`,
`check_includes_read_only_tables`, `check_order_is_stable`,
`check_caps_listed_but_counts_all`, `check_reports_config_errors_and_checks_rows`,
`check_refuses_missing_config`, `check_refuses_fail_closed_config`,
`check_refuses_unknown_config_location`, `check_config_accepts_loaded`,
`check_busy_database`,
`check_streams_large_table`, `check_names_rows` (each row-naming case in the
table above), `check_value_text_is_cut_at_60`.

```sh
cargo test -p fm-dbmanager
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## Out of scope

- `fm-pipeline`, the Pipeline step, the app, any copy shown to the user
  beyond `FieldIssue` messages (M2–M3).
- `UNIQUE` checks, junction relation columns, hidden columns.
- Docs other than `CLAUDE.md` (M4).
- Changing the GPUI dbmanager model's dialog filter.

## Risks

- **WAL databases opened read-only.** If SQLite cannot open a WAL database
  read-only in a folder where it cannot create `-shm`, `open_read_only`
  returns an `OpenError`; do not fall back to read-write. Add a test that a
  WAL database in a writable temp folder is checked, and note what SQLite
  left behind after the connection closed.
- Widening `fits`/`as_input`/`render`/`identity_hidden` visibility must not
  change their behaviour; the existing session tests are the guard.
- `validate` is the one rule set the editor uses; a difference between what
  the check reports and what the editor's `ValueProblem` marks (`read_value`)
  is a bug to report, not to paper over.
