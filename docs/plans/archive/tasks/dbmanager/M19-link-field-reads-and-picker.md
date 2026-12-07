# M19 — Database Manager: stored link values from the model, and the picker for reference link fields

Status: done (archived). Previous status: implemented and reviewed on the branch (a061b35; the reviewer approved it 2026-12-03, low findings to M20), not yet merged to main. Previous status: approved (2026-12-03, the human, by direct answer); proposed (2026-12-03, planner, at the orchestrator's request: the
backend half of the ui-designer's decisions 7 and 8 of 2026-12-03, from the
U10 review at 5114ee2, plus the U10 reviewer's backend gap B3; model,
draft, fixture and model tests only, no view file).
Project: dbmanager   Depends on: dbmanager U9 (landed, ab55b90: checklists,
`StagedLinks`, `toggle_link`, `edit_link_field`, `undo_link`,
`staged_rows`), U10 (landed, 5114ee2: link-field editors in
`view/link_fields.rs`), U7 (landed: the reference picker,
`DbmanagerModel::open_picker`, `pick`, `clear_reference`, `close_picker`,
`PickerState`, `FocusHint::PickerTrigger`), M16, M17, M18 (landed). Must land
**before** dbmanager U12, whose items 21 and 22 consume everything below.

## Goal

**Added 2026-12-03 (the human, by direct answer; dbmanager-ui.md §10 decision 9).**
One extra copy change in this run, nothing else: in
`crates/filemanager/src/tools/dbmanager/text.rs`, the `PAGE_KEYS` row of
`SHORTCUTS` changes `when: "Focus is in the object list"` to
`when: "Focus is in the object list or a checklist"`. The action and keys stay.
Update any copy test that asserts the old string (`text.rs` / `tests.rs`); no
document quotes it.


1. The view reads a stored link value's editor state, its shown text and
   "has an editor" from `draft.rs` instead of keeping its own copies, and
   can draw an off-page staged update's read-only fields from the staged
   link's own stored values.
2. A link field that is a foreign key (an FK column of a junction, "a
   picker, like any FK field" in `docs/dbmanager-config.md`) can be set and
   cleared through the same reference picker an object's FK field uses;
   picking stages the link's add or update.
3. A fixture with a required FK link field, so the model and the view can
   be tested on one.
4. A model test that pins how a view test gets link-level `issues` from a
   save (gap B3).

## Context

### What a link field is

Some many-to-many relations carry fields on the link (the junction row):
the example's `contribution` junction has `role` and `position`, shown as
"Role" and "Position" on a book's **Contributors** checklist (relation name
`m2m:contribution`) and on an author's **Contributions**. The model stages
link changes in the draft (`Draft::links()` → `StagedLinks`, one
`StagedLink` per `(relation, other)`): an **add** (ticking an unlinked
row, link fields from their defaults), an **update** (editing a field of an
existing link, carrying its `link_version`), a **remove** (unticking).
Nothing is written until Save, which sends them in `SaveRequest.links`.
A link field's editors are the same `DraftField`s as an object's fields;
which fields have an editor is decided by the private `has_editor(view,
new)` in `draft.rs` (editable: always; create-only: only on an add; read-only,
hidden, blob and untyped: never).

### The spec this implements (restated from the UI design, 2026-12-03)

