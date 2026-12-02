# U4 — Database Manager: the object sheet, read view

Status: done (archived). Previous status: approved (2026-11-21) (rewritten 2026-11-21 for GPUI; the React version is in git history). Landed as 5e8e247, reviewed 2026-12-02 with findings; the next run does only the section "Review follow-up" below, after gpui-migration M12h lands.
Project: dbmanager (GPUI: gpui-migration)   Depends on: U3 (landed), gpui-migration M12a (landed), gpui-migration M12f (landed: the copy in `tools/dbmanager/text.rs`); the follow-up also on gpui-migration M12h

## Review follow-up (2026-12-02)

**The next run does only this section.** It runs after gpui-migration
M12h, which adds the following to `text.rs` and the model:

- `text::KEY_TAG` ("Key"), `text::SET_WHEN_CREATED_TAG` ("Set when
  created") and `text::refby_title(table, via, count)` ("Books · via
  Author · 2", with "none" for a count of 0);
- `text::HintParts<'a>` (`help`, `min`, `max`, `max_length`,
  `duration_unit`, `leave_empty`), `HintParts::read(field, editable_table)`
  and `text::hint_line(&HintParts) -> Option<String>`. `read` applies the
  rules `values.rs`'s `hint` applies today: "Leave empty for not set" only
  on editable, nullable, non-reference fields that are not bool or blob,
  in an editable table; `duration_unit` is `None`, so the read view shows
  no duration unit;
- `text::problem_line(problem, kind, raw, other_fields)`: the problem
  sentence, plus " Other fields can still be saved." when `other_fields`;
- `RefList::error: Option<ViewError>` (a Referenced-by read failure no
  longer sets the model-wide `error()`), and
  `DbmanagerModel::retry_referenced_by(relation, cx)`, which reads the
  failed page again and keeps the rows already loaded.

The rule behind items 1–3: copy comes only from `text.rs`, and the view
never joins copy. Every displayed string is one `text.rs` constant or one
`text.rs` function result, drawn as it is.

1. **Tag words and the title.** In `view/values.rs`, delete the local
   `KEY_TAG`, `SET_WHEN_CREATED_TAG` and `refby_title` (and the module
   doc's "gap" sentence about them). Their users take the `text::` items.
2. **Hint line.** Delete `hint` from `view/values.rs`. `field_data` sets
   `hint: text::hint_line(&text::HintParts::read(f, editable_table))`.
   This replaces this plan's layout wording "fragments joined ' · '": the
   joining is `text.rs`'s.
3. **Problem line.** `field_data` sets the problem with
   `text::problem_line(p, f.kind, &raw, first && editable_table)`, where
   `first` is still taken from `first_problem` with `std::mem::take`. It
   no longer pushes onto the string.
4. **Referenced-by error.** `RefData::error` is
   `list.and_then(|l| l.error.as_ref()).map(ViewError::copy)`, and no
   longer reads `model.error()`. In `view/referenced_by.rs`:
   - the error line and its **Try again** show when the error is set and
     the entry is not loading;
   - **Try again** calls `retry_referenced_by(relation)`, not
     `open_referenced_by`;
   - **Show N more** is hidden while the error is set, because Try again
     replaces it;
   - rows already loaded stay listed above the error;
   - focus stays where it was, and Try again is Tab reachable and labelled
     by its text.

   If M12h marked a view test `#[ignore]` for this, re-enable it against
   the new source.

Tests (`tools/dbmanager/view/tests.rs`):

- `sheet_tags_use_text`: the Key and Set-when-created tags show
  `text::KEY_TAG` and `text::SET_WHEN_CREATED_TAG`, and a relation's title
  equals `text::refby_title(..)` for its count.
- `hint_line_from_text`: every field's `FieldData::hint` equals
  `text::hint_line(&HintParts::read(..))`. The book's `pages` still gives
  "1 to 10000 · Leave empty for not set", and its duration field's hint
  has no unit.
- `refby_error_shows_try_again`: make an open entry's read fail, for
  example by opening an author and then dropping or renaming the `book`
  table with `host.env.exec` before opening the disclosure. The entry
  shows the `RefList::error` copy and Try again, and no Show more. Restore
  the table, click Try again, and the rows appear.
- `model_error_is_not_a_refby_error`: a model-wide error (for example a
  failed object read or save) while an entry is open and empty-or-loaded
  shows no error inside Referenced by.
- The existing U4 tests (`book_sheet_renders_kinds`,
  `problem_line_first_has_other_fields_sentence`,
  `zero_count_relation_is_text`,
  `referenced_by_closed_until_opened_and_shows_more`, and the rest) pass
  unchanged.

Files: edit `tools/dbmanager/view/{values.rs,referenced_by.rs,tests.rs}`
only. Do not touch the model, `text.rs`, other tools, `crates/` or
`docs/plans/`. A missing model or copy need is a gap to report, not to
fill.

Acceptance: these tests and the existing U3 and U4 tests pass;
`view/values.rs` defines no copy constant and calls no `format!`, `join`
or `push_str` on copy; no colour literal outside `theme`; fmt; clippy
pedantic `-D warnings`; `cargo test --workspace`.

## Goal

Render an opened object's sheet read-only: the header (eyebrow, label,
tags, read-only reason), the property sheet of typed values with hints and
stored-value problems, references as followable links, pickable objects
read-only, and the "Referenced by" disclosures.

## Context

FileManager (Windows 11, GPUI + gpui-component). The Database Manager shows
an object as a form: every field labelled by its display name, references
shown as the referenced object's **label** (never a bare id) and followable,
the object's neighbourhood (what it points to, what points to it) on one
sheet. Read-only is the **marked** exception: a read-only value is shown on
`surface_sunken` with no border at full text strength, still focusable and
selectable, with a lock tag saying why; never the disabled look.

Rules: views render `DbmanagerModel`; copy from `text.rs`; no filesystem
access; every control keyboard reachable and labelled (visible label or
tooltip).

### Model (M12a)

```rust
impl DbmanagerModel {
    pub fn object(&self) -> Option<&ObjectLoad>;        // Loaded(ObjectView): label, version, values (FieldValue: value, problem), referenced_by counts
    pub fn place(&self) -> &Place;
    pub fn follow(&mut self, fk_field: &str, cx);       // pushes the referenced object's place
    pub fn referenced_by(&self, relation: &str) -> Option<&RefList>;   // items, total, loading, error
    pub fn open_referenced_by(&mut self, relation: &str, cx);  pub fn show_more_referenced_by(&mut self, relation: &str, cx);
    pub fn open_object(&mut self, table: &str, key: ObjectKey, cx);
    pub fn snapshot(&self) -> Option<&DbmanagerSnapshot>; // tables (TableView with fields: FieldView, reverse relations)
}
```

`FieldView`: `name`, `display_name`, `kind` (integer, real, text,
duration, bool, blob, other), `rule` (bounds, allowed values, max length,
multiline, unit, pattern help), `mode` (editable, read-only, create-only,
never), `nullable`, `is_key`, `foreign_key: Option<ForeignKeyView>`
(`table`, `table_display_name`), `help`. `ReverseRelationView`: `table`,
`via` display, count from the object. Copy in `text.rs`: hint fragments
(bounds "1 to 10000", "at least 0", "up to 200 characters", durations
"1m to 100h", the unit, "Leave empty for not set"), "Not set", "Missing
object", "{n} bytes", problem lines (`wrongType`, `notBool`, `outOfBounds`,
`danglingReference`) with "Other fields can still be saved." on the first
only, tag words, "This is a lookup table: its objects can be picked, but
not changed here.", the read-only reasons, "Books · via Author · 2",
"none", "Show 25 more".

