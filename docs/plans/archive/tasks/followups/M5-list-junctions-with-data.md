# M5 — Database Manager: list a many-to-many junction that carries data, read-only, with both keys as links

Status: done (archived). Landed in PR #70 (aa15c37, squash-merged to main 2026-12-08). Previous status: approved 2026-12-07 by the user (AskUserQuestion: "Approve (Recommended)").
Project: followups   Depends on: U4 landed and its re-review closed (this
task turns one of the ui-implementer's view tests red, see "Risks"). Runs
before U5 (the Database Manager scenarios), whose first step fixes that
view test, and before M4 (the manual's images).

## Goal

A many-to-many junction whose rows carry data besides the two foreign keys
(the example's `contribution`, with `role` and `position`) is listed in the
Tables list by default, read-only, and each of its objects shows both keys as
followable links. A junction with nothing but its two keys (`book_genre`)
stays unlisted. The docs, the example config and the tests say so.

## Context

### The request

The user, 2026-12-07: "The junction tables should only show the links to the
other tables if they have other data besides the foreign keys." They had
seen, on the main exe, that "the many to many tables with data don't have
the links anymore". Today a junction used as many-to-many is listed only
when its `[tables.<junction>]` entry sets a `mode`. The example config sets
none, so `contribution` is not in the Tables list and its rows, with their
role and position, can only be reached through the two sides' Linked
objects.

### Where the code is today

- `crates/fm-dbmanager/src/model/m2m.rs`: `detect` finds the junctions
  (`Junction { a, b, entry, extra }`; `extra` = the columns that are not the
  two relation columns or a rowid alias). A **detected** junction has no
  such column (`detected()`), so only a **declared** junction
  (`[many_to_many.<name>]`) can carry data. `build` makes the `Relation`s;
  `relation_mode` gives a relation's mode from its entry and
  `defaults.relation_mode`.
- `crates/fm-dbmanager/src/model/resolve.rs`: `table_info` (lines ~69-123)
  decides a table's `TableInfo { mode, listed, read_only_fields,
  warn_read_only }`. For a junction: no entry, a rejected entry, or an entry
  with no `mode` gives `(Editable, listed: false)`; `mode = "hidden"`
  unlisted; `mode = "pickable"` a warning and unlisted; `editable` or
  `read-only` listed in that mode, and `read-only` also sets
  `read_only_fields`, which makes the **link fields** read-only (tested in
  `model/tests.rs`, `m2m_link_field_blocks_adding`: "A junction listed
  read-only does too"). `resolve` builds `viewable` (listed or pickable, not
  hidden) from the infos **before** the fields are resolved:
  `fields.rs::forced_reason` makes a foreign key into a non-viewable table a
  plain read-only field. A table that is not listed gets no
  `ResolvedTable` (`tables[ti] = None`). `reverse_relations` leaves out every
  key from a junction (listed or not). `TableFacts.junction` (with
  `link_data`) is for the delete impact.
- `crates/fm-dbmanager/src/model/fields.rs::resolve_field`: a column's mode
  is `Hidden` exactly when its source is `Source::Narrowed { hidden: true }`,
  or its field entry's `mode` (else `defaults.field_mode`) is `hidden`;
  nothing else makes a field hidden, and nothing makes a hidden field
  visible.
- `crates/fm-dbmanager/src/session/read.rs::link` gives a field's
  `LinkTarget` when the field has a `foreign_key` and its target table has a
  `ResolvedTable`. A listed junction's two key fields are therefore already
  links. **No test asserts it.**
- `crates/fm-dbmanager/src/session/save.rs` refuses a save on a table whose
  mode is not `Editable` (`SessionError::NotEditable`).
- `crates/fm-dbmanager/src/session/delete.rs::shape` treats a key that is a
  junction's relation column as a link group (`Shape::Link`), listed or not;
  `ImpactGroup.links` / `link_data` come from `TableFacts.junction`.
- `crates/fm-dbmanager/src/session/check.rs::units`: every listed table is
  checked as a table (all its visible fields, foreign-key fields included),
  then each **unlisted** junction once, by its visible link fields only.
  `CheckReport.tables` counts both kinds. Rows are named by `name_row`; a
  junction with no label reads `contribution #2, 1` either way.
- The app: `DbmanagerModel::listed_tables` (in
  `crates/filemanager/src/tools/dbmanager/model.rs`) is every `TableView` not
  hidden and not pickable, in schema order; the view draws it as the Tables
  list, with a "Read-only" tag on a read-only table.
  `text::table_read_only_reason` (in `text.rs`) is the sentence the sheet
  header shows under a read-only object's title; today a read-only table
  gives `TABLE_READ_ONLY` = "This table is read-only in the config."

### The decisions (made by the planner; do not reopen them)

**D1. What "other data" is.** A junction *shows data* when at least one of
its columns is all of:

- not one of its two relation columns;
- not a rowid alias (`is_rowid_alias`);
- not a primary-key column (`pk_position.is_some()`): a surrogate id is the
  row's identity, not data;
- not hidden: its field source is not `Narrowed { hidden: true }`, and its
  field entry's `mode` (else `defaults.field_mode`) is not `hidden`.

Generated, blob, untyped and foreign-key columns count (they are shown,
read-only or as links). Because a detected junction has no other column, only
declared junctions can show data.

**D2. When a junction is listed by default.** A junction (a usable relation,
detected or declared) whose `[tables.<junction>]` entry does not validly set
a `mode` (no entry, an entry without `mode`, or a rejected entry that does
not ask for `hidden`) is listed **when all of these hold**, and unlisted as
today otherwise:

1. it shows data (D1);
2. its relation is not hidden: the relation's mode, from its
   `[many_to_many]` entry (merged entries included) or else
   `defaults.relation_mode`, is not `hidden` (use `m2m.rs`'s
   `relation_mode`; `build` can turn `editable` into `read-only` but never
   into `hidden`, so deciding before `build` is exact);
3. both side tables are viewable (listed or pickable, not hidden), judged
   from the infos computed without default listing. (A side that is itself a
   junction listed only by default does not count; that case is not
   supported and needs no test.)
4. `defaults.table_mode` is not `hidden`.

**D3. How it is listed.** Mode `ReadOnly`, whatever `defaults.table_mode`
says (unless D2.4 unlists it); no create, no delete; no diagnostic.

- Its own fields (the table's `ResolvedTable.fields`) are read-only: a field
  whose resolved mode is `Editable` or `CreateOnly` becomes `ReadOnly` in the
  table's copy. Hidden fields stay hidden.
- The **relation's link fields keep their own modes**: default listing does
  not set `read_only_fields` or `warn_read_only`, so `all_fields[junction]`,
  from which `build` takes the link fields, is resolved exactly as today.
  The book's Contributors stay editable, role and position included.
- The table's label, search and order are the defaults (`contribution #1,
  2`); a `label` in its entry works as for any table.
- An `allow_create` or `allow_delete` key in such an entry gets the existing
  "ignored because the table is not editable" warning.

**D4. Config overrides are unchanged** and become the documented way to
change the default:

- `[tables.<junction>] mode = "hidden"`: not listed; the relation is
  unaffected.
- `mode = "editable"`: listed and editable (create, and delete with
  `allow_delete`), as today.
- `mode = "read-only"`: listed read-only **and the link fields read-only**,
  as today (tested). Leave `mode` out to list it read-only with the links
  still editable from both sides.
- `mode = "pickable"`: the existing warning, and not listed.
- `[many_to_many.<junction>] mode = "hidden"`: no links anywhere and not
  listed by default (D2.2); `enabled = false`: an ordinary table (listed by
  `defaults.table_mode`), as today.

**D5. A listed junction says what it is.** `ResolvedTable` and `TableView`
gain a `link_table` field, set for every listed junction (by default or by
`mode`), `None` otherwise:

- `crates/fm-dbmanager/src/model/mod.rs`: `pub link_table:
  Option<LinkTable>` on `ResolvedTable`, with `pub struct LinkTable { pub
  sides: [usize; 2], pub side_names: [String; 2], pub listed_by_default:
  bool }`. `sides` are the schema indexes of the two side tables and
  `side_names` their display names, both ordered by the position of the
  relation column in the junction (for `contribution`: `book_id` is column
  0, so `["book", "Authors"]` with the example config).
- `crates/fm-dbmanager/src/model/views.rs`: `pub link_table:
  Option<LinkTableView>` on `TableView`, with `pub struct LinkTableView {
  pub sides: [String; 2], pub listed_by_default: bool }` (the display
  names), exported from `fm_dbmanager::model` next to `TableView`.

**D6. The read-only reason of a junction listed by default** (copy, in
`crates/filemanager/src/tools/dbmanager/text.rs`):

- new `pub fn junction_read_only(a: &str, b: &str) -> String` =
  `format!("Links between {a} and {b}. Change them on either side, under Linked objects.")`
- `table_read_only_reason`: after the database's reason and the unusable
  config (unchanged order), a table whose `link_table` is
  `Some(l)` with `l.listed_by_default` gives
  `junction_read_only(&l.sides[0], &l.sides[1])`; everything else as today.
  With the example: "Links between book and Authors. Change them on either
  side, under Linked objects." The names are kept as configured (the
  project's rule: the copy does not capitalise a table name).

The view already draws this reason (the sheet header's muted line); no view
changes.

**D7. What else changes, and what does not.**

- **Keys into a listed junction** (a table referencing the junction's own
  key) become links, since the junction is now viewable; keys into a pure
  junction stay plain read-only fields.
- **Referenced by**: unchanged. The sides do not gain a "contribution · via
  Book" group (`reverse_relations` still leaves out junction keys; the
  relation is already under Linked objects). A listed junction gets
  Referenced-by groups only for keys into its own identity, as any table.
- **Delete impact**: unchanged. Deleting a book or an author still shows the
  contribution rows as a link group (`links: true`, `link_data: true`, "The
  values stored on these links are lost."), never as a group of objects. A
  junction listed by default is read-only, so its own rows are never
  deleted directly.
- **Database check** (`check_database`, and with it the Pipeline's step 4):
  a junction listed by default is checked as a table, by the existing rule
  ("a junction that is also a listed table is checked once, as a table"):
  every visible field, so its two relation columns now get the foreign-key
  check (a dangling `book_id` is reported as a missing reference) besides
  the link-field rules; its rows are checked in the listed tables' order
  instead of after them. `CheckReport.tables` does not change (it was
  counted as a junction before). No code change in `check.rs` or
  `fm-pipeline` is expected.

### Rules that bind this task (from `CLAUDE.md`)

- Ownership by path: you own the domain crates, all of
  `crates/filemanager` except `src/app/view/` and `src/tools/*/view/`, the
  docs (not `DESIGN.md`, `PRODUCT.md`) and `examples/`. You do not edit any
  `view/` directory or its tests, `crates/fm-shoot/src/scenarios/`, or
  `docs/manual/images/`.
- Views use the domain types through the model; there is no mirror. Adding
  a field to `TableView` is additive; nothing public is removed or renamed,
  so the views compile unchanged.
- Unit tests are self-contained: the example's inline copies are
  `crates/fm-dbmanager/src/test_data.rs` (`EXAMPLE`, schema) and
  `crates/filemanager/src/tools/dbmanager/sample_data.rs`
  (`EXAMPLE_CONFIG`); `examples/dbmanager/example.toml` and the "Complete
  example" block of `docs/dbmanager-config.md` are the other two copies.
  All four stay identical (`config/tests.rs::doc_contains_example` checks
  the doc against `test_data.rs`). `examples/dbmanager/starter.toml` must stay
  inert (`starter_is_inert`).
- Filesystem tests run in a temporary directory (the existing `Fixture` and
  `FixtureEnv` do).
- A changed string must be intended and the docs that quote it updated.
- `cargo fmt --all --check`; `cargo clippy --workspace --exclude fm-shoot
  --all-targets -- -D warnings` (pedantic); a silenced lint is a scoped
  `#[expect(clippy::..., reason = "...")]`.
- Commit only your paths, with `git commit -- <path>...`.

## Files

Edit:

- `crates/fm-dbmanager/src/model/resolve.rs`: compute the field sources once
  before the table infos (`field_sources` emits diagnostics: call it once per
  table and reuse the result for `all_fields`); decide default listing (D1,
  D2) in a pass after the first infos, before `viewable`; `TableInfo` gains
  `listed_by_default`; build the read-only field copy (D3) and `link_table`
  (D5).
- `crates/fm-dbmanager/src/model/m2m.rs`: expose what the decision needs (the
  relation mode before `build`); no change to detection.
- `crates/fm-dbmanager/src/model/fields.rs`: if you factor "this source asks
  for hidden" into a helper, `resolve_field` uses the same helper, so D1 and
  the resolved mode cannot disagree.
- `crates/fm-dbmanager/src/model/{mod.rs,views.rs}`: `LinkTable`,
  `LinkTableView`, the two new fields, doc comments ("`None` for a hidden
  table or a junction that is not listed" and the like now say when a
  junction is listed).
- `crates/fm-dbmanager/src/model/tests.rs`,
  `crates/fm-dbmanager/src/session/tests/{objects.rs,save.rs,delete.rs,check.rs,relations.rs}`
  (tests; `relations.rs` only if one needs it), `crates/fm-dbmanager/src/test_data.rs`.
- `crates/filemanager/src/tools/dbmanager/text.rs` (D6),
  `crates/filemanager/src/tools/dbmanager/draft.rs` (its test helper's
  `TableView` literal gains `link_table: None`),
  `crates/filemanager/src/tools/dbmanager/sample_data.rs`,
  `crates/filemanager/src/tools/dbmanager/tests.rs`; `model.rs` only for
  doc comments (`listed_tables`, `table_read_only_reason`).
- `crates/fm-pipeline/src/dbcheck/tests.rs` only if an existing test's
  expected order changes (none is expected; say so in the handback).
- `examples/dbmanager/example.toml`, `examples/dbmanager/starter.toml`.
- `docs/dbmanager-config.md`, `docs/dbmanager.md`, `docs/pipeline.md`,
  `docs/dbmanager-e2e.md`, `docs/manual/user-manual.md` (text only).

### The example config (all four copies, exactly)

The `# --- many-to-many ---` block becomes:

```toml
# --- many-to-many ---------------------------------------------------------
# book_genre is detected as many-to-many without any entry; this one only names
# the checklist headings (keyed by the table each checklist appears on). It has
# no columns besides its two keys, so it is not listed as a table.
[many_to_many.book_genre]
headings = { book = "Genres", genre = "Books" }

# contribution has extra columns, so it must be declared. Its other columns
# (role, position) are the link fields, configured like any field. Because its
# rows carry data of their own, it is also listed as a read-only table, where
# each row links to its book and its author; `mode = "hidden"` under
# [tables.contribution] would leave it out of the list.
[many_to_many.contribution]
headings = { book = "Contributors", author = "Contributions" }
```

and, in the same block, the two key columns get display names, so the
listed table's sheet reads "Book" and "Author" rather than `book_id` and
`author_id` (the same names `book.author_id` and `loan.book_id` use). Insert,
directly before `[tables.contribution.fields.role]`:

```toml
[tables.contribution.fields.book_id]
display_name = "Book"

[tables.contribution.fields.author_id]
display_name = "Author"

```

(The rest of the file is unchanged. These two entries change no link group
line in the delete dialog: a visible link group's line names no column.)

### The starter config (comments only)

After the `[many_to_many.book_genre]` example lines, add:

```toml

# A junction with columns besides its two keys is also listed as a read-only
# table. To leave it out of the Tables list:
# [tables.contribution]
# mode = "hidden"
```

### The docs

- `docs/dbmanager-config.md`, "The junction table itself" (under
  "Many-to-many"): replace its three bullets with D2-D4 for the reader: a
  junction whose rows carry data (D1, in plain words, with `contribution` as
  the example and `book_genre` as the counter-example) is listed by default,
  read-only, its keys shown as links, its links still edited from both sides;
  a junction with only its keys (and an optional rowid alias or surrogate
  key) is not listed; the overrides of D4, including that `read-only` also
  makes the link fields read-only and that the relation's `mode = "hidden"`
  unlists it; a hidden side table unlists it. Drop the sentence "For such a
  junction, `mode` only controls that listing", which is not true of
  `read-only`. In "Foreign keys and reverse relations", the last bullet says
  "except through junctions used as many-to-many, listed or not". In
  "Checked by the Pipeline", "a junction's relation columns" becomes "the
  relation columns of a junction that is not listed". The "Complete example"
  block gets the new comments.
- `docs/pipeline.md` (the **Checks** bullet): "Not checked: ... junction
  relation columns" becomes "... the relation columns of a junction that is
  not listed".
- `docs/dbmanager.md`: the `listed_tables` row adds "a many-to-many junction
  whose rows carry data is listed, read-only, unless the config says
  otherwise"; the `table_read_only_reason` row adds "or, for a junction
  listed by default, the two tables it links"; the Flow's "Links" step adds
  one sentence: such a junction is also a table of its own, whose objects
  show both links.
- `docs/dbmanager-e2e.md`, step 2: after "The tables the config lists are
  shown (not `publisher`, ... hides)", add: "`contribution` is listed with a
  Read-only tag (its links carry a role and a position); `book_genre` is not.
  Choose `contribution` and open *contribution #1, 2*: under its title it
  says *Links between book and Authors. Change them on either side, under
  Linked objects.*; Book reads *The Quiet Harbour* and Author *Okafor,
  Tomas*, and both can be followed." Do not renumber the steps.
- `docs/manual/user-manual.md`, "Tables and objects": a bullet after the one
  about hovering a table: "A many-to-many table whose links carry data of
  their own (in the example, `contribution`, with a role and a position) is
  listed too, read-only: each of its objects shows the two objects it links,
  and you can follow either. Change those links from either side, under
  **Linked objects**. A many-to-many table with nothing but the two links
  (`book_genre`) is not listed." No image changes here (M4 refreshes them).

## Acceptance criteria

- With the example config, the model lists, in order, `publisher`,
  `author`, `book`, `genre`, `contribution`, `member`, `loan`;
  `book_genre` and `audit_log` have no table; `m.diagnostics()` is empty.
- `contribution`'s `TableView`: mode `ReadOnly`, `can_create` and
  `can_delete` false, every field `ReadOnly`, `book_id` ("Book") and
  `author_id` ("Author") carry a `foreign_key` to `book` and `author`, `link_table ==
  Some(LinkTableView { sides: ["book", "Authors"], listed_by_default: true })`.
- `book`'s and `author`'s `m2m:contribution` relation is unchanged:
  `Editable`, `can_add`, link fields `role` and `position` editable, the
  headings as configured. `book`'s and `author`'s `referenced_by` have no
  group from `contribution`.
- Reading `contribution` object (book 1, author 2) returns
  `book_id.link == Some(LinkTarget { table: "book", key: Some(<book 1>),
  label: Some("The Quiet Harbour"), navigable: true })` and the same for
  `author_id` (author 2, "Okafor, Tomas"); the list of `contribution` has
  three rows, in key order.
- A save or create on `contribution` is refused with
  `SessionError::NotEditable`; a delete is not offered (`can_delete`
  false).
- Deleting author 1 (example data): the `contribution` group of the impact
  is a link group (`links`, `link_data`), never a group of objects, as
  before.
- The database check of the example with a dangling
  `contribution(book_id = 9)` row (inserted with `PRAGMA foreign_keys =
  OFF`) reports it as a missing reference (`ReferenceMissing`) on the field
  `Book` of `contribution #9, 1`;
  `CheckReport.tables` for the example is the same number as before this
  task (write the number in the test).
- D1-D4 each have a test (below), including: a junction whose only extra
  columns are hidden, or a non-alias surrogate primary key, stays unlisted;
  one visible extra column among hidden ones lists it.
- The app: `table_read_only_reason("contribution")` is
  `"Links between book and Authors. Change them on either side, under Linked
  objects."`; `listed_tables()` contains `contribution` and not
  `book_genre`; opening a contribution object makes no draft; `follow("book_id")`
  on it goes to book 1.
- The four example copies are identical; the starter is inert.
- `cargo fmt --all --check`, `cargo clippy --workspace --exclude fm-shoot
  --all-targets -- -D warnings`, `cargo clippy -p fm-shoot --all-targets --
  -D warnings` pass. `cargo test -p fm-dbmanager -p fm-pipeline` passes, and
  `cargo test -p filemanager` passes **except** the view tests named under
  "Risks", which the handback lists with their failure.

## Tests proving completion

`crates/fm-dbmanager/src/model/tests.rs`:

- `example_resolves_clean`: the new table order; `contribution` no longer in
  the "gone" list.
- `junction_with_data_is_listed_read_only` (new): the `WIDE` schema declared
  with `[many_to_many.ab]` (`c_id`, `note`, `len` are data): `ab` listed,
  `ReadOnly`, no create or delete, all its fields read-only, `link_table`
  with `listed_by_default` and the side names in column order; the
  relation's link fields keep `CreateOnly` (`note`) and `Editable`; no
  diagnostics.
- `pure_junction_stays_unlisted` (new): `M2M` (`ab` with two keys), the same
  with a rowid alias, and the example's `book_genre`.
- `junction_data_ignores_hidden_and_identity` (new): extras all hidden by
  field entries, and separately by `defaults.field_mode = "hidden"` (with the
  two side tables' and the key fields' modes given explicitly so they stay
  visible) → unlisted; a junction `(id TEXT PRIMARY KEY, a_id, b_id,
  UNIQUE (a_id, b_id))` declared with `columns` → unlisted; one visible extra
  next to a hidden one → listed.
- `junction_listing_overrides` (new): on `WIDE` declared: table `mode =
  "hidden"` → unlisted, relation present and editable; `"editable"` →
  listed editable, `listed_by_default` false; `"read-only"` → listed, link
  fields read-only (as today); `"pickable"` → the warning, unlisted;
  relation `mode = "hidden"` → unlisted; side `b` hidden → unlisted;
  `defaults.table_mode = "hidden"` (with `a` and `b` given `mode =
  "editable"`) → unlisted; `enabled = false` → an ordinary editable table
  with `link_table` `None`.
- `junction_listing_leaves_reverse_relations_alone` (new): with the example,
  no `referenced_by` entry of `book` or `author` names `contribution`.
- `fk_into_unlisted_junction_is_plain`: unchanged cases still pass; add one
  where `ab` also has a data column (`note TEXT`) and is declared: `t.ab_id`
  is a link to `ab`.
- `m2m_declared_with_link_fields`: its `assert!(m.table("ab").is_none())`
  after the declaration becomes "listed, read-only, by default".
- `m2m_link_field_blocks_adding`: still passes; its comment "the default (not
  listed) does not" becomes "listing by default does not".

`crates/fm-dbmanager/src/session/tests/`:

- `objects.rs`: `listed_junction_keys_are_links` (new; the test that was
  missing): the example, `contribution` (book 1, author 2), both links as in
  the acceptance criteria; and an explicitly listed `editable` junction gives
  the same links.
- `lists.rs` or `objects.rs`: the `contribution` list has three rows, key
  order, labels `contribution #1, 2` and so on.
- `save.rs`: `junction_listed_by_default_refuses_save` (new).
- `delete.rs`: an assertion that the example's author-1 impact keeps the
  contribution link group (`links`, `link_data`) with no object group for
  `contribution`.
- `check.rs`: `check_listed_junction_checks_relation_columns` (new), and
  `check_reports_link_field_on_junction` still passes unchanged.

`crates/filemanager/src/tools/dbmanager/tests.rs`:

- `listed_tables_leave_out_pickable_and_hidden`: adds `contribution` in,
  `book_genre` out.
- `junction_reason_names_its_sides` (new): the reason string; and
  `text::junction_read_only("a", "b")` exactly.
- `junction_object_opens_read_only_and_follows` (new): choose
  `contribution`, open its first object: no draft, `follow("book_id")` puts
  the place on book 1.

Run: `cargo test -p fm-dbmanager`, `cargo test -p fm-pipeline`, `cargo test
-p filemanager`, then `cargo test --workspace` and the fmt and clippy
commands above.

## Out of scope

- Any view, view test or screenshot scenario (U5 fixes the view-test fallout
  and adds a scenario); the manual's images (M4).
- A better default label for a junction's objects (for example the two
  sides' labels instead of `contribution #1, 2`): an open question for the
  user, not planned.
- Showing a link's values (role, position) in the sides' Linked objects
  viewing list: a related, separate question, not planned.
- Changing how explicit `mode = "read-only"` treats link fields.
- `PRODUCT.md`, `DESIGN.md`.

## Risks

- **A view test goes red, by design.**
  `crates/filemanager/src/tools/dbmanager/view/tests/render_fixes.rs::table_rows_without_a_tag_stay_one_line`
  (fixture `Loaded`) asserts that no listed table has a Read-only tag;
  `contribution` now has one. It is the ui-implementer's to fix (U5's first
  step). Run `cargo test -p filemanager` and `cargo test -p fm-shoot`, and
  list in the handback every view or scenario test that fails, with its
  assertion message. Do not touch them. This task and U5 land on the same
  branch; the branch is not merged between them.
- The table-info order matters: `viewable` must include the junctions
  listed by default before the fields are resolved, or keys into them stay
  plain. `field_sources` must be called once per table, or its "has no
  column" warnings double.
- A database whose data-carrying junction has dangling relation keys (made
  with foreign keys off) now gets problems from the Pipeline's Check
  database step that it did not get before. That is intended (D7); the
  docs say so.
- `TableView` gains a field: any struct literal outside the view breaks the
  build (only `draft.rs`'s test helper builds one today).
