# M6 — Pipeline: explanatory tooltip copy

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the planner.
Project: pipeline-dbcheck (explanatory tooltips)   Depends on:
gpui-migration M14 (landed: `fm_ui::text::{TOOLTIP_MAX_CHARS,
button_tooltip}` and `pipeline::text::NAV_TOOLTIP`). Blocks:
pipeline-dbcheck U4. May run at the same time as dbmanager M23 and M24
(no shared file).

## Goal

Add every Pipeline tooltip string the view needs to
`crates/filemanager/src/tools/pipeline/text.rs`, with a test that each
fits the 60-character limit.

## Context

### The request (the human, 2026-12-04)

"Also add tooltips to the buttons to explain them"; asked which buttons,
the human answered **"Whole app"**. Approved 2026-12-04. The
ui-implementer wires the copy (pipeline-dbcheck U4); you write it.

### The voice and limits (binding)

- A tooltip says **what happens**: an imperative phrase starting with the
  verb, then the consequence that matters; never the label again; no
  final period.
- Every new explanatory constant is at most
  `fm_ui::text::TOOLTIP_MAX_CHARS` (60) characters; a formatted one: its
  fixed text, counted with empty arguments.
- Disabled reasons are the existing ones (`REASON_RUNNING`,
  `REASON_NO_FOLDER`, `REASON_BAD_FOLDER`, `runs_after`, `ALL_PASSED`);
  `fm_ui::text::button_tooltip(what, reason, keys)` composes them at the
  widget (it joins with ". " and never doubles a final "."), so they stay
  as they are, final periods included.
- The wording below is the approved design. Copy it exactly; report a
  doubt, do not reword.

### Rules from `CLAUDE.md`

- The boundary with the ui-implementer is the public API of
  `tools/pipeline/model.rs` and `text.rs`. No model change is needed:
  `run_reason`, `next_step`, `all_passed`, `pending` already exist.
- A changed string in `text.rs` must be intended; this task changes none,
  it only adds. `run_aria(id)` ("Run {title}") and `BROWSE_ARIA` ("Browse
  for the folder") stay: they become the accessible names, the tooltips
  are the new strings.
- `cargo fmt` clean; clippy `pedantic` with `-D warnings`.

### What exists (`crates/filemanager/src/tools/pipeline/`)

- `text.rs`: `step_copy(id) -> StepCopy { title, .. }`, `STEP_IDS`,
  `run_aria`, `runs_after`, `REASON_*`, `ALL_PASSED`, `OPEN_REPORT`,
  `SHOW_REPORT`, `BROWSE_ARIA`, `NAV_TOOLTIP` (added by gpui-migration
  M14; leave it).
- `model.rs`: `pub enum Pending { Step { id: StepId, via_next: bool }, All }`
  (`Copy`), the confirmation's subject.
- `tests.rs`: the model and copy tests (e.g. ~1137 asserts `run_aria`).

### Copy to add (`text.rs`, near the strings of the same control)

| Constant / function | Text | Used by |
| --- | --- | --- |
| `BROWSE_TOOLTIP` | "Choose the folder whose subfolders the steps process" | Browse… |
| `RUN_NEXT_TOOLTIP` | "Run the first step that has not passed yet" | Run next |
| `RUN_ALL_TOOLTIP` | "Run the steps in order until one does not pass" | Run all… |
| `run_tooltip(id: StepId) -> String` | "Run {title} on every subfolder" (`title` = `step_copy(id).title`) | a step's Run |
| `OPEN_REPORT_TOOLTIP` | "Open the report with its default app" | Open report |
| `SHOW_REPORT_TOOLTIP` | "Show the report in File Explorer" | Show in folder |
| `RETRY_TOOLTIP` | "Load the Pipeline again" | the load error's Try again |
| `CONFIRM_STEP_TOOLTIP` | "Run the step now" | the confirmation's Run, one step |
| `CONFIRM_ALL_TOOLTIP` | "Run every step now, in order" | the confirmation's Run, Run all |
| `confirm_tooltip(pending: Pending) -> &'static str` | `Pending::Step { .. }` → `CONFIRM_STEP_TOOLTIP`; `Pending::All` → `CONFIRM_ALL_TOOLTIP` | the confirmation's Run |
| `CONFIRM_CANCEL_TOOLTIP` | "Close without running anything" | the confirmation's Cancel |

The Details disclosure uses `fm_ui::text::DETAILS_WHAT`; the banners'
Dismiss and Details are fm-ui's. Nothing to add for them.

## Files

Edit: `crates/filemanager/src/tools/pipeline/text.rs`,
`crates/filemanager/src/tools/pipeline/tests.rs`.

Do not touch: `model.rs`, `fixtures.rs`, `view/`, any other tool, fm-ui,
docs (no doc quotes these strings; the manual's tooltip sentence is
dbmanager M24's).

## Acceptance criteria

- Every constant above exists with exactly its text;
  `run_tooltip(StepId::CheckDatabase)` is "Run Check database on every
  subfolder"; `confirm_tooltip` maps both variants.
- Each constant, and `run_tooltip`'s fixed text (`"Run  on every
  subfolder"` with an empty title, i.e. the format with "" substituted),
  is non-empty, at most `TOOLTIP_MAX_CHARS` characters and ends without
  "."; also every `run_tooltip(id)` for `STEP_IDS` is at most 60.
- `run_aria`, `BROWSE_ARIA` and every existing string are unchanged.

## Tests proving completion

In `tools/pipeline/tests.rs`: `tooltip_copy_exact` (each string, both
`confirm_tooltip` arms, `run_tooltip` for one step) and
`tooltip_copy_fits` (the length and no-final-period checks, naming the
failing constant).

```sh
cargo test -p filemanager tools::pipeline
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## Out of scope

Wiring the tooltips and reasons into the views (pipeline-dbcheck U4);
`NAV_TOOLTIP` (gpui-migration M14); screenshots.

## Risks

- `text.rs` was last edited by gpui-migration M14 (`NAV_TOOLTIP`); start
  from its committed state. No other running task edits this file.
