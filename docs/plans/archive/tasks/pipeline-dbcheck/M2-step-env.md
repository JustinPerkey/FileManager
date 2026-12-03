# M2 — Pipeline: pass the Database Manager config path to every step hook

Status: done (archived). Previous status: approved (2026-12-03, human)
Project: pipeline-dbcheck   Depends on: layout L3 (landed); M1 (`fm_dbmanager::config::FILE_NAME`)

## Goal

Give every Pipeline step hook an injected environment holding the path of
the Database Manager's app-wide config file, resolved by the GPUI app and by
tests, never by the hook, with no change in behaviour.

## Context

Layout (amended 2026-12-02 for the layout milestones L1–L3, which run first): the app is `crates/filemanager` (package and binary `filemanager`, lib `fm_app`); the shared UI (theme, widgets, platform, jobs, probe, `clean_path`) is `crates/fm-ui` (`fm_ui::…`); the screenshot harness is `crates/fm-shoot` (bin `filemanager-shoot`, scenarios in `crates/fm-shoot/src/scenarios/`); the app's test feature is `test-support` (was `shoot`). Clippy is split: `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`, plus `cargo clippy -p fm-shoot --all-targets -- -D warnings`; tests are one `cargo test --workspace` run, the harness's tests included (CI runs the same tests with `cargo nextest run --workspace --profile ci`). CI's `windows-build` job (release exe, screenshots) is off since 2026-12-03, until the Database Manager is done; `linux` and `windows-test` run. List in the PR what only a Windows machine can confirm.

The Pipeline runs a fixed sequence of steps over a folder the user chooses
(`docs/pipeline.md`). Each step is a hook in `crates/fm-pipeline`:
`fn(StepInput<'_>) -> Result<StepOutcome, StepError>` (`StepFn`), with
`StepInput { root, subdirectories }`. A later task adds a step that checks
the folder's database against the Database Manager's config,
`%ProgramData%\FileManager\dbmanager.toml` (`/etc/filemanager/dbmanager.toml`
elsewhere). That hook needs the config's path. Only the app may resolve real
folders: `crates/filemanager/src/app/dirs.rs` is the one place that does, and
its functions panic in test and `test-support` builds so tests never reach the real
system. So the path is injected: `Core` holds it and hands it to the hook.

### What exists (read these)

- `crates/fm-pipeline/src/lib.rs`: `Step`, `Step::ALL`, `Step::hook`,
  `StepInput`, `StepFn`, `StepOutcome`, `Issue`, `StepError`,
  `subdirectories`, and its tests (which build `StepInput` literals).
- `crates/fm-pipeline/src/session/core.rs`: `Core` (`Default` uses
  `Step::hook`; `with_hooks(HookFor)`), `Job { root, hook }`, `Job::run`,
  `Job::step` (builds the `StepInput`), `Dir`, `Finished`.
- `crates/fm-pipeline/src/session/tests.rs`: session tests with fake hooks.
- `crates/filemanager/src/tools/pipeline/backend.rs`: `RealPipeline`
  (`Default`, `new()`), wrapping `Core`.
- `crates/filemanager/src/tools/pipeline/mod.rs`: `backend_for` builds
  `RealPipeline::new()` for `Backend::Real`.
- `crates/filemanager/src/tools/pipeline/tests.rs`:
  `real_backend_runs_verify_in_temp_dir` builds `RealPipeline::new()`.
- `crates/filemanager/src/tools/dbmanager/backend.rs`: `RealDbmanager::new()`
  computes `system_config_path().ok().map(|dir| dir.join("dbmanager.toml"))`.
- `crates/filemanager/src/app/dirs.rs`: `user_app_dirs`, `system_config_path`
  (both panic in test and `test-support` builds, with `GUARD`), and their tests.
- `fm_dbmanager::config::FILE_NAME` (`"dbmanager.toml"`, added in M1).

### Rules that bind this task

1. No behaviour change: every existing test passes unchanged except where a
   `StepInput` literal or `RealPipeline::new()` in a test has to change.
2. Only `app::dirs` resolves real folders; tests never call it (it panics).
3. `fm-pipeline` gains no dependency in this task.
4. `cargo fmt` clean; clippy `pedantic`, `-D warnings`.
5. Tests that touch the filesystem run in a `tempfile::tempdir()`.

### What to build

**`crates/fm-pipeline/src/lib.rs`:**

