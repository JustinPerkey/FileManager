# Project plan: every crate embeds and tests only its own files (crate-local-files)

Status: **done on branch `ccr-f99191ad-1vrucz`: M1 8b96b0b, M2 4899c6c, M3 82b4bec, M4 7262207, each reviewed with no blocking findings; stays live until the pull request merges to main, then moves to `archive/`.** Previous status: **approved by the user on 2026-12-08 (AskUserQuestion: "Approve
(Recommended)"), as written, including D6's ownership exception (the backend
implementer makes M2's edits to `crates/fm-ui/src/theme/tests.rs`, the
`tokens.rs` doc comment and `DESIGN.md`).** Written 2026-12-08 by the planner.
Task plans: [`../tasks/crate-local-files/`](../tasks/crate-local-files/).

## 1. Request

From the user, through the orchestrator, on 2026-12-08: code and tests stop
pulling in files from outside their own crate. Three approved groups:

1. **Embedded files from the repository's `examples/`.** `fm-dbmanager`
   embeds `examples/dbmanager/starter.toml` and `fm-tarpack` embeds
   `examples/tarpack/example.toml` (`include_str!("../../../../examples/…")`).
   Each file moves into its crate; every reference follows.
2. **`fm-ui`'s `gpui_message_texts_are_pinned`** (Windows test in
   `crates/fm-ui/src/platform/path_loss.rs`) runs `cargo metadata` and reads
   the `gpui-pre-windows` source out of the cargo registry. Replace it with
   something that is not a crate test.
3. **Doc-check tests that read docs from crate tests**: `fm-dbmanager`'s
   `doc_contains_example` (`docs/dbmanager-config.md`), `fm-ui`'s DESIGN.md
   checks (`crates/fm-ui/src/theme/tests.rs`), and `fm-shoot`'s manual
   checks (`docs/manual/user-manual.md`, `docs/manual/images/`). The user
   chose to drop them from the crate tests; the drift checks are kept, moved
   out of `cargo test`.

