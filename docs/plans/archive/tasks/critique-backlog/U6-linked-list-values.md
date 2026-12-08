# U6 — Database Manager: link values in the viewing lists

Status: done (archived). Landed in PR #71 (f728564, squash-merged to main 2026-12-08). Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)"). Presentation and scenario ruled by
the ui-designer (H6, 2026-12-08), as below.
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
`text::linked_value(name, value)` ("{name}: {value}", for example
"role: Editor" with the example's unconfigured name) and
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

`item_list` today: a `v_flex().items_start().gap(SPACE_1).pl(SPACE_3)`.
Each item is `underlined(reference_link(...))` from `view/reference.rs`,
a quiet button with a 1 px border and `SPACE_3` horizontal padding, so the
label's text starts 13 px right of the item's left edge. The item's tag
and selector are `{prefix}-{relation}-item-{i}`, with prefix `db-linked`
for Linked objects and `db-refby` for Referenced by (for example
`db-linked-m2m:contribution-item-0`).

**Presentation (ruled by the ui-designer, H6).**
1. **Placement: a second line under the item's link.** Each item becomes
   one unit, a `v_flex` holding the link and, when there is one, the
   values line. Do not put the values inline after the label: inline
   starts every line at a ragged x and wraps badly.
2. **Its x.** The values line's text starts under the link's label text.
   Name that offset once in `view/reference.rs`, for example
   `LINK_TEXT_INSET`: the button's 1 px border plus its `SPACE_3` padding.
   Give it a doc comment and apply it as left padding on the line.
3. **Its style.** `small_muted` (13 px, `text_muted`). No icon, no
   underline, not focusable, not clickable.
4. **The parts.** For each value index-aligned with
   `M2mView.link_fields` (`RefList::values_of(i)`):
   - format it as the read view does: `view/values.rs` `default_text(f,
     &value.value)` for plain values (bools as Yes/No, allowed values as
     their labels, durations as given), and `FieldValue.link`'s label for
     a reference;
   - collapse every run of whitespace, line breaks included, to one space
     and trim;
   - leave it out if it is NULL or empty after that;
   - otherwise make it `text::linked_value(&f.display_name, &formatted)`,
     "{name}: {value}", with the name exactly as configured and no case
     change.

   Join the parts with `text::linked_values_line(&parts)`, which joins
   with " · " and gives `None` when empty. With `None` there is no line.
5. **Long values.** The line wraps within the list's width and is clamped
   to two lines with an ellipsis (`line_clamp(2)` plus `text_ellipsis()`;
   in gpui-pre 0.3.16 `line_clamp` alone adds no ellipsis). The full values stay
   readable, and keyboard-reachable, under Edit links. The probe records
   the full, unclamped string.
6. **Spacing.** A list in which any item has a values line spaces its
   items by `SPACE_2` instead of `SPACE_1`, so each link and its line read
   as one unit. A list with no lines (the example's Genres, every
   Referenced by list) keeps `SPACE_1` and draws exactly as today.
7. **Keyboard and labels.** The item stays one Tab stop (its link) with
   its existing tooltip, "Open {label} in {table}". The values are not
   added to the tooltip. Tab order is unchanged.
8. **Scope.** Only `ListKind::Linked` lists carry values. `ItemList`
   gains a per-item values line (for example
   `values: &[Option<String>]`, index-aligned, empty for Referenced by),
   built in `linked_objects.rs` (`LinkedData::read` / `ListData`) from
   `RefList::values_of` and the group's `M2mView.link_fields`.
9. **Tag.** Tag the line `{item tag}-values` (for example
   `db-linked-m2m:contribution-item-0-values`) with `tag_with_text`
   carrying the full line, last in the chain.
10. **For U4's snap (landed before this task).** U4 records each list
    item as one unit for the jump snap. Keep the link and its values line
    inside the one item container, so the container stays the unit; do
    not record the line as a separate unit.

The example's data (the fixture is a temp-dir copy of the example
database). The `contribution` link fields are `role` (allowed values
editor/translator/illustrator with labels Editor/Translator/Illustrator;
no `display_name`, so its name is "role") and `position` (1 to 99,
nullable; name "position").
- Book 1, "The Quiet Harbour": Contributors holds "Okafor, Tomas" with
  role editor and position NULL. Line: "role: Editor".
