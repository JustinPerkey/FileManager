# Project plan: the Pipeline's database check step

Status: done (archived 2026-12-07: every task landed on main by 2f914a8; what was left open is carried to [`../../project/followups.md`](../../project/followups.md)). Previous status: approved (2026-12-03, human) (2026-12-02; revised the same day for the human's
answers to Q1, Q3, Q4 and Q5: 10 problems listed, the rest in a report file;
Q2 and Q6 answered later that day, no open question left; the UI plan's
requests R1–R3 applied, §9). Task plans M1, M2, M3, M3b, M4 and M5 approved
(2026-12-03, human), with the UI plan's U1–U3
2026-12-03, later: the human decided "Postpone the screenshots and the exe
until the database manager is fully done". **M5 is superseded by layout
L6** ([`layout.md`](layout.md) §3.13), which commits every manual image
from one run after the last Database Manager task. U3 is not moved (§8).
Slug: `pipeline-dbcheck`
UI plan: [`pipeline-dbcheck-ui.md`](pipeline-dbcheck-ui.md) (the ui-designer's,
532cdf6; its tasks U1–U3 are in [`../tasks/pipeline-dbcheck/`](../tasks/pipeline-dbcheck/))

## 1. Request

> "Since the database itself is not enforcing limits I want a new step in
> pipeline that is a final verification of the database according to the toml
> limits."

### 1.1 The human's decisions (2026-12-02)

| # | Decision |
|---|---|
| H1 | **Which database:** "The database will be in the main directory": the folder the Pipeline runs over (`StepInput::root`), not its subfolders. Confirmed with Q1: the one `.db`/`.sqlite`/`.sqlite3`/`.db3` file directly in that folder (P3). |
| H2 | **Position:** before Pack archives. The steps become 1 Check required files, 2 Run batch files, 3 Schedule, **4 Check database**, 5 Pack archives. A database that breaks the limits blocks the archive step, by the existing rule that a step runs only after the one before it passes. |
| H3 | **Scope:** a real check, not a stub. Every row of every configured table is checked against the limits in the app-wide `dbmanager.toml` (`%ProgramData%\FileManager\dbmanager.toml`), reusing fm-dbmanager's config loading, model resolution and pure `validate`, without duplicating them. Each violation is a pipeline `Issue`. The check opens the database read-only, never writes it, and makes no backup. |
| H4 | **GPUI only.** No Tauri, React or TypeScript work. (Since 822f748, gpui-migration M9, `apps/desktop` and ts-rs are gone, so there is none to do.) |
| H5 | **Q3: config errors block the step.** An error in a usable `dbmanager.toml` is a problem; the step does not pass even if every row is fine (P4). |
| H6 | **Q4: the table scope as planned.** Read-only and pickable tables are checked; hidden tables and hidden columns are not (P6). |
| H7 | **Q5: "lists 10 problems, and the rest are logged in a report file in the main folder."** At most 10 problems are listed in the step; the report file in the chosen folder holds them (P8, P12). |
| H8 | **Q6: the report as planned.** It holds every problem (the 10 listed included), it is written on every completed check, and a report that cannot be written fails the step (P8, P12). |
| H9 | **Q2: the invariant's wording is approved** (chosen "Approve" earlier in this project): *"The app's tool modules never import each other. A domain crate never depends on another tool's crate, except `fm-pipeline`, whose steps run other tools' domain logic (`fm-dbmanager`, `fm-schedule`, `fm-tarpack`); none of them depends on `fm-pipeline`. Shared code goes in `fm-core`."* (P1, applied in M3.) |

## 2. Facts from the code (2026-12-02)

- `fm_pipeline::Issue::subdirectory` is already `Option<PathBuf>`; `None`
  means "the directory as a whole" (`crates/fm-pipeline/src/lib.rs`). The
  session maps it to `StepIssue::subdirectory: Option<String>`, and the GPUI
  view (`view/steps.rs`) already renders an issue with no subfolder as its
  message alone. Only `docs/pipeline.md` says the field "must be one of
  `input.subdirectories`"; the doc is stale, the type is not. **Root-level
  issues need no type change.** (The listing cap and the report do: P8,
  P12.)