Out of scope (the user's words): the source-scan tests that read
`../fm-ui/src` and `../fm-shoot/src` (`crates/filemanager/src/app/dirs.rs`,
`crates/filemanager/tests/key_labels.rs`), and every same-crate source scan.

No visual change: no `-ui.md` plan, no `U` task, no ui-designer step.

## 2. Survey (2026-12-08, `main` at 2e17cb4)

Every `include_str!`, `include_bytes!`, `env!("CARGO_MANIFEST_DIR")`, `../`
path, `fs::read*` and `Command::new(cargo)` in `crates/` and `devtools/`, and
every `build.rs` and `Cargo.toml`, was read. What reaches outside its own
crate directory:

| Where | What | Group |
|---|---|---|
| `crates/fm-dbmanager/src/tool/core.rs:18` | `STARTER_CONFIG = include_str!("../../../../examples/dbmanager/starter.toml")` | 1 |
| `crates/fm-tarpack/src/session/core.rs:24` | `EXAMPLE_MANIFEST = include_str!("../../../../examples/tarpack/example.toml")` | 1 |
| `crates/fm-ui/src/platform/path_loss.rs` `gpui_message_texts_are_pinned` | `cargo metadata`, then reads `gpui-pre-windows`'s `src/*.rs` in the registry | 2 |
| `crates/fm-dbmanager/src/config/tests.rs:5,763` | `DOC = include_str!("../../../../docs/dbmanager-config.md")`; `doc_contains_example` | 3 |
| `crates/fm-ui/src/theme/tests.rs:13` and the tests using `design_md()` | `include_str!(…"/../../DESIGN.md")` | 3 |
| `crates/fm-shoot/src/tests.rs:421-470` | `MANUAL = include_str!(…"/../../docs/manual/user-manual.md")`; `read_dir("../../docs/manual/images")` | 3 |
| `crates/filemanager/src/app/dirs.rs:122,127`, `crates/filemanager/tests/key_labels.rs:71` | source scans of `../fm-ui/src`, `../fm-shoot/src` | out of scope |

Nothing else reaches out: `fm-ui/src/assets.rs` (`../assets/icons/`),
`crates/filemanager/build.rs` (`assets/icon.ico`), the dbmanager view tests'
`include_str!("../keys.rs")` and similar, and `devtools/task-plan-guard` all
stay inside their crate. No `Cargo.toml` names a `readme`, `license-file` or
`include` outside its crate.

Other findings that shape the plan:

- **Nothing in CI names the moved paths.** `.github/workflows/ci.yml` and
  `.github/scripts/*` mention neither `examples/` nor the three docs (the
  manual's images are only named by the `windows-build` side-by-side step,
  which is unaffected).
- **The inline test copies agree with `examples/` today.** `fm-dbmanager`'s
  `src/test_data.rs` (`SCHEMA`, `EXAMPLE`) and the app's
  `src/tools/dbmanager/sample_data.rs` (`SCHEMA`, `EXAMPLE_CONFIG`) are
  byte-equal to `examples/dbmanager/schema.sql` and `example.toml`;
  `fm-tarpack`'s `src/manifest/tests.rs` `EXAMPLE` equals
  `examples/tarpack/example.toml`. Nothing checks those equalities; only
  `docs/dbmanager-config.md` ⊇ `test_data::EXAMPLE` is checked.
- **Docs naming the moved files:** `docs/dbmanager-config.md:232`,
  `docs/dbmanager.md:92` (starter); `docs/tarpack-manifest.md:4-5`,
  `docs/tarpack-e2e.md:23` (tarpack example). `docs/dbmanager-config.md:26-27`,
  `docs/dbmanager-e2e.md:22,25` and `PRODUCT.md:149` name the
  `examples/dbmanager/` files that stay. The user manual names no
  `examples/` path.
- **Docs naming the moved tests:** `DESIGN.md:83`
  (`theme::tests::design_md_matches_tokens`), `docs/gpui-test-ledger.md:141`
  (same), the module docs of `crates/fm-ui/src/theme/tokens.rs:3` and
  `crates/fm-ui/src/platform/path_loss.rs:6-7`, and CLAUDE.md's
  Invariant "Unit tests are self-contained … the exception".
- **Live plans naming the moved tests:**
  `docs/plans/archive/tasks/critique-backlog/M2-manual-images.md` (in progress at
  survey time; done since, in PR #72) used `cargo test -p fm-shoot every_manual_image_has_a_scenario`
  and `no_orphan_manual_images` as its proof. The `dependency-upgrade` task
  plans (all landed in PR #68, not yet archived) name
  `gpui_message_texts_are_pinned`; they are history and are not edited.
- `fm-ui`'s only use of its `tempfile` dev-dependency is the CRLF DESIGN.md
  test that leaves with group 3.

## 3. Architecture and decisions

### D1. Embedded text lives in `<crate>/assets/`, and only there

- `examples/dbmanager/starter.toml` → `crates/fm-dbmanager/assets/starter.toml`
- `examples/tarpack/example.toml` → `crates/fm-tarpack/assets/example.toml`

Moved with `git mv` (history follows); `include_str!("../../assets/…")`. An
`assets/` directory matches the app's `crates/filemanager/assets/` and
`fm-ui`'s `assets/icons/`: files the crate ships, not source.

**No copy stays in `examples/`.** A second copy would drift and nothing may
check it from a test. `examples/tarpack/` disappears. Docs point at the crate
path, which is the text the app writes.

### D2. `examples/dbmanager/schema.sql` and `example.toml` stay

They are not embedded and no code reads them. They are documentation and the
inputs of `docs/dbmanager-e2e.md` (a tester copies them to a Windows machine),
named by `docs/dbmanager-config.md` and `PRODUCT.md`. Moving them into a crate
would put non-code into it for no gain. `examples/** text eol=lf` stays for
them; its comment changes (no test reads them).

### D3. LF for embedded text is enforced by `.gitattributes` and tested in-crate

`crates/fm-dbmanager/assets/** text eol=lf` and
`crates/fm-tarpack/assets/** text eol=lf`, so a Windows checkout (the
`windows-build` job builds the release exe on one) embeds LF. A new in-crate
test in each crate asserts the embedded text has no `\r`; it reads only the
embedded constant (or the file the crate writes in a temp dir), so it is
self-contained and fails on `windows-test` if the attribute is lost.

### D4. Drift checks run as CI programs, not crate tests

Two homes, each chosen by where the code side of the comparison lives:

- **`devtools/doc-check`** (new workspace member, package and binary
  `doc-check`, in `default-members`, `[lints] workspace = true`). It depends on
  `fm-ui` (default features) for `fm_ui::theme::tokens` and
  `fm_ui::platform::path_loss`'s two message constants, and on `serde_json`.
  It does **not** depend on `fm-dbmanager`: the config example it needs is
  `#[cfg(test)]` data, so it extracts the `EXAMPLE` raw string from
  `crates/fm-dbmanager/src/test_data.rs` as text. Checks (one subcommand each;
  no subcommand runs all three):
  - `dbmanager-config` — `docs/dbmanager-config.md` contains, verbatim, the
    `EXAMPLE` of `crates/fm-dbmanager/src/test_data.rs` (the config the
    crate's tests validate). Same meaning as `doc_contains_example`.
  - `design` — `DESIGN.md`'s front matter (colors light and `-dark`, rounded
    `md`, spacing 1–6, typography groups title/heading/body/small/mono with
    size, line height, families) equals `fm_ui::theme::tokens`; CRLF read as
    LF. Same meaning as `design_md_matches_tokens`.
  - `gpui-messages` — runs `cargo metadata --format-version 1 --locked`, finds
    `gpui-pre-windows`'s manifest, and requires its `src/` to contain
    `log::error!("<PATH_LOSS_MESSAGE>` and
    `log::error!("<UNREADABLE_NAME_MESSAGE>`. Same meaning as
    `gpui_message_texts_are_pinned` (group 2: "a CI script step, since a check
    against the registry source must remain"). It runs on Linux: `cargo
    fetch --locked` without `--target` downloads every platform's packages.

  `doc-check` is a program, not a test: it reads repository files and the
  registry at run time, from `--root <dir>` (default: the current directory).
  Its own unit tests use inline data and temp dirs only.

  Why a Rust binary and not a shell/PowerShell script: two of the three checks
  compare against Rust constants (`tokens`, the path-loss messages); linking
  `fm-ui` keeps one source for them, where a script would re-parse Rust.
  Why it may depend on `fm-ui`: no invariant forbids it, and it declares
  default features only. *Corrected 2026-12-08 after M2's review:* CI must
  not build it on its own. `cargo nextest run --workspace` unifies features
  (through `fm-shoot`, `gpui-pre` and `fm-ui` get `test-support`), so a
  separate `cargo run -p doc-check` recompiles the GPUI stack with another
  feature set (minutes per run, a second rust-cache copy). CI builds it in
  the same unified resolution as the tests (`cargo build --workspace --tests
  --bin doc-check --locked`, then `target/debug/doc-check`), so only
  `doc-check` itself compiles. Its CI build therefore has `fm-ui`'s and
  GPUI's `test-support` on; that is acceptable because `doc-check` is never
  released (the release build is `-p filemanager`, whose graph CI checks),
  and it only reads constants. M3 makes this change.

- **`filemanager-shoot --check-manual <manual-dir>`** (in `fm-shoot`). The
  manual check needs the scenario list, which is `fm_shoot::scenarios()`, and
  nothing may depend on `fm-shoot`; so the harness checks itself, exactly as it
  already hosts `--compare`. Checks: the manual references at least one
  `images/<stem>.png`; every referenced stem is a scenario; every PNG in
  `<manual-dir>/images/` is referenced. Same meaning as
  `every_manual_image_has_a_scenario` and `no_orphan_manual_images`.

Both run in the `linux` CI job after the tests, as one step each.

### D5. `gpui_message_texts_are_pinned` leaves `fm-ui`; the constants stay

`PATH_LOSS_MESSAGE` and `UNREADABLE_NAME_MESSAGE` stay in `path_loss.rs` as the
single source. Its module doc and CLAUDE.md's GPUI-pin invariant say a GPUI
upgrade must pass `doc-check gpui-messages` (CI runs it on every PR, so the
upgrade PR does).

### D6. Ownership exception for this project

`crates/fm-ui/src/theme/tests.rs` and `tokens.rs` are ui-implementer paths and
`DESIGN.md` is outside the backend implementer's docs. The changes there are
mechanical (removing the DESIGN.md tests, rewording one doc comment and one
sentence naming where the check now lives; no token, widget or visual change).
The user approved this exception with the plan on 2026-12-08; M2 records it
and limits it to those edits.

### D7. The new invariant

CLAUDE.md's "Unit tests are self-contained … the exception" becomes (M4):

> Unit tests are self-contained: their data is written inline in the test code
> (or a `#[cfg(test)]` data module), never read from a checked-in fixture,
> example or vector file. A crate embeds (`include_str!`, `include_bytes!`) and
> its tests read only files inside its own directory; no test reads a doc, the
> cargo registry, or another crate's files. The one exception is the
> source-scan tests that read sibling crates' `src/`
> (`crates/filemanager/src/app/dirs.rs`, `crates/filemanager/tests/key_labels.rs`).
> Checks that compare the docs or a dependency's source with the code are CI
> programs, not tests: `doc-check` (`devtools/doc-check`) and
> `filemanager-shoot --check-manual docs/manual`.

## 4. Cross-cutting rules (bind every task)

- `cargo fmt --all --check`; both clippy runs with `-D warnings` (pedantic);
  `cargo test --workspace` green.
- No test added or kept reads a file outside its crate directory, runs
  `cargo`, or reads the registry. New tests use inline data or a temp dir.
- Each moved check keeps its meaning: what it compares and when it fails. Its
  failure message names the file and the mismatch.
- Domain crates gain no dependency. `fm-ui` gains none. Nothing depends on
  `fm-shoot`; `doc-check` depends on `fm-ui` with default features only.
- The release exe is unchanged in content: the embedded texts are
  byte-identical (LF) before and after.
- CI steps are added to the `linux` job only, with `--locked`.
- Commit only own paths (`git commit -- <path>…`).

## 5. Task index

| # | Task | Depends on | Status |
|---|---|---|---|
| M1 | [Embedded texts move into their crates](../tasks/crate-local-files/M1-embedded-assets.md) | none | done (8b96b0b) |
| M2 | [`doc-check`: the dbmanager-config and DESIGN.md checks](../tasks/crate-local-files/M2-doc-check.md) | none | done (4899c6c) |
| M3 | [`doc-check gpui-messages` replaces the registry test; M2's review follow-ups](../tasks/crate-local-files/M3-gpui-messages.md) | M2 | done (82b4bec; M2's review follow-ups) |
| M4 | [`--check-manual`, the new invariant and the final sweep](../tasks/crate-local-files/M4-manual-check.md) | M1, M2, M3 | done (7262207) |

Run them one at a time (all touch `CLAUDE.md` and three touch
`.github/workflows/ci.yml`). M1 and M2 are independent of each other.

## 6. Coordination with other live plans

`docs/plans/archive/tasks/critique-backlog/M2-manual-images.md` proved itself with the
two `fm-shoot` manual tests M4 removes. It is done (PR #72, squash 2e17cb4,
2026-12-08), so M4 no longer waits on it. The landed `dependency-upgrade` task
plans name `gpui_message_texts_are_pinned`; they are history and are not
edited.

## 7. Open questions

- **Q1. Equality of the example copies.** Today nothing checks that
  `examples/dbmanager/example.toml` and `schema.sql` equal the inline copies in
  `fm-dbmanager/src/test_data.rs` and the app's `sample_data.rs`, nor that
  `fm-tarpack`'s `manifest/tests.rs` `EXAMPLE` equals the shipped
  `assets/example.toml`. `doc-check` could add these. Default: **no** (the
  user asked to keep each check's meaning; this would be a new check).
- **Q2. A guard against new escapes.** `doc-check` could scan `crates/` and
  `devtools/` for `include_str!`/`include_bytes!`/`CARGO_MANIFEST_DIR` paths
  that leave the crate (allow-listing the two out-of-scope scans). Default:
  **no**, the CLAUDE.md invariant and review carry it.
