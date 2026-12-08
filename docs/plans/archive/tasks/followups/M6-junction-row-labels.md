# M6 — Database Manager: name a listed junction's objects after the two objects they link

Status: done (archived). Landed in PR #70 (aa15c37, squash-merged to main 2026-12-08). Previous status: approved 2026-12-07 by the user (AskUserQuestion: "Approve (Recommended)").
**Amended 2026-12-07 by the planner after M5's review (4d2f24e, approved):
the pointer to M5's contribution-list test is corrected, and "Also (M5
review)" below adds M5's three low findings (same owner's paths). Status
unchanged.**
Project: followups   Depends on: M5 (a many-to-many junction that carries
data is listed, read-only; `LinkTable` on `ResolvedTable`), landed on this
branch. Runs before U5 (the Database Manager scenarios) and M4 (the
manual's images).

## Goal

An object of a listed many-to-many junction (the example's `contribution`)
is labelled by the two objects it links, "The Quiet Harbour · Okafor,
Tomas", instead of by its key, `contribution #1, 2`, everywhere the
session names a row: the object list, the sheet title, a reference link,
the picker, the delete impact and the database check; and its list can be
searched by those names.

## Context

### The request

The user chose, on 2026-12-07, "Linked names" for a listed junction's
labels. Since M5, a many-to-many junction whose rows carry data besides
the two foreign keys is listed read-only (by default) or in the mode its
`[tables.<junction>]` entry gives. With no `label` in its entry, its
objects read `contribution #1, 2`, `#2, 3`, `#3, 1`: a label template can
only name the table's own columns, and those are keys. The list says
nothing until each row is opened, and the sheet's eyebrow and title echo
each other ("contribution" over "contribution #1, 2"). The ui-designer's
shape, adopted:

- the two sides' own labels, in junction column order, joined by `" · "`
  (a space, U+00B7 MIDDLE DOT, a space; a comma would collide with labels
  like "Okafor, Tomas"): "The Quiet Harbour · Okafor, Tomas";
- a side whose row is missing (a dangling key) or whose label is empty
  shows that side's key, `#9`, never a blank;
- a `label` in the junction's own `[tables.<junction>]` entry still wins;
- rows stay in key order (grouped by the first side);
- search matches what is shown (the side labels), within the limits below;
- the cost is batched: one lookup per side per list page, not a read per
  row.

No view changes: the views draw `ObjectSummary.label`, `ObjectView.label`,
`LinkTarget.label` and the delete impact's labels as they come, and the
object list already shows a search field when `TableView.searchable` is
true.

### Where the code is (after M5)

- `crates/fm-dbmanager/src/model/mod.rs`: `ResolvedTable` (with M5's
  `link_table: Option<LinkTable>`, set for every listed junction, by
  default or by `mode`; `LinkTable { sides, side_names, listed_by_default }`,
  sides in junction column order), `ResolvedLabel`, `OrderTerm`.
- `crates/fm-dbmanager/src/model/m2m.rs`: `Junction { a, b, entry, extra }`;
  each `Side { column, key, table }` is the junction's relation column, the
  side-table column it references (a key, `is_key`), and the side table's
  schema index. Relation columns are always single-column foreign keys.
- `crates/fm-dbmanager/src/model/labels.rs`: `resolve_label` (a configured
  `label`, or `default_label`: the first visible text column named `name`,
  `title` or `label`, else empty), `search_columns` (the label's
  non-duration columns), `resolve_order` (`order_by`, else the label's
  columns; the identity is always the final tie-break, added by
  `Reader::order`). A table whose label has no columns is listed in key
  order and is not searchable.
- `crates/fm-dbmanager/src/model/resolve.rs`: builds every
  `ResolvedTable` in one loop over the schema (`link_table` is built there
  from `junctions[ti]`, sides sorted by column).
- `crates/fm-dbmanager/src/model/views.rs`: `table_view` sets
  `searchable: !t.search.is_empty()`.
- `crates/fm-dbmanager/src/session/label.rs` (pure, no SQL): `template`
  (the label template filled in), `render` (the template, else
  `"<display name> #<key>"`, or the display name alone when
  `identity_hidden`), `identity_hidden`.
- `crates/fm-dbmanager/src/session/read.rs`, `Reader`: `summary` (the
  columns a key and a label need), `summaries` (rows → `(key, label,
  row)`, used by `list`, `link` and `m2m_options`), `search_filter`
  (`None` when the text is empty or the table has no search columns: the
  text is then ignored), `list` (count and page with the same filters),
  `link` (a foreign-key field's `LinkTarget`, label included), `object`
  (`ObjectView.label` is `render` of the full row).
- `crates/fm-dbmanager/src/session/sql.rs`, the only module that
  assembles SQL text: `Filter::{Eq, Search, Linked}`, `Select`, aliases
  `t` (listed table) and `j` (junction).
- `crates/fm-dbmanager/src/session/delete.rs`: `impact` labels the root
  with `render` (line ~259), and a `Shape::Rows(crt)` group's samples
  with `render` (line ~345, at most `SAMPLE` per group). A junction's
  relation columns are `Shape::Link` groups whose samples are the *other*
  side's labels (`other_label`); unchanged. A junction's **other** foreign
  key (a data column, for example `c_id` below) gives a `Shape::Rows`
  group of junction rows when the junction is listed. The impact token
  hashes no label.
- `crates/fm-dbmanager/src/session/check.rs`: `check_unit` reads the
  unit's columns and names a row only when it has a finding
  (`name_row`, lazily): a listed table's row is `{display} "{label}"
  (#{key})` when its template label is non-empty, `{display} #{key}`
  when empty, and `(row N)` forms when its identity is hidden. An
  unlisted junction (unit with `table: None`) is `{display} #{key}`.
- `crates/fm-dbmanager/src/session/key.rs`: `key_of`, `key_text` (the
  key as the fallback label shows it: values joined by `", "`).
- `crates/fm-dbmanager/src/session/tests/`: `Fixture::new(sql, toml)`,
  `Fixture::example()`, `Fixture::exec` (foreign keys off), `labels(page)`,
  `lq(search, offset, limit)`, `rk`, `pk`.
- The app: `crates/filemanager/src/tools/dbmanager/model.rs`
  (`choose_table`, `list_state`, `set_search`, `open_object`,
  `open_picker`, `picker_search`) shows the session's labels unchanged.
  The example (`crates/fm-dbmanager/src/test_data.rs`): `book.label =
  "{title}"`, `author.label = "{last_name}, {first_name}"` (searchable by
  `last_name` and `first_name`); contribution rows `(1, 2, editor)`,
  `(2, 3, translator, 1)`, `(3, 1, illustrator)`, primary key
  `(book_id, author_id)`, `WITHOUT ROWID`; no `label` for
  `contribution`.

### The decisions (made by the planner; do not reopen them)

**D9. Which tables.** Every table with `link_table: Some(..)`, that is,
every listed junction, by default or by `mode`. No other table changes.

**D10. The label of a listed junction's row**, in this order:

1. its configured `label` (valid, in `[tables.<junction>]`), when it
   renders non-empty: unchanged;
2. else the **side label**: the two parts below, in junction column
   order, joined by `" · "`, leaving out a part whose relation column is
   NULL;
3. else (both relation columns NULL) the existing fallback (`render`:
   `"<display name> #<key>"`, or the display name when the identity is
   hidden).

For a listed junction the `name` / `title` / `label` column default does
**not** apply: with no configured `label`, its `ResolvedLabel` is empty and
the side label is its label. Reason: the two linked objects are what a
junction row means, one rule is easier to predict than two, and a
`label = "{name}"` entry restores a column.

A side's part, for a non-NULL relation column value `v`:

- the side table has a `ResolvedTable` (listed or pickable), the row it
  references exists, and that row's **template** label (`template`, not
  `render`) is non-empty: that label;
- otherwise (no such row, an empty template, or a side table with no
  `ResolvedTable` because it is hidden): `#` followed by `v` as
  `key_text` writes a value (`#9`, `#fiction`), **unless** the junction's
  relation column is hidden or the side table's identity is hidden
  (`identity_hidden` of its `ResolvedTable`), in which case the side
  table's display name (`model.facts(side).display_name`), so a hidden
  value never shows.

A side's referenced row is matched to `v` by the value's text form (an
integer `1` and a text `"1"` both match `"1"`), as `key_text` writes it;
a value that matches no returned row (a blob, a real that prints
differently) shows as missing, never with another row's label.

**D11. Model shape.** In `crates/fm-dbmanager/src/model/mod.rs`, exported
from `fm_dbmanager::model`:

```rust
/// A listed junction's fallback label: the labels of the two objects a row links.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideLabel {
    /// In junction column order.
    pub sides: [LabelSide; 2],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelSide {
    /// The side table's schema index.
    pub table: usize,
    /// The junction's relation column for this side.
    pub column: usize,
    /// The side-table column that `column` references.
    pub target: usize,
    /// The junction's relation column is hidden.
    pub hidden: bool,
    /// The side table has a `ResolvedTable` with search columns.
    pub searchable: bool,
}
```

and `pub side_label: Option<SideLabel>` on `ResolvedTable`: `Some` exactly
when `link_table` is `Some`. `searchable` is set after every
`ResolvedTable` is built (a side may come later in the schema than its
junction). `ResolvedTable`'s other fields keep their meaning: a listed
junction with no configured `label` has an empty `label`, empty `search`
and, unless `order_by` says otherwise, empty `order` (key order).
`TableView` gains no field; its `searchable` becomes
`!t.search.is_empty() || side_label has a searchable side`.

**D12. Search.** When a listed junction's own `search` is empty (no
configured label with searchable columns), the list's search text matches a
row when **either side's referenced row matches the text the way that
side's own list search does** (any of the side table's `search` columns
contains the text, `LIKE`, case-insensitive for ASCII). Count and page use
the same filter. Not matched, and the docs say so: the key text of a
missing or empty side (`#9`), and a text spanning both sides or the
separator ("Harbour · Okafor"); a side table's label literals (the `, ` in
"Okafor, Tomas") are not matched today either, for the same reason. A
junction with a configured label is searched by that label's columns, as
today.

