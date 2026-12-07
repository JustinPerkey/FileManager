# U20 — Tar Packager: explanatory tooltips on every button

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the ui-designer.
Project: gpui-migration (explanatory tooltips)   Depends on: **gpui-migration U17** (fm-ui: `FmButton::reason`, `probe::controls`, `Disclosure::{tooltip_what, tag}`, dialog and banner tooltips) and **gpui-migration M14 item 6**: the Tar Packager copy below in `tools/tarpack/text.rs`. Also **gpui-migration M26** (landed): `fm_ui::probe::controls()` lists only the controls of the latest draw, even without `begin_frame`, and its record no longer grows. Stop and report if any is missing. Parallel with gpui-migration U18, U19, pipeline-dbcheck U4, dbmanager U18–U20 (disjoint files).

Amended 2026-12-04 (planner, after the U17 review): depends on gpui-migration M26; call `fm_ui::probe::begin_frame()` before each draw whose `probe::controls()` (or `probe::tooltip`) you read, as fm-ui's own tests do.

Amended 2026-12-04 to match M14's probe API (ui-designer): M14's numbering confirmed; no other change
(this task calls no probe function but `controls` and `tooltip`).

## Goal

Give every button of the Tar Packager an explanatory tooltip, with the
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

### Inventory and copy (`crates/filemanager/src/tools/tarpack/text.rs`)

| Control (tag) | Label | Today | Tooltip (`what`) + shortcut | Reason (only while disabled or busy) |
| --- | --- | --- | --- | --- |
| `tarpack-open` (empty state, primary) | Open manifest… | Shortcut: Ctrl+O | `OPEN_TOOLTIP` "Choose a manifest TOML file to open" + `OPEN_KEYS` | — |
| `tarpack-create-example` | Create from example… | — | `CREATE_EXAMPLE_TOOLTIP` "Save the example manifest as a new file and open it" | — |
| `tarpack-open` (header) | Open… | Shortcut: Ctrl+O | `OPEN_TOOLTIP` + `OPEN_KEYS` | — |
| `tarpack-recent` (menu button) | Recent | — | `RECENT_TOOLTIP` "Open a manifest you used recently" | — |
| `tarpack-reload` | Reload | Shortcut: F5 or Ctrl+R | `RELOAD_TOOLTIP` "Read the manifest again from disk" + `RELOAD_KEYS` | — |
| `tarpack-edit` (developer mode) | Edit in editor | Shortcut: Ctrl+E | `EDIT_TOOLTIP` "Open the manifest in your default editor" + `EDIT_KEYS` | — |
| `tarpack-errors-edit` (developer mode) | Edit in editor | — | `EDIT_TOOLTIP` + `EDIT_KEYS` (same action, same key) | — |
| `tarpack-shortcuts` (help) | Keyboard shortcuts | — | the widget's own (U17) | — |
| `tarpack-errors-toggle` | Show errors / Hide errors | — | `errors_toggle_tooltip(expanded)`: "Show the manifest's errors" / "Hide the list of errors" | — |
| `tarpack-warnings` (disclosure) | n warnings | — | `.tooltip_what(WARNINGS_WHAT)` ("the manifest's warnings") | — |
| `tarpack-show-errors` | Show errors | Shortcut: F8 | `SHOW_ERRORS_TOOLTIP` "Go to the manifest's errors" + `SHOW_ERRORS_KEYS` | building: `REASON_BUILDING` |
| `tarpack-choose-output` | Choose… | — | `CHOOSE_OUTPUT_TOOLTIP` "Choose where the archive is written" | no manifest: `REASON_NO_MANIFEST`; building: `REASON_BUILDING` |
| `tarpack-build` (primary) | Create archive | Shortcut: Ctrl+Enter | `BUILD_TOOLTIP` "Write the archive and verify it before replacing anything" + `BUILD_KEYS` | disabled: `build_reason(session)`; busy: `REASON_BUILDING` |
| `tarpack-browse-{row}` | Browse… | "Browse… for {source}. Shortcut: Enter" | `browse_tip(source)` (reworded by the backend: "Choose the Windows file for {source}") + `BROWSE_KEYS` | building: `REASON_BUILDING` |
| `tarpack-clear-{row}` (tagged; tag it if it is not) | Clear | "Forget this file (nothing is deleted). Shortcut: Delete" | unchanged (`CLEAR_TIP` + `CLEAR_KEYS`) | building: `REASON_BUILDING` |
| `tarpack-changed-reload` (banner action) | Reload | — | `CHANGED_RELOAD_TOOLTIP` "Read the changed manifest from disk" | — |
| `tarpack-drop-dismiss` (icon) | Dismiss drop result | "Dismiss" | `.icon_only(IconName::X, DROP_DISMISS_TOOLTIP)` "Hide this drop result"; accessible name stays `DISMISS_DROP_RESULT` | — |
| `tarpack-drop-paths` (disclosure) | Full paths | — | `.tooltip_what(FULL_PATHS_WHAT)` ("the dropped items' full paths") | — |
| `tarpack-result-dismiss` (icon) | Dismiss result | "Dismiss result" | `.icon_only(IconName::X, RESULT_DISMISS_TOOLTIP)` "Hide this build result"; accessible name stays `RESULT_DISMISS` | — |
| `tarpack-copy-sha` | Copy | — | `COPY_SHA256_TOOLTIP` "Copy the SHA-256 to the clipboard" | — |
| `tarpack-copy-command` | Copy | — | `COPY_COMMAND_TOOLTIP` "Copy the extraction command to the clipboard" | — |
| `tarpack-copy-report` | Copy report | — | `COPY_REPORT_TOOLTIP` "Copy the build report to the clipboard" | — |
| `tarpack-reveal` | Show in folder | — | `REVEAL_TOOLTIP` "Show the archive in File Explorer" | — |
| `tarpack-build-details` (disclosure) | Details | — | `.tooltip_what(fm_ui::text::DETAILS_WHAT)` | — |
| `tarpack-build-warnings` (disclosure) | n warnings | — | `.tooltip_what(BUILD_WARNINGS_WHAT)` ("the build's warnings") | — |
| Error banner: Dismiss, Details | — | "Dismiss" | the banner's own (U17) | — |
| Overwrite confirm: Replace | Replace | — | `.confirm_tooltip(OVERWRITE_TOOLTIP)` "Replace the existing file with the new archive" | — |
| Overwrite confirm: Cancel | Cancel | — | `.cancel_tooltip(OVERWRITE_CANCEL_TOOLTIP)` "Close without writing the archive" | — |

