# FileManager

A standalone application repository. It owns its own history, CI, and agent
chain.

## Status

Stack: a GPUI app (the gpui-component widgets) and Rust workspace crates for
domain logic. FileManager is a Windows-only desktop app distributed as a
portable `.exe` (no installer). It hosts several independent tools: the
Pipeline (`pipeline`: five steps; step 4, Check database, is real (over
`fm-dbmanager`) and writes `database-check-report.txt` in the folder; the other
four hooks are stubs), the
Tar Packager (`tarpack`) and the Schedule Creator (`schedule`, UI and plumbing
only: its parse and merge hooks are stubs). The Database Manager (`dbmanager`)
is complete (its Windows check is `docs/dbmanager-e2e.md`): crate (`fm-dbmanager`) and, in the
app, its tool core, model and views: reads, and edits (drafts, validation while
typing, save, create, conflicts, the leave and close guards, many-to-many link
staging with link fields, delete with its impact, the config watcher with
automatic reload, and developer mode's Edit config). Its one app-wide config is
`%ProgramData%\FileManager\dbmanager.toml` (`/etc/filemanager/dbmanager.toml`
elsewhere); the app only reads it, and a config that cannot be used fails closed
(everything read-only). Its views are the session frame, the table list, the
object list, the property sheet with its editors, save bar and conflict panel,
the pickers, the link checklists, the delete confirmation and the leave prompt.
See `docs/dbmanager.md`.

The app lives in `crates/filemanager` (package and binary `filemanager`, lib
`fm_app`): the Rust models, backends and views of every tool are in
`crates/filemanager/src/tools/`. The shared UI is `crates/fm-ui`, and the
screenshot harness is `crates/fm-shoot`.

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
  sub-commands the UI roles use are `shape` (the ui-designer's design briefs) and
  `critique` (of screenshots from `filemanager-shoot`); not `audit`, not `polish`.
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
Cargo.toml                    workspace: members crates/*, devtools/*; default-members is
                              every member except crates/fm-shoot (a new crate is added
                              to it; see Invariants);
                              [workspace.dependencies] pins
                              tempfile, notify-debouncer-mini, directories, gpui (gpui-pre
                              =0.3.16), gpui_platform (gpui-pre-platform =0.3.16, no
                              default features), gpui-component =0.13.0,
                              gpui-kit-assets =0.13.0, async-channel, log, windows (0.62;
                              the GPUI app's Windows dialogs), raw-window-handle, image (the harness's PNGs);
                              [workspace.lints.clippy] turns on pedantic, and every
                              crate opts in with [lints] workspace = true
.cargo/config.toml            [target.x86_64-pc-windows-msvc] static CRT (+crt-static)
.gitattributes                examples/**, crates/fm-dbmanager/assets/**,
                              crates/fm-tarpack/assets/** and docs/dbmanager-config.md: eol=lf
rust-toolchain.toml           stable channel (latest stable, not pinned)
rustfmt.toml
.config/nextest.toml          cargo-nextest profile `ci` (no retries, no fail-fast; the harness's capture
                              tests run one at a time in the `capture` test group)
devtools/
  doc-check/                  the doc drift checks CI runs: `doc-check [--root <dir>] [<check>...]`;
                              checks `gpui-messages` (the pinned gpui-pre-windows source still logs
                              fm_ui::platform::path_loss's two messages at error level), `dbmanager-config` (docs/dbmanager-config.md contains
                              fm-dbmanager's test EXAMPLE) and `design` (DESIGN.md's front
                              matter equals fm_ui's tokens); depends on fm-ui; its tests read
                              nothing from the repository
  task-plan-guard/            the PreToolUse hook binary (serde_json only); `decide` in
                              src/lib.rs, table-driven tests in tests/cases.rs
crates/
  fm-core/                    shared, tool-agnostic library.
                              `watch.rs` is FileWatcher (debounced watch of one file's
                              parent directory, notify-debouncer-mini);
                              `time.rs` is the UTC stamps (utc_stamp, utc_display)
  fm-dbmanager/               Database Manager domain library. Depends on fm-core only.
                              `db.rs` opens a SQLite file (`Database::open_read_only`
                              too: no read-write attempt, no probe file);
                              `state.rs` is the recent list, persisted as dbmanager/state;
                              `config/load.rs` reads the one config file (LoadedConfig);
                              `src/session/` is Session: reads (list, object, m2m_options),
                              schema/config change detection, and save (`save.rs`: checks,
                              reference resolution, one BEGIN IMMEDIATE transaction;
                              `links.rs`: many-to-many link adds, updates and removes in
                              that same transaction, strict conflicts;
                              `backup.rs`: the one backup before a session's first write;
                              `check.rs`: check_database, read-only, every row of every
                              listed table and junction against the rules, streamed to a
                              sink; no writes, no backup;
                              `delete.rs`: the delete impact preview and the confirmed delete);
                              `session/sql.rs` is the only module that assembles SQL text;
                              `src/tool/` is the tool core (Core: the app-wide config, the
                              recent databases, open/drop/reload/close, DbmanagerSnapshot,
                              DbmanagerError and its 22 kinds)
    assets/starter.toml       the inert starter config Edit config writes (embedded with
                              include_str!)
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
    assets/example.toml       the example manifest Create from example writes (embedded
                              with include_str!)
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
  fm-pipeline/                Pipeline domain library. Depends on `fm-dbmanager` (the
                              database check) and `fm-core`.
                              subdirectories() lists the units of work; one hook
                              per step (verify, batch, schedule, dbcheck, tarpack);
                              dbcheck is real (`src/dbcheck/`: check_database and
                              its report file), the other four are stubs returning
                              StepError::NotImplemented.
                              `StepEnv` (the Database Manager config path) is injected
                              by the app through `Core::with_env`, never resolved by a hook.
                              `src/session/` is the session logic (Core, Dir, Job,
                              Finished), its types and tests, with no UI types
  fm-ui/                      the UI every tool shares: package `fm-ui`, lib `fm_ui`. Depends
                              on no tool, no domain crate and not on `filemanager` (CI checks it). Feature
                              `test-support` turns on the probe's recording, jobs::WorkerGate
                              and platform::fake; the app enables it for its tests and its
                              `test-support` feature, never for the release exe.
    assets/icons/*.svg          the app's icons (no font files: fonts are system fonts)
    examples/dialog_check.rs    manual dialog check (`cargo run -p fm-ui --example dialog_check`)
    src/lib.rs                  the module list
    src/theme/                 tokens.rs (normative source of DESIGN.md), the palette and
                              appearance (mod.rs), tests.rs
    src/widgets/                the shared components (buttons, banners, dialog, menus,
                              middle_path.rs, status, tag ...), tests.rs
    src/text.rs                 the strings fm-ui shows (CANCEL, the shared tooltips) and the
                              key-cap and tooltip helpers (`Keys`, `key_hint`, `shortcut_tooltip`,
                              `button_tooltip`, `disclosure_tooltip`, `ShortcutText`)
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
                              path_loss.rs (log::Log that reports dropped names GPUI skips; its messages held to GPUI by doc-check)
    src/jobs.rs                 Worker (backend off the UI thread) and spawn_thread (long
                              jobs with progress); models never block the UI thread
    src/path.rs                 clean_path, shared by the tools' models
    src/probe.rs                `.tag("name")` on an element: records its bounds, and
                              `tag_with_tooltip` a widget's tooltip text (`probe::tooltip`)
                              (test and `test-support` builds only) so the harness can click
                              or clip to it; `record_control` / `controls` list every
                              button drawn in the latest frame, with its tooltip
                              and, through `record_named_control`, its accessible name;
                              `tag_named` records a tagged widget's accessible
                              name for `a11y_label`;
                              `tag_with_text` / `tagged_text` record the text an element
                              draws, read with `probe::text`;
                              only tags drawn in the latest frame resolve (the app's Shell calls
                              `begin_frame` once per draw; `frame` is the counter it advances, which the
                              harness's tag waits compare); `.tag` goes last in a chain
  fm-shoot/                   the screenshot harness: package `fm-shoot`, lib `fm_shoot`, bin
                              `filemanager-shoot`. Not a default member of the workspace; depends
                              on the app with its `test-support` feature, so the release exe
                              (`-p filemanager`) never contains it.
    src/lib.rs                  Scenario/Step API, run_scenario, check_client_size (a window
                              smaller than the scenario asks for fails it)
    src/cursor.rs               parks the real mouse cursor outside the window before it
                              opens; the harness's one `unsafe` call, Windows only
    src/steps.rs                the step player
    src/cli.rs, compare.rs      arg parsing and the child runner (60 s timeout); --compare, --check-manual
    src/manual.rs               the manual's image check behind --check-manual
    src/scenarios/              ui-implementer's; mod.rs (the list) and one file per tool
                              (dbmanager.rs, pipeline.rs, schedule.rs, tarpack.rs): one scenario per
                              manual image
    src/tests.rs                the harness's tests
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
                              dirs.rs (user_app_dirs, system_config_path, dbmanager_config_path,
                              user_documents_dir: the only callers of the real
                              folders; all but user_documents_dir panic in test and `test-support`
                              builds, user_documents_dir returns a fake path; the main
                              `filemanager` binary built with `--features
                              test-support` panics at startup by design, only
                              the fm-shoot harness runs with that feature),
                              dev_mode.rs (Ctrl+Alt+Shift+D global, keystroke interceptor), text.rs
                              (developer mode, drop and picker texts), tests.rs,
                              view/ (the chrome, ui-implementer's: sidebar.rs the tool
                              nav, notice.rs the shell notice, drop_overlay.rs, close_prompt.rs,
                              tests.rs)
    src/tools/                  registry (ToolId, ToolSlot, ToolHooks, build, BackendSet) and
                              one module per tool, each with its model, backend, text,
                              fixtures and a view/; tools never import each other
    src/tools/tarpack/          backend.rs (TarpackBackend over fm_tarpack's Core; RealTarpack),
                              model.rs (TarpackModel), text.rs, fixtures.rs (test and
                              `test-support` builds), tests.rs; view/ holds header.rs,
                              banners.rs, errors.rs, empty.rs, drop_result.rs,
                              entry_table.rs and entry_cells.rs, build_bar.rs,
                              build_result.rs, progress.rs, report.rs, keys.rs, shortcuts.rs,
                              tests.rs
    src/tools/dbmanager/        backend.rs (DbmanagerBackend over fm_dbmanager's tool Core;
                              RealDbmanager), model.rs (DbmanagerModel: places and history,
                              lists, object, the Linked objects state (LinkGroup, Add link to…,
                              reverse "via" lists), many-to-many link staging and link
                              conflicts, the draft, picker, save, conflict panel, delete
                              (DeleteState), notices and the config reload
                              (ConfigReloadKind)), draft.rs (Draft: pure edit state), text.rs,
                              fixtures.rs (FixtureEnv: a real Core over a temp-dir database;
                              test and `test-support` builds), tests.rs; view/ holds the
                              frame (header.rs, banners.rs, config_problems.rs, empty.rs,
                              keys.rs, shortcuts.rs), the workspace panes (workspace.rs,
                              table_nav.rs, object_list.rs, location_bar.rs, sheet.rs,
                              sheet_header.rs, section.rs, field_row.rs, values.rs,
                              reference.rs, referenced_by.rs, linked_objects.rs) and the
                              editing parts (editors.rs, save_bar.rs, error_summary.rs,
                              conflict.rs, leave.rs, picker.rs, delete.rs, checklist.rs,
                              link_fields.rs), units.rs (the sheet's recorded row units
                              for the jump snap, and snap_delta), tests.rs and tests/
                              (child test modules)
    src/tools/schedule/         same shape as pipeline/ (ScheduleBackend over fm_schedule's
                              Core; RealSchedule, ScheduleModel, text.rs, fixtures.rs,
                              tests.rs); view/ holds steps.rs,
                              apply.rs, tests.rs
    src/tools/pipeline/         backend.rs (PipelineBackend over fm_pipeline's Core;
                              RealPipeline), model.rs (PipelineModel: all behaviour),
                              text.rs (the copy), fixtures.rs (FixturePipeline, test and
                              `test-support` builds), tests.rs; view/ holds folder.rs,
                              steps.rs, run_bar.rs, tests.rs
examples/dbmanager/           schema.sql (example database), example.toml (its config):
                              documentation and the e2e checklist's inputs; nothing
                              embeds or reads them. Unit tests never read them: each test crate holds
                              its own inline copy (fm-dbmanager `src/test_data.rs`, the
                              app's `tools/dbmanager/sample_data.rs`, the tarpack
                              fixtures and manifest tests)
docs/tarpack-manifest.md      the manifest, archive-layout, and extraction reference
docs/tarpack-e2e.md           manual end-to-end release checklist (Windows exe to Linux target)
docs/dbmanager-config.md      the Database Manager config reference (the format's only home)
docs/dbmanager.md             the Database Manager's flow, model operations, error kinds, recovery,
                              concurrency and module map
docs/dbmanager-e2e.md         manual end-to-end release checklist (Windows 11; run with the exe of
                              a green windows-build run)
docs/schedule.md              the Schedule Creator's flow and where its hooks go
docs/pipeline.md              the Pipeline's flow and where its step hooks go
docs/manual/user-manual.md    end-user manual; images/ are its screenshots, regenerated
                              by the Rust harness (filemanager-shoot; docs/manual/screenshots/README.md)
docs/gpui-test-ledger.md      every frontend test case and where it goes in the GPUI app
.github/scripts/              the PowerShell helpers CI runs: set-display.ps1 (display resolution),
                              image-diff.ps1 (two PNGs; `-SelfTest`), compare-runs.ps1 (the
                              determinism gate; `-SelfTest`), defender-off.ps1 and
                              use-dev-drive.ps1 (speed only: the Windows jobs' setup)
.github/workflows/ci.yml      linux job: fmt, clippy (the workspace without fm-shoot, then
                              fm-shoot), tests (cargo-nextest, profile `ci`, plus
                              `cargo test --doc`), doc-check (built with the test features), the manual check (`--check-manual`), the test-data-folder guard, "fm-* crates
                              must not depend on the GPUI stack", "fm-ui must not depend on
                              the app or a tool's domain crate", "GPUI test-support must not
                              reach the release graph", "rfd must not reach the GPUI app".
                              windows-test (windows-2025: clippy, the display-resolution step, nextest) and
                              windows-build (windows-2025: release build, the check that
                              no filemanager-shoot.exe is in target\release, dumpbin on
                              the exe, the self-check, the display-resolution step, the
                              screenshot harness run twice and compared by compare-runs.ps1
                              (a size change, or more than 16 differing pixels in an image,
                              fails), the side-by-side
                              images; uploads FileManager-<version>-x64.exe, version from
                              `cargo metadata`). The Windows two run in parallel, both
                              on a ReFS Dev Drive (workspace copy, CARGO_HOME, TEMP)
                              with Defender real-time scanning off. Triggers: pull_request only; a new push
                              cancels the PR's superseded run; the actions L4 added are pinned by SHA
.env.example                  configuration keys (none yet)
```

## Commands

```sh
cargo run -p fm-ui --example dialog_check -- <folder>  # manual dialog check (Windows)
cargo run -p filemanager                           # run the app (Windows; `-- --self-check` quits after one frame)
cargo build --release -p filemanager               # the portable exe, target/release/filemanager.exe
cargo run -p fm-shoot --bin filemanager-shoot -- --out shots   # screenshots (Windows, 100% scale)
cargo clippy -p fm-shoot --all-targets -- -D warnings           # the harness, and the app with test-support
cargo run -p fm-shoot --bin filemanager-shoot -- --check-manual docs/manual   # the manual's images against the scenarios (any OS)
cargo run -p doc-check   # the doc drift checks (CI's linux job; CI builds it with
                         # `cargo build --workspace --tests --bin doc-check` to reuse the test build)
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings   # includes clippy::pedantic (workspace lints); the app without test-support
cargo test --workspace   # runs the harness tests too; safe: the release build is its own `-p filemanager` run
                         # (CI runs the same tests as `cargo nextest run --workspace --profile ci` plus `cargo test --doc --workspace`)
```

- `.cargo/config.toml` links the C runtime statically for
  `x86_64-pc-windows-msvc` (`+crt-static`), so the portable exe needs no VC++
  redistributable; `cc` then builds zstd/liblzma with `/MT`. A `RUSTFLAGS`
  environment variable overrides the config's rustflags (dropping
  `+crt-static`), so set none. The `windows-build` CI job runs `dumpbin /dependents` on
  `filemanager.exe` and fails if it lists `vcruntime*`, `msvcp*`,
  `api-ms-win-crt-*`, `zstd*`, `liblzma*`, `sqlite3*`, or `WebView2Loader.dll`,
  then uploads `FileManager-<version>-x64.exe`. To check a release exe by
  hand on Windows: `cargo build --release -p filemanager`, then
  `dumpbin /dependents target\release\filemanager.exe`.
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

- Views use the domain crates' session types through the tool's model; there
  is no mirror. The boundary between the two implementers is the public API of
  each tool's `model.rs` and `text.rs`, of `crates/filemanager/src/app/text.rs`
  and `fm_ui::text`, and the `fm_ui::probe` tags views set. A view that needs
  something a model lacks is a request to the planner.
- Destructive filesystem operations — delete, overwrite, move onto an existing
  path — are never silent. They are confirmed or recoverable, and a failure part
  way through a batch is reported, not swallowed.
- Tests never touch real user files. Every test that exercises the filesystem
  runs inside a temporary directory it creates and removes.
- Unit tests are self-contained: their data is written inline in the test
  code (or a `#[cfg(test)]` data module), never read from a checked-in
  fixture, example or vector file. A crate embeds (`include_str!`,
  `include_bytes!`) and its tests read only files inside its own
  directory; no test reads a doc, the cargo registry, or another crate's
  files. The one exception is the source-scan tests that read sibling
  crates' `src/` (`crates/filemanager/src/app/dirs.rs`,
  `crates/filemanager/tests/key_labels.rs`). Checks that compare the docs
  or a dependency's source with the code are CI programs, not tests:
  `doc-check` (`devtools/doc-check`) and `filemanager-shoot
  --check-manual docs/manual`.
- Paths are handled as the platform's path type, not as display strings. Code
  that renders a path does not assume it is valid UTF-8. File dialogs are our
  own wrapper over the Windows common item dialog and return paths exactly.
  Exception: Explorer drop is GPUI's and delivers only names that are valid
  Unicode; a dropped name it cannot deliver is reported to the user, never
  skipped silently.
- No filesystem or other blocking I/O on the UI thread: models call their
  backend through `fm_ui::jobs::Worker` and run long jobs with
  `fm_ui::jobs::spawn_thread`.
- The release exe never contains GPUI's `test-support`, the `test-support`
  features of `filemanager` and `fm-ui`, or the screenshot harness: the release
  build is `cargo build --release -p filemanager` with default features. The
  harness is the `fm-shoot` crate, which is not in `default-members`. CI checks
  the dependency graph for `test-support` and asserts that
  `target\release\filemanager-shoot.exe` does not exist (that absence check is
  in `windows-build`; the `linux` job checks the graph).
- The domain crates (`fm-core`, `fm-tarpack`, `fm-schedule`, `fm-pipeline`,
  `fm-dbmanager`) never depend on `gpui-pre`, `gpui-pre-platform` or
  `gpui-component`, not even in their tests. `fm-ui` depends on no domain crate
  but `fm-core`, and never on `filemanager` or `fm-shoot`. Nothing depends on
  `fm-shoot`. The app's tool modules never import each other (a test in
  `crates/filemanager` checks it). A domain crate never depends on another
  tool's crate, except `fm-pipeline`, whose steps run other tools' domain logic
  (`fm-dbmanager`, `fm-schedule`, `fm-tarpack`); none of them depends on
  `fm-pipeline`. Shared domain code goes in `fm-core`, shared UI code in `fm-ui`.
- Tools are registered in the single list in
  `crates/filemanager/src/tools/mod.rs` (`build`, `ToolId`).
- GPUI crates and gpui-component are pinned exactly; `Cargo.lock` is committed
  and CI uses `--locked`; no vendoring; an upgrade is its own reviewed change and passes `doc-check
  gpui-messages`, which holds `fm_ui::platform::path_loss`'s messages to the
  pinned GPUI's source.
- Rust code is always `cargo fmt` clean and passes clippy with the `pedantic`
  group (set in `[workspace.lints.clippy]`; the `linux` and `windows-test` jobs
  run clippy with `-D warnings`, so a pedantic finding fails the build, and
  `windows-test` covers `#[cfg(windows)]` code). A new crate adds `[lints] workspace =
  true` and is added to `default-members`. Fix the finding rather than silencing
  it; when silencing is right, use a scoped
  `#[expect(clippy::<lint>, reason = "...")]`, never a crate-wide `allow`.
- No secrets in the repository. Configuration comes from the environment, with a
  checked-in `.env.example` documenting every key.
- Keyboard operation and labels are requirements. Every interactive element is
  keyboard reachable and labelled (a visible label, or a tooltip for an
  icon-only control). Screen-reader support, axe-style audits, high contrast and
  text scaling are not requirements.
- Each `.claude` agent and its `.codex` counterpart are the same role written
  for two runtimes. Change one, change the other.
- No code change is complete until the `reviewer` has seen it. An implementer
  run ends by handing its diff to the reviewer. The reviewer also checks copy
  changes: a changed string in an `app/text.rs`, `fm_ui::text` or a tool's
  `text.rs` must be intended, and the docs that quote it updated.
- Ownership is by path. The backend `implementer` owns the domain crates
  (`fm-core`, `fm-tarpack`, `fm-schedule`, `fm-pipeline`, `fm-dbmanager`),
  `devtools/**`, `.github/`, `.cargo/`, every `Cargo.toml` and `Cargo.lock`; in
  `crates/fm-ui`, `lib.rs`, `platform/`, `jobs.rs`, `probe.rs`, `path.rs`,
  `text.rs` and `examples/`; all of `crates/filemanager` except
  `src/app/view/` and `src/tools/*/view/`; all of `crates/fm-shoot` except
  `src/scenarios/`; and the docs except `DESIGN.md` and `PRODUCT.md`. The
  `ui-implementer` owns, in `crates/fm-ui`, `theme/`, `widgets/`, `fonts.rs`,
  `assets.rs` and `assets/icons/`; `crates/filemanager/src/app/view/` and
  `src/tools/*/view/`; and `crates/fm-shoot/src/scenarios/`.
- In a shared checkout, commit only your own paths with `git commit --
  <path>...`; never `git commit -a`, `git add -A` or `git add .`.

## Adding a tool

1. A crate `crates/fm-<tool>` with no UI dependency and `[lints] workspace =
   true`. Its session logic goes in `src/session/`, testable without the app.
   - Add it to `default-members` in the root `Cargo.toml`.
   - Add it to the domain-crate list of CI's "must not depend on the GPUI
     stack" step and of the fm-ui dependency check.
2. `crates/filemanager/src/tools/<tool>/`:
   - `backend.rs` (trait, one method per operation, and the real impl over the
     crate's `Core`);
   - `model.rs` (the view-model entity);
   - `text.rs` (copy);
   - `fixtures.rs` (`#[cfg(any(test, feature = "test-support"))]`);
   - `mod.rs` (`ToolHooks`);
   - `view/` (UI, the ui-implementer's).
3. A `ToolId` variant and an entry in `tools::build`; fixture ids in
   `BackendSet`.
4. Its screenshot scenarios in `crates/fm-shoot/src/scenarios/`.
5. Persisted state under the tool's own namespace in `fm-core`'s `Store`.

## Working style

Substantial changes go through the chain: planner → (ui-designer, when the
change has a visual surface) → approval → implementer and ui-implementer, one
task plan per run → reviewer.

When spawning an `implementer` or `ui-implementer`, give it the path of exactly
one task plan in `docs/plans/tasks/`, and nothing from the project plan: no
summary, no pasted excerpt. The task plan is self-contained. If an implementer
reports a gap in it, send the gap back to the planner or ui-designer to fix the
task plan; do not patch it in the prompt.

UI work uses the `impeccable` skill (`/impeccable <command>`), for two
sub-commands only: the `ui-designer` runs `shape` and `critique`, and the
`ui-implementer` runs `critique` on screenshots from `filemanager-shoot`. There
is no `audit` and no `polish`. The backend `implementer` does not make visual
decisions; the `ui-implementer` does not touch backend source. The two meet at
the public API of each tool's model and text (see Invariants).
