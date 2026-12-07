# U23 — Database Manager scenarios: show the state each image is for

Status: done (archived). Previous status: approved 2026-12-04 by the user (AskUserQuestion: "Approve all (Recommended)"). Written 2026-12-04 by the ui-designer,
from the `critique` of the `dbmanager-*` renders of the first green
`windows-build` run (PR #66, run 47434880369, head b8e3d1f; layout L6
step 3).
Project: dbmanager   Depends on: U14 (landed: the 25 scenarios and
`steps_play`). It may run beside dbmanager U22 and pipeline-dbcheck U5:
U22 edits the views and fm-ui widgets but not `config_problems.rs`; U5
edits only the Pipeline views. The images are re-rendered after both U22
and U23 land.

## Goal

End five scenarios with their subject on screen. Expand the config problems
in `dbmanager-diagnostics`. Scroll the sheet to its section in
`dbmanager-m2m`, `dbmanager-link-fields`, `dbmanager-link-remove` and
`dbmanager-referenced-by`. Also scroll `dbmanager-validation` so its three
field problems show.

## Context

### What the renders showed

Each scenario's state is right in the model (`steps_play` checks the dirty
counts and the open group), but the window does not show it:

| Image | What it shows today | What it must show |
| --- | --- | --- |
| `dbmanager-diagnostics` | the config problems panel collapsed ("Config: 1 error, 1 warning…") | the panel open: one error with line and column, one warning |
| `dbmanager-m2m` | the top of the book's sheet; only the save bar says "3 unsaved changes · Genres 3" | the Genres checklist with its staged adds and removal |
| `dbmanager-link-fields` | the top of the sheet; save bar "Contributors 2" | the contributor being added, with its link fields (role, position) |
| `dbmanager-link-remove` | the top of "Salt and Iron"; save bar "Contributors 1" | the unticked contributor: "Will be removed", its note, and Undo |
| `dbmanager-referenced-by` | Lindqvist, Ada's sheet with "book · via Author · 2" opened at the bottom edge, its rows below the save bar | the open group with its two books |
| `dbmanager-validation` (cheap, include it) | pages' problem; price's and audio_length's are below the fold | all three fields with their problems |

**Why diagnostics is collapsed.** Its script presses F8 right after
`SelectTool`. F8 is bound in the Database Manager's key context
(`view/keys.rs`, `ShowConfigProblems`), and at that point focus is in the
shell's sidebar, not in the tool. The view test
`config_problems_expand_with_f8` focuses the view root first. A scenario
cannot do that: `DbmanagerView`'s root focus handle is private, and the
view does not implement `Focusable`.

### What the code offers (checked; no gap)

- **Probe:** `fm_ui::probe::bounds(tag)` gives the bounds of any element
  tagged in the latest frame. The steps already use it (`steps.rs`,
  `center_of`). Tags that exist today:
  - `db-sheet-scroll`: the sheet's scrolling region;
  - `db-field-{column}`: a field row;
  - `db-save-jump-m2m-{relation}`: a save bar jump link (relation names
    as in the scenarios' `GENRES` = `m2m:book_genre` and `CONTRIB` =
    `m2m:contribution`, so for example
    `db-save-jump-m2m-m2m:book_genre`);
  - `db-m2m-{relation}`: a checklist being edited;
  - `db-linked-{relation}`: a group's toggle;
  - `db-refby-{relation}`: a referenced-by group's toggle;
  - `db-refby-{relation}-item-{i}`: its items;
  - `db-config-problems` and `db-config-problems-toggle`.
- **The save bar's jump link** (`view/save_bar.rs`, `jump_link`;
  `view/mod.rs`, `jump_to_section`): clicking it scrolls its section to the
  top of the sheet through the section's `ScrollAnchor`, and focuses the
  section's heading. It is the product's own way to reach a section with
  changes.
- **Input:** `Step::Call(fn(&mut Window, &mut App))` runs any code on the
  window. `Window::dispatch_event` is public, and the steps already send
  mouse events through it (`steps.rs`, `dispatch`). So a scenario-local
  helper can send a `ScrollWheelEvent` (pixel delta) at a point inside
  `db-sheet-scroll`, and a `MouseMoveEvent` to park the pointer. No harness
  (`fm-shoot/src/lib.rs`, `steps.rs`) or model change is needed. A shared
  `Step::Scroll` would be neater, but it is backend-owned and not needed
  here. Do not add it.
- **Model:** nothing new. The referenced-by scenario already finds its
  relation through `m.table_view("author")…referenced_by`.

One small gap, in a view file you own: the config problem rows carry only a
debug selector (`db-config-problem-{i}`, `view/config_problems.rs`), not
a probe tag. To check them in `steps_play`, add
`.tag(format!("db-config-problem-{i}"))` after that debug selector.
`fm_ui::probe::Tag` is already imported there. Change nothing else in the
file.

### The fixes

1. **dbmanager-diagnostics:** replace `Step::Keys("f8")` with
   `Step::Click("db-config-problems-toggle")`, then `Step::WaitIdle`, then
   a `Step::Call` that parks the pointer, then `Step::WaitIdle`.
2. **dbmanager-m2m, dbmanager-link-fields, dbmanager-link-remove:** append
   `Step::Click("db-save-jump-m2m-<relation>")` (Genres for m2m,
   Contributors for the other two), `Step::WaitIdle`, park the pointer,
   `Step::WaitIdle`. The section's heading takes focus and shows its ring;
   that is right, because the jump link puts focus there.
