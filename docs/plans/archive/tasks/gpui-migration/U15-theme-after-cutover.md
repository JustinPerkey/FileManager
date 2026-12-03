# U15 — The theme after the cutover: checks on `tokens.rs` itself, honest comments, a true ledger

Status: done (archived). Previous status: approved (2026-12-03, human) (written 2026-12-02 by the `ui-designer`)
Project: gpui-migration   Depends on: layout L3 (the shared UI is
`crates/fm-ui`, lib `fm_ui`; the app `crates/filemanager`, lib `fm_app`;
the harness `crates/fm-shoot`), M9 (landed: the Tauri app and
`apps/desktop/` are gone), and the ui-designer's `DESIGN.md` /
`PRODUCT.md` pass (D1 below; landed before this task starts). May run
beside gpui-migration M10: they share no file.

## Goal

Replace the dead `tokens_match_tokens_css` test with checks that hold
`tokens.rs` to its own invariants and to `DESIGN.md`'s type scale, rewrite
every comment that still calls a CSS or React file the source of the
visual system, and repoint the test ledger rows that named the dead test.

## Context

### Why this task exists

`crates/fm-ui/src/theme/tokens.rs` was transcribed from the Tauri app's
`apps/desktop/src/styles/tokens.css`, and a test,
`theme::tests::tokens_match_tokens_css` (`crates/fm-ui/src/theme/tests.rs`,
~line 100), parsed that CSS and compared every value. The GPUI cutover (M9)
deleted `apps/desktop/`. The test now always takes its early return (the
CSS is missing) and asserts only that a `desktop` directory beside the
crate is missing too, which it always is: it tests nothing. **`tokens.rs`
is now the normative source** of every colour, size and font in the app
(`CLAUDE.md` says so), and `DESIGN.md` describes it.

The design brief that shapes this task: FileManager is a quiet, dense
Windows tool for repeated use. Its visual system is one set of tokens with a
light and a dark scheme, defined once in `tokens.rs`; widgets read colours
through `theme::palette` and never spell a colour. Nothing visible changes
in this task.

### The tokens (`crates/fm-ui/src/theme/tokens.rs`, by name)

- `Colors { bg, surface, surface_sunken, border, text, text_muted, accent,
  accent_text, ok, warn, danger, focus_ring, drop_overlay: (Rgb, f32),
  shadow_overlay_alpha: f32, scrim_alpha: f32 }`, with `LIGHT` and `DARK`.
- `SPACE_1..SPACE_6` (4, 8, 12, 16, 24, 32 px), `SCROLLBAR_GUTTER`,
  `RADIUS` (6 px), `FONT_SIZE_SM` / `MD` / `LG` / `XL` (0.8125, 0.875, 1.0,
  1.25 rem), `FONT_UI` (= `crate::fonts::UI_FAMILY`, "Segoe UI"),
  `FONT_MONO` (= `crate::fonts::MONO_FAMILIES`, `["Cascadia Mono",
  "Consolas"]`), `LINE_HEIGHT` (1.4), `REM` (16 px).
- `theme/mod.rs` maps them onto gpui-component's theme (`apply`) and
  `Palette`. `widgets/text.rs` sizes every text role from the four
  `FONT_SIZE_*` tokens with `LINE_HEIGHT` (`h1` XL, `h2` LG, body and mono
  MD, small SM).

### Decision: `shadow_overlay_alpha` goes

The overlay shadow is gpui-component's fixed dialog and popover shadow
(decision D12 of the migration: accepted, not applied). `tokens.rs` kept
`shadow_overlay_alpha` only so the dead test could compare it with the CSS.
A value in the normative source that nothing draws misdescribes the
system, so this task **removes the field** from `Colors`, `LIGHT` and
`DARK`. Nothing reads it outside the dead test (a `theme/mod.rs` comment
names it; that comment is rewritten below). `scrim_alpha` and
`drop_overlay` stay: `Palette` and `apply` use them.

### D1: what the ui-designer's `DESIGN.md` pass leaves in the front matter

`DESIGN.md` and `PRODUCT.md` are the ui-designer's files and are **not**
edited by this task. The ui-designer edits them in its own run before this
task (they are design prose, written with `/impeccable document`; they must
name the fm-ui paths that exist only after layout L3). After that pass,
`DESIGN.md`'s YAML front matter holds (values as written there):

