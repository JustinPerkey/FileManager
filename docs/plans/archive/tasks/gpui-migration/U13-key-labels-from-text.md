# U13 — Key-cap labels from `text.rs`

Status: done (archived). Previous status: approved as a plan (2026-12-02; ui-designer decision on the U9–U11
and dbmanager U2 review notes)
Project: gpui-migration   Depends on: layout L3 (the app is
`crates/filemanager`, the shared UI `crates/fm-ui`, the harness
`crates/fm-shoot`), M3d (the backend's `*_KEYS` constants, `key_hint` and
`shortcut_tooltip`, in `fm_ui::text`; requested as R8), U11
(landed), dbmanager U2 and U3 (landed). Runs before dbmanager U6, U8 and U12.

## Goal

Make every key name a user reads come from a `text.rs` constant, shared by
the button tooltip and the shortcuts help row, and add a check that keeps
views from writing key names inline.

## Context

**The rule (decided 2026-12-02, app-wide).** Key-cap labels are copy.
Every key name a user reads (a button's "Shortcut: F8" tooltip, a
shortcuts help row, a tooltip such as "New object in Books (Ctrl+N)") comes
from the tool's `text.rs` (or `app::text` for the shell); the helpers that
turn a `*_KEYS` constant into words are `fm_ui::text`'s. Each shortcut
has one `*_KEYS` constant, and both its help row and its button hint use
it, so the two cannot disagree. Why: "F5 or Ctrl+R" carries a word; the
Tar Packager's `text.rs` already held hints (`OPEN_HINT` …) that the views
ignored while passing their own literals, so drift had started; and key
names are text a localised build changes ("Strg"). **Not copy, and stays
inline:** GPUI keystroke specs (`KeyBinding::new("ctrl-o", ..)` in
`keys.rs`) and the `+` inside `key_hint`.

**Where things are (after layout L3).** Tool views, `text.rs` and tests
are under `crates/filemanager/src/` (lib `fm_app`). The widgets are in
`crates/fm-ui/src/widgets/` (`fm_ui::widgets`), beside
`crates/fm-ui/src/text.rs` (`fm_ui::text`). fm-ui never depends on the
app, which is why the key helpers live in fm-ui: `widgets/button.rs` must
call `shortcut_tooltip`.

**What M3d provides (backend, landed before this task):**

- `crates/fm-ui/src/text.rs` (`fm_ui::text`):
  - `pub type Keys = &'static [&'static [&'static str]];` (alternatives of
    chords);
  - `pub const KEYS_OR: &str = " or ";`;
  - `pub fn key_hint(keys: Keys) -> String`: `&[&["F5"], &["Ctrl", "R"]]`
    gives "F5 or Ctrl+R";
  - `pub fn shortcut_tooltip(tip: Option<&str>, keys: &str) -> String`:
    "Shortcut: F8", or "<tip>. Shortcut: F8".
- `crates/filemanager/src/tools/tarpack/text.rs`: `OPEN_KEYS`,
  `RELOAD_KEYS`, `EDIT_KEYS`, `BUILD_KEYS` (Ctrl+Enter), `SHOW_ERRORS_KEYS`
  (F8), `MOVE_KEYS`, `BROWSE_KEYS` (Enter), `CLEAR_KEYS` (Delete),
  `DISMISS_KEYS` (Esc); `SHORTCUTS` rows use them. `BROWSE_KEY` and
  `CLEAR_KEY` (`&str`) are still there for this task to retire.
