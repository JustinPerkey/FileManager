# U19 — Database Manager: explanatory tooltips on the frame, navigation and lists

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the ui-designer.
Project: dbmanager (explanatory tooltips)   Depends on: **gpui-migration U17** (fm-ui: `FmButton::reason`, `MenuButton::reason`, `probe::controls`, `Disclosure::{tooltip_what, tag}`, banner and help-button tooltips), **dbmanager M23** (the `description` rule: trimmed, cut at 400, and the example config's `[tables.book] description`) and **dbmanager M24**: the copy below in `tools/dbmanager/text.rs`. Also **gpui-migration M26** (landed): `fm_ui::probe::controls()` lists only the controls of the latest draw, even without `begin_frame`, and its record no longer grows. Stop and report if any is missing. Parallel with dbmanager U18 (disjoint view files; each adds one `mod` line to `view/tests.rs`); dbmanager U20 runs after both.

Amended 2026-12-04 (planner, after the U17 review): depends on gpui-migration M26; call `fm_ui::probe::begin_frame()` before each draw whose `probe::controls()` (or `probe::tooltip`) you read, as fm-ui's own tests do.

**Same PR as dbmanager M24.** M24 drops the inline "(Alt+Left)" and
"(Alt+Right)" from `back_tooltip` and `forward_tooltip`; until this task
adds `.shortcut(key_hint(BACK_KEYS))` / `FORWARD_KEYS` to Back and
Forward, their tooltips name no key. This task lands in the same PR as
M24, never in a later one.

Amended 2026-12-04 to match M14's probe API (ui-designer): M23 and M24's numbering confirmed; the
same-PR rule above added. This task calls no probe function but
`controls` and `tooltip`.

## Goal

Give every button of the Database Manager's frame, navigation and object
list an explanatory tooltip, with the reason when it is disabled, and
show each table's config `description` as the tooltip of its item in the
Tables list.

## Context

### The request (the human, 2026-12-04)

"I want the ability to add tooltips to fields in the toml. Also add
tooltips to the buttons to explain them". Asked which buttons, the human
answered, by direct answer: **"Whole app"**: every button in every tool
(Pipeline, Tar Packager, Schedule Creator, Database Manager) and the app
chrome gets an explanatory tooltip.

Asked whether tables get help too, the human answered, by direct answer
(2026-12-04): **"Yes, from description (Recommended)"**: each table's
existing config `description` becomes its tooltip in the Tables list; no
new config key. Asked about values with nothing to focus: **"Hover
only"**: no new Tab stops for help.

### The table description tooltip (binding)

- **Source.** `TableView::description: Option<String>` of each table
  `DbmanagerModel::listed_tables()` returns (the config's `[tables.<t>]
  description`; after M23 it is trimmed, keeps its line breaks, and is
  cut at 400 characters plus "…"). Carry it into the nav data: add
  `description: Option<SharedString>` (or `String`) to `NavItem` in
  `view/workspace.rs`, filled where `NavItem` is built from
  `listed_tables()`.
- **Where.** The table's item in the Tables list (`view/table_nav.rs`,
  the row tagged `db-table-{name}`), on hover. Use the help tooltip,
  `fm_ui::widgets::help_tooltip(text)` (gpui-migration U17: wraps at
  360 px, keeps line breaks), not `tooltip_view`, since a description can
  be a sentence or two.
- **Composition.** The tooltip text is
  `fm_ui::text::button_tooltip(item.description.as_deref(),
  data.saving.then_some(text::REASON_SAVING), None)`: at rest the
  description alone; while a save runs the description, then the reason
  (". " between, no doubled period); with no description, no tooltip at
  rest and `REASON_SAVING` while saving (today's behaviour). The same
  composed text goes to `tag_with_tooltip` so `probe::tooltip` reads it;
  when it is `None`, attach no tooltip.
- **At rest nothing changes:** no underline, icon or colour on the item;
  the row's opacity while saving stays as is.
- **Keyboard.** The Tables list stays one Tab stop with a cursor row;
  the description is hover only (gpui-component has no focus tooltip and
  the human ruled out new Tab stops). The item's accessible label stays
  the table's display name.
- **Not** in the location bar, the list heading or the sheet header.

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

### Inventory and copy (`crates/filemanager/src/tools/dbmanager/text.rs`)

| Control (tag) | File | Label | Today | Tooltip (`what`) + shortcut | Reason (only while disabled or busy) |
| --- | --- | --- | --- | --- | --- |
| `db-empty-open` (primary) | `empty.rs` | Open database… | Shortcut: Ctrl+O | `OPEN_TOOLTIP` "Choose a SQLite database file to open" + `OPEN_KEYS` | — |
| `db-empty-recent-{i}` | `empty.rs` | file name | the path | `open_recent_tooltip(path)` "Open {path}" (tag it; today it has only a debug selector) | — |
| `db-recent` (menu button) | `header.rs` | Recent | — | `RECENT_TOOLTIP` "Open a database you used recently" | — |
| `db-open` | `header.rs` | Open database… | Shortcut: Ctrl+O | `OPEN_TOOLTIP` + `OPEN_KEYS` | — |
| `db-reload` | `header.rs` | Reload | shortcut; saving: `REASON_SAVING` only | `RELOAD_TOOLTIP` "Read the config and the database again" + `RELOAD_KEYS` | saving: `REASON_SAVING` |
| `db-close` | `header.rs` | Close database | — | `CLOSE_TOOLTIP` "Close the open database" | — |
| `db-edit-config` (developer mode) | `header.rs` | Edit config | Shortcut: Ctrl+E | `EDIT_CONFIG_TOOLTIP` "Open the config in your editor (a starter if none)" + `EDIT_CONFIG_KEYS` | — |
| `db-shortcuts` (help) | `header.rs` | Keyboard shortcuts | — | the widget's own (U17) | — |
| `db-config-closed-edit` (banner action, developer mode) | `banners.rs` | Edit config | — | `EDIT_CONFIG_TOOLTIP` + `EDIT_CONFIG_KEYS` | — |
| `db-busy-try-again` (banner action) | `banners.rs` | Try again | — | `BUSY_RETRY_TOOLTIP` "Send the refused request again" | — |
| `db-schema-reload` (banner action) | `banners.rs` | Reload | — | `SCHEMA_RELOAD_TOOLTIP` "Read the changed database structure" | — |
| `db-config-changed-reload` (banner action) | `banners.rs` | Reload | — | `CONFIG_RELOAD_TOOLTIP` "Read the changed config now" (tag it) | — |
| Banners: Dismiss, Details | `banners.rs` | — | "Dismiss" | the banner's own (U17) | — |
| `db-config-problems-toggle` (disclosure) | `config_problems.rs` | n errors, n warnings | — | `.tooltip_what(PROBLEMS_WHAT)` ("the config's problems"); `Disclosure::tag` | — |
| `db-nav-disclosure` (disclosure) | `workspace.rs` | table name | — | `.tooltip_what(TABLES_WHAT)` ("the list of tables"); `Disclosure::tag` | — |
| `db-back` | `location_bar.rs` | Back | "Back to {place} (Alt+Left)"; saving: reason only | `back_tooltip(place)` "Back to {place}" + `BACK_KEYS` | nothing behind: `NO_BACK` "Nothing to go back to"; saving: `REASON_SAVING`. With nothing behind: no "what" (no `back_tooltip`), only `NO_BACK` and the key, and `NO_BACK` wins over `REASON_SAVING` (as implemented in 61a40ac) |
| `db-forward` | `location_bar.rs` | Forward | "Forward to {place} (Alt+Right)" | `forward_tooltip(place)` "Forward to {place}" + `FORWARD_KEYS` | `NO_FORWARD` "Nothing to go forward to"; saving. As Back: with nothing ahead, only `NO_FORWARD` and the key, and `NO_FORWARD` wins over `REASON_SAVING` |
| `db-crumb-table` | `location_bar.rs` | table name | saving: reason only | `crumb_tooltip(table)` "Show the list of {table}" | saving |
| `db-new` | `object_list.rs` | New {object} | "New object in {table}. Shortcut: Ctrl+N" | `new_object_tooltip(table)` "Open a blank form for a new object in {table}" + `NEW_KEYS` (tag it) | saving |
| `db-list-retry` | `object_list.rs` | Try again | — | `LIST_RETRY_TOOLTIP` "Read this page of the list again" (tag it) | — |
| `db-clear-search` | `object_list.rs` | Clear search | — | `CLEAR_SEARCH_TOOLTIP` "Empty the search and list every object" (tag it) | — |
| `db-page-prev`, `db-page-next` (icon-only) | `object_list.rs` | Previous page / Next page | the label | `.icon_only(icon, PREVIOUS_PAGE_TOOLTIP)` "Show the previous page of objects" / `NEXT_PAGE_TOOLTIP` "Show the next page of objects"; accessible names stay `PREVIOUS_PAGE` / `NEXT_PAGE` | `FIRST_PAGE` "This is the first page" / `LAST_PAGE` "This is the last page" |
| `db-gone-back` | `sheet.rs` | Back | — | `GONE_BACK_TOOLTIP` "Go back to where you were" + `BACK_KEYS` | — |
| `db-create-closed-back` | `sheet.rs` | Back | — | `CREATE_CLOSED_BACK_TOOLTIP` "Leave this form; nothing was created" | — |
| `db-sheet-failed-retry` (banner action) | `sheet.rs` | Try again | — | `SHEET_RETRY_TOOLTIP` "Read this object again" (tag it) | — |

Notes:

- `back_tooltip` and `forward_tooltip` lose the inline "(Alt+Left)" in
  M24; the key comes through `.shortcut(key_hint(BACK_KEYS))`, as every
  other button's. The shortcuts help row is unchanged.
- The Back/Forward buttons are disabled with no history: today they then
  have **no** tooltip; now they say why.
- Object rows are not buttons: their tooltips (the saving reason) are
  unchanged. Table rows in the Tables list are not buttons either; they
  gain the description tooltip above and keep the saving reason
  (appended after the description).

### Model and copy API (read only)

`crates/filemanager/src/tools/dbmanager/model.rs`: `listed_tables()`
(returns `Vec<&TableView>`; read `TableView::description`, from
`fm_dbmanager::model::TableView`), `saving()`, the places
and history (`can_back`, `can_forward`, `back_place`, `forward_place` as
the view reads them today through `location_bar::Data`), list state
(`page_offset`, `total`). `text.rs`: the constants and functions above,
the existing labels, `REASON_SAVING`, `*_KEYS`. `fm_ui::text::button_tooltip`
and `fm_ui::widgets::help_tooltip` (gpui-migration U17, M14).
`crates/filemanager/src/tools/dbmanager/fixtures.rs`: `FixtureEnv`, whose
configs are built from `examples/dbmanager/example.toml` (book has a
description after M23; author has none).

## Files

Edit: `crates/filemanager/src/tools/dbmanager/view/{header.rs, empty.rs,
banners.rs, config_problems.rs, workspace.rs, table_nav.rs,
location_bar.rs, object_list.rs, sheet.rs}`; create `view/tests/tooltips_frame.rs` and add
its `mod` line to `view/tests.rs`. Update existing tests in
`view/tests.rs` and `view/tests/*.rs` that quote an old tooltip of a
control listed above (to the new constants), and nothing else in them.

Do not touch: `view/{field_row.rs, values.rs, link_fields.rs}` (dbmanager
U18), `view/{delete.rs, save_bar.rs, conflict.rs, leave.rs, picker.rs,
editors.rs, referenced_by.rs, linked_objects.rs, checklist.rs,
error_summary.rs}` (dbmanager U20), `model.rs`, `text.rs`, `fixtures.rs`
(backend: report a gap), `crates/fm-ui/`, `DESIGN.md`, `docs/`,
`CLAUDE.md`.

## Skill

No `critique` (no hover state is captured; renders are owed to layout
L6). Read `reference/craft-floor.md` before editing; extend the
established world; do not run `shape`.

## Acceptance criteria

- Each control in the table shows its tooltip; exact checks at least for
  `db-reload` (enabled with keys; saving with the reason), `db-back` with
  no history (`NO_BACK`), `db-back` after one navigation ("Back to …" +
  Alt+Left), `db-page-prev` on the first page, `db-new` with its keys,
  and a banner action.
- Hovering the Books item in the Tables list shows the book table's
  description (exactly `TableView::description`, read from the model in
  the test, never a literal); while a save runs it is the description
  then `REASON_SAVING`, composed by `button_tooltip`; the Authors item
  (no description) has no tooltip at rest and `REASON_SAVING` while
  saving. Read through `probe::tooltip("db-table-book")` and
  `probe::tooltip("db-table-author")`.
- In every state below, every control of the table above that is drawn
  has a non-empty tooltip: read `probe::controls()` and check the entries
  whose ids are this task's (the table's ids and the banners' dismiss and
  details). The test that **every** control of the tool has one is
  dbmanager U20's, which runs after this task and U18.
- No Tab stop added or removed; the existing tests stay green.

## Tests proving completion

In `crates/filemanager/src/tools/dbmanager/view/tests/tooltips_frame.rs`:
`frame_buttons_have_tooltips` (one block per state below),
`reload_tooltip_and_saving_reason`, `back_forward_say_why_disabled`,
`back_tooltip_names_place_and_key`, `pager_tooltips`,
`banner_actions_explain`, `disclosures_explain`,
`table_item_shows_description` (at rest and while saving, with and
without a description).

```sh
cargo test -p filemanager tools::dbmanager::view
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## States covered

Tables list items: with a description, without one, each at rest and
while saving.
No database (with and without recent databases; an open failure); a
database open at three, two and one pane widths (the nav disclosure);
loading list; empty list; no search match; a list read error; paging;
an object open; a gone object; a failed sheet; the create-closed sheet;
saving; developer mode on; each banner (busy, schema changed, config
changed, config failed closed, read-only database, state warning, a
notice).

## Out of scope

The sheet's editing controls and dialogs (dbmanager U20); field help
(dbmanager U18); copy wording (backend); screenshots.
