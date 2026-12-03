# U11 — Database Manager: delete with its impact

Status: approved (2026-11-21) (rewritten 2026-11-21 for GPUI; the React version is in git history)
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

## Files

Paths are under `crates/filemanager/src/`.

Create: `tools/dbmanager/view/delete.rs`.
Edit: `tools/dbmanager/view/{sheet_header.rs,object_list.rs,banners.rs,shortcuts.rs,tests.rs}`.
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

`tools/dbmanager/view/tests.rs` (fixtures over a temp database):
`delete_button_only_when_allowed`, `delete_previews_then_dialog_starts_on_cancel`,
`blocked_dialog_offers_only_close`, `impact_changed_notice_in_dialog`,
`delete_key_on_list_item_opens_dialog`, `success_notice_and_focus_list`,
`dirty_draft_line_in_dialog`.

## States covered

Checking, confirmable, blocked, impact changed, config changed, deleting,
deleted; no impact.

## Out of scope

Scenarios (U14).