Notes:

- The tags are the ones the code uses now (`build_result.rs` passes
  `"tarpack-copy-sha"`, `"tarpack-copy-command"`, `"tarpack-copy-report"`;
  the row buttons are tagged by `entry_cells.rs`); keep them. Tag every
  disclosure with `Disclosure::tag(..)` using its id.
- The row Browse and Clear keep `tab_stop(false)` (the table is one Tab
  stop; Enter and Delete reach them).
- The copy button's accessible name (`COPY_SHA256`, …) is unchanged.
- The build reason stays shown as text in the build bar, as today.
- Row Browse and Clear are disabled while a build runs, so they carry
  `REASON_BUILDING` then (amended 2026-12-04, planner: the table said
  "—", against the binding rule; `entry_cells.rs` already does it).
- Known gap, accepted (decided 2026-12-04, planner): while the overwrite
  confirmation is open, `tarpack-build` is disabled (`can_build()` is
  false while the model is locked) and its reason is empty, because
  `build_reason(session)` sees a buildable session. The modal covers the
  button, so it cannot be hovered, and the tooltip still has its `what`.
  No reason is added and no test asserts one in that state.

### Model and copy API (read only)

`crates/filemanager/src/tools/tarpack/model.rs`: `building()`,
`can_build()`, `can_edit(cx)`, the session (`manifest`,
`build_blocked_reason`). `text.rs`: the constants and functions above,
`build_reason`, `REASON_*`, `*_KEYS`, the existing labels.

## Files

Edit: `crates/filemanager/src/tools/tarpack/view/{header.rs, empty.rs,
errors.rs, report.rs, build_bar.rs, build_result.rs, entry_cells.rs,
drop_result.rs, banners.rs, mod.rs, tests.rs}`.

Do not touch: `tools/tarpack/{model.rs, text.rs, fixtures.rs}` (backend:
report a gap), `crates/fm-ui/`, other tools, `DESIGN.md`, `docs/`,
`CLAUDE.md`.

## Skill

No `critique` (no hover state is captured; renders are owed to layout
L6). Read `reference/craft-floor.md` before editing; extend the
established world; do not run `shape`.

## Acceptance criteria

- Each control in the table shows its tooltip (exact text via
  `probe::tooltip(tag)` for at least: `tarpack-reload`, `tarpack-build`
  disabled with its `build_reason`, `tarpack-build` while building,
  `tarpack-choose-output` with no manifest, `tarpack-result-dismiss`,
  `tarpack-drop-paths` closed and open, a row's Browse).
- In every state below, every entry of `probe::controls()` has a
  non-empty tooltip.
- The icon-only dismisses keep their accessible names.
- No Tab stop added or removed; every existing test stays green (update
  the ones that quote an old tooltip to the new constants).

## Tests proving completion

In `crates/filemanager/src/tools/tarpack/view/tests.rs`:
`every_button_has_a_tooltip` (one block per state below),
`build_tooltip_says_why_disabled`, `build_tooltip_while_building`,
`choose_output_tooltip_without_manifest`,
`disclosure_tooltips_follow_open`, `dismiss_tooltips_explain`,
`overwrite_buttons_explain`.

```sh
cargo test -p filemanager tools::tarpack
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## States covered

Loading; empty (no manifest, with and without recent manifests); a
manifest with all files ready; missing files; manifest errors (collapsed,
expanded), warnings; developer mode on; changed on disk; a drop result;
building; build succeeded (with report, with warnings); build failed
(Details); overwrite confirmation; an error banner.

## Out of scope

Copy wording (backend); the format select and the table rows (not
buttons); screenshots.
