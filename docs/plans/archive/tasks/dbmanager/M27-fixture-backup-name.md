# M27 — A fixed backup name in the fixtures: `Core::with_backup_time` and the backup path through the display root

Status: done (archived). Previous status: approved 2026-12-04 by the user (AskUserQuestion: "Approve (Recommended)").
Project: dbmanager   Depends on: none (M26 landed). Blocks: the
`windows-build` determinism gate on L6's PR (#66). Touches no view file and
no scenario; may run beside any UI task.

## Goal

Make the `dbmanager-backup` screenshot the same on every run: in the
Database Manager fixtures the session's backup file gets a fixed UTC stamp,
and the backup path the notice shows goes through the core's display root
(the fake `C:\Fixture` root), exactly as the database and config paths
already do. The release app's behaviour does not change.

## Context

### The bug (L6's `windows-build`, PR #66, run 47427374554)

All 58 scenarios pass, but `compare-runs.ps1` (two harness runs compared)
fails on `dbmanager-backup.png`: 2252 differing pixels in the box
259,97–935,156 (the notice and the header). Run 1's notice reads
"A backup of the database was saved first:
E:\tmp\.tmpKNYhFP\library.db.20261204T212834Z.bak" and its header backup
line "…library.db.20261204T212834Z.bak"; run 2 has `.tmpBP7AmI` and
`20261204T213129Z`. Two things vary, and the manual image would also show a
real temp path and a real date:

1. **The stamp.** `ensure_backup` (`crates/fm-dbmanager/src/session/backup.rs`)
   names the backup `<file>.<stamp>.bak` and falls back to
   `fm_core::time::utc_stamp(SystemTime::now())` when it is given no stamp.
   The only way to give one is `Session::backup_stamp`
   (`crates/fm-dbmanager/src/session/mod.rs`, about line 168), a field that
   exists only under `#[cfg(test)]`; `save.rs` (about line 470) and
   `delete.rs` (about line 468) read it under `#[cfg(test)]` and pass `None`
   otherwise. The app's fixtures are compiled without `cfg(test)` of
   `fm-dbmanager`, so they cannot set it.
2. **The path.** `SaveResult::backup_created` and
   `DeleteResult::backup_created` (`Option<String>`) are built inside the
   session as `backup.display().to_string()` — the real path. The tool
   `Core` (`crates/fm-dbmanager/src/tool/core.rs`) has
   `with_display_root(real, shown)` (about line 100) and a private
   `display(&self, path) -> String` that every other path it shows goes
   through (the database slot, the config, the recent list), and
   `crates/filemanager/src/tools/dbmanager/fixtures.rs` (`FixtureEnv::core`)
   sets it to `shown_root()` (`C:\Fixture` on Windows, `/fixture` elsewhere).
   `Core::save` and `Core::delete` hand the session's result back unchanged,
   so the backup path skips the display root.

What shows where (read from the code; no view change is needed):

- The **notice** (`Notice::Backup { path }` and `Notice::Deleted { backup }`
  in `model.rs`, copy `text::backup_notice` / `text::deleted_notice`) shows
  `backup_created` verbatim: it needs both fixes.
- The **header backup line** (`view/header.rs`, tag `db-backup-line`) shows
  `text::backup_line(<file name>)` of `DbmanagerSnapshot::backup_path`
  (a `PathBuf`, the real path); only the file name is drawn, so the fixed
  stamp alone makes it deterministic. Its tooltip shows the full real path;
  no scenario hovers it (the harness parks the cursor outside the window).
  Changing that tooltip is out of scope (see the end).

### The decisions

1. **`Core::with_backup_time(self, at: SystemTime) -> Core`** in
   `crates/fm-dbmanager/src/tool/core.rs`, a builder beside
   `with_display_root`, not behind any `cfg`. Doc comment: "Fixtures: every
   session this core opens names its backup with `at`'s UTC stamp instead of
   the current time. The app never sets it." It takes a `SystemTime`, not a
   string, so the stamp is always `utc_stamp`'s `yyyymmddThhmmssZ` (type
   safety: no fixture can put an arbitrary string in a file name). The core
   stores `backup_time: Option<SystemTime>` (default `None`).
