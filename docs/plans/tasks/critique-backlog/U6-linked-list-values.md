# U6 — Database Manager: link values in the viewing lists

Status: proposed, awaiting approval. Its presentation waits for the
ui-designer's ruling (H6); the ui-designer amends this plan with it before
it runs.
Project: critique-backlog   Depends on: M3 of this project (landed: the
model keeps the values and `text.rs` has their copy), U4 of this project
(landed: the last task before this one on the Database Manager's view
tests).

## Goal

When a many-to-many viewing group under Linked objects is opened, each
linked object in its list shows its visible link-field values (for example
a book's Contributors show each author's role and position), not only its
name.

## Context

The user asked for it on 2026-12-08: the values of a link (role, position)
appeared only under Edit links.

**The model and copy (from M3):** in
`crates/filemanager/src/tools/dbmanager/model.rs`, `linked_list(relation)`
returns a `RefList` whose `items: Vec<ObjectSummary>` (key, label) now has
`values: Vec<Vec<FieldValue>>` index-aligned with it for a many-to-many
viewing list, read through `RefList::values_of(index) -> &[FieldValue]`
(empty when none). Each item's values are the relation's visible link
fields in `M2mView.link_fields` order (the `FieldView`s, with
`display_name`, `kind`, allowed values and `foreign_key`). In
`crates/filemanager/src/tools/dbmanager/text.rs`:
`text::linked_value(name, value)` ("Role: editor") and
`text::linked_values_line(parts) -> Option<String>` (joined with " · ";
`None` when empty).

**The view today.** `view/linked_objects.rs`: `LinkedData::read` builds
each group's `ListData.items` as `(ObjectKey, String)` pairs from
`linked_list`; `viewing(...)` draws the group's disclosure and, when open,
`item_list(...)` from `view/referenced_by.rs` (`ItemList { kind:
ListKind::Linked, items: &[(ObjectKey, String)], … }`), which draws each
item as a followable link (one Tab stop, tooltip "Open {label} in
{table}", tagged per item) and then Loading…, the error with Try again,
and Show more. The read view's value formatting is `view/values.rs`
`default_text(f, v)` (bools as Yes/No, allowed values as their labels,
durations as given); a reference value's label is `FieldValue.link`.

**Presentation (planner's proposal, H6; the ui-designer rules and this
section is replaced with the ruling):** under each item's link, a second
line in `small_muted`: the parts `text::linked_value(display_name,
formatted)` for each value that is not NULL or empty, joined by
`text::linked_values_line`; no line when nothing is left. The line is
plain text, not focusable, and wraps inside the list's width; the item
remains one Tab stop with its existing tooltip. Referenced by lists
(`ListKind` for reverse relations) are unchanged. Tag the line
`{item tag}-values` with `tag_with_text`, last in the chain, so tests and
the critique can read it.

Tokens: by the ruling (the proposal uses the `small_muted` text style and
`SPACE_1`; values in `crates/fm-ui/src/theme/tokens.rs`).

Rules (`CLAUDE.md`): views use the model's and text's public API only (a
need the model lacks goes back to the planner); every interactive element
stays keyboard reachable and labelled; `.tag` goes last in a chain;
`cargo fmt` clean, clippy pedantic with `-D warnings`.

**Scenario.** By the ruling: the planner proposes a new critique-only
scenario `dbmanager-linked-values` (book 1, its Contributors group opened),
with no manual image. If a new scenario is added, it goes in
`crates/fm-shoot/src/scenarios/dbmanager.rs` with `WaitFor` on the values
tag, and the scenario list's tests are updated.

## Files

Edit: `crates/filemanager/src/tools/dbmanager/view/linked_objects.rs`,
`view/referenced_by.rs` (`ItemList` gains the optional values line per
item), a child test module under `view/tests/` (registered in
`view/tests.rs`), and, by the ruling, `crates/fm-shoot/src/scenarios/dbmanager.rs`.
Do not edit: `model.rs`, `text.rs`, other tools.

## Skill

`/impeccable critique` of the scenario that shows an opened Contributors
group, from the branch's `windows-build` run.

## Acceptance criteria

- On the example's book 1, the opened Contributors group shows, under
  "Okafor, Tomas", the line its link values give (with the proposal,
  "Role: author · Position: 1"; use the fixture's actual values).
- A NULL link value is left out; an item with no non-empty values has no
  line; the Genres group (no link fields) shows no lines.
- A bool, an allowed-value and a reference link field read as the read
  view shows them (an inline test config).
- Tab moves item to item exactly as before; each item's tooltip is
  unchanged; the line is not a Tab stop.
- Referenced by lists are unchanged.

## Tests proving completion

New view tests (for example `view/tests/linked_values.rs`):
`viewing_list_shows_link_values`, `empty_link_values_draw_no_line`,
`link_values_read_like_the_read_view`, `values_line_is_not_a_tab_stop`,
reading the drawn text with `fm_ui::probe::text`. Run:
`cargo test -p filemanager dbmanager`, `cargo test -p fm-shoot` (if a
scenario changed), then `cargo test --workspace`, `cargo fmt --all --check`,
`cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
`cargo clippy -p fm-shoot --all-targets -- -D warnings`.

## States covered

Loading (no lines yet), loaded with values, an item with none, Show more
(new items get their lines), a failed read (Try again), a read-only
relation.

## Out of scope

The editing checklist (Edit links); the model and copy; the manual images
(refreshed by the project's last task).