3. **dbmanager-referenced-by:** append a `Step::Call` that scrolls the sheet
   so the open group's toggle (`db-refby-{relation}`, the relation found as
   the scenario already finds it) is 16 px (`SPACE_4`) below the top of
   `db-sheet-scroll`. Then park the pointer and add `Step::WaitIdle`.
4. **dbmanager-validation:** the same scroll, to `db-field-pages`. If
   pages, price and audio_length (with their problem lines) then do not all
   fit above the save bar at 1366×800, scroll so that as many as fit
   show, starting with pages, and report which one did not.

The helpers go at the top of `scenarios/dbmanager.rs`, with doc comments:
- `scroll_sheet_to(window, cx, tag)`. It reads `probe::bounds` of
  `db-sheet-scroll` and of `tag`. It sends one `ScrollWheelEvent` at the
  centre of `db-sheet-scroll`:
  - delta `ScrollDelta::Pixels(point(0, -(tag.top - sheet.top - 16)))`;
  - no modifiers;
  - `TouchPhase::Moved`.

  It does nothing if `tag` is already within 16 px of the top. It returns
  an error (or panics with the tag's name) if either tag is missing.
- `park_pointer(window, cx)`. It sends a `MouseMoveEvent` to a point with no
  hover effect: the sidebar's empty area below its four tool items, for
  example x = 96 and 40 px above the window's bottom. This clears the hover
  a click or wheel event left behind. Without it, the scrolled-to row or
  the clicked control renders in its hover fill.

`Step::Call` takes a `fn` pointer, so write one small named `fn` per
scenario that calls the helpers. Do not use closures that capture.

### Determinism

The two CI runs must match within 16 pixels per image. The scroll is a
fixed pixel delta computed from the same layout on both runs, and the
pointer is parked at a fixed point. Wait with `Step::WaitIdle` after each
event, never with a timed `Step::Wait`.

### Rules that bind it

- `steps_play` (headless) and the real harness run the same steps. Use
  only `Step` variants and `Step::Call`. No `#[cfg]` difference between the
  two.
- The window sizes stay as registered (`WIDE` 1366×800 for these six).
- `cargo fmt` clean; clippy `pedantic` with `-D warnings` (`cargo clippy
  -p fm-shoot --all-targets -- -D warnings` covers the scenarios).

## Files

Edit:
- `crates/fm-shoot/src/scenarios/dbmanager.rs`: the six scenarios, the two
  helpers, and the `steps_play` checks below.
- `crates/filemanager/src/tools/dbmanager/view/config_problems.rs`: the one
  `.tag(…)` line.

Do not touch: `crates/fm-shoot/src/{lib.rs,steps.rs,cli.rs,compare.rs,tests.rs}`
(backend-owned), any other view file (dbmanager U22 is editing them), any
model, text or fixture file, `docs/manual/`.

## Skill

`/impeccable critique` of the six images, only if you can run the harness
on Windows (`cargo run -p fm-shoot --bin filemanager-shoot -- --out shots
--only dbmanager-diagnostics,dbmanager-m2m,dbmanager-link-fields,dbmanager-link-remove,dbmanager-referenced-by,dbmanager-validation`;
run it twice and compare). Load the context first (`impeccable context`);
extend the established world; no `shape`. Otherwise say so in the
hand-off: the next `windows-build` run supplies the renders.

## Acceptance criteria

In `steps_play` (`crates/fm-shoot/src/scenarios/dbmanager.rs`, its
`tests` module), after each scenario settles:

1. `dbmanager-diagnostics`: `db-config-problem-0` and `db-config-problem-1`
   are drawn.
2. `dbmanager-m2m`: `db-m2m-m2m:book_genre` (or, if the group is not in
   edit mode, `db-linked-m2m:book_genre`; assert the one that the scenario
   draws, and say which in a comment) has its top inside `db-sheet-scroll`'s
   bounds, at most 32 px below its top.
3. `dbmanager-link-fields` and `dbmanager-link-remove`: the same for
   `m2m:contribution`. For link-remove, the staged removal's Undo
   (`db-m2m-m2m:contribution-undo-0`, the id built in `checklist.rs`
   `format!("db-m2m-{}-undo-{n}", …)`; check `n`'s base) lies wholly inside
   `db-sheet-scroll`.
4. `dbmanager-referenced-by`: `db-refby-{relation}-item-0` and `-item-1`
   lie wholly inside `db-sheet-scroll`.
5. `dbmanager-validation`: `db-field-pages`, `db-field-price` and
   `db-field-audio_length` lie wholly inside `db-sheet-scroll` (or, per
   fix 4, those that fit, with a comment naming the one that does not).
6. Every existing `steps_play` check still holds: the dirty counts,
   link-remove's removal note, validation's three issues, and the open
   referenced-by group.
7. Keyboard and labels: nothing changes. The scenarios use the product's
   own controls (the problems toggle, the jump links).
8. `cargo fmt --all --check`, both clippy runs and `cargo test --workspace`
   (`steps_play` included) pass.

## Tests proving completion

`cargo test -p fm-shoot` (`steps_play`, `twenty_five_scenarios_with_unique_names`),
then `cargo test --workspace`. On Windows, if available, two harness runs
of the six scenarios that match each other.

## States covered

- Error: the config problems (diagnostics), the field problems
  (validation).
- Success with staged changes: m2m, link fields, link remove.
- Success, read: the referenced-by group.
- Loading and empty: not touched.

## Out of scope

- The layout defects in these images (reference alignment, mid-word table
  names): dbmanager U22.
- The scenarios' content against layout L6's table, for example which book
  `dbmanager-object` shows, or the picker's search text. Those are U14's,
  and were not raised in this critique.
- Adding a `Step::Scroll` to the harness.
