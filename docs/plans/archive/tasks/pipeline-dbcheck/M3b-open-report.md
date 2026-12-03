# M3b — Pipeline: open a step's report with the system

Status: done (archived). Previous status: approved (2026-12-03, human) (added 2026-12-02 with the 10-listed revision;
amended 2026-12-03: "Follow-up from the M3 review", the reviewer's P3 findings on d0e021c)
Project: pipeline-dbcheck   Depends on: layout L3 (landed); M3 (landed:
`StepReport::report`)

## Goal

Let the Pipeline's model open the report file a step wrote (today only
step 4, Check database, writes one) in the system's default application,
and show it in Explorer, so the UI can offer both next to a step's
problems. Failures are reported in the existing error banner, never
dropped.

## Context

Layout (amended 2026-12-02 for the layout milestones L1–L3, which run first): the app is `crates/filemanager` (package and binary `filemanager`, lib `fm_app`); the shared UI (theme, widgets, platform, jobs, probe, `clean_path`) is `crates/fm-ui` (`fm_ui::…`); the screenshot harness is `crates/fm-shoot` (bin `filemanager-shoot`, scenarios in `crates/fm-shoot/src/scenarios/`); the app's test feature is `test-support` (was `shoot`). Clippy is split: `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`, plus `cargo clippy -p fm-shoot --all-targets -- -D warnings`; tests are one `cargo test --workspace` run, the harness's tests included (CI runs the same tests with `cargo nextest run --workspace --profile ci`). CI's `windows-build` job (release exe, screenshots) is off since 2026-12-03, until the Database Manager is done; `linux` and `windows-test` run. List in the PR what only a Windows machine can confirm.

The Pipeline's step 4, Check database, lists at most 10 problems in the
step and writes every problem to `database-check-report.txt` in the chosen
folder. A step's result (`fm_pipeline::session::StepReport`) carries
`report: Option<PathBuf>`, the file that run wrote, and `unlisted: u32`,
the problems not listed. With 400 problems the user's next move is to read
that file, so the model offers to open it.

### What exists (read these)

- `crates/fm-pipeline/src/session/types.rs`: `StepReport { summary,
  issues, passed, unlisted, report }`, `StepView { id, report, error, .. }`.
- `crates/filemanager/src/tools/pipeline/model.rs`: `PipelineModel`,
  `session()`, `error()`/`error_generation()`, `fail(ViewError, cx)`,
  `ViewError { Pipeline, Unexpected, Dialog }` with `copy()` and
  `detail()`.
- `crates/filemanager/src/tools/pipeline/text.rs`: the Pipeline's copy.
- `fm_ui::platform`: `platform(cx)`, `Platform::open_with_system(&Path, cx)`
  and `Platform::reveal(&Path, cx)`, each a `Task<Result<(), OpenError>>`;
  `OpenError { detail }`; `fm_ui::platform::fake::FakePlatform` with
  `answer_open(..)` and `calls()` (test builds).
- The worked example: `crates/filemanager/src/tools/tarpack/model.rs`'s
  `edit` and `report_open` (open with the system, report an `Err` in the
  banner).
- `crates/filemanager/src/tools/pipeline/fixtures.rs` (M3): the fixtures
  `Database`, `DatabaseMany` and `DatabaseNoReport`.

### Rules that bind this task

1. The model never blocks the UI thread; the platform calls already return
   tasks.
2. A failure to open or reveal is never silent: it is the error banner, with
   the system's text as Details.
3. Tests use `FakePlatform` and fixtures; no test opens a real file.
4. `cargo fmt` clean; clippy `pedantic`, `-D warnings`; scoped `#[expect]`
   only.
5. The view (`tools/pipeline/view/`) and the scenarios are the
   ui-implementer's: do not edit them.
