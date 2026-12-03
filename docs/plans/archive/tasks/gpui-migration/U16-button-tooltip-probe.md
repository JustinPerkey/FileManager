# U16 — Tagged buttons and menu buttons record their tooltip for the probe

Status: done (archived). Previous status: approved (2026-12-03, human) (written 2026-12-03 by the
`ui-designer`. It implements the widget side of the probe contract the human
approved in gpui-migration M3e, as the planner's request asked; it makes no
visual decision. Amended 2026-12-03 with "Theme tests read DESIGN.md at
compile time", a test-only hardening from a reviewer finding; it has no
visual effect, so the approval stands)
Project: gpui-migration   Depends on: layout L3 (the shared UI is
`crates/fm-ui`, lib `fm_ui`; the app is `crates/filemanager`, lib `fm_app`;
the harness is `crates/fm-shoot`), **M3e** (backend:
`fm_ui::probe::tag_with_tooltip` and `fm_ui::probe::tooltip`; **if either
is missing when you start, stop and report**), U13 (landed). Runs before
dbmanager U12, which reads tooltips through this task's widgets.

## Goal

Make a tagged `FmButton` (through its own `tag(self, name)` method) and a
`MenuButton` (its trigger and its rows) record their tooltip text under
their tag, so that `fm_ui::probe::tooltip(name)` returns it, with view tests
that prove it.

## Context

### Why

A later task, dbmanager U12, adds view tests that render a real tool view,
read each shortcut button's tooltip through the button's probe tag, and
compare it with `fm_ui::text::shortcut_tooltip(tip, &key_hint(X_KEYS))`.
That proves each view gives the right `*_KEYS` constant to the right
button. Today the probe cannot read a button's tooltip:

- `FmButton` (`crates/fm-ui/src/widgets/button.rs`) is a `RenderOnce`
  component with `#[derive(IntoElement)]`. `.tag("x")` (the blanket
  `fm_ui::probe::Tag` trait) wraps that component element, which writes no
  accessibility info and holds no tooltip.
- The tooltip lives on the gpui-component `Button` that `into_button`
  builds inside, which the probe's wrapper never sees.
- Only the widget knows its tooltip text: `FmButton::tooltip_text()`
  already returns the whole text, shortcut included ("Shortcut: Ctrl+O",
  "Open a file. Shortcut: Ctrl+O", or the plain tooltip), and
  `into_button` hands that same value to gpui-component's `Button::tooltip`.

So the widget hands its text to the probe when it is tagged.

### What M3e provides (`crates/fm-ui/src/probe.rs`, the implementer's file)

```rust
/// `element` tagged `name`, recording `tooltip` with it (test and
/// `test-support` builds); `element` unchanged otherwise.
pub fn tag_with_tooltip<E: IntoElement>(
    element: E,
    name: impl Into<SharedString>,
    tooltip: Option<SharedString>,
) -> Tagged<E::Element>   // in test and test-support builds
  // -> E::Element         // in every other build (a pass-through)

/// The tooltip text the element tagged `name` recorded in the latest
/// frame; None if it was not drawn in it, has no tooltip, or was tagged
/// with the plain `.tag`. Test and test-support builds only.
#[must_use]
pub fn tooltip(name: &str) -> Option<String>
```

- `tag_with_tooltip` exists in every build, so widgets call it without
  `cfg`. In test and `test-support` builds it records the bounds exactly as
  `.tag` does (so `fm_ui::probe::bounds(name)` resolves as before) and,
  when `tooltip` is `Some`, the text.
- `tooltip` follows the same latest-frame rule as `bounds` and
  `a11y_label`: a value resolves only if its element was laid out after the
  latest `fm_ui::probe::begin_frame()`. `fm_ui::probe::reset()` clears it.
- The existing `Tag::tag` is unchanged and records no tooltip.

Do not edit `probe.rs`. If its API differs from the above, stop and report.

### The widget side (this task; decided here)

**`FmButton` gets an inherent `tag`.** An inherent method is found before
the blanket trait method when the receiver is an `FmButton` by value, so
every view keeps writing `button(..)….tag("x")` and starts recording the
tooltip with no change at its call site. Its return type is exactly
`Tag::tag`'s, per `cfg`, so no caller sees a type change:

```rust
/// Names the button for the harness and tests, recording its tooltip text
/// (`tooltip_text()`) with the tag in test and `test-support` builds, so
/// `fm_ui::probe::tooltip(name)` reads it. Shadows the blanket `Tag::tag`;
/// call it on the `FmButton` itself (after `.into_any_element()` the
/// trait's `tag` applies and no tooltip is recorded). Last in the chain.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn tag(self, name: impl Into<SharedString>) -> crate::probe::Tagged<<Self as IntoElement>::Element> {
    let tooltip = self.tooltip_text();          // before `self` moves
    crate::probe::tag_with_tooltip(self, name, tooltip)
}

/// The button, unchanged (tags are recorded only in test and harness builds).
#[cfg(not(any(test, feature = "test-support")))]
#[must_use]
pub fn tag(self, name: impl Into<SharedString>) -> <Self as IntoElement>::Element {
    crate::probe::tag_with_tooltip(self, name, None)
}
```

The bodies are the specification; formatting and doc wording are yours.
The release variant passes `None`, so it builds no text.

**`MenuButton`** (`crates/fm-ui/src/widgets/menu_button.rs`):

- The trigger. `render` builds `trigger` with `button(..)`, sets
  `.shortcut(keys)` when it has one, then calls `trigger.into_button(cx)`.
  Take `let tooltip = trigger.tooltip_text();` before `into_button`. Then
  the wrapper `div()` that ends with `.debug_selector(..).tag(id.to_string())`
  becomes `crate::probe::tag_with_tooltip(<that div without .tag>,
  id.to_string(), tooltip)`, then `.into_any_element()` as now. The tag
  name stays `id` ("recent" for `MenuButton::new("recent", ..)`), so
  `tooltip("recent")` is "Shortcut: <keys>" for a menu button with
  `.shortcut(keys)`, and `None` without one.
