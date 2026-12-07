# M16 — Database Manager: the model, copy and fixture the remaining views need

Status: done (archived). Previous status: implemented and reviewed on the branch (7d53e74; the reviewer approved it 2026-12-03), not yet merged to main. Previous status: approved (2026-12-03, the human, by direct answer; proposed 2026-12-03 by the planner, from the ui-designer's decisions of
2026-12-03 after the planner's check of U5–U14)
Record corrected 2026-12-03 (planner, after the M16 review): the
`EmptyRecent` acceptance goes through `FixtureDbmanager::from_fixture`, and
`Flaky` has a panic flag (`panic_m2m`) as well as the fail flag, as landed
in commit 7d53e74. The review's one follow-up (the focus-hint assertion in
`m2m_panic_is_unexpected_on_the_m2m_state`) is dbmanager M17.
Project: dbmanager   Depends on: gpui-migration M12a–M12d, M12f and M12h
(landed: `crates/filemanager/src/tools/dbmanager/{model.rs,text.rs,fixtures.rs}`),
gpui-migration M3d (landed: key-cap labels, `text::NEW_KEYS`), layout L3
(landed: the app is `crates/filemanager`, lib `fm_app`; the shared UI is
`crates/fm-ui`). Must land **before** dbmanager U7, U8, U9 and U14, which
stop and report if it has not.

## Goal

Four small backend changes in the Database Manager's app module so the
ui-implementer can build U7 (reference picker), U8 (create), U9 (checklists)
and U14 (screenshot scenarios) without writing copy or reaching into the
model: a per-relation error on `M2mState`, `new_object_tooltip` without its
key suffix, the Change… tooltip string, and a fixture state with nothing open
and two recent databases.

## Context

FileManager is a Windows-only GPUI app; the Database Manager tool lives in
`crates/filemanager/src/tools/dbmanager/`. `model.rs` (`DbmanagerModel`) holds
all behaviour; `text.rs` holds every string the views show; `fixtures.rs`
builds fixture backends (a real `fm_dbmanager::tool::Core` over a temp-dir
database) for tests and the screenshot harness (`crates/fm-shoot`). The views
(`view/`) are the ui-implementer's and are not touched here. The boundary
between the two implementers is the public API of `model.rs` and `text.rs`
(CLAUDE.md, Invariants).

### 1. `M2mState.error`: checklist read errors are per relation (for U9)

Design decision (2026-12-03): a failed many-to-many options read is shown in
that relation's checklist section, with Try again, exactly as the object list
(`ListState.error`), Referenced by (`RefList.error`) and the picker
(`PickerState.error`) already do. It no longer goes to the global error
banner.

Today (`model.rs`, around lines 172–181 and 1603–1650):

```rust
pub struct M2mState { pub search: String, pub linked_only: bool, pub offset: u64,
                      pub page: Option<M2mPage>, pub loading: bool, seq: u64 }
```

`fetch_m2m` sets `seq` and `loading`; `m2m_done` on `Ok(Err(e))` calls
`self.fail_db(e, cx)` and on `Err(e)` (the job panicked or stopped)
`self.fail(e.into(), cx)`, which set the model's `error()`, bump
`error_generation` and set `FocusHint::ErrorBanner`.

Change:

