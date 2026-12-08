# U5 — Shared theme: a scrollbar thumb one step darker

Status: proposed, **conditional**. Runs only if the user chooses to make
the change now (the critique ranked it low, "if it gets missed in use"),
and after the ui-designer confirms the colours (H5) or amends this plan.
Project: critique-backlog   Depends on: none (no model or copy change)

## Goal

The scrollbar thumb is clearly visible on its track in both themes: it
moves one step darker on the palette, and its hover one step further.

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

**The change (planner's proposal, H5; the ui-designer rules):** move
`scrollbar_thumb` to the `text_muted` group and `scrollbar_thumb_hover` to
the `text` group, in both themes; no new token. Every gpui-component
scrollbar in the app (the shortcuts popover, the object lists, the sheet,
the picker) follows, since the slot is shared. If the ui-designer prefers a
new token (for example a `scrollbar_thumb` colour between `border` and
`text_muted`), it is added to `tokens.rs` for both themes and this plan is
amended first.

`DESIGN.md` (Colour, and the shortcuts popover entry, which says "with a
vertical scrollbar shown whenever it scrolls") records which tokens the
thumb and its hover use.

Rules (`CLAUDE.md`): `crates/fm-ui/src/theme/` is the ui-implementer's;
`DESIGN.md` changes when the tokens or shared components do; `cargo fmt`
clean and clippy pedantic with `-D warnings`.

## Files

Edit: `crates/fm-ui/src/theme/mod.rs`, `crates/fm-ui/src/theme/tests.rs`
(the slot table: move `scrollbar_thumb` from the `t.border` row to the
`t.text_muted` row and `scrollbar_thumb_hover` to the `t.text` row),
`DESIGN.md`.
Do not edit: `tokens.rs` (unless the ruling adds a token), any widget, any
tool.

## Skill

`/impeccable critique` of `dbmanager-shortcuts` and `tarpack-shortcuts`
(light and, with `--dark`, dark) from the branch's `windows-build` run.

## Acceptance criteria

- In both themes, `cx.theme().scrollbar_thumb` equals the palette's
  `text_muted` and `scrollbar_thumb_hover` its `text`; `scrollbar` (the
  track) is unchanged.
- `DESIGN.md` names the thumb's and the hover's tokens.
- No other theme slot changes (the slot table test covers every slot).

## Tests proving completion

The theme's slot table test in `crates/fm-ui/src/theme/tests.rs`, updated,
for both themes. Run: `cargo test -p fm-ui`, then `cargo test --workspace`,
`cargo fmt --all --check`,
`cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`.

## States covered

Thumb at rest and hovered, light and dark.

## Out of scope

The scrollbar's width, its show/hide behaviour, the gutter; the manual
images (refreshed by the project's last task).
