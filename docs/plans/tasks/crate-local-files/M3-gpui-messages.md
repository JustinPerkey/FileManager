# M3 — `doc-check gpui-messages` replaces fm-ui's registry-reading test; M2's review follow-ups

Status: done in 82b4bec (with the M2 review follow-ups; plan change c2cc5b0) on branch `ccr-f99191ad-1vrucz`, reviewed with no blocking findings; not yet merged to main. Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)")
Project: crate-local-files   Depends on: M2 (landed: `devtools/doc-check`)

## Goal

The check that GPUI still logs the two dropped-name messages the path-loss
logger matches moves from a Windows-only `fm-ui` test that reads the cargo
registry to a `doc-check gpui-messages` CI check; no test reads outside the
repository. The same run fixes what the review of M2 (commit 4899c6c) found
in `doc-check`: a CI step that rebuilds the GPUI stack, a missing test,
CRLF input to `extract_raw_string`, and a panic in `run_check`.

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
  its source is in the registry on the `linux` runner.
- **The CI step: build `doc-check` in the tests' feature resolution.** Today
  (`.github/workflows/ci.yml`, `linux` job, step "Docs agree with the code
  (doc-check)", right after the nextest run and the data-folder guard) it is
  `cargo run --locked -p doc-check`. That is slow: `cargo nextest run
  --workspace` resolves features for the whole workspace with dev-dependencies
  on, so through `fm-shoot` it builds `gpui-pre` and `fm-ui` with
  `test-support`; `cargo run -p doc-check` resolves for `doc-check` alone,
  without `test-support`, and recompiles `gpui-pre`, `gpui-component` and
  `fm-ui` with that other feature set (minutes per run, and a second copy in
  the rust cache). Replace the step with:

  ```yaml
      # Doc and pin drift checks: programs, not crate tests (tests read only their own crate).
      # Built with the workspace's test-time feature resolution (--workspace --tests),
      # so after the nextest run only doc-check itself compiles. Its build thus has
      # fm-ui's and GPUI's test-support on; harmless: doc-check is never released.
      - name: Docs and pins agree with the code (doc-check)
        run: |
          cargo fetch --locked
          cargo build --workspace --tests --bin doc-check --locked
          target/debug/doc-check
  ```

  Why this is sound: `--workspace` selects the same packages as the test run
  and `--tests` turns on dev-dependencies, so the feature resolution, and hence
  every dependency's fingerprint, is the test run's; the test targets are
  already fresh, and `--bin doc-check` adds the one plain binary. The
  `test-support` features in that build are acceptable: `doc-check` is never
  released (the release build is `cargo build --release -p filemanager`,
  whose graph CI checks separately) and it only reads `pub const`s. Run as a
  plain binary, `CARGO` is not set, so the `gpui-messages` check falls back to
  `cargo` on `PATH`, which the runner has. **Verify it on Linux**: after
  `cargo nextest run --workspace --locked` (or `cargo test --workspace
  --no-run --locked`), `cargo build --workspace --tests --bin doc-check
  --locked -v 2>&1 | grep Compiling` lists only `doc-check` (when
  `doc-check`'s sources changed) or nothing. If it lists anything else, use
  `cargo build --workspace --all-targets --locked` instead and say so in the
  handback, with the same proof.
  Keep `doc-check`'s own `Cargo.toml` dependency on `fm-ui` at default
  features; update its comment to: "Default features only. CI builds it in
  the workspace's test build, where fm-ui has test-support; doc-check is never
  released." Keep `cargo run -p doc-check` in CLAUDE.md's Commands for local
  use (it is correct, only slower), and add a note there: "CI builds it with
  `cargo build --workspace --tests --bin doc-check` to reuse the test build".
- **M2's review follow-ups in `devtools/doc-check`** (as committed in 4899c6c):
  1. `src/dbmanager_config.rs` tests `missing_file_is_a_failure_naming_it`
     only with no files at all, which fails on `test_data.rs` first. Add
     `missing_doc_is_a_failure_naming_it`: a temp root with a valid
     `crates/fm-dbmanager/src/test_data.rs` and no
     `docs/dbmanager-config.md`; the single reason contains
     `docs/dbmanager-config.md`.
  2. `extract_raw_string` (public) computes line offsets as `l.len() + 1`
     over `str::lines()`, so `\r\n` input drifts by one byte per line.
     Normalise inside the function: replace `\r\n` with `\n` in `source`
     first and work on that (the trailing `.replace("\r\n", "\n")` on the
     result then goes). Add `crlf_source_is_extracted`: the CRLF form of the
     test's `DATA_TEXT` gives the same content as the LF form.
  3. `run_check` panics on a name outside `CHECKS` (documented under
     `# Panics`). Its `match` gains the `gpui-messages` arm in this task;
     make the fallback arm return `vec![format!("unknown check {other}")]`
     and drop the `# Panics` section. Add `run_check_unknown_name_is_a_reason`.
     `run`'s usage handling (exit 2 on an unknown name) is unchanged.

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
  `devtools/doc-check/src/{lib.rs,dbmanager_config.rs}` (the follow-ups),
  `.github/workflows/ci.yml` (the step above), `CLAUDE.md` (the `doc-check`
  layout entry lists `gpui-messages`; the `ci.yml` description may say
  "doc-check (built with the test features)"; the Commands note above; the
  `path_loss.rs` line may add "its messages held to GPUI by doc-check"; the
  Invariant sentence above).
- Do not touch: the constants' values, `Coalescer`, the logger, anything in
  `crates/filemanager` (it uses `path_loss::{Signal, Coalescer, install}`
  unchanged).

## Acceptance criteria

- `grep -rn 'Command::new\|env!("CARGO")\|gpui_message_texts_are_pinned'
  crates/fm-ui/src` prints nothing.
- `cargo fetch --locked && cargo run -p doc-check -- gpui-messages` from the
  repository root on Linux prints `ok gpui-messages`, exit 0 (output in the
  handback). `cargo run -p doc-check` prints three `ok` lines.
- The CI step is the one above, and the `-v` proof (only `doc-check`, or
  nothing, compiles after the test build) is in the handback.
- `extract_raw_string` gives the same result for LF and CRLF input;
  `run_check` has no panic path; `grep -n 'panic!' devtools/doc-check/src`
  shows none outside tests.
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
- Follow-ups: `missing_doc_is_a_failure_naming_it`,
  `crlf_source_is_extracted`, `run_check_unknown_name_is_a_reason`.

```sh
cargo test -p doc-check
cargo fetch --locked && cargo run -p doc-check
cargo test --workspace
cargo test --workspace --no-run --locked && cargo build --workspace --tests --bin doc-check --locked -v 2>&1 | grep Compiling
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
- The cheap CI build depends on `--workspace --tests` resolving features
  exactly as nextest's build does; that is why the `-v` proof is required. A
  later change that gives nextest different flags (a `--features`, a
  `--exclude`) must change this step the same way.
