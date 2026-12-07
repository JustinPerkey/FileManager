# M22 — Database Manager: dead copy and test-only API cleanup, and the linked-list retry offset

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)"). Proposed (2026-12-04, planner, at the orchestrator's request: the
items the U15, U16 and M21 reviews left for the backend implementer).
Project: dbmanager   Depends on: dbmanager M21, U15, U16 (landed on the
branch). No view file: it may run beside a dbmanager UI task as long as
that task does not edit `model.rs`, `text.rs` or `tests.rs` in
`crates/filemanager/src/tools/dbmanager/` (UI tasks never do).

## Goal

Remove copy and API that no view uses any more, fix one stale doc comment,
and make the two "Retry" actions of the sheet's read-only lists re-read the
page that failed rather than the page after what is held.

## Context

All paths below are under `crates/filemanager/src/tools/dbmanager/`. Line
numbers are approximate (as of the commit that added this plan).

### Binding rules (from `CLAUDE.md`)

- The boundary between you and the ui-implementer is the public API of
  `model.rs` and `text.rs`. Removing a public item is allowed only where no
  view file (`view/**`, including `view/tests*.rs`) and no `crates/fm-shoot`
  code refers to it. You must not edit any file under `view/` or
  `crates/fm-shoot/`. If a removal below turns out to need a view or fm-shoot
  edit, keep that item, leave a one-line doc comment saying who uses it, and
  report it.
- A changed or removed string in `text.rs` must be intended; this plan names
  every one. The copy tests in `tests.rs` change with it. No doc quotes any
  string removed here (checked: `docs/` outside `docs/plans/` does not quote
  "Not saved yet" as `LINK_NOT_SAVED_YET`, "Referenced by" as a heading
  constant, or "· none"), so no doc changes.
- No filesystem or blocking I/O on the UI thread: the list reads go through
  the model's existing `request` (an `fm_ui::jobs::Worker` call); keep it so.
- `cargo fmt` clean; clippy with `pedantic`, `-D warnings`. Fix findings;
  silence only with a scoped `#[expect(clippy::<lint>, reason = "...")]`.
- Tests that touch the filesystem run in a temporary directory: use the
  existing fixtures (`FixtureEnv`, `loaded()`, `linked_flaky`, `refs_probe`),
  which already do.

### Item 1: `text::LINK_NOT_SAVED_YET` — remove

`text.rs` ~349: `pub const LINK_NOT_SAVED_YET: &str = "Not saved yet";`
with the doc "Removed once U15 lands". U15 has landed; no view refers to it
(the off-page group uses `text::off_page_heading`, and the sheet's own
"Not saved yet" is `text::NOT_SAVED_YET`, which stays). Its only reference is
the copy test in `tests.rs` ~3913:
`assert_eq!(text::LINK_NOT_SAVED_YET, "Not saved yet");`.

Remove the constant and that one assertion. Keep the `NOT_SAVED_YET`
assertion beside it.

### Item 2: `LinkCounts::line()` — remove; `text::link_counts` — keep

- `model.rs` ~326: `impl LinkCounts { pub fn line(&self) -> String }` over
  `text::link_counts`. No view calls it (the checklist header and the save
  bar read the fields `linked`, `to_add`, `to_remove`, `to_update` and draw
  `text::linked_count` and `text::link_changes`). Its callers are model
  tests only: `counts_line_reflects_staging` (~2472, the `line` closure),
  the new-object test at ~2726 (`m.link_counts(GENRES).line()`), and
  `link_counts_and_changed_fields_sum_to_dirty_count` (~4941,
  `contrib.line()`). **Remove `line()` and the now-empty `impl LinkCounts`
  block.** Rewrite those three tests to compare `LinkCounts` values
  (`LinkCounts` derives `PartialEq`), for example `"2 linked · 2 to add ·
  1 to remove"` becomes
  `LinkCounts { linked: 2, to_add: 2, to_remove: 1, to_update: 0 }`, and
  `"1 linked · 1 edited"` becomes `contrib.linked == 1` plus the existing
  `contrib.to_update == 1`. Each test keeps checking exactly the same counts
  it checks now; do not drop any assertion's meaning.
- `text::link_counts` (`text.rs` ~380) is **kept**: the view's test helper
  `Section::counts_line()` (`view/checklist.rs` ~134, `#[cfg(test)]`) calls
  it, and seven view tests (`view/tests/checklist.rs`,
  `view/tests/link_fields.rs`) assert through it. Removing it would need a
  view edit, which this task may not make. Add one doc line to it: "Only the
  view tests' `Section::counts_line` and the copy test use this; the views
  draw `linked_count` and `link_changes`." Its copy-test lines in
  `copy_sections` (~3618) stay.