- The GPUI model's status is `StepStatus::Problems(report.issues.len())`,
  so a capped list would understate the count without a field for it.
- A hook is a plain `fn(StepInput<'_>) -> Result<StepOutcome, StepError>`.
  `StepInput` carries only `root` and `subdirectories`. The database check
  needs the config's path, which only the app may resolve
  (`crates/filemanager/src/app/dirs.rs::system_config_path`, which panics in
  test and `test-support` builds). So the path has to be injected (§4.2).
- `fm_dbmanager::Database::open` opens read-write when it can and creates a
  probe file beside the database. The check needs a new read-only open.
- The rule pieces exist and are crate-private in `fm-dbmanager`:
  `session/label.rs` (`fits`, `as_input`, `read_value`), `session/cell.rs`
  (`Cell`, `Row`), `session/key.rs` (`identity_idents`, `key_of`,
  `key_text`), `session/sql.rs` (the only SQL assembler), and the pure
  `rules::validate`. The check lives inside `fm_dbmanager::session` so it can
  use them.
- The GPUI Pipeline view sizes its per-step state as `[_; 4]`
  (`view/mod.rs`: `rows`, `details`); the fixtures do the same
  (`fixtures.rs`: `results`, `behaviors`). A fifth step indexes past them.
- The app already links `fm-dbmanager` (and so SQLite), `fm-core` and
  `tempfile`, so `fm-pipeline`'s new dependencies change nothing in the exe.
- UTC time formatting exists twice: `fm-dbmanager`'s `session/backup.rs`
  (`utc_stamp`, hand-written civil date) and `fm-core`'s `store.rs`
  (`keep_bad_file`, the `time` crate). `fm-core` has `atomic_write` (temp
  file, sync, rename) for whole buffers, not for a streamed file.
- `fm_ui::platform::Platform` has `open_with_system` and `reveal`, each a
  task answering `Result<(), OpenError>`; the Tar Packager's model shows how
  a refusal becomes its error banner.

## 3. Decisions

