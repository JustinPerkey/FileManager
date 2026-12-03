# U15 — Database Manager: sheet sections and visible changes

Status: proposed (2026-12-03, ui-designer)
Project: dbmanager (GPUI: gpui-migration)   Depends on: layout L3 (landed: the app is `crates/filemanager`, the shared UI (theme, widgets, probe, `fm_ui::text`) is `crates/fm-ui`, the harness is `crates/fm-shoot`), **U12 (must have landed: it edits `view/checklist.rs`, `link_fields.rs`, `picker.rs` and `values.rs`)**, **the backend copy-and-counts task** (the planner numbers it, after dbmanager M20; it supplies everything under "Model and copy" marked *(backend task)*). Stop and report if either is missing.

**`CLAUDE.md` is behind the code here, on purpose.** Its Status still says
the Database Manager's views are read-only, and its `view/` list lacks
several files. That drift is accepted until gpui-migration M13. Where
`CLAUDE.md` and the code disagree about these views, the code is right; do
not edit `CLAUDE.md`.

## Goal

Make the object sheet's sections (Fields, each many-to-many checklist,
Referenced by) unmistakably separate, and make every pending change on it
say what it is and where it is: old → new references, add / remove / edit
stage tags with icons, "Was: …" on edited link fields, per-section change
chips and a save bar whose section names are jump links to the sections.

## Context

### Why (the human's words, and what the code does)

The human: "That database manager foreign key linking is a little
difficult to tell what exactly is changing. Make sure that there is a
clear differentiation for sections."

Today (`view/sheet.rs`): the fields, each checklist and Referenced by are
siblings 16 px apart with no rule between them; the fields have no
heading; a checklist's ruled rows start straight under the last field row.
A changed reference shows only its new label (the old one is gone). The
stage tags (Will be added, Will be removed, Edited) are identical muted
tags at the row's far right after the link-field editors. A staged
update's row tag "Edited" repeats the per-field "Edited". The section
counts line ignores updates. "Not saved yet" names both the create form's
status and the checklist's off-page group, and that group sits between the
toolbar and the list the toolbar controls. The save bar says "3 unsaved
changes" without saying where. Undo has no tooltip.

The human's decisions (2026-12-03, by direct answer): "Was: …" is for
references and link fields only (an ordinary changed field shows only its
Edited tag); and each section name in the save bar's summary is a jump
link that moves focus to that section's heading, adding Tab stops to the
save bar.

### The design (brief excerpt)

Operate mode inside the established world ("The Packing List",
`DESIGN.md`): flat, tonal, 1 px rules, no cards, no tinted rows, no side
stripes, status colour only on status, every state a word (and here an
icon), never colour alone. Sections are chapters of the list: a
full-width rule and a heading each. The focal moment is the change
itself.

**Section frame (all sections).**

- Order of the loaded body (existing object and create form): sheet
  header, error summary, conflict panel (all as today), then the
  sections: **Fields**, one per many-to-many relation (the order
  `checklist::read` returns), **Referenced by** (only when the table has
  reverse relations, as today).
- Each section: a full-width 1 px `border` rule on top (`border_t_1`),
  `SPACE_3` padding below the rule, then the header row, then `SPACE_3`,
  then the content. Sections sit `SPACE_5` apart (the gap of their
  container).
- Header row, `flex_wrap`, `items_center`, `SPACE_2` gaps: the title as
  `h2` (16 px 600); then a summary in `small_muted` inside `tabular`; then
  the **change chip** when the section has unsaved changes; then the
  Read-only tag (lock) when the relation is read-only (as today).
- **Change chip:** `tag(label, Some(IconName::Pencil)).strong()`. Nothing
  else on the sheet uses `.strong()`.