2. **Every session the core opens gets it.** `Core::new_session` (today an
   associated fn called from `start`, `open`/drop (about line 279) and
   `reload` (about line 331)) takes the core's `backup_time` as a parameter
   (or becomes a method; the implementer's choice, as long as all three
   callers pass through it) and sets the new session's stamp with
   `fm_core::time::utc_stamp(at)` when it is `Some`. A reload's adopted
   backup is unaffected (it keeps its existing path).
3. **`Session::backup_stamp` is no longer test-only.** Remove the
   `#[cfg(test)]` on the field and its initialiser in `Session::open`, and
   replace the `#[cfg(test)] let stamp = …; #[cfg(not(test))] let stamp: Option<String> = None;`
   pairs in `save.rs` and `delete.rs` with a plain
   `let stamp = self.backup_stamp.clone();`. Add a `pub(crate)` setter
   (e.g. `pub(crate) fn set_backup_stamp(&mut self, stamp: Option<String>)`)
   for the tool core; the field stays private to the session module (the
   existing session tests in `session/tests/save.rs` keep assigning it
   directly). Update the field's doc comment from "Tests: …" to "The backup
   name's timestamp; `None`: the current time." `after_backup` stays
   `#[cfg(test)]`. `ensure_backup` and `take_backup` do not change; the
   `-1`, `-2` … suffixes still guarantee a backup never replaces a file.
4. **The backup path through the display root.** In `Core::save` and
   `Core::delete`, on `Ok(mut result)`, when `result.backup_created` is
   `Some`, replace it with `self.display(<the session's backup_path()>)`
   (the session that just wrote is still `self.session`). Without a display
   root `display` returns `to_string_lossy()`, which equals today's
   `display().to_string()`, so the release app's notice is unchanged. The
   session's own `backup_created` (domain API) stays the real path; only the
   tool core maps it, as it maps every other path it shows.
   `DbmanagerSnapshot::backup_path` stays the real `PathBuf` (the delete
   dialog and the header take its file name; nothing parses it).
5. **The fixtures use it.** In `crates/filemanager/src/tools/dbmanager/fixtures.rs`
   add a constant, e.g.
   `const FIXTURE_BACKUP_TIME: Duration = Duration::from_secs(1_773_480_600);`
   (2026-03-14 09:30:00 UTC, stamp `20260314T093000Z`), and in
   `FixtureEnv::core` chain `.with_backup_time(UNIX_EPOCH + FIXTURE_BACKUP_TIME)`
   after `.with_display_root(..)`. Also `backend_without_config_path`
   (it builds its own `Core::new`): give it the same two builders, so no
   fixture backend names a backup by the clock or shows a real temp path.
   Add one sentence to the module doc ("Display paths are fake: …"): backups
   are named with the fixed stamp `20260314T093000Z`, so the backup notice
   reads `C:\Fixture\library.db.20260314T093000Z.bak`. Expose the stamp to
   the app's tests as `pub const FIXTURE_BACKUP_STAMP: &str = "20260314T093000Z";`
   (or a `pub fn`) next to the constant, with a test that it equals
   `utc_stamp` of the time (so the two cannot drift).
6. **The release app never sets it.** `RealDbmanager::new`
   (`crates/filemanager/src/tools/dbmanager/backend.rs`) is unchanged. A test
   in the app proves that no source file under `crates/filemanager/src`
   other than `tools/dbmanager/fixtures.rs` contains `with_backup_time` or
   `with_display_root` (walk the tree from `env!("CARGO_MANIFEST_DIR")`, the
   pattern `crates/filemanager/src/tools/mod.rs` (about line 228) and
   `app/dirs.rs` (about line 117) already use for their source checks).
   `fixtures.rs` itself is compiled only for test and `test-support` builds,
   so the release exe has no caller.

