# L0 — Lint the Windows-only code from Linux

Status: done (archived): **dropped** 2026-12-02 by the planner, after the human decided that L1–L3 merge without Windows CI (layout Q3). Not run. Previous status: awaiting approval
Project: layout   Depends on: none

## Goal

Make the Linux CI job (and a local command) run clippy for a Windows target,
so `#[cfg(windows)]` code is compiled and linted without a Windows runner;
or prove it cannot work and report why.

## Context

- **Why now.** Windows CI (the `windows` job of
  `.github/workflows/ci.yml`) is down because of a GitHub Actions outage.
  Until it is back, merges happen with only the `linux` job. Linux never
  compiles `#[cfg(windows)]` code:
  - `apps/filemanager/src/platform/win_dialog.rs` and `win_shell.rs`, the
    only `unsafe` in the app;
  - parts of `platform/path_loss.rs`;
  - the icon embedding in `apps/filemanager/build.rs`.

  The next milestones move these files into new crates. A broken import
  there would merge unnoticed.
- **What was tried (planner, 2026-12-02).** Rust target
  `x86_64-pc-windows-gnu` installed, no mingw, ran
  `cargo check --locked --keep-going -p filemanager --target x86_64-pc-windows-gnu`.
  It failed only in build scripts:
  - `gpui-pre`'s needs `x86_64-w64-mingw32-windres` (`embed-resource`);
  - `zstd-sys`, `liblzma-sys` and `libsqlite3-sys` need the mingw C
    compiler.

  In a debug build `gpui-pre-windows`'s build script compiles no shaders.
  So with the mingw-w64 toolchain (Ubuntu: `gcc-mingw-w64-x86-64` and
  `binutils-mingw-w64-x86-64`) clippy should get through. Clippy does not
  link, so no Windows import libraries are needed beyond what mingw ships.
- **GNU is not MSVC.** Code under `cfg(target_env = "msvc")` is not seen,
  and the static-CRT rustflags in `.cargo/config.toml` apply to
  `x86_64-pc-windows-msvc` only. This lint is a net for `cfg(windows)`
  code, not a replacement for the Windows job. Nothing is linked or run.
- The app today: package `filemanager` in `apps/filemanager`, lib
  `fm_app`. The harness is feature `shoot` with binary `filemanager-shoot`.
  The workspace clippy run excludes it, and CI lints it separately with
  `cargo clippy -p filemanager --features shoot --all-targets`.

## Files

Edit: `.github/workflows/ci.yml` (one new step, or two, in the `linux`
job); `CLAUDE.md` (Commands: the local command and its prerequisites; the
CI entry in Layout).

Do not touch: Rust sources, `Cargo.toml`/`Cargo.lock`, `.cargo/config.toml`,
the `windows` job, anything under `docs/plans/`.

## What to do

1. Locally, on Linux:
   1. Install the mingw-w64 toolchain and the target
      (`rustup target add x86_64-pc-windows-gnu`).
   2. Run
      `cargo clippy --workspace --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings`,
      then
      `cargo clippy -p filemanager --features shoot --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings`.
   3. Use a separate `--target-dir` if you like (for example
      `target/windows-gnu`).
2. If both pass, add them to the `linux` job after the existing clippy
   steps:
   - an apt install of the mingw-w64 packages;
   - the `rustup target add` (or the toolchain action's `targets:` input);
   - the two commands.
3. If they fail only on real findings in `#[cfg(windows)]` code, stop and
   report each finding. Do not fix them here: they are a separate reviewed
   change, which the planner schedules before L1.
4. If they cannot be made to run (toolchain, build scripts, a crate that
   refuses the GNU target), do not add the step. Report the exact error and
   what you tried, and change nothing else. The planner then records
   "infeasible" and L1 proceeds without it.
5. Prove the step lints Windows-only code (negative control, not
   committed):
   - add a deliberate unused variable inside a `#[cfg(windows)]` function
     in `platform/win_shell.rs`;
   - confirm the GNU clippy run fails on it while the plain Linux run
     passes;
   - revert it.

   Paste both outputs into the PR.

## Acceptance criteria

- Either:
  - the `linux` job runs clippy for `x86_64-pc-windows-gnu` over the
    workspace and over `-p filemanager --features shoot`, `--locked`,
    `-D warnings`, and it passes on the current tree;
  - **or** the PR reports, with the error output, why it cannot, and no CI
    change is made.
- The negative control above is shown in the PR.
- `CLAUDE.md`'s Commands list the local command and its prerequisites, and
  state that it does not replace the Windows job (MSVC target, linking,
  dumpbin, self-check, screenshots).
- No other CI step changes.

## Tests proving completion

- The two GNU clippy commands above, and the unchanged
  `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`
  and `cargo test --workspace --locked` on Linux.

## Out of scope

- Fixing Windows-only findings (report them).
- Building, linking or running for Windows; the MSVC target.
- Moving any file (L1–L3).

## Risks

- Build time: the GNU check compiles the GPUI stack a second time. Give it
  its own `rust-cache` key or target dir if the cache thrashes.
- A crate whose `build.rs` behaves differently under GNU (for example
  `winresource` in the app's `build.rs` is `cfg(windows)` on the *host*,
  so on Linux it does not run). Say in the PR what the lint does not cover.
