# U5 — Shared theme: a scrollbar thumb one step darker

Status: done (archived). Landed in PR #71 (f728564, squash-merged to main 2026-12-08). Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)") (the user chose to make it now,
2026-12-08). Colours ruled by the ui-designer (H5, 2026-12-08): a derived
thumb colour, as below.
Project: critique-backlog   Depends on: none (no model or copy change)

## Goal

The scrollbar thumb is clearly visible on its track in both themes (at
least 3:1 against the track), without becoming as heavy as text: a colour
derived between `border` and `text_muted`, with the hover at `text_muted`.

## Context

The critique of the final renders (2026-12-08) found the thumb of the
shortcuts popover's scrollbar faint on its track.

`crates/fm-ui/src/theme/mod.rs` maps the app's palette onto
gpui-component's theme slots. Today `scrollbar_thumb` is in the `border`
group, `scrollbar` (the track) in the `surface_sunken` group, and
`scrollbar_thumb_hover` in the `text_muted` group. The palette's steps, in
`crates/fm-ui/src/theme/tokens.rs` (the normative source of `DESIGN.md`), go
`surface_sunken`, `border`, `text_muted`, `text`; there is no step between
`border` and `text_muted`.

The palette already derives values in `theme/mod.rs`. `HOVER_MIX = 0.88`
and `Palette::primary_hover = hsla(t.accent.over(HOVER_MIX, t.text))` are
the precedent. `Rgb::over(self, alpha, under)` in `tokens.rs` composites
and rounds to 8 bits.

**The change (ruled by the ui-designer, H5).**
- A new constant beside `HOVER_MIX` in `theme/mod.rs`:
  `THUMB_MIX: f32 = 0.75`, with a doc comment: how much of `text_muted`
  the scrollbar thumb keeps over the track (`surface_sunken`).
- A new `Palette` field `scrollbar_thumb`, computed once as
  `hsla(t.text_muted.over(THUMB_MIX, t.surface_sunken))`. The values:

  | Theme | `text_muted` | `surface_sunken` (track) | thumb | thumb on track | thumb on `surface` |
  | --- | --- | --- | --- | --- | --- |
  | light | `#5b616b` | `#eef0f2` | `#80858d` | 3.25:1 | 3.71:1 |
  | dark | `#a3a8b1` | `#121316` | `#7f838a` | 4.88:1 | 4.28:1 |

- The gpui-component slots:
  - `scrollbar_thumb` leaves the `border` group and is set to
    `p.scrollbar_thumb`;
  - `scrollbar_thumb_hover` stays in the `text_muted` group, so the hover
    is about 1.6:1 away from the thumb;
  - `scrollbar` (the track) stays `surface_sunken`.

  No other slot changes.
- No token is added to `tokens.rs` and `DESIGN.md`'s front matter does not
  change: this is a derived value, like the button hover fills.
- Every gpui-component scrollbar in the app (the shortcuts popover, the
  object lists, the sheet, the picker) follows, since the slot is shared.
- Why (the ruling): the planner's `text_muted` thumb is as heavy as
  secondary text, and a `text` hover is near-black, both heavier than
  Windows' own scrollbars in a UI that is quiet by rule. A 75% mix clears
  3:1 against the track in both themes and stays a step below
  `text_muted`.

`DESIGN.md` records the change in two places:
- the Colour section's paragraph "Derived values are computed once in
  `theme/mod.rs`: …" gains one sentence: the scrollbar thumb is
  `text_muted` mixed 75% over `surface_sunken` (`#80858d` / `#7f838a`),
  and its hover is `text_muted`;
- the shortcuts popover entry ("with a vertical scrollbar shown whenever
  it scrolls") names the thumb and its hover in the same words.

Rules (`CLAUDE.md`): `crates/fm-ui/src/theme/` is the ui-implementer's;
`DESIGN.md` changes when the tokens or shared components do; `cargo fmt`
clean and clippy pedantic with `-D warnings`.

## Files

Edit: `crates/fm-ui/src/theme/mod.rs`, `crates/fm-ui/src/theme/tests.rs`
(the slot table: take `scrollbar_thumb` out of the `t.border` row and
check it against `p.scrollbar_thumb`; `scrollbar_thumb_hover` stays in
the `t.text_muted` row), `DESIGN.md`.
Do not edit: `tokens.rs`, any widget, any tool.

## Skill

Run `impeccable context` once and read the skill's
`reference/craft-floor.md` before editing. Extend the established world; no
`shape`. Then `/impeccable critique` of `dbmanager-shortcuts` and `tarpack-shortcuts`
(light and, with `--dark`, dark) from the branch's `windows-build` run.

## Acceptance criteria

- In both themes, `cx.theme().scrollbar_thumb` equals
  `text_muted.over(0.75, surface_sunken)`: light `#80858d`, dark
  `#7f838a`. `scrollbar_thumb_hover` equals `text_muted`, and `scrollbar`
  (the track) is unchanged.
- The thumb has at least 3:1 contrast against the track in both themes.
- `DESIGN.md` states the thumb's derivation and the hover's token.
- No other theme slot changes (the slot table test covers every slot).

## Tests proving completion

The theme's slot table test in `crates/fm-ui/src/theme/tests.rs`, updated,
for both themes, and a new `scrollbar_thumb_is_derived_and_visible`. It
asserts the exact hex values above and at least 3:1 against
`surface_sunken` in both themes, using the contrast helper that
`contrast_pairs_meet_4_5` uses. Run: `cargo test -p fm-ui`, then `cargo test --workspace`,
`cargo fmt --all --check`,
`cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`.

## States covered

Thumb at rest and hovered, light and dark.

## Out of scope

The scrollbar's width, its show/hide behaviour, the gutter; the manual
images (refreshed by the project's last task).
