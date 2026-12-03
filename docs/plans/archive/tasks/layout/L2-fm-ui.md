# L2 — Split out `fm-ui`: the UI every tool shares

Status: done (archived). Previous status: approved (2026-12-02, human)
Project: layout   Depends on: L1 (landed: the app is `crates/filemanager`)

## Goal

Create `crates/fm-ui` (lib `fm_ui`) holding the theme, widgets, platform,
jobs, fonts, assets, probe, `clean_path` and the strings fm-ui shows. Move
them out of `crates/filemanager` with no behaviour change, and carry the
test and harness switches across the crate edge with a `test-support`
feature.

## Context

### Where things go

| Module in `fm-ui` | Moved from (`crates/filemanager/…`) | Notes |
|---|---|---|
| `src/theme/` | `src/theme/` | with `tests.rs` (it reads `../../DESIGN.md`; same depth, still valid) |
| `src/widgets/` | `src/widgets/` | with `tests.rs` |
| `src/platform/` | `src/platform/` | all files: `mod.rs`, `gpui.rs`, `gate.rs`, `fake.rs`, `path_loss.rs`, `shell_error.rs`, `win_dialog.rs`, `win_shell.rs` |
| `src/jobs.rs` | `src/jobs.rs` | with its `gate` module and tests |
| `src/fonts.rs` | `src/fonts.rs` | |
| `src/assets.rs`, `assets/icons/*.svg` | `src/assets.rs`, `assets/icons/` | `include_bytes!("../assets/icons/…")` stays valid. `assets/icon.ico` **stays** in `crates/filemanager` (its `build.rs` embeds it) |
| `src/probe.rs` | `src/app/probe.rs` | `fm_ui::probe` |
| `src/path.rs` | `src/app/path.rs` | `fm_ui::path::clean_path` |
| `src/text.rs` (new) | the strings of `src/app/text.rs` that fm-ui code uses (today only `CANCEL`, used by `widgets/dialog.rs`) | the rest of `app/text.rs` stays (`PICK_FAILED`, developer mode, drop texts); the app may re-export `CANCEL` if that keeps diffs small, but there is one definition. Move only `CANCEL`: the key-cap helpers (`Keys`, `KEYS_OR`, `key_hint`, `shortcut_tooltip`) are added here later by gpui-migration M3d, not by L2 (no new code in a move) |
| `examples/dialog_check.rs` | `examples/dialog_check.rs` | `cargo run -p fm-ui --example dialog_check`; update `docs/gpui-dialogs-check.md` |

Stay in `crates/filemanager`:
- `main.rs`, `lib.rs` (`run`, `run_with`, `AppSetup`, `init_app`,
  `open_main_window`);
- `build.rs`, `assets/icon.ico`;
- `app/` (`shell.rs`, `drop.rs`, `guard.rs`, `dirs.rs`, `dev_mode.rs`,
  `text.rs`, `view/`, `tests.rs`);
- `tools/`, `shoot/`, `bin/`.

### Why the cut is clean

A grep of `crate::` uses (2026-12-02) shows:
- `theme/` uses only `fonts`;
- `widgets/` uses `theme`, `fonts`, `assets`, `app::probe` and `app::text`;
- `platform/`, `jobs.rs`, `fonts.rs`, `assets.rs`, `app/probe.rs` and
  `app/path.rs` use nothing else in the app;
- none of them uses `tools`, `app::shell`, `app::dirs` or `lib.rs` items.

Check again before moving. If something does cross, report it; do not
move app code into fm-ui to make it compile.

### Dependencies

- `fm-ui`'s `Cargo.toml`:
  - `gpui`, `gpui_platform` if needed, `gpui-component`, `gpui-kit-assets`,
    `async-channel` and `log` (all `workspace = true`);
  - `[target.'cfg(windows)'.dependencies]` `windows` and `raw-window-handle`;
  - `fm-core` only if a moved module uses it;
  - `[dev-dependencies]`: `gpui` with `test-support`, and `tempfile` if the
    tests use it;
  - `[lints] workspace = true`, and `version`, `edition`, `license`,
    `publish` and `rust-version` from the workspace.
- It **never** depends on `filemanager`, `fm-shoot`, `fm-tarpack`,
  `fm-schedule`, `fm-pipeline` or `fm-dbmanager`.
- Remove from `crates/filemanager/Cargo.toml` any dependency only the moved
  code used (for example `windows`/`raw-window-handle` if nothing left in
  the app uses them).
- `Cargo.lock` gains the `fm-ui` package. No version changes, no
  `cargo update`.

### The `test-support` feature: how the switches cross the crate edge

Today the switches are `cfg(any(test, feature = "shoot"))` in one crate.
`cfg(test)` is set only for the crate under test, so after the split the
app's tests would get fm-ui *without* its test code. Therefore:

- `fm-ui` gets `[features] default = []` and `test-support = []`. Every
  `cfg(any(test, feature = "shoot"))` in the moved code becomes
  `cfg(any(test, feature = "test-support"))`. Today these are:
  - probe recording (`imp`, `Tagged`, `reset`, `begin_frame`, `bounds`,
    `a11y_label`, `Tag::tag`'s recording arm);
  - `jobs::WorkerGate`;
  - `platform::fake`.
- An item in the moved code that is `cfg(test)` today but used by the
  app's or the harness's tests gets the same treatment. Candidates:
  `widgets/middle_path.rs` (~lines 54–70, 142), `theme/mod.rs` (~9, 337),
  `widgets/mod.rs` (~47), `widgets/button.rs` (~410). The compiler finds
  the rest. Items only fm-ui's own tests use stay `cfg(test)`.
- `crates/filemanager/Cargo.toml`:
  - `[dev-dependencies]` adds `fm-ui = { path = "../fm-ui", features =
    ["test-support"] }`, so the app's tests record probe bounds and see
    `FakePlatform` and `WorkerGate`;
  - the `shoot` feature adds `"fm-ui/test-support"`;
  - the normal dependency is `fm-ui = { path = "../fm-ui" }` with no
    features.
- **Release.** `cargo build --release -p filemanager` must build fm-ui
  without `test-support`. Resolver 2 keeps dev-dependency features out of
  non-test builds.
- **The probe's frame counter** is a thread-local in fm-ui; the `Shell`
  calls `fm_ui::probe::begin_frame()` once per draw, as today.

### Imports

In `crates/filemanager`, rewrite:
- `crate::theme` → `fm_ui::theme`;
- `crate::widgets` → `fm_ui::widgets`;
- `crate::platform` → `fm_ui::platform`;
- `crate::jobs` → `fm_ui::jobs`;
- `crate::fonts` → `fm_ui::fonts`;
- `crate::assets` → `fm_ui::assets`;
- `crate::app::probe` → `fm_ui::probe`;
- `crate::app::path` → `fm_ui::path`;
- `crate::app::text::CANCEL` → `fm_ui::text::CANCEL`.

`lib.rs` keeps doing `with_assets(...)`, `fonts::init`,
`platform::set_platform_rc`, `platform::path_loss::install` and so on
through `fm_ui::…`. Do not add `pub use fm_ui::*` shims in the app: imports
name fm-ui directly, so ownership is visible.

### Guards

- `app::dirs`'s source guard (`no_direct_system_dirs`, in
  `crates/filemanager/src/app/dirs.rs`) scans `CARGO_MANIFEST_DIR/src`.
  Extend it to scan `CARGO_MANIFEST_DIR/../fm-ui/src` too, so fm-ui cannot
  resolve real folders either.
