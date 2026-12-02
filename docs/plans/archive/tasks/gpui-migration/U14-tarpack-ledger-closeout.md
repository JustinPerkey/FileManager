# U14 — Tar Packager ledger close-out: the drop result, the table through a drop, row buttons while building

Status: done (archived). Previous status: approved (2026-12-02; written by the `ui-designer`, reviewed)
Project: gpui-migration   Depends on: U10, U11, U12 (landed), M7a, M7b
(landed). Blocks M8 (the cutover refuses to start while any ledger row is
`open`).

## Goal

Port the last three open Tar Packager rows of `docs/gpui-test-ledger.md`
(`TarpackView.assign.test.tsx`: "view-level axe with the result visible and
Full paths expanded", "the file list stays outside the controls fieldset and
survives a drop", "during a build the row buttons are disabled") to named
GPUI view tests, and mark them `done`.

## Context

**Why these rows, and what they mean in GPUI.** The cutover milestone (M8)
cannot start while any row of `docs/gpui-test-ledger.md` is `open`. Every
other open row has been settled by decision in the ledger already. These
three need a test, because the behaviour behind them is real and nothing
yet asserts it in the GPUI app:

| Ledger row (Case) | What the React test checked | What it means here |
|---|---|---|
| view-level axe with the result visible and Full paths expanded | no axe violations with the drop result shown and its Full paths list open | axe is a DOM tool and is not ported (the accessibility rule below). What it guarded is kept: the drop result is a labelled region; its two controls (Full paths, Dismiss) are named and reachable by Tab; the expanded list of paths adds no Tab stops |
| the file list stays outside the controls fieldset and survives a drop | the table was outside the `<fieldset disabled>` that locked the controls, and was not remounted by a drop (focus and selection kept) | GPUI has no fieldset. What it guarded: a drop does not take the table away from the user. After a drop resolves, the table is still drawn, keeps focus and its selected row, and its keys still work |
| during a build the row buttons are disabled | Browse and Clear were disabled while a build ran | Clicking a row's Browse or Clear while a build runs does nothing; both are still drawn (disabled, not hidden); after the build they work again. The keys half is already covered by `keys_inert_while_building` |

**The accessibility rule (D15, binding).** Every interactive element is
keyboard reachable and labelled (a visible label, or a tooltip for an
icon-only control). Screen-reader support, axe-style audits, high contrast
and text scaling are not requirements. Visually hidden live-region
announcements are not rendered. A ledger row about axe is either dropped,
or ported as a check of labels and keyboard reachability; this task does
the latter for the drop result.

**The code this task tests (landed; read it, do not change behaviour).**

- `apps/filemanager/src/tools/tarpack/view/drop_result.rs`:
  `drop_result(model, report, paths_open, on_paths_toggle, window, cx)`.
  The box is `.id("tarpack-drop-result-box").role(Role::Region)
  .aria_label(text::DROP_RESULT_LABEL)`, with
  `.debug_selector("tarpack-drop-result")` and `.tag("tarpack-drop-result")`
  on the same element. Inside: the lines; a
  `Disclosure::new("tarpack-drop-paths", text::FULL_PATHS)` when a line has
  full paths; and Dismiss, built inline as
  `button("tarpack-drop-dismiss", text::DISMISS_DROP_RESULT).quiet()
  .icon_only(IconName::X, "Dismiss")…on_click(dismiss_drop_result)`.
- `apps/filemanager/src/tools/tarpack/view/entry_cells.rs`:
  `actions_cell(entry, row, a)`: Browse (`tarpack-browse-{row}`) and, when a
  file is assigned, Clear (`tarpack-clear-{row}`); both `.tab_stop(false)`
  and `.disabled(a.building)`; names from `browse_name` / `clear_name`.
- `apps/filemanager/src/widgets/button.rs`: `FmButton`;
  `pub fn name(&self) -> &SharedString` is the accessible name (the
  explicit `accessible_name`, else the label). A disabled `FmButton`
  ignores clicks (`widgets::tests::disabled_button_ignores_activation`).
- `apps/filemanager/src/app/probe.rs`:
  `crate::app::probe::a11y_label(tag) -> Option<String>` returns the
  accessible label the tagged element wrote in the latest frame. It reads
  the label of the element the tag sits on: it works for the drop result's
  region (a `div`), not for an `FmButton` (a component), which is why
  Dismiss's name is checked through `FmButton::name()` below.
- Model (`apps/filemanager/src/tools/tarpack/model.rs`, backend-owned, do
  not edit): `dropped(paths, cx)`, `drop_state()`,
  `dismiss_drop_result`, `build`, `building()`. A new drop that replaces a
  result hints `FocusHint::AfterResult`, which the view acts on only when
  focus was inside the result (focus elsewhere is left alone).
- Fixtures (`apps/filemanager/src/tools/tarpack/fixtures.rs`):
  `TarpackFixture::Loaded` (a manifest, nothing assigned),
  `TarpackFixture::Building` (`Ready`: every row assigned, output set; the
  build is held at a gate until `backend.release_build()`);
  `backend.script_drop(DropOutcome)`; `backend.calls()` (`Call::Clear`,
  `Call::Assign`, …); `platform.calls()` (`PlatformCall::Pick(_)` for
  Browse).
- Helpers already in `apps/filemanager/src/tools/tarpack/view/tests.rs`:
  `open_fixture`, `idle`, `settle`, `press`, `tab`, `has`, `bounds`,
  `click`, `act`, `tab_into_result`, `drop_outcome`, `drop_lines_of`,
  `focus_table`, `selected_row`, `table_has_focus`, `start_build`,
  `wait_for_calls`, `is_focused`. Patterns to copy:
  `drop_result_full_paths_disclosure` (a drop with more unmatched files
  than `text::MAX_NAMES`, then opening Full paths), `drop_result_lines_and_dismiss`
  (Tab into the result, Tab to Dismiss, Enter), `keys_inert_while_building`
  (start a build, count only `Call::Clear | Call::Assign`, release, wait
  until `!building()`).

**Tokens.** None. No visual change.

## Files

- `apps/filemanager/src/tools/tarpack/view/drop_result.rs`: move the
  inline Dismiss into `pub(super) fn dismiss_button(model:
  &Entity<TarpackModel>) -> FmButton` (the same builder chain, ending
  before `.tag(..)`; `drop_result` calls it and adds `.tag("tarpack-drop-dismiss")`),
  so a test can read its name. No change to what is drawn.
- `apps/filemanager/src/tools/tarpack/view/tests.rs`: the three tests below.
- `docs/gpui-test-ledger.md`: the three rows (see Acceptance criteria).

Nothing else. Do not touch `model.rs`, `text.rs`, `fixtures.rs` or any
backend file; if a test needs something the model or fixtures do not offer,
stop and report the gap.

## Skill

No `/impeccable shape` (no new surface) and no critique (no screenshot
changes). Before declaring done, run `/impeccable audit` scoped to
**keyboard and labels only** on the drop result and the entry table's
action cells, reading the code (`drop_result.rs`, `entry_cells.rs`): load
the project context, extend the established world, report any control
that is unlabelled or unreachable. Fix nothing visual in this task; list
findings in your hand-off.

## Acceptance criteria

1. `drop_result.rs` has `dismiss_button`, and the drawn drop result is
   unchanged (`drop_result_lines_and_dismiss`,
   `drop_result_full_paths_disclosure` and the U12 scenario
   `tarpack-dropped` still pass).
2. **Drop result, Full paths open (row 404).** With a drop result holding
   more unmatched files than `text::MAX_NAMES` and Full paths expanded:
   - `probe::a11y_label("tarpack-drop-result")` is
     `Some(text::DROP_RESULT_LABEL)`;
   - `dismiss_button(..).name()` is `text::DISMISS_DROP_RESULT` (non-empty,
     and not the bare icon tooltip);
   - from outside the result, Tab reaches the Full paths toggle first; one
     more Tab reaches Dismiss; one more leaves the result
     (`result_focus.contains_focused` false). The expanded list adds no Tab
     stop;
   - Space on the toggle collapses the list; Enter on Dismiss removes the
     result (`!has("tarpack-drop-result")`).
3. **The table through a drop (row 405).** In `Loaded`, with the table
   focused and row 2 selected (by Down presses; the first Down selects
   row 0), a drop that matches one file resolves (`idle`, `settle`), and
   then: `has("tarpack-table")`; `table_has_focus` is true;
   `selected_row` is `Some(2)`; Down moves to `Some(3)`; Enter on the
   table opens one `PlatformCall::Pick(_)` (the table is not locked by the
   drop).
4. **Row buttons while building (row 406).** In `Building`, after
   `start_build`: `has("tarpack-browse-0")` and `has("tarpack-clear-0")`
   (drawn, not hidden); clicking each adds no `platform.calls()` entry
   and no `Call::Clear` or `Call::Assign`. After `release_build` and the
   build ends (`!building()`), clicking `tarpack-browse-0` makes one
   `PlatformCall::Pick(_)`.
5. Ledger rows in `docs/gpui-test-ledger.md`, `TarpackView.assign.test.tsx`
   table, set to Owner `U14`, Status `done`, New test:
   - "view-level axe with the result visible and Full paths expanded" →
     `` `tools::tarpack::view::tests::drop_result_open_paths_is_labelled_and_reachable` (axe dropped: DOM, D15; the region label, Dismiss's name and the two Tab stops are asserted) ``
   - "the file list stays outside the controls fieldset and survives a drop" →
     `` `tools::tarpack::view::tests::table_keeps_focus_and_selection_through_a_drop` (no fieldset in GPUI; the table stays drawn, focused, selected and usable after a drop) ``
   - "during a build the row buttons are disabled" →
     `` `tools::tarpack::view::tests::row_buttons_inert_while_building` (keys: `keys_inert_while_building`) ``
6. After this task, `grep -c "| open |" docs/gpui-test-ledger.md` is 0.
7. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D
   warnings` and `cargo clippy -p filemanager-gpui --features shoot
   --all-targets -- -D warnings` are clean.

## Tests proving completion

In `apps/filemanager/src/tools/tarpack/view/tests.rs` (`#[gpui::test]`):

- `drop_result_open_paths_is_labelled_and_reachable`
- `table_keeps_focus_and_selection_through_a_drop`
- `row_buttons_inert_while_building`

Run:

```sh
cargo test -p filemanager-gpui tools::tarpack::view::tests
cargo test -p filemanager-gpui --features shoot shoot::scenarios::tarpack
cargo test --workspace
```

(Linux builds the GPUI app headless and runs these tests; no Windows needed.)

If `probe::a11y_label` returns `None` for a tag that is drawn, the test's
window has started a newer probe frame elsewhere on the thread: call
`settle(vcx)` right before reading, as the other tag reads do; do not
change `probe.rs`.

## States covered

- Success: a drop result with full paths, open and closed; a drop that
  matched one file.
- Busy: a build running (held at the fixture's gate), then finished.
- Loading, empty and error states are not touched (their rows are settled).

## Out of scope

- Any announcer or live region (A15, V2, D15: not rendered).
- Visual changes, copy changes, new tags beyond `dismiss_button`'s move.
- The other ledger rows (all settled).
- `apps/filemanager/src/shoot/compare.rs` and `docs/manual/` (another
  task is working there).
