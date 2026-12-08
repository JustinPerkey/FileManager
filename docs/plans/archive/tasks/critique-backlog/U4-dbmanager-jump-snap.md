# U4 — Database Manager: a jump link never leaves a line cut at the sheet's top

Status: done (archived). Landed in PR #71 (f728564, squash-merged to main 2026-12-08). Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)"). The user reopened the accepted gap
"a jump can cut a line at the sheet's top" on 2026-12-08. The ui-designer
chose the mechanism (H4, 2026-12-08): snap to a gap after a jump, as
below. Implemented and approved by the reviewer (67411a8); step 5 carries
an amendment recording the accepted deviation.
Project: critique-backlog   Depends on: U3 of this project (landed; same
view tests). No model or copy change.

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
It was an accepted gap until the user reopened it on 2026-12-08.

`ScrollAnchor::scroll_to` (gpui) does not clamp: on the next frame it
sets the scroll handle's offset to put the anchor at the viewport's top,
and layout then clamps the offset to the handle's `max_offset()`. The
sheet's scroll handle is `sheet_scroll` (`ScrollHandle`: `offset()`,
`set_offset()`, `max_offset()`, `bounds()`).

**Mechanism (ruled by the ui-designer, H4): snap to a gap, only after a
jump.**

1. **The jump.** `jump_to_section` runs `scroll_to` and focuses the
   heading, as today. It also arms a one-shot "settle after jump" for this
   section key (a field on `DbmanagerView`), replacing any earlier one.
2. **The settle.** In the frame after the anchor's scroll has been applied
   and clamped, do the following once (`window.on_next_frame` from the
   frame that applied it, or the next render that finds the settle armed;
   either way it runs once, then is cleared):
   - **Stopped at the limit?** It did if `-offset.y` equals
     `max_offset().y` within 0.5 px, so the anchor could not reach the
     top. If it did not, do nothing: the section's top is at the edge,
     which is a gap.
   - **Find the cut unit.** It is the unit whose top is above the
     viewport's top edge and whose bottom is below it, each by more than
     0.5 px. If there is none, do nothing.
   - **Snap.** Set the offset once so that unit's top is at the viewport's
     top edge: the content moves down by `edge - unit.top`, which is less
     than the unit's height. Then `cx.notify()`.
   - **The target wins.** If the snap would put the target heading's
     bottom below the viewport's bottom edge (a viewport too short for the
     cut unit and the heading), do not snap.
3. **Never on a manual scroll.** The settle runs only when armed by a jump.
   A wheel, keyboard (Page Up/Down, arrow), scrollbar or focus-driven
   scroll is never adjusted. A wheel or keyboard scroll that arrives
   between the jump and the settle disarms the settle. Focusing a heading
   still moves nothing.
4. **Units.** Units are the sheet's leaf rows: the sheet header (title
   block), each section title, each field row, each link-field block,
   each Linked objects or Referenced by group header, each checklist row,
   each list item, each banner and each controls row (search and paging).
   Units do not nest; a container of units is not a unit. The gaps
   between units are the only allowed resting places for the top edge.
5. **Bounds.** Record the units' vertical bounds from real layout each
   frame. Use `on_children_prepainted` on the containers whose children
   are units, pushing into a view-owned list cleared at the start of each
   render (`Rc<RefCell<Vec<…>>>`). Use window coordinates, compared with
   `sheet_scroll.bounds()`. Do not use the probe: it is test-only. A unit
   that is taller than the viewport is still a unit (its top goes to the
   edge).

   **Amendment (2026-12-08, after the review of 67411a8; accepted
   deviation).** As implemented, the unit bounds (and the headings' bounds)
   live in a thread-local in `crates/filemanager/src/tools/dbmanager/view/units.rs`,
   cleared at the start of each render (`units::clear`) and refilled while
   the frame prepaints, not in a view-owned `Rc<RefCell<…>>`. The reviewer
   accepted it: the UI runs on one thread and there is one `DbmanagerView`
   per window, so the thread-local always describes the frame drawn last.
   `units.rs` also holds `snap_delta`, the snap computation of step 2.
   Also as implemented: the settle runs **two frames** after the jump,
   because gpui's `ScrollAnchor` applies its offset on the next frame
   (the first frame after the jump draws the anchor's scroll and its
   clamp; the settle reads that frame's bounds on the one after).
6. **The bottom edge.** After a snap the content ends a little below the
   viewport, so a line may be cut at the bottom. That is accepted: it is
   the normal state of scrolled content, and the eye goes to the top
   after a jump.

Why (a) and not (b): (b), blank room at the end of every sheet, changes
the scroll range of every manual scroll and leaves an empty tail on every
sheet. (a) shifts the view by less than one row, only after a jump.

A one-frame draw of the clamped position before the snap is acceptable.
Tests and the harness wait for idle.

Tokens: none new. No copy change.

Rules (`CLAUDE.md`): views use the model's API only; keyboard focus still
lands on the section's heading after a jump, and focusing a heading still
moves nothing (`focusing_a_heading_moves_nothing`); `cargo fmt` clean and
clippy pedantic with `-D warnings`.

## Files

Edit: `crates/filemanager/src/tools/dbmanager/view/mod.rs`
(`jump_to_section`, the armed settle, the units list), and the files whose
containers hold units and need `on_children_prepainted`: among
`view/sheet.rs`, `view/sheet_header.rs`, `view/section.rs`,
`view/workspace.rs`, `view/linked_objects.rs`, `view/referenced_by.rs`,
`view/checklist.rs` and `view/link_fields.rs`, only those that need it.
Add a child test module under `view/tests/`, registered in `view/tests.rs`.
Do not edit: `model.rs`, `text.rs`, the scenarios (the jump-link scenarios
keep their steps; their renders change).

## Skill

Run `impeccable context` once and read the skill's
`reference/craft-floor.md` before editing. Extend the established world; no
`shape`. Then `/impeccable critique` of `dbmanager-m2m`, `dbmanager-link-fields` and
`dbmanager-link-remove` from the branch's `windows-build` run.

## Acceptance criteria

- For each jump link in the m2m, link-fields and link-remove situations, at
  the scenario window sizes: after the jump, no tagged row or heading in
  the sheet crosses the sheet's top edge (its top is at or below the edge,
  or its bottom at or above it).
- The jump's target heading is visible and focused.
- A scroll by wheel or keyboard is never adjusted, even when it leaves a
  line cut at the top.
- A jump that the scroll limit did not stop leaves the section's top at
  the sheet's top (unchanged behaviour).
- When the viewport is too short for the cut unit and the target heading
  together, the jump does not snap and the heading stays visible.

## Tests proving completion

New tests in a view test module (for example `view/tests/jump.rs`):
`jump_at_the_scroll_limit_lands_in_a_gap`, `jump_focuses_the_heading`,
`manual_scroll_is_not_adjusted`, `jump_not_at_the_limit_is_unchanged`,
`short_viewport_keeps_the_target_visible`. The tests read bounds through
the probe tags (`db-field-{column}`, the section and group tags); the view
itself reads layout bounds as described above. Run: `cargo test -p filemanager dbmanager`,
then `cargo test --workspace`, `cargo fmt --all --check`,
`cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`.

## States covered

A jump to Fields, to a relation group in the middle, to the last group
(the scroll limit); a short sheet that does not scroll.

## Out of scope

Scrolling of the object list, the picker and other panes; the scenarios;
the manual images (refreshed by the project's last task).
