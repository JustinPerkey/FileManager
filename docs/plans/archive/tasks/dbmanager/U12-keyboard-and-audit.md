# U12 — Database Manager: Edit config, reload notices, the complete keyboard map and help

Status: done (archived). Previous status: approved (2026-11-21) (rewritten 2026-11-21 for GPUI; scope reduced by the human's decision: no screen-reader, 200% text or `/impeccable audit` work; the React version is in git history. Amended 2026-12-03 by the ui-designer: the tooltip-to-keys view tests, from the review of gpui-migration U13. Amended 2026-12-03 by the planner, third pass: items 11–15 from the U7/U11 re-review, and item 6 corrected. Amended 2026-12-03 by the planner, sixth pass: items 21–22 point at dbmanager M19, items 24–30 from the U9, U10 and M18 reviews)
Project: dbmanager (GPUI: gpui-migration)   Depends on: layout L3 (landed: the app is `crates/filemanager`, the shared UI (theme, widgets, probe, `fm_ui::text`) is `crates/fm-ui`, the harness is `crates/fm-shoot`), U2–U11 (landed), gpui-migration M12d (landed), gpui-migration M12f (landed: the copy in `tools/dbmanager/text.rs`), dbmanager M16 (`new_object_tooltip` without keys), dbmanager M17 (`text::ERROR_SUMMARY_HEADING`), gpui-migration M3d and U13 (landed: key-cap labels from `text.rs`), planner request R9 (`fm_ui::probe::tooltip`, below: gpui-migration M3e adds it to the probe, and gpui-migration U16 makes tagged `fm_ui::widgets::button`s and `MenuButton`s record their tooltip; both landed: `probe::tooltip` and `probe::tag_with_tooltip` in `crates/fm-ui/src/probe.rs`, `FmButton::tag` in `crates/fm-ui/src/widgets/button.rs`), U8 (landed, f4fe5a7), U9 (running; do not start before it lands), dbmanager M18 (`text::CREATE_NOT_ALLOWED`, `FixtureEnv::edit_config_book_read_only`; item 16 only; it must land before item 16), the U10 follow-up run on `view/link_fields.rs` (link-level issues, a Tab-order test; do not start before it lands), dbmanager M19 (`StagedLink::stored_values`, `draft::{stored_input, stored_text, field_has_editor}`, `PickerState.link`, `open_link_picker`, `clear_link_reference`, `FocusHint::LinkPickerTrigger`, `FixtureEnv::add_reference_link_field`; items 21 and 22 only; it must land before them)

**Changed 2026-12-03 (ui-designer, after the planner's check against
commit 158f0ea):** U8 builds **New** with `.tooltip(text::new_object_tooltip(..))`
plus `.shortcut(key_hint(text::NEW_KEYS))` (after a backend text change makes
`new_object_tooltip` return "New object in <table>" without keys), so New
is one counted `.shortcut(` call and one row, `db-new`, with a tip; the
Database Manager rows below name it.

**Added 2026-12-03 (planner, from the U6 review and the U6 implementer's
notes).**

1. **The error-summary heading comes from `text.rs`.** U6 left the heading
   of the error summary as a private view constant in
   `view/error_summary.rs` (`const HEADING: &str = "Nothing was saved. Fix
   the problems below and save again.";`). dbmanager M17 adds
   `text::ERROR_SUMMARY_HEADING` with the same text. Replace the private
   constant with `text::ERROR_SUMMARY_HEADING` (both uses: the label and
   the heading text) and delete `HEADING`. No visible change.
   **Precondition:** if `text.rs` has no `ERROR_SUMMARY_HEADING` when you
   start, stop and report; never keep the string in the view.
2. **Audit item: Escape on a changed select with its popup closed.** U6
   observed that Escape reverts the field (as U5 specifies) but the
   select's Cancel action also bubbles to the frame, so the frame's or the
   shell's Escape handling may run too. Check it in the keyboard map work:
   one Escape on a changed field, popup closed, reverts that field and
   nothing else (it stops propagation as the text editors do). Test:
   `escape_on_changed_closed_select_reverts_only`.

**Added 2026-12-03, second pass (planner, from the U6 review at cefa3f2
and the U7/U11 reviews at 9df8a46 and 1eaa8e5; no change of scope or
design).** Items 3–8 are review follow-ups, 9–10 are facts about the
code you start from.

3. **Audit item: nothing navigates while a save runs.** U6 disabled Back,
   Forward and the location bar's links while saving (`view/location_bar.rs`,
   tooltip `text::REASON_SAVING`), but its test
   `navigation_disabled_with_reason_while_saving` (`view/tests.rs`) does
   not check Forward and passes even without the view change, because the
   model refuses navigation silently. Two links still look live while
   saving: Referenced by's object links (`view/referenced_by.rs`) and the
   reference field's follow link (`db-follow-<field>`, `view/field_row.rs`;
   with U7's Change…/Choose… from `view/picker.rs`'s `reference_editor`).
   Disable those while `saving()`, with `text::REASON_SAVING` as their
   tooltip, as `location_bar.rs` does. Then make the test prove the view:
   with a save held open, Back **and** Forward (set up history so both
   would be enabled) and one link of each kind are drawn disabled and their
   probe tooltip (`fm_ui::probe::tooltip`) is `text::REASON_SAVING`; a
   check that only reads the model's place does not count.
4. **Test cleanup in `view/tests.rs`.**
   - `a_draft_of_another_object_is_not_drawn` tests `values::draft_matches`
     directly; make it assert on `values::read_body`'s output (the drawn
     body shows the stored values, not the other object's draft), or on the
     rendered sheet.
   - Add `summary_item_focuses_select_and_checkbox`: no test clicks an
     error-summary item for a select or a checkbox field; click one of
     each and assert focus lands on that field's editor.
   - `focused_editor` builds its list twice; build it once.
   - `leave_dialog_keep_and_discard`: its comment says Back but it calls
     `choose_table`; make the comment match the call.
5. **`banners::plan`** is a `#[cfg(test)]` wrapper over `plan_with`
   (`view/banners.rs`). Delete it and have its tests call `plan_with`
   (`Failure::Other` / `Failure::None`, `has_notice: false`).
6. **Option: the after-delete focus in `follow_focus_hint`.** U11 steers
   focus after a delete with `steer_hint` in `view/delete.rs`: when a
   delete ends, it retries over up to three frames (`window.on_next_frame`)
   until the model's `FocusHint::DeleteNotice` is parked in `pending_hint`,
   then turns it into `ListHeading` (deleted), `SheetHeading` (conflict) or,
   while the dialog is still open, focus on the dialog's notice when it has
   one (`DeleteState::Confirm(d)` with `d.notice.is_some()`: it focuses
   `delete.notice_focus`), else nothing. **Corrected 2026-12-03 (planner,
   from the re-review of 1bc9512):** earlier text said "nothing" for the
   dialog-open branch; since 1bc9512 it focuses the in-dialog notice. It could not handle the hint where
   every other hint is taken, `DbmanagerView::follow_focus_hint` in
   `view/mod.rs`. You may move it there: in `follow_focus_hint`, map
   `DeleteNotice` with the same three-way rule (dialog open from the view's
   delete state, and then focus `delete.notice_focus` when the confirmation
   has a notice; deleted from `model.notice()` being `Notice::Deleted`),
   and delete `steer_hint` and the `was_deleting` edge it needs. Do it only
   if `view/tests/delete.rs` passes unchanged; otherwise keep `steer_hint`
   and say why in the PR.
