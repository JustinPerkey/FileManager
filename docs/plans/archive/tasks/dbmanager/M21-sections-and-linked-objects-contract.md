# M21 — Database Manager: the model, copy and fixture for sheet sections and Linked objects

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to running M21, then U15, then U16). Proposed (2026-12-04, planner; written from the ui-designer's backend
request for the sheet's sections and the Linked objects section, plus two
low findings of the U12 re-review).
Amended 2026-12-04 after review (tests only): the first run landed §1–§8 in
d32cf09; the reviewer asked for tests §8 l–n, which a second implementer run
adds (see "Second run" just below). No model, text or fixture change.
Project: dbmanager   Depends on: dbmanager U12 (landed, f973097), M19 and
M20 (landed on the branch: the link-field picker, `relation_link_fields`).
**Before U15** (it needs §1 and §2 below) **and U16** (it needs §3–§6). No
view file: it may run while no dbmanager UI task is running, or beside one
(see "Shared checkout").

## Second run (after review, tests only)

§1–§7 and §8 a–k landed in d32cf09; the code they describe is now in
`model.rs`, `text.rs`, `draft.rs` and `fixtures.rs`. This run adds **only**
§8 l, m and n below, in `crates/filemanager/src/tools/dbmanager/tests.rs`,
in the existing `// ---- M21: sections, linked objects, reload notices ----`
section. Change no other file: not `model.rs`, `text.rs`, `draft.rs` or
`fixtures.rs`. If a new test fails because the model does not do what §4
says, report it with the output; do not change the model and do not weaken
the test. The rest of this plan is the context the tests check against.

## Goal

Give the views what the two sheet redesigns need, without changing any view:

1. `LinkCounts.to_update` and the sections copy (U15);
2. the save bar's jump-link copy, the Linked objects model (which
   many-to-many relations are hidden, viewing or editing; the link editor's
   open state; Add link to…'s list; a viewing group's list of linked
   objects), its copy and a read-only-relation fixture (U16);
3. two reload-notice fixes: a model accessor for the kind of config-reload
   notice, and dropping the plain reload notice when the config fails closed.

## Context

### What the sheet will look like (so the API makes sense)

