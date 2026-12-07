# U18 — Database Manager: field help from the config's `tooltip` key

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the ui-designer.
Project: dbmanager (field help)   Depends on: **gpui-migration U17** (fm-ui: `help_tooltip`, `FocusTip`, `probe::controls`) and **dbmanager M23**: `FieldView::tooltip: Option<String>` for object fields and link fields, and `tooltip`s in `examples/dbmanager/example.toml` on `book.pages` and `contribution.role`. Also **gpui-migration M26** (landed): `fm_ui::probe::controls()` lists only the controls of the latest draw, even without `begin_frame`, and its record no longer grows. Stop and report if any is missing. Parallel with dbmanager U19 (disjoint view files; each adds one `mod` line to `view/tests.rs`); dbmanager U20 runs after both.

Amended 2026-12-04 (planner, after the U17 review): depends on gpui-migration M26; call `fm_ui::probe::begin_frame()` before each draw whose `probe::controls()` (or `probe::tooltip`) you read, as fm-ui's own tests do.

Amended 2026-12-04 to match M14's probe API (ui-designer): M23's numbering confirmed; no other change
(this task calls no probe function but `controls` and `tooltip`).

## Goal

Show a field's config `tooltip` as help: a dashed underline under the
label, the help on hovering the label, and the same help floating above
the label while the field's editor has focus.

## Context

### The request and the answer (the human, 2026-12-04)

"I want the ability to add tooltips to fields in the toml." Answered by
the human, by direct answer: **"Tooltip on the label (Recommended)"**: a
field entry in `dbmanager.toml` can set, for example,
`tooltip = "Pages in the print edition"`. Hovering the field's label, or
focusing its editor, shows the text. Labels with help get a subtle dotted
underline so users know to hover. **Nothing else changes on screen.**

### What exists (do not change it)

- `help` is a different, older key: it is drawn always, as the first part
  of the hint line under the value (`text::hint_line`). It stays exactly
  as it is. `tooltip` is new and separate.
- A field's label today (`view/field_row.rs`, `field_row`): a column (176
  px wide when the sheet is two-column, else stacked above the value) with
  the display name in 14 px semibold, then a row of tags.
- A reference value is a link: a quiet button with a **solid** underline
  (`view/reference.rs`, `underlined`).
- Link fields (`view/link_fields.rs`, `field`): each has a small muted
  label (`small_muted(display_name)`) before its control, except a
  checkbox link field, whose box carries the label; the control's box has
  the tooltip "{field} for {label}" (`text::link_field_label`), a
  reference link field's Change… carries its own tooltip.

### The design (binding)

1. **The mark.** A field whose `FieldView::tooltip` is `Some` draws its
   label's **text** (the display name, not the tags row and not the whole
   column) with a 1 px **dashed** bottom border in `text_muted`
   (`border_b_1().border_dashed().border_color(p.text_muted)`, on a
   wrapper sized to the text). GPUI has dashed, not dotted, borders;
   dashed is the closest. It must not read as a link (a link's underline is
   solid and in the text colour). Nothing else changes at rest: no icon,
   no colour, no extra space (the 1 px border sits inside the line's
   leading; if it adds height, take it from the padding so rows do not
   move — check against a field without help).
2. **Hover.** The underlined text has an id and
   `.tooltip(fm_ui::widgets::help_tooltip(text))`: gpui-component's
   tooltip, wrapping at 360 px, line breaks kept.
