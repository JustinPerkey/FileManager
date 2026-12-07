# M2 — `notify-debouncer-mini` 0.8 (notify 9) in fm-core's file watcher, and `rust-version` 1.92

Status: approved (2026-12-07, the human's answers to the plan's questions, relayed by the orchestrator)
Project: dependency-upgrade   Depends on: M1 (landed: `Cargo.lock`
refreshed to the latest semver-compatible versions). Must land before M3
(the GPUI upgrade), which brings in notify 9 through gpui-component;
landing M2 first leaves exactly one `notify` in the lock.

## Goal

Move the workspace's `notify-debouncer-mini` requirement from 0.7.0 to
0.8.0, adapt `FileWatcher` in `crates/fm-core/src/watch.rs` to the new
event type, treat the new "rescan" notification as a possible change to
the watched file, and raise the workspace `rust-version` to 1.92.

## Context

**What changes upstream** (from the crates' changelogs, 2026-11-21):

- `notify-debouncer-mini` 0.8.0 uses `notify` 9.0.0 and `notify-types`
  2.3.1, and **requires Rust 1.91**.
- `DebounceEventResult` is now `Result<DebouncedEventBatch, notify::Error>`
  instead of `Result<Vec<DebouncedEvent>, _>`. `DebouncedEventBatch` is
  re-exported by `notify_debouncer_mini` and is:
  ```rust
  #[non_exhaustive]
  pub enum DebouncedEventBatch {
      Events(Vec<DebouncedEvent>),
      /// Events may have been missed; applies to every watched path. Sent
      /// at once, without waiting for the debounce timeout.
      Rescan,
  }
  ```
  `#[non_exhaustive]` means a `match` needs a wildcard arm.
- `DebouncedEvent`, `DebouncedEventKind::{Any, AnyContinuous}`,
  `DebouncedEvent::new`, `new_debouncer(Duration, handler)`,
  `Debouncer::watcher()`, `notify::Watcher::{watch, unwatch}`,
  `RecursiveMode` and `RecommendedWatcher` are unchanged for our use.
- `Config::default()` now excludes access events (we never relied on
  them: a write, create, remove or rename is what we watch for).
- notify 9 behaviour notes that touch us: on Windows, watches on files in
  one directory share a parent-directory watch, buffers are 64 KiB, and
  watching a missing path returns `ErrorKind::PathNotFound` instead of
  `Generic` (we only turn errors into strings); event paths keep the
  registered path, including a relative root (we watch `.` when the file
  has no parent; we compare only `file_name()`, so this is safe).

A trial compile (Rust 1.100.1, the bump applied to a scratch copy of
`main` at dddafa3) failed in exactly two places, both in
`crates/fm-core/src/watch.rs`: the two handler closures pass the batch to
`is_file_change(&events, &name)`, which takes `&[DebouncedEvent]`:
- `FileWatcher::start`, the `Direct` path (`if let Ok(events) = res`);
- `FileWatcher::start_following` (`res.is_ok_and(|events| ...)`).
Nothing else in the workspace uses the crate
(`grep -rn notify_debouncer crates` lists only `watch.rs`).

**The decision on `Rescan`** (a planning decision; do not revisit it here): a rescan means
the watcher may have missed events, so the file may have changed without
us seeing it. It counts as a change of the watched file:
- in the `Direct` path, `on_change()` is called;
- in the `Following` path, the closure sends `true` (a file event), so the
  helper thread moves the watch as needed and reports the change when the
  watch is at the parent, exactly as for an `Events` batch naming the
  file.
The wildcard arm (a future variant) is treated the same way as `Rescan`:
we cannot tell what it means, and a reported change is the safe side.
What a reported change does today, unchanged by this task: the Database
Manager re-reads its config and compares hashes, so an unchanged file
does nothing visible (`config_file_changed` in
`crates/filemanager/src/tools/dbmanager/model.rs`); the Tar Packager
raises its "changed on disk" banner, from which the user reloads
(`file_changed` in `crates/filemanager/src/tools/tarpack/model.rs`). A
rescan is rare (an OS buffer overflow), so a spurious banner is accepted.
`Err(_)` stays as it is: no `on_change` in the `Direct` path, `false` sent
in the `Following` path.

**`rust-version`.** The root `Cargo.toml` says
`rust-version = "1.90"`, with the comment "Oldest toolchain the code (and
its tests) builds with". That is already untrue on `main`: the Linux test
graph holds `oo7` 0.6.0 (rust-version 1.92, through `gpui-pre-linux`)
and `notify-types` 2.3.1 (1.91). After this task `notify` 9 (1.91) is a
direct dependency of fm-core. Set it to `"1.92"`, keeping the comment.
Nothing in CI tests an old toolchain; CI uses latest stable.

**Rules that bind this task** (from `CLAUDE.md`):
- fm-core is a domain crate: it never depends on `gpui-pre`,
  `gpui-pre-platform` or `gpui-component`, not even in tests.
- Clippy `pedantic` with `-D warnings`; scoped
  `#[expect(clippy::<lint>, reason = "...")]` only when silencing is right.
- Tests that touch the filesystem run in a temp directory they create.
- Unit tests are self-contained: their data is inline in the test code.
- No blocking I/O on the UI thread: unchanged here (the models already
  start the watcher off the UI thread).
