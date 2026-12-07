# M28 — The probe records explicit accessible names; the shell's test probes cover every tool

Status: done (archived). Previous status: approved 2026-12-04 (user, AskUserQuestion: "Approve all (Recommended)"); reviewed and landed (d60f866).
Project: gpui-migration (explanatory tooltips follow-up)   Depends on:
gpui-migration M27 (landed, 392b095). **Followed at once by gpui-migration
U21, in the same branch and PR, reviewed together** (see "Known breakage").
May run beside dbmanager M26 (disjoint files).

## Goal

Two test-support changes: (1) `fm_ui::probe` can record an element's
accessible name given explicitly, under its tag (`a11y_label`) and on its
control record (`controls()`), so a widget that cannot expose its name
through `write_a11y_info` (every `FmButton`) can still be checked; (2)
`app::shell::test_support::probes()` builds one probe state per tool in the
registry, so shell tests see all four tools, the Database Manager included.

## Context

### The decisions (the user, 2026-12-04, AskUserQuestion: "Fix both (Recommended)")

- **Q17.** The shell tests' `probes()` builds one state per registry slot
  (all four tools), and the shell's sidebar tooltip test then covers the
  Database Manager's item too.
- **Q18.** The fm-ui probe also records `FmButton` accessible names, so
  `a11y_label` works for button tags; tests then assert icon-only buttons'
  accessible names from drawn elements (the Database Manager's pager
  `db-page-prev` / `db-page-next`, the Tar Packager's result and drop
  Dismiss).

This task is the backend half of both. The widget half (`FmButton` passing
its name to the probe) and the view tests are gpui-migration U21 (the
ui-implementer owns `crates/fm-ui/src/widgets/` and every `view/`).

### Why `a11y_label` is `None` for an `FmButton` tag today

