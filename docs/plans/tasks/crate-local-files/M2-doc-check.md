# M2 — `doc-check`: the dbmanager-config and DESIGN.md checks leave the crate tests

Status: done in 4899c6c on branch `ccr-f99191ad-1vrucz`, reviewed with no blocking findings; not yet merged to main. Previous status: committed in 4899c6c; the reviewer's follow-ups (the CI invocation, a
missing-doc test, CRLF in `extract_raw_string`, `run_check`'s panic) are
carried by M3. Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)"), including the ownership exception below
Project: crate-local-files   Depends on: none

## Goal

A new CI program, `devtools/doc-check`, holds the two doc drift checks that
are crate tests today (`fm-dbmanager`'s `doc_contains_example`, `fm-ui`'s
DESIGN.md checks); the crate tests that read `docs/dbmanager-config.md` and
`DESIGN.md` are deleted, and the `linux` CI job runs `doc-check`.

## Context

The rule this project establishes: a crate's tests read only files inside its
own directory; a check that compares a doc with the code is a CI program, not
a test. Two crate tests break the rule today:

1. `crates/fm-dbmanager/src/config/tests.rs`:
   `const DOC: &str = include_str!("../../../../docs/dbmanager-config.md");`
   and

   ```rust
   #[test]
   fn doc_contains_example() {
       assert!(DOC.contains(EXAMPLE), "docs/dbmanager-config.md is missing the example verbatim");
   }
   ```

   `EXAMPLE` is `crate::test_data::EXAMPLE` (`crates/fm-dbmanager/src/test_data.rs`,
   `#[cfg(test)]` module, line 86: `pub const EXAMPLE: &str = r#"…"#;`, the
   config the crate's tests validate). Meaning: *the config reference contains,
   byte for byte, the example config the crate's tests validate.*

2. `crates/fm-ui/src/theme/tests.rs`: `design_md()` is
   `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../DESIGN.md"))` with
   `\r\n` read as `\n`. The tests using it: `design_md_matches_tokens`,
   `crlf_checkouts_parse_the_same`, `design_md_check_fails_on_a_wrong_size`,
   `design_md_check_fails_on_a_missing_group`; their helpers `read_text`,
   `px`, `rem`, `close`, `front_matter_section`, `front_matter_group`,
   `check_typography`, `check_design_md`. Meaning (read the code; port it, do
   not reinvent it): DESIGN.md's YAML front matter (between the first `---\n`
   and the next `\n---`) agrees with `fm_ui::theme::tokens`:
   - `colors:` — for suffix `""` against `tokens::LIGHT` and `"-dark"` against
     `tokens::DARK`, keys `bg`, `surface`, `surface-sunken`, `border`, `text`,
     `text-muted`, `accent`, `accent-text`, `ok`, `warn`, `danger`,
     `focus-ring` (hex `#rrggbb`) equal the `Rgb` fields `bg`, `surface`,
     `surface_sunken`, `border`, `text`, `text_muted`, `accent`,
     `accent_text`, `ok`, `warn`, `danger`, `focus_ring`;
   - `rounded:` `md` (px) equals `tokens::RADIUS`;
   - `spacing:` `"1"`…`"6"` (px) equal `SPACE_1`…`SPACE_6`;
   - `typography:` groups (indent 2; keys at indent 4) `title` / `heading` /
     `body` / `small` / `mono`: `fontSize` (rem) equals `FONT_SIZE_XL` /
     `LG` / `MD` / `SM` / `MD`; `lineHeight` equals `LINE_HEIGHT`;
     `fontFamily`, split on `,` and trimmed, equals `[FONT_UI]` for the first
     four and `FONT_MONO` for `mono`. Floats compare within `1e-6`.
   - A missing group fails with `typography has no group <g>`; a wrong size
     with `typography <g> fontSize …`.

   The other tests in that file (contrast, scrollbar thumb, `over`, `apply`,
   appearance) do not read DESIGN.md and stay. `hex` is still used by
   `scrollbar_thumb_is_derived_and_visible`; keep what is still used, delete
   what is not. `tempfile` is used only by `crlf_checkouts_parse_the_same` in
   `fm-ui`; remove it from `crates/fm-ui/Cargo.toml` `[dev-dependencies]` if
   nothing else uses it (grep `crates/fm-ui`).

### The program (decided)

