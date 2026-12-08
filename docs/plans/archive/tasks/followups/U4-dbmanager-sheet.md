# U4 — Database Manager sheet: Choose… and Change… agree, headings and references line up, defaults read as values, and the drawn chips are tested as drawn

Status: done (archived). Landed in PR #70 (aa15c37, squash-merged to main 2026-12-08). Previous status: approved 2026-12-07 by the user (AskUserQuestion: "Approve all (Recommended)"; M1 choices: "Yes, as proposed (Recommended)"). Amendment approved 2026-12-07 by the user (AskUserQuestion: "Approve (Recommended)").

Amended 2026-12-07 after review of the first run (commit `ccbb35a`): S3
said "the cell has no clipping", which holds for field rows but not for
link fields, where the reference sits in a `{follow}-box` with
`.overflow_hidden()` and the inset cut off the button's left 4 px (hover
fill cut flat, focus border and ring lost on that side). S3 now keeps the
inset for field rows only, drops the clipping from the link-field box and
derives `REFERENCE_INSET` from the tokens; S6's `db-sheet-settled` is also
off while a save or any other model request runs. The acceptance criteria
and tests follow. If you run after `ccbb35a`, the rest of this plan is
already done: check it still holds, and do the parts marked *(amended)*.
Project: followups   Depends on: U2 (landed on this branch, so the
Database Manager's view tests are green again after M1's copy changes), M1
and M3 (landed). Runs in wave 3, alone in the Database Manager's view. U5
(the Database Manager scenarios) runs after you and waits on the tags you
add.

## Goal

On the object sheet: the reference button reads Choose… whenever nothing
is set and Change… whenever something is. Section headings and reference
labels start where the text around them starts. A read-only field's known
default on the create form reads as a value, not as raw storage. Selects
and checkboxes say when the database fills them. The three tests that
checked copy instead of drawn text read the drawn text. The sheet carries
the tags the screenshot harness waits for.

## Context

### The brief that shapes this task

The object sheet is a form: label (176 px) | value, every value starting
at the same left edge. The text inside an input starts 9 px inside the
value cell (1 px border + 8 px padding), and every value's text should
start there too. Words that name an action match the state: you *choose*
when nothing is chosen, you *change* what is there. FileManager is dense
and quiet. Nothing here adds a control, a colour or a size. The decisions
below were made by the ui-designer (`/impeccable shape`, 2026-12-07), from
the committed renders (`docs/manual/images/dbmanager-object.png`,
`-create.png`, `-m2m.png`). Do not reopen them.

### S1 — Choose… when nothing is set, Change… when something is

Today (`view/values.rs`, `fn reference_kind`):
`choose: draft.is_new() && !nullable && pick.is_none()`. On the create
form an unset required Author offers "Choose…", but an unset nullable
Publisher offers "Change…". On an existing object, an unset nullable
reference also offers "Change…". In link fields (`view/link_fields.rs`,
about line 215) it is `row.add && value.is_none()`.

Decision: **the button reads `text::CHOOSE` exactly when the field has no
object (it shows "Not set"), and `text::CHANGE` when it has one**, on
create and edit forms, nullable or not, in field rows and link fields
alike:

- `values.rs`: `choose: pick.is_none()`.
- `link_fields.rs`: `choose: value.is_none()`.

The button's tooltip (`text::change_reference_tooltip`, "Choose another
author") is copy, and stays as it is. Its "another" reads oddly on an
empty field. That is recorded as a copy request to the planner, not
yours to change. Clear still shows only for a set, nullable reference.

### S2 — a focusable heading's text starts at its column's edge

`view/section.rs`, `fn focusable_heading`: a 2 px border (transparent until
focused) plus `p(SPACE_1)`, offset by `mx(-SPACE_1)`. The negative margin
covers the padding but not the border, so the heading's text sits 2 px
right of the column: "Fields" is drawn at x = 714 where "Linked objects"
(not focusable) and the field labels are at 712. The doc comment says
"focusing it moves nothing", and that stays true.

