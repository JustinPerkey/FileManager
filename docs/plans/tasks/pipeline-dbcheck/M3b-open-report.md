# M3b — Pipeline: open a step's report with the system

Status: approved (2026-12-03, human) (added 2026-12-02 with the 10-listed revision)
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

## Files

Edit: `crates/filemanager/src/tools/pipeline/{model.rs, text.rs, tests.rs}`.

Do not touch: `crates/fm-pipeline`, `view/`, `crates/fm-shoot`, `docs/`,
other tools.

## Acceptance criteria

- `report_path` is `Some` for step 4 in the `Database` and `DatabaseMany`
  fixtures, `None` in `DatabaseNoReport` and for steps that wrote none.
- `open_report` and `reveal_report` log one `PlatformCall::OpenWithSystem`/`PlatformCall::Reveal` with that
  path in `FakePlatform`; with no report they log nothing and change
  nothing.
- A scripted `Err(OpenError { detail })` sets `ViewError::Open`, bumps
  `error_generation`, and `copy()`/`detail()` give the text above and the
  detail.
- fmt, clippy (`--workspace --exclude fm-shoot` and `-p fm-shoot`) and
  `cargo test --workspace` pass.

## Tests proving completion

`tools/pipeline/tests.rs`: `report_path_from_step_report`,
`open_report_opens_with_system`, `reveal_report_reveals`,
`open_report_without_report_does_nothing`, `open_report_failure_is_banner`,
`report_copy`.

## Out of scope

- The buttons, their placement and keyboard order (the UI plan).
- Any change to how the report is written (M3).
