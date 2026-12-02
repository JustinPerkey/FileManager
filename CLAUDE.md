# FileManager

A standalone application repository. It owns its own history, CI, and agent
chain.

## Status

Stack: a GPUI app (the gpui-component widgets) and Rust workspace crates for
domain logic. FileManager is a Windows-only desktop app distributed as a
portable `.exe` (no installer). It hosts several independent tools: the
Pipeline (`pipeline`, UI and plumbing only: its four step hooks are stubs), the
Tar Packager (`tarpack`) and the Schedule Creator (`schedule`, UI and plumbing
only: its parse and merge hooks are stubs). The Database Manager (`dbmanager`)
is in progress: crate (`fm-dbmanager`) and, in the app, its tool core and model
(reads, and edits: drafts, validation while typing, save, create, conflicts,
the leave and close guards, many-to-many link staging, delete, the config
watcher with automatic reload, and developer mode's Edit config). Its one
app-wide config is `%ProgramData%\FileManager\dbmanager.toml`
(`/etc/filemanager/dbmanager.toml` elsewhere); the app only reads it, and a
config that cannot be used fails closed (everything read-only).

The app lives in `crates/filemanager` (package and binary `filemanager`, lib
`fm_app`). The Tauri shell, the React frontend, npm and ts-rs are gone
(gpui-migration M9); the Rust models, backends and views of every tool are in
`crates/filemanager/src/tools/`.

## Layout

- `.codex/agents`, `.claude/agents` — planner / ui-designer / implementer /
  ui-implementer / reviewer roles, defined once per runtime and kept in sync.
- `docs/plans/project/` — project plans: architecture, decisions, task index,
  open questions. Never read by implementers.
- `docs/plans/tasks/<slug>/` — task plans: one self-contained brief per
  implementer or ui-implementer run (`M<n>-*.md` backend, `U<n>-*.md` UI).
  `docs/plans/README.md` defines both kinds.
- `docs/plans/archive/` — landed plans, moved there with their relative paths
  (`archive/project/`, `archive/tasks/<slug>/`). History only; never read by
  implementers, and live task plans never point into it.
- `.claude/settings.json` — enables the `impeccable` plugin (marketplace
  `pbakaus/impeccable`): one skill, `impeccable:impeccable`, whose
  sub-commands (`shape`, `critique`, `audit`, `polish`, …) the UI roles use.
- `devtools/task-plan-guard/` — Rust binary (workspace member) run from
  `.claude/settings.json` as a `PreToolUse` hook; guards only the `implementer`
  and `ui-implementer` subagents (by `agent_type`) and keeps them out of every
  plan except task plans. `TASK_PLAN_GUARD_TRACE=<file>` appends one line per call.
- `PRODUCT.md`, `DESIGN.md` — the `impeccable` skill's context: durable product
  truth, and the visual system (normative source: `crates/fm-ui/src/theme/tokens.rs`). Read
  by the UI agents; `DESIGN.md` changes when the tokens or shared components
  do.
- Application:

```
Cargo.toml                    workspace: members crates/*, devtools/*;
                              [workspace.dependencies] pins
                              tempfile, notify-debouncer-mini, directories, gpui (gpui-pre
                              =0.3.12), gpui_platform (gpui-pre-platform =0.3.12, no
                              default features), gpui-component =0.10.0,
                              gpui-kit-assets =0.10.0, async-channel, log, windows (0.62;
                              the GPUI app's Windows dialogs), raw-window-handle;
                              [workspace.lints.clippy] turns on pedantic, and every
                              crate opts in with [lints] workspace = true
.cargo/config.toml            [target.x86_64-pc-windows-msvc] static CRT (+crt-static)
.gitattributes                examples/** and docs/dbmanager-config.md: eol=lf
rust-toolchain.toml           stable channel (latest stable, not pinned)
rustfmt.toml
devtools/
  task-plan-guard/            the PreToolUse hook binary (serde_json only); `decide` in
                              src/lib.rs, table-driven tests in tests/cases.rs
crates/
  fm-core/                    shared, tool-agnostic library.
                              `watch.rs` is FileWatcher (debounced watch of one file's
                              parent directory, notify-debouncer-mini)
  fm-dbmanager/               Database Manager domain library. Depends on fm-core only.
                              `db.rs` opens a SQLite file;
                              `state.rs` is the recent list, persisted as dbmanager/state;
                              `config/load.rs` reads the one config file (LoadedConfig);
                              `src/session/` is Session: reads (list, object, m2m_options),
                              schema/config change detection, and save (`save.rs`: checks,
                              reference resolution, one BEGIN IMMEDIATE transaction;
                              `links.rs`: many-to-many link adds, updates and removes in
                              that same transaction, strict conflicts;
                              `backup.rs`: the one backup before a session's first write;
                              `delete.rs`: the delete impact preview and the confirmed delete);
                              `session/sql.rs` is the only module that assembles SQL text;
                              `src/tool/` is the tool core (Core: the app-wide config, the
                              recent databases, open/drop/reload/close, DbmanagerSnapshot,
                              DbmanagerError and its 22 kinds)
    src/value.rs              DbValue (integers, reals, durations as strings)
    src/rules/                FieldRule/FieldKind/FieldIssue types, pure validate, and
                              duration.rs (the duration grammar, parse, format; config
                              reuses the grammar); kinds.rs
                              (infer_kind, `type` override rules, default literals)
    src/model/                resolve(&Schema, &ConfigReport) -> Model: the config laid over
                              the schema (modes, kinds, rules, labels, links, reverse and
                              many-to-many relations, diagnostics); views.rs holds
                              TableView and friends
    src/config/               the TOML config overlay: parse (text -> Config with
                              line/col diagnostics), model, validation. Checks
                              what the text alone shows; schema-dependent rules come later
  fm-tarpack/                 Tar Packager domain library. Depends on fm-core only.
    src/manifest/             parse, validate, model, views
    src/format.rs             ArchiveFormat, compression constants
    src/sources/              Assignments (entry id -> Windows source file), drop
                              matching (match_dropped, apply), and remembered
                              state (RememberedState, persisted as tarpack/state
                              in fm-core's Store)
    src/archive/              plan, header, eol, encode, write, verify:
                              atomic archive writer and post-write verification
    src/session/              Core (session logic with no UI types), DropJob, BuildJob,
                              the session types, and the
                              progress ProgressCoalescer
  fm-schedule/                Schedule Creator domain library. Depends on fm-core only.
                              parse (text -> Schedule) and merge (Schedule + XML -> XML)
                              are the hooks, run only on apply; both are stubs
                              returning NotImplemented. `src/session/` is the
                              session logic (Core, Hooks, backup, atomic write),
                              its types and tests, with no UI types
  fm-pipeline/                Pipeline domain library.
                              subdirectories() lists the units of work; one hook
                              per step (verify, batch, schedule, tarpack), all
                              stubs returning StepError::NotImplemented.
                              `src/session/` is the session logic (Core, Dir, Job,
                              Finished), its types and tests, with no UI types
  fm-ui/                      the UI every tool shares: package `fm-ui`, lib `fm_ui`. Depends
                              on no tool and no domain crate (CI checks it). Feature
                              `test-support` turns on the probe's recording, jobs::WorkerGate
                              and platform::fake; the app enables it for its tests and its
                              `test-support` feature, never for the release exe.
    assets/icons/*.svg          the app's icons (no font files: fonts are system fonts)
    examples/dialog_check.rs    manual dialog check (`cargo run -p fm-ui --example dialog_check`)
    src/lib.rs                  the module list
    src/theme/                 tokens.rs (normative source of DESIGN.md), the palette and
                              appearance
    src/widgets/                the shared components (buttons, banners, dialog, menus ...)
    src/text.rs                 the strings fm-ui shows (CANCEL)
    src/assets.rs, fonts.rs     embedded icons (icons! list); system fonts (Segoe UI, mono
                              Cascadia Mono else Consolas)
    src/platform/               Platform trait (pick(OpenSpec), pick_save(SaveSpec), open and
                              reveal (each a Task<Result<(), OpenError>>), copy_text; global PlatformHandle), gpui.rs (real),
                              gate.rs (DialogGate, run_dialog: one dialog at a time),
                              win_dialog.rs (Windows only: the common item dialog over the
                              `windows` crate, filters, default extension, exact OsString
                              paths; manual check in docs/gpui-dialogs-check.md,
                              examples/dialog_check.rs),
                              win_shell.rs (Windows only: open_with_system and reveal
                              over ShellExecuteW / SHOpenFolderAndSelectItems on a COM
                              thread, returning Task<Result<(), OpenError>>; with
                              win_dialog.rs the only `unsafe` in the app),
                              fake.rs (scripted, logs specs, for tests and screenshots),
                              path_loss.rs (log::Log that reports dropped names GPUI skips)
    src/jobs.rs                 Worker (backend off the UI thread) and spawn_thread (long
                              jobs with progress); models never block the UI thread
    src/path.rs                 clean_path, shared by the tools' models
    src/probe.rs                `.tag("name")` on an element: records its bounds (test and
                              `test-support` builds only) so the harness can click or clip to it;
                              only tags drawn in the latest frame resolve (the app's Shell calls
                              `begin_frame` once per draw); `.tag` goes last in a chain
  fm-shoot/                   the screenshot harness: package `fm-shoot`, lib `fm_shoot`, bin
                              `filemanager-shoot`. Not a default member of the workspace; depends
                              on the app with its `test-support` feature, so the release exe
                              (`-p filemanager`) never contains it.
    src/lib.rs                  Scenario/Step API, run_scenario, check_client_size (a window
                              smaller than the scenario asks for fails it)
    src/cursor.rs               parks the real mouse cursor outside the window before it
                              opens; the harness's one `unsafe` call, Windows only
    src/steps.rs                the step player
    src/cli.rs, compare.rs      arg parsing and the child runner (60 s timeout); --compare
    src/scenarios/              ui-implementer's; one per manual image
    src/main.rs                 the `filemanager-shoot` binary
  filemanager/                GPUI app: package and binary `filemanager`, lib `fm_app`.
                              Feature `test-support` (fixtures, `app::shell::test_support`, the
                              guards in `app/dirs.rs`) is for tests and the fm-shoot harness,
                              never the release exe. Linux builds a
                              headless backend and runs tests only; the window needs Windows.
    build.rs                    embeds assets/icon.ico as resource id 1 (Windows)
    assets/                     icon.ico only (the exe icon; the UI icons are in fm-ui)
    src/main.rs                 parses `--self-check`, calls fm_app::run
    src/lib.rs                  run(): gpui_component::init, mono font, dev mode, installs the
                              platform (GpuiPlatform) and the path-loss logger, main window
                              (all through fm_ui)
    src/app/                    shell.rs (Shell root view: current tool, drop routing,
                              notice, close request), drop.rs (DropTarget), guard.rs
                              (CloseRequest, unsaved work from the tools),
                              dirs.rs (user_app_dirs, system_config_path,
                              user_documents_dir: the only callers of the real
                              folders; the first two panic in test and `test-support`
                              builds, the third returns a fake path; the main
                              `filemanager` binary built with `--features
                              test-support` panics at startup by design, only
                              the fm-shoot harness runs with that feature),
                              dev_mode.rs (Ctrl+Alt+Shift+D global, keystroke interceptor), text.rs
                              (developer mode, drop and picker texts),
                              view/ (the chrome slot: ui-implementer's, placeholder.rs
                              is the plain stand-in)
    src/tools/                  registry (ToolId, ToolSlot, ToolHooks, build) and one
                              module per tool (Pipeline, Schedule and Tar Packager have their real
                              models, backends, text and fixtures), each with a view/
                              placeholder; tools never import each other
    src/tools/dbmanager/        backend.rs (DbmanagerBackend over fm_dbmanager's tool Core;
                              RealDbmanager), model.rs (DbmanagerModel: places and history,
                              lists, object, referenced-by, many-to-many, the draft, picker,
                              save, conflict panel), draft.rs (Draft: pure edit state), text.rs,
                              fixtures.rs (FixtureEnv: a real Core over a temp-dir database;
                              test and `test-support` builds), tests.rs; view/ is a placeholder
    src/tools/schedule/         same shape as pipeline/ (ScheduleBackend over fm_schedule's
                              Core; RealSchedule, ScheduleModel, text.rs, fixtures.rs,
                              tests.rs); view/ is a placeholder
    src/tools/pipeline/         backend.rs (PipelineBackend over fm_pipeline's Core;
                              RealPipeline), model.rs (PipelineModel: all behaviour),
                              text.rs (the copy), fixtures.rs (FixturePipeline, test and
                              `test-support` builds), tests.rs; view/ is a placeholder
examples/tarpack/             example manifests, valid, used by tests through include_str!
examples/dbmanager/           schema.sql (example database), example.toml (its config),
                              starter.toml (the inert commented starter file), and
                              validation-cases.json (the shared validate vectors: Rust
                              used by the rules tests; the other files by tests through
                              include_str!
docs/tarpack-manifest.md      the manifest, archive-layout, and extraction reference
docs/tarpack-e2e.md           manual end-to-end release checklist (Windows exe to Linux target)
docs/dbmanager-config.md      the Database Manager config reference (the format's only home)
docs/schedule.md              the Schedule Creator's flow and where its hooks go
docs/pipeline.md              the Pipeline's flow and where its step hooks go
docs/manual/user-manual.md    end-user manual; images/ are its screenshots, regenerated
                              by the Rust harness (filemanager-shoot; screenshots/README.md)
docs/gpui-test-ledger.md      every frontend test case and where it goes in the GPUI app
.github/scripts/            the PowerShell helpers CI runs: display resolution, image diff
.github/workflows/ci.yml      linux job: fmt, clippy, tests, the five-crate dependency
                              check, the gpui test-support check, the rfd check.
                              windows-test (windows-2025: clippy, tests) and
                              windows-build (windows-2025: release build, dumpbin on
                              the exe, the self-check, the display-resolution step,
                              the screenshot harness; uploads
                              FileManager-<version>-x64.exe, version from
                              `cargo metadata`); the Windows two run in parallel
.env.example                  configuration keys (none yet)
```

## Commands

```sh
cargo run -p fm-ui --example dialog_check -- <folder>  # manual dialog check (Windows)
cargo run -p filemanager                           # run the app (Windows; `-- --self-check` quits after one frame)
cargo build --release -p filemanager               # the portable exe, target/release/filemanager.exe
cargo run -p fm-shoot --bin filemanager-shoot -- --out shots   # screenshots (Windows, 100% scale)
cargo clippy -p fm-shoot --all-targets -- -D warnings           # the harness, and the app with test-support
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings   # includes clippy::pedantic (workspace lints); the app without test-support
cargo test --workspace   # runs the harness tests too; safe: the release build is its own `-p filemanager` run
```

- `.cargo/config.toml` links the C runtime statically for
  `x86_64-pc-windows-msvc` (`+crt-static`), so the portable exe needs no VC++
  redistributable; `cc` then builds zstd/liblzma with `/MT`. A `RUSTFLAGS`
  environment variable overrides the config's rustflags (dropping
  `+crt-static`), so set none. The Windows CI job runs `dumpbin /dependents` on
  `filemanager.exe` and fails if it lists `vcruntime*`, `msvcp*`,
  `api-ms-win-crt-*`, `zstd*`, `liblzma*`, `sqlite3*`, or `WebView2Loader.dll`,
  then uploads `FileManager-<version>-x64.exe`.
