# U20 — Database Manager: explanatory tooltips on the sheet, its editing parts and dialogs; the tool-wide test

Status: done (archived). Previous status: done (landed fd3b618, 2026-12-04). Approved (2026-12-04, the user, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the ui-designer.
Project: dbmanager (explanatory tooltips)   Depends on: **gpui-migration U17** (fm-ui: `FmButton::reason`, `MenuButton::reason`, `probe::controls`, `Disclosure::{tooltip_what, tag}`, dialog tooltips), **dbmanager M24**: the copy below in `tools/dbmanager/text.rs`, including `BLOCKING_DELETE` and `THROUGH_BELOW` for the delete fix, and **dbmanager U18 and U19 (landed)**: this task carries the test that every control of the tool has a tooltip, which needs theirs. Also **gpui-migration M26** (landed): `fm_ui::probe::controls()` lists only the controls of the latest draw, even without `begin_frame`, and its record no longer grows. Stop and report if any is missing.

Amended 2026-12-04 (planner, after the U17 review): depends on gpui-migration M26; call `fm_ui::probe::begin_frame()` before each draw whose `probe::controls()` (or `probe::tooltip`) you read, as fm-ui's own tests do.

Amended 2026-12-04 to match M14's probe API (ui-designer): the reference picker records its Change…
trigger by wrapping its own element in `record_control` (Notes);
`show_more_tooltip(1)` is singular; M24's numbering confirmed.

## Goal

Give every button of the object sheet (Delete, the save bar, the conflict
panel, references and pickers, Referenced by, Linked objects and their
checklists, the error summary) and of the delete and leave dialogs an
explanatory tooltip, with the reason when it is disabled; then prove that
every control the Database Manager draws, in every state, has one. In the
same pass, fix the blocked delete dialog so the groups that block the
delete sit under their own heading, not "Also deleted".

## Context

### The request (the human, 2026-12-04)

"I want the ability to add tooltips to fields in the toml. Also add
tooltips to the buttons to explain them". Asked which buttons, the human
answered, by direct answer: **"Whole app"**: every button in every tool
(Pipeline, Tar Packager, Schedule Creator, Database Manager) and the app
chrome gets an explanatory tooltip.

### The tooltip rules (binding)

- **What happens, not what it is.** An imperative phrase starting with the
  verb, then the consequence that matters. Never a repeat of the label.
  The copy is the backend's (in `text.rs` files); you only wire it.
- **Composition** is done by `fm_ui::text::button_tooltip(what, reason,
  keys)` inside `FmButton`: `what`, then the reason (only while the
  button is disabled or busy), then "Shortcut: {keys}", joined with ". ",
  never doubling a final ".", "…", "?" or "!", with no final period. For
  example "Choose where the archive is written. Open a manifest first", or
  "Read the manifest again from disk. Shortcut: F5 or Ctrl+R".
- **Wiring on a button:** `.tooltip(what)`, `.shortcut(key_hint(KEYS))`
  as today, and `.reason(Some(reason))` whenever the button is disabled or
  busy for a reason (`.reason(None)` otherwise). **Never replace** a
  button's tooltip with a reason (the old `.when(saving, |b|
  b.tooltip(REASON_SAVING))` pattern goes): the reason is appended by
  the widget. gpui-component shows the tooltip on hover also while the
  button is disabled.
- **Icon-only buttons:** `.icon_only(icon, tooltip)` takes the
  explanatory tooltip; keep the short accessible name with
  `.accessible_name(..)` where the label was the old tooltip.
- **Disclosures:** `.tooltip_what(what)`; the widget says "Show {what}" /
  "Hide {what}". Tag a disclosure with `Disclosure::tag(name)`.
- **Dialogs:** `ConfirmSpec::confirm_tooltip(text)` and
  `.cancel_tooltip(text)` (Cancel defaults to
  `fm_ui::text::CANCEL_TOOLTIP` "Close without changing anything").
- **Banners:** Dismiss and Details tooltips are the widget's own
  (`fm_ui::text::DISMISS_TOOLTIP` "Hide this message",
  `fm_ui::text::DETAILS_WHAT` "the technical detail"); a banner's
  **action** button is yours and needs its tooltip.
- **Scope:** every `FmButton` you draw (including menu-button triggers,
  disclosure toggles, the shortcuts help button, banner actions, dialog
  buttons). Not in scope, unchanged: list and table rows, menu items,
  checkboxes, selects, inputs.
- **Keyboard:** button tooltips show on hover only (gpui-component has no
  focus tooltip); every button keeps its visible label or accessible
  name, and reasons already shown as text beside a control stay shown.
  No new Tab stops, no new keys.
- **No new tokens, no colour, no layout change.** Nothing at rest changes.

### The test pattern (binding)

`fm_ui::probe::controls()` (test and `test-support` builds) lists every
`FmButton` drawn in the latest frame with its composed tooltip
(`Control { id: String, tooltip: Option<String> }`), whether or not it is
tagged. For each state named below: call `fm_ui::probe::begin_frame()`, draw the view, then assert
**no control lacks a tooltip**: every entry of `controls()` has a
non-empty tooltip (the failure message names the ids without one). Assert
`controls()` is non-empty only in a state that draws buttons; a state that
draws none (Loading, for one) asserts only that no control lacks a tooltip
(amended 2026-12-04, planner, after the gpui-migration U20 review). Then assert a few exact
tooltips through `fm_ui::probe::tooltip(tag)`, built from the copy
constants (never a string literal), including one disabled button with
its reason and one with a shortcut.

### Inventory and copy (`crates/filemanager/src/tools/dbmanager/text.rs`)

| Control (tag or id) | File | Label | Today | Tooltip (`what`) + shortcut | Reason (only while disabled or busy) |
| --- | --- | --- | --- | --- | --- |
| `db-delete` | `delete.rs` (`header_button`) | Delete… / Checking… | — | `DELETE_TOOLTIP` "See what deleting this object affects, then confirm" | saving: `REASON_SAVING`; a delete open: `REASON_DELETE`; busy checking: `DELETE_CHECKING` |
| `db-save` (primary) | `save_bar.rs` | Save / Saving… | Shortcut: Ctrl+S | `SAVE_TOOLTIP` "Write every change on this sheet in one step" + `SAVE_KEYS` | clean: `NO_UNSAVED_CHANGES`; else the bar's `blocked` reason |
| `db-discard` | `save_bar.rs` | Discard changes | — | `DISCARD_TOOLTIP` "Put every field and link back as stored" | clean: `NO_UNSAVED_CHANGES`; saving: `REASON_SAVING` |
| `db-create` (primary) | `save_bar.rs` | Create / Creating… | Shortcut: Ctrl+S | `CREATE_TOOLTIP` "Add the new object to the database" + `SAVE_KEYS` | the bar's `blocked` reason |
| `db-cancel-new` | `save_bar.rs` | Cancel | — | `CANCEL_NEW_TOOLTIP` "Close the form without creating anything" | saving: `REASON_SAVING` |
| Jump links (`SectionKey::jump_id`) | `save_bar.rs` | "Genres 2" | `go_to_section_tooltip` | unchanged | — |
| `db-reapply` (primary) | `conflict.rs` | Re-apply my changes | — | `REAPPLY_TOOLTIP` "Keep your values over the newer stored ones" | — |
| `db-discard-mine` | `conflict.rs` | Discard my changes | — | `DISCARD_MINE_TOOLTIP` "Drop your values and show the stored ones" | — |
| Delete dialog: Delete (danger) | `delete.rs` (`spec`) | Delete | — | `.confirm_tooltip(DELETE_CONFIRM_TOOLTIP)` "Delete it and everything listed above" | — |
| Delete dialog: Cancel | `delete.rs` | Cancel | — | `.cancel_tooltip(DELETE_CANCEL_TOOLTIP)` "Close without deleting anything" | — |
| Blocked delete: Close | `delete.rs` | Close | — | `.cancel_tooltip(DELETE_CLOSE_TOOLTIP)` "Close this message" | — |
| Leave dialog: Discard changes (danger) | `leave.rs` | Discard changes | — | `.confirm_tooltip(LEAVE_DISCARD_TOOLTIP)` "Drop the unsaved changes and go on" | — |
| Leave dialog: Keep editing | `leave.rs` | Keep editing | — | `.cancel_tooltip(LEAVE_KEEP_TOOLTIP)` "Stay here with your changes kept" | — |
| Change…/Choose… (`db-change-{column}`, link fields' too) | `picker.rs` (`reference_control`) | Change… / Choose… | `change_reference_tooltip` | unchanged | `spec.read_only` while saving: `REASON_SAVING` |
| Clear (`db-clear-{column}`, reference) | `picker.rs` (`clear_button`) | Clear | `clear_field(field)` | `clear_field(field)` (reworded by M24: "Set {field} to Not set") | saving: `REASON_SAVING` |
| Clear (`db-clear-{column}`, nullable bool) | `editors.rs` | Clear | `clear_field(field)` | the same | read-only while saving: `REASON_SAVING` |
| `db-picker-retry` | `picker.rs` | Try again | — | `PICKER_RETRY_TOOLTIP` "Search again" | — |
| `db-picker-more` | `picker.rs` | Show more | — | `PICKER_MORE_TOOLTIP` "Add the next objects to this list" | — |
| Referenced by / linked lists: disclosure (`db-refby-{relation}`) | `referenced_by.rs` | the title | — | `.tooltip_what(LIST_WHAT)` ("this list"); `Disclosure::tag` (it uses the blanket tag today) | — |
| Their items (`{prefix}-{relation}-item-{i}`) | `referenced_by.rs` | label | `open_object_label` | unchanged | saving: `REASON_SAVING` (appended; today it replaces) |
| Their Try again (`{prefix}-retry-{relation}`) | `referenced_by.rs` | Try again | — | `LIST_READ_RETRY_TOOLTIP` "Read this list again" | — |
| Their Show n more (`{prefix}-more-{relation}`) | `referenced_by.rs` | Show n more | — | `show_more_tooltip(n)` "Add {n} more objects to this list"; for 1, "Add 1 more object to this list" (tag it) | — |
| `db-add-link` (menu button) | `linked_objects.rs` | Add link to… | `ADD_LINK_TOOLTIP`; saving: reason only | `ADD_LINK_TOOLTIP` | saving: `.reason(REASON_SAVING)` |
| Group disclosure (`db-m2m-{relation}`) | `linked_objects.rs` | "Genres · 3 linked" | — | `.tooltip_what(LIST_WHAT)`; `Disclosure::tag` | — |
| Edit links (`db-m2m-{relation}-edit`) | `linked_objects.rs` | Edit links | `edit_links_tooltip`; saving: reason only | `edit_links_tooltip(heading)` | saving (appended) |
| Done (`db-m2m-{relation}-done`) | `linked_objects.rs` | Done | `links_done_tooltip` / blocked text / saving | `links_done_tooltip(heading)` | blocked: `links_done_blocked(heading)`; saving: `REASON_SAVING` |
| Link conflict: Re-apply my change (`db-m2m-{relation}-reapply`) | `checklist.rs` | Re-apply my change | — | `LINK_REAPPLY_TOOLTIP` "Stage your change to this link again" | — |
| Link conflict: Discard it (`db-m2m-{relation}-discard`) | `checklist.rs` | Discard it | — | `LINK_DISCARD_TOOLTIP` "Drop your change to this link" | — |
| Checklist pager (icon-only, `db-m2m-{relation}-prev`/`-next`, as the code names them) | `checklist.rs` | Previous page / Next page | the label | `PREVIOUS_PAGE_TOOLTIP` / `NEXT_PAGE_TOOLTIP` (accessible names unchanged) | `FIRST_PAGE` / `LAST_PAGE` |
| Undo (`db-m2m-{relation}-undo-{n}`) | `checklist.rs` | Undo | `undo_*_tooltip` | unchanged | saving (appended) |
| Checklist Try again | `checklist.rs` | Try again | — | `LIST_READ_RETRY_TOOLTIP` | — |
| Checklist Open (`db-m2m-{relation}-open-{n}`) | `checklist.rs` | Open | `open_object_label` | unchanged | — |
| Error summary items (`db-summary-item-{i}`) | `error_summary.rs` | the issue line | — | `SUMMARY_ITEM_TOOLTIP` "Go to this field" | — |

Notes:

- Every "saving: reason only" today becomes the tooltip **plus**
  `.reason(..)`: no tooltip is replaced by a reason any more.
- `reference_control` is shared by object fields and link fields; the
  change there applies to both (Change… and Clear on a link field get the
  saving reason too).
- **Recording Change…/Choose….** `picker.rs` hands the button to a
  gpui-component `Popover` through `FmButton::into_button`, which does not
  record (a popover trigger cannot take a wrapper), so without a change
  it is missing from `probe::controls()`. Wrap the element
  `reference_control` already tags (the `div` around the popover) in
  `fm_ui::probe::record_control(element, name.clone(), tip.clone())`
  inside the existing `tag_with_tooltip`, with the button's id and its
  `tooltip_text()` (`tip`). `record_control(element, id, tooltip)`
  records at prepaint in test and `test-support` builds and returns the
  element unchanged in release; it must wrap the element, never be called
  while rendering. `every_control_has_a_tooltip` must list `db-change-…`
  exactly once.
- The follow links in `field_row.rs` and `link_fields.rs` were done by
  dbmanager U18; the frame's buttons by dbmanager U19.

### The blocked delete's heading (a bug fix in this task)

Found in the dbmanager M13 review; the human was told it goes in this
pass. In a **blocked** delete the dialog lists the blocking groups first
(`DeleteDialog::blocking_groups()`), then "If it could be deleted, this
would also happen:" and the others (`other_groups()`). Both lists are
drawn by `groups(..)` in `view/delete.rs`, which places each group under
`Heading::of(group)`; `Heading::of` sends every Cascade, Restrict and
NoAction group to `Heading::Deleted` ("Also deleted"). So a group that
blocks the delete, and is not deleted, shows under "Also deleted": with
the `DeleteBlocked` fixture, Northwind Press's 2 books (`ON DELETE
RESTRICT`) read "Also deleted: 2 objects in Books (via Publisher): …".

The fix, in `view/delete.rs` only:

- Add `Heading::Blocking`, **first** in `Heading::ALL`, with title
  `text::BLOCKING_DELETE` = **"Blocking the delete"**.
- `Heading::of` returns `Blocking` for any group with
  `ImpactGroup::blocks`, **before** the hidden / links / action rules
  (a blocking group is listed under it whatever its action, hidden flag
  or link flag; its line stays `text::impact_line(g)`).
- A blocking group with `depth > 1` shows `text::THROUGH_BELOW`
  "(through the objects listed below)" instead of `text::THROUGH_ABOVE`
  (the groups it is reached through are in the second list, below).
  Non-blocking groups keep `THROUGH_ABOVE`.
- Give each heading element a debug selector
  `db-delete-heading-{key}` with key `blocking`, `deleted`, `links`,
  `cleared`, `reset`, `hidden`, so tests can tell which headings are
  drawn.
- The confirmable dialog is unchanged: no group has `blocks` there.
- The heading's style is the existing one (md, semibold); no new token,
  no colour, no icon. The dialog's text (title, description
  `DELETE_BLOCKED_DESCRIPTION`, `IF_IT_COULD_BE_DELETED`, Close) is
  unchanged.

States: blocked with blocking groups only; blocked with blocking and
other groups; blocked generically (no group blocks: `generic_block()`,
`DELETE_BLOCKED_GENERIC`, no heading); confirmable (no "Blocking the
delete").

### The tool-wide test (this task owns it)

`view/tests/tooltips_sheet.rs` gets `every_control_has_a_tooltip`: for
each state in "States covered" below (frame and sheet alike), call
`fm_ui::probe::begin_frame()`, draw, and
assert that every entry of `fm_ui::probe::controls()` has a non-empty
tooltip, naming the ids that fail. This is the Database Manager's
guarantee for the human's "every button" answer; a button added later
without a tooltip fails it.

### Model and copy API (read only)

`crates/filemanager/src/tools/dbmanager/model.rs`: `saving()`,
`delete_state()`, `can_delete(..)`, `draft()`, the conflict and link
state, `picker()`, as the views read them today; `view/save_bar.rs`'s
`SaveBarData { blocked, saving, new, .. }`. `text.rs`: the constants and
functions above, the existing labels, `REASON_SAVING`, `REASON_DELETE`,
`DELETE_CHECKING`, `NO_UNSAVED_CHANGES`, `*_KEYS`; for the delete
fix `BLOCKING_DELETE`, `THROUGH_BELOW`, `THROUGH_ABOVE`, `ALSO_DELETED`,
`impact_line`. `DeleteDialog::{blocking_groups, other_groups,
generic_block}` (`model.rs`) and `fm_dbmanager::session::ImpactGroup`
(`blocks`, `depth`, `action`, `hidden`, `links`).
`fixtures.rs`: `FixtureEnv` and its fixtures (the example database and
config).

## Files

Edit: `crates/filemanager/src/tools/dbmanager/view/{delete.rs,
save_bar.rs, conflict.rs, leave.rs, picker.rs, editors.rs,
referenced_by.rs, linked_objects.rs, checklist.rs, error_summary.rs}`;
create `view/tests/tooltips_sheet.rs` and add its `mod` line to
`view/tests.rs`; add the delete-heading test to `view/tests/delete.rs`
(and, if you use one, a `#[cfg(test)] mod tests` in `view/delete.rs`).
Update existing tests that quote an old tooltip of a
control listed above (to the new constants), and nothing else in them.

