# U17 — Database Manager: Escape reverts a changed reference field

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)"). Proposed 2026-12-04 by the ui-designer, from the U15 review of c4f1efd.
Project: dbmanager (GPUI: gpui-migration)   Depends on: layout L3 (landed: the app is `crates/filemanager`, the shared UI is `crates/fm-ui`), **U15 and its review fixes (must have landed: `view/field_row.rs` draws a changed reference as old → new and calls `picker::reference_editor`)**. No backend milestone: the model API it calls exists (dbmanager M12b's `revert_field`). Independent of U16 (U16 does not touch `picker.rs` or `editors.rs`; both add to `view/tests/picker.rs`, in different tests). Stop and report if U15 is missing.

**`CLAUDE.md` is behind the code here, on purpose.** Its Status still says
the Database Manager's views are read-only, and its `view/` list lacks
several files. That drift is accepted until gpui-migration M13. Where
`CLAUDE.md` and the code disagree about these views, the code is right; do
not edit `CLAUDE.md`.

## Goal

Make Escape on a changed reference field's Change… (or Clear) button, with
its picker closed, put the stored value back, as Escape already does in
every other field editor.

## Context

### The design rule (brief excerpt)

The sheet's keyboard rule, unchanged since the first design: **Escape in a
changed field reverts that field**, in one press; **Discard changes**
reverts everything. A changed reference on an existing object reads
**old → new** (the stored label struck, an arrow, the staged label); after
Escape it is the plain followable link again. On the create form a changed
reference shows the chosen label alone (or "Not set"), and Escape puts the
field back to its starting value the same way.

### What the code does today (the gap)

`view/editors.rs`'s `editor(..)` wraps every field editor in a row part
(key context `DbEditor`) that catches Escape and calls the private
`escape_revert(entity, column, cx)`: when `draft().changed(column)` it
calls `DbmanagerModel::revert_field(column, cx)` and stops the key, so
nothing above the field (the frame's Escape, which dismisses a notice)
acts on it. A text input's `input::Escape`, a select popup's `Cancel`, and
any other control's plain `escape` key-down are all handled there
(`escape_on_changed_closed_select_reverts_only` in `view/tests/keys.rs`
proves it).

Reference fields never go through that wrapper: `view/field_row.rs` sends
`EditorKind::Reference` to `picker::reference_editor` instead, which calls
`picker::reference_control`. That control's only Escape handling is on
the picker panel (`capture_action` for `Escape` and `Cancel`: close the
popover, focus Change…, stop). So with the popover closed, Escape on a
changed reference's Change… or Clear does nothing to the field (it reaches
the frame and may dismiss a notice instead).

### The behaviour to build

For an **object field** of kind Reference (the `reference_editor` path;
not link fields, see Out of scope):

1. **Popover open** (focus in its search, rows, Show more or panel):
   Escape closes it and focuses Change…, as today. It **never also
   reverts**, in the same press. A second Escape (now on Change…, popover
   closed) reverts if the field is changed.
2. **Popover closed, field changed** (`draft().changed(column)`), focus on
   Change…/Choose… or on Clear: Escape calls `revert_field(column)` and
   stops the key (no Escape or Cancel reaches the frame).
3. **Popover closed, field not changed:** Escape does nothing here and
   propagates as before (the frame may dismiss its notice).
4. **While a save runs:** the model refuses the revert; the key still
   stops at a changed field (as `escape_revert` does), so nothing else acts
   on it. (Change… and Clear are disabled while saving, so this only
   matters if focus is still on one.)
5. **Focus after a revert:** always on Change… (`Spec.trigger`, the
   handle the button tracks).
   - From Change…: focus stays (the button is the same element).
   - From Clear: focus moves to Change… in the same handler, whether or
     not Clear is still drawn after the revert. Clear goes whenever the
     reverted value is NULL (stored "Not set", or the create form's start)
     or the field is required; moving always is the simple, predictable
     rule, and it matches Clear's own click, which already focuses Change….
   - The value line changes from old → new back to the plain link (or
     "Not set"); Clear appears or disappears with the reverted value.

**Ordering pitfall.** The panel's Escape handler closes the picker before a
bubbling key-down on an ancestor runs, so "is the picker open?" read in
the ancestor's handler can already say no. Decide "popover open" from the
state at the start of the keystroke (for example a flag set by the
panel's Escape/Cancel handlers, as `editors::editor` uses
`popup_reverted` for the select popup), not from the model after the
close. Rule 1's test catches this.

### Tokens and shared components

None added, none changed, none drawn differently: this is key handling
only. No fm-ui change.

### Component inventory (this task)

| Component | File | Shared? | States |
| --- | --- | --- | --- |
| Reference editor (object field) | `view/picker.rs` (`reference_editor`, `reference_control`) | view-local | unchanged / changed (old → new; create form: label alone); popover closed / open; Clear present / absent; saving (disabled) |
| Field editor Escape wrapper | `view/editors.rs` (`escape_revert`, reused) | view-local | field changed (revert, stop) / unchanged (propagate) / saving (stop, no revert) |

### Model and copy (read only; `crates/filemanager/src/tools/dbmanager/`)

`model.rs` (all existing):

```rust
impl DbmanagerModel {
    pub fn draft(&self) -> Option<&Draft>;          // Draft::changed(&self, column: &str) -> bool
    pub fn revert_field(&mut self, field: &str, cx); // no-op while a save runs
    pub fn picker(&self) -> Option<&PickerState>;    // .field, .link: the open picker's target
    pub fn escape(&mut self, cx);                    // the frame's Escape: closes the leave dialog or dismisses the notice
}
```

`text.rs`: nothing new; no copy is drawn or changed by this task.

## Files

Edit:
- `crates/filemanager/src/tools/dbmanager/view/editors.rs`: make
  `escape_revert` visible to `picker.rs` (`pub(super)`), or factor the
  key-down and `Cancel` part of `editor`'s wrapper into a `pub(super)`
  helper both use. Do not change how other editors behave.
- `crates/filemanager/src/tools/dbmanager/view/picker.rs`:
  `reference_editor` (object fields only) gets the Escape revert with the
  rules above, and the focus move to Change… after a revert from Clear.
  `reference_control` stays shared with link fields; if the handler has
  to live there, make it opt-in (e.g. a `Spec` field set only by
  `reference_editor`), so link fields keep today's behaviour.
- `crates/filemanager/src/tools/dbmanager/view/field_row.rs`: only if the
  wrapper is better placed around the `reference_editor` call; otherwise
  untouched.
- `crates/filemanager/src/tools/dbmanager/view/tests/picker.rs`: the
  tests below.

Do not touch: `model.rs`, `draft.rs`, `text.rs`, `fixtures.rs` (report a
gap), `view/link_fields.rs`, `crates/fm-ui/`, `crates/fm-shoot/`,
`DESIGN.md`, `PRODUCT.md`, `docs/`, `CLAUDE.md`.

## Skill

`/impeccable` is the house method. This task changes no pixel, so there is
no `critique` to run and no context to load; do not run `shape`. If you do
read `reference/craft-floor.md`, extend the established world only.

## Acceptance criteria

- Book 1 ("The Quiet Harbour"; `publisher_id` set, nullable): Clear →
  "Not set" (changed, Clear gone, focus on Change…); Escape → the field is
  unchanged, the plain publisher link is back, Clear is drawn again, focus
  is on Change….
- Book 1: pick another publisher through the picker (focus returns to
  Change…); Escape → reverted to the stored publisher, focus on Change….
- Popover open on a changed field: Escape closes it, focus on Change…, the
  field is **still changed**; a second Escape reverts it.
- Book 1 with `publisher_id` stored NULL: pick a publisher (Clear
  appears), focus Clear, Escape → reverted to "Not set", Clear is gone,
  focus is on Change….
- A changed reference's Escape reaches neither the frame's Escape nor
  Cancel (a shown notice stays); an unchanged reference's Escape still
  does (the notice is dismissed, as before this task).
- Create form (New book): choose a publisher, Escape on Choose…/Change… →
  the field is back to its start ("Not set"), focus on the trigger.
- Every other editor's Escape behaves as before (the existing tests in
  `view/tests/keys.rs` and `view/tests/picker.rs` pass unchanged);
  link-field references are untouched.
- **Keyboard and labels:** no new control and no new label; every step
  above is done by keys alone (Tab to Change…/Clear, Enter/Space, Escape);
  the focused control after each step shows its focus ring.
- `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`;
  `cargo clippy -p fm-shoot --all-targets -- -D warnings`.

## Tests proving completion

In `view/tests/picker.rs` (its helpers: `book(cx, prepare)` opens "The
Quiet Harbour" tall; `open_picker`, `is_open`, `trigger_focused`,
`FIELD = "publisher_id"`; from `view/tests.rs`: `press`, `click`, `draw`,
`idle`, `has`, `changed`, `escapes()`, `cancels()`):

- `escape_on_changed_reference_reverts`: Clear, then Escape on Change… →
  `!changed(FIELD)`, `has("db-clear-publisher_id")`, `trigger_focused`;
  and pick-then-Escape the same.
- `escape_with_picker_open_only_closes`: Clear, open the picker, Escape →
  `!is_open`, `changed(FIELD)` still true, `trigger_focused`; Escape again
  → `!changed(FIELD)`.
- `escape_on_clear_reverts_and_focuses_change`: prepare
  `"UPDATE book SET publisher_id = NULL WHERE id = 1"`; pick a publisher;
  focus `db-clear-publisher_id` (Tab from Change…); Escape →
  `!changed(FIELD)`, `!has("db-clear-publisher_id")`, `trigger_focused`.
- `escape_on_reference_stops_at_a_changed_field`: with a notice shown (as
  `escape_on_changed_closed_select_reverts_only` gets one: a first save's
  backup notice), Clear, Escape → reverted, `escapes()` and `cancels()`
  unchanged, `db-notice` still drawn; then Escape on the now unchanged
  Change… → the notice is dismissed.
- `escape_reverts_a_reference_on_the_create_form`: New book, choose a
  publisher, Escape → back to its start, trigger focused.

Run: `cargo test -p filemanager tools::dbmanager::view`, then
`cargo test --workspace`.

## States covered

Reference field: unchanged (Escape propagates), changed by pick, changed
by Clear, changed on the create form (Escape reverts, stops), saving
(stops, no revert); popover open (Escape closes only); focus after revert
from Change… and from Clear, with Clear present or gone.

## Out of scope

- Link-field references (`view/link_fields.rs`, also over
  `reference_control`): no link-field editor reverts on Escape today; a
  link row's change is undone with its Undo button. Not changed here.
- Any visual change, copy, model or fixture change.