7. **The help rows test.** `view/tests.rs`'s `shortcut_rows_are_the_sessions`
   asserts the `BOUND` rows (nine after U11, ten after U8 adds `NEW_KEYS`).
   When this task drops `BOUND`, rewrite it: with developer mode off, the
   rows are every `text::SHORTCUTS` row except the `dev_only` one, in
   order; with it on, all of them. Compare against `text::SHORTCUTS`
   itself, never a hand-counted number.
8. **The tooltip completeness guard** reads `view/*.rs` at the top level
   only. U7, U9, U10 and U11 keep tests in `view/tests/*.rs` (child modules
   of `view/tests.rs`); exclude that directory as well as `tests.rs`.
   Today the counted calls are in `empty.rs`, `header.rs` (two) and
   `save_bar.rs`; U8 adds `object_list.rs`'s New, this task Edit config.
9. **Files that changed since this plan was written.** `view/` now also
   holds `editors.rs`, `save_bar.rs`, `error_summary.rs`, `conflict.rs`,
   `leave.rs`, `picker.rs`, `delete.rs` and `tests/` (child test modules).
   `sheet_header` takes `(body, heading, delete: Option<AnyElement>)`.
   `fm_ui::widgets::FmButton::into_button` is `pub` (U7). U9 hides the
   save bar on an existing object with no editor and no editable relation.
10. **The keyboard-only walk** must start a delete and cancel it through
   U11's dialog (`db-delete`, then the dialog's Cancel by keyboard), and
   open a checklist row (U9).

**Added 2026-12-03, third pass (planner, from the re-review of 6e66868
(U7 picker) and 1bc9512 (U11 delete), both approved; no change of scope
or design).** Items 11–14 are code follow-ups, 15 is a fact to keep.

