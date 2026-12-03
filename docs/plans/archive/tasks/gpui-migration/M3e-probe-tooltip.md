# M3e — The probe records a tagged element's tooltip; the key-label source check reads wrapped calls and the shared widgets

Status: done (archived). Previous status: approved (2026-12-03, human) (written 2026-12-03 by the planner for the
ui-designer's request R9 and the reviewer's notes 2 and 3 on U13, 317114a)
Project: gpui-migration   Depends on: layout L3 (landed: `crates/fm-ui`
exists with `probe.rs`), M3d and U13 (landed: `fm_ui::text`'s key-cap
helpers; `crates/filemanager/tests/key_labels.rs`)

## Goal

Add `fm_ui::probe::tooltip(name)` and a way for a widget to record its
tooltip text under its tag, so that view tests can read a tagged button's
rendered tooltip. Make the key-label source check catch wrapped and
`format!` forms, and make it scan `crates/fm-ui/src/widgets/`.

## Context

Layout: the app is `crates/filemanager` (lib `fm_app`). The shared UI is
`crates/fm-ui` (lib `fm_ui`), and its feature `test-support` turns on
probe recording. The harness is `crates/fm-shoot`. Commands:
`cargo fmt --all --check`, `cargo clippy --workspace --exclude fm-shoot
--all-targets -- -D warnings`, `cargo clippy -p fm-shoot --all-targets --
-D warnings`, and `cargo test --workspace`, which includes the harness's
tests. Clippy runs `pedantic` with `-D warnings`. Silence a finding only
with a scoped `#[expect(clippy::<lint>, reason = "...")]`.

### Part 1: `fm_ui::probe::tooltip` (request R9)

**Why.** A later UI task, dbmanager U12, adds view tests. Each one renders
a real tool view, reads each shortcut button's tooltip through the
button's probe tag, and compares it with
`fm_ui::text::shortcut_tooltip(tip, &key_hint(X_KEYS))`. That test proves
each view passes the right `*_KEYS` constant to the right button. Today
nothing proves it: `tarpack::view::tests::tooltips_use_text_keys` tests
only the helper.

**What the probe does today** (`crates/fm-ui/src/probe.rs`; read its
module doc).
- `.tag("name")` (the blanket `Tag` trait) wraps the element in
  `imp::Tagged` in test and `test-support` builds. In other builds it is a
  pass-through.
- At prepaint, `Tagged` records:
  - the bounds, in `BOUNDS`;
  - the label that the inner element's `write_a11y_info` writes, in
    `LABELS`.
- Each record is stamped with the current frame. `bounds(name)` and
  `a11y_label(name)` return a value only if its stamp is the latest frame
  (`begin_frame`). `reset()` clears everything.

**Why the probe cannot see a button's tooltip.** `fm_ui::widgets::button`
(`FmButton`) is a `RenderOnce` component with `#[derive(IntoElement)]`:
- `.tag` wraps the component element, which writes no accessibility info,
  so `a11y_label` is `None`;
- the tooltip lives on the gpui-component `Button` that the component
  renders inside, which `Tagged` never sees.

`FmButton::tooltip_text()` already returns the full text, shortcut
included. `MenuButton` (`widgets/menu_button.rs`) builds its trigger with
`button(..)` and `.shortcut(keys)`, then tags its own wrapper `div` with
its id. Only the widget knows its tooltip text, so the widget must hand
the text to the probe.

**Mechanism (planner decision).** This task adds the probe side. The
widget side is a UI task the ui-designer writes (see "Files").
- A constructor that tags an element and records a tooltip text with it.
  It is public, and exists in every build so that widgets call it without
  `cfg`:

  ```rust
  /// `element` tagged `name`, recording `tooltip` with it (test and
  /// `test-support` builds); `element` unchanged otherwise.
  pub fn tag_with_tooltip<E: IntoElement>(
      element: E,
      name: impl Into<SharedString>,
      tooltip: Option<SharedString>,
  ) -> /* Tagged<E::Element> in test/test-support builds, E::Element otherwise */
  ```

  Its return types per `cfg` mirror `Tag::tag`'s.
