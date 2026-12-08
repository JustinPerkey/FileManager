# U2 — Database Manager: plain values in the value column start where input text starts

Status: done (archived). Landed in PR #71 (f728564, squash-merged to main 2026-12-08). Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)"). Scope ruled by the ui-designer
(H2, 2026-12-08): every plain value, as below.
Project: critique-backlog   Depends on: none (no model or copy change)

## Goal

In a sheet's field rows, every value drawn as plain text starts at the same
x as the text inside an input in that column, so the value column has one
text edge and a reference no longer jumps 8 px when it is set.

## Context

The critique of the final renders (2026-12-08) measured, at the
`dbmanager-create` scenario's size, plain values ("Not set", "Set
automatically", muted known defaults, the struck old reference) starting at
the cell edge, x 897, while an input's text starts at x 905. When a
reference is set, its label moves from one to the other.

The value cell (`crates/filemanager/src/tools/dbmanager/view/field_row.rs`):
- `value(...)` draws `Value::Input` as a read-only `text_input` /
  `text_area` (text at the input's inner x); `Value::Check` as a checkbox;
  `Value::Reference` through `reference::in_value_cell`, which pulls the
  link left by `REFERENCE_INSET` (`SPACE_3 - SPACE_2`, in
  `view/reference.rs`) so the link's label text meets the input's text x;
  and `Value::Bytes`, `Value::Label`, `Value::NotSet` (muted
  `text::NOT_SET`), `Value::Missing` and `Value::Automatic` as plain text at
  the cell edge.
- the reference editor's `shown` element: on the create form a staged label
  (`body(label)`) or muted `text::NOT_SET`; on an existing object
  `old_to_new(...)`, the struck old value, an arrow and the new label
  (tagged `db-ref-was-{column}` / `db-ref-now-{column}`).

`Value` is defined in `view/values.rs`. The probe tag on a field row is
`db-field-{column}`; an editable input is `db-edit-{column}`; a followable
reference is `db-follow-{column}`. The existing test
`reference_label_aligns_with_input_text`
(`view/tests/sheet_followups.rs`) checks the reference against the input.

**The rule (ruled by the ui-designer, H2).** A column has one text x.
- **Inset to the input-text x:** every plain value in a field row's value
  column:
  - `NotSet` (muted "Not set");
  - `Automatic` ("Set automatically" and muted known defaults);
  - `Label`;
  - `Bytes`;
  - `Missing` (its mono raw value and "Missing object", as one group);
  - the whole `old_to_new` group (struck old value, arrow, new label);
  - the create form's staged reference label and its "Not set".
- **The constant:** name the distance once, next to `REFERENCE_INSET` in
  `view/reference.rs`, for example `PLAIN_INSET`. It is the input's 1 px
  left border plus its `SPACE_2` text padding. Its doc comment says where
  it comes from. The critique measured 8 px (cell edge x 897, input text
  x 905). The test, which measures the drawn input text, is the
  authority: if it shows the arithmetic is off by the border, the
  constant follows the measurement and its comment says why.
- **How to apply it:** as left padding on one wrapper around the plain
  value (a `div().pl(px(PLAIN_INSET))` that takes the value), not as a
  margin on each text. The wrapper carries the test tag.
- **Not inset:**
  - `Value::Check` (a control; its box stays at the cell edge);
  - references (already at the input-text x through
    `reference::in_value_cell`);
  - link fields (no value column; an earlier ruling gives them no inset);
  - the label column;
  - hints, problem lines and issue lines. They stay at the cell edge,
    under an input's left border, as they do under an input today. Under
    a plain value, the hint therefore starts 8 px left of the value, the
    same relation as under an input. This is intended.
- Why (the ruling): a reference no longer jumps 8 px when it is set or
  staged, and a read-only table's column reads as one column with the
  inputs and links of editable ones.

Tokens: `SPACE_2`, `SPACE_3` (values in `crates/fm-ui/src/theme/tokens.rs`).
No copy change: the strings are `text::NOT_SET`, `text::SET_AUTOMATICALLY`,
`text::MISSING_OBJECT` in `crates/filemanager/src/tools/dbmanager/text.rs`.

Rules (`CLAUDE.md`): views use the model's API only; nothing here is
interactive except what already is (references stay Tab stops with their
tooltips); tags go last in a chain; `cargo fmt` clean and clippy pedantic
with `-D warnings`.

## Files

Edit: `crates/filemanager/src/tools/dbmanager/view/field_row.rs`,
`view/reference.rs`, `view/tests/sheet_followups.rs` (or a new child test
module under `view/tests/`, registered in `view/tests.rs`).
Do not edit: `model.rs`, `text.rs`, `values.rs`'s data types, link fields,
the scenarios.

## Skill

Run `impeccable context` once and read the skill's
`reference/craft-floor.md` before editing. Extend the established world; no
new direction, no `shape`. Then `/impeccable critique` of `dbmanager-create`,
`dbmanager-object`, `dbmanager-validation`, `dbmanager-reference-changed`
and `dbmanager-readonly-config` from the branch's `windows-build` run.

## Acceptance criteria

- On the create form of the example's `book`: the left edge of "Not set"
  (unset Author), of a "Set automatically" value and of a known default is
  the input-text x of the Title input in the same column (within 0.5 px).
- After choosing an Author on the create form, the staged label starts at
  the same x as "Not set" did.
- On an existing book with its Author changed, the struck old value starts
  at that x.
- A read-only table's `Label`, `Bytes` and `Missing` values start at that x.
- Hints and problem lines keep their x (the cell edge), on editable and
  read-only rows alike.
- `reference_label_aligns_with_input_text` still passes; checkbox and
  link-field positions are unchanged (an existing test or a new assertion).
- Keyboard: Tab order and every tooltip are unchanged.

## Tests proving completion

A new view test module (for example `view/tests/value_inset.rs`) with
`plain_values_start_at_input_text`, `staged_reference_does_not_jump` and
`struck_old_value_starts_at_input_text`, using tags added on the plain value
wrappers (for example `db-value-{column}`; add them last in the chain).
Run: `cargo test -p filemanager dbmanager`, then `cargo test --workspace`,
`cargo fmt --all --check`,
`cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`.

## States covered

Create form (unset, staged, automatic, known default); existing object
(set, changed reference, missing object); read-only table; database
read-only.

## Out of scope

Hints under values (U3), link fields, the manual images (refreshed by the
project's last task).
