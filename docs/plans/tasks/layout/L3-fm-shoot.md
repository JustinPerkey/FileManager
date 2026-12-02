# L3 — Split out `fm-shoot`; the app's `shoot` feature becomes `test-support`

Status: approved (2026-12-02, human); amended the same day at the human's
request: CI "split and merge" (the Windows job split in two, the harness
tests folded into the workspace test run; see "CI after this milestone")
Project: layout   Depends on: L2 (landed: `crates/fm-ui` exists)

## Goal

Move the screenshot harness from `crates/filemanager` into its own crate,
`crates/fm-shoot` (lib `fm_shoot`, bin `filemanager-shoot`). Rename the
app's feature `shoot` to `test-support`, and make the workspace, CI and
docs keep the harness and `test-support` out of the release exe. Speed CI
up while doing it: split the Windows job into two parallel jobs, and run
the harness tests in the same `cargo test` as the workspace, so the app is
compiled for tests once, not twice. Every check CI has today stays.

## Context

### Today (after L1 and L2)

- **The app crate.** `crates/filemanager` is package and binary
  `filemanager`, lib `fm_app`.
  - Its feature `shoot` turns on GPUI and `gpui_platform` `test-support`,
    `dep:image`, `dep:rusqlite`, `dep:tempfile` and `fm-ui/test-support`.
  - `[[bin]] filemanager-shoot` (`src/bin/filemanager-shoot.rs`) has
    `required-features = ["shoot"]`.
  - `src/shoot/` holds `mod.rs` (Scenario/Step API, `run_scenario`,
    `scenarios()`), `steps.rs`, `cli.rs`, `compare.rs`, `tests.rs`, and
    `scenarios/{mod,pipeline,schedule,tarpack}.rs`.
- **What the harness uses from the app:**
  - `AppSetup` (`for_tests`, `with_closed_worker_gate`), `init_app` and
    `open_main_window`;
  - `app::shell::{Shell, test_support::open}`;
  - `tools::{build, ToolId}` and `tools::<tool>::fixtures::*Fixture`.

  From fm-ui it uses `fm_ui::theme` (`set_override` for `--dark`) and
  `fm_ui::probe`.
- **Code inside the app** under `cfg(any(test, feature = "shoot"))`:
  - `app/dirs.rs`: the real-folder functions panic, and
    `user_documents_dir` is fake;
  - `jobs` gate use;
  - `lib.rs`: `AppSetup::for_tests`, `closed_worker_gate`;
  - `tools/mod.rs` and each `tools/<tool>/mod.rs`: `BackendSet::fixtures`
    and the fixture backends;
  - `tools/dbmanager/{backend,model}.rs`.

  About 50 lines in all. `grep -rn 'feature = "shoot"' crates/filemanager`
  lists them.
- **`shoot/tests.rs` paths.** It reads
  `concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/manual/user-manual.md")`
  and `CARGO_MANIFEST_DIR/../../docs/manual/images`. `crates/fm-shoot` is at
  the same depth, so both stay valid.
- **CI** (`.github/workflows/ci.yml`):
  - linux runs `cargo clippy --workspace …`, `cargo test --workspace …`,
    then `cargo clippy -p filemanager --features shoot --all-targets`,
    `cargo test -p filemanager --features shoot`, and the release-graph
    check (its negative control uses `--features shoot`);
  - windows runs the same, then:
    - `cargo build --release -p filemanager`;
    - the `target\release\filemanager-shoot.exe` absence check;
    - dumpbin;
    - the self-check;
    - "Screenshot harness lint and tests" (`-p filemanager --features shoot`);
    - "Screenshots": `cargo build -p filemanager --features shoot --bin
      filemanager-shoot`, then runs `target\debug\filemanager-shoot.exe`;
    - "Side-by-side images".

### Design