- `Tagged` gains a `tooltip: Option<SharedString>` field. `Tag::tag` keeps
  setting it to `None`. At prepaint, when it is `Some`, `Tagged` records it
  in a new `TOOLTIPS` thread-local with the frame stamp, beside `BOUNDS`
  and `LABELS`.
- `pub fn tooltip(name: &str) -> Option<String>` (test and `test-support`
  builds only, `#[must_use]`) returns the text tagged `name` recorded in
  the latest frame. It returns `None` when the element was not drawn in
  that frame, has no tooltip, or was tagged with the plain `.tag`.
- `reset()` also clears `TOOLTIPS`.
- Document it in the module doc's rules: "a widget that has a tooltip
  records it with `tag_with_tooltip`; `tooltip(name)` reads it under the
  same latest-frame rule."
- Rejected: a "current tag" stack that a button's `render` writes to. A
  tagged container would take the tooltip of the first button inside it.
  Also rejected: reading the gpui-component `Button`'s `aria_description`.
  `Tagged` sees only the outer component element, and that would tie the
  probe to gpui-component internals.

**What the UI task then does (not here).** `FmButton` gains an inherent
`tag(self, name)`, which is found before the blanket trait method, so
views keep writing `.tag("x")`. It calls
`fm_ui::probe::tag_with_tooltip(self, name, tooltip_text)`. `MenuButton`
tags its wrapper through `tag_with_tooltip` with its trigger's
`tooltip_text()`. That task's tests are R9's acceptance:
- a tagged button with `.shortcut(..)` returns the text `tooltip_text()`
  gives;
- so does one with `.tooltip(..)` and `.shortcut(..)`;
- an untagged or undrawn button returns `None`.

The UI task runs after this one and before dbmanager U12.

### Part 2: the key-label source check (the reviewer's notes 2 and 3 on U13)

`crates/filemanager/tests/key_labels.rs`, `views_take_key_labels_from_text`:
- reads every `.rs` file except `tests.rs` under
  `crates/filemanager/src/app/view/` and each
  `crates/filemanager/src/tools/*/view/`;
- stops reading a file at its first line that starts with `#[cfg(test)]`;
- fails on any line containing `.shortcut("`, `keys: vec![vec!["` or
  `keys: &[&["`.

It has two holes:
- **Note 2.** Only single-line forms are caught. `rustfmt` turns a long
  `.shortcut(` call into `.shortcut(\n    "Ctrl+O",\n)`, which passes, and
  so does `.shortcut(format!(..))`.
- **Note 3.** `crates/fm-ui/src/widgets/` is not scanned. Nothing there
  uses a key literal today. Widgets take their keys from the caller, and
  `fm_ui::text` holds the helpers.

**The fix.**
- A pure function `fn inline_key_names(source: &str) -> Vec<usize>`. It
  returns the 1-based line numbers where a forbidden form starts, in the
  text before the first `#[cfg(test)]` line.
  - Matching ignores whitespace: remove every whitespace character, and
    keep, for each remaining character, the line it came from.
  - The forbidden forms, written without whitespace: `.shortcut("`,
    `.shortcut(format!(`, `.shortcut(SharedString::from("`,
    `keys:vec![vec!["`, `keys:&[&["`.
- Unit tests of that function, in the same file:
  - **Wrapped forms are found.** It finds `.shortcut(\n    "Ctrl+O",\n)`,
    `.shortcut(format!("{}", k))` and a `keys: &[\n &["Ctrl", "O"]]` table,
    each at the line where it starts.
  - **Correct code is not flagged.** It finds nothing in
    `.shortcut(fm_ui::text::key_hint(text::OPEN_KEYS))`, nor in a wrapped
    version of that call.
  - **Test modules are skipped.** It ignores matches after a
    `#[cfg(test)]` line.
