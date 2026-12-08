# U4 — Database Manager: a jump link never leaves a line cut at the sheet's top

Status: proposed, **conditional**. Runs only if the user reopens the
accepted gap "a jump can cut a line at the sheet's top", and only after the
ui-designer has chosen the mechanism (H4) and amended this plan to name it.
Until then it must not be handed to an implementer.
Project: critique-backlog   Depends on: U3 of this project (landed; same
view tests), the ruling above. No model or copy change.

## Goal

After a save bar jump link scrolls the sheet, the sheet's top edge falls in
a gap between rows, never through a line of text.

## Context

The save bar's jump links (`crates/filemanager/src/tools/dbmanager/view/save_bar.rs`,
`SectionKey::jump_id`, tags `db-save-jump-fields` and one per relation)
call `DbmanagerView::jump_to_section` (`view/mod.rs`), which runs
`ScrollAnchor::scroll_to` on the section's anchor (`anchors`, built from
`sheet_scroll`) and then focuses the section's heading. `scroll_to` puts
the anchor's top at the sheet's top; when the sheet cannot scroll that far
(the target is near the end), the scroll stops at its limit and the top
edge can cut a text line in half. The `dbmanager-m2m` screenshot shows it.
Today this is accepted: a partial row at a scrolling pane's edge is the
app's real behaviour.

**Mechanism: chosen by the ui-designer (H4).** The two candidates:

- (a) After a jump that the scroll limit stopped, move the offset to the
  nearest gap between rows above the cut (so the top shows a whole row and
  the target stays visible). Needs the bounds of the rows in the sheet
  after layout; the field rows are tagged `db-field-{column}` and link rows
  and group headings carry their own tags, but the view must read real
  layout bounds, not the probe (the probe is test-only).
- (b) End the sheet's scroll content with enough space that every jump
  target can reach the top, so `scroll_to` never stops at the limit. Adds
  blank scroll room at the end of a sheet.

The planner leans to (a). The ui-designer writes the chosen mechanism, its
exact rule (what counts as a gap; whether a manual scroll is ever adjusted:
it must not be), and any token, into this section before approval.

Tokens: by the ruling. No copy change.

Rules (`CLAUDE.md`): views use the model's API only; keyboard focus still
lands on the section's heading after a jump, and focusing a heading still
moves nothing (`focusing_a_heading_moves_nothing`); `cargo fmt` clean and
clippy pedantic with `-D warnings`.

## Files

Edit: `crates/filemanager/src/tools/dbmanager/view/mod.rs`
(`jump_to_section` and what it needs), possibly `view/sheet.rs` /
`view/section.rs`, and a child test module under `view/tests/`.
Do not edit: `model.rs`, `text.rs`, the scenarios (the jump-link scenarios
keep their steps; their renders change).

## Skill

`/impeccable critique` of `dbmanager-m2m`, `dbmanager-link-fields` and
`dbmanager-link-remove` from the branch's `windows-build` run.

## Acceptance criteria

- For each jump link in the m2m, link-fields and link-remove situations, at
  the scenario window sizes: after the jump, no tagged row or heading in
  the sheet crosses the sheet's top edge (its top is at or below the edge,
  or its bottom at or above it).
- The jump's target heading is visible and focused.
- A scroll by wheel or keyboard is never adjusted.

## Tests proving completion

New tests in a view test module (for example `view/tests/jump.rs`):
`jump_at_the_scroll_limit_lands_in_a_gap`, `jump_focuses_the_heading`,
`manual_scroll_is_not_adjusted`. Run: `cargo test -p filemanager dbmanager`,
then `cargo test --workspace`, `cargo fmt --all --check`,
`cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`.

## States covered

A jump to Fields, to a relation group in the middle, to the last group
(the scroll limit); a short sheet that does not scroll.

## Out of scope

Scrolling of the object list, the picker and other panes; the scenarios;
the manual images (refreshed by the project's last task).
