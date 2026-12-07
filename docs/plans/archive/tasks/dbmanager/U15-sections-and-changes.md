# U15 — Database Manager: the Fields section and visible changes

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to running M21, then U15, then U16). Proposed (2026-12-03, ui-designer; narrowed the same day: the
sheet's linked-objects section, the save bar's jump links and the
section headings they target moved to task U16)
Project: dbmanager (GPUI: gpui-migration)   Depends on: layout L3 (landed: the app is `crates/filemanager`, the shared UI (theme, widgets, probe, `fm_ui::text`) is `crates/fm-ui`, the harness is `crates/fm-shoot`), **U12 (must have landed: it edits `view/checklist.rs`, `link_fields.rs`, `picker.rs` and `values.rs`)**, **dbmanager M21, items 1 and 2** (the backend task: `LinkCounts.to_update` and the copy marked *(M21)* under "Model and copy"). Stop and report if either is missing. Task U16 follows this one and restructures where the checklists sit; do not anticipate it.

**`CLAUDE.md` is behind the code here, on purpose.** Its Status still says
the Database Manager's views are read-only, and its `view/` list lacks
several files. That drift is accepted until gpui-migration M13. Where
`CLAUDE.md` and the code disagree about these views, the code is right; do
not edit `CLAUDE.md`.

## Goal

Make every pending change on the object sheet say what it is: a Fields
section with a rule, heading and change chip; old → new references;
add / remove / edit stage tags with icons beside the row's label; "Was: …"
on edited link fields; a change chip on each checklist; Undo tooltips that
name the change.

## First step: make the suite green

M21 made the checklist's counts line name link edits, and one existing
view test still expects the old line, so `cargo test --workspace` fails
before you change anything. Fix it first, alone, and run the view tests
before starting the rest of the task:

- In `crates/filemanager/src/tools/dbmanager/view/tests/link_fields.rs`,
  `editing_link_field_tags_edited` asserts `assert_eq!(s.counts, "1
  linked");` right after the position field is edited on the linked
  contributor (one staged update). Change the expectation to
  `"1 linked · 1 edited"` (the middle dot is U+00B7, as in
  `text::link_counts`). Nothing else in that test changes.
- Then `cargo test -p filemanager tools::dbmanager::view` passes.

Checked for other view-test assertions of strings M21 changed
(`LINK_EDITED` now "Link edited", `EDITED` and `NOT_SAVED_YET` no longer
aliases of the link constants, `link_counts` with `to_update`): none
other fails. The other `counts` assertions in `view/tests/checklist.rs`
(lines 73, 111, 128, 160, 178, 538) stage no update, so their text is
unchanged; `view/tests.rs` compares the status with `text::NOT_SAVED_YET`,
which still reads "Not saved yet"; no view test asserts "Edited" or
"Link edited" text. Later in this task `Section` drops `counts: String`
for `linked`, `to_add`, `to_remove`, `to_update` (see "Checklist" below);
every `counts` assertion, this one included, then moves to those fields
or to `text::linked_count(..)` / `text::link_changes(..)`.

## Context

### Why (the human's words, and what the code does)

The human: "That database manager foreign key linking is a little
difficult to tell what exactly is changing. Make sure that there is a
clear differentiation for sections."

Today (`view/sheet.rs`): the fields have no heading and no rule above
them. A changed reference shows only its new label (the old one is gone).
The stage tags (Will be added, Will be removed, Edited) are identical
muted tags at the row's far right after the link-field editors. A staged
update's row tag "Edited" repeats the per-field "Edited". The checklist's
counts line ignores updates. "Not saved yet" names both the create form's
status and the checklist's off-page group, and that group sits between the
toolbar and the list the toolbar controls. Undo has no tooltip.

The human's decision (2026-12-03, by direct answer): "Was: …" is for
references and link fields only; an ordinary changed field shows only its
Edited tag.