### Item 3: `text::REFERENCED_BY`, `text::REFERENCED_BY_NONE`, `refby_title`'s zero branch — remove

- `text.rs` ~734: `REFERENCED_BY` ("Referenced by", doc "Removed once U16
  lands") and ~735 `REFERENCED_BY_NONE` ("none"). Neither is referenced
  outside `text.rs` (U16's reverse groups have no "Referenced by" heading).
- `refby_title(table, via, count)` (~745) turns a zero count into
  `REFERENCED_BY_NONE`. Since U16, `view/referenced_by.rs` (~137–148) draws
  only reverse groups with `count > 0`; a zero-count `RefData` is still
  built by `view/values.rs` ~241 but never drawn. `view/tests.rs` ~1344
  compares each `RefData.title` with `text::refby_title(...)` for the same
  count, so it holds whatever the function returns.
- **Remove both constants and the zero branch**: `refby_title` becomes
  `format!("{table}{sep}via {via}{sep}{count}")` for every count. Its doc
  becomes: "The title of one reverse group: "Books · via Author · 2". Only
  groups with a count above 0 are drawn."
- Copy test `copy_refby_title` (`tests.rs` ~4040): keep the count-2
  assertion, replace the "· none" assertion with
  `assert_eq!(text::refby_title("Books", "Author", 0), "Books \u{b7} via Author \u{b7} 0");`
  (it pins the absence of a special case).

### Item 4: the `Notice` doc comment — fix

`model.rs` ~223: `/// A message under the sheet that stays until dismissed.`
The notice is drawn by `view/banners.rs` as a banner under the tool's header
(the frame draws header, banners, then the workspace). Change it to:
`/// A banner under the header that stays until dismissed.` Comment only.

### Item 5: `retry_linked` and `retry_referenced_by` re-read the failed page — fix

What exists:

- `RefList` (`model.rs` ~174): `pub open`, `pub items`, `pub total`,
  `pub loading`, `pub error`, private `seq`. It backs both the reverse
  groups (`self.refs`, read by `fetch_refs` / `refs_done`, ~1628–1700) and
  the many-to-many viewing lists (`self.linked`, read by
  `read_linked_page` / `linked_done`, ~1879–1940). A read at offset 0
  replaces `items` on success; any other offset appends. A failure sets
  `error` and leaves `items` as they were.
- `retry_referenced_by` (~1600) and `retry_linked` (~1868) re-read at
  `items.len()`.
- `apply_view(.., keep_m2m: true, ..)` (~1442–1492; after a save, a
  "Discard my changes", an unedited refresh, a delete conflict) re-reads
  every open viewing list **from offset 0 while keeping its items**. If that
  read fails, the list still holds the old pages, and Retry reads at
  `items.len()` — the page after the stale ones — and appends it: the list
  then mixes old and new rows (a removed link still shows, or a row is
  shown twice or skipped). The reverse groups are only read from 0 by
  `open_referenced_by`, which starts from an empty list, so they cannot hit
  this today; they get the same fix so a later re-read path cannot bring
  the bug back.

Change (private state only; no public signature changes):

- Add a private field to `RefList`, `read_offset: u64` (default 0), set to
  the requested offset wherever a read starts (`fetch_refs`,
  `read_linked_page`), next to where `seq` is set.
- `retry_referenced_by` and `retry_linked` re-read at `list.read_offset`
  instead of `items.len()`. Their guards (open, not loading, has an error)
  are unchanged. Update their doc comments: "Reads the page that failed
  again, at the offset it was asked for (0 after a failed first read or
  re-read, else the page after those held)."
- The completion handlers keep their rule (offset 0 replaces, else
  appends); they already receive the offset they asked for.
- `RefList` derives `Default` (and whatever else it derives today); keep
  those derives working. Views read only its `pub` fields, so no view is
  affected. If `RefList` derives `PartialEq` and a test compares whole
  lists, that test still passes since both sides carry the field.

## Files

Edit only:

- `crates/filemanager/src/tools/dbmanager/text.rs` (items 1, 2's doc line, 3)
- `crates/filemanager/src/tools/dbmanager/model.rs` (items 2, 4, 5)
- `crates/filemanager/src/tools/dbmanager/tests.rs` (the copy tests, the
  three `line()` tests, the new tests below; and the `Flaky` test backend
  if the offset-recording test needs a field)

Do not edit anything under `view/`, `crates/fm-shoot/`, `docs/`,
`CLAUDE.md` or any `Cargo.toml`.

## Acceptance criteria

1. `rg "LINK_NOT_SAVED_YET|REFERENCED_BY_NONE|\bREFERENCED_BY\b" crates/`
   finds nothing.
2. `LinkCounts` has no methods; `rg "\.line\(\)" crates/filemanager/src/tools/dbmanager/tests.rs`
   finds no call on a `LinkCounts`.
3. `text::link_counts` still exists, with the doc line of item 2.
4. `text::refby_title("Books", "Author", 0)` is
   `"Books · via Author · 0"`; for 2 it is `"Books · via Author · 2"`.
5. The `Notice` doc comment reads as in item 4.
6. Retry after a failed re-read from offset 0 re-reads from offset 0, for
   both lists; retry after a failed show-more still appends the next page
   (the existing tests `linked_show_more_failure_keeps_items`,
   `refby_show_more_failure_keeps_items`, `linked_retry_clears_error`,
   `refby_retry_clears_error`, `retry_referenced_by_is_inert_without_error`
   pass unchanged).
7. No view file, fm-shoot file or doc changes; the view tests pass unchanged.
8. `cargo fmt --all --check` and both clippy commands pass.

## Tests proving completion

New tests in `tests.rs`:

- `linked_retry_after_failed_reread_starts_over` (beside the other
  `linked_*` tests, ~5350): with `linked_flaky` (book 4, 30 linked genres,
  `m2m_options` fails while the flag is set), open the Genres viewing list
  (25 items, total 30). Stage the removal of a genre that is in the list's
  first page (`toggle` with `items[0].key`), set the fail flag, and save
  (`save_and_idle`; the save itself does not call `m2m_options`, only the
  re-read after it). Assert the list has an error and still holds 25 items.
  Clear the flag, call `retry_linked(GENRES, ..)`, `idle`. Assert: no
  error, `total == 29`, `items.len() == PAGE_SIZE`, the removed key is not
  in `items`, and no key appears twice. (Today's code would append rows
  25–28 of the fresh read onto the 25 stale ones: 29 items, the removed one
  among them; the test fails before the fix.) If staging or saving through
  this fixture proves awkward, any route that makes the keep-items re-read
  from offset 0 fail while the list holds a page is acceptable — for
  example `env.exec` deleting one link, then an unedited refresh that calls
  `apply_view(.., true, ..)` — as long as the assertions are the same in
  kind and the test fails before the fix.
- `refby_retry_rereads_the_failed_offset` (beside the `refby_*` tests,
  ~4280): the reverse groups cannot reach the stale state today, so this
  pins the offset retry asks for. Record the `ListQuery.offset` of each
  referencing read in the test backend (add a field to `Flaky` next to
  `referencing_calls`, for example `referencing_offsets:
  Arc<Mutex<Vec<u32>>>`; `Flaky` is built in eight places in `tests.rs`,
  each gets `Arc::default()` for it). With the 32-book author: fail the open's read, retry → the
  retried read asks for offset 0 and the list then holds 25; show more with
  the flag set → fails; retry → asks for offset 25 and the list holds 32.

Changed tests: `counts_line_reflects_staging`, the new-object counts test at
~2726, `link_counts_and_changed_fields_sum_to_dirty_count` (item 2);
`copy_editor_strings` (~3902, drops the `LINK_NOT_SAVED_YET` line, item 1);
`copy_refby_title` (item 3). `copy_sections` is unchanged (its
`text::link_counts` lines stay).

Commands:

```sh
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo test -p filemanager
cargo test --workspace
```

## Out of scope

- Any view change, including dropping `Section::counts_line` (a view test
  helper) or the zero-count `RefData` that `view/values.rs` builds; those
  are the ui-implementer's, if ever wanted.
- Changing how lists re-read after a save, or keeping items on failure
  (a failed re-read keeps the old rows on screen with the error, as today).
- Docs and `CLAUDE.md` (another run is editing them).

## Risks

- A view or fm-shoot reference added after this plan was written could make
  a removal break the build. Run `rg` for each removed name across
  `crates/` first; if one is found, keep that item (see the binding rules)
  and report it.
- The new field on `RefList` changes no public API, but a struct literal of
  `RefList` outside `model.rs` would stop compiling. There is none today
  (the private `seq` already forbids it).