- Book 2, "Salt and Iron": Contributors holds "Castellan, Mira" with role
  translator and position 1. Line: "role: Translator · position: 1".
  Its Genres group holds Fiction and History, with no link fields and so
  no lines.

Use the names exactly as the model reports them (`FieldView.display_name`).
If the fixture gives a configured name, the expected line follows it.

Tokens (existing, in `crates/fm-ui/src/theme/tokens.rs`): `SPACE_1`
(4 px), `SPACE_2` (8 px), `SPACE_3` (12 px); the `small_muted` text style
(`FONT_SIZE_SM` 0.8125 rem, `text_muted` light `#5b616b` / dark
`#a3a8b1`). No new token.

Rules (`CLAUDE.md`): views use the model's and text's public API only (a
need the model lacks goes back to the planner); every interactive element
stays keyboard reachable and labelled; `.tag` goes last in a chain;
`cargo fmt` clean, clippy pedantic with `-D warnings`.

**Scenario (ruled): a new critique-only `dbmanager-linked-values`, with
no manual image.** An existing critique-only scenario would change what it
was written to show. Add it to `crates/fm-shoot/src/scenarios/dbmanager.rs`:
- size `WIDE` (1366 by 800), fixture `Loaded`;
- open "Salt and Iron" through `book_open` with
  `open_labelled(m, cx, "book", "Salt and Iron")`;
- open the Genres (`GENRES`, `m2m:book_genre`) and Contributors
  (`CONTRIB`, `m2m:contribution`) viewing groups through the model
  (`open_linked`);
- `WaitFor("db-linked-m2m:contribution-item-0-values")`, then
  `Step::Call(scroll_to_linked)`, `Step::WaitIdle`,
  `Step::Call(park_pointer)`, `Step::WaitIdle`.

Update the module's doc comment (the scenario count, 29, and the
critique-only list) and the scenario list's tests (count, names, any size
table). It is not in `docs/manual/` and M2 adds no image for it.

## Files

Edit: `crates/filemanager/src/tools/dbmanager/view/linked_objects.rs`,
`view/referenced_by.rs` (`ItemList` gains the optional values line per
item), `view/reference.rs` (`LINK_TEXT_INSET`), a child test module under
`view/tests/` (registered in `view/tests.rs`), and
`crates/fm-shoot/src/scenarios/dbmanager.rs` (the new scenario) with the
scenario list's tests.
Do not edit: `model.rs`, `text.rs`, other tools.

## Skill

Run `impeccable context` once and read the skill's
`reference/craft-floor.md` before editing. Extend the established world; no
`shape`. Then `/impeccable critique` of `dbmanager-linked-values` (light,
and dark with `--dark`) and `dbmanager-referenced-by` (expected unchanged)
from the branch's `windows-build` run.

## Acceptance criteria

- On the example's book 2, "Salt and Iron", the opened Contributors group
  shows under "Castellan, Mira" the line "role: Translator · position: 1"
  (names as the model reports them). On book 1, "Okafor, Tomas" shows
  "role: Editor" (the NULL position is left out).
- The values line's left edge is `LINK_TEXT_INSET` right of its item's
  left edge (within 0.5 px), and it is below the link.
- A list with values lines spaces its items by `SPACE_2`; Genres and
  Referenced by lists keep `SPACE_1` (item tops unchanged from before).
- A value with a line break reads with a space in its place; a long value
  draws at most two lines.
- A NULL link value is left out; an item with no non-empty values has no
  line; the Genres group (no link fields) shows no lines.
- A bool, an allowed-value and a reference link field read as the read
  view shows them (an inline test config).
- Tab moves item to item exactly as before; each item's tooltip is
  unchanged; the line is not a Tab stop.
- Referenced by lists are unchanged.
- `dbmanager-linked-values` exists, passes the scenario tests, and is not a
  manual image.

## Tests proving completion

New view tests (for example `view/tests/linked_values.rs`):
`viewing_list_shows_link_values`, `empty_link_values_draw_no_line`,
`link_values_read_like_the_read_view`, `values_line_is_not_a_tab_stop`,
`values_line_starts_under_the_label`, `list_without_values_keeps_its_spacing`,
`link_value_whitespace_collapses`,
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