- **`crates/fm-shoot/Cargo.toml`:**
  - lib `fm_shoot` (`src/lib.rs`, the old `shoot/mod.rs`);
  - `[[bin]] name = "filemanager-shoot"`, path `src/main.rs` (the old
    `src/bin/filemanager-shoot.rs`);
  - dependencies:
    - `filemanager = { path = "../filemanager", features = ["test-support"] }`;
    - `fm-ui = { path = "../fm-ui", features = ["test-support"] }`;
    - `gpui` and `gpui_platform` with `test-support`;
    - `image`, and `tempfile`/`rusqlite` if the harness itself uses them;
  - `[dev-dependencies]` as its tests need;
  - `[lints] workspace = true`, workspace package fields.
  - No `required-features`: the crate is the gate.
- **The app's feature.** Rename `filemanager`'s `shoot` feature to
  `test-support`. Every `feature = "shoot"` in `crates/filemanager` becomes
  `feature = "test-support"`. `test-support` keeps:
  - `fm-ui/test-support`;
  - `dep:rusqlite` and `dep:tempfile` (the dbmanager fixtures);
  - GPUI `test-support` **only if** code left in the app needs it (for
    example `app::shell::test_support`). Otherwise that moves to fm-shoot.

  `dep:image` moves to fm-shoot; update the comment on `image` in the root
  `Cargo.toml`. Remove the `[[bin]] filemanager-shoot` and `src/bin/` from
  the app.
- **Visibility.** Items the harness uses that are `pub(crate)` today
  become `pub`, under `#[cfg(any(test, feature = "test-support"))]` where
  they are test-only. For example `app::shell::test_support` and the
  fixture types. Do not widen anything else.
- **Workspace.**
  - Add `default-members` to the root `Cargo.toml`, listing every member
    except `crates/fm-shoot`, so a bare `cargo build --release` at the root
    never unifies `test-support` into the app.
  - A comment says why, and that a new crate is added to the list.
  - `members` stays `["crates/*", "devtools/*"]`.
- **Why clippy excludes fm-shoot from its workspace run, and tests do
  not.** `fm-shoot` is a member, so `--workspace` unifies
  `filemanager/test-support` on for that one cargo invocation.
  - **Clippy** must still lint the app's release code paths, the ones
    under `cfg(not(any(test, feature = "test-support")))` (for example the
    real-folder branches of `app/dirs.rs`). Those vanish when the feature
    is on, so clippy keeps two runs: `--workspace --exclude fm-shoot`
    (the app without the feature) and `-p fm-shoot` (the harness, and the
    app with it). Clippy runs are check builds and cost little.
  - **Tests** are folded into one run, `cargo test --workspace --locked`.
    The app's test build then has `test-support` on, which changes nothing
    for its unit tests (they compile with `cfg(test)`, which already turns
    on every `cfg(any(test, feature = "test-support"))` item, and its
    dev-dependencies already turn on `fm-ui/test-support` and GPUI's
    `test-support`). It saves compiling the app, fm-ui and GPUI a second
    time for `-p fm-shoot` (the "shoot tests" step: 4.1 min of the current
    ~20-minute Windows job).
  - **Why this is safe for the release exe.** Cargo unifies features per
    invocation and per profile: the test run is its own invocation in the
    dev/test profile. The release exe comes from a separate
    `cargo build --release -p filemanager --locked`, which selects only
    `filemanager` and so never sees fm-shoot's request for `test-support`.
    The release-graph check (`cargo tree -p filemanager …`, below) and the
    `filemanager-shoot.exe` absence check prove it on every run, as today.
  - **What to verify while folding.** Before switching CI, check that no
    test of `crates/filemanager` depends on `test-support` being **off**:
    an integration test under `crates/filemanager/tests/` or a doctest
    (they link the lib built without `cfg(test)`, so the feature now
    reaches them). Today there is no `tests/` folder; if one exists when
    this runs, or a doctest relies on the release path, report it in the
    PR. A debug `target/debug/filemanager(.exe)` built by the test run
    carries `test-support` and panics at startup (`app::dirs`) by design;
    nothing runs it (the self-check uses `target\release`).
