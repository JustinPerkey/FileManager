# M14 — Tooltip composition in `fm_ui::text`, control recording in `fm_ui::probe`, and the shell, Schedule Creator and Tar Packager tooltip copy

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the planner.
Project: gpui-migration (explanatory tooltips)   Depends on: none (the
code it builds on has landed). Blocks: gpui-migration U17 (items 1–2),
U18 (items 3–4), U19 (item 5), U20 (item 6); pipeline-dbcheck M6 and
dbmanager M24 run after this task (they edit `pipeline/text.rs` and
`dbmanager/text.rs`, where this task adds one constant each). May run at
the same time as dbmanager M23 (no shared file).

## Goal

Give the UI everything the whole-app tooltip work needs from the backend
outside the Pipeline and the Database Manager: the composition function
and shared constants in `fm_ui::text`, the control record in
`fm_ui::probe`, the shell's copy, `ToolSlot::summary`, and every Schedule
Creator and Tar Packager tooltip constant, each with its length test.

## Context

### The request (the human, 2026-12-04)

"I want the ability to add tooltips to fields in the toml. Also add
tooltips to the buttons to explain them". Asked which buttons, the human
answered **"Whole app"**: every button in every tool (Pipeline, Tar
Packager, Schedule Creator, Database Manager) and the app chrome gets an
explanatory tooltip. Approved 2026-12-04. The ui-implementer wires the
copy into the views; you write the copy and the plumbing. Items are
numbered 1–7 because the UI task plans refer to them by number.

### The voice and limits (binding on every string you add)

- A tooltip says **what happens**, as an imperative phrase starting with
  the verb, then the consequence that matters. It never repeats the
  button's label. No final period on a one-part tooltip.
- **Length:** every new explanatory constant is **at most 60 characters**
  (`str::chars().count()`); a formatted one: its fixed text, counted with
  empty arguments, at most 60. Every new disabled reason: at most 60. A
  button's tooltip cannot wrap (gpui-component builds it with no width),
  so this keeps the worst case (explanation + reason + shortcut) under
  about 130 characters, which fits the 800 px minimum window.
- The wording below is the design's, approved. Copy it exactly. If a
  string seems wrong, report it; do not reword.

### Rules from `CLAUDE.md` that bind this task

- `fm-ui` depends on no domain crate but `fm-core`, and never on
  `filemanager` or `fm-shoot`; this task adds no dependency.
- The probe records only in test and `test-support` builds; in a release
  build every probe call is a pass-through or a no-op, and the release
  exe never contains `test-support`.
- `cargo fmt` clean; clippy with `pedantic` and `-D warnings`. Fix
  findings; silence only with a scoped
  `#[expect(clippy::<lint>, reason = "...")]`.
- A changed string in a `text.rs` must be intended (the reviewer checks),
  and docs that quote it change with it. This task changes exactly one
  existing string's wording (`tarpack::text::browse_tip`) and the
  punctuation rule of `fm_ui::text::shortcut_tooltip`.
- Ownership: you own `crates/fm-ui/src/{text.rs, probe.rs}`, all of
  `crates/filemanager` except `src/app/view/` and `src/tools/*/view/`,
  and `CLAUDE.md`'s description lines. Do not edit any `view/` file,
  `crates/fm-ui/src/widgets/`, `theme/`, or `DESIGN.md`.

### Item 1 — `crates/fm-ui/src/text.rs`

Today: `CANCEL`, `Keys`, `KEYS_OR`, `key_hint`, `shortcut_tooltip(tip:
Option<&str>, keys: &str) -> String` ("Shortcut: {keys}" or
"{tip}. Shortcut: {keys}"), `ShortcutText`, and a test module.

Add:

```rust
/// The longest explanatory tooltip or disabled reason, in characters.
pub const TOOLTIP_MAX_CHARS: usize = 60;

/// A button's tooltip: `what`, then `reason`, then "Shortcut: {keys}",
/// joined as sentences. `None` when all three are absent.
#[must_use]
pub fn button_tooltip(what: Option<&str>, reason: Option<&str>, keys: Option<&str>) -> Option<String>;

/// A disclosure toggle's tooltip: "Show {what}" closed, "Hide {what}" open.
#[must_use]
pub fn disclosure_tooltip(open: bool, what: &str) -> String;

pub const DISMISS_TOOLTIP: &str = "Hide this message";
pub const DETAILS_WHAT: &str = "the technical detail";
pub const SHORTCUTS_TOOLTIP: &str = "List this tool's keyboard shortcuts";
pub const CANCEL_TOOLTIP: &str = "Close without changing anything";
```

