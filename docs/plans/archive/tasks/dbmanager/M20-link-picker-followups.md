# M20 — Database Manager: link-picker follow-ups from the M19 review

Status: done (archived). Previous status: approved (2026-12-03, the human, by direct answer); proposed (2026-12-03, planner, at the orchestrator's request: the
low findings of the M19 review, a061b35, approved; model and model tests
only, no view file).
Project: dbmanager   Depends on: dbmanager M19 (landed on the branch,
a061b35: the link-field picker in
`crates/filemanager/src/tools/dbmanager/model.rs` — `PickerState.link`,
`open_link_picker`, `close_stale_link_picker`, `link_field_has_editor`,
`FocusHint::LinkPickerTrigger`; the fixture
`FixtureEnv::add_reference_link_field`; the tests under
`// ---- link-field reads and the link-field picker ----` in
`crates/filemanager/src/tools/dbmanager/tests.rs`). May run beside any
dbmanager U task (U12 is running now); it touches no view file.

## Goal

1. "Re-apply my change" on a link conflict closes a link picker whose row
   the re-staged change leaves without that editor (a re-staged removal).
2. A link picker stays open under the delete dialog, as an object-field
   picker does, and is closed during the dialog only when its row really
   loses the editor, not merely because the dialog is up.
3. Two test-only fixes: a refusal assertion while a save runs, and one
   misplaced `use`.

## Context

### What exists (M19)

- A link field is a column of a many-to-many junction row (here
  `contribution`, relation constant `CONTRIB` in `tests.rs`) shown on the
  checklist row of `other` (an `ObjectKey`). When that column is a foreign
  key, the row shows Change…/Choose…, which opens the shared picker with
  `PickerState.link == Some((relation, other))` and `field` the column.
- `DbmanagerModel::link_field_has_editor(relation, other, field)` (private)
  is true when the relation is editable now (`editable_relation`, which
  returns `None` while `write_in_progress` or `self.delete.is_some()`), the
  field is an FK link field, and the row is either staged and not a removal
  with that column, or an unstaged linked row on the current page whose
  field has an editor.
- `close_stale_link_picker(&mut self)` (private, model.rs ~2211) takes the
  picker when its link row no longer has that editor and sets
  `focus_hint = Some(FocusHint::LinkPickerTrigger { relation, other, field })`.
  It is called at the end of `toggle_link`, `undo_link`, `discard`,
  `m2m_done`, `recheck_done` and `link_conflict_read`. An object-field
  picker (`link: None`) is never touched by it.
- What the view does with the hint (the ui-designer's rule, recorded here
  so you know it needs nothing new): focus moves to the trigger or the
  sheet's heading only if focus was inside that picker; otherwise it stays
  where it is. The hint carries everything the view needs, whatever closed
  the picker.

### Finding 1: `reapply_link` (model.rs ~2896)

`reapply_link(relation)` takes the relation's `LinkConflict` and inserts
`conflict.rebased.staged` into the draft. `rebase_link`
(`crates/filemanager/src/tools/dbmanager/draft.rs` ~1414) turns a set-aside
**remove** whose link still exists into a remove against the fresh version.
Between the conflict and the re-apply the row is unstaged and linked, so it
has editors and the user can open its Publisher picker; re-applying then
stages the removal, the row loses the editor, and the picker stays open on
a row that cannot take a pick. `reapply_link` is missing from the close
sites.

### Finding 2: the delete dialog (decided here)

Today, with a picker open, `begin_delete` (model.rs ~2996) closes nothing:

- an **object-field** picker stays open. The delete dialog is the app's
  only modal (`.overlay_closable(false)`), so its popover cannot be reached
  while the dialog is drawn; after Cancel the user is back in it. (A pick
  in the short "Checking…" moment before the dialog draws would still be
  applied: `pick` and `edit` guard only `write_in_progress`.)
- a **link** picker also stays open, but `link_field_has_editor` is false
  for the whole dialog (`editable_relation` refuses while
  `self.delete.is_some()`, and `confirm_delete` also sets
  `write_in_progress`). So any `close_stale_link_picker` call during the
  dialog — a checklist page read finishing, the config watcher's reload
  and re-check, a `ConfigChangedOnDisk` delete re-run — closes it although
  its row has not changed. Whether the user finds the picker after Cancel
  depends on background timing.

**Decision (planner, 2026-12-03): `begin_delete` does not close a link
picker; both kinds of picker stay under the dialog, and the staleness test
ignores the dialog.** Reasons:

1. Consistency: object-field pickers stay, and closing only link pickers
   would make the two behave differently for the same user action. No UX
   changes: what the user sees is what an object-field picker already does.
2. The modal makes the open picker harmless: nothing behind the dialog can
   be clicked or focused, and Cancel restores the user's context.
3. Closing on `begin_delete` would not remove the real flaw (timing-
   dependent closes), only hide it for one call site; and when the open
   object is deleted, `deleted` → `enter` already drops every picker.
4. `close_stale_link_picker` answers "has the row lost the editor?", which
   is a fact about the staging, the page and the config, not about a
   transient write or dialog. Its transient-state guards belong to the
   actions (open, pick, clear), which keep them.

