# U18 — Shell: tooltips on the tool sidebar and the close prompt

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the ui-designer.
Project: gpui-migration (explanatory tooltips)   Depends on: **gpui-migration U17** (fm-ui: `FmButton::reason`, `probe::controls`, dialog tooltips) and **gpui-migration M14 items 2–4**: `fm_ui::probe::record_control` (item 2); `app/text.rs` `CLOSE_KEEP_TOOLTIP`, `CLOSE_DISCARD_TOOLTIP`; `ToolSlot::summary` filled from each tool's `text::NAV_TOOLTIP`. Also **gpui-migration M26** (landed): `fm_ui::probe::controls()` lists only the controls of the latest draw, even without `begin_frame`, and its record no longer grows. Stop and report if any is missing. Parallel with gpui-migration U19, U20, pipeline-dbcheck U4, dbmanager U18–U20 (disjoint files).

Amended 2026-12-04 (planner, after the U17 review): depends on gpui-migration M26; call `fm_ui::probe::begin_frame()` before each draw whose `probe::controls()` (or `probe::tooltip`) you read, as fm-ui's own tests do.

Amended 2026-12-04 to match M14's probe API (ui-designer): the sidebar records its items by wrapping
each element in `record_control`, not by a call at render time.

## Goal

Give every button of the app chrome an explanatory tooltip: the four tool
items of the sidebar and the two buttons of the close prompt.

## Context

### The request (the human, 2026-12-04)

"I want the ability to add tooltips to fields in the toml. Also add
tooltips to the buttons to explain them". Asked which buttons, the human
answered, by direct answer: **"Whole app"**: every button in every tool
(Pipeline, Tar Packager, Schedule Creator, Database Manager) and the app
chrome gets an explanatory tooltip.

### The tooltip rules (binding)

- **What happens, not what it is.** An imperative phrase starting with the
  verb, then the consequence that matters. Never a repeat of the label.
  The copy is the backend's (in `text.rs` files); you only wire it.
- **Composition** is done by `fm_ui::text::button_tooltip(what, reason,
  keys)` inside `FmButton`: `what`, then the reason (only while the
  button is disabled or busy), then "Shortcut: {keys}", joined with ". ",
  never doubling a final ".", "…", "?" or "!", with no final period. For
  example "Choose where the archive is written. Open a manifest first", or
  "Read the manifest again from disk. Shortcut: F5 or Ctrl+R".