### Binding rules (from `CLAUDE.md`, restated)

- The domain crates never depend on `gpui-pre`, `gpui-pre-platform` or
  `gpui-component`, not even in their tests. This task adds no dependency.
- The release exe never contains the `test-support` features or the harness;
  the new builder is plain API, called only from `fixtures.rs`
  (test / `test-support` only), and the test in decision 6 guards that.
- Paths are handled as the platform's path type: the core maps the backup's
  `PathBuf` through `strip_prefix` (its existing `display`), never by
  editing a display string. Code that renders a path does not assume UTF-8
  (`to_string_lossy`).
- Destructive operations are never silent: the backup still never replaces
  an existing file (a fixed stamp makes a second backup in the same folder
  take `-1`, which must stay so).
- Tests that touch the filesystem run in a temp dir they create (the `Fx`
  helper in `tool/tests.rs` and `FixtureEnv` do).
- The boundary with the ui-implementer is the public API of `model.rs` and
  `text.rs`: this task changes neither (no new model item, no copy change).
  No view file, no `crates/fm-shoot/src/scenarios/` change.
- `cargo fmt` clean; clippy with `pedantic`, `-D warnings`; no crate-wide
  `allow` (a scoped `#[expect(clippy::…, reason = "…")]` only when right).

## Files

Edit:

- `crates/fm-dbmanager/src/session/mod.rs` — ungate `backup_stamp`, doc
  comment, `pub(crate)` setter.
- `crates/fm-dbmanager/src/session/save.rs`, `session/delete.rs` — read the
  stamp without `cfg` (the `after_backup` hook keeps its `cfg(test)`).
- `crates/fm-dbmanager/src/tool/core.rs` — `backup_time` field,
  `with_backup_time`, pass it through `new_session`, map `backup_created`
  in `save` and `delete`.
- `crates/fm-dbmanager/src/tool/tests.rs` — the domain tests below.
- `crates/filemanager/src/tools/dbmanager/fixtures.rs` — the fixed time,
  the builders in `core()` and `backend_without_config_path()`, the module
  doc sentence, the public stamp constant.
- `crates/filemanager/src/tools/dbmanager/tests.rs` — the app tests below.

Do not touch: `crates/fm-dbmanager/src/session/backup.rs` (no change
needed), `backend.rs`, `model.rs`, `text.rs`, anything under `view/`,
`crates/fm-shoot/` (the `dbmanager-backup` scenario in
`crates/fm-shoot/src/scenarios/dbmanager.rs` uses `F::Loaded`, saves, and
waits for `db-notice` and `db-backup-line`; it already goes through
`FixtureEnv::core`, so it needs no change), `docs/`.