Decision: the negative horizontal margin is padding plus ring:
`mx(-(SPACE_1 + RING))` with a named `RING: f32 = 2.0` beside the function.
Apply the same to the vertical margin only if the heading row's vertical
position also moves compared with the unfocusable heading (check against
the `linked` section). Every focusable heading uses this function (the
Fields section and the editing groups), so all of them get the fix.

### S3 — a reference label starts where input text starts

In the value column, the reference link ("Lindqvist, Ada →") is a quiet
`FmButton` (`view/reference.rs`, `reference_link` + `underlined`). Its label
sits at its 1 px border + 12 px padding, 13 px inside the cell, while
input text sits 9 px inside: 4 px to the right (x = 909 vs 905 on
`dbmanager-object.png`).

Decision: in a field row's value cell, the link is pulled left by the
difference, so its label starts at the input text's x. Add to
`reference.rs` a function for value cells, for example
`pub fn in_value_cell(link: impl IntoElement) -> Div`. It is `underlined`,
plus a negative left margin of `REFERENCE_INSET`, a named constant equal to
`(button border + button horizontal padding) - (input border + input
horizontal padding)` = (1 + 12) - (1 + 8) = 4 px. *(amended)* Write it from
the tokens the two widgets use for their padding (the borders are 1 px on
both and cancel): `pub const REFERENCE_INSET: f32 = SPACE_3 - SPACE_2;`
(`fm_ui::theme::tokens`; `FmButton` pads with `SPACE_3`, the input with
`SPACE_2`), with that comment. Use it in `field_row.rs`
(`Value::Reference`) only. `referenced_by.rs` keeps plain `underlined`: its
links sit under a heading, not in a value column, and must stay aligned
with that heading.

