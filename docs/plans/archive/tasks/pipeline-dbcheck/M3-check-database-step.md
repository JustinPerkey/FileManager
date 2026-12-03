# M3 — Pipeline step 4 "Check database", with its report file

Status: done (archived). Previous status: approved (2026-12-03, human) (revised 2026-12-02: 10 problems listed, every
problem in a report file in the folder; the Tauri keep-green items are
gone, since `apps/desktop` was removed in 822f748)
Project: pipeline-dbcheck   Depends on: layout L3 (landed); M1 and M2 (landed), and the UI task
that sizes the Pipeline view's per-step state from `STEP_IDS.len()` (landed;
see "Before you start")

## Goal

Insert a real step, "Check database", between Schedule and Pack archives.
It finds the one database file in the chosen folder and checks every row
against the Database Manager config's limits, read-only. It lists the first
10 problems in the step and writes every problem to a report file in the
folder. Wire it through the GPUI model's copy, status and fixtures.

## Before you start

`crates/filemanager/src/tools/pipeline/view/mod.rs` must size its per-step
state (`rows`, `details`) from `text::STEP_IDS.len()`, not `4`. If it still
says `[FocusHandle; 4]` or `[bool; 4]`, **stop and report** that the UI
prerequisite has not landed; do not edit `view/` yourself.

## Context

Layout (amended 2026-12-02 for the layout milestones L1–L3, which run first): the app is `crates/filemanager` (package and binary `filemanager`, lib `fm_app`); the shared UI (theme, widgets, platform, jobs, probe, `clean_path`) is `crates/fm-ui` (`fm_ui::…`); the screenshot harness is `crates/fm-shoot` (bin `filemanager-shoot`, scenarios in `crates/fm-shoot/src/scenarios/`); the app's test feature is `test-support` (was `shoot`). Clippy is split: `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`, plus `cargo clippy -p fm-shoot --all-targets -- -D warnings`; tests are one `cargo test --workspace` run, the harness's tests included (CI runs the same tests with `cargo nextest run --workspace --profile ci`). CI's `windows-build` job (release exe, screenshots) is off since 2026-12-03, until the Database Manager is done; `linux` and `windows-test` run. List in the PR what only a Windows machine can confirm.

The Pipeline runs a fixed sequence of steps over one folder the user chooses
(`docs/pipeline.md`); each immediate subfolder is a unit of work. A step runs
only after every step before it has passed; Run all stops at the first step
that does not pass. Today's steps: 1 Check required files (`Verify`), 2 Run
batch files (`RunBatch`), 3 Schedule (`Schedule`), 4 Pack archives
(`Tarpack`); all four hooks are stubs returning `StepError::NotImplemented`.

The human asked for a final verification of the database "according to the
toml limits", because SQLite does not enforce them. Decided:

- **Position:** new step 4, **Check database**; Pack archives becomes step 5.
  A database that breaks the limits blocks the archive step.
- **Which database:** the one in the folder itself (`StepInput::root`), not
  in subfolders. **Rule:** the regular files directly in `root` (not
  following symlinks, which are skipped, as `subdirectories()` skips them)
  whose extension, ignoring ASCII case, is in
  `fm_dbmanager::DATABASE_EXTENSIONS` (`db`, `sqlite`, `sqlite3`, `db3`).
  Exactly one: it is checked. None, or more than one: a problem, and nothing
  is checked. The Database Manager's backups (`<name>.<stamp>.bak`) do not
  match.
- **Config:** the app-wide `dbmanager.toml`, path from `input.env.dbmanager_config`
  (M2), read fresh each run. Location unknown, missing, or fail-closed: a
  problem, and the database is not checked. Errors in a usable config: one
  problem each, and the rows are still checked; the step does not pass.
  Warnings are ignored.
- **Problem or failure:** everything about what is checked (the files found,
  the config, a file that is not a database, each violation, the report
  file) is an `Issue` with `subdirectory: None` (the folder as a whole),
  shown inline. `StepError::Failed` only when the check could not read what
  it needed: the database is in use, an I/O error opening it, a database
  error part way, or the folder's files could not be listed.
- **Read-only database:** no writes, no backup, no read-write open (M1
  guarantees it inside `check_database`).
- **Volume (the human, 2026-12-02):** the step lists at most **10**
  problems; the rest are counted, and **every** problem is written to a
  report file in the folder.

