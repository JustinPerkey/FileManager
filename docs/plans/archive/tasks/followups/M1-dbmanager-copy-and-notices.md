# M1 — Database Manager: copy fixes, the example's genre name, notice paths, and the starter reload

Status: done (archived). Landed in PR #70 (aa15c37, squash-merged to main 2026-12-08). Previous status: approved 2026-12-07 by the user (AskUserQuestion: "Approve all (Recommended)"; M1 choices: "Yes, as proposed (Recommended)").
Project: followups   Depends on: none

## Goal

Fix four Database Manager copy defects, give the example's `genre` table a
display name, split the notices that carry a path into sentence and path so a
view can draw the path in the mono face, and make the header leave "No config
file" as soon as Edit config has created the starter file.

## Context

The Database Manager's copy lives in
`crates/filemanager/src/tools/dbmanager/text.rs`; its model is
`crates/filemanager/src/tools/dbmanager/model.rs`. Views (under
`crates/filemanager/src/tools/dbmanager/view/`) are the ui-implementer's and
read only the public API of `model.rs` and `text.rs`. This task changes that
API on the backend side only. A later UI task draws the new parts; the views
must keep compiling unchanged after this task, so nothing public is removed
or renamed.

Rules that bind this task (from `CLAUDE.md`): ownership by path (you do not
edit anything under `src/tools/*/view/`, `crates/fm-shoot/src/scenarios/`,
`DESIGN.md` or `PRODUCT.md`); unit tests are self-contained (their data is
inline: `crates/fm-dbmanager/src/test_data.rs` and
`crates/filemanager/src/tools/dbmanager/sample_data.rs` are the inline copies
of the example); no blocking I/O on the UI thread (the model talks to the
backend through its `Worker`, as today); a changed string must be intended
and the docs that quote it updated; `cargo fmt` clean and clippy pedantic
clean.

### 1. The empty state's hint

`EMPTY_HINT` says "Choose one of the recent databases below to open it
again", but the view draws the recent databases above the hint, and draws the
hint also when there are none. Decision: the hint drops that sentence. The
recent databases are buttons with their own tooltips
(`open_recent_tooltip`) and need no sentence.

- `EMPTY_HINT` = `"Open a SQLite database file, or drop one on the window."`

### 2. The sheet's placeholder sentences

`CHOOSE_OBJECT_OR_NEW` names a button "New" that the user sees as "New
author" or "New book", and neither sentence ends with a period. Decision: do
not name the button; end both with a period.

- `CHOOSE_OBJECT` = `"Choose an object from the list."`
- `CHOOSE_OBJECT_OR_NEW` = `"Choose an object from the list, or create a new one."`

### 3. The delete dialog's link lines

`impact_line(&ImpactGroup)` renders "(via {via})". For a link group (a
junction used as many-to-many: `g.links`, visible), `via` is the junction's
SQL column (`author_id`, `book_id`) because junction columns have no display
names, while the group's `table_display_name` is already the relation's
heading ("Contributions", "Genres"). Today:
`1 link in Contributions (via author_id): Maps of Nowhere`.

Decision: a visible link group whose action is Cascade, Restrict or No action
names no column:

- `1 link in Contributions: Maps of Nowhere`
- `2 links in Genres: Fiction, History`

Unchanged: visible object groups (`2 objects in Books (via Author): Dune,
Emma`), the set-null and set-default lines (they name what is cleared), and
hidden groups (`2 rows in audit_log (via author_id)`: a hidden table has only
SQL names). Do not change `fm_dbmanager::session::ImpactGroup` or how the
domain fills `via`; this is copy only.

### 4. The example's `genre` table

`genre` has no `display_name`, so the copy shows the SQL name: "genre has no
objects.", "No genre match" (`checklist_no_match` lower-cases the name, which
works for a plural display name only). Decision: the copy keeps showing a
table's name as configured (no capitalising: a fallback name is an SQL name
such as `audit_log`), and the example gives `genre` a display name. `book`,
`member` and `loan` keep the fallback on purpose; the example shows that a
table needs no display name, and the e2e checklist and the manual quote
those lines as they are.

Add `display_name = "Genres"` as the first line of `[tables.genre]`, in the
same place and form as `author`'s and `publisher`'s, in all four copies of the
example config, which must stay identical:

- `examples/dbmanager/example.toml`
- `crates/fm-dbmanager/src/test_data.rs` (the domain crate's inline copy)
- `crates/filemanager/src/tools/dbmanager/sample_data.rs` (the app's inline
  copy; the fixtures and the screenshots use it)
- `docs/dbmanager-config.md` (it contains the example verbatim;
  `fm-dbmanager`'s `config::tests::doc_contains_example` checks it)

The genre heading of the many-to-many relation is set by
`headings = { book = "Genres", genre = "Books" }` and does not change.

### 5. Notices with a path: sentence and path apart

A view must draw a file path in the mono face. Banners take one plain
string (rich text inside a banner is deferred, by decision), so the path
goes on its own line under the banner's sentence, the way the open-failure
banner shows its file today. Today `Notice::copy()` joins sentence and path.

Add to `impl Notice` (in `model.rs`), keeping `copy()` and its text exactly
as they are (tests and the announcement use it):

```rust
/// The notice's sentence without its path (a view draws `path()` below it).
#[must_use]
pub fn sentence(&self) -> String;
/// The file path this notice names, if any, for a line of its own.
#[must_use]
pub fn path(&self) -> Option<&str>;
```

| Variant | `sentence()` | `path()` |
| --- | --- | --- |
| `Backup { path }` | `text::BACKUP_SAVED` | `Some(path)` |
| `StarterCreated { display }` | `text::STARTER_CREATED` | `Some(display)` |
| `Deleted { backup: Some(p), .. }` | `text::deleted_notice(label, related, at_least, None)` + `" "` + `text::BACKUP_SAVED` | `Some(p)` |
| every other variant (and `Deleted` without a backup) | `copy()` | `None` |

New in `text.rs`, next to the functions they parallel:

- `pub const BACKUP_SAVED: &str = "A backup of the database was saved first.";`
- `pub const STARTER_CREATED: &str = "Created a starter config.";`
- `pub const BACKUP_LABEL: &str = "Backup:";` (the header's backup line,
  next to `CONFIG_LABEL`, so a view can draw the label in the body face and
  the file name in mono; keep `backup_line` as it is.)

### 6. Edit config: reload at once after creating the starter

`DbmanagerModel::edit_config` asks the backend for
`edit_config_target()`; when it returns `created == true` the model sets
`Notice::StarterCreated` and opens the file, but its snapshot still says the
config is missing (`ConfigStatus::Missing`), so the header keeps "No config
file…" until the config watcher fires. Fixture models (tests and the
screenshot harness) arm no watcher, so there it never changes; in the real
app it lags by the watcher's debounce.

Decision: when the starter was created, the model reloads the config at once,
through the same path the watcher takes (`config_file_changed`, which queues
`reload_config` behind any write already queued). The notice the user sees
stays `StarterCreated`: the reload that brings in the starter's config does
not replace it with `ConfigReloaded` (the starter is inert, so nothing is
dropped). If that reload reports dropped edits or a gone object
(`ConfigReloaded { dropped }` with a non-empty list, or
`ConfigReloadedGone`), that notice wins, as today. A later watcher event for
the same file finds the same hash and changes nothing. Whichever reload
arrives first (the model's own, or the watcher's in the real app) the result
is the same. Nothing else changes: the file is still opened with the system,
and an existing config is still opened with no notice and no reload.

Code this builds on: `edit_config` and `config_file_changed` in `model.rs`;
`recheck_after_reload` / `recheck_done` (where the reload notice is set);
`RealDbmanager::reload_config` in `backend.rs`; `Core::edit_config_target`
in `crates/fm-dbmanager/src/tool/core.rs` (unchanged).

## Files

Edit:

- `crates/filemanager/src/tools/dbmanager/text.rs` (sections 1, 2, 3, 5)
- `crates/filemanager/src/tools/dbmanager/model.rs` (sections 5, 6)
- `crates/filemanager/src/tools/dbmanager/tests.rs` (new and updated model and
  copy tests)
- `crates/filemanager/src/tools/dbmanager/sample_data.rs`,
  `crates/fm-dbmanager/src/test_data.rs`, `examples/dbmanager/example.toml`,
  `docs/dbmanager-config.md` (section 4)
- any `fm-dbmanager` test that asserted `genre`'s fallback display name
- `docs/dbmanager-e2e.md`: steps 8 and 9 quote the link lines; change
  `(via author_id)` / `(via book_id)` on the *Links removed* lines to the new
  form (for example *1 link in Contributions: Maps of Nowhere*). Leave the
  object lines (`(via Author)`, `(via Book)`, `(via Publisher)`) as they are.
- `docs/dbmanager.md`: the model-operations table's `notice` row gains
  "`Notice::sentence` and `Notice::path` give the sentence and the path
  apart"; the Edit config paragraph says the config is reloaded at once after
  the starter is created.

Do not edit: anything under `crates/filemanager/src/tools/dbmanager/view/`
(including `view/tests.rs` and `view/tests/`), `crates/fm-shoot/`,
`docs/manual/` (a later task refreshes the manual and its images),
`DESIGN.md`, `PRODUCT.md`.

## Acceptance criteria

- The four strings of sections 1 and 2 read exactly as given.
- `impact_line` gives `1 link in Contributions: Maps of Nowhere` for a
  visible Cascade link group, and the existing object, set-null and hidden
  lines are unchanged.
- The four copies of the example config are identical in their `genre`
  section and carry `display_name = "Genres"`; `doc_contains_example`
  passes; in the app's fixtures `table_view("genre")` has the display name
  `Genres`.
- `Notice::sentence()` and `Notice::path()` behave per the table in section
  5; `Notice::copy()` returns exactly what it returned before for every
  variant.
- `text::BACKUP_SAVED`, `text::STARTER_CREATED`, `text::BACKUP_LABEL` exist
  with the given text; `backup_notice`, `starter_created`, `backup_line` are
  unchanged.
- After `edit_config` creates the starter (fixture `ConfigMissing`, developer
  mode on), once idle: the model's snapshot no longer has
  `ConfigStatus::Missing`, and the notice is `StarterCreated`. After a
  following `config_file_changed` (the watcher's entry point; the file is
  unchanged), the notice is still `StarterCreated`.
- No public item of `model.rs` or `text.rs` was removed or renamed.
- `cargo fmt --all --check` and
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
  and `cargo clippy -p fm-shoot --all-targets -- -D warnings` pass.
- `cargo test --workspace` passes except view tests that assert the old
  `genre` text. These are the ui-implementer's to update, in the UI task that
  follows on the same branch. Known ones:
  `view/tests/checklist.rs` (around lines 264 and 269: `"No genre match"`
  becomes `"No genres match"`; around line 572: `"genre has no objects."`
  becomes `"Genres has no objects."`) and `view/tests/linked_objects.rs`
  (around line 537: `text::open_object_label("Fiction", "genre")` becomes
  `"Genres"`). Your handback lists **every** failing view test with the
  assertion and the new expected value, and confirms that no test outside
  `view/` fails.

## Tests proving completion

In `crates/filemanager/src/tools/dbmanager/tests.rs`, a new `mod
copy_followups` (or additions to the existing copy modules):

- `empty_hint_names_no_recent_list` — `EMPTY_HINT` equals the new text and
  does not contain "below".
- `choose_object_sentences_end_with_a_period` — both constants equal the new
  text.
- `impact_line_link_group_names_no_column` — a visible `links: true` Cascade
  group gives `1 link in Contributions: Maps of Nowhere`; a two-link one with
  two samples gives `2 links in Genres: Fiction, History`. Keep
  `copy_impact_line_groups` passing unchanged.
- `notice_sentence_and_path` — every row of the section 5 table, and
  `copy()` unchanged for `Backup`, `StarterCreated` and `Deleted` with a
  backup.
- `example_genre_has_a_display_name` — over the fixture model,
  `table_view("genre")` has display name `Genres`.
- `edit_config_starter_reloads_the_config` (`#[gpui::test]`, beside
  `edit_config_opens_with_system_and_notices_creation`) — the criteria of
  section 6, including the `config_file_changed` step (call it directly;
  `inject_file_changed` edits the file, which is not this case).

Run: `cargo test -p filemanager dbmanager` and `cargo test -p fm-dbmanager`,
then `cargo test --workspace` for the full picture.

## Out of scope

- Drawing the path in mono, the header's "Backup:" line, and any other view
  change (a UI task does them with the API above).
- Updating the view tests that quote the old `genre` text (the UI task).
- Display names for `book`, `member`, `loan`.
- The raw OS error codes in `fm-dbmanager`'s own messages (for example
  "Could not create …: {e}." in `tool/core.rs`).
- The user manual and its images (a later task).

## Risks

- The table navigator may order tables by display name; `Genres` sorts
  differently from `genre`. If a model test asserts the order, update it and
  say so in the handback; a view test that does is in the fallout list.
- The reload after the starter must not race the open: keep opening the file
  with the system exactly as today and let the reload queue on the worker.
- `doc_contains_example` compares the domain crate's copy with the docs
  verbatim, so a whitespace slip fails it.