- **New tools-isolation test** in `crates/filemanager` (for example in
  `src/tools/mod.rs`'s tests): for each tool directory
  `src/tools/<a>/`, no `.rs` file names `tools::<b>` (or `super::super::<b>`)
  for another tool `<b>`. The invariant "tools never import each other" is
  then checked, not just stated.
- **New CI step in the `linux` job**, after the domain-crate GPUI check:
  - `fm-ui` must not depend on `filemanager`, `fm-tarpack`, `fm-schedule`,
    `fm-pipeline` or `fm-dbmanager`;
  - use the same `cargo tree --locked -p fm-ui -i <crate> -e
    normal,build,dev` pattern, with the "did not match any packages"
    control and the `cargo pkgid` existence check.
- **Extend "GPUI test-support must not reach the release graph":**
  - run `cargo tree --locked -p filemanager -e features,normal,build
    --target x86_64-pc-windows-msvc -i fm-ui`;
  - require `fm-ui feature "default"` (positive control) and no
    `test-support`;
  - the negative control runs the same with `--features shoot` and must see
    `test-support`.

### Docs

`CLAUDE.md` Layout:
- add the `crates/fm-ui/` block (what each module is);
- remove the moved entries from the app's block;
- the Status line is unchanged;
- add `fm-ui` to the scoped-cargo note if one lists packages.

Commands:
- `cargo run -p fm-ui --example dialog_check`, if listed.

Also:
- `docs/gpui-dialogs-check.md` (the example's package and paths);
- `docs/manual/screenshots/README.md`, if it names a moved path;
- `docs/gpui-test-ledger.md`: add **one** line under its header saying that
  `theme::`, `widgets::`, `platform::`, `jobs::` and `probe` tests live in
  `crates/fm-ui` since this milestone. Do not rewrite rows.

### Rules

- `git mv` for every moved file.
- No behaviour change: no API redesign, no renames beyond the module paths
  above.
- fmt and clippy pedantic with `-D warnings`.
- Tests stay in temp dirs.
- The domain crates gain no dependency.
- The release exe never contains `test-support`.
- `CLAUDE.md` must describe the tree after the change.

## Files

- **Create:** `crates/fm-ui/Cargo.toml`, `crates/fm-ui/src/lib.rs`
  (module list and a crate doc saying what belongs here and that it depends
  on no tool), `crates/fm-ui/src/text.rs`.
- **Move:** the table above.
- **Edit:**
  - `crates/filemanager/Cargo.toml`, `src/lib.rs`, `src/app/mod.rs`,
    `src/app/text.rs`, `src/app/dirs.rs` (guard scope), `src/app/shell.rs`,
    and every app file whose imports change, including the views and
    scenarios. Import lines only in the ui-implementer's files
    (`app/view/`, `tools/*/view/`, `shoot/scenarios/`): no other edit
    there.
  - `.github/workflows/ci.yml`: the two checks above.
  - `Cargo.lock`; `CLAUDE.md`; `docs/gpui-dialogs-check.md`;
    `docs/gpui-test-ledger.md` (the one header line).
- **Do not touch:** the domain crates; `docs/plans/**`; `DESIGN.md`,
  `PRODUCT.md`; the harness's structure (L3); the `shoot` feature's name
  (L3).

## Acceptance criteria

- `crates/fm-ui` exists with the modules above. `crates/filemanager/src/`
  no longer has `theme/`, `widgets/`, `platform/`, `jobs.rs`, `fonts.rs`,
  `assets.rs`, `app/probe.rs` or `app/path.rs`, and `crates/filemanager/assets/`
  holds only `icon.ico`.
- `git log --follow` works on moved files; the moved files' diffs are
  limited to import paths, `cfg` feature names and doc-comment paths.
- `grep -rn "crate::\(theme\|widgets\|platform\|jobs\|fonts\|assets\)\|app::probe\|app::path" crates/filemanager/src`
  is empty.
- `cargo tree -p fm-ui -i <crate>` matches nothing for `filemanager`,
  `fm-tarpack`, `fm-schedule`, `fm-pipeline`, `fm-dbmanager`. The domain
  crates' GPUI check still passes.
- The release-graph check passes with its positive and negative controls,
  for both `gpui-pre` and `fm-ui`.
- **Probe across crates is proven on Linux:**
  - the app's view tests that resolve tags (`fm_ui::probe::bounds` /
    `a11y_label`) pass;
  - the probe tests in fm-ui pass;
  - temporarily removing `features = ["test-support"]` from the app's
    `fm-ui` dev-dependency makes them fail to compile or fail. Show this in
    the PR, then restore it.
- The tools-isolation test exists and passes. Show it failing in the PR (a
  temporary `use crate::tools::tarpack;` in a pipeline file), then remove
  the import.
- `no_direct_system_dirs` scans fm-ui's sources too.
- Every Linux CI step passes locally (output in the PR).

## Tests proving completion

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo clippy -p filemanager --features shoot --all-targets --locked -- -D warnings
cargo test -p filemanager --features shoot --locked
cargo test -p fm-ui --locked
```

Plus the CI cargo-tree steps (old and new), run by hand.

**Only Windows can confirm** (list in the PR; owed until Windows CI is
back):
- MSVC clippy of `crates/fm-ui/src/platform/win_*.rs`;
- `path_loss`'s `gpui_message_texts_are_pinned` (it uses
  `CARGO_MANIFEST_DIR` + `ancestors().nth(2)`; fm-ui is at the same depth,
  still the workspace root);
- the release build and dumpbin, `--self-check`;
- the harness's scenarios rendering (tags must resolve in a real window);
- `cargo run -p fm-ui --example dialog_check`.

## Merging

Windows CI is down (a GitHub Actions outage). The human decided on
2026-12-02 that this milestone merges on **the Linux checks above plus
review**, without waiting for Windows.
- Do not hold the PR for Windows.
- Do not try to run the Windows job some other way.
- List in the PR every item under "Only Windows can confirm"; they are
  checked when Actions returns.

## Out of scope

- Moving the harness or renaming `shoot` (L3).
- Splitting fm-ui further; moving `dev_mode`, `drop`, `guard`, `dirs`,
  `shell`.
- Any visual or behaviour change.
- Rewriting invariants and roles (the docs milestone after L3).

## Risks

- **A `cfg(test)` item used across the edge.** It silently becomes absent
  in the app's tests. The compiler reports it as missing; convert it, do
  not duplicate it.
- **Thread-local state in fm-ui** (probe, platform globals) is per crate
  instance. There is exactly one fm-ui in the graph; do not add a second
  path to it.
- **Merging without Windows CI** (decided): `win_dialog.rs` and
  `win_shell.rs` move. Nothing on Linux compiles them, so keep their diffs
  to import paths only, which review can verify by eye.
