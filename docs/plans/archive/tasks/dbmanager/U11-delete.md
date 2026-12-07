# U11 — Database Manager: delete with its impact

Status: done (archived). Previous status: implemented and reviewed on the branch (1eaa8e5, review fixes 1bc9512; the reviewer approved it 2026-12-03), not yet merged to main. Previous status: approved (2026-11-21) (rewritten 2026-11-21 for GPUI; the React version is in git history)
Project: dbmanager (GPUI: gpui-migration)   Depends on: layout L3 (landed: the app is `crates/filemanager`, the shared UI (theme, widgets, probe, `fm_ui::text`) is `crates/fm-ui`, the harness is `crates/fm-shoot`), U6 (landed), gpui-migration M12c (landed, with `request_delete_of` of planner request R4), gpui-migration M12f (landed: the copy in `tools/dbmanager/text.rs`)

## Goal

Add **Delete…** to the sheet header and the Delete key on a focused list
item, and render the delete confirmation the model drives: the impact
preview, the blocked form with only Close, impact changed, config changed,
busy, and the success notice.

## Context

FileManager (Windows 11, GPUI + gpui-component). In the Database Manager
deleting is opt-in per table (`TableView.can_delete`; never on pickable
tables) and **always shows its impact first**: what else is deleted,
which links and link data are removed, which references are cleared or
reset, rows in tables this tool does not show (as counts), and whether
triggers may do more. The model (gpui-migration M12c) runs the preview,
the confirmation, the stale-impact and config-changed cases; this task
renders them. Destructive: the dialog starts on Cancel and Delete is the
danger button.

### Model (M12c + R4)

```rust
pub enum DeleteState { Checking { label }, Confirm(DeleteDialog), Blocked(DeleteDialog), Deleting(DeleteDialog) }
pub struct DeleteDialog { pub table, pub key, pub label, pub impact: DeleteImpact, pub discards_draft: bool,
                          pub notice: Option<DeleteDialogNotice> }   // ImpactChanged | ConfigReloaded; .copy()
// DeleteDialog::blocking_groups(), other_groups(), generic_block() (text::DELETE_BLOCKED_GENERIC)
impl DbmanagerModel {
    pub fn request_delete(&mut self, cx);                                   // the open object
    pub fn request_delete_of(&mut self, table: &str, key: ObjectKey, label: &str, cx);   // R4: a focused list item
    pub fn delete_state(&self) -> Option<&DeleteState>;
    pub fn confirm_delete(&mut self, cx);  pub fn cancel_delete(&mut self, cx);
    pub fn can_delete(&self, table: &str) -> bool;
    pub fn notice(&self) -> Option<&Notice>;                                // Notice::Deleted, Notice::DeleteConflict
}
```

