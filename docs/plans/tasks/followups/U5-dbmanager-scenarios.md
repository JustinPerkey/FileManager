# U5 — Database Manager scenarios: wait for what is drawn, park the pointer, frame scrolled sheets cleanly, and two critique-only scenarios

Status: approved 2026-12-07 by the user (AskUserQuestion: "Approve all (Recommended)"; M1 choices: "Yes, as proposed (Recommended)").
**Amended 2026-12-07 by the planner (A1-A3 below, marked "Amendment"):
approved 2026-12-07 by the user (AskUserQuestion: "Approve (Recommended)").** Reviewed by the ui-designer 2026-12-07: A1–A3 accepted, with the
refinements marked "(ui-designer)" below.
**Amended again 2026-12-07 by the planner for M6 (A4 below, marked
"Amendment (M6)"): approved 2026-12-07 by the user (AskUserQuestion: "Approve (Recommended)").**
Project: followups   Depends on: U2 and U4 (the tags this task waits on),
M1 (the header changes after Edit config), (Amendment) M5 (a
many-to-many junction that carries data is listed), and (Amendment (M6))
M6 (a listed junction's objects are named after the two objects they
link), all landed on this branch. Runs after M5 and M6 and before M4 (the manual's images, which are taken
from the branch's final `windows-build` run).

## Goal

Every Database Manager screenshot scenario waits for the state it shows
(no fixed `Step::Wait`), shows no hover left over from a click, and frames
a scrolled sheet so its top edge does not cut through a row. Two new
scenarios render states that no image shows today.

## Context

### Amendment (2026-12-07): what M5 changed, and what this task does about it

M5 (backend, landed before this task) makes the Database Manager list a
many-to-many junction whose rows carry data besides the two foreign keys.
In the example that is `contribution` (role, position): the Tables list
now reads Authors, book, Genres, **contribution** (with a Read-only tag),
member, loan; `book_genre` (two keys only) stays unlisted. A contribution
object is read-only; its sheet shows Book and Author as reference links
that can be followed (`db-follow-book_id`, `db-follow-author_id`), Role and
Position as read-only values, and under its title the reason
`text::junction_read_only("book", "Authors")` = "Links between book and
Authors. Change them on either side, under Linked objects." The model
lists contribution objects with labels `contribution #1, 2`,
`contribution #2, 3`, `contribution #3, 1` (key order). No view changed.

- **A1, first step: the view-test fallout.** M5 leaves
  `crates/filemanager/src/tools/dbmanager/view/tests/render_fixes.rs::table_rows_without_a_tag_stay_one_line`
  red: under the `Loaded` fixture it asserts that no listed table has a
  Read-only tag, and `contribution` now has one. Fix the test, not the view:
  it checks the tables that are editable (leave out the names whose
  `TableView.mode` is not `Editable`, read from `listed_tables()`), and a
  new assertion checks that `db-table-tag-contribution` is drawn under the
  `Loaded` fixture. Then run `cargo test -p filemanager` and `cargo test -p
  fm-shoot`: any other view or scenario test that fails only because
  `contribution` is now listed (one more row in the Tables list, a row
  index, a count) is in scope and fixed the same way, by the test's
  expectation, never by changing a view. Name each in the handback. A
  failure with another cause is reported, not fixed.
  (ui-designer) `contribution` is the first tagged row among untagged ones
  under `Loaded`, so the new test also checks its geometry the way
  `read_only_tag_sits_under_the_table_name` does under `ReadonlyConfig`:
  the tag's top at or below the name's bottom, the tag's left edge within
  1 px of the name's, and the name's right edge at the row's content edge
  (row right minus 12 px padding and 1 px border, within 1 px). Reuse that
  test's arithmetic; do not change the view if it fails, report it.
- **A2, `dbmanager-tables`.** Its per-scenario assertions add
  `db-table-contribution` drawn, with `db-table-tag-contribution`, and
  `db-table-book_genre` not drawn. Every Database Manager image that shows
  the Tables pane now includes that row; that is expected, and M4 takes the
  images from CI as they come.
- **A3, one more critique-only scenario, `dbmanager-junction`** (no manual
  image, like D4's two): `WIDE`, `Loaded`; choose the table through the
  model (`choose_table("contribution")`), `WaitFor("db-list-row-0")`, then
  open the list's **first** row through the model (ui-designer: a new
  helper next to `open_labelled`, `open_first(m, cx, table)`, which takes
  `list_state(table)`'s first page item's key and calls `open_object`; the
  list is in key order, so it is the row of book 1 and author 2, labelled
  `contribution #1, 2` today. Do not open it by its label: the label may
  change (an open question asks for labels built from the two linked
  objects' names) and the scenario must not depend on it),
  `WaitFor("db-sheet-settled")`, `Call(park_pointer)`, `WaitIdle`. It shows
  the Tables list with contribution current and tagged, the object list, and
  a read-only contribution sheet with both links and the reason line. Its
  assertions in `steps_play`: `db-follow-book_id` and `db-follow-author_id`
  drawn, the model's place is `contribution`'s object (book 1, author 2), and
  no draft.
  (ui-designer) What the critique of this image looks at: the reason line
  under the Read-only tag (it should wrap as a muted paragraph at `WIDE`
  without crowding the tag or the Delete slot, which is empty here); the
  eyebrow and title echoing each other ("contribution" over "contribution
  #1, 2"; known, it is the open question on labels, so record it, do not
  work around it; Amendment (M6): superseded, see A4: the title now reads
  "The Quiet Harbour · Okafor, Tomas"); Book and Author reading as followable links on a sheet
  where nothing else is interactive; and the Tables list with
  `contribution` current, its tag under its name, between Genres and
  member. Findings that need a view change are reported to the
  ui-designer, not fixed here. The module doc's count becomes "The 28 Database Manager
  scenarios: 25 for the user manual, and three for critique only
  (`dbmanager-reference-changed`, `dbmanager-add-link`,
  `dbmanager-junction`)".

### Amendment (M6, 2026-12-07): a listed junction's labels

M6 (backend, landed before this task, after M5) names a listed junction's
objects after the two objects they link, in column order, joined by
`" · "`. The model now lists contribution objects as `The Quiet Harbour ·
Okafor, Tomas`, `Salt and Iron · Castellan, Mira`, `Maps of Nowhere ·
Lindqvist, Ada` (still key order), and that is the sheet's title too
(eyebrow `contribution`). `contribution`'s `TableView.searchable` is now
true, so its object list draws the existing search field ("Search
contribution"), which matches either side's name. No view changed.

- **A4.** A1 covers M6's fallout the same way: a view or scenario test
  that fails only because `contribution` is now searchable or its labels
  changed is fixed by its expectation, never by a view, and named in the
  handback. A3 is unchanged (it opens the first row by key, not by label);
  its critique points change: the eyebrow/title echo is gone, so look
  instead at the title `The Quiet Harbour · Okafor, Tomas` (the middle dot
  as a separator in the title face, the wrap of a long title beside the
  Read-only tag) and at the object list (side labels in the row width,
  truncation of a long pair, the search field above them). Findings that
  need a view change are reported to the ui-designer, not fixed here.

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
`dbmanager-add-link`)". (Amendment: 28 and three, see A3.)

### Rules that bind it

- Ownership: `crates/fm-shoot/src/scenarios/` only (here, `dbmanager.rs`),
  and (Amendment A1) the Database Manager's view tests under
  `crates/filemanager/src/tools/dbmanager/view/tests.rs` and
  `view/tests/`, for M5's fallout only.
  You change no view, no harness code (`crates/fm-shoot/src/{lib,steps,cli,compare,tests}.rs`
  are the backend's), and no manual image or text (M4 refreshes them).
- Scenarios drive the model only through `with_model`, as today; a
  scenario never edits files outside the fixture's temp dir.
- No fixed `Step::Wait` in any Database Manager scenario.
- `cargo fmt` clean; `cargo clippy -p fm-shoot --all-targets -- -D warnings`.

## Files

Edit: `crates/fm-shoot/src/scenarios/dbmanager.rs` (steps, helpers, the
two new scenarios, its tests). Amendment: the third new scenario (A3), and,
for A1 only, `crates/filemanager/src/tools/dbmanager/view/tests/render_fixes.rs`
and any other Database Manager view test that M5's listing turned red.

Do not touch: anything else. If a tag you need is missing, that is a gap in
U2 or U4. Report it to the ui-designer; do not add it to a view.

## Skill

`/impeccable critique`, of the 27 (Amendment: 28) Database Manager screenshots, only if you
can run the harness on Windows (`cargo run -p fm-shoot --bin
filemanager-shoot -- --out shots --only <names>`). Load the context,
extend the established world, and do not run `shape`. If you cannot render
on Windows, say so. The branch's `windows-build` run renders all
scenarios twice, and the ui-designer critiques that run, including the
two new images.

## Acceptance criteria

- `all()` has 27 scenarios with unique names, all `dbmanager-*`.
  (Amendment: 28, with `dbmanager-junction`.)
- (Amendment A1) `cargo test -p filemanager` passes, including
  `table_rows_without_a_tag_stay_one_line` and the new check that
  `db-table-tag-contribution` is drawn under `Loaded`.
- (Amendment A2, A3) `dbmanager-tables` ends with `db-table-contribution`
  and `db-table-tag-contribution` drawn and `db-table-book_genre` not;
  `dbmanager-junction` ends with `db-follow-book_id` and
  `db-follow-author_id` drawn, no draft, and the pointer parked.
- No scenario in `all()` contains a `Step::Wait(_)` (asserted by a test).
- `dbmanager-create`, `-edit-config`, `-tables`, `-pickable`,
  `-reference-changed`, `-add-link` and (Amendment) `-junction` end with the pointer parked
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
  `twenty_seven_scenarios_with_unique_names` (27). Amendment: name it
  `twenty_eight_scenarios_with_unique_names` (28) instead.
- `no_fixed_waits` (walk every scenario's steps; no `Step::Wait`)
- `clicked_scenarios_park_the_pointer` (the six names above, and
  (Amendment) `dbmanager-junction`, end with
  `Call(_)`, `WaitIdle`. Compare the `Call`'s function pointer with
  `park_pointer` if that is possible on stable, else assert the shape and
  say so)
- the extended `steps_play` assertions, including the D3 offsets

In `crates/filemanager/src/tools/dbmanager/view/tests/render_fixes.rs`
(Amendment A1): `table_rows_without_a_tag_stay_one_line` over the editable
tables, and `junction_listed_with_a_tag` (new; `Loaded`:
`db-table-contribution` and `db-table-tag-contribution` drawn,
`db-table-book_genre` not; (ui-designer) and the tag sits under the name,
aligned with it, the name keeping the row's width).

Run: `cargo test -p filemanager`, `cargo test -p fm-shoot`, then `cargo test --workspace`.

## States covered

- Empty (with recent databases), no config, config problems, read-only
  config, loaded table list, object sheet (three widths), create form,
  picker searching and settled, validation errors, m2m and link-field
  editing, conflict, pickable (lookup) object, referenced-by, delete and
  blocked delete, config reloaded, Edit config (starter created, header
  updated), backup notice, leave prompt, close prompt, shortcuts.
- New: a changed reference (old → new), Add link to… open, and
  (Amendment) a read-only junction object with its two links ((Amendment
  (M6)) titled by the two objects it links, its list searchable).

## Out of scope

- The manual's images and text (M4): neither new scenario gets an image.
- Pipeline, Schedule and Tar Packager scenarios.
- The harness itself (a `WaitForText` step, timings, the determinism gate).
- Re-framing the jump-link scenarios that end at the scroll limit (D3).