### The report file (planner decisions, 2026-12-02)

- **Where and what name:** `database-check-report.txt`, directly in the
  chosen folder (`input.root`), beside the database. The folder holds one
  database, so one fixed name; it is not a database extension, so step 4
  never mistakes it for one, and it is not in a subfolder, so it is in no
  unit of work.
- **When:** written by every run that checks the database to the end
  (passed or not, any number of problems), so the file always describes the
  latest completed check. A run that checks nothing (no or several
  databases, a config that cannot be used, a file that cannot be opened) or
  that fails part way (`StepError::Failed`) writes nothing and leaves an
  earlier report as it was.
- **Contents:** every finding, numbered, in check order (config errors
  first, then violations), the first 10 being exactly the step's listed
  issues. Format below.
- **Replacing:** an existing `database-check-report.txt` is replaced only
  when it is a regular file whose first line is the report's first line
  (`FileManager database check report`): a report this step wrote. Anything
  else with that name (another file, a directory) is never replaced: that
  is problem W2. The write is atomic: a temp file in the same folder,
  synced, then renamed over the old report; on any error the temp file is
  removed and the old report is untouched.
- **A failed write is never silent** (confirmed by the human, with "every
  problem" and "every completed check", 2026-12-02): problem W1 (cannot create, write,
  sync or rename) or W2 (the name is taken), listed **before** the
  findings; the summary says no report was written; the step does not
  pass, even with no other problem. A report that may be missing is never
  a pass for a "final verification".
- **Memory:** findings are streamed to the temp file as M1's sink receives
  them; only the 10 listed are kept in memory.

### Why `fm-pipeline` may depend on `fm-dbmanager`

`CLAUDE.md` says tools never import each other. That rule is about the
tools as apps: the GPUI app's tool modules never import one another. The
Pipeline's steps exist to run other tools' domain logic (`docs/pipeline.md`
already tells hook writers to add `fm-schedule`/`fm-tarpack`), the edge is
one way (no fm-* crate depends on `fm-pipeline`), and `fm-dbmanager`
depends only on `fm-core` (so the CI check that the domain crates never
depend on the GPUI stack still passes). This task rewords the invariant in
`CLAUDE.md` to say so (below). The GPUI `tools/pipeline/` module still
imports nothing from `tools/dbmanager/`.

### What exists (read these)

- `crates/fm-pipeline/src/lib.rs`: `Step`, `Step::ALL`, `Step::hook`,
  `StepEnv`, `StepInput { root, subdirectories, env }`, `StepOutcome
  { summary, issues }`, `Issue { subdirectory: Option<PathBuf>, message }`
  (`None`: the folder as a whole), `StepError`, the tests
  `all_lists_every_step` and `every_step_is_a_stub`.
- `crates/fm-pipeline/src/{verify,batch,schedule,tarpack}.rs`: the stub hooks
  and their doc-comment style.
- `crates/fm-pipeline/src/session/types.rs`: `StepId` (with
  `From<Step>`/`From<StepId>`), `StepIssue`, `StepReport { summary, issues,
  passed }`. `session/core.rs`: `report(outcome)`, `issue_view`.
- `fm_dbmanager` (M1): `check_config(&LoadedConfig) -> Result<(), CheckError>`;
  `check_database(&Path, &LoadedConfig, sink: &mut dyn FnMut(Finding)) ->
  Result<CheckReport, CheckError>`, which passes every finding to the sink
  in check order (all `Finding::ConfigError(ConfigDiagnostic)` first, then
  every `Finding::Violation(Violation)`) and keeps none;
  `CheckReport { tables, rows, config_errors, violations }` (counts);
  `Violation { object, field, issue: FieldIssue, value }` (object, field
  and value already escaped onto one line); `escape_text(&str) -> String`;
  `CheckError { ConfigLocationUnknown, ConfigMissing(PathBuf),
  ConfigFailClosed(String), Open(OpenError), Interrupted { message,
  tables_checked, tables_total } }`, `OpenError`, `LoadedConfig::load`,
  `LoadedConfig::location_unknown`, `ConfigDiagnostic { line, message, .. }`,
  `DATABASE_EXTENSIONS`, `config::FILE_NAME`. Tests in
  `crates/fm-dbmanager/src/session/tests/check.rs` show how to build a
  database from `examples/dbmanager/schema.sql`.