Not changed (recorded, no question raised): a link pick in the "Checking…"
moment is dropped (`pick` finds no editable relation) while an object-field
pick is applied. The window is a few milliseconds before the modal draws;
unifying it is not worth a rule.

### Rules that bind this task

- Rust is `cargo fmt` clean and passes clippy with `pedantic`,
  `-D warnings`; silence only with a scoped
  `#[expect(clippy::<lint>, reason = "...")]`, never a crate-wide `allow`.
- **The boundary.** Views use the domain's session types through the
  tool's model; there is no mirror. The public API of
  `crates/filemanager/src/tools/dbmanager/model.rs` and `text.rs` is the
  boundary with the ui-implementer. This task changes no public item and
  adds none; the view needs no change.
- No blocking I/O on the UI thread: nothing here adds a read.
- Strings: none added or changed.
- Tests that touch the filesystem run in a temp dir: `FixtureEnv` owns one.
  Never a real path.
- **Shared checkout.** A ui-implementer may be editing
  `crates/filemanager/src/tools/dbmanager/view/` in the same working tree.
  Do not touch any file under `view/` (including `view/tests.rs` and
  `view/tests/`). If a build or test fails in a `view/` file, that is the
  other run's work in progress: wait and re-run, do not fix it. Format only
  your own files (`rustfmt --edition 2021 <file>…`), not with
  `cargo fmt --all` (it would rewrite the other run's files);
  `cargo fmt --all --check` is still the acceptance check. Commit only your
  paths with `git commit -m "…" -- <path>…`; never `git commit -a`,
  `git add -A` or `git add .`.

## Work

### 1. `reapply_link` closes a stale link picker

In `DbmanagerModel::reapply_link`, after the re-based change is inserted
into the draft (`draft.links_mut().insert(staged)`) and before
`cx.notify()`, call `self.close_stale_link_picker();`. Call it on every
path that reaches the end (also when nothing was staged: it is a no-op
then). Extend the doc comment of `close_stale_link_picker` if it lists its
callers.

### 2. The staleness test ignores the delete dialog and a running write

Split the guard out of the two private helpers, without changing any
public behaviour:

- `fn relation_link_fields(&self, relation: &str) -> Option<Vec<FieldView>>`:
  what `editable_relation` does today **minus** its first check
  (`self.write_in_progress || self.delete.is_some()`).
  `editable_relation` becomes that check followed by
  `self.relation_link_fields(relation)`; its callers are unchanged.
- `fn link_field_editor_exists(&self, relation, other, field) -> bool`:
  today's `link_field_has_editor` body over `relation_link_fields`.
  `link_field_has_editor` becomes
  `!self.write_in_progress && self.delete.is_none() && self.link_field_editor_exists(..)`;
  its callers (`open_link_picker`, `clear_link_reference`, any other) are
  unchanged.
- `close_stale_link_picker` uses `link_field_editor_exists`.

Do **not** add a close to `begin_delete`, `request_delete`,
`request_delete_of`, `cancel_delete` or `confirm_delete`. One-line doc
comments on the two new private functions, saying why the guard is not in
them.

`send_save` keeps dropping every picker; that is unchanged.

### 3. Tests (in `crates/filemanager/src/tools/dbmanager/tests.rs`)

Use the helpers that section already has: `started_with_reference_link`,
`open_book`, `toggle`, `open_link_picker` (it calls `idle` after),
`picker_link`, `link_trigger`, `hint`, `save_and_idle`, `act`, `read`,
`idle`, `rowid`, `CONTRIB`. As the existing tests use the fixture: author **2** is
linked to book 1 and author **3** is not; the Publisher field
(`publisher_id`) is editable on an existing link; `role` is a plain text
column of `contribution`.

a. **New:** `link_picker_closes_when_reapply_restages_a_removal`
   1. `started_with_reference_link`, `open_book(.., 1)`.
   2. `toggle(.., CONTRIB, &rowid(2))` (a staged removal of author 2).
   3. `env.exec("UPDATE contribution SET role = 'translator' WHERE book_id = 1 AND author_id = 2")`;
      `save_and_idle`.
   4. Assert `m.link_conflict(CONTRIB)` is `Some`, its
      `rebased.outcome == RebaseOutcome::Staged`, and
      `m.staged_link(CONTRIB, &rowid(2))` is `None` (set aside).
   5. `open_link_picker(cx, &model, 2)`; assert `picker_link` is `Some`
      (the unstaged linked row has the editor); `hint(..)` to clear any
      earlier hint.
   6. `act(.., |m, cx| m.reapply_link(CONTRIB, cx))`.
   7. Assert the staged link of author 2 has `stage() == LinkStage::Remove`,
      `picker_link` is `None`, and `hint(..) == Some(link_trigger(2))`.

   If step 4 finds no conflict (the removal did not conflict on a changed
   `role`), rewrite another column of that row in step 3 (for example
   `position`) and say so in your report; do not weaken the assertions.

b. **New:** `link_picker_stays_under_the_delete_dialog`
   1. `started_with_reference_link`, `open_book(.., 1)`,
      `open_link_picker(.., 2)`; assert open.
   2. `act(.., DbmanagerModel::request_delete)`; `idle`; assert
      `m.delete_state()` is `Some` and the picker is still open
      (`begin_delete` closes nothing).
   3. Re-read the same checklist page while the dialog is up:
      `act(.., |m, cx| m.set_m2m_query(CONTRIB, "", false, 0, cx))`;
      `idle`; assert the picker is still open (author 2 is still on the
      page; before this task it closed here).
   4. `act(.., DbmanagerModel::cancel_delete)`; assert no delete state and
      the picker still open; `act(.., |m, cx| m.pick(rowid(2), cx))`;
      assert `m.staged_link(CONTRIB, &rowid(2))` is `Some` with
      `stage() == LinkStage::Update` (the pick reached the row).
   5. A real staleness still closes it under the dialog. In this order:
      `act(.., |m, cx| m.undo_link(CONTRIB, &rowid(2), cx))` (row 2 is
      unstaged again; `undo_link` is refused under the dialog, so it comes
      first) → `open_link_picker(.., 2)` → `request_delete` → `idle` →
      `act(.., |m, cx| m.set_m2m_query(CONTRIB, "Castellan", false, 0, cx))`
      → `idle` → assert `picker_link` is `None`. ("Castellan" is the search
      M19's `link_picker_closes_when_its_link_loses_the_editor` (c) uses to
      take the unstaged row 2 off the page.)

c. **Extend** `link_picker_refused_on_create_only_fk_of_existing_link`. At
   its end it does `act(cx, &model2, DbmanagerModel::save);` then asserts
   the picker is gone, then `idle(cx, &model2);`. Between that assertion
   and the `idle`, add:
   - `assert_eq!(read(cx, &model2, DbmanagerModel::save_blocked_reason), Some(text::REASON_SAVING));`
     (proves the save is running, so the refusal below is the write guard);
   - `act(cx, &model2, |m, cx| m.open_link_picker(CONTRIB, &rowid(3), "publisher_id", cx));`
     — directly, **not** through the `open_link_picker` helper, which
     idles;
   - `assert!(picker_link(cx, &model2).is_none(), "refused while the save runs");`

d. **Move** `use super::model::PickerState;` (tests.rs ~4422, under the
   section comment) into the `use super::model::{ … };` group at the top
   of the file (lines ~17–19), keeping that list sorted as rustfmt leaves
   it. The other mid-file `use` lines are not this task's.

Existing tests must pass unchanged, in particular
`link_picker_closes_when_its_link_loses_the_editor`,
`link_conflict_keeps_other_edits_and_offers_reapply` and every
`delete_*` test. If one fails, report it with the output rather than
changing its expectation.

## Files

Edit: `crates/filemanager/src/tools/dbmanager/model.rs` (§1, §2),
`crates/filemanager/src/tools/dbmanager/tests.rs` (§3).

Do not touch: anything under `crates/filemanager/src/tools/dbmanager/view/`,
`draft.rs`, `text.rs`, `fixtures.rs`, `backend.rs`, `mod.rs`,
`crates/fm-dbmanager`, other tools, `crates/fm-ui`, `crates/fm-shoot`,
`docs/`, `CLAUDE.md`.

## Acceptance criteria

- `reapply_link` calls `close_stale_link_picker` after re-staging.
- `close_stale_link_picker` judges the row through
  `link_field_editor_exists` (no write/delete guard); `open_link_picker`,
  `clear_link_reference`, `pick` and every other caller of
  `editable_relation` / `link_field_has_editor` keep their guards.
- `begin_delete` and the other delete entry points close no picker.
- No public item added, renamed or removed; no string changed.
- The tests of §3 exist and pass; all existing tests pass unchanged.
- `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`;
  `cargo clippy -p fm-shoot --all-targets -- -D warnings`;
  `cargo test --workspace`.

## Tests proving completion

§3 a–c, plus the whole existing `tools::dbmanager::tests` module.

## Compatibility and regressions

- Behaviour changes only for a link picker: it now closes on a re-apply
  that removes its editor, and no longer closes during a delete dialog or a
  confirmed delete unless its row lost the editor.
- `editable_relation`'s and `link_field_has_editor`'s results are
  unchanged for every caller.
- The view (U12) consumes `FocusHint::LinkPickerTrigger` whatever closed
  the picker; nothing on its side changes.

## Out of scope

- Closing object-field pickers on delete, or any other change to how
  pickers look or take focus (a UX question for the ui-designer if it ever
  comes up).
- The "Checking…" moment's pick asymmetry (see Finding 2).
- Any view file, copy, fixture or domain change.

## Risks

- `cargo test --workspace` compiles the view files a ui-implementer may be
  editing; a red build there is not this task's (see "Shared checkout").
- Book 1's delete in the `Loaded` fixture may come back Blocked rather than
  Confirm once `add_reference_link_field` has run; either is a delete
  dialog (`delete_state().is_some()`), which is all §3 b needs.