Focus hints: `take_focus_hint()` (R5) or a changed `focus_hint()`:
`SheetHeading` focuses the h2. **The `SheetHeading` handle moves to the heading
(U3 review, 2026-11-29).** In U3's shell, the view's `sheet_focus` handle
(the one `apply_pane_hint` focuses for `SheetHeading`, and an F6 region) is
on the breadcrumb, because there was no heading yet. This task puts
`track_focus(&sheet_focus)` on the sheet's real h2 (the object's label, or
"New <object>"), and takes it off the breadcrumb. The breadcrumb's crumbs
stay focusable as links.

Test: `sheet_heading_hint_focuses_h2`. Adjust U3's `f6_cycles_regions` if
its sheet stop moves.

### Widgets and tokens

`text_input(..).read_only(true)` (and `.multiline` for long text),
`checkbox` (disabled-looking is wrong here: render read-only booleans as a
checkbox that does not toggle, plus the word), `tag` (Read-only + `lock`,
Key, Set when created), `button` (quiet link style), `Disclosure`,
`icon(ArrowRight|AlertTriangle)`, `text::*`. Tokens: `surface`,
`surface_sunken`, `border`, `text`, `text_muted`, `warn`, `danger`,
`accent`.

### Layout (the sheet pane, under U3's location bar; 8 px gaps)