The object sheet becomes two sections: **Fields** (the object's own values,
with a chip "1 edited" when fields changed) and **Linked objects**. Linked
objects holds one group per many-to-many relation that is shown, then one per
reverse relation (today's Referenced by). A many-to-many relation is in one
of three states, decided by the model, drawn by the view:

| The relation | Group | Listed in Add link to… |
| --- | --- | --- |
| its editor is open (the user opened it, or it holds a staged change or a link conflict) | **Editing** (today's checklist, in place, with a Done button) | no |
| saved links > 0 (the count the object was read with) | **Viewing** (a closed disclosure "Genres · 3 linked"; opened, its linked objects as followable links, 25 at a time) | no |
| no saved links, editable here (relation not read-only, the sheet has a draft) | hidden | **yes** |
| no saved links, read-only relation, or a sheet with no draft | hidden | no |

"Saved links" is the count from the object's last read, so a group never
appears or vanishes as pages load or rows are ticked. An open editor stays
open across Save (of an existing object), Discard changes, a config reload
and a database Reload; it closes only by Done (refused while the relation
has a staged change or a link conflict), or when the sheet shows another
object, a new create form, or the object just created. The save bar will
read "3 unsaved changes · Fields 1 · Genres 2", where Fields counts changed
fields and a relation counts its adds, removals and edits, and the parts sum
to `dirty_count()`.

### The code this builds on (all in `crates/filemanager/src/tools/dbmanager/`)

- `model.rs`:
  - `LinkCounts { linked: u64, to_add: usize, to_remove: usize }` (~line 287)
    with `line()` over `text::link_counts`; `DbmanagerModel::link_counts`
    (~2794) fills it from the page's `linked_total` (else the object's count)
    and `draft.links().counts(relation)`.
  - `FocusHint` (~115): a pub enum the view reads once with
    `take_focus_hint`. The view (`view/mod.rs` `follow_focus_hint`,
    `apply_pane_hint`) handles named variants and leaves any other one
    pending, so adding variants does not break it.
  - `RefList` (~168) and the Referenced by methods `referenced_by`,
    `open_referenced_by`, `close_referenced_by`, `show_more_referenced_by`,
    `retry_referenced_by`, `read_refs_page`, `fetch_refs`, `refs_done`
    (~1433–1590): the pattern the viewing list copies.
  - `M2mState` (~181), `m2ms: HashMap<String, M2mState>`, `init_m2m`
    (~1396), `set_m2m_query`, `fetch_m2m`, `m2m_done` (~1600–1677).
  - `enter` (~1196) clears `refs`, `m2ms`, the draft and the rest on every
    place change, **and on a database Reload of the same place**:
    `command_done`'s `Outcome::Reloaded` (unchanged database) branch calls
    `self.enter(false, cx)` (~995).
  - `apply_view(table, view, keep_m2m, cx)` (~1364): callers are
    `object_done` (keep false: a fresh read), `saved` (keep `!created`), the
    conflict panel's take-theirs (~2429, keep true), `recheck_object`'s clean
    path (~2628, keep true) and the delete conflict path (~3237, keep true).
  - `saved` (~2311): on Create it rewrites the history entry to the new
    object and calls `apply_view(.., false, ..)` (no `enter`).
  - `editable_relation` (~2637: refuses while `write_in_progress` or a
    delete dialog, then `relation_link_fields`) and `relation_link_fields`
    (place is Object/New, a draft exists, the relation is on the shown
    table and `mode != RelationMode::ReadOnly`).
  - `toggle_link` (~2694), `edit_link_field` (~2714), `open_link_picker`
    (~2110), `link_conflict(relation)`, `staged_rows`, `dirty_count` (~1697).
  - `Notice` (~190) and `config_reloaded_notice()` (~3421): the copy of a
    `ConfigReloaded { dropped }`, `ConfigChangedWhileEditing { dropped }` or
    `ConfigReloadedGone { label }` notice.
  - `snapshot_arrived` (~790), `command_done` (~957; sets `self.snapshot`
    directly at ~992), `recheck_done` (~2510; sets the reload notice at the
    end), `config_file_changed` (~3340, `pub(super)`), `escape` (~1851:
    cancels a pending leave, else dismisses the notice).
- `draft.rs`: `StagedLinks::counts(relation) -> (usize, usize)` (~1087,
  adds and removes), `LinkStage { Add, Update, Remove }`,
  `Draft::dirty_count()` = changed fields + `links.count()`,
  `Draft::changed_columns()`.
- `text.rs`: `link_counts(linked, to_add, to_remove)` (~356); `LINK_EDITED`
  = "Edited" and `LINK_NOT_SAVED_YET` = "Not saved yet" (~347); `EDITED` =
  `LINK_EDITED` (~770) and `NOT_SAVED_YET` = `LINK_NOT_SAVED_YET` (~892),
  aliases; `REFERENCED_BY` (~604); `NOTHING_LINKED_YET` (~906);
  `unsaved_count(n)` (~849) over the private `count(n, one, many)` (~498);
  `CONFIG_RELOADED` (~295).
- `fixtures.rs`: `FixtureEnv::edit_config_book_read_only` (~264) is the
  pattern for the new fixture; `EXAMPLE_CONFIG` holds
  `[many_to_many.book_genre]\n` (`examples/dbmanager/example.toml`).
- `tests.rs`: helpers `started`, `start`, `loaded`, `idle`, `act`, `read`,
  `hint`, `open_book`, `type_in`, `save_and_idle`, `rowid`, `snapshot`;
  under `// ---- many-to-many staging ----` the constants `GENRES`
  (`"m2m:book_genre"`) and `CONTRIB` (`"m2m:contribution"`), `gk(code)`
  (a genre key), `toggle`, `edit_link`; the copy tests in `mod copy_m12f`
  (`copy_editor_strings` asserts the two aliases).
- `crates/fm-dbmanager`: `ObjectView.many_to_many: Vec<RelationCount
  { relation, count }>`, `TableView.many_to_many: Vec<M2mView { relation,
  other_table, heading, mode, link_fields }>`, `M2mQuery { search, offset,
  limit, linked_only, only }`, `M2mPage { items: Vec<M2mOption { key,
  label, .. }>, total, linked_total, offset }`, `ObjectSummary { key,
  label }`. The backend's `m2m_options(table, key: Option<&ObjectKey>,
  relation, &M2mQuery)` already serves everything here; no domain change.

Example data (`examples/dbmanager/schema.sql`), as the tests use it:
book 1 has Genres Fiction and Contributors author 2; book 2 has Genres
Fiction and History and Contributors author 3; book 3 Sci-Fi and author 1;
book 4 ("A Short Winter") has no link in either relation; book 5
("Lanterns") has Genres Poetry and no contributors. `started` opens on the
**author** table, not Books; `open_book` chooses Books first.

### The U12 re-review findings (low, not blocking)

- (a) `view/banners.rs:136-139` tells the plain reload notice from one that
  dropped edits by comparing `config_reloaded_notice()` with
  `text::CONFIG_RELOADED`: the view keys on display text.
- (b) When a reload ends fail-closed, the view hides the plain reload
  notice (the fail-closed banner replaces it), but the model keeps it, so
  the next Escape (`escape` → `dismiss_notice`) dismisses a notice the user
  cannot see.

### Rules that bind this task

- Rust is `cargo fmt` clean and passes clippy with `pedantic`,
  `-D warnings`; silence only with a scoped
  `#[expect(clippy::<lint>, reason = "...")]`, never a crate-wide `allow`.
- **The boundary.** Views use the domain's types through the tool's model;
  there is no mirror. The public API of `model.rs` and `text.rs` is the
  boundary with the ui-implementer: this task adds to it (listed below) and
  changes one signature (`text::link_counts`, whose only caller is
  `LinkCounts::line`) and three strings (below). No view file changes; the
  current view keeps building and its tests keep passing.
- No blocking I/O on the UI thread: the viewing list reads through the
  model's `request` (the `Worker`), like Referenced by.
- Copy lives in `text.rs` only; each new or changed string has a line in a
  copy test. The view never builds a sentence.
- Tests that touch the filesystem run in a temp dir: `FixtureEnv` owns one.
  Never a real path; write configs only to `env.config`.