- The test scans one more root, `crates/fm-ui/src/widgets/`, reached from
  `env!("CARGO_MANIFEST_DIR")` as `../fm-ui/src/widgets`, with the same
  `tests.rs` exclusion and `#[cfg(test)]` cut.
  - Keep the guard that fails when no view files are found, and add one per
    root: each root must yield at least one file, so a moved directory
    fails loudly.
  - Its failure message lists `path:line` for each match.
- If the widened check finds a match in today's code, do not change view
  or widget code. Those files belong to the ui-implementer. Stop and
  report the match.

## Files

Edit:
- `crates/fm-ui/src/probe.rs`: `TOOLTIPS`, the `Tagged` field,
  `tag_with_tooltip`, `tooltip`, `reset`, the module doc, and tests.
- `crates/filemanager/tests/key_labels.rs`.
- `CLAUDE.md`: the `src/probe.rs` line under Layout. It says `.tag` records
  bounds; add "and `tag_with_tooltip` a widget's tooltip text
  (`probe::tooltip`)".

Do not touch: `crates/fm-ui/src/widgets/**`, `theme/`, any `view/`
directory, and `crates/fm-shoot/src/scenarios/`. These belong to the
ui-implementer, and the widget side is the UI task. Also leave the
`.shortcut` call sites, `docs/plans/`, and `fm_ui::text`.

## Acceptance criteria

- `fm_ui::probe::tag_with_tooltip` compiles in every build. In a build
  without `test` or `test-support`, it returns the element unchanged, and
  `cargo build --release -p filemanager` still builds. The release graph
  check is unchanged: `cargo tree -p filemanager -e features,normal,build
  --target x86_64-pc-windows-msvc -i fm-ui` shows no `test-support`.
- `fm_ui::probe::tooltip` exists only in test and `test-support` builds.
  It follows the latest-frame rule, and `reset` clears it.
- Probe tests, in `probe.rs`'s `tests`, using the existing `Frame` pattern
  with a `div` tagged through `tag_with_tooltip`:
  - `tooltip_of_drawn_tag_resolves`: `tooltip("tipped")` is the recorded
    text;
  - `tooltip_of_undrawn_tag_does_not_resolve`: after a frame without the
    element, it is `None`;
  - `plain_tag_has_no_tooltip`: `.tag("box")` gives `tooltip("box") ==
    None`, while `bounds("box")` is `Some`;
  - `reset_forgets_tooltips`;
  - `tag_with_none_records_bounds_only`.
- `key_labels.rs`: the unit tests above pass;
  `views_take_key_labels_from_text` passes on today's tree with the widgets
  root added; each root yields at least one file.
- `bounds` and `a11y_label` behave as before, and the existing probe,
  harness and view tests pass unchanged.
- fmt, both clippy runs and `cargo test --workspace` pass.

## Tests proving completion

```sh
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo test -p fm-ui probe
cargo test -p filemanager --test key_labels
cargo test --workspace
cargo build --release -p filemanager   # tag_with_tooltip's pass-through compiles
```

## Out of scope

- The widget side: `FmButton`'s inherent `tag`, and `MenuButton`'s
  wrapper. That is the ui-designer's UI task, which runs after this one.
- The view tests that compare tooltips with `*_KEYS` (dbmanager U12).
- Fixing any inline key name the widened check finds (report it instead).

## Risks

- **Method shadowing.** The UI task relies on an inherent `tag` on
  `FmButton` winning over the blanket `Tag::tag`. That holds only while
  the receiver's type is `FmButton`; after `.into_any_element()` the
  trait method is used and `tooltip` is `None`. dbmanager U12's tests then
  fail loudly; they do not pass silently. Nothing here depends on it.
- **The release exe.** `tag_with_tooltip`'s pass-through must add no code
  path in release. The `cfg` split mirrors `Tag::tag`, and the release
  build in "Tests proving completion" checks that it compiles.
- **False positives in the widened check.** Widgets' own tests use key
  literals, for example `button.rs`'s `shortcut_is_appended_to_the_tooltip`
  uses `.shortcut("Ctrl+O")`. They sit after `#[cfg(test)]` or in
  `tests.rs`, which the check skips. If a widget keeps a test module
  elsewhere in the file, report it; do not edit the widget.