- `crates/filemanager/src/tools/dbmanager/text.rs`: `SHORTCUTS:
  [ShortcutRow; N]` (tarpack's shape: `keys: Keys, action, when,
  dev_only`), the whole Database Manager keyboard map, and `OPEN_KEYS`,
  `RELOAD_KEYS`, `EDIT_CONFIG_KEYS`, `SHOW_PROBLEMS_KEYS`, `SAVE_KEYS`,
  `NEW_KEYS`, `SEARCH_KEYS`, `BACK_KEYS`, `FORWARD_KEYS`, `PANES_KEYS`,
  `LIST_KEYS`, `PAGE_KEYS`, `OPEN_ITEM_KEYS`, `DELETE_KEYS`,
  `ESCAPE_KEYS`.

If any of these is missing, or the helpers are not in `fm_ui::text`, stop
and report the gap; do not add copy.

**Widgets** (`crates/fm-ui/src/widgets/`). `button.rs`: `.shortcut(keys: impl
Into<SharedString>)`, and `tooltip_text()` builds "Shortcut: {keys}" and
"{tip}. Shortcut: {keys}" with inline `format!` today.
`menu_button.rs` passes its `shortcut` to the button. The help is
`fm_ui::widgets::shortcuts_help::ShortcutsHelp::new(id, rows)` with
`ShortcutRow { keys: Vec<Vec<&str>>, action, when }`.

**The inline sites today** (under `crates/filemanager/src/`):

- `tools/tarpack/view/build_bar.rs`: `.shortcut("F8")` (Show errors),
  `.shortcut("Ctrl+Enter")` (Create archive);
- `tools/tarpack/view/empty.rs`: `.shortcut("Ctrl+O")`;
- `tools/tarpack/view/header.rs`: `"Ctrl+O"`, `"F5 or Ctrl+R"`,
  `"Ctrl+E"`;
- `tools/tarpack/view/entry_cells.rs`: `.shortcut(text::BROWSE_KEY)`,
  `.shortcut(text::CLEAR_KEY)` (from `text.rs`, but a second source beside
  the help row);
- `tools/dbmanager/view/empty.rs`: `"Ctrl+O"`;
- `tools/dbmanager/view/header.rs`: `"Ctrl+O"`, `"F5 or Ctrl+R"`;
- `tools/dbmanager/view/shortcuts.rs`: `rows()` writes seven rows inline
  (keys, action and when words).

`tools/tarpack/view/shortcuts.rs` already maps `text::SHORTCUTS` to the
widget's rows with `rows(dev)`: the pattern for the Database Manager.

### What to build

1. **Button tooltip from `fm_ui::text`.** `Button::tooltip_text` calls
   `crate::text::shortcut_tooltip` (the same crate, fm-ui). The tooltip text is unchanged.
2. **Tar Packager views.** Every `.shortcut(..)` takes
   `fm_ui::text::key_hint(text::<ACTION>_KEYS)`: Show errors
   `SHOW_ERRORS_KEYS`, Create archive `BUILD_KEYS`, Open manifest… (empty
   state and header) `OPEN_KEYS`, Reload `RELOAD_KEYS`, Edit in editor
   `EDIT_KEYS`, Browse… `BROWSE_KEYS`, Clear `CLEAR_KEYS`. Then delete
   `BROWSE_KEY` and `CLEAR_KEY` from `tools/tarpack/text.rs` and their
   assertion in `tools/tarpack/tests.rs` (~line 4455): the only `text.rs`
   edit in this task.
3. **Database Manager views.** `empty.rs` and `header.rs` take
   `key_hint(text::OPEN_KEYS)` and `key_hint(text::RELOAD_KEYS)`.
   `view/shortcuts.rs`'s `rows()` maps `text::SHORTCUTS` like the Tar
   Packager's, keeping only the rows whose keys are in a view-local
   `const BOUND: &[Keys]` (`fm_ui::text::Keys`), which lists what the view binds today:
   `OPEN_KEYS`, `RELOAD_KEYS`, `SHOW_PROBLEMS_KEYS`, `BACK_KEYS`,
   `FORWARD_KEYS`, `SEARCH_KEYS`, `PANES_KEYS` (the seven rows of today, in
   `text::SHORTCUTS` order). Later tasks add to `BOUND` as they bind keys;
   dbmanager U12 removes the filter.
4. **The source check.** An integration test
   `crates/filemanager/tests/key_labels.rs` (std only; reads source under
   `env!("CARGO_MANIFEST_DIR")/src`, which is not user data) walks every
   `.rs` file under `src/app/view/` and `src/tools/*/view/`, skips files
   named `tests.rs` and everything from a file's first `#[cfg(test)]` line,
   and fails, naming file and line, on `.shortcut("` or a string literal
   inside `keys:` (`keys: vec![vec!["`, `keys: &[&["`).

### Rules that bind this task

- Views write no copy, key names included. No colour literal outside
  `theme`. Every interactive element stays keyboard reachable and
  labelled; tooltips keep naming the shortcut.
- fmt (linux job); clippy pedantic `-D warnings` as
  `cargo clippy --workspace --exclude fm-shoot --all-targets` and
  `cargo clippy -p fm-shoot --all-targets`; `cargo test --workspace
  --exclude fm-shoot` and `cargo test -p fm-shoot`.

## Files

Create: `crates/filemanager/tests/key_labels.rs`.

Edit:

- `crates/fm-ui/src/widgets/button.rs`;
- `crates/filemanager/src/tools/tarpack/view/{build_bar.rs,empty.rs,header.rs,entry_cells.rs}`;
- `crates/filemanager/src/tools/tarpack/text.rs` and `tools/tarpack/tests.rs`
  (only the `BROWSE_KEY`/`CLEAR_KEY` deletion);
- `crates/filemanager/src/tools/dbmanager/view/{empty.rs,header.rs,shortcuts.rs,tests.rs}`.

Do not touch: models, other `text.rs` content (`fm_ui::text` included),
`keys.rs` bindings, `crates/fm-shoot`, `docs/plans/`. The two
`tools/tarpack` edits above are the only implementer-owned files this task
changes (an approved exception).

## Skill

No `/impeccable` command: nothing visible changes. Check by tests that
each tooltip and help row reads as before.

## Acceptance criteria

- Every tooltip reads exactly as before ("Shortcut: F5 or Ctrl+R", …).
  The Tar Packager's help rows are unchanged. The Database Manager's seven
  rows keep their keys and take their action and when words from
  `text::SHORTCUTS` (dbmanager U12's wording, so some words change, for
  example "Search the list" may become "Search objects").
- No file under `src/app/view/` or `src/tools/*/view/` (outside tests)
  holds a key name as a string literal; `key_labels.rs` passes, and fails
  if a `.shortcut("F8")` is added back (check by hand once, then revert).
- The Tar Packager's and the Database Manager's help rows and button hints
  come from the same `*_KEYS` constant.

## Tests proving completion

- `tests/key_labels.rs`: `views_take_key_labels_from_text`.
- fm-ui's `widgets::tests` / `widgets::button::tests` (`cargo test -p fm-ui
  widgets::`): the existing tooltip tests
  ("Shortcut: Ctrl+O", "<tip>. Shortcut: Esc") still pass through
  `shortcut_tooltip`.
- `tools::tarpack::view::tests`: a test that the Show errors, Create
  archive and Reload tooltips equal `shortcut_tooltip(None,
  &key_hint(text::SHOW_ERRORS_KEYS))` and so on (`tooltips_use_text_keys`).
- `tools::dbmanager::view::tests::shortcut_rows_are_the_sessions`,
  updated to compare `shortcuts::rows()` with the `BOUND` rows of
  `text::SHORTCUTS`, seven of them, in order (keys `[["F5"], ["Ctrl",
  "R"]]` on Reload as now).

## States covered

Tooltips on every button with a shortcut (enabled and disabled), the
shortcuts help open in both tools (developer mode on and off for the Tar
Packager).

## Out of scope

- Binding new keys (dbmanager U6, U8, U12 add theirs, with their constants
  and `BOUND` entries).
- The shell's developer-mode chord, which is never shown.
