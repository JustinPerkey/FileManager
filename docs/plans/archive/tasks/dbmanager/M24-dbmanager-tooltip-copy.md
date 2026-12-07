# M24 — Database Manager: tooltip copy, the blocked delete's heading, and the tooltip docs

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the planner.
Project: dbmanager (explanatory tooltips)   Depends on: gpui-migration
M14 (landed: `fm_ui::text::{TOOLTIP_MAX_CHARS, button_tooltip}` and
`dbmanager::text::NAV_TOOLTIP`, which you leave as is) and dbmanager M23
(landed: the example config's `tooltip` on Pages and its Books
`description`, which the docs here quote). Blocks: dbmanager U19 and U20.
May run at the same time as pipeline-dbcheck M6 (no shared file).

## Goal

Add every Database Manager tooltip and disabled-reason string the views
need, reword four existing tooltip functions, add the blocked delete
dialog's heading copy, and bring the docs (by-hand check, manual) up to
date with the tooltips and field help.

## Context

### The request (the human, 2026-12-04, approved)

"I want the ability to add tooltips to fields in the toml. Also add
tooltips to the buttons to explain them." Asked which buttons, the human
answered **"Whole app"**. The human also chose to keep field `help` and
add `tooltip` (dbmanager M23), and to show each table's config
`description` as its tooltip in the Tables list. The ui-implementer wires
everything (dbmanager U18–U20); you write the copy and the docs.

### The voice and limits (binding)

- A tooltip says **what happens**: an imperative phrase starting with the
  verb, then the consequence that matters; never the label again; no
  final period.
- Every new explanatory constant and every new reason: at most
  `fm_ui::text::TOOLTIP_MAX_CHARS` (60) characters; a formatted one: its
  fixed text, counted with empty arguments.
- Reasons are composed after the explanation by
  `fm_ui::text::button_tooltip(what, reason, keys)` in the widget (". "
  between parts, never a doubled final mark), so a reason is a phrase on
  its own. Existing reasons stay as they are: `REASON_SAVING` "Wait for
  the save to finish", `REASON_DELETE`, `DELETE_CHECKING` "Checking…",
  `NO_UNSAVED_CHANGES`, `links_done_blocked(heading)`.
- Shortcuts are not part of any string: the view adds them with
  `.shortcut(key_hint(*_KEYS))`.
- The wording below is the approved design; copy it exactly; report a
  doubt, do not reword.

### Rules from `CLAUDE.md`

- The boundary with the ui-implementer is the public API of
  `tools/dbmanager/model.rs` and `text.rs`. **No model change**: the views
  already read `saving()`, history, list paging, `delete_state()`,
  `DeleteDialog::blocking_groups` / `other_groups`,
  `ImpactGroup::{blocks, depth}`, and `listed_tables()`.
- A changed string in `text.rs` must be intended, and the docs that quote
  it change with it. This task changes exactly `back_tooltip`,
  `forward_tooltip`, `new_object_tooltip` and `clear_field`.
- You do not edit view files, with one listed exception below (test
  assertions that quote a string this task changes, so that the
  workspace stays green).
- `cargo fmt` clean; clippy `pedantic`, `-D warnings`.

### What exists (`crates/filemanager/src/tools/dbmanager/text.rs`)

`REASON_SAVING` (~45), `REASON_DELETE` (~51), `ADD_LINK_TOOLTIP` (~465,
unchanged), `edit_links_tooltip`, `links_done_tooltip`,
`links_done_blocked` (~478–493, unchanged), `DELETE_CHECKING` (~519),
`PREVIOUS_PAGE` / `NEXT_PAGE` (~675, the pager's accessible names,
unchanged), `back_tooltip` / `forward_tooltip` (~715), `show_n_more(n:
u32)` (~861), `clear_field` (~949), `NO_UNSAVED_CHANGES` (~965),
`change_reference_tooltip` (~989, unchanged), `new_object_tooltip`
(~1018), the U11 delete constants (`ALSO_DELETED`, `THROUGH_ABOVE`, …
~1047), `BACK_KEYS` / `FORWARD_KEYS` (~1114), `NAV_TOOLTIP` (from M14).
The copy tests are in `tools/dbmanager/tests.rs`, modules `copy_m12f`
(~3709) and `copy_m12h` (~4033).

### Copy to add: the frame, navigation and lists

