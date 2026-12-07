# U8 — Database Manager: creating an object

Status: done (archived). Previous status: approved (2026-11-21) (rewritten 2026-11-21 for GPUI; the React version is in git history)
Project: dbmanager (GPUI: gpui-migration)   Depends on: layout L3 (landed: the app is `crates/filemanager`, the shared UI (theme, widgets, probe, `fm_ui::text`) is `crates/fm-ui`, the harness is `crates/fm-shoot`), U7 (landed), gpui-migration M12b (landed), gpui-migration M12f (landed: the copy in `tools/dbmanager/text.rs`), gpui-migration M3d and U13 (landed: key-cap labels from `text.rs`), dbmanager M16 (`new_object_tooltip` without the keys)

**Changed 2026-12-03 (ui-designer, after the planner's check against
commit 158f0ea):** (1) "Created <label>." is not drawn; the created object
replacing the form is the feedback. No model or text change for this.
(2) **New** builds its tooltip as `.tooltip(text::new_object_tooltip(..))`
plus `.shortcut(key_hint(text::NEW_KEYS))`, rendered "New object in Books.
Shortcut: Ctrl+N", like every other shortcut button. This needs a text
change from the backend implementer first (dbmanager M16):
`text::new_object_tooltip` returns "New object in <table>" without the
keys (see Look). U12's
tooltip test counts this `.shortcut(` call as its `db-new` row.

**Added 2026-12-03 (planner, from the U6, U7 and U11 reviews; no change of
scope or design).** The view changed under this plan since it was written:

- **`sheet_header.rs` takes a third argument.** U11 made it
  `sheet_header(body: &Body, heading: &FocusHandle, delete:
  Option<AnyElement>)`; `sheet.rs` passes the Delete… button there. The
  create form passes `None`: `view/delete.rs`'s `HeaderState::read` already
  shows Delete… only on a loaded `Place::Object`, never on `Place::New`.
  The "Not saved yet" tag goes in the header's tag row; do not change what
  the third argument means.
- **A required reference's Choose… is U7's.** `editors.rs` has an
  `EditorKind::Reference { .. }` arm that draws nothing; the reference
  editor (Choose… / Change… and the picker) is `view/picker.rs`'s
  `reference_editor`, which `sheet.rs` / `field_row.rs` call. Call it as
  it is for the create form; if it needs a change, stop and report rather
  than editing `picker.rs` (a U7 follow-up may own it).
- **The help rows.** `view/shortcuts.rs`'s `BOUND` holds nine keys today
  (U11 added `DELETE_KEYS`), and `view/tests.rs`'s existing
  `shortcut_rows_are_the_sessions` asserts exactly those nine in
  `text::SHORTCUTS` order. Adding `NEW_KEYS` to `BOUND` makes it ten, with
  `text::NEW_KEYS` right after `text::SAVE_KEYS` (the order of
  `text::SHORTCUTS`); update that test's `expected` list and its
  `rows.len()` assertion.
- **`workspace.rs`.** `Data` (with `can_create`, `save: Option<SaveBarData>`
  and `delete`) is built in `view/workspace.rs`; edit it only if the create
  form needs data `Data` lacks.
- **Tests.** U7 and U11 put their tests in child modules
  (`view/tests/picker.rs`, `view/tests/delete.rs`). This task runs alone and
  may keep its tests in `view/tests.rs`; leave those child modules alone.
- **`CLAUDE.md` is behind the code here, on purpose.** Its Status still
  says the Database Manager's views are read-only with "the editing
  controls are to come", and its `view/` list lacks `editors.rs`,
  `save_bar.rs`, `error_summary.rs`, `conflict.rs`, `leave.rs`, `picker.rs`,
  `delete.rs` and `view/tests/`. That drift is accepted until
  gpui-migration M13, which refreshes it once the views are done. Where
  `CLAUDE.md` and the code disagree about these views, the code is right;
  do not edit `CLAUDE.md` in this task.

## Goal

Add **New** to the object list (and Ctrl+N), render the create form the
model prepares (defaults prefilled, Required tags, "Set automatically",
"Database default"), and the create variant of the save bar (Cancel,
Create).

## Context

FileManager (Windows 11, GPUI + gpui-component). In the Database Manager a
new object is a place in history (`Place::New { table }`); its form is the
model's draft (gpui-migration M12b): editable and create-only fields are
editors, read-only fields show "Set automatically" (or their known
default), fields with a `default_value` are prefilled, `has_default`
without a value shows "Database default"; Cancel discards and goes Back;
Create saves and **replaces** the place with the created object.

Rules: views render and call; copy from `text.rs`; keyboard reachable and
labelled.

### Model (M12b)

```rust
impl DbmanagerModel {
    pub fn new_object(&mut self, table: &str, cx);   // asks first when the draft is dirty (leave dialog, U6)
    pub fn cancel_new(&mut self, cx);
    pub fn save(&mut self, cx);  pub fn saving(&self) -> bool;  pub fn dirty(&self) -> bool;
    pub fn draft(&self) -> Option<&Draft>;           // includes required-on-create and missing-required issues
    pub fn place(&self) -> &Place;
}
```

