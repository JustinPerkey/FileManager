# U6 — Database Manager: save bar, error summary, conflict panel, leave dialog, notices

Status: done (archived). Previous status: implemented and reviewed on the branch (cefa3f2; the reviewer approved it 2026-12-03), not yet merged to main. Previous status: approved (2026-11-21) (rewritten 2026-11-21 for GPUI; the React version is in git history)
Project: dbmanager (GPUI: gpui-migration)   Depends on: layout L3 (landed: the app is `crates/filemanager`, the shared UI (theme, widgets, probe, `fm_ui::text`) is `crates/fm-ui`, the harness is `crates/fm-shoot`), U5 (landed), gpui-migration M12b (landed), gpui-migration M12f (landed: the copy in `tools/dbmanager/text.rs`), gpui-migration M3d and U13 (landed: key-cap labels from `text.rs`)

**Changed 2026-12-03 (ui-designer, after the planner's check against
commit 158f0ea):** the design no longer has a "saved" notice. A successful
save shows as the clean save bar ("No unsaved changes", Save and Discard
changes disabled) and the focus move to the sheet's heading; the model's
`announcement()` ("Saved.") is not drawn anywhere. No model or text change.
The Layout, States and Tests sections below say so.

**Added 2026-12-03 (planner): U5's review follow-ups.** The reviewer
approved U5 (commit adb077f) with non-blocking findings; this task closes
them, since it already works on saving and the editors' read-only state.
All are in `crates/filemanager/src/tools/dbmanager/view/`:

1. **Pick test** (`tests.rs`): open an allowed-values field's select and
   pick, once "Not set" and once a value, covering `on_pick` in
   `editors.rs`: `NOT_SET_VALUE` → `EditorInput::Choice(None)`, any other
   value → `Choice(Some(value))` (assert the draft's input after each).
2. **Keyboard tests** (`tests.rs`): Tab from the first editor reaches every
   editor of the open object and each **Clear** button in order; Space on a
   focused boolean checkbox cycles it (as the model's `Bool` input says);
   typing into an editor while `saving()` is true leaves the draft
   unchanged.
3. **Escape edge cases** (`editors.rs`, with a test each): (a) after
   selecting text in a changed field, one Escape must revert the field
   (today the first press only clears the selection and a second reverts);
   (b) Escape with an open select popup closes the popup and reverts the
   field in one press; (c) while saving, Escape on a changed field must not
   revert, and must still `stop_propagation` so it does not reach the
   sheet's or the shell's Escape handler.
4. **`read_body`** (`values.rs`): the draft filter also checks
   `d.key() == Some(&view.key)`, so a draft of another object of the same
   table is never drawn over the loaded object.
5. **`issues()`** (`editors.rs`): drop the redundant `text_size` wrapper
   (the text style is set once).

Acceptance adds: the tests of items 1–3 and 4 (a draft for another key is
not drawn) pass; nothing else in the editors' look changes.

## Goal

Render the save flow the model runs: the save bar (count, Discard changes,
Save, Ctrl+S), the error summary, the object conflict panel, the "Discard
unsaved changes?" leave dialog, the save-related banners and notices
(backup, schema changed, busy, config changed, config reloaded), and check
the Database Manager's line in the app's close prompt.

## Context

FileManager (Windows 11, GPUI + gpui-component). Database Manager saves are
explicit and transactional; the first write of a session takes a backup
beside the database; a failure changes nothing; leaving or closing with a
dirty draft asks first; after a config change the model re-checks the draft
and **never retries a save on its own**. All of that is the model's
(gpui-migration M12b); this task renders it.

Rules: views render `DbmanagerModel` and call its methods; copy from
`text.rs`; destructive choices (Discard changes in the leave dialog) use
the danger button; every control keyboard reachable and labelled.

### Model (M12b)

```rust
impl DbmanagerModel {
    pub fn draft(&self) -> Option<&Draft>;  pub fn dirty(&self) -> bool;  pub fn dirty_count(&self) -> usize;
    pub fn discard(&mut self, cx);  pub fn save(&mut self, cx);  pub fn saving(&self) -> bool;
    pub fn conflict(&self) -> Option<&ConflictPanel>;     // rows: field, yours, now; others_changed
    pub fn reapply(&mut self, cx);  pub fn discard_mine(&mut self, cx);
    pub fn leave_request(&self) -> Option<&LeaveRequest>; // label of the object being left
    pub fn confirm_leave(&mut self, cx);  pub fn cancel_leave(&mut self, cx);
    pub fn notice(&self) -> Option<&Notice>;  pub fn dismiss_notice(&mut self, cx);   // Backup, ConfigReloaded, ConfigChangedWhileEditing, …; Notice::copy()
    pub fn error(&self) -> Option<&ViewError>;           // ValidationFailed, SchemaChanged (+ Reload), Busy (+ Try again), …
    pub fn reload(&mut self, cx);
    pub fn try_again(&mut self, cx);  pub fn can_try_again(&self) -> bool;   // Busy: resend the refused save unchanged
    pub fn save_blocked_reason(&self) -> Option<&'static str>;   // text::REASON_SAVING, REASON_CONFLICT, …
    pub fn announcement(&self) -> Option<&str>;  pub fn announcement_generation(&self) -> u64;   // "Saved." / "Created <label>.": not drawn (below)
}
```

**No saved notice (design decision, 2026-12-03).** `Notice` has no saved
variant, and the design wants none: a notice that must be dismissed after
every save is noise in a tool used all day. A successful save is shown by
what changes on screen: the sheet shows the saved values, the save bar's
status reads "No unsaved changes" (`text.rs`), Save and Discard changes
disable, and when focus was on Save the model's `SheetHeading` focus hint
moves it to the sheet's h2. The model also sets `announcement()` to
`text::SAVED_SENTENCE` ("Saved.") and bumps `announcement_generation()`;
the Database Manager draws no announcements (live announcements are an
open question for the human), so **do not render `announcement()` or
`SAVED_SENTENCE` anywhere**, and do not build a saved notice in the view.
Render exactly the notices `Notice` has.

Copy (`text.rs`): "3 unsaved changes" (and 1), "No unsaved changes",
"Saving…", "Save", "Discard changes", "Resolve the conflict first.", the
error summary heading ("Nothing was saved. Fix the problems below and save
again.") and item lines, the conflict message ("“Dune” was changed by
another program after you opened it. Nothing was saved."), "Yours:",
"Now:", "N other fields changed too", "Re-apply my changes", "Discard my
changes", the leave dialog title "Discard unsaved changes?", body "Your
changes to “<label>” are not saved. If you leave now, they are
discarded.", "Keep editing", "Discard changes", the banners (backup "A
backup of the database was saved before this first change: <path>.";
schema changed + "Reload"; busy + "Try again"; config changed while
editing), the reload notices ("The config was reloaded." / "…These
changes no longer apply and were removed: <names>.").

The close prompt (gpui-migration U4) lists every tool's `unsaved_work`;
the model registers "Database Manager: your changes to “<label>” are not
saved." (M12b). Nothing to render here; this task only tests it.

Focus hints (`take_focus_hint()`, R5; each hint is returned once):
`ErrorSummary` → the summary; `ErrorBanner` → the banner; `SheetHeading`
→ the h2 (after a save that disabled the focused Save).

### Widgets and tokens

`button` (primary, `.danger()`, `.busy`, `.shortcut(key_hint(text::SAVE_KEYS))`), `Banner`
(`.action`, `.dismiss`, `.details`), `sync_confirm` (`cancel_label`
"Keep editing", `ConfirmVariant::Danger`), `text::*`, `icon`. Tokens:
`surface`, `border`, `text`, `text_muted`, `danger`, `warn`.

### Layout

- **Save bar**: the last item of the sheet pane, outside its scroll region:
  `surface`, 1 px `border` rule above, padding 12/24, a row (8/16 gaps):
  status text (14 px; "3 unsaved changes", or the blocked reason muted),
  then right-aligned **Discard changes** (secondary; disabled when clean)
  and **Save** (primary; busy "Saving…"; disabled when clean or a conflict
  is unresolved; tooltip "Shortcut: Ctrl+S"). Hidden when nothing on the
  sheet is editable.
- **Error summary** (above the fields, under the sheet header): `surface`,
  1 px `danger` border, radius 6, padding 8/12, `x-circle`, heading, one
  quiet button per issue ("<Field>: <message>") that focuses that field's
  editor; focusable.
- **Conflict panel** (same place): `surface`, 1 px `warn` border, radius 6,
  padding 12; `alert-triangle`; the message; per changed field "<Field>"
  600, "Yours: …", "Now: …" (values mono where the field is); the "others
  changed" line; **Re-apply my changes** (primary) and **Discard my
  changes**.
- **Leave dialog**: `sync_confirm` key `"db-leave"` while `leave_request()`
  is `Some`: title and body above, Cancel = "Keep editing" (focused),
  confirm "Discard changes" danger → `confirm_leave`; Keep editing/Escape →
  `cancel_leave`.
- **Banners** in U2's order, adding: schema changed (Warn, **Reload**)
  after "config changed on disk", busy (Warn, **Try again** → `try_again`, shown while `can_try_again()`)
  after the command error; **notices** (Info, dismissible → `dismiss_notice`)
  last: backup, config reloaded (with dropped names). There is no saved
  notice; after a save the bar reads "No unsaved changes" (above).

### Keys

**Key-cap labels (app-wide rule, 2026-12-02; gpui-migration U13).** Key
names a user reads are copy from `tools/dbmanager/text.rs`, never string
literals in the view: a button's hint is
`.shortcut(fm_ui::text::key_hint(text::<ACTION>_KEYS))` (the button
adds "Shortcut: "), and the help rows come from `text::SHORTCUTS` through
`view/shortcuts.rs`'s `rows()`, which lists only the rows whose keys are in
its `const BOUND: &[Keys]` (`fm_ui::text::Keys`). The source check
`crates/filemanager/tests/key_labels.rs` fails on `.shortcut("…")` or a
literal in `keys:`. Key binding specs in `keys.rs` (`"ctrl-s"`) stay as
they are. This task adds `SAVE_KEYS` to `BOUND`.


Ctrl+S → `save` when `dirty()` (works inside inputs). Escape stays the
field revert (U5).

Debug selectors: `db-save`, `db-discard`, `db-save-status`,
`db-error-summary`, `db-conflict`, `db-reapply`, `db-discard-mine`,
`db-notice`.

**Navigation while saving (from the M12b review, 2026-11-27).** While
`saving()`, the model refuses navigation silently. The view must make the
refusal visible:

- disable Back, Forward, the table choice, the list's object links and
  Reload;
- show the model's `REASON_SAVING` text (from `text.rs`) as their reason,
  in the tooltip or beside the save bar.

Test: `navigation_disabled_with_reason_while_saving`.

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

Create: `tools/dbmanager/view/{save_bar.rs,error_summary.rs,conflict.rs,leave.rs}`.
Edit: `tools/dbmanager/view/{sheet.rs,banners.rs,keys.rs,shortcuts.rs,editors.rs,values.rs,mod.rs,tests.rs}`
(add `text::SAVE_KEYS` to `BOUND` in `shortcuts.rs`, which lists the help
row "Ctrl+S · Save (Create on a new object) · The sheet has unsaved
changes" from `text::SHORTCUTS`).
Do not touch: model, draft, text, fixtures, other tools, `app/`, the domain crates (`crates/fm-core`,
`crates/fm-dbmanager`, …), fm-ui's non-visual modules (`platform/`,
`jobs.rs`, `probe.rs`, `path.rs`, `text.rs`), `crates/fm-shoot`,
`docs/plans/`.

## Skill

None here; U14 critiques the screenshots.

## Acceptance criteria

- The bar, summary, panel, dialog and banners render every M12b state;
  copy from `text.rs`.
- Keyboard: Ctrl+S saves; every button reachable; the leave dialog starts
  on Keep editing; summary items move focus to their field.
- No colour literal outside `fm_ui::theme`; `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
  (pedantic) and `cargo clippy -p fm-shoot --all-targets -- -D warnings`
  (the harness and the app with `test-support`; it builds every view);
  `cargo test --workspace` (it runs the harness's tests too).

## Tests proving completion

`tools/dbmanager/view/tests.rs` (`#[gpui::test]`, fixtures over a temp
database): `save_bar_counts_and_saves_with_ctrl_s`,
`discard_reverts_without_asking`, `refused_save_focuses_error_summary`,
`summary_item_focuses_field`, `conflict_panel_reapply_and_discard`,
`save_disabled_until_conflict_resolved`, `leave_dialog_keep_and_discard`,
`backup_notice_and_header_line_after_first_save`,
`busy_banner_try_again_saves_again`, `config_changed_banner_no_retry`,
`successful_save_leaves_clean_bar_and_no_notice` (after a save the status
reads "No unsaved changes", Save is disabled, focus is on the sheet's h2
when it was on Save, `notice()` is `None` unless the save took the backup,
and no element shows "Saved."),
`close_prompt_lists_database_manager_line` (through the Shell:
`simulate_close()` with a dirty draft; the prompt's body contains the
line).

## States covered

Clean, dirty, saving, saved (the clean bar, no notice), blocked by
conflict; error summary; conflict; leave dialog; backup and reload notices;
schema changed; busy; config changed while editing.

## Out of scope

References (U7), create (U8), links (U9, U10), delete (U11).
