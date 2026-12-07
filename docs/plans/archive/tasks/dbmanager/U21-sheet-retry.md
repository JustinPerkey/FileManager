# U21 — Database Manager: the failed sheet's Try again reads the object again

Status: done (archived). Previous status: approved 2026-12-04 (user, AskUserQuestion: "Approve all (Recommended)"); reviewed and landed (c4992ff). Accepted deviation: the button also carries `.debug_selector("db-sheet-failed-retry")` so the test helpers can find it.
Written 2026-12-04 by the planner at the orchestrator's request (view wiring
and tests only, no design decision; the control, its copy and its tooltip are
already approved).
Project: dbmanager   Depends on: **dbmanager M26**:
`DbmanagerModel::{can_retry_object, retry_object}` and
`FixtureEnv::fail_object_reads(count)` in
`crates/filemanager/src/tools/dbmanager/{model.rs,fixtures.rs}`. Stop and
report if either is missing. May run beside gpui-migration U21 (disjoint
files: that task edits `view/tests/tooltips_frame.rs`, not the files below).

## Goal

Draw the failed sheet's Try again (`db-sheet-failed-retry`) whenever the
object's read failed, and make it read the object again, with a view test
that proves it is drawn, explains itself and works.

## Context

### What is wrong today

`crates/filemanager/src/tools/dbmanager/view/sheet.rs`, the
`SheetKind::Failed` arm (about line 209): the error banner
(`db-sheet-failed-banner`) gets the action button `db-sheet-failed-retry`
(`text::TRY_AGAIN`, `.tooltip(text::SHEET_RETRY_TOOLTIP)`, tagged) only
`if data.can_retry`, and its click calls `DbmanagerModel::try_again`.
`view/workspace.rs` fills `can_retry: model.can_try_again()` (about line
332; field doc "A retry is on offer (a refused save that can be sent
again)", about line 166). `can_try_again` / `try_again` are the **save**
retry (a save refused as `Busy`), which never coexists with a failed object
read, so the button is never drawn and, if drawn, would send a save.

### The decision (the user, 2026-12-04)

"Re-read the object (Recommended)": the failed sheet's Try again re-reads
the object that failed to load. The button's approved copy stays:
label `text::TRY_AGAIN` ("Try again"), tooltip `text::SHEET_RETRY_TOOLTIP`
("Read this object again").

### The model API it calls (M26; read only)

`crates/filemanager/src/tools/dbmanager/model.rs`:

- `can_retry_object(&self) -> bool` — the current place is an object whose
  read failed (`object()` is `Some(ObjectLoad::Failed)`) and no write runs.
- `retry_object(&mut self, cx)` — clears the error banner, reads the object
  again through the worker (`object()` becomes `Loading`, then `Loaded`,
  `Gone` or `Failed`), raises `FocusHint::SheetHeading`; a no-op when
  `can_retry_object()` is false.
- `try_again` / `can_try_again` are unchanged and stay the frame's Busy
  banner (`view/banners.rs`, `db-busy-try-again`); do not touch that use.

`crates/filemanager/src/tools/dbmanager/fixtures.rs`:
`FixtureEnv::fail_object_reads(&self, count: usize)` — the next `count`
`object` reads of any backend of the env fail with `Busy`.

### Rules that bind it

- The tooltip rules (unchanged from U19/U20): `.tooltip(what)` on the
  button; no reason (the button is never disabled); the label stays
  visible; it is a standard `FmButton`, so it keeps its Tab stop and Enter /
  Space activate it. No new key, no new Tab stop elsewhere, no token,
  colour or layout change.
- The every-control test rule: "no control lacks a tooltip"; assert
  `controls()` non-empty only in a state that draws buttons (the failed
  sheet draws this one). Call `fm_ui::probe::begin_frame()` before each draw
  whose `probe::controls()` or `probe::tooltip` you read.
- Assert copy through the constants (`text::SHEET_RETRY_TOOLTIP`,
  `fm_ui::text::button_tooltip`), never a string literal.
- Views do not call the backend; the click calls the model only.
- `cargo fmt` clean; clippy `pedantic` with `-D warnings`.

