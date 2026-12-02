# U3c — `FmInput` prefix slot (a leading icon)

Status: done (archived). Previous status: approved (2026-11-29; from the dbmanager U3 review: the search input needs its search icon)
Project: gpui-migration   Depends on: U2 (landed: `widgets/input.rs`). Lands before the dbmanager U3 review follow-up uses it; that follow-up does not wait for it.

## Goal

`FmInput` (`apps/filemanager/src/widgets/input.rs`) gains an optional
prefix: an element drawn inside the field, before the text. The first user
is the Database Manager's list search, which shows the `search` icon. The
icon is already embedded: `assets/icons/search.svg`, which is in the
`icons!` list in `src/assets.rs`.

## Context

- `FmInput` is built with `text_input(&state)` or `text_area(&state)` and
  the builder flags (`mono`, `invalid`, `read_only`, `disabled`,
  `multiline`, `label`). It renders over gpui-component's `Input`.
  gpui-component's `Input` has a `prefix(impl IntoElement)` slot. Use it,
  and do not draw the icon over the field.
- The icon widget is in `widgets/` (U2's `icon`). Use the existing size and
  the `text_muted` colour the other inline icons use. Read `DESIGN.md` for
  the field's padding; the text must not move when no prefix is set.
- A prefix is decorative. It takes no focus, receives no clicks of its own
  (a click on it focuses the field, as a click on the padding does), and
  does not change the field's accessible name. The name stays `label` or
  the placeholder.

## API

```rust
/// An element drawn inside the field before the text (an icon). One-line
/// fields only; a text area ignores it.
#[must_use]
pub fn prefix(mut self, prefix: impl IntoElement) -> Self;
```

If storing an `impl IntoElement` in the builder is awkward, store an
`AnyElement`. Keep `FmInput` `#[derive(IntoElement)]`.

## Files

- Edit: `apps/filemanager/src/widgets/input.rs`, and its tests (wherever
  the widget tests live).
- If `DESIGN.md` documents the input's parts, add one line there.
- Do not touch: tool views (the dbmanager U3 follow-up adopts it), models,
  `crates/`, `docs/plans/`.

## Skill

None; the dbmanager screenshots show it.

## Acceptance criteria

- A one-line field with `.prefix(icon(..))` draws the icon inside the
  border, before the text, vertically centred.
- Without a prefix, the field's layout is unchanged.
- A click on the icon focuses the field.
- The accessible name is unchanged.
- No colour literal outside `theme`; fmt; clippy pedantic `-D warnings`;
  `cargo test --workspace`.

## Tests proving completion

- `prefix_draws_inside_field`: the prefix's tagged bounds are inside the
  field's.
- `prefix_click_focuses_field`.
- `no_prefix_layout_unchanged`: the text origin is the same as before.

## States covered

With and without a prefix; focused, invalid, read-only, disabled.

## Out of scope

A suffix slot, and prefixes on text areas.
