# Project plan: the backlog left by the follow-ups (critique-backlog)

Status: **proposed, awaiting approval.** Written 2026-12-08 by the planner,
after the `followups` project landed in PR #70 (squash-merged to main as
aa15c37, 2026-12-08) and moved to
[`../archive/project/followups.md`](../archive/project/followups.md) (history
only). This plan carries what that project left open: the six backlog items
of the ui-designer's critique of the final renders (B1–B6), the accepted
gaps, the Windows checks never run by hand, the open questions, and the
smaller unplanned requests. Nothing runs until the human approves it.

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

## 2. Where the items came from

| Item | Source (archived, history only) | Here |
| --- | --- | --- |
| B1–B6 | `archive/project/followups.md` §8.1 (the ui-designer's critique of PR #70 at ab27cf3, `windows-build` 47959114645, 2026-12-08) | §4, §5 |
| Accepted gaps | same, §6 | §7.1 |
| Windows hand checks | same, §7 | §7.2 |
| Q1, Q6, Q7 | same, §8 | §7.3 |
| Copy requests and residuals | same, §9 "Requests to the planner", "The ui-designer's rulings" (genre residual), §10.6 (3) | §7.4 |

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
  B2, B3 and possibly B5/B6 change Database Manager images.
- **D4 B5 and B6 are conditional.** The critique ranks both low: B5 says
  "leave it as accepted unless the jump learns to snap to a gap", B6 "if it
  gets missed in use". Their plans are written so they can run, but the
  planner recommends approving B1–B4 now and deciding B5 and B6 separately
  (§8, questions for the user). If B5 is not reopened, U4 is dropped and the
  gap stays in §7.1; if B6 is deferred, U5 waits.

## 5. Task index

| Plan | Owner | Covers | Depends on | Wave |
| --- | --- | --- | --- | --- |
| [M1 — Junction labels: a side with no label reads `<side display name> #<key>`](../tasks/critique-backlog/M1-junction-side-key-labels.md) | implementer | B4 (D1, D2) | none | 1 |
| [U1 — Pipeline: status and Run wrap together](../tasks/critique-backlog/U1-pipeline-row-wrap.md) (**depends on the ui-designer's ruling H1**) | ui-implementer | B1 | H1 | 1 |
| [U5 — Scrollbar thumb one step darker](../tasks/critique-backlog/U5-scrollbar-thumb.md) (**conditional, D4; depends on H5**) | ui-implementer | B6 | H5, the user's go-ahead | 1 |
| [U2 — Database Manager: plain values start at the input-text x](../tasks/critique-backlog/U2-dbmanager-plain-value-inset.md) (**depends on H2**) | ui-implementer | B2 | H2 | 1 |
| [U3 — Database Manager: no bound hints under values that cannot be edited](../tasks/critique-backlog/U3-dbmanager-read-only-hints.md) (**depends on H3**) | ui-implementer | B3 | U2 landed, H3 | 2 |
| [U4 — Database Manager: a jump link never cuts a line at the sheet's top](../tasks/critique-backlog/U4-dbmanager-jump-snap.md) (**conditional, D4; depends on H4**) | ui-implementer | B5 | U3 landed, H4, the user reopening §7.1's gap | 3 |
| [M2 — The manual's images after the backlog](../tasks/critique-backlog/M2-manual-images.md) | implementer | D3 | every task above that runs, and a green `windows-build` run of the branch head | 4 |

### Order and parallelism

- **Wave 1** runs in parallel; the file sets are disjoint. M1 is
  `crates/fm-dbmanager/src/session/{label,read}.rs` and its tests, and
  `docs/dbmanager-config.md`; U1 is `crates/filemanager/src/tools/pipeline/view/`;
  U5 is `crates/fm-ui/src/theme/` and `DESIGN.md`; U2 is
  `crates/filemanager/src/tools/dbmanager/view/{field_row,reference}.rs` and
  the dbmanager view tests.
- **Wave 2**: U3 after U2. Both edit the Database Manager's field rows and
  `view/tests`; the second must start from green view tests.
- **Wave 3**: U4 after U3 (same tests; it touches `view/mod.rs` and the
  section/sheet code), only if the user reopens the gap.
- **Wave 4**: M2, last, on the green `windows-build` run of the branch's
  final head (CI runs on pull requests only, so the project is one PR).
- No contract milestone: no U-task needs a model or copy change, and M1
  needs no view change. Every run ends with the reviewer.

## 6. Handoff to the ui-designer

The planner cannot run the `ui-designer`. Before approval, the orchestrator
runs it on this:

- **Request**: rule on the design decisions of U1–U5 (B1, B2, B3, B5, B6),
  amend those task plans where the ruling differs from the planner's
  proposal, and say whether any item needs `critique-backlog-ui.md`.
- **Depends on**: nothing from the backend. M1 (B4) needs no ruling and no
  view change; its result is seen only where a side has no label (not in
  the example, so not in any render).
- **Already decided (do not reopen without the planner)**: D1–D4. No model
  or copy API changes for the U-tasks; U3 builds its hint from
  `text::HintParts` with struct update syntax, in the view.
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
- **H3 (B3, U3)**: the planner proposes dropping the range, at-least/
  at-most and "up to N characters" parts when the field row has no editor,
  and **keeping the config's `help`**, because `docs/dbmanager-config.md`
  says `help` is "a short line always shown under the field". The catch:
  the critique's ISBN example ("13 digits…") *is* the example's `help`, so
  under this rule it stays on an existing book; only bounds go (the
  junction's "1 to 99" does go). Rule: bounds only (as proposed), or the
  whole hint line including `help` (then the config reference changes too,
  a backend doc edit added to M1 or a new M-task). Also say whether a link
  field's hint follows the same rule when it has no editor.
- **H4 (B5, U4)**: only if the user reopens the gap. Choose the mechanism:
  (a) after a jump that the scroll limit stopped, move the offset to the
  nearest gap between rows above the cut; or (b) end the sheet's content
  with enough space that every jump target reaches the top. The planner
  leans to (a): (b) adds blank scroll room to every sheet. Or rule that the
  gap stays accepted.
- **H5 (B6, U5)**: the planner proposes thumb `text_muted` and thumb hover
  `text`, in both themes (the next steps of the existing palette; no new
  token). Confirm, or name a new token in `tokens.rs`.

## 7. Listed backlog (no task plan)

### 7.1 Accepted gaps (not to be fixed unless the human reopens them)

- **`tarpack-build`'s reason is empty while the overwrite confirmation is
  open** (2026-12-04). The model is locked, so `can_build()` is false and
  the button is disabled, but `build_reason(session)` sees a buildable
  session and gives no reason. The modal covers the button, so it cannot be
  hovered; the tooltip still has its `what`. No test asserts a reason in
  that state.
- **A jump-link screenshot may cut a row at the sheet's top** (2026-12-07,
  confirmed by the 2026-12-08 critique). `dbmanager-m2m`, `-link-fields` and
  `-link-remove` end at the sheet's scroll limit, where the app's own jump
  puts them. This is B5; U4 runs only if the human reopens it.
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

### 7.3 Open questions for the human (carried; nothing planned)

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
- **Q7 Which "links" the user missed** (2026-12-07; no answer recorded).
  The landed reading lists a junction that carries data as a read-only
  table with both keys as links. The other reading: a relation's opened
  viewing list under Linked objects shows only the other objects' names,
  and a link's own values (role, position) appear only under Edit links; the
  fix would be a model and view change (each viewing row carries its link
  values). Still wanted, or answered by what landed?

### 7.4 Small requests not yet planned

- **"Choose another author" on an unset reference** (ui-designer,
  2026-12-07): `text::change_reference_tooltip` reads "Choose another …"
  even when the field is unset and the button reads Choose…. A form such as
  "Choose an author" would be a copy change in
  `crates/filemanager/src/tools/dbmanager/text.rs`, then a view switch in
  `view/values.rs` and `view/link_fields.rs`. An M-task plus a small U-task
  if wanted.
- **Lower-case fallback names in lower-casing copy** (ui-designer,
  2026-12-07, residual): copy that lower-cases a table name reads oddly for
  some names (for example `checklist_no_match` gives "No book match"). A
  copy item if wanted.
- **The junction read-only sentence could name the side headings**
  (ui-designer, 2026-12-07, optional): "Change them under Contributors on a
  book, or Contributions on an author." instead of "Change them on either
  side, under Linked objects." Needs the headings in the model's
  `LinkTable`. Judged good enough to ship as is.
- **`dbmanager-referenced-by`'s `WaitIdle`** is redundant since the
  harness's fresh-frame wait; it stays until the ui-implementer chooses to
  drop it.

## 8. Questions for the user

1. **B5 (U4)**: reopen the accepted gap "a jump can cut a line at the
   sheet's top", or keep it accepted and drop U4? The planner recommends
   keeping it accepted.
2. **B6 (U5)**: darken the scrollbar thumb now, or wait until someone
   misses it in use? The planner has no strong view; the change is small.
3. Q1, Q6 and Q7 (§7.3), and whether any §7.4 item should become a task.
