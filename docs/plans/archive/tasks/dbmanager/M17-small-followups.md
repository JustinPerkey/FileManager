# M17 — Database Manager: starter config readable by all on Unix; one M16 test assertion; the error-summary heading in text.rs

Status: done (archived). Previous status: implemented and reviewed on the branch (bc343f1; the reviewer approved it 2026-12-03), not yet merged to main. Previous status: approved (2026-12-03, the human, by direct answer); proposed (2026-12-03, planner, at the orchestrator's request: small
backend work that can run in the same checkout as the dbmanager UI tasks
because it touches no view file). Amended 2026-12-03: item 3 (the
error-summary heading), after U6 landed in commit cefa3f2.
Project: dbmanager   Depends on: gpui-migration M12d (landed:
`Core::edit_config_target` and `write_starter` in
`crates/fm-dbmanager/src/tool/core.rs`), dbmanager M16 (landed, commit
7d53e74: `M2mState.error` and its tests in
`crates/filemanager/src/tools/dbmanager/tests.rs`), dbmanager U6 (landed,
commit cefa3f2: `crates/filemanager/src/tools/dbmanager/view/error_summary.rs`)

## Goal

Three independent follow-ups: on Unix, the starter config that **Edit
config** creates is mode 0644, not 0600; the M16 test
`m2m_panic_is_unexpected_on_the_m2m_state` also checks that the focus hint is
not the error banner; and the error summary's heading becomes a public
constant in the tool's `text.rs`.

## Context

### 1. The starter config's mode on Unix (from the M12d review, 2026-11-27)

Developer mode's **Edit config** calls `Core::edit_config_target`
(`crates/fm-dbmanager/src/tool/core.rs`, around line 369). When the app-wide
config file does not exist, it creates the folder and then the commented
starter file through the private function `write_starter` (around line 554):

```rust
fn write_starter(path: &Path, fill: impl FnOnce(&mut std::fs::File) -> std::io::Result<()>)
    -> std::io::Result<()> {
    let dir = /* path's parent, or "." */;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    fill(temp.as_file_mut())?;
    temp.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}
```

`NamedTempFile::new_in` creates the file with mode 0600 on Unix, so a starter
in `/etc/filemanager` (the config location off Windows) is readable only by
the account that created it, and every other account's app would find the
config unreadable and fail closed (everything read-only). This affects Linux
and macOS only; FileManager ships for Windows, where nothing changes.

Change, under `#[cfg(unix)]` only:

- Before `persist_noclobber`, set the temp file's permissions to 0644:
  `temp.as_file().set_permissions(std::fs::Permissions::from_mode(0o644))?`
  (with `use std::os::unix::fs::PermissionsExt;` inside the cfg'd block).
  Use `set_permissions` rather than `tempfile::Builder::permissions`: an
  explicit chmod is not reduced by the process umask, so the mode is 0644
  whatever the umask is.
- A failure of `set_permissions` is returned like any other write error; the
  temp file is then removed by its drop, as today (the existing test
  `starter_write_failure_leaves_no_file` in the same file covers that path).
- Windows code is unchanged. No other behaviour of `edit_config_target`
  changes: it never overwrites an existing file (`persist_noclobber`), and it
  reports permission problems as today.

### 2. The focus-hint assertion in the M16 panic test (from the M16 review)

M16 moved a failed many-to-many options read from the global error banner to
the relation's own `M2mState.error`
(`crates/filemanager/src/tools/dbmanager/model.rs`, `m2m_done`): a failure
never calls `fail`/`fail_db`, so `error()`, `error_generation()` and the
focus hint are untouched. In `crates/filemanager/src/tools/dbmanager/tests.rs`,
`m2m_failure_is_on_the_m2m_state` (around line 4285) checks all three, and
drains any earlier hint first with `let _ = hint(cx, &model);` before opening
the object, then asserts
`assert_ne!(hint(cx, &model), Some(FocusHint::ErrorBanner));`.

`m2m_panic_is_unexpected_on_the_m2m_state` (around line 4343; the `Flaky`
backend's `panic_m2m` flag makes `m2m_options` panic) checks the error and
`error_generation` but not the hint. Add the same two lines: `let _ =
hint(cx, &model);` before `open_object(..)`, and the `assert_ne!` on the
hint at the end. No other test changes; the model is not changed (if the
new assertion fails, that is a model bug: report it with the failing output
rather than weakening the test).

### 3. The error-summary heading is copy in `text.rs` (from the U6 review)

Every string the Database Manager's views show belongs in
`crates/filemanager/src/tools/dbmanager/text.rs` (the boundary between the
backend implementer and the ui-implementer is the public API of `model.rs`
and `text.rs`; CLAUDE.md, Invariants). U6's error summary
(`crates/filemanager/src/tools/dbmanager/view/error_summary.rs`, line ~21)
holds its heading as a private view constant:

```rust
const HEADING: &str = "Nothing was saved. Fix the problems below and save again.";
```

Add to `text.rs`, in the block headed `// U6: save bar, conflicts` (beside
`NO_UNSAVED_CHANGES` and `SAVING`), with a doc comment:

```rust
/// The heading of the error summary above the fields after a refused save.
pub const ERROR_SUMMARY_HEADING: &str =
    "Nothing was saved. Fix the problems below and save again.";
```

The text is exactly the view's (no copy change). Do **not** edit
`error_summary.rs`: switching the view to `text::ERROR_SUMMARY_HEADING` is a
later ui-implementer change (dbmanager U12). Until then the constant is
unused inside the crate, which is fine for a `pub` item (no dead-code
warning). Add one assertion to the copy tests in
`crates/filemanager/src/tools/dbmanager/tests.rs` (beside
`copy_editor_strings`, or a new `copy_error_summary_heading`):
`assert_eq!(text::ERROR_SUMMARY_HEADING, "Nothing was saved. Fix the problems below and save again.");`.
No doc outside `docs/plans/` quotes the string (checked 2026-12-03).

### Rules that bind this task

- Rust is `cargo fmt` clean and passes clippy with `pedantic`,
  `-D warnings`; silence only with a scoped
  `#[expect(clippy::<lint>, reason = "...")]`, never a crate-wide `allow`.
- Tests that touch the filesystem run in a temporary directory they create
  (the existing `Fx` fixture of `crates/fm-dbmanager/src/tool/tests.rs` does
  so); never real user files, never the real `/etc/filemanager`.
- The domain crate `fm-dbmanager` gains no dependency (`tempfile` is already
  one of its normal dependencies).
- **Shared checkout.** One or two ui-implementers (dbmanager U7, U11) may
  be editing `crates/filemanager/src/tools/dbmanager/view/` in the same
  working tree at the same time. Do not touch any file under `view/`. If a build or test
  fails in a `view/` file, that is the other run's work in progress: wait and
  re-run, do not fix it. Format only your own files
  (`rustfmt --edition 2021 <file>…`), not with `cargo fmt --all` (it would
  rewrite the other run's files); `cargo fmt --all --check` is still the
  acceptance check. Commit only your paths with
  `git commit -m "…" -- <path>…`; never `git commit -a`, `git add -A` or
  `git add .`.

## Files

Edit: `crates/fm-dbmanager/src/tool/core.rs` (`write_starter`),
`crates/fm-dbmanager/src/tool/tests.rs` (the new test),
`crates/filemanager/src/tools/dbmanager/tests.rs`
(`m2m_panic_is_unexpected_on_the_m2m_state`, and the heading assertion),
`crates/filemanager/src/tools/dbmanager/text.rs` (`ERROR_SUMMARY_HEADING`
only).

Do not touch: anything under `crates/filemanager/src/tools/dbmanager/view/`
(`error_summary.rs` included), `model.rs`, `fixtures.rs`, other tools, `crates/fm-ui`,
`crates/fm-shoot`, `docs/`, `CLAUDE.md`.

## Acceptance criteria

- On Unix, a starter config created by `Core::edit_config_target` has mode
  `0o644` (`metadata.permissions().mode() & 0o777`), whatever the umask.
- On Windows, `write_starter` compiles to the same code as before (the
  change is entirely under `#[cfg(unix)]`).
- `m2m_panic_is_unexpected_on_the_m2m_state` asserts that the focus hint
  after the panicking read is not `Some(FocusHint::ErrorBanner)`, and passes.
- `text::ERROR_SUMMARY_HEADING` exists, is public, documented, and equals
  the view's current heading character for character.
- `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`;
  `cargo clippy -p fm-shoot --all-targets -- -D warnings`;
  `cargo test --workspace`.

## Tests proving completion

- New, in `crates/fm-dbmanager/src/tool/tests.rs`, `#[cfg(unix)]`:
  `starter_is_world_readable`: `Fx::new(None)`, then
  `fx.core().edit_config_target()` creates the starter (`created == true`);
  the file's `mode() & 0o777 == 0o644`. Beside the existing
  `edit_config_creates_starter_when_missing` and `starter_is_inert`.
- Changed: `m2m_panic_is_unexpected_on_the_m2m_state` (above).
- The heading assertion (item 3).
- Run: `cargo test -p fm-dbmanager tool`,
  `cargo test -p filemanager tools::dbmanager::tests::m2m`, then
  `cargo test --workspace`.

## Out of scope

- Any view or model change, and any copy change beyond adding
  `ERROR_SUMMARY_HEADING`; the view's switch to it (dbmanager U12); the
  documentation (gpui-migration M13).
- The mode of other files the app writes (backups, state files): unchanged.

## Risks

- `cargo test --workspace` compiles the view files a UI run may be editing; a red
  build there is not this task's (see "Shared checkout").
- A umask-independent 0644 is deliberate: a config must be readable by every
  account that runs the app, and the Database Manager config holds table
  and field settings, not secrets.