- You own `Cargo.toml`, `Cargo.lock` and `crates/fm-core`. Commit only
  your own paths with `git commit -- <path>...`.

**Toolchain.** Stable Rust ≥ 1.92 (`rustc --version`; `rustup update
stable` if older).

## Files

- `Cargo.toml` (root): `notify-debouncer-mini = "0.8.0"` in
  `[workspace.dependencies]`; `rust-version = "1.92"` in
  `[workspace.package]`.
- `Cargo.lock`: by `cargo update -p notify-debouncer-mini` (or the build
  doing it); no other crate should move. If others do, list them.
- `crates/fm-core/src/watch.rs`: the handler closures, one new pure
  function, its tests.
- `CLAUDE.md`: no change needed (it names the crate without a version).

Do not touch `crates/filemanager`, `crates/fm-ui`, any view, or the GPUI
pins.

## What to build

In `watch.rs`:

1. Import `DebouncedEventBatch` from `notify_debouncer_mini`.
2. Add a pure function next to `is_file_change`, for example
   ```rust
   /// Whether a debouncer batch may mean the file named `name` changed:
   /// a settled event for it, a rescan (events may have been missed), or a
   /// batch kind this version does not know.
   pub(crate) fn batch_touches_file(batch: &DebouncedEventBatch, name: &OsStr) -> bool
   ```
   with `Events(events) => is_file_change(events, name)`, `Rescan => true`
   and `_ => true`. Keep `is_file_change` and its doc comment as they are.
3. Use it in both closures: `Direct` calls `on_change()` when
   `matches!(&res, Ok(b) if batch_touches_file(b, &name))`; `Following`
   sends `res.is_ok_and(|b| batch_touches_file(&b, &name))`.
4. Update the module's and `FileWatcher::start`'s doc comments to say a
   rescan counts as a change.

## Acceptance criteria

1. The root `Cargo.toml` has `notify-debouncer-mini = "0.8.0"` and
   `rust-version = "1.92"`; `cargo tree --locked -p fm-core -e normal`
   shows `notify-debouncer-mini v0.8.x` over `notify v9.x`. The lock still
   holds `notify` 8 for gpui-component 0.10 (`cargo tree --locked -i
   notify@8.2.2` names only gpui-component); that duplicate is expected
   and goes away in M3.
2. `FileWatcher`'s public API (`start`, `path`, `DEBOUNCE`) is unchanged;
   no caller outside fm-core changes.
3. A `Rescan` batch makes `on_change` fire in the `Direct` path and makes
   the `Following` path behave as for a file event.
4. All pass from the workspace root:
   ```sh
   cargo fmt --all --check
   cargo clippy --workspace --exclude fm-shoot --all-targets --locked -- -D warnings
   cargo clippy -p fm-shoot --all-targets --locked -- -D warnings
   cargo nextest run --workspace --locked --profile ci   # or: cargo test --workspace --locked
   cargo test --doc --workspace --locked
   ```
5. CI's "fm-* crates must not depend on the GPUI stack" step passes for
   fm-core:
   ```sh
   for dep in gpui-pre gpui-pre-platform gpui-component; do
     cargo tree --locked -p fm-core -i "$dep" -e normal,build,dev   # must print "did not match any packages"
   done
   ```
   and the other three graph steps of the `linux` job in
   `.github/workflows/ci.yml` still pass (run them verbatim).

## Tests proving completion

In `crates/fm-core/src/watch.rs` `mod tests` (inline data, no fixtures):

- `rescan_counts_as_a_change`: `batch_touches_file(&DebouncedEventBatch::Rescan, OsStr::new("m.toml"))` is true.
- `events_batch_uses_the_settled_rule`: an `Events` batch with only an
  `AnyContinuous` event for `m.toml`, or only an `Any` event for
  `other.toml`, is false; one with an `Any` event for `/w/m.toml` is true.
- The existing tests stay and pass unchanged:
  `watcher_emits_once_per_edit`,
  `follower_moves_down_and_never_recurses`,
  `missing_parent_watches_ancestor_then_file_appears`,
  `whole_chain_appearing_at_once_is_reported`,
  `existing_parent_unchanged_behaviour`,
  `only_a_settled_change_to_the_manifest_counts`.
- The models' watcher tests in `crates/filemanager` (Database Manager
  config watcher, Tar Packager manifest watcher) pass unchanged.

Command: `cargo test -p fm-core watch` for the focused run, then the full
commands of acceptance criterion 4.

## Out of scope

- The GPUI stack, gpui-component, `windows` (M3); CI actions (M4).
- Raising `rust-version` beyond 1.92 (M3 does that, for GPUI).
- Changing how the models react to a change.
- notify 9's new options (`Config::with_event_kinds`, user data, Windows
  extended information): not needed.

## Risks

- **Timing tests.** The watcher tests sleep and wait up to 5 s; notify 9
  changed inotify internals (Linux) and the Windows backend (shared
  parent watches, no idle polling). If a timing test becomes flaky, report
  it with the failure; do not lengthen timeouts silently.
- **Windows only in CI.** The Windows backend of notify 9 is exercised
  only by `windows-test` (nextest on `windows-2025`); Linux proves inotify.
- **A spurious "changed on disk" banner** in the Tar Packager after a
  rescan: accepted (see Context).
- **MSRV.** Contributors on a toolchain older than 1.92 now get cargo's
  "requires rustc 1.92" error instead of a later compile error. Intended.
