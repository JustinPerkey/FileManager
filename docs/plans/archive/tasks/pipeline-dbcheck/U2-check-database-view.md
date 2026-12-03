# U2 — The Pipeline view shows Check database's problems and its report

Status: done (archived). Previous status: approved (2026-12-03, human) (written 2026-12-02)
Project: pipeline-dbcheck   Depends on: layout L3, U1, M3, M3b (all
landed), and a fixture behaviour that can pass step 4 with a report (see
"Before you start")

## Goal

Render the Pipeline's fifth step, Check database: its root-level problems,
the "N more problems are not listed here." line, and a report row with
**Open report** and **Show in folder**, keyboard reachable, with a refusal
shown where the user is.

## Before you start

Check that these exist; if one is missing, **stop and report the gap** (it
goes back to the planner or ui-designer, not into your diff):

- `text::STEP_IDS` has five entries, `StepId::CheckDatabase` fourth (M3).
- `StepReport { unlisted: u32, report: Option<PathBuf>, .. }` and
  `text::not_listed(u32) -> String` (M3).
- `PipelineModel::{report_path, open_report, reveal_report}`,
  `ViewError::Open { detail }`, `text::{OPEN_REPORT, SHOW_REPORT,
  report_label, REPORT_OPEN_FAILED}` (M3b).
- `PipelineFixture::{Database, DatabaseMany, DatabaseNoReport}` (M3), and a
  `Behavior` in `fixtures.rs` that scripts a step result with any
  `summary`, `issues`, `unlisted` and `report` (for example
  `Behavior::Report { .. }`), so step 4 can **pass** with a report.
- `view/mod.rs` sizes `rows` and `details` from `text::STEP_IDS.len()` (U1).

## Context

Layout (after L1–L3): the app is `crates/filemanager` (lib `fm_app`); shared
UI is `crates/fm-ui` (`fm_ui::widgets`, `fm_ui::theme`, `fm_ui::probe`,
`fm_ui::platform::fake`); the harness is `crates/fm-shoot`. You own
`crates/filemanager/src/tools/pipeline/view/`. The model, copy and fixtures
(`crates/filemanager/src/tools/pipeline/{model.rs,text.rs,fixtures.rs}`)
are the implementer's: call them, do not edit them; a missing piece is a
gap to report.

### What changed underneath (M3, M3b)

The Pipeline now has five steps: 1 Check required files, 2 Run batch files,
3 Schedule, **4 Check database**, 5 Pack archives. Step 4 checks the one
database file in the chosen folder against the Database Manager config's
limits, read-only. It lists at most 10 problems in the step; every problem
(the 10 included) goes to `database-check-report.txt` in the chosen folder,
written on every run that checks the database to the end. Step 5 is locked
until step 4 passes ("Runs after Check database passes.", from
`text::runs_after`, already rendered by the row).

Step 4's problems are **root-level**: `StepIssue::subdirectory` is `None`,
and the view already renders such an issue as its message alone (no mono
`subfolder: ` prefix). A problem looks like
`Books "Dune" (#12), Pages: The value is below the minimum of 1. Stored value: 0`.
The model's status counts `issues.len() + unlisted`
(`StepStatus::Problems(422)` for 10 listed and 412 unlisted).

When the report could not be written, the first issue says so (W1: `The
report database-check-report.txt could not be written in this folder: … Only
the problems listed here are shown.`, or W2: the name is taken by another
file), the summary ends `No report was written.`, and `report` is `None`.

Model and copy API you call:

- `model.report_path(id: StepId) -> Option<&Path>`: the report step `id`'s
  last run wrote.
- `model.open_report(id, cx)`, `model.reveal_report(id, cx)`: open it with
  the system / show it in Explorer; do nothing when there is no report; a
  refusal sets `model.error()` to `ViewError::Open { detail }` and bumps
  `model.error_generation()`. `error.copy()` is `text::REPORT_OPEN_FAILED`
  ("The report could not be opened. See Details."), `error.detail()` the
  system's text.
- `model.dismiss_error(cx)`, `model.running()`, `model.step_status(id)`.
- `text::not_listed(n)`: "1 more problem is not listed here." / "412 more
  problems are not listed here."