- Add `pub error: Option<ViewError>` to `M2mState`, documented like
  `ListState.error`: "The last read of this relation failed; cleared by the
  next read." `M2mState` keeps its derives (`Clone, Debug, Default,
  PartialEq`).
- `fetch_m2m` sets `state.error = None` when it starts a read (with
  `loading = true`), so a Try again clears the message at once.
- `m2m_done`, when `seq` matches: `loading = false`; `Ok(Ok(page))` sets
  `page = Some(page)` and `error = None`; `Ok(Err(e))` sets
  `error = Some(self.db_view_error(e))` (compute it before taking the mutable
  borrow, as `list_done` does); `Err(e)` sets `error = Some(e.into())`. A
  failure **keeps** `page` as it was (the last page read, or `None`). It
  never calls `fail`/`fail_db`: `error()`, `error_generation()` and the
  focus hint are untouched.
- No new method. Try again in the view is
  `set_m2m_query(relation, &state.search, state.linked_only, state.offset, cx)`,
  which already re-reads the same page through `fetch_m2m`.
- Places where `M2mState` is created (`M2mState { linked_only,
  ..M2mState::default() }`) need no change; a stale `seq` still drops a
  late result.

### 2. `new_object_tooltip` without the key suffix (for U8 and U12)

Design decision (2026-12-03): the **New** button is built like every other
shortcut button, `.tooltip(text::new_object_tooltip(..))` plus
`.shortcut(fm_ui::text::key_hint(text::NEW_KEYS))`, and the button composes
"New object in Books. Shortcut: Ctrl+N" (`fm_ui::text::shortcut_tooltip`).
So the tip itself must not carry the keys.

Today (`text.rs`, around line 879):

```rust
pub fn new_object_tooltip(table: &str) -> String {
    format!("New object in {table} ({})", key_hint(NEW_KEYS))
}
```

Change it to return `format!("New object in {table}")`, with a doc comment
saying the button adds the shortcut through `.shortcut(..)`. `key_hint` is
then unused in `text.rs`: change the import on line 13 to
`use fm_ui::text::Keys;` (clippy fails on an unused import). `NEW_KEYS` and
its `SHORTCUTS` row stay as they are.

### 3. The Change… tooltip (for U7)

U7 gives the reference field's **Change…** button the tooltip "Choose
another <object>", and `text.rs` has no string for it. Add, in the
"U7: reference picker" block of `text.rs` (beside `CHANGE` and `CHOOSE`):

```rust
/// The tooltip of a reference field's Change… button, from the target
/// table's noun rule: "Choose another author" when the target has an
/// `object_name`, else "Choose another object in Authors".
#[must_use]
pub fn change_reference_tooltip(object_name: Option<&str>, table: &str) -> String
```

Same noun rule as `new_button` / `new_title` (a `Some` that is empty or
whitespace counts as `None`; the name is trimmed). `table` is the target
table's display name. The view will call it as
`text::change_reference_tooltip(tv.object_name.as_deref(), &tv.display_name)`
with `tv = model.table_view(<the field's foreign_key.table>)`; when there is
no `TableView` for the target it passes the field's
`foreign_key.table_display_name` (or the table name) and `None`.

The Clear button's tooltip already exists (`text::clear_field(field)`,
"Clear <field>"); nothing to add for it.

### 4. A fixture with nothing open and two recent databases (for U14)

The `dbmanager-empty` screenshot shows the empty state with **two** recent
databases and the config line. `DbmanagerFixture::Empty` remembers none, and
the tool core (`fm_dbmanager::tool::Core::start`, in
`crates/fm-dbmanager/src/tool/core.rs`) reopens the most recent database on
the first `session()` call, so a remembered list alone would open one. What
the screenshot shows is the state after the user pressed Close database:
`Core::close` drops the session and slot but keeps the recent list.

Add a variant to `DbmanagerFixture` (in `fixtures.rs`):

```rust
/// Nothing open, the example config, and two recent databases
/// (`library.db`, then `archive.db`): as after Close database.
EmptyRecent,
```

- `FixtureEnv::new(EmptyRecent)`: the example config (`EXAMPLE_CONFIG`);
  a second database `archive.db` in the same temp dir, built from the same
  `SCHEMA`; then remember both as an earlier run would, by opening
  `archive.db` and then `library.db` through `env.core().open(..)`, so the
  recent list is `[library.db, archive.db]`. Keep `env.db` the
  `library.db` path. Every path is inside the fixture's temp dir.
- `FixtureDbmanager` gets a private `close_on_start: bool`, set by
  `from_fixture` for `EmptyRecent` only. Its `session()` does, the first
  time only (`std::mem::take`): `self.real.session()` then returns
  `self.real.close()`; afterwards it forwards as today. This runs on the
  model's `Worker`, like every backend call; nothing new runs on the UI
  thread.
- `open_recent(0)` / `open_recent(1)` then open `library.db` /
  `archive.db` as for any user.
- Extend the module doc of `fixtures.rs` with one sentence for
  `EmptyRecent` (its first `session` call opens and closes the example
  database, a few milliseconds: a scenario adds `Step::Wait(200)` after
  `SelectTool`, as for a loaded list).
- The display paths are the fixture's fake root (`C:\Fixture\library.db`,
  `C:\Fixture\archive.db` on Windows), from `Core::with_display_root`, as
  today.

The harness selects a fixture through `fm_app::tools::BackendSet`
(`FixtureId::Dbmanager(DbmanagerFixture::…)`, `crates/filemanager/src/tools/mod.rs`);
a new variant needs no change there.

### Docs that quote the changed copy

Checked 2026-12-03: `docs/manual/user-manual.md` has no Database Manager
chapter yet (gpui-migration M13 writes it later) and quotes neither string;
`docs/dbmanager-config.md` line ~286 says the app can say "New author"
instead of "New object in Authors", which stays true (that is the button's
tooltip text without the keys). `docs/gpui-test-ledger.md` names none of the
tests below. So no doc changes; do not edit `docs/dbmanager-config.md`
(another task, M15, is changing it).

### Rules that bind this task

- Rust is `cargo fmt` clean and passes clippy with `pedantic`,
  `-D warnings`; silence only with a scoped
  `#[expect(clippy::<lint>, reason = "...")]`.
