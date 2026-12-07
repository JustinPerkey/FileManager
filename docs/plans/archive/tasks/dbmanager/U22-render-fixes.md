# U22 — Database Manager: four layout fixes found on the first Windows renders

Status: done (archived). Previous status: approved 2026-12-04 by the user (AskUserQuestion: "Approve all (Recommended)"). Written 2026-12-04 by the ui-designer,
from the `critique` of the `dbmanager-*` renders of the first green
`windows-build` run (PR #66, run 47434880369, head b8e3d1f; layout L6
step 3). Each fix removes a defect that keeps a manual image from being
committed.
Project: dbmanager   Depends on: U14, U18–U21 (landed). It may run beside
dbmanager U23 and pipeline-dbcheck U5: they edit other files (U23 edits only
`crates/fm-shoot/src/scenarios/dbmanager.rs` and
`view/config_problems.rs`; U5 edits only `tools/pipeline/view/`).

## Goal

Draw a reference value at the left of its value column. Make sure a table
name never breaks inside a word because of its Read-only tag. Stop the
shortcuts help's keys from covering the action column. Make the conflict
panel's message wrap inside the panel.

## Context

### The brief that shapes this task

FileManager is a dense, quiet desktop tool ("The Packing List"). The
Database Manager's object sheet is a form: label (176 px) | value, every
value starting at the same left edge. Text the user must read wraps; it is
never clipped or drawn over other text (`DESIGN.md`, Do's: "wrap, never
truncate, messages the user must read in full"). These four defects were
found on real Windows renders at 1366×800; each is a layout bug, not a
design change. No token, colour, copy, key or Tab stop changes.

### B1 — the reference value is centred, not left-aligned

Seen in `dbmanager-object` and every sheet image. "Lindqvist, Ada ->" (the
Author field) and "Northwind Press ->" (Publisher) are drawn centred in
the space between the value column's left edge (x = 896 in the 1366 px
window) and the Change… button. Every other value starts at x = 896. A
read-only reference with no Change… ("author #1 ->" in
`dbmanager-readonly-config`) is centred in the whole value column.

The cause, in `crates/filemanager/src/tools/dbmanager/view/`:
- `reference.rs`: `reference_link` is an `FmButton` (quiet, trailing
  `ArrowRight`), and `underlined(link)` wraps it in a plain `div()`;
- `field_row.rs`, `fn value`, arm `Value::Reference` (about line 321):
  the link goes into the value cell as is;
- `picker.rs`, `reference_control`: `shown` goes into a
  `div().flex_1().min_w_0()` when `spec.wide`.

The button stretches to the width of its block parent, and gpui-component's
`Button` centres its content. `link_fields.rs`, `fn reference` (about line
672), puts the same link in a `div().w(px(CONTROL_WIDTH))`, so a link field's
reference is likely centred in that box too. `referenced_by.rs` puts its
links in a `v_flex().items_start()`, so they are already left-aligned: keep
them so.

