# M4 — Database Manager copy: the unset-reference tooltip, no lower-cased table names, side headings in the junction sentence

Status: done (archived). Landed in PR #71 (f728564, squash-merged to main 2026-12-08). Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)")
Project: critique-backlog   Depends on: none

## Goal

Three copy fixes in the Database Manager: a tooltip for choosing a
reference when none is set, a no-match line that keeps the table's name as
configured, and a junction's read-only sentence that names where its links
are changed.

## Context

All three live in `crates/filemanager/src/tools/dbmanager/text.rs` (the
backend's; its public API is the boundary with the ui-implementer). The
copy's rule: a table's name is inserted bare and as configured (its
`display_name`, else its name), never quoted, capitalised or lower-cased.

**1. Unset-reference tooltip (new function; the views adopt it in a later
UI task).** Today `change_reference_tooltip(object_name, table)` gives
"Choose another {name}" (trimmed, when `object_name` is non-blank) else
"Choose another object in {table}". The views (`view/values.rs`,
`view/link_fields.rs`) call it for every reference button, also when the
field has no object and the button reads "Choose…". Add, next to it:

```rust
#[must_use]
pub fn choose_reference_tooltip(object_name: Option<&str>, table: &str) -> String
```

"Choose the {name}" (trimmed, when `object_name` is non-blank; for example
"Choose the author"), else "Choose an object in {table}". "the" avoids
guessing "a" or "an" from a configured name. `change_reference_tooltip` is
unchanged. This task does not touch the views; the UI task that follows
switches them.

**2. No lower-casing.** `checklist_no_match(table)` is `format!("No {}
match", table.to_lowercase())` ("No genres match"; with a fallback name,
"No book match"). It becomes "No objects in {table} match", with `table` as
given (the view passes the other side's display name): "No objects in
Genres match". Its doc comment changes to match. It is the only
lower-casing in the copy; check with `grep -n to_lowercase` on `text.rs`.

**3. Side headings in the junction sentence.** A many-to-many junction
that carries data is listed read-only by default; its read-only reason is
`junction_read_only(a, b)`: "Links between {a} and {b}. Change them on
either side, under Linked objects.", called only by
`table_read_only_reason` in `text.rs` from `TableView.link_table`
(`LinkTableView { sides, listed_by_default }`,
`crates/fm-dbmanager/src/model/views.rs`), which is built from
`ResolvedTable.link_table` (`LinkTable { sides, side_names,
listed_by_default }`, `crates/fm-dbmanager/src/model/mod.rs`, filled in
`model/resolve.rs`). Each side table's `ResolvedTable.many_to_many` holds an
`M2mSide` per relation with its `heading` (the group's title on that side,
from the config's `headings`, else the default); the junction's relation is
the one whose `relation` is the junction's.

- `LinkTable` and `LinkTableView` gain `side_headings: [String; 2]`: the
  relation's heading on each side table, in the same order as `sides` /
  `side_names`. A side may come after its junction in the schema, so fill
  it after every table is resolved (as `searchable` is filled for
  `SideLabel` today). Additive: views compile unchanged.
- `junction_read_only(a, b, heading_a, heading_b)` reads "Links between {a}
  and {b}. Change them under {heading_a} in {a}, or under {heading_b} in
  {b}." In the example: "Links between book and Authors. Change them under
  Contributors in book, or under Contributions in Authors." (the example's
  `headings = { book = "Contributors", author = "Contributions" }`).
  `table_read_only_reason` passes the headings.

Rules (`CLAUDE.md`): `fm-dbmanager` never depends on the GPUI stack; tests
are self-contained (inline data); `cargo fmt` clean, clippy pedantic with
`-D warnings`; a changed string must be intended and the docs that quote
it updated (the reviewer checks).

## Files

Edit: `crates/filemanager/src/tools/dbmanager/text.rs`,
`crates/filemanager/src/tools/dbmanager/tests.rs`,
`crates/fm-dbmanager/src/model/{mod,resolve,views}.rs`,
`crates/fm-dbmanager/src/model/tests.rs`, `docs/dbmanager-e2e.md` (step 2
quotes the junction sentence), and any doc outside `docs/plans/` that
quotes "No … match" or the junction sentence (search `docs/`).
Do not edit: `crates/filemanager/src/tools/*/view/` (their tests read these
strings through the `text::` functions, so they stay green), the scenarios,
`docs/plans/`.

## Acceptance criteria

- `choose_reference_tooltip(Some("author"), "Authors")` is "Choose the
  author"; `(Some("  "), "Authors")` and `(None, "Authors")` are "Choose an
  object in Authors".
- `checklist_no_match("Genres")` is "No objects in Genres match";
  `checklist_no_match("book")` is "No objects in book match"; `text.rs`
  has no `to_lowercase`.
- For the example, `TableView.link_table` of `contribution` has
  `side_headings == ["Contributors", "Contributions"]`, and
  `table_read_only_reason("contribution")` is "Links between book and
  Authors. Change them under Contributors in book, or under Contributions
  in Authors."
- With no `headings` in the config, `side_headings` are the default
  headings each side's Linked objects shows (assert against that side's
  `M2mView.heading`).
- `docs/dbmanager-e2e.md` quotes the new sentence.
- `cargo test --workspace` passes, including the Database Manager view
  tests (unchanged).

## Tests proving completion

- `tests.rs`: `junction_reason_names_its_sides` updated; the
  `change_reference_tooltip` test block gains the
  `choose_reference_tooltip` cases; the `checklist_no_match` assertion
  updated.
- `crates/fm-dbmanager/src/model/tests.rs`: a new
  `link_table_has_side_headings` (configured headings, and defaults equal
  to each side's `M2mSide.heading`).
- Run: `cargo test -p fm-dbmanager`, `cargo test -p filemanager dbmanager`,
  then `cargo test --workspace`, `cargo fmt --all --check`,
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`.

## Out of scope

Switching the views to `choose_reference_tooltip` (the next UI task does
it); any other copy; the manual's images.

## Risks

- A test outside `tests.rs` that quotes these strings literally fails;
  search `crates/` for "Choose another", "match\"" and "Links between".
- The new `text.rs` function is public API that a UI task consumes: keep
  its name and signature as written.
