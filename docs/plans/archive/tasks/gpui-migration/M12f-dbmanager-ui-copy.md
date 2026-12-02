# M12f — Database Manager: every UI string the remaining views need, in `text.rs`

Status: done (archived). Previous status: approved (2026-11-28; dbmanager U3 was blocked on missing copy). M12f landed as 9c0d057 and is approved; the next run does only the section "Review follow-up" below.
Project: gpui-migration   Depends on: M12e (landed)

## Review follow-up (2026-11-29)

**The next run does only this section.** All items are wording only, in
`tools/dbmanager/text.rs` and its tests.

1. **One source for the "gone" sentence.** The `UnknownObject` error copy
   reuses `OBJECT_GONE` ("This object no longer exists. Another program may
   have deleted it."), instead of its own "That item does not exist any
   more…". Test: `copy_unknown_object_is_object_gone`.
2. **Final full stop.** `removal_with_fields` ends with `.`, matching the
   quoted "Will be removed with its fields: Role translator, Position 1."
   Update any test that pins the old text.
3. **No joining in views (decided 2026-11-29).** Views must not
   concatenate copy. Add the composed strings here:
   - `table_crumb_lookup(name: &str)`: "Table: <name> (lookup)";
   - a group heading and its lines stay separate elements (heading, then
     one line per item), so no function is needed for them. Document this
     at `impact_line`.

   Test: `copy_table_crumb_lookup`.
4. **Recorded for dbmanager U9:** `checklist_no_match` lower-cases the
   whole table name ("No genres match"), so a capitalised display name such
   as an acronym ("SKUs") reads oddly ("No skus match"). Leave it as is; U9
   notes it.

Acceptance: the tests pass; fmt (linux job), clippy pedantic,
`cargo test --workspace`.

## Goal

Add to `apps/filemanager/src/tools/dbmanager/text.rs` every user-facing
string the remaining Database Manager views (dbmanager U3 to U12) quote, with
exact wording, so no view writes copy and no view task is blocked on a
missing string.

## Context

Views never write copy; the tool's copy is in `text.rs`, owned by the
backend implementer and unit-tested. `text.rs` already has, among others:

- constants: `TITLE`, `LOADING`, `DETAILS`, `OPEN`, `RELOAD`, `CLOSE`,
  `BACK`, `FORWARD`, `NOT_SET`, `SET_AUTOMATICALLY`, `DATABASE_DEFAULT`,
  `SAVE`, `DISCARD_CHANGES`, `SAVED_SENTENCE`, `CANCEL`, `TRY_AGAIN`,
  `SHOW_MORE`, `LEAVE_*`, `CONFLICT_*`, `CONFIG_RELOADED`, `LINK_*`,
  `DELETE*`, `RECENT`, `READ_ONLY`, `SEVERITY_*`, `REASON_*`;
- functions: `error_message`, `new_button`, `new_title`, `leave_body`,
  `conflict_title`/`_yours`/`_now`/`_others`, `link_counts`,
  `removal_with_fields`, `link_conflict`, `delete_title`,
  `delete_blocked_title`, `deleted_notice`, `delete_conflict`,
  `impact_line`, `backup_line`, `problems_summary`, `position`,
  `created_sentence`, `config_reloaded`, `starter_created`.

**Do not duplicate them.** Where a string below already exists under
another name, keep the existing one and note the mapping in its doc
comment. The wording below is exact unless marked *(planner's wording)*.
Placeholders in `<…>` are function arguments. Use the typographic ellipsis
`…` (U+2026) and the quotes “ ” (U+201C/U+201D) and the en dash – where
shown.

### Strings to add, by the task that uses them

**dbmanager U3 (navigator, lists, location bar, sheet shell)**

- `NO_TABLES`: "This database has no tables to show. The config may hide
  them."
- `list_empty(table: &str)`: "<table> has no objects yet."
- `list_no_match(text: &str)`: "No objects match “<text>”."
- `CLEAR_SEARCH`: "Clear search"
- `CHOOSE_OBJECT`: "Choose an object from the list"
- `CHOOSE_OBJECT_OR_NEW`: "Choose an object from the list, or create one
  with New" *(planner's wording: joins the two quoted parts)*
- `OBJECT_GONE`: "This object no longer exists. Another program may have
  deleted it." (the plans' "This object no longer exists…" is this
  sentence; equal to the `UnknownObject` error copy, so reuse that source)
- `page_range(first: u64, last: u64, total: u64)`: "26–50 of 312"
  (en dash, no spaces)
- `table_crumb(name: &str)`: "Table: <name>"
- `LOOKUP_SUFFIX`: "(lookup)"
- `LOOKUP_TABLE`: "Lookup table"
- `search_placeholder(table: &str)`: "Search <table>"
- `PREVIOUS_PAGE`: "Previous page"; `NEXT_PAGE`: "Next page"
- `back_tooltip(place: &str)`: "Back to <place> (Alt+Left)";
  `forward_tooltip(place: &str)`: "Forward to <place> (Alt+Right)"
- `LOADING_MORE`: "Loading…" (the muted line for later loads; `LOADING`
  stays the plain "Loading")
- **The list-error sentence:** no plan quotes it. Use
  `error_message(&err)` for the read context, with the existing
  `TRY_AGAIN`. Add no new string; record this in the doc of
  `list_empty`.
- `breadcrumb(table: &str, object: &str)`: "<table> / <object>"

**dbmanager U4 (object sheet, read)**

- `HINT_SEPARATOR`: " · "
- `hint_range(min: &str, max: &str)`: "<min> to <max>" (e.g. "1 to 10000",
  "1m to 100h")
- `hint_at_least(min: &str)`: "at least <min>";
  `hint_at_most(max: &str)`: "at most <max>" *(planner's wording, the
  counterpart)*
- `hint_up_to_chars(n: u32)`: "up to <n> characters"
- `HINT_LEAVE_EMPTY`: "Leave empty for not set"
- `MISSING_OBJECT`: "Missing object"
- `bytes(n: u64)`: "<n> bytes"
- `open_object_label(label: &str, table: &str)`: "Open <label> in <table>"
- `REFERENCED_BY`: "Referenced by"
- `show_n_more(n: u32)`: "Show <n> more" (e.g. "Show 25 more")
- `REFERENCED_BY_NONE`: "none"
- `OTHER_FIELDS_CAN_BE_SAVED`: "Other fields can still be saved."
- `problem_message(problem, field)` — the stored-value problems, exact:
  - wrong type: "The stored value is not {a whole number | a number | text
    | a yes/no value | a duration}: {raw}."
  - not bool: "Stored value is {raw}, not 0 or 1. Tick or clear the box to
    replace it."
  - out of bounds: "The stored value is outside this field's limits."
  - dangling reference: "Refers to a missing object ({raw})."