`crates/fm-ui/src/probe.rs`: `Tagged::prepaint` builds an
`accesskit::Node`, calls `self.inner.write_a11y_info(&mut node)` and records
`node.label()` into `LABELS`. `FmButton` (`crates/fm-ui/src/widgets/button.rs`)
is a `RenderOnce` component; its element (gpui's component wrapper) keeps
gpui-pre 0.3.12's default `Element::write_a11y_info`, which writes nothing
(the name is set on the inner gpui-component `Button` through
`.accessibility_label(..)`, which `Tagged` never sees). So no label is
recorded. `FmButton::tag` calls `probe::tag_with_tooltip(self, name,
tooltip)`; `impl RenderOnce for FmButton` calls
`probe::record_control(self.into_button(cx), id, tooltip)`.
`FmButton::name()` returns the accessible name (`accessible_name`, else the
label).

### The probe API to add (`crates/fm-ui/src/probe.rs` only)

All recording stays test and `test-support` only; release builds get
pass-through functions with the same signatures (as `tag_with_tooltip` and
`record_control` have today).

1. `Control` gains `pub accessible_name: Option<String>`.
2. `pub fn record_named_control<E: IntoElement>(element: E, id: impl
   Into<SharedString>, tooltip: Option<SharedString>, accessible_name:
   Option<SharedString>)` → `Recorded<E::Element>` (release: `E::Element`,
   unchanged). It records the control as `record_control` does, with
   `accessible_name`. `record_control(element, id, tooltip)` keeps its
   signature and becomes `record_named_control(element, id, tooltip, None)`
   (so every existing caller compiles unchanged and records `None`).
3. `pub fn tag_named<E: IntoElement>(element: E, name: impl
   Into<SharedString>, tooltip: Option<SharedString>, accessible_name:
   Option<SharedString>)` → `Tagged<E::Element>` (release: `E::Element`).
   When `accessible_name` is `Some`, `Tagged::prepaint` records it into
   `LABELS` under the tag (same frame stamp as the bounds), instead of the
   label read from the inner element; when `None`, it behaves exactly as
   today (asks the inner element). `tag_with_tooltip(element, name,
   tooltip)` keeps its signature and becomes `tag_named(element, name,
   tooltip, None)`. `Tag::tag` is unchanged.
4. `a11y_label(name)` keeps its signature and latest-frame rule; its doc says
   it returns the explicit name of a `tag_named` element, else what the
   element wrote.
5. The module doc gains one bullet: a widget whose element cannot write its
   accessible name (a `RenderOnce` component) passes it with `tag_named` /
   `record_named_control`.

No other public item changes. Do not touch `crates/fm-ui/src/widgets/`.

### The shell's probes (`crates/filemanager/src/app/shell.rs`, `test_support`)

Today `probes()` (about line 388) makes `(0..3)` states and `zip`s them with
`tools::build(window, cx)`, which returns four slots in `ToolId::ALL` order
(Pipeline, Tarpack, Schedule, Dbmanager); `zip` silently drops the
Database Manager's slot, so every shell test runs with three tools.

- Make `ToolId::ALL.len()` states (no literal count).
- In the build closure, `assert_eq!` that `tools::build` returned exactly
  as many slots as states, and that their ids are `ToolId::ALL` in order,
  with a message naming the mismatch, so a registry change cannot drop a
  slot silently again.
- The doc comment says the states come back in `ToolId::ALL` order
  (Pipeline, Tarpack, Schedule, Dbmanager).

### Known breakage this task leaves for U21 (do not fix it here)

With four slots, the sidebar's wrap-around and End key reach the Database
Manager. At least these view tests in
`crates/filemanager/src/app/view/tests.rs` (the ui-implementer's file)
assume three tools and fail: `nav_keys_move_wrap_and_select` (Up from the
first, and End, expect Schedule) and `only_the_current_item_is_a_tab_stop`
(Down from Schedule expects Pipeline). Do **not** edit `app/view/`. Run the
whole suite, and report in your hand-off the exact list of tests that fail,
each with its assertion, and confirm that every one is in
`crates/filemanager/src/app/view/tests.rs` and fails only because a fourth
tool is now listed. Any failure elsewhere (`app/shell.rs`, `app/guard.rs`,
the tools, fm-shoot) is yours to fix. The orchestrator runs gpui-migration
U21 next on the same branch; the reviewer reviews M28 and U21 together and
they merge together.

### Binding rules (from `CLAUDE.md`, restated)

- The release exe never contains `test-support` code: the new functions
  record only under `#[cfg(any(test, feature = "test-support"))]`, with
  pass-through twins otherwise; `cargo build --release -p filemanager` is
  unaffected.
- `fm-ui` depends on no domain crate but `fm-core`; nothing new is added.
- `cargo fmt` clean; clippy `pedantic`, `-D warnings`; no crate-wide
  `allow`.
- Ownership: `crates/fm-ui/src/probe.rs`, `crates/filemanager/src/app/shell.rs`
  and `CLAUDE.md` are yours; `crates/fm-ui/src/widgets/`,
  `crates/filemanager/src/app/view/` and `crates/filemanager/src/tools/*/view/`
  are not.

## Files

Edit:

- `crates/fm-ui/src/probe.rs` — items 1–5 above and their tests (the
  existing `mod tests`).
- `crates/filemanager/src/app/shell.rs` — `test_support::probes` and a test
  in its `mod tests`.
- `CLAUDE.md` — the `src/probe.rs` entry of the Layout tree (about line
  179): after "`record_control` / `controls` list every button drawn in the
  latest frame, with its tooltip" add "and, through `record_named_control`,
  its accessible name; `tag_named` records a tagged widget's accessible
  name for `a11y_label`". Keep the tree's indentation.

Do not touch: `crates/fm-ui/src/widgets/` (U21 wires `FmButton`),
`crates/filemanager/src/app/view/`, any `tools/*/view/`, `fm-shoot`.

## Acceptance criteria

1. `probe::tag_named(div, "n", None, Some("Next page".into()))`, drawn in
   the latest frame, gives `a11y_label("n") == Some("Next page")`; not drawn
   in the latest frame, `None`; after `reset()`, `None`.
2. `tag_named(.., None)` and `tag_with_tooltip` behave exactly as before
   (the existing tag and tooltip tests pass unedited).
3. `record_named_control(.., Some(name))` yields a `controls()` entry whose
   `accessible_name` is `Some(name)`; `record_control` yields `None`; ids,
   tooltips, order and the one-draw rule are unchanged (the existing
   control tests pass, adjusted only where they build a `Control` literal).
4. Both new functions exist with the same signatures in release builds and
   record nothing there.
5. `test_support::probes()` returns `ToolId::ALL.len()` states; a shell
   opened with its build lists `ToolId::ALL` in order, and state `i` is
   the hooks of `ToolId::ALL[i]`.
6. `cargo fmt --all --check`,
   `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
   `cargo clippy -p fm-shoot --all-targets -- -D warnings` pass;
   `cargo test --workspace` passes except the `app/view/tests.rs` tests
   named in your hand-off under "Known breakage".

## Tests proving completion

New, in `crates/fm-ui/src/probe.rs` `mod tests` (patterns: the existing
`tooltip_of_drawn_tag_resolves`, `controls_lists_untagged_in_draw_order`):

- `named_tag_records_its_accessible_name` — criterion 1.
- `named_tag_over_a_component_records_the_name` — the inner element is a
  small `RenderOnce` component (writes no label); `a11y_label` is the given
  name. This is the `FmButton` case without depending on `widgets/`.
- `unnamed_tag_asks_the_element` — `tag_named(.., None)` over the same
  component gives `None` (today's behaviour).
- `named_control_records_its_accessible_name` — criterion 3.

New, in `crates/filemanager/src/app/shell.rs` `mod tests`:

- `probes_cover_every_tool` — open with `test_support::probes()`; assert the
  shell's `tools()` ids equal `ToolId::ALL`; for each `i`, set
  `states[i].unsaved`, simulate a close, assert the close request's items
  are `[(ToolId::ALL[i], ..)]`, cancel, clear (criterion 5).

Command: `cargo test -p fm-ui probe` and `cargo test -p filemanager shell`
while iterating, then `cargo test --workspace` (expect only the listed
`app/view/tests.rs` failures).

## Out of scope

- Wiring `FmButton` (or `MenuButton`, the shortcuts help button, the
  sidebar items) to pass its accessible name: gpui-migration U21 does
  `FmButton`; the others are not asked for.
- Any view test, including the three-tool assumptions in
  `app/view/tests.rs`.
- Any accessibility work beyond what tests read (screen-reader support is
  not a requirement).

## Risks

- `Control` gains a field: any code that builds a `Control` literal or
  destructures it exhaustively must follow (only `probe.rs` builds one
  today; `widgets/tests.rs` reads `.tooltip` only).
- A fourth slot in shell tests means the Database Manager's view and model
  are built there too (with `BackendSet::fixtures()`, which `open` sets);
  watch for a test that now waits on its worker or routes a shortcut to it.
- The intermediate state between this task and U21 has failing view tests
  by design; do not merge it alone.
