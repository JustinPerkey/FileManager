# M3d — Key-cap labels as copy: `fm_ui::text` helpers and each tool's `*_KEYS`

Status: done (archived). Previous status: approved (2026-12-03, human) (written 2026-12-02 for the ui-designer's R8 and
V12, `gpui-migration-ui.md` §8–§9, as amended in 87c454f)
Project: gpui-migration   Depends on: layout L3 (landed: `crates/fm-ui`
exists with `src/text.rs` holding `CANCEL`; the app is `crates/filemanager`;
the harness is `crates/fm-shoot`). Runs before U13, which consumes it.

## Goal

Make every key name a user reads into copy with one source: add the
key-cap helpers to `fm_ui::text`, give the Tar Packager and the Database
Manager one `*_KEYS` constant per shortcut with their shortcuts tables
built from them, and remove the prebuilt hint strings and the duplicate
`CANCEL` that would otherwise be second sources. No view changes and
nothing a user sees changes.

## Context

Layout (after layout L1–L3): the app is `crates/filemanager` (package and
binary `filemanager`, lib `fm_app`); the shared UI (theme, widgets,
platform, jobs, probe, `clean_path`, and `text.rs` with the strings fm-ui
shows) is `crates/fm-ui` (`fm_ui::…`), which never depends on the app or a
tool; the screenshot harness is `crates/fm-shoot`; the app's test feature
is `test-support`. Workspace-wide cargo runs exclude the harness:
`cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
`cargo test --workspace --exclude fm-shoot`, plus
`cargo clippy -p fm-shoot --all-targets -- -D warnings` and
`cargo test -p fm-shoot`. Windows CI may still be down: list in the PR what
only Windows can confirm (nothing here is Windows-only).

**The rule (decided 2026-12-02, app-wide, the ui-designer's V12).**
Key-cap labels are copy. Every key name a user reads (a button's
"Shortcut: F8" tooltip, a shortcuts help row, a tooltip such as "New object
in Books (Ctrl+N)") comes from the tool's `text.rs`, through one `*_KEYS`
constant per shortcut, used by both the help row and the button hint, so
the two can never disagree. Reasons: "F5 or Ctrl+R" carries a word; the
Tar Packager's `text.rs` already held hints the views ignored while
passing their own literals; key names are text a localised build changes
("Strg"). **Not copy, and stays inline:** GPUI keystroke specs
(`KeyBinding::new("ctrl-o", ..)` in the views' `keys.rs`) and the `+`
joining a chord inside `key_hint`.

**Why the helpers are in `fm_ui::text`, not `app::text`.** The button
widget (`crates/fm-ui/src/widgets/button.rs`) must build its tooltip with
`shortcut_tooltip`, and fm-ui never depends on the app. So `Keys`,
`KEYS_OR`, `key_hint`, `shortcut_tooltip` and the shared shortcuts-row
type live in `crates/fm-ui/src/text.rs`; the tools' `*_KEYS` constants stay
in their own `text.rs`, typed `fm_ui::text::Keys`. One definition each; the
app does not re-export them.

**The split with U13 (ui-implementer, runs after this).** U13 switches the
views and the button widget to these constants and helpers, retires
`tarpack::text::BROWSE_KEY`/`CLEAR_KEY`, and adds a source check that views
hold no key-name literal. This task touches no view and no widget.

### What exists (read these)

- `crates/fm-ui/src/text.rs`: `CANCEL` (moved there by L2; used by
  `widgets/dialog.rs`'s `ConfirmSpec::new` default).
- `crates/fm-ui/src/widgets/button.rs`: `Button::shortcut(keys)` and
  `tooltip_text()`, which today builds `"{tip}. Shortcut: {keys}"` and
  `"Shortcut: {keys}"` with inline `format!`. `shortcut_tooltip` must give
  exactly those strings. `widgets/shortcuts_help.rs`: the widget's own
  `ShortcutRow { keys: Vec<Vec<&str>>, action, when }` (owned strings; a
  different type from the copy-side row below; leave it).
- `crates/filemanager/src/tools/tarpack/text.rs`:
  - `SHOW_ERRORS_HINT`, `CREATE_ARCHIVE_HINT`, `OPEN_HINT` (~line 725):
    prebuilt "Shortcut: …" strings, used by nothing;
  - the shortcuts help (~line 1205): `SHORTCUTS_BUTTON`, `SHORTCUTS_TITLE`,
    `SHORTCUTS_HEADERS`, `SHORTCUTS_OR` (`"or"`, used by nothing),
    `pub struct ShortcutRow { keys: &'static [&'static [&'static str]],
    action, when, dev_only }`, `SHORTCUTS: [ShortcutRow; 9]` with inline
    key literals;
  - `BROWSE_KEY` (`"Enter"`), `CLEAR_KEY` (`"Delete"`) (~line 1353), used by
    `view/entry_cells.rs` and asserted in `tests.rs` (~line 4235).
  - `crates/filemanager/src/tools/tarpack/view/shortcuts.rs` names
    `text::ShortcutRow` and `text::SHORTCUTS`; it must keep compiling
    untouched.
- `crates/filemanager/src/tools/dbmanager/text.rs`:
  - `CANCEL` (~line 209): `"Cancel"`, used by nothing (a duplicate of
    `fm_ui::text::CANCEL`);
  - `SAVE_SHORTCUT` (`"Shortcut: Ctrl+S"`, ~line 845) and
    `EDIT_CONFIG_SHORTCUT` (`"Shortcut: Ctrl+E"`, ~line 962): used by
    nothing;
  - `new_object_tooltip(table)` (~line 880): `"New object in {table} (Ctrl+N)"`,
    tested in `tools/dbmanager/tests.rs` (~line 3738);
  - `KEYBOARD_SHORTCUTS`.
- `crates/filemanager/src/tools/dbmanager/view/shortcuts.rs`: today's seven
  help rows, written inline (U13 replaces them with `text::SHORTCUTS`).
  `view/keys.rs`: what the view binds today (Ctrl+O, F5, Ctrl+R, F8,
  Alt+Left, Alt+Right, Ctrl+F, F6, Shift+F6; Up, Down, Home, End, Enter,
  PageUp, PageDown in the lists).

### Rules that bind this task

1. Nothing a user sees changes: every tooltip, help row and
   `new_object_tooltip` string is byte-identical (the Database Manager's new
   `SHORTCUTS` table is not shown until U13 maps it).
2. One definition per string: no key name written twice, no helper
   re-exported under a second path. Copy-side code only; GPUI keystroke
   specs stay where they are.
3. Ownership (layout §3.5): this task may edit `crates/fm-ui/src/text.rs`
   and the tools' `text.rs` and `tests.rs`; it must not edit
   `crates/fm-ui/src/widgets/`, any `view/`, or `crates/fm-shoot/`.
4. `crates/fm-ui` gains no dependency.
5. `cargo fmt` clean; clippy `pedantic`, `-D warnings`; silence only with a
   scoped `#[expect(clippy::…, reason = "…")]`.
6. Every interactive element stays keyboard reachable and labelled (no
   change here; U13 keeps it).

### What to build

**1. `crates/fm-ui/src/text.rs`** (beside `CANCEL`):

```rust
/// A shortcut's keys: alternatives, each a chord of key names in order.
/// `&[&["F5"], &["Ctrl", "R"]]` is "F5 or Ctrl+R".
pub type Keys = &'static [&'static [&'static str]];

/// Between two alternative chords in a hint.
pub const KEYS_OR: &str = " or ";

/// `keys` as one line: each chord's names joined by `+`, alternatives by
/// [`KEYS_OR`]. An empty `keys` gives "".
#[must_use]
pub fn key_hint(keys: Keys) -> String;

/// A button's tooltip naming its shortcut: "Shortcut: {keys}", or
/// "{tip}. Shortcut: {keys}" with a tooltip.
#[must_use]
pub fn shortcut_tooltip(tip: Option<&str>, keys: &str) -> String;

/// One row of a tool's shortcuts help, as copy. Views map it to the
/// widget's `ShortcutRow`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutText {
    pub keys: Keys,
    pub action: &'static str,
    pub when: &'static str,
    /// Listed only in developer mode.
    pub dev_only: bool,
}
```

`ShortcutText` replaces the Tar Packager's own `ShortcutRow` struct, so the
two tools share one definition (tools never import each other; shared UI
code goes in fm-ui). Each tool's `text.rs` keeps the name its views use:
`pub type ShortcutRow = fm_ui::text::ShortcutText;` (struct literals work
through the alias, so `tarpack/view/shortcuts.rs` compiles unchanged).

**2. Tar Packager** (`crates/filemanager/src/tools/tarpack/text.rs`):

- One `pub const <NAME>: Keys` per `SHORTCUTS` row, in row order:
  `OPEN_KEYS` Ctrl+O, `RELOAD_KEYS` F5 or Ctrl+R, `EDIT_KEYS` Ctrl+E,
  `BUILD_KEYS` Ctrl+Enter, `SHOW_ERRORS_KEYS` F8, `MOVE_KEYS` Up or Down,
  `BROWSE_KEYS` Enter, `CLEAR_KEYS` Delete, `DISMISS_KEYS` Esc (key names
  exactly as the rows spell them today). Each row's `keys` is its constant.
- Replace the `ShortcutRow` struct with the alias above.
- Delete `SHOW_ERRORS_HINT`, `CREATE_ARCHIVE_HINT`, `OPEN_HINT` and
  `SHORTCUTS_OR` (unused; a second source of key words). If a test asserts
  any of them, remove that assertion.
- Keep `BROWSE_KEY` and `CLEAR_KEY` unchanged (U13 switches
  `entry_cells.rs` and deletes them). Add a test that they equal
  `key_hint(BROWSE_KEYS)` and `key_hint(CLEAR_KEYS)`, so they cannot drift
  meanwhile.

**3. Database Manager** (`crates/filemanager/src/tools/dbmanager/text.rs`),
a new "the shortcuts help" section:

- `pub type ShortcutRow = fm_ui::text::ShortcutText;`
- The `Keys` constants and `pub const SHORTCUTS: [ShortcutRow; 15]`, one row
  per constant, in this order (the keyboard map of dbmanager U12; "When"
  words capitalised like the Tar Packager's; Back and Forward are two rows
  with today's view wording; mouse buttons are not keys and are not listed):

| Constant | Keys | Action | When | `dev_only` |
|---|---|---|---|---|
| `OPEN_KEYS` | Ctrl+O | `Open database…` (`\u{2026}`) | `Always` | no |
| `RELOAD_KEYS` | F5 or Ctrl+R | `Reload` | `A database is open` | no |
| `EDIT_CONFIG_KEYS` | Ctrl+E | `Edit config` | `Developer mode is on` | **yes** |
| `SHOW_PROBLEMS_KEYS` | F8 | `Show config problems` | `The config has problems` | no |
| `SAVE_KEYS` | Ctrl+S | `Save (Create on a new object)` | `The sheet has unsaved changes` | no |
| `NEW_KEYS` | Ctrl+N | `New object` | `The table allows creating` | no |
| `SEARCH_KEYS` | Ctrl+F | `Search objects` | `The table is searchable` | no |
| `BACK_KEYS` | Alt+Left | `Back` | `There is an earlier place` | no |
| `FORWARD_KEYS` | Alt+Right | `Forward` | `There is a later place` | no |
| `PANES_KEYS` | F6 or Shift+F6 | `Move between Tables, Objects and the sheet` | `A database is open` | no |
| `LIST_KEYS` | Up, Down, Home or End | `Move in the table list and the object list` | `Focus is in a list` | no |
| `PAGE_KEYS` | PageUp or PageDown | `Previous or next page` | `Focus is in the object list` | no |
| `OPEN_ITEM_KEYS` | Enter | `Open the focused table or object` | `Focus is on a list item` | no |
| `DELETE_KEYS` | Delete | `Delete the focused object…` (`\u{2026}`) | `Focus is on an object and the table allows deleting` | no |
| `ESCAPE_KEYS` | Esc | `Undo the edit in the focused field, or close the picker or a menu` | `A changed field, an open picker or a menu has focus` | no |

  Key names: `Ctrl`, `Shift`, `Alt`, `F5`, `F6`, `F8`, `Left`, `Right`,
  `Up`, `Down`, `Home`, `End`, `PageUp`, `PageDown`, `Enter`, `Delete`,
  `Esc`, and single letters upper-case, as the Tar Packager writes them.
  Each alternative is its own chord (`LIST_KEYS` is
  `&[&["Up"], &["Down"], &["Home"], &["End"]]`). The wording is the
  ui-designer's; they may change words, never the constants' names, before
  approval.
- `new_object_tooltip(table)` builds its parenthesis from
  `key_hint(NEW_KEYS)`; the result is unchanged.
- Delete `SAVE_SHORTCUT` and `EDIT_CONFIG_SHORTCUT` (unused; the button
  adds "Shortcut: ").
- **Delete `CANCEL`.** It is unused and duplicates `fm_ui::text::CANCEL`,
  the app-wide Cancel label (the same choice U3b made for the Pipeline's
  and the Tar Packager's copies). A dbmanager view that needs a Cancel
  label uses `fm_ui::text::CANCEL` (or `ConfirmSpec::new`'s default).

**4. Tests.**

- `crates/fm-ui/src/text.rs`: `tests::key_hint_joins_chords_and_alternatives`
  (`&[&["F5"], &["Ctrl", "R"]]` → `F5 or Ctrl+R`; `&[&["Ctrl", "Enter"]]`
  → `Ctrl+Enter`; a single key; empty → ""),
  `tests::shortcut_tooltip_forms` (`None, "Ctrl+O"` → `Shortcut: Ctrl+O`;
  `Some("Dismiss"), "Esc"` → `Dismiss. Shortcut: Esc`: the strings the
  button's tests expect today).
- `tools/tarpack/tests.rs`: `shortcut_rows_use_keys_constants` (the rows'
  `keys`, in order, equal the nine constants, and the rows are otherwise
  unchanged: compare every action, when and `dev_only` with today's
  literals); `browse_and_clear_keys_match_constants`.
- `tools/dbmanager/tests.rs`: `shortcut_rows_use_keys_constants` (15 rows,
  in the order above, each `keys` its constant, every constant used
  exactly once, only `EDIT_CONFIG_KEYS`'s row `dev_only`);
  `today_bound_rows_keep_their_keys` (the rows for `OPEN_KEYS`,
  `RELOAD_KEYS`, `SHOW_PROBLEMS_KEYS`, `SEARCH_KEYS`, `BACK_KEYS`,
  `FORWARD_KEYS`, `PANES_KEYS` carry the same keys as
  `view/shortcuts.rs::rows()` lists today: Ctrl+O; F5, Ctrl+R; F8; Ctrl+F;
  Alt+Left; Alt+Right; F6, Shift+F6); the existing `new_object_tooltip`
  assertion unchanged.

### `CLAUDE.md`

In the Layout, `fm-ui`'s `text.rs` line (written by L2) gains "and the
key-cap helpers (`Keys`, `key_hint`, `shortcut_tooltip`, `ShortcutText`)".
Nothing else.

## Files

Edit: `crates/fm-ui/src/text.rs`;
`crates/filemanager/src/tools/tarpack/{text.rs, tests.rs}`;
`crates/filemanager/src/tools/dbmanager/{text.rs, tests.rs}`; `CLAUDE.md`
(the one line).

Do not touch: `crates/fm-ui/src/widgets/` (U13 switches the button),
every `view/`, `crates/fm-shoot/`, models, the Pipeline's and the Schedule
Creator's text (they have no shortcuts), `docs/`.

## Acceptance criteria

- `fm_ui::text` has `Keys`, `KEYS_OR`, `key_hint`, `shortcut_tooltip` and
  `ShortcutText`, each defined once; nothing in `crates/filemanager`
  re-exports them.
- Both tools' `SHORTCUTS` rows take their keys from the tool's `*_KEYS`
  constants; the Tar Packager's rows are otherwise unchanged; the Database
  Manager's has the 15 rows above.
- `grep -rn '"Shortcut: ' crates/filemanager/src` finds nothing outside
  tests and `crates/fm-ui/src/widgets/` (U13's); `grep -rn
  'pub const CANCEL' crates/` finds only `crates/fm-ui/src/text.rs`.
- Every tooltip, help row and `new_object_tooltip` reads as before: the
  existing widget, tarpack and dbmanager tests pass without edits other
  than the removed constants' assertions.
- `cargo fmt --all --check`, `cargo clippy --workspace --exclude fm-shoot
  --all-targets -- -D warnings`, `cargo clippy -p fm-shoot --all-targets --
  -D warnings`, `cargo test --workspace --exclude fm-shoot` and
  `cargo test -p fm-shoot` pass.

## Tests proving completion

`fm_ui::text::tests::{key_hint_joins_chords_and_alternatives,
shortcut_tooltip_forms}`;
`tools::tarpack::tests::{shortcut_rows_use_keys_constants,
browse_and_clear_keys_match_constants}`;
`tools::dbmanager::tests::{shortcut_rows_use_keys_constants,
today_bound_rows_keep_their_keys}`.

```sh
cargo test -p fm-ui -p filemanager
cargo test --workspace --exclude fm-shoot
cargo test -p fm-shoot
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## Out of scope

- Views, the button widget, the shortcuts-help widget and its literal
  "or" and "Keyboard shortcuts" (U13 and the ui-designer).
- The unused help-title constants (`SHORTCUTS_BUTTON`, `SHORTCUTS_TITLE`,
  `SHORTCUTS_HEADERS`, `KEYBOARD_SHORTCUTS`): not key names; left as they
  are.
- Binding new keys (dbmanager U6, U8, U12).

## Risks

- A view or test written after this plan may already use a constant this
  task deletes (`CANCEL`, `SAVE_SHORTCUT`, `EDIT_CONFIG_SHORTCUT`, the
  tarpack hints). Grep first; if one is used, switch the use only if it is
  in a file this task may edit, otherwise stop and report.
- Other work may be in flight in `tools/dbmanager/` (the Database Manager's
  U tasks). Add the new section without reformatting the file.
