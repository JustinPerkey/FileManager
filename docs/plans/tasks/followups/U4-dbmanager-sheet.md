# U4 — Database Manager sheet: Choose… and Change… agree, headings and references line up, defaults read as values, and the drawn chips are tested as drawn

Status: approved 2026-12-07 by the user (AskUserQuestion: "Approve all (Recommended)"; M1 choices: "Yes, as proposed (Recommended)").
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

Decision: in a value cell, the link is pulled left by the difference, so
its label starts at the input text's x. Add to `reference.rs` a function for
value cells, for example `pub fn in_value_cell(link: impl IntoElement) -> Div`.
It is `underlined`, plus a negative left margin of `REFERENCE_INSET`, a
named constant computed as
`(button border + button horizontal padding) - (input border + input
horizontal padding)` = (1 + 12) - (1 + 8) = 4 px. Write it from the
widgets' own constants if they are public, else as a literal with that
comment. Use it in `field_row.rs` (`Value::Reference`) and in
`link_fields.rs` (the reference link, about line 705). `referenced_by.rs`
keeps plain `underlined`: its links sit under a heading, not in a value
column, and must stay aligned with that heading. The hover fill moves left
with the button. That is expected, and it stays inside the cell (the
cell has no clipping, and the 4 px sit in the label column's gap).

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
  them today.
- `crates/filemanager/src/tools/dbmanager/draft.rs`: `Draft::{is_new,
  changed, input}`, `Pick`, `Input`.
- `crates/filemanager/src/tools/dbmanager/text.rs`: `CHOOSE`, `CHANGE`,
  `YES`, `NO`, `DATABASE_DEFAULT`, `SET_AUTOMATICALLY`, `edited_count`,
  `link_changes`, `off_page_heading`, `change_reference_tooltip`.
- `fm_dbmanager::model::FieldView` (`kind`, `rule.allowed`, `rule.nullable`,
  `has_default`, `default_value`), through the model.
- `fm_ui::probe::{tag_with_text, tagged_text, text}`; `fm_ui::widgets::text::small_muted`;
  tokens `SPACE_1`, `SPACE_2` by name.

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
- `reference_label_aligns_with_input_text`
- `default_text_reads_like_the_read_view` (a unit test of `default_text`)
- `database_default_cue_on_select_and_checkbox` (an inline schema with
  `DEFAULT` clauses the config does not state as known values, for example
  `CREATE TABLE t (id INTEGER PRIMARY KEY, kind TEXT DEFAULT (lower('A'))
  CHECK (kind IN ('a','b')), flag INTEGER DEFAULT (1+0) NOT NULL)` with an
  allowed-values rule and a bool `type` in an inline config. Shape it to
  what makes `has_default && default_value.is_none()` in the model; check
  `fm_dbmanager`'s default-literal rules in `src/rules/kinds.rs`)
- `sheet_settled_and_picker_settled_tags`

Plus the three updated `sections.rs` tests. Run:
`cargo test -p filemanager dbmanager`, then `cargo test --workspace`.

## States covered

- Reference: create form (required unset, nullable unset, picked), existing
  object (set, unset nullable, changed: old → new), read-only (a link with
  no Change…), saving (button disabled with its reason).
- Defaults: known (bool, allowed value, plain), unknown (input placeholder,
  select and checkbox cue), touched (cue gone).
- Sheet: loading (skeleton, no `db-sheet-settled`), loaded with lists
  loading, settled; picker loading and settled.
- Sections: clean (no chip), edited (chip with drawn text), off-page
  staged links (heading with drawn text).

## Out of scope

- The tooltip copy "Choose another …" on an unset field (a copy request to
  the planner, recorded in the project plan).
- The table list, the header, the banners and the config problems (U2).
- Scenario steps and new scenarios (U5).
- Scrolling behaviour and partial rows at a pane's edge (U5 frames the
  screenshots; the app's scrolling does not change).
