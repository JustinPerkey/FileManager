# Project plan: the backlog left by the follow-ups (critique-backlog)

Status: **proposed, awaiting approval.** Written 2026-12-08 by the planner,
after the `followups` project landed in PR #70 (squash-merged to main as
aa15c37, 2026-12-08) and moved to
[`../archive/project/followups.md`](../archive/project/followups.md) (history
only). This plan carries what that project left open: the six backlog items
of the ui-designer's critique of the final renders (B1–B6), the accepted
gaps, the Windows checks never run by hand, the open questions, and the
smaller unplanned requests. Nothing runs until the human approves it.
**Updated 2026-12-08 by the planner with the user's answers
(AskUserQuestion, through the coordinator): B5 and B6 are no longer
conditional; link values in the viewing lists (Q7) and the three small copy
items are planned (M3, M4, U6, U7); H3 is decided (keep `help`); Q1 and Q6
stay backlog.** Still proposed, awaiting approval.

Slug: `critique-backlog`. Task plans: [`../tasks/critique-backlog/`](../tasks/critique-backlog/).

No `-ui.md` plan yet. The U-plans below were written by the planner at the
orchestrator's request; the design decisions they need are listed in §6 as a
handoff to the `ui-designer`, who may amend those U-plans (or write
`critique-backlog-ui.md` if an item grows into a design) before approval.

## 1. The request

From the orchestrator, 2026-12-08: archive `followups`, then plan what is
left: §8.1 B1–B6 as task plans (M for backend, model or copy work; U for
view and theme work), and §6, §7, §8 Q1 and Q6 and any other unlanded item
as listed backlog with no task plan.

The user's answers, 2026-12-08 (AskUserQuestion, relayed by the
coordinator):