Do not touch: `view/{field_row.rs, values.rs, link_fields.rs}` (U18),
`view/{header.rs, empty.rs, banners.rs, config_problems.rs, workspace.rs,
table_nav.rs, location_bar.rs, object_list.rs, sheet.rs}` (U19) — if the tool-wide
test finds a control of theirs without a tooltip, report it instead of
fixing it there; `model.rs`, `text.rs`, `fixtures.rs` (backend: report a
gap); `crates/fm-ui/`; `DESIGN.md`; `docs/`; `CLAUDE.md`.

## Skill

No `critique` (no hover state is captured; renders are owed to layout
L6). Read `reference/craft-floor.md` before editing; extend the
established world; do not run `shape`.

## Acceptance criteria

- Each control in the table shows its tooltip; exact checks at least for
  `db-save` clean (`NO_UNSAVED_CHANGES`), dirty (with Ctrl+S), and while
  saving; `db-delete` while a save runs; a Change… while saving ("Choose
  another …. Wait for the save to finish" composed by the widget); Done
  while blocked; a dialog's two buttons (delete and leave).
- `every_control_has_a_tooltip` passes in every state below.
- Blocked delete (`DeleteBlocked` fixture, a publisher): the dialog draws
  `db-delete-heading-blocking` inside `db-delete-blocking` and draws no
  `db-delete-heading-deleted`; the heading's title is
  `text::BLOCKING_DELETE`. A confirmable delete (an author with books)
  still draws `db-delete-heading-deleted` and no
  `db-delete-heading-blocking`.
- No Tab stop added or removed; Escape, focus returns and the dialogs'
  initial focus behave as before; the existing tests stay green.

## Tests proving completion

In `crates/filemanager/src/tools/dbmanager/view/tests/tooltips_sheet.rs`:
`every_control_has_a_tooltip`, `save_bar_tooltips_and_reasons`,
`delete_tooltip_and_reasons`, `reference_controls_saving_reason`,
`link_group_tooltips`, `checklist_tooltips`, `dialog_buttons_explain`,
`summary_items_explain`. In
`crates/filemanager/src/tools/dbmanager/view/tests/delete.rs`:
`blocked_groups_sit_under_blocking_heading` (the drawn selectors above,
for the blocked and the confirmable dialog) and, in a `#[cfg(test)]`
module of `view/delete.rs` or through a `pub(super)` helper,
`heading_of_blocking_group` (a Restrict, a NoAction, a hidden and a
links group with `blocks: true` all give `Heading::Blocking` and the
title `text::BLOCKING_DELETE`; the same Restrict group with
`blocks: false` gives `Heading::Deleted`), and
`deep_blocking_group_points_below` (depth 2 blocking: `THROUGH_BELOW`;
depth 2 not blocking: `THROUGH_ABOVE`; a pure helper returning the
through-line for a group is fine).

```sh
cargo test -p filemanager tools::dbmanager::view
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## States covered

Frame (for the tool-wide test): no database; database open (each pane
width); list loading, empty, error; developer mode. Sheet: an object
read-only and editable; dirty; saving; save blocked (conflict); an object
conflict; the create form (clean, dirty, blocked); a reference picker
open (loading, results, error, more); Referenced by (closed, open,
loading, error, more); Linked objects (viewing, editing, staged add,
remove and edit, a link conflict, a checklist error, paging); the error
summary; the delete dialog (checking, confirm, blocked, deleting); the
leave dialog; the blocked delete with blocking groups only, with
blocking and other groups, and generic (no group blocks).

## Out of scope

Field help (U18); the frame's buttons and the Tables list (U19); copy
wording (backend); `docs/dbmanager-e2e.md` (backend, M24); screenshots.
