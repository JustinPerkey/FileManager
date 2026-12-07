# M25 — Opening an object reads its table's list when none was read

Status: done (archived). Previous status: approved 2026-12-04 (user, AskUserQuestion: "Approve (Recommended)")
Project: dbmanager   Depends on: none (M24 landed)

## Goal

Entering an object place in a table whose list has never been read starts the
read of that table's list, so the object-list pane beside the sheet renders
instead of showing "Loading…" forever.

## Context

**The bug (user report).** "When clicking a link on the many to many view the
index list fails to render." Clicking an item in a many-to-many relation's
Linked objects list (`view/checklist.rs`, which calls
`DbmanagerModel::open_object(&other_table, key, cx)`) opens an object of the
*other* table. The workspace (`view/workspace.rs`, the `let list = view.map(…)`
block) builds the object-list pane from `model.list_state(&table)` and treats
`None` as loading (`state.is_none_or(|s| s.loading)`). Nothing ever creates that
state, so the pane stays "Loading…" and no rows appear.

**Where the gap is** — `crates/filemanager/src/tools/dbmanager/model.rs`,
`fn enter(&mut self, hint: bool, cx)` (about line 1265). It clears the
per-place state, then matches the current place:

- `Place::Table { table }` → `self.fetch_list(&table, cx)` (always; an existing
  `ListState` keeps its `search` and `offset`, because `fetch_list` uses
  `list_states.entry(..).or_default()`).
- `Place::Object { table, key, .. }` → only `self.fetch_object(table, key, cx)`.
  **No list read.** This is the bug.
- `Place::New { table }` → `start_new_draft`. Not a real gap: `new_object` is
  only reached from the New button on that table's list pane and Ctrl+N on the
  current table (`view/object_list.rs`, `view/mod.rs` `new_shortcut`), so the
  list state already exists; and `reset_for_database` clears both
  `list_states` and the history together, so Back/Forward cannot land on a New
  place without a list state. Apply the same rule there anyway (it costs one
  `contains_key` check and removes the latent case); see the acceptance criteria.

Every path that enters an object place goes through `enter`, so one fix covers
them all:

- `open_object` from a Linked objects item (`view/checklist.rs`,
  `view/link_fields.rs`), a "via" referenced-by item (`view/referenced_by.rs`),
  or elsewhere (`view/mod.rs`);
- `follow(fk_field)` — the reference field's target, often in another table
  (for example a book's `publisher_id` → `publisher`, a pickable table: the
  workspace shows the pane for it too, flagged `lookup`);
- `back` / `forward` (`back_now`, `forward_now`), `push`, and the
  same-place re-entry on an unchanged reload (`Outcome::Reloaded` without a
  change calls `enter(false, cx)`).

`list_states` is cleared only in `reset_for_database`, which also resets the
history to a `Place::Table`, so after this fix every object place has a list
state once entered.

**The rule this task implements.**

- On entering `Place::Object { table, .. }` (and `Place::New { table }`), if
  `self.list_states` has **no entry** for `table`, call
  `self.fetch_list(&table, cx)` — after `fetch_object` (resp.
  `start_new_draft`), so the object's read is queued first on the worker.
- If an entry exists — whether it has a page, is loading, or holds an error —
  leave it exactly as is: no read, `search`, `offset`, `page`, `loading` and
  `error` unchanged. (Reading a list again on object entry is not wanted; the
  save and delete paths already re-read a shown list when they change it.)
- `Place::Table` keeps its current behaviour (always reads).
- The list read starts at the default state: empty search, offset 0, the first
  page of `PAGE_SIZE` (25). Moving the list to the page that contains the
  opened object is **not** part of this task.

**Binding rules (from `CLAUDE.md`, restated).**

- No blocking I/O on the UI thread: the read goes through the existing
  `fetch_list`, which calls the backend through `fm_ui::jobs::Worker`
  (`self.request`). Do not add a new backend call or method.
- A list read's failure stays on the list state (`ListState::error`), not the
  global error banner — `list_done` already does this; do not change it.
- The boundary with the ui-implementer is the public API of `model.rs` and
  `text.rs`. This task changes **no** public signature and no copy; the view
  already renders a `ListState` that is loading, loaded or failed, so the
  ui-implementer has nothing to do.
- Tests that touch the filesystem run in a temp dir: use the existing
  `FixtureEnv` (`fixtures.rs`) through the helpers in `tests.rs`.
- `cargo fmt` clean; clippy with `pedantic`, `-D warnings`. No crate-wide
  `allow`.

## Files

Edit:

- `crates/filemanager/src/tools/dbmanager/model.rs` — `enter` (the `Place::Object`
  and `Place::New` arms; a small private helper such as
  `fn ensure_list(&mut self, table: &str, cx)` is fine). Update the doc comment
  of `pub fn list_state` ("A table's list state, once it has been shown") to say
  it exists once the table's list was shown or one of its objects was opened.
- `crates/filemanager/src/tools/dbmanager/tests.rs` — the new tests (a
  `// ---- M25: … ----` section; you may put them in a child module in the same
  file).
- `docs/dbmanager.md` — two sentences, below.