- **Shared checkout.** A ui-implementer may be editing
  `crates/filemanager/src/tools/dbmanager/view/` in the same working tree.
  Do not touch any file under `view/` (including `view/tests.rs` and
  `view/tests/`). If a build or test fails in a `view/` file, that is the
  other run's work in progress: wait and re-run, do not fix it. Format only
  your own files (`rustfmt --edition 2021 <file>…`), not with
  `cargo fmt --all`; `cargo fmt --all --check` is still the acceptance
  check. Commit only your paths with `git commit -m "…" -- <path>…`; never
  `git commit -a`, `git add -A` or `git add .`.

## Work

### §1. `LinkCounts.to_update` (U15)

- `StagedLinks::counts(relation)` returns `(usize, usize, usize)`: adds,
  removals, updates (`LinkStage::Update`), in that order; doc comment says
  so.
- `LinkCounts` gains `pub to_update: usize` (doc: staged edits of existing
  links' fields); `link_counts` fills it.
- `LinkCounts::line()` = `text::link_counts(linked, to_add, to_remove,
  to_update)`: "2 linked · 2 to add · 1 to remove · 1 edited" (non-zero
  parts only).
- By construction, for the shown table's relations,
  `changed_columns().len() + Σ (to_add + to_remove + to_update) ==
  dirty_count()`; a model test proves it (§7 a).

### §2. Sections copy (U15), in `text.rs`

Add (a new `// U15–U16: sheet sections and linked objects (M21)` block, or
next to the existing many-to-many strings; doc comment on each fn):

- `pub const FIELDS_HEADING: &str = "Fields";`
- `pub fn linked_count(linked: u64) -> String` → "3 linked" (also
  "1 linked", "0 linked": no plural form).
- `pub fn link_changes(to_add: usize, to_remove: usize, to_update: usize) -> Option<String>`
  → the non-zero parts "{n} to add", "{n} to remove", "{n} edited", in that
  order, joined by " \u{b7} "; `None` when all are 0.
- `link_counts` gains the fourth parameter `to_update: usize` and becomes
  `linked_count(linked)` followed, when `link_changes` is `Some(c)`, by
  " \u{b7} " and `c`.
- `pub fn edited_count(n: usize) -> String` → "1 edited", "3 edited".
- `pub fn off_page_heading(n: usize) -> String` → "Unsaved changes not shown below (2)".
- `pub fn was_value(old: &str) -> String` → "Was: translator".
- `pub fn undo_add_tooltip(label: &str) -> String` → "Undo adding Fantasy";
  `pub fn undo_remove_tooltip(label: &str) -> String` → "Undo removing Fantasy";
  `pub fn undo_edit_tooltip(label: &str) -> String` → "Undo the edits to Fantasy\u{2019}s link".
- `LINK_EDITED` becomes `"Link edited"`. `EDITED` stops aliasing it and is
  its own literal `"Edited"` (drop the "one source" comment).
  `NOT_SAVED_YET` stops aliasing `LINK_NOT_SAVED_YET` and is its own
  literal `"Not saved yet"`. `LINK_NOT_SAVED_YET` stays (the current
  checklist view uses it); doc comment: "Removed once U15 lands (the
  off-page group uses `off_page_heading`)."

The current view's staged-update tag reads "Link edited" from this task
on; that is intended (U15 builds on it).

### §3. Save bar copy (U16)

- `pub const SAVE_BAR_SEPARATOR: &str = "\u{b7}";` (the middle dot alone;
  the view spaces it).
- `pub fn section_changes(section: &str, n: usize) -> String` → "Fields 1", "Genres 2".
- `pub fn go_to_section_tooltip(section: &str, n: usize) -> String` →
  "Go to Fields (1 unsaved change)", "Go to Genres (2 unsaved changes)"
  (the parenthesis is `unsaved_count(n)`).
- `pub fn unsaved_summary(total: usize, parts: &[(String, usize)]) -> String`
  → "3 unsaved changes · Fields 1 · Genres 2": `unsaved_count(total)`, then
  for each part " \u{b7} " and `section_changes(name, n)`;
  `unsaved_count(total)` alone when `parts` is empty.

### §4. The Linked objects model (U16), in `model.rs`

New private state on `DbmanagerModel` (initialised empty in `new`):

- `link_editors: HashSet<String>` — the relations whose editor the user
  opened (or staged in). **Decision (planner):** a model-level set rather
  than a field in `M2mState`, because `enter` clears `m2ms` on a database
  Reload, and the editor must survive that.
- `linked: HashMap<String, RefList>` — the viewing lists.
- `reopen_linked: Vec<String>` — the viewing lists open before a database
  Reload, re-opened when the object arrives.

Public items (doc comment on each, `#[must_use]` on the readers):

1. `pub fn saved_link_count(&self, relation: &str) -> Option<u64>`: the
   relation's `count` in the loaded object's `ObjectView.many_to_many`
   (`Place::Object` and `ObjectLoad::Loaded`); `None` on the create form,
   with no loaded object, or for a relation the object does not list. It
   changes only when the object is read again (save, reload, conflict
   take-theirs), never with staging or page reads.
2. `pub fn link_editor_open(&self, relation: &str) -> bool`: the relation is
   in the shown table's `TableView.many_to_many` and **any** of:
   `link_editors` contains it **and** `relation_link_fields(relation)` is
   `Some` (editable now: a draft, not read-only; no write guard, so the
   editor stays open while saving); the draft has a staged change in it
   (`draft.links().for_relation(relation).next().is_some()`); or
   `link_conflict(relation)` is `Some`.