**dbmanager U5 (field editors)**

- `issue_message(issue, field)` — one entry per `FieldIssueCode`, exact:
  - `required`: "Enter a value." (reference: "Choose an object.")
  - `wrongType`: "This kind of value can't be entered here."
  - `notInteger`: "Enter a whole number, like 42."
  - `notReal`: "Enter a number, like 3.5."
  - `notBool`: "Tick or clear the box."
  - `notDuration`: "Enter a duration like 1h30m or 1h 30m, or a number of
    {unit}."
  - `durationPrecision`: "Must be whole {limit}." (e.g. "Must be whole
    minutes.")
  - `belowMin`: "Must be at least {limit}."; `aboveMax`: "Must be at most
    {limit}."
  - `tooShort`: "Must be at least {limit} characters." (limit 1: "Can't be
    empty.")
  - `tooLong`: "Must be at most {limit} characters."
  - `patternMismatch`: "Doesn't match the expected format{: help}." (the
    pattern is shown separately in mono)
  - `notAllowed`: "Choose one of the listed values." (link level: the
    issue's own message)
  - `unique`: "Another object already has this value."
  - `referenceMissing`: "The chosen object no longer exists. Choose
    another." (link level: "This object no longer exists.")
  - `notEditable`: "This field can't be changed."
  - `unknownField`: "This field is no longer available. Reload to
    continue."
- `char_counter(n: u32, max: u32)`: "<n> / <max>" (e.g. "12 / 200")
- `clear_field(field: &str)`: "Clear <field>"; `CLEAR`: "Clear"
- `stored_not_allowed(value: &str)`: "Stored: <value> (not allowed)"
- `EDITED`: "Edited" (if `LINK_EDITED` is the same word, keep one source)
- `duration_hint(unit: &str)`: "Like 1h30m or 1h 30m. A plain number counts
  <unit>."

**dbmanager U6 (save bar, conflicts)**

- `unsaved_count(n: usize)`: "1 unsaved change" / "<n> unsaved changes"
- `NO_UNSAVED_CHANGES`: "No unsaved changes"
- `SAVING`: "Saving…"
- `SAVE_SHORTCUT`: "Shortcut: Ctrl+S"
- `field_issue_line(field: &str, message: &str)`: "<field>: <message>" (the
  error summary)

**dbmanager U7 (reference picker)**

- `CHANGE`: "Change…"; `CHOOSE`: "Choose…"
- `table_empty(table: &str)`: "<table> has no objects." (picker and
  checklist; the list's own empty line is `list_empty`, "… yet.")
- `PICKER_NO_MATCH`: "No objects match"

**dbmanager U8 (create)**

- `CREATE`: "Create"; `CREATING`: "Creating…"
- `new_object_tooltip(table: &str)`: "New object in <table> (Ctrl+N)"
- `REQUIRED`: "Required"
- `NOT_SAVED_YET`: "Not saved yet" (reuse `LINK_NOT_SAVED_YET` if equal)

**dbmanager U9 (many-to-many checklist)**

- `LINKED_ONLY`: "Linked only"; `LINKED`: "Linked"; `OPEN_ACTION`: "Open"
- `NOTHING_LINKED_YET`: "Nothing is linked yet."
- `checklist_no_match(table: &str)`: "No <table> match" (table in lower
  case as the plan's example "No genres match")

**dbmanager U10 (link fields)**

- `link_field_label(field: &str, label: &str)`: "<field> for <label>"
- `SET_WHEN_LINKED`: "Set when linked"

**dbmanager U11 (delete)**

- `DELETE_ELLIPSIS`: "Delete…"
- `delete_description(table: &str, other_rows: u64)`: "This deletes it from
  <table> and changes <N> other rows. A backup of the database is saved
  first." (without other rows: "This deletes it from <table>. A backup of
  the database is saved first.")
- `delete_description_backup_exists(table, other_rows, file: &str)`: the same
  first sentence, then "This session's backup is <file>."
- `ALSO_DELETED`: "Also deleted"; `LINKS_REMOVED`: "Links removed";
  `REFERENCE_CLEARED`: "Reference cleared"; `REFERENCE_RESET`: "Reference
  reset to its default"; `NOT_SHOWN_IN_TOOL`: "Not shown in this tool"
- `links_data_lost`: "The values stored on these links are lost."
- `THROUGH_ABOVE`: "(through the objects above)"
- `at_least(n: u64)`: "at least <n>"; `and_n_more(n: u64)`: "and <n> more"
- `TRIGGERS_WARNING`: "This database has triggers. They may change or
  delete more than is listed here."
- `IF_IT_COULD_BE_DELETED`: "If it could be deleted, this would also
  happen:"
- `delete_blocked_description`: "Other objects still reference it, and the
  database does not allow deleting it while they do. Change or delete those
  first."
- `NOTHING_REFERENCES_IT`: "Nothing else references it."
- Keep `impact_line`; if it does not already build the group lines
  "2 objects in Books (via Author): Dune, Emma", "3 objects in Loans will
  have Member cleared: …" and "2 rows in audit_log (via author_id)", extend
  it so it does.

**dbmanager U12 (keyboard, Edit config)**

- `EDIT_CONFIG`: "Edit config"; `EDIT_CONFIG_SHORTCUT`: "Shortcut: Ctrl+E"
- `KEYBOARD_SHORTCUTS`: "Keyboard shortcuts"
- The shortcuts list rows (action words) used by the help, if U12 lists
  them: take them from `ShortcutRow` actions in U12's keyboard map; any row
  without quoted wording is *(planner's wording)*: the action's button
  label.

### Strings not quoted exactly (recorded)

- The list-error sentence (U3): uses `error_message` (above).
- "Choose an object from the list, or create one with New" (U3): the join
  is the planner's.
- `hint_at_most` (U4): the counterpart of the quoted `at least`.
- `unsaved_count(1)`: "1 unsaved change" (singular, the planner's).

If a view task finds a string still missing after this, it reports the gap;
the planner adds it in a follow-up here.

### Rules that bind this task

- Copy only: constants and pure functions with unit tests. No model or view
  change.
- Exact wording as above; typographic characters as shown.
- fmt (linux job), clippy pedantic, `cargo test --workspace`.

## Files

Edit: `apps/filemanager/src/tools/dbmanager/{text.rs,tests.rs}`.

## Acceptance criteria

- Every item above exists in `text.rs` (or maps to an existing one, noted
  in the doc), with a test for each function's output.
- No view file changes.

## Tests proving completion

`tools::dbmanager::tests::copy_*` — one per function (for example
`copy_page_range`, `copy_unsaved_count_singular_and_plural`,
`copy_issue_message_covers_every_code`, `copy_problem_message`,
`copy_delete_description_with_and_without_backup`).

## Out of scope

- Views (U3–U12), which use these.