- The rows. `row(..)` tags each row `<id>-item-<n>`, and a row with
  `MenuItem::tooltip` shows it (`tooltip_view`). Replace its final
  `.tag(name.to_string())` with `crate::probe::tag_with_tooltip(<the
  row>, name.to_string(), item.tooltip.clone())`, so a row's tooltip is
  readable too (the probe's rule: a widget that has a tooltip records it).
- If `menu_button.rs` then no longer calls `.tag`, remove its
  `use crate::probe::Tag as _;` (clippy `-D warnings` fails on an unused
  import).

**Nothing else changes.** The tooltip text, what gpui-component shows,
focus, Tab order, labels, the release build's behaviour, and every
existing `bounds` and `a11y_label` result stay as they are.

- `dialog.rs` tags its Cancel and Confirm `FmButton`s; they now go
  through the inherent `tag`. They have no tooltip, so `tooltip(..)` is
  `None` for them and their bounds resolve as before.
- `ShortcutsHelp`'s trigger has no tooltip; leave it.
- No other widget both tags and has a tooltip today (`MiddlePath` and
  `FmSelect` have tooltips but no tag).

**Unused imports.** A file under `crates/filemanager/src/app/view/` or
`crates/filemanager/src/tools/*/view/` that imports `fm_ui::probe::Tag`
only to tag `FmButton`s now has an unused import, which clippy
`-D warnings` reports. Remove exactly that import line in each such file
and change nothing else there. If a view calls `.tag` on a button after
`.into_any_element()` (or on anything other than the `FmButton` value),
leave it as it is and list it in your report: dbmanager U12 needs the
tag on the `FmButton` itself.

### Theme tests read DESIGN.md at compile time (separate item)

This is unrelated to tooltips; it rides in this task because it is in your
path (`crates/fm-ui/src/theme/tests.rs`) and is small.

**The failure.** `crates/fm-ui/src/theme/tests.rs` reads `DESIGN.md` at run
time, through `manifest().join("../../DESIGN.md")` (`manifest()` is
`PathBuf::from(env!("CARGO_MANIFEST_DIR"))`, `read_text` reads and turns
`\r\n` into `\n`). `CARGO_MANIFEST_DIR` is fixed when the test binary is
compiled. A test binary built in a git worktree that shared the target
directory keeps that worktree's path; once the worktree is removed, cargo
sees no changed input of `fm-ui` (it embeds no file outside its folder), does
not rebuild, and four tests fail with ENOENT: `design_md_matches_tokens`,
`crlf_checkouts_parse_the_same`, `design_md_check_fails_on_a_wrong_size`
and `design_md_check_fails_on_a_missing_group`.

**The fix.** Read the file at compile time, so its path is in the test
binary's dep-info and cargo rebuilds when the file moves or changes:

```rust
/// DESIGN.md, embedded when the tests compile (so cargo rebuilds them when it
/// changes or moves), with `\r\n` read as `\n`: a Windows checkout may
/// convert line endings, and the parsers below split on `\n`.
fn design_md() -> String {
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../DESIGN.md"))
        .replace("\r\n", "\n")
}
```

- The four tests above take their text from `design_md()` instead of
  `read_text(&manifest().join("../../DESIGN.md"))`. No test reads
  `DESIGN.md` from disk any more.
- `crlf_checkouts_parse_the_same` keeps its round trip: it writes
  `design_md()` with `\n` turned into `\r\n` into its `tempfile` dir, checks
  the file starts with `"---\r\n"`, reads it back with `read_text`, and
  compares as now. `read_text` stays for that read.
- `design_md_check_fails_on_a_wrong_size` and
  `design_md_check_fails_on_a_missing_group` keep their `#[should_panic]`
  messages ("typography heading fontSize", "typography has no group small")
  and their edits of the text; only the source of the text changes.
- Remove `manifest()` (and the `PathBuf` import) if nothing else uses it;
  clippy `-D warnings` fails on dead code.
- Change nothing else in the file: `check_design_md`, the parsers and the
  other theme tests stay as they are. No change to `DESIGN.md`, `tokens.rs`
  or `theme/mod.rs`.

### Rules that bind this task

- Keyboard operation and labels are requirements: every button stays
  keyboard reachable and labelled, and tooltips keep naming the shortcut.
  This task changes none of that, and the existing widget tests prove it.
- Key names in non-test code come from `text.rs` constants. The source
  check `crates/filemanager/tests/key_labels.rs` scans
  `crates/fm-ui/src/widgets/` (after M3e) and skips `tests.rs` and
  anything after a `#[cfg(test)]` line. Put the key literals of the new
  tests ("Ctrl+S" …) in `crates/fm-ui/src/widgets/tests.rs` only.
- `test-support` never reaches the release exe. The new `tag` uses the
  same `cfg` split as `Tag::tag`; `cargo build --release -p filemanager`
  must still build.
- fmt; clippy `pedantic` with `-D warnings` (silence only with a scoped
  `#[expect(clippy::<lint>, reason = "...")]`).

## Files

Edit:

- `crates/fm-ui/src/widgets/button.rs`: the inherent `tag` (both `cfg`
  variants), and one line in the module doc saying a tagged button
  records its tooltip for `fm_ui::probe::tooltip`.
- `crates/fm-ui/src/widgets/menu_button.rs`: the trigger wrapper and the
  rows through `tag_with_tooltip`; the `Tag` import if it becomes unused.
- `crates/fm-ui/src/widgets/tests.rs`: the tests below.
- `crates/fm-ui/src/theme/tests.rs`: `DESIGN.md` read at compile time
  (see "Theme tests read DESIGN.md at compile time"); nothing else in it.
- Only if clippy reports it: the unused `Tag` import line in view files
  under `crates/filemanager/src/app/view/` and
  `crates/filemanager/src/tools/*/view/`.

Do not touch: `crates/fm-ui/src/probe.rs`, `fm_ui::text`, any `text.rs`,
any model, `theme/` other than `theme/tests.rs`, `crates/fm-shoot/`, `DESIGN.md` (nothing visible
changes), `docs/gpui-test-ledger.md` (no ported legacy test), `CLAUDE.md`
and `docs/plans/`.

## Skill

No `/impeccable` command: nothing visible changes (no token, look,
layout or copy). Do not run `critique`; there is no screenshot to take.

## Acceptance criteria

- `fm_ui::probe::tooltip(name)` returns `FmButton::tooltip_text()` of a
  drawn button tagged `name` with `.tag(name)`: for `.shortcut(..)` only,
  for `.tooltip(..).shortcut(..)`, for `.icon_only(icon, tip)`, and for a
  disabled button with a shortcut.
- It returns `None` for a tagged button without a tooltip (whose
  `bounds(name)` is still `Some`), for a name that no element was tagged
  with (an untagged button), and for a tagged button that was not drawn in
  the latest frame.
- For `MenuButton::new("recent", ..).shortcut(keys)`, `tooltip("recent")`
  is `Some("Shortcut: <keys>")`; without `.shortcut`, `None`. With the
  list open, a row whose `MenuItem::tooltip` is `Some(t)` gives
  `tooltip("recent-item-<n>") == Some(t)`, and a row without one `None`.
- Views keep calling `.tag("x")` on buttons unchanged; the whole
  workspace builds; `cargo build --release -p filemanager` builds.
- Every existing widget, view, probe and harness test passes unchanged
  (tags still resolve to the same bounds; the menu's keyboard tests still
  pass).
- `crates/filemanager/tests/key_labels.rs` passes.
- fmt and both clippy runs pass.
- `crates/fm-ui/src/theme/tests.rs` reads `DESIGN.md` only through
  `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../DESIGN.md"))`
  with `.replace("\r\n", "\n")` (no run-time read of it remains, checked by
  `grep -n 'DESIGN.md' crates/fm-ui/src/theme/tests.rs`); the four
  `DESIGN.md` tests pass, `crlf_checkouts_parse_the_same` still writes and
  reads back its CRLF copy in a temp dir, and the wrong-size and
  missing-group tests still panic with their current messages.

## Tests proving completion

New, in `crates/fm-ui/src/widgets/tests.rs` under a `// MARK: probe
tooltips` heading, using the file's `open` / `Probe` harness. Call
`crate::probe::reset()` first in each. Make tags resolve the way
`gallery_draws_and_every_control_is_a_tab_stop` does:
`crate::probe::begin_frame();` then `cx.update(|window, cx|
window.draw(cx).clear(cx));`. Each expected text is compared with
`tooltip_text()` of an identically built button, and also written out as
a literal, so a change to either side fails:

- `tagged_button_records_its_tooltip`: one window with
  `button("a", "Save").shortcut("Ctrl+S").tag("a")` ("Shortcut: Ctrl+S"),
  `button("b", "Open").tooltip("Open a file").shortcut("Ctrl+O").tag("b")`
  ("Open a file. Shortcut: Ctrl+O"),
  `button("c", "Dismiss").icon_only(IconName::X, "Dismiss").tag("c")`
  ("Dismiss") and
  `button("d", "Build").shortcut("Ctrl+Enter").disabled(true).tag("d")`
  ("Shortcut: Ctrl+Enter"); each `bounds(..)` is `Some`.
- `button_without_tooltip_or_tag_records_none`: `button("e",
  "Go").tag("e")` gives `tooltip("e") == None` and `bounds("e")` `Some`;
  an untagged `button("f", "Go").shortcut("Ctrl+G")` gives
  `tooltip("f") == None`.
- `undrawn_button_tooltip_does_not_resolve`: the state is an
  `Rc<Cell<bool>>`; while true the window draws a tagged button with a
  shortcut and `tooltip` resolves. Set it false, notify the view, start a
  frame and draw: `tooltip` is `None`.
- `menu_button_records_its_shortcut_tooltip`: a `MenuButton` with
  `.shortcut("Ctrl+R")` gives `tooltip("recent") ==
  Some("Shortcut: Ctrl+R")`; one without `.shortcut` gives `None`.
  `menu_host` takes no shortcut today; extend it (for example a
  `menu_host_with(cx, items, shortcut)` that `menu_host` calls) without
  changing what the existing menu tests draw.
- `menu_rows_record_their_tooltips`: items where row 0 has
  `tooltip: Some("C:\\Deliveries\\jobs.toml".into())` and row 2 has
  none; `first_tab_stop`, `press(cx, "down")` opens the list; then
  `tooltip("recent-item-0")` is that text and `tooltip("recent-item-2")`
  is `None`.

Commands:

```sh
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo test -p fm-ui widgets::
cargo test -p fm-ui probe
cargo test -p fm-ui theme::
cargo test -p filemanager --test key_labels
cargo test --workspace
cargo build --release -p filemanager   # the release `tag` compiles
```

## States covered

Not a filesystem view, so no loading, empty or permission state. The
tooltip states: shortcut only, tip and shortcut, tip only (icon-only),
none; enabled and disabled; tagged and untagged; drawn and undrawn in the
latest frame; the menu button with and without a shortcut, closed and
open (rows with and without a tooltip).

## Out of scope

- `crates/fm-ui/src/probe.rs` and its tests (M3e).
- The view tests that compare tool buttons' tooltips with their `*_KEYS`
  constants (dbmanager U12), and any change to a `.shortcut(..)` call site.
- New tags on view buttons; changing what any tooltip says.
- Recording tooltips for widgets that are not tagged today (`MiddlePath`,
  `FmSelect`, the banner's dismiss button).