`TableView`: `can_create`, `object_name` (an `Option`, e.g. "author"),
`display_name`; the model also has `can_create(table)`. The noun rule is
`text::new_button(object_name)` and `text::new_title(object_name)`.
Copy (`text.rs`): "New <objectName>" or "New" (tooltip "New object in
<table>"), the title "New <objectName>" or "New object", "Not saved yet",
"Set automatically", "Database default", "Required", "Create",
"Cancel". The model also sets `announcement()` to "Created <label>."
(`text::created_sentence`) after a create; it is not a `Notice`, and the
Database Manager draws no announcements, so **do not render it**. A
successful create is shown by the place becoming the created object: the
h2 becomes the object's label, the "Not saved yet" tag goes, the bar
switches to the edit-mode bar ("No unsaved changes"), and Referenced by
appears.

### Widgets and tokens

`button` (secondary with `plus` icon for New; primary "Create"; "Cancel"),
`tag` ("Not saved yet", "Required"), the U5 editors, U7's "Choose…".
Tokens: as U5/U6.

### Look

- **New** in the object list toolbar (U3), right of the search, only when
  `can_create`; `plus` icon; secondary;
  `.tooltip(text::new_object_tooltip(<table display_name>))` and
  `.shortcut(fm_ui::text::key_hint(text::NEW_KEYS))`, then `.tag("db-new")`
  last (on the `FmButton` itself, so the probe records the tooltip). The
  button composes "New object in Books. Shortcut: Ctrl+N"
  (`fm_ui::text::shortcut_tooltip`). **Precondition:**
  `text::new_object_tooltip("Books")` must return "New object in Books"
  (no keys). Before dbmanager M16 it returned "New object in Books
  (Ctrl+N)"; M16 changes it. If it still contains the
  keys when you start, stop and report; do not strip them in the view and
  do not use `.tooltip(..)` alone.
- **Create form** in the sheet: eyebrow = table; h2 = "New <objectName>" /
  "New object"; tag **Not saved yet**; fields as U5 with: **Required** tag
  on required-on-create fields; read-only fields as read-only text "Set
  automatically" (or the default) in muted; placeholder "Database default"
  in inputs with `has_default` and no known value; a required reference
  shows **Choose…** instead of a link. Referenced by is not shown;
  checklists are (U9).
- **Save bar** in create mode: status "Not saved yet", **Cancel**
  (secondary → `cancel_new`) and **Create** (primary, busy "Creating…",
  `.shortcut(key_hint(text::SAVE_KEYS))` → `save`).

### Keys

**Key-cap labels (app-wide rule, 2026-12-02; gpui-migration U13).** Key
names a user reads are copy from `tools/dbmanager/text.rs`, never string
literals in the view: a button's hint is
`.shortcut(fm_ui::text::key_hint(text::<ACTION>_KEYS))` (the button
adds "Shortcut: "), and the help rows come from `text::SHORTCUTS` through
`view/shortcuts.rs`'s `rows()`, which lists only the rows whose keys are in
its `const BOUND: &[Keys]` (`fm_ui::text::Keys`). The source check
`crates/filemanager/tests/key_labels.rs` fails on `.shortcut("…")` or a
literal in `keys:`. Key binding specs in `keys.rs` (`"ctrl-s"`) stay as
they are. This task adds `NEW_KEYS` to `BOUND`.

Ctrl+N → `new_object(current table)` when the table allows creating
(works inside inputs). Add `text::NEW_KEYS` to `BOUND`, so the help lists
"Ctrl+N · New object · The table allows creating" from `text::SHORTCUTS`.

Debug selectors: `db-new`, `db-create`, `db-cancel-new`.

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

## Files

Paths are under `crates/filemanager/src/`.

Edit: `tools/dbmanager/view/{object_list.rs,sheet.rs,sheet_header.rs,field_row.rs,values.rs,editors.rs,save_bar.rs,keys.rs,shortcuts.rs,tests.rs}` (`tests.rs`: the new tests and the `shortcut_rows_are_the_sessions` update, see the 2026-12-03 note), and `workspace.rs` only if `Data` needs a field (`values.rs`: `read_body` today skips a new object's draft, `!d.is_new()`; the create form needs its own body).
Do not edit: `view/picker.rs` and `view/delete.rs` (report a needed change), `view/tests/*.rs`.
Do not touch: model, draft, text, fixtures, other tools, the domain crates (`crates/fm-core`,
`crates/fm-dbmanager`, …), fm-ui's non-visual modules (`platform/`,
`jobs.rs`, `probe.rs`, `path.rs`, `text.rs`), `crates/fm-shoot`,
`docs/plans/`.

## Skill

None here; U14 critiques `dbmanager-create`.

## Acceptance criteria

- New shows only when `can_create`, with the noun rule; Ctrl+N works; its
  tooltip reads "New object in <table>. Shortcut: Ctrl+N", built from
  `text::new_object_tooltip` and `key_hint(text::NEW_KEYS)`, never a
  literal.
- The create form shows defaults, Required, Set automatically and Database
  default as the model provides; Create and Cancel work by keyboard.
- Labels/tooltips; no colour literal outside `fm_ui::theme`; `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
  (pedantic) and `cargo clippy -p fm-shoot --all-targets -- -D warnings`
  (the harness and the app with `test-support`; it builds every view);
  `cargo test --workspace` (it runs the harness's tests too).

## Tests proving completion

`tools/dbmanager/view/tests.rs`: `new_button_noun_and_visibility` (also
reads `fm_ui::probe::tooltip("db-new")` and compares it with
`fm_ui::text::shortcut_tooltip(Some(&text::new_object_tooltip(<display
name>)), &fm_ui::text::key_hint(text::NEW_KEYS))`),
`ctrl_n_opens_create_form`, `create_form_prefills_and_tags_required`,
`set_automatically_and_database_default_render`,
`create_saves_and_place_becomes_object` (the h2 is the label, no "Not
saved yet" tag, the bar reads "No unsaved changes", and no element shows
"Created <label>."), `cancel_goes_back`.

## States covered

Create form clean, edited, missing required (after Create), creating,
created (the sheet shows the new object; no notice, no announcement).

## Out of scope

Checklists on the create form (U9), link fields (U10).