Required: the link is as wide as its content (label and arrow; capped by
the cell, where `.shrink()` already applies in link fields) and starts at
the cell's left edge. Change… and Clear stay at the right, where they are
today. The underline stays under the label only. Fix it once, in
`reference.rs` (`underlined` or `reference_link`'s wrapper), so all three
callers get it. Do not fix it per call site.

### B2 — a table name breaks mid-word beside its Read-only tag

Seen in `dbmanager-diagnostics` and `dbmanager-readonly-config`: "publishe /
r" and "contributio / n". In the 192 px Tables pane, a read-only row is
the current dot, then the label, then `tag(text::READ_ONLY, None)` on the
same line. That leaves the label about 56 px, so GPUI wraps the word by
characters.

The decision: **the tag goes under the name**, as the sheet's field labels
already do with their tags (`field_row.rs`). A read-only row is two lines:
- the name, with the full label width (the dot stays before it);
- the Read-only tag under it, aligned with the name's left edge.

A row with no tag keeps its single line. The name still wraps at word
boundaries when a multi-word label is long (`whitespace_normal`, as
today).

This is in `table_nav.rs`, `fn table_nav`, the `row` builder (about lines
52–100): today `.when(item.read_only, |d| d.child(tag(…)))` is a third
child of the `h_flex` row. Move it into a `v_flex` with the label. Keep the
row's id, role, aria label, tooltip, click, focus ring, current fill and
the `db-table-{name}` selector and tag as they are. Add these debug
selectors:
- `db-table-label-{name}` on the label element;
- `db-table-tag-{name}` on the tag's wrapper.

The two-pane layout's table disclosure draws the same list, so it gets the
fix too.

### B3 — the shortcuts help's keys cover the action column

Seen in `dbmanager-shortcuts`. The row "Up or Down or Home or End" (from
the dbmanager rows in `tools/dbmanager/text.rs`, unchanged) draws its last
key cap "End" over the start of "Move in the table list…".

The widget is fm-ui's `crates/fm-ui/src/widgets/shortcuts_help.rs`
(`ShortcutsHelp`), with the key caps from `widgets/kbd.rs` (`Alternatives`,
`Chord`, `kbd`). The table is a 3-column grid
(`grid_cols_max_content(3)`, `gap_x(SPACE_3)`) inside a popover capped at
`MAX_WIDTH` 576 px. The keys cell is `flex_none().whitespace_nowrap()`,
and `Alternatives` renders as one `flex_none` row. When the three
max-content columns together are wider than 576 px less the padding, the
keys content overflows its column.

The decision:
- The popover keeps its 576 px cap.
- A row's alternatives **wrap onto further lines after an "or"** when they
  do not fit. A chord ("Ctrl + O") never breaks across lines, and "or"
  stays at the end of the line it ends (or the start of the next; pick one
  and use it everywhere).
- The keys column is at least as wide as the widest single chord.
- The action column starts after the keys column, as today, and wraps.
- No key cap is ever drawn over the action or "active when" text.

The same widget serves the Tar Packager's help, which must not change
visually beyond wrapping where it would otherwise overflow. Its rows fit
today, so it should not change at all.

Update `DESIGN.md`, section "Shortcuts help and keys", bullet **Keys.**:
append "In the help table, a row's alternatives wrap after an "or" when
they do not fit; a chord never breaks across lines." Change nothing else
in `DESIGN.md`. Also fix the code comment "Keys never wrap; the action
wraps." in `shortcuts_help.rs` to match.

### B4 — the conflict panel's message runs past the panel

Seen in `dbmanager-conflict`: "…changed by another program after you opened
it. Nothing was saved." runs past the panel's right border at 1366 px.

In `conflict.rs`, `fn conflict_panel`, the first child is an
`h_flex().items_start()` holding the warn icon and `body(message)`. The
text element is a flex item with no `min_w_0`/`flex_1`, so it does not
shrink and does not wrap. The message must wrap inside the panel, with the
icon staying top-aligned beside its first line. The field rows ("Yours: …",
"Now: …") must also stay inside the panel with a long value; check them
with the same test.

Add the debug selector `db-conflict-message` on the message's wrapper.

### The model and copy API (read only, unchanged)

- `crates/filemanager/src/tools/dbmanager/model.rs`: `follow(column)`,
  `conflict()`, `table_view(..)`. This task calls nothing new.
- `crates/filemanager/src/tools/dbmanager/text.rs`: `READ_ONLY`,
  `conflict_title`, the `*_KEYS` and `SHORTCUTS` rows. No copy changes. If
  a fix seems to need a model or text change, stop and report it as a
  request to the planner. None is expected.
- `fm_ui::widgets`: `tag`, `kbd`, `alternatives`, `button`, `FmButton`
  (`.shrink()`), `ShortcutsHelp`. The tokens used are `SPACE_1…4`,
  `RADIUS`, `FONT_SIZE_*` (by name from
  `crates/fm-ui/src/theme/tokens.rs`); no new token.

### Rules that bind it

- No new Tab stop, key, tooltip or label. Every control keeps its label and
  tooltip; the every-control tooltip tests (`view/tests/tooltips_frame.rs`,
  `view/tests/tooltips_sheet.rs`) pass unedited.
- Colours from `theme::palette` only; sizes from the tokens; fixed
  dimensions as named constants beside their component.
- `cargo fmt` clean; clippy `pedantic` with `-D warnings` (both clippy runs
  below).
- The code wins over `CLAUDE.md` where they differ for these views.

## Files

Edit:
- `crates/filemanager/src/tools/dbmanager/view/reference.rs`: B1.
- `crates/filemanager/src/tools/dbmanager/view/field_row.rs`,
  `link_fields.rs`, `picker.rs`: only if B1's fix in `reference.rs` needs
  a matching change at a call site, for example dropping a wrapper that
  stretches.
- `crates/filemanager/src/tools/dbmanager/view/table_nav.rs`: B2.
- `crates/filemanager/src/tools/dbmanager/view/conflict.rs`: B4.
- `crates/fm-ui/src/widgets/shortcuts_help.rs`, `crates/fm-ui/src/widgets/kbd.rs`:
  B3.
- `crates/fm-ui/src/widgets/tests.rs`: B3's test.
- `crates/filemanager/src/tools/dbmanager/view/tests/render_fixes.rs` (new),
  with one `mod render_fixes;` line added to `view/tests.rs`: B1, B2 and
  B4's tests.
- `DESIGN.md`: the one sentence under B3.

Do not touch: any `model.rs`, `text.rs`, `fixtures.rs` or backend file,
`crates/fm-shoot/` (U23), `view/config_problems.rs` (U23),
`tools/pipeline/` (pipeline-dbcheck U5), `crates/fm-ui/src/text.rs`,
`probe.rs`.

## Skill

`/impeccable critique` only, and only if you can run the harness on
Windows (`cargo run -p fm-shoot --bin filemanager-shoot -- --out shots
--only dbmanager-object,dbmanager-diagnostics,dbmanager-shortcuts,dbmanager-conflict`).
Load the context first (`impeccable context`) and extend the established
world (`DESIGN.md`); do not run `shape`. The craft floor applies to the
edits. If you cannot render on Windows, say so in the hand-off: the next
`windows-build` run supplies the renders, and the ui-designer critiques
them.

## Acceptance criteria

1. **B1.** On "The Quiet Harbour" (`DbmanagerFixture::Loaded`, table
   `book`), the follow link `db-follow-author_id` starts at the left edge
   of its value cell `db-field-value-author_id` (within 1 px). It is
   narrower than half that cell. The same holds for
   `db-follow-publisher_id`. With `DbmanagerFixture::ReadonlyConfig` (no
   Change… button), `db-follow-author_id` also starts at its cell's left
   edge. Change… (`db-change-author_id`) still ends at the cell's right
   edge (within 1 px).
2. **B1, link fields.** A link field's reference link (the `…-follow` tag
   in `link_fields.rs`) starts at the left of its `CONTROL_WIDTH` box.