3. `pub enum LinkGroup { Hidden, Viewing, Editing }` (`Clone, Copy, Debug,
   PartialEq, Eq`) and `pub fn link_group(&self, relation: &str) ->
   LinkGroup`: `Editing` when `link_editor_open`; else `Viewing` when
   `saved_link_count(relation)` is `Some(n)` with `n > 0`; else `Hidden`.
4. `pub fn open_link_editor(&mut self, relation: &str, cx)`: does nothing
   unless `editable_relation(relation)` is `Some` (so: a draft, an editable
   relation, no save running, no delete dialog). Inserts `relation` into
   `link_editors`. When `saved_link_count` is `None` or `Some(0)` and the
   relation's `M2mState` has a search, `linked_only` on, or an offset, it
   calls `set_m2m_query(relation, "", false, 0, cx)` (opened from Add
   link to…, the page lists every object that can be linked). Sets
   `focus_hint = Some(FocusHint::LinkEditor { relation })` (also when it
   was already open), then `cx.notify()`.
5. `pub fn close_link_editor(&mut self, relation: &str, cx)`: does nothing
   while `write_in_progress`, while the relation has a staged change or a
   link conflict, or when `link_editors` does not contain it. Else removes
   it, sets `focus_hint = Some(FocusHint::LinkGroup { relation })`,
   `cx.notify()`.
6. `toggle_link`, `edit_link_field` and `open_link_picker` insert the
   relation into `link_editors` once they pass their guards (so a relation
   staged by any route is open, and stays open after Undo until Done).
7. `pub fn addable_relations(&self) -> Vec<&M2mView>`: the shown table's
   (`Place::Object` or `Place::New`) `many_to_many` entries, in that order,
   with `mode != RelationMode::ReadOnly`, `link_group == Hidden`, and only
   when `self.draft` is `Some`. Not filtered by `write_in_progress` (the
   view disables its trigger while saving). Empty on other places.