## Files

Edit (all under `crates/filemanager/src/tools/dbmanager/view/`):

- `workspace.rs` — `can_retry: model.can_retry_object()`; the field's doc
  becomes "The object's read failed and can be read again (the failed
  sheet's Try again)". Keep the field name unless renaming it is a
  one-line change (`can_reread` is fine; nothing else reads it).
- `sheet.rs` — the click calls `DbmanagerModel::retry_object` (through
  `v.model.update(cx, DbmanagerModel::retry_object)`, as today's call to
  `try_again`). Nothing else in the arm changes.
- `tests.rs` — the new tests, next to
  `object_load_failed_shows_banner_not_gone` (about line 1313).

Do not touch: `banners.rs` (its Busy Try again stays on `try_again`),
`view/tests/tooltips_frame.rs` and `view/tests/tooltips_sheet.rs`
(gpui-migration U21 edits `tooltips_frame.rs` in parallel), any model,
`text.rs`, fixture or backend file (the implementer's), `crates/fm-ui/`.

## Skill

None for the code. No visual change: the button and banner already exist
and are already designed; there is nothing to `critique` until layout L6
renders the dbmanager images (no failed-sheet scenario is added here).

## Acceptance criteria

1. On an object place whose read failed, the failed sheet draws
   `db-sheet-failed-retry` inside `db-sheet-failed-banner`; its recorded
   tooltip is `button_tooltip(Some(text::SHEET_RETRY_TOOLTIP), None, None)`.
2. Clicking it reads the object again: once idle the sheet is loaded
   (`db-sheet-loaded`, `db-sheet-title` drawn), `db-sheet-failed` is gone,
   `model.error()` is `None`, and the place is unchanged.
3. If the retried read fails again, the failed sheet and its Try again are
   drawn again.
4. The frame's Busy banner (`db-busy-try-again`) still sends the save
   again: `busy_banner_try_again_saves_again` passes unedited.
5. Keyboard: the button is reachable by Tab like the other banner actions
   (default `FmButton` Tab stop) and labelled "Try again" with its tooltip;
   after a successful retry the focus goes to the sheet heading (M26's
   `FocusHint::SheetHeading`, applied by the existing hint handling).
6. `cargo fmt --all --check`,
   `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
   `cargo clippy -p fm-shoot --all-targets -- -D warnings` and
   `cargo test --workspace` pass, including
   `view/tests/tooltips_frame.rs`'s failed-sheet state (it now draws this
   button, which has its tooltip).

## Tests proving completion

New, in `crates/filemanager/src/tools/dbmanager/view/tests.rs` (helpers
there: `open_labelled`, `idle`, `has`, `click`, `draw`; `host.env` is the
`FixtureEnv`):

- `failed_sheet_try_again_reads_the_object_again` — `open_labelled(cx,
  "book", "The Quiet Harbour", "")`; `host.env.fail_object_reads(1)`;
  `host.model.update(vcx, DbmanagerModel::reload)`; idle; assert
  `has("db-sheet-failed")` and `has("db-sheet-failed-retry")`;
  `fm_ui::probe::begin_frame()`, draw, assert
  `fm_ui::probe::tooltip("db-sheet-failed-retry")` equals
  `button_tooltip(Some(text::SHEET_RETRY_TOOLTIP), None, None)`; click it;
  idle; criterion 2 (and `focused(vcx, &host, sheet_focus)` for criterion
  5's focus, as `sheet_heading_hint_focuses_h2` does).
- `failed_sheet_try_again_that_fails_again_shows_it_again` —
  `fail_object_reads(2)`; reload; click; idle; criterion 3.

Command: `cargo test -p filemanager dbmanager::view` while iterating, then
`cargo test --workspace`.

## States covered

- Error: the failed sheet with Try again (both tests).
- Loading: the retried read in flight shows the loading sheet (existing
  behaviour; no new assertion required).
- Success: the object loaded after the retry.
- Empty: not applicable.

## Out of scope

- Any model, copy or fixture change (M26 did them).
- A screenshot scenario of the failed sheet.
- The Busy banner and the save retry.
