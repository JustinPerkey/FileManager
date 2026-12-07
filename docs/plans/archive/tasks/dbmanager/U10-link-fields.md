# U10 — Database Manager: link-field editors

Status: done (archived). Previous status: approved (2026-11-21) (rewritten 2026-11-21 for GPUI; the React version is in git history)
Project: dbmanager (GPUI: gpui-migration)   Depends on: layout L3 (landed: the app is `crates/filemanager`, the shared UI (theme, widgets, probe, `fm_ui::text`) is `crates/fm-ui`, the harness is `crates/fm-shoot`), U9 (landed), gpui-migration M12c (landed, with `edit_link_field` taking the `EditorInput` of planner request R4), gpui-migration M12f (landed: the copy in `tools/dbmanager/text.rs`)

**Added 2026-12-03 (planner, from the U7 and U11 reviews; no change of
scope or design).**

- **`editors.rs` has changed.** U7 added an `EditorKind::Reference { .. }`
  arm (it draws nothing; references are `view/picker.rs`'s
  `reference_editor`). If you reuse the field editors for link fields
  through the same `match`, keep that arm; a link field is not offered the
  picker here (out of this task's design), so a reference-kind link field
  renders as the plain editor its `EditorKind` otherwise gives, or as
  read-only text: stop and report if the model gives one and neither fits.
- **Shared tree today.** U11 has landed; a follow-up run may be editing
  `view/picker.rs` or `view/delete.rs`. Do not edit either.
- **The save bar.** U9 hides the bar on an existing object with no editor
  and no editable relation (`view/save_bar.rs`). Link fields live on
  editable relations only, so that rule needs no change here.

- **`CLAUDE.md` is behind the code here, on purpose.** Its Status still
  says the Database Manager's views are read-only with "the editing
  controls are to come", and its `view/` list lacks `editors.rs`,
  `save_bar.rs`, `error_summary.rs`, `conflict.rs`, `leave.rs`, `picker.rs`,
  `delete.rs` and `view/tests/`. That drift is accepted until
  gpui-migration M13, which refreshes it once the views are done. Where
  `CLAUDE.md` and the code disagree about these views, the code is right;
  do not edit `CLAUDE.md` in this task.

## Goal

Show and edit the values stored on many-to-many links ("Role", "Position")
inline on linked and staged-add checklist rows, with the same editors and
validation as fields, the "Will be removed with its fields: …" line before
Save, and link errors attached to their row.

## Context

FileManager (Windows 11, GPUI + gpui-component). Some Database Manager
relations carry fields on the link itself (`M2mView.link_fields`). Editing
a linked row's field stages an **update** (tag Edited); a staged add is
prefilled from each link field's default; create-only link fields are
editable only on a staged add (else read-only "Set when linked");
required-on-create link fields are Required on an add. Unticking a link that
has fields shows, before Save, what will be lost. All of this is the
model's (gpui-migration M12c); validation is the model's.

Rules: views render and call; copy from `text.rs`; keyboard reachable and
labelled.

### Model (M12c + R4)

```rust
impl DbmanagerModel {
    pub fn edit_link_field(&mut self, relation: &str, other: &ObjectKey, field: &str, input: EditorInput, cx);
    pub fn blur_link_field(&mut self, relation: &str, other: &ObjectKey, field: &str, cx);   // its issues show
    pub fn staged_rows(&self, relation: &str) -> Vec<StagedRow>;   // other, label, stage, on_page, removal_note ("Will be removed with its fields: …")
    pub fn staged_link(&self, relation: &str, other: &ObjectKey) -> Option<&StagedLink>;
    pub fn undo_link(&mut self, relation: &str, other: &ObjectKey, cx);
}
// StagedLink (draft.rs): stage(), columns(), input(column), changed(column), issues(column),
// shown_issues(column), link_issues() (the link-level issues)
```

(Landed as written: `edit_link_field` takes the same `EditorInput` as the
field editors (`Text`, `Bool`, `Choice`). A linked row with no staged change
shows its stored link values from the page's `M2mOption`. The model has no
per-link-field revert.)
Copy (`text.rs`): field display names, "Edited", "Required", "Set when
linked", "Will be removed with its fields: Role translator, Position 1.",
"Undo", issue messages, link-level issue messages.

### Widgets and tokens

The U5 editors (`text_input`, `select`, `checkbox`), `tag`, `button`
(quiet "Undo"), `icon(XCircle)`. Tokens: `surface`, `border`, `text`,
`text_muted`, `danger`.

### Look

- On a linked or staged-add row, after the label: one compact editor per
  link field, each with its visible short label (13 px muted) before it
  and a tooltip "<Field> for <label>"; inputs 160 px wide (mono for
  numbers); they wrap under the label when the sheet is narrow.
- Tags on the field: **Edited**, **Required** (on adds), **Set when
  linked** (read-only create-only fields on existing links).
- Issues under the row (13 px, `danger`, `x-circle`), shown after blur or a
  save attempt; link-level issues on the row itself.
- Staged remove of a link with fields: a line under the row, 13 px, "Will
  be removed with its fields: …" with **Undo**.

### Keys

Link-field editors are in the Tab order after their row's checkbox; Escape
in a changed link field is a no-op (the model has no per-link-field revert).
Focus leaving a link-field editor calls `blur_link_field`.

Debug selectors: `db-link-<relation>-<n>-<field>`.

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

**Running beside another UI task (planner, 2026-12-03, at the
orchestrator's request; no change of scope or design).** U11 depends only
on U6, so it may run at the same time as one of U7, U9 or U10 (never U8:
both edit `object_list.rs`, `sheet_header.rs`, `shortcuts.rs` and
`keys.rs`), in **one shared working tree**. For that, the two runs' files
must be disjoint apart from a few named one-line registrations. This task
therefore:

- puts its tests not in `view/tests.rs` but in its own child module of it,
  `view/tests/link_fields.rs`, declared by appending one line, `mod link_fields;`, at the end of
  `view/tests.rs`. A child module sees its parent's private helpers: start
  the file with `use super::*;` and use `open`, `idle`, `click`, `press`,
  `has`, `body` and the rest as they are. Do not change anything else in
  `view/tests.rs`; a helper you need that it lacks goes in your own test
  file;
- edits `view/mod.rs` only as follows: add `mod link_fields;` (beside `mod checklist;`). No other change; the link-field editors' state lives in `checklist.rs` or `link_fields.rs`. Nothing else in `mod.rs` is
  reordered, reformatted or rewritten;
- edits every shared file (`mod.rs`, `tests.rs`) with small anchored
  string edits, never by rewriting the whole file, and formats only its own
  files (`rustfmt --edition 2021 <file>…`), not with `cargo fmt --all`;
  `cargo fmt --all --check` stays the acceptance check;
- treats a build or test failure in a file it does not own as the other
  run's work in progress: wait and re-run, never fix it;
- commits only its own paths (`git commit -m "…" -- <path>…`). If
  `mod.rs` or `tests.rs` also holds the other run's registration lines when
  you commit, say so in your report: the orchestrator decides whether the
  two runs land as one commit.

## Files

Paths are under `crates/filemanager/src/`.

Create: `tools/dbmanager/view/link_fields.rs`, `tools/dbmanager/view/tests/link_fields.rs` (this task's tests).
Edit: `tools/dbmanager/view/{checklist.rs,editors.rs}`; `view/mod.rs` and `view/tests.rs` only for the registration lines of "Running beside another UI task" above.
Do not edit (U11 may be editing them at the same time): `view/{keys.rs,shortcuts.rs,object_list.rs,sheet_header.rs,banners.rs}`; nor `view/{picker.rs,delete.rs}` (2026-12-03 note).
Do not touch: model, draft, text, fixtures, other tools, the domain crates (`crates/fm-core`,
`crates/fm-dbmanager`, …), fm-ui's non-visual modules (`platform/`,
`jobs.rs`, `probe.rs`, `path.rs`, `text.rs`), `crates/fm-shoot`,
`docs/plans/`.

## Skill

None here; U14 critiques `dbmanager-link-fields` and `-link-remove`.

## Acceptance criteria

- Editors appear on linked and staged-add rows only; prefilled defaults,
  Required, Set when linked and Edited follow the model; the removal line
  shows before Save and Undo restores the row.
- Keyboard and labels as specified; no colour literal outside `fm_ui::theme`.
- `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
  (pedantic) and `cargo clippy -p fm-shoot --all-targets -- -D warnings`
  (the harness and the app with `test-support`; it builds every view);
  `cargo test --workspace` (it runs the harness's tests too).

## Tests proving completion

`tools/dbmanager/view/tests/link_fields.rs` (a child module of `view/tests.rs`): `link_fields_on_linked_and_added_rows`,
`editing_link_field_tags_edited`, `create_only_link_field_read_only_on_existing`,
`removal_with_fields_line_and_undo`, `link_errors_attach_to_row`.

## States covered

Existing link, edited link, staged add (prefilled, required), staged
remove with data, invalid, link-level error.

## Out of scope

Delete (U11).