| Constant / function | Text |
| --- | --- |
| `OPEN_TOOLTIP` | "Choose a SQLite database file to open" |
| `open_recent_tooltip(path: &str) -> String` | "Open {path}" (the recent list's entries are display strings in `DbmanagerSnapshot::recent`) |
| `RECENT_TOOLTIP` | "Open a database you used recently" |
| `RELOAD_TOOLTIP` | "Read the config and the database again" |
| `CLOSE_TOOLTIP` | "Close the open database" |
| `EDIT_CONFIG_TOOLTIP` | "Open the config in your editor (a starter if none)" |
| `BUSY_RETRY_TOOLTIP` | "Send the refused request again" |
| `SCHEMA_RELOAD_TOOLTIP` | "Read the changed database structure" |
| `CONFIG_RELOAD_TOOLTIP` | "Read the changed config now" |
| `PROBLEMS_WHAT` | "the config's problems" |
| `TABLES_WHAT` | "the list of tables" |
| `NO_BACK` (reason) | "Nothing to go back to" |
| `NO_FORWARD` (reason) | "Nothing to go forward to" |
| `crumb_tooltip(table: &str) -> String` | "Show the list of {table}" |
| `LIST_RETRY_TOOLTIP` | "Read this page of the list again" |
| `CLEAR_SEARCH_TOOLTIP` | "Empty the search and list every object" |
| `PREVIOUS_PAGE_TOOLTIP` | "Show the previous page of objects" |
| `NEXT_PAGE_TOOLTIP` | "Show the next page of objects" |
| `FIRST_PAGE` (reason) | "This is the first page" |
| `LAST_PAGE` (reason) | "This is the last page" |
| `GONE_BACK_TOOLTIP` | "Go back to where you were" |
| `CREATE_CLOSED_BACK_TOOLTIP` | "Leave this form; nothing was created" |
| `SHEET_RETRY_TOOLTIP` | "Read this object again" |

### Copy to add: the sheet, editing, pickers, links, dialogs

| Constant / function | Text |
| --- | --- |
| `DELETE_TOOLTIP` | "See what deleting this object affects, then confirm" |
| `SAVE_TOOLTIP` | "Write every change on this sheet in one step" |
| `DISCARD_TOOLTIP` | "Put every field and link back as stored" |
| `CREATE_TOOLTIP` | "Add the new object to the database" |
| `CANCEL_NEW_TOOLTIP` | "Close the form without creating anything" |
| `REAPPLY_TOOLTIP` | "Keep your values over the newer stored ones" |
| `DISCARD_MINE_TOOLTIP` | "Drop your values and show the stored ones" |
| `DELETE_CONFIRM_TOOLTIP` | "Delete it and everything listed above" |
| `DELETE_CANCEL_TOOLTIP` | "Close without deleting anything" |
| `DELETE_CLOSE_TOOLTIP` | "Close this message" |
| `LEAVE_DISCARD_TOOLTIP` | "Drop the unsaved changes and go on" |
| `LEAVE_KEEP_TOOLTIP` | "Stay here with your changes kept" |
| `PICKER_RETRY_TOOLTIP` | "Search again" |
| `PICKER_MORE_TOOLTIP` | "Add the next objects to this list" |
| `LIST_WHAT` | "this list" |
| `LIST_READ_RETRY_TOOLTIP` | "Read this list again" |
| `show_more_tooltip(n: u32) -> String` | "Add {n} more objects to this list"; for `n == 1`, "Add 1 more object to this list" (decided here: singular, as `show_n_more` and the other counts) |
| `LINK_REAPPLY_TOOLTIP` | "Stage your change to this link again" |
| `LINK_DISCARD_TOOLTIP` | "Drop your change to this link" |
| `SUMMARY_ITEM_TOOLTIP` | "Go to this field" |

### Copy to change (reworded; the old texts go)

| Function | Today | Becomes | Why |
| --- | --- | --- | --- |
| `back_tooltip(place)` | "Back to {place} (Alt+Left)" | "Back to {place}" | the view adds `BACK_KEYS` through `.shortcut`, like every button |
| `forward_tooltip(place)` | "Forward to {place} (Alt+Right)" | "Forward to {place}" | same, `FORWARD_KEYS` |
| `new_object_tooltip(table)` | "New object in {table}" | "Open a blank form for a new object in {table}" | explains, not repeats the label |
| `clear_field(field)` | "Clear {field}" | "Set {field} to Not set" | same |

Update the doc comments of the four. In `tests.rs`, the assertions that
quote the old texts change to the new ones (`copy_m12f`
`copy_list_and_location_strings` ~3774–3777, `copy_editor_strings`
~3921, ~3961), and nothing else in them.

**The one view-file exception.** `view/tests/picker.rs` ~246 asserts
`fm_ui::probe::tooltip("db-clear-publisher_id") == Some("Clear Publisher")`;
change that literal to `Some(text::clear_field("Publisher").as_str())`
(or the equivalent), and touch nothing else under `view/`. The other view
tests that read these tooltips build their expectation from the `text`
functions (`view/tests.rs` ~2913, `view/tests/keys.rs` ~313) and follow on
their own; `view/tests.rs`'s `back_tooltip_*` tests compare place names,
not tooltips. Run the whole `tools::dbmanager` suite to find any other
literal; if one exists outside `view/tests/picker.rs`, update its literal
the same way and list it in your report.

Interim effect, accepted: until dbmanager U19 lands, the Back and Forward
buttons' tooltips no longer name their key (the view still calls
`.tooltip(back_tooltip(..))` without `.shortcut`). Land U19 in the same
PR as this task.

### Copy to add: the blocked delete's heading

In a blocked delete the view today files every blocking group under
"Also deleted" (`ALSO_DELETED`), which is wrong: those objects block the
delete and are not deleted. dbmanager U20 puts them under a heading of
their own. Next to the U11 delete constants:

```rust
/// The blocked delete dialog's first heading: the groups that block it.
pub const BLOCKING_DELETE: &str = "Blocking the delete";
/// After a blocking group reached through other objects (depth 2 or
/// more): those objects are in the list below it.
pub const THROUGH_BELOW: &str = "(through the objects listed below)";
```

These two are labels, not tooltips: the 60-character test does not apply
to them; assert their exact text.

### The copy-length test

`tooltip_copy_fits` in `tools/dbmanager/tests.rs` (a new `mod
copy_tooltips` is fine): every constant in the two "add" tables and the
fixed text of every new or reworded function (`open_recent_tooltip("")`,
`crumb_tooltip("")`, `show_more_tooltip(0)` minus its number,
`back_tooltip("")`, `forward_tooltip("")`, `new_object_tooltip("")`,
`clear_field("")`) is non-empty, at most `TOOLTIP_MAX_CHARS` characters,
and does not end with "."; the failure message names the item. Plus
`tooltip_copy_exact` with every text above, and the two delete headings.

### Docs

- `docs/dbmanager-e2e.md`:
  - Step 8, the Northwind Press part: it now reads "… the dialog says it
    cannot be deleted, has no **Delete** button, and lists, under
    *Blocking the delete*, *2 objects in book (via Publisher): The Quiet
    Harbour, Salt and Iron*; it shows no *Also deleted*." Keep the rest of
    the step.
  - A new step 17 at the end of "Steps" (do not renumber: steps refer to
    each other by number), "Tooltips and field help", run at the minimum
    window size (drag the window to its smallest, 800×560): hover
    **Reload**: it explains and ends *Shortcut: F5 or Ctrl+R*; with no
    history, hover **Back**: it says *Nothing to go back to*; hover
    **Books** in the Tables list: *Every title the press publishes, in
    print or not*; open a book: the label *pages* has a dashed underline
    (the Author reference's is solid); hover it: *Pages in the print
    edition*; Tab into its field: the same text shows above the label
    without hovering, and goes when focus leaves the field; then, in each
    other tool, hover one button (Pipeline: **Run all…** with no folder,
    which says why it is unavailable; Tar Packager: **Open…**; Schedule
    Creator: **Add to XML…**). Every tooltip is fully inside the window
    and readable. Result: _(fill in)_
  (The example sets no `display_name` for `pages`, so its label is the
  column name, *pages*.)
- `docs/manual/user-manual.md`:
  - "The window" (Getting started), after the paragraph on the tool
    list: "Hover over a tool's name or any button to see what it does.
    When a button is unavailable, its tooltip also says why."
  - Database Manager, "Tables and objects": after the bullet on choosing
    a table, "Hover over a table in **Tables** to read its description,
    when the config gives one."; in the bullet on the object's sheet,
    after "the field's help", add: "A field whose label is underlined with
    dashes has more help: hover the label, or move to the field with
    **Tab**, to read it."
  - "Deleting an object": "lists what blocks it" becomes "lists what
    blocks it under *Blocking the delete*".
- `docs/dbmanager.md`: no change (it lists no config keys and no tooltip
  copy; checked).

## Files

Edit: `crates/filemanager/src/tools/dbmanager/text.rs`,
`crates/filemanager/src/tools/dbmanager/tests.rs`, the one assertion in
`crates/filemanager/src/tools/dbmanager/view/tests/picker.rs`,
`docs/dbmanager-e2e.md`, `docs/manual/user-manual.md`.

Do not touch: `model.rs`, `fixtures.rs`, any other `view/` file,
`NAV_TOOLTIP` (M14's), fm-ui, `docs/dbmanager-config.md` (M23's),
`DESIGN.md`, screenshots.

## Acceptance criteria

- Every constant and function in the two "add" tables, the four reworded
  functions and the two delete headings exist with exactly the texts
  above; `show_more_tooltip(1)` and `show_more_tooltip(3)` read as
  specified.
- `tooltip_copy_fits` and `tooltip_copy_exact` pass; the updated
  assertions pass; `cargo test --workspace` is green.
- No other string in `text.rs` changes (`git diff` shows only additions
  and the four rewordings).
- The e2e step 8 and new step 17 and the three manual edits read as above.

## Tests proving completion

`tools::dbmanager::tests::copy_tooltips::{tooltip_copy_fits,
tooltip_copy_exact, delete_headings}` and the updated `copy_m12f`
assertions; the updated `view::tests::picker::clear_sets_not_set`.

```sh
cargo test -p filemanager tools::dbmanager
cargo test --workspace
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## Out of scope

- Wiring any tooltip, reason or heading into the views (dbmanager U19,
  U20); the field help widgets (U18).
- The config key and the description rule (dbmanager M23).
- `NAV_TOOLTIP` (gpui-migration M14).
- Running the by-hand check (layout L6's Windows run).

## Risks

- The manual and the e2e step describe behaviour that lands with the UI
  tasks (U18–U20); the docs merge in the same PR as those tasks, before
  any release.
- `crates/fm-shoot/src/scenarios/` may quote a reworded tooltip: grep it
  for "Clear ", "New object in" and "(Alt+Left)"; if it does, report it
  (it is the ui-implementer's file) rather than editing it.