3. **B2.** With `DbmanagerFixture::ReadonlyConfig`, for every table row:
   - `db-table-tag-{name}`'s top is at or below `db-table-label-{name}`'s
     bottom, and their left edges are equal (within 1 px);
   - the label's right edge is the row's content right edge (it has the
     row's full width, not the width left beside a tag).

   With `DbmanagerFixture::Loaded` (no read-only table), no
   `db-table-tag-*` is drawn, and a row's height equals what it is today:
   one line plus the row padding.
4. **B3.** In fm-ui's test host (760 px, right-aligned help), for a row with
   keys `[["Up"],["Down"],["Home"],["End"]]` and a long action, plus a
   second row with `[["Ctrl","Shift","Alt","D"]]`:
   - every row's last key cap (`help-last-key-{i}`) ends at or before its
     action cell (`help-action-{i}`) begins;
   - every key cap lies inside the popover (`help-popover`);
   - the popover is at most 576 px wide;
   - `shortcuts_columns_align` and the other shortcuts tests pass
     unedited.
5. **B4.** With `DbmanagerFixture::Loaded` and the conflict made as in
   `conflict_panel_reapply_and_discard` (`view/tests.rs`, about line 2174),
   at window widths 1366 and 1000:
   - `db-conflict-message`'s right edge is at or before `db-conflict`'s
     right edge less its 12 px padding, and the message is taller than one
     line at 1000;
   - each `db-conflict-{column}` row lies inside `db-conflict`.
6. Keyboard and labels: no Tab order, label or tooltip changes. The table
   list keeps Up, Down, Home, End and Enter (its existing key tests pass);
   the reference links keep their Tab stop and tooltip.
7. `cargo fmt --all --check`,
   `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
   `cargo clippy -p fm-shoot --all-targets -- -D warnings` and
   `cargo test --workspace` pass.

## Tests proving completion

Headless layout tests. The test text system gives every glyph the same
advance, so overflow and wrapping show in bounds.

In `crates/filemanager/src/tools/dbmanager/view/tests/render_fixes.rs`
(helpers from `view/tests.rs`: `started`, `open_labelled`, `idle`, `has`,
`bounds`, `click`, `type_into`, `open_book_via`; `vcx.simulate_resize`):
- `reference_link_starts_at_its_value_cell` (criterion 1, both fixtures);
- `link_field_reference_starts_left` (criterion 2; build the link field as
  the existing `view/tests/link_fields.rs` tests do);
- `read_only_tag_sits_under_the_table_name` and
  `table_rows_without_a_tag_stay_one_line` (criterion 3);
- `conflict_message_wraps_inside_the_panel` (criterion 5).

In `crates/fm-ui/src/widgets/tests.rs`:
- `shortcuts_alternatives_wrap_and_never_cover_the_action` (criterion 4).

Each new test must fail on today's code. Check that before the fix.

Command: `cargo test -p filemanager dbmanager::view` and
`cargo test -p fm-ui shortcuts` while iterating, then `cargo test
--workspace`.

## States covered

- Success: a loaded sheet with references (B1), the table list with and
  without read-only tables (B2), the open shortcuts help (B3).
- Error: the conflict panel (B4); the fail-closed config with everything
  read-only (B1, B2).
- Loading and empty: unchanged, with no new state.

## Out of scope

- Any copy (for example "Choose an object from the list, or create one
  with New", or "(via author_id)" in the delete dialog): those are
  follow-ups for the planner.
- Scenario changes (U23), the Pipeline (pipeline-dbcheck U5), and the
  manual images (layout L6).
