# Project plan: the Pipeline's database check step

Status: awaiting approval (2026-12-02)
Slug: `pipeline-dbcheck`
UI plan: [`pipeline-dbcheck-ui.md`](pipeline-dbcheck-ui.md) (the ui-designer's;
not written yet, see §9)

## 1. Request

> "Since the database itself is not enforcing limits I want a new step in
> pipeline that is a final verification of the database according to the toml
> limits."

### 1.1 The human's decisions (2026-12-02)

| # | Decision |
|---|---|
| H1 | **Which database:** "The database will be in the main directory": the folder the Pipeline runs over (`StepInput::root`), not its subfolders. |
| H2 | **Position:** before Pack archives. The steps become 1 Check required files, 2 Run batch files, 3 Schedule, **4 Check database**, 5 Pack archives. A database that breaks the limits blocks the archive step, by the existing rule that a step runs only after the one before it passes. |
| H3 | **Scope:** a real check, not a stub. Every row of every configured table is checked against the limits in the app-wide `dbmanager.toml` (`%ProgramData%\FileManager\dbmanager.toml`), reusing fm-dbmanager's config loading, model resolution and pure `validate`, without duplicating them. Each violation is a pipeline `Issue`. The check opens the database read-only, never writes, and makes no backup. |
| H4 | **GPUI only.** No Tauri, React or TypeScript work, except what keeps `apps/desktop` building and its CI green when a shared Rust type it mirrors changes. |

## 2. Facts from the code (2026-12-02)

- `fm_pipeline::Issue::subdirectory` is already `Option<PathBuf>`; `None`
  means "the directory as a whole" (`crates/fm-pipeline/src/lib.rs`). The
  session maps it to `StepIssue::subdirectory: Option<String>`, and the GPUI
  view (`view/steps.rs`) already renders an issue with no subfolder as its
  message alone. Only `docs/pipeline.md` says the field "must be one of
  `input.subdirectories`"; the doc is stale, the type is not. **Root-level
  issues need no type change.** (The listing cap does: P8.)
- The GPUI model's status is `StepStatus::Problems(report.issues.len())`,
  so a capped list would understate the count without a field for it.
- A hook is a plain `fn(StepInput<'_>) -> Result<StepOutcome, StepError>`.
  `StepInput` carries only `root` and `subdirectories`. The database check
  needs the config's path, which only the app may resolve
  (`apps/filemanager/src/app/dirs.rs::system_config_path`, which panics in
  test and `shoot` builds). So the path has to be injected (§4.2).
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
- Both apps already link `fm-dbmanager` (and so SQLite), so the new crate
  dependency changes neither exe's contents.

## 3. Decisions