- **Wiring on a button:** `.tooltip(what)`, `.shortcut(key_hint(KEYS))`
  as today, and `.reason(Some(reason))` whenever the button is disabled or
  busy for a reason (`.reason(None)` otherwise). **Never replace** a
  button's tooltip with a reason (the old `.when(saving, |b|
  b.tooltip(REASON_SAVING))` pattern goes): the reason is appended by
  the widget. gpui-component shows the tooltip on hover also while the
  button is disabled.
- **Icon-only buttons:** `.icon_only(icon, tooltip)` takes the
  explanatory tooltip; keep the short accessible name with
  `.accessible_name(..)` where the label was the old tooltip.
- **Disclosures:** `.tooltip_what(what)`; the widget says "Show {what}" /
  "Hide {what}". Tag a disclosure with `Disclosure::tag(name)`.
- **Dialogs:** `ConfirmSpec::confirm_tooltip(text)` and
  `.cancel_tooltip(text)` (Cancel defaults to
  `fm_ui::text::CANCEL_TOOLTIP` "Close without changing anything").
- **Banners:** Dismiss and Details tooltips are the widget's own
  (`fm_ui::text::DISMISS_TOOLTIP` "Hide this message",
  `fm_ui::text::DETAILS_WHAT` "the technical detail"); a banner's
  **action** button is yours and needs its tooltip.
- **Scope:** every `FmButton` you draw (including menu-button triggers,
  disclosure toggles, the shortcuts help button, banner actions, dialog
  buttons). Not in scope, unchanged: list and table rows, menu items,
  checkboxes, selects, inputs.
- **Keyboard:** button tooltips show on hover only (gpui-component has no
  focus tooltip); every button keeps its visible label or accessible
  name, and reasons already shown as text beside a control stay shown.
  No new Tab stops, no new keys.
- **No new tokens, no colour, no layout change.** Nothing at rest changes.

### The test pattern (binding)

`fm_ui::probe::controls()` (test and `test-support` builds) lists every
`FmButton` drawn in the latest frame with its composed tooltip
(`Control { id: String, tooltip: Option<String> }`), whether or not it is
tagged. For each state named below: call `fm_ui::probe::begin_frame()`, draw the view, then assert
**no control lacks a tooltip**: every entry of `controls()` has a
non-empty tooltip (the failure message names the ids without one). Assert
`controls()` is non-empty only in a state that draws buttons; a state that
draws none (Loading, for one) asserts only that no control lacks a tooltip
(amended 2026-12-04, planner, after the gpui-migration U20 review). Then assert a few exact
tooltips through `fm_ui::probe::tooltip(tag)`, built from the copy
constants (never a string literal), including one disabled button with
its reason and one with a shortcut.

### The chrome's controls (inventory and copy)

| Control (tag) | Label | Today | Tooltip | Copy |
| --- | --- | --- | --- | --- |
| `tool-nav-pipeline` | Pipeline | — | "Run the five steps over one folder's subfolders" | `ToolSlot::summary` (from `pipeline::text::NAV_TOOLTIP`) |
| `tool-nav-tarpack` | Tar Packager | — | "Build a Linux tar archive from a TOML manifest" | `ToolSlot::summary` |
| `tool-nav-schedule` | Schedule Creator | — | "Add a schedule from a text file to an XML file" | `ToolSlot::summary` |
| `tool-nav-dbmanager` | Database Manager | — | "View and edit the objects in a SQLite database" | `ToolSlot::summary` |
| Close prompt: Keep editing (cancel) | Keep editing | — | "Go back to FileManager with your changes kept" | `app::text::CLOSE_KEEP_TOOLTIP` |
| Close prompt: Close without saving (danger) | Close without saving | — | "Close FileManager and lose the unsaved changes" | `app::text::CLOSE_DISCARD_TOOLTIP` |
| Shell notice: Dismiss | (icon) | "Dismiss" | "Hide this message" | the banner's own (U17); nothing to do |

The texts above are quoted for your tests' understanding; the tests
compare with the constants, not literals.

**The sidebar items are not `FmButton`s**: `app/view/sidebar.rs` builds
gpui-component `Button`s with its own look. Give each one
`.tooltip(slot.summary)` (gpui-component's own `Button::tooltip`), and
replace its blanket `.tag(selector)` with
`fm_ui::probe::tag_with_tooltip(fm_ui::probe::record_control(button,
selector.clone(), Some(summary.into())), selector, Some(summary.into()))`:
`record_control(element, id, tooltip)` wraps the element and records it
at prepaint (test and `test-support` builds; a pass-through in release),
so `probe::controls()` lists the item, and the tag outside it lets
`probe::tooltip("tool-nav-…")` read it. Do not record it any other way:
anything recorded while the view renders carries the previous frame's
stamp and never shows up in `controls()`. The current item keeps its
tooltip too. Nothing else about the sidebar changes (its look, its single
Tab stop, Up/Down/Home/End, the current marker).

**The close prompt** (`app/view/close_prompt.rs`, `spec`): add
`.confirm_tooltip(CLOSE_DISCARD_TOOLTIP).cancel_tooltip(CLOSE_KEEP_TOOLTIP)`
to the `ConfirmSpec`. Focus still starts on Keep editing.

### Model and copy API (read only)

- `crates/filemanager/src/tools/mod.rs`: `ToolSlot { id, label, summary,
  view, hooks }`; the shell's `tools()` gives the slots.
- `crates/filemanager/src/app/text.rs`: `CLOSE_KEEP_TOOLTIP`,
  `CLOSE_DISCARD_TOOLTIP`.
- `fm_ui::probe`: `record_control(element, id, tooltip)` (a wrapper
  element; release: the element unchanged), `controls() -> Vec<Control>`,
  `tag_with_tooltip`, `tooltip`. `fm_ui::widgets::ConfirmSpec::{confirm_tooltip,
  cancel_tooltip}`.

## Files

Edit: `crates/filemanager/src/app/view/sidebar.rs`,
`crates/filemanager/src/app/view/close_prompt.rs`,
`crates/filemanager/src/app/view/tests.rs`.

Do not touch: `app/text.rs`, `app/shell.rs`, `tools/` (backend or other
tasks: report a gap), `crates/fm-ui/`, `DESIGN.md`, `docs/`, `CLAUDE.md`.

## Skill

No `critique` (no hover state is captured; renders are owed to layout
L6). Read `reference/craft-floor.md` before editing; extend the
established world; do not run `shape`.

## Acceptance criteria

- Hovering each sidebar item shows its tool's summary;
  `probe::tooltip("tool-nav-<id>")` equals the slot's `summary` for all
  four tools, the current one included.
- The close prompt's Close without saving shows `CLOSE_DISCARD_TOOLTIP`
  and Keep editing `CLOSE_KEEP_TOOLTIP`; focus still starts on Keep
  editing; Escape still keeps editing.
- With the close prompt open, every entry of `probe::controls()` has a
  non-empty tooltip; the same with the shell notice shown.
- The sidebar still has one Tab stop and its arrow keys work as before
  (the existing tests stay green).

## Tests proving completion

In `crates/filemanager/src/app/view/tests.rs`:
`sidebar_items_have_tool_summaries`, `close_prompt_buttons_explain`,
`every_chrome_button_has_a_tooltip` (states: no notice; the notice shown;
the close prompt open).

```sh
cargo test -p filemanager app::view
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## States covered

Sidebar: each tool current. Notice: shown / not. Close prompt: open (one
and two unsaved items). The chrome has no loading, empty or error state of
its own.

## Out of scope

The tools' own buttons (their tasks); the drop overlay (no buttons);
copy changes (backend).
