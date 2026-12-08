# U2 — Database Manager: plain values in the value column start where input text starts

Status: proposed, awaiting approval. Its scope waits for the
ui-designer's ruling (H2); the ui-designer may amend this plan.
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

**The rule (planner's proposal, H2; the ui-designer rules):** every plain
value in a field row's value column starts at the input-text x: `NotSet`,
`Automatic`, `Label`, `Bytes`, `Missing` (its mono raw value and "Missing
object"), the whole `old_to_new` group, and the create form's staged label
and its "Not set". Name the distance once, next to `REFERENCE_INSET` in
`view/reference.rs` (for example `PLAIN_INSET`: the input's left border
plus its text padding; the critique measured 8 px), with a doc comment
saying where it comes from, and apply it as left padding on a wrapper, not
as a margin on each text. Not changed: `Value::Check` (a control; its box
stays at the cell edge), references (already aligned), link fields (they
have no value column and, by an earlier ruling, no inset), the label
column, hints and problem lines (they stay at the cell edge, under the
input's border, as today), unless the ui-designer rules otherwise.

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

`/impeccable critique` of `dbmanager-create`, `dbmanager-object`,
`dbmanager-validation` and `dbmanager-reference-changed` from the branch's
`windows-build` run.

## Acceptance criteria

- On the create form of the example's `book`: the left edge of "Not set"
  (unset Author), of a "Set automatically" value and of a known default is
  the input-text x of the Title input in the same column (within 0.5 px).
- After choosing an Author on the create form, the staged label starts at
  the same x as "Not set" did.
- On an existing book with its Author changed, the struck old value starts
  at that x.
- A read-only table's `Label`, `Bytes` and `Missing` values start at that x.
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
