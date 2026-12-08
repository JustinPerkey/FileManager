# M2 — Pipeline: the Run all note for the report file, and the report error without the OS code

Status: done (archived). Landed in PR #70 (aa15c37, squash-merged to main 2026-12-08). Previous status: approved 2026-12-07 by the user (AskUserQuestion: "Approve all (Recommended)"; M1 choices: "Yes, as proposed (Recommended)").
Project: followups   Depends on: none

## Goal

Run all's confirmation says that step 4 writes `database-check-report.txt`
in the folder, and the "report could not be written" problem shows the
system's sentence without its raw code ("(os error 5)").

## Context

The Pipeline's copy is `crates/filemanager/src/tools/pipeline/text.rs`
(`StepCopy`, `step_copy`, `confirm_all_body`); its views (under
`crates/filemanager/src/tools/pipeline/view/`, the ui-implementer's) read it
and do not change here. Step 4 (Check database) is real and lives in
`crates/fm-pipeline/src/dbcheck/` (`mod.rs`: `REPORT_FILE_NAME`,
`write_failed`; `tests.rs`). It writes its report in the chosen folder (the
step's `input.root`), never changes the database, and asks for no
confirmation when run on its own (`confirm: None`); that stays.

Rules that bind this task (from `CLAUDE.md`): ownership by path (no edits
under `src/tools/*/view/` or `crates/fm-shoot/src/scenarios/`); a changed
string must be intended and the docs that quote it updated; tests that touch
the filesystem run in a temporary directory; `cargo fmt` clean and clippy
pedantic clean.

### 1. Run all's note for step 4

Today `confirm_all_body(folder)` is the lead sentence followed by every
step's `confirm` sentence in run order:

> Every step runs in order, stopping at the first that does not pass. The
> batch file in each subfolder will be run. The schedule step may update
> files in each subfolder. An archive will be written for each subfolder.

It does not say that step 4 leaves a file in the folder. Decision: add to
`StepCopy` a field

```rust
/// A sentence only Run all's confirmation shows, for a step that asks
/// nothing when run on its own but leaves a file behind.
pub run_all_note: Option<&'static str>,
```

`None` for every step but `CheckDatabase`, whose note is
`"Check database writes database-check-report.txt in the folder."`.
`confirm_all_body` takes, per step in run order, its `confirm` sentence, else
its `run_all_note`. The body becomes:

> Every step runs in order, stopping at the first that does not pass. The
> batch file in each subfolder will be run. The schedule step may update
> files in each subfolder. Check database writes database-check-report.txt in
> the folder. An archive will be written for each subfolder.

The folder itself is unchanged (`ConfirmBody::folder`; the view draws it below
in the mono face). `confirm_step_body` is unchanged: running step 4 alone
still asks nothing.

### 2. The report error

`fm-pipeline`'s `write_failed(&io::Error)` formats
`"The report {REPORT_FILE_NAME} could not be written in this folder: {error}. Only the problems listed here are shown."`.
`io::Error`'s `Display` on Windows is `Access is denied. (os error 5)`, so the
user reads `…in this folder: Access is denied. (os error 5). Only…`: the raw
code and a period after the parenthesis.

Decision: format the error with a private helper in
`crates/fm-pipeline/src/dbcheck/mod.rs` that takes `error.to_string()`,
removes a trailing ` (os error N)` (N a decimal number, possibly negative),
then trims trailing whitespace and periods. `write_failed` adds one period.
Results:

- `Access is denied. (os error 5)` gives
  `…could not be written in this folder: Access is denied. Only the problems listed here are shown.`
- `Permission denied (os error 13)` (Linux) gives `…: Permission denied. Only…`
- `disk full` (no code) gives `…: disk full. Only…`

Keep the helper local to `dbcheck` (it is the only user today). Do not
change any other message.

## Files

Edit:

- `crates/filemanager/src/tools/pipeline/text.rs` (section 1)
- `crates/filemanager/src/tools/pipeline/tests.rs`: the Run all body
  assertion (around line 190), and the `database_no_report_fixture_state`
  expectation (around line 1241)
- `crates/filemanager/src/tools/pipeline/fixtures.rs`: the
  `DatabaseNoReport` fixture's hand-written message (around line 244) takes
  the new form, `…in this folder: Access is denied. Only the problems listed here are shown.`
- `crates/fm-pipeline/src/dbcheck/mod.rs`, `crates/fm-pipeline/src/dbcheck/tests.rs` (section 2)
- `docs/pipeline.md`: the paragraph that says "Run all asks once, listing
  every step's confirmation" adds "and the note of a step that leaves a file
  (`run_all_note`: Check database's report)".

Do not edit: `crates/filemanager/src/tools/pipeline/view/`,
`crates/fm-shoot/`, `docs/manual/` (a later task refreshes the manual's
images), `DESIGN.md`, `PRODUCT.md`.

## Acceptance criteria

- `confirm_all_body(folder).body` equals the five-sentence body of section 1
  exactly; `.folder` equals `folder`.
- `step_copy(StepId::CheckDatabase).run_all_note` contains
  `fm_pipeline::dbcheck::REPORT_FILE_NAME`; every other step's is `None`;
  `step_copy(StepId::CheckDatabase).confirm` is still `None`.
- The no-report problem's message for an error whose text is
  `Access is denied. (os error 5)` is exactly
  `The report database-check-report.txt could not be written in this folder: Access is denied. Only the problems listed here are shown.`
- No message produced by `dbcheck` contains `(os error`.
- The existing `report_folder_not_writable` test (Unix) still passes, and
  asserts that its message does not contain `(os error`.
- `cargo fmt --all --check`, both clippy commands of `CLAUDE.md` with
  `-D warnings`, and `cargo test --workspace` pass.

## Tests proving completion

- `crates/filemanager/src/tools/pipeline/tests.rs`: the updated Run all body
  test; new `run_all_note_only_for_check_database`.
- `crates/fm-pipeline/src/dbcheck/tests.rs`: new
  `write_failed_drops_the_os_code` (three cases above, built with
  `io::Error::other(...)`), and `write_failed_from_a_raw_os_error` (an
  `io::Error::from_raw_os_error(..)` gives a message with no `(os error`,
  exactly one period before " Only").
- `database_no_report_fixture_state` with its new expectation.

Run: `cargo test -p fm-pipeline dbcheck`, `cargo test -p filemanager pipeline`,
then `cargo test --workspace`.

## Out of scope

- Any Pipeline view (status column width, the Running icon, scenario window
  sizes: UI tasks).
- Other tools' error messages.
- The manual's images (a later task regenerates `pipeline-runall.png` and
  `pipeline-dbcheck-noreport.png`).

## Risks

- `StepCopy` is a public struct; adding a field breaks any struct literal
  outside `text.rs`. There is none today (views only read fields); check with
  a grep before and after.
- A path in an OS message could in principle end in "(os error N)"; the
  helper strips only a suffix of exactly that shape, at the very end.