8. `FocusHint::LinkEditor { relation: String }` (focus the editor's search,
   else the group's heading) and `FocusHint::LinkGroup { relation: String }`
   (focus the group's toggle, or Add link to… when the relation hid). The
   view resolves them; doc comments say what each names.
9. The viewing list, a twin of Referenced by's, items as `ObjectSummary`
   (key and label) in a `RefList`:
   - `pub fn linked_list(&self, relation: &str) -> Option<&RefList>`: `None`
     until opened.
   - `pub fn open_linked(&mut self, relation: &str, cx)`: does nothing unless
     `Place::Object` with a loaded object, the relation is in the table's
     `many_to_many`, and `saved_link_count` is `Some(n > 0)`. Inserts
     `RefList { open: true, .. }` and reads offset 0.
   - `pub fn close_linked(&mut self, relation: &str, cx)`: removes it.
   - `pub fn show_more_linked(&mut self, relation: &str, cx)`: appends the
     next page when open, not loading and `items.len() < total`.
   - `pub fn retry_linked(&mut self, relation: &str, cx)`: when open, not
     loading and with an error, reads offset `items.len()`.
   - The read: `m2m_options(table, Some(&key), relation, &M2mQuery {
     search: None, offset, limit: PAGE_SIZE, linked_only: true, only: None
     })` through `self.request`, with a per-list `seq` like `fetch_refs`.
     On success: items mapped to `ObjectSummary { key, label }`, replacing
     on offset 0, appending otherwise; `total = page.total`; `error = None`.
     On failure: `error = Some(..)` (`db_view_error` for a backend error,
     `JobPanicked.into()` for a panic), items kept. `loading` as
     `RefList`'s.
   - Read-only relations and sheets without a draft have viewing lists too.

Lifecycle (the rules the ui-designer set; implement exactly these):

- `enter` clears `link_editors`, `linked` and `reopen_linked` (every place
  change: another object, a table, a new create form, another database).
- `command_done`, `Outcome::Reloaded` with the same database (the branch
  that calls `self.enter(false, cx)`): before `enter`, take `link_editors`
  and the names of the open `linked` lists; after `enter`, put
  `link_editors` back and store the names in `reopen_linked`.
- `apply_view`: after `init_m2m`,
  - when `keep_m2m` is false: clear `linked`, then for each name taken from
    `reopen_linked` whose `saved_link_count` is now `> 0`, `open_linked`;
  - when `keep_m2m` is true (save of an existing object, config re-check,
    conflict take-theirs, delete conflict): drop the `linked` lists whose
    relation is gone from the table or whose `saved_link_count` is now 0;
    re-read every remaining open list from offset 0 (items stay until the
    answer replaces them).
- `saved` with `created == true` clears `link_editors` (after Create the
  new object starts with its editors closed).
- Discard changes, `undo_link`, a config reload (`recheck_*`) and a save of
  an existing object leave `link_editors` alone.
- `init_m2m` and the checklist read (`fetch_m2m`) are unchanged: every
  relation's first page is still read when an object opens; a hidden
  relation's page is just not drawn.

### §5. Linked objects copy (U16)

- `pub const LINKED_OBJECTS_HEADING: &str = "Linked objects";`
- `pub const LINKED_OBJECTS_NOTE: &str = "Objects connected to this one. Open one to go to it.";`
- `pub const LINKED_OBJECTS_NOTE_VIA: &str = "Objects connected to this one. Open one to go to it. A group \u{201c}via\u{201d} a field is changed on the other object\u{2019}s sheet.";`
- `pub const ADD_LINK_TO: &str = "Add link to\u{2026}";`
- `pub const ADD_LINK_TOOLTIP: &str = "Pick a list with no links yet to add its first link";`
- `pub fn m2m_group_title(heading: &str, linked: u64) -> String` →
  "Genres · 3 linked" (`heading`, " \u{b7} ", `linked_count(linked)`).
- `pub const EDIT_LINKS: &str = "Edit links";`
- `pub fn edit_links_tooltip(heading: &str) -> String` → "Add, remove or change Genres links".
- `pub const LINKS_DONE: &str = "Done";`
- `pub fn links_done_tooltip(heading: &str) -> String` → "Close the Genres list".
- `pub fn links_done_blocked(heading: &str) -> String` → "Save or undo the Genres changes first".
- `REFERENCED_BY` stays (the current view and a view test use it); doc
  comment: "Removed once U16 lands." `NOTHING_LINKED_YET` is reused as is.

### §6. Fixture (U16), in `fixtures.rs`

`pub fn edit_config_genres_read_only(&self)` on `FixtureEnv`, shaped like
`edit_config_book_read_only`: `EXAMPLE_CONFIG.replacen(
"[many_to_many.book_genre]\n", "[many_to_many.book_genre]\nmode = \"read-only\"\n", 1)`,
`assert_ne!` against `EXAMPLE_CONFIG` ("the example config has the
relation"), write to `self.config`. Doc: Genres becomes read-only from both
sides (book 1 then has a read-only Genres relation with Fiction linked;
book 4 a read-only one with none); `# Panics` if the config cannot be
written; call it before the model starts, or follow it with
`config_file_changed` (not `inject_file_changed`, which rewrites the config
its own way).

### §7. The reload-notice fixes (U12 re-review)

(a) **Accessor.** In `model.rs`:

```rust
/// Which config-reload notice is up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigReloadKind {
    /// "The config was reloaded." and nothing else.
    Plain,
    /// The reload removed edits that no longer apply (listed).
    DroppedEdits,
    /// A save was refused because the config changed; nothing was saved.
    ChangedWhileEditing,
    /// The reload found the edited object gone.
    ObjectGone,
}

pub fn config_reload_kind(&self) -> Option<ConfigReloadKind>
```

`Plain` is `Notice::ConfigReloaded { dropped }` with `dropped` empty;
`DroppedEdits` the same with names; `ChangedWhileEditing` any
`ConfigChangedWhileEditing`; `ObjectGone` `ConfigReloadedGone`; `None` for
any other notice or none. `config_reloaded_notice()` stays as it is.

(b) **Fail-closed drops the plain notice.** A private
`fn drop_hidden_reload_notice(&mut self)`: when the model's snapshot fails
closed (`config_fail_closed.is_some() || config.status ==
ConfigStatus::FailClosed`, the same test `view/banners.rs` uses) and the
notice is `ConfigReloaded` with no dropped names, set `self.notice = None`.
Notices that report dropped or discarded changes, or a gone object, stay.
Call it at the end of `snapshot_arrived`, in `command_done` right after it
assigns `self.snapshot`, and at the end of `recheck_done` after it sets the
notice (before `cx.notify()`). Doc comment: the fail-closed banner replaces
that notice, so the model drops it and Escape never dismisses a notice the
user cannot see.

### §8. Tests

In `crates/filemanager/src/tools/dbmanager/tests.rs`, in a new section
`// ---- M21: sections, linked objects, reload notices ----` (put new `use`
items in the top-of-file `use super::model::{…}` group). Use `started`,
`open_book`, `toggle`, `edit_link`, `type_in`, `save_and_idle`, `hint`,
`gk`, `rowid`, `GENRES`, `CONTRIB`.

a. `link_counts_and_changed_fields_sum_to_dirty_count`: `started`,
   `open_book(.., 2)`; `type_in(.., "title", "Changed")`; toggle
   `gk("poetry")` (add) and `gk("fiction")` (remove) in GENRES;
   `edit_link(.., CONTRIB, &rowid(3), "position", "5")` (an update).
   Assert `link_counts(GENRES)` is `{ linked: 2, to_add: 1, to_remove: 1,
   to_update: 0 }`, `link_counts(CONTRIB)` has `to_update == 1`,
   `link_counts(CONTRIB).line() == "1 linked \u{b7} 1 edited"`, and
   `draft.changed_columns().len()` plus the sum of `to_add + to_remove +
   to_update` over `table_view("book").many_to_many` equals
   `dirty_count()` (4).
b. `saved_link_count_changes_only_with_a_read`: book 2 → `Some(2)` for
   GENRES; after a toggle and a `set_m2m_query(GENRES, "", true, 0)` + idle
   still `Some(2)`; after `save_and_idle` with one add staged, `Some(3)`.
   On `new_object("book")` → `None`.
c. `link_groups_hide_view_and_edit`: book 4 → both relations `Hidden`,
   `addable_relations()` relation names equal the table's `many_to_many`
   order (both). Book 5 → GENRES `Viewing`, CONTRIB `Hidden`, addable is
   `[CONTRIB]`. `open_link_editor(CONTRIB)` → `Editing`, `hint ==
   Some(FocusHint::LinkEditor { relation: CONTRIB })`, addable empty, and
   the CONTRIB `M2mState` has `linked_only == false`, empty search, offset
   0. `close_link_editor(CONTRIB)` → `Hidden`, `hint == Some(LinkGroup {
   CONTRIB })`.
d. `link_editor_stays_open_while_changed_and_across_save_and_discard`: book
   5, `open_link_editor(CONTRIB)`, toggle `rowid(1)` (add) →
   `close_link_editor` refused (still `Editing`, no `LinkGroup` hint);
   `discard` → still `Editing` (flag kept); toggle `rowid(1)` again,
   `save_and_idle` → `saved_link_count(CONTRIB) == Some(1)`, still
   `Editing`; `close_link_editor` → `Viewing`.
e. `staging_opens_the_editor`: book 4, toggle `gk("fiction")` →
   `link_editor_open(GENRES)`; `undo_link` → still open; `open_book` of
   another book and back to 4 → `Hidden` (a place change closes it).
f. `editor_survives_reload_and_closes_after_create`: book 5,
   `open_link_editor(CONTRIB)`; `reload` + idle → `Editing`. `new_object
   ("book")` → no relation `Editing` (place change); `open_link_editor
   (GENRES)` on the form → `Editing`; fill the required fields as the
   existing create tests do, toggle a genre, save → on the created object
   GENRES is `Viewing` (count 1), not `Editing`.
g. `linked_list_pages_like_referenced_by`: book 2, `open_linked(GENRES)` +
   idle → items labelled Fiction and History (in the order the session
   returns), `total == 2`, `open`; `close_linked` → `None`;
   `open_linked(CONTRIB)` on book 4 (count 0) → `None`; on the create form
   → `None`. Reopen on book 2, stage and save an add of Poetry → the list
   is read again from offset 0 (3 items). It also tests the guards
   (`show_more_linked` and `retry_linked` are no-ops when closed or when
   everything is loaded); their real paths are §8 l and n (landed in
   d32cf09 as written; keep it).
h. `read_only_relation_views_but_never_edits`: `loaded()`,
   `env.edit_config_genres_read_only()`, then `start` + idle. Book 1:
   GENRES `Viewing`; `open_link_editor(GENRES)` → not open, no hint;
   `open_linked(GENRES)` lists Fiction. Book 4: GENRES `Hidden`, not in
   `addable_relations()`; CONTRIB is.
i. `fail_closed_reload_drops_the_plain_notice`: `started`, `open_book(..,
   1)`; `inject_file_changed` + idle → `config_reload_kind() ==
   Some(Plain)`. Write `"this = [is not a config"` to `env.config`;
   `config_file_changed` + idle → `snapshot.config_fail_closed.is_some()`,
   `notice()` is `None`, `config_reload_kind()` is `None`; `escape` leaves
   it `None`.
j. `fail_closed_reload_keeps_dropped_edits_notice`: `started`,
   `open_book(.., 1)`, `type_in(.., "title", "Changed")`; write the broken
   config; `config_file_changed` + idle → fail closed,
   `config_reload_kind() == Some(DroppedEdits)` and the notice copy names
   the title field. (If the fail-closed re-check takes another branch and
   no names are dropped, report it with the notice you got; do not weaken
   the test to pass.)
k. `config_reload_kind_for_each_notice`: `Plain` and `DroppedEdits` from
   the existing reload paths (`inject_file_changed` clean, and with
   `pages` typed, as `reload_drops_edits_that_no_longer_apply` does);
   `ObjectGone` and `ChangedWhileEditing` where existing tests already
   produce them (search for `ConfigReloadedGone` and
   `ConfigChangedWhileEditing` in `tests.rs`): add one assertion to each
   such test rather than a new scenario.

Added after review (second run; tests only):

l. **(required) The viewing list's own error, and retry.** The failure
   path of the private `linked_done` and `retry_linked`, as Referenced by's
   `refby_failure_is_on_the_ref_list`, `refby_retry_clears_error` and
   `refby_panic_is_unexpected_on_the_ref_list` do it (in the
   `// ---- referenced by: its own error ----` section). Use the existing
   `Flaky` backend (struct ~line 811: `fail_m2m` returns a `Busy`
   `DbmanagerError` from `m2m_options`, `panic_m2m` panics in it) through
   the existing `m2m_flaky(cx)` helper (~4430; returns the model on the
   Books table and the fail and panic flags) and `set_fail`. Both flags
   also fail the checklist read every object open makes (`fetch_m2m`), so
   **set a flag only after the object has opened**.
   - `linked_failure_is_on_the_linked_list`: `m2m_flaky`;
     `open_object(.., "book", 2)`; `set_fail(&fail, true)`; note
     `error_generation`, drain `hint`; `open_linked(GENRES)` + idle → the
     list is `Some`, `open`, not `loading`, items empty, its `error`
     matches `Some(ViewError::Dbmanager { ref error, .. })` with
     `error.kind == DbmanagerErrorKind::Busy` (as
     `m2m_failure_is_on_the_m2m_state` matches it); `m.error()` is `None`
     (no banner); `error_generation` unchanged; `hint` is not
     `Some(FocusHint::ErrorBanner)`.
   - `linked_retry_clears_error`: as above to the error; then
     `set_fail(&fail, false)`; `retry_linked(GENRES)` → right after the
     call (before idle) the list's `error` is `None` and it is `loading`
     (if the model clears the error only when the answer arrives, report
     it: `retry_referenced_by` clears it when the read starts); idle → 2
     items (labels Fiction and History, any order), `total == 2`, no error.
   - `linked_panic_is_unexpected_on_the_linked_list`: `m2m_flaky`, book 2
     open, then `panic.store(true, SeqCst)`; `open_linked(GENRES)` + idle →
     the list's `error` matches `Some(ViewError::Unexpected { .. })`;
     `m.error()` is `None`; `error_generation` unchanged.
m. **(required) An open viewing list reopens after a database Reload.**
   §4's lifecycle (the stash in `command_done`'s `Outcome::Reloaded`
   same-database branch, taken before `enter` into `reopen_linked` and
   consumed by `apply_view` with `keep_m2m == false`) had no test.
   `linked_list_reopens_after_reload`: `started`, `open_book(.., 2)`,
   `open_linked(GENRES)` + idle; `act(.., DbmanagerModel::reload)` + idle
   (as `editor_survives_reload_and_closes_after_create` does) →
   `linked_list(GENRES)` is `Some`, `open`, not `loading`, no error, 2
   items. Also, in the same test or a second one: a closed list stays
   closed across a Reload (`linked_list(CONTRIB)` is `None` after it,
   never opened). Optional, include it if the data allows without a new
   fixture: a list whose relation's saved count dropped to 0 does not
   reopen — open GENRES on book 5 (Poetry only), then
   `env.exec("DELETE FROM book_genre WHERE book_id = 5;")` before the
   reload → after reload + idle, `saved_link_count(GENRES) == Some(0)`,
   `linked_list(GENRES)` is `None`, `link_group(GENRES) == Hidden`. (If
   the reload reports the database changed and leaves the place instead,
   assert what you get only if it still proves "not reopened"; otherwise
   drop this optional part and say why in your report.)
n. **(recommended; include it) Show more pages, and a failed Show more
   keeps its items.** Seed more than `PAGE_SIZE` (25) genres linked to one
   book with `env.exec` before the model starts, as `refs_probe` seeds
   books (~4195–4205): e.g. 30 rows
   `INSERT INTO genre (code, name) VALUES ('extra-{i:02}', 'Extra {i:02}');
   INSERT INTO book_genre (book_id, genre_code) VALUES (4, 'extra-{i:02}');`
   (book 4 has no genre, so its total is exactly 30). `m2m_flaky` does not
   return the env and seeds nothing, so add a sibling helper (e.g.
   `linked_flaky(cx) -> (Entity<DbmanagerModel>, FailFlag, FixtureEnv)`)
   that seeds, builds the same `Flaky` with `fail_m2m` set to its flag,
   `start_boxed`, idle, and opens book 4 with `open_object`; leave
   `m2m_flaky` and its callers as they are.
   - `show_more_linked_appends_the_next_page`: `open_linked(GENRES)` + idle
     → `PAGE_SIZE` items, `total == 30`; `show_more_linked(GENRES)` + idle
     → 30 items, the first `PAGE_SIZE` keys unchanged and in the same
     order (append from offset 25, not a replace), no duplicate keys;
     `show_more_linked` again → nothing starts (not `loading`).
   - `linked_show_more_failure_keeps_items`: open + idle (25);
     `set_fail(true)`; `show_more_linked` + idle → still 25 items, `error`
     is `Some`, `m.error()` is `None`; `set_fail(false)`; `retry_linked` +
     idle → 30 items, no error (retry reads from `items.len()`).

Copy tests (a new `mod copy_m21` beside `mod copy_m12f`, plain `#[test]`s),
one assertion per item of §2, §3 and §5 with the exact strings given there,
including: `linked_count(1) == "1 linked"`; `link_changes(0, 0, 0) ==
None`, `link_changes(2, 1, 1) == Some("2 to add \u{b7} 1 to remove \u{b7}
1 edited")`, `link_changes(0, 0, 3) == Some("3 edited")`;
`link_counts(3, 0, 0, 0) == "3 linked"` and `link_counts(2, 2, 1, 1) ==
"2 linked \u{b7} 2 to add \u{b7} 1 to remove \u{b7} 1 edited"`;
`unsaved_summary(3, &[])` == "3 unsaved changes" and with
`[("Fields", 1), ("Genres", 2)]` == "3 unsaved changes \u{b7} Fields 1
\u{b7} Genres 2"; `go_to_section_tooltip` singular and plural;
`LINKED_OBJECTS_NOTE_VIA` with its curly quotes and apostrophe;
`ADD_LINK_TO` with its ellipsis. In `copy_editor_strings`, replace the two
alias assertions with `EDITED == "Edited"`, `LINK_EDITED == "Link edited"`,
`NOT_SAVED_YET == "Not saved yet"`, `LINK_NOT_SAVED_YET == "Not saved yet"`.

Existing tests must pass unchanged except the alias lines above and the
one-assertion additions of §8 k. In particular `counts_line_reflects_staging`
(its lines have no update), every `link_*` and `delete_*` test, and the
config watcher tests. If one fails, report it with the output rather than
changing its expectation.

### §9. Docs

None in this task. **Decision (planner):** `docs/dbmanager-config.md`
describes what the config controls ("Where the checklist appears": which
side shows a relation, and when it is editable), and that is unchanged;
how the sheet draws a relation changes only when U16 lands, so writing it
now would document a view that does not exist. The user manual has no
Database Manager chapter yet. Both are gpui-migration M13's (docs) to
write against the landed views; no doc outside `docs/plans/` quotes a
string this task adds or changes.

## Files

Second run: edit `crates/filemanager/src/tools/dbmanager/tests.rs` only.

First run (landed, d32cf09): edit: `crates/filemanager/src/tools/dbmanager/model.rs`, `draft.rs`,
`text.rs`, `fixtures.rs`, `tests.rs`.

Do not touch: anything under `crates/filemanager/src/tools/dbmanager/view/`,
`backend.rs`, `mod.rs`, `crates/fm-dbmanager`, other tools, `crates/fm-ui`,
`crates/fm-shoot`, `docs/`, `CLAUDE.md`, `DESIGN.md`, `PRODUCT.md`.

## Acceptance criteria

- Every public item of §1–§7 exists with the names and signatures given;
  `text::link_counts` takes four arguments; no other public item is
  renamed or removed (`LINK_NOT_SAVED_YET`, `REFERENCED_BY`,
  `config_reloaded_notice` stay).
- `LinkCounts.to_update` counts staged `Update`s; the sum of §1 holds.
- `link_group`, `link_editor_open`, `addable_relations`,
  `saved_link_count` follow the table and lifecycle of §4 exactly.
- The viewing list reads through the worker with `linked_only: true`,
  never on the create form.
- After a reload that fails closed, a plain `ConfigReloaded` notice is
  gone from the model; any other notice stays.
- The tests of §8 (a–k from the first run; l, m and n from the second)
  exist and pass; existing tests pass (with only the
  changes §8 allows).
- `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`;
  `cargo clippy -p fm-shoot --all-targets -- -D warnings`;
  `cargo test --workspace`.

## Tests proving completion

§8 a–n and `mod copy_m21`, plus the whole existing
`tools::dbmanager::tests` and `tools::dbmanager::view::tests` modules:
`cargo test -p filemanager tools::dbmanager`, then `cargo test --workspace`.

## Compatibility and regressions

- The current view (U12) changes in two visible ways only: a checklist's
  counts line now names staged edits ("· 1 edited"), and a staged update's
  tag reads "Link edited". No view test asserts either literal.
- `FocusHint` gains two variants; the current view never receives them
  (nothing it calls sets them) and leaves unknown hints pending.
- The plain reload notice no longer exists in the model after a
  fail-closed reload; `view/tests/keys.rs`
  `reload_to_fail_closed_replaces_the_notice_with_the_banner` asserts the
  notice is not drawn, which still holds.
- `link_editors` is set by `toggle_link`, `edit_link_field` and
  `open_link_picker` from now on; nothing reads it until U16.

## Out of scope

- Any view change (U15, U16), including switching `view/banners.rs` to
  `config_reload_kind` (see Hand-off).
- Removing `LINK_NOT_SAVED_YET` and `REFERENCED_BY`: the planner's next copy
  task, after U15 and U16 land.
- Hiding empty reverse (Referenced by) groups: view-only, from
  `ObjectView.referenced_by` counts, which the view already has.
- Docs (§9).

## Risks

- `cargo test --workspace` compiles the view files a ui-implementer may be
  editing; a red build there is not this task's (see "Shared checkout").
- The Reload stash relies on `command_done`'s unchanged-database branch
  being the only `Reloaded` path that keeps the place; if the code differs
  from the line numbers here, follow the behaviour, not the numbers.
- `TableView.many_to_many` order on the book side is whatever
  `fm-dbmanager` resolves (Genres, then Contributors, today); tests compare
  against the table view, never against a hard-coded order.

## Hand-off

- U15 consumes §1 and §2; U16 consumes §3–§6.
- **(a) The view switch goes to U16.** `view/banners.rs:136-139` should stop
  comparing `config_reloaded_notice()` with `text::CONFIG_RELOADED` and use
  `config_reload_kind() == Some(ConfigReloadKind::Plain)`; with §7 (b) the
  model never holds a plain notice while failed closed, so U16 may also
  drop the `fail_closed && plain_reload` guard entirely. U16's file list
  must gain `view/banners.rs` for it (the ui-designer's edit).
- The ui-implementer of U16 resolves `FocusHint::LinkEditor` and
  `FocusHint::LinkGroup` in `view/mod.rs`.
- **Reviewer's low note (for U16 and the planner; not an M21 defect).**
  After a failed re-read of an open viewing list from offset 0 (the
  `keep_m2m == true` path of `apply_view`: save, config re-check, conflict
  take-theirs), the old items stay and `retry_linked` reads offset
  `items.len()`, so it can append a stale page 2 to page 1 of the old read.
  `retry_referenced_by` behaves the same way today. If it matters, the fix
  (remember the failed read's offset and retry that) belongs to a later
  backend task for both lists together; U16 draws whatever the list holds.
- **For gpui-migration M13 (docs).** `CLAUDE.md`'s line for the dbmanager
  model (`model.rs (DbmanagerModel: places and history, lists, object,
  referenced-by, many-to-many, the draft, picker, save, conflict panel)`) is
  behind: it does not mention the Linked objects state (link editors,
  viewing lists, `LinkGroup`, `addable_relations`) or `ConfigReloadKind`.
  This task does not touch `CLAUDE.md`; M13 updates it.
