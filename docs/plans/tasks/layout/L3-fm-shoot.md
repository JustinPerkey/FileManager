# L3 — Split out `fm-shoot`; the app's `shoot` feature becomes `test-support`

Status: approved (2026-12-02, human)
Project: layout   Depends on: L2 (landed: `crates/fm-ui` exists)

## Goal

Move the screenshot harness from `crates/filemanager` into its own crate,
`crates/fm-shoot` (lib `fm_shoot`, bin `filemanager-shoot`). Rename the
app's feature `shoot` to `test-support`, and make the workspace, CI and
docs keep the harness and `test-support` out of the release exe.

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
- **Why CI excludes fm-shoot from workspace runs.** `fm-shoot` is a member,
  so `--workspace` unifies `filemanager/test-support` on. The workspace runs
  become `--workspace --exclude fm-shoot`, which keeps linting the app
  without the feature, and the harness gets its own `-p fm-shoot` runs, as
  today.
- **CI after this milestone.**
  - linux:
    - `cargo clippy --workspace --exclude fm-shoot --all-targets --locked -- -D warnings`;
    - `cargo test --workspace --exclude fm-shoot --locked`;
    - `cargo clippy -p fm-shoot --all-targets --locked -- -D warnings`;
    - `cargo test -p fm-shoot --locked`.
  - The release-graph check:
    - its positive check stays `cargo tree -p filemanager` (no features)
      for `gpui-pre` and `fm-ui`;
    - its negative control becomes `cargo tree -p fm-shoot …` (must show
      `test-support`);
    - add `cargo tree -p filemanager -i fm-shoot`, which must match nothing
      (the app never depends on the harness).
  - windows:
    - the same clippy/test split;
    - "Screenshot harness lint and tests" uses `-p fm-shoot`;
    - "Screenshots" builds `cargo build -p fm-shoot --bin filemanager-shoot
      --locked` (the exe is still `target\debug\filemanager-shoot.exe`);
    - release build, absence check, dumpbin, self-check and artifact are
      unchanged.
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
  - the workspace clippy/test lines with `--exclude fm-shoot`;
  - the release command `cargo build --release -p filemanager`.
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

## Tests proving completion

```sh
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets --locked -- -D warnings
cargo test --workspace --exclude fm-shoot --locked
cargo clippy -p fm-shoot --all-targets --locked -- -D warnings
cargo test -p fm-shoot --locked
cargo build --release -p filemanager --locked && ls target/release
```

Plus the CI cargo-tree steps, run by hand.

**Only Windows can confirm** (list in the PR; owed until Windows CI is
back):
- the full windows job:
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
- **Harness-only API widening.** Keep new `pub` items behind
  `cfg(any(test, feature = "test-support"))`, so the release lib's API does
  not grow.
- **CI step names** referenced by docs (`docs/manual/screenshots/README.md`
  describes the windows job): keep the step names, or update the doc.
