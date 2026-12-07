# U5 — Pipeline: a step's problem bullets wrap inside the step

Status: done (archived). Previous status: approved 2026-12-04 by the user (AskUserQuestion: "Approve all (Recommended)"). Written 2026-12-04 by the ui-designer
from the `critique` of the `pipeline-*` renders of the first green
`windows-build` run (PR #66, run 47434880369, head b8e3d1f; layout L6
step 3). This defect keeps `pipeline-dbcheck-noreport` out of the manual.
Project: pipeline-dbcheck   Depends on: U2, U3, U4 (landed). It may run
beside dbmanager U22 and U23: they edit other files.

## Goal

Make every problem bullet under a Pipeline step wrap inside the step's
row, so that no problem text is clipped.

## Context

### What is wrong

In `pipeline-dbcheck-noreport` (the step 4 row, clipped to
`pipeline-step-4`, 760 px wide), the first bullet is clipped at the right
edge of the row, with no ellipsis:

> • The report database-check-report.txt could not be written in this
> folder: Access is denied. (os error 5). Only the pr…

It is the one message the user has to read in full: it says why the step
does not pass. `DESIGN.md`'s Do's say: "wrap, never truncate, messages
the user must read in full."

### The cause

`crates/filemanager/src/tools/pipeline/view/steps.rs`, `fn issues_list`
(about line 251). Each bullet is
`h_flex().items_start().gap(SPACE_1)`, holding:
- `body("•")`;
- an `h_flex().flex_wrap().min_w_0()` with the optional mono
  subdirectory and `body(issue.message)`.

The inner `h_flex` is a flex item with no `flex_1`/`flex_shrink`, and its
text child is a flex item with no `min_w_0`. So neither shrinks below the
text's one-line width, and the text never wraps.

The existing test `long_root_issue_stays_inside_its_cell` (about line 893)
only checks the bounds of the list and the row (`pipeline-issues-1`,
`pipeline-step-1`). Those stay inside the page while the text overflows
them, so the test passes on the bug.

### Required behaviour

- A bullet's text wraps at the step's width: the text's first line starts
  after the bullet, and later lines align with the first line's text, not
  with the bullet (a hanging indent).
- With a subdirectory, its mono "name: " stays at the start of the text.
  The message may continue on the same line and wrap after it.
- The bullet glyph stays top-aligned with the first line.
- This holds for every step's problem list (the list is shared), at the
  minimum window 800×560 and at 1000×700.
- No change to the summary line, the "not listed" line, the report row,
  the status column or the Run button.

Add a debug selector `pipeline-issue-{n}-{j}` (step number `n`, 1-based
problem index `j`) on each bullet's text element, so tests can measure it.

### The model and copy API (read only, unchanged)

- `crates/filemanager/src/tools/pipeline/model.rs`: `StepView`,
  `StepReport` (`issues`, each with `subdirectory` and `message`;
  `unlisted`).
- `crates/filemanager/src/tools/pipeline/text.rs`: `problems_aria`,
  `not_listed`. No copy changes. The message text, "(os error 5)" included,
  comes from the domain and is out of scope here. If the fix seems to need
  a model change, stop and report it as a request to the planner. None is
  expected.
- Tokens by name from `crates/fm-ui/src/theme/tokens.rs`: `SPACE_1`,
  `SPACE_4`. No new token.

### Rules that bind it

- No new control, Tab stop, label or tooltip. The list keeps its role
  (`Role::List`), its aria label and its items' `Role::ListItem`.
- `cargo fmt` clean; clippy `pedantic` with `-D warnings`.

## Files

Edit:
- `crates/filemanager/src/tools/pipeline/view/steps.rs`: `issues_list`
  only.
- `crates/filemanager/src/tools/pipeline/view/tests.rs`: the tests below.

Do not touch: any other Pipeline view file, `model.rs`, `text.rs`,
`fixtures.rs`, `crates/fm-ui/`, `crates/fm-shoot/`, the Database Manager.

## Skill

`/impeccable critique` of `pipeline-dbcheck-noreport` and
`pipeline-dbcheck-many`, only if you can run the harness on Windows
(`cargo run -p fm-shoot --bin filemanager-shoot -- --out shots --only
pipeline-dbcheck,pipeline-dbcheck-many,pipeline-dbcheck-noreport`). Load the
context first (`impeccable context`) and extend the established world
(`DESIGN.md`); no `shape`. Otherwise say so in the hand-off: the next
`windows-build` run supplies the renders.

## Acceptance criteria

1. With `PipelineFixture::DatabaseNoReport`, at 1000×700 and at 800×560,
   `pipeline-issue-4-1`'s right edge is at or before `pipeline-step-4`'s
   right edge, and it is taller than one line (the message wraps).
2. With `FixturePipeline::chosen().with_behavior(StepId::Verify,
   Behavior::Problems(…, vec![(None, "word ".repeat(60))]))`, as in
   `long_root_issue_stays_inside_its_cell`, after running step 1,
   `pipeline-issue-1-1` ends inside `pipeline-page`, and its left edge is
   right of the bullet's.
3. With a subdirectory problem (`(Some(name), long message)`), the text
   element ends inside the step row, and the mono name starts at the text
   element's left edge.
4. `PipelineFixture::Database` and `DatabaseMany` draw as before: each
   `pipeline-issue-4-{j}` is one line (their messages are short), and the
   existing tests pass unedited.
5. `cargo fmt --all --check`, both clippy runs
   (`--workspace --exclude fm-shoot` and `-p fm-shoot`, `--all-targets -D
   warnings`) and `cargo test --workspace` pass.

## Tests proving completion

In `crates/filemanager/src/tools/pipeline/view/tests.rs` (helpers there:
`open`, `database`, `click`, `idle`, `has`; `cx.simulate_resize`):
- `problem_text_wraps_inside_the_step` (criterion 1, both sizes);
- `long_root_issue_text_wraps` (criterion 2);
- `subdirectory_problem_wraps_after_the_name` (criterion 3).

Each must fail on today's code. Check that before the fix. The test text
system gives every glyph the same advance, so the overflow shows in the
bounds.

Command: `cargo test -p filemanager pipeline::view`, then
`cargo test --workspace`.

## States covered

- Error: a step with problems (Verify and Check database), and the report
  that could not be written (`DatabaseNoReport`).
- Success, loading and empty: unchanged, with no problem list.

## Out of scope

- The status column's x position, which moves between rows; the clipping
  of step 5 at the bottom of the 1000×700 scenarios; the "(os error 5)"
  wording; the Run all dialog's copy. These are follow-ups, not this
  task's.