- `fm_core::time::utc_display(SystemTime) -> String` (M1):
  `2026-12-02 14:03:11 UTC`.
- GPUI: `crates/filemanager/src/tools/pipeline/text.rs` (`step_copy`,
  `STEP_IDS`, `problems_label`, `status_label`), `model.rs`
  (`StepStatus::Problems(n)` from `report.issues.len()`, `step_status`),
  `fixtures.rs` (`FixturePipeline`, arrays `[_; 4]`, `Behavior`,
  `PipelineFixture`, `report(..)`), `tests.rs` (model tests, some listing
  the later steps).

### Rules that bind this task

1. Tests that touch the filesystem run in a `tempfile::tempdir()`; the
   config in every test is a temp-dir file passed through `StepEnv`. No test
   calls `app::dirs` or reads `%ProgramData%`.
2. The step never writes the database and never takes a backup (the check
   opens read-only; SQLite's WAL side files, if any, are SQLite's). The
   **only** file it creates or changes in the folder is
   `database-check-report.txt`, and it replaces that file only when it is a
   report this step wrote. Its temp file never outlives the step (removed
   on every error path; `tempfile`'s drop does it).
3. Destructive operations are never silent: replacing the old report is
   stated in the summary (S1 names the report every time), and every failed
   write is an issue (W1, W2).
4. No rule is re-implemented in `fm-pipeline`: limits are checked only by
   `fm_dbmanager::check_database`; one-line escaping only by
   `fm_dbmanager::escape_text`; UTC formatting only by `fm_core::time`.
5. Paths stay `Path`/`PathBuf`; file names and paths shown in messages and
   in the report use `to_string_lossy`/`display()`; a path that is not valid
   Unicode is a problem, never a panic.
6. `cargo fmt` clean; clippy `pedantic`, `-D warnings`; scoped `#[expect]`
   only.
7. The GPUI view (`tools/pipeline/view/`) and `crates/fm-shoot/src/scenarios/`
   are the ui-implementer's: do not edit them. The model exposes what they
   need.
8. No new `PipelineErrorKind`.

### What to build

**1. The step.** `Step::CheckDatabase` and `StepId::CheckDatabase` (doc:
"Check the folder's database against the Database Manager config's
limits."), placed between `Schedule` and `Tarpack` in the enums, in
`Step::ALL`, in both `From` impls, and in `all_lists_every_step`.
`Step::hook` maps it to `dbcheck::check_database`. `every_step_is_a_stub`
keeps checking the four stubs only (rename it or filter the new step out).
Update the crate doc comment's step list.

**2. Unlisted problems and the report path.** Add to `StepOutcome`:

```rust
/// Problems found but not in `issues` (the step lists only some). Default 0.
pub unlisted: u32,
/// A file this run wrote in the folder that holds its full results.
/// `None` when it wrote none.
pub report: Option<PathBuf>,
```

and the same two fields to `StepReport`. `report()` copies them;
`passed = issues.is_empty() && unlisted == 0`. The GPUI model's
`StepStatus::Problems(n)` uses `issues.len() + unlisted` (saturating).
`text.rs` gains

```rust
/// Under a step's problems when some are not listed:
/// "1 more problem is not listed here." / "{n} more problems are not listed here."
pub fn not_listed(n: u32) -> String
```

(the view renders it and the report path; that is the UI task's. Opening
the report from the app is M3b.)

**3. The hook**, `crates/fm-pipeline/src/dbcheck.rs` (or `src/dbcheck/`
with `mod.rs`, `report.rs` and `tests.rs`):

```rust
/// Problems listed in the step at most; the rest are counted in `unlisted`.
/// Every problem is in the report.
pub const MAX_LISTED: usize = 10;
/// The report's file name, directly in the chosen folder.
pub const REPORT_FILE_NAME: &str = "database-check-report.txt";
/// The report's first line; an existing file is replaced only if it starts
/// with this line.
pub const REPORT_FIRST_LINE: &str = "FileManager database check report";

/// Hook: step 4, check the folder's database against the Database Manager
/// config's limits. Never writes the database; writes the report.
pub fn check_database(input: StepInput<'_>) -> Result<StepOutcome, StepError>;
```

Flow:

1. List `input.root`'s entries (one `read_dir`; error → `Failed(F4)`),
   keep regular files with a database extension, sort.
2. Config: `LoadedConfig::load(path)` when `input.env.dbmanager_config` is
   `Some(path)`, else `LoadedConfig::location_unknown()`.
3. If the files found are not exactly one: issue N1 or N2, plus, if
   `check_config` fails, its issue (C1–C3); summary S2; return `Ok`. No
   report.
4. `check_config` fails → C1/C2/C3, summary S2, `Ok`. No report.
5. **Prepare the report** (`report.rs`): record `started =
   SystemTime::now()`; create a temp file in `input.root`
   (`tempfile::Builder::new().prefix(".database-check-report.").suffix(".tmp").tempfile_in(root)`),
   wrapped in a `BufWriter`; write the header. If creating or writing it
   fails, keep the error (it becomes W1) and go on without a file: the
   check still runs and still lists 10.
6. `check_database(file, &config, &mut sink)`. The sink, per finding:
   formats its line (C4 or V, below); if fewer than `MAX_LISTED` issues are
   kept, keeps it as an `Issue`; writes `{n}. {line}` to the report while
   the report has no error (on the first write error, keep the error,
   drop the file, stop writing).
7. Result of the check:
   - `Err(ConfigLocationUnknown | ConfigMissing | ConfigFailClosed)` (cannot
     happen after step 4, map it the same way for safety) → C1/C2/C3, S2,
     `Ok`. Drop the temp file.
   - `Err(Open(NotADatabase(..)))` → O1; `Open(NotUnicode(..))` → O2;
     `Open(NotAFile(..))` → O3 (each an issue, summary S2, `Ok`).
     `Open(Busy(..))` → `Failed(F1)`; `Open(Io(..))` or `Open(NotAbsolute(..))`
     → `Failed(F2)`. Drop the temp file in every case.
   - `Err(Interrupted { .. })` → `Failed(F3)`. Drop the temp file.
   - `Ok(counts)`: finish the report (footer), flush, `sync_all`, then
     **replace**: if `root/REPORT_FILE_NAME` does not exist, or is a
     regular file (not following symlinks) whose first line (read at most
     the first 256 bytes, up to the first `\r` or `\n`) equals
     `REPORT_FIRST_LINE`, persist the temp file over it
     (`NamedTempFile::persist`); otherwise W2 and drop the temp file. Any
     error here → W1 and drop the temp file. Then the outcome: issues = W1
     or W2 if any, then the kept findings (at most 10); `unlisted = total -
     kept` (saturating into `u32`, where `total = config_errors +
     violations`); `report = Some(root.join(REPORT_FILE_NAME))` when
     persisted; summary S1 when persisted, S1b otherwise.

Every issue has `subdirectory: None`. `{file}` is the database's file name
(`file_name().to_string_lossy()`), `{path}` the config path's `display()`,
`{config}` the config path's file name, `{report}` = `REPORT_FILE_NAME`,
`{error}` the `io::Error`'s `Display`.

**Copy (exact).** Plurals: "1 table" / "{n} tables", "1 row" / "{n} rows",
"1 problem" / "{n} problems". Numbers are plain digits.

| Id | Text |
|---|---|
| N1 | `No database was found in this folder. Put the database file (.db, .sqlite, .sqlite3 or .db3) directly in the folder, not in a subfolder.` |
| N2 | `{n} database files were found in this folder: {names}. Keep only one, so it is clear which to check.` (`{names}`: file names, sorted, joined by `, `) |
| C1 | `The Database Manager config's location could not be determined, so there are no limits to check against.` |
| C2 | `The Database Manager config was not found at {path}, so there are no limits to check against.` |
| C3 | `The Database Manager config at {path} cannot be used ({reason}), so there are no limits to check against.` |
| C4 | `{config}, line {line}: {message}`, or `{config}: {message}` when the diagnostic has no line (`{message}` through `fm_dbmanager::escape_text`) |
| O1 | `{file} is not a SQLite database, or it is damaged.` |
| O2 | `{file} cannot be opened because its name is not valid Unicode. Rename it.` |
| O3 | `{file} is no longer in the folder.` |
| V | `{object}, {field}: {issue.message}`, then ` Stored value: {value}` when `value` is `Some` (example: `Books "Dune" (#12), Pages: The value is below the minimum of 1. Stored value: 0`) |
| W1 | `The report {report} could not be written in this folder: {error}. Only the problems listed here are shown.` |
| W2 | `{report} is already in this folder and was not written by this step, so it was not replaced. Rename or move it, then run this step again.` |
| S1 | `{file}: {t} tables and {r} rows checked. Every problem is in {report}.` when there are problems; `{file}: {t} tables and {r} rows checked. No problems were found.` when there are none (the view's report row names the file under it on every run that wrote one) |
| S1b | `{file}: {t} tables and {r} rows checked. No report was written.` |
| S2 | `The database was not checked.` |
| F1 | `{file} is in use by another program. Nothing was checked; run this step again when it is free.` |
| F2 | `{file} could not be opened: {detail}. Nothing was checked.` (`{detail}`: the `OpenError`'s message) |
| F3 | `Checking {file} stopped after {k} of {m} tables: {message}` |
| F4 | `The folder's files could not be listed: {error}. Nothing was checked.` |

**The report's format (exact).** UTF-8, no byte-order mark, lines ended by
CRLF (`\r\n`: the app is Windows-only, and every Windows editor shows it).
Paths with `display()`; times with `fm_core::time::utc_display`.

```
FileManager database check report
Database: {file}
Folder: {root display}
Config: {config path display}
Started: {started}

1. {first finding's line, C4 or V}
2. {…}

Finished: {finished}
Result: {t} tables and {r} rows checked, {k} problems.
```

- A blank line follows `Started:`; the numbered lines follow, one per
  finding, numbered from 1 with no padding; a blank line precedes
  `Finished:`.
- With no findings, the numbered lines are replaced by the one line
  `No problems were found.`, and the result reads `…checked, no problems.`
- `{k}` uses the plural rule above ("1 problem").

**4. Dependencies.** `crates/fm-pipeline/Cargo.toml`: `fm-dbmanager = {
path = "../fm-dbmanager" }`, `fm-core = { path = "../fm-core" }` (for
`time`), `tempfile = { workspace = true }` as a normal dependency (it is
already a dev-dependency; move it). All three are already in the app's
graph, so the exe gains no crate. Dev-dependency `rusqlite` only if the
tests need it directly (prefer building test databases through a helper;
if added, the same version and features as `fm-dbmanager`'s).

**5. GPUI copy, model, fixtures** (`crates/filemanager/src/tools/pipeline/`):

- `text.rs`: `STEP_IDS` gains `StepId::CheckDatabase` between `Schedule`
  and `Tarpack` (`[StepId; 5]`); `step_copy(StepId::CheckDatabase)`:
  title `Check database`; description `Checks every row of the database in
  this folder against the Database Manager's limits and writes every
  problem to database-check-report.txt. The database is not changed.`;
  `confirm: None` (it writes only its own report). `not_listed` as above.
- `model.rs`: `StepStatus::Problems` counts `unlisted` too. Nothing else is
  expected to change; if something does, say why in the hand-off.
- `fixtures.rs`: every `[_; 4]` becomes `[_; STEP_IDS.len()]`; `report(..)`
  sets `unlisted: 0, report: None`. Add one general variant (the UI plan's
  request R2: its view task scripts a step 4 that **passes** with a report,
  through `FixturePipeline::chosen().all_pass().with_behavior(StepId::CheckDatabase, ..)`):

  ```rust
  /// Runs to the end with exactly this result; passes when `issues` is
  /// empty and `unlisted == 0`.
  Report {
      summary: String,
      /// `(subfolder, message)`, as in `Problems`.
      issues: Vec<(Option<String>, String)>,
      unlisted: u32,
      report: Option<PathBuf>,
  },
  ```

  The existing variants keep their meaning (`unlisted: 0, report: None`).
  Three new `PipelineFixture`s, built with `Behavior::Report`, mapped in
  `from_fixture`. Their report path is `<the fixture's folder>\database-check-report.txt`
  (a path only; the fixture writes no file):
  - `Database`: `chosen()` with steps 1–3 passed (summaries `12 folders
    checked`, `12 batch files run`, `12 folders scheduled`) and step 4
    "problems": summary `library.db: 6 tables and 1204 rows checked. Every problem is in database-check-report.txt.`,
    issues (all `subdirectory: None`):
    `Books "Dune" (#12), Pages: The value is below the minimum of 1. Stored value: 0`;
    `Members #4, Email: The text does not match the required pattern. Stored value: bob(at)example.com`;
    `Loans #31, Loan period: The value is above the maximum of 90d. Stored value: 120d`;
    `unlisted: 0`. Step 5 is locked.
  - `DatabaseMany`: as `Database`, with 10 generated issues
    (`Books #{n}, Pages: The value is below the minimum of 1. Stored value: 0`,
    n = 1..=10) and `unlisted: 412`.
  - `DatabaseNoReport`: as `Database`, with W1 first
    (`The report database-check-report.txt could not be written in this folder: Access is denied. (os error 5). Only the problems listed here are shown.`),
    summary S1b, `report: None`.
  Document the three in the enum like the others.
- `tests.rs`: update tests that list the later or locked steps to include
  `CheckDatabase`; add the model tests below.

**6. `CLAUDE.md`:**

- Status: the Pipeline is "`pipeline`: five steps; step 4, Check database,
  is real (over `fm-dbmanager`) and writes `database-check-report.txt` in
  the folder; the other four hooks are stubs".
- Layout, `fm-pipeline`: "Depends on `fm-dbmanager` (the database
  check)"; the hooks list is verify, batch, schedule, dbcheck,
  tarpack; dbcheck is real.
- Invariants: replace "Tools never import each other; shared code goes in
  `fm-core`." with: "The app's tool modules never import each other. A
  domain crate never depends on another tool's crate, except `fm-pipeline`,
  whose steps run other tools' domain logic (`fm-dbmanager`, `fm-schedule`,
  `fm-tarpack`); none of them depends on `fm-pipeline`. Shared code goes in
  `fm-core`." (The human approved this wording.) `CLAUDE.md`'s wording
  has changed since (gpui-migration M10, landed): its invariant now reads
  "Tools never import each other (a test in `crates/filemanager` checks
  it); shared domain code goes in `fm-core`, shared UI code in `fm-ui`."
  Apply the approved meaning to that sentence, keeping its "(a test …
  checks it)" and "shared UI code in `fm-ui`" parts, and update the
  Layout line "tools never import each other" under `src/tools/` to match
  if needed. Say in the hand-off what you changed.

## Files

Create: `crates/fm-pipeline/src/dbcheck.rs` (with its tests), or a
`src/dbcheck/` module (`mod.rs`, `report.rs`, `tests.rs`).

Edit: `crates/fm-pipeline/{Cargo.toml, src/lib.rs, src/session/core.rs,
src/session/types.rs, src/session/tests.rs}`; `Cargo.lock`;
`crates/filemanager/src/tools/pipeline/{text.rs, model.rs, fixtures.rs,
tests.rs}`; `CLAUDE.md`.

Do not touch: `crates/fm-dbmanager`, `crates/fm-core` (report a gap
instead), the GPUI `view/` and `crates/fm-shoot/src/scenarios/`, `docs/`
(M4), any other tool.

## Acceptance criteria

- `Step::ALL` and `STEP_IDS` are Verify, RunBatch, Schedule, CheckDatabase,
  Tarpack; the session snapshot lists five steps; Tarpack is locked until
  CheckDatabase passes (`PreviousStepNotPassed` otherwise).
- Folder with one valid database and a config it satisfies: passes, summary
  S1 (no-problem form) with the right counts, no issues, `unlisted == 0`,
  `report == Some(root/database-check-report.txt)`, and the report reads
  exactly as the format says (compare the whole text with the two time
  lines' values replaced).
- Each copy row N1–N2, C1–C4, O1–O3, V, W1–W2, S1 (both forms), S1b, S2,
  F1–F4 is produced by a test, compared as an exact string.
- None and several databases: nothing is opened (the several-database test
  makes every candidate a non-database file; the result is N2, not O1), and
  no report or temp file is created.
- No database and a missing config: both N1 and C2, in that order.
- Upper-case extensions (`LIBRARY.DB`) count; `library.db.20261201T101010Z.bak`,
  a `library.db` *directory*, a database inside a subfolder, and
  `database-check-report.txt` itself do not.
- 25 findings (2 config errors, 23 violations): 10 issues (the 2 config
  errors, then the first 8 violations), `unlisted == 15`, the step does not
  pass, the GPUI model's status is `Problems(25)`, and the report has 25
  numbered lines whose first 10 equal the issues' messages.
- The report replaces an earlier report of its own (first line matches), and
  does not replace a different file of that name (W2; that file's bytes are
  unchanged) or a directory of that name (W2).
- Not writable: with the folder made read-only (Unix permission bits in the
  test; skip with a printed reason if the test runs as root, where they do
  not apply), the check still runs, lists 10, W1 comes first, summary S1b,
  `report == None`, the step does not pass, and no temp file remains. A
  write failure part way is covered by the report writer's unit test with
  a writer that fails after N bytes.
- An old report survives every run that does not check to the end (no
  database, a config that cannot be used, O1, F1–F3): its bytes are
  unchanged and no temp file remains.
- Apart from the report, the folder's listing and every file's bytes are
  identical before and after the step (rollback-journal database).
- The hook is reached through `Core` with a real `StepEnv`: a session test
  with fake passing hooks for steps 1–3 (`with_hooks`) runs step 4 for real
  over a temp folder and a temp config.
- `StepReport` carries `unlisted` and `report` from the outcome.
- The `fm-pipeline` crate builds with no GPUI dependency:
  `cargo tree -p fm-pipeline -i gpui-pre` matches nothing.
- Fixtures `Database`, `DatabaseMany` and `DatabaseNoReport` give the states
  above; `FixturePipeline` mirrors the five-step order rules.
- `Behavior::Report` with no issues, `unlisted: 0` and a report path makes
  step 4 pass with `report: Some(..)`; with `unlisted > 0` and no issues it
  does not pass.
- `cargo fmt --all --check`, `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D
  warnings`, `cargo clippy -p fm-shoot --all-targets -- -D warnings`, `cargo test --workspace` pass.

## Tests proving completion

`fm-pipeline` (`dbcheck` tests): `passes_clean_database`,
`no_database_found`, `several_databases_found`,
`no_database_and_missing_config`, `extension_case_and_backups`,
`database_directory_and_subfolder_ignored`, `config_location_unknown`,
`config_missing`, `config_fail_closed`, `config_errors_listed_and_rows_checked`,
`not_a_database`, `violation_message_format`, `lists_ten_counts_unlisted`,
`report_has_every_finding_in_order`, `report_format_no_problems`,
`report_replaces_own_report`, `report_name_taken_by_other_file`,
`report_name_taken_by_directory`, `report_folder_not_writable`,
`report_write_fails_part_way`, `no_report_when_not_checked`,
`busy_database_fails`, `leaves_folder_untouched_but_report`. Session:
`check_database_runs_after_schedule_through_core`,
`tarpack_locked_until_check_database_passes`, `unlisted_blocks_passing`,
`report_path_reaches_step_report`. `lib.rs`: `all_lists_every_step`
(five), the stub test (four).

`filemanager` (`tools/pipeline/tests.rs`):
`five_steps_in_order`, `check_database_copy`, `status_counts_unlisted`,
`database_fixture_state`, `database_many_fixture_state`,
`database_no_report_fixture_state`, `behavior_report_can_pass_with_report`,
`not_listed_copy`, and the updated lock tests.

```sh
cargo test -p fm-pipeline -p filemanager
cargo test --workspace --exclude fm-shoot
cargo test -p fm-shoot
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## Out of scope

- Rendering: the "not listed" line, the report's path, five-step view
  tests, any screenshot scenario (the UI tasks; they consume `not_listed`,
  `unlisted`, `report`, `Behavior::Report` and the three fixtures). The
  manual's images and their references (a later CI task, after the Database
  Manager is done).
- Opening the report from the app (M3b).
- `docs/pipeline.md`, `docs/dbmanager-config.md`, the manual (M4).
- Implementing the other four hooks.

## Risks

- The view panics on a fifth step if the UI prerequisite has not landed:
  check first (see "Before you start").
- Model and view tests that hard-code four steps or "Tarpack is last but one"
  assumptions will fail; fix the model's, report the view's to the reviewer
  (they are the UI task's).
- A user's config at the real `%ProgramData%` path is never read by tests;
  a test that accidentally goes through `RealPipeline::new()` panics by
  design (M2).
- The check between "is this our report?" and the rename is not atomic: a
  file put there in between would be replaced. Accepted (the window is
  milliseconds, in a folder the step is processing); say so in a comment.
- A crash between creating and persisting leaves a
  `.database-check-report.*.tmp` in the folder. Accepted; M4 documents it.
- Read-only-folder tests depend on Unix permissions on Linux; Windows ACLs
  behave differently. List "W1 on a read-only Windows folder" among what
  only Windows can confirm.
