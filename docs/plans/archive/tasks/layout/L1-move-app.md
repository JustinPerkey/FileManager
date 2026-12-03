# L1 — Move the app to `crates/filemanager`; drop `apps/`

Status: done (archived). Previous status: approved (2026-12-02, human)
Project: layout   Depends on: none

## Goal

`git mv apps/filemanager crates/filemanager` with no behaviour change, so
every Rust package lives under `crates/` (or `devtools/`), and `apps/` no
longer exists.

## Context

- **The target layout** (later milestones finish it):
  - `crates/filemanager`: package and binary `filemanager`, lib `fm_app`,
    the app;
  - `crates/fm-ui`: shared UI (theme, widgets, platform, jobs, probe), split
    out next;
  - `crates/fm-shoot`: the screenshot harness, split out after that;
  - the domain crates `fm-core`, `fm-tarpack`, `fm-schedule`, `fm-pipeline`
    and `fm-dbmanager`, unchanged.

  This milestone is only the move.
- **Paths that need no edit.** `apps/filemanager` and `crates/filemanager`
  sit at the same depth, so all of these resolve unchanged:
  - `include_str!("../../../../../examples/…")` in
    `tools/{dbmanager,tarpack}/{fixtures,tests}.rs`;
  - `concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/manual/user-manual.md")`
    and `CARGO_MANIFEST_DIR/../../docs/manual/images` in `src/shoot/tests.rs`;
  - `../../DESIGN.md` in `src/theme/tests.rs`;
  - `ancestors().nth(2)` (the workspace root) in
    `src/platform/path_loss.rs`'s Windows-only test;
  - `include_bytes!("../assets/icons/…")` in `src/assets.rs`;
  - `assets/icon.ico` in `build.rs`.

  Verify each with a grep (`include_str!|include_bytes!|CARGO_MANIFEST_DIR`)
  rather than trusting this list.
- **`Cargo.toml` (root).**
  - `members = ["crates/*", "devtools/*", "apps/filemanager"]` becomes
    `["crates/*", "devtools/*"]`; `crates/*` now covers the app.
  - The comment on `image` names "feature `shoot` of filemanager"; it stays
    true for now.
- **`crates/filemanager/Cargo.toml`.** The path dependencies
  `../../crates/fm-*` still resolve, but shorten them to `../fm-*`.
- **`.cargo/config.toml`.** It holds only the workspace-wide
  `[target.x86_64-pc-windows-msvc]` static-CRT rustflags and names no path.
  No change; confirm.
- **`.github/workflows/ci.yml`.** Its steps use package names (`-p
  filemanager`) and `target\…` paths, which do not change. Check for any
  `apps/` occurrence (none is expected).
- **`devtools/task-plan-guard`.**
  - `src/lib.rs` has the hint "Scope it to a source directory (crates/,
    apps/, ...)". Make it "(crates/, devtools/, ...)".
  - `tests/cases.rs` (~line 58) pins that text; update it to match.
  - The guard's path rules concern `docs/plans/` only and do not change.
- **Docs that name `apps/filemanager`:**
  - `CLAUDE.md` (Layout: the app's block and its prose; Status);
  - `README.md` if it names it;
  - `docs/gpui-dialogs-check.md`;
  - `docs/manual/screenshots/README.md`;
  - any other `docs/*.md`.

  Find them with
  `grep -rn "apps/" --include=*.md --include=*.toml --include=*.yml --include=*.rs --include=*.json . | grep -v -e "^./target" -e "^./docs/plans/"`.
  Rust doc comments that name `apps/filemanager` are updated too.
- **Rules.**
  - No behaviour change.
  - `git mv`, so history follows.
  - fmt and clippy pedantic with `-D warnings`.
  - Tests touch only temp dirs.
  - `Cargo.lock` must not change beyond what cargo rewrites itself; path
    packages carry no source, so expect no diff.
  - `CLAUDE.md` must describe the tree after the change.

## Files

Move: `apps/filemanager/` → `crates/filemanager/` (everything: `Cargo.toml`,
`build.rs`, `assets/`, `examples/`, `src/`). Remove the empty `apps/`.

Edit: root `Cargo.toml`, `crates/filemanager/Cargo.toml` (path deps),
`devtools/task-plan-guard/src/lib.rs` and `tests/cases.rs` (the hint text),
`CLAUDE.md` (Layout and Status: every `apps/filemanager` → `crates/filemanager`;
the app's block moves under `crates/`), `docs/gpui-dialogs-check.md`,
`docs/manual/screenshots/README.md`, other docs the grep finds, doc comments
the grep finds.

Do not touch: `docs/plans/**`, `docs/gpui-test-ledger.md` (its rows cite
module paths, which do not change), `DESIGN.md`/`PRODUCT.md` unless they name
`apps/filemanager` (report it instead; they are the ui-designer's), any
module structure, features, or CI logic.

## Acceptance criteria

- `apps/` does not exist; `crates/filemanager/` holds the app;
  `git log --follow crates/filemanager/src/lib.rs` shows the old history.
- The grep above returns no `apps/` outside `docs/plans/`, `target/`, and
  lines that describe history in the past tense (list them in the PR).
- `cargo metadata --no-deps` lists package `filemanager` at
  `crates/filemanager/Cargo.toml`, with lib `fm_app`, bins `filemanager` and
  `filemanager-shoot`.
- Every Linux CI step passes locally. That is the `linux` job of
  `.github/workflows/ci.yml` run by hand, including the cargo-tree checks.
  Output in the PR.
- `git diff --stat` shows only renames (100% similarity for every moved
  file except the manifests) and the listed edits.

## Tests proving completion

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo clippy -p filemanager --features shoot --all-targets --locked -- -D warnings
cargo test -p filemanager --features shoot --locked
cargo test -p task-plan-guard --locked
```

Plus the CI cargo-tree steps, run by hand.

**Only Windows can confirm** (say so in the PR; owed until Windows CI is
back):
- the release build and dumpbin;
- the icon embedding (`build.rs`);
- `--self-check`;
- the harness run;
- `path_loss`'s `gpui_message_texts_are_pinned`.

Nothing in them changed except their directory.

## Merging

Windows CI is down (a GitHub Actions outage). The human decided on
2026-12-02 that this milestone merges on **the Linux checks above plus
review**, without waiting for Windows.
- Do not hold the PR for Windows.
- Do not try to run the Windows job some other way.
- List in the PR every item under "Only Windows can confirm"; they are
  checked when Actions returns.

## Out of scope

- Splitting fm-ui (L2) or fm-shoot (L3); renaming features; changing CI's
  commands.
- Rewriting `CLAUDE.md`'s invariants, roles or "Adding a tool" (later, in
  the docs milestone).

## Risks

- Contributors and agents with branches on `apps/filemanager`: no
  implementer run may be in flight during this milestone.
- A cached `target/` keyed on old paths: harmless; cargo rebuilds.