A second request the same day ("Hide many to many tables with no data. If
there is data, show it in the parent linked children section.") is task
U16: it moves the checklists into a "Linked objects" section and adds the
save bar's jump links. This task leaves the checklists and Referenced by
where they are; the checklist's header you change here becomes the header
of an editing group in U16.

### The design (brief excerpt)

Operate mode inside the established world ("The Packing List",
`DESIGN.md`): flat, tonal, 1 px rules, no cards, no tinted rows, no side
stripes, status colour only on status, every state a word (and here an
icon), never colour alone. Sections are chapters of the list: a
full-width rule and a heading each. The focal moment is the change
itself.

**Section frame** (`view/section.rs`, new; this task uses it for Fields
only, U16 for Linked objects):

- A full-width 1 px `border` rule on top (`border_t_1`), `SPACE_3` padding
  below the rule, then the header row, then `SPACE_3`, then the content.
- Header row: `flex_wrap`, `items_center`, `SPACE_2` gaps: the title as
  `h2` (16 px 600); then an optional summary in `small_muted` inside
  `tabular`; then the **change chip** when there is one.
- The sheet's loaded body keeps its `SPACE_4` gap between the sheet
  header, error summary and conflict panel; the Fields section is placed
  with `SPACE_5` (24 px) above its rule (a top margin of `SPACE_5 -
  SPACE_4`, or a wrapper; any route that gives 24 px).
- **Change chip:** `tag(label, Some(IconName::Pencil)).strong()`. Nothing
  else on the sheet uses `.strong()`.

**Fields section** (`view/sheet.rs`).

- The fields' column (`db-sheet-fields`, unchanged inside) goes in a
  section frame with debug selector `db-section-fields`.
- Title `text::FIELDS_HEADING` ("Fields"); no summary; chip
  `text::edited_count(n)` ("1 edited") where n = fields with
  `editor.changed`, only on an existing object (never on the create form,
  `body.unsaved`).
- Field rows as today, except the Edited tag gains `IconName::Pencil`
  (here and on link fields), and a changed reference (below).

**A changed reference (object field, existing object)** (`view/field_row.rs`).

- Unchanged: the followable link (`db-follow-<column>`) as today.
- Changed (`EditorKind::Reference` with `changed`): the `shown` element
  passed to `reference_editor` becomes **old → new**, `h_flex`, wrapping,
  `items_center`, `SPACE_1` gaps:
  - **old** from `f.value` (always the stored value):
    `Value::Reference { label, .. }` and `Value::Label(label)` → the label
    in `text_muted`, `line_through`; `Value::NotSet` → `text::NOT_SET` in
    `text_muted`, not struck; `Value::Missing(raw)` → `raw` in mono,
    struck, then `text::MISSING_OBJECT` muted; any other variant → its
    shown text, muted, struck. Debug selector and tag
    `db-ref-was-<column>`.
  - `icon(IconName::ArrowRight)` in `text_muted`.
  - **new**: the staged label (`staged: Some(label)`), or `text::NOT_SET`
    (`staged: None`), in `text` at `FontWeight::SEMIBOLD`; not a button.
    Debug selector and tag `db-ref-now-<column>`.
  - Each part's text wraps; nothing is clipped.
- The create form (`body.unsaved`) keeps today's look: the new label
  alone, no old part, no arrow.
- Change…, Clear and the picker are unchanged.

**Checklist** (`view/checklist.rs`; it stays where it is, one block per
relation after the Fields section).

- Header row: `h2(section.heading)` as today; then the summary
  `text::linked_count(linked)` ("3 linked") in `small_muted` inside
  `tabular`; then the chip `text::link_changes(to_add, to_remove,
  to_update)` when it returns `Some` ("2 to add · 1 to remove · 1
  edited"); then the Read-only tag as today. Read the counts from
  `model.link_counts(relation)` (`linked`, `to_add`, `to_remove`,
  `to_update`); `Section` carries them (fields `linked`, `to_add`,
  `to_remove`, `to_update`) instead of today's `counts: String`. A
  read-only relation never has a chip (it cannot stage).
- Order inside: header, link-conflict banner (as today), the **off-page
  group** (moved up from below the toolbar), toolbar, read error, the
  list. Keep each part a separate child so U16 can drop the header and
  keep the rest.
- The list (`db-m2m-<relation>-list`) is a ruled sheet: a 1 px `border`
  rule above the first row as well as the existing rule under every row.
  The skeleton and empty line keep their look.
- **Off-page group:** heading `text::off_page_heading(n)` (n = staged rows
  off the page; "Unsaved changes not shown below (2)"), `FONT_SIZE_SM`,
  `FontWeight::SEMIBOLD`, `text`; then its rows ruled the same way (rule
  above the first); `SPACE_3` below it before the toolbar. The group
  keeps its selector `db-m2m-<relation>-not-saved` and its rows' tags
  (`db-m2m-<relation>-staged-<n>`, Undo `db-m2m-<relation>-undo-off-<n>`).
- **Row layout** (`row_frame`): the label cell (`flex_1`, at least
  160 px) holds the checkbox with its label (or the plain label, read
  only), then, `SPACE_2` after it, the **stage tag**:
  - `LinkStage::Add` → `tag(text::LINK_WILL_BE_ADDED, Some(IconName::Plus))`;
  - `LinkStage::Remove` → `tag(text::LINK_WILL_BE_REMOVED, Some(IconName::Minus))`,
    the label struck through as today (the checkbox's own label included);
  - `LinkStage::Update` → `tag(text::LINK_EDITED, Some(IconName::Pencil))`
    (M21 makes it read "Link edited"). M21 lands before this task, so
    the update tag already reads "Link edited" (without the icon) and
    the checklist's counts line (`LinkCounts::line`) already ends in
    "· 1 edited" when you start; that is expected, not drift. The line
    goes away from the header here (summary and chip replace it).
  The label cell wraps the tag under the label when it does not fit. The
  link-field editors follow the label cell as today; the trailing cluster
  is Undo then Open (the stage tag leaves it). Read-only relations: the
  "Linked" check + word stays trailing.
- **Undo** keeps label `text::LINK_UNDO`, the `undo` icon and its tags,
  and gains `.tooltip(..)`: `text::undo_add_tooltip(label)`,
  `text::undo_remove_tooltip(label)` or `text::undo_edit_tooltip(label)`
  by stage.
- **Link fields** (`view/link_fields.rs`): `LinkField` gains `was:
  Option<String>`, set only when the row's stage is `Update` and the field
  is `edited`: `text::was_value(&draft::stored_text(view, stored))` over
  the stored values the row was read with (the page option's
  `link_values`, or `StagedLink::stored_values()` off the page; both are
  already passed to `read_row`). `hints` draws a line for a field that has
  `was`, a hint or a counter: short label (`small`), then `was` in
  `small_muted`, then the hint row (hint and counter) as today. A changed
  field with no hint gets its line. No `was` on an add or on an unchanged
  field. The line's tag stays `…-<column>-hint`.
- The removal note ("Will be removed with its fields: …") is unchanged.

**Not changed:** Referenced by, the save bar (its status text included),
keys and shortcuts, the sheet's Tab order (chips, tags and notes are
text; nothing in this task is a new Tab stop), F6 regions, the focus
hints, every existing probe tag and debug selector, the sheet header,
location bar, error summary, conflict panel, picker popover, delete
dialog, and all model behaviour.

### Tokens (all exist in `crates/fm-ui/src/theme/tokens.rs`; none added)

Colours through `fm_ui::theme::palette(cx)`: `border` (section and list
rules, tag outline), `text` (chip, new reference value, off-page heading),
`text_muted` (old value, arrow, summaries, ordinary tags). Spacing:
`SPACE_1` (4), `SPACE_2` (8), `SPACE_3` (12), `SPACE_4` (16), `SPACE_5`
(24). Type: `FONT_SIZE_SM`, `FONT_SIZE_LG` (via `h2`),
`FontWeight::SEMIBOLD`. `RADIUS` (tags). No literal colour, size or gap
in a view.

### Shared components (`crates/fm-ui`, yours)

- `widgets/tag.rs`: `Tag::strong(self) -> Self`: label and icon in
  `text` at weight 600 instead of `text_muted`; outline, radius, padding
  and size unchanged.
- Icons `minus` and `pencil`: new SVGs in `crates/fm-ui/assets/icons/`
  drawn like the set (16 px grid, 1.5 px stroke, round caps and joins,
  `currentColor`), `IconName::Minus` and `IconName::Pencil`, added to the
  `icons!` list in `assets.rs` and to the names the test
  `icon_names_are_the_shipped_icons` (`widgets/tests.rs`) compares.

### Component inventory (this task)

| Component | File | Shared? | States |
| --- | --- | --- | --- |
| Section frame + header row (`section(title, summary: Option<..>, chip: Option<String>, content)`; U16 adds a focusable heading) | `view/section.rs` (new) | view-local | with/without summary, chip |
| Fields section | `view/sheet.rs` | view-local | read, edit (chip), create (no chip) |
| Reference value | `view/field_row.rs` | view-local | link, not set, dangling, changed old → new (old: label / not set / missing), create |
| Checklist | `view/checklist.rs` | view-local | loading, empty, no match, error, read-only, page, staged (add / remove / update tags), off-page group, conflict; header: summary, chip |
| Link-field hint line | `view/link_fields.rs` | view-local | hint, counter, was (update only) |
| `Tag::strong` | `fm-ui/src/widgets/tag.rs` | shared | normal, strong |
| `IconName::{Minus, Pencil}` | `fm-ui/src/widgets/icon.rs` (wherever `IconName` is), `assets.rs`, `assets/icons/` | shared | — |

### Model and copy (read only; `crates/filemanager/src/tools/dbmanager/`)

`model.rs`:

```rust
pub struct LinkCounts { pub linked: u64, pub to_add: usize, pub to_remove: usize,
                        pub to_update: usize /* (M21) */ }
impl DbmanagerModel {
    pub fn link_counts(&self, relation: &str) -> LinkCounts;
    pub fn dirty_count(&self) -> usize;   // changed fields + staged links (one each)
    pub fn staged_rows(&self, relation: &str) -> Vec<StagedRow>;
    pub fn staged_link(&self, relation: &str, other: &ObjectKey) -> Option<&StagedLink>;
    pub fn undo_link(&mut self, relation: &str, other: &ObjectKey, cx);
}
```

`draft.rs`: `LinkStage::{Add, Remove, Update}`, `StagedLink::stored_values()`,
`pub fn stored_text(view: &FieldView, value: Option<&FieldValue>) -> String`.

`text.rs` (existing): `NOT_SET`, `MISSING_OBJECT`, `EDITED` ("Edited"),
`LINK_WILL_BE_ADDED`, `LINK_WILL_BE_REMOVED`, `LINK_UNDO`, `READ_ONLY`.
*(M21)*:

- `FIELDS_HEADING` = "Fields";
- `linked_count(u64)` → "3 linked";
- `link_changes(to_add, to_remove, to_update) -> Option<String>` → "2 to add · 1 to remove · 1 edited";
- `edited_count(usize)` → "1 edited";
- `off_page_heading(usize)` → "Unsaved changes not shown below (2)";
- `was_value(&str)` → "Was: translator";
- `undo_add_tooltip(&str)` → "Undo adding Fantasy", `undo_remove_tooltip(&str)` → "Undo removing Fantasy", `undo_edit_tooltip(&str)` → "Undo the edits to Fantasy’s link";
- `LINK_EDITED` = "Link edited" (`EDITED` stays "Edited", no longer an alias).

Use these; write no sentence in a view. If one is missing, stop and
report.

## Files

Create:
- `crates/filemanager/src/tools/dbmanager/view/section.rs`
- `crates/filemanager/src/tools/dbmanager/view/tests/sections.rs`
- `crates/fm-ui/assets/icons/minus.svg`, `crates/fm-ui/assets/icons/pencil.svg`

Edit:
- `crates/filemanager/src/tools/dbmanager/view/sheet.rs`,
  `field_row.rs`, `checklist.rs`, `link_fields.rs`;
- `view/mod.rs`: only the line `mod section;`;
- `view/tests.rs`: only the line `mod sections;` (and, where existing
  tests assert a string this task changes — the counts line, the
  off-page group's heading, "Edited" on a staged update — update them to
  the new copy);
- `view/tests/link_fields.rs`: first, the one expectation in
  `editing_link_field_tags_edited` (`s.counts`, to `"1 linked · 1
  edited"`; see "First step"); then only assertions this task's copy or
  layout changes;
- `view/tests/checklist.rs`, `view/tests/picker.rs`: only assertions
  this task's copy or layout changes;
- `crates/fm-ui/src/widgets/tag.rs`, `widgets/tests.rs`, the file that
  defines `IconName`, `crates/fm-ui/src/assets.rs`.

Do not touch: `referenced_by.rs`, `save_bar.rs`, `workspace.rs` (U16's),
`model.rs`, `draft.rs`, `text.rs`, `fixtures.rs` (report a gap),
`crates/fm-shoot/` (scenario tags are unchanged), `theme/tokens.rs` (no
token changes), `DESIGN.md` (the ui-designer updates its prose after U16),
`docs/`, `CLAUDE.md`.

## Skill

`/impeccable` is the house method; here only `critique`, and only on
Windows.

1. Load context once with the skill's `impeccable context`
   (`--target crates/filemanager/src/tools/dbmanager/view/sheet.rs`).
2. Before the first edit, read the skill's `reference/craft-floor.md`.
   Extend the established world only: no new visual direction, no token,
   no shadow, no tint, no side stripe.
3. **On Windows only:** render `dbmanager-object`, `dbmanager-m2m`,
   `dbmanager-link-fields`, `dbmanager-link-remove` (`cargo run -p
   fm-shoot --bin filemanager-shoot -- --out shots --only <names>`, and
   with `--dark`) and run `/impeccable critique` on them for: the Fields
   section reads as a chapter, not a card; the strong chip is stronger
   than a tag and weaker than the `h2`; the struck old reference and
   arrow read as "was → now", not as a link; stage tags sit beside their
   labels and wrap cleanly. Otherwise say in the PR, under "Owed
   (Windows)", that this critique is owed to U14's critique run.

## Acceptance criteria

- First, before any other change: `editing_link_field_tags_edited` in
  `view/tests/link_fields.rs` expects `"1 linked · 1 edited"` and
  `cargo test -p filemanager tools::dbmanager::view` passes (and, at the
  end, `cargo test --workspace` is green).

- Every loaded sheet (existing object, create form) draws the Fields
  section (`db-section-fields`) with a rule on top and the heading
  "Fields", before the checklists.
- Fields shows the chip "n edited" exactly when n > 0 fields are changed
  on an existing object; never on the create form.
- A reference changed by a pick shows `db-ref-was-<column>` (the stored
  label, struck) and `db-ref-now-<column>` (the picked label); after Clear,
  now is "Not set"; after Escape in the field or Discard, the plain
  followable link `db-follow-<column>` is back and neither part is drawn;
  on the create form neither part is drawn.
- A checklist's header shows `text::linked_count(..)` and, when there are
  changes, a chip equal to `text::link_changes(..)` of its counts; no chip
  without changes; a read-only relation never has one.
- On a staged row the stage tag is inside the label cell (before the link
  fields and Undo) and reads Will be added / Will be removed / Link edited,
  each with its icon (plus / minus / pencil).
- Each Undo's tooltip (`fm_ui::probe::tooltip`) names its change and
  label ("Undo adding Fantasy").
- On a staged update, an edited link field's hint line shows
  "Was: <stored text>"; on an add, no "Was".
- The off-page group's heading is `text::off_page_heading(n)` and the
  group is drawn above the toolbar.
- **Keyboard and labels:** Tab order through the sheet is unchanged (a
  test tabs through a staged row: checkbox → link-field editors → Undo →
  Open); Tab never lands on a heading, chip, tag or note; every control
  keeps its visible label or tooltip; no state is told by colour alone
  (each change has a word and, for stages, an icon or strike-through).
- Every existing probe tag and debug selector still resolves; U14's
  scenarios are unaffected.
- `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`;
  `cargo clippy -p fm-shoot --all-targets -- -D warnings`.

## Tests proving completion

First (see "First step"): the existing `editing_link_field_tags_edited`
passes with the counts expectation `"1 linked · 1 edited"`.

In `view/tests/sections.rs` (over the example database: "The Quiet
Harbour", book 1, author by `author_id`, Genres `m2m:book_genre` with
Fiction linked, Contributors `m2m:contribution` with Tomas Okafor linked,
link fields `role` and `position`; use the existing helpers
`open_labelled`, `tall`, `draw`, `click`, `has`):

- `fields_section_comes_first`: `db-section-fields` is drawn above the
  first `db-m2m-…` block, on an existing book and on a new book.
- `fields_chip_counts_changed_fields`: none when clean; "1 edited" after
  one edit; none on the create form.
- `changed_reference_shows_old_and_new`: pick another author → was and
  now parts with the right texts; Clear on the nullable `publisher_id`
  (book 1's is set) → now reads "Not set"; Escape → the link is back.
- `stage_tags_sit_with_the_label`: tick a genre (Will be added), untick
  Fiction (Will be removed), edit Tomas Okafor's role (Link edited); each
  tag is inside the row's label cell.
- `undo_tooltips_name_the_change`: the three tooltips.
- `edited_link_field_shows_was`: role changed on the linked contributor
  → its line reads `text::was_value(..)` of the stored role as
  `draft::stored_text` shows it (the allowed value's label); a new
  contributor added → no "Was".
- `off_page_group_heading_and_place`: stage a change, page or search it
  off; the heading reads `off_page_heading(1)` and sits above the
  toolbar.
- `checklist_chip_matches_counts`: chip texts per relation; none when
  clean.
- `tab_order_through_a_staged_row_is_unchanged`.
- In `fm-ui`'s `widgets/tests.rs`: `Tag::strong` draws its label in
  `text` (and an unstrong tag in `text_muted`); the icon-names test lists
  `minus` and `pencil`.

Run: `cargo test -p filemanager tools::dbmanager::view`,
`cargo test -p fm-ui`, then `cargo test --workspace`.

## States covered

Fields: read, edit (chip), create. Reference: link, not set, dangling,
changed (old label / old not set / old missing → new label / not set),
create. Checklist: loading, empty, no match, error, read-only, page,
staged add / remove / update, off-page group, conflict; header with and
without chip. Link field: was, hint, counter.

## Out of scope

- "Was: …" under ordinary (non-reference) object fields: the human
  decided against it (2026-12-03).
- The Linked objects section, hiding empty relations, Add link to…, the
  save bar's summary and jump links, focusable headings: task U16.
- Any model, draft or copy change (M21's), `DESIGN.md` (the
  ui-designer's, after U16), new screenshot scenarios (decided at U14's
  critique).
