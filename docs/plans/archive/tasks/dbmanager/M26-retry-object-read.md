# M26 — Read a failed object again: `retry_object` and `can_retry_object`

Status: done (archived). Previous status: approved 2026-12-04 (user, AskUserQuestion: "Approve all (Recommended)"); reviewed and landed (a6b3125).
Project: dbmanager   Depends on: none (M25 and U20 landed). Blocks: dbmanager
U21 (the sheet's Try again calls what this task adds). May run beside
gpui-migration M28 (disjoint files).

## Goal

Give the model a public "read this object again" for an object place whose
read failed, with the fixture hook that makes an object read fail, so the
failed sheet's Try again (`db-sheet-failed-retry`) can re-read the object and
be tested.

## Context

### The gap (found in the U19/U20 reviews, 2026-12-04)

The failed sheet (`view/sheet.rs`, `SheetKind::Failed`, drawn when
`model.object()` is `Some(ObjectLoad::Failed)`) has a banner whose action is
Try again (`db-sheet-failed-retry`, tooltip `text::SHEET_RETRY_TOOLTIP`
"Read this object again"). Today the button is drawn only when
`data.can_retry` (`view/workspace.rs`: `can_retry: model.can_try_again()`),
and it calls `DbmanagerModel::try_again`. Both belong to the **save** retry:

- `DbmanagerModel.retry: Option<SaveRequest>` is set only in `save_failed`
  when a save is refused with `DbmanagerErrorKind::Busy` (`model.rs`, about
  line 2751); the object then stays `ObjectLoad::Loaded`.
- `enter` (about line 1265) clears `retry`, and `fetch_object` /
  `object_done` (about lines 1404–1440) are the only path to
  `ObjectLoad::Failed`.

So `can_try_again()` is never true on a failed sheet: the button is never
drawn, and if it were, it would send a save, not read the object.

### The decision (the user, 2026-12-04, AskUserQuestion)

"Re-read the object (Recommended)": option (a). The failed sheet's Try again
re-reads the object that failed to load, through a separate model operation;
it does not hang off the save retry. The button's approved copy
(`text::TRY_AGAIN`, `text::SHEET_RETRY_TOOLTIP`) is unchanged.

### The rules this task implements

1. **`pub fn can_retry_object(&self) -> bool`** — true exactly when the
   current place is `Place::Object { .. }`, `self.object` is
   `Some(ObjectLoad::Failed)`, and no write is in progress
   (`!self.write_in_progress`). It does not depend on the error kind (planner
   decision: one simple rule; when the failure is `SchemaChanged` the frame's
   schema banner still offers Reload database, and a re-read that fails again
   shows the failure again) and not on whether the error banner was
   dismissed.
2. **`pub fn retry_object(&mut self, cx: &mut Context<Self>)`** — when
   `can_retry_object()` is false, does nothing (no request, no notify needed).
   Otherwise:
   - clears the model-wide error banner (`self.error = None`), as
     `try_again` does: the failure it reported is being retried;
   - reads the current place's object again through the existing
     `fetch_object(table, key, cx)` (it sets `ObjectLoad::Loading`, a new
     `object_seq`, and goes through `self.request`, so through
     `fm_ui::jobs::Worker`; no new backend call);
   - raises `FocusHint::SheetHeading` (`self.focus_hint`), as entering an
     object place with a hint does, because the Try again button that had
     the focus leaves the tree when the sheet loads;
   - does **not** touch the history, the cursor, `list_states`,
     `link_editors` or `reopen_linked` (so viewing lists that were open
     before a database Reload whose object read failed open again when the
     retried read succeeds; `apply_view` already consumes `reopen_linked`),
     and does not clear `retry` (the save retry; it is `None` here anyway);
   - calls `cx.notify()`.
3. The answer is handled by the existing `object_done`: success →
   `apply_view` (a fresh draft when the table is editable, the many-to-many
   pages read); `UnknownObject` → `ObjectLoad::Gone`; any other error →
   `ObjectLoad::Failed` with the banner (`fail_db` / `fail`, which raises
   `FocusHint::ErrorBanner` and bumps `error_generation`). A stale answer
   (the user navigated away while the retried read was in flight) is dropped
   by the existing `object_seq` check.
4. **`try_again` / `can_try_again` are unchanged**: they remain the Busy
   **save** retry, used by the frame's Busy banner (`view/banners.rs`,
   `db-busy-try-again`). Fix only their doc comments if they mention the
   sheet. Do not rename them.
5. **Fixture hook** in `crates/filemanager/src/tools/dbmanager/fixtures.rs`
   (test and `test-support` builds, like the rest of the file):
   `FixtureEnv::fail_object_reads(&self, count: usize)` — the next `count`
   `object` reads through **any** backend of this env return
   `Err(DbmanagerError::new(DbmanagerErrorKind::Busy, <a short message>))`
   without reaching the core; then reads go through again. Shared state as
   `panic_open_of` is (an `Arc<AtomicUsize>` field on `FixtureEnv`, cloned
   into every backend), honoured in `impl DbmanagerBackend for
   FixtureDbmanager`'s `object`. `Busy` is the realistic transient read
   failure (another program holds a lock); with no save retry pending the
   frame shows it as a plain error banner (`view/banners.rs`, `Failure::of`
   gives `Other` because `can_try_again()` is false). Document it in the
   method's doc comment, including that it affects only `object`, not
   `list`, `m2m_options` or any write.

### Binding rules (from `CLAUDE.md`, restated)

- No blocking I/O on the UI thread: the re-read goes through `fetch_object`
  and `self.request` (`fm_ui::jobs::Worker`). No new backend method.
