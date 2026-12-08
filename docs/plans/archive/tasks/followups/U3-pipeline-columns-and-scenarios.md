# U3 — Pipeline: a fixed status and Run column, and scenario windows that show all five steps

Status: done (archived). Landed in PR #70 (aa15c37, squash-merged to main 2026-12-08). Previous status: approved 2026-12-07 by the user (AskUserQuestion: "Approve all (Recommended)"; M1 choices: "Yes, as proposed (Recommended)").
Project: followups   Depends on: none. Runs in wave 1, beside M1, M2, M3
and U1. M2 edits the Pipeline's copy and model-side tests
(`crates/filemanager/src/tools/pipeline/{text,tests,fixtures}.rs`,
`crates/fm-pipeline/src/dbcheck/`, `docs/pipeline.md`); you edit only the
view and its scenarios, so the file sets are disjoint. Commit only your own
paths.

## Goal

Every step row draws its status and its Run button at the same x in every
row, and the six whole-page Pipeline screenshots show step 5 in full.

## Context

### The brief that shapes this task

The Pipeline is a checklist of five steps over one folder. Each row is the
number, the title and description, the status (an icon and a word in its
tone), and the Run button. The user scans the status column from top to
bottom to see how far the run got. That column has to be a straight
column.
Seen on the committed renders (`docs/manual/images/pipeline-running.png`
and the other 1000×700 images):

- The status starts at x ≈ 712 in row 1 ("Running…" with a busy
  "Running…" button), ≈ 757 in rows 2, 3 and 5 ("Run…" buttons), and ≈ 767
  in row 4 ("Run"). The status follows the width of the Run button after it,
  because in `view/steps.rs` (`fn row`, the `head` row) the text block
  grows (`flex_grow`), the status has only a least width
  (`min_w(STATUS_WIDTH)`), and the button is as wide as its label.
- Step 5 is cut at the window's bottom edge in `pipeline-chosen`, `-bad`,
  `-running`, `-ran` and `-runall`. The view scrolls, so this is not a bug
  in the app, but a manual image of "the five steps" should show five.

Decisions (ui-designer, `/impeccable shape`, 2026-12-07):

1. **Fixed status and Run columns.** The status cell is exactly
   `STATUS_WIDTH` wide (144 px, 9rem, as today, now a width rather than a
   least width). The Run button sits in a cell exactly `RUN_WIDTH` wide,
   a new named constant beside `STATUS_WIDTH`. It is wide enough for
   the widest Run label in its busy state ("Running…" with the spinner) at
   body size. Measure the three labels (`text::RUN` "Run", `text::RUN_ASKS`
   "Run…", `text::RUNNING` "Running…") with the button's padding (12 px each
   side), its 1 px border, and the spinner with its 4 px gap. Round up to a
   multiple of 8 px. Expected: 112 px (7rem). Use a larger multiple of 8 if
   your measurement says so, and give the number in the handback. The button fills its cell
   (its label centred, as a stretched gpui-component button draws it), so
   all five Run buttons are the same width and their left edges line up.
   The status word does not wrap (`whitespace_nowrap`, as the status widget
   already is). The widest status today is "Not implemented" (about 125 px
   with its icon) and fits in 144 px.
2. **The row still wraps at narrow widths.** Keep `flex_wrap` and
   `TEXT_BASIS`: when the window is too narrow for the text's least width
   plus both columns, the status and Run cells move under the text, as
   today. Only their widths change.
3. **Running keeps its `circle` icon.** The busy spinner is on the step's
   Run button (and on Run next or Run all). A spinner in the status as well
   would be a second motion in the same row, and the rule is that the busy
   spinner is the only motion. `fn tone` stays as it is. U1 corrects
   `DESIGN.md`'s status table to match; you do not edit `DESIGN.md`.
4. **The six whole-page scenarios get a 1000×900 window** (was 1000×700):
   `pipeline-empty`, `pipeline-chosen`, `pipeline-bad`, `pipeline-runall`,
   `pipeline-running`, `pipeline-ran`. One size for all six, so the manual's
   Pipeline images stay one size. The three step-4 scenarios keep 1000×1000
   and their clip to `pipeline-step-4`. The CI display is set to at least
   1600×900, and the 1000×1000 windows already open there, so a 900 px tall
   window fits. The page needs about 760 px for five rows with step 1's
   result. 900 px leaves room for the dialog in `pipeline-runall` and for
   step 4's longer description.

### The model and copy API (read only, unchanged)

- `crates/filemanager/src/tools/pipeline/model.rs`: `step_status`,
  `running`, `can_run`, `run_reason`.
