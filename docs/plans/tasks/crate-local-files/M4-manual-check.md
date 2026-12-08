# M4 — `filemanager-shoot --check-manual`, the new invariant and the final sweep

Status: done in 7262207 on branch `ccr-f99191ad-1vrucz`, reviewed with no blocking findings; not yet merged to main. Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)")
Project: crate-local-files   Depends on: M1, M2, M3 (landed)

## Goal

The manual's image checks leave `fm-shoot`'s tests and become
`filemanager-shoot --check-manual <manual-dir>`, run by CI; CLAUDE.md states
the rule this project established; a final sweep proves no crate embeds or
tests a file outside its own directory except the two named source scans.

## Context

### What exists after M1–M3

- `crates/fm-dbmanager/assets/starter.toml` and
  `crates/fm-tarpack/assets/example.toml` are embedded from inside their
  crates; `examples/` holds only `examples/dbmanager/schema.sql` and
  `example.toml` (documentation, read by no code).
- `devtools/doc-check` (package and binary `doc-check`) runs the checks
  `dbmanager-config`, `design` and `gpui-messages`; the `linux` CI job runs it
  in the step "Docs and pins agree with the code (doc-check)" (`cargo fetch
  --locked` then `cargo run --locked -p doc-check`).

### The tests that move

`crates/fm-shoot/src/tests.rs` (lines ~421-470 at planning time):

- `const MANUAL: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"),
  "/../../docs/manual/user-manual.md"));`
- `fn manual_images() -> BTreeSet<String>`: every stem `s` such that the
  manual contains `images/<s>.png`, where `s` is the run of ASCII
  alphanumerics, `-` and `_` right after `images/`.