**Docs.** `docs/dbmanager.md` does not change: no module is added or moved
(the module map's `session/` and `tool/` rows still hold), the release
behaviour in "Recovery" (`<file>.<UTC timestamp>.bak`, the notice names the
backup file) is unchanged, and the fixture builders are not documented there
(`with_display_root` is not either). The fixtures' own module doc is the
place, and decision 5 updates it. `CLAUDE.md` does not change.

## Acceptance criteria

1. A core with `with_backup_time(t)` names its session's first backup
   `<db file>.<utc_stamp(t)>.bak`; a second session (open the same database
   again) with the same time in the same folder gets `…-1.bak` and the first
   file is untouched.
2. The stamp survives a reload: a core with `with_backup_time(t)` whose
   database is reloaded (`Core::reload`) before its first write still names
   the backup with `t`.
3. With `with_display_root(real, shown)`, `Core::save`'s and
   `Core::delete`'s `backup_created` is the backup path under `shown`
   (`shown.join(<file name>)` as a string), while
   `session().backup_path` is the real path and exists.
4. Without either builder, behaviour is today's: `backup_created` equals
   `backup_path.display().to_string()` (the existing
   `backup_path_after_first_save` passes unedited) and the stamp is the
   current time (a backup name's stamp lies between `utc_stamp` of the time
   before and after the save).
5. In the app, a `Loaded` fixture's first save sets `Notice::Backup` with
   `path == shown_root().join(format!("library.db.{FIXTURE_BACKUP_STAMP}.bak"))`
   as a string, and the snapshot's `backup_path` file name is
   `library.db.<FIXTURE_BACKUP_STAMP>.bak`; two separate `FixtureEnv`s give
   the same notice copy. The first delete's `Notice::Deleted { backup }` is
   the same shown path.
6. No file under `crates/filemanager/src` except
   `tools/dbmanager/fixtures.rs` mentions `with_backup_time` or
   `with_display_root`.
7. The existing session tests that set `backup_stamp`
   (`backup_name_never_replaces`, `backup_failure_blocks_write` in
   `session/tests/save.rs`) and the view test
   `backup_notice_and_header_line_after_first_save` pass unedited.
8. `cargo fmt --all --check`,
   `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
   `cargo clippy -p fm-shoot --all-targets -- -D warnings` and
   `cargo test --workspace` pass.

## Tests proving completion

New, in `crates/fm-dbmanager/src/tool/tests.rs` (helpers there: `Fx`,
`author_change`, `rk`, `baks`; deletes use `member` row 2, as
`delete_stale_config_hash_reloads_and_refuses` does):

- `backup_time_names_every_sessions_backup` — criterion 1.
- `backup_time_survives_reload` — criterion 2.
- `backup_created_goes_through_display_root` — criterion 3 for a save and,
  on a fresh core, for a delete (compare with
  `format!("/fixture{}t.db.<stamp>.bak", std::path::MAIN_SEPARATOR)`, as
  `display_root_maps_paths` does).
- `backup_stamp_defaults_to_now` — criterion 4's clock half.

New, in `crates/filemanager/src/tools/dbmanager/tests.rs` (helpers there:
`started`, `open_book`, `type_in`, `save_and_idle`, `snapshot`, `read`,
`member_recording`, `open_object`, `act`, `idle`):

- `fixture_backup_notice_is_fixed` — criterion 5 for the save (extend or
  sit beside `first_save_shows_backup_notice`), including two envs giving
  the same copy.
- `fixture_delete_notice_backup_is_fixed` — criterion 5 for the delete
  (the `delete_success_replaces_place_and_notices` path).
- `fixture_stamp_matches_time` — `FIXTURE_BACKUP_STAMP` equals
  `fm_core::time::utc_stamp` of the fixture time.
- `only_fixtures_set_display_root_or_backup_time` — criterion 6.

Commands: `cargo test -p fm-dbmanager tool`, `cargo test -p filemanager
dbmanager` while iterating, then the commands of criterion 8. The proof on
Windows is the next `windows-build` run's determinism gate passing on
`dbmanager-backup.png`; the regenerated image shows
`C:\Fixture\library.db.20260314T093000Z.bak`.

## Compatibility and regressions

- Release: `RealDbmanager::new` builds the core without the builders, so
  the stamp is the clock and `display` without a root is
  `to_string_lossy()` — the notice text is byte-for-byte today's for any
  UTF-8 path, and for a non-UTF-8 path lossy in the same way.
- The pipeline's database check (`fm-pipeline`) takes no backup and uses no
  tool `Core`; unaffected.
- Other dbmanager scenarios that save or delete (e.g. the config-reloaded,
  conflict or delete ones) now also show the fixed stamp where they show a
  backup; their images may change once, then stay stable.

## Out of scope

- The header backup line's tooltip, which shows the full real path from
  `DbmanagerSnapshot::backup_path`. No image shows it. If it should go
  through the display root too, that is a separate request: a
  `backup_display: Option<String>` on the snapshot (backend) and the tooltip
  switched to it in `view/header.rs` (ui-implementer).
- Any change to the backup naming rules, the notice copy or the scenario.
