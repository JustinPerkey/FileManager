# M3 — `doc-check gpui-messages` replaces fm-ui's registry-reading test

Status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)")
Project: crate-local-files   Depends on: M2 (landed: `devtools/doc-check`)

## Goal

The check that GPUI still logs the two dropped-name messages the path-loss
logger matches moves from a Windows-only `fm-ui` test that reads the cargo
registry to a `doc-check gpui-messages` CI check; no test reads outside the
repository.

## Context

`crates/fm-ui/src/platform/path_loss.rs` matches two GPUI log records to tell
the user about dropped names GPUI skips:

```rust
pub const PATH_LOSS_MESSAGE: &str = "dragged file name is not UTF-16";
pub const UNREADABLE_NAME_MESSAGE: &str = "unable to read file name of dragged file";
```

Its `#[cfg(windows)] #[test] fn gpui_message_texts_are_pinned` (in the
`tests` module at the bottom) runs `env!("CARGO") metadata --format-version 1
--locked` at the workspace root, finds the `manifest_path` containing
`gpui-pre-windows`, reads every `*.rs` directly in that package's `src/`, and
asserts both `log::error!("<PATH_LOSS_MESSAGE>` and
`log::error!("<UNREADABLE_NAME_MESSAGE>` occur (the level is part of what the
logger matches), failing with "GPUI changed how it reports undeliverable
dropped names; update path_loss.rs before upgrading". Meaning: *the pinned
GPUI's Windows backend still reports a skipped dropped name with exactly
these texts, at error level.* GPUI crates are pinned exactly in the root
`Cargo.toml` (`gpui-pre =0.3.16`); the check matters at each upgrade.

The test reads outside the repository (the registry) and runs cargo from a
test. The rule this project establishes: no test does either.

### Decided

- **Delete** `gpui_message_texts_are_pinned` from `path_loss.rs`. The two
  constants stay there, the single source.
- **Add the check `gpui-messages` to `devtools/doc-check`** (created by M2:
  `devtools/doc-check/src/lib.rs` and modules, command
  `doc-check [--root <dir>] [<check>…]`, `ok <name>` / `FAIL <name>: <reason>`
  lines, exit 1 on failure, no `<check>` = all checks; it already depends on
  `fm-ui` with default features). The new check:
  1. runs cargo — the `CARGO` environment variable if set (cargo sets it for
     `cargo run`), else `cargo` — with `metadata --format-version 1 --locked`
     in `--root`; a non-zero exit is a `FAIL` with cargo's stderr;
  2. parses the JSON (add `serde_json = "1"` to `doc-check`, as
     `devtools/task-plan-guard` does) and takes `packages[]` with
     `name == "gpui-pre-windows"`; none, or more than one, is a `FAIL`;
  3. reads every `*.rs` under the directory of its `manifest_path`'s `src/`
     (recursively: a superset of today's top level only, so a GPUI refactor
     into submodules does not cause a false failure);
  4. requires each of `fm_ui::platform::path_loss::{PATH_LOSS_MESSAGE,
     UNREADABLE_NAME_MESSAGE}` to occur as `log::error!("<message>`; each
     missing one is a reason naming it, plus the hint "GPUI changed how it
     reports undeliverable dropped names; update
     crates/fm-ui/src/platform/path_loss.rs".
  Split it so the pure parts are unit-tested: e.g. `find_package_manifest(json,
  name) -> Result<PathBuf, String>` and `missing_messages(sources: &str,
  messages: &[&str]) -> Vec<String>`; the I/O wrapper is thin.
- **Runs on Linux.** `gpui-pre-windows` is a Windows-target dependency; `cargo
  fetch --locked` without `--target` downloads every platform's packages, so
  its source is in the registry on the `linux` runner. The CI step from M2
  becomes:

  ```yaml
      # Doc and pin drift checks: programs, not crate tests (tests read only their own crate).
      - name: Docs and pins agree with the code (doc-check)
        run: |
          cargo fetch --locked
          cargo run --locked -p doc-check
  ```

- **The upgrade note.** `path_loss.rs`'s module doc (lines 6-7: "The
  `gpui_message_texts_are_pinned` test (Windows) fails if GPUI changes the
  text.") becomes "The `doc-check gpui-messages` CI step (`devtools/doc-check`)
  fails if GPUI changes the text; run it after a GPUI upgrade." In CLAUDE.md's
  Invariants, the sentence "GPUI crates and gpui-component are pinned exactly;
  … an upgrade is its own reviewed change." gains "and passes `doc-check
  gpui-messages`, which holds `fm_ui::platform::path_loss`'s messages to the
  pinned GPUI's source".

### Ownership

`crates/fm-ui/src/platform/` and `devtools/**` are the backend implementer's.

## Files

- Edit: `crates/fm-ui/src/platform/path_loss.rs` (delete the test; module
  doc), `devtools/doc-check/` (new check, its tests, `Cargo.toml`),
  `Cargo.lock` (no new package: `serde_json` is already locked),
  `.github/workflows/ci.yml` (the step above), `CLAUDE.md` (the `doc-check`
  layout entry lists `gpui-messages`; the `path_loss.rs` line may add "its
  messages held to GPUI by doc-check"; the Invariant sentence above).
- Do not touch: the constants' values, `Coalescer`, the logger, anything in
  `crates/filemanager` (it uses `path_loss::{Signal, Coalescer, install}`
  unchanged).

## Acceptance criteria

- `grep -rn 'Command::new\|env!("CARGO")\|gpui_message_texts_are_pinned'
  crates/fm-ui/src` prints nothing.
- `cargo fetch --locked && cargo run -p doc-check -- gpui-messages` from the
  repository root on Linux prints `ok gpui-messages`, exit 0 (output in the
  handback). `cargo run -p doc-check` prints three `ok` lines.
- Negative proof by unit test, not by editing the registry: sources lacking
  one message yield exactly one reason naming it; a message logged at
  `log::warn!` does not count.
- `cargo fmt --all --check`; both clippy runs with `-D warnings`;
  `cargo test --workspace` green. `windows-test` has one test fewer and no
  other change.

## Tests proving completion

In `doc-check`, inline data and temp dirs only (none runs cargo):

- `finds_gpui_pre_windows_manifest` (a small inline metadata JSON with two
  packages); `missing_package_fails`; `duplicate_package_fails`.
- `both_messages_present_passes`; `one_message_missing_names_it`;
  `warn_level_does_not_count`.
- `sources_are_read_recursively` (temp dir with `src/a.rs` and
  `src/sub/b.rs`).

```sh
cargo test -p doc-check
cargo fetch --locked && cargo run -p doc-check
cargo test --workspace
```

## Out of scope

- The manual checks in `crates/fm-shoot` and CLAUDE.md's unit-test
  Invariant (a later task).
- Upgrading GPUI.

## Risks

- `cargo metadata` needs the network if the registry is cold; on CI
  `cargo fetch --locked` precedes it. Locally, a developer offline with a cold
  cache gets a `FAIL gpui-messages` with cargo's error, not a false pass.
- The check now runs on Linux instead of Windows: same source (the registry
  copy of `gpui-pre-windows` is platform-independent text).