3. **Focus.** While focus is anywhere in the field's value area — its
   editor (text input, text area, select, checkbox), a read-only input,
   the follow link, Change…/Choose…, Clear — the label draws
   `fm_ui::widgets::FocusTip::new(text)` as its **first child**, so the
   tip floats above the label (flipping below when there is no room). It
   takes no focus and no pointer events and has no delay. It goes as soon
   as focus leaves the field. While it shows, the label's hover tooltip is
   not set (the text is never shown twice).
   - **No new Tab stop**, no new key, no change to Escape (it still
     reverts a changed field or closes a picker).
   - **How to know the field has focus** (your choice; state it in the
     report): either from the focus handles the view already holds for the
     field (`FieldInputs`' input states, the reference trigger handle, …),
     or by wrapping the value area in a `div` that tracks a per-field
     `FocusHandle` (not a Tab stop) and asking `contains_focused`. If you
     wrap, a click on the value area's empty space must not focus the
     wrapper (no focus tip from a click on nothing). Either way the view
     re-renders when focus moves in or out of the field (subscribe with
     `cx.on_focus_in` / `cx.on_focus_out` on the handle(s), or reuse the
     view's existing focus-change notification), so the tip appears and
     goes with no other input.
4. **Read-only fields.** The same: underline and hover always; the focus
   tip when the value has a focusable element. Values with nothing to
   focus ("Not set", "Set automatically", a blob size, a label that
   cannot be followed, a missing object) have hover only. Accepted.
5. **Create form.** The same as an existing object's sheet (both go
   through `field_row`).
6. **Link fields** (`view/link_fields.rs`): a link field with a tooltip
   underlines its small label the same way and gives it the hover help;
   the focus tip shows (as the label's first child) while that link
   field's control has focus. A **checkbox** link field has no separate
   label: its box's tooltip becomes two lines, "{field} for {label}" then
   the help, shown with `help_tooltip` (not `tooltip_view`), and the same
   two lines are what `tag_with_tooltip` records; its focus tip anchors on
   the box.
7. **Existing control tooltips are unchanged.** Change… still says
   "Choose another author", Clear says what it clears, a follow link
   "Open … in …". The help is never merged into them (only the checkbox
   link field's box, rule 6).

8. **One button fix in your files** (the whole-app tooltip rule, so
   dbmanager U19/U20 need not touch your files): the follow links in
   `field_row.rs` (`value`, `db-follow-{column}`) and `link_fields.rs`
   (reference link fields' follow link) replace their tooltip with
   `text::REASON_SAVING` while saving today; make them keep their
   tooltip and add `.reason(saving.then_some(text::REASON_SAVING))`
   (`FmButton::reason`, gpui-migration U17), so the tooltip reads
   "Open Ann in Authors. Wait for the save to finish".

### Tokens

`text_muted` (existing; `crates/fm-ui/src/theme/tokens.rs`). No token is
added or changed. The help box is gpui-component's tooltip look, through
`help_tooltip`/`FocusTip`.

### Component inventory (this task)

| Component | File | Shared | States |
| --- | --- | --- | --- |
| Field label with help | `view/field_row.rs` | view-local | no help / help at rest (dashed underline) / hovered (help tooltip) / field focused (focus tip, no hover tooltip) |
| Field data | `view/values.rs` (`FieldData`, `read_body`, `read_new_body`) | view-local | gains `tooltip: Option<String>` from `FieldView::tooltip` |
| Link field label and box | `view/link_fields.rs` (`LinkField`, `field`) | view-local | as the field label; checkbox: two-line box tooltip |
| `help_tooltip`, `FocusTip` | `crates/fm-ui/src/widgets/help.rs` (gpui-migration U17) | shared, used | short / wrapped / multi-line; above / flipped |

### Model API (read only)

`fm_dbmanager::model::FieldView { column, display_name, help, tooltip,
mode, kind, … }` (`tooltip`: trimmed by the backend, cut at 400 characters
with "…", line breaks kept); `M2mView::link_fields: Vec<FieldView>`;
`DbmanagerModel::table_view(..)`, `draft()`, `saving()` as used by
`values.rs` today. `crates/filemanager/src/tools/dbmanager/fixtures.rs`:
`FixtureEnv` loads `examples/dbmanager/example.toml`, which after M23 sets
`tooltip` on `[tables.book.fields.pages]` and
`[tables.contribution.fields.role]` (read the exact strings from the file
in tests; do not copy them). No `text.rs` copy is used: the help is the
config's text.

## Files

Edit: `crates/filemanager/src/tools/dbmanager/view/{values.rs,
field_row.rs, link_fields.rs}`, and `view/mod.rs` only if the per-field
focus handles or the focus subscriptions live there; create
`view/tests/field_help.rs` and add its `mod` line to `view/tests.rs`.

Do not touch: `view/editors.rs`, `view/picker.rs`, `view/save_bar.rs`,
`view/checklist.rs` (dbmanager U20 edits them), `view/header.rs`,
`view/object_list.rs`, `view/location_bar.rs`, `view/table_nav.rs`,
`view/workspace.rs` (U19), `model.rs`,
`text.rs`, `fixtures.rs` (backend: report a gap), `crates/fm-ui/`,
`DESIGN.md`, `docs/`, `examples/`, `CLAUDE.md`.

## Skill

No `critique` now: the dashed underline appears in manual images only
after layout L6's run, whose owed critique (dbmanager U14) checks it. Read `reference/craft-floor.md` before editing;
extend the established world; do not run `shape`.

## Acceptance criteria

- Book 1's sheet: the "Pages" label text has a dashed `text_muted` bottom
  border; "Title" (no tooltip) has none; the rows' heights equal those
  without the change (compare a label's bounds with and without help).
- Hovering "Pages" shows a tooltip whose text is the config's tooltip.
- Tab into the Pages input: a focus tip with the same text is drawn above
  the label (its bottom at or above the label's top), and it takes no
  focus (focus stays in the input). Tab out: the tip goes. While it
  shows, hovering the label shows no second tooltip.
- The same on the create form (New book).
- A read-only sheet (a pickable publisher, or the database read-only):
  underline and hover; focus on a read-only input shows the tip.
- A book's Contributors checklist row: the "Role" link field's label is
  underlined and hovering it shows the help; focusing its control shows
  the tip. A checkbox link field with a tooltip (if the fixture has none,
  test it with a view-level `LinkField` built in the test) shows the
  two-line box tooltip.
- Change… on a reference field with help keeps "Choose another …" as its
  tooltip.
- No Tab stop added: the Tab order through Book 1's sheet is the same as
  before (record it with and without help).
- Escape in a changed field with help still reverts it.
- While a save runs, a follow link's tooltip is its "Open … in …" text
  followed by `REASON_SAVING`.

## Tests proving completion

In `crates/filemanager/src/tools/dbmanager/view/tests/field_help.rs`:
`label_with_help_is_underlined`, `label_without_help_is_not`,
`hover_shows_help`, `focus_shows_tip_above_label`,
`tip_goes_on_blur`, `no_second_tooltip_while_focused`,
`create_form_has_help`, `read_only_field_has_help`,
`link_field_label_help`, `checkbox_link_field_two_line_tooltip`,
`change_tooltip_unchanged`, `tab_order_unchanged`,
`follow_link_saving_reason_appended`,
`escape_still_reverts_with_help`.

```sh
cargo test -p filemanager tools::dbmanager::view
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## States covered

A field with and without help; at rest, hovered, focused; editable,
read-only, create form; object field and link field (text and checkbox);
a reference field (Change… focused). Loading, empty and error states of
the sheet draw no fields and are unchanged (assert no focus tip is drawn
in the loading and failed sheets).

## Out of scope

The config key itself, its docs and the example (backend, dbmanager M23);
table and many-to-many help (not in scope); button tooltips (dbmanager
U19, U20); screenshots.