- The app builds headless on Linux (tests only; the window needs Windows), so
  the whole workspace builds and tests there with no system packages beyond a
  C compiler.
- The release build is a portable exe, not an installer.
- Native prerequisites: `fm-tarpack` depends on `zstd` and `liblzma`
  (static), which compile bundled C sources. Windows needs the MSVC toolchain
  (Visual Studio Build Tools, "Desktop development with C++"). Linux needs a C
  compiler (`cc`/`gcc`).
- `fm-dbmanager` depends on `rusqlite` with `bundled`, which compiles SQLite's
  C source with the same toolchain and static CRT as zstd/liblzma; the dumpbin
  check forbids `sqlite3*.dll`.

## Invariants

Being rewritten for GPUI (gpui-migration M10); rules that name Tauri, ts-rs or `lib/` no longer apply.

- A type that crosses the core/UI boundary is defined once and mirrored
  explicitly on the other side. Change both or neither.
- Destructive filesystem operations — delete, overwrite, move onto an existing
  path — are never silent. They are confirmed or recoverable, and a failure part
  way through a batch is reported, not swallowed.
- Tests never touch real user files. Every test that exercises the filesystem
  runs inside a temporary directory it creates and removes.
- Paths are handled as the platform's path type, not as display strings. Code
  that renders a path does not assume it is valid UTF-8.
