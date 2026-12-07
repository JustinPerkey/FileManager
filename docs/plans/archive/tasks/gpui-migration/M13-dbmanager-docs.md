# M13 — Database Manager: tool documentation and user manual chapter (the screenshots and the Windows release check come later)

Status: done (archived). Previous status: approved (2026-11-21); amended 2026-12-03 for the human's decision
"Postpone the screenshots and the exe until the database manager is fully
done": this task no longer commits images or runs the Windows check (see
"No screenshots, no exe" below); amended again 2026-12-03 (planner): the
one code item moved to dbmanager M17, so this task is docs only.
**Depends on the UI plan:** runs only after every
Database Manager view and scenario U task has landed.
Project: gpui-migration   Depends on: layout L3 (landed); M12d and M8 (landed), every Database Manager U task (landed)

## Goal

Document the finished Database Manager for maintainers and users, and write
its Windows end-to-end checklist, without screenshots and without running
that checklist.

## Context

Layout (amended 2026-12-02 for the layout milestones L1–L3, which run first): the app is `crates/filemanager` (package and binary `filemanager`, lib `fm_app`); the shared UI (theme, widgets, platform, jobs, probe, `clean_path`) is `crates/fm-ui` (`fm_ui::…`); the screenshot harness is `crates/fm-shoot` (bin `filemanager-shoot`, scenarios in `crates/fm-shoot/src/scenarios/`); the app's test feature is `test-support` (was `shoot`). Clippy runs twice, without and with the harness: `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings` and `cargo clippy -p fm-shoot --all-targets -- -D warnings`; `cargo test --workspace` runs every crate's tests, the harness's included. CI's `windows-build` job (release exe, screenshots) is off until layout L6; `linux` and `windows-test` run.

**No screenshots, no exe (the human, 2026-12-03).** The human postponed the
screenshots and the exe until the Database Manager is fully done; this task
is its last one. CI's `windows-build` job, which builds the release exe and
renders the manual's images, is off (`if: false` in
`.github/workflows/ci.yml`). A later CI task turns it back on after this
one lands. From one run, that task commits every manual image, the 25
`dbmanager-*` images included. It adds one image line per `dbmanager-*`
image under the chapter paragraph that describes its state. It also runs
`docs/dbmanager-e2e.md` with that run's exe. So here:
- add **no** PNG and **no** `images/dbmanager-*.png` line to the manual. A
  reference without its file would show a broken image, and nothing tests
  for that;
- write the chapter so that each state a `dbmanager-*` scenario shows has a
  paragraph an image can sit under. The scenarios are in
  `crates/fm-shoot/src/scenarios/dbmanager.rs`; list in the PR any state
  that has none;
- write `docs/dbmanager-e2e.md`, but do not run it.

The Database Manager is complete in the GPUI app: the domain crate
`crates/fm-dbmanager` (open, introspection, config overlay, validation incl.
durations, reads, save with backup, many-to-many link writes with link
fields, delete with impact, and `tool/`: the app-wide config, recent
databases, snapshot, errors), and in `crates/filemanager/src/tools/dbmanager/`
the backend, model (`model.rs`, `draft.rs`), copy (`text.rs`), fixtures and
views. The config format is documented in `docs/dbmanager-config.md`;
examples are in `examples/dbmanager/`.

Documentation pattern: `docs/schedule.md` and `docs/pipeline.md` (a
maintainer's flow: what the user does, what each model operation does, where
the logic lives), `docs/manual/user-manual.md` (end-user chapters with
screenshots). Screenshots come from the Rust harness:
`cargo run -p fm-shoot --bin filemanager-shoot -- --out <dir> [--only …]`, on Windows
at 100% display scale, or from the CI `screenshots` artifact; scenarios are
in `crates/fm-shoot/src/scenarios/`;
the test `tests::every_manual_image_has_a_scenario` in `crates/fm-shoot` checks the manual against
them.

Facts to document (all implemented; read the code to confirm wording):

- Opening: an absolute path to an existing SQLite file, never created; drop
  one database file; recent databases; the most recent reopens on start
  (if missing, the app starts empty and says why). The Open dialog filters
  to SQLite databases, with All files. A dropped item whose name is not
  valid Unicode cannot be dropped (FileManager says so); Open handles it.
- **The config:** one file for the whole app at
  `%ProgramData%\FileManager\dbmanager.toml`, never chosen by the user; the
  app only reads it and reloads it automatically (unsaved edits are kept and
  re-checked; a save prepared under the old rules is refused once and can be
  repeated); missing → everything editable by default with a notice;
  unusable (syntax error, unsupported version, unreadable) → everything
  read-only with the reason; developer mode (Ctrl+Alt+Shift+D) offers **Edit
  config**, creating a commented starter file if there is none.
  Administrators deploy the file: document where and how.
- **Pickable tables:** not listed; offered in pickers; opened read-only from
  links.
- **Closing the window with unsaved edits asks first**, whatever tool shows.
- Defaults: anything the config does not mention is editable (except keys,
  generated, BLOB, untyped and composite-FK columns); create on by default;
  delete off unless a table sets `allow_delete = true`; `[defaults]` can make
  everything read-only unless stated.
- Read-only database file or folder: browse only.
- Durations: stored as whole numbers of the field's unit; typed and shown as
  `1h30m` (also `1h 30m`, or a bare number of the unit).