1. Include all four optional items: the darker scrollbar thumb (U5, no
   longer conditional); the jump-link cut line (U4: the accepted gap is
   reopened; U4 still waits on the ui-designer's H4); link values in the
   viewing lists (new: a backend task and a UI task, with a ui-designer
   handoff H6; this answers Q7); and the small copy items (the "Choose
   another" tooltip on an unset reference, lower-case table names in copy,
   the side headings in the junction's read-only sentence), with the
   redundant `WaitIdle` of `dbmanager-referenced-by` folded into a U task
   that touches the scenarios.
2. H3 decided: keep the config's `help` line; drop only the generated range
   and length hints on values that cannot be edited.
3. Q1 and Q6 stay backlog.

## 2. Where the items came from

| Item | Source (archived, history only) | Here |
| --- | --- | --- |
| B1–B6 | `archive/project/followups.md` §8.1 (the ui-designer's critique of PR #70 at ab27cf3, `windows-build` 47959114645, 2026-12-08) | §4, §5 |
| Accepted gaps | same, §6 | §7.1 |
| Windows hand checks | same, §7 | §7.2 |
| Q1, Q6, Q7 | same, §8 | §7.3 |
| Copy requests and residuals | same, §9 "Requests to the planner", "The ui-designer's rulings" (genre residual), §10.6 (3) | §4 (D7–D9), §5 |
| Link values in viewing lists (Q7) | same, §8 Q7, §10.2 last bullet | §4 (D5, D6), §5 |

## 3. Facts from the code (main at aa15c37)

- **B4.** A listed junction's label is built in
  `crates/fm-dbmanager/src/session/read.rs` (`Reader::side_labels`) from
  `session/label.rs`: `side_part(label, value, hidden_as)` returns the side's
  label, else the side table's display name when the value is hidden, else
  `#<value>`; `join_sides` joins the two parts with `SIDE_SEPARATOR`
  (`" · "`). The same function names rows in lists (and so the picker and
  Referenced by lists), `LinkTarget`, the sheet title, the delete impact,
  and the database check's `Checker::name_row` (`session/check.rs`), whose
  forms are `{display} "{label}" (#{key})`. The whole-row fallback
  (`label::render`) is already `<display name> #<key>`. Tests that quote the
  bare form: `session/tests/labels.rs` (`junction_side_missing_shows_key`,
  `junction_empty_side_label_shows_key`, the `label = "{position}"` case),
  `session/tests/check.rs` (three places), `label.rs`'s own unit test. Docs:
  `docs/dbmanager-config.md` ("Listed many-to-many junctions" and the search
  paragraph). The app's `text.rs` and views are not involved: the label
  arrives as a string.
- **B1.** `crates/filemanager/src/tools/pipeline/view/steps.rs`, `row`: one
  wrapping `h_flex` holds the step number, the text (`flex_basis` 256 px),
  the status cell (`STATUS_WIDTH` 144 px) and the Run cell (`RUN_WIDTH`
  112 px) as four separate flex items, so at 800–811 px windows only Run
  wraps, under the step number. `view/tests.rs`
  `status_column_wraps_at_the_minimum_window` asserts today's behaviour (at
  608 px content the status stays beside the text and Run wraps under).
- **B2.** `crates/filemanager/src/tools/dbmanager/view/field_row.rs`: a
  field row's value cell draws read-only inputs (`Value::Input`, text at
  the input's inner x), references through `reference::in_value_cell`
  (pulled left by `REFERENCE_INSET` so the label's text meets the input's
  text x), and plain text at the cell's edge: `Value::NotSet`,
  `Value::Automatic` (known defaults and "Set automatically"), `Value::Label`,
  `Value::Bytes`, `Value::Missing`, the struck old value and the new label
  of `old_to_new`, and the create form's staged reference label. The
  critique measured the edge at 897 px and the input text at 905 px.
- **B3.** `view/values.rs`, `hint(f, editable_table, editor)`, builds every
  field row's hint from `text::HintParts::read(f, editable_table)`, which
  always carries the bounds (`min`, `max`, `max_length`); only "Leave empty
  for not set" is gated on editability. A field with no editor (a read-only
  table, a read-only or create-only field on an existing object) still
  shows "1 to 99" or "up to 13 characters".
- **B5.** `view/mod.rs`, `jump_to_section`: a jump link calls
  `ScrollAnchor::scroll_to`, which puts the section's top at the sheet's top
  unless the scroll limit stops it; then the sheet's top edge may cut a line.
- **Q7, link values.** A many-to-many relation's viewing group (Linked
  objects, `LinkGroup::Viewing`) opens a list read by
  `DbmanagerModel::read_linked_page` (`crates/filemanager/src/tools/dbmanager/model.rs`)
  through `m2m_options(..., linked_only: true)`. The session's
  `M2mOption` (`crates/fm-dbmanager/src/session/types.rs`) carries
  `link_values: Option<Vec<FieldValue>>` (the visible link fields, in
  link-field order), but `linked_done` maps each option to an
  `ObjectSummary { key, label }` and drops them; `RefList` (shared with the
  Referenced by lists) holds only `ObjectSummary` items. The view
  (`view/linked_objects.rs`, `LinkedData::read`) builds `(key, label)`
  pairs from `model.linked_list(relation)`. The link fields' metadata is
  `M2mView.link_fields` (`FieldView`s), and the view already formats a
  stored value for reading with `view/values.rs` `default_text`.
