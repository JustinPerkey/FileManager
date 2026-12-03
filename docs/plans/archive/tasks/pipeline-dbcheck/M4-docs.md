# M4 — Docs for the Pipeline's Check database step

Status: done (archived). Previous status: approved (2026-12-03, human) (revised 2026-12-02: 10 listed, the report file;
amended 2026-12-03: blob/any foreign keys, listed junctions, WAL side files;
amended 2026-12-03 from the M3 review: `README.md`'s Pipeline bullet)
Project: pipeline-dbcheck   Depends on: layout L3 (landed); M3 and M3b (landed)

## Goal

Document the new Pipeline step 4, Check database, in `docs/pipeline.md`,
`docs/dbmanager-config.md`, the user manual and `README.md`'s tool list,
and correct the stale rule about root-level issues.

## Context

Layout (amended 2026-12-02 for the layout milestones L1–L3, which run first): the app is `crates/filemanager` (package and binary `filemanager`, lib `fm_app`); the shared UI (theme, widgets, platform, jobs, probe, `clean_path`) is `crates/fm-ui` (`fm_ui::…`); the screenshot harness is `crates/fm-shoot` (bin `filemanager-shoot`, scenarios in `crates/fm-shoot/src/scenarios/`); the app's test feature is `test-support` (was `shoot`). Clippy is split: `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`, plus `cargo clippy -p fm-shoot --all-targets -- -D warnings`; tests are one `cargo test --workspace` run, the harness's tests included (CI runs the same tests with `cargo nextest run --workspace --profile ci`). CI's `windows-build` job (release exe, screenshots) is off since 2026-12-03, until the Database Manager is done; `linux` and `windows-test` run. List in the PR what only a Windows machine can confirm.

Owed on Windows from the M3 review (2026-12-03), to list in the
pipeline-dbcheck PR if M3b's PR did not already (layout L6's human check
runs them): Check database's report-write failure on a folder made
read-only through Windows ACLs; the report replacing an earlier one,
including one held open by an editor; and the written
`database-check-report.txt` not keeping the temp file's temporary
attribute.

The Pipeline (step order now: 1 Check required files, 2 Run batch files,
3 Schedule, 4 **Check database**, 5 Pack archives) runs over one folder. Step
4 is real; the others are still stubs. What it does, as built in
`crates/fm-pipeline/src/dbcheck.rs` (read it, and its tests, as the source of
truth; this summary must match them):

- **Finds the database:** the one regular file directly in the chosen folder
  whose extension, ignoring case, is `.db`, `.sqlite`, `.sqlite3` or `.db3`
  (`fm_dbmanager::DATABASE_EXTENSIONS`). Subfolders are not searched;
  symlinks are skipped; the Database Manager's `.bak` backups do not count.
  None or several: a problem, and nothing is checked.
- **Reads the limits** from the Database Manager's app-wide config,
  `%ProgramData%\FileManager\dbmanager.toml`, fresh at every run. Location
  unknown, missing, or unusable (fail-closed): a problem, the database is not
  checked. Each error in a usable config is a problem too (the step does not
  pass), and the rows are still checked; warnings are ignored.
- **Checks** (`fm_dbmanager::check_database`, read-only, no backup, nothing
  written): every table the config lists (editable, read-only and pickable;
  not hidden tables), every row, every visible field: required, the stored
  type, numeric and duration bounds, duration precision, text length,
  pattern, allowed values, bool 0/1, and foreign keys whose target row is
  missing; and the visible link fields of every many-to-many junction row.
  Fields with no fixed type (blob or any) get only the required check and
  the foreign-key check. A junction that is also a listed table is checked
  once, as a table. Not checked: uniqueness (SQLite enforces it), hidden columns, junction
  relation columns.
- **Reports** each problem as an issue for the folder as a whole (no
  subfolder name), named like `Books "Dune" (#12), Pages: The value is below
  the minimum of 1. Stored value: 0`. At most **10** are listed in the step;
  the rest are counted (`StepOutcome::unlisted`) and the step shows how many
  are not listed. It fails (rather than reporting problems) only when the
  database is in use, cannot be opened for an I/O reason, a database error
  stops it part way, or the folder cannot be listed.