- `every_manual_image_has_a_scenario`: the set is non-empty ("the manual
  references no images"), and every stem is the `name` of a scenario in
  `fm_shoot::scenarios()` ("manual images without a scenario: [...]").
- `no_orphan_manual_images`: every `*.png` in `docs/manual/images/` (by file
  stem) is in the set ("images the manual does not use: [...]").

Meaning to keep, unchanged: *the manual references at least one image; every
referenced image has a scenario that makes it; and no committed image is
unreferenced.*

### Decided

- **Home: the harness binary.** Nothing may depend on `fm-shoot`, and the
  scenario list is `fm_shoot::scenarios()`, so the harness checks itself, as it
  already hosts `--compare`. Add `--check-manual <manual-dir>` to
  `filemanager-shoot`:
  - `crates/fm-shoot/src/cli.rs`: `Args` gains `pub check_manual:
    Option<PathBuf>`; `parse` accepts `--check-manual <dir>` ("--check-manual
    needs a value" when missing) and, like `--compare`, does not require
    `--out` when it is given.
  - New `crates/fm-shoot/src/manual.rs` (`pub mod manual;` in `src/lib.rs`):
    `pub fn referenced_images(manual: &str) -> BTreeSet<String>` (the parser
    above, moved verbatim), `pub fn problems(manual: &str, pngs:
    &BTreeSet<String>, scenarios: &[&str]) -> Vec<String>` (the three
    failures above, same wording), and `pub fn check_dir(dir: &Path,
    scenarios: &[&str]) -> Result<Vec<String>, String>`, which reads
    `<dir>/user-manual.md` and the `*.png` stems of `<dir>/images/` (an
    unreadable file or folder is the `Err`, naming the path; a non-UTF-8 stem
    is reported with `to_string_lossy` as an image the manual does not use).
  - `crates/fm-shoot/src/main.rs`: when `check_manual` is set, call
    `check_dir` with the scenario names; print `ok manual: <n> images` or one
    `FAIL manual: <problem>` line per problem; exit 1 on any problem or error,
    0 otherwise. Add the form to `USAGE` and to the file's top doc comment:
    `filemanager-shoot --check-manual <manual-dir>` (needs no window; runs on
    Linux).
- **Delete** `MANUAL`, `manual_images`, `every_manual_image_has_a_scenario`
  and `no_orphan_manual_images` from `crates/fm-shoot/src/tests.rs`.
- **CI**, `linux` job, right after the doc-check step:

  ```yaml
      - name: Every manual image has a scenario, and none is unused
        run: cargo run --locked -p fm-shoot --bin filemanager-shoot -- --check-manual docs/manual
  ```

- **`docs/manual/screenshots/README.md`**: a bullet after the `--compare` one:
  "`filemanager-shoot --check-manual docs/manual` checks that every image the
  manual references has a scenario and that no PNG in `images/` is unused. It
  needs no window, and CI's `linux` job runs it."
- **CLAUDE.md**:
  - Invariants: replace the bullet "Unit tests are self-contained: … Checks
    that exist to compare the source tree or the docs with the code are the
    exception." with:

    > - Unit tests are self-contained: their data is written inline in the test
    >   code (or a `#[cfg(test)]` data module), never read from a checked-in
    >   fixture, example or vector file. A crate embeds (`include_str!`,
    >   `include_bytes!`) and its tests read only files inside its own
    >   directory; no test reads a doc, the cargo registry, or another crate's
    >   files. The one exception is the source-scan tests that read sibling
    >   crates' `src/` (`crates/filemanager/src/app/dirs.rs`,
    >   `crates/filemanager/tests/key_labels.rs`). Checks that compare the docs
    >   or a dependency's source with the code are CI programs, not tests:
    >   `doc-check` (`devtools/doc-check`) and `filemanager-shoot
    >   --check-manual docs/manual`.
  - Layout: `src/cli.rs, compare.rs` line gains `--check-manual`; a line for
    `src/manual.rs` ("the manual's image check behind --check-manual"); the
    `ci.yml` description of the `linux` job lists the manual check after
    doc-check.
  - Commands: `cargo run -p fm-shoot --bin filemanager-shoot -- --check-manual docs/manual   # the manual's images against the scenarios (any OS)`.

### Ownership

`crates/fm-shoot` except `src/scenarios/`, `.github/`, the docs except
`DESIGN.md`/`PRODUCT.md`, and `CLAUDE.md` are the backend implementer's. Do
not touch `crates/fm-shoot/src/scenarios/`.

## Files

- Create: `crates/fm-shoot/src/manual.rs`.
- Edit: `crates/fm-shoot/src/{lib.rs,cli.rs,main.rs,tests.rs}`,
  `.github/workflows/ci.yml`, `docs/manual/screenshots/README.md`,
  `CLAUDE.md`.
- Do not touch: `docs/manual/user-manual.md`, `docs/manual/images/`, the
  scenarios, `crates/filemanager/src/app/dirs.rs` and
  `crates/filemanager/tests/key_labels.rs` (the approved exception).

## Acceptance criteria

- `cargo run -p fm-shoot --bin filemanager-shoot -- --check-manual docs/manual`
  on Linux prints `ok manual: <n> images`, exit 0 (output in the handback).
- In a temp copy (never the checkout): an extra unreferenced PNG →
  `FAIL manual: images the manual does not use: [...]`, exit 1; a reference
  to `images/no-such-scenario.png` → `FAIL manual: manual images without a
  scenario: [...]`. Output in the handback.
- **Final sweep** (output in the handback); the other greps print nothing beyond the hits allowed below:
  - `grep -rnE 'include_(str|bytes)!' crates devtools`: for every hit whose
    path contains `..`, resolve it against the file's directory and confirm it
    stays inside the crate (list each resolution in the handback; e.g.
    `crates/fm-dbmanager/src/tool/core.rs` + `../../assets/starter.toml` =
    `crates/fm-dbmanager/assets/starter.toml`)
  - `grep -rnE 'CARGO_MANIFEST_DIR.*\.\./|join\("\.\./' crates devtools | grep -v 'crates/filemanager/src/app/dirs.rs\|crates/filemanager/tests/key_labels.rs'`
  - `grep -rn 'docs/\|DESIGN.md\|examples/' crates devtools --include=*.rs | grep -E 'include_|read|join|open'`
    (doc comments that merely name a doc are fine; `doc-check`'s and
    `manual.rs`'s non-test code reading the root or manual dir they are given
    is their job; any read in a test is a finding)
  - `grep -rn 'Command::new' crates --include=*.rs` shows no test that runs
    `cargo`.
  Any hit that is not one of the two approved source scans is a finding to fix
  in this task if it belongs to the three groups (embedded files, registry
  reads, doc reads from tests), or to report otherwise.
- `cargo fmt --all --check`; `cargo clippy --workspace --exclude fm-shoot
  --all-targets -- -D warnings`; `cargo clippy -p fm-shoot --all-targets -- -D
  warnings`; `cargo test --workspace` green.

## Tests proving completion

In `crates/fm-shoot/src/tests.rs` (or a `#[cfg(test)]` module of
`manual.rs`), inline text and temp dirs only:

- `referenced_images_finds_stems` (two images, one non-PNG `images/x.svg`
  ignored, one repeated).
- `no_images_is_a_problem`; `image_without_scenario_is_named`;
  `unused_png_is_named`; `consistent_manual_has_no_problems`.
- `check_dir_reads_manual_and_images` (temp dir with `user-manual.md` and
  `images/a.png`, `images/notes.txt` ignored); `check_dir_missing_manual_errs`.
- In the cli tests: `check_manual_needs_no_out`;
  `check_manual_needs_a_value`.

```sh
cargo test -p fm-shoot manual
cargo test -p fm-shoot cli
cargo run -p fm-shoot --bin filemanager-shoot -- --check-manual docs/manual
cargo test --workspace
```

## Out of scope

- Changing the manual, its images or any scenario.
- The two sibling-crate source scans (kept by the user's decision).
- New drift checks.

## Risks

- `cargo run -p fm-shoot` on the Linux runner builds the harness with the
  app's `test-support` feature; the test run already built it, and it is never
  the release graph (`-p filemanager`), so the graph checks are unaffected.
- No live task plan names the two removed tests; if one does when you run
  this task, report it in the handback rather than editing it.