- The boundary with the ui-implementer is the public API of `model.rs` and
  `text.rs`. This task adds two public model methods and no copy. The view
  change (the button drawn when `can_retry_object()`, calling
  `retry_object`) is dbmanager U21, the ui-implementer's; this task touches
  no view file.
- Tests that touch the filesystem run in a temp dir: `FixtureEnv` does.
- `cargo fmt` clean; clippy with `pedantic`, `-D warnings`; no crate-wide
  `allow` (a scoped `#[expect(clippy::…, reason = "…")]` only when right).
- A changed string in `text.rs` must be intended: none is changed here.

## Files

Edit:

- `crates/filemanager/src/tools/dbmanager/model.rs` — `can_retry_object`,
  `retry_object` (put them beside `object()` in the "the object" section,
  with doc comments); doc comments of `try_again` / `can_try_again` / the
  `retry` field if they need "save" made explicit.
- `crates/filemanager/src/tools/dbmanager/fixtures.rs` — the
  `fail_object_reads` hook (field on `FixtureEnv`, initialised in `new`,
  read in `FixtureDbmanager::object`).
- `crates/filemanager/src/tools/dbmanager/tests.rs` — the model tests below
  (a `// ---- M26: reading a failed object again ----` section).
- `docs/dbmanager.md` — "Model operations", "Places and lists" table: after
  the `object` row add
  `| can_retry_object | The current object's read failed and can be read again. |`
  and
  `| retry_object | Reads the current object again after a failed read (the failed sheet's Try again). |`
  (with the names in backticks, like the other rows); in "Save and
  conflicts", make the `try_again` row read "Sends the save a `Busy` answer
  refused again, unchanged (the Busy banner's Try again)."

Do not touch: anything under `crates/filemanager/src/tools/dbmanager/view/`
or `crates/filemanager/src/app/view/` (the ui-implementer's; no view test
either); `text.rs`; `backend.rs`; `crates/fm-ui/`; `crates/fm-dbmanager/`;
`crates/fm-shoot/`.

## Acceptance criteria

1. On a `Loaded` fixture, after `env.fail_object_reads(1)` and opening a
   book object, `object()` is `Some(ObjectLoad::Failed)`, `error()` is a
   `ViewError::Dbmanager` with kind `Busy`, `can_retry_object()` is true and
   `can_try_again()` is false.
2. `retry_object` then reads the object again: once idle, `object()` is
   `Loaded` with the same key, `error()` is `None`, `can_retry_object()` is
   false, the place and the whole history are unchanged (no new history
   entry), a draft exists (Books is editable in the example config), and the
   focus hint taken after it is `FocusHint::SheetHeading`.
3. While the retried read is in flight (closed `fm_ui::jobs::WorkerGate`),
   `object()` is `Some(ObjectLoad::Loading)` and `can_retry_object()` is
   false.
4. A retried read that fails again leaves `ObjectLoad::Failed`, sets the
   error again, increases `error_generation()`, and `can_retry_object()` is
   true again.
5. `retry_object` is a no-op where it does not apply: on a loaded object, on
   `Place::Table`, on `Place::Tables`, on a new-object place, and on a gone
   object — no backend `object` read is made (prove it with a read counter
   or a closed gate showing no new request) and the state is unchanged.
6. Navigating away while a retried read is in flight drops its answer (the
   new place's state is not overwritten).
7. The Busy save retry is unchanged: `busy_try_again_repeats_request`, the
   other model tests that call `try_again` / `can_try_again`, and the view
   test `busy_banner_try_again_saves_again` pass unedited.
8. `fail_object_reads` affects only `object` reads, only `count` of them,
   for every backend made from the env.
9. `cargo fmt --all --check`,
   `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
   `cargo clippy -p fm-shoot --all-targets -- -D warnings` and
   `cargo test --workspace` pass.

## Tests proving completion

New, in `crates/filemanager/src/tools/dbmanager/tests.rs` (helpers there:
`started`, `choose`, `open_object`, `act`, `read`, `idle`, `hint`, `place`,
`rowid`):

- `failed_object_read_can_be_retried` — criteria 1 and 2.
- `retried_object_read_is_loading_until_read` — criterion 3 (pattern of the
  existing gated tests, e.g. `object_entry_list_is_loading_until_read`).
- `retried_object_read_that_fails_again_stays_failed` —
  `fail_object_reads(2)`; criterion 4.
- `retry_object_does_nothing_off_a_failed_sheet` — criterion 5 (each place
  kind in turn; for the gone object, delete the row with `env.exec` and
  reload, as existing gone tests do).
- `leaving_drops_a_retried_read` — criterion 6 (gate closed, `retry_object`,
  then `choose` another table, open the gate, idle, assert the place and
  `object()` are the new place's).
- `fail_object_reads_counts_and_spares_other_reads` — criterion 8 (a list
  read and a second object read go through after `fail_object_reads(1)` is
  used up; a backend made by `env.backend()` after arming sees the failure).

Command: `cargo test -p filemanager dbmanager` while iterating, then
`cargo test --workspace`.

## Out of scope

- The view: drawing Try again on the failed sheet when `can_retry_object()`
  and calling `retry_object` is dbmanager U21 (it also adds the view test).
  Until U21 lands the button stays undrawn, as today.
- Any change to the frame banners, the save retry or the copy.
- Retrying a failed list, picker, referenced-by or checklist read (each has
  its own retry already).

## Risks

- `fail_object_reads` lives in `fixtures.rs`, which is compiled into the
  `test-support` feature (the fm-shoot harness): keep it inert unless armed
  (count 0 by default).
- A test that arms the hook must open the object **after** arming; a read
  already in flight is not affected.
- Do not reach the failure by dropping tables: a re-read would fail for the
  same reason, which cannot prove the retry works.