11. **The picker's Tab test asserts the sequence.**
   `tab_stays_inside_the_popover` (`view/tests/picker.rs`) only asserts
   that focus stays inside the panel after each key. Make it assert where
   focus is after each press. With a picker that shows **Show more**
   (the test's `many_publishers()` data), the panel's Tab stops are the
   search input and Show more (`db-picker-more`); result rows are reached
   by the arrow keys, not Tab. Assert, from focus in search: Tab → Show
   more, Tab → search (wraps forward); Shift+Tab → Show more (wraps
   backward), Shift+Tab → search. Keep the closing checks (Escape closes
   and focus returns to Change…). If the code's stops differ from these
   (for example a row is a Tab stop), stop and report rather than fitting
   the test to the code.
12. **Picker key bindings live in `picker.rs`.** `view/keys.rs` binds
   `tab` / `shift-tab` to `PickerNext` / `PickerPrevious` in
   `PICKER_CONTEXT`; U7's rule was that the picker's keys live in
   `view/picker.rs`. Add `pub fn ensure_bindings(cx: &mut App)` to
   `view/picker.rs` holding those two `KeyBinding`s, call it from
   `keys.rs`'s `ensure_bindings` (once, as the rest are), and remove the
   two bindings and the `PickerNext`/`PickerPrevious`/`PICKER_CONTEXT`
   import from `keys.rs`. Update `PICKER_CONTEXT`'s doc comment, which
   says "(see `keys.rs`)". No behaviour change: the picker tests pass
   unchanged.
13. **A click inside the picker panel must not strand focus.**
   `view/picker.rs`'s `panel` puts `.track_focus(&ctx.panel)` on the
   panel, so a mouse-down on the panel's padding, the empty or error text
   or the loading skeleton focuses the panel's own handle, which draws
   nothing: typing then goes nowhere (Escape and Tab do recover). Fix it in
   one of two ways: (a) stop tracking a handle on the panel, and define
   "focus is inside the popover" (used by `PickerUi::tab` and by
   `PickerUi::panel()` in the tests) another way, such as the search
   handle, the row handles and the panel's buttons; or (b) keep the handle
   and, on a mouse-down on the panel itself (not on a child that takes
   focus: the search input, a row, Show more, Try again), focus the search
   input. Either way, add `click_on_panel_keeps_typing_in_search` to
   `view/tests/picker.rs`: open the picker, click the panel's padding
   (and, in the empty state, the empty text), then type; the search
   input is focused and receives the text, and the model searched for it.
   All other picker tests pass unchanged.
14. **Item 6 keeps the in-dialog notice focus.** See item 6 (corrected):
   since 1bc9512 the dialog-open branch focuses the dialog's notice when
   there is one. If you move `DeleteNotice` into `follow_focus_hint`, keep
   that branch; `view/tests/delete.rs` passing unchanged is still the
   condition.
15. **Recorded, no change needed.** The ConfigReloaded notice in the
   delete dialog and an ImpactChanged retry that ends Blocked do not take
   focus. That is as designed: only the ImpactChanged confirmation notice
   must take focus, and it does. Do not add focus to the other two.

**Added 2026-12-03, fourth pass (ui-designer, from the review of U8 at
f4fe5a7, approved).** Item 16 is a design decision with view work;
items 17–19 are test follow-ups. None changes U9's files' behaviour
beyond what is written here.

16. **A new-object place with no draft: the "creating closed" state.**
   *Problem.* `Place::New { table }` can hold no draft, and U8's view then
   draws a blank sheet with no save bar (`read_new_body` in
   `view/values.rs` returns `None` without a draft), so only the location
   bar's Back leaves it. It happens when (a) a config reload makes the
   table non-creatable while a clean create form is open
   (`recheck_after_reload` in `model.rs` drops the clean draft and keeps
   the place), or (b) Back/Forward returns to a `Place::New` after the
   table became non-creatable (`start_new_draft` returns early).
   *Decision.* The place stays (as a history entry whose object was
   deleted opens "This object no longer exists" with Back, and is not
   removed); the view says why and offers the way back. The model does not
   change.
   *What the user sees,* in the sheet column:
   - the sheet heading "New object" (or "New author": the model's
     `draft_label()`, which needs no draft) under the table eyebrow; **no**
     Not saved yet tag, no Delete, no fields, no checklists, **no save
     bar**;
   - body text (wraps; muted like `text::OBJECT_GONE` in `sheet.rs`'s Gone
     state): `text::CREATE_NOT_ALLOWED` ("New objects can no longer be
     created in this table."), then, on its own line when it is `Some`,
     `model.table_read_only_reason(table)` (for example
     `text::TABLE_READ_ONLY`, "This table is read-only in the config.");
     a table that is gone, or merely has creating turned off, gets no
     second line;
   - one **Back** button, `fm_ui::widgets::button("db-create-closed-back",
     text::BACK)`, default variant, with `.debug_selector(..)` and, last,
     `.tag("db-create-closed-back")`; it calls `model.cancel_new(cx)`
     (`pub fn cancel_new(&mut self, cx: &mut Context<Self>)`: discards a
     draft if any and goes Back, or to the first listed table when there
     is no Back entry; it needs no draft and does nothing while a write
     runs).
   - Focus: the model hints `SheetHeading` on entering the place, as for
     any new form; Tab from the heading reaches Back; Enter or Space on
     it activates it. Ctrl+S and Ctrl+N do nothing here. A reload's
     "The config was reloaded." notice shows as usual.
   - Build it as a sheet kind of its own: in `view/workspace.rs`,
     `Place::New { .. }` gives `SheetKind::New` only when
     `model.draft()` is a new draft for that table (`d.is_new() &&
     d.table() == table`), else a new `SheetKind::CreateClosed`; draw it
     in `view/sheet.rs` beside `SheetKind::Gone` (same layout: `v_flex`,
     `items_start`, `gap(px(SPACE_3))`), with
     `.debug_selector(|| "db-sheet-create-closed".to_string())`. Keep the
     sheet header's heading for it (`view/sheet_header.rs`), without the
     tag. No colour literal; tokens only through `fm_ui::theme`.
   - **Precondition (backend, dbmanager M18):** `text::CREATE_NOT_ALLOWED` exists
     in `crates/filemanager/src/tools/dbmanager/text.rs`, and
     `FixtureEnv::edit_config_book_read_only(&self)` in `fixtures.rs`
     (the example config with `mode = "read-only"` under
     `[tables.book]`). If either is missing when you start, do the rest
     of U12 and stop on this item with a report; never write the string
     in the view.
   - Tests (`view/tests.rs`, beside U8's `new_form` helper):
     `new_place_closed_by_reload_shows_reason_and_back`: open the Books
     create form clean, call `edit_config_book_read_only()`, reload the
     config as the existing config-reloaded tests do
     (`recheck_after_reload`); the place is still `Place::New`, the drawn
     tree has `db-sheet-create-closed` with `CREATE_NOT_ALLOWED` and
     `TABLE_READ_ONLY`, and has no `db-save-bar`, `db-create` or
     `db-cancel-new`; focus Back by keyboard (Tab from the heading) and
     press Enter: the place is `Place::Table { table: "book" }`.
     `back_forward_to_closed_new_place`: open the create form, go Back,
     make Books read-only and reload, press Alt+Right; the same state is
     drawn (the model kept no draft), and a click on
     `db-create-closed-back` leaves it.
17. **Ctrl+N from the list's search input.** U8's
   `ctrl_n_opens_create_form` presses Ctrl+N with the create form already
   open, where it is ignored by design. Add
   `ctrl_n_from_search_opens_create_form`: choose Books, focus the object
   list's search input (`db-search`), type a letter, press Ctrl+N; the
   place is `Place::New { table: "book" }` (a Ctrl chord works inside an
   input) and the search text is unchanged.
18. **Ctrl+S and focus activation on the create form.** Add
   `ctrl_s_on_create_form`: on a clean Books form Ctrl+S shows the
   missing-required issues (the error summary and the inline issue on each
   required field; the place stays `Place::New`); fill the required
   fields, Ctrl+S again: the place becomes `Place::Object` for the
   created book. Add `create_and_cancel_activate_from_focus`: Tab to
   `db-create` and press Enter (same result as the click test); on a new
   form, Tab to `db-cancel-new` and press Space: the place is the table
   again and there is no draft.
19. **No "Created <label>." is drawn.** In U8's
   `create_saves_and_place_becomes_object`, after the create, assert that
   the drawn tree contains no text equal to
   `text::created_sentence(<the label>)` (the model's `announcement()` is
   set, but announcements are not drawn: the created object replacing the
   form is the feedback).

**Added 2026-12-03, fifth pass (ui-designer, from the review of U10 at
5114ee2).** Items 20–23 are link-field design decisions with view work.
They touch `view/link_fields.rs`, `view/checklist.rs` and
`view/picker.rs`, and their tests go in `view/tests/link_fields.rs`.

*What a link field is (so this plan stands alone).* Some many-to-many
relations carry fields on the link itself ("Role", "Position" on a
book's Contributors). U10 draws them inline on a checklist row, after
the row's label, for linked rows and staged adds: per field a short
visible label (13 px muted), a 160 px control (mono for numbers) whose
tooltip is `text::link_field_label(field, label)` ("Role for Ada
Lovelace"), and the tags **Edited**, **Required** (on adds) and **Set
when linked** (a create-only field of an existing link, drawn read-only).
Editing an existing link's field stages an **update**; a staged add is
prefilled from defaults. Staged rows that are off the current page draw in
a **Not saved yet** group at the top of the list, each exactly once, with
**Undo**. The element names are `db-link-<relation>-<n>-<field>` (`<n>`
is the page index, or `staged-<n>` in the group). The model owns the
staging and the validation: `edit_link_field`, `blur_link_field`,
`staged_rows`, `staged_link` (returning `StagedLink`: `stage()`,
`columns()`, `input(col)`, `changed(col)`, `issues(col)`,
`shown_issues(col)`, `link_issues()`), `undo_link`. Rules: views render
and call; copy from `text.rs`; no colour literal outside `fm_ui::theme`
(tokens: `text`, `text_muted`, `danger`, `surface`, `border`).

20. **Hints and the length counter on link fields.** U10 dropped them;
   restore them.
   - For each link field that has an editor on a row, build the same
     hint the sheet's field rows show: `text::hint_line(&text::HintParts
     { duration_unit: <the field's `rule.unit` name, only when it has an
     editor>, ..text::HintParts::read(view, true) })` (as `hint` in
     `view/values.rs` does), and, for a text field with
     `rule.max_length` drawn as a line input, the counter
     `text::char_counter(<chars typed>, max)` (as `values.rs` does, from
     the input's current text).
   - **Where:** under the row's link fields, before its issues, one line
     per field that has a hint or a counter: the field's display name
     (13 px, `text`), then the hint (13 px, `text_muted`), wrapping; the
     counter right-aligned, tabular (`editors::hint_row` lays a hint and a
     counter out this way: reuse it for the hint and counter part).
     Tag each line `db-link-<relation>-<n>-<field>-hint` (last call).
   - **When:** only on **staged** rows (stage Add or Update), on the
     page or in Not saved yet. A linked row with no staged change shows
     no hint lines; a read-only (fixed) field never gets one. The first
     keystroke in an unstaged row stages an update and its lines appear
     below the controls (the focused control does not move).
   - Build a field's hint and counter in one pure function of the
     `FieldView` and the typed text (for example `fn link_hint(view:
     &FieldView, typed: &str) -> (Option<String>, Option<String>)`), so
     it can be unit tested with a hand-built `FieldView`.
   - No new copy: if a string you need is not in `text.rs`, stop and
     report.
21. **Stored link values come from the model (needs dbmanager M19).**
   - `view/link_fields.rs` keeps private copies of `draft.rs`'s logic:
     `stored_input`, `stored_text`, `stored_has_editor` (which also
     wrongly excludes FK fields). Delete them and call the model's
     `crate::tools::dbmanager::draft::{stored_input, stored_text,
     field_has_editor}` (`field_has_editor(view, new)`; `new` is false for
     a stored link). Keep `editor_of` (it is presentation: the options of
     a select, the check state) and `plain` only if `editor_of` still
     needs it.
   - **Off-page staged updates draw their full fields.** In
     `view/checklist.rs`, the Not saved yet group calls `read_row` with
     `stored: None`, so an off-page update shows only its editable fields.
     Pass `model.staged_link(relation, other).and_then(StagedLink::stored_values)`
     instead (`None` for an add, as now). Its read-only and create-only
     fields then draw as on the page (fixed text; **Set when linked** on
     create-only ones).
   - **Precondition:** `StagedLink::stored_values(&self) ->
     Option<&[FieldValue]>` and the three public `draft.rs` functions
     exist. If not, do items 20 and 23 and stop on 21 and 22 with a
     report; never keep a copy of the model's logic in the view.
22. **Reference (FK) link fields get the picker (needs dbmanager
   M19).** Today an FK link field draws as fixed text, so a staged add
   shows "Not set" with no way to set it, and a required one makes Save
   refuse (the error summary) with no **Required** tag. Draw it with the reference control of an
   object's FK field (U7, `view/picker.rs`'s `reference_editor`):
   - the value: the referenced label as a followable link, styled and
     labelled as the sheet's reference link (`db-follow-<field>`); it
     calls `model.open_object(<the field's foreign_key target table>,
     <the key of the editor's `Input::Reference(Some(pick))`>, cx)`
     (`model.follow` is for the open object's own fields and does not
     apply); disabled with tooltip `text::REASON_SAVING` while `saving()`
     (item 3); "Not set" (`text::NOT_SET`) as plain text when there is no
     value; tag `db-link-<relation>-<n>-<field>-follow`;
   - **Change…** (`text::CHANGE`), or **Choose…** (`text::CHOOSE`) on an
     add with no value, tooltip
     `text::change_reference_tooltip(<target table's object_name>,
     <target table's display name>)` as U7's; it
     calls `model.open_link_picker(relation, other, field, cx)`. It is the
     field's control: tag `db-link-<relation>-<n>-<field>` (last call),
     in the row's Tab order where the control was;
   - layout: the label link takes the 160 px control width (truncated
     with an ellipsis; its tooltip is `text::link_field_label(field,
     row label)` like the other controls, so the full value is still
     readable in the picker and the opened object), and Change…/Choose…
     follows it on the same line, wrapping with the other link fields;
   - the popover is U7's panel (search, rows by arrow keys, Show more,
     **Clear** when the field is nullable, which calls
     `model.clear_link_reference(relation, other, field, cx)`), drawn when
     `model.picker()` has `link == Some((relation, other))` and `field`
     is this column. Generalise `PickerUi` and its lookup from a column to
     a target (the object field's column, or relation + other key +
     column) without changing the object-field picker's behaviour;
   - after a pick or a close, follow `FocusHint::LinkPickerTrigger {
     relation, other, field }` in `follow_focus_hint` (`view/mod.rs`, one
     match arm): focus that row's Change…/Choose…;
   - the row then shows **Edited**, and on an add **Required** for a
     required-on-create FK field (it is no longer fixed, so U10's
     `required` rule applies);
   - a create-only FK field on an existing link stays fixed text with
     **Set when linked**; an FK into a hidden or unlisted table arrives
     without `foreign_key` and stays plain fixed text.
   - **Precondition:** `PickerState.link`, `open_link_picker`,
     `clear_link_reference`, `FocusHint::LinkPickerTrigger` and the
     fixture `FixtureEnv::add_reference_link_field()` exist (the
     example database plus a required FK link field "Publisher" on
     Contributions, whose Position is create-only in that fixture's
     config). It changes the database's schema as well as the config, so
     call it on the test's `FixtureEnv` **before** the view and model
     start, or follow it with a full database reload
     (`DbmanagerModel::reload`, F5); a config-file reload
     (`recheck_after_reload`, `config_file_changed`) does not re-read the
     schema and will not show the column. If these do not exist, stop on
     this item with a report.
   - **Where the picker's focus goes when its row loses the editor
     (planner, 2026-12-03, from M19; decided by the ui-designer the same
     day).** The model closes a link picker by itself, hinting
     `LinkPickerTrigger`, when its link stops having that editor:
     `undo_link`, `toggle_link` (an existing link staged for removal),
     `discard`, a page read that no longer holds an unstaged row, a reload
     that drops the staging or the field, a link conflict that sets the
     change aside. The hinted Change…/Choose… may then not be drawn. A
     `LinkPickerTrigger` that reaches `follow_focus_hint` (a pick or an
     Escape that `picker.rs` handles itself takes its hint at once, as
     U7's does) is resolved in the draw in which the link-field triggers
     are synced, by this rule, in order:
     1. **Focus elsewhere stays.** If focus was not inside that picker's
        popover (its panel, search or rows) at the last draw before the
        close, drop the hint; focus does not move. Record it while
        drawing: each render with a link picker open, store in the view
        whether that picker's panel `contains_focused` (one `bool`
        field, or the hinted target with it); do not depend on the closed
        `PickerUi` still existing when the hint arrives (`sync` may
        already have dropped it).
     2. **The trigger, when drawn.** If focus was in the popover and the
        hinted row's Change…/Choose… (`db-link-<relation>-<n>-<field>`)
        is drawn, focus it.
     3. **Else the sheet's `h2`.** Focus the sheet heading, as for
        `FocusHint::SheetHeading` (`sheet_focus`): wait while the sheet
        loads; if no sheet is drawn, drop the hint.
     In every case clear the hint in that draw: it must never stay in
     `pending_hint` (where `apply_pane_hint`'s `_ => return` would keep it
     and block the save bar's "focus is never left on a dead control"
     fallback, which only acts when `pending_hint` is `None`). No panic
     for a relation, row or field that is gone, and focus is never left on
     the closed popover's handles. Write the choice as a small pure
     function the arm calls, for example
     `fn link_hint_target(was_in_picker: bool, trigger_drawn: bool,
     sheet_drawn: bool) -> Option<LinkHintTarget>` (`Trigger`,
     `SheetHeading`; `None` = drop), so it is unit tested.
23. **Keyboard and labels for the new parts.** Every new control is
   keyboard reachable in the row's order (row checkbox, Open, then each
   link field's control; a reference field's follow link before its
   Change…), labelled (Change…/Choose… by its text and tooltip, the
   follow link by the label it shows), and hint lines are not focusable.
   Escape in the open picker closes it and returns focus to Change…, as
   U7's does. The picker's own Tab cycle (item 11) is unchanged.

**Added 2026-12-03, sixth pass (planner, from the U9 review at ab55b90
(approved), the U10 review at 5114ee2 and the M18 review at bbc3a8a).**
Items 24–27 are code and test follow-ups; 28–30 are facts to keep.

24. **The checklist's PageUp/PageDown bindings are registered from render
   (U9 review, L1).** `view/checklist.rs` binds `pageup`/`pagedown` to
   `RowPageUp`/`RowPageDown` in its `CONTEXT` (`"DbChecklist"`) through a
   private `ensure_bindings` guarded by its own `Bound` global, called
   from `Checklists::sync`, which runs on every render. Move the
   registration to `view/keys.rs`'s `ensure_bindings` (called once, from
   `view/mod.rs`): either the two `KeyBinding`s written there, or a
   `pub fn` in `checklist.rs` without a global that `keys::ensure_bindings`
   calls, the same shape item 12 gives the picker's Tab bindings (pick
   one shape for both). Delete checklist.rs's `Bound` and its
   `ensure_bindings` call in `sync`. No behaviour change: U9's checklist
   paging tests pass unchanged; add the source check
   `checklist_binds_no_keys_in_render` (`view/checklist.rs` contains no
   `bind_keys` and no `impl gpui::Global`).
   **Help (decided):** `shortcuts.rs` gets no new row. The help already
   lists PageUp/PageDown (`text::PAGE_KEYS`, "Previous or next page").
   Its "when" text becomes "Focus is in the object list or a checklist"
   (ui-designer, 2026-12-03); that is a copy change in `text.rs`, made by
   a backend task, not here. Write no string in the view and do not
   assert the wording: `shortcut_rows_are_the_sessions` (item 7) compares
   against `text::SHORTCUTS` and follows whichever text is there.
25. **The options-read error sits under the toolbar (U9 review, L2).**
   When a relation's options read fails (`M2mState.error`), the error
   block (`error_block` in `view/checklist.rs`, its Try again tagged
   `db-m2m-<relation>-retry`) is drawn after the **Not saved yet** group.
   Draw it directly under the toolbar (search, Linked only, pager), before
   the Not saved yet group; the group and its staged rows still draw (a
   staged change is never off screen). Test
   `m2m_error_sits_above_not_saved_yet` (`view/tests.rs` or
   `view/tests/link_fields.rs`, beside U9's error tests): stage a change,
   page so it is off the page, make the next read fail (U9's flaky
   fixture), and assert by probe bounds that the retry is above
   `db-m2m-<relation>-not-saved`.
26. **Keyboard tests for the link select and the row checkbox (U10
   review, test gaps).** Add to `view/tests/link_fields.rs`:
   `link_select_by_keyboard`: on an existing Contributors link, Tab to its
   Role select, open it and choose "Translator" by keys only: the row is a
   staged update and Role is **Edited**; and
   `row_checkbox_by_keyboard`: Tab to an unlinked row's checkbox and press
   Space: the row is a staged add (**Will be added**); Space again undoes
   it. Accepted, not a defect (do not test against it): after each pick a
   link select or checkbox gives up focus (blur) as U10 built it.
27. **`page_link`'s fallback (U10 review).** `view/checklist.rs`'s
   `page_link` passes `o.link_values.as_deref().or_else(||
   o.linked.then_some(&[][..]))`. The session sets `link_values` on every
   linked option (`crates/fm-dbmanager/src/session/read.rs`,
   `m2m_options`), so with item 21's model reads the fallback is dead:
   pass `o.link_values.as_deref()` and delete it. If a test shows a linked
   option arriving without `link_values`, keep the fallback and report.
28. **Row layout on a narrow sheet (U10 review).** U10 changed
   `row_frame` (label `min_w(160)`, `flex_wrap`, `gap_x` only) for every
   checklist row, not only rows with link fields. Accepted; U14's
   critique checks it at 800 px. Keep it unless a test here shows a row
   that no longer wraps under its label.
29. **Concurrent runs (plan gap from U9).** Any item here may add a
   `sync(..)` call in render and a state field (one line) in
   `view/mod.rs`; both are in this task's files. If the orchestrator runs
   this task beside another one, the shared-checkout rules of that run
   must allow those edits.
30. **The start place is the author table (M18 review).** The model's and
   the view's started fixtures restore the example database and open its
   first listed table, **Authors** (`Place::Table { table: "author" }`),
   not Books. Every test here that needs Books chooses it first (item 16's
   "open the Books create form": choose Books, then New), and no
   assertion assumes Books is the start place.

**`CLAUDE.md` is behind the code here, on purpose (planner, 2026-12-03).**
Its Status still says the Database Manager's views are read-only with "the
editing controls are to come", and its `view/` list lacks the files of
item 9. That drift is accepted until gpui-migration M13, which refreshes
it once the views are done. Where `CLAUDE.md` and the code disagree about
these views, the code is right; do not edit `CLAUDE.md` in this task.

## Goal

Finish the Database Manager's views: developer mode's **Edit config**, the
starter-config and config-reloaded notices, and the complete keyboard map
with its shortcuts help, checked end to end by keyboard alone, with every
shortcut button's rendered tooltip tied to its `*_KEYS` constant (in the
Database Manager and the Tar Packager).

## Context

FileManager (Windows 11, GPUI + gpui-component). The Database Manager's one
app-wide config (`%ProgramData%\FileManager\dbmanager.toml`) reloads by
itself when it changes; the model then re-checks the open draft and shows a
notice (gpui-migration M12d). Developer mode (Ctrl+Alt+Shift+D, app-wide,
off at launch, never listed in help) adds **Edit config**, which opens the
config in the system editor after creating a commented starter file if
there is none.

Rules: views render and call; copy from `text.rs`; every interactive
element keyboard reachable and labelled; plain keys act only on the focused
list; Ctrl/Alt chords work inside inputs; held keys do not repeat actions.

### Model (M12d, plus earlier parts)

```rust
impl DbmanagerModel {
    pub fn can_edit_config(&self, cx: &App) -> bool;  pub fn edit_config(&mut self, cx);
    pub fn config_reloaded_notice(&self) -> Option<String>;
    pub fn notice(&self) -> Option<&Notice>;  pub fn dismiss_notice(&mut self, cx);
}
```

Developer mode: `crate::app::dev_mode::DevMode::is_on(cx)`; observe with
`cx.observe_global::<DevMode>`. Copy (`text.rs`): "Edit config", "Created a
starter config at <display>.", "The config was reloaded." / "…These
changes no longer apply and were removed: <names>.", the Edit-config
failure messages.

### The keyboard map (bind in key context `Dbmanager`)

| Keys | Action | When |
|---|---|---|
| Ctrl+O | Open database… | always |
| F5 or Ctrl+R | Reload | a database is open |
| Ctrl+E | Edit config | developer mode is on (row shown only then) |
| F8 | Show config problems | the config has problems |
| Ctrl+S | Save (Create on a new object) | the sheet has unsaved changes |
| Ctrl+N | New object | the table allows creating |
| Ctrl+F | Search objects | the table is searchable |
| Alt+Left, Alt+Right (and mouse back/forward) | Back, Forward | history allows |
| F6, Shift+F6 | Move between Tables, Objects and the sheet | a database is open |
| Up, Down, Home, End | Move in the table list and the object list | focus is in a list |
| PageUp, PageDown | Previous / next page | focus is in the object list or a checklist |
| Enter | Open the focused table or object | focus is on a list item |
| Delete | Delete the focused object… | focus on an object and the table allows deleting |
| Esc | Undo the edit in the focused field; close the picker or a menu | a changed field, or an open picker or menu, has focus |
| Tab, Shift+Tab | Next / previous control; in a multi-line field they leave the field, never indent (`editors::tab_leaves` captures `IndentInline` / `OutdentInline`) | always |
| Ctrl+], Ctrl+[ | Indent / outdent the current line (gpui-component's input bindings, not ours) | focus is in a multi-line field |

The last two rows are corrected 2026-12-04 to match the code: they are not
`Dbmanager` bindings and not rows of `text::SHORTCUTS` unless the planner
adds them.

Most rows exist from U2–U11; this task adds Ctrl+E and checks every row.
The table's words and keys are `text::SHORTCUTS` in
`tools/dbmanager/text.rs` (gpui-migration M3d, one row per `*_KEYS`
constant, so Back and Forward are two rows). `view/shortcuts.rs` drops its
`BOUND` filter and maps every row, the `dev_only` ones (Ctrl+E) only when
developer mode is on, as the Tar Packager's `rows(dev)` does.

**Key-cap labels (app-wide rule, 2026-12-02; gpui-migration U13).** Key
names a user reads are copy from `tools/dbmanager/text.rs`, never string
literals in the view: a button's hint is
`.shortcut(fm_ui::text::key_hint(text::<ACTION>_KEYS))` (the button
adds "Shortcut: "), and the help rows come from `text::SHORTCUTS` through
`view/shortcuts.rs`'s `rows()`, which lists only the rows whose keys are in
its `const BOUND: &[Keys]` (`fm_ui::text::Keys`) today; this task drops
that filter, as said above. The source check
`crates/filemanager/tests/key_labels.rs` fails on `.shortcut("…")` or a
literal in `keys:`. Key binding specs in `keys.rs` (`"ctrl-s"`) stay as
they are.

### Look

- **Edit config**: a header action after Close database (secondary),
  shown only when `can_edit_config(cx)`; `.shortcut(key_hint(text::EDIT_CONFIG_KEYS))`
  (tooltip "Shortcut: Ctrl+E"). Also
  the action of the "config failed closed" banner in developer mode.
- **Notices** (U6's notice banner slot): the starter-config notice and the
  config-reloaded notice (Info, dismissible). When the reload ends in
  fail-closed, the failed-closed banner replaces the plain "The config was
  reloaded." notice only; a notice that lists removed changes ("These
  changes no longer apply and were removed: …") stays, alongside the
  failed-closed banner (corrected 2026-12-04 to match the code).

Debug selectors: `db-edit-config`.

### Shortcut tooltips are tied to their keys (review of gpui-migration U13, 2026-12-03)

Today no test ties a rendered button to its `*_KEYS` constant. The Tar
Packager's `tarpack::view::tests::tooltips_use_text_keys` builds buttons
itself and tests only the helper, so a view that gave Reload `OPEN_KEYS`
would pass. This task adds, in each of the two tools' view tests, a test
that renders the real view, reads each shortcut button's tooltip through
the button's probe tag, and compares it with the expected text built from
the tool's own constants.

- **Reading the tooltip.** `fm_ui::probe::tooltip(name: &str) ->
  Option<String>` (planner request R9; test and `test-support` builds
  only): the full tooltip text, shortcut included, of the element tagged
  `name` in the latest frame, or `None` if it was not drawn or has no
  tooltip. It follows the same frame rule as `fm_ui::probe::bounds` and
  `fm_ui::probe::a11y_label` (only tags drawn in the latest frame
  resolve). Why it is needed: `.tag(..)` on an `fm_ui::widgets::button`
  wraps a component element that writes no accessibility info, so
  `a11y_label` returns `None` for a tagged button. After gpui-migration
  U16, `FmButton` has its own `tag(self, name)`, which records
  `tooltip_text()` with the tag; it applies only when `.tag(..)` is called
  on the button itself, last in its chain (after `.into_any_element()` the
  plain tag records no tooltip). If R9 is missing,
  or returns `None` for a tagged button, stop and report; do not read the
  tooltip another way and do not change `crates/fm-ui/src/probe.rs`.
- **The expected text** is `fm_ui::text::shortcut_tooltip(tip,
  &fm_ui::text::key_hint(text::<ACTION>_KEYS))`, where `tip` is the
  button's own tooltip (`None` for most; `Some(text::CLEAR_TIP)` for the
  Tar Packager's Clear, `Some(&text::browse_tip(source))` for its
  Browse…, `Some(&text::new_object_tooltip(table))` for the Database
  Manager's New). For example the Database Manager's Reload expects
  "Shortcut: F5 or Ctrl+R". The constants are the tool's `text::*_KEYS`
  (`crates/filemanager/src/tools/<tool>/text.rs`), never a literal in the
  test.
- **One row per call site.** Each test holds a table of rows
  `(tag, expected)`, one per `.shortcut(` call in the tool's `view/` files,
  and renders each row's state (through the tool's fixtures, as the other
  view tests in the file do) before reading the tag. A **completeness
  guard** in the same test reads the tool's `view/*.rs` files except
  `tests.rs` (with `include_str!` or from `CARGO_MANIFEST_DIR`), removes
  all whitespace and newlines so a rustfmt-wrapped call counts, counts the
  calls of the form `.shortcut(` followed by `fm_ui::text::key_hint(` or
  `key_hint(`, and asserts the count equals the number of rows. (Other
  `.shortcut(` calls, such as the model's `shortcut(s, cx)` in
  `tarpack/view/keys.rs`, take no `key_hint` and are not counted.) A new
  shortcut button with no row then fails the test.
- **Database Manager rows** (`tools/dbmanager/view/`): at least
  `db-empty-open` (empty state, `OPEN_KEYS`), `db-open` (header,
  `OPEN_KEYS`), `db-reload` (a database open, `RELOAD_KEYS`) and
  `db-edit-config` (developer mode on, `EDIT_CONFIG_KEYS`, added by this
  task); `db-new` (a table that allows creating is open, `NEW_KEYS`, tip
  `Some(&text::new_object_tooltip(<that table's display_name>))`, so it
  expects "New object in Books. Shortcut: Ctrl+N" for Books; if
  `new_object_tooltip` still returns its own "(Ctrl+N)", or New is built
  with `.tooltip(..)` alone, stop and report); plus one row for every other
  `.shortcut(` call U5–U11 added (Save or Create with `SAVE_KEYS`, Back and Forward,
  Delete…, Show config problems with `SHOW_PROBLEMS_KEYS`, whichever
  exist). Each such button must carry `.tag("<name>")` as the last call of
  its chain; add a missing tag (a `db-` name matching its `button` id) and
  name it in the PR.
- **Tar Packager rows** (`tools/tarpack/view/`; all are tagged today):
  `tarpack-open` in the empty state (label `text::OPEN_MANIFEST`) and in
  the header (label `text::OPEN`), both `OPEN_KEYS`; `tarpack-reload`
  (`RELOAD_KEYS`); `tarpack-edit` (developer mode on, `EDIT_KEYS`);
  `tarpack-show-errors` (a manifest with errors, `SHOW_ERRORS_KEYS`);
  `tarpack-build` (`BUILD_KEYS`); `tarpack-browse-0` (`BROWSE_KEYS`, tip
  `browse_tip` of row 0's source); `tarpack-clear-0` (a row with a file
  assigned, `CLEAR_KEYS`, tip `CLEAR_TIP`). Eight rows. The test replaces
  `tooltips_use_text_keys`, which is deleted.

**Before this runs (from the U2 review, 2026-11-27).**

- The model has `set_shortcuts_open(open, cx)`, as the Tar Packager's has
  (`DbmanagerModel::set_shortcuts_open` in
  `crates/filemanager/src/tools/dbmanager/model.rs`, landed). Call it from
  `ShortcutsHelp::on_open_change`, so Escape does nothing in the view while
  the help is open.
- **Escape** calls the model's `escape()` (`DbmanagerModel::escape`, landed), which does
  nothing while the help is open. Never bind the key to `dismiss_notice`
  or `cancel_leave` directly: those are the buttons' handlers and always
  work.
- Shortcuts work wherever focus is in the window (landed). The chrome root
  (`crates/filemanager/src/app/view/mod.rs`) carries the **current tool's**
  key context and calls that tool's `view::keys::route(element, &view, …)`;
  this tool's is `crates/filemanager/src/tools/dbmanager/view/keys.rs`
  (`ensure_bindings`, `route`). Add this tool's shortcuts there, not on the
  tool's own root. Handlers do nothing while a dialog is open
  (`window.has_active_dialog(cx)`); the deepest key context on the focused
  path wins, so text inputs and lists keep their own keys. The Tar
  Packager's `tools/tarpack/view/keys.rs` and its view's `shortcut_parts()`
  are the worked example.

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

Edit: `tools/dbmanager/view/{header.rs,banners.rs,keys.rs,shortcuts.rs,tests.rs}`;
`tools/dbmanager/view/{referenced_by.rs,field_row.rs,picker.rs}` (item 3:
links disabled while saving; `picker.rs` also for items 12 and 13);
`tools/dbmanager/view/{workspace.rs,sheet.rs,sheet_header.rs,values.rs}`
(item 16: `SheetKind::CreateClosed`; `values.rs` only if `read_new_body`
needs a matching change); `tools/dbmanager/view/tests.rs` also for items
16–19;
`tools/dbmanager/view/tests/picker.rs` (items 11 and 13); `view/keys.rs`
also loses the picker bindings (item 12); `tools/dbmanager/view/{mod.rs,delete.rs}` (item 6, optional);
`tools/dbmanager/view/error_summary.rs` (the heading constant, item 1
above) and `tools/dbmanager/view/editors.rs` (the select's Escape, item 2,
only if the audit finds it bubbles);
`tools/dbmanager/view/{link_fields.rs,checklist.rs}` and
`tools/dbmanager/view/tests/link_fields.rs` (items 20–23; `picker.rs` and
`mod.rs` also for item 22: the picker's target and the
`LinkPickerTrigger` focus arm); `view/{checklist.rs,keys.rs}` also for
items 24, 25 and 27, `view/tests/link_fields.rs` for item 26;
any other `tools/dbmanager/view/*.rs` only to add a missing `.tag(..)` to a
shortcut button; `tools/tarpack/view/tests.rs` (the tooltip test, and
deleting `tooltips_use_text_keys`).
Do not touch: model, draft, text, fixtures, other tools (beyond that one
Tar Packager test file), the domain crates (`crates/fm-core`,
`crates/fm-dbmanager`, …), fm-ui's non-visual modules (`platform/`,
`jobs.rs`, `probe.rs`, `path.rs`, `text.rs`), `crates/fm-shoot`,
`docs/plans/`.

## Skill

None here; U14 critiques `dbmanager-edit-config`, `-config-reloaded` and
`-shortcuts`.

## Acceptance criteria

- Edit config follows developer mode live; Ctrl+E works only then.
- A `Place::New` with no draft draws `text::CREATE_NOT_ALLOWED`, the
  read-only reason when there is one, and a keyboard-reachable, labelled
  **Back** (`db-create-closed-back`) that leaves it; no save bar, no tag,
  no fields (item 16).
- Every row of the map works as stated (one test per row); the help shows
  the table, with the Ctrl+E row only in developer mode and no
  Ctrl+Alt+Shift+D row.
- A keyboard-only walk (open a database from Recent, choose a table, open
  an object, edit, save, follow a reference, Back, open a checklist row,
  start a delete and cancel) needs no mouse: written as one test.
- Every shortcut button's rendered tooltip equals
  `shortcut_tooltip(tip, &key_hint(text::<ACTION>_KEYS))` for its own
  action, read through its probe tag, in both tools; each tool's
  completeness guard passes (rows = counted `.shortcut(key_hint(..))`
  calls); `tooltips_use_text_keys` is gone. Swapping two constants in a
  view (Reload given `OPEN_KEYS`) would fail the test: check it once by
  hand and say so in the PR.
- Link fields (items 20–23): staged rows show each editable link
  field's hint and counter under the row, plain linked rows show none; an
  off-page staged update draws its read-only and Set-when-linked fields;
  `link_fields.rs` holds no copy of `draft.rs`'s stored-value logic; an FK
  link field is set and cleared through the picker by keyboard alone, a
  required one is tagged Required on an add, Save refuses (nothing is
  written; the field shows its issue and the error summary takes focus)
  until it is picked, and saves once it is (Save is never disabled for an
  issue, only when clean or blocked); when the model closes a link picker whose row lost the
  editor, focus that was in the picker goes to the row's Change…/Choose…
  if drawn, else the sheet heading, focus that was elsewhere stays, and
  no hint is left in `pending_hint`.
- The source check `crates/filemanager/tests/key_labels.rs` passes (it
  rejects `.shortcut("…")` and key literals in `keys:`, rustfmt-wrapped
  calls included, so always use `key_hint(text::…)`).
- No colour literal outside `fm_ui::theme`; `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
  (pedantic) and `cargo clippy -p fm-shoot --all-targets -- -D warnings`
  (the harness and the app with `test-support`; it builds every view);
  `cargo test --workspace` (it runs the harness's tests too).

## Tests proving completion

`tools/dbmanager/view/tests.rs`: `edit_config_follows_dev_mode`,
`edit_config_opens_with_system` (`FakePlatform` logs the open),
`starter_and_reloaded_notices_render`, `escape_on_changed_closed_select_reverts_only`,
`navigation_disabled_with_reason_while_saving` (strengthened, item 3),
`summary_item_focuses_select_and_checkbox` (item 4),
`shortcut_rows_are_the_sessions` (rewritten, item 7), one `key_<row>` test per map row,
`help_lists_the_map_without_dev_chord`, `keyboard_only_walk`.
Items 16–19 (`tools/dbmanager/view/tests.rs`):
`new_place_closed_by_reload_shows_reason_and_back`,
`back_forward_to_closed_new_place`, `ctrl_n_from_search_opens_create_form`,
`ctrl_s_on_create_form`, `create_and_cancel_activate_from_focus`, and the
no-"Created" assertion added to `create_saves_and_place_becomes_object`.
`tools/dbmanager/view/tests/picker.rs`: `tab_stays_inside_the_popover`
(asserting the stop sequence, item 11), `click_on_panel_keeps_typing_in_search`
(item 13).

Link-field tests (items 20–23), in `tools/dbmanager/view/tests/link_fields.rs`:

- `link_hints_show_on_staged_rows_only` (the plain example fixture): on
  a book's Contributors, a linked row draws no
  `db-link-<relation>-<n>-position-hint`; type in its Position: the line
  is drawn and holds the text `text::hint_line` gives for that field (it
  contains `text::hint_range("1", "99")`); a staged add draws the hint
  line of each editable field that has one.
- `link_hint_counter`: a unit test of the pure hint function with a
  hand-built text `FieldView` (`max_length` 40, nullable): the hint is
  `text::hint_line` of it and the counter is `text::char_counter(3, 40)`
  for "abc"; an integer view with min 1 and max 99 has no counter.
- `off_page_update_shows_stored_fields` (`add_reference_link_field()`
  called before the view starts, or followed by a full reload, item 22;
  Position is create-only there): on an existing link change
  Role, so the row is a staged update; page away (or search so the row
  leaves the page); the Not saved yet row draws Position's stored value
  as fixed text with **Set when linked**, and Publisher's label.
- `link_fields_use_model_reads`: a source check that
  `view/link_fields.rs` defines no `fn stored_input`, `fn stored_text` or
  `fn stored_has_editor`.
- `reference_link_field_picks_by_keyboard`: with
  `add_reference_link_field()` (before the view starts, item 22), tick an unlinked author on a
  book's Contributors; the row shows **Required** and Choose… on
  Publisher, and Save refuses (click it: the add is still staged, nothing
  is written, Publisher shows its issue); Tab to Choose…, Enter, type, Down,
  Enter: the publisher's label shows, Edited, focus is back on the
  control; Save now saves: the link is written with that
  publisher.
- `link_hint_target_rule`: a unit test of item 22's pure choice: not in
  the picker → drop (whatever is drawn); in the picker with the trigger
  drawn → the trigger; in the picker, no trigger, sheet drawn → the
  sheet heading; in the picker, neither drawn → drop.
- `link_picker_closed_by_undo_focuses_sheet_heading`: with
  `add_reference_link_field()` (before the view starts), tick an
  unlinked author on a book's Contributors, Tab to Publisher's Choose…,
  Enter (focus is in the popover's search); then call the model's
  `undo_link` for that row (as an async close would) and draw: the
  picker is closed, `db-picker` and that row's Choose… are not drawn,
  the sheet's heading has focus, and `pending_hint()` is `None`.
- `link_picker_closed_by_removal_focuses_sheet_heading`: on an existing
  link, open Change… on Publisher by keyboard; call the model's
  `toggle_link` for that row (staged removal: the row stays drawn, struck,
  without its editors) and draw: the same three assertions.
- `link_picker_close_then_save_bar_fallback`: after either close above,
  edit an object field, focus Discard changes and activate it: focus goes
  to the sheet heading (the save bar's fallback still works, so no stale
  hint is parked).
- `reference_link_field_escape_returns_focus`: on an existing link,
  Change… on Publisher opens the picker with no **Clear** (the field is
  not nullable); Escape closes it, focus returns to that Change…, and
  nothing is staged. (Clear on a nullable FK link field is the model's
  test, `clear_link_reference`; the view only wires the button as U7's
  Clear.)

Items 24–27 (planner, 2026-12-03): `checklist_binds_no_keys_in_render`,
`m2m_error_sits_above_not_saved_yet`, and in
`tools/dbmanager/view/tests/link_fields.rs` `link_select_by_keyboard` and
`row_checkbox_by_keyboard`.

Two more routing tests (added after the U4b review, 2026-11-29), against the
real view rather than a stand-in:

- `typing_in_a_field_is_not_a_shortcut`: with focus in an object-sheet text
  input, typing letters and the input's own Ctrl chords (Ctrl+A, Ctrl+C,
  Ctrl+V, Ctrl+Z) edits the field and fires no tool action.
- `ctrl_o_behind_a_dialog_does_nothing`: open a dialog (for example the
  delete confirmation), move focus back to an element inside the tool view,
  press Ctrl+O; no picker opens and the model is unchanged.

Tooltip tests (review of gpui-migration U13, 2026-12-03):

- `tools/dbmanager/view/tests.rs`: `button_tooltips_name_their_keys`.
- `tools/tarpack/view/tests.rs`: `button_tooltips_name_their_keys`
  (replaces `tooltips_use_text_keys`).

Known and accepted (U4b): a key released while a dialog has focus leaves
the held-key latch armed for up to 1.1 s. Do not test it as a defect.

## States covered

Developer mode on/off (Edit config and its tooltip; the Tar Packager's
Edit in editor); starter created; config reloaded (with and without
dropped edits); reload to fail-closed. A new-object place with no draft
("creating closed": the reason and Back, item 16), reached by a reload
and by Forward. Link fields (items 20–23): staged with hints and counter,
plain linked without hints, off-page update with read-only and Set when
linked fields, FK link field (not set and required on an add, picked,
cleared, picker open; picker closed by the model with focus in it:
the trigger or the sheet heading).

## Out of scope

Scenarios (U14).