- **Focusable heading** (the Fields section and each checklist section;
  never Referenced by): the header row is the target of the save bar's
  jump links. It tracks a `FocusHandle` made with `tab_stop(false)` (the
  way `db-sheet-title` tracks `sheet_focus`): Tab and F6 never land on it;
  only a jump link focuses it. It has `Role::Heading` and the section
  title as its accessible name. It always carries a 2 px border,
  transparent (`gpui::transparent_black()`) until it has focus and
  `focus_ring` while it has (`.focus(|s| s.border_color(p.focus_ring))`),
  `RADIUS`, `SPACE_1` padding and an equal negative horizontal margin
  (`-SPACE_1`), so its text stays aligned with the content and focusing
  it moves nothing. From a focused heading, Tab goes to the section's
  first control (Fields: the first editor; a checklist: its first control)
  and Shift+Tab to the control before the section: element order, nothing
  to add. Handles: the Fields heading's in `DbmanagerView` (beside
  `sheet_focus`); one per relation in `Checklists`, made in `sync` with the
  search inputs and keyed by relation. Probe tags and debug selectors:
  `db-section-fields-heading`, `db-section-m2m-<relation>-heading`
  (`<relation>` is the relation's full name, as in today's
  `db-m2m-<relation>` tags: `db-section-m2m-m2m:contribution-heading`).

**Fields section.**

- Title `text::FIELDS_HEADING` ("Fields"); no summary; chip
  `text::edited_count(n)` ("1 edited") where n = fields with
  `editor.changed`, only on an existing object (never on the create form).
- Field rows as today, except the Edited tag gains `IconName::Pencil`
  (here and on link fields), and a changed reference (below).

**A changed reference (object field, existing object).**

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

**Checklist section** (`view/checklist.rs`).

