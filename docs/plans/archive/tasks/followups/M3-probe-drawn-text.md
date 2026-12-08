# M3 — `fm_ui::probe`: record the text a tagged element draws

Status: done (archived). Landed in PR #70 (aa15c37, squash-merged to main 2026-12-08). Previous status: approved 2026-12-07 by the user (AskUserQuestion: "Approve all (Recommended)"; M1 choices: "Yes, as proposed (Recommended)").
Project: followups   Depends on: none

## Goal

View tests can read the text a tagged element drew in the latest frame
(`fm_ui::probe::text(name)`), as they already read its bounds, tooltip and
accessible name.

## Context

`crates/fm-ui/src/probe.rs` records, for elements tagged in test and
`test-support` builds, their bounds (`.tag`, `bounds`), a tooltip
(`tag_with_tooltip`, `tooltip`) and an accessible name (`tag_named`,
`a11y_label`), each stamped with the frame it was recorded in and resolved
only for the latest frame (`begin_frame`), recorded at prepaint in
`imp::Tagged`'s `Element` impl. In other builds every function is a
pass-through that returns the element unchanged, so the release exe carries
none of it. Read the module documentation at the top of `probe.rs` first; it
states the rules this task extends.

Why: three Database Manager view tests (in
`crates/filemanager/src/tools/dbmanager/view/tests/sections.rs`: the Fields
chip's "N edited", the off-page heading, the checklist's link-changes chip)
can only assert that the copy function returns the right string for the
model's counts, not that the label was drawn, because the probe records no
text. A UI task (the ui-implementer's) will switch those views and tests to
this API; this task only provides it.

Rules that bind this task (from `CLAUDE.md`): `probe.rs` is the backend
implementer's file in `crates/fm-ui`; `fm-ui` depends on no domain crate but
`fm-core`; the release exe never contains the `test-support` features (the
new recording exists only under `#[cfg(any(test, feature = "test-support"))]`,
with a pass-through otherwise, exactly like `tag_with_tooltip`);
`cargo fmt` clean and clippy pedantic clean.

### The API

Add, next to `tag_with_tooltip` / `tooltip`:

```rust
/// `element` tagged `name`, recording `text` as the text it draws (test and
/// `test-support` builds); `element` unchanged otherwise. For a widget that
/// draws a string itself (a Tag, a Button): pass the same string you give it.
pub fn tag_with_text<E: IntoElement>(
    element: E,
    name: impl Into<SharedString>,
    text: impl Into<SharedString>,
) -> /* Tagged<E::Element> | E::Element */;

/// An element that draws `text` (as a plain string child, in the text style
/// it inherits) and, in test and `test-support` builds, records it under
/// `name`. The recorded text is the drawn text by construction.
pub fn tagged_text(
    name: impl Into<SharedString>,
    text: impl Into<SharedString>,
) -> impl IntoElement;

/// The text the element tagged `name` recorded in the latest frame (through
/// `tag_with_text` or `tagged_text`), or `None` if it was not drawn, recorded
/// none, or was tagged another way.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn text(name: &str) -> Option<String>;
```

Implementation notes (yours to shape): `imp::Tagged` gains an optional text
alongside `tooltip` and `accessible_name`; a `TEXTS` map like `TOOLTIPS`,
filled at prepaint with the frame stamp, cleared by `reset`. A tag recorded
twice in one frame keeps the last text, as tooltips do. Combining text with a
tooltip or an accessible name is not needed; if the internal constructor
takes all three, the public functions pass `None` for the others.

Update the module documentation: one bullet saying that a tagged element's
drawn text is recorded with `tag_with_text` / `tagged_text` and read with
`text(name)` under the same latest-frame rule. Update the `src/probe.rs`
line in `CLAUDE.md`'s layout to mention `tag_with_text`/`tagged_text` and
`probe::text`.

## Files

Edit: `crates/fm-ui/src/probe.rs` (code, module docs and its `#[cfg(test)]`
tests), `CLAUDE.md` (the one layout line).

Do not edit: `crates/fm-ui/src/widgets/`, `theme/`, any view under
`crates/filemanager/src/**/view/`, `crates/fm-shoot/` (the UI task adopts
the API).

## Acceptance criteria

- In a test build, an element drawn with `tag_with_text(el, "x", "3 edited")`
  in the latest frame gives `probe::text("x") == Some("3 edited")`.
- `tagged_text("y", "Hello")` draws "Hello" and gives
  `probe::text("y") == Some("Hello")`; its bounds also resolve through
  `probe::bounds("y")`.
- A tag not drawn in the latest frame gives `None`; an element tagged with
  plain `.tag` or `tag_with_tooltip` gives `None` from `text`.
- `reset()` forgets recorded texts.
- In a build without `test` or `test-support`, `tag_with_text` returns the
  element unchanged and `tagged_text` is just the string's element; `text`
  does not exist. `cargo build --release -p filemanager` succeeds and the
  CI check that GPUI's `test-support` does not reach the release graph is
  unaffected (no new dependency).
- `cargo fmt --all --check`, both clippy commands of `CLAUDE.md` with
  `-D warnings`, and `cargo test --workspace` pass.

## Tests proving completion

In `probe.rs`'s test module, beside `tag_not_drawn_in_latest_frame_does_not_resolve`:

- `text_recorded_in_latest_frame`
- `tagged_text_draws_and_records`
- `text_not_drawn_in_latest_frame_does_not_resolve`
- `plain_tag_records_no_text`
- `reset_forgets_texts`

Run: `cargo test -p fm-ui probe`, then `cargo test --workspace`.

## Out of scope

- Changing any view to record its text, and rewriting the three
  `sections.rs` tests (the UI task that follows).
- Recording the text of untagged elements, or reading GPUI's shaped text.

## Risks

- Keep the non-test signatures `#[must_use]`-clean and free of unused
  parameter warnings (prefix with `_` as the existing pass-throughs do).
- `tagged_text`'s two cfg variants must return types that let a view use it
  the same way in both builds (`impl IntoElement` in both).