- **Writes a report file**, `database-check-report.txt`, directly in the
  chosen folder, on every run that checks the database to the end (passed
  or not): a header (database, folder, config, start time in UTC), every
  problem numbered in check order (the first 10 are the ones the step
  lists), then the finish time and the totals. UTF-8 text with Windows line
  endings. It replaces an earlier report of its own (recognised by its first
  line, `FileManager database check report`) and never any other file: a
  different file or a folder with that name is a problem, and so is a
  folder where the report cannot be written; either way the step does not
  pass and the summary says no report was written. A run that checks
  nothing leaves an earlier report as it was. A crash mid-run can leave a
  `.database-check-report.*.tmp` file, which is safe to delete. The step
  never changes the database. The app can open the report or show it in
  Explorer from the step (M3b; the buttons are the UI's).
- Pack archives runs only after Check database passes.
- For a WAL database, SQLite may create `<database>-shm` and
  `<database>-wal` beside it while the step reads it, and leave them there
  (for `books.db`: `books.db-shm`, `books.db-wal`). They are SQLite's, not
  the step's; the database file itself is never written.

The hook contract changed in M2–M3: `StepInput { root, subdirectories, env }`
where `env: &StepEnv { dbmanager_config: Option<PathBuf> }` is filled by the
app; `StepOutcome { summary, issues, unlisted, report }` (`report`: a file
the run wrote with its full results); `Issue::subdirectory` is
`None` for the folder as a whole (the old doc said it must be a subfolder).
The steps are listed in `Step`/`Step::ALL` (`crates/fm-pipeline/src/lib.rs`),
`StepId` (`crates/fm-pipeline/src/session/types.rs`), and the GPUI copy in
`crates/filemanager/src/tools/pipeline/text.rs` (`STEP_IDS`, `step_copy`).

### Rules that bind this task

1. Docs only; no code.
2. `docs/pipeline.md` already describes the GPUI app (gpui-migration M10
   rewrote it). Change only what the new step and the new contract touch: the step count,
   the step table, the hook contract (`env`, `unlisted`, `report`,
   `subdirectory: None`), the "To add, remove, or reorder steps" list (add the GPUI
   `text.rs` `STEP_IDS`/`step_copy`), the stub sentence ("until `verify` is
   implemented only step 1 can run"), and a new "Check database" section.
   - The "Check database" section mentions the `-shm`/`-wal` side files.
   - The Pack archives row or its hook notes say: the hook, and any manifest
     it uses, must not pick up `-shm`/`-wal` files by accident (a wildcard,
     a whole-folder source, a drop-style name match); if they belong in an
     archive at all, they are named on purpose.
3. `docs/dbmanager-config.md` stays the config format's only home: add one
   short section, "Checked by the Pipeline", saying the Pipeline's Check
   database step applies these same rules to stored rows, and what it does
   not check. Do not restate the rules.
4. The manual (`docs/manual/user-manual.md`): its Pipeline section says
   "four steps"; make it five, add a short paragraph on what Check database
   checks, where the full list goes (the report file in the folder, at most
   10 problems shown in the step, Open report), and what the user does when
   it finds problems (fix the rows in the Database Manager, run the step
   again), and update the note near the top
   about what is not implemented. Do not add or regenerate images (the
   screenshot work is separate). Plain language, no type names.
5. `CLAUDE.md`: add `docs/pipeline.md`'s Check database section to the
   Layout's `docs/pipeline.md` line only if the line needs it; nothing else.
6. `README.md` (added 2026-12-03 from the M3 review): its Pipeline bullet
   still says the Pipeline "runs four steps over each subfolder of a
   folder. UI and plumbing only; the four step hooks are stubs." Make it
   five steps, with step 4, Check database, real (it checks the folder's
   database against the Database Manager's config, never changes it, and
   writes `database-check-report.txt` in the folder) and the other four
   hooks stubs. Keep it to the bullet's length and style (two or three
   lines); nothing else in `README.md` changes (layout L6 edits its
   `windows-build` lines later).
7. `docs/tarpack-e2e.md` (unrelated to the Pipeline; added 2026-12-03
   because CI does not build the exe for now): the checklist assumes the
   exe is the CI artifact, but CI's `windows-build` job is off since
   2026-12-03, until the Database Manager is done. Two edits only:
   - the "CI artifact name" field becomes "CI artifact name (or "local
     build" while CI's `windows-build` is off)";
   - step 1, "Copy the CI artifact exe …", gains after "CI artifact exe":
     "(while CI's `windows-build` job is off: `target\release\filemanager.exe`
     from `cargo build --release -p filemanager` on Windows)".
   Nothing else in that file changes.

## Files

Edit: `docs/pipeline.md`, `docs/dbmanager-config.md`,
`docs/manual/user-manual.md`, `README.md` (only as in rule 6),
`CLAUDE.md` (only as in rule 5), `docs/tarpack-e2e.md` (only as in
rule 7).

Do not touch: code, `docs/plans/`, `docs/manual/images/`, `docs/manual/screenshots/`.
Do not add image references: the manual's test `no_orphan_manual_images`
and `every_manual_image_has_a_scenario` tie each reference to a committed
PNG, and the images come from Windows later: a CI task after the
Database Manager is done regenerates every image and adds the three
`pipeline-dbcheck*` references to the paragraph this task writes.

## Acceptance criteria

- `docs/pipeline.md`: the step table has five rows with the right hooks and
  files (`dbcheck::check_database`, `crates/fm-pipeline/src/dbcheck.rs`); the
  hook contract shows `env`, `unlisted` and `report` and says
  `subdirectory: None` means the folder as a whole; a "Check database"
  section covers finding the file, the config, what is and is not checked,
  problems versus failure, the 10-listed cap, the report file (name, place,
  format, when it is written and replaced, what happens when it cannot be
  written), and that the database is never changed; the stub sentence
  matches five steps; the WAL side files are mentioned, and the Pack
  archives hook is told not to pick them up by accident.
- `docs/dbmanager-config.md` has the "Checked by the Pipeline" section and
  no copied rule text.
- The manual's Pipeline section says five steps and explains Check database
  in a paragraph, naming `database-check-report.txt` and where it is; its "not implemented" note no longer implies every step is
  a stub.
- `README.md` differs only in its Pipeline bullet, which says five steps,
  that step 4 (Check database) is real, and that the other four are stubs;
  `grep -n "four step" README.md` finds nothing.
- `docs/tarpack-e2e.md` differs only by rule 7's two edits.
- Every statement matches `dbcheck.rs` and its tests (the reviewer checks
  them side by side).

## Tests proving completion

None beyond review: `git diff --stat` lists only the files above, and
`cargo fmt --all --check` and `cargo test --workspace` still pass (no code
changed).

## Out of scope

- Screenshots and scenarios (the UI tasks U2 and U3), and committing the
  regenerated images (a later CI task, after the Database Manager is done).

## Risks

- gpui-migration M8 has landed (the manual's images come from the harness).
  Edit the current manual text; the regenerated images come later.