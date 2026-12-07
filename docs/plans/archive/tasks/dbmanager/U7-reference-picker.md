# U7 — Database Manager: editing references with the object picker

Status: done (archived). Previous status: implemented and reviewed on the branch (9df8a46, review fixes 6e66868; the reviewer approved it 2026-12-03), not yet merged to main. Previous status: approved (2026-11-21) (rewritten 2026-11-21 for GPUI; the React version is in git history)
Project: dbmanager (GPUI: gpui-migration)   Depends on: layout L3 (landed: the app is `crates/filemanager`, the shared UI (theme, widgets, probe, `fm_ui::text`) is `crates/fm-ui`, the harness is `crates/fm-shoot`), U6 (landed), gpui-migration M12b (landed, with the picker API of planner request R4), gpui-migration M12f (landed: the copy in `tools/dbmanager/text.rs`), dbmanager M16 (`text::change_reference_tooltip`, the Change… tooltip)

## Goal

Make editable foreign-key fields changeable: **Change…** opens a non-modal
object picker (search, paged results, Show more, Clear for nullable
fields); picking stages a reference change in the model's draft, shown as
the new label with the Edited tag.

## Context

FileManager (Windows 11, GPUI + gpui-component). In the Database Manager a
reference is shown as the referenced object's label, a link you can follow
(U4). Editing it never shows ids: the user searches the target table's
objects by label. Pickable (lookup) tables are offered here even though
they are not listed. The staged change is part of the draft (the model's),
saved with the other fields.

Rules: the picker's state and queries are the model's (it must not disturb
the table's own list state); views render and call; copy from `text.rs`;
pickers are non-modal popovers; keyboard reachable and labelled.

### Model (M12b + R4)

```rust
impl DbmanagerModel {
    pub fn open_picker(&mut self, field: &str, cx);
    pub fn picker(&self) -> Option<&PickerState>;   // field, table (the target), search, items (ObjectSummary: key, label), total, loading, error
    pub fn picker_search(&mut self, text: &str, cx);  pub fn picker_more(&mut self, cx);
    pub fn pick(&mut self, key: ObjectKey, cx);     // stages the reference, closes the picker
    pub fn clear_reference(&mut self, field: &str, cx);
    pub fn close_picker(&mut self, cx);
    pub fn draft(&self) -> Option<&Draft>;          // the staged reference's label, changed()
}
```

These landed as written (`crates/filemanager/src/tools/dbmanager/model.rs`).
Copy (`text.rs`): "Change…", "Choose…" (a required
reference on a create form), "Clear", "Search <table>", "Loading…", "No
objects match", "<Table> has no objects.", the error + "Try again", "Show
more", "Not set", "Edited".

Focus hints: `FocusHint::PickerTrigger(field)` (from `take_focus_hint()`,
R5, landed) → the Change… button after the picker closes or picks.

**Change… tooltip (dbmanager M16, 2026-12-03).** The tooltip is
`text::change_reference_tooltip(object_name, table_display_name)`: "Choose
another author" when the target table has an `object_name`, else "Choose
another object in Authors". Call it as
`text::change_reference_tooltip(tv.object_name.as_deref(), &tv.display_name)`
with `tv = model.table_view(<the field's foreign_key.table>)`; with no
`TableView` for the target, pass `None` and the field's
`foreign_key.table_display_name` (else the table name). **Precondition:** if
`text.rs` has no `change_reference_tooltip` when you start, stop and
report; never write the string in the view.

### Widgets and tokens

`button` (secondary "Change…", quiet "Clear"), the gpui-component
`Popover` anchored under Change… (as `fm_ui::widgets::ShortcutsHelp` does),
`text_input` with the `search` icon, `tag("Edited")`, `skeleton_bar`.
Tokens: `surface`, `surface_sunken`, `border`, `text`, `text_muted`,
`accent`.

### Look

- In an editable FK field row: the current label as the reference link
  (U4) or "Not set", then **Change…** (tooltip `text::change_reference_tooltip(..)`, "Choose
  another author") and, when nullable and set, quiet **Clear** (tooltip "Clear
  <field>"); the **Edited** tag when the draft changed it.
- **Picker popover**: `surface`, 1 px `border`, radius 6, padding 8, width
  384 px, max height 60% of the window; the search input at the top
  (focused on open; typing → `picker_search`); a list of result rows
  (32 px, label with end ellipsis and tooltip; hover/focused
  `surface_sunken`; the current reference marked with the `check` icon);
  "Show more" at the end while more remain; states Loading / no match /
  empty / error + Try again. Shadow is gpui-kit's (accepted).

### Keys

In the picker: Down/Up move between the search input and rows; Enter picks
the focused row (`pick`); Escape closes (`close_picker`) and focus returns
to Change…; Tab cycles inside the popover.

Debug selectors: `db-change-<field>`, `db-picker`, `db-picker-search`,
`db-picker-row-<n>`, `db-picker-more`.

**Hosting rules (after the U3 and U4 reviews, 2026-11-23).**

- **Sizing.** The chrome hosts the tool view in a `flex_1` / `min_h_0`
  column and cannot style it. So this task's root view is `size_full`, adds
  its own padding (16 px vertical, 24 px horizontal: `SPACE_4` / `SPACE_5`
  from `fm_ui::theme::tokens`), and handles its own scrolling (an
  `overflow_y_scroll` region inside the root, not the root's parent).
- **Confirmations.** If this view shows a confirmation, call `sync_confirm`
  only from a model observer (`cx.observe(&model, …)`), never inside
  `render`. Opening or closing a dialog during render re-enters the window.

**Scenario tags (planner rule, 2026-11-22, after M4).** The screenshot
harness resolves `Step::Click` and `Scenario::clip` only by `.tag("<name>")`
names (`fm_ui::probe`, `crates/fm-ui/src/probe.rs`); GPUI's debug selectors cannot be
read outside `VisualTestContext`, so they do not work in the harness. Every
element a scenario clicks or clips therefore carries `.tag("<name>")` as the
**outermost (last) call of its builder chain**, using the names this plan
lists (where this plan says "debug selector", read "tag"). If a
`VisualTestContext` view test also clicks the element, add
`.debug_selector(..)` with the same name as well.

**Running beside another UI task (planner, 2026-12-03, at the
orchestrator's request; no change of scope or design).** U11 depends only
on U6, so it may run at the same time as one of U7, U9 or U10 (never U8:
both edit `object_list.rs`, `sheet_header.rs`, `shortcuts.rs` and
`keys.rs`), in **one shared working tree**. For that, the two runs' files
must be disjoint apart from a few named one-line registrations. This task
therefore:

- puts its tests not in `view/tests.rs` but in its own child module of it,
  `view/tests/picker.rs`, declared by appending one line, `mod picker;`, at the end of
  `view/tests.rs`. A child module sees its parent's private helpers: start
  the file with `use super::*;` and use `open`, `idle`, `click`, `press`,
  `has`, `body` and the rest as they are. Do not change anything else in
  `view/tests.rs`; a helper you need that it lacks goes in your own test
  file;
- edits `view/mod.rs` only as follows: add `mod picker;`, and, only if the picker uses key bindings, one line `picker::ensure_bindings(cx);` right after `keys::ensure_bindings(cx);` in `DbmanagerView::new`. Add no field to `DbmanagerView`: the picker's view state (its search `InputState`, row focus handles) lives in a struct `picker.rs` defines, held by `values::FieldInputs` (already the view's `inputs` field, and `values.rs` is this task's). Also allowed: edits inside `DbmanagerView::focus_field` for the error-summary item below (U11 does not touch that function). Nothing else in `mod.rs` is
  reordered, reformatted or rewritten;
- defines the picker's keys (Down/Up, Enter, Escape) in `picker.rs` (its own `actions!` and bindings, registered by `picker::ensure_bindings`, or key handlers on the popover), not in `view/keys.rs`, which U11 edits;
- edits every shared file (`mod.rs`, `tests.rs`) with small anchored
  string edits, never by rewriting the whole file, and formats only its own
  files (`rustfmt --edition 2021 <file>…`), not with `cargo fmt --all`;
  `cargo fmt --all --check` stays the acceptance check;
- treats a build or test failure in a file it does not own as the other
  run's work in progress: wait and re-run, never fix it;
- commits only its own paths (`git commit -m "…" -- <path>…`). If
  `mod.rs` or `tests.rs` also holds the other run's registration lines when
  you commit, say so in your report: the orchestrator decides whether the
  two runs land as one commit.

**Error-summary item of a reference field (planner, 2026-12-03, from the
U6 implementer's notes).** U6's error summary
(`view/error_summary.rs`) has one button per issue that calls
`DbmanagerView::focus_field(column, ..)` (`view/mod.rs`). For a reference
(foreign-key) field it focuses nothing today, because the field has no
editor input. This task makes it focus that field's **Change…** button (the
picker trigger, the same element `FocusHint::PickerTrigger(field)` focuses):
register the trigger's focus handle where `focus_field` can find it (in
`values::FieldInputs`), and handle the reference case in `focus_field`.
Test (in `view/tests/picker.rs`): `summary_item_focuses_change_on_reference`
— a refused save with an issue on a reference field (for example a
required reference cleared), then clicking its summary item leaves focus
on that field's Change… button.

## Files

Paths are under `crates/filemanager/src/`.

Create: `tools/dbmanager/view/picker.rs`, `tools/dbmanager/view/tests/picker.rs` (this task's tests).
Edit: `tools/dbmanager/view/{reference.rs,field_row.rs,values.rs}` (`values.rs`: the per-field editor data U5 built); `view/mod.rs` and `view/tests.rs` only for the registration lines of "Running beside another UI task" above.
Do not edit (U11 may be editing them at the same time): `view/{keys.rs,shortcuts.rs,object_list.rs,sheet_header.rs,banners.rs}`.
Do not touch: model, draft, text, fixtures, other tools, the domain crates (`crates/fm-core`,
`crates/fm-dbmanager`, …), fm-ui's non-visual modules (`platform/`,
`jobs.rs`, `probe.rs`, `path.rs`, `text.rs`), `crates/fm-shoot`,
`docs/plans/`.

## Skill

None here; U14 critiques the screenshots (`dbmanager-picker`).

## Acceptance criteria

- Change… opens the picker; typing searches; Enter or a click picks; Clear
  clears; Escape closes and returns focus; the staged label shows with
  Edited.
- Pickable target tables work like any other.
- Labels/tooltips everywhere; no colour literal outside `fm_ui::theme`.
- `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
  (pedantic) and `cargo clippy -p fm-shoot --all-targets -- -D warnings`
  (the harness and the app with `test-support`; it builds every view);
  `cargo test --workspace` (it runs the harness's tests too).

## Tests proving completion

`tools/dbmanager/view/tests/picker.rs` (a child module of `view/tests.rs`): `change_opens_picker_with_focus_in_search`,
`typing_searches_through_model`, `enter_picks_and_tags_edited`,
`escape_closes_and_refocuses_change`, `clear_sets_not_set`,
`summary_item_focuses_change_on_reference`,
`show_more_appends`, `picker_states_render` (loading, no match, error).

## States covered

Picker: loading, results, no match, empty, error, more. Field: link, not
set, staged change, required on create ("Choose…").

## Out of scope

Create forms (U8), link fields (U10).
