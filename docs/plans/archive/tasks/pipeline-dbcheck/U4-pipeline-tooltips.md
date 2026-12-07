# U4 — Pipeline: explanatory tooltips on every button

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the ui-designer.
Project: pipeline-dbcheck (explanatory tooltips)   Depends on: **gpui-migration U17** (fm-ui: `FmButton::reason`, `probe::controls`, `Disclosure::{tooltip_what, tag}`, dialog and banner tooltips) and **pipeline-dbcheck M6**: the Pipeline copy below in `tools/pipeline/text.rs`. Also **gpui-migration M26** (landed): `fm_ui::probe::controls()` lists only the controls of the latest draw, even without `begin_frame`, and its record no longer grows. Stop and report if any is missing. Parallel with gpui-migration U18–U20 and dbmanager U18–U20 (disjoint files).

Amended 2026-12-04 (planner, after the U17 review): depends on gpui-migration M26; call `fm_ui::probe::begin_frame()` before each draw whose `probe::controls()` (or `probe::tooltip`) you read, as fm-ui's own tests do.

Amended 2026-12-04 to match M14's probe API (ui-designer): M6's numbering confirmed; no other change
(this task calls no probe function but `controls` and `tooltip`).

## Goal

Give every button of the Pipeline an explanatory tooltip, with the reason
when it is disabled.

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

### Inventory and copy (`crates/filemanager/src/tools/pipeline/text.rs`)

| Control (tag) | Label | Today | Tooltip (`what`) | Reason (only while disabled or busy) |
| --- | --- | --- | --- | --- |
| `pipeline-browse` | Browse… | `BROWSE_ARIA` "Browse for the folder" | `BROWSE_TOOLTIP` "Choose the folder whose subfolders the steps process"; `BROWSE_ARIA` becomes its accessible name | busy: `REASON_RUNNING` |
| `pipeline-run-next` (primary) | Run next: {title}[…] / Run next step | — | `RUN_NEXT_TOOLTIP` "Run the first step that has not passed yet" | disabled: `model.run_reason()`, else (no next step) `ALL_PASSED`; busy: `REASON_RUNNING` |
| `pipeline-run-all` | Run all… / Running all… | — | `RUN_ALL_TOOLTIP` "Run the steps in order until one does not pass" | disabled: `model.run_reason()`; busy: `REASON_RUNNING` |
| `pipeline-run-{n}` | Run / Run… / Running… | `run_aria(id)` "Run {title}" | `run_tooltip(id)` "Run {title} on every subfolder"; `run_aria(id)` becomes its accessible name | locked: `runs_after(previous)`; else `model.run_reason()`; busy: `REASON_RUNNING` |
| `pipeline-details-{n}` (disclosure) | Details | — | `.tooltip_what(fm_ui::text::DETAILS_WHAT)`; tag it `pipeline-details-{n}` with `Disclosure::tag` | — |
| `pipeline-open-report-{n}` | Open report | — | `OPEN_REPORT_TOOLTIP` "Open the report with its default app" | — |
| `pipeline-show-report-{n}` | Show in folder | — | `SHOW_REPORT_TOOLTIP` "Show the report in File Explorer" | — |
| `pipeline-retry` (load error banner action) | Try again | — | `RETRY_TOOLTIP` "Load the Pipeline again" | — |
| Error banners: Dismiss, Details | — | "Dismiss" | the banner's own (U17) | — |
| Confirm: Run | Run | — | `.confirm_tooltip(..)`: one step `CONFIRM_STEP_TOOLTIP` "Run the step now"; Run all `CONFIRM_ALL_TOOLTIP` "Run every step now, in order" | — |
| Confirm: Cancel | Cancel | — | `.cancel_tooltip(CONFIRM_CANCEL_TOOLTIP)` "Close without running anything" | — |

Notes:

- The reasons stay shown as text where they are today (the run bar's
  note, the step's "Runs after … passes." line); the tooltip repeats them
  for the mouse.
- `n` is the 1-based step number, as the tags use today.

### Model and copy API (read only)

`crates/filemanager/src/tools/pipeline/model.rs`: `can_run()`,
`run_reason()`, `next_step()`, `all_passed()`, `via_next()`,
`running_all()`, `busy()`, `pending()`, `report_path(id)`, the session's
steps. `text.rs`: the constants and functions above, `runs_after`,
`run_aria`, `REASON_*`, `ALL_PASSED`, the labels.

## Files

Edit: `crates/filemanager/src/tools/pipeline/view/{folder.rs, run_bar.rs,
steps.rs, mod.rs, tests.rs}`.

Do not touch: `tools/pipeline/{model.rs, text.rs, fixtures.rs}` (backend:
report a gap), `crates/fm-ui/`, other tools, `DESIGN.md`, `docs/`,
`CLAUDE.md`.

## Skill

No `critique` (no hover state is captured; renders are owed to layout
L6). Read `reference/craft-floor.md` before editing; extend the
established world; do not run `shape`.

## Acceptance criteria

- With no folder chosen, `probe::tooltip("pipeline-run-all")` is
  `button_tooltip(Some(RUN_ALL_TOOLTIP), Some(REASON_NO_FOLDER), None)`;
  a locked step's Run ends with `runs_after(previous)`; while a step
  runs, Browse ends with `REASON_RUNNING`.
- After all steps passed, Run next's tooltip ends with `ALL_PASSED`.
- The report row's two buttons and the Details disclosure (closed and
  open) show their tooltips.
- The confirmation's Run shows the one-step or the Run all text; Cancel
  shows its text; focus and Escape behave as before.
- In every state below, every entry of `probe::controls()` has a
  non-empty tooltip.
- No Tab stop added or removed; existing tests stay green (update any that
  quote the old Browse or Run tooltip to the new constants).

## Tests proving completion

In `crates/filemanager/src/tools/pipeline/view/tests.rs`:
`every_button_has_a_tooltip` (one block per state below),
`run_tooltips_say_why_disabled`, `locked_step_tooltip_names_the_step_before`,
`report_buttons_explain`, `confirm_buttons_explain`.

```sh
cargo test -p filemanager tools::pipeline
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## States covered

Loading; load failed (Try again); no folder; a bad folder path; a folder
with subfolders; a step running; Run all running; a step failed
(Details); step 4 passed with a report; problems; all passed;
confirmation open (one step, Run all); an error banner.

## Out of scope

Copy wording (backend); the folder input (labelled); screenshots.