Why this is safe in a field row: the hover fill, the focus border and the
focus ring (gpui-component paints a 3 px translucent band outside the
button's border, `FOCUS_RING_WIDTH`) move left with the button. Nothing
between the button and the sheet clips there, and in the two-column layout
the label column is `SPACE_2` (8 px) away: 4 px for the inset leaves 4 px,
room for the 3 px band. Do not add `overflow_hidden` to the value cell or
any wrapper of the link.

*(amended)* **Link fields take no inset.** In `link_fields.rs`, `fn
reference` (about line 697), the link goes back to plain `underlined`
inside its `{follow}-box`, and the box loses `.overflow_hidden()`; keep its
`w(px(CONTROL_WIDTH))`, `min_w_0()`, debug selector and the link's
`.shrink()`. Reasons: a link field is inline (its small label, a `SPACE_1`
= 4 px gap, then the control; fields wrap), so there is no value column to
line up with. Pulling the button 4 px left would put its border against the
label and its focus band over the label's last pixels, and the box's
clipping cut off the button's left 4 px: the hover fill ended flat and the
keyboard-focus border and ring lost their left side. (The reviewer offered
two fixes: (a) move the inset onto the box, widened by `REFERENCE_INSET`;
(b) drop `overflow_hidden`. Both keep the inset and so the collision with
the label in a 4 px gap, and (a) keeps the clipping that cuts the ring. This
plan takes (b)'s removal and drops the inset in link fields.) Without the
clipping the label still truncates: the box is `CONTROL_WIDTH` wide with
`min_w_0`, and a `.shrink()` button is `max_w_full` with an ellipsized
label, so the button never extends past the box's right edge. The full
focus ring (border and the 3 px band on all four sides) shows when the link
has keyboard focus, and the hover fill has rounded corners on both sides.

### S4 — defaults on the create form read as values; the database's own default is named

`values.rs`, the create form's `FieldData` (about line 393): a read-only
field with a known default shows `Value::Automatic(raw_text(v))`. A bool
default reads "0"/"1", and an allowed-values field shows the stored value,
not its label. The read view already does better (`fn field_data`: a bool
field draws Yes/No through `Value::Check`, an allowed value its `label`).

Decision:
- A known default is shown in the words the read view uses for the same
  value: for `FieldKind::Bool`, `text::YES` / `text::NO` (the stored
  integer non-zero / zero); for a field with `rule.allowed`, the matching
  entry's `label` (falling back to the raw text when none matches); else
  `raw_text(v)`. It stays `Value::Automatic` (muted). Extract a small
  function (`default_text(f, v)`) and unit-test it.
- **"Database default" cue for selects and checkboxes.** Today an input
  whose field has a database default the app cannot know (`f.has_default`
  and `f.default_value.is_none()`) shows the placeholder
  `text::DATABASE_DEFAULT` on the create form (`fn editor_data`, the
  `placeholder`). A Select or a Check editor in the same case shows
  nothing. Decision: while such a field is untouched on the create form
  (`draft.is_new()`, not `draft.changed(column)`), draw
  `small_muted(text::DATABASE_DEFAULT)` directly under the control, in the
  hint line's place, before any other hint ("Database default · …", joined
  with the same " · " the hint row uses). Once the user picks a value, the
  cue goes. Tag it `db-default-cue-{column}` (probe tag and debug
  selector). It is text, not a control: no Tab stop.

Both are view-only: everything comes from `FieldView` (`kind`,
`rule.allowed`, `has_default`, `default_value`) and the draft. No model
change.

### S5 — the drawn chips and heading, tested as drawn (M3's probe text)

M3 added to `fm_ui::probe`:

```rust
pub fn tag_with_text<E: IntoElement>(element: E, name: impl Into<SharedString>,
    text: impl Into<SharedString>) -> /* E's element, tagged in test builds */;
pub fn tagged_text(name: impl Into<SharedString>, text: impl Into<SharedString>)
    -> impl IntoElement; // draws `text` as a plain string child and records it
#[cfg(any(test, feature = "test-support"))]
pub fn text(name: &str) -> Option<String>; // the latest frame's recorded text
```

Three tests in `view/tests/sections.rs` assert only that a `text::`
function returns the right string for the model's counts. Switch the views
to record their text, and the tests to read it:

- The Fields chip ("1 edited") in `section.rs`: wrap the strong tag with
  `tag_with_text(.., format!("db-section-{name}-chip"), c)`, keeping its
  debug selector. Test `fields_chip_counts_changed_fields` asserts
  `probe::text("db-section-fields-chip") == Some(text::edited_count(1))`.
- The checklist's link-changes chip in `linked_objects.rs`
  (`db-m2m-{relation}-chip`): the same way. Test
  `checklist_chip_matches_counts` asserts the drawn text for both
  relations ("1 to add · 1 to remove", "1 edited"), through
  `text::link_changes(..)`.
- The off-page heading in `checklist.rs` (about line 794, the `div` whose
  child is `text::off_page_heading(..)`): the child becomes
  `tagged_text(format!("db-m2m-{relation}-off-page-heading"), ..)` inside
  the same styled `div`. Test `off_page_group_heading_and_place` asserts
  `probe::text(..) == Some("Unsaved changes not shown below (1)")` through
  `text::off_page_heading(1)`.

Keep each test's other assertions. The `text::` calls remain the expected
value, so a copy change never breaks the tests, but now they compare
against what was drawn.

### S6 — tags the screenshot harness waits for (U5)

U5 replaces every fixed `Step::Wait(ms)` in the Database Manager's
scenarios with `WaitFor(tag)`. `WaitFor` waits until a probe tag is drawn,
so each awaited state must have a tag that is drawn only in that state.
Add, as probe tags (`.tag(..)` last in the chain) with matching debug
selectors:

- `db-sheet-new` on the create form's frame (`sheet.rs`, about line 201,
  has the debug selector; add the probe tag).
- `db-sheet-lookup` on the Lookup table tag of the sheet header
  (`sheet_header.rs`, about line 43).