- **`devtools/doc-check/`**: package and binary `doc-check`, lib `doc_check`
  (logic in `src/lib.rs` or modules under it; `src/main.rs` is thin, like
  `devtools/task-plan-guard`). `version/edition/license/rust-version
  .workspace = true`, `publish = false`, `[lints] workspace = true`. Add
  `"devtools/doc-check"` to `default-members` in the root `Cargo.toml`
  (`members` already globs `devtools/*`).
- **Dependencies:** `fm-ui = { path = "../../crates/fm-ui" }` (default
  features: never `test-support`) for `fm_ui::theme::tokens`; dev-dependency
  `tempfile = { workspace = true }`. Not `fm-dbmanager`: its `EXAMPLE` is
  `#[cfg(test)]` data, so `doc-check` reads it as text (below). This is the
  only reason `doc-check` reads a `.rs` file.
- **Command line:** `doc-check [--root <dir>] [<check>…]`. `--root` defaults
  to the current directory; all paths are relative to it. Checks in this task:
  `dbmanager-config`, `design`. No `<check>` runs every check. An unknown
  check or flag prints a usage line and exits 2. Each check prints `ok <name>`
  or one `FAIL <name>: <reason>` line per problem; exit 1 if any failed.
- **`dbmanager-config`:** read `crates/fm-dbmanager/src/test_data.rs`; find the
  line starting `pub const EXAMPLE: &str = r`; parse the raw string literal
  that starts there (`r`, n `#`s, `"`; content up to the first `"` followed by
  n `#`s); fail clearly if the marker or the terminator is missing. Read
  `docs/dbmanager-config.md`. Normalise `\r\n` to `\n` in both. Fail with
  `docs/dbmanager-config.md does not contain the example of
  crates/fm-dbmanager/src/test_data.rs verbatim` if the doc does not contain
  it. (Normalising CRLF only makes a Windows checkout pass the same way; the
  doc is `eol=lf` in `.gitattributes`.)
- **`design`:** read `DESIGN.md`, normalise CRLF, run the ported checks,
  collecting every mismatch as a reason (a missing key is a reason, not a
  panic).
- A missing or unreadable file is a `FAIL` naming the path.
- `doc-check` is a program, not a test: reading repository files at run time
  is its job. **Its own tests read nothing from the repository**: inline text,
  and temp dirs for the file-reading paths.

### CI (decided)

In `.github/workflows/ci.yml`, `linux` job, after the step "Tests must not
touch the real user data folder", add:

```yaml
      # Doc drift checks: programs, not crate tests (tests read only their own crate).
      - name: Docs agree with the code (doc-check)
        run: cargo run --locked -p doc-check
```

### Ownership (recorded exception)

`crates/fm-ui/src/theme/tests.rs` and `crates/fm-ui/src/theme/tokens.rs` are
ui-implementer paths, and `DESIGN.md` is not in the backend implementer's docs.
For this task the user approved (2026-12-08, with the plan) that the backend
implementer makes these edits, limited to: deleting the DESIGN.md tests and their unused
helpers; rewording `tokens.rs`'s module doc (line 3:
"`theme::tests::design_md_matches_tokens` holds its front matter to these
values") to "the `doc-check design` CI step holds its front matter to these
values"; and in `DESIGN.md:83`, replacing "held to `tokens.rs` by
`theme::tests::design_md_matches_tokens`" with "held to `tokens.rs` by the
`doc-check design` CI step (`devtools/doc-check`)". No other edit to those
files.

### Other references

- `docs/gpui-test-ledger.md:141`: the "type-size tokens exist on :root" row
  names `theme::tests::design_md_matches_tokens`; make it "`doc-check design`
  (CI; type sizes, families, line height, spacing, radius)".