```rust
/// What the app tells every step about its surroundings. Filled by the app
/// (or a test), never by a hook.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepEnv {
    /// The Database Manager's app-wide config file. `None` when its
    /// location could not be determined.
    pub dbmanager_config: Option<PathBuf>,
}

pub struct StepInput<'a> {
    pub root: &'a Path,
    pub subdirectories: &'a [PathBuf],
    /// The app's environment for this run.
    pub env: &'a StepEnv,
}
```

**`session/core.rs`:** `Core` stores a `StepEnv` (`Default`: `StepEnv::default()`);
`pub fn with_env(self, env: StepEnv) -> Core` (builder; composes with
`with_hooks`); `Core::begin` puts a clone into the `Job`; `Job::step` passes
`&self.env`. Export `StepEnv` from the crate root (it already is if defined
there) and mention it in the session module docs.

**`crates/filemanager/src/app/dirs.rs`:**

```rust
/// The Database Manager's app-wide config file:
/// `system_config_path()/dbmanager.toml`; `None` without a system config
/// folder.
///
/// # Panics
/// In test and screenshot builds, always.
pub fn dbmanager_config_path() -> Option<PathBuf>
```

built on `system_config_path` and `fm_dbmanager::config::FILE_NAME`, with a
`#[should_panic]` test like its neighbours'.

**`RealDbmanager::new()`** uses `dbmanager_config_path()` (one-line change;
nothing else in `tools/dbmanager/`).

**`crates/filemanager/src/tools/pipeline/backend.rs`:**
`RealPipeline::new()` = `Self::with_core(Core::default().with_env(StepEnv {
dbmanager_config: crate::app::dirs::dbmanager_config_path() }))`;
`pub fn with_core(core: Core) -> Self`. Drop `#[derive(Default)]` if it
would let tests build a `RealPipeline` that calls `dirs` (keep `Default` only
if it forwards to `new()` and nothing in tests uses it).

**`tools/pipeline/tests.rs`:** `real_backend_runs_verify_in_temp_dir` builds
`RealPipeline::with_core(Core::default().with_env(StepEnv { dbmanager_config:
Some(<temp dir>/dbmanager.toml) }))`.

## Files

Edit: `crates/fm-pipeline/src/{lib.rs, session/core.rs, session/mod.rs,
session/tests.rs}`, `crates/filemanager/src/app/dirs.rs`,
`crates/filemanager/src/tools/pipeline/{backend.rs, tests.rs}`,
`crates/filemanager/src/tools/dbmanager/backend.rs` (the one line),
`CLAUDE.md` (Layout: `fm-pipeline`'s line mentions `StepEnv`, injected by
the app; `dirs.rs`'s line lists `dbmanager_config_path`).

Do not touch: `crates/fm-dbmanager`, the step list, any view, `docs/`.

## Acceptance criteria

- Every hook receives `StepInput::env`; the stub hooks ignore it.
- A session test proves the env reaches the hook: a fake hook (through
  `with_hooks`) records `input.env.dbmanager_config` into a static and the
  test asserts it equals the path given to `with_env`.
- `Core::default()` passes `StepEnv::default()` (`dbmanager_config: None`).
- `app::dirs::dbmanager_config_path` panics in tests; `RealDbmanager::new`
  and `RealPipeline::new` both go through it, and no test calls either
  (`grep -n "RealPipeline::new()\|RealDbmanager::new()" crates/filemanager/src`
  lists only `mod.rs` call sites and the definitions).
- `cargo test --workspace`, `cargo test -p fm-shoot`, `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
  `cargo clippy -p fm-shoot --all-targets -- -D
  warnings` and `cargo fmt --all --check` pass.

## Tests proving completion

- `fm-pipeline`: `session::tests::env_reaches_the_hook`,
  `session::tests::default_env_has_no_config`; the existing `lib.rs` tests
  updated for the new field.
- `filemanager`: `app::dirs::tests::dbmanager_config_path_panics_in_tests`;
  `tools::pipeline::tests::real_backend_runs_verify_in_temp_dir` (now with an
  explicit env).

## Out of scope

- The new step, its hook, the `fm-dbmanager` dependency (M3).
- Docs (M4).

## Risks

- Another agent may be editing `tools/dbmanager/` (Database Manager view
  work). Change only the config-path line in `backend.rs`; if it conflicts,
  rebase rather than reformatting the file.
- The app's `test-support` build (the harness: `cargo clippy -p fm-shoot
  --all-targets`) must still compile: `app::dirs` is compiled with the
  panic branch there too.
