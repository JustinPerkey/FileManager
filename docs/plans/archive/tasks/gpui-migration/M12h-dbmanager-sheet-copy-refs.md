# M12h — Database Manager: the sheet's composed copy, and Referenced by's own error

Status: done (archived). Previous status: approved (2026-12-02; from the dbmanager U4 review of 5e8e247)
Project: gpui-migration   Depends on: M12g (landed as 89a985b), dbmanager U4 (landed as 5e8e247). Lands before the dbmanager U4 review follow-up.

## Goal

Give the Database Manager's object sheet the copy it currently writes or
joins itself, and give each "Referenced by" entry its own error, so the view
no longer has to guess which failure is its own. The changes are in the
copy (`apps/filemanager/src/tools/dbmanager/text.rs`) and the model
(`apps/filemanager/src/tools/dbmanager/model.rs`).

This task changes no view code. The view adopts it in a later UI run.

## Context

Read `CLAUDE.md` (layout of `apps/filemanager/src/tools/dbmanager/`,
invariants). Then read:

- in `text.rs`, the `// U4: object sheet, read` section (`HINT_SEPARATOR`,
  `HINT_LEAVE_EMPTY`, `REFERENCED_BY_NONE`, `OTHER_FIELDS_CAN_BE_SAVED`,
  `hint_range`, `hint_at_least`, `hint_at_most`, `hint_up_to_chars`,
  `problem_message`), `IssueContext` and `duration_hint` in the U5 section,
  and `READ_ONLY` (the Read-only tag word);
- in `model.rs`, the referenced-by section (`// ---- referenced by ----`:
  `RefList`, `referenced_by`, `open_referenced_by`, `close_referenced_by`,
  `show_more_referenced_by`, `fetch_refs`, `refs_done`), and the error
  helpers `fail`, `db_view_error` and `fail_db`;
- in `view/values.rs` (read only; do not edit it), `KEY_TAG`,
  `SET_WHEN_CREATED_TAG`, `refby_title`, `field_data` (the problem line)
  and `hint`. They show the behaviour this task moves into `text.rs`.

### The rule this task serves

Copy comes only from `text.rs`, and a view never joins copy: every string
the view displays is one `text.rs` constant or one `text.rs` function
result. A composed string gets its own `text.rs` function. Today the U4 view
breaks this in four places, listed below. Each needs a `text.rs` item that
returns the finished string.

### 1. Tag words and the Referenced-by title

Add to the U4 section of `text.rs`:

| Name | Text |
|---|---|
| `KEY_TAG` | `"Key"` (the tag on a key field) |
| `SET_WHEN_CREATED_TAG` | `"Set when created"` (the tag on a create-only field) |

and

```rust
/// The title of one "Referenced by" entry: "Books · via Author · 2".
/// A zero count reads "none": "Books · via Author · none".
#[must_use]
pub fn refby_title(table: &str, via: &str, count: u64) -> String;
```

The separator is `HINT_SEPARATOR` (`" \u{b7} "`). `table` is the referencing
table's display name and `via` the relation's display name, both passed in
as given.

### 2. The hint line

**Decided: `text.rs` builds the whole hint line, and also owns the rule for
when "Leave empty for not set" appears.** The view gets one `Option<String>`
and draws it as it is. The rule moves here so that U5's editors use the same
line, and so that it has a unit test.

```rust
/// What a field's hint line says. Build it with [`HintParts::read`] and
/// override fields with struct update syntax.
#[derive(Clone, Copy, Debug, Default)]
pub struct HintParts<'a> {
    /// The config's help text. It is trimmed, and blank help is left out.
    pub help: Option<&'a str>,
    /// The bounds, as the rule holds them (already formatted, e.g. "1m").
    pub min: Option<&'a str>,
    pub max: Option<&'a str>,
    pub max_length: Option<u32>,
    /// The duration unit's name ("minutes"). Set only by the editors (U5);
    /// the read view leaves it `None`, so it shows no unit.
    pub duration_unit: Option<&'a str>,
    /// Ends the line with "Leave empty for not set".
    pub leave_empty: bool,
}

impl<'a> HintParts<'a> {
    /// The parts the sheet shows for `field`. `editable_table` is false
    /// when the table or the database is read-only (the view's
    /// `table_read_only_reason(..).is_none()`).
    #[must_use]
    pub fn read(field: &'a FieldView, editable_table: bool) -> Self;
}

/// The hint line: the parts that are present, joined with `HINT_SEPARATOR`;
/// `None` when no part is.
#[must_use]
pub fn hint_line(parts: &HintParts<'_>) -> Option<String>;
```

