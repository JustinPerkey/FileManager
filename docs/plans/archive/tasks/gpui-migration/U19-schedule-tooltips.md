# U19 — Schedule Creator: explanatory tooltips on every button

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the ui-designer.
Project: gpui-migration (explanatory tooltips)   Depends on: **gpui-migration U17** (fm-ui: `FmButton::reason`, `probe::controls`, dialog and banner tooltips) and **gpui-migration M14 item 5**: the Schedule Creator copy below in `tools/schedule/text.rs`. Also **gpui-migration M26** (landed): `fm_ui::probe::controls()` lists only the controls of the latest draw, even without `begin_frame`, and its record no longer grows. Stop and report if any is missing. Parallel with gpui-migration U18, U20, pipeline-dbcheck U4, dbmanager U18–U20 (disjoint files).

Amended 2026-12-04 (planner, after the U17 review): depends on gpui-migration M26; call `fm_ui::probe::begin_frame()` before each draw whose `probe::controls()` (or `probe::tooltip`) you read, as fm-ui's own tests do.

Amended 2026-12-04 to match M14's probe API (ui-designer): M14's numbering confirmed; no other change
(this task calls no probe function but `controls` and `tooltip`).

## Goal

Give every button of the Schedule Creator an explanatory tooltip, with the
reason when it is disabled.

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

### Inventory and copy (`crates/filemanager/src/tools/schedule/text.rs`)

| Control (tag) | Label | Today | Tooltip (`what`) | Reason (only while disabled or busy) |
| --- | --- | --- | --- | --- |
| `schedule-text-browse` | Browse… | `TEXT_BROWSE_LABEL` | `TEXT_BROWSE_TOOLTIP` "Choose the schedule text file to read" | while applying: `REASON_APPLYING` |
| `schedule-xml-browse` | Browse… | `XML_BROWSE_LABEL` | `XML_BROWSE_TOOLTIP` "Choose the XML file the schedule is added to" | while applying: `REASON_APPLYING` |
| `schedule-apply` (primary) | Add to XML… / Adding… | — | `ADD_TOOLTIP` "Add the schedule to the XML file, after a backup" | disabled: `model.apply_reason()` (`REASON_NO_TEXT`, `REASON_NO_XML`, `REASON_FIX_PATHS`); busy: `REASON_APPLYING` |
| `schedule-retry` (load error banner action) | Try again | — | `RETRY_TOOLTIP` "Load the Schedule Creator again" | — |
| Result banner, error banner: Dismiss, Details | — | "Dismiss" | the banner's own (U17) | — |
| Confirm: Update | Update | — | `.confirm_tooltip(CONFIRM_TOOLTIP)` "Back up the XML file, then add the schedule to it" | — |
| Confirm: Cancel | Cancel | — | `.cancel_tooltip(CONFIRM_CANCEL_TOOLTIP)` "Close without changing the XML file" | — |

Notes:

- `TEXT_BROWSE_LABEL` / `XML_BROWSE_LABEL` stay as each Browse's
  accessible name (`.accessible_name(..)`); the tooltip becomes the new
  constant.
- `schedule-retry` has no `.tag` today; tag it (`.tag("schedule-retry")`
  last in the chain).
- The apply reason stays shown as text beside Add (`schedule-reason`), as
  today; the tooltip repeats it for the mouse.

### Model and copy API (read only)

`crates/filemanager/src/tools/schedule/model.rs`: `applying()`,
`can_apply()`, `apply_reason()`, `pending()`, `result()`, `error()`,
`load_failed()`. `text.rs`: the constants above, `ADD`, `ADDING`,
`BROWSE`, `TRY_AGAIN`, `CONFIRM_LABEL`, `REASON_*`.

## Files

Edit: `crates/filemanager/src/tools/schedule/view/{steps.rs, apply.rs,
mod.rs, tests.rs}`.

Do not touch: `tools/schedule/{model.rs, text.rs, fixtures.rs}` (backend:
report a gap), `crates/fm-ui/`, other tools, `DESIGN.md`, `docs/`,
`CLAUDE.md`.

## Skill

No `critique` (no hover state is captured; renders are owed to layout
L6). Read `reference/craft-floor.md` before editing; extend the
established world; do not run `shape`.

## Acceptance criteria

- Each control in the table shows its tooltip; with no schedule file,
  `probe::tooltip("schedule-apply")` is `button_tooltip(Some(ADD_TOOLTIP),
  Some(REASON_NO_TEXT), None)`; with both files valid it is `ADD_TOOLTIP`
  alone.
- While applying, both Browse buttons' tooltips end with
  `REASON_APPLYING`.
- The confirmation's Update and Cancel show their tooltips; focus and
  Escape behave as before.
- In every state below, every entry of `probe::controls()` has a
  non-empty tooltip.
- No Tab stop added or removed; the existing tests stay green.

## Tests proving completion

In `crates/filemanager/src/tools/schedule/view/tests.rs`:
`every_button_has_a_tooltip` (one assertion block per state below),
`apply_tooltip_says_why_disabled`, `browse_tooltips_while_applying`,
`confirm_buttons_explain`.

```sh
cargo test -p filemanager tools::schedule
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## States covered

Loading (whatever is drawn has a tooltip); load failed (Try again); empty (no files); one file;
both files; a path error; confirming; applying; result shown; an error
banner.

## Out of scope

Copy wording (backend); the inputs (labelled already); screenshots.