6. Every filesystem test runs in a `tempfile::tempdir()` it creates; no
   test reads `%ProgramData%`, the real config, or any path outside its
   temp dir (this binds the follow-up's `fm-pipeline` tests too).
7. The check never writes the database. The step's only write is its own
   report file, which replaces only a report of its own; a run that
   checks nothing leaves an earlier report as it was.
8. Paths stay `Path`/`PathBuf`; a displayed file name uses
   `to_string_lossy` and never assumes UTF-8. A database name that is not
   valid Unicode is an issue (O2), not a panic.

### What to build

In `model.rs`:

```rust
/// The report file step `id`'s last run wrote, if it wrote one.
#[must_use]
pub fn report_path(&self, id: StepId) -> Option<&Path>;

/// Opens step `id`'s report in the system's default application. Does
/// nothing when the step has no report. A refusal is the error banner.
pub fn open_report(&mut self, id: StepId, cx: &mut Context<Self>);

/// Shows step `id`'s report in Explorer. As `open_report`.
pub fn reveal_report(&mut self, id: StepId, cx: &mut Context<Self>);
```

- `ViewError` gains `Open { detail: String }`; `copy()` is
  `text::REPORT_OPEN_FAILED`, `detail()` the `OpenError::detail`.
- `text.rs`:
  - `REPORT_OPEN_FAILED`: `The report could not be opened. See Details.`
  - `OPEN_REPORT`: `Open report`
  - `SHOW_REPORT`: `Show in folder`
  - `fn report_label(name: &str) -> String`: `Report: {name}` (the view
    shows it with the file name, `file_name().to_string_lossy()`).
  The ui-designer may change these words before approval; the names stay.
- A report that was deleted since the run is the system's refusal like any
  other (the banner). The model does not check the file first.

## Follow-up from the M3 review (2026-12-03)

The reviewer approved M3 (d0e021c, step 4 Check database) with P3
findings. They are part of this task, in their own commit or commits
before or after the model work. They change no behaviour except F2's
text for one error kind (item 3).

The step lives in `crates/fm-pipeline/src/dbcheck/` (`mod.rs`: the hook
`check_database`, `list_databases`, `file_name`, `config_error_line`,
`failed_check`; `report.rs`: the report writer and `persist`; `tests.rs`).
Its copy ids, used below, are those named in the doc comments of
`mod.rs` (C4 `config_error_line`, O2, F1–F3 in `failed_check`, W1
`write_failed`). The relevant exact forms:

| Id | Text |
|---|---|
| C4 | `{config}, line {line}: {message}`, or `{config}: {message}` when the diagnostic has no line (`{config}` the config's file name, `{message}` through `fm_dbmanager::escape_text`) |
| O2 | `{file} cannot be opened because its name is not valid Unicode. Rename it.` |
| F1 | `{file} is in use by another program. Nothing was checked; run this step again when it is free.` |
| F2 | `{file} could not be opened: {detail}. Nothing was checked.` |
| F3 | `Checking {file} stopped after {k} of {m} tables: {message}` |

1. **Tests in `crates/fm-pipeline/src/dbcheck/tests.rs`:**
   - **C4, exact.** A direct unit test of `config_error_line` with a
     `ConfigDiagnostic` (its fields are public in
     `fm_dbmanager::config`) whose `line` is `Some(3)` and one whose
     `line` is `None`, against a config path inside a temp dir named
     `dbmanager.toml`: the results are exactly
     `dbmanager.toml, line 3: {message}` and `dbmanager.toml: {message}`.
     Use a message with a newline in it to show the escaping. Also make
     `config_errors_listed_and_rows_checked` compare the first issue as an
     exact string instead of `starts_with`.
   - **O2 for real, `#[cfg(unix)]`.** Create a file named by the bytes
     `b"\xff.db"` (`std::os::unix::ffi::OsStrExt`, `OsStr::from_bytes`)
     in the case's temp dir, with a usable config. The step must not
     panic (this also proves `list_databases` and `file_name` cope), and
     its one issue is exactly O2 with `{file}` = `\u{FFFD}.db` (what
     `to_string_lossy` gives); no report is written and no temp file is
     left.
   - **An earlier report survives F2 and F3**, as
     `busy_database_fails` already shows for F1: write an earlier report
     of the step's own (`REPORT_FIRST_LINE` first), produce the failure,
     assert `StepError::Failed` with the exact F2/F3 text, the earlier
     report byte-for-byte unchanged, and `no_temp_files`. Produce them
     for real if you can: F3 from a database whose table page is
     corrupted after the schema (so the open and schema read succeed and
     the row scan fails); F2 on Unix from a database file with mode
     `0o000` (skip the case, with an `eprintln!`, when the file is still
     readable, i.e. the test runs as root). If either cannot be produced
     for real, give `run` a seam instead: the check call passed in (for
     example a private `run_with(input, database, config, check)` that
     `run` calls with `check_rows`), and inject the `CheckError` in the
     test. Do not change what a real run does.
   - **`failures_map_to_their_copy`** loads its config from a path inside
     a `tempfile::tempdir()` and uses temp-dir paths for the database,
     not `/x/…`.
2. **`crates/fm-pipeline/Cargo.toml`:** the `rusqlite` dev-dependency's
   features match `fm-dbmanager`'s: `["bundled", "backup"]`. Commit the
   `Cargo.lock` change if there is one (CI uses `--locked`).
3. **F2 for `OpenError::NotAbsolute`.** Today F2 formats the whole
   `OpenError`, whose own message ends with a period, giving
   `…is not an absolute path.. Nothing was checked.` Decision: for
   `NotAbsolute`, `{detail}` is the fixed text `its path is not absolute`,
   so F2 reads exactly
   `{file} could not be opened: its path is not absolute. Nothing was checked.`
   (the path is not repeated; `{file}` already names it). F2 for
   `OpenError::Io` is unchanged (`{detail}` is its detail string). Add the
   `NotAbsolute` case to `failures_map_to_their_copy` as an exact string.
4. **Nits:**
   - `crates/filemanager/src/tools/pipeline/fixtures.rs`, `database(..)`:
     replace the `listed == 3` sentinel with an explicit choice (for
     example a small private enum, or passing the findings), so the three
     named findings are not keyed on a count; and build the report path
     from the folder `Self::chosen()` sets (one source for
     `C:\Deliveries\2026-10`), not a second literal. The fixtures'
     output (summaries, issues, `unlisted`, report path) stays exactly
     the same: the UI's view tests and scenarios read it.
   - In `crates/filemanager/src/tools/pipeline/tests.rs`, `REPORT_PATH`
     is derived from `DIR` rather than repeating the literal, if that
     keeps it a plain constant or a small helper.
   - `crates/fm-pipeline/src/lib.rs`: the crate doc line over 100 columns
     ("[`StepError::NotImplemented`] until they are written. Everything
     around them …") is rewrapped; no wording change.

### Windows-only checks this PR lists as owed

The pipeline-dbcheck PR names these as owed (only Windows can confirm
them; layout L6's human check runs them):
- W1 on a folder made read-only through Windows ACLs (deny write to the
  user): the step reports W1 and does not pass, and the folder is left
  as it was (no report, no `.database-check-report.*.tmp` file).
- `NamedTempFile::persist` replacing an existing report of the step's
  own, including one held open by an editor (for example Notepad and
  VS Code): it is replaced, or the step reports W1; it is never left
  half-written and no `.database-check-report.*.tmp` file remains.
- The persisted `database-check-report.txt` does not keep the temp
  file's temporary attribute (`FILE_ATTRIBUTE_TEMPORARY`; check with
  `(Get-Item …).Attributes` in PowerShell).

## Files

Edit: `crates/filemanager/src/tools/pipeline/{model.rs, text.rs, tests.rs,
fixtures.rs}`; for the follow-up only: `crates/fm-pipeline/src/dbcheck/{mod.rs,
tests.rs}`, `crates/fm-pipeline/src/lib.rs` (the doc line),
`crates/fm-pipeline/Cargo.toml`, `Cargo.lock` (if it changes).

Do not touch: any other file of `crates/fm-pipeline`, `view/`,
`crates/fm-shoot`, `docs/`, other tools.

## Acceptance criteria

- `report_path` is `Some` for step 4 in the `Database` and `DatabaseMany`
  fixtures, `None` in `DatabaseNoReport` and for steps that wrote none.
- `open_report` and `reveal_report` log one `PlatformCall::OpenWithSystem`/`PlatformCall::Reveal` with that
  path in `FakePlatform`; with no report they log nothing and change
  nothing.
- A scripted `Err(OpenError { detail })` sets `ViewError::Open`, bumps
  `error_generation`, and `copy()`/`detail()` give the text above and the
  detail.
- Follow-up from the M3 review: C4 (both forms), O2 (from a real
  non-UTF-8 name, on Unix), F2 (`Io` and `NotAbsolute`) and F3 are each
  checked as exact strings; an earlier report survives F2 and F3; no
  `fm-pipeline` test reads a path outside its temp dir; the `rusqlite`
  dev-dependency has `["bundled", "backup"]`; the fixtures' output is
  unchanged; no line of `crates/fm-pipeline/src/lib.rs` is over 100
  columns.
- The PR lists the three Windows-only checks above as owed.
- fmt, clippy (`--workspace --exclude fm-shoot` and `-p fm-shoot`) and
  `cargo test --workspace` pass.

## Tests proving completion

`tools/pipeline/tests.rs`: `report_path_from_step_report`,
`open_report_opens_with_system`, `reveal_report_reveals`,
`open_report_without_report_does_nothing`, `open_report_failure_is_banner`,
`report_copy`.

`fm-pipeline`'s `dbcheck/tests.rs` (follow-up): `config_error_line_forms`,
`non_unicode_database_name_is_o2` (`#[cfg(unix)]`),
`earlier_report_survives_open_failure` (F2),
`earlier_report_survives_interrupted_check` (F3), and the amended
`failures_map_to_their_copy` and `config_errors_listed_and_rows_checked`.
Every existing Pipeline model and view test still passes unchanged.

## Out of scope

- The buttons, their placement and keyboard order (the UI plan).
- Any change to how the report is written (M3), beyond the follow-up's
  F2 text for `NotAbsolute`.