- Title `section.heading`; summary `text::linked_count(linked)` ("3
  linked"); chip `text::link_changes(to_add, to_remove, to_update)` when
  it returns `Some` ("2 to add · 1 to remove · 1 edited"); Read-only tag
  as today. Read the counts from `model.link_counts(relation)`
  (`linked`, `to_add`, `to_remove`, `to_update`); `Section` carries them
  instead of (or beside) today's `counts: String`.
- Order inside the section: header, link-conflict banner (as today), the
  **off-page group** (moved up from below the toolbar), toolbar, read
  error, the list.
- The list (`db-m2m-<relation>-list`) is a ruled sheet: a 1 px `border`
  rule above the first row as well as the existing rule under every row.
  The skeleton and empty line keep their look.
- **Off-page group:** heading `text::off_page_heading(n)` (n = staged rows
  off the page; "Unsaved changes not shown below (2)"), `FONT_SIZE_SM`,
  `FontWeight::SEMIBOLD`, `text`; then its rows ruled the same way (rule
  above the first). The group keeps its selector
  `db-m2m-<relation>-not-saved` and its rows' tags
  (`db-m2m-<relation>-staged-<n>`, Undo `db-m2m-<relation>-undo-off-<n>`).
- **Row layout** (`row_frame`): the label cell (`flex_1`, at least
  160 px) holds the checkbox with its label (or the plain label, read
  only), then, `SPACE_2` after it, the **stage tag**:
  - `LinkStage::Add` → `tag(text::LINK_WILL_BE_ADDED, Some(IconName::Plus))`;
  - `LinkStage::Remove` → `tag(text::LINK_WILL_BE_REMOVED, Some(IconName::Minus))`,
    the label struck through as today (the checkbox's own label included);
  - `LinkStage::Update` → `tag(text::LINK_EDITED, Some(IconName::Pencil))`
    (the backend task makes it read "Link edited").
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

**Referenced by** (`view/referenced_by.rs`): wrapped in the section frame
(title `text::REFERENCED_BY`, no summary, never a chip); directly under
the header, `text::REFERENCED_BY_NOTE` in `small_muted`. Disclosures as
today.

**Save bar** (`view/save_bar.rs`).

- `SaveBarData` gains `parts: Vec<SavePart>`, `SavePart { section:
  SectionKey, name: String, count: usize }` with `SectionKey::{Fields,
  Relation(String)}` (view-local types): `(Fields, text::FIELDS_HEADING,
  changed fields)` then, per relation in sheet order, `(Relation(name),
  M2mView.heading, to_add + to_remove + to_update)`, keeping only non-zero
  parts; empty on the create form.
- `status()` (the status element's accessible name, and the whole text
  when there are no jump links) for an unblocked, not saving, dirty,
  existing object is `text::unsaved_summary(count, &pairs)` ("3 unsaved
  changes · Fields 1 · Genres 2"), pairs being the parts' `(name, count)`.
  Clean, blocked, saving and the create form are as today.
- **Visible status, dirty existing object, not blocked, not saving:** a
  wrapping `h_flex` (`flex_wrap`, `items_center`, `SPACE_1` gaps,
  `min_w_0`) inside `db-save-status`: `tabular(body(text::unsaved_count(count)))`,
  then per part a `muted(text::SAVE_BAR_SEPARATOR)` ("·") and the part's
  **jump link**. It reads "3 unsaved changes · Fields 1 · Genres 2". Every
  other state keeps today's single text.
- **Jump link:** `button(id, text::section_changes(&name, count)).quiet().shrink()`,
  `.tooltip(text::go_to_section_tooltip(&name, count))` ("Go to Genres (2
  unsaved changes)"), `.track_focus(handle)` (one handle per part, kept in
  the view keyed by `SectionKey`), id, debug selector and probe tag
  `db-save-jump-fields` or `db-save-jump-m2m-<relation>`. Quiet is the
  house control for "move focus to a place on this sheet" (the error
  summary's items are quiet buttons too). A label too long for the bar
  ends in an ellipsis (`.shrink()`); the tooltip has the whole name. No
  shortcut.
- **Tab order in the bar:** the jump links left to right (sheet order),
  then Discard changes, then Save; Shift+Tab reverses. These are the only
  new Tab stops of this task.
- **Activation** (click, Enter, Space), a `DbmanagerView` method
  (`jump_to_section(&SectionKey, window, cx)`):
  1. scroll the sheet's scroll area (`db-sheet-scroll` in
     `view/workspace.rs`) so the section's top rule is at its top edge, or
     as far as the scroll range allows (the last sections stop when the
     sheet's end is reached). It scrolls the same way whether or not the
     section was already in view, so a jump always lands in the same
     place. No animation. Suggested route: a `ScrollHandle` in the view
     tracked on `db-sheet-scroll` (`.track_scroll(..)`), and a
     `gpui::ScrollAnchor::for_handle(..)` per jumpable section set on its
     frame with `.anchor_scroll(Some(..))`; `anchor.scroll_to(window, cx)`
     scrolls on the next frame. Any route that meets the tests is fine.
  2. focus the section's heading (above). Focus stays in the sheet.
- **A focused jump link that disappears** (its section became clean, a
  save started, the bar became blocked, the sheet reloaded) hands focus to
  the sheet's heading: in `render`, next to the existing Save and Discard
  changes rule, set `pending_hint = Some(FocusHint::SheetHeading)` when a
  part's handle has focus and that part is no longer drawn.
- `db-sheet-scroll` gains the probe tag `db-sheet-scroll` (and the debug
  selector of the same name) so tests can read its bounds.

**Not changed:** keys and shortcuts, the sheet's Tab order (the headings
are not Tab stops; chips, tags and notes are text), F6 regions, the
existing focus hints, every existing probe tag and debug selector, the
sheet header, location bar, error summary, conflict panel, picker popover,
delete dialog, and all model behaviour.

### Tokens (all exist in `crates/fm-ui/src/theme/tokens.rs`; none added)

Colours through `fm_ui::theme::palette(cx)`: `border` (section and list
rules, tag outline), `text` (chip, new reference value, off-page heading),
`text_muted` (old value, arrow, summaries, notes, ordinary tags, the save
bar's separators), `focus_ring` (a focused section heading's border). Spacing:
`SPACE_1` (4), `SPACE_2` (8), `SPACE_3` (12), `SPACE_5` (24). Type:
`FONT_SIZE_SM`, `FONT_SIZE_LG` (via `h2`), `FontWeight::SEMIBOLD`.
`RADIUS` (tags). No literal colour, size or gap in a view.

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
| Section frame + header row (`section(title, summary, chip, read_only, heading_focus: Option<&FocusHandle>, anchor, content)`) | `view/section.rs` (new) | view-local | with/without summary, chip, Read-only; heading focusable or not, focused |
| Fields section | `view/sheet.rs` | view-local | read, edit (chip), create (no chip) |
| Reference value | `view/field_row.rs` | view-local | link, not set, dangling, changed old → new (old: label / not set / missing), create |
| Checklist section | `view/checklist.rs` | view-local | loading, empty, no match, error, read-only, page, staged (add / remove / update tags), off-page group, conflict |
| Link-field hint line | `view/link_fields.rs` | view-local | hint, counter, was (update only) |
| Referenced by section | `view/referenced_by.rs` | view-local | none, closed, loading, list, more, error |
| Save bar status + jump links | `view/save_bar.rs` | view-local | clean, dirty (count + jump links), blocked, saving, create; a jump link: rest, hover, focus, truncated |
| `Tag::strong` | `fm-ui/src/widgets/tag.rs` | shared | normal, strong |
| `IconName::{Minus, Pencil}` | `fm-ui/src/widgets/icon.rs` (wherever `IconName` is), `assets.rs`, `assets/icons/` | shared | — |

### Model and copy (read only; `crates/filemanager/src/tools/dbmanager/`)

`model.rs`:

```rust
pub struct LinkCounts { pub linked: u64, pub to_add: usize, pub to_remove: usize,
                        pub to_update: usize /* (backend task) */ }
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
`LINK_WILL_BE_ADDED`, `LINK_WILL_BE_REMOVED`, `LINK_UNDO`, `REFERENCED_BY`,
`NO_UNSAVED_CHANGES`, `NOT_SAVED_YET`, `unsaved_count(n)`.
*(backend task)*:

- `FIELDS_HEADING` = "Fields";
- `REFERENCED_BY_NOTE` = "Objects that point to this one. Open one to change it.";
- `linked_count(u64)` → "3 linked";
- `link_changes(to_add, to_remove, to_update) -> Option<String>` → "2 to add · 1 to remove · 1 edited";
- `edited_count(usize)` → "1 edited";
- `off_page_heading(usize)` → "Unsaved changes not shown below (2)";
- `was_value(&str)` → "Was: translator";
- `undo_add_tooltip(&str)` → "Undo adding Fantasy", `undo_remove_tooltip(&str)` → "Undo removing Fantasy", `undo_edit_tooltip(&str)` → "Undo the edits to Fantasy’s link";
- `unsaved_summary(total, &[(String, usize)])` → "3 unsaved changes · Fields 1 · Genres 2";
- `SAVE_BAR_SEPARATOR` = "·" (the middle dot alone);
- `section_changes(&str, usize)` → "Fields 1", "Genres 2";
- `go_to_section_tooltip(&str, usize)` → "Go to Fields (1 unsaved change)", "Go to Genres (2 unsaved changes)";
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
  `field_row.rs`, `checklist.rs`, `link_fields.rs`, `referenced_by.rs`,
  `save_bar.rs`;
- `view/mod.rs`: the line `mod section;`; the Fields heading's focus
  handle, the jump links' handles, the sheet's `ScrollHandle` (and
  anchors, if that route), `jump_to_section`, and the lost-focus rule
  beside the Save / Discard changes one; `Handles` gains what the sheet
  and the bar need;
- `view/workspace.rs`: `db-sheet-scroll` tracks the scroll handle and
  gains its probe tag;
- `view/tests.rs`: only the line `mod sections;` (and, where existing
  tests assert a string this task changes — the save bar's dirty status,
  the off-page group's heading — update them to the new copy);
- `view/tests/checklist.rs`, `view/tests/link_fields.rs`,
  `view/tests/picker.rs`: only assertions this task's copy or layout
  changes;
- `crates/fm-ui/src/widgets/tag.rs`, `widgets/tests.rs`, the file that
  defines `IconName`, `crates/fm-ui/src/assets.rs`.

Do not touch: `model.rs`, `draft.rs`, `text.rs`, `fixtures.rs` (report a
gap), `crates/fm-shoot/` (scenario tags are unchanged), `theme/tokens.rs`
(no token changes), `DESIGN.md` (the ui-designer updates its prose after
this lands), `docs/`, `CLAUDE.md`.

## Skill

`/impeccable` is the house method; here only `critique`, and only on
Windows.

1. Load context once with the skill's `impeccable context`
   (`--target crates/filemanager/src/tools/dbmanager/view/sheet.rs`).
2. Before the first edit, read the skill's `reference/craft-floor.md`.
   Extend the established world only: no new visual direction, no token,
   no shadow, no tint, no side stripe.
3. **On Windows only:** render `dbmanager-object`, `dbmanager-m2m`,
   `dbmanager-link-fields`, `dbmanager-link-remove`,
   `dbmanager-referenced-by` (`cargo run -p fm-shoot --bin
   filemanager-shoot -- --out shots --only <names>`, and with `--dark`) and
   run `/impeccable critique` on them for: sections read as chapters, not
   cards; the strong chip is stronger than a tag and weaker than the
   `h2`; stage tags sit beside their labels and wrap cleanly; the save bar
   summary does not clip; the jump links read as clickable at rest without
   competing with Discard changes and Save; a focused section heading's
   ring is as visible as a button's. Otherwise say in the PR, under "Owed (Windows)",
   that this critique is owed to U14's critique run.

## Acceptance criteria

- Every loaded sheet (existing object, create form) draws its sections in
  the order Fields, the relations, Referenced by; each has a rule on top
  and a heading (debug selectors `db-section-fields`,
  `db-section-m2m-<relation>`, `db-section-refby`).
- Fields shows the chip "n edited" exactly when n > 0 fields are changed
  on an existing object; never on the create form.
- A reference changed by a pick shows `db-ref-was-<column>` (the stored
  label, struck) and `db-ref-now-<column>` (the picked label); after Clear,
  now is "Not set"; after Escape in the field or Discard, the plain
  followable link `db-follow-<column>` is back and neither part is drawn;
  on the create form neither part is drawn.
- A checklist's chip equals `text::link_changes(..)` of its counts and is
  absent when there are none; a read-only relation never has one.
- On a staged row the stage tag is inside the label cell (before the link
  fields and Undo) and reads Will be added / Will be removed / Link edited,
  each with its icon (plus / minus / pencil).
- Each Undo's tooltip (`fm_ui::probe::tooltip`) names its change and
  label ("Undo adding Fantasy").
- On a staged update, an edited link field's hint line shows
  "Was: <stored text>"; on an add, no "Was".
- The off-page group's heading is `text::off_page_heading(n)` and the
  group is drawn above the toolbar.
- Referenced by shows `text::REFERENCED_BY_NOTE` under its heading.
- The save bar's dirty status on an existing object is
  `text::unsaved_summary(dirty_count, parts)` and the parts sum to
  `dirty_count()`.
- The save bar of a dirty existing object (not blocked, not saving)
  shows the count, then one jump link per section with changes, in sheet
  order, each labelled `text::section_changes(..)` with the tooltip
  `text::go_to_section_tooltip(..)`; clean, blocked, saving and the create
  form show no jump link.
- Activating a jump link (Enter on it, or a click) leaves focus on that
  section's heading, which lies inside `db-sheet-scroll`'s bounds
  afterwards, also when it was scrolled out of view before; the last
  section's jump does not scroll past the sheet's end.
- **Keyboard and labels:** Tab order through the sheet is unchanged (a
  test tabs through a staged row: checkbox → link-field editors → Undo →
  Open); Tab never lands on a section heading, chip, tag or note; in the
  save bar Tab goes jump links (sheet order) → Discard changes → Save,
  and Shift+Tab back; from a focused section heading Tab reaches the
  section's first control; a focused heading shows the `focus_ring`
  border; a jump link that disappears under the focus leaves focus on the
  sheet's heading; every control keeps its visible label or tooltip; no
  state is told by colour alone (each change has a word and, for stages,
  an icon or strike-through).
- Every existing probe tag and debug selector still resolves; U14's
  scenarios are unaffected.
- `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`;
  `cargo clippy -p fm-shoot --all-targets -- -D warnings`.

## Tests proving completion

In `view/tests/sections.rs` (over the example database: "The Quiet
Harbour", book 1, author by `author_id`, Genres `m2m:book_genre` with
Fiction linked, Contributors `m2m:contribution` with Tomas Okafor linked,
link fields `role` and `position`; use the existing helpers
`open_labelled`, `tall`, `draw`, `click`, `has`):

- `sections_in_order_with_headings`: the three kinds of section selector,
  in order, on an existing book and on a new book.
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
- `checklist_chip_matches_counts` and `save_bar_names_sections`: chip and
  summary texts, and the parts' sum equals `dirty_count()`.
- `referenced_by_note`: on an author with books.
- `tab_order_through_a_staged_row_is_unchanged`, which also asserts that
  no section heading is focused at any step.
- `save_bar_jump_links`: after a field edit, a genre ticked and Tomas
  Okafor's role edited, `db-save-jump-fields`, `db-save-jump-m2m-m2m:book_genre`
  and `db-save-jump-m2m-m2m:contribution` exist in that order (left to
  right), with labels `section_changes(..)` and tooltips
  (`fm_ui::probe::tooltip`) `go_to_section_tooltip(..)`; none when clean
  and none on the create form.
- `jump_link_focuses_and_reveals_the_section` (default window size, not
  `tall`, so the Contributors section is below the fold; assert that it
  is first): focus `db-save-jump-m2m-m2m:contribution`, press Enter, draw →
  its heading handle is focused and `db-section-m2m-m2m:contribution-heading`
  lies inside `db-sheet-scroll`; then the Fields jump link with Enter →
  the Fields heading is focused and in view; then Tab → the first field
  editor has focus.
- `save_bar_tab_order`: Tab from the sheet's last control reaches the
  jump links in order, then `db-discard`, then `db-save`; Shift+Tab walks
  back.
- `vanished_jump_link_hands_focus_to_the_sheet_heading`: focus the Genres
  jump link, undo the genre's staged add through the model → the link is
  gone and `sheet_focus` has focus.
- In `fm-ui`'s `widgets/tests.rs`: `Tag::strong` draws its label in
  `text` (and an unstrong tag in `text_muted`); the icon-names test lists
  `minus` and `pencil`.

Run: `cargo test -p filemanager tools::dbmanager::view`,
`cargo test -p fm-ui`, then `cargo test --workspace`.

## States covered

Fields: read, edit (chip), create. Reference: link, not set, dangling,
changed (old label / old not set / old missing → new label / not set),
create. Checklist: loading, empty, no match, error, read-only, page,
staged add / remove / update, off-page group, conflict. Link field: was,
hint, counter. Referenced by: none, closed, loading, list, more, error.
Save bar: clean, dirty (count and jump links), blocked, saving, create;
jump link: rest, hover, focus, truncated, vanished under focus. Section
heading: not focusable (Referenced by), focusable, focused.

## Out of scope

- "Was: …" under ordinary (non-reference) object fields: the human
  decided against it (2026-12-03); an ordinary changed field shows only
  its Edited tag.
- A shortcut for the jump links, and a jump to Referenced by (it never
  holds changes).
- Any model, draft or copy change (the backend task's), `DESIGN.md`
  (the ui-designer's, after this lands), new screenshot scenarios (decided
  at U14's critique).