- No filesystem or blocking I/O on the UI thread: backend calls go through
  `fm_ui::jobs::Worker` (unchanged here; the fixture's extra work is inside
  backend methods).
- Tests that touch the filesystem run in a temporary directory they create
  (the fixtures' temp dirs); never real user files.
- Paths stay `Path`/`PathBuf`; display strings are for display only.
- Copy changes are reviewed: the reviewer checks that the changed
  `text.rs` strings are intended (they are: this plan).
- The views are not touched; the domain crates are not touched.

## Files

Edit, under `crates/filemanager/src/tools/dbmanager/`: `model.rs`
(`M2mState`, `fetch_m2m`, `m2m_done`), `text.rs` (`new_object_tooltip`, the
import, `change_reference_tooltip`), `fixtures.rs` (`EmptyRecent`,
`close_on_start`, module doc), `tests.rs` (the tests below; the `Flaky`
test backend gains two flags for `m2m_options`, `fail_m2m` and `panic_m2m`, and every `Flaky { .. }`
literal gets the new field).

Do not touch: `view/` (the ui-implementer's), other tools, `crates/fm-ui`,
`crates/fm-shoot`, the domain crates, `docs/`.

## Acceptance criteria

- `M2mState` has `pub error: Option<ViewError>`. A failed options read sets
  it (database error with the config location, or `Unexpected` for a panic),
  leaves `page` as it was, and leaves `error()`, `error_generation()` and the
  focus hint unchanged. Starting a read clears it; a successful read leaves
  it `None` with the new page.
- `text::new_object_tooltip("Books") == "New object in Books"`.
- `text::change_reference_tooltip(Some("author"), "Authors") == "Choose another author"`,
  `text::change_reference_tooltip(None, "Authors") == "Choose another object in Authors"`,
  and `Some("  ")` behaves like `None`.
- `FixtureDbmanager::from_fixture(DbmanagerFixture::EmptyRecent)` (the
  constructor that sets `close_on_start`; `FixtureEnv::new(..).backend()`
  alone does not close) gives a snapshot with `open == false`, `database == None`,
  `state_warning == None`, config `Loaded`, and `recent` of length 2 whose
  first entry ends with `library.db` and second with `archive.db`, both under
  the fake root.
- `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`;
  `cargo clippy -p fm-shoot --all-targets -- -D warnings` (the app with
  `test-support`, where the fixtures build); `cargo test --workspace`.

## Tests proving completion

In `crates/filemanager/src/tools/dbmanager/tests.rs`:

- `m2m_failure_is_on_the_m2m_state`: open book 1 (Dune) with a `Flaky`
  backend whose new `fail_m2m` flag makes `m2m_options` return a
  `DbmanagerErrorKind::Busy` error; the relation `m2m:book_genre`'s
  `M2mState.error` is `Some`, `error()` is `None`, `error_generation()` is
  unchanged and the focus hint is not `ErrorBanner`.
- `m2m_retry_clears_error`: with the flag set, the error is shown; clear the
  flag, call `set_m2m_query` with the state's current values; the error is
  `None` as soon as the read starts (before `idle`), and after `idle` the
  page is `Some` and the error still `None`.
- `m2m_failure_keeps_the_last_page`: a first read succeeds; set the flag and
  page to offset 0 again (or search); after the failure `page` is the first
  page, `error` is `Some`.
- `m2m_panic_is_unexpected_on_the_m2m_state` (as
  `refby_panic_is_unexpected_on_the_ref_list`): with `Flaky`'s `panic_m2m`
  flag set, a panicking `m2m_options` gives `ViewError::Unexpected` on the state, not the banner.
- `copy_picker_create_checklist_strings`: its `new_object_tooltip`
  assertion becomes `"New object in Books"`; add the three
  `change_reference_tooltip` assertions above.
- `fixtures_cover_the_screenshot_states`: add the `EmptyRecent` case of the
  acceptance criteria, and that `open_recent(1)` then opens `archive.db`
  (`database.display` ends with `archive.db`, `open == true`).

Run: `cargo test -p filemanager tools::dbmanager`, then
`cargo test --workspace`.

## Out of scope

- Any view: the checklist's inline error and Try again (U9), the New button
  (U8), the Change… button (U7), the `dbmanager-empty` scenario (U14).
- A saved or created notice: decided against (no `Notice` variant, no
  rendering of `announcement()`).
- `docs/dbmanager-config.md` and the manual.

## Risks

- A view drawn before U9 lands has no checklist, so after this change a
  failed options read shows nowhere until U9; the global banner no longer
  reports it. U9 is next in the pipeline; accept the gap.
- The fixture's `session()` override must close only once, or the Recent
  menu's `open_recent` would be undone by a later `session()` call.
- `Flaky` gains two fields (`fail_m2m`, `panic_m2m`): every literal of it in `tests.rs` must set it
  (the compiler lists them).
