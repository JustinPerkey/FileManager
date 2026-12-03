# M1 — fm-dbmanager: a read-only check of every row against the config's limits

Status: done (archived). Previous status: approved (2026-12-03, human) (revised 2026-12-02: the listing cap is the
caller's, so the check streams every finding to a sink; `fm_core::time`;
amended 2026-12-03 by the human's answers and the review of 816fdae: see
"Follow-up run")
Project: pipeline-dbcheck   Depends on: layout L3 (landed)

## Follow-up run (2026-12-03)

The first run landed as commit 816fdae. The rest of this plan is amended to
match; a follow-up run makes only these changes:

1. **Foreign-key check on `Blob` and `Any` fields** (the human, 2026-12-03;
   differs from 816fdae). In `session/check.rs`, the `Blob | Any` branch skips
   `fits` and `validate` but still runs the foreign-key lookup (`dangling`).
   A column declared with no type (`author REFERENCES author(id)`) is
   inferred as `Any`, and the editor refuses a missing reference on it.
   New test `check_reports_dangling_reference_on_any_field`: a missing
   target gives exactly one `ReferenceMissing` and no `WrongType`; an
   existing target gives nothing.
2. **A junction that is also a listed table is checked once, as a table**
   (816fdae already does this). New test
   `check_listed_junction_is_checked_once`: the violation appears once,
   named as a table row, and `tables_total` counts the junction once. The
   junction's `[tables.<junction>]` entry must set a `mode` (a junction used
   as many-to-many is listed only then; see `docs/dbmanager-config.md`), and
   the test asserts the junction is in `Model::tables()`. (Review of 99efb63:
   without a `mode` the test only exercised the unlisted-junction path.)
3. **`check_names_rows` reaches the junction naming branch:** use a junction
   configured only through `[many_to_many.<junction>]` (not in
   `Model::tables()`) and assert `{junction display} #{key}`. The listed-
   junction case moves to item 2's test.
4. **Stale comment:** in `check_leaves_database_untouched`, the comment
   naming `example_result` names `check_leaves_database_untouched`.
5. **`DATABASE_EXTENSIONS`** in `lib.rs` moves after all the `pub use`
   items, keeping its doc comment.

## Goal

Add to `fm-dbmanager` a read-only database open and a function that checks
every row of every configured table against the rules the config gives, and
hands every finding (config errors first, then each violation) in a fixed
order to a caller-supplied sink. The Pipeline (a later task) shows the first
10 findings and writes all of them to a report file, so the check itself
keeps nothing and caps nothing. Also add `fm_core::time`, the UTC time
stamps that report needs.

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
6. The new types are plain Rust: no `Serialize` (ts-rs is gone from the
   workspace).
7. **Memory does not grow with the number of violations.** Nothing is
   collected: each finding goes to the sink as it is found, and the caller
   decides what to keep. A database with 100 000 violations costs the check
   no more memory than one with none.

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
/// Checks every row and calls `sink` once per finding, in check order:
/// first the config errors, then the violations. Nothing is collected.
pub fn check_database(
    database: &Path,
    config: &LoadedConfig,
    sink: &mut dyn FnMut(Finding),
) -> Result<CheckReport, CheckError>;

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
    /// Names the row: see "Naming a row". Escaped (see "One line").
    pub object: String,
    /// The field's display name. Escaped, not cut.
    pub field: String,
    pub issue: FieldIssue,
    /// The stored value as text, escaped and at most 60 characters (see
    /// "`value`" below); `None` when the stored value is NULL.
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
   - kind `Blob` or `Any`: no type check and no `validate`; go straight to
     the foreign-key check below;
   - `!fits(kind, cell)`: one `FieldIssue { code: WrongType, message: "The
     value has the wrong type.", limit: None }`;
   - otherwise: the shown value as `read_value` makes it (durations
     formatted), then `validate(&rule, &as_input(..))`; every issue it
     returns, in its order;
   - then, for every field with a `foreign_key`, whatever its kind, and
     every referencing column
     non-NULL, look up the target row (as `Reader::link` does, with a cached
     prepared statement per foreign key); if none: `FieldIssue { code:
     ReferenceMissing, message: "The referenced <target display name> does
     not exist.", limit: None }` (target display name: the
     `ResolvedForeignKey::table_display_name`, else its `table_name`).
   (Steps 4 and 5 run only after every `ConfigError` finding has gone to
   the sink, see step 6.)
5. **Junctions:** after the tables, each junction that some listed table's
   `many_to_many` names and that is not itself in `Model::tables()` (a
   listed junction is checked once, as a table, in step 4), once, in schema
   order: every row, ordered by the
   junction's identity, its link fields with `mode != Hidden`, checked as in
   step 4.
6. **Findings.** Right after `resolve` (before the first row is read), pass
   every `Model::diagnostics()` entry with `DiagnosticSeverity::Error` to
   the sink as `Finding::ConfigError`, in the model's order; warnings are
   not passed. Then pass each violation as `Finding::Violation` the moment
   it is found. Count both in the `CheckReport`. If the check stops with an
   error, findings already passed stay passed: the caller discards them on
   `Err`.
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
`{label}` is escaped and cut like `value` (below).

**`value`:** the shown value as text: integers and reals as stored, text as
stored (lossy UTF-8), durations as `duration::format` gives them, bools as
the stored integer, blobs as `binary, {n} bytes`; `None` for NULL. Then
escaped (below) and cut to 60 characters (longer: the first 59 and `…`).

**One line.** The caller writes each finding as one line of a report file,
so a finding never contains a line break. Add, public at the crate root:

```rust
/// `text` with `\` → `\\`, CR → `\r`, LF → `\n`, TAB → `\t`, and any other
/// control character (`char::is_control`) → `\u{XX}` (lower-case hex, as
/// `char::escape_unicode` writes it). Everything else is unchanged.
pub fn escape_text(text: &str) -> String;
```

Use it for `value` and `{label}` (escape first, then cut to 60; a cut that
falls inside an escape is fine, the `…` marks it), for `field`, and for the
table and junction display names inside `object`. The caller uses it for config diagnostics'
messages. Do not escape `FieldIssue::message` (it is the crate's own copy).

**Time stamps (`fm-core`).** The Pipeline's report needs a UTC time, and
there are already two civil-date formatters: `session/backup.rs`'s
`utc_stamp` (Hinnant's algorithm) and `fm-core`'s `store.rs`
`keep_bad_file` (the `time` crate, already an `fm-core` dependency). Make
one home, `crates/fm-core/src/time.rs`, on the `time` crate:

```rust
/// `yyyymmddThhmmssZ` (UTC) for `t`; times before the epoch read as the epoch.
pub fn utc_stamp(t: std::time::SystemTime) -> String;
/// `YYYY-MM-DD HH:MM:SS UTC` for `t`; times before the epoch read as the epoch.
pub fn utc_display(t: std::time::SystemTime) -> String;
```

`backup.rs` and `store.rs` call `utc_stamp` and drop their own code; their
output does not change (the existing `backup.rs` test values move to
`fm-core`'s tests: the epoch `19700101T000000Z`, `1_773_396_900` →
`20260313T101500Z`, the leap day `951_782_400 + 86_399` →
`20000229T235959Z`). `fm-core` gains no dependency.

## Files

Create: `crates/fm-dbmanager/src/session/check.rs`,
`crates/fm-dbmanager/src/session/tests/check.rs`,
`crates/fm-core/src/time.rs`.

Edit: `crates/fm-dbmanager/src/{lib.rs, db.rs, config/mod.rs, config/load.rs
(only if an accessor is needed), session/mod.rs, session/label.rs,
session/key.rs, session/sql.rs (only for a missing query shape),
session/tests/mod.rs}`; `CLAUDE.md` (the `fm-dbmanager` lines of the Layout:
add `check.rs`, "check_database: read-only, every row of every listed table
and junction against the rules, streamed to a sink; no writes, no backup", and
`Database::open_read_only` in `db.rs`'s line; `fm-core`'s line gains
"`time.rs` is the UTC stamps"). Also edit `crates/fm-core/src/lib.rs`
(`pub mod time;`) and `crates/fm-core/src/store.rs` (`keep_bad_file` uses
`time::utc_stamp`; nothing else in it).

Do not touch: `crates/fm-pipeline`, `crates/filemanager`, `docs/` other
than `CLAUDE.md`, `examples/`.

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
- A dangling foreign key in a field of kind `Any` (a column with no
  declared type) is `ReferenceMissing`, with no `WrongType`.
- A junction that is also a listed table is checked once, as a table: each
  of its violations appears once, named as a table row.
- Hidden tables and hidden columns produce no violations even when their
  values break what their entries say; a read-only table's violations are
  reported.
- The order is tables in model order, then junctions; rows in identity order;
  fields in display order; issues in `validate`'s order.
- With 5 violations the sink is called 5 times, in check order, and
  `violations == 5`; a sink that keeps only the first 2 gets the first two.
- A config with an error diagnostic (for example an unknown column) passes
  it to the sink as `Finding::ConfigError` before any `Finding::Violation`,
  counts it in `config_errors`, and still checks the rows; warnings are not
  passed.
- A value, a label or a field name containing CR, LF, TAB, a backslash or
  another control character comes out escaped and on one line; a value or
  label longer than 60 characters after escaping is cut to 59 plus `…`.
- `fm_core::time::utc_display` gives `2026-12-02 14:03:11 UTC` for that
  instant and `1970-01-01 00:00:00 UTC` for the epoch; the backup name and
  `keep_bad_file`'s name formats are unchanged.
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
  warnings` and `cargo test -p fm-core -p fm-dbmanager` pass.

## Tests proving completion

In `crates/fm-dbmanager/src/session/tests/check.rs` (named so a reviewer
finds them): `check_leaves_database_untouched`,
`open_read_only_creates_no_files`, `open_read_only_errors_match_open`,
`check_reports_each_limit_kind`, `check_reports_dangling_reference`,
`check_reports_dangling_reference_on_any_field`,
`check_listed_junction_is_checked_once`,
`check_reports_link_field_on_junction`, `check_skips_hidden_tables_and_columns`,
`check_includes_read_only_tables`, `check_order_is_stable`,
`check_sink_gets_every_finding_in_order`, `check_reports_config_errors_and_checks_rows`,
`check_refuses_missing_config`, `check_refuses_fail_closed_config`,
`check_refuses_unknown_config_location`, `check_config_accepts_loaded`,
`check_busy_database`,
`check_streams_large_table`, `check_names_rows` (each row-naming case in the
table above, the junction row through a junction that is not a listed table), `check_value_text_is_cut_at_60`,
`check_value_label_and_field_are_escaped`, `escape_text_cases`. In
`fm-core`: `time::tests::utc_stamp_known_instants` (the three values above),
`time::tests::utc_display_known_instants`.

```sh
cargo test -p fm-core -p fm-dbmanager
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## Out of scope

- `fm-pipeline`, the Pipeline step, the app, the listing cap, the report
  file, any copy shown to the user beyond `FieldIssue` messages (M2–M3).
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