`HintParts::read` keeps the view's current rules exactly:

- `help` is `field.help`.
- `min`, `max` and `max_length` come from `field.rule`.
- `duration_unit` is `None`. The duration hint is editing guidance, which
  U5 adds.
- `leave_empty` is true only when all of these hold: `editable_table`, the
  field's mode is `FieldMode::Editable`, `field.rule.nullable`, the field is
  not a reference (`field.foreign_key.is_none()`), and its kind is neither
  `FieldKind::Bool` nor `FieldKind::Blob`.

`hint_line` puts the parts in this order:

1. the help (trimmed; left out when blank);
2. the bounds: `hint_range(min, max)`, `hint_at_least(min)` or
   `hint_at_most(max)`, whichever applies;
3. `hint_up_to_chars(max_length)`;
4. `duration_hint(unit)`;
5. `HINT_LEAVE_EMPTY`.

The book fixture's `pages` field gives `"1 to 10000 · Leave empty for not
set"`, as the view gives today.

`FieldView` is `fm_dbmanager::model::FieldView`. `FieldMode` is
`fm_dbmanager::config::FieldMode`. `FieldKind` is already imported.

### 3. The problem line

The view builds the first problem line by pushing `' '` and
`OTHER_FIELDS_CAN_BE_SAVED` onto `problem_message(..)`. That is the same
joining. Add:

```rust
/// The problem line under a field. `other_fields` appends "Other fields
/// can still be saved." (the view passes true for the sheet's first problem
/// when the table is editable).
#[must_use]
pub fn problem_line(problem: ValueProblem, kind: FieldKind, raw: &str, other_fields: bool) -> String;
```

It is `problem_message(problem, kind, raw)`, then, when `other_fields` is
true, a space and `OTHER_FIELDS_CAN_BE_SAVED`. Keep `problem_message`
public.

### 4. Referenced by's own error

**The problem.** `RefList` has no error. `refs_done` sends a failed read to
the model-wide `error` (`fail_db` / `fail`). The view then guesses that an
open entry with no items, not loading, plus any model-wide error, is this
entry's failure. An unrelated failure, such as a failed save, then shows
inside Referenced by. A failed "Show more" (items already loaded) does not
show there at all.

**The change.** This follows what M12g did for `ListState::error`.

- Add `pub error: Option<ViewError>` to `RefList`. Its doc comment is "The
  last read of this entry failed; cleared by the next read". `ViewError`
  is `Eq`, so `RefList` keeps its derives.
- `fetch_refs` clears it when it starts a read, together with setting
  `loading`.
- `refs_done` sets it on `Ok(Err(e))` (through `db_view_error`, so the
  config location is included) and on `Err(e)` (`e.into()`). It clears it on
  success. On failure, the items read so far stay as they are.
- **Decided: a Referenced-by read failure no longer sets the model-wide
  `error`.** It does not bump `error_generation` and does not set
  `FocusHint::ErrorBanner`. The failure is shown inside its own entry,
  next to its own Try again, so the banner would repeat it out of place.
  This matches the list decision in M12g. The same reasoning holds: the
  error belongs to one region that has its own retry.
- A stale reply (an older `seq`, or an entry closed or cleared since)
  changes nothing, as today.
- Add the retry:

  ```rust
  /// Reads the page that failed again: the first page when nothing was read,
  /// else the next one. Does nothing unless the entry is open, not loading,
  /// and has an error.
  pub fn retry_referenced_by(&mut self, relation: &str, cx: &mut Context<Self>);
  ```

  It reads at offset `items.len()`, as `show_more_referenced_by` does, and
  reuses that method's lookup of the object key and the referencing table.
  Factor the lookup into a private helper if both need it. A retry
  therefore keeps the rows already loaded. `open_referenced_by` cannot be
  the retry, because it drops them. `show_more_referenced_by` cannot be the
  retry either: after a first-page failure `total` is 0, so it does
  nothing.

Every other failure path (object, list, save, delete, picker, many-to-many,
config) keeps using the error it uses now.

## Files

- Edit: `apps/filemanager/src/tools/dbmanager/text.rs`,
  `apps/filemanager/src/tools/dbmanager/model.rs`,
  `apps/filemanager/src/tools/dbmanager/tests.rs`.