- Many-to-many links with link fields: staged until Save; removal of a link
  with fields is shown before Save; conflicts on a link are reported and can
  be re-applied.
- Writes: one transaction per save or delete; a failure changes nothing.
- **Recovery:** before the first write of each opened session, a backup
  `<file>.<UTC timestamp>.bak` is written beside the database; never
  replaced, never deleted by the app; if it cannot be written, nothing is
  written. To restore: close the database (or the app), replace the file with
  the backup, reopen.
- Concurrency: another program's changes appear on the next read; editing a
  changed object is a conflict; a schema change asks for a reload; a locked
  database reports busy.
- Delete: the confirmation shows the impact (cascades, set null, blocked,
  links and link data; hidden tables as counts); blocked deletes cannot be
  confirmed.
- The keyboard shortcuts the views implement (read them from the view code
  and its shortcuts help).

### What to do

- Create `docs/dbmanager.md`: the flow (open → table → object → edit or
  create → links → delete), a table of the model's public operations
  (`crates/filemanager/src/tools/dbmanager/model.rs`) and what each does, the
  22 error kinds and when each occurs, the recovery story, the concurrency
  rules, and "where the logic lives" (module map of `crates/fm-dbmanager/src/`
  and the tool's app modules).
- Edit `docs/manual/user-manual.md`: a "Database Manager" chapter (after
  Pipeline, before "Entering paths") and its Contents entry, covering the
  facts above, with no image lines (see "No screenshots, no exe").
- Edit `CLAUDE.md` (Status: the Database Manager is complete; Layout:
  `docs/dbmanager.md`) and `README.md` if it lists the tools.
  **Added 2026-12-03 (planner, from the U6 review):** `CLAUDE.md` was
  left behind on purpose while the views were built, so this refresh is
  the one that catches it up. In Status, drop "Its views so far are the
  session frame, the table list and a loaded object's property sheet,
  read-only; the editing controls are to come" and say what the views do.
  In Layout, make the `src/tools/dbmanager/` `view/` list match the
  directory as it is when you run (list it; at the time of writing it adds
  `editors.rs`, `save_bar.rs`, `error_summary.rs`, `conflict.rs`,
  `leave.rs`, `picker.rs`, `delete.rs`, `checklist.rs`, `link_fields.rs`
  and `tests/`, the child test modules), and keep the rest of the
  entry's shape.
- Add to `docs/tarpack-e2e.md`'s sibling a manual check,
  `docs/dbmanager-e2e.md`: on Windows 11, with the release exe from CI
  copied alone into a folder, open a copy of a database built from
  `examples/dbmanager/schema.sql` with `example.toml` deployed to
  `%ProgramData%\FileManager\`; edit, save (backup appears), add and remove a
  link with fields, delete with its impact, edit the config while the app
  runs (it reloads), close with unsaved edits (it asks). The doc has
  blanks for the build number and each result; it is run later, with the
  exe of the run that turns `windows-build` back on, not in this task.

**The starter-mode code item moved out (planner, 2026-12-03).** This task
used to carry one code change (`write_starter` creating the starter config
with mode 0644 on Unix, and its test `starter_is_world_readable`). It is now
its own backend task, dbmanager M17, and is not done here: this task is
documentation only, with no Rust change.

### Rules that bind this task

- Documentation only. No PNGs, no image lines, no change to `.github/`.
  Do not change other Rust code, views or scenarios; a bug found while documenting is reported, not fixed here.
- The release exe never contains the harness.
- Do not touch `docs/plans/`.

## Files

Create: `docs/dbmanager.md`, `docs/dbmanager-e2e.md`.

Edit: `docs/manual/user-manual.md`, `CLAUDE.md`, `README.md` (if needed).
No Rust file.

## Acceptance criteria

- `docs/dbmanager.md` names every public operation of the dbmanager model
  and every error kind of `DbmanagerErrorKind`.
- `every_manual_image_has_a_scenario` and `no_orphan_manual_images` pass
  with the new chapter.
- The manual chapter states the config location, the automatic reload, the
  backup and restore steps, and the close prompt.
- No file is added under `docs/manual/images/`, and the manual has no
  `images/dbmanager-*` reference (`grep -c 'images/dbmanager-'
  docs/manual/user-manual.md` prints 0).
- `docs/dbmanager-e2e.md` exists and lists the steps above, with blanks for
  the build number and results. It is not run here.
- The PR lists, per `dbmanager-*` scenario, the chapter heading its image
  will go under (or "none" and why).
- CI: `linux` and `windows-test` green; `windows-build` shows Skipped (off
  since 2026-12-03).

## Tests proving completion

- `cargo test -p fm-shoot`:
  the two manual-image tests.
- `cargo test --workspace` and both clippy runs (pedantic, `-D warnings`:
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
  and `cargo clippy -p fm-shoot --all-targets -- -D warnings`),
  `cargo fmt --all --check` (nothing here changes Rust; they must stay green).

## Out of scope

- Committing images, adding image lines, running `docs/dbmanager-e2e.md`,
  and any change to `.github/` (the later CI task).
- Any code change (the starter's Unix mode is dbmanager M17); the config reference (`docs/dbmanager-config.md`)
  except a link to the new chapter.

## Risks

- The scenario list comes from the UI tasks; a missing scenario is a gap in a
  UI task, reported, not patched here.