- `text::report_label(name)`: "Report: {name}"; `text::OPEN_REPORT` ("Open
  report"), `text::SHOW_REPORT` ("Show in folder").

### The design (brief excerpt)

**Mode: Operate.** The user runs this many times a day and wants a verdict
and the next move. Direction: **extend the existing step row; add nothing to
the vocabulary.** The status (an icon and a word in its tone: "422
problems", danger, alert-triangle) is already the focal point. Under the
summary and the problems, two quiet additions: a muted not-listed line and
a report row. No new token, colour, widget or shortcut. Anti-goals: parsing
a problem's message (to colour or mono part of it), numbering problems, a
table or card for problems, a primary (blue) button in the step list, an
icon or colour as the only signal.

**Problems stay plain body text with a bullet** (decision V1): the message
is one sentence from the hook; splitting it would be parsing in the view,
and mono is for paths and commands. Lines wrap, never truncate.

**Step 4's result block**, inside today's `result()` block (indented
`SPACE_5 + SPACE_3`, parts `gap(SPACE_1)` apart), in this order:

1. the summary (`body`, as today);
2. the problems list (as today; absent when there are none);
3. **not-listed line**, only when `report.unlisted > 0`:
   `muted(text::not_listed(report.unlisted))`, padded `pl(SPACE_4)` like the
   list, **after** the list and not inside it (not a list item); tag and
   debug selector `pipeline-not-listed-{n}`;
4. **report row**, only when `model.report_path(step.id)` is `Some(path)`:
   `h_flex().flex_wrap().items_center().gap(px(SPACE_2))` holding
   - `body(text::report_label(name))`, where `name` is
     `path.file_name()`'s `to_string_lossy()`, or `path.display()` when it
     has no file name (never assume UTF-8; U+FFFD may appear);
   - **Open report**: `button(("pipeline-open-report", n),
     text::OPEN_REPORT)`, secondary, no icon, calls `model.open_report(id)`;
   - **Show in folder**: `button(("pipeline-show-report", n),
     text::SHOW_REPORT).icon(IconName::Folder)`, secondary, calls
     `model.reveal_report(id)` (the Tar Packager's `tarpack-reveal` is the
     precedent);
   the row is tagged `pipeline-report-{n}`, the buttons
   `pipeline-open-report-{n}` and `pipeline-show-report-{n}` (tag and debug
   selector each, `.tag(..)` last in the chain);
5. **report error banner** (decision V2), only when `model.error()` is
   `ViewError::Open { .. }` **and** this step is the view's `report_step`:
   `Banner::new(Tone::Error, error.copy()).id(("pipeline-report-error",
   model.error_generation())).details(error.detail()).dismiss(..)` calling
   `model.dismiss_error`; tag and debug selector `pipeline-report-error-{n}`.

`{n}` is the 1-based step number (4).

| State | Summary | Problems | Not-listed | Report row | Status |
|---|---|---|---|---|---|
| Passed with report | yes | — | — | yes | Passed |
| `Database` | yes | 3 | — | yes | 3 problems |
| `DatabaseMany` | yes | 10 | "412 more problems are not listed here." | yes | 422 problems |
| `DatabaseNoReport` | "… No report was written." | 4 (W1 first) | — | **no** | 4 problems |
| Nothing checked (no database, no config) | "The database was not checked." | 1–2 | — | no | n problems |
| Failed | — | — | — | no | Failed + Details (unchanged) |

**Where the Open error shows (V2).** At 1000×700 the page top is scrolled
away when the user is at step 4, so a banner there would go unseen. Add
`report_step: Option<StepId>` to `PipelineView`, set (before calling the
model) by either report button's click handler. In `render`, the top
banner (the `else if let Some(session)` branch in `view/mod.rs`) is **not**
drawn when the error is `ViewError::Open` and `report_step` is `Some`; that
step's result block draws it instead. Any other error, or an Open error
with no `report_step`, stays at the top as today. Exactly one banner is
drawn at a time. Dismiss behaves as the top banner's does. Focus stays on
the button that was pressed.

**Keyboard.** Tab order is the element order: … step 4's **Run** → **Open
report** → **Show in folder** → step 5's **Run**. Enter or Space activates
(the `button` widget supplies it, with the focus ring in `focus_ring`).
No new shortcut. Both buttons have visible labels, which are their names.

**Layout limits.** At 800×560 and with a 300-character problem line,
nothing ends beyond the page's right edge: problem lines wrap (`min_w_0`,
as today), the report row wraps its buttons under the label.

Tokens used, by name (values in `crates/fm-ui/src/theme/tokens.rs`,
unchanged): `SPACE_1`, `SPACE_2`, `SPACE_3`, `SPACE_4`, `SPACE_5`; palette
`text`, `text_muted`, `danger`, `border`, `focus_ring` via the widgets.

## Files

Edit:
- `crates/filemanager/src/tools/pipeline/view/mod.rs` (`report_step`; the
  top banner's exception; the module doc's "four steps" → "the steps")
- `crates/filemanager/src/tools/pipeline/view/steps.rs` (not-listed line,
  report row, inline banner; its module doc)
- `crates/filemanager/src/tools/pipeline/view/tests.rs`

Do not touch: the pipeline module's `model.rs`, `text.rs`, `fixtures.rs`,
`tests.rs`; `crates/fm-ui`; `crates/fm-pipeline`; `crates/fm-shoot`
(U3); `docs/`.

## Skill

1. Load context once: run `impeccable context --target
   crates/filemanager/src/tools/pipeline/view/steps.rs` (the skill's
   launcher), which loads `PRODUCT.md` and `DESIGN.md`.
2. Read the skill's `reference/craft-floor.md` immediately before editing.
3. **Extend the established world; do not reshape it.** No `shape`, no new
   direction: the design above is decided.
4. Before handing off, `/impeccable audit` the view for keyboard reach,
   labels, both themes, and wrapping at 800×560 (rendered checks need
   Windows; list them in the PR as owed if you cannot run them).

## Acceptance criteria

- Five step rows render (`pipeline-step-1..5`, `pipeline-run-1..5`), and
  `pipeline-lock-5` reads `text::runs_after(StepId::CheckDatabase)` ("Runs
  after Check database passes.") on `FixturePipeline::chosen()`.
- `Database`: `pipeline-issues-4` drawn; `pipeline-report-4`,
  `pipeline-open-report-4`, `pipeline-show-report-4` drawn;
  `pipeline-not-listed-4` not drawn; status `Problems(3)`; step 5 locked.
- `DatabaseMany`: `pipeline-not-listed-4` drawn, below `pipeline-issues-4`
  (its top ≥ the list's bottom) and above `pipeline-report-4`; status
  `Problems(422)`.
- `DatabaseNoReport`: `pipeline-issues-4` drawn; no `pipeline-report-4`, no
  report buttons; the step-4 summary (model data) ends with
  "No report was written.".
- A step 4 that passed with a report shows `pipeline-report-4` and no
  `pipeline-issues-4` or `pipeline-not-listed-4`; status `Passed`.
- Clicking **Open report** logs exactly one
  `PlatformCall::OpenWithSystem(<the report path>)` in `FakePlatform`;
  **Show in folder** logs one `PlatformCall::Reveal(<path>)`.
- Keyboard: with focus on **Open report**, Enter opens it; Tab moves to
  **Show in folder** and Enter reveals. (If clicking does not leave focus on
  a button in the test harness, give the two buttons view-owned focus
  handles with `.track_focus`, as the run bar does for Run next, and focus
  **Open report** directly.)
- A scripted refusal (`fake.answer_open(Err(OpenError { detail }))`, then
  **Open report**) draws `pipeline-report-error-4` with Details and does
  **not** draw the top `pipeline-error`; dismissing removes it; a second
  refusal draws it again (new generation). A Browse failure still draws
  the top `pipeline-error`.
- A 300-character root-level problem (via `Behavior::Problems` with
  `subdirectory: None`) on step 1 keeps `pipeline-issues-1` and
  `pipeline-step-1` inside `pipeline-page`; at 800×560 the `Database`
  fixture's `pipeline-report-4` and its buttons end inside `pipeline-page`.
- No hard-coded colour; no new token, widget or icon; both report buttons
  secondary.
- fmt, both clippy runs (pedantic, `-D warnings`) and `cargo test
  --workspace` pass.

## Tests proving completion

In `crates/filemanager/src/tools/pipeline/view/tests.rs`:
`five_steps_and_lock_line`, `database_fixture_shows_problems_and_report`,
`database_many_shows_not_listed_line`,
`database_no_report_has_no_report_actions`,
`passed_check_shows_report_row`, `open_report_click_opens_with_system`,
`show_in_folder_click_reveals`, `report_buttons_by_keyboard`,
`open_report_refusal_shows_inline_banner`,
`long_root_issue_stays_inside_its_cell`, `report_row_wraps_at_minimum_size`;
and every existing test still passing.

```sh
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo test --workspace
```

Windows-only (list in the PR if not run): the rendered look in light and
dark; Explorer actually opening and selecting the file.

## States covered

Loading and load failure (unchanged); empty and bad folder (unchanged);
step 4 locked, not run, running, passed with report, problems with report,
many problems (not-listed line), problems without report (W1), nothing
checked, failed (Details); the Open/Show refusal (inline banner).

## Out of scope

- Any copy change (`text.rs` is the implementer's; a wording request goes
  to the ui-designer).
- Scenarios and images (U3); the manual (M4 and the planner).
- Showing a failed step's message outside Details (unchanged for every
  step).
- A shortcut for opening the report.