- The release exe never contains GPUI's `test-support` or the screenshot
  harness: the release build is `cargo build --release -p filemanager`
  with default features, and CI asserts `target\release\filemanager-shoot.exe`
  does not exist. The harness is the `fm-shoot` crate, not a default member.
- Rust code is always `cargo fmt` clean and passes clippy with the `pedantic`
  group (set in `[workspace.lints.clippy]`; the `linux` and `windows-test` jobs
  run clippy with `-D warnings`, so a pedantic finding fails the build, and
  `windows-test` covers `#[cfg(windows)]` code). A new crate adds `[lints] workspace =
  true`. Fix the finding rather than silencing it; when silencing is right, use
  a scoped `#[expect(clippy::<lint>, reason = "...")]`, never a crate-wide
  `allow`.
- No secrets in the repository. Configuration comes from the environment, with a
  checked-in `.env.example` documenting every key.
- Accessibility is a requirement, not a polish item. Every interactive element
  is keyboard reachable and labelled.
- Each `.claude` agent and its `.codex` counterpart are the same role written
  for two runtimes. Change one, change the other.
- No code change is complete until the `reviewer` has seen it. An implementer
  run ends by handing its diff to the reviewer.
- The core/UI boundary is `apps/desktop/src/lib/`. The backend `implementer`
  owns all Rust and everything under `lib/`; the `ui-implementer` owns the rest
  of `apps/desktop/src/`.