- **Copy items.** In `crates/filemanager/src/tools/dbmanager/text.rs`:
  `change_reference_tooltip(object_name, table)` gives "Choose another
  {name}" / "Choose another object in {table}" and is called by
  `view/values.rs` and `view/link_fields.rs` whether or not the field has
  an object (the button reads Choose… when it has none);
  `checklist_no_match(table)` lower-cases the name ("No genres match";
  with a fallback name, "No book match"); it is the only lower-casing in
  the copy. `junction_read_only(a, b)` gives "Links between {a} and {b}.
  Change them on either side, under Linked objects."; its only caller is in
  `text.rs` (the read-only reason), fed by `LinkTableView.sides`
  (`crates/fm-dbmanager/src/model/views.rs`), built from
  `LinkTable.side_names` (`model/mod.rs`, `model/resolve.rs`). The
  example's headings are `headings = { book = "Contributors", author =
  "Contributions" }`. View tests call the `text::` functions rather than
  quoting strings, so a copy change there has no view-test fallout; the
  app's `tests.rs` asserts the strings.
- **`dbmanager-referenced-by`** (`crates/fm-shoot/src/scenarios/dbmanager.rs`)
  still has a scenario-level `Step::WaitIdle` that the harness's
  fresh-frame tag wait made redundant.
- **B6.** `crates/fm-ui/src/theme/mod.rs` maps gpui-component's
  `scrollbar_thumb` to the `border` colour and `scrollbar` (the track) to
  `surface_sunken`; `scrollbar_thumb_hover` is `text_muted`. The palette has
  no step between `border` and `text_muted`.

## 4. Decisions (planner, 2026-12-08)

- **D1 (B4) A side with no label reads `<side display name> #<value>`.**
  `side_part`'s last branch becomes `format!("{display} #{value}")`, where
  `display` is the side table's display name (`model.facts(side.table)
  .display_name`, the name the hidden case already uses and the Tables list
  shows). Everything else in the label rule stays: a found, non-empty label
  wins; a hidden value shows the display name alone; a NULL side is left
  out; both NULL falls back to the junction's own `<display name> #<key>`; a
  configured `label` wins. `<value>` is the value the junction stores (as
  today), which is the side's key in every junction the app detects. The
  check report's forms do not change; only the quoted label does
  (`jj "a #1 · b #2" (#1)`). Search does not change: it still matches each
  side's own search columns, so neither `#9` nor `book #9` matches. Reason:
  the app already names a whole row `<display name> #<key>`; a bare `#1`
  beside a name does not say what it is.
- **D2 (B4) No app or view change.** The label is a string from the
  session; the app's `text.rs` is untouched. `crates/filemanager` tests that
  quote a junction label are checked, not expected to change (the example's
  sides all have labels).
- **D3 The manual is refreshed once, last** (M2), from the green
  `windows-build` run of the branch's final head, as M4 of `followups` did.
  B2, B3, B5, B6 and the link values change Database Manager images.
- **D4 B5 and B6 run** (the user, 2026-12-08). The accepted gap "a jump can
  cut a line at the sheet's top" is reopened; U4 still waits for the
  ui-designer's mechanism (H4). U5 runs on H5's confirmation.
- **D5 (Q7) The model keeps a viewing list's link values.** `RefList`
  gains `pub values: Vec<Vec<FieldValue>>`: for a many-to-many viewing
  list, index-aligned with `items` (each the item's visible link-field
  values, in `M2mView.link_fields` order, as the session returns them);
  always empty for a Referenced by list. A method
  `RefList::values_of(index) -> &[FieldValue]` returns an empty slice when
  there are none. Additive: the views compile unchanged. Reason: the
  session already reads the values in the same query; a second type for
  viewing lists would change the views' API for no gain. The values follow
  the list: a re-read replaces them, Show more appends them.
- **D6 (Q7) Copy for the values line**: `text::linked_value(name, value)`
  and `text::linked_values_line(parts)`, the parts joined with
  `HINT_SEPARATOR`; their exact form is H6's (the planner proposes
  `"{name}: {value}"`, so "Role: editor · Position: 1"). The view formats
  each value (bools, allowed-value labels, durations, references) as the
  read view does and leaves out a NULL or empty one; no line when nothing
  is left.