The composition rule of `button_tooltip`, exactly:

1. The parts, in order: `what`; `reason`; `keys` as `"Shortcut: {keys}"`.
   A part that is `None`, or `Some` of a string that is empty after
   `trim()`, is left out. Each part is used as given (not trimmed, not
   re-cased).
2. Between a part and the next: `". "`, unless the earlier part already
   ends in `.`, `…` (U+2026), `?` or `!`, in which case just `" "`.
3. Nothing is appended after the last part (no final period of its own; a
   part's own final mark stays, so "A step is running." stays as written).
4. No part present: `None`.

Examples (they are the test cases, plus every combination of present and
absent parts):

- `(Some("Read the manifest again from disk"), None, Some("F5 or Ctrl+R"))`
  → "Read the manifest again from disk. Shortcut: F5 or Ctrl+R"
- `(Some("Write the archive and verify it before replacing anything"),
  Some("A build is running"), Some("Ctrl+Enter"))` → "Write the archive
  and verify it before replacing anything. A build is running. Shortcut:
  Ctrl+Enter"
- `(Some("Choose where the archive is written"), Some("Open a manifest
  first"), None)` → "Choose where the archive is written. Open a manifest
  first"
- `(Some("Run the first step that has not passed yet"), Some("A step is
  running."), None)` → "… yet. A step is running."
- `(Some("Wait…"), None, Some("Esc"))` → "Wait… Shortcut: Esc"
- `(None, None, Some("Ctrl+O"))` → "Shortcut: Ctrl+O"
- `(None, Some("Nothing to go back to"), None)` → "Nothing to go back to"
- `(None, None, None)` and `(Some(""), Some("  "), None)` → `None`.

`shortcut_tooltip(tip, keys)` keeps its signature and its two forms, and
becomes `button_tooltip(tip, None, Some(keys))` with the same no-double-
mark rule (so a tip ending in "." no longer gets ". Shortcut"). Keep it
returning `String` (with a non-empty `keys` it is always `Some`; with an
empty `keys` and no tip return `String::new()`). Its two existing
assertions stay green; add one for a tip ending in ".".

### Item 2 — `crates/fm-ui/src/probe.rs`: recording every button

Today the probe records a tagged element's bounds, accessible label and
(through `tag_with_tooltip`) tooltip, **at prepaint**, stamped with the
frame counter that `begin_frame` advances. The app's `Shell` calls
`begin_frame` from a `canvas` prepaint closure, once per window draw, and
only entries stamped with the current frame resolve ("latest-frame
rule"). Read the module docs and `imp::Tagged` before you start.

The UI needs a list of **every** `FmButton` drawn in the latest frame,
tagged or not, with its composed tooltip, so a test can assert that no
button lacks one.

**Decided here: the record is made at prepaint by a wrapper element, not
by a plain function call at render time.** Reason: views and
`RenderOnce` components are rendered during layout, *before* the Shell's
tracker runs `begin_frame` in prepaint, so a record made while building
the button would carry the previous frame's stamp and never resolve;
items rendered during prepaint (lists) would carry the current one. The
prepaint of a wrapper always runs after `begin_frame`, exactly like
`Tagged`. (The UI design proposed `record_control(id, tooltip)` called
inside `FmButton::into_button`; the ui-implementer instead wraps the
element `FmButton` renders, and a `MenuButton`'s whole element, in the
function below. The ui-designer has been told.)

Add, mirroring `tag_with_tooltip` (same cfg split, same element-wrapper
pattern as `imp::Tagged`: forward `id`, `source_location`,
`request_layout`, `prepaint`, `paint` and the three a11y methods to the
inner element):

```rust
/// One button drawn in the latest frame.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    pub id: String,
    pub tooltip: Option<String>,
}

/// `element`, recorded at prepaint as a control with `id` and `tooltip`
/// (test and `test-support` builds).
#[cfg(any(test, feature = "test-support"))]
pub fn record_control<E: IntoElement>(
    element: E,
    id: impl Into<SharedString>,
    tooltip: Option<SharedString>,
) -> Recorded<E::Element>;

/// `element`, unchanged (release builds).
#[cfg(not(any(test, feature = "test-support")))]
pub fn record_control<E: IntoElement>(
    element: E,
    _id: impl Into<SharedString>,
    _tooltip: Option<SharedString>,
) -> E::Element;

/// Every control recorded in the latest frame, in prepaint order.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn controls() -> Vec<Control>;
```

Semantics:

- Storage: a thread-local `Vec<(u64, Control)>` in `imp`. At prepaint the
  wrapper pushes `(current frame, Control)`; before pushing it drops
  entries stamped with an older frame (so the list never grows without
  bound).
- `controls()` returns the entries stamped with the current frame, in the
  order they were pushed. Duplicate ids are kept (a list can draw the
  same id pattern many times; the caller decides).
- `reset()` also clears the controls.
- The latest-frame rule and its consequences apply unchanged (a cached
  view records nothing; an element prepainted but not painted still
  records). Update the module docs: one bullet on `record_control` /
  `controls` and why recording is at prepaint.
- `Recorded` is exported like `Tagged` (`pub use imp::Recorded` under the
  test cfg).

### Item 3 — `crates/filemanager/src/app/text.rs`

Add (the close prompt's two buttons, drawn by `app/view/close_prompt.rs`):

```rust
pub const CLOSE_KEEP_TOOLTIP: &str = "Go back to FileManager with your changes kept";
pub const CLOSE_DISCARD_TOOLTIP: &str = "Close FileManager and lose the unsaved changes";
```

### Item 4 — `ToolSlot::summary` and the four `NAV_TOOLTIP`s

`crates/filemanager/src/tools/mod.rs` has `pub struct ToolSlot { id,
label, view, hooks }`; each tool's `mod.rs` builds its slot in
`pub(super) fn slot(..)` with `label: "<Tool name>"`. The sidebar
(`app/view/sidebar.rs`, the ui-implementer's) will show `summary` as each
item's tooltip.

- Add `pub summary: &'static str` to `ToolSlot`, documented "What the
  tool does, in one line: the sidebar item's tooltip".
- Add one constant to each tool's `text.rs` and fill `summary` from it in
  that tool's `slot`:
  - `tools/pipeline/text.rs`: `pub const NAV_TOOLTIP: &str = "Run the five steps over one folder's subfolders";`
  - `tools/tarpack/text.rs`: `pub const NAV_TOOLTIP: &str = "Build a Linux tar archive from a TOML manifest";`
  - `tools/schedule/text.rs`: `pub const NAV_TOOLTIP: &str = "Add a schedule from a text file to an XML file";`
  - `tools/dbmanager/text.rs`: `pub const NAV_TOOLTIP: &str = "View and edit the objects in a SQLite database";`
- Every other `ToolSlot` construction uses `..slot` (`app/shell.rs`
  `test_support::probes`, its tests' `counting_tools`,
  `tools/dbmanager/tests.rs`), so nothing else changes; check with
  `cargo build --workspace --all-targets` and `cargo clippy -p fm-shoot
  --all-targets`.
- Extend `tools::tests::registry_order_and_labels` (or add
  `registry_summaries`) to assert each slot's `summary` equals its tool's
  `text::NAV_TOOLTIP`, is non-empty and at most `TOOLTIP_MAX_CHARS`.
- These four are the only lines this task adds to `pipeline/text.rs` and
  `dbmanager/text.rs`; the rest of those tools' copy is pipeline-dbcheck
  M6 and dbmanager M24.

### Item 5 — `crates/filemanager/src/tools/schedule/text.rs`

Today: `TEXT_BROWSE_LABEL` "Browse for the schedule file" and
`XML_BROWSE_LABEL` "Browse for the XML file" (they stay, as the Browse
buttons' accessible names), `REASON_NO_TEXT`, `REASON_NO_XML`,
`REASON_FIX_PATHS`, `apply_reason`, `REASON_APPLYING`, `CONFIRM_LABEL`.
Add, near the controls they belong to:

| Constant | Text |
| --- | --- |
| `TEXT_BROWSE_TOOLTIP` | "Choose the schedule text file to read" |
| `XML_BROWSE_TOOLTIP` | "Choose the XML file the schedule is added to" |
| `ADD_TOOLTIP` | "Add the schedule to the XML file, after a backup" |
| `RETRY_TOOLTIP` | "Load the Schedule Creator again" |
| `CONFIRM_TOOLTIP` | "Back up the XML file, then add the schedule to it" |
| `CONFIRM_CANCEL_TOOLTIP` | "Close without changing the XML file" |

No new reason (the existing `REASON_*` are used as reasons).

### Item 6 — `crates/filemanager/src/tools/tarpack/text.rs`

Today: `errors_toggle(expanded)` (the toggle's label), `SHOW_ERRORS`,
`REASON_NO_MANIFEST` "Open a manifest first", `REASON_BUILDING` "A build
is running", `build_reason`, `DISMISS_DROP_RESULT`, `RESULT_DISMISS`,
`CLEAR_TIP` (unchanged), `browse_tip(source)` = `format!("{BROWSE} for
{source}")` ("Browse… for a.conf"), and the `*_KEYS`. Add:

| Constant / function | Text |
| --- | --- |
| `OPEN_TOOLTIP` | "Choose a manifest TOML file to open" |
| `CREATE_EXAMPLE_TOOLTIP` | "Save the example manifest as a new file and open it" |
| `RECENT_TOOLTIP` | "Open a manifest you used recently" |
| `RELOAD_TOOLTIP` | "Read the manifest again from disk" |
| `EDIT_TOOLTIP` | "Open the manifest in your default editor" |
| `errors_toggle_tooltip(expanded: bool) -> &'static str` | collapsed: "Show the manifest's errors"; expanded: "Hide the list of errors" |
| `WARNINGS_WHAT` | "the manifest's warnings" |
| `SHOW_ERRORS_TOOLTIP` | "Go to the manifest's errors" |
| `CHOOSE_OUTPUT_TOOLTIP` | "Choose where the archive is written" |
| `BUILD_TOOLTIP` | "Write the archive and verify it before replacing anything" |
| `CHANGED_RELOAD_TOOLTIP` | "Read the changed manifest from disk" |
| `DROP_DISMISS_TOOLTIP` | "Hide this drop result" |
| `FULL_PATHS_WHAT` | "the dropped items' full paths" |
| `RESULT_DISMISS_TOOLTIP` | "Hide this build result" |
| `COPY_SHA256_TOOLTIP` | "Copy the SHA-256 to the clipboard" |
| `COPY_COMMAND_TOOLTIP` | "Copy the extraction command to the clipboard" |
| `COPY_REPORT_TOOLTIP` | "Copy the build report to the clipboard" |
| `REVEAL_TOOLTIP` | "Show the archive in File Explorer" |
| `BUILD_WARNINGS_WHAT` | "the build's warnings" |
| `OVERWRITE_TOOLTIP` | "Replace the existing file with the new archive" |
| `OVERWRITE_CANCEL_TOOLTIP` | "Close without writing the archive" |

Reword `browse_tip(source)` to `format!("Choose the Windows file for
{source}")` (doc: the row Browse button's tooltip; the view adds the
shortcut). Its test in `tools/tarpack/tests.rs` (~4234, today
`"Browse\u{2026} for a.conf"`) changes to "Choose the Windows file for
a.conf". The view test `tools/tarpack/view/tests.rs` (~2279) builds its
expectation from `text::browse_tip`, so it follows without an edit.
`CLEAR_TIP` does not change.

### Item 7 — Docs

- `docs/manual/user-manual.md`: no change in this task (no manual text
  quotes a tooltip changed here; checked: no "Browse… for" in it). The
  manual's tooltip sentences are dbmanager M24's, which runs last.
- `CLAUDE.md`, Layout: the `src/text.rs` line of `fm-ui` gains
  `button_tooltip`, `disclosure_tooltip` and the tooltip constants; the
  `src/probe.rs` line gains "and `record_control` / `controls` (every
  button drawn in the latest frame, with its tooltip)". Nothing else in
  `CLAUDE.md`.

### The copy-length tests

One test per `text.rs` touched, asserting every constant and the fixed
text of every function added here (and the four `NAV_TOOLTIP`s) is
non-empty and `<= fm_ui::text::TOOLTIP_MAX_CHARS` characters, and that
none ends with "." (one-part tooltips have no final period); the failure
message names the constant:

- `fm-ui`: in `text.rs`'s test module, `shared_tooltips_fit` (the four
  constants, `disclosure_tooltip(true, "")`).
- app: `crates/filemanager/src/app/tests.rs`, `close_prompt_tooltips_fit`.
- Schedule Creator: `tools/schedule/tests.rs` under "copy",
  `tooltip_copy_fits` (item 5 and `NAV_TOOLTIP`), plus exact-text
  assertions of item 5.
- Tar Packager: `tools/tarpack/tests.rs` under "copy", `tooltip_copy_fits`
  (item 6, `browse_tip("")`, `errors_toggle_tooltip` both ways,
  `NAV_TOOLTIP`), plus exact-text assertions.
- The pipeline's and dbmanager's `NAV_TOOLTIP` are covered by the registry
  test (item 4).

## Files

Edit: `crates/fm-ui/src/text.rs`, `crates/fm-ui/src/probe.rs`;
`crates/filemanager/src/app/text.rs`, `src/app/tests.rs`;
`src/tools/mod.rs`; `src/tools/{pipeline,tarpack,schedule,dbmanager}/mod.rs`
(the `summary` line) and `text.rs` (`NAV_TOOLTIP`; items 5–6 for schedule
and tarpack); `src/tools/schedule/tests.rs`, `src/tools/tarpack/tests.rs`;
`CLAUDE.md` (two lines).

Do not touch: any `view/` directory, `crates/fm-ui/src/widgets/`,
`theme/`, `crates/fm-shoot/`, `DESIGN.md`, `PRODUCT.md`, the pipeline's
and dbmanager's copy beyond `NAV_TOOLTIP`.

## Acceptance criteria

- `button_tooltip` gives exactly the outputs listed in item 1 for each
  example, and `None` with no part.
- `shortcut_tooltip(None, "Ctrl+O")` is "Shortcut: Ctrl+O";
  `shortcut_tooltip(Some("Dismiss"), "Esc")` is "Dismiss. Shortcut: Esc";
  `shortcut_tooltip(Some("Done."), "Esc")` is "Done. Shortcut: Esc".
- `disclosure_tooltip(false, DETAILS_WHAT)` is "Show the technical
  detail"; with `true`, "Hide the technical detail".
- In a test window whose frame calls `begin_frame` (the probe tests'
  `Frame`), two untagged elements wrapped in `record_control` are listed
  by `controls()` with their ids and tooltips, in draw order; after a
  redraw without one of them, it is gone; `reset()` empties the list; a
  wrapped element inside a tagged one keeps its tag's bounds and tooltip.
- `record_control` in a release build returns the inner element
  (`cargo build --release -p filemanager` compiles; nothing is recorded).
- Every slot from `tools::build` has `summary == <tool>::text::NAV_TOOLTIP`.
- Every constant in items 3, 5 and 6 exists with exactly its text, and the
  copy-length tests pass.
- Existing tests stay green, including every view test that reads a
  tooltip through `probe::tooltip` (none of their strings change except
  through `browse_tip`, which they call).

## Tests proving completion

New: `fm_ui::text::tests::{button_tooltip_parts_and_punctuation,
button_tooltip_every_combination, shortcut_tooltip_no_double_period,
disclosure_tooltip_forms, shared_tooltips_fit}`;
`fm_ui::probe::tests::{controls_lists_untagged_in_draw_order,
controls_follow_latest_frame, reset_forgets_controls,
control_inside_tag_keeps_tag}`; `app::tests::close_prompt_tooltips_fit`;
`tools::tests::registry_summaries` (or the extended registry test);
`tools::schedule::tests::tooltip_copy_fits` and the exact-text test;
`tools::tarpack::tests::tooltip_copy_fits` and the exact-text test; the
updated `browse_tip` assertion.

```sh
cargo test -p fm-ui
cargo test -p filemanager
cargo test --workspace
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
cargo build --release -p filemanager
```

## Out of scope

- Wiring any tooltip into a view, `FmButton::reason`, the disclosure,
  banner, dialog and help widgets (gpui-migration U17–U20, the
  ui-implementer).
- The Pipeline's copy (pipeline-dbcheck M6) and the Database Manager's
  (dbmanager M23, M24), apart from the two `NAV_TOOLTIP`s.
- Screenshots (no hover state is captured; images do not change).

## Risks

- `shortcut_tooltip`'s new rule changes the text only for a tip that ends
  in `.`, `…`, `?` or `!`; grep the callers (`fm_ui::widgets::button`,
  view tests through `shortcut_tooltip`) and confirm no existing tip
  does; if one does, its tooltip loses a doubled mark, which is the
  intent.
- `Recorded` must forward the a11y methods and `id()` exactly as
  `Tagged` does, or a wrapped button loses its accessible name or focus
  identity; the probe test `control_inside_tag_keeps_tag` and the existing
  view tests that read `probe::a11y_label` catch it once U17 wraps
  buttons.
- Shared files: pipeline-dbcheck M6 and dbmanager M24 edit `pipeline/text.rs`
  and `dbmanager/text.rs` after you; commit before they start
  (`git commit -- <paths>` commits whole files).
