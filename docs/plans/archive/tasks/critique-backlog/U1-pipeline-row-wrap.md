# U1 — Pipeline: a step's status and its Run button wrap together

Status: done (archived). Landed in PR #71 (f728564, squash-merged to main 2026-12-08). Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)"). Layout ruled by the ui-designer
(H1, 2026-12-08); the rule is below.
Project: critique-backlog   Depends on: none (no model or copy change)

## Goal

In the Pipeline's step list, a step's status and its Run button never
separate: when the row is too narrow for both beside the text, they move
under the text together, starting at the title's x, so Run never sits
alone under the step number.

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

The step's result panel under the row (`result` in the same file) is
already indented to the text column by `SPACE_5 + SPACE_3` (the number's
24 px plus the row's gap). That indent is the step's content column.

**The layout (ruled by the ui-designer, H1).**

- The row becomes two parts, `number | head`. The outer row is an `h_flex`
  with no wrap, `items_center` and `gap_x(SPACE_3)`, holding
  `step_number(n)` and the head. The head is `flex_1`, `min_w_0`, a
  wrapping `h_flex` (`flex_wrap`, `items_center`, gap x `SPACE_3`, gap y
  `SPACE_2`) of two items:
  - the text column, as today (`flex_basis(TEXT_BASIS)`, grows and
    shrinks, `min_w_0`, the `pipeline-text-{n}` selector);
  - the cluster, an `h_flex().flex_none().items_center().gap_x(SPACE_3)`
    holding the status cell (`w(STATUS_WIDTH)`, tagged
    `pipeline-status-{n}`) and the Run cell (`w(RUN_WIDTH)`, holding the
    button tagged `pipeline-run-{n}`). Both cells are unchanged inside.
- Beside the text (the common case, every scenario at 1000 px), nothing
  moves. The number stays vertically centred on the head, the status and
  Run stay centred on the text, and every row's status and Run start at
  the same x. The 1000 px renders must not change.
- When the head is narrower than the text basis plus the gap plus the
  cluster, the cluster wraps as a unit. It goes on a line under the text
  and starts at the text column's x (the title's left edge), the status
  first and Run right of it. It is never under the number. The number
  then centres on the whole head (text and cluster). That is intended:
  the head is one unit.
- Why (the ruling): everything that belongs to a step lines up under its
  title, as its result panel already does, and the number column holds
  only the number. A cluster at the row's left edge would sit under the
  number and break that column.

Tokens (existing, in `crates/fm-ui/src/theme/tokens.rs`): `SPACE_2` (8 px),
`SPACE_3` (12 px), `SPACE_5` (24 px, the number's size). The result panel's
indent is unchanged.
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

Run `impeccable context` once (it loads `PRODUCT.md` and `DESIGN.md`), and
read the skill's `reference/craft-floor.md` before editing. Extend the
established world; this task sets no new direction. After the
`windows-build` run, run `/impeccable critique` on the `pipeline-*`
screenshots. They must be unchanged at 1000 px; any change there is a
defect of this task. Do not run `shape`.

## Acceptance criteria

- At every content width from 600 to 640 px (the 800–840 px windows less the
  192 px sidebar) and at 420 px, for each of the five steps: the status and
  the Run button share a vertical centre (within 0.5 px), neither overlaps the text,
  and the Run button is right of the status.
- Whenever the status is below the text (its top is below the text's
  bottom), its left edge is the text column's left edge (within 0.5 px),
  and so is the left edge of the step's result panel when there is one.
  Neither is ever left of the text column.
- At a 1000 px window, every row's number, text, status and Run bounds
  are the same as before the change (within 0.5 px).
- At 1000 px windows the status and Run columns line up across rows as
  before (`status_and_run_columns_line_up`).
- Tab order and the Run button's tooltip and accessible name are unchanged.

## Tests proving completion

- `status_column_wraps_at_the_minimum_window` rewritten for the new rule
  (it asserts today's "Run wraps under, status stays beside");
- a new `status_and_run_wrap_together`, sweeping the widths above;
- a new `wrapped_cluster_starts_at_the_text_column` (the status's left
  edge equals the `pipeline-text-{n}` left edge whenever the status is
  below the text, at 420 px and across 600 to 640 px);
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