SQL (in `sql.rs` only): a new filter, for example `Filter::SideSearch`,
giving `(EXISTS (SELECT 1 FROM <side> AS s WHERE s.<target> = t.<column>
AND (s.<c1> LIKE ? ESCAPE '\' OR ...)) OR EXISTS (...))`, one `EXISTS` per
searchable side, the same escaping as `Filter::Search`; `s` is a fixed
alias, never a database name.

**D13. Batched lookups.** One function in `read.rs` labels a slice of
rows of one table (for example `Reader::labels(&self, rt, rows) ->
Result<Vec<String>, SessionError>`, rows with their keys). For a table
without `side_label` it is `render` per row, with no query. For a listed
junction it runs **at most one query per side** for the whole slice:
`SELECT <the side's summary columns>, <target> FROM <side> WHERE <target>
IN (?, ...)` with the slice's distinct non-NULL values of that side's
column (no query when there are none, or when the side table has no
`ResolvedTable`), through a new `Filter::In` in `sql.rs`. Lists are at most
`MAX_LIMIT` (500) rows, within SQLite's parameter limit. The plan of those
queries is a pure function (rows in, at most two `Query`s out), so it can be
unit-tested; the composition of a label from its parts is a pure function
in `label.rs`. Every place that names a listed junction's row uses this
one function:

- `summaries` (so `list`, which also serves the picker and every
  "Referenced by" list, and `link`'s `LinkTarget.label`): one call per page;
  `summary()` adds the junction's two relation columns to the selected
  columns when `side_label` is set (a rowid junction does not select them
  otherwise);
- `object`: `ObjectView.label` (the sheet title, the location bar and
  history), one row;
- `delete.rs`: the root's label (an editable listed junction with
  `allow_delete`), and a `Shape::Rows` group's samples (collect a group's
  sample rows, then label them in one call);
- `check.rs`: `name_row`, only for a row with a finding (one row, so at most
  two point lookups per named row, inside the check's read transaction;
  build a `Reader { conn, model }` from the checker's). `check_unit` adds
  the two relation columns to the columns it reads when the unit's table
  has `side_label`. The forms stay `{display} "{label}" (#{key})` and
  `{display} "{label}" (row N)`; a listed junction's label is never empty,
  except when both relation columns are NULL (then the existing forms).
  An unlisted junction's rows keep `{display} #{key}`.

**D14. What does not change.** Order (a listed junction with no configured
`label` or `order_by` is in key order, as since M5); the delete impact's
link groups and their samples (the other side's labels); the impact token;
"Referenced by" groups (a junction's foreign keys give none; a listed
junction's own "Referenced by" lists rows of other tables); `M2mOption`
labels (the other side of a relation is never a listed junction in a
supported config); the database check's findings, counts and order (only
the `object` text of a listed junction's row changes); the example and
starter configs; every string in the app's `text.rs`.

### Rules that bind this task (from `CLAUDE.md`)

- Ownership by path: you own the domain crates, all of
  `crates/filemanager` except `src/app/view/` and `src/tools/*/view/`, and
  the docs except `DESIGN.md` and `PRODUCT.md`. You do not edit any
  `view/` directory or its tests, `crates/fm-shoot/src/scenarios/`, or
  `docs/manual/images/`.
- `session/sql.rs` is the only module that assembles SQL text; names are
  `&Ident`, quoted with `Ident::quoted`; every value is a bound parameter.
- Views use the domain types through the model; there is no mirror.
  `ResolvedTable` gains a field (additive); `TableView` gains none.
- No blocking I/O on the UI thread: the app reads through its backend on
  `fm_ui::jobs::Worker`, unchanged; the new lookups are inside the session's
  existing reads.
- Unit tests are self-contained (inline data; the example's inline copy is
  `crates/fm-dbmanager/src/test_data.rs`); filesystem tests use the
  existing temp-dir `Fixture` and `FixtureEnv`.
- A changed string must be intended and the docs that quote it updated:
  the separator `" · "` and the `#<value>` part are domain output, defined
  once in `session/label.rs` (a `const`), documented in
  `docs/dbmanager-config.md`.
- `cargo fmt --all --check`; `cargo clippy --workspace --exclude fm-shoot
  --all-targets -- -D warnings` (pedantic); a silenced lint is a scoped
  `#[expect(clippy::..., reason = "...")]`.
- Commit only your paths, with `git commit -- <path>...`.

## Files

Edit:

- `crates/fm-dbmanager/src/model/mod.rs` (`SideLabel`, `LabelSide`,
  `ResolvedTable.side_label`, doc comments), `model/labels.rs`
  (`default_label` is empty for a listed junction), `model/resolve.rs`
  (build `side_label` next to `link_table`, from `Junction`'s `Side`s sorted
  by column; `hidden` from the junction's resolved field; `searchable` in a
  pass after the loop), `model/views.rs` (`searchable`), and the
  `fm_dbmanager::model` exports.
- `crates/fm-dbmanager/src/session/sql.rs` (`Filter::In`, the side search
  filter, their unit tests if the module has them),
  `session/label.rs` (the separator, the pure composition),
  `session/read.rs` (the labelling function and its query plan, `summary`,
  `summaries`, `search_filter`/`list`, `object`), `session/delete.rs`,
  `session/check.rs`.
- Tests: `crates/fm-dbmanager/src/model/tests.rs`,
  `crates/fm-dbmanager/src/session/tests/{labels.rs,lists.rs,objects.rs,delete.rs,check.rs}`;
  M5's tests whose expected labels were `contribution #…` get the new
  expectations below: (Amendment) `listed_junction_keys_are_links` in
  `session/tests/objects.rs` (it asserts `contribution #1, 2` and the
  others, for both the default config and `mode = "editable"`), and the
  dangling `contribution(book_id = 9)` check finding in `check.rs`.
- `crates/filemanager/src/tools/dbmanager/tests.rs` (one test below).
  `crates/fm-pipeline/src/dbcheck/tests.rs` only if a test's expected text
  names a listed junction's row (none is expected; say so in the handback).
- Docs (text only): `docs/dbmanager-config.md`, `docs/dbmanager.md`,
  `docs/pipeline.md`, `docs/dbmanager-e2e.md`,
  `docs/manual/user-manual.md`.

Do not edit: any `view/` directory or view test, `crates/fm-shoot/`,
`examples/`, `crates/filemanager/src/tools/dbmanager/text.rs`, images.

### The docs

- `docs/dbmanager-config.md`, "Labels": after the paragraph on the
  default label, a paragraph for listed many-to-many junctions (D10 in
  plain words: the two linked objects' labels in column order joined by
  ` · `, `The Quiet Harbour · Okafor, Tomas`; `#<value>` for a missing or
  empty side, the side table's name when that value is hidden; a `label`
  in the junction's entry wins; the `name`/`title`/`label` default does not
  apply; key order unless `order_by`). The search paragraph adds D12's
  rule and its limits. The junction section M5 wrote ("The junction table
  itself") gets one sentence pointing to Labels. Replace any
  `contribution #1, 2` in the file.
- `docs/pipeline.md`, the "Problems versus failure" bullet: after the
  `Books "Dune" (#12)` example, "a listed junction's row is named by the
  objects it links, like `contribution "The Quiet Harbour · Okafor, Tomas"
  (#1, 2)`".
- `docs/dbmanager.md`: where M5 added that a data-carrying junction is a
  table of its own, add that its objects are named after the two objects
  they link; the module map's `session/` row keeps its list (no new
  module).
- `docs/dbmanager-e2e.md`, step 2 (M5's sentence): open *The Quiet Harbour
  · Okafor, Tomas* (not *contribution #1, 2*); its list reads, in order,
  *The Quiet Harbour · Okafor, Tomas*, *Salt and Iron · Castellan, Mira*,
  *Maps of Nowhere · Lindqvist, Ada*; typing *okafor* in its search leaves
  the first. Do not renumber the steps.
- `docs/manual/user-manual.md`, "Tables and objects", M5's bullet on the
  many-to-many table: add "Its objects are named after the two objects they
  link, for example *The Quiet Harbour · Okafor, Tomas*, and its search
  finds either name." No image changes (M4).
- Search all five files and the crate docs for `contribution #` and
  `#1, 2` and fix every hit that names a listed junction's row.

### Also (M5 review) — Amendment, 2026-12-07

Added after M5's review (approved at 4d2f24e), whose three low findings are
on paths this task owns. Do them in this run; they are independent of the
side labels.

- **(a) `docs/pipeline.md`, the "Checks" bullet** (around lines 139-147):
  say explicitly that a many-to-many junction whose rows carry data is
  listed by default (since M5), so it is checked as a table: its two key
  columns get the missing-reference check, and a database with dangling
  junction keys (rows written with foreign keys off) now gets problems from
  step 4 that it did not get before. Keep the existing "Not checked: ...
  the relation columns of a junction that is not listed".
- **(b) Model test** `junction_listed_by_default_warns_on_allow_keys`
  (`crates/fm-dbmanager/src/model/tests.rs`): `WIDE` declared with
  `[many_to_many.ab]` and `[tables.ab]` holding `allow_create = true` and
  `allow_delete = true` (no `mode`): `ab` is listed read-only by default,
  `can_create` and `can_delete` false, and the diagnostics hold exactly two
  warnings, "table `ab`: `allow_create` is ignored because the table is
  not editable" and the same for `allow_delete` (the existing warning in
  `model/resolve.rs`, the `allow_create` / `allow_delete` loop of the
  tables pass).
- **(c) Model test** `rejected_junction_entry_still_lists_by_default`
  (same file): `WIDE` declared, with a `[tables.ab]` entry that the
  config's validation rejects and that does not ask for `hidden` (for
  example an invalid `mode` value or a key of the wrong type; pick one the
  validator rejects as a whole entry, and say which in the test's comment):
  `ab` is listed, `ReadOnly`, `link_table` with `listed_by_default` true,
  and every field of its `TableView` read-only; the rejection's own
  diagnostic is present. (The default-listing pass in `model/resolve.rs`
  reads `valid(entries[ti])`, which is `None` for a rejected entry.)

Acceptance: (a) is in the doc; (b) and (c) pass with `cargo test -p
fm-dbmanager`. If (c) shows that a rejected entry does **not** list the
junction, do not change the code: report it in the handback, since D2 of
M5 says it should.

## Acceptance criteria

With the example (`Fixture::example()` / the app's example fixture):

- `list("contribution", lq(None, 0, 50))` labels, in order: `The Quiet
  Harbour · Okafor, Tomas`, `Salt and Iron · Castellan, Mira`, `Maps of
  Nowhere · Lindqvist, Ada`; total 3.
- Search: `okafor` gives the first row only (total 1); `harbour` the
  first only; `mira` the second only; `editor`, `1, 2` and `#1` give none
  (total 0).
- `TableView` of `contribution`: `searchable` true; its fields, modes and
  `link_table` unchanged from M5. Every other table's `TableView` is
  unchanged (compare the whole example's views before and after, except
  `contribution.searchable`).
- `object("contribution", (1, 2)).label` is `The Quiet Harbour · Okafor,
  Tomas`; its `book_id` and `author_id` links unchanged from M5.
- With `contribution(book_id = 9, author_id = 1)` inserted (foreign keys
  off): its list label is `#9 · Lindqvist, Ada` (listed last, by its key
  `(9, 1)`); the sheet's `book_id` still has `DanglingReference`; and the
  database check's finding on it reads object `contribution "#9 · Lindqvist, Ada"
  (#9, 1)`, field `Book`, `ReferenceMissing`. `CheckReport` counts are as
  in M5's test.
- A `label` on the junction wins: `[tables.contribution] label = "{role}"`
  lists `editor`, `illustrator`, `translator` (ordered by the label's
  column, `role`, ascending, the existing `resolve_order` rule: `order_by`,
  else the label's columns, the key as tie-break; corrected 2026-12-07
  after M6's review, it said key order), searchable by `role`; `label = "{position}"` falls back to
  the side label on rows 1 and 3 (NULL position) and reads `1` on row 2.
- A listed junction with a text column `name` and no `label` is labelled
  by its sides, not by `name`.
- A side with a hidden identity and an empty label shows the side table's
  display name, never its key; a NULL relation column leaves its part out;
  both NULL gives the existing fallback.
- A reference into a listed junction (a table `t(ab_id REFERENCES ab(id))`
  with `ab(id INTEGER PRIMARY KEY, a_id, b_id, note, UNIQUE (a_id, b_id))`
  declared as many-to-many): `LinkTarget.label` is the side label; the
  picker's list (the same `list`) shows side labels.
- Delete impact: on `WIDE` (below) with `ab` listed by default, deleting
  `c` row 1 gives an `ab` group of objects whose samples are side labels;
  with `ab` `mode = "editable"`, `allow_delete = true`, the impact of an
  `ab` object has the side label as its `label`. The example's
  delete-author impact is unchanged (M5's assertion still passes).
- The labelling function's query plan for a page of three junction rows
  is two queries, each with one `IN` of that side's distinct values; for a
  non-junction table it is none.
- The app: choosing `contribution` lists the three side labels;
  `set_search("contribution", "okafor")` leaves one row; opening it shows
  the title `The Quiet Harbour · Okafor, Tomas`.
- `cargo fmt --all --check`, `cargo clippy --workspace --exclude fm-shoot
  --all-targets -- -D warnings`, `cargo clippy -p fm-shoot --all-targets
  -- -D warnings` pass; `cargo test -p fm-dbmanager -p fm-pipeline`
  passes; `cargo test -p filemanager` and `cargo test -p fm-shoot` pass
  **except** view or scenario tests that fail only because of M5's or this
  task's listing, which the handback lists with their failure (U5 fixes
  them).

`WIDE` (from `model/tests.rs`; copy it inline where needed):

```sql
CREATE TABLE a (id INTEGER PRIMARY KEY, name TEXT);
CREATE TABLE b (id INTEGER PRIMARY KEY, name TEXT);
CREATE TABLE c (id INTEGER PRIMARY KEY);
CREATE TABLE ab (
  a_id INTEGER NOT NULL REFERENCES a(id), b_id INTEGER NOT NULL REFERENCES b(id),
  c_id INTEGER REFERENCES c(id), note TEXT NOT NULL DEFAULT 'x', len INTEGER, PRIMARY KEY (a_id, b_id));
```

declared with `[many_to_many.ab]` (it has data columns, so it is listed
read-only by default).

## Tests proving completion

`crates/fm-dbmanager/src/model/tests.rs`:

- `listed_junction_has_side_label` (new): the example's `contribution`:
  `side_label` with sides `book` (`book_id` → `id`) and `author`
  (`author_id` → `id`), both `searchable`, not hidden; empty `label`,
  `search`, `order`; `book_genre` has no table; no other table has a
  `side_label`.
- `junction_side_label_ignores_name_column` (new): a declared junction
  with a `name TEXT` data column: empty `label`, `side_label` set.
- `configured_label_on_junction_wins` (new): `label = "{role}"`: `label`
  and `search` from it, `side_label` still set (the fallback).
- `side_label_searchable_follows_sides` (new): a side whose label has only
  duration columns (or a side table that is hidden, with the junction
  listed by `mode = "editable"`) is not `searchable`; `TableView.searchable`
  is false when neither side is.

`crates/fm-dbmanager/src/session/tests/`:

- `labels.rs`: `junction_rows_named_by_sides` (the example list and
  object), `junction_side_missing_shows_key` (the dangling `#9`),
  `junction_side_hidden_identity_shows_table_name`,
  `junction_null_side_left_out` (one NULL, both NULL),
  `junction_configured_label_wins_and_falls_back` (`{role}`, `{position}`);
  a pure test of the composition function in `label.rs` and of the query
  plan in `read.rs` (in their own `#[cfg(test)]` modules if they are
  private).
- `lists.rs`: `junction_search_matches_side_labels` (the search cases of
  the acceptance criteria, count and page agreeing).
- `objects.rs`: `link_into_listed_junction_uses_side_label` (the `t.ab_id`
  case, `LinkTarget.label`); (Amendment) M5's
  `listed_junction_keys_are_links` with the side labels (`The Quiet Harbour
  · Okafor, Tomas` and the others) in place of `contribution #1, 2` and the
  others, for both of its configs (default, and `mode = "editable"`).
- `delete.rs`: `delete_impact_names_junction_rows_by_sides` (both cases).
- `check.rs`: M5's `check_listed_junction_checks_relation_columns` with the
  new object text; `check_unlisted_junction_keeps_key_names` (a pure
  junction's link-field finding still reads `{display} #{key}`).
- `sql.rs` (if it has tests): `Filter::In` and the side search's SQL text
  and parameter order.

`crates/filemanager/src/tools/dbmanager/tests.rs`:

- `junction_list_shows_side_labels_and_searches` (new): choose
  `contribution`; the list's labels; `set_search(.., "okafor")` leaves one;
  open it: `ObjectView.label` (through the model's open object) is `The
  Quiet Harbour · Okafor, Tomas`.

Run: `cargo test -p fm-dbmanager`, `cargo test -p fm-pipeline`, `cargo test
-p filemanager`, `cargo test -p fm-shoot`, then `cargo test --workspace` and
the fmt and clippy commands above.

## Out of scope

- Any view, view test or scenario (U5 fixes the fallout and its
  `dbmanager-junction` scenario shows the result); the manual's images (M4).
- Searching the `#<value>` part, text across both sides, or label
  literals.
- Side labels for an unlisted junction (it has no objects of its own) or
  for the link groups under Linked objects (they show the other side).
- A new config key (for example to choose the separator or turn this off):
  a `label` on the junction is the override.
- A junction whose side is itself a junction (not supported since M5).
- `PRODUCT.md`, `DESIGN.md`, `text.rs`.

## Risks

- **A view or scenario test may go red.** `contribution` becomes
  searchable, so its object list now draws a search field, and its labels
  change. No current view test is expected to depend on either; run `cargo
  test -p filemanager` and `cargo test -p fm-shoot` and list in the
  handback every failure with its assertion message. Do not touch them;
  this task, M5 and U5 land on the same branch and the branch is not merged
  between them.
- A listed junction's list now costs two more queries per page, and a
  check finding on its row two point lookups. Keep both bounded as D13
  says; never a query per row in a list.
- `summary()` must select the relation columns for a rowid junction (its
  key is the rowid), or every side reads as NULL.
- Matching by text form (D10) must not give a row another row's label; when
  in doubt it shows `#<value>`.
- The check's object text for a listed junction changes; the Pipeline's
  report and its listed problems show the new text (intended; the docs say
  so).
