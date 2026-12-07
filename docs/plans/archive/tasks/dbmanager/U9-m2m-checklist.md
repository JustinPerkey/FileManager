# U9 — Database Manager: many-to-many checklists

Status: done (archived). Previous status: approved (2026-11-21) (rewritten 2026-11-21 for GPUI; the React version is in git history)
Project: dbmanager (GPUI: gpui-migration)   Depends on: layout L3 (landed: the app is `crates/filemanager`, the shared UI (theme, widgets, probe, `fm_ui::text`) is `crates/fm-ui`, the harness is `crates/fm-shoot`), U8 (landed), gpui-migration M12a and M12c (landed), gpui-migration M12f (landed: the copy in `tools/dbmanager/text.rs`), dbmanager M16 (`M2mState.error`)

**Changed 2026-12-03 (ui-designer, after the planner's check against
commit 158f0ea):** a failed options read is the checklist's own inline
error with **Try again**, as the object list, Referenced by and the picker
already do; it no longer goes to the global error banner. This needs a
model change from the backend implementer first (dbmanager M16):
`M2mState` gains `pub error: Option<ViewError>` (see Model). Try again needs no new method.

**Added 2026-12-03 (planner, from the U6 review; no change of scope or
design).**

1. **The save bar hides on a sheet with nothing editable.** U6's
   `view/save_bar.rs` (`SaveBarData::read`) hides the bar only when there
   is no draft. A table that is editable but whose fields are all
   read-only in the config gets a draft, so it shows a permanent "No
   unsaved changes" bar with nothing to change. With checklists in place,
   make the rule: on an existing object (`Place::Object`), the bar is
   `None` when no field has an editor (every field read-only, as the view
   already decides per field in `view/editors.rs` / `field_row.rs`) **and**
   no many-to-many relation of the table is editable (`M2mView.mode`). The
   create form (`Place::New`) always keeps its bar: Create is the only way
   to save it, even when every field is "Set automatically". `Data.save`
   in `view/workspace.rs` carries the result; nothing else about the bar
   changes. Test (in `view/tests/checklist.rs`):
   `save_bar_hidden_when_nothing_is_editable`. Do not change the fixtures:
   before opening, the test writes its own config to `FixtureEnv.config`
   (a `pub` path inside the fixture's temp dir; build the text from the
   example config the way `FixtureEnv::edit_config_book_pages_read_only`
   does), making every field of one table read-only and its relations
   read-only; the bar is absent. A second case makes one of that table's
   relations editable again; the bar is back. If the example config
   cannot express that, stop and report.
2. **Shared tree today.** U11 has landed; a follow-up run may be editing
   `view/picker.rs` or `view/delete.rs`. Treat both as not yours, as the
   list below says.
3. **Sheet layout.** `sheet.rs` calls `sheet_header(body, heading,
   delete)` with three arguments since U11; the checklists go after the
   fields and before Referenced by, and leave the header call alone.

- **`CLAUDE.md` is behind the code here, on purpose.** Its Status still
  says the Database Manager's views are read-only with "the editing
  controls are to come", and its `view/` list lacks `editors.rs`,
  `save_bar.rs`, `error_summary.rs`, `conflict.rs`, `leave.rs`, `picker.rs`,
  `delete.rs` and `view/tests/`. That drift is accepted until
  gpui-migration M13, which refreshes it once the views are done. Where
  `CLAUDE.md` and the code disagree about these views, the code is right;
  do not edit `CLAUDE.md` in this task.

## Goal

Render each many-to-many relation of the open object (or create form) as a
checklist of every object on the other side: heading and counts, search,
Linked only, paging, staged adds and removes in place, the "Not saved yet"
group for staged rows off the page, Open on linked rows, and the link
conflict notice.

## Context