| # | Decision | Why |
|---|---|---|
| P1 | **`fm-pipeline` may depend on `fm-dbmanager`.** | The rule "tools never import each other" is about the tools as apps: the app's tool modules (`apps/filemanager/src/tools/<tool>`) and their state never import one another. The Pipeline is by design the tool that runs other tools' domain logic: its steps are "Schedule" and "Pack archives", and `docs/pipeline.md` already tells the hook writer to add `fm-schedule` / `fm-tarpack` to `fm-pipeline`. The edge is one way (no fm-* crate depends on `fm-pipeline`), so no cycle; `fm-dbmanager` depends only on `fm-core`, so the CI check "fm-* crates never depend on tauri or the GPUI stack" still holds. The alternatives are worse: moving config, model and `validate` into `fm-core` would put rusqlite, regex, toml and sha2 under every tool; a new shared crate would only wrap `fm-dbmanager` and still depend on it. M3 rewords the invariant in `CLAUDE.md` so it says this (pending approval: Q2). |
| P2 | **The check itself lives in `fm-dbmanager`** (`session/check.rs`, exported as `fm_dbmanager::check_database`); `fm-pipeline` only finds the file, reads the config path, calls it, and turns the result into `Issue`s. | It needs crate-private pieces (cells, keys, labels, `sql.rs`). One home for "what a limit means": the Database Manager's editor and the Pipeline cannot disagree. |
| P3 | **Finding the database:** the one regular file directly in the root whose extension is, ignoring case, `db`, `sqlite`, `sqlite3` or `db3` (the four the Database Manager's open dialog filters to; the list becomes `fm_dbmanager::DATABASE_EXTENSIONS`). Subfolders are not searched; symlinks are skipped (as `subdirectories()` skips them). None: one root issue, nothing checked. Several: one root issue naming them all, nothing checked. The Database Manager's backups (`<name>.<stamp>.bak`) do not match. | The human placed it in the root; the rule needs no new config and no fixed name. Alternatives (a fixed name, a name in `dbmanager.toml`) are Q1. |
| P4 | **The config** is the app-wide file, read fresh at each run with `LoadedConfig::load`. Location unknown, missing, or fail-closed: one root issue each, and the database is not checked (there are no usable limits). A loaded config with **error**-severity diagnostics (config-only and schema-dependent, from the resolved `Model`): one root issue per error, and the rows are still checked, so the user sees everything at once; the step does not pass. Warnings are ignored. | Fails closed: a step that passed without the limits, or with some limits dropped by an error, would be a false "verified". Q3 asks whether config errors should block. |
| P5 | **Issue or error.** Anything wrong with what is checked (no or several databases, the config, a file that is not a SQLite database, a path SQLite cannot take, each violation) is a root-level `Issue` (`subdirectory: None`), shown inline. `StepError::Failed` only when the check could not read what it needed: the database is busy, an I/O error at open, or a database error part way (the message says how many tables were checked). | Issues are visible without opening Details, and they are what the user fixes. "Failed" keeps its documented meaning: the step could not go on. |
| P6 | **What is checked.** Every table the resolved model lists (editable, read-only and pickable; not hidden tables, not unlisted junctions), every row, every visible field (hidden columns are not checked): `Required` (NULL where the rule is not nullable), the stored type (`fits`), then the full `validate` (integer, real, bool, duration and its precision, min/max, length, pattern, allowed values). Fields of kind `Blob` or `Any` get only the NULL check. Foreign-key fields: a non-NULL value whose referenced row does not exist is `ReferenceMissing` (SQLite may not enforce foreign keys). Each many-to-many junction, once: the visible link fields of every junction row. Not checked: `UNIQUE` (SQLite enforces it), junction relation columns, hidden columns. | H3; and it is exactly what the Database Manager's editor would refuse to save. |
| P7 | **Read-only.** `Database::open_read_only`: `SQLITE_OPEN_READ_ONLY`, no probe file, no read-write attempt, the same busy timeout and connection settings as `open`. The whole check runs in one read transaction (a consistent snapshot). No backup, no write, no `Session`. SQLite may create a WAL database's `-shm`/`-wal` side files while reading; the database file itself is never written. | H3. |
| P8 | **Order and volume.** Tables in model order, then junctions in schema order; rows in identity order (rowid or primary key); fields in display order; issues per field in `validate`'s order. Rows are streamed, never loaded whole. At most **100** violations are listed; every violation is counted. The rest go in a new `unlisted: u32` on `StepOutcome` and `StepReport` (`passed` needs `unlisted == 0`; the model's `Problems(n)` counts them; the view shows "N more problems are not listed." from `text::not_listed`). `StepReport::unlisted` is `#[ts(skip)]`: the Tauri UI never reaches the step and is being removed. | Deterministic output for tests and for the user; a database with a systematic problem must not produce 100 000 rows of UI, and the status must still say how many problems there are. A fake "N more" issue would make the status count wrong. |
| P9 | **Wording** lives in `fm-pipeline` (`src/dbcheck.rs`), like every hook's `Issue::message`, and the step's title and description in the GPUI `text.rs`. Exact strings are in the M3 task plan. The ui-designer may change any of them before approval (§9). | Hooks own their messages today; views render them as given. |
| P10 | **Injected environment.** `fm_pipeline::StepEnv { dbmanager_config: Option<PathBuf> }` is held by `Core` and passed to every hook as `StepInput::env`. `Core::default()` has none (location unknown). The GPUI `RealPipeline::new()` fills it from a new `app::dirs::dbmanager_config_path()`, which `RealDbmanager::new()` also uses. Tests pass temp-dir paths. | The hooks stay plain functions; the real folders are still resolved only in `app::dirs`. |
| P11 | **Tauri keep-green only.** Adding `StepId::CheckDatabase` changes a ts-rs-exported type. M3 regenerates `lib/generated/StepId.ts`, adds one `stepCopy` entry in `steps.ts` (same copy as GPUI), and fixes `PipelineView.test.tsx` where it lists the step ids. Nothing else in `apps/desktop`. `Core::default()` there keeps "location unknown", so the Tauri step 4 would report that; it is unreachable anyway (step 1 is a stub). If gpui-migration M9 has removed `apps/desktop` first, M3 skips this. | H4. |