- `.gitattributes`: the comment over `docs/dbmanager-config.md text eol=lf`
  says the doc is "matched verbatim" (or, if M1 has not landed, "read through
  include_str!"); make it "matched verbatim against the config example by
  `doc-check dbmanager-config`". Keep the rule.
- `CLAUDE.md` layout: a `devtools/doc-check/` entry under `devtools/`
  ("the doc drift checks CI runs: `doc-check [--root <dir>] [<check>…]`;
  checks `dbmanager-config` (docs/dbmanager-config.md contains fm-dbmanager's
  test EXAMPLE) and `design` (DESIGN.md's front matter equals fm_ui's tokens);
  depends on fm-ui; its tests read nothing from the repository"); the
  `ci.yml` description of the `linux` job gains "doc-check" after the tests;
  the `.claude`/`docs` lines that say DESIGN.md is held by a test, if any.
  The Commands block gains `cargo run -p doc-check   # the doc drift checks
  (CI's linux job)`. Do not touch the Invariants (a later task rewrites the
  unit-test sentence).

## Files

- Create: `devtools/doc-check/Cargo.toml`, `src/main.rs`, `src/lib.rs` (and
  modules), tests (in-module or `tests/`).
- Edit: root `Cargo.toml` (`default-members`), `Cargo.lock` (the new
  package only), `crates/fm-dbmanager/src/config/tests.rs` (delete `DOC` and
  `doc_contains_example`), `crates/fm-ui/src/theme/tests.rs`,
  `crates/fm-ui/src/theme/tokens.rs` (doc comment only), `crates/fm-ui/Cargo.toml`
  (drop `tempfile` if unused), `DESIGN.md` (one sentence),
  `docs/gpui-test-ledger.md`, `.gitattributes` (comment), `.github/workflows/ci.yml`,
  `CLAUDE.md`.
- Do not touch: `crates/fm-dbmanager/src/test_data.rs` (its format is what
  `doc-check` parses), `crates/fm-ui/src/platform/path_loss.rs` (M3),
  `crates/fm-shoot/` (later task), any token value.

## Acceptance criteria

- `cargo run -p doc-check` from the repository root prints `ok dbmanager-config`
  and `ok design` and exits 0.
- Negative runs, done by hand in a scratch copy of the three files under a
  temp root (`--root`), never by editing the checkout: a changed example line
  in the doc → `FAIL dbmanager-config`, exit 1; `heading` `fontSize` changed
  → a `FAIL design: … typography heading fontSize …` line; the `small` group
  removed → `FAIL design: … typography has no group small`. Output in the
  handback.
- `grep -rn 'DESIGN.md\|docs/' crates/fm-ui/src/theme/tests.rs
  crates/fm-dbmanager/src/config/tests.rs` shows no `include_str!` or file
  read of a doc.
- `cargo tree --locked -p doc-check -e features -i fm-ui` shows no
  `test-support`.
- The `linux` job's existing graph checks still pass (`doc-check` is not a
  domain crate and is not in the release graph:
  `cargo tree --locked -p filemanager -i doc-check` matches nothing).
- `cargo fmt --all --check`; both clippy runs with `-D warnings`;
  `cargo test --workspace` green.

## Tests proving completion

In `doc-check` (names indicative), all with inline data or a temp dir:

- `raw_string_is_extracted` (r#"…"# with an embedded `"` and `#`, and r"…");
  `missing_marker_fails`; `unterminated_literal_fails`.
- `doc_with_example_passes`; `doc_without_example_fails`;
  `crlf_doc_passes`.
- `front_matter_from_tokens_passes` — a helper in the tests writes a front
  matter from `fm_ui::theme::tokens` in DESIGN.md's shape; `check` returns no
  reasons. `wrong_heading_size_fails` (reason contains `typography heading
  fontSize`), `missing_small_group_fails` (contains `typography has no group
  small`), `wrong_dark_colour_fails`, `crlf_front_matter_passes` (replaces
  `crlf_checkouts_parse_the_same`).
- `missing_file_is_a_failure_naming_it` — a temp root without `DESIGN.md`.
- `unknown_check_is_a_usage_error`.

```sh
cargo test -p doc-check
cargo run -p doc-check
cargo test --workspace
```

## Out of scope

- The registry-reading `gpui_message_texts_are_pinned` (M3 adds
  `doc-check gpui-messages`).
- The manual checks in `crates/fm-shoot/src/tests.rs` (a later task).
- New checks (example-copy equality, an escape scanner): not requested.
- CLAUDE.md's Invariants.

## Risks

- `doc-check` links `fm-ui`, so it builds the GPUI stack. *Corrected
  2026-12-08 after review:* the test run does **not** make that cheap.
  `cargo nextest run --workspace` unifies features across the workspace, so
  through `fm-shoot` it builds `gpui-pre` and `fm-ui` with `test-support`;
  a separate `cargo run -p doc-check` resolves without it and recompiles
  `gpui-pre`, `gpui-component` and `fm-ui` (minutes per run, and a second
  copy in the rust cache). M3 changes the CI step to build `doc-check` in the
  workspace's unified build. Do not enable any `fm-ui` feature in
  `doc-check`'s `Cargo.toml`.
- The raw-string extraction is tied to `test_data.rs`'s
  `pub const EXAMPLE: &str = r#"` line; if that line is renamed or reformatted
  the check fails loudly with its marker message, which is the intent.
