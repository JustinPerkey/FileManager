# M3 — Pipeline step 4 "Check database"

Status: awaiting approval
Project: pipeline-dbcheck   Depends on: layout L3 (landed); M1 and M2 (landed), and the UI task
that sizes the Pipeline view's per-step state from `STEP_IDS.len()` (landed;
see "Before you start")

## Goal

Insert a real step, "Check database", between Schedule and Pack archives:
it finds the one database file in the chosen folder and checks every row
against the Database Manager config's limits, read-only, reporting each
violation as a problem; wire it through the GPUI model's copy and fixtures,
and keep the Tauri app building.

## Before you start

`crates/filemanager/src/tools/pipeline/view/mod.rs` must size its per-step
state (`rows`, `details`) from `text::STEP_IDS.len()`, not `4`. If it still
says `[FocusHandle; 4]` or `[bool; 4]`, **stop and report** that the UI
prerequisite has not landed; do not edit `view/` yourself.

## Context

Layout (amended 2026-12-02 for the layout milestones L1–L3, which run first): the app is `crates/filemanager` (package and binary `filemanager`, lib `fm_app`); the shared UI (theme, widgets, platform, jobs, probe, `clean_path`) is `crates/fm-ui` (`fm_ui::…`); the screenshot harness is `crates/fm-shoot` (bin `filemanager-shoot`, scenarios in `crates/fm-shoot/src/scenarios/`); the app's test feature is `test-support` (was `shoot`). Workspace-wide cargo runs exclude the harness: `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`, `cargo test --workspace --exclude fm-shoot`, plus `cargo clippy -p fm-shoot --all-targets -- -D warnings` and `cargo test -p fm-shoot`. Windows CI may still be down: list in the PR what only Windows can confirm.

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
  problem each, and the rows are still checked. Warnings are ignored.
- **Problem or failure:** everything about what is checked (the files found,
  the config, a file that is not a database, each violation) is an `Issue`
  with `subdirectory: None` (the folder as a whole), shown inline.
  `StepError::Failed` only when the check could not read what it needed:
  the database is in use, an I/O error opening it, a database error part
  way, or the folder's files could not be listed.
- **Read-only:** no writes, no backup, no read-write open (M1 guarantees it
  inside `check_database`).
- **Volume:** at most 100 violations are listed; the rest are counted.

### Why `fm-pipeline` may depend on `fm-dbmanager`

`CLAUDE.md` says tools never import each other. That rule is about the
tools as apps: the GPUI app's tool modules never import one another. The
Pipeline's steps exist to run other tools' domain logic (`docs/pipeline.md`
already tells hook writers to add `fm-schedule`/`fm-tarpack`), the edge is
one way (no fm-* crate depends on `fm-pipeline`), and `fm-dbmanager`
depends only on `fm-core` (so the CI check that fm-* crates never depend on
tauri or the GPUI stack still passes). This task rewords the invariant in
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
- `crates/fm-pipeline/src/session/types.rs`: `StepId` (ts-rs exported, with
  `From<Step>`/`From<StepId>`), `StepIssue`, `StepReport { summary, issues,
  passed }`. `session/core.rs`: `report(outcome)`, `issue_view`.
- `fm_dbmanager` (M1): `check_config(&LoadedConfig) -> Result<(), CheckError>`,
  `check_database(&Path, &LoadedConfig, max_listed) -> Result<CheckReport,
  CheckError>`, `CheckReport { tables, rows, violations, total,
  config_errors }`, `Violation { object, field, issue: FieldIssue, value }`,
  `CheckError { ConfigLocationUnknown, ConfigMissing(PathBuf),
  ConfigFailClosed(String), Open(OpenError), Interrupted { message,
  tables_checked, tables_total } }`, `OpenError`, `LoadedConfig::load`,
  `LoadedConfig::location_unknown`, `ConfigDiagnostic { line, message, .. }`,
  `DATABASE_EXTENSIONS`, `config::FILE_NAME`. Tests in
  `crates/fm-dbmanager/src/session/tests/check.rs` show how to build a
  database from `examples/dbmanager/schema.sql`.
- GPUI: `crates/filemanager/src/tools/pipeline/text.rs` (`step_copy`,
  `STEP_IDS`, `problems_label`, `status_label`), `model.rs`
  (`StepStatus::Problems(n)` from `report.issues.len()`, `step_status`),
  `fixtures.rs` (`FixturePipeline`, arrays `[_; 4]`, `Behavior`,
  `PipelineFixture`, `report(..)`), `tests.rs` (model tests, some listing
  the later steps).
- Tauri (kept building only): `apps/desktop/src-tauri/src/generated_types.rs`
  (the regenerate test), `apps/desktop/src/lib/generated/StepId.ts`,
  `apps/desktop/src/tools/pipeline/steps.ts` (`stepCopy: Record<StepId, ..>`),
  `apps/desktop/src/tools/pipeline/PipelineView.test.tsx` (`IDS`, title
  lists). **If `apps/desktop` no longer exists, skip every Tauri item.**