## 4. Architecture

### 4.1 `fm-dbmanager` (M1)

```
crates/fm-dbmanager/src/
  db.rs                 + Database::open_read_only(path)
  lib.rs                + DATABASE_EXTENSIONS; re-exports check_database, CheckReport,
                          CheckError, Violation; config::FILE_NAME re-exported
  config/mod.rs         + pub const FILE_NAME: &str = "dbmanager.toml"
  session/check.rs      check_config(&LoadedConfig) -> Result<(), CheckError>;
                        check_database(path, &LoadedConfig, max_listed) -> Result<CheckReport, CheckError>
  session/label.rs      fits / as_input made reusable by check.rs (no rule copied)
  session/sql.rs        any new query shape (still the only SQL assembler)
  session/tests/check.rs
```

```rust
pub struct CheckReport {
    pub tables: u32,          // tables and junctions checked
    pub rows: u64,            // rows read
    pub violations: Vec<Violation>, // the first `max_listed`, in P8 order
    pub total: u64,           // every violation found
    pub config_errors: Vec<ConfigDiagnostic>, // Error severity, from the resolved Model
}
pub struct Violation {
    pub object: String,       // `Books "Dune" (#12)`, `Books #12`, `Loans row 3` (M1 spells it out)
    pub field: String,        // display name
    pub issue: FieldIssue,    // from validate, or WrongType / ReferenceMissing built here
    pub value: Option<String>,// the stored value as text, at most 60 chars; None for NULL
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
  Cargo.toml            + fm-dbmanager (M3)
  src/lib.rs            + StepEnv, StepInput::env (M2); Step::CheckDatabase between
                          Schedule and Tarpack, StepOutcome::unlisted (M3)
  src/dbcheck.rs        the hook check_database (M3): find, load, check, map to Issues
  src/session/core.rs   Core holds StepEnv (Core::with_env); Job carries a clone (M2)
  src/session/types.rs  StepId::CheckDatabase, StepReport::unlisted (#[ts(skip)]) (M3)
```

### 4.3 GPUI app (M2, M3; views in the UI plan)

- `src/app/dirs.rs`: `dbmanager_config_path() -> Option<PathBuf>` (panics in
  test and `shoot` builds like its neighbours). `RealDbmanager::new()` and
  `RealPipeline::new()` both call it.
- `src/tools/pipeline/backend.rs`: `RealPipeline::with_core(Core)`.
- `src/tools/pipeline/text.rs`: `STEP_IDS` of five, the new `step_copy` arm,
  `not_listed(n)`.
- `src/tools/pipeline/model.rs`: `StepStatus::Problems` counts `unlisted`.
- `src/tools/pipeline/fixtures.rs`: arrays sized by `STEP_IDS.len()`; a new
  `PipelineFixture::Database` (steps 1–3 passed, step 4 found three
  root-level problems, step 5 locked) and `DatabaseMany` (100 listed,
  412 unlisted) for tests and the UI plan's scenario.
- `view/` is the ui-implementer's: it must size its per-step state from
  `text::STEP_IDS.len()` **before** M3 lands (§8).

## 5. Cross-cutting rules (every task plan restates the ones that bind it)

1. `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` (pedantic) pass; silencing is a scoped `#[expect(..., reason)]`.
2. Every filesystem test runs in a `tempfile::tempdir()` it creates; no test reads `%ProgramData%`, the real config, or `app::dirs`' real folders.
3. The check never writes the database, never takes a backup, and never opens read-write.
4. Paths stay `Path`/`PathBuf`; a displayed file name uses `to_string_lossy` and never assumes UTF-8. A database path that is not valid Unicode is an issue, not a panic.
5. No rule is re-implemented: the check calls `rules::validate`, `fits` and `as_input`; SQL text is assembled only in `session/sql.rs`.
6. `fm-*` crates never depend on tauri or the GPUI stack.
7. Keyboard operation and labels for every interactive element (the UI plan's to keep).
8. Every implementer run ends with the reviewer.

## 6. Milestone index

| # | Task plan | Goal | Depends on | UI |
|---|---|---|---|---|
| M1 | [`M1-dbmanager-check.md`](../tasks/pipeline-dbcheck/M1-dbmanager-check.md) | `Database::open_read_only`, `check_database`, `DATABASE_EXTENSIONS`, `config::FILE_NAME` in `fm-dbmanager` | none | no |
| M2 | [`M2-step-env.md`](../tasks/pipeline-dbcheck/M2-step-env.md) | `StepEnv` through `Core` into every hook; `app::dirs::dbmanager_config_path`; `RealPipeline::with_core` | M1 | no |
| U1 | `U1-*.md` (ui-designer) | The Pipeline view sizes its per-step state from `STEP_IDS.len()`; no visible change | none (before M3) | **UI plan** |
| M3 | [`M3-check-database-step.md`](../tasks/pipeline-dbcheck/M3-check-database-step.md) | Step 4 "Check database": `Step`/`StepId`, the hook, the crate dependency, GPUI copy and fixtures, Tauri keep-green, `CLAUDE.md` | M1, M2, **U1** | contract for U2 |
| U2+ | `U2-*.md` (ui-designer) | Five-step view tests, root-level issue rendering, scenario for the manual | M3 | **UI plan** |
| M4 | [`M4-docs.md`](../tasks/pipeline-dbcheck/M4-docs.md) | `docs/pipeline.md`, `docs/dbmanager-config.md`, the manual's Pipeline text | M3 | no |

## 7. Interplay with other plans

- **gpui-migration M8** (manual from the harness) and **M9** (Tauri removal)
  are not landed. M3's Tauri keep-green is skipped if M9 lands first. M4
  edits the manual's text only; M8 regenerates the images, including any
  scenario the UI plan adds. Whichever of M4 and M8 runs second keeps the
  other's text. M8's task plan carries a note to that effect.
- **gpui-migration M10** rewrites `docs/pipeline.md` for GPUI. M4 adds the
  step and fixes the stale `Issue` rule, and touches the Tauri references
  only where the new step's lines need it.
- The Database Manager's M12 work is in flight in `tools/dbmanager/`. M2
  changes one line there (`RealDbmanager::new` uses `dbmanager_config_path`)
  and nothing else; the dialog filter's literal extension list stays (a
  later dbmanager task may switch it to `DATABASE_EXTENSIONS`).

## 8. Ordering

**After the layout milestones (2026-12-02).** The crate reorganisation in
[`layout.md`](layout.md) (L1–L3; approved 2026-12-02, and the human confirmed this order, layout Q4) runs first: no other implementer run may
be in flight while it moves the app. M1–M4 were amended that day to the
post-L3 paths and depend on L3:
- `crates/filemanager` replaces `apps/filemanager`;
- shared UI is in `crates/fm-ui`;
- the harness is `crates/fm-shoot`;
- workspace cargo runs use `--exclude fm-shoot`.

This plan's own decisions are unchanged. P1's dependency `fm-pipeline →
fm-dbmanager` is between domain crates, which the layout leaves as they
are.

**The Q5 revision must be redone.** The cap becomes 10 listed items, and
the rest go to a report file in the folder. A stopped planner run began
that edit to `M1-dbmanager-check.md` but did not finish it; the unfinished
edit is in `git stash` as stash@{0} ("pipeline-dbcheck M1 partial edit from
the stopped planner (Q5 revision)"). Do not apply the stash: it predates
the layout path amendments of 2026-12-02. Redo the Q5 revision on top of
the current M1 (and on every task plan and decision it reaches, P8
included). Use the stash only as a reference for what was started.

M1 → M2 → (U1, any time before M3) → M3 → U2+ and M4 (either order).
U1 must land before M3: M3 adds a fifth step, and a view sized `[_; 4]`
panics on it. M3's task plan says to stop and report if U1 has not landed.

## 9. Handoff to the ui-designer

I cannot invoke the ui-designer from here. The orchestrator should run it
next with this request:

- **Request:** the Pipeline gains step 4 "Check database" (a read-only check
  of the folder's database against the Database Manager config); Pack
  archives becomes step 5. Its problems are root-level issues
  (`StepIssue::subdirectory == None`), up to 100 listed plus a "more not
  listed" line, often many from one table.
- **Write:** `docs/plans/project/pipeline-dbcheck-ui.md` and
  `docs/plans/tasks/pipeline-dbcheck/U<n>-*.md`.
- **Needed from the UI plan:**
  - **U1, before M3:** size `PipelineView::rows` and `details` (and any other
    per-step array in `view/`) from `text::STEP_IDS.len()`, and make the view
    tests that list step tags (`ALL_TAGS`, the lock tags) derive them from
    `STEP_IDS`, with no visible change.
  - **After M3:** view tests for five steps (step 5 locked "Runs after Check
    database passes."), how root-level issues render when there are 100 of
    them (they render today as plain body text without a mono prefix), and a
    scenario for the manual if one is wanted (`PipelineFixture::Database` is
    provided by M3).
  - **Copy review:** the step's title "Check database", its description,
    `confirm: None` (the step changes nothing), and the issue and summary
    formats in M3's task plan (for example
    `Books "Dune" (#12), Pages: The value is below the minimum of 1. Stored value: 0.`).
    Changes come back to the planner, who updates M3 before approval.
- **Constraints already set:** no new model API beyond `StepReport::unlisted`
  and `text::not_listed` (the model already exposes reports with optional
  subfolders); `Issue` and `StepIssue` do not change; the step asks no confirmation; Run all's confirmation body is built
  from the steps that confirm, so it does not change.

## 10. Questions

### 10.1 Open

- **Q1 — finding the database.** Planned: the one `.db`/`.sqlite`/`.sqlite3`/`.db3`
  file directly in the folder; none or several is a problem and nothing is
  checked. Is that right, or does the database have a fixed name (or one
  named in `dbmanager.toml`)?
- **Q2 — the invariant's wording.** P1 rewords `CLAUDE.md`'s "Tools never
  import each other" to: *"The app's tool modules never import each other.
  A domain crate never depends on another tool's crate, except `fm-pipeline`,
  whose steps run other tools' domain logic (`fm-dbmanager`, `fm-schedule`,
  `fm-tarpack`); none of them depends on `fm-pipeline`. Shared code goes in
  `fm-core`."* Approve the wording?
- **Q3 — config errors.** Planned: an error in `dbmanager.toml` (for example
  an invalid pattern that was dropped) is a problem, so the step does not
  pass even if every row is fine. Should only the row violations count?
- **Q4 — what is in scope.** Planned: read-only and pickable tables are
  checked too, and hidden columns and hidden tables are not. Right?
- **Q5 — the listing cap.** 100 listed problems, the rest counted. Another
  number?

### 10.2 Answered

- Which database, the step's position, the scope: H1–H3 (2026-12-02).
