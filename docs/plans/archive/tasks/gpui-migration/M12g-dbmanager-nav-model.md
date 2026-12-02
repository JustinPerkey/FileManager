# M12g — Database Manager: Back/Forward neighbours, the list's own error, three nav strings

Status: done (archived). Previous status: approved (2026-11-29; from the dbmanager U3 review of b9e50ec)
Project: gpui-migration   Depends on: M12f (landed), dbmanager U3 (landed as b9e50ec). Lands before the dbmanager U3 review follow-up.

## Goal

Give the Database Manager's view what it currently has to reconstruct or
guess. The changes are in the model (`apps/filemanager/src/tools/dbmanager/model.rs`)
and the copy (`apps/filemanager/src/tools/dbmanager/text.rs`):

- the place Back and Forward lead to;
- whether the current table's list failed;
- three strings the navigation needs.

This task changes no view code. The view adopts it in a later UI run.

## Context

Read `CLAUDE.md` (layout of `apps/filemanager/src/tools/dbmanager/`,
invariants), then the model's history section (`// ---- history ----`:
`history()`, `place()`, `can_back()`, `can_forward()`, `back`, `forward`,
the private `history: Vec<Place>` and `cursor: usize`, and the push and
reset helpers) and the lists section (`ListState`, `list_state`,
`set_search`, `set_offset`, `fetch_list`, `list_done`, `fail`, `fail_db`).

### 1. Back and Forward neighbours

**The problem.** The view's `neighbours()` in
`tools/dbmanager/view/workspace.rs` rebuilds the private cursor. It looks
for the current place in `history()` and checks the two `can_*` flags.

- A place visited twice can match the wrong index, so the tooltip names the
  wrong neighbour.
- When no index matches (for example after an object's label changed), it
  falls back to an empty string, which gives "Back to  (Alt+Left)".

**The change.** Add two methods:

```rust
/// The place Back leads to, if any.
#[must_use]
pub fn back_place(&self) -> Option<&Place>;    // history[cursor - 1] when cursor > 0
/// The place Forward leads to, if any.
#[must_use]
pub fn forward_place(&self) -> Option<&Place>; // history[cursor + 1] when it exists
```

They agree with `can_back()` and `can_forward()` by construction:
`back_place().is_some() == can_back()`, and likewise for Forward. Keep both
`can_*` methods. Do not make the cursor public.

### 2. The list's own error

**The problem.** `ListState` has no error. The view decides that a list
failed from "no page, not loading, and the model-wide `error()` is set". An
unrelated failure, such as a failed save, then shows in the list pane as a
list failure.

**The change.**

- Add `pub error: Option<ViewError>` to `ListState`. Its doc comment is
  "The last read of this list failed; cleared by the next read".
- `fetch_list` clears it when it starts a read, together with setting
  `loading`.
- `list_done` sets it on `Ok(Err(e))` and `Err(e)`. Build the `ViewError`
  the same way `fail_db` and `fail` do today, including the config location
  that `fail_db` adds. Factor out a small helper that builds the
  `ViewError` without storing it, so both paths share it.
- `list_done` clears it on success.
- **Decided: a list read failure no longer sets the model-wide `error`.** It
  does not bump `error_generation` and does not set
  `FocusHint::ErrorBanner`. The list pane shows the failure with its own
  "Try again". The retry is the existing `set_offset(table, offset)` with
  the current offset, which reads again.
- A stale reply (an older `seq`) changes nothing, as today.

Every other failure path (object, referenced-by, save, delete, picker,
config) keeps using the model-wide error exactly as it does now.

### 3. Copy in `text.rs`

The view never joins copy strings: each displayed string is one `text.rs`
value or function result. Add these three:

| Name | Text | Used for |
|---|---|---|
| `TABLES_LABEL` | `"Tables"` | the accessible name of the table-nav listbox |
| `TABLES_PLACE` | `"Tables"` | the name of `Place::Tables` in "Back to …" / "Forward to …" (the view uses `TITLE`, "Database Manager", today, which names the tool, not the place) |
| `CRUMB_SEPARATOR` | `"/"` | the breadcrumb separator drawn between crumbs |

`TABLES_LABEL` and `TABLES_PLACE` have the same text today. Keep them as
two constants because they can diverge.

`breadcrumb(table, object)` stays, for code that needs the whole string as
one value. If it formats with a literal `" / "`, make it use
`CRUMB_SEPARATOR`.

## Files

- Edit: `apps/filemanager/src/tools/dbmanager/model.rs`,
  `apps/filemanager/src/tools/dbmanager/text.rs`,
  `apps/filemanager/src/tools/dbmanager/tests.rs`.
- Do not touch: `tools/dbmanager/view/` (the UI follow-up owns it), other
  tools, `crates/`, `docs/plans/`.
- If changing the model breaks a view test under `tools/dbmanager/view/`
  (for example a list-error test that relied on the model-wide error), mark
  that test `#[ignore = "dbmanager U3 follow-up: list error moves to ListState"]`.
  Do not edit view code, and name the test in the PR.

## Acceptance criteria

- `back_place` and `forward_place` return the cursor's neighbours, including
  when the same place appears twice in the history.
- A list read failure sets only that table's `ListState::error`, and the
  next read clears it.
- A failed save while a list is loaded leaves every `ListState::error` as
  `None`.
- The three constants exist with the stated text.
- fmt (linux job); clippy pedantic `-D warnings`; `cargo test --workspace`.

## Tests proving completion

In `tools/dbmanager/tests.rs`:

- `back_forward_place_follow_cursor`: visit A, B, A, then Back. The test
  asserts `back_place` is A, `forward_place` is A (the second visit), and
  the cursor is in the middle. Also check both are `None` at the ends.
- `back_place_agrees_with_can_back`: check this along a walk.
- `list_failure_is_on_the_list_state`: the fixture backend fails a list
  read. The test asserts the `ListState::error` is set, `error()` is
  `None`, and there is no `ErrorBanner` hint.
- `list_retry_clears_error`.
- `save_failure_is_not_a_list_error`.
- `copy_nav_strings`: checks the three constants and that `breadcrumb` uses
  `CRUMB_SEPARATOR`.

## Existing tests that may change

- Model tests that asserted a list failure through `error()`: move them to
  `ListState::error`.
- If a view test breaks, `#[ignore]` it as described in "Files".

## Compatibility

There is no boundary or ts-rs change: this is GPUI-app code only. The Tauri
app is untouched.
