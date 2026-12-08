# U1 — Pipeline: a step's status and its Run button wrap together

Status: proposed, awaiting approval. Its layout choice waits for the
ui-designer's ruling (H1); the ui-designer may amend this plan.
Project: critique-backlog   Depends on: none (no model or copy change)

## Goal

In the Pipeline's step list, a step's status and its Run button never
separate: when the row is too narrow for both beside the text, they move
under the text together, so Run never sits alone under the step number.

## Context

The critique of the final renders (2026-12-08) found that in windows 800 to
811 px wide the Run button wraps on its own under the step number while the
status stays beside the text.

The row today (`crates/filemanager/src/tools/pipeline/view/steps.rs`,
`row`): one `h_flex().flex_wrap()` (gap x `SPACE_3`, gap y `SPACE_2`) with
four items: `step_number(n)`; the text column (`flex_basis(TEXT_BASIS)`,
256 px, grows and shrinks, `min_w_0`, tagged `pipeline-text-{n}` through a
debug selector); the status cell (`flex_none`, `w(STATUS_WIDTH)` 144 px,
tagged `pipeline-status-{n}`); the Run cell (`v_flex().flex_none()
.w(RUN_WIDTH)` 112 px holding the button tagged `pipeline-run-{n}`).

**The layout (planner's proposal, H1; the ui-designer rules):** put the
status cell and the Run cell in one `h_flex().flex_none()` group with the
row's `SPACE_3` gap between them, so the group wraps as a unit. Beside the
text, nothing changes visually: both columns keep their widths, and every
row's status and Run start at the same x (the existing test
`status_and_run_columns_line_up` must still pass). When the group wraps, it
starts at the row's left edge under the step number and text, the status
first. If the ui-designer rules instead that a wrapped group (or a wrapped
Run) indents to the text column, this plan is amended with that rule
before it runs.

Tokens: `SPACE_2`, `SPACE_3` (values in `crates/fm-ui/src/theme/tokens.rs`).
No new token, no copy change: the labels, tooltips and accessible names
come from `crates/filemanager/src/tools/pipeline/text.rs`
(`text::RUN`, `RUN_ASKS`, `RUNNING`, `run_tooltip`, `run_aria`,
`status_label`) and do not change.

Rules (`CLAUDE.md`): views use the model's API only; every interactive
element stays keyboard reachable and labelled (the Run button keeps its tab
order after the step's text, its tooltip and accessible name); tags go last
in a chain; `cargo fmt` clean and clippy pedantic with `-D warnings`.

## Files

Edit: `crates/filemanager/src/tools/pipeline/view/steps.rs`,
`crates/filemanager/src/tools/pipeline/view/tests.rs`.
Do not edit: the Pipeline's `model.rs`, `text.rs`, the scenarios (the
scenario windows are 1000 px wide and do not wrap), any other tool.

## Skill

`/impeccable critique` of the `pipeline-*` screenshots from the branch's
`windows-build` run (they should be unchanged at 1000 px); no `shape`.

## Acceptance criteria

- At every content width from 600 to 640 px (the 800–840 px windows less the
  192 px sidebar) and at 420 px, for each of the five steps: the status and
  the Run button share a top (within 0.5 px), neither overlaps the text,
  and the Run button is right of the status.
- At 1000 px windows the status and Run columns line up across rows as
  before (`status_and_run_columns_line_up`).
- Tab order and the Run button's tooltip and accessible name are unchanged.

## Tests proving completion

- `status_column_wraps_at_the_minimum_window` rewritten for the new rule
  (it asserts today's "Run wraps under, status stays beside");
- a new `status_and_run_wrap_together`, sweeping the widths above;
- `status_and_run_columns_line_up` unchanged and passing.
- Run: `cargo test -p filemanager pipeline`, then `cargo test --workspace`,
  `cargo fmt --all --check`,
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`.

## States covered

Not run, Waiting, Running (busy Run label "Running…", the widest), Passed,
Problems, Not implemented, Failed: the group's width is fixed, so every
state wraps the same way.

## Out of scope

The step result panels below the row, the run bar, the scenarios, the
manual.
