# U7 — Database Manager: "Choose the …" tooltip on an unset reference; `dbmanager-referenced-by` without its redundant wait

Status: done (archived). Landed in PR #71 (f728564, squash-merged to main 2026-12-08). Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)")
Project: critique-backlog   Depends on: M4 of this project (landed:
`text::choose_reference_tooltip`), U6 of this project (landed: the last
task before this one on the Database Manager's view tests).

## Goal

A reference button that reads "Choose…" has the tooltip "Choose the
{name}" instead of "Choose another {name}", and the `dbmanager-referenced-by`
scenario drops a wait step the harness no longer needs.

## Context

**1. The tooltip.** In `crates/filemanager/src/tools/dbmanager/text.rs`:
- `change_reference_tooltip(object_name, table)`: "Choose another {name}",
  else "Choose another object in {table}" (unchanged);
- `choose_reference_tooltip(object_name, table)` (added by M4): "Choose the
  {name}", else "Choose an object in {table}".

The views call `change_reference_tooltip` for every reference button:
`view/values.rs` (the field row's reference editor, around the `tooltip` of
`EditorKind::Reference`) and `view/link_fields.rs` (a link field's
reference, `change_tooltip`). Each view already decides the button's label
with its `choose` flag: "Choose…" exactly when the field has no object
(create and edit forms, nullable or not, field rows and link fields),
else "Change…". Use `choose_reference_tooltip` exactly when the label is
"Choose…", `change_reference_tooltip` otherwise. The tooltip switches when
the field gains or loses an object (after a pick, after Clear, on revert).

**2. The scenario.** `crates/fm-shoot/src/scenarios/dbmanager.rs`,
`dbmanager-referenced-by`: after the `Step::Call` that opens the "book"
group (`m.open_referenced_by(..)`), a `Step::WaitIdle` with the comment "A
frame must draw the loading list first: the sheet's tag from before the
call is still the latest one." is followed by
`Step::WaitFor("db-sheet-settled")`. The harness's tag wait now accepts a
tag only from a frame drawn after the wait began (`fm_ui::probe::frame`),
so that `WaitIdle` and its comment are redundant: remove both. The later
`WaitIdle`s around `scroll_to_refby` and `snap_refby` stay. The scenario's
render must not change.

Rules (`CLAUDE.md`): views use the model's and text's public API only;
every interactive element stays labelled (a tooltip for each button);
scenarios are the ui-implementer's; `cargo fmt` clean, clippy pedantic with
`-D warnings` (also `cargo clippy -p fm-shoot --all-targets`).

## Files

Edit: `crates/filemanager/src/tools/dbmanager/view/values.rs`,
`view/link_fields.rs`, the view tests that assert these tooltips
(`view/tests/tooltips_sheet.rs` and others found by searching for
`change_reference_tooltip`), `crates/fm-shoot/src/scenarios/dbmanager.rs`.
Do not edit: `text.rs`, `model.rs`, the harness outside `scenarios/`.

## Skill

`/impeccable critique` of `dbmanager-referenced-by` (expected unchanged)
and `dbmanager-create` (tooltips do not show in renders; nothing visual is
expected to change).

## Acceptance criteria

- On the create form of the example's `book`, the unset Author's button
  ("Choose…") has the tooltip "Choose the author" (through
  `fm_ui::probe::tooltip` or the existing tooltip helpers); after picking
  an author it reads "Choose another author".
- On an existing book with a Publisher set, after Clear the button reads
  "Choose…" with "Choose the publisher"; after revert, "Change…" with the
  change tooltip.
- A link field's reference follows the same rule.
- `dbmanager-referenced-by` has one `WaitIdle` fewer and its scenario test
  still passes; the next `windows-build` run renders it identically
  (within the determinism gate's threshold).

## Tests proving completion

- `view/tests/tooltips_sheet.rs`: the existing reference tooltip test
  extended with the Choose… cases; a new `link_field_choose_tooltip` (or
  the link-field case added to an existing test).
- The fm-shoot scenario tests (`cargo test -p fm-shoot`).
- Run: `cargo test -p filemanager dbmanager`, `cargo test -p fm-shoot`,
  then `cargo test --workspace`, `cargo fmt --all --check`,
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
  `cargo clippy -p fm-shoot --all-targets -- -D warnings`.

## States covered

Unset reference on the create form, set reference, cleared, reverted, a
link field's reference unset and set.

## Out of scope

The copy itself (M4); other scenarios' waits; the manual images.