- **Decision 7.** "The view reads stored link values from the model, not
  its own copy." Today `view/link_fields.rs` keeps private copies of
  `draft.rs`'s `input_from_value`/`shown_text` logic (as `stored_input`,
  `stored_text`) and its own `stored_has_editor`, which disagrees with
  `has_editor` on FK fields; and the **Not saved yet** group (staged rows
  that are off the current page) has no stored values for an off-page
  update, so it draws only its editable fields. The model must expose:
  - `StagedLink::stored_values(&self) -> Option<&[FieldValue]>`: the
    link's values as read when it was staged; `None` for an add;
  - in `draft.rs`, public documented free functions
    `stored_input(view, value) -> Input` (a missing value is NULL, not the
    default; references from `FieldValue.link`; equal to `initial_input`
    for `Some`), `stored_text(view, value) -> String` ("Not set", "{n}
    bytes" for a blob, the reference label or `text::REFERENCE_UNNAMED`,
    Yes/No, an allowed value's label, the text), and
    `field_has_editor(view, new) -> bool` (today's `has_editor`);
  - `StagedLink::removal_values` uses `stored_text`, so the removal line
    ("Will be removed with its fields: Role translator, Position 1.") and
    the row agree.
  No change to `edit_link_field`.
- **Decision 8.** "Reference (FK) link fields get the picker." Today an FK
  link field is drawn as fixed text: a staged add shows "Not set" with no
  way to set it, and when it is required on create the add carries an
  unfixable "A value is required." issue and Save stays blocked. The
  domain already accepts reference changes on link fields
  (`crates/fm-dbmanager/src/session/links.rs` resolves them through
  `resolve_references`), and `draft.rs`'s `build_fields` already makes an
  `Input::Reference` editor for an FK link field (`initial_input` checks
  `view.foreign_key`). The model must offer: `PickerState.link`,
  `open_link_picker`, staging the pick on the link through `pick`,
  `clear_link_reference`, `FocusHint::LinkPickerTrigger`, and closing the
  picker when its link stops having that editor (rules in §3 below). The
  config is not narrowed (no new config error).

### Rules that bind this task

- Rust is `cargo fmt` clean and passes clippy with `pedantic`,
  `-D warnings`; silence only with a scoped
  `#[expect(clippy::<lint>, reason = "...")]`, never a crate-wide `allow`.
- **The boundary.** Views use the domain's session types through the
  tool's model; there is no mirror. The public API of
  `crates/filemanager/src/tools/dbmanager/model.rs` and `text.rs` (and what
  `model.rs` re-exports or hands out from `draft.rs`) is the boundary between
  this task and the ui-implementer. This task adds to it; it renames or
  removes nothing public. The view side (U12 items 21 and 22) will: call
  `draft::{stored_input, stored_text, field_has_editor}` and
  `StagedLink::stored_values`; draw Change…/Choose… for an FK link field
  that calls `open_link_picker`; draw U7's popover when
  `model.picker()` has `link == Some((relation, other))` and `field ==`
  the column; wire Clear to `clear_link_reference`; follow
  `FocusHint::LinkPickerTrigger`. Do nothing in the view.
- **No blocking I/O on the UI thread.** Every read goes through the model's
  existing `self.request(..)` (the `fm_ui::jobs::Worker`), as
  `open_picker`'s `fetch_picker` does. Reuse `fetch_picker`.
- **Nothing is written until Save.** Picking and clearing only stage.
- Strings the view shows live in `text.rs`; this task adds none.
- Tests that touch the filesystem run in a temp dir: `FixtureEnv` owns one
  (`self.dir`), and its database and config are in it. Never a real path.
- `fixtures.rs` stays behind `#[cfg(any(test, feature = "test-support"))]`;
  nothing here reaches the release exe.
- **Shared checkout.** A ui-implementer may be editing
  `crates/filemanager/src/tools/dbmanager/view/` in the same working tree.
  Do not touch any file under `view/` (including `view/tests.rs` and
  `view/tests/`). If a build or test fails in a `view/` file, that is the
  other run's work in progress: wait and re-run, do not fix it. Format only
  your own files (`rustfmt --edition 2021 <file>…`), not with
  `cargo fmt --all` (it would rewrite the other run's files);
  `cargo fmt --all --check` is still the acceptance check. Commit only your
  paths with `git commit -m "…" -- <path>…`; never `git commit -a`,
  `git add -A` or `git add .`.
- `view/link_fields.rs` keeps its private copies until U12 deletes them;
  making the `draft.rs` functions public does not clash with them (they are
  private to another module). Do not delete them.

### 1. `draft.rs`: the stored-value reads (decision 7)

File: `crates/filemanager/src/tools/dbmanager/draft.rs`. Today (line
numbers approximate): `input_from_value` (≈93), `initial_input` (≈109),
`has_editor` (≈124), the free `shown_text(view, input)` (≈257), `struct
LinkBase { version, values: Vec<FieldValue> }` (≈738), `StagedLink`
(≈746, field `base: Option<LinkBase>`), `StagedLink::removal_values`
(≈930).

1. Rename `has_editor` to `pub fn field_has_editor(view: &FieldView, new:
   bool) -> bool`, documented ("whether a field gets an editor: on a new
   object or a staged add when `new`, else on a stored one; create-only
   fields only when `new`; read-only, hidden, blob and untyped never").
   Update its one caller, `build_fields`. Behaviour unchanged.
2. Add
   ```rust
   /// The editor state of a stored value: `None` (no value read) is NULL,
   /// not the default; a reference comes from `FieldValue.link`.
   #[must_use]
   pub fn stored_input(view: &FieldView, value: Option<&FieldValue>) -> Input
   ```
   For `Some(v)` it returns `initial_input(view, Some(v))`. For `None`:
   `Input::Reference(None)` when `view.foreign_key.is_some()`, else
   `input_from_value(view, &DbValue::Null)`.
3. Add
   ```rust
   /// A stored value as the user reads it: "Not set" for none or NULL,
   /// "{n} bytes" for a blob, the reference's label (or
   /// `text::REFERENCE_UNNAMED`), Yes/No, an allowed value's label, or
   /// the text.
   #[must_use]
   pub fn stored_text(view: &FieldView, value: Option<&FieldValue>) -> String
   ```
   `None` → `text::NOT_SET`; `Some(v)` with `DbValue::Blob { size }` →
   `text::bytes(size)` (it exists in `text.rs`, "{n} bytes"); otherwise
   `shown_text(view, &stored_input(view, value))`. (`shown_text` already
   gives `NOT_SET` for an empty text and `Input::Reference(None)`,
   `REFERENCE_UNNAMED` for a pick with an empty label, Yes/No, and the
   allowed value's label.)
4. Add to `impl StagedLink`:
   ```rust
   /// The link's values as read when the change was staged; `None` for an
   /// add (nothing is stored yet).
   #[must_use]
   pub fn stored_values(&self) -> Option<&[FieldValue]>
   ```
   (`self.base.as_ref().map(|b| b.values.as_slice())`). It is `Some` for an
   update and a remove.
5. `StagedLink::removal_values` maps each view to `(v.display_name.clone(),
   stored_text(v, value))` instead of
   `shown_text(v, &initial_input(v, value))`. The only visible difference is
   that a stored blob link field now reads "{n} bytes" and a missing value
   reads "Not set" rather than the field's default; the example has
   neither, and `removal_values`' existing test (≈line 1748) must still
   pass unchanged.

### 2. `draft.rs`: staging a reference on a link

Add to `impl StagedLinks`, beside `edit` (≈line 1111), a reference setter
with the same staging rules as `edit`:

```rust
/// Stages a reference (`None`: NULL) in the FK link field `column` of
/// `option`'s row. An existing link not yet staged becomes an update with
/// its `link_version`; a staged add or update is edited in place; a row
/// staged for removal, an unlinked row that is not staged, or a field with
/// no reference editor on this row is ignored. An update that ends with
/// nothing changed is dropped.
pub fn set_reference(
    &mut self,
    relation: &str,
    option: &M2mOption,
    views: &[FieldView],
    column: &str,
    pick: Option<Pick>,
)
```

The field change itself is what `Draft::set_reference` does for an object
field (≈line 571): only when the field's `initial` is an
`Input::Reference(_)`, set `input = Input::Reference(pick)`, `server =
None`, `blurred = true`. Factor the "find or create the staged link" part
that `edit` and `set_reference` share into one private helper rather than
copying it.

### 3. `model.rs`: the link-field picker (decision 8)

File: `crates/filemanager/src/tools/dbmanager/model.rs`. Today: `enum
FocusHint` (≈line 114, with `PickerTrigger(String)`), `struct PickerState`
(≈417), `open_picker` (≈1904), `fetch_picker`/`picker_done`
(≈1954/1977), `pick` (≈2017), `clear_reference` (≈2035), `close_picker`
(≈2052), `send_save` (≈2096, sets `self.picker = None`), `enter` (≈1184,
clears the picker on every place change), `recheck_done` (≈2333),
`editable_relation` (≈2456: `None` while a write runs, while a delete is
open, with no draft, or when the relation is read-only; else the link
fields), `page_option` (≈2473), `toggle_link` (≈2487), `edit_link_field`
(≈2506), `undo_link` (≈2556), `m2m_done` (≈1635), `discard` (≈1884),
`link_conflict_read` (≈2672: sets a staged link aside with
`links_mut().undo`).

1. `PickerState` gains, documented:
   ```rust
   /// The relation and the other object when the picker serves a link
   /// field (`field` is then the link field's column); `None` for a field
   /// of the object.
   pub link: Option<(String, ObjectKey)>,
   ```
   `open_picker` sets `link: None`. Nothing else about object-field
   pickers changes.
2. `FocusHint` gains, documented:
   ```rust
   /// The picker trigger (Change…/Choose…) of a link field, after the
   /// picker that served it closed or picked.
   LinkPickerTrigger { relation: String, other: ObjectKey, field: String },
   ```
   `PickerTrigger(field)` stays for object fields.
3. A private helper, the row's option as `edit_link_field` builds it today
   (the page option, else a stand-in for a staged row that is off the
   page, from its own label and whether it has a version). Move that code
   out of `edit_link_field` into, for example, `fn row_option(&self,
   relation: &str, other: &ObjectKey) -> Option<M2mOption>`, and have
   `edit_link_field` call it. Behaviour unchanged.
4. A private check, for example `fn link_field_has_editor(&self, relation:
   &str, other: &ObjectKey, field: &str) -> bool`, true when all hold:
   - `editable_relation(relation)` is `Some(views)` (so no write runs, no
     delete is open, there is a draft, and the relation is editable) and
     `views` has the column `field` with `foreign_key.is_some()`;
   - the row has that editor now: if the row is staged
     (`draft.links().get(relation, other)`), its stage is not
     `LinkStage::Remove` and its `columns()` contain `field`; otherwise
     the row is on the current page (`page_option`) and `linked`, and
     `draft::field_has_editor(view, false)` holds (a create-only field of
     an existing link has none). An unlinked row that is not staged has no
     editors.
5. ```rust
   /// Opens the picker for the reference link field `field` of `other`'s
   /// row in `relation` and reads its first page. Does nothing while a
   /// write runs, when the relation is not editable, or when that row's
   /// field has no editor (a create-only field of an existing link, a row
   /// staged for removal, an unlinked row not staged).
   pub fn open_link_picker(
       &mut self,
       relation: &str,
       other: &ObjectKey,
       field: &str,
       cx: &mut Context<Self>,
   )
   ```
   Guard with `write_in_progress` and `link_field_has_editor`; the target
   table is the link field's `foreign_key.table`, and like `open_picker`
   do nothing when `self.table_view(&target)` is `None` (a pickable table
   such as `publisher` has a view). Replace any open picker with
   `PickerState { field, table: target, link: Some((relation, other)),
   search: "", items: [], total: 0, loading: false, error: None, seq: 0 }`
   and call `fetch_picker(0, cx)`. `picker_search` and `picker_more` work
   unchanged.
6. `pick(key, cx)`: when the taken picker's `link` is
   `Some((relation, other))`: the label is found in `picker.items` as
   today; if `editable_relation(&relation)` gives `Some(views)` and
   `row_option(&relation, &other)` gives `Some(option)`, call
   `draft.links_mut().set_reference(&relation, &option, &views,
   &picker.field, Some(Pick { key, label }))`; in every case set
   `focus_hint = Some(FocusHint::LinkPickerTrigger { relation, other,
   field: picker.field })` and notify. When `link` is `None`, today's
   behaviour (object field, `PickerTrigger`).
7. ```rust
   /// Stages NULL in the nullable reference link field `field` of
   /// `other`'s row; closes the picker when it served that field.
   pub fn clear_link_reference(
       &mut self,
       relation: &str,
       other: &ObjectKey,
       field: &str,
       cx: &mut Context<Self>,
   )
   ```
   Mirror `clear_reference`: nothing while a write runs; only when
   `link_field_has_editor` holds and the field's `rule.nullable`; then
   `set_reference(.., None)`, close the picker if its `link` and `field`
   are this row's field (no focus hint, as `clear_reference` sets none),
   notify. A `NOT NULL` field is left unchanged.
8. `close_picker`: when the taken picker's `link` is `Some`, hint
   `LinkPickerTrigger { .. }` instead of `PickerTrigger`.
9. **The picker closes when its link stops having that editor.** Add a
   private `fn close_stale_link_picker(&mut self)`: when `self.picker` has
   `link == Some((relation, other))` and
   `!self.link_field_has_editor(&relation, &other, &picker.field)`, take
   it and set `focus_hint = Some(FocusHint::LinkPickerTrigger { .. })`.
   Call it at the end of: `toggle_link`, `undo_link`, `discard` (staged
   links are cleared), `m2m_done` after a page is stored (so a
   `set_m2m_query` whose page no longer holds an **unstaged** row closes
   it; a staged row is never off screen and keeps it), `recheck_done`
   after the draft was rebased or dropped (a reload that drops the
   staging, the field or the relation), and `link_conflict_read` after
   the change is set aside. (`send_save` and `enter` already drop every
   picker.) **Planner note 2026-12-03 (M19 review):** this list missed
   `reapply_link`, which can re-stage a removal on the picker's row; M20
   adds it there, and makes the staleness test ignore a running write or
   delete dialog. An object-field picker (`link: None`) is never touched by it.
10. Doc comments on every new public item. The new `FocusHint` variant
    makes any exhaustive `match` on `FocusHint` outside `view/` fail to
    compile; there are none in the model today (the view's matches use
    `_ =>` arms; if a `view/` match is exhaustive and breaks, report it, do
    not edit the view).

### 4. The fixture: `FixtureEnv::add_reference_link_field`

File: `crates/filemanager/src/tools/dbmanager/fixtures.rs`, in `impl
FixtureEnv` after `edit_config_book_read_only` (≈line 264). It changes
**both** the fixture's database (`self.db`) and its config (`self.config`),
both in the fixture's temp dir:

```rust
/// Gives the `contribution` junction a required reference link field:
/// `publisher_id INTEGER NOT NULL REFERENCES publisher(id)` (no default;
/// existing links get publisher 1), shown as "Publisher", and makes its
/// Position create-only. The config names the junction's pair
/// (`columns = ["book_id", "author_id"]`), which a third FK requires.
///
/// Call it before the model starts, or follow it with a full reload
/// (`DbmanagerModel::reload`): the schema is read when a session opens,
/// so a config-file reload alone does not see the new column.
///
/// # Panics
/// If the database or the config cannot be changed.
pub fn add_reference_link_field(&self)
```

- Database: through `self.exec` (it turns `foreign_keys` off on its own
  connection), in one batch inside `BEGIN; … COMMIT;`: create
  `contribution_new` with the columns of `contribution` in
  `examples/dbmanager/schema.sql` (`book_id INTEGER NOT NULL REFERENCES
  book(id) ON DELETE CASCADE`, `author_id INTEGER NOT NULL REFERENCES
  author(id) ON DELETE CASCADE`, `role TEXT NOT NULL DEFAULT 'editor'`,
  `position INTEGER`) plus `publisher_id INTEGER NOT NULL REFERENCES
  publisher(id)`, `PRIMARY KEY (book_id, author_id)`, `WITHOUT ROWID`;
  `INSERT INTO contribution_new SELECT book_id, author_id, role, position,
  1 FROM contribution;` `DROP TABLE contribution;` `ALTER TABLE
  contribution_new RENAME TO contribution;`. (SQLite cannot `ADD COLUMN`
  a `NOT NULL` column without a default, hence the rebuild.)
- Config: read the current config file (so it composes with whatever the
  fixture wrote), apply each `replacen(.., 1)` below, `assert_ne!` after
  each (the anchor exists), and write it back:
  - `"[many_to_many.contribution]\n"` → the same line plus
    `columns = ["book_id", "author_id"]\n`;
  - `"[tables.contribution.fields.position]\n"` → the same line plus
    `mode = "create-only"\n`;
  - append `\n[tables.contribution.fields.publisher_id]\ndisplay_name =
    "Publisher"\n` at the end (the column's display name otherwise is its
    column name, `publisher_id`).
  It panics, with a message, when the config is missing (`ConfigMissing`):
  it is meant for the example config's fixtures (`Loaded` and the like).
- Do not change `examples/`, `edit_config_book_pages_read_only`,
  `edit_config_book_read_only`, or `FixtureDbmanager`.
  `LinkConflictOnSave`'s `disturb_contributors` inserts a contribution row
  without `publisher_id`, so that fixture and this method are not meant to
  be combined; say so in the method's doc comment (no test combines them).

### 5. Link-level issues from a save (gap B3): what exists

The U10 reviewer asked how a view test gets link-level `issues` (issues on
the link itself, not a field: `StagedLink::link_issues()`, and
`LinkIssues.issues` in `StagedLinks::summary()`) from a real save. **The
existing fixtures already do it; no new fixture is needed.** The recipe:
stage an **add**, then delete the other object behind the model's back
with `FixtureEnv::exec` (public, compiled for tests and `test-support`, so
view tests can call it), then Save. The domain answers the add with a
`LinkError` whose `issues` hold one `FieldIssueCode::ReferenceMissing`
("The chosen object no longer exists.",
`crates/fm-dbmanager/src/session/links.rs`, `apply_one`); the save is
refused with hint `FocusHint::ErrorSummary`, no banner, and the change is
kept. The model test `link_errors_attach_to_rows` in
`crates/filemanager/src/tools/dbmanager/tests.rs` (≈line 2598) does this on
**Genres** (`m2m:book_genre`, a relation **without** link fields): it ticks
genre `poetry` on book 1 and runs `DELETE FROM book_genre WHERE genre_code =
'poetry'; DELETE FROM genre WHERE code = 'poetry'`.

Add its counterpart on a relation **with** link fields (see the tests
below), so a view test can copy either recipe.

## Files

Edit: `crates/filemanager/src/tools/dbmanager/draft.rs` (§1, §2 and their
unit tests in its `mod tests`), `crates/filemanager/src/tools/dbmanager/model.rs`
(§3), `crates/filemanager/src/tools/dbmanager/fixtures.rs` (§4),
`crates/filemanager/src/tools/dbmanager/tests.rs` (the model tests), and
`crates/filemanager/src/tools/dbmanager/text.rs` for the one approved copy
change only (the `PAGE_KEYS` row of `SHORTCUTS`: `when` becomes "Focus is
in the object list or a checklist"; see Goal).

Do not touch: anything under `crates/filemanager/src/tools/dbmanager/view/`,
any other part of `text.rs`, `backend.rs`, `mod.rs`, `examples/`, `crates/fm-dbmanager`,
other tools, `crates/fm-ui`, `crates/fm-shoot`, `docs/`, `CLAUDE.md`.

## Acceptance criteria

- `draft::{stored_input, stored_text, field_has_editor}` are public,
  documented free functions with the signatures in §1;
  `StagedLink::stored_values` and `StagedLinks::set_reference` exist and
  are documented; `removal_values` uses `stored_text`.
- `PickerState.link`, `FocusHint::LinkPickerTrigger { relation, other,
  field }`, `DbmanagerModel::open_link_picker` and
  `DbmanagerModel::clear_link_reference` exist with the signatures in §3;
  `pick` and `close_picker` serve link pickers; the close rules of §3.9
  hold.
- Object-field pickers behave exactly as before (every existing picker test
  passes unchanged).
- `FixtureEnv::add_reference_link_field(&self)` exists, is documented with
  `# Panics`, and works both before the model starts and followed by
  `DbmanagerModel::reload`.
- `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`;
  `cargo clippy -p fm-shoot --all-targets -- -D warnings` (the harness
  builds the app with `test-support`, so `fixtures.rs` is linted there
  too); `cargo test --workspace`.

## Tests proving completion

Unit tests in `draft.rs`'s `mod tests` (it has `field(column, kind,
nullable)`, `rule`, `fv`, `link_views()`, `okey`, `unlinked`, `linked`):

- `stored_values_some_for_update_and_remove`: `None` for a staged add;
  `Some` with the option's values for an update (after `edit`) and a
  remove (after `toggle` of a linked option).
- `stored_text_of_each_kind`: a bool (`1` → "Yes", `0` → "No"); an allowed
  value (its label); a blob (`DbValue::Blob { size: 1024 }` → "1024
  bytes"); a reference with a label (the label) and without one
  (`text::REFERENCE_UNNAMED`), on a view with `foreign_key` set and
  `FieldValue.link` set; NULL (`Some` with `DbValue::Null`) and `None`
  both "Not set"; and a field with a default given `None` still reads "Not
  set" (not the default).
- `stored_input_none_is_null_not_default`: a text field with a
  `default_value` gives `Input::Text("")` for `None`; an FK view gives
  `Input::Reference(None)`.
- `field_has_editor_create_only_only_when_new`: create-only → `true` with
  `new`, `false` without; read-only and blob never.
- `set_reference_stages_add_and_update`: with an FK link view (a hand-built
  `FieldView` with `foreign_key: Some(..)`), `set_reference` on a staged
  add sets the input and marks the field changed; on an unstaged linked
  option it stages an update carrying the option's `link_version`; on a
  removal or an unstaged unlinked option it does nothing; setting it back
  to the stored key drops the update; `None` on a nullable field stages
  NULL (the clear case).

Model tests in `tests.rs` (it has `loaded()`, `start`, `started`, `idle`,
`act`, `read`, `hint`, `open_book`, `toggle`, `edit_link`, `rows`,
`save_and_idle`, `dirty`, `rowid`, `gk`, `CONTRIB = "m2m:contribution"`,
`GENRES = "m2m:book_genre"`; note that `started` opens on the **author**
table, the first listed one, so open books with `open_book`). Add a helper
that builds `loaded()`, calls `add_reference_link_field()`, then `start`s
and idles. In the example data book 1's Contributors page lists authors 1,
2 and 3, with author 2 linked (role editor, position NULL; publisher 1 under
this fixture) and authors 1 and 3 unlinked; publishers are 1 "Northwind
Press" and 2 "Harbour Books".

- `reference_link_fixture_resolves`: the book table's `m2m:contribution`
  side has a link field `publisher_id` with display name "Publisher",
  `foreign_key` to `publisher`, `required_on_create` true, and
  `position` has mode `FieldMode::CreateOnly`; and the same holds when the
  method is called after the model started and is followed by
  `DbmanagerModel::reload` (the full reload).
- `link_picker_on_staged_add_picks_and_saves`: open book 1; tick author 3;
  the staged add's `issues("publisher_id")` has `FieldIssueCode::Required`
  and the draft cannot save (`draft().links().can_save()` false), and Save
  is refused with nothing written; `open_link_picker(CONTRIB, rowid(3),
  "publisher_id")`, idle: `picker()` has `link == Some((CONTRIB,
  rowid(3)))`, `field == "publisher_id"`, `table == "publisher"`, two
  items; `pick(rowid(2))`: the picker is closed, the hint is
  `LinkPickerTrigger { relation: CONTRIB, other: rowid(3), field:
  "publisher_id" }`, the input is a reference to `rowid(2)` labelled
  "Harbour Books" and `changed`; Save writes the link
  (`SELECT publisher_id FROM contribution WHERE book_id = 1 AND author_id =
  3` is 2).
- `link_picker_on_existing_link_stages_update`: on the unstaged linked row
  author 2, `open_link_picker` then `pick(rowid(2))` stages an update whose
  `version()` is the page option's `link_version`; Save writes publisher 2.
  Picking the stored publisher (1) instead stages nothing.
- `clear_link_reference_needs_nullable`: on the `NOT NULL` Publisher of a
  staged add after a pick, `clear_link_reference` leaves the pick staged.
  (The nullable clear is the `draft.rs` unit test.)
- `link_picker_refused_on_create_only_fk_of_existing_link`: with the
  fixture, then a test-local rewrite of the temp config adding
  `mode = "create-only"` under `[tables.contribution.fields.publisher_id]`
  (before `start`): `open_link_picker` on the existing link of author 2
  opens nothing; on a staged add of author 3 it opens. Also refused on an
  unstaged unlinked row (author 1), on a row staged for removal, and while
  a save runs (a picker opened before Save is gone once Save starts).
- `link_picker_closes_when_its_link_loses_the_editor`: (a) picker open on
  a staged add, `undo_link` → no picker, hint `LinkPickerTrigger`; (b)
  picker open on the unstaged linked author 2, `toggle_link` (stages a
  remove) → closed; (c) picker open on author 2 unstaged,
  `set_m2m_query(CONTRIB, "Castellan", false, 0)`, idle (the page no longer
  holds author 2) → closed; (d) picker open on a staged add of author 3,
  a search that takes author 3 off the page → still open (a staged row
  stays drawn); (e) `discard` with a picker on a staged add → closed;
  (f) `close_picker` on a link picker hints `LinkPickerTrigger`.
- `link_errors_attach_to_rows_with_link_fields` (gap B3), on the plain
  `started` fixture: open book 1; tick author 3 on Contributors;
  `env.exec("DELETE FROM contribution WHERE author_id = 3; DELETE FROM
  author WHERE id = 3")`; Save: hint `ErrorSummary`, no banner,
  `staged_link(CONTRIB, &rowid(3)).link_issues()` is one issue with code
  `FieldIssueCode::ReferenceMissing`, the summary has that row with
  `issues` non-empty and `fields` empty, and the draft is still dirty.

Run: `cargo test -p filemanager tools::dbmanager::draft`, `cargo test -p
filemanager tools::dbmanager::tests::link`, then `cargo test --workspace`.

Existing tests that may need refactoring: none should; the
`removal_values` test (`draft.rs`, ≈line 1748) and every picker and
link test in `tests.rs` must pass unchanged. If one fails, report it with
the output rather than changing its expectation.

## Compatibility and regressions

- Additive: new public functions, a new `PickerState` field (the struct is
  built only in `model.rs`; a `view/` test that builds a `PickerState`
  literal would break: none does today, report if one does), a new
  `FocusHint` variant (see §3.10).
- `removal_values` changes only for blob and missing values (§1.5).
- Object-field picking, `edit_link_field`, `toggle_link` and `undo_link`
  behave as before apart from closing a stale link picker.

## Out of scope

- The view: deleting `view/link_fields.rs`'s copies, the off-page stored
  fields, the reference control on link rows, the popover's target, the
  `LinkPickerTrigger` focus arm, the dead `o.linked.then_some(&[][..])`
  fallback in `view/checklist.rs`'s `page_link` (U12 items 21 and 22).
- Any config rule about FK link fields; any domain change.
- Screenshots (U14).

## Risks

- `cargo test --workspace` compiles the view files a ui-implementer may be
  editing; a red build there is not this task's (see "Shared checkout").
- The rebuild of `contribution` must keep it `WITHOUT ROWID` with the same
  pair key, or the relation stops resolving as many-to-many; the
  `reference_link_fixture_resolves` test catches it.
- If the resolved `publisher_id` link field is not `required_on_create`
  (the model resolution decides it from `NOT NULL` without a default),
  report it: the U12 view tests assume it.