- **CI after this milestone.** Keep every check the current `ci.yml` has;
  only where they run and how they are grouped changes.
  - **linux** (one job, as today):
    - `cargo fmt --all --check`;
    - `cargo clippy --workspace --exclude fm-shoot --all-targets --locked -- -D warnings`;
    - `cargo clippy -p fm-shoot --all-targets --locked -- -D warnings`;
    - the test data folder (`XDG_DATA_HOME`), then **one**
      `cargo test --workspace --locked` (the harness tests included), then
      "Tests must not touch the real user data folder";
    - the domain-crate GPUI check, the fm-ui dependency check (L2), the
      release-graph check and the rfd check.
  - The release-graph check:
    - its positive check stays `cargo tree -p filemanager` (no features)
      for `gpui-pre` and `fm-ui`;
    - its negative control becomes `cargo tree -p fm-shoot …` (must show
      `test-support`);
    - add `cargo tree -p filemanager -i fm-shoot`, which must match nothing
      (the app never depends on the harness).
  - **windows**, split into two jobs that run in parallel, both
    `runs-on: windows-2025`, each with its own checkout, toolchain and
    `Swatinem/rust-cache@v2` (its default cache key includes the job id,
    so the two caches stay separate: keep that, since the two jobs build
    different things):
    - **`windows-test`** (lint and tests; the only place the
      `#[cfg(windows)]` code is linted and tested):
      - `cargo clippy --workspace --exclude fm-shoot --all-targets --locked -- -D warnings`;
      - `cargo clippy -p fm-shoot --all-targets --locked -- -D warnings`
        (was half of "Screenshot harness lint and tests");
      - `cargo test --workspace --locked` (the fold: replaces both
        `cargo test --workspace` and the harness's `cargo test`).
    - **`windows-build`** (the shipped exe and the screenshots):
      - `cargo build --release -p filemanager --locked`;
      - the `target\release\filemanager-shoot.exe` absence check, right
        after the release build and before anything else is built;
      - dumpbin;
      - the self-check;
      - "Screenshots": `cargo build -p fm-shoot --bin filemanager-shoot
        --locked` (dev profile; the exe is still
        `target\debug\filemanager-shoot.exe`), the two runs, the
        determinism list, the `--only no-such` negative control;
      - "Side-by-side images";
      - the screenshots artifact and the exe artifact
        (`FileManager-<version>-x64.exe`), unchanged.
    - **Action versions.** Every job (`linux`, `windows-test`,
      `windows-build`) uses `actions/checkout@v5`, and every upload uses
      `actions/upload-artifact@v6`, as `ci.yml` does today (the v4
      versions ran on the deprecated Node 20 runtime);
      `Swatinem/rust-cache@v2` is already on Node 24. Add no action that
      declares Node 20 (`runs.using: node20` in its `action.yml`); check
      any new one before adding it. `upload-artifact@v6` cannot upload to
      the same artifact name twice in a run, so each name is uploaded by
      exactly one step of one job: `screenshots` and the exe
      (`FileManager-<version>-x64.exe`), both only in `windows-build`.
      `windows-test` and `linux` upload nothing; any upload added later
      needs a new, unique name.
    - The jobs share nothing and need no `needs:`. A PR needs both green
      (if branch protection names the old `windows` check, the PR lists
      the new names `windows-test` and `windows-build` for the human to
      update the rule).
  - **Expected time** (from the current run: test 6.4 min, shoot tests
    4.1, release 3.4, screenshots 2.7, on a job of about 20 minutes):
    `windows-test` ≈ setup + clippy + one test run of about 7 minutes;
    `windows-build` ≈ setup + release 3.4 + a fresh dev build of the
    harness (it used to reuse the test build's artifacts; unmeasured,
    likely 3–4 min) + screenshots 2.7 + dumpbin, self-check, artifacts.
    Both should land near 11–12 minutes, so the Windows wall time drops
    from about 20 to about 12. Linux loses the separate harness test
    compile too. Report the measured times in the first PR run after
    Actions is back.
- `app/dirs.rs`'s doc says the main `filemanager` binary built with
  `--features shoot` panics at startup by design. Make it
  `--features test-support`, and say the harness is `fm-shoot`. Its source
  guard `no_direct_system_dirs` also scans `CARGO_MANIFEST_DIR/../fm-shoot/src`.

### Docs

`CLAUDE.md`:
- Layout: a `crates/fm-shoot/` block replaces the app's `src/shoot/` and
  `src/bin/` entries; the app's block names feature `test-support`.
- Commands:
  - `cargo run -p fm-shoot --bin filemanager-shoot -- --out shots`;
  - `cargo clippy -p fm-shoot --all-targets -- -D warnings`;
  - the workspace clippy line with `--exclude fm-shoot`; the test line
    `cargo test --workspace` (it runs the harness tests too, and is safe:
    the release build is its own `-p filemanager` invocation);
  - the release command `cargo build --release -p filemanager`.
- Layout: the `.github/workflows/ci.yml` line names the jobs `linux`,
  `windows-test` (clippy, tests) and `windows-build` (release build,
  dumpbin, self-check, screenshots, artifacts), the Windows two in
  parallel.
- The existing invariant bullet "The release exe never contains GPUI's
  `test-support` or the screenshot harness: the release build is `cargo
  build --release -p filemanager` with default features, and CI asserts
  `target\release\filemanager-shoot.exe` does not exist". Add: "the harness
  is the `fm-shoot` crate, not a default member". Leave the other
  invariants for the docs milestone.

Also:
- `docs/manual/screenshots/README.md` (commands; scenario path
  `crates/fm-shoot/src/scenarios/`; API in `crates/fm-shoot/src/lib.rs`;
  the feature wording);
- `README.md` if it names the harness;
- `docs/gpui-test-ledger.md`: extend L2's header line with `shoot::` tests
  living in `crates/fm-shoot` (one line, no row rewrites).

### Rules

- `git mv` for every moved file.
- No behaviour change in the harness (same flags, output lines, exit
  codes, 60 s child timeout).
- fmt and clippy pedantic with `-D warnings`.
- Tests stay in temp dirs.
- The release exe never contains `test-support` or the harness.
- `Cargo.lock` adds `fm-shoot`, with no version changes.
- `CLAUDE.md` describes the tree after the change.

## Files

- **Create:** `crates/fm-shoot/Cargo.toml`.
- **Move:**
  - `crates/filemanager/src/shoot/mod.rs` → `crates/fm-shoot/src/lib.rs`;
  - `shoot/{steps,cli,compare,tests}.rs` → `crates/fm-shoot/src/`;
  - `shoot/scenarios/` → `crates/fm-shoot/src/scenarios/`;
  - `src/bin/filemanager-shoot.rs` → `crates/fm-shoot/src/main.rs`.
- **Edit:**
  - root `Cargo.toml` (`default-members`, the `image` comment);
  - `crates/filemanager/Cargo.toml`;
  - `crates/filemanager/src/lib.rs` (drop `pub mod shoot`);
  - every `feature = "shoot"` site in `crates/filemanager`;
  - the visibility of harness-used items;
  - `app/dirs.rs` (doc, guard scope);
  - `crate::` → `fm_app::` / `fm_ui::` imports in the moved files. In
    `scenarios/` (the ui-implementer's), import lines only.
  - `.github/workflows/ci.yml`, `Cargo.lock`, `CLAUDE.md`,
    `docs/manual/screenshots/README.md`, `docs/gpui-test-ledger.md` (header
    line).
- **Do not touch:** `docs/plans/**`; `DESIGN.md`, `PRODUCT.md`; scenario
  content; the domain crates; fm-ui beyond what a compile error forces
  (report it).

## Acceptance criteria

- `crates/fm-shoot` exists; `crates/filemanager` has no `src/shoot/`, no
  `src/bin/`, no `filemanager-shoot` target, and no `feature = "shoot"`
  anywhere (`grep -rn '"shoot"' crates/` is empty).
- `cargo metadata --no-deps`:
  - package `filemanager` has targets lib `fm_app` and bin `filemanager`
    only;
  - package `fm-shoot` has lib `fm_shoot` and bin `filemanager-shoot`;
  - `default-members` excludes `fm-shoot`.
- `cargo build --release -p filemanager` on Linux produces no
  `target/release/filemanager-shoot` (the Linux analogue of the CI check;
  show `ls target/release` in the PR).
- The release-graph check passes with the new negative control. The app's
  graph does not contain `fm-shoot`.
- `fm_shoot`'s tests pass on Linux, including `every_manual_image_has_a_scenario`
  and `no_orphan_manual_images`, which read `docs/manual/` through the
  manifest-relative paths.
- Every Linux CI step passes locally (output in the PR).
- `ci.yml` has jobs `linux`, `windows-test` and `windows-build`, and no
  `cargo test -p fm-shoot` step; every check of today's `ci.yml` is still
  in one of them. The PR has a table: each old step → its new job and step.
- Every job uses `actions/checkout@v5`; every upload is
  `actions/upload-artifact@v6` with a name no other step uploads; no
  action in `ci.yml` declares Node 20.
- `cargo test --workspace --locked` runs the `fm_shoot` tests (their names
  appear in its output) and every test of the other crates.

## Tests proving completion

```sh
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets --locked -- -D warnings
cargo clippy -p fm-shoot --all-targets --locked -- -D warnings
cargo test --workspace --locked          # the harness tests included (the fold)
cargo build --release -p filemanager --locked && ls target/release
```

Plus the CI cargo-tree steps, run by hand.

**Only Windows can confirm** (list in the PR; owed until Windows CI is
back):
- that the two Windows jobs run in parallel and both pass, and their times;
- the full windows jobs:
  - MSVC clippy;
  - the release build;
  - the absence of `target\release\filemanager-shoot.exe`;
  - dumpbin;
  - self-check;
- `cargo run -p fm-shoot --bin filemanager-shoot -- --out shots`
  rendering every scenario, plus `--only no-such` exiting non-zero;
- `--compare`.

## Merging

Windows CI is down (a GitHub Actions outage). The human decided on
2026-12-02 that this milestone merges on **the Linux checks above plus
review**, without waiting for Windows.
- Do not hold the PR for Windows.
- Do not try to run the Windows job some other way.
- List in the PR every item under "Only Windows can confirm"; they are
  checked when Actions returns.

## Out of scope

- Changing any scenario, flag or output.
- Splitting fm-ui further.
- Rewriting the other invariants, the agent roles and "Adding a tool" (the
  docs milestone that follows).

## Risks

- **Feature unification.** Anyone who runs `cargo build --release
  --workspace` gets an app built with `test-support`. It panics at startup
  (`app::dirs`), so it cannot ship silently. The documented release command
  is `-p filemanager`, and `default-members` protects the bare command.
- **The fold hides a release-path compile error in tests.** With
  `test-support` on in the test run, code only compiled without the
  feature is not built by `cargo test`. It is still built by the clippy
  run without fm-shoot and by the release build, so a break there still
  fails CI.
- **Harness-only API widening.** Keep new `pub` items behind
  `cfg(any(test, feature = "test-support"))`, so the release lib's API does
  not grow.
- **CI step and job names** referenced by docs (`docs/manual/screenshots/README.md`
  says "the windows job"): keep the step names; update the doc to
  `windows-build`.
