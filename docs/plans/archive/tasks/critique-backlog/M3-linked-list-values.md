# M3 — Database Manager: a viewing list keeps its link values

Status: done (archived). Landed in PR #71 (f728564, squash-merged to main 2026-12-08). Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)"). The copy form below is
confirmed by the ui-designer's ruling (H6).
Project: critique-backlog   Depends on: M4 of this project (landed: both
edit `tools/dbmanager/text.rs` and `tools/dbmanager/tests.rs`).

## Goal

When a many-to-many viewing group under Linked objects is opened, the
model keeps each linked object's visible link-field values beside its key
and label, and `text.rs` has the copy to show them.

## Context

The user asked (2026-12-08) that a viewing group's opened list show each
linked object's link-field values (for example a book's Contributors list
showing each author's role and position) next to its label, not just the
name.

Today, in `crates/filemanager/src/tools/dbmanager/model.rs`:
- `open_linked`, `show_more_linked`, `retry_linked` and `read_linked_page`
  read the list through the backend's `m2m_options(table, Some(key),
  relation, query)` with `linked_only: true`. The session returns an
  `M2mPage` of `M2mOption { key, label, linked, link_values, link_version }`
  (`crates/fm-dbmanager/src/session/types.rs`); for a linked option
  `link_values` is `Some(Vec<FieldValue>)`, the visible link fields in
  link-field order (the order of `M2mView.link_fields`).
- `linked_done` maps each option to `ObjectSummary { key, label }` and
  drops `link_values`. The list is a `RefList` (also used for the Referenced
  by lists): `open`, `items: Vec<ObjectSummary>`, `total`, `loading`,
  `error`, private `seq` and `read_offset`. `linked_list(relation)` returns
  it; the view reads it in `view/linked_objects.rs` (`LinkedData::read`).

**The change.**
- `RefList` gains a public field
  `pub values: Vec<Vec<FieldValue>>` (`FieldValue` from
  `fm_dbmanager::session`): for a many-to-many viewing list, one entry per
  item, index-aligned with `items`, each the item's link values as the
  session returned them (`link_values.unwrap_or_default()`); for a
  Referenced by list, always empty. Document the invariant on the field.
- `RefList::values_of(&self, index: usize) -> &[FieldValue]`: the item's
  values, or an empty slice when there are none (a Referenced by list, an
  index out of range).
- `linked_done`: a first page (`offset == 0`) replaces `items` and
  `values`; a later page appends to both. Every other path that changes a
  viewing list's `items` keeps `values` aligned (closing forgets both; a
  re-read after a save or a reload replaces both).
- Additive only: `RefList` derives `Default`, `PartialEq`, `Eq` today;
  `FieldValue` is `PartialEq + Eq`, so the derives hold. Views compile
  unchanged.

**The copy (proposal; the ui-designer rules on it).** In
`crates/filemanager/src/tools/dbmanager/text.rs`:

```rust
/// One link value in a viewing list: "Role: editor".
#[must_use]
pub fn linked_value(name: &str, value: &str) -> String   // "{name}: {value}"
/// The values line: the parts joined by HINT_SEPARATOR; None when empty.
#[must_use]
pub fn linked_values_line(parts: &[String]) -> Option<String>
```

Example: "Role: editor · Position: 1". The view formats each value (it
already does for the read view) and leaves out NULL and empty values; this
task does not format values.

Rules (`CLAUDE.md`): no blocking I/O on the UI thread (the read stays
through the model's `Worker` request, as today; no new backend call is
added); views use the model's API, so this public API is the contract the
following UI task consumes; tests never touch real user files (the
Database Manager fixtures use a temp-dir database); `cargo fmt` clean,
clippy pedantic with `-D warnings`.

## Files

Edit: `crates/filemanager/src/tools/dbmanager/model.rs`,
`crates/filemanager/src/tools/dbmanager/text.rs`,
`crates/filemanager/src/tools/dbmanager/tests.rs`.
Do not edit: `fm-dbmanager` (the session already returns the values), the
views, the scenarios.

## Acceptance criteria

- On the example, open book 1 ("The Quiet Harbour"), open its
  Contributors viewing group: `linked_list(relation)` has one item per
  linked author, and `values_of(i)` holds that link's `role` and
  `position` `FieldValue`s in `M2mView.link_fields` order.
- A relation with no visible link fields (book's Genres): every
  `values_of(i)` is empty, `values.len() == items.len()`.
- Show more appends values aligned with the new items (use a fixture with
  more than one page of links, or a smaller page if the fixtures allow).
- A Referenced by list's `values` is empty after its reads.
- After a save that edits a link's role, the reopened (or re-read) list
  shows the new value. In the example `role` is an allowed-values field
  (`editor`, `translator`, `illustrator`), so the test stages the edit with
  `EditorInput::Choice(Some(..))`, not text.
- `text::linked_value("Role", "editor")` is "Role: editor";
  `linked_values_line(&[])` is `None`; two parts join with " · ".

## Tests proving completion

New tests in `tools/dbmanager/tests.rs`: `viewing_list_keeps_link_values`,
`viewing_list_without_link_fields_has_empty_values`,
`show_more_appends_link_values`, `referenced_by_list_has_no_values`,
`link_values_follow_a_saved_edit`, `copy_linked_values_line`. Run:
`cargo test -p filemanager dbmanager`, then `cargo test --workspace`,
`cargo fmt --all --check`,
`cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`.

## Out of scope

Drawing the values (the next UI task); formatting a value for display;
the editing checklist (Edit links), which already shows link fields.

## Risks

- `items` and `values` must never drift; prefer one helper that writes
  both over two separate pushes.
- The view's use of `RefList` must still compile; the new field is public,
  but no view code constructs a `RefList` (check `view/`).
