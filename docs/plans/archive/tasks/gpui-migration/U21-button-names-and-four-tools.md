# U21 — `FmButton` gives the probe its accessible name; tests cover the fourth tool and icon-only buttons' names

Status: done (archived). Previous status: approved 2026-12-04 (user, AskUserQuestion: "Approve all (Recommended)"); reviewed and landed (d0b1a13).
Written 2026-12-04 by the planner at the orchestrator's request (one widget
wiring line and tests, no design decision; no visual change).
Project: gpui-migration (explanatory tooltips follow-up)   Depends on:
**gpui-migration M28**: `fm_ui::probe::{tag_named, record_named_control}`,
`Control::accessible_name`, and `app::shell::test_support::probes()` building
one state per tool (four). Stop and report if any is missing. **Runs right
after M28 on the same branch and lands in the same PR**: M28 leaves some
tests in `crates/filemanager/src/app/view/tests.rs` failing because the shell
tests now list four tools, and this task fixes them. May run beside dbmanager
U21 (disjoint files).

## Goal

Make every `FmButton` hand its accessible name to the probe, so
`fm_ui::probe::a11y_label(tag)` and `probe::controls()` report it; then
prove, from drawn elements, the sidebar tooltips of all four tools and the
accessible names of the icon-only buttons the user named.

## Context

### The decisions (the user, 2026-12-04: "Fix both (Recommended)")

- The shell tests build one probe state per registry slot, so the sidebar's
  tooltip test covers all four tools, the Database Manager included.
- The probe records `FmButton` accessible names, so `a11y_label` works for
  button tags; tests then assert icon-only buttons' accessible names: the
  Database Manager pager (`db-page-prev` = `text::PREVIOUS_PAGE`,
  `db-page-next` = `text::NEXT_PAGE`) and the Tar Packager's Dismiss
  buttons (`tarpack-result-dismiss` = `text::RESULT_DISMISS`,
  `tarpack-drop-dismiss` = `text::DISMISS_DROP_RESULT`).

### What M28 provides (read only)

`crates/fm-ui/src/probe.rs` (test and `test-support` builds record; release
builds pass the element through, same signatures):

- `tag_named(element, name, tooltip: Option<SharedString>, accessible_name:
  Option<SharedString>)` — as `tag_with_tooltip`, and records
  `accessible_name` (when `Some`) as the tag's `a11y_label`.
- `record_named_control(element, id, tooltip, accessible_name)` — as
  `record_control`, and fills `Control::accessible_name`.
- `a11y_label(name)` — the latest frame's label of a tagged element.

`crates/filemanager/src/app/shell.rs`: `test_support::probes()` returns
`ToolId::ALL.len()` states in `ToolId::ALL` order (Pipeline, Tarpack,
Schedule, Dbmanager), and the shell built with it lists all four tools.

### Why the widget must change

`FmButton` (`crates/fm-ui/src/widgets/button.rs`) is a `RenderOnce`
component; its element writes no accessibility info, so the probe cannot
read the name it gives the inner gpui-component `Button`
(`.accessibility_label(..)` in `into_button`). The button must pass
`self.name()` (its accessible name, else its label) to the probe itself:

- `FmButton::tag` (the `#[cfg(any(test, feature = "test-support"))]` one,
  about line 310): read `self.name().clone()` and `self.tooltip_text()`
  before moving `self`, then `crate::probe::tag_named(self, name, tooltip,
  Some(accessible))`. The release twin stays a pass-through.
- `impl RenderOnce for FmButton` (about line 378):
  `crate::probe::record_named_control(self.into_button(cx), id, tooltip,
  Some(name))`, with `name` read before `into_button` consumes `self`.

Nothing drawn changes; the accessible name the real button carries is the
same one.

### Known breakage from M28 to fix here

With four tools in the shell tests, the sidebar's wrap-around and End key
reach the Database Manager. M28's hand-off lists the failing tests; at least
`nav_keys_move_wrap_and_select` (Up from the first item, and End, now reach
Dbmanager) and `only_the_current_item_is_a_tab_stop` (Down from Schedule now
reaches Dbmanager). Fix each so it states the four-tool order and does not
lose what it proves (wrap both ways, Home/End, Space selects, moving focus
selects nothing, one Tab stop): prefer reading the expected first and last
tool from `shell.tools()` / `ToolId::ALL` over naming a fixed tool, so a
fifth tool does not break them again. Never make a test pass by dropping a
slot. Fix the comments that say "Pipeline, Tar Packager, Schedule Creator".

### Rules that bind it

- Keyboard and labels are requirements: this task makes the labels of
  icon-only buttons testable; it changes no key, Tab stop or label.