### Rules that bind this task

1. Tests that touch the filesystem run in a `tempfile::tempdir()`; the
   config in every test is a temp-dir file passed through `StepEnv`. No test
   calls `app::dirs` or reads `%ProgramData%`.
2. The step never writes: no file is created, changed or removed in the
   folder (the check opens read-only; SQLite's WAL side files, if any, are
   SQLite's).
3. No rule is re-implemented in `fm-pipeline`: limits are checked only by
   `fm_dbmanager::check_database`.
4. Paths stay `Path`/`PathBuf`; file names shown in messages use
   `to_string_lossy`; a path that is not valid Unicode is a problem, never a
   panic.
5. `cargo fmt` clean; clippy `pedantic`, `-D warnings`; scoped `#[expect]`
   only.
6. The GPUI view (`tools/pipeline/view/`) and `shoot/scenarios/` are the
   ui-implementer's: do not edit them. The model exposes what they need.
7. No new `PipelineErrorKind`.

### What to build

**1. The step.** `Step::CheckDatabase` and `StepId::CheckDatabase` (doc:
"Check the folder's database against the Database Manager config's
limits."), placed between `Schedule` and `Tarpack` in the enums, in
`Step::ALL`, in both `From` impls, and in `all_lists_every_step`.
`Step::hook` maps it to `dbcheck::check_database`. `every_step_is_a_stub`
keeps checking the four stubs only (rename it or filter the new step out).
Update the crate doc comment's step list.

**2. Unlisted problems.** Add to `StepOutcome` `pub unlisted: u32` (problems
found but not listed; default 0) and to `StepReport` `pub unlisted: u32`
with `#[ts(skip)]` and a comment ("not mirrored: the Tauri UI is being
removed and never reaches this step"). `report()` copies it;
`passed = issues.is_empty() && unlisted == 0`. The GPUI model's
`StepStatus::Problems(n)` uses `issues.len() + unlisted` (saturating).
`text.rs` gains

```rust
/// Under a step's problems when some are not listed:
/// "1 more problem is not listed." / "{n} more problems are not listed."
pub fn not_listed(n: u32) -> String
```

(the view renders it; that is the UI task's).

**3. The hook**, `crates/fm-pipeline/src/dbcheck.rs`:

```rust
/// Problems listed at most; the rest are counted in `unlisted`.
pub const MAX_LISTED: usize = 100;

/// Hook: step 4, check the folder's database against the Database Manager
/// config's limits. Read-only.
pub fn check_database(input: StepInput<'_>) -> Result<StepOutcome, StepError>;
```

Flow:

1. List `input.root`'s entries (one `read_dir`; error →
   `Failed(F4)`), keep regular files with a database extension, sort.
2. Config: `LoadedConfig::load(path)` when `input.env.dbmanager_config` is
   `Some(path)`, else `LoadedConfig::location_unknown()`.
3. If the files found are not exactly one: issue N1 or N2, plus, if
   `check_config` fails, its issue (C1–C3); summary S2; return `Ok`.
4. `check_database(file, &config, MAX_LISTED)`:
   - `Err(ConfigLocationUnknown | ConfigMissing | ConfigFailClosed)` → issue
     C1/C2/C3, summary S2, `Ok`.
   - `Err(Open(NotADatabase(..)))` → O1; `Open(NotUnicode(..))` → O2;
     `Open(NotAFile(..))` → O3 (each an issue, summary S2, `Ok`).
     `Open(Busy(..))` → `Failed(F1)`; `Open(Io(..))` or `Open(NotAbsolute(..))`
     → `Failed(F2)`.
   - `Err(Interrupted { .. })` → `Failed(F3)`.
   - `Ok(report)`: one issue C4 per `config_errors` entry, then one issue V
     per violation, in order; `unlisted = total - violations.len()`
     (saturating into `u32`); summary S1.

Every issue has `subdirectory: None`. `{file}` is the database's file name
(`file_name().to_string_lossy()`), `{path}` the config path's `display()`,
`{config}` the config path's file name.

**Copy (exact).** Plurals: "1 table" / "{n} tables", "1 row" / "{n} rows",
"1 more problem" / "{n} more problems". Numbers are plain digits.

| Id | Text |
|---|---|
| N1 | `No database was found in this folder. Put the database file (.db, .sqlite, .sqlite3 or .db3) directly in the folder, not in a subfolder.` |
| N2 | `{n} database files were found in this folder: {names}. Keep only one, so it is clear which to check.` (`{names}`: file names, sorted, joined by `, `) |
| C1 | `The Database Manager config's location could not be determined, so there are no limits to check against.` |
| C2 | `The Database Manager config was not found at {path}, so there are no limits to check against.` |
| C3 | `The Database Manager config at {path} cannot be used ({reason}), so there are no limits to check against.` |
| C4 | `{config}, line {line}: {message}`, or `{config}: {message}` when the diagnostic has no line |
| O1 | `{file} is not a SQLite database, or it is damaged.` |
| O2 | `{file} cannot be opened because its name is not valid Unicode. Rename it.` |
| O3 | `{file} is no longer in the folder.` |
| V | `{object}, {field}: {issue.message}`, then ` Stored value: {value}` when `value` is `Some` (example: `Books "Dune" (#12), Pages: The value is below the minimum of 1. Stored value: 0`) |
| S1 | `{file}: {t} tables and {r} rows checked.` |
| S2 | `The database was not checked.` |
| F1 | `{file} is in use by another program. Nothing was checked; run this step again when it is free.` |
| F2 | `{file} could not be opened: {detail}. Nothing was checked.` (`{detail}`: the `OpenError`'s message) |
| F3 | `Checking {file} stopped after {k} of {m} tables: {message}` |
| F4 | `The folder's files could not be listed: {error}. Nothing was checked.` |

**4. Dependency.** `crates/fm-pipeline/Cargo.toml`: `fm-dbmanager = { path =
"../fm-dbmanager" }`; dev-dependency `rusqlite` only if the tests need it
directly (prefer building test databases through a helper; if `rusqlite` is
added, use the same version and features as `fm-dbmanager`'s).

**5. GPUI copy, model, fixtures** (`crates/filemanager/src/tools/pipeline/`):

- `text.rs`: `STEP_IDS` gains `StepId::CheckDatabase` between `Schedule`
  and `Tarpack` (`[StepId; 5]`); `step_copy(StepId::CheckDatabase)`:
  title `Check database`; description `Checks every row of the database in
  this folder against the Database Manager's limits. Nothing is changed.`;
  `confirm: None`. `not_listed` as above.
- `model.rs`: `StepStatus::Problems` counts `unlisted` too. Nothing else is
  expected to change; if something does, say why in the hand-off.
- `fixtures.rs`: every `[_; 4]` becomes `[_; STEP_IDS.len()]`; `report(..)`
  sets `unlisted: 0`; a `Behavior` that produces a report with `unlisted > 0`;
  two new `PipelineFixture`s, mapped in `from_fixture`:
  - `Database`: `chosen()` with steps 1–3 passed (summaries `12 folders
    checked`, `12 batch files run`, `12 folders scheduled`) and step 4
    "problems": summary `library.db: 6 tables and 1204 rows checked.`,
    issues (all `subdirectory: None`):
    `Books "Dune" (#12), Pages: The value is below the minimum of 1. Stored value: 0`;
    `Members #4, Email: The text does not match the required pattern. Stored value: bob(at)example.com`;
    `Loans #31, Loan period: The value is above the maximum of 90d. Stored value: 120d`.
    Step 5 is locked.
  - `DatabaseMany`: as `Database`, with 100 generated issues
    (`Books #{n}, Pages: The value is below the minimum of 1. Stored value: 0`,
    n = 1..=100) and `unlisted: 412`.
  Document both in the enum like the others.
- `tests.rs`: update tests that list the later or locked steps to include
  `CheckDatabase`; add the model tests below.

**6. Tauri keep-green** (skip if `apps/desktop` is gone): run the regenerate
command (`UPDATE_GENERATED=1 cargo test -p filemanager --lib
generated_types_are_current`) so `lib/generated/StepId.ts` gains
`"CheckDatabase"` (`StepReport.ts` must not change: `unlisted` is skipped);
add `CheckDatabase` to `stepCopy` in `steps.ts` with the same title,
description and `confirm: null`, between `Schedule` and `Tarpack`; update
`PipelineView.test.tsx`'s `IDS` and any title list so `npm run typecheck`,
`npm run lint` and `npm run test` pass. Nothing else in `apps/desktop`.

**7. `CLAUDE.md`:**

- Status: the Pipeline is "`pipeline`: five steps; step 4, Check database,
  is real (over `fm-dbmanager`), the other four hooks are stubs".
- Layout, `fm-pipeline`: "Depends on `fm-dbmanager` (the database
  check)"; the hooks list is verify, batch, schedule, dbcheck,
  tarpack; dbcheck is real.
- Invariants: replace "Tools never import each other; shared code goes in
  `fm-core`." with: "The app's tool modules never import each other. A
  domain crate never depends on another tool's crate, except `fm-pipeline`,
  whose steps run other tools' domain logic (`fm-dbmanager`, `fm-schedule`,
  `fm-tarpack`); none of them depends on `fm-pipeline`. Shared code goes in
  `fm-core`." (This wording is part of this plan's approval.)

## Files

Create: `crates/fm-pipeline/src/dbcheck.rs` (with its tests, or a
`src/dbcheck/` module with `tests.rs`).

Edit: `crates/fm-pipeline/{Cargo.toml, src/lib.rs, src/session/core.rs,
src/session/types.rs, src/session/tests.rs}`; `Cargo.lock`;
`crates/filemanager/src/tools/pipeline/{text.rs, model.rs, fixtures.rs,
tests.rs}`; Tauri items in step 6; `CLAUDE.md`.

Do not touch: `crates/fm-dbmanager` (report a gap instead), the GPUI
`view/` and `shoot/scenarios/`, `docs/` (M4), any other tool.

## Acceptance criteria

- `Step::ALL` and `STEP_IDS` are Verify, RunBatch, Schedule, CheckDatabase,
  Tarpack; the session snapshot lists five steps; Tarpack is locked until
  CheckDatabase passes (`PreviousStepNotPassed` otherwise).
- Folder with one valid database and a config it satisfies: passes, summary
  S1 with the right counts, no issues, `unlisted == 0`.
- Each copy row N1–N2, C1–C4, O1–O3, V, S1–S2, F1–F4 is produced by a test,
  compared as an exact string.
- None and several databases: nothing is opened (the several-database test
  makes every candidate a non-database file; the result is N2, not O1).
- No database and a missing config: both N1 and C2, in that order.
- Upper-case extensions (`LIBRARY.DB`) count; `library.db.20261201T101010Z.bak`,
  a `library.db` *directory*, and a database inside a subfolder do not.
- More than `MAX_LISTED` violations: 100 issues, `unlisted` = the rest, the
  step does not pass, and the GPUI model's status is `Problems(100 + unlisted)`.
- The folder's listing and every file's bytes are identical before and after
  the step (rollback-journal database).
- The hook is reached through `Core` with a real `StepEnv`: a session test
  with fake passing hooks for steps 1–3 (`with_hooks`) runs step 4 for real
  over a temp folder and a temp config.
- The `fm-pipeline` crate builds with no tauri or GPUI dependency:
  `cargo tree -p fm-pipeline -i tauri` and `-i gpui-pre` match nothing.
- Fixtures `Database` and `DatabaseMany` give the states above;
  `FixturePipeline` mirrors the five-step order rules.
- With `apps/desktop` present: the generated-types test passes,
  `StepReport.ts` is unchanged, and `npm run typecheck && npm run lint &&
  npm run test` pass.
- `cargo fmt --all --check`, `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D
  warnings`, `cargo clippy -p fm-shoot --all-targets -- -D warnings`, `cargo test --workspace --exclude fm-shoot` pass.

## Tests proving completion

`fm-pipeline` (`src/dbcheck` tests): `passes_clean_database`,
`no_database_found`, `several_databases_found`,
`no_database_and_missing_config`, `extension_case_and_backups`,
`database_directory_and_subfolder_ignored`, `config_location_unknown`,
`config_missing`, `config_fail_closed`, `config_errors_listed_and_rows_checked`,
`not_a_database`, `violation_message_format`, `caps_listed_counts_unlisted`,
`busy_database_fails`, `leaves_folder_untouched`. Session:
`check_database_runs_after_schedule_through_core`,
`tarpack_locked_until_check_database_passes`, `unlisted_blocks_passing`.
`lib.rs`: `all_lists_every_step` (five), the stub test (four).

`filemanager` (`tools/pipeline/tests.rs`):
`five_steps_in_order`, `check_database_copy`, `status_counts_unlisted`,
`database_fixture_state`, `not_listed_copy`, and the updated lock tests.

```sh
cargo test -p fm-pipeline -p filemanager
cargo test --workspace --exclude fm-shoot
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
npm run typecheck && npm run lint && npm run test   # only while apps/desktop exists
```

## Out of scope

- Rendering: the "not listed" line, five-step view tests, any screenshot
  scenario (the UI tasks; they consume `not_listed`, `unlisted`, and the
  `Database`/`DatabaseMany` fixtures).
- `docs/pipeline.md`, `docs/dbmanager-config.md`, the manual (M4).
- Implementing the other four hooks.
- Any Tauri change beyond step 6.

## Risks

- The view panics on a fifth step if the UI prerequisite has not landed:
  check first (see "Before you start").
- `StepReport` gains a field the Tauri UI does not see (`#[ts(skip)]`); the
  generated-types test proves `StepReport.ts` is unchanged.
- Model and view tests that hard-code four steps or "Tarpack is last but one"
  assumptions will fail; fix the model's, report the view's to the reviewer
  (they are the UI task's).
- A user's config at the real `%ProgramData%` path is never read by tests;
  a test that accidentally goes through `RealPipeline::new()` panics by
  design (M2).