- `db-sheet-settled` on the sheet's frame, drawn only when the open
  object's body is loaded and nothing under it is loading: no linked group
  list, no open checklist page and no open referenced-by list has
  `loading == true` (the view's own data: `values.rs` `loading` fields,
  `linked_objects.rs` and `referenced_by.rs`'s `loading`). It is not drawn
  while the sheet shows its loading skeleton (`db-sheet-loading`).
  *(amended)* It is also not drawn while a save runs (`data.saving`,
  `model.saving()`) or while any model request is in flight
  (`model.busy()`), which covers the re-read after a link conflict
  (`begin_link_conflict` sends it as a model request; the model exposes no
  narrower getter, and `save_blocked_reason()` would hide it behind the
  conflict and saving reasons, so do not use that). Add a `busy: bool`
  field, set from `model.busy()`, to the view's `Data` in
  `view/workspace.rs` beside `saving`, and make `settled` require
  `!data.saving && !data.busy` on top of the conditions above. So a later
  scenario cannot capture the sheet mid-save or mid-re-read.
- `db-picker-settled` inside the open picker, drawn only when the picker
  is open and its data is not loading (`PickerData::loading == false`).
  First check in `picker.rs` that typing in the search sends
  `picker_search` in the same event as the keystroke, with no debounce. The
  model then sets `loading` before the next frame, so a stale "settled"
  cannot be read. If there is a debounce, say so in the handback, and U5
  waits on the model instead.

### The model and copy API you call (read only)

- `crates/filemanager/src/tools/dbmanager/model.rs`: `draft()`,
  `table_view()`, `picker()`, the list and linked state as the views read
  them today; `saving()` (a save is running) and `busy()` (any request is
  in flight, the link-conflict re-read included).
- `crates/filemanager/src/tools/dbmanager/draft.rs`: `Draft::{is_new,
  changed, input}`, `Pick`, `Input`.
- `crates/filemanager/src/tools/dbmanager/text.rs`: `CHOOSE`, `CHANGE`,
  `YES`, `NO`, `DATABASE_DEFAULT`, `SET_AUTOMATICALLY`, `edited_count`,
  `link_changes`, `off_page_heading`, `change_reference_tooltip`.
- `fm_dbmanager::model::FieldView` (`kind`, `rule.allowed`, `rule.nullable`,
  `has_default`, `default_value`), through the model.
- `fm_ui::probe::{tag_with_text, tagged_text, text}`; `fm_ui::widgets::text::small_muted`;
  tokens `SPACE_1`, `SPACE_2`, `SPACE_3` by name.

You change no string. If a view needs something a model or `text.rs`
lacks, stop and report it to the planner.

### Rules that bind it

- Keyboard and labels: no Tab stop is added or removed. Choose… and
  Change… are the same button (same id `db-change-{column}`, focus handle,
  tooltip, reason, Escape revert). The every-control tooltip tests
  (`view/tests/tooltips_frame.rs`, `tooltips_sheet.rs`) pass. Update an
  expectation there only where it asserts the old Change…/Choose… label
  for an unset field, and list it.
- Colours from `theme::palette`; sizes from tokens; fixed dimensions as
  named constants beside their use.
- `cargo fmt` clean; clippy `pedantic` with `-D warnings`.

## Files

Edit:
- `crates/filemanager/src/tools/dbmanager/view/values.rs` (S1, S4)
- `crates/filemanager/src/tools/dbmanager/view/link_fields.rs` (S1, S3)
- `crates/filemanager/src/tools/dbmanager/view/section.rs` (S2, S5)
- `crates/filemanager/src/tools/dbmanager/view/reference.rs`,
  `view/field_row.rs` (S3; S4's cue under select and checkbox editors, if
  the hint row is drawn there)
- `crates/filemanager/src/tools/dbmanager/view/editors.rs` (S4, only if the
  cue belongs with the editor rather than the hint row)
- `crates/filemanager/src/tools/dbmanager/view/linked_objects.rs`,
  `view/checklist.rs` (S5)
- `crates/filemanager/src/tools/dbmanager/view/sheet.rs`,
  `view/sheet_header.rs`, `view/picker.rs` (S6)
- `crates/filemanager/src/tools/dbmanager/view/workspace.rs` (S6, the
  `busy` field of `Data`) *(amended)*
- `crates/filemanager/src/tools/dbmanager/view/tests/render_fixes.rs`
  (S3: `link_field_reference_starts_left`, about lines 89-93, changes; see
  the tests) *(amended)*
- `crates/filemanager/src/tools/dbmanager/view/tests/sections.rs` (S5)
- `crates/filemanager/src/tools/dbmanager/view/tests/sheet_followups.rs`
  (new), with one `mod sheet_followups;` line in `view/tests.rs`
- existing view tests whose expectation S1 changes (for example
  `view/tests.rs`, `create_form_prefills_and_tags_required`;
  `view/tests/link_fields.rs`): update and list them.

Do not touch: `model.rs`, `text.rs`, `draft.rs`, `fixtures.rs`,
`sample_data.rs`, the frame files U2 edited (`banners.rs`, `empty.rs`,
`header.rs`, `config_problems.rs`), `crates/fm-ui/`, `crates/fm-shoot/`
(U5), `DESIGN.md`, `PRODUCT.md`, `docs/`.

## Skill

`/impeccable critique` only, and only if you can run the harness on
Windows (`--only dbmanager-object,dbmanager-create,dbmanager-m2m,dbmanager-link-fields`).
Load the context (`impeccable context`), read the craft floor, and extend
the established world. Do not run `shape`. If you cannot render on
Windows, say so. The branch's `windows-build` run supplies the renders.

## Acceptance criteria

- Create form for `book`: Author (required, unset) and Publisher (nullable,
  unset) both offer `text::CHOOSE`. After picking a publisher, it offers
  `text::CHANGE` and Clear. An existing book with a set Author offers
  `text::CHANGE`. An existing object with an unset nullable reference
  offers `text::CHOOSE`. A link field's reference follows the same rule
  (staged add and existing link alike).
- The Fields heading's title and the Linked objects heading's title have
  the same left x (tag both titles: `db-section-fields-title`,
  `db-section-linked-title`). Focusing the Fields heading moves nothing
  (its bounds are the same focused and not).
- In the value column, `db-follow-author_id`'s left x is the left x of an
  input in the same column (for example `db-edit-title`'s input element)
  minus `REFERENCE_INSET`. Referenced-by links are unchanged.
- *(amended)* `REFERENCE_INSET` is `SPACE_3 - SPACE_2` (4 px), and
  `REFERENCE_INSET + 3.0 <= SPACE_2`: the pulled-left button keeps room for
  its 3 px focus band in the 8 px gap after the label column.
- *(amended)* A link field's reference link (`{follow}`) starts at its
  box's left x (no inset), ends at or before the box's right x (a long
  label truncates inside the box), and starts at least 3 px right of the
  field's label. Its box has no `overflow_hidden`, and no wrapper between
  the button and the link-field row clips. Tabbing to it shows the whole
  focus ring: border and band on all four sides (checked in the render if
  you can run the harness on Windows, else by the reviewer in the code).
- *(amended)* `db-sheet-settled` is not drawn while a save runs or while
  the link-conflict re-read is in flight, and is drawn again once each
  ends.
- `default_text` gives "Yes" / "No" for a bool default of 1 / 0, the
  allowed value's label for an allowed-values default, and the raw text
  otherwise. On the create form, a read-only field with such a default
  shows those words.
- On the create form of a table with a select or checkbox whose database
  default is unknown, `db-default-cue-{column}` is drawn under it until the
  field is changed, and not after. Never drawn on an existing object.
  An input in that case keeps its placeholder and gets no extra cue.
- The three `sections.rs` tests read the drawn text through `probe::text`
  and pass.
- `db-sheet-new`, `db-sheet-lookup`, `db-sheet-settled` and
  `db-picker-settled` behave as S6 says (each drawn in its state and not
  outside it).
- Both clippy runs, `cargo fmt --all --check` and `cargo test --workspace`
  pass.

## Tests proving completion

In `crates/filemanager/src/tools/dbmanager/view/tests/sheet_followups.rs`:

- `choose_when_unset_change_when_set` (create form and existing object,
  field rows)
- `link_field_choose_when_unset` (an existing link with an unset nullable
  reference field, if the example data has one; otherwise an inline
  schema, as `set_automatically_and_database_default_render` builds one)
- `section_titles_share_a_left_edge`
- `focusing_a_heading_moves_nothing`
- `reference_label_aligns_with_input_text`; *(amended)* it also asserts
  `REFERENCE_INSET == SPACE_3 - SPACE_2` and
  `REFERENCE_INSET + 3.0 <= SPACE_2` (3.0 as a named `RING_BAND` constant
  in the test, with a comment naming gpui-component's `FOCUS_RING_WIDTH`,
  which is not public)
- `default_text_reads_like_the_read_view` (a unit test of `default_text`)
- `database_default_cue_on_select_and_checkbox` (an inline schema with
  `DEFAULT` clauses the config does not state as known values, for example
  `CREATE TABLE t (id INTEGER PRIMARY KEY, kind TEXT DEFAULT (lower('A'))
  CHECK (kind IN ('a','b')), flag INTEGER DEFAULT (1+0) NOT NULL)` with an
  allowed-values rule and a bool `type` in an inline config. Shape it to
  what makes `has_default && default_value.is_none()` in the model; check
  `fm_dbmanager`'s default-literal rules in `src/rules/kinds.rs`)
- `sheet_settled_and_picker_settled_tags`
- *(amended)* `sheet_not_settled_while_saving`: on an existing book, edit a
  field, close the worker with `fm_ui::jobs::WorkerGate::install_closed`
  (as `view/tests/delete.rs` does), press Ctrl+S, draw: no
  `db-sheet-settled`; open the gate, idle, draw: `db-sheet-settled` again
- *(amended)* `sheet_not_settled_during_link_reread`: from the state
  `view/tests/checklist.rs`'s `book_with_link_conflict` builds (make it
  `pub(super)` if it is not), with the worker gate closed before the save
  that meets the conflict, so the re-read is held: no `db-sheet-settled`
  while it is held; open the gate, idle, draw: drawn again. If the gate
  cannot hold the re-read separately from the save, assert across both and
  say so in the handback

In `crates/filemanager/src/tools/dbmanager/view/tests/render_fixes.rs`
*(amended)*:

- `link_field_reference_starts_left` becomes
  `link_field_reference_is_not_clipped`: same setup; assert
  `(link.left() - control.left()).abs() <= px(1.0)` (no inset),
  `link.right() <= control.right() + px(1.0)` (the button stays inside its
  box, so nothing has to clip it), and, with the field's label tagged
  `{name}-label` (add `.tag(..)` to the plain label if it is not tagged
  yet), `link.left() - label.right() >= px(3.0)` (room for the focus band).
  Replace the old "starts `REFERENCE_INSET` px left of its box" assertion;
  keep "narrower than its box". Add the same three assertions for a long
  label (an inline object whose label is wider than `CONTROL_WIDTH`) if
  the example data or an inline schema gives one cheaply; else say so in
  the handback.
- `reference_link_starts_at_its_value_cell` (field rows) is unchanged.

Plus the three updated `sections.rs` tests. Run:
`cargo test -p filemanager dbmanager`, then `cargo test --workspace`.

## States covered

- Reference: create form (required unset, nullable unset, picked), existing
  object (set, unset nullable, changed: old → new), read-only (a link with
  no Change…), saving (button disabled with its reason); hovered and
  keyboard-focused, in a field row and in a link field (fill and full ring,
  nothing clipped) *(amended)*.
- Defaults: known (bool, allowed value, plain), unknown (input placeholder,
  select and checkbox cue), touched (cue gone).
- Sheet: loading (skeleton, no `db-sheet-settled`), loaded with lists
  loading, saving and link-conflict re-read (no `db-sheet-settled`,
  *amended*), settled; picker loading and settled.
- Sections: clean (no chip), edited (chip with drawn text), off-page
  staged links (heading with drawn text).

## Out of scope

- The tooltip copy "Choose another …" on an unset field (a copy request to
  the planner, recorded in the project plan).
- The table list, the header, the banners and the config problems (U2).
- Scenario steps and new scenarios (U5).
- Scrolling behaviour and partial rows at a pane's edge (U5 frames the
  screenshots; the app's scrolling does not change).