- Files in `lib/generated/` are generated by ts-rs from Rust types and never
  hand-edited. The only writer is `apps/desktop/src-tauri/src/generated_types.rs`,
  via the regenerate command. `#[ts(export)]` is not used. `ts-rs` is a
  workspace dependency that each crate uses directly.
- The `fm-*` crates never depend on tauri. Tools never import each other;
  shared code goes in `fm-core`.
- Only `tools::register` calls `invoke_handler` or `setup`, once each (a test
  enforces it). Tauri keeps only the last call of either.
- The webview CSP in `tauri.conf.json` is restrictive. Changing it is a
  reviewed decision, not a fix-up.

## Adding a tool

1. Add a crate `crates/fm-<tool>` with no tauri dependency, and
   `[lints] workspace = true` in its `Cargo.toml`. If it has boundary
   types, add `ts-rs = { workspace = true }` and derive `ts_rs::TS`.
2. Add a module `src-tauri/src/tools/<tool>.rs`. It contributes only
   `#[tauri::command]` functions prefixed `<tool>_`, a managed-state
   constructor if needed, and optionally `setup(app)`. It never touches the
   `Builder`.
3. In `tools/mod.rs::register`:
   - add the tool's state with `.manage(...)`;
   - add its commands to the **single** `tauri::generate_handler![...]`;
   - call its `setup` from the single `.setup(...)`, if it has one.

   Tauri keeps only the last `invoke_handler` or `setup`, so never add a second
   one.
4. Append each boundary type's root to `EXPORTERS` in
   `src-tauri/src/generated_types.rs`, then run the regenerate command.
5. Add a typed wrapper `src/lib/<tool>.ts`, and a view folder
   `src/tools/<tool>/` with an entry in `src/tools/registry.ts`.
6. Keep persisted state under the tool's own namespace in `fm-core`'s store.

## Working style

Substantial changes go through the chain: planner → (ui-designer, when the
change has a visual surface) → approval → implementer and ui-implementer, one
task plan per run → reviewer.

When spawning an `implementer` or `ui-implementer`, give it the path of exactly
one task plan in `docs/plans/tasks/`, and nothing from the project plan: no
summary, no pasted excerpt. The task plan is self-contained. If an implementer
reports a gap in it, send the gap back to the planner or ui-designer to fix the
task plan; do not patch it in the prompt.

UI work uses the `impeccable` skill (`/impeccable <command>`): `ui-designer`
shapes and critiques, `ui-implementer` builds and polishes, both audit before
declaring done. The
backend `implementer` does not make visual decisions; `ui-implementer` does not
touch backend source. The two meet at the UI-facing half of the core contract,
which the `implementer` owns.
