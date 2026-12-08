# Database Manager

Reads and edits one SQLite database at a time, through one app-wide config
that says what is editable, read-only, hidden or only pickable. The config's
format is in [dbmanager-config.md](dbmanager-config.md) (its only home); this
page is the maintainer's view of the tool: the flow, the model's operations,
the errors, recovery and concurrency, and where the code lives. The end-user
chapter is in [manual/user-manual.md](manual/user-manual.md#database-manager).

The tool is complete: the domain crate `crates/fm-dbmanager`, and in the app
`crates/filemanager/src/tools/dbmanager/` (backend, model, draft, copy,
fixtures, views). The Pipeline's step 4 reuses the domain crate's read-only
`check_database` (see [pipeline.md](pipeline.md)).

## Flow

1. **Open a database.** `open` shows the file dialog (SQLite databases, then
   All files), `dropped` takes one dropped file, `open_recent` takes one of the
   ten most recent. The path must be absolute and name an existing file; the
   app never creates a database. The most recent database is reopened on
   start; if it cannot be (moved, damaged, locked) the app starts empty and the
   state warning says which database and why. Opening starts a new session
   even for the path already open (so the session's backup is taken again, see
   [Recovery](#recovery)). A failed open leaves the current database open.
   A dropped item whose name is not valid Unicode never reaches the tool (GPUI
   delivers only valid names; the shell tells the user, and Open handles it).
2. **Pick a table.** `choose_table` shows its list: a page of 25 objects
   (`PAGE_SIZE`), a search (`set_search`), paging (`set_offset`). The table
   list shows only tables the config lists: hidden tables and pickable tables
   are not in it (`listed_tables`). Places are kept as a history for Back and
   Forward (at most 50, `MAX_HISTORY`).
3. **Open an object.** `open_object` reads it into a property sheet.
   Opening an object in a table whose list has not been read yet (from a link,
   a reference or the history) also reads that list's first page, so the list
   beside the sheet shows it; a list already read keeps its search and page.
   `follow` goes to the object a reference field names. A pickable table's
   object opens read-only (`table_read_only_reason`). The sheet's Linked objects section also shows, as "via" groups
   (`open_referenced_by` and friends; `text::refby_title`), the objects that point
   at it, only for relations with a count above 0.
4. **Edit or create.** On an editable table the sheet is a draft (`Draft` in
   `draft.rs`, pure state). `edit` sets a field from its editor, validation
   runs while typing (`fm_dbmanager::rules::validate`) and issues show when a
   field loses focus (`blur`). Reference fields are set from a picker
   (`open_picker`, `pick`, `clear_reference`). `new_object` opens the form for
   a new object. `save` checks the draft and sends it as one request; nothing
   is sent while a changed field has an issue or a required field is missing.
5. **Links.** Many-to-many relations are shown as "Linked objects": a relation
   with saved links is a viewing group (`link_group`: Viewing), one with none
   is hidden and offered under "Add link to…" (`addable_relations`), and one
   whose editor is open is Editing. The user
   opens a relation's editor (`open_link_editor`, `open_link_picker`);
   `toggle_link` stages an add or a removal, `edit_link_field` stages an edit
   of a link's own fields. Nothing is written until Save, and the sheet shows
   a removal that takes link fields with it before Save. A junction whose
   rows carry data is also a table of its own, whose objects show both links
   and are named after the two objects they link (`The Quiet Harbour · Okafor,
   Tomas`).
6. **Delete.** `request_delete` (or `request_delete_of` for a list item)
   reads the delete's impact and opens the confirmation: what will be deleted
   with it (cascades), what will have a reference cleared or reset, what
   blocks, and link rows and their data; rows of hidden tables are counted,
   not named. `confirm_delete` sends the impact's version and token and the
   config hash the user was shown. A blocked delete cannot be confirmed.
7. **Leave and close.** Leaving a draft with changes (another object, Back,
   closing the database, opening another one, a reload) asks first (`Nav`,
   `LeaveRequest`, `confirm_leave`, `cancel_leave`). Closing the window asks
   too, whatever tool shows: the model's `unsaved_description` is the tool's
   item in the shell's `CloseRequest` (`app/guard.rs`).

## The config at run time

One file for the app, `%ProgramData%\FileManager\dbmanager.toml`
(`/etc/filemanager/dbmanager.toml` in development builds on other platforms;
resolved by `app/dirs.rs::dbmanager_config_path`, the only place that asks for
it). The app only reads it.

- **Missing:** everything is editable by default, with a notice.
- **Unusable** (syntax error, unsupported `version`, unreadable): fails
  closed, everything is read-only with the reason (`config_fail_closed`).
- **Reload:** the model arms a `fm_core::FileWatcher` on the config's folder
  (`with_config_watcher`); a change calls `reload_config`, which re-reads the
  config and applies it to the open database without reopening it, then
  `recheck_after_reload` rebases the draft: unsaved edits are kept and
  re-checked, edits to fields that are gone or no longer editable are dropped
  and listed in the notice, and a draft whose object is gone is discarded. A
  save prepared against the old config is refused once with
  `ConfigChangedOnDisk` and can be repeated (the model's `save` checks the
  config hash the draft was checked under).
- **Edit config** (developer mode, Ctrl+Alt+Shift+D, then Ctrl+E or the
  button): `edit_config` asks the core for the target
  (`Core::edit_config_target`), which creates a commented starter file
  (`crates/fm-dbmanager/assets/starter.toml`, never replacing an existing file) when
  there is none, then opens the file in the system editor. After creating the
  starter the model reloads the config at once (the notice stays *starter
  created* unless the reload drops edits). Administrators
  deploy the file by putting it at the location above, readable by every
  account that runs the app; the app never needs to write there.

Diagnostics (errors and warnings with line and column) are listed in the
config problems panel (F8). An entry with an error is read-only.

## Model operations

All are on `DbmanagerModel` (`crates/filemanager/src/tools/dbmanager/model.rs`).
Each backend call runs through `fm_ui::jobs::Worker`, never on the UI thread.
Operations that write are refused while a save runs (`saving`).

### State and banners

| Operation | What it does |
| --- | --- |
| `new` | Builds the model over a backend and starts loading the state at once. |
| `with_config_watcher` | Makes the first snapshot arm the config watcher (the real app sets it). |
| `snapshot` | The state (`DbmanagerSnapshot`); `None` until the first load answers. |
| `loading` | The first load, an open, a reload or a close has not answered yet. |
| `busy` | Any request is in flight. |
| `error` | The error banner's content (`ViewError`). |
| `error_generation` | Counts errors so a repeated banner is shown again. |
| `dismiss_error` | Hides the error banner. |
| `announcement` | The latest outcome sentence, for a live region. |
| `announcement_generation` | Counts announcements so a repeated sentence is announced again. |
| `take_focus_hint` | Where focus should go after the latest change; reading clears it. |
| `activated` | The tool became the current one: forgets the banner and announcement, refreshes the state; keeps place, history and lists. |
| `notice` | The notice banner under the header (backup, config reloaded, delete done, starter created). `Notice::sentence` and `Notice::path` give the sentence and the path apart. |
| `dismiss_notice` | Hides the notice. |
| `state_warning` | A saved-state problem (the recent list could not be read or written, or the last database could not be reopened). |
| `dismiss_state_warning` | Hides that warning until a different one arrives. |
| `set_shortcuts_open` | The shortcuts help is open or closed; while open, Escape's model actions do nothing. |
| `escape` | The Escape key: cancels a pending leave, else dismisses the notice (does nothing while the help is open). |

### The config and the tables

| Operation | What it does |
| --- | --- |
| `listed_tables` | The tables for the table list: not hidden, not pickable; a many-to-many junction whose rows carry data is listed, read-only, unless the config says otherwise. |
| `table_view` | One table's resolved view, pickable tables included. |
| `table_read_only_reason` | Why nothing in a table can be changed: the database's reason, the unusable config, or the table's mode (or, for a junction listed by default, the two tables it links). |
| `config_notice` | The config's status line (missing, or the fail-closed reason); `None` when it loaded. |
| `can_edit_config` | Edit config can be used: developer mode is on. |
| `edit_config` | Opens the config in the system editor, creating the starter first when missing; `OpenerFailed` if the system cannot open it. |
| `config_reloaded_notice` | The copy of the current notice when it is one of the three config-reload notices. |
| `config_reload_kind` | Which of those notices is up (`ConfigReloadKind`). |
| `inject_file_changed` | Harness and tests: edits the config as a user would and takes the watcher's path. |
| `recheck_after_reload` | After a config reload: reads state and object again and checks the draft against them (see above). |

### Opening and closing

| Operation | What it does |
| --- | --- |
| `drop_availability` | Whether the window's drop is taken now, or why not. |
| `open` | Shows the file picker and opens the pick; a cancel changes nothing. |
| `open_path` | Opens the database at a path (the picked file). |
| `open_recent` | Opens the recent database at a position of the snapshot's `recent` list. |
| `dropped` | Files dropped on the window; ignored while a write runs. |
| `reload` | Reloads the config and the database (the session's backup is kept). |
| `close_database` | Closes the database; the config stays. |

### Places and lists

| Operation | What it does |
| --- | --- |
| `history` | Every place, oldest first. |
| `place` | The current place (`Place`: tables, a table's list, or an object). |
| `back_place` | The place Back leads to. |
| `forward_place` | The place Forward leads to. |
| `can_back` | There is an earlier place. |
| `can_forward` | There is a later place. |
| `back` | Goes to the previous place; asks first when the draft has changes. |
| `forward` | Goes to the next place; asks first when the draft has changes. |
| `choose_table` | Shows a table's list. |
| `open_object` | Opens one object (read-only for a pickable table). |
| `follow` | Follows a reference field to the object it names. |
| `list_state` | A table's list state once shown, or once one of its objects is opened (page, search, error). |
| `set_search` | Searches a table's list (empty text clears) and goes to its first page. |
| `set_offset` | Shows the page starting at an offset. |
| `object` | The current place's object (`ObjectLoad`). |
| `can_retry_object` | The current object's read failed and can be read again. |
| `retry_object` | Reads the current object again after a failed read (the failed sheet's Try again). |

### Referenced by and linked objects

| Operation | What it does |
| --- | --- |
| `referenced_by` | A "referenced by" entry of the current object; `None` until opened. |
| `open_referenced_by` | Opens the entry and reads its first page (nothing when the count is 0). |
| `close_referenced_by` | Closes the entry, forgetting what it read. |
| `show_more_referenced_by` | Appends the next page. |
| `retry_referenced_by` | Reads the page that failed again. |
| `linked_list` | The viewing list of a many-to-many relation; `None` until opened. |
| `open_linked` | Opens the viewing list and reads its first page. |
| `close_linked` | Closes the viewing list. |
| `show_more_linked` | Appends the next page. |
| `retry_linked` | Reads the page that failed again. |
| `saved_link_count` | The relation's saved link count, as read with the object. |
| `link_group` | How the Linked objects section shows a relation: editing, viewing or hidden (`LinkGroup`). |
| `link_editor_open` | The relation's editor is open (or a change or conflict keeps it so). |
| `open_link_editor` | Opens the relation's editor (only when editable now). |
| `close_link_editor` | Closes it (Done); refused while a save runs or a change or conflict is pending. |
| `addable_relations` | The relations "Add link to…" lists. |
| `m2m` | The relation's query and page (`M2mState`) for the editor's checklist. |
| `set_m2m_query` | Changes the checklist's query (search, linked only, page) and reads it. |

### The draft

| Operation | What it does |
| --- | --- |
| `draft` | The draft of the open or new object; `None` when the place has none. |
| `dirty` | The draft has changed fields or staged link changes. |
| `dirty_count` | Changed fields plus staged link changes. |
| `saving` | A save is running: editors are read-only and other writes are refused. |
| `draft_label` | The title of the object being edited. |
| `unsaved_description` | The close guard's item while the draft has changes. |
| `save_blocked_reason` | Why Save does nothing now (conflict panel up, or a save running). |
| `edit` | Sets a field from its editor (`EditorInput`). |
| `blur` | The field lost focus: issues show, a valid duration takes its canonical form. |
| `revert_field` | Puts one field back to its stored value. |
| `discard` | Reverts every field without asking. |
| `new_object` | Opens the form for a new object. |
| `can_create` | New objects can be created in a table now. |
| `cancel_new` | Cancels the new-object form and goes Back. |
| `leave_request` | The pending navigation the leave dialog asks about. |
| `confirm_leave` | Discard changes: the draft goes and the navigation happens. |
| `cancel_leave` | Keep editing. |

### Pickers

| Operation | What it does |
| --- | --- |
| `picker` | The open picker (`PickerState`). |
| `open_picker` | Opens the picker of a reference field and reads its first page. |
| `picker_search` | Searches the picker's list from its first page. |
| `picker_more` | Appends 25 more rows. |
| `pick` | Stages the picked object in the picker's field and closes it. |
| `clear_reference` | Stages NULL in a nullable reference field. |
| `close_picker` | Closes the picker without picking. |
| `open_link_picker` | Opens the picker for a reference link field of a link row. |
| `clear_link_reference` | Stages NULL in a nullable reference link field. |

### Save and conflicts

| Operation | What it does |
| --- | --- |
| `save` | Saves the draft (Ctrl+S): checks, then one transaction; sets the backup notice when it took the backup. |
| `try_again` | Sends the save a `Busy` answer refused again, unchanged (the Busy banner's Try again). |
| `can_try_again` | A save was refused as busy and can be sent again. |
| `conflict` | The conflict panel's content (`ConflictPanel`: yours and now, per field). |
| `reapply` | Re-apply my changes: lays the draft over the object as it is now; the user saves again. |
| `discard_mine` | Discard my changes: the object as it is now replaces the draft. |

### Link staging

| Operation | What it does |
| --- | --- |
| `toggle_link` | Ticks or unticks a row: stages an add or a removal; again undoes it. |
| `edit_link_field` | Edits a link field of a row: stages an update on a linked row, or edits a staged add. |
| `blur_link_field` | A link field lost focus: its issues show. |
| `undo_link` | Drops the staged change to a row. |
| `staged_link` | The staged change to one row, with its link-field editors. |
| `staged_rows` | Every staged change of a relation (`StagedRow`), those off the current page too. |
| `link_counts` | Links stored now, and staged adds, removals and edits (`LinkCounts`). |
| `link_conflict` | The relation's pending link conflict (`LinkConflict`). |
| `reapply_link` | Re-apply my change: stages the set-aside change again on the link as it is now. |
| `discard_link` | Discard it: drops the set-aside change. |

### Delete

| Operation | What it does |
| --- | --- |
| `can_delete` | Objects of a table can be deleted now (the config allows it; never a pickable table). |
| `delete_state` | The confirmation's state (`DeleteState`); `None` when no delete is going on. |
| `request_delete` | Reads the open object's impact, then opens the confirmation; a dirty draft is named and discarded when the delete happens. |
| `request_delete_of` | The same for a list item (the list is read again afterwards). |
| `cancel_delete` | Cancel or Close: nothing is deleted. |
| `confirm_delete` | Deletes with the impact's version and token and the config hash shown. |

## Errors

`fm_dbmanager::tool::DbmanagerErrorKind` has 22 kinds (`DbmanagerErrorKind::ALL`).
The user's sentence for each is `text::error_message`; the backend's own
`message` is the detail under "Details". A failed operation changes nothing
(writes are one transaction), except where noted.

| Kind | When |
| --- | --- |
| `NoDatabase` | An operation needs a database and none is open. |
| `NotAbsolute` | Open with a path that is not a full path. |
| `NotAFile` | The path is not an existing file (it was moved or deleted). |
| `DatabaseUnreadable` | The file is not a SQLite database or is damaged, its name is not valid Unicode, or it cannot be read when opened. |
| `OpenerFailed` | Edit config: the system could not open the config file in its editor. |
| `ConfigNotDroppable` | A `.toml` file was dropped; the config has one fixed location. |
| `DropAmbiguous` | The drop held anything but exactly one item. |
| `UnknownTable` | A table the app asked for is not in the database (it changed under the app). |
| `UnknownObject` | The object does not exist (deleted by another program). |
| `UnknownRelation` | A reverse or many-to-many list the app asked for does not exist. |
| `NotEditable` | A save, create or delete in a table the config or the database does not allow. |
| `ValidationFailed` | The save was refused for invalid values (fields, and issues on staged links); nothing is written. |
| `Conflict` | The object, or a staged link, was changed by another program after it was read; the conflict panel or the link conflict shows it. |
| `SchemaChanged` | The database's structure changed since it was read; reload. |
| `ConfigChangedOnDisk` | The config changed since the draft was checked; the draft is re-checked against the new rules and the save can be repeated. |
| `DatabaseReadOnly` | The file or its folder is read-only; browsing only. |
| `Busy` | Another program holds a lock for longer than the 3 second wait; Try again. Also when a backup copy cannot finish because the source keeps changing. |
| `BackupFailed` | The session's backup could not be written, so nothing was written. |
| `ImpactChanged` | What a delete affects changed after the user saw it; nothing is deleted, the new impact is shown. |
| `DeleteBlocked` | Other data depends on the object (or SQLite refused the delete); nothing is deleted. |
| `ConstraintFailed` | SQLite refused the change for a constraint the app cannot attribute to one field. |
| `Io` | Any other database error, a recent-list entry that is gone, or Edit config unable to determine or create the config location. |

## Recovery

Before the first write of each opened session (a save, link write or delete),
`session/backup.rs` copies the database with SQLite's online backup API to
`<file>.<UTC timestamp>.bak` beside it (`yyyymmddThhmmssZ`; if that name is
taken, `-1`, `-2` and so on are tried). A backup is never replaced and the app
never deletes one. If it cannot be written, `BackupFailed`: nothing is
written. Later writes in the same session take no new backup; opening the
database again starts a new session and takes a new backup before its first
write; a Reload keeps the session's backup (`Core::reload` adopts it). The first write's notice names the backup file.

To restore, close the database in the app (or quit), replace the database file
with the backup (copy it over, or rename it), and open the database again.

## Concurrency

- The database is opened with a 3 second busy wait. A lock held longer is
  `Busy`.
- Another program's changes appear the next time something reads them; the app
  does not poll the database.
- Every object read carries a version. Saving an object that changed since is
  a `Conflict`: nothing is written, the panel shows the user's values against
  the current ones, and the user re-applies or discards (`reapply`,
  `discard_mine`). A staged link that changed is a link conflict, set aside
  and re-applied or discarded on its own (`reapply_link`, `discard_link`).
- A schema change is noticed on the next request (`SchemaChanged`) and asks
  for a reload.
- A delete carries the impact's version and token; if the impact changed
  meanwhile, `ImpactChanged`.
- The config is watched (see above); a config change never silently changes
  what a prepared save means.

## Where the logic lives

### `crates/fm-dbmanager/src/` (no UI types)

| Module | What it holds |
| --- | --- |
| `db.rs` | Opens a SQLite file (`open`, `open_read_only`), the busy timeout, the read-only reason. |
| `state.rs` | The recent list (`RememberedState`, ten entries), persisted as `dbmanager/state`. |
| `value.rs` | `DbValue` (integers, reals, durations as strings). |
| `schema/` | Introspection: tables, columns, keys, foreign keys. |
| `config/` | The TOML overlay: `raw.rs` and `model.rs` (parse), `validate.rs`, `load.rs` (`LoadedConfig`, the one file and its hash). |
| `model/` | `resolve(&Schema, &ConfigReport) -> Model`: modes, kinds, rules, labels, links, reverse and many-to-many relations, diagnostics; `views.rs` has `TableView`. |
| `rules/` | `FieldRule`, `FieldKind`, `FieldIssue`, the pure `validate`, `duration.rs` (grammar, parse, format), `kinds.rs`. |
| `session/` | `Session`: reads (`read.rs`), change detection (`version.rs`), `save.rs`, `links.rs`, `backup.rs`, `delete.rs`, `check.rs` (read-only `check_database` for the Pipeline), `label.rs`, `key.rs`, `cell.rs`; `sql.rs` is the only module that assembles SQL text. |
| `tool/` | The tool core: `Core` (app-wide config, recent databases, open, drop, reload, close, edit-config target), `DbmanagerSnapshot`, `DbmanagerError` and its kinds (`types.rs`). |

### `crates/filemanager/src/tools/dbmanager/`

| File | What it holds |
| --- | --- |
| `backend.rs` | `DbmanagerBackend` (one method per `Core` operation) and `RealDbmanager`. |
| `model.rs` | `DbmanagerModel`: all behaviour, the operations above. |
| `draft.rs` | `Draft`: the pure edit state (fields, issues, staged links). |
| `text.rs` | The copy, including the shortcuts list (`SHORTCUTS`). |
| `fixtures.rs` | `FixtureEnv`: a real `Core` over a temp-dir database (tests and `test-support`). |
| `view/` | The views (the ui-implementer's): the frame, the workspace panes, the editors, the save bar, conflict, leave, picker, delete and the link editors. |

The app's shell side: `app/guard.rs` (close guard), `app/dirs.rs` (the
config location), `app/dev_mode.rs` (developer mode).

## Keyboard

The list is `text::SHORTCUTS`, drawn by the shortcuts help: Ctrl+O open, F5 or
Ctrl+R reload, Ctrl+E Edit config (developer mode), F8 config problems, Ctrl+S
save, Ctrl+N new, Ctrl+F search, Alt+Left and Alt+Right back and forward, F6 and
Shift+F6 between panes, Up, Down, Home and End in lists, PageUp and PageDown
between pages, Enter to open the focused item, Delete to delete the focused
object, Esc to undo a field's edit or close a picker or menu.

## Tests

`cargo test -p filemanager` covers the model against `FixtureEnv`;
`cargo test -p fm-dbmanager` covers the crate (the validation vectors are
`VALIDATION_CASES` in `crates/fm-dbmanager/src/test_data.rs`). The Windows end-to-end check is
[dbmanager-e2e.md](dbmanager-e2e.md).