(All landed as written, `request_delete_of` included. The impact-changed
and config-changed notices are the dialog's `notice`, not `Notice`s.)
Copy (`text.rs`): "Delete…", "Checking…", the title "Delete “<label>”?",
the description, the group lines ("Also deleted: …", "Links removed: …
The values stored on these links are lost.", "Reference cleared: …",
"Reference reset to its default: …", "Not shown in this tool: …", "(through
the objects above)", "at least 10000", "and N more"), the triggers warning,
"Nothing else references it.", "Your unsaved changes to it are
discarded.", blocked title "“<label>” can't be deleted." and description,
"If it could be deleted, this would also happen:", "Cancel", "Delete",
"Close", "What this delete affects changed. Review it again.", "The config
changed and was reloaded. Review the delete again.", "Deleted “<label>”
and N related rows.".

Focus hints (R5): `DeleteNotice` → the dialog's notice; `ListHeading` after
success.

### Widgets and tokens

`button` (`.danger()` with `trash` icon; `.busy`), `sync_confirm` with
`ConfirmSpec { wide: true, confirm: Some(Danger "Delete", trash) | None
(blocked: cancel_label "Close"), busy, extra }`, `Banner` (Warn for the
in-dialog notices and the triggers line), `text::*`. Tokens: `surface`,
`border`, `text`, `text_muted`, `warn`, `danger`.

### Look

- **Delete…** in the sheet header, right; danger variant with `trash`;
  busy "Checking…" while `Checking`; only when `can_delete` and the object
  exists.
- **Dialog** (`sync_confirm` key `"db-delete"`, wide 640 px): title;
  description; in the scrolling `extra` region: the notice (warn banner)
  when present, the dirty-draft line, the groups in order (group title
  14 px 600, lines 14 px, samples, "and N more"), the triggers warn line;
  footer Cancel (focused) + Delete (danger, busy while `Deleting`;
  Cancel/Escape inert then). **Blocked**: the blocked title and
  description, the blocking groups first, then "If it could be deleted…"
  and the rest, only **Close**.

### Keys

**Delete** on a focused object-list item (U3's list) → `request_delete_of`
when the table allows deleting. Add `text::DELETE_KEYS` to `BOUND` in
`view/shortcuts.rs`, so the help lists the row "Delete · Delete the focused
object… · Focus is on an object and the table allows deleting" from
`text::SHORTCUTS` (key names come from `text.rs`, never literals in the
view; the source check `crates/filemanager/tests/key_labels.rs` enforces
it).

Debug selectors: `db-delete`, `dialog-confirm`, `dialog-cancel`.

**Copy composition (decided 2026-11-29).** The view never joins copy
strings. Every displayed sentence or label is one `text.rs` value or
function result. For example, the lookup crumb is
`text::table_crumb_lookup(name)`, not `table_crumb` + " " +
`LOOKUP_SUFFIX`. A heading and its group lines are separate elements, not
one joined string. If a composed string is missing, report it; the backend
adds it to `text.rs`.

**Hosting rules (after the U3 and U4 reviews, 2026-11-23).**

- **Sizing.** The chrome hosts the tool view in a `flex_1` / `min_h_0`
  column and cannot style it. So this task's root view is `size_full`, adds
  its own padding (16 px vertical, 24 px horizontal: `SPACE_4` / `SPACE_5`
  from `fm_ui::theme::tokens`), and handles its own scrolling (an
  `overflow_y_scroll` region inside the root, not the root's parent).
- **Confirmations.** If this view shows a confirmation, call `sync_confirm`
  only from a model observer (`cx.observe(&model, …)`), never inside
  `render`. Opening or closing a dialog during render re-enters the window.

**Scenario tags (planner rule, 2026-11-22, after M4).** The screenshot
harness resolves `Step::Click` and `Scenario::clip` only by `.tag("<name>")`
names (`fm_ui::probe`, `crates/fm-ui/src/probe.rs`); GPUI's debug selectors cannot be
read outside `VisualTestContext`, so they do not work in the harness. Every
element a scenario clicks or clips therefore carries `.tag("<name>")` as the
**outermost (last) call of its builder chain**, using the names this plan
lists (where this plan says "debug selector", read "tag"). If a
`VisualTestContext` view test also clicks the element, add
`.debug_selector(..)` with the same name as well.

**Running beside another UI task (planner, 2026-12-03, at the
orchestrator's request; no change of scope or design).** U11 depends only
on U6, so it may run at the same time as one of U7, U9 or U10 (never U8:
both edit `object_list.rs`, `sheet_header.rs`, `shortcuts.rs` and
`keys.rs`), in **one shared working tree**. For that, the two runs' files
must be disjoint apart from a few named one-line registrations. This task
therefore:

- puts its tests not in `view/tests.rs` but in its own child module of it,
  `view/tests/delete.rs`, declared by appending one line, `mod delete;`, at the end of
  `view/tests.rs`. A child module sees its parent's private helpers: start
  the file with `use super::*;` and use `open`, `idle`, `click`, `press`,
  `has`, `body` and the rest as they are. Do not change anything else in
  `view/tests.rs`; a helper you need that it lacks goes in your own test
  file;
- edits `view/mod.rs` only as follows: add `mod delete;`; one call line at the start of `model_changed`, e.g. `delete::sync_dialog(self, window, cx);`, which calls `sync_confirm` for key `"db-delete"` with the current `delete_state()` (it updates or closes an open dialog, so it can run on every change); and, only if the dialog needs view state, one field of a type `delete.rs` defines with its one initializer line in `DbmanagerView::new`. Nothing else in `mod.rs` is
  reordered, reformatted or rewritten;
- adds the Delete key on a focused list item in `view/keys.rs` (an action beside `RowUp`…`RowPageDown` and its `"delete"` binding in `ensure_bindings`) and handles it in `object_list.rs`; this task is the only one of the pair that edits `keys.rs`;
- edits every shared file (`mod.rs`, `tests.rs`) with small anchored
  string edits, never by rewriting the whole file, and formats only its own
  files (`rustfmt --edition 2021 <file>…`), not with `cargo fmt --all`;
  `cargo fmt --all --check` stays the acceptance check;
- treats a build or test failure in a file it does not own as the other
  run's work in progress: wait and re-run, never fix it;
- commits only its own paths (`git commit -m "…" -- <path>…`). If
  `mod.rs` or `tests.rs` also holds the other run's registration lines when
  you commit, say so in your report: the orchestrator decides whether the
  two runs land as one commit.

## Files

Paths are under `crates/filemanager/src/`.

Create: `tools/dbmanager/view/delete.rs`, `tools/dbmanager/view/tests/delete.rs` (this task's tests).
Edit: `tools/dbmanager/view/{sheet_header.rs,object_list.rs,banners.rs,shortcuts.rs,keys.rs}`; `view/mod.rs` and `view/tests.rs` only for the registration lines of "Running beside another UI task" above.
Do not edit (U7, U9 or U10 may be editing them at the same time): `view/{reference.rs,field_row.rs,values.rs,sheet.rs,checklist.rs,link_fields.rs,editors.rs,picker.rs}`.
Do not touch: model, draft, text, fixtures, other tools, the domain crates (`crates/fm-core`,
`crates/fm-dbmanager`, …), fm-ui's non-visual modules (`platform/`,
`jobs.rs`, `probe.rs`, `path.rs`, `text.rs`), `crates/fm-shoot`,
`docs/plans/`.

## Skill

None here; U14 critiques `dbmanager-delete` and `-delete-blocked`.

## Acceptance criteria

- Delete… and the Delete key appear only when allowed; the dialog renders
  every `DeleteState` and notice; blocked offers only Close.
- Keyboard: the dialog starts on Cancel; Escape cancels (not while
  deleting).
- Labels/tooltips; no colour literal outside `fm_ui::theme`; `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
  (pedantic) and `cargo clippy -p fm-shoot --all-targets -- -D warnings`
  (the harness and the app with `test-support`; it builds every view);
  `cargo test --workspace` (it runs the harness's tests too).

## Tests proving completion

`tools/dbmanager/view/tests/delete.rs` (a child module of `view/tests.rs`; fixtures over a temp database):
`delete_button_only_when_allowed`, `delete_previews_then_dialog_starts_on_cancel`,
`blocked_dialog_offers_only_close`, `impact_changed_notice_in_dialog`,
`delete_key_on_list_item_opens_dialog`, `success_notice_and_focus_list`,
`dirty_draft_line_in_dialog`.

## States covered

Checking, confirmable, blocked, impact changed, config changed, deleting,
deleted; no impact.

## Out of scope

Scenarios (U14).
