# Pipeline

Runs a fixed sequence of steps over one folder the user chooses. Each
immediate subfolder of that folder is one unit of work.

The UI, the model and backend, and the sequencing are done. Step 4, Check
database, is real (see [Check database](#check-database)). The other four
steps are stubs in `crates/fm-pipeline` that return
`StepError::NotImplemented`; the UI shows "Not implemented" on a step when it
is run. "Not implemented" does not count as passing, so until `verify` is
implemented only step 1 can run: steps 2–5 stay locked ("Waiting"). Implement
the hooks in order, or temporarily return an empty `StepOutcome` from the
earlier ones to reach a later step.

## Flow

1. **Choose the folder.** Type or paste a path (set on Enter or when leaving
   the field; Explorer's quotes are removed; an empty field clears it; Escape
   restores it), or click **Browse…** for the folder dialog.
   `PipelineBackend::set_directory` checks it is a full path to a folder whose
   contents can be listed, and counts its subfolders. A bad path stays in the
   field with its error and blocks running. Choosing a folder forgets every
   step's result. It is refused while a step runs.
2. **Step by step**, or **all at once**.
   - **Run next: <step>** runs the first step that has not passed
     (`session.nextStep`). Pressing it repeatedly walks through the process.
     When every step has passed it is disabled ("All steps passed.").
   - Each step also has its own Run button, enabled only once every step
     before it has passed (`StepView.unlocked`); a locked step shows
     "Waiting" and "Runs after <previous step> passes." The backend enforces
     the same order: starting a locked step fails with
     `PreviousStepNotPassed` and runs nothing.
   - Running a step again (for example after fixing a subfolder) forgets its
     own result and those of every later step, which then have to run again.
   - **Run all…** runs every step from the first, in order.
   - Steps with a confirmation (`confirm` in
     `step_copy` in `crates/filemanager/src/tools/pipeline/text.rs`: the batch, schedule and tar
     steps) ask first, naming the folder. Run all asks once, listing every
     step's confirmation and the note of a step that leaves a file
     (`run_all_note`: Check database's report).
   - `PipelineBackend::begin_step(step, expected_directory)` refuses to start if another
     step is running (`StepInProgress`) or the session holds a different folder
     than the one the UI showed (and confirmed, for steps that ask)
     (`DirectoryChanged`). Otherwise it lists the subfolders again, then calls
     the step's hook on a thread of its own (`fm_ui::jobs::spawn_thread`), so the hook may take as long
     as it needs. Afterwards the folder is checked again: its subfolder count
     is updated, and if it has gone, the folder field shows why and running is
     blocked.
   - While a step runs, the folder field and every Run button are disabled and
     focus moves to the running step. If the user leaves the Pipeline and comes
     back mid-step, the step is still shown as running: the
     model (`PipelineModel`) is built once and outlives the view, and it
     records the result when the step finishes.
   - The result is recorded on the step and returned in the session: a
     `report` (summary line, issues, each for a subfolder or for the folder as a
     whole, the `unlisted` count and the `report` file if any, `passed` when
     there are no issues) or an `error` (`StepNotImplemented`, or
     `StepFailed` with its message under Details). `begin_step` fails only
     when the step could not start.
   - **Run all** is the model calling `begin_step` for each step in order,
     starting from the first, and stopping at the first step that does not pass
     (issues, error, or could not start). The steps after it stay locked.

## Where the work goes

| Step | Hook | File |
| --- | --- | --- |
| 1. Check required files | `verify::verify` | `crates/fm-pipeline/src/verify.rs` |
| 2. Run batch files | `batch::run_batch` | `crates/fm-pipeline/src/batch.rs` |
| 3. Schedule | `schedule::schedule` | `crates/fm-pipeline/src/schedule.rs` |
| 4. Check database | `dbcheck::check_database` | `crates/fm-pipeline/src/dbcheck/` (`mod.rs`) |
| 5. Pack archives | `tarpack::tarpack` | `crates/fm-pipeline/src/tarpack.rs` |

The Pack archives hook, and any manifest it uses, must not pick up the
`-shm`/`-wal` side files SQLite may leave beside a WAL database (see Check
database) by accident: no wildcard, whole-folder source or drop-style name
match that would take them. If they belong in an archive at all, they are
named on purpose.

Every hook has the signature

```rust
fn(StepInput<'_>) -> Result<StepOutcome, StepError>
```

- `StepInput { root, subdirectories, env }`: the chosen folder (absolute), its
  immediate subfolders, sorted, listed just before the step started, and
  `env: &StepEnv { dbmanager_config: Option<PathBuf> }`, filled in by the app
  (a hook never resolves it itself).
- `StepOutcome { summary, issues, unlisted, report }`: `summary` is one line
  shown under the step ("12 folders checked"). Each
  `Issue { subdirectory, message }` is a problem found; `subdirectory` is
  `Some` of one of `input.subdirectories` (the UI shows its name; name a file
  inside it in the message), or `None` for the folder as a whole. `unlisted`
  counts problems found but not put in `issues`, and the step shows how many.
  `report` is a file the run wrote with its full results, if any. No issues
  means the step passed, and Run all goes on to the next step.
- `StepError::Failed(message)`: the step could not go on. Say how far it got.
- To use the existing domain libraries, add `fm-schedule` / `fm-tarpack` to
  `crates/fm-pipeline/Cargo.toml` (crate-to-crate dependencies are fine; only
  the shell's tool modules must not import each other).
- Hooks that change files must keep the repository's invariants: never
  overwrite silently (back up, or write atomically with
  `fm_core::atomic_write`), and report a part-way failure with what was
  already done.
- To add, remove, or reorder steps: `Step` and `Step::ALL` in
  `crates/fm-pipeline/src/lib.rs`, `StepId` in
  `crates/fm-pipeline/src/session/types.rs`, and `step_copy` and `STEP_IDS`
  in `crates/filemanager/src/tools/pipeline/text.rs`. A test in `fm-pipeline`
  fails if a `Step` variant is missing from `Step::ALL`; the `From` impls
  between `StepId` and `Step` fail to compile if the two differ; `step_copy`
  matches `StepId` exhaustively, so it fails to compile if a variant has no
  copy.
- The batch hook's doc comment has two Windows notes (`CREATE_NO_WINDOW`, and
  how `cmd.exe` parses `.bat` arguments).
- The steps' copy (titles, descriptions, confirmations) lives in `text.rs` (`step_copy`);
  adjust it once the steps do real work.

## Check database

Step 4, `dbcheck::check_database` in `crates/fm-pipeline/src/dbcheck/`. It
checks the folder's database against the limits of the Database Manager's
config (`docs/dbmanager-config.md`) and never changes the database.

- **Finds the database:** the one regular file directly in the chosen folder
  whose extension, ignoring case, is `.db`, `.sqlite`, `.sqlite3` or `.db3`
  (`fm_dbmanager::DATABASE_EXTENSIONS`). Subfolders are not searched, symlinks
  are skipped, and the Database Manager's `.bak` backups do not count. None or
  several is a problem, and nothing is checked. So is a file that is not a
  SQLite database or is damaged, a name that is not valid Unicode, and a file
  gone from the folder before it is opened.
- **Reads the limits** from the Database Manager's app-wide config
  (`%ProgramData%\FileManager\dbmanager.toml`), fresh at every run, through
  `StepEnv::dbmanager_config`. A location that is unknown, or a config that is
  missing or unusable (fail closed), is a problem, and the database is not
  checked. Each error in a usable config is a problem too (the step does not
  pass) and the rows are still checked; warnings are ignored.
- **Checks** (`fm_dbmanager::check_database`, read-only, no backup): every
  table the config lists (editable, read-only and pickable; not hidden
  tables), every row, every visible field: required, the stored type, numeric
  and duration bounds, duration precision, text length, pattern, allowed
  values, bool 0/1, and foreign keys whose target row is missing; and the
  visible link fields of every many-to-many junction row. Fields with no fixed
  type (blob or any) get only the required check and the foreign-key check. A
  junction that is also a listed table is checked once, as a table. A
  many-to-many junction whose rows carry data is listed by default (since the
  Database Manager lists it read-only), so it is checked as a table: its two key
  columns get the missing-reference check, and a database with dangling
  junction keys (rows written with foreign keys off) now gets problems from
  this step that it did not get before. Not
  checked: uniqueness (SQLite enforces it), hidden columns, the relation
  columns of a junction that is not listed.
- **Problems versus failure:** each problem is an `Issue` for the folder as a
  whole (`subdirectory: None`), named like `Books "Dune" (#12), Pages: The value
  is below the minimum of 1. Stored value: 0`; a listed junction's row is named
  by the objects it links, like `contribution "The Quiet Harbour · Okafor,
  Tomas" (#1, 2)`. At most 10 problems found in
  the database are listed (`MAX_LISTED`; a report-write problem is listed in
  addition); the rest are counted in `StepOutcome::unlisted`. The step
  fails (`StepError::Failed`) rather than reporting problems only when the
  database is in use, cannot be opened, a database error
  stops it part way, or the folder cannot be listed.
- **Report file:** `database-check-report.txt` (`REPORT_FILE_NAME`), directly
  in the chosen folder, written on every run that checks the database to the
  end, passed or not: a header (database, folder, config, start time in UTC),
  every problem numbered in check order (the first 10 are the ones the step
  lists), then the finish time and the totals. UTF-8 text with Windows line
  endings. It replaces an earlier report of its own (recognised by its first
  line, `FileManager database check report`) and never any other file: a
  different file or a folder with that name is a problem, and so is a folder
  where the report cannot be written; either way the step does not pass and the
  summary says no report was written. A run that checks nothing leaves an
  earlier report as it was. A crash mid-run can leave a
  `.database-check-report.*.tmp` file, which is safe to delete. The report is
  returned as `StepOutcome::report`; the app can open it or show it in
  Explorer from the step.
- **WAL side files:** for a WAL database, SQLite may create `<database>-shm`
  and `<database>-wal` beside it while the step reads it, and leave them there
  (for `books.db`: `books.db-shm`, `books.db-wal`). They are SQLite's, not the
  step's; the database file itself is never written.
- Pack archives runs only after Check database passes.
