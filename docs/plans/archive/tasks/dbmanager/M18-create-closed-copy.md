# M18 — Database Manager: the "creating closed" copy and a fixture that makes Books read-only

Status: done (archived). Previous status: approved (2026-12-03, the human, by direct answer); proposed (2026-12-03, planner, at the orchestrator's request: the
backend half of the ui-designer's decision of 2026-12-03 for a new-object
place with no draft; small backend work that touches no view file).
Project: dbmanager   Depends on: dbmanager U8 (landed, f4fe5a7: the create
form; `DbmanagerModel::new_object`, `can_create`, `cancel_new`,
`draft_label` and `recheck_after_reload` in
`crates/filemanager/src/tools/dbmanager/model.rs`), dbmanager M17 (landed,
bc343f1: `copy_error_summary_heading` in
`crates/filemanager/src/tools/dbmanager/tests.rs`, the model for the copy
test below)

## Goal

Two additions the view needs before it can draw the "creating closed" state
of a new-object place (`Place::New { table }`) that holds no draft:

1. the copy constant `text::CREATE_NOT_ALLOWED`;
2. a test fixture method `FixtureEnv::edit_config_book_read_only` that makes
   the Books table read-only in the fixture's config, so a test can make
   Books non-creatable and reload.

No model change and no view change.

## Context

### Why (the spec this implements)

`Place::New { table }` can hold no draft: when a config reload makes the
table non-creatable while a clean create form is open
(`recheck_done` in `model.rs`, the `Place::New` arm, drops a clean draft
whose table is no longer creatable and keeps the place), or when
Back/Forward returns to a `Place::New` after the table became non-creatable
(`start_new_draft` returns early when `!self.can_create(table)`). The
decision: the place stays, and the view (a later ui-implementer task) says,
in the sheet column, "New objects can no longer be created in this table.",
then on its own line `model.table_read_only_reason(table)` when that is
`Some`, and offers one Back button (`text::BACK`, calling
`model.cancel_new(cx)`). The model already does all of that; only the copy
and a test fixture are missing.

### 1. `text::CREATE_NOT_ALLOWED`

In `crates/filemanager/src/tools/dbmanager/text.rs`, in the block headed
`// U8: create` (beside `CREATE`, `CREATING`, `REQUIRED`, `NOT_SAVED_YET`),
add, with a doc comment:

```rust
/// The sheet's line for a new-object place whose table can no longer
/// create objects (a reload, or Back/Forward, after creating was turned off).
pub const CREATE_NOT_ALLOWED: &str = "New objects can no longer be created in this table.";
```

The text is exactly that, character for character (plain ASCII, ends with a
full stop). It is unused inside the crate until the view uses it; a `pub`
item gets no dead-code warning.

Copy test: in `crates/filemanager/src/tools/dbmanager/tests.rs`, in the copy
tests module (beside `copy_error_summary_heading`, around line 3764), add

```rust
#[test]
fn copy_create_not_allowed() {
    assert_eq!(
        text::CREATE_NOT_ALLOWED,
        "New objects can no longer be created in this table."
    );
}
```

No doc outside `docs/plans/` quotes this string (checked 2026-12-03:
`docs/manual/`, `docs/dbmanager-config.md` and the other docs do not), so no
doc changes.

### 2. `FixtureEnv::edit_config_book_read_only`

In `crates/filemanager/src/tools/dbmanager/fixtures.rs` (compiled only in test
and `test-support` builds), `impl FixtureEnv` has
`edit_config_book_pages_read_only(&self)` (around line 249): it rewrites the
fixture's config file (`self.config`) from `EXAMPLE_CONFIG` (the text of
`examples/dbmanager/example.toml`) with one `replacen`, asserts the text
changed, and writes it. Add a sibling right after it, same shape and doc
style:

```rust
/// Rewrites the config so the book table is read-only: Books is still
/// listed and browsable, and no book can be created, edited or deleted.
///
/// # Panics
/// If the config cannot be written.
pub fn edit_config_book_read_only(&self) {
    let text = EXAMPLE_CONFIG.replacen(
        "[tables.book]\n",
        "[tables.book]\nmode = \"read-only\"\n",
        1,
    );
    assert_ne!(text, EXAMPLE_CONFIG, "the example config has the table");
    std::fs::write(&self.config, text).expect("the edited fixture config");
}
```

Why this works: in `examples/dbmanager/example.toml` the line
`[tables.book]` (line 43) is followed by `object_name`, `label`,
`allow_delete` and `field_order`, and has no `mode` key, so the insertion
adds no duplicate key; the `\n` after `]` makes the match unique (the
`[tables.book.fields.*]` headers do not match). Table `mode = "read-only"`
is valid (`docs/dbmanager-config.md`, the `[tables.<name>]` table: "listed
and browsable, nothing changes"). The model then reports
`table_read_only_reason("book") == Some(text::TABLE_READ_ONLY)` ("This table
is read-only in the config.", through `text::table_read_only_reason`'s
`TableMode::ReadOnly` arm), and `can_create("book")` is false (it requires
`table_read_only_reason(table).is_none()`).

Do **not** change `edit_config_book_pages_read_only`, the example config file,
or `FixtureDbmanager::simulate_config_edit` (which keeps calling the pages
variant: the screenshot harness's `dbmanager-config-reloaded` scenario
depends on it).

### 3. The test that a reload makes Books non-creatable

In `crates/filemanager/src/tools/dbmanager/tests.rs`, beside the reload tests
(`reload_drops_edits_that_no_longer_apply`,
`config_changed_on_save_rechecks_without_retry`), add a `#[gpui::test]`
`reload_closes_creating_on_a_clean_new_form`, using the file's existing
helpers (`started`, `idle`, `act`, `read`, `place`):

1. `let (env, model, _) = started(cx);`
2. `act(cx, &model, |m, cx| m.new_object("book", cx)); idle(cx, &model);`
   then assert `place(cx, &model) == Place::New { table: "book".into() }`,
   a draft exists, and `can_create("book")` is true.
3. `env.edit_config_book_read_only();` then reload the way the watcher
   does: `cx.update(|cx| model.update(cx, DbmanagerModel::config_file_changed)); idle(cx, &model);`
   (`config_file_changed` is `pub(super)`, visible to this test module; the
   existing test around line 3302 calls it the same way).
4. Assert:
   - `read(cx, &model, |m| m.can_create("book"))` is false;
   - `read(cx, &model, |m| m.table_read_only_reason("book"))` is
     `Some(text::TABLE_READ_ONLY.to_owned())`;
   - the place is still `Place::New { table: "book".into() }`;
   - `read(cx, &model, |m| m.draft().is_none())` (the clean draft was
     dropped);
   - the notice is `Notice::ConfigReloaded { .. }` with an empty `dropped`
     list (the reload notice shows as usual; `recheck_done` sets it).
5. Then `act(cx, &model, DbmanagerModel::cancel_new); idle(cx, &model);`:
   the place is `Place::Table { table: "book".into() }` (Back works with no
   draft), and there is still no draft.

If any of these assertions fails, that is a model behaviour that differs
from the decision above: report it with the failing output, do not change
the model or weaken the test.

### Rules that bind this task

- Rust is `cargo fmt` clean and passes clippy with `pedantic`,
  `-D warnings`; silence only with a scoped
  `#[expect(clippy::<lint>, reason = "...")]`, never a crate-wide `allow`.
- Every string a Database Manager view shows lives in the tool's `text.rs`;
  the public API of `model.rs` and `text.rs` is the boundary between the
  backend implementer and the ui-implementer (`CLAUDE.md`, Invariants). This
  task adds to that boundary and changes nothing in it.
- `fixtures.rs` stays behind `#[cfg(any(test, feature = "test-support"))]`
  (as it is today); nothing here reaches the release exe.
- Tests that touch the filesystem run in a temporary directory:
  `FixtureEnv` already owns one (`self.dir`), and its config file is in it;
  never the real config path.
- **Shared checkout.** A ui-implementer (dbmanager U9) is editing
  `crates/filemanager/src/tools/dbmanager/view/` in the same working tree.
  Do not touch any file under `view/` (including `view/tests.rs` and
  `view/tests/`). If a build or test fails in a `view/` file, that is the
  other run's work in progress: wait and re-run, do not fix it. Format only
  your own files (`rustfmt --edition 2021 <file>…`), not with
  `cargo fmt --all` (it would rewrite the other run's files);
  `cargo fmt --all --check` is still the acceptance check. Commit only your
  paths with `git commit -m "…" -- <path>…`; never `git commit -a`,
  `git add -A` or `git add .`.

## Files

Edit: `crates/filemanager/src/tools/dbmanager/text.rs` (`CREATE_NOT_ALLOWED`
only), `crates/filemanager/src/tools/dbmanager/fixtures.rs`
(`edit_config_book_read_only` only),
`crates/filemanager/src/tools/dbmanager/tests.rs` (the copy test and the
reload test).

Do not touch: anything under `crates/filemanager/src/tools/dbmanager/view/`,
`model.rs`, `draft.rs`, `backend.rs`, `examples/`, other tools,
`crates/fm-ui`, `crates/fm-shoot`, `crates/fm-dbmanager`, `docs/`,
`CLAUDE.md`.

## Acceptance criteria

- `text::CREATE_NOT_ALLOWED` exists, is public, documented, and equals
  "New objects can no longer be created in this table." exactly.
- `FixtureEnv::edit_config_book_read_only(&self)` exists, is public and
  documented (with a `# Panics` section), and after it plus a config reload
  the model reports Books as read-only and non-creatable.
- `edit_config_book_pages_read_only` and every existing test are unchanged
  and pass.
- `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`;
  `cargo clippy -p fm-shoot --all-targets -- -D warnings` (the harness
  builds the app with `test-support`, so `fixtures.rs` is linted there too);
  `cargo test --workspace`.

## Tests proving completion

- New: `copy_create_not_allowed` (item 1).
- New: `reload_closes_creating_on_a_clean_new_form` (item 3).
- Run: `cargo test -p filemanager tools::dbmanager::tests::copy`,
  `cargo test -p filemanager tools::dbmanager::tests::reload`, then
  `cargo test --workspace`.

Existing tests that may need refactoring: none.

## Compatibility and regressions

- Additive only: a new constant and a new test-only method. No behaviour,
  copy or model change; the release exe is unaffected (the fixture is not
  compiled into it).

## Out of scope

- The view: the `SheetKind::CreateClosed` sheet, its Back button, its probe
  tags and view tests are dbmanager U12 (item 16), a ui-implementer task
  that runs after this one.
- Any change to `Place::New` handling in the model.
- The documentation (`docs/manual/`): gpui-migration M13.

## Risks

- `cargo test --workspace` compiles the view files the U9 run may be
  editing; a red build there is not this task's (see "Shared checkout").
