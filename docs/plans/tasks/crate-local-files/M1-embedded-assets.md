# M1 — Embedded texts move into their crates

Status: done in 8b96b0b on branch `ccr-f99191ad-1vrucz`, reviewed with no blocking findings; not yet merged to main. Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)")
Project: crate-local-files   Depends on: none

## Goal

`fm-dbmanager` and `fm-tarpack` embed only files inside their own crate
directory: the starter config and the example manifest move from `examples/`
into `<crate>/assets/`, and every reference follows.

## Context

The rule this project establishes: a crate embeds (`include_str!`,
`include_bytes!`) only files inside its own directory, and its tests read only
files inside it. Two embeds break it today:

- `crates/fm-dbmanager/src/tool/core.rs:18`:
  `pub(crate) const STARTER_CONFIG: &str = include_str!("../../../../examples/dbmanager/starter.toml");`
  — the commented, inert starter file that developer mode's **Edit config**
  writes when the config file does not exist (`Core::edit_config_target`,
  line ~409). Used by `crate::config::tests::starter_is_inert` (through
  `crate::tool::STARTER_CONFIG`) and `crate::tool::tests` (line ~961).
- `crates/fm-tarpack/src/session/core.rs:24`:
  `const EXAMPLE_MANIFEST: &str = include_str!("../../../../examples/tarpack/example.toml");`
  — what **Create from example…** writes (`Core::create_from_example`, line
  ~493). `crate::session::tests::create_from_example_refuses_existing_path`
  checks the written example has no errors.

Decisions (made; do not revisit):

1. **Move, do not copy.** `git mv examples/dbmanager/starter.toml
   crates/fm-dbmanager/assets/starter.toml` and `git mv
   examples/tarpack/example.toml crates/fm-tarpack/assets/example.toml`. No
   copy remains in `examples/`; `examples/tarpack/` disappears. The embeds
   become `include_str!("../../assets/starter.toml")` and
   `include_str!("../../assets/example.toml")`. The bytes do not change.
2. **`examples/dbmanager/schema.sql` and `example.toml` stay where they are.**
   They are not embedded and no code reads them: they are documentation and
   the inputs of `docs/dbmanager-e2e.md`. `docs/dbmanager-config.md:26-27`,
   `docs/dbmanager-e2e.md` and `PRODUCT.md` keep naming them; do not edit
   those lines (and `PRODUCT.md` is not yours).
3. **LF.** The embedded text must be LF on every checkout (the release exe is
   built on Windows). `.gitattributes` gets `eol=lf` rules for both `assets/`
   directories, and each crate gets a test that its embedded text has no `\r`.
4. The inline test copies (`fm-tarpack` `src/manifest/tests.rs` `EXAMPLE`,
   `fm-dbmanager` `src/test_data.rs`, the app's
   `src/tools/dbmanager/sample_data.rs`) are not touched.

Today's `.gitattributes`:

```
# Example files are read by tests through include_str! and edited with "\n"
# patterns, so they must be LF on every checkout.
examples/** text eol=lf

# Other files read through include_str! and matched with multi-line patterns.
docs/dbmanager-config.md text eol=lf
```

Keep both rules. Rewrite the comments to what is true after this task:
`examples/**` are documentation inputs (nothing embeds or reads them; LF keeps
them identical to the inline test copies); `docs/dbmanager-config.md` is
matched verbatim against the config example by a drift check (do not name the
check: another task of this project moves it); and the new rules:

```
# Text embedded in the exe with include_str!: written to the user's disk as is.
crates/fm-dbmanager/assets/** text eol=lf
crates/fm-tarpack/assets/** text eol=lf
```

References to update (the whole list; the survey found no CI step, script or
test naming these paths):

- `docs/dbmanager-config.md:232` — "The starter file is
  `examples/dbmanager/starter.toml`" → `crates/fm-dbmanager/assets/starter.toml`.
- `docs/dbmanager.md:92` — `(examples/dbmanager/starter.toml, …)` → the new
  path.
- `docs/tarpack-manifest.md:4-5` — "A working example is
  `examples/tarpack/example.toml`." → "A working example is
  `crates/fm-tarpack/assets/example.toml`, the manifest **Create from
  example…** writes."
- `docs/tarpack-e2e.md:23` — "Open `examples/tarpack/example.toml`, copied to a
  scratch folder." → "Open `crates/fm-tarpack/assets/example.toml` (the
  manifest **Create from example…** writes), copied to a scratch folder." Keep
  the rest of the step.