1. **Header**: eyebrow (13 px muted) = table display name; h2 (20 px 600) =
   the label, focusable; tags: **Read-only** (lock) when the table or
   database is read-only, with the one-line reason under the title (13 px
   muted), **Lookup table** for pickable tables (reason line above).
   (Delete… is U11's.)
2. **Property sheet**: one row per field, 8 px apart. Two columns (label
   176 px | value) when the sheet is ≥ 576 px wide, stacked below. Label:
   14 px 600, then tags (**Read-only** with lock only when the table is
   editable and this field is not; **Key** muted on key fields; **Set when
   created** on create-only fields). Value by kind: text/integer/real/
   duration → a read-only input (`surface_sunken`, no border, mono for
   integer and real with tabular figures; multiline text a read-only
   multi-line input); bool → the checkbox state and word; blob → "{n}
   bytes"; null → "Not set" muted; FK → the **reference link**: a quiet
   button showing the label underlined in `text` with an `arrow-right`
   icon, tooltip "Open <label> in <table>" → `follow(field)`; dangling →
   the stored value mono + "Missing object". Hint line 13 px muted
   (one `text::hint_line` result; the view joins nothing, see "Review follow-up"). Problem line: `alert-triangle` in `warn`, text
   in `text`.
3. **Referenced by**: one `Disclosure` per reverse relation ("Books · via
   Author · 2"); count 0 renders as plain muted text ending "none"; opening
   → `open_referenced_by`; inside: links (each a reference-style button →
   `open_object`), "Loading…", an error + **Try again**, and **Show 25
   more** while more remain. Closed by default.

Pickable objects: everything read-only, no save bar, no Delete; Referenced
by read-only.

Debug selectors: `db-sheet-title`, `db-field-<name>`, `db-follow-<name>`,
`db-refby-<relation>`, `db-refby-more-<relation>`.

**Object load failed (from the M12a review, 2026-11-26).** The model's
`ObjectLoad` has three outcomes besides `Loading`: `Loaded`, `Gone` (the
object no longer exists: the "no longer exists" state) and `Failed` (the
read failed: busy, schema changed, I/O). `Failed` needs its own view state:
an error banner with the error's message and the detail as Details, plus
**Try again** when the model offers a retry. Keep it visually and in copy
separate from `Gone`. Test: `object_load_failed_shows_banner_not_gone`.

**Hosting rules (after the U3 and U4 reviews, 2026-11-23).**

- **Sizing.** The chrome hosts the tool view in a `flex_1` / `min_h_0`
  column and cannot style it. So this task's root view is `size_full`, adds
  its own padding (16 px vertical, 24 px horizontal: `SPACE_4` / `SPACE_5`
  from `theme::tokens`), and handles its own scrolling (an
  `overflow_y_scroll` region inside the root, not the root's parent).
- **Confirmations.** If this view shows a confirmation, call `sync_confirm`
  only from a model observer (`cx.observe(&model, …)`), never inside
  `render`. Opening or closing a dialog during render re-enters the window.

**Scenario tags (planner rule, 2026-11-22, after M4).** The screenshot
harness resolves `Step::Click` and `Scenario::clip` only by `.tag("<name>")`
names (`apps/filemanager/src/app/probe.rs`); GPUI's debug selectors cannot be
read outside `VisualTestContext`, so they do not work in the harness. Every
element a scenario clicks or clips therefore carries `.tag("<name>")` as the
**outermost (last) call of its builder chain**, using the names this plan
lists (where this plan says "debug selector", read "tag"). If a
`VisualTestContext` view test also clicks the element, add
`.debug_selector(..)` with the same name as well.

## Files

Create: `tools/dbmanager/view/{sheet_header.rs,field_row.rs,values.rs,reference.rs,referenced_by.rs}`.
Edit: `tools/dbmanager/view/{sheet.rs,mod.rs,tests.rs}`.
Do not touch: model, draft, text, fixtures, other tools, `crates/`,
`docs/plans/`.

## Skill

None here; U14 critiques the screenshots.

## Acceptance criteria

- Every kind renders as specified; read-only values are selectable read-only
  inputs, never faded; references show labels, never ids (except a dangling
  value).
- Keyboard: reference links, Referenced by disclosures, their links and
  Show more are Tab reachable and operable; read-only inputs are focusable.
- Labels/tooltips everywhere; no colour literal outside `theme`.
- fmt; clippy pedantic `-D warnings`; `cargo test --workspace`.

## Tests proving completion

`tools/dbmanager/view/tests.rs` (`#[gpui::test]`, fixture over the example
schema): `book_sheet_renders_kinds` (The Quiet Harbour: Author link, Format, In print,
Audiobook length `7h30m`, Revision read-only),
`reference_follow_pushes_place`, `dangling_reference_shows_missing`,
`problem_line_first_has_other_fields_sentence`,
`pickable_object_is_read_only_with_reason`,
`referenced_by_closed_until_opened_and_shows_more`,
`zero_count_relation_is_text`, `layout_stacks_under_576px`.

## States covered

Read, read-only table, read-only database, pickable, problems, dangling,
null, blob, Referenced by: none, closed, loading, list, more, error.

## Out of scope

Editors (U5), saving (U6), the picker (U7), create (U8), checklists (U9),
delete (U11).