- **D7 Unset reference tooltip**: a new `text::choose_reference_tooltip(object_name, table)`:
  "Choose the {name}" (for example "Choose the author"), else "Choose an
  object in {table}". "the" avoids guessing "a" or "an" from a configured
  name. The views use it exactly when the button reads Choose… (the
  field has no object; the view's existing `choose` flag), and keep
  `change_reference_tooltip` otherwise.
- **D8 No lower-casing**: `checklist_no_match(table)` becomes "No objects
  in {table} match", the name as configured (the rule the copy already
  follows everywhere else, and the same words as `PICKER_NO_MATCH`, "No
  objects match"). Example: "No objects in Genres match".
- **D9 Side headings in the junction sentence**: `LinkTable` and
  `LinkTableView` gain `side_headings: [String; 2]` (the relation's
  heading on each side, in the same order as `sides`), and
  `junction_read_only(a, b, ha, hb)` reads "Links between {a} and {b}.
  Change them under {ha} in {a}, or under {hb} in {b}." Example: "Links
  between book and Authors. Change them under Contributors in book, or
  under Contributions in Authors." Names stay bare, as the copy's rule
  says; the heading is the one each side's Linked objects shows.

## 5. Task index

| Plan | Owner | Covers | Depends on | Wave |
| --- | --- | --- | --- | --- |
| [M1 — Junction labels: a side with no label reads `<side display name> #<key>`](../tasks/critique-backlog/M1-junction-side-key-labels.md) | implementer | B4 (D1, D2) | none | 1 |
| [M4 — Database Manager copy: the unset-reference tooltip, no lower-cased names, side headings in the junction sentence](../tasks/critique-backlog/M4-dbmanager-copy.md) | implementer | D7, D8, D9 (contract for U7) | none | 1 |
| [U1 — Pipeline: status and Run wrap together](../tasks/critique-backlog/U1-pipeline-row-wrap.md) (**depends on the ui-designer's ruling H1**) | ui-implementer | B1 | H1 | 1 |
| [U5 — Scrollbar thumb one step darker](../tasks/critique-backlog/U5-scrollbar-thumb.md) (**depends on H5**) | ui-implementer | B6 | H5 | 1 |
| [U2 — Database Manager: plain values start at the input-text x](../tasks/critique-backlog/U2-dbmanager-plain-value-inset.md) (**depends on H2**) | ui-implementer | B2 | H2 | 1 |
| [M3 — Database Manager: a viewing list keeps its link values](../tasks/critique-backlog/M3-linked-list-values.md) (**depends on H6** for the copy form) | implementer | D5, D6 (contract for U6) | M4 landed (both edit `text.rs` and the app's `tests.rs`), H6 | 2 |
| [U3 — Database Manager: no bound hints under values that cannot be edited](../tasks/critique-backlog/U3-dbmanager-read-only-hints.md) (H3 decided by the user) | ui-implementer | B3 | U2 landed | 2 |
| [U4 — Database Manager: a jump link never cuts a line at the sheet's top](../tasks/critique-backlog/U4-dbmanager-jump-snap.md) (**depends on H4**) | ui-implementer | B5 | U3 landed, H4 | 3 |
| [U6 — Database Manager: link values in the viewing lists](../tasks/critique-backlog/U6-linked-list-values.md) (**depends on H6**) | ui-implementer | Q7 | M3 and U4 landed, H6 | 4 |
| [U7 — Database Manager: the unset-reference tooltip in the views; `dbmanager-referenced-by` without its `WaitIdle`](../tasks/critique-backlog/U7-choose-tooltip-and-scenario.md) | ui-implementer | D7 (view half); the redundant wait | M4 and U6 landed | 5 |
| [M2 — The manual's images after the backlog](../tasks/critique-backlog/M2-manual-images.md) | implementer | D3 | every task above, and a green `windows-build` run of the branch head | 6 |

### Order and parallelism

- **Wave 1** runs in parallel; the file sets are disjoint. M1 is
  `crates/fm-dbmanager/src/session/{label,read}.rs` and its tests, and
  `docs/dbmanager-config.md`; M4 is `crates/fm-dbmanager/src/model/{mod,resolve,views}.rs`
  and its tests, the app's `tools/dbmanager/{text,tests}.rs` and
  `docs/dbmanager-e2e.md`; U1 is `crates/filemanager/src/tools/pipeline/view/`;
  U5 is `crates/fm-ui/src/theme/` and `DESIGN.md`; U2 is
  `crates/filemanager/src/tools/dbmanager/view/{field_row,reference}.rs` and
  the dbmanager view tests. M4 adds a text function and changes strings
  the view tests read through `text::`, so it leaves U2's tests green.
- **Wave 2**: U3 after U2 (both edit the field rows and `view/tests`; the
  second starts from green view tests). M3 after M4 (both edit `text.rs` and
  the app's `tests.rs`) and after H6 has fixed the copy form.
- **Wave 3**: U4 after U3 (same view tests; `view/mod.rs` and the
  section/sheet code), after H4.
- **Wave 4**: U6 after M3 (its contract: `RefList.values`, the copy) and U4
  (same view tests and `linked_objects.rs`' neighbours).
- **Wave 5**: U7 after M4 (`choose_reference_tooltip`) and U6 (the last task
  on the Database Manager's view tests). It also edits
  `crates/fm-shoot/src/scenarios/dbmanager.rs` (one step).
- **Wave 6**: M2, last, on the green `windows-build` run of the branch's
  final head (CI runs on pull requests only, so the project is one PR).
- Contract milestones come before their consumers: M3 before U6, M4 before
  U7. M1 needs no view change. Every run ends with the reviewer.

## 6. Handoff to the ui-designer

The planner cannot run the `ui-designer`. Before approval, the orchestrator
runs it on this:

- **Request**: rule on the design decisions of U1, U2, U4, U5 and U6 (B1,
  B2, B5, B6, the link values),
  amend those task plans where the ruling differs from the planner's
  proposal, and say whether any item needs `critique-backlog-ui.md`.
- **Depends on**: nothing from the backend. M1 (B4) needs no ruling and no
  view change; its result is seen only where a side has no label (not in
  the example, so not in any render).
- **Already decided (do not reopen without the planner)**: D1–D4. No model
  or copy API changes for U1–U5; U3 builds its hint from
  `text::HintParts` with struct update syntax, in the view. D5–D9 (the
  model keeps link values; the three copy changes, which the designer may
  comment on but which are not blocked on it). H3 (decided by the user).
- **H1 (B1, U1)**: the planner proposes **one cluster**: the status cell and
  the Run cell in one non-wrapping group that wraps as a unit, so at narrow
  widths both go under the text, starting at the row's left edge. The
  alternative is to indent a wrapped Run to the text column. Rule which,
  and whether the wrapped cluster also indents to the text column.
- **H2 (B2, U2)**: the planner proposes that **every plain value** in a
  field row's value column (Not set, Set automatically, known defaults,
  `Label`, `Bytes`, `Missing`, the struck old value and the arrow and new
  label of a changed reference, the create form's staged label) starts at
  the input-text x, not only the four the critique names, so a column has
  one text x. Checkboxes (`Value::Check`) and link fields (no value column;
  the earlier ruling gives them no inset) stay as they are. Confirm or
  narrow.
- **H3 (B3, U3): decided by the user, 2026-12-08.** Keep the config's
  `help` line; drop only the generated range, at-least/at-most and "up to
  N characters" hints on values that cannot be edited (the field row has no
  editor). So the junction's "1 to 99" goes, and the example's ISBN help
  ("13 digits, starting 978 or 979.") stays on an existing book, as
  `docs/dbmanager-config.md` promises ("a short line always shown under the
  field"). A link field with no editor follows the same rule. No ruling
  needed.
- **H4 (B5, U4)**: the user reopened the gap. Choose the mechanism:
  (a) after a jump that the scroll limit stopped, move the offset to the
  nearest gap between rows above the cut; or (b) end the sheet's content
  with enough space that every jump target reaches the top. The planner
  leans to (a): (b) adds blank scroll room to every sheet.
- **H5 (B6, U5)**: the planner proposes thumb `text_muted` and thumb hover
  `text`, in both themes (the next steps of the existing palette; no new
  token). Confirm, or name a new token in `tokens.rs`.
- **H6 (link values, M3's copy and U6)**: how a viewing list's item shows
  its link values. The planner proposes a second line under the item's
  label, in `small_muted`, "{name}: {value}" parts joined by " · " (for
  example "Role: editor · Position: 1"), values formatted as the read view
  formats them, empty values left out, no line when nothing is left; the
  item stays one Tab stop (its open link), the values are plain text and
  part of the item's tooltip only if the designer wants it. Rule the
  placement (second line, or inline after the label), whether the names
  are shown, the separator, a length limit or wrap for long text values,
  and the `dbmanager-*` scenario that shows it (a book's Contributors group
  opened; the planner suggests adding the open group to an existing
  critique-only scenario rather than a new manual image). M3 is written
  with the proposed copy form and is amended first if the ruling differs.

## 7. Listed backlog (no task plan)

### 7.1 Accepted gaps (not to be fixed unless the human reopens them)

(The gap "a jump-link screenshot may cut a row at the sheet's top" was
reopened by the user on 2026-12-08: it is B5, planned as U4.)

- **`tarpack-build`'s reason is empty while the overwrite confirmation is
  open** (2026-12-04). The model is locked, so `can_build()` is false and
  the button is disabled, but `build_reason(session)` sees a buildable
  session and gives no reason. The modal covers the button, so it cannot be
  hovered; the tooltip still has its `what`. No test asserts a reason in
  that state.
- **Rich text in banners is deferred** (gpui-migration V11, A16): the
  Schedule result banner's backup path is in the body face, not mono.
  Reopen if a later critique finds another sentence that must carry a path
  inline.

### 7.2 Windows checks never run by hand

They need a person at a Windows 11 machine; an agent here runs on Linux.

- **The exe's icon in Explorer**: `build.rs` embeds it and the self-check
  runs, but nobody has looked at the downloaded artifact in Explorer.
- **`docs/dbmanager-e2e.md` and the three Pipeline report-file checks**
  (write denied through ACLs; a report replaced, also while open in an
  editor, never half-written and no `.database-check-report.*.tmp` left; no
  `Temporary` attribute on the written report). Waived by the owner on
  2026-12-07; listed so nobody reads them as passed. `docs/dbmanager-e2e.md`
  stays a release checklist.
- **`cargo run -p fm-ui --example dialog_check`**
  (`docs/gpui-dialogs-check.md`): manual, never part of CI.
- **The spike's `CHECKLIST.md` on Windows 11** (live dialogs, drop, close,
  theme switch, a display scale other than 100%, the feel of 10,000 rows).
  The checklist is on the `spike/gpui-migration` branch, not on main. Any
  FAIL reopens the behaviour's owner.

### 7.3 Open questions for the human (Q1 and Q6 carried; nothing planned)

The user did not take up Q1 or Q6 on 2026-12-08; they stay backlog.

- **Q1 Live announcements** (2026-12-02; not blocking). Announcements are
  not rendered (V2). gpui-pre 0.3.12 builds an AccessKit tree, so a shell
  live region keyed by the models' `announcement_generation()` is possible,
  as a UI task plus a Narrator check by hand. Keep V2, or add the live
  region? If V2 stays, the models' unread `announcement()` /
  `announcement_generation()` could be removed (a backend item).
  Screen-reader support is not a requirement, so the default is to keep V2.
- **Q6 Larger (paid) runners**. CI uses the free `windows-2025` runners.
  If wanted, the planner first uses recent warm timings to say which job is
  the long pole. Nothing planned.
- **Q7 Which "links" the user missed: answered 2026-12-08.** The user
  wants link values in the viewing lists **in addition to** the junction
  listing that landed in PR #70: a viewing group's opened list shows each
  linked object's visible link-field values next to its label. Planned as
  M3 and U6 (D5, D6, H6).

### 7.4 Small requests (planned 2026-12-08)

All four are planned at the user's request: the unset-reference tooltip
(D7: M4, then U7), lower-cased names (D8: M4), the side headings in the
junction sentence (D9: M4), and the redundant `WaitIdle` of
`dbmanager-referenced-by` (U7).

## 8. Questions for the user

None open. The 2026-12-08 answers are in §1. Q1 and Q6 stay in §7.3 until
the user takes them up.