- `CLAUDE.md`, layout block:
  - the `.gitattributes` line: `examples/**, crates/fm-dbmanager/assets/**,
    crates/fm-tarpack/assets/** and docs/dbmanager-config.md: eol=lf`;
  - under `fm-dbmanager/`, a line `assets/starter.toml` — "the inert starter
    config Edit config writes (embedded with include_str!)";
  - under `fm-tarpack/`, a line `assets/example.toml` — "the example manifest
    Create from example writes (embedded with include_str!)";
  - delete the `examples/tarpack/` entry;
  - the `examples/dbmanager/` entry: "schema.sql (example database),
    example.toml (its config): documentation and the e2e checklist's inputs;
    nothing embeds or reads them. Unit tests …" (keep the sentence on inline
    copies, drop "starter.toml … built in with include_str!").
- The user manual (`docs/manual/user-manual.md`) names no `examples/` path;
  confirm with grep, change nothing.

## Files

- Move: the two files above (`git mv`).
- Edit: `crates/fm-dbmanager/src/tool/core.rs`,
  `crates/fm-tarpack/src/session/core.rs`, a test in
  `crates/fm-dbmanager/src/tool/tests.rs` and in
  `crates/fm-tarpack/src/session/tests.rs`, `.gitattributes`, the four docs
  above, `CLAUDE.md`.
- Do not touch: `examples/dbmanager/schema.sql`, `examples/dbmanager/example.toml`,
  any `Cargo.toml` (no `include`/`exclude` is needed; the crates are not
  published), any test that reads a doc (other tasks), `PRODUCT.md`,
  `DESIGN.md`, anything under `crates/fm-ui/` or `crates/fm-shoot/`.

## Acceptance criteria

- `git ls-files examples` lists exactly `examples/dbmanager/example.toml` and
  `examples/dbmanager/schema.sql`.
- `git ls-files crates/fm-dbmanager/assets crates/fm-tarpack/assets` lists
  `starter.toml` and `example.toml`, and `git diff --cached -M --stat` (or the
  commit) shows them as renames with no content change.
- `git check-attr eol -- crates/fm-dbmanager/assets/starter.toml
  crates/fm-tarpack/assets/example.toml` reports `lf` for both.
- `grep -rn 'include_str!\|include_bytes!' crates/fm-dbmanager crates/fm-tarpack`
  shows no path that leaves the crate (no `../../../`).
- `grep -rn 'examples/tarpack\|examples/dbmanager/starter' --exclude-dir=target
  --exclude-dir=.git . | grep -v '^./docs/plans/'` prints nothing.
- New test in `fm-dbmanager` (`tool/tests.rs`), e.g.
  `starter_config_is_lf`: `STARTER_CONFIG` contains no `'\r'` and ends with
  `'\n'`.
- New test in `fm-tarpack` (`session/tests.rs`), e.g.
  `example_manifest_is_lf`: the file `create_from_example` writes in a temp
  dir contains no `b'\r'` (or, if you make `EXAMPLE_MANIFEST` `pub(crate)`,
  assert on the constant; either is fine).
- Existing tests unchanged and green, in particular `starter_is_inert`,
  `create_from_example_refuses_existing_path` and the `edit_config` tests of
  `fm-dbmanager`'s tool.
- `cargo fmt --all --check`; `cargo clippy --workspace --exclude fm-shoot
  --all-targets -- -D warnings`; `cargo clippy -p fm-shoot --all-targets --
  -D warnings`.

## Tests proving completion

```sh
cargo test -p fm-dbmanager starter
cargo test -p fm-tarpack example
cargo test --workspace
```

plus the `git ls-files`, `git check-attr` and `grep` commands above, whose
output goes in the handback.

## Out of scope

- The tests that read `docs/dbmanager-config.md`, `DESIGN.md` and the manual,
  and `fm-ui`'s registry-reading test: later tasks of this project.
- CLAUDE.md's Invariants (a later task rewrites the unit-test sentence).
- Moving or deleting `examples/dbmanager/`.

## Risks

- A Windows checkout made before the `.gitattributes` change may hold CRLF
  copies; `git add --renormalize` is not needed for a moved file, but if the
  new LF test fails locally on Windows, re-checkout the file.
- `cargo` tracks `include_str!` files, so the rebuild is automatic; a stale
  `target/` cannot hide a wrong path (the build fails).