- The every-control test rule stands: "no control lacks a tooltip";
  `controls()` non-empty only where buttons are drawn; call
  `fm_ui::probe::begin_frame()` before each draw you read (the tools'
  `tip(..)` helpers do).
- Assert copy through constants (`text::PREVIOUS_PAGE`, `text::NEXT_PAGE`,
  `text::RESULT_DISMISS`, `text::DISMISS_DROP_RESULT`, each tool's
  `text::NAV_TOOLTIP` through `ToolSlot::summary`), never a literal.
- `cargo fmt` clean; clippy `pedantic`, `-D warnings`.

## Files

Edit:

- `crates/fm-ui/src/widgets/button.rs` — the two wiring changes above, and
  the doc of `FmButton::tag` (it now records the accessible name too).
- `crates/fm-ui/src/widgets/tests.rs` — widget tests below.
- `crates/filemanager/src/app/view/tests.rs` — the sidebar tooltip test for
  four tools; the tests M28 broke.
- `crates/filemanager/src/tools/dbmanager/view/tests/tooltips_frame.rs` —
  `pager_tooltips` gains the pager's accessible names.
- `crates/filemanager/src/tools/tarpack/view/tests.rs` —
  `dismiss_tooltips_explain` (and `drop_result_lines_and_dismiss` where it
  reads the name from the builder) assert the drawn names.

Do not touch: `crates/fm-ui/src/probe.rs`, `app/shell.rs` (M28's), any
model, `text.rs`, fixture or backend file; `dbmanager/view/tests.rs` and
`dbmanager/view/{sheet.rs,workspace.rs}` (dbmanager U21 edits them in
parallel); `MenuButton`, the shortcuts help button and the sidebar items'
own recording (not asked for).

## Skill

None. No visual change; nothing to `critique`.

## Acceptance criteria

1. A tagged `FmButton` reports its accessible name through
   `probe::a11y_label(tag)`: the label when no `accessible_name` is set,
   the `accessible_name` when set, and for an icon-only button its
   accessible name (never its tooltip). Its `controls()` entry has the same
   `accessible_name`. An untagged `FmButton`'s control carries it too.
2. The shell's sidebar test asserts `shell.tools()` ids equal `ToolId::ALL`
   (not "at least 3"), and, with each of the four tools current in turn,
   every item's `probe::tooltip("tool-nav-{id}")` is its
   `ToolSlot::summary`, including `tool-nav-dbmanager`.
3. In the Database Manager's frame, drawn with a second page
   (`with_members(cx, 60)`): `a11y_label("db-page-prev") ==
   Some(text::PREVIOUS_PAGE)` and `a11y_label("db-page-next") ==
   Some(text::NEXT_PAGE)`, both while disabled and while enabled.
4. In the Tar Packager: after a drop result is drawn,
   `a11y_label("tarpack-drop-dismiss") == Some(text::DISMISS_DROP_RESULT)`;
   after a build result is drawn, `a11y_label("tarpack-result-dismiss") ==
   Some(text::RESULT_DISMISS)`; and each differs from its tooltip.
5. Every test M28 broke in `app/view/tests.rs` passes and still proves what
   it proved, for four tools.
6. `cargo fmt --all --check`,
   `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
   `cargo clippy -p fm-shoot --all-targets -- -D warnings` and
   `cargo test --workspace` pass with no failure.

## Tests proving completion

- `crates/fm-ui/src/widgets/tests.rs`: `tagged_button_reports_its_label`,
  `tagged_button_reports_its_accessible_name`,
  `icon_only_button_reports_its_name_not_its_tooltip`,
  `button_control_carries_its_accessible_name` (criterion 1).
- `crates/filemanager/src/app/view/tests.rs`:
  `sidebar_items_have_tool_summaries` extended (criterion 2); the fixed
  navigation tests (criterion 5).
- `crates/filemanager/src/tools/dbmanager/view/tests/tooltips_frame.rs`:
  `pager_tooltips` extended (criterion 3).
- `crates/filemanager/src/tools/tarpack/view/tests.rs`:
  `dismiss_tooltips_explain` extended (criterion 4).

Command: `cargo test -p fm-ui widgets`, `cargo test -p filemanager app::view`,
`cargo test -p filemanager tooltips_frame`, `cargo test -p filemanager
tarpack::view` while iterating, then `cargo test --workspace`.

## States covered

- Success: the four sidebar items with each tool current; the pager on the
  first and a later page; the drop and build results.
- Loading, empty, error: unchanged; not touched by this task.

## Out of scope

- Accessible names of `MenuButton` triggers, the shortcuts help button, the
  sidebar items and other non-`FmButton` controls.
- Any new label, tooltip or copy; any model or backend change.
- Screen-reader behaviour (not a requirement).