- Do not touch: `tools/dbmanager/view/`, which the U4 follow-up owns. It
  keeps its own `KEY_TAG`, `SET_WHEN_CREATED_TAG`, `refby_title` and `hint`
  until then. Two items with the same name in different modules do not
  clash. Also leave alone the other tools, `crates/` and `docs/plans/`.
- If changing the model breaks a view test under `tools/dbmanager/view/`,
  mark that test
  `#[ignore = "dbmanager U4 follow-up: Referenced by error moves to RefList"]`.
  An example is a test that relied on the model-wide error for a
  Referenced-by failure. Do not edit view code, and name the test in the
  PR.

## Acceptance criteria

- `text::KEY_TAG`, `text::SET_WHEN_CREATED_TAG`, `text::refby_title`,
  `text::HintParts` (with `read`), `text::hint_line` and
  `text::problem_line` exist and give the stated text.
- `hint_line(&HintParts::read(f, editable))` equals what
  `view/values.rs`'s `hint(f, editable)` returns today, for every field of
  the example schema's tables, with `editable` both true and false.
- A Referenced-by read failure sets only that entry's `RefList::error`.
  `error()` stays `None`, `error_generation` is unchanged, and there is no
  `ErrorBanner` hint. The next read clears the error.
- A failed "Show more" keeps the loaded items and sets the error.
  `retry_referenced_by` then appends the missing page.
- A failed save while an entry is open leaves its `RefList::error` as
  `None`.
- fmt (linux job); clippy pedantic `-D warnings`; `cargo test --workspace`.

## Tests proving completion

In `apps/filemanager/src/tools/dbmanager/tests.rs`. Copy tests go in the
`copy_m12f` module or a new `copy_m12h` module beside it.

- `copy_sheet_tags`: checks `KEY_TAG` and `SET_WHEN_CREATED_TAG`.
- `copy_refby_title`: `refby_title("Books", "Author", 2)` is
  `"Books · via Author · 2"`, and a count of 0 ends `"· none"`.
- `copy_hint_line_order_and_parts`: all parts present, in order. Also:
  only bounds; only `min`; only `max`; blank help left out; nothing gives
  `None`; `duration_unit: Some("minutes")` adds `duration_hint("minutes")`.
- `hint_parts_read_leave_empty_rule`: builds `FieldView`s, either from the
  fixture snapshot or like the helper in `draft.rs`'s tests. It checks that
  `leave_empty` is true for an editable, nullable, non-reference text
  field, and false for each of: a read-only table, a non-`Editable` mode, a
  non-nullable field, a reference, a bool, a blob. It also checks that
  `duration_unit` is `None` for a duration field.
- `hint_line_matches_book_pages`: over the loaded fixture, the book's
  `pages` field gives `"1 to 10000 · Leave empty for not set"`.
- `copy_problem_line`: without `other_fields` it equals `problem_message`.
  With it, it is that, a space, and `OTHER_FIELDS_CAN_BE_SAVED`.
- `refby_failure_is_on_the_ref_list`: a test backend fails the
  `referencing` list read (extend `Flaky` with, for example, a
  `fail_referencing` flag that fails only a `ListQuery` whose `referencing`
  is `Some`). The test asserts that `RefList::error` is set, `error()` is
  `None`, `error_generation` is unchanged, and there is no `ErrorBanner`
  hint.
- `refby_retry_clears_error`: the error clears when the retry starts. After
  it, the items are read.
- `refby_show_more_failure_keeps_items`: the first page loads, the next
  fails. The test asserts the items are kept and the error is set. After
  `retry_referenced_by`, the items have grown.
- `retry_referenced_by_is_inert_without_error`: with no error, while
  loading, or with the entry closed, the retry starts no read.
- `save_failure_is_not_a_refby_error`: with an entry open and loaded, a
  failed save (`Recording` with `busy_once`) leaves `RefList::error` as
  `None`.

Command: `cargo test -p filemanager-gpui`, then `cargo test --workspace`.

## Existing tests that may change

- Model tests that asserted a Referenced-by failure through `error()`. Move
  them to `RefList::error`.
- If a view test breaks, `#[ignore]` it as described in "Files".

## Out of scope

- The view swap in `view/values.rs` and `view/referenced_by.rs` (the U4
  review follow-up), including deleting the view's own copies.
- The editors' use of `duration_unit` (dbmanager U5).

## Risks

There is no boundary or ts-rs change: this is GPUI-app code only. The Tauri
app is untouched. `HintParts::read` must keep the exact present behaviour,
or U4's `book_sheet_renders_kinds` changes meaning once the view adopts it.
The equivalence acceptance criterion guards this.