Do not touch:

- anything under `crates/filemanager/src/tools/dbmanager/view/` or
  `crates/filemanager/src/app/view/` (the ui-implementer's) — no view test
  either;
- anything under `crates/fm-ui/` (another agent is working there);
- `fm-dbmanager` (the domain crate needs no change), `text.rs`, `backend.rs`,
  `fixtures.rs` (use what exists; if a fixture helper is truly missing, add it in
  `tests.rs`).

`docs/dbmanager.md` edits:

- Flow, step 3 ("**Open an object.** `open_object` reads it into a property
  sheet. …"): add one sentence, e.g. "Opening an object in a table whose list
  has not been read yet (from a link, a reference or the history) also reads
  that list's first page, so the list beside the sheet shows it; a list already
  read keeps its search and page."
- Operations table, "Places and lists", the `list_state` row: "A table's list
  state once shown, or once one of its objects is opened (page, search,
  error)."

## Acceptance criteria

1. After `open_object(t, key)` for a table `t` with no list state, once the
   worker is idle, `list_state(t)` is `Some`, `loading == false`,
   `error == None`, `search == ""`, `offset == 0`, and its page contains the
   opened object's key (the fixtures' tables are smaller than `PAGE_SIZE`).
2. The same holds after `follow(fk_field)` into a table with no list state
   (including a pickable table).
3. While the read is in flight (closed `WorkerGate`), `list_state(t)` is
   `Some` with `loading == true` — the pane's "Loading…" is now a real,
   finishing load.
4. Entering an object place of a table that already has a list state does not
   read the list: its `search`, `offset` and `page` are unchanged (a test
   proves it with a search or an offset set before opening, and leaving and
   coming Back).
5. `Place::Table` entry behaves as before; `Place::New` entry reads the list
   only when there is no state (normally a no-op).
6. Opening the object first, then the list: the object's request is queued
   before the list's (existing gated tests that `release_one` in order keep
   passing unchanged).
7. No public API, copy or view change. `cargo fmt --all --check`,
   `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
   `cargo clippy -p fm-shoot --all-targets -- -D warnings` and
   `cargo test --workspace` pass.

## Tests proving completion

New, in `crates/filemanager/src/tools/dbmanager/tests.rs` (model level, the
`Loaded` fixture via `started(cx)`; each asserts the precondition
`list_state(<table>).is_none()` before acting, so a fixture change that would
make the test vacuous fails it instead):

- `linked_object_opens_its_tables_list` — `open_book(cx, &model, 2)`;
  `open_linked(GENRES)`; take the first item's key from
  `linked_list(GENRES)`; precondition `list_state("genre").is_none()`;
  `open_object("genre", key)`; idle; criterion 1 for `"genre"` with that key.
- `follow_opens_the_targets_list` — `open_object(book, 1)`,
  `follow("publisher_id")`; precondition checked before the follow on
  `"publisher"`; criterion 1 for `"publisher"` with the key of the resulting
  `Place::Object`.
- `object_entry_list_is_loading_until_read` — with
  `fm_ui::jobs::WorkerGate::install_closed` (pattern: `only_newest_list_request_applies`):
  open an object of an unlisted-so-far table, `cx.run_until_parked()`, assert
  `list_state(t)` is `Some` and `loading`; open the gate, idle, assert loaded.
- `object_entry_keeps_an_existing_list_state` — `choose("author")`,
  `set_search("author", "Tomas")`, idle; open an author object in it, then
  `follow` / open an object elsewhere and `back`; assert `list_state("author")`
  equals the state captured before opening (search `"Tomas"`, same page).

Existing tests to re-run and, only if one now fails for the expected reason,
adjust (never weaken what it proves): the gated tests that count
`release_one` (`only_newest_list_request_applies`, `saving_refuses_navigation_and_disables_drop`,
`leaving_cancels_link_reread`, `reload_waits_for_running_save` — these open
`book` through `open_book`, whose list is already shown, so they should be
unaffected), `picker_has_its_own_query_and_keeps_list_state`,
`list_state_kept_per_table`, the `Flaky` tests (`m2m_flaky`, `refs_flaky`,
`refs_probe`: a new list read has `referencing: None`, so the referencing
failure/panic flags do not fire on it; `panic_list` panics only once, on the
first list read at start), and `pickable_target_opens_read_only`.

Command: `cargo test -p filemanager dbmanager` while iterating, then
`cargo test --workspace`.

## Out of scope

- Any view change (the pane already renders loading, loaded and failed list
  states), including scrolling or highlighting the opened object's row.
- Paging the list to the opened object's row when it is beyond the first page.
- Re-reading an existing list state on object entry.
- New backend methods, new copy, screenshots.

## Risks

- Extra worker requests on object entry may shift the order in gated tests;
  ordering the object read first (criterion 6) keeps existing `release_one`
  sequences intact for the object.
- A list read that fails now sets that table's `ListState::error` where before
  the pane showed "Loading…" forever; this is the intended visible change (the
  view already shows the list's error), not a regression.
- Do not move the read into `open_object`/`follow`: Back/Forward and reloads
  enter object places without them, so the fix must live in `enter`.