| # | Decision | Why |
|---|---|---|
| P1 | **`fm-pipeline` may depend on `fm-dbmanager`.** | The rule "tools never import each other" is about the tools as apps: the app's tool modules (`crates/filemanager/src/tools/<tool>`) and their state never import one another. The Pipeline is by design the tool that runs other tools' domain logic: its steps are "Schedule" and "Pack archives", and `docs/pipeline.md` already tells the hook writer to add `fm-schedule` / `fm-tarpack` to `fm-pipeline`. The edge is one way (no fm-* crate depends on `fm-pipeline`), so no cycle; `fm-dbmanager` depends only on `fm-core`, so the CI check "the domain crates never depend on the GPUI stack" still holds. The alternatives are worse: moving config, model and `validate` into `fm-core` would put rusqlite, regex, toml and sha2 under every tool; a new shared crate would only wrap `fm-dbmanager` and still depend on it. M3 rewords the invariant in `CLAUDE.md` so it says this (approved: H9). |
| P2 | **The check itself lives in `fm-dbmanager`** (`session/check.rs`, exported as `fm_dbmanager::check_database`); `fm-pipeline` only finds the file, reads the config path, calls it, turns the findings into `Issue`s and writes the report. | It needs crate-private pieces (cells, keys, labels, `sql.rs`). One home for "what a limit means": the Database Manager's editor and the Pipeline cannot disagree. |
| P3 | **Finding the database** (confirmed, Q1): the one regular file directly in the root whose extension is, ignoring case, `db`, `sqlite`, `sqlite3` or `db3` (the four the Database Manager's open dialog filters to; the list becomes `fm_dbmanager::DATABASE_EXTENSIONS`). Subfolders are not searched; symlinks are skipped (as `subdirectories()` skips them). None: one root issue, nothing checked. Several: one root issue naming them all, nothing checked. The Database Manager's backups (`<name>.<stamp>.bak`) and the report (P12) do not match. | The human placed it in the root; the rule needs no new config and no fixed name. |
| P4 | **The config** is the app-wide file, read fresh at each run with `LoadedConfig::load`. Location unknown, missing, or fail-closed: one root issue each, and the database is not checked (there are no usable limits). A loaded config with **error**-severity diagnostics (config-only and schema-dependent, from the resolved `Model`): each is a finding, and the rows are still checked, so the user sees everything at once; the step does not pass (confirmed, H5). Warnings are ignored. | Fails closed: a step that passed without the limits, or with some limits dropped by an error, would be a false "verified". |
| P5 | **Issue or error.** Anything wrong with what is checked (no or several databases, the config, a file that is not a SQLite database, a path SQLite cannot take, each violation, the report file) is a root-level `Issue` (`subdirectory: None`), shown inline. `StepError::Failed` only when the check could not read what it needed: the database is busy, an I/O error at open, a database error part way (the message says how many tables were checked), or the folder cannot be listed. | Issues are visible without opening Details, and they are what the user fixes. "Failed" keeps its documented meaning: the step could not go on. |
| P6 | **What is checked** (confirmed, H6). Every table the resolved model lists (editable, read-only and pickable; not hidden tables, not unlisted junctions), every row, every visible field (hidden columns are not checked): `Required` (NULL where the rule is not nullable), the stored type (`fits`), then the full `validate` (integer, real, bool, duration and its precision, min/max, length, pattern, allowed values). Fields of kind `Blob` or `Any` get no type or `validate` check: only the NULL check and the foreign-key check (the human, 2026-12-03: an untyped column is inferred as `Any`, and the editor refuses a missing reference on it when it saves). Foreign-key fields of any kind: a non-NULL value whose referenced row does not exist is `ReferenceMissing` (SQLite may not enforce foreign keys). A junction that is also a listed table is checked once, as a table. Each many-to-many junction, once: the visible link fields of every junction row. Not checked: `UNIQUE` (SQLite enforces it), junction relation columns, hidden columns. | H3; and it is exactly what the Database Manager's editor would refuse to save. |
| P7 | **Read-only database.** `Database::open_read_only`: `SQLITE_OPEN_READ_ONLY`, no probe file, no read-write attempt, the same busy timeout and connection settings as `open`. The whole check runs in one read transaction (a consistent snapshot). No backup, no write, no `Session`. SQLite may create a WAL database's `-shm`/`-wal` side files while reading; the database file itself is never written. The docs say so, and `docs/pipeline.md` tells the future Pack archives hook not to pick those side files up by accident (M4). | H3. |
| P8 | **Order and volume** (revised 2026-12-02 for H7). Findings in one order: the config's error diagnostics (model order), then tables in model order, then junctions in schema order; rows in identity order (rowid or primary key); fields in display order; issues per field in `validate`'s order. Rows are streamed, never loaded whole, and `check_database` **keeps nothing**: it hands each finding to a caller-supplied sink (`&mut dyn FnMut(Finding)`) and returns only counts. The step lists the first **10** findings as issues (`fm_pipeline::dbcheck::MAX_LISTED`); every finding is counted, and those not listed go in a new `unlisted: u32` on `StepOutcome` and `StepReport` (`passed` needs `unlisted == 0`; the model's `Problems(n)` counts them; the view shows "N more problems are not listed here." from `text::not_listed`). Report-file problems (P12: W1, W2) are listed before the findings and are not counted against the 10. Every finding goes to the report file (P12), including the 10 listed. | H7. Deterministic output for tests and for the user; a database with a systematic problem must not produce 100 000 rows of UI, and the status must still say how many problems there are (a fake "N more" issue would make the count wrong). The report holds every finding, not only the rest, so it is one complete list whose numbering matches the step's: a user working through it never has to merge two lists (confirmed, H8). Streaming keeps memory flat whatever the count. |
| P9 | **Wording** lives in `fm-pipeline` (`src/dbcheck.rs`), like every hook's `Issue::message`, and the step's title, description and the report actions in the GPUI `text.rs`. Exact strings are in the M3 and M3b task plans. The ui-designer may change any of them before approval (§9). | Hooks own their messages today; views render them as given. |
| P10 | **Injected environment.** `fm_pipeline::StepEnv { dbmanager_config: Option<PathBuf> }` is held by `Core` and passed to every hook as `StepInput::env`. `Core::default()` has none (location unknown). The GPUI `RealPipeline::new()` fills it from a new `app::dirs::dbmanager_config_path()`, which `RealDbmanager::new()` also uses. Tests pass temp-dir paths. | The hooks stay plain functions; the real folders are still resolved only in `app::dirs`. |
| P11 | ~~Tauri keep-green.~~ **Moot** (2026-12-02): gpui-migration M9 removed `apps/desktop` and ts-rs (822f748). `StepReport`'s new fields need no `#[ts(skip)]`. | H4. |
| P12 | **The report file** (planner, 2026-12-02, for H7). **Where and name:** `database-check-report.txt`, directly in the chosen folder, beside the database (`fm_pipeline::dbcheck::REPORT_FILE_NAME`). **When:** every run that checks the database to the end, passed or not, writes it, so it always describes the latest completed check; a run that checks nothing or fails part way writes nothing and leaves an earlier report alone. **Format:** UTF-8 text, no BOM, CRLF line ends; a header (first line `FileManager database check report`, then database file name, folder, config path, start time as `YYYY-MM-DD HH:MM:SS UTC`), every finding numbered in check order with exactly the step's issue text, then finish time and totals; exact layout in M3. Each finding is one line: M1 escapes control characters in values, labels and names (`fm_dbmanager::escape_text`). **Replacing:** atomic (a temp file in the folder, synced, renamed over); an existing file of that name is replaced only if it is a regular file whose first line is the report's first line (one this step wrote). **Not writable, or the name taken:** never silent. If the temp file cannot be created, written, synced or renamed, issue W1 names the error; if the name is taken by another file or a folder, issue W2 says it was not replaced; either is listed first, the summary says "No report was written.", and the step does not pass, even with no other problem. The check itself still runs and still lists 10, so the user sees what it found. | H7 places it in the main folder. A fixed name, rewritten each run, means one current file, no clutter, and no deleting anything: a stale report could otherwise contradict the step's state. Replacing only our own report keeps a user's file of the same name safe (the destructive-operations invariant: an overwrite is never silent; the step names the report on every run that wrote it: S1's problems form, and the view's report row, which shows exactly when `report` is `Some`). A "final verification" whose record may be missing is not a pass (fail closed, as P4). The human confirmed "every problem", "every run" and "blocks the pass" (H8). |
| P13 | **Opening the report.** `StepOutcome` and `StepReport` gain `report: Option<PathBuf>` (the file the run wrote; generic, though only step 4 writes one). The GPUI model gets `report_path(id)`, `open_report(id)` and `reveal_report(id)` over `fm_ui::platform` (`open_with_system`, `reveal`); a refusal is the model's error banner (`ViewError::Open`). Milestone M3b. | With hundreds of problems the user's next move is to read the file; the model already owns every platform call. Whether and where buttons show is the UI plan's. |

## 4. Architecture

### 4.1 `fm-dbmanager` and `fm-core` (M1)

```
crates/fm-core/src/
  time.rs               utc_stamp(SystemTime) -> "yyyymmddThhmmssZ";
                        utc_display(SystemTime) -> "YYYY-MM-DD HH:MM:SS UTC" (the time crate);
                        store.rs and fm-dbmanager's backup.rs use utc_stamp
crates/fm-dbmanager/src/
  db.rs                 + Database::open_read_only(path)
  lib.rs                + DATABASE_EXTENSIONS, escape_text; re-exports check_database,
                          check_config, Finding, CheckReport, CheckError, Violation;
                          config::FILE_NAME re-exported
  config/mod.rs         + pub const FILE_NAME: &str = "dbmanager.toml"
  session/check.rs      check_config(&LoadedConfig) -> Result<(), CheckError>;
                        check_database(path, &LoadedConfig, sink: &mut dyn FnMut(Finding))
                          -> Result<CheckReport, CheckError>
  session/label.rs      fits / as_input made reusable by check.rs (no rule copied)
  session/sql.rs        any new query shape (still the only SQL assembler)
  session/tests/check.rs
```

```rust
pub enum Finding { ConfigError(ConfigDiagnostic), Violation(Violation) } // config errors first
pub struct CheckReport {      // counts only; the findings went to the sink
    pub tables: u32, pub rows: u64, pub config_errors: u64, pub violations: u64,
}
pub struct Violation {
    pub object: String,       // `Books "Dune" (#12)`, `Books #12`, `Loans row 3`; escaped
    pub field: String,        // display name; escaped
    pub issue: FieldIssue,    // from validate, or WrongType / ReferenceMissing built here
    pub value: Option<String>,// stored value as text, escaped, at most 60 chars; None for NULL
}
pub enum CheckError {
    ConfigLocationUnknown, ConfigMissing(PathBuf), ConfigFailClosed(String),
    Open(OpenError),
    Interrupted { message: String, tables_checked: u32, tables_total: u32 },
}
```

### 4.2 `fm-pipeline` (M2, M3)

```
crates/fm-pipeline/
  Cargo.toml            + fm-dbmanager, fm-core, tempfile (normal) (M3)
  src/lib.rs            + StepEnv, StepInput::env (M2); Step::CheckDatabase between
                          Schedule and Tarpack, StepOutcome::{unlisted, report} (M3)
  src/dbcheck/          the hook check_database (M3): find, load, check, list 10,
                          stream every finding to the report; report.rs writes it
  src/session/core.rs   Core holds StepEnv (Core::with_env); Job carries a clone (M2)
  src/session/types.rs  StepId::CheckDatabase, StepReport::{unlisted, report} (M3)
```

### 4.3 GPUI app (M2, M3, M3b; views in the UI plan)

- `src/app/dirs.rs`: `dbmanager_config_path() -> Option<PathBuf>` (panics in
  test and `test-support` builds like its neighbours). `RealDbmanager::new()` and
  `RealPipeline::new()` both call it.
- `src/tools/pipeline/backend.rs`: `RealPipeline::with_core(Core)`.
- `src/tools/pipeline/text.rs`: `STEP_IDS` of five, the new `step_copy` arm,
  `not_listed(n)` (M3); `OPEN_REPORT`, `SHOW_REPORT`, `report_label`,
  `REPORT_OPEN_FAILED` (M3b).
- `src/tools/pipeline/model.rs`: `StepStatus::Problems` counts `unlisted`
  (M3); `report_path`, `open_report`, `reveal_report`, `ViewError::Open`
  (M3b).
- `src/tools/pipeline/fixtures.rs`: arrays sized by `STEP_IDS.len()`;
  `Behavior::Report { summary, issues, unlisted, report }` scripts any step
  result, a passed one with a report included (UI request R2); new
  `PipelineFixture::Database` (steps 1–3 passed, step 4 found three
  root-level problems and wrote its report, step 5 locked), `DatabaseMany`
  (10 listed, 412 unlisted, report written) and `DatabaseNoReport` (W1
  first, no report) for tests and the UI plan's scenarios.
- `view/` is the ui-implementer's: it must size its per-step state from
  `text::STEP_IDS.len()` **before** M3 lands (§8).

## 5. Cross-cutting rules (every task plan restates the ones that bind it)

1. `cargo fmt --all --check`, `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings` and `cargo clippy -p fm-shoot --all-targets -- -D warnings` (pedantic) pass; silencing is a scoped `#[expect(..., reason)]`.
2. Every filesystem test runs in a `tempfile::tempdir()` it creates; no test reads `%ProgramData%`, the real config, or `app::dirs`' real folders.
3. The check never writes the database, never takes a backup, and never opens read-write. The step's only write is its own report file (P12).
4. Destructive operations are never silent: the report replaces only a report of its own, atomically, and every failed write is an issue that keeps the step from passing (P12).
5. Paths stay `Path`/`PathBuf`; a displayed file name uses `to_string_lossy` and never assumes UTF-8. A database path that is not valid Unicode is an issue, not a panic.
6. No rule is re-implemented: the check calls `rules::validate`, `fits` and `as_input`; SQL text is assembled only in `session/sql.rs`; one-line escaping only in `escape_text`; UTC formatting only in `fm_core::time`.
7. The domain crates never depend on the GPUI stack.
8. Keyboard operation and labels for every interactive element (the UI plan's to keep).
9. Every implementer run ends with the reviewer.

## 6. Milestone index

| # | Task plan | Goal | Depends on | UI |
|---|---|---|---|---|
| M1 | [`M1-dbmanager-check.md`](../tasks/pipeline-dbcheck/M1-dbmanager-check.md) | **Done** (archived). `Database::open_read_only`, `check_database` streaming `Finding`s to a sink, `escape_text`, `DATABASE_EXTENSIONS`, `config::FILE_NAME` in `fm-dbmanager`; `fm_core::time` | layout L3 | no |
| M2 | [`M2-step-env.md`](../tasks/pipeline-dbcheck/M2-step-env.md) | **Done** (archived). `StepEnv` through `Core` into every hook; `app::dirs::dbmanager_config_path`; `RealPipeline::with_core` | M1 | no |
| U1 | [`U1-step-count.md`](../tasks/pipeline-dbcheck/U1-step-count.md) (ui-designer) | **Done** (archived). The Pipeline view sizes its per-step state and step-tag lists from `STEP_IDS`; no visible change | layout L3; **before M3** | **UI plan** |
| M3 | [`M3-check-database-step.md`](../tasks/pipeline-dbcheck/M3-check-database-step.md) | **Done** (archived). Step 4 "Check database": `Step`/`StepId`, the hook, 10 listed, the report file, `unlisted`/`report`, the crate dependencies, GPUI copy, fixtures and `Behavior::Report`, `CLAUDE.md` | M1, M2, **U1** | contract for U2 |
| M3b | [`M3b-open-report.md`](../tasks/pipeline-dbcheck/M3b-open-report.md) | **Done** (archived). The model opens or reveals a step's report; failure is the banner. Since 2026-12-03 also the M3 review's follow-up (§11): `dbcheck` test gaps, F2 for `NotAbsolute`, the `rusqlite` dev-dependency features, fixture nits, the Windows-only checks the PR lists as owed | M3 | contract for U2 |
| U2 | [`U2-check-database-view.md`](../tasks/pipeline-dbcheck/U2-check-database-view.md) (ui-designer) | **Done** (archived). Five steps; the not-listed line; the report row and its actions; the inline report error banner; view tests | U1, M3, M3b | **UI plan** |
| U3 | [`U3-scenarios.md`](../tasks/pipeline-dbcheck/U3-scenarios.md) (ui-designer) | **Done** (archived). The three step-4 scenarios; `critique` of every `pipeline-*` image | U2 | **UI plan** |
| M4 | [`M4-docs.md`](../tasks/pipeline-dbcheck/M4-docs.md) | **Done** (archived). `docs/pipeline.md`, `docs/dbmanager-config.md`, the manual's Pipeline text (no image references), `README.md`'s Pipeline bullet (M3 review, §11); since 2026-12-03 also two parentheses in `docs/tarpack-e2e.md` for a local exe while `windows-build` is off (layout §3.13; L6 removes them) | M3, M3b | no |
| M5 | [`M5-manual-images.md`](../tasks/pipeline-dbcheck/M5-manual-images.md) | **Superseded (2026-12-03, the human's postponement) by layout L6** ([`L6-reenable-windows-build.md`](../tasks/layout/L6-reenable-windows-build.md)), which carries its image list and alt text. Was: commit the regenerated `pipeline-*` images (five steps) and the three `pipeline-dbcheck*` images, and reference the new three in the manual (UI request R1) | M4, U3, a Windows harness run | no |
| M6 | [`M6-pipeline-tooltip-copy.md`](../tasks/pipeline-dbcheck/M6-pipeline-tooltip-copy.md) | **Approved by the user 2026-12-04; landed (2fee1ed).** The Pipeline's tooltip copy of `pipeline-dbcheck-ui.md` §11 in `tools/pipeline/text.rs` (`BROWSE_TOOLTIP`, `RUN_NEXT_TOOLTIP`, `RUN_ALL_TOOLTIP`, `run_tooltip`, report, retry and confirm tooltips, `confirm_tooltip(Pending)`) with the 60-character test; no model change. `NAV_TOOLTIP` is gpui-migration M14's | gpui-migration M14 | contract for U4 |

## 7. Interplay with other plans

- **gpui-migration M8 and M9 have landed** (M9: 822f748). There is no Tauri
  work. M4 edits the manual's text only; U3 adds the scenarios, and M5
  commits the images they render (on Windows) with their references.
- **`PRODUCT.md`** (the ui-designer's): its Pipeline bullet says "four
  steps … The steps themselves are not written yet". After M3 lands, the
  ui-designer rewrites it (five steps; step 4, Check database, is real,
  never changes the database, and writes `database-check-report.txt` in
  the folder; the others are stubs), in one edit with gpui-migration-ui's
  D1 pass if that has not run yet. No backend task touches `PRODUCT.md`.
- **gpui-migration M10** rewrites `docs/pipeline.md` and `CLAUDE.md`'s
  invariants. M4 adds the step and fixes the stale `Issue` rule, and touches
  the Tauri references only where the new step's lines need it. If M10 has
  reworded "Tools never import each other" before M3 runs, M3 applies Q2's
  meaning to M10's wording.
- The Database Manager's work is in flight in `tools/dbmanager/`. M2
  changes one line there (`RealDbmanager::new` uses `dbmanager_config_path`)
  and nothing else; the dialog filter's literal extension list stays (a
  later dbmanager task may switch it to `DATABASE_EXTENSIONS`).
- **gpui-migration M3d** (key-cap labels) touches neither the Pipeline's
  text nor its model.

## 8. Ordering

**After the layout milestones (2026-12-02).** The crate reorganisation in
[`layout.md`](layout.md) (L1–L3; approved 2026-12-02, and the human confirmed this order, layout Q4) runs first: no other implementer run may
be in flight while it moves the app. M1–M4 were amended that day to the
post-L3 paths and depend on L3:
- `crates/filemanager` replaces `apps/filemanager`;
- shared UI is in `crates/fm-ui`;
- the harness is `crates/fm-shoot`;
- workspace cargo runs use `--exclude fm-shoot`.

This plan's own decisions are unchanged by the layout. P1's dependency
`fm-pipeline → fm-dbmanager` is between domain crates, which the layout
leaves as they are.

**The Q5 revision is done (2026-12-02).** The cap is 10 listed problems and
every problem goes to the report file (P8, P12, P13): M1 streams findings
to a sink instead of keeping `max_listed`, M3 writes the report, M3b opens
it, M4 documents it. The stopped planner's partial edit (git stash@{0},
"pipeline-dbcheck M1 partial edit from the stopped planner (Q5 revision)")
was used as a reference only and not applied; it can be dropped.

**Order:** L3 → M1 → M2 → U1 → M3 → M3b → U2 → U3, with M4 any time after
M3b, then M5 after M4 and U3 (when a Windows harness run exists), and the
ui-designer's `PRODUCT.md` edit any time after M3.
- U1 may run any time after L3, but must land before M3: M3 adds a fifth
  step, and a view sized `[_; 4]` panics on it. M3's task plan says to stop
  and report if U1 has not landed.
- U2 needs M3 (`Behavior::Report`, the fixtures, `not_listed`) and M3b
  (`report_path`, `open_report`, `reveal_report`).
- M5 is the only step that needs Windows; it blocks nothing else.
- **2026-12-03 (the human): screenshots and the exe wait until the
  Database Manager is done.** `windows-build` is off (layout L5). M5 is
  superseded by layout L6, which runs after gpui-migration M13. The new
  order is L3 → M1 → M2 → U1 → M3 → M3b → U2 → U3, with M4 any time after
  M3b; the images come in layout L6.
  - **U3 is affected only in part.** Its scenarios and `steps_play`
    tests land as planned, and `windows-test` compiles and runs them on
    Windows. Its Windows renders ("two runs byte-identical") and its
    `critique` of the nine `pipeline-*` PNGs become owed. They are done
    from a local Windows run or from L6's first run, and L6 stops after
    that run for the critique. The ui-designer is asked to amend U3's
    acceptance (layout §6.1).

## 9. The UI plan and its requests (2026-12-02)

The ui-designer wrote [`pipeline-dbcheck-ui.md`](pipeline-dbcheck-ui.md)
and U1–U3 (532cdf6), approving the copy as written except S1's no-problem
form. Its requests, applied here:

| # | Request | Applied |
|---|---|---|
| R1 | Someone owns committing the regenerated `pipeline-*` images (five steps) and the three new `pipeline-dbcheck*` images, and referencing the new three in the manual | **Layout L6** since 2026-12-03 (the human's postponement; M5 superseded). Before that: **M5** (new), after M4 and U3, from a Windows harness run (the `windows-build` job's `screenshots` artifact). Not folded into M4: M4 is text only and can land before Windows renders anything; the manual's image tests tie each PNG to its reference, so images and references land together in M5 |
| R2 | A general fixture `Behavior` (summary, issues, `unlisted`, `report`) so a view test can script step 4 passing with a report | M3: `Behavior::Report { summary, issues, unlisted, report }`, and a test that it can pass with a report |
| R3 | S1's no-problem form repeats the report name the report row shows | Taken. S1 (no problems) is `{file}: {t} tables and {r} rows checked. No problems were found.`; the problems form still names the report ("Every problem is in …"). P12's "never silent" holds: the report row shows the file on every run that wrote it |

The UI plan's other follow-up, the `PRODUCT.md` Pipeline bullet, is in §7.

## 10. Questions

### 10.1 Open

None.

### 10.2 Answered

- Which database, the step's position, the scope: H1–H3 (2026-12-02).
- **Q1 →** H1/P3: the one database file in the main folder (2026-12-02).
- **Q3 →** H5: config errors block the step (2026-12-02).
- **Q4 →** H6: the table scope as planned (2026-12-02).
- **Q5 →** H7: 10 listed, the rest in a report file in the main folder
  (2026-12-02).
- **Q6 →** H8: the report holds every problem, is written on every
  completed check, and an unwritable report fails the step (2026-12-02).
- **Q2 →** H9: the reworded invariant is approved (2026-12-02).

## 11. M3 review follow-ups (2026-12-03)

The reviewer approved M3 (d0e021c) with P3 findings. None needed a new
task; each went into a task plan:

| Finding | Where |
|---|---|
| `README.md`'s Pipeline bullet still says four steps, all stubs | M4 (rule 6, files, acceptance) |
| C4 not checked exactly, its no-line form untested; O2 producible on Linux from a non-UTF-8 name; no test that an earlier report survives F2/F3; `failures_map_to_their_copy` reads `/x/…`; `rusqlite` dev-dependency lacks `backup`; the fixtures' `listed == 3` sentinel and repeated folder literal; a crate doc line over 100 columns | M3b, "Follow-up from the M3 review" (no later backend task touches `crates/fm-pipeline/src/dbcheck/`) |
| F2 for `OpenError::NotAbsolute` doubles the period | M3b: `{detail}` is the fixed text `its path is not absolute` (decided here; the path is not repeated, `{file}` names it). `Io`'s F2 is unchanged |
| Windows-only: W1 on a folder read-only through ACLs; `persist` replacing an existing report, one held open by an editor included; the persisted report not keeping the temporary attribute | Owed: listed in the pipeline-dbcheck PR (M3b, and M4 if M3b's PR did not), and in layout L6's human Windows check ([`layout.md`](layout.md) §5.1) |
