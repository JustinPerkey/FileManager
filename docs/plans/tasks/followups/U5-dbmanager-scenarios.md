# U5 — Database Manager scenarios: wait for what is drawn, park the pointer, frame scrolled sheets cleanly, and two critique-only scenarios

Status: approved 2026-12-07 by the user (AskUserQuestion: "Approve all (Recommended)"; M1 choices: "Yes, as proposed (Recommended)").
Project: followups   Depends on: U2 and U4 (the tags this task waits on),
M1 (the header changes after Edit config), all landed on this branch. Runs
in wave 4, before M4 (the manual's images, which are taken from the
branch's final `windows-build` run).

## Goal

Every Database Manager screenshot scenario waits for the state it shows
(no fixed `Step::Wait`), shows no hover left over from a click, and frames
a scrolled sheet so its top edge does not cut through a row. Two new
scenarios render states that no image shows today.

## Context

### The brief that shapes this task

The screenshots are the manual's images and the ui-designer's material for
critique. They must be deterministic: CI runs the harness twice and fails
if the two runs differ by more than 16 pixels in an image. They must also
show the state the manual describes, with no accidental hover and no row
sliced at a pane's edge. A fixed wait (`Step::Wait(ms)`) is a guess. On a
slow runner it captures too early; on a fast one it only wastes time.
`Step::WaitFor(tag)` runs frames until a probe tag is drawn (up to 5 s),
which is exact when the tag is drawn only in the awaited state. All of this
is in `crates/fm-shoot/src/scenarios/dbmanager.rs`. `Step`, `WaitFor` and
`WaitIdle` are in `crates/fm-shoot/src/lib.rs` (not yours).

The decisions below were made by the ui-designer (`/impeccable shape`,
2026-12-07). Do not reopen them.

### D1 — the ten fixed waits become `WaitFor` (and `WaitIdle` where nothing loads)

Today's ten `Step::Wait(ms)` steps, with what each becomes. Tags marked
(U2) or (U4) were added by those tasks. The others already exist.

| # | Where | Today | Becomes |
| --- | --- | --- | --- |
| 1 | `script()`, after `WaitFor("db-header")` | `Wait(200)` | removed. Each scenario waits for its own state below; `script` keeps `SelectTool` + `WaitFor("db-header")` |
| 2 | `book_open()`, after `WaitFor("db-sheet-title")` | `Wait(300)` | `WaitFor("db-sheet-settled")` (U4) |
| 3 | `dbmanager-tables`, after `Click("db-table-author")` | `Wait(200)` | `WaitFor(AUTHOR_LAST_ROW)`, then `Call(park_pointer)`, `WaitIdle` |
| 4 | `dbmanager-picker`, after `Type("as")` | `Wait(200)` | `WaitFor("db-picker-settled")` (U4), then `WaitIdle` |
| 5 | `dbmanager-create`, after `Click("db-new")` | `Wait(300)` | `WaitFor("db-sheet-new")` (U4), `Call(park_pointer)`, `WaitIdle` |
| 6 | `dbmanager-pickable`, after `Click("db-follow-publisher_id")` | `Wait(300)` | `WaitFor("db-sheet-lookup")` (U4), `WaitFor("db-sheet-settled")`, `Call(park_pointer)`, `WaitIdle` |
| 7 | `dbmanager-referenced-by`, after `open_referenced_by` | `Wait(300)` | `WaitFor("db-sheet-settled")` (U4). The model sets the list loading in the same call, so the tag is not drawn until it has loaded. Check this in the handback |
| 8 | `dbmanager-config-reloaded`, after `Watcher` | `Wait(300)` | `WaitFor("db-notice")`, then `WaitIdle` |
| 9 | `dbmanager-edit-config`, after `Click("db-edit-config")` | `Wait(300)` | `WaitFor("db-notice")`, `WaitFor("db-config-path")` (U2), `Call(park_pointer)`, `WaitIdle` |
| 10 | `dbmanager-shortcuts`, after `Click("db-shortcuts")` | `Wait(200)` | `WaitFor("db-shortcuts-popover")`, then `WaitIdle` |

Because of row 1, add to the scenarios that relied on `script`'s wait:

- `dbmanager-empty` (`EmptyRecent`): `WaitFor("db-empty-recent-0")` before
  its `WaitIdle`.
- `dbmanager-no-config` (`ConfigMissing`): `WaitFor("db-config-missing")`
  (U2) before its `WaitIdle`.
- `dbmanager-shortcuts` (`Loaded`): `WaitFor(AUTHOR_LAST_ROW)` before the
  click, so the list behind the popover has loaded.
- `dbmanager-diagnostics`: its `Click` waits for the toggle. Leave it.

If one of these tags is drawn before the state it stands for (a frame
early), say which in the handback, and wait on the next tag that
distinguishes the state. Do not reintroduce a fixed wait. The
`pipeline-running` scenario's `Wait(600)` is not yours (it is a timed
progress state in another tool's file).

### D2 — park the pointer after a click that leaves a hover

`dbmanager-create` and `dbmanager-edit-config` render the clicked button
("New book", "Edit config") in its hover fill. Add `Step::Call(park_pointer)`
and a `WaitIdle` after the awaited tag (rows 5 and 9 above), as the
scrolled scenarios already do. Rows 3 and 6 above get it for the same
reason (the clicked table row and the followed link).

### D3 — a scrolled sheet's top edge falls in a gap, not through a row

Seen in `dbmanager-validation` (a sliver of the row above "pages" at the
sheet's top) and `dbmanager-referenced-by`. `scroll_sheet_to(window, cx,
tag)` scrolls the target to `SPACE_4` (16 px) below the sheet's top. The
fields are 8 px apart (`SPACE_2`), so the bottom 8 px of the row above
show.

Decision: `scroll_sheet_to` takes the gap above the target, and places the
target's top exactly that far below the sheet's top. The pane's edge then
falls in the empty gap between two rows:

- `scroll_to_pages` (a field row; the sheet's field gap): `SPACE_2`.
- `scroll_to_refby` (a linked-objects group; the groups' gap): `SPACE_3`.

Read the gaps from `view/sheet.rs` and `view/linked_objects.rs` (the
`v_flex` gaps around the field rows and the groups). If they differ from the
above, use what the code says and name it in the handback.

The jump-link scenarios (`dbmanager-m2m`, `dbmanager-link-fields`,
`dbmanager-link-remove`) end at the sheet's scroll limit, where the app's
own jump put them. Their top edge is where the app scrolls, and it is not
re-framed: that is the app's real behaviour, and a static image may show
it. (Recorded as accepted in the project plan.)

### D4 — two scenarios for critique, not for the manual

Two states have no render today, so no critique ever saw them. Add them as
scenarios with **no** manual image. A scenario does not need one
(`crates/fm-shoot/src/tests.rs`: `every_manual_image_has_a_scenario` and
`no_orphan_manual_images` only check images against scenarios). Both use
the `WIDE` window and the `Loaded` fixture, and end with
`Call(park_pointer)` + `WaitIdle`.

- `dbmanager-reference-changed`: "The Quiet Harbour" open (`book(..)`);
  click `db-change-author_id`, `WaitFor("db-picker")`, then pick another
  author than the stored one (through the model, as other scenarios do:
  `open_picker` is already done by the click; find the picker item whose
  label is "Okafor, Tomas" and call `pick(key)`, or click its row's tag if
  the picker rows are tagged), `WaitFor("db-ref-now-author_id")` (the
  changed reference's "now" part, `view/field_row.rs`). It shows the old
  value struck through, the arrow and the new value, plus the save bar with
  one change.
- `dbmanager-add-link`: book 4, "A Short Winter" (`book_open` with
  `open_labelled(m, cx, "book", "A Short Winter")`), whose Genres relation
  has no links, so it waits under Add link to…. `Click("db-add-link")`,
  `WaitFor("db-add-link-item-0")` (the menu's first item, `MenuButton`'s
  `{id}-item-{ix}` tag). It shows the Linked objects heading with the open
  menu. In the example data, book 4 has no genres and no contributors, so the
  menu lists both relations.

The module doc ("The 25 Database Manager scenarios of the user manual")
becomes "The 27 Database Manager scenarios: 25 for the user manual, and
two for critique only (`dbmanager-reference-changed`,
`dbmanager-add-link`)".

### Rules that bind it

- Ownership: `crates/fm-shoot/src/scenarios/` only (here, `dbmanager.rs`).
  You change no view, no harness code (`crates/fm-shoot/src/{lib,steps,cli,compare,tests}.rs`
  are the backend's), and no manual image or text (M4 refreshes them).
- Scenarios drive the model only through `with_model`, as today; a
  scenario never edits files outside the fixture's temp dir.
- No fixed `Step::Wait` in any Database Manager scenario.
- `cargo fmt` clean; `cargo clippy -p fm-shoot --all-targets -- -D warnings`.

## Files

Edit: `crates/fm-shoot/src/scenarios/dbmanager.rs` (steps, helpers, the
two new scenarios, its tests).

Do not touch: anything else. If a tag you need is missing, that is a gap in
U2 or U4. Report it to the ui-designer; do not add it to a view.

## Skill

`/impeccable critique`, of the 27 Database Manager screenshots, only if you
can run the harness on Windows (`cargo run -p fm-shoot --bin
filemanager-shoot -- --out shots --only <names>`). Load the context,
extend the established world, and do not run `shape`. If you cannot render
on Windows, say so. The branch's `windows-build` run renders all
scenarios twice, and the ui-designer critiques that run, including the
two new images.

## Acceptance criteria

- `all()` has 27 scenarios with unique names, all `dbmanager-*`.
- No scenario in `all()` contains a `Step::Wait(_)` (asserted by a test).
- `dbmanager-create`, `-edit-config`, `-tables`, `-pickable`,
  `-reference-changed` and `-add-link` end with the pointer parked
  (`Call(park_pointer)` followed by `WaitIdle`).
- `scroll_sheet_to` takes the gap. After `dbmanager-validation` plays,
  `db-field-pages`'s top is `SPACE_2` (or the code's field gap) below
  `db-sheet-scroll`'s top, to within 1 px. The same holds for
  `dbmanager-referenced-by` with its group gap.
- In the test player (`steps_play`), every scenario plays to the end. The
  per-scenario assertions in the module's tests are extended for the two
  new ones: `db-ref-now-author_id` and `db-save-status` drawn, and the model's draft
  holding one changed field, for `-reference-changed`; `db-add-link-item-0` drawn for
  `-add-link`. `dbmanager-edit-config` ends with `db-config-path` drawn and
  `db-config-missing` not drawn.
- `cargo test -p fm-shoot` passes, including `every_manual_image_has_a_scenario`
  and `no_orphan_manual_images`; `cargo clippy -p fm-shoot --all-targets
  -- -D warnings` and `cargo fmt --all --check` pass; `cargo test
  --workspace` passes.

## Tests proving completion

In `crates/fm-shoot/src/scenarios/dbmanager.rs`'s test module:

- rename `twenty_five_scenarios_with_unique_names` to
  `twenty_seven_scenarios_with_unique_names` (27)
- `no_fixed_waits` (walk every scenario's steps; no `Step::Wait`)
- `clicked_scenarios_park_the_pointer` (the six names above end with
  `Call(_)`, `WaitIdle`. Compare the `Call`'s function pointer with
  `park_pointer` if that is possible on stable, else assert the shape and
  say so)
- the extended `steps_play` assertions, including the D3 offsets

Run: `cargo test -p fm-shoot`, then `cargo test --workspace`.

## States covered

- Empty (with recent databases), no config, config problems, read-only
  config, loaded table list, object sheet (three widths), create form,
  picker searching and settled, validation errors, m2m and link-field
  editing, conflict, pickable (lookup) object, referenced-by, delete and
  blocked delete, config reloaded, Edit config (starter created, header
  updated), backup notice, leave prompt, close prompt, shortcuts.
- New: a changed reference (old → new), Add link to… open.

## Out of scope

- The manual's images and text (M4): neither new scenario gets an image.
- Pipeline, Schedule and Tar Packager scenarios.
- The harness itself (a `WaitForText` step, timings, the determinism gate).
- Re-framing the jump-link scenarios that end at the scroll limit (D3).
