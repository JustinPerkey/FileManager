# M1 — Junction labels: a side with no label reads `<side display name> #<key>`

Status: done (archived). Landed in PR #71 (f728564, squash-merged to main 2026-12-08). Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)")
Project: critique-backlog   Depends on: none

## Goal

When a listed many-to-many junction's row is named after the two objects it
links and one side has no label of its own, that side reads
`<side display name> #<value>` instead of a bare `#<value>`, everywhere the
row's name appears.

## Context

**What exists.** A junction that carries data (or one a config lists with
`mode`) is a table of its own in the Database Manager. With no `label` of
its own, a row is named after the two objects it links, in junction column
order, joined by `" · "` (`label::SIDE_SEPARATOR`). The code:

- `crates/fm-dbmanager/src/session/label.rs`:
  `side_part(label, value, hidden_as)` builds one side's part: the side
  row's non-empty template label; else, when `hidden_as` is `Some(name)`
  (the relation column or the side table's identity is hidden), the side
  table's display name alone; else `#<value>`. `join_sides` joins the two
  parts and leaves out a side whose relation column is NULL; both NULL gives
  `None`. `render` is the whole-row fallback, `<display name> #<key>`.
- `crates/fm-dbmanager/src/session/read.rs`: `Reader::side_labels` looks up
  each side's rows (at most one `IN` query per side per slice) and calls
  `side_part`; `hidden_as` there is
  `self.model.facts(side.table).display_name`. `Reader::labels` uses it for
  lists (and so the picker and Referenced by lists), `LinkTarget`, the sheet
  title and the delete impact.
- `crates/fm-dbmanager/src/session/check.rs`: `Checker::name_row` names a
  row in a database-check finding, `{display} "{label}" (#{key})`, taking
  the label from `side_labels` for a listed junction.

**The change (decision D1 of the project, restated).** A side whose part
would be `#<value>` becomes `<side display name> #<value>`, where the side
display name is `model.facts(side.table).display_name` (the same name the
hidden case uses, and the name the Tables list shows; the table's
`display_name` from the config, else its name). So:

| Case | Before | After |
| --- | --- | --- |
| neither side has a label (tables `a`, `b`) | `#1 · #2` | `a #1 · b #2` |
| dangling book key, author found (example) | `#9 · Lindqvist, Ada` | `book #9 · Lindqvist, Ada` |
| check finding on a rowid junction `jj` | `jj "#1 · #2" (#1)` | `jj "a #1 · b #2" (#1)` |

Unchanged: a found non-empty label wins; a hidden value shows the display
name alone (never the key); a NULL side is left out; both NULL falls back to
`<junction display name> #<key>`; a configured `label` that renders
non-empty wins; the check's forms (`(#key)`, `(row n)`); key order; search.
`<value>` is the value the junction stores (as today). Search still matches
each side's own search columns (an `EXISTS` per side in `sql.rs`), so neither
`#9` nor `book #9` matches; the docs say so.

No app change: the label reaches `crates/filemanager` as a string, and the
app's `text.rs` and views are untouched. The example config's sides all
have labels, so no screenshot changes.

**Rules that bind this task** (`CLAUDE.md`): `fm-dbmanager` never depends on
the GPUI stack; tests are self-contained (inline data, temp dirs); `cargo fmt`
clean and clippy pedantic with `-D warnings`; `session/sql.rs` stays the
only module that assembles SQL text (this task adds no SQL). A changed doc
sentence is checked by the reviewer.

## Files

Edit:
- `crates/fm-dbmanager/src/session/label.rs` (`side_part` takes the side's
  display name; its doc comment; its unit test);
- `crates/fm-dbmanager/src/session/read.rs` (`side_labels` passes it);
- `crates/fm-dbmanager/src/session/tests/labels.rs`,
  `session/tests/check.rs`, `session/tests/lists.rs` (expectations and the
  new cases below);
- `docs/dbmanager-config.md` ("Listed many-to-many junctions": "shows
  `#<value>` (the key)" becomes "shows the side table's display name and
  the key, `<display name> #<value>`, for example `book #9`"; the search
  paragraph's "the `#<value>` shown for a missing or empty side" becomes
  "the `<display name> #<value>` shown …").

Check, change only if a test fails: `crates/fm-pipeline` tests and
`docs/pipeline.md` (they quote a found label, `The Quiet Harbour · Okafor,
Tomas`), `crates/filemanager/src/tools/dbmanager/tests.rs`,
`docs/dbmanager.md`, `docs/manual/user-manual.md`.

Do not edit: `crates/filemanager/src/tools/*/view/`, any `text.rs`, the
example or starter configs, `docs/plans/`.

## Acceptance criteria

- `side_part(None, "9", None, "book")` (or the equivalent signature) is
  `"book #9"`; with an empty label likewise; a found label still wins; a
  hidden value still gives the display name alone.
- The example with an extra `contribution` row `(book_id 9, author_id 1)`
  lists it as `book #9 · Lindqvist, Ada`, and its sheet title is the same.
- Two sides with no label (`a`, `b`) give `a #1 · b #2`; a side with an
  empty label and a found other side gives `Alpha · b #2`.
- The database check names such a row `jj "a #1 · b #2" (#1)` (the test's
  table and side names), and the other check expectations that quoted
  `"#1 · #2"` are updated in the same way; the count and order of findings
  do not change.
- A search for `#9` or for `book #9` on the contribution list finds nothing;
  `lindqvist` still finds both rows.
- `docs/dbmanager-config.md` describes the new form in both places; no doc
  outside `docs/plans/` still says a side shows a bare `#<value>`
  (`grep -rn '#<value>' docs --exclude-dir=plans`).
- `cargo fmt --all --check` and
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
  pass.

## Tests proving completion

- `label.rs`: `side_part_prefers_label_then_hidden_name_then_key` updated to
  the new form.
- `session/tests/labels.rs`: `junction_side_missing_shows_key` and
  `junction_empty_side_label_shows_key` updated; a new
  `junction_sides_without_labels_name_their_tables` (`a #1 · b #2`).
- `session/tests/check.rs`: the three `"#1 · #2"` / `"#1 · #1"`
  expectations updated (`Links "…"`, `j "…"`, `jj "…"`).
- `session/tests/lists.rs`: `junction_search_ignores_a_missing_side_key`
  also asserts `book #9` finds nothing.
- Run: `cargo test -p fm-dbmanager`, then `cargo test --workspace`.

## Out of scope

- The app's views and copy, and any screenshot or manual image.
- Matching the shown `<display name> #<value>` in search.
- The whole-row fallback (`render`) and the hidden-identity rule.

## Risks

- A test elsewhere that quotes a junction label with a bare key would fail;
  a search of the tree found none outside `fm-dbmanager`, but run the workspace
  tests.
- The side display name may contain a `"`; inside a check finding it is
  escaped with the rest of the label (`escaped_cut`), which is the existing
  behaviour for labels.