FileManager (Windows 11, GPUI + gpui-component). In the Database Manager a
many-to-many relation is a checklist, not a join table. Ticking stages an
**add**, unticking a linked row stages a **remove**; nothing is written
until Save (gpui-migration M12c: staging lives in the model, keyed by
relation and the other object's key). **Staged rows are never off screen.**

Rules: views render and call; copy from `text.rs`; keyboard reachable and
labelled; status words always beside any icon.

### Model (M12a reads, M12c staging)

```rust
impl DbmanagerModel {
    pub fn m2m(&self, relation: &str) -> Option<&M2mState>;   // search, linked_only, offset, page (M2mPage: items, total, linked_total), loading, error
    pub fn set_m2m_query(&mut self, relation: &str, search: &str, linked_only: bool, offset: u64, cx);
    pub fn toggle_link(&mut self, relation: &str, other: &ObjectKey, cx);
    pub fn undo_link(&mut self, relation: &str, other: &ObjectKey, cx);
    pub fn staged_rows(&self, relation: &str) -> Vec<StagedRow>;  // other, label, stage (LinkStage::{Add, Update, Remove}), on_page / off_page(), removal_note
    pub fn link_counts(&self, relation: &str) -> LinkCounts;       // linked, to_add, to_remove
    pub fn link_conflict(&self, relation: &str) -> Option<&LinkConflict>;
    pub fn reapply_link(&mut self, relation: &str, cx);  pub fn discard_link(&mut self, relation: &str, cx);
    pub fn open_object(&mut self, table: &str, key: ObjectKey, cx);
}
```

`M2mPage.items` are `M2mOption`s (key, label, linked, link values).

`M2mView` (in the table view): `relation`, `heading`, `other_table`,
`mode` (`RelationMode`: editable / read-only), `link_fields` (U10). It has
no searchable flag: the other table's `TableView.searchable` (through the
model's `table_view(other_table)`) says whether its options can be searched.

**Per-relation error (design decision, 2026-12-03).** `M2mState` has
`pub error: Option<ViewError>`, like `ListState`, `RefList` and
`PickerState`: set when the relation's last options read failed (instead
of the model's global `error()` banner), cleared when the next read of that
relation starts; `page` keeps the last page read, if any. **Precondition:**
before dbmanager M16 the field did not exist and the failure went to
`error()`; M16 adds it. If `M2mState` has no `error`
when you start, stop and report; never read the global banner for this
state. **Try again** calls `set_m2m_query(relation, &state.search,
state.linked_only, state.offset, cx)` with the state's current values,
which reads the same page again. The message is `ViewError::copy()`
(the same sentence the banner would show); the button label is
`text::TRY_AGAIN`. Copy
(`text.rs`): "3 linked · 2 to add · 1 to remove", "Linked only", "Search
<table>", the pager "26–50 of 312", "Will be added", "Will be removed",
"Not saved yet", "Undo", "Open" (tooltip "Open <label> in <table>"),
"Linked", "Read-only", "<Table> has no objects.", "Nothing is linked
yet.", "No <table> match", the error + "Try again", the link conflict
notice ("<label>'s link was changed by another program. Nothing was saved.
Your change to it was set aside.") with "Re-apply my change" and "Discard
it".

### Widgets and tokens

`checkbox`, `tag`, `button` (quiet, `.icon_only(ChevronLeft|ChevronRight)`,
`.icon(Undo)`), `text_input` (search), `Banner` (Warn, actions) for the
conflict notice, `icon(Check)`, `skeleton_bar`, `text::*`. Tokens:
`surface`, `surface_sunken`, `border`, `text`, `text_muted`, `warn`.

### Look (after the fields, one section per relation, 16 px apart)

- **Header**: h3 (16 px 600) = heading; the counts line (13 px muted,
  tabular) from `link_counts`; **Read-only** tag (lock) for read-only
  relations.
- **Toolbar** (8 px gaps): search (only when searchable), **Linked only**
  checkbox (its default comes from the model), the pager (range text +
  icon-only Previous/Next, tooltips "Previous page"/"Next page").
- **Not saved yet** group (when any staged row is `off_page`): a muted
  subheading, then those rows, each with its tag and **Undo**.
- **Rows** (32 px min; 1 px rule under each): editable relation → a
  checkbox labelled by the option's label; linked rows add a quiet
  **Open**; read-only relation → no checkbox: linked rows show `check` +
  "Linked" + Open, unlinked rows only the label. Staged add → tag **Will be
  added**; staged remove → tag **Will be removed** and the label struck
  through; both with **Undo**.
- **States**: skeleton rows (first load), empty, nothing linked (Linked
  only), no match, error + Try again.
- **Error** (`error` is `Some` and not `loading`): under the toolbar, the
  message in 13 px `text_muted` and a secondary **Try again** button
  (`button("db-m2m-<relation>-retry", text::TRY_AGAIN)`, tag the same name
  last), stacked with `SPACE_1`, as Referenced by's error
  (`view/referenced_by.rs`). With no page read yet it replaces the rows;
  with an earlier page, the old rows stay below it. Staged rows (the Not
  saved yet group and staged tags) stay visible either way. The search,
  Linked only and pager stay usable (each re-reads).
- **Link conflict**: a warn banner on the section with **Re-apply my
  change** and **Discard it**.

### Keys

Each checklist's rows are Tab-reachable checkboxes; Space toggles
(`toggle_link`); PageUp/PageDown page when focus is in the list.

Debug selectors: `db-m2m-<relation>`, `db-m2m-<relation>-row-<n>`,
`db-m2m-<relation>-linked-only`, `db-m2m-<relation>-undo-<n>`,
`db-m2m-<relation>-retry`.

**Known wording quirk (2026-11-29).** `text::checklist_no_match` lower-cases
the whole table name ("No genres match"), so an acronym display name reads
oddly ("No skus match"). Accepted for now; mention it in the PR if a
fixture shows it.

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
  `view/tests/checklist.rs`, declared by appending one line, `mod checklist;`, at the end of
  `view/tests.rs`. A child module sees its parent's private helpers: start
  the file with `use super::*;` and use `open`, `idle`, `click`, `press`,
  `has`, `body` and the rest as they are. Do not change anything else in
  `view/tests.rs`; a helper you need that it lacks goes in your own test
  file;
- edits `view/mod.rs` only as follows: add `mod checklist;`, and at most one field on `DbmanagerView` (a struct `checklist.rs` defines, holding the per-relation search inputs and focus handles) with its one initializer line in `DbmanagerView::new`. Nothing else in `mod.rs` is
  reordered, reformatted or rewritten;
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

## Files

Paths are under `crates/filemanager/src/`.

Create: `tools/dbmanager/view/checklist.rs`, `tools/dbmanager/view/tests/checklist.rs` (this task's tests).
Edit: `tools/dbmanager/view/sheet.rs`; `view/save_bar.rs` and `view/workspace.rs` for the save-bar rule (2026-12-03 note, item 1); `view/mod.rs` and `view/tests.rs` only for the registration lines of "Running beside another UI task" above.
Do not edit (U11 may be editing them at the same time): `view/{keys.rs,shortcuts.rs,object_list.rs,sheet_header.rs,banners.rs}`; nor `view/{picker.rs,delete.rs}` (2026-12-03 note).
Do not touch: model, draft, text, fixtures, other tools, the domain crates (`crates/fm-core`,
`crates/fm-dbmanager`, …), fm-ui's non-visual modules (`platform/`,
`jobs.rs`, `probe.rs`, `path.rs`, `text.rs`), `crates/fm-shoot`,
`docs/plans/`.

## Skill

None here; U14 critiques `dbmanager-m2m`.

## Acceptance criteria

- Rows, counts, tags and the Not saved yet group follow the model; each
  staged row renders exactly once.
- Keyboard: search, Linked only, pager, each checkbox, Open, Undo and Try
  again are reachable and operable.
- A failed options read shows in its own section with Try again, and the
  global error banner stays empty.
- Labels/tooltips; no colour literal outside `fm_ui::theme`; `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
  (pedantic) and `cargo clippy -p fm-shoot --all-targets -- -D warnings`
  (the harness and the app with `test-support`; it builds every view);
  `cargo test --workspace` (it runs the harness's tests too).

## Tests proving completion

`tools/dbmanager/view/tests/checklist.rs` (a child module of `view/tests.rs`; fixtures over a temp database):
`checklist_renders_page_and_counts`, `space_toggles_and_tags_staged`,
`toggle_twice_clears_tag`, `off_page_staged_row_in_not_saved_group_once`,
`linked_only_and_search_query_model`, `read_only_relation_has_no_checkboxes`,
`link_conflict_banner_actions`, `options_read_error_inline_and_try_again`
(make the relation's options read fail as `refby_error_shows_try_again`
does, by renaming the other table through `host.env.exec`; the section
shows `M2mState.error`'s `copy()` and `db-m2m-<relation>-retry`, and the
model's `error()` is `None`; clicking Try again starts a read (observe the
model). The session keeps reporting a changed schema until reloaded, so do
not expect rows back in this test; that is a model test).

## States covered

Loading, empty, nothing linked, no match, error (inline, with Try again), read-only, page, staged
add/remove, off-page staged, link conflict; on a create form (adds only).

## Out of scope

Link-field editors and removal-with-data lines (U10).