```yaml
typography:
  title:   { fontFamily: "Segoe UI",              fontSize: "1.25rem",   fontWeight: 700, lineHeight: 1.4 }
  heading: { fontFamily: "Segoe UI",              fontSize: "1rem",      fontWeight: 600, lineHeight: 1.4 }
  body:    { fontFamily: "Segoe UI",              fontSize: "0.875rem",  fontWeight: 400, lineHeight: 1.4 }
  small:   { fontFamily: "Segoe UI",              fontSize: "0.8125rem", fontWeight: 400, lineHeight: 1.4 }
  mono:    { fontFamily: "Cascadia Mono, Consolas", fontSize: "0.875rem", fontWeight: 400, lineHeight: 1.4 }
```

Each entry is written in block style, as the file's other sections are:

```yaml
typography:
  title:
    fontFamily: "Segoe UI"
    fontSize: "1.25rem"
    fontWeight: 700
    lineHeight: 1.4
```

The `colors`, `rounded` (`md: "6px"`) and `spacing` (`"1"`…`"6"`) sections
are unchanged. **If `DESIGN.md`'s typography section does not read like
this when you start, stop and report**; do not edit `DESIGN.md`.

### The stale comments (comments only; the code stays)

Lines are approximate (they are from before layout L2 moved the files).
The rule: a comment states what the GPUI code does today. History is
allowed in the past tense ("ported from the Tauri app's `controls.css`"),
never as a present source ("as in `tokens.css`", "hold it to
`tokens.css`").

| File | ~Line | Today | Make it say |
|---|---|---|---|
| `crates/fm-ui/src/theme/tokens.rs` | 1–5 | "Rust transcription of `apps/desktop/src/styles/tokens.css` … the test `tokens_match_tokens_css` … cannot drift" | The design tokens, the normative source of every colour, size and font. Names are `DESIGN.md`'s token names in `snake_case`. `DESIGN.md` describes them, and `theme::tests::design_md_matches_tokens` holds its front matter to these values; the tests at the bottom of this file check the values' own rules. This module and `mod.rs` hold the only colour literals of the UI. (One past-tense clause may say the values were ported from the Tauri app's `tokens.css`.) |
| same | 34 | "every colour token of `tokens.css`" | "One colour scheme: every colour token." |
| same | 51–54 | the `shadow_overlay_alpha` doc | gone with the field |
| same | 104 and others | `--space-1..6`, `--radius`, `--font-size-sm/md/lg/xl`, `--font-ui`, `--font-mono`, `--drop-overlay`, `--scrim` | the `DESIGN.md` name where there is one (`spacing.1`–`6`, `rounded.md`, `typography.*`), else plain words; no CSS custom-property syntax |
| same | 119 | "Body line height from `base.css`." | "Line height of every text role." |
| `crates/fm-ui/src/theme/mod.rs` | 1 | "the tokens of `styles/tokens.css`" | "the design tokens ([`tokens`])" |
| same | 151 | "(1rem as in tokens.css)" | "(1 rem = `tokens::REM`)" |
| same | 156–157 | "`shadow_overlay_alpha` is not applied: …" | "No shadow token: the dialog and popover shadow is gpui-component's fixed one." |
| `crates/fm-ui/src/widgets/mod.rs` | 1–2 | "transcribed from the React components and `controls.css` onto gpui-component" | past tense is fine; make it read as history ("ported from the Tauri app's React components") |
| same | 26 | "the fixed control sizes `controls.css` writes as pixels (24, 30 and 32 px)" | "the fixed control heights (24, 30 and 32 px)" |
| `crates/fm-ui/src/widgets/input.rs` | 1 | "`.input` of `controls.css` over …" | "Text fields over gpui-component's `Input` …" |
| `crates/fm-ui/src/widgets/button.rs` | 1 | "`.btn` of `controls.css` over …" | "The button over gpui-component's `Button`." |
| `crates/fm-ui/src/widgets/text.rs` | 1 | "today's `base.css` type scale" | "the type scale of the four `FONT_SIZE_*` tokens" |
| `crates/fm-ui/src/widgets/dialog.rs` | 10–11 | "the look of `.confirm-dialog` in `controls.css`. The shadow is gpui-component's (the `--shadow-overlay` token is not applied)" | "the look (`DESIGN.md`, Confirmation dialog). The shadow is gpui-component's fixed one; there is no shadow token." |
| `crates/fm-ui/src/widgets/icon.rs` | 57 | "as in `icons.tsx` and `ICON_NAMES`" | "as in `assets::ICON_NAMES` (the SVG file name)" |
| `crates/fm-ui/src/assets.rs` | 1 | "the SVG icons of `apps/desktop/src/app/icons.tsx`" | "our SVG icons (`assets/icons/*.svg`, ported from the Tauri app's `icons.tsx`)" |
| same | 17, 45 | "as in `icons.tsx`", "by its `icons.tsx` name" | "by file name (without `.svg`)" |
| `crates/filemanager/src/app/view/sidebar.rs` | 187 | "as they do in the Tauri app" | drop the clause ("so Up and Down work after a click") |
| `crates/filemanager/src/tools/tarpack/view/errors.rs` | 25 | "The height of a button (`controls.css`)." | "The height of a button." |

The same sweep may find a hit this table misses (layout L2/L3 may have
moved lines): treat it by the same rule and name it in the PR.

### The test ledger (`docs/gpui-test-ledger.md`)

Section `styles/tokens.test.ts`, rows ~135–139. Four rows name
`theme::tests::tokens_match_tokens_css` and are `done`. Settle each:

| Case | New test | Status |
|---|---|---|
| dark hooks define identical values | `dropped: one dark set (tokens::DARK) and no CSS hooks; apply_sets_every_slot applies it` | dropped |
| %s defines the overlay shadow | `dropped: the overlay shadow is gpui-component's fixed one (D12); tokens.rs has no shadow token since U15` | dropped |
| %s defines --scrim | `theme::tokens::tests::alphas_are_fractions` (scrim and drop-overlay alpha, both themes) and `theme::tests::apply_sets_every_slot` (the `overlay` slot) | done |
| type-size tokens exist on :root | `theme::tests::design_md_matches_tokens` (type sizes, families, line height, spacing, radius) and `theme::tokens::tests::scales_strictly_increase` | done |

Follow the ledger's existing style for `dropped` rows (the reason in the
New test column, as `dropped: <reason>`). Do not change the section's
heading count or any other section's rows.

## Files

Edit:
- `crates/fm-ui/src/theme/tests.rs`: delete `tokens_match_tokens_css` and
  the helpers only it used (`block`, `rgba`, `shadow_alpha`, `check`, and
  `Colors` from the `use` if nothing else needs it); keep `hex`, `px`,
  `rem`, `close`, `read_text`, `manifest`, `front_matter_section`; extend
  `design_md_matches_tokens`; add a nested front-matter reader.
- `crates/fm-ui/src/theme/tokens.rs`: the comments above; remove
  `shadow_overlay_alpha`; add `#[cfg(test)] mod tests` at the bottom.
- `crates/fm-ui/src/theme/mod.rs`, `crates/fm-ui/src/widgets/{mod.rs,
  input.rs,button.rs,text.rs,dialog.rs,icon.rs}`, `crates/fm-ui/src/assets.rs`,
  `crates/filemanager/src/app/view/sidebar.rs`,
  `crates/filemanager/src/tools/tarpack/view/errors.rs`: comments only.
- `docs/gpui-test-ledger.md`: the four rows above, nothing else.

Do not touch: `DESIGN.md`, `PRODUCT.md` (the ui-designer's), fm-ui's
non-visual modules (`platform/`, `jobs.rs`, `probe.rs`, `path.rs`, and
`crates/fm-ui/src/text.rs`), models, the tools' `text.rs` files (the
widget file `widgets/text.rs` is in scope, comments only),
`crates/fm-shoot`, `CLAUDE.md`,
`docs/plans/`. No rendering change: no token value, slot or widget
behaviour changes.

## What to build

1. **Checks inside `tokens.rs`** (`#[cfg(test)] mod tests`, so they run as
   `theme::tokens::tests::*`):
   - `scales_strictly_increase`: `[SPACE_1, …, SPACE_6]` and
     `[FONT_SIZE_SM, FONT_SIZE_MD, FONT_SIZE_LG, FONT_SIZE_XL]` each
     strictly increase (check adjacent pairs, naming the failing pair);
   - `alphas_are_fractions`: for `("light", LIGHT)` and `("dark", DARK)`,
     `scrim_alpha` and `drop_overlay.1` are in (0, 1];
   - `fonts_are_the_system_fonts`: `FONT_UI == "Segoe UI"`, `FONT_MONO ==
     ["Cascadia Mono", "Consolas"]` (the system fonts; nothing is
     embedded), `REM` is 16 and `LINE_HEIGHT` is 1.4.

   Write them over arrays and loops, not `assert!` on a bare constant
   expression: clippy's `assertions_on_constants` can fire on the latter.
   Compare floats with a tolerance (`clippy::float_cmp` is pedantic). If
   clippy still objects, restructure; do not `allow` it.
2. **`design_md_matches_tokens`**, extended. Move its body into
   `fn check_design_md(md: &str)`, which the test calls with the real
   `DESIGN.md`. Add a reader for a group
   inside a front-matter section (`typography` → `title` → `fontSize` …;
   two-space and four-space indents, quoted or bare values; `\r\n` already
   normalised by `read_text`). A missing group or key **fails** with its
   name; it never skips. For each `(group, size token)` in `title` XL,
   `heading` LG, `body` MD, `small` SM, `mono` MD:
   - `fontSize` (`"<n>rem"`) equals the token (with `close`);
   - `lineHeight` equals `LINE_HEIGHT`;
   - `fontFamily` split on `,` and trimmed equals `[FONT_UI]` for
     `title`, `heading`, `body`, `small`, and `FONT_MONO` for `mono`.

   Keep the `colors`, `rounded` and `spacing` checks as they are. Font
   weights have no token and are not checked.

   Two negative tests keep it from passing vacuously, both over the real
   `DESIGN.md` text altered in memory (the file is never written):
   - `design_md_check_fails_on_a_wrong_size`: `heading`'s `fontSize`
     replaced by `"1.1rem"`; `#[should_panic(expected = "heading")]`;
   - `design_md_check_fails_on_a_missing_group`: the `small` group
     removed; `#[should_panic(expected = "small")]`.

   Make the assertion messages name the group so those `expected`
   strings match.
3. **`crlf_checkouts_parse_the_same`** also compares the `typography`
   group reads of the LF and CRLF texts.
4. **Comments** per the table; **ledger** per its table.
5. `contrast_pairs_meet_4_5`, `over_composites_like_a_browser`,
   `apply_sets_every_slot`, `override_wins_over_appearance`,
   `appearance_change_reapplies`, `init_twice_registers_one_observer` stay
   as they are.

## Skill

No `/impeccable` command: nothing visible changes (no token value, slot or
widget behaviour). Do not run `critique` or `polish`. The visual system's
description is the ui-designer's `/impeccable document` pass (D1), already
landed.

## Acceptance criteria

- `tokens_match_tokens_css` and its helpers are gone;
  `grep -rn "tokens_match_tokens_css\|shadow_overlay_alpha" crates docs/gpui-test-ledger.md`
  prints nothing.
- `cargo test -p fm-ui theme::` passes and runs the three new
  `theme::tokens::tests` and the extended `design_md_matches_tokens`. No
  test in `theme::` can pass vacuously: the two `design_md_check_fails_*`
  tests pass (they prove the check bites), and the PR shows each
  `tokens::tests` check failing on one temporary edit, then reverted:
  `FONT_SIZE_LG = 0.8`; `DARK.scrim_alpha = 1.5`; `FONT_MONO` reordered.
- `grep -rnE "tokens\.css|controls\.css|base\.css|icons\.tsx|React|Tauri|apps/desktop|--(space|radius|font|scrim|drop|shadow)" crates/fm-ui/src crates/filemanager/src/app/view crates/filemanager/src/tools/*/view crates/fm-shoot/src/scenarios`
  prints only past-tense history lines (at most the `tokens.rs`,
  `widgets/mod.rs` and `assets.rs` headers), each quoted in the PR.
- The four ledger rows read as in the table above. A scan of the whole
  ledger (every backticked `a::b::name` in the New test column has a
  `fn name` somewhere under `crates/`) finds no `theme::` or `widgets::`
  name that does not exist; any other dangling name it finds is listed in
  the PR for the planner, not fixed here.
- No rendering change: `apply_sets_every_slot` and
  `contrast_pairs_meet_4_5` pass unchanged; the view tests of every tool
  pass unchanged. Every interactive element stays keyboard reachable and
  labelled (nothing interactive is touched).
- `cargo fmt --all --check`; clippy pedantic `-D warnings` both ways the
  workspace is split.

## Tests proving completion

```sh
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo test -p fm-ui theme::
cargo test --workspace --exclude fm-shoot
cargo test -p fm-shoot
```

Named: `theme::tokens::tests::scales_strictly_increase`,
`theme::tokens::tests::alphas_are_fractions`,
`theme::tokens::tests::fonts_are_the_system_fonts`,
`theme::tests::design_md_matches_tokens` (extended),
`theme::tests::design_md_check_fails_on_a_wrong_size`,
`theme::tests::design_md_check_fails_on_a_missing_group`,
`theme::tests::crlf_checkouts_parse_the_same` (extended).

Nothing here needs Windows.

## States covered

None rendered: the task changes tests, comments and one unused token
field. Light and dark are both covered by the token checks (every check
runs over `LIGHT` and `DARK`).

## Out of scope

- `DESIGN.md` and `PRODUCT.md` (the ui-designer's pass, D1).
- Any token value, new token, or a weight token for the type scale.
- `CLAUDE.md`, the invariants and the roles (gpui-migration M10).
- Comments in backend-owned files (models, `text.rs`, `platform/`,
  `jobs.rs`); if the sweep finds one, list it in the PR for the planner.
- The scenario-tag fixes in `crates/fm-shoot/src/scenarios/` (another
  task).