- `crates/filemanager/src/tools/pipeline/text.rs`: `RUN`, `RUN_ASKS`,
  `RUNNING`, `status_label`, `step_copy` (M2 adds a field `run_all_note` to
  `StepCopy`. You do not read it, and nothing you write builds a `StepCopy`).
- `fm_ui::widgets::{button, status, StatusTone, IconName}`; tokens
  `SPACE_1…5`, `FONT_SIZE_MD`, `REM` by name from
  `crates/fm-ui/src/theme/tokens.rs`. No new token.

If a fix seems to need a model or copy change, stop and report it as a
request to the planner. None is expected.

### Rules that bind it

- No new Tab stop, key, tooltip or label. The Run buttons keep their ids,
  tooltips (`text::run_tooltip`), accessible names (`text::run_aria`),
  reasons, busy and disabled states, focus handling and tags
  (`pipeline-run-{n}`).
- Ownership: `crates/filemanager/src/tools/pipeline/view/` and
  `crates/fm-shoot/src/scenarios/pipeline.rs` only.
- `cargo fmt` clean; clippy `pedantic` with `-D warnings` (both clippy runs,
  since the scenarios build with the harness).

## Files

Edit:
- `crates/filemanager/src/tools/pipeline/view/steps.rs`: decisions 1–3
  (`RUN_WIDTH`, the status and Run cells; add the tag
  `pipeline-status-{n}` on the status cell, with a matching debug selector).
- `crates/filemanager/src/tools/pipeline/view/tests.rs`: the tests below.
- `crates/fm-shoot/src/scenarios/pipeline.rs`: decision 4 (`SIZE` becomes
  `(1000.0, 900.0)`; update the module doc, which says 1000x700).

Do not touch: `model.rs`, `text.rs`, `fixtures.rs`, `tests.rs` of the
Pipeline (M2's), `DESIGN.md` (U1's), any other tool, `crates/fm-shoot/src/`
outside `scenarios/pipeline.rs`, `docs/manual/` (M4 refreshes the images).

## Skill

`/impeccable critique` of the Pipeline screenshots, only if you can run the
harness on Windows (`cargo run -p fm-shoot --bin filemanager-shoot -- --out
shots --only pipeline-chosen,pipeline-running,pipeline-ran,pipeline-runall`).
Load the context first (`impeccable context`), read the craft floor, and
extend the established world. Do not run `shape`. If you cannot render on
Windows, say so in the handback. The branch's `windows-build` run
supplies the renders, and the ui-designer critiques them.

## Acceptance criteria

- In a view test at 1000 px wide, with the five steps in different states
  (one Running with its busy button, one Not run with "Run…", step 4 with
  "Run", one Passed, one Not implemented), every `pipeline-status-{n}` has
  the same left x and a width of `STATUS_WIDTH`, and every
  `pipeline-run-{n}` has the same left x and a width of `RUN_WIDTH`.
- At the 800 px minimum window, a row whose text needs more than the room
  left wraps its status and Run cells under the text. Nothing overlaps (the
  status cell's bounds and the text block's bounds do not intersect).
- `tone(StepStatus::Running)` is still `(Muted, Circle)`.
- Every Run button keeps its tooltip, accessible name and reason
  (`tooltips` / `controls` tests of the view pass unedited).
- The six whole-page scenarios are 1000×900; the three step-4 ones are
  unchanged; `nine_pipeline_scenarios` and `steps_play` pass.
- Both clippy runs, `cargo fmt --all --check` and `cargo test --workspace`
  pass. (If M1 has landed on the branch first, its listed Database Manager
  view tests may be red. They are U2's. Confirm that no Pipeline test
  fails.)

## Tests proving completion

In `crates/filemanager/src/tools/pipeline/view/tests.rs`:

- `status_and_run_columns_line_up` — the first criterion, over a fixture
  that has rows in those states (drive the model as the existing tests do,
  for example the `Slow` fixture with step 1 running for the busy button).
- `status_column_wraps_at_the_minimum_window` — the second criterion.

In `crates/fm-shoot/src/scenarios/pipeline.rs`'s tests: extend
`nine_pipeline_scenarios` to assert the six sizes and the three step-4
sizes.

Run: `cargo test -p filemanager pipeline`, `cargo test -p fm-shoot`, then
`cargo test --workspace`.

## States covered

- Not run, Waiting (locked, with the "Runs after …" line), Running (busy
  button), Passed, Problems (n), Failed, Not implemented: all draw their
  status in the same fixed column.
- The view's empty (no folder), bad folder and dialog-open states, in the
  new 1000×900 scenario windows.

## Out of scope

- The Run all dialog's text and the report error (M2).
- A spinner in the status column (decided against, above).
- The manual's images and text (M4).
- Any change to the Run next / Run all bar.
