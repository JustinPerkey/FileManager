# Project plan: follow-ups left by the landed plans (followups)

Status: done (archived 2026-12-08: every task landed in PR #70, aa15c37; what was left open is carried to [`../../project/critique-backlog.md`](../../project/critique-backlog.md)). Previous status: **task plans approved by the user (AskUserQuestion, 2026-12-07)** (2026-12-07): §2–§5 are
planned in §9 (M1–M4 by the planner, U1–U5 by the ui-designer); §6, §7 and §8 stay backlog.
**§10 (junction tables with data; M5, and amendments to U5 and M4) was
added 2026-12-07 by the planner: approved 2026-12-07 by the user (AskUserQuestion: "Approve (Recommended)"). Q8: linked-name row labels chosen ("Linked names (Recommended)"), a separate backend task after M5.**
**§10.7 (M6, junction row labels; amendments to U5 and M4) was added
2026-12-07 by the planner: approved 2026-12-07 by the user (AskUserQuestion: "Approve (Recommended)").**
**§11 (M7, the harness's fresh-frame tag wait, from U5's review; and M4's
dependency on it) was added 2026-12-07 by the planner: approved 2026-12-08 by the user
(AskUserQuestion: "Approve both (Recommended)").**
**2026-12-08: the ui-designer's critique of the final renders (PR #70 at
ab27cf3, `windows-build` 47959114645) is done: nothing must be fixed before
the merge, and its six backlog items are in §8.1. Only M4 remains.** Written 2026-12-07
by the planner, when every task of the `dbmanager`, `gpui-migration`,
`layout` and `pipeline-dbcheck` plans had landed on main (2f914a8, PR #66
and PR #67) and those plans, project and task, moved to
`docs/plans/archive/`. This plan keeps what they left open, so that it is
not lost with them. Each item names where it came from (archived, history
only) and whose it is. An item runs only after it is written into a task
plan (`docs/plans/tasks/followups/M<n>-*.md` by the planner, `U<n>-*.md` by
the ui-designer) and the human approves it.

Slug: `followups`. No `-ui.md` plan: no item grew into a new design (the
ui-designer, 2026-12-07); its decisions are in §9's rulings and in the
U-plans. The UI items below are the ui-designer's to shape and plan, and are carried here verbatim from the
ui-designer's own archived plans (sections 3.2, 3.3, 3.4, 4 and the
`DESIGN.md`/`PRODUCT.md` half of section 2). A UI item that grows into a
design (a new state, a new layout) gets its own `followups-ui.md`.

## 1. Where the items came from

| Archived plan | Section | Items here |
| --- | --- | --- |
| [`dbmanager-ui.md`](dbmanager-ui.md) | §8 "Render critique follow-ups" and "U8 review follow-ups" (after the task index), §13.4, §13.6 "Owed after the U14 review" | 2, 3.1, 3.2, 4, 5.1 |
| [`pipeline-dbcheck-ui.md`](pipeline-dbcheck-ui.md) | §9 "`PRODUCT.md`" and "Render critique follow-ups" | 2, 3.1, 3.3 |
| [`gpui-migration-ui.md`](gpui-migration-ui.md) | §12.4 (`DESIGN.md` owed by U17), §12.5 (tarpack known gap), §9 V11 / A16, §11 Q1 | 2, 6, 8 |
| [`gpui-migration.md`](gpui-migration.md) | §2 "Still open", D10 | 7 |
| [`layout.md`](layout.md) | §5.1, §8.2 Q6 | 7, 8 |
| [`L6-reenable-windows-build.md`](../tasks/layout/L6-reenable-windows-build.md) | step 7 (waived), "What this run also confirms" | 7 |
| The ui-designer's critique of the last renders (PR #66) | — | 3.4 |

## 2. Docs owed (ui-designer's: `DESIGN.md`, `PRODUCT.md`)

Planned: all five items → **U1** (§9), with the shared-widget changes they
describe (U1 also fixes the Tag's weight, adds `Banner::path` and the
shortcuts popover's scrollbar, and corrects the Pipeline status table's
Running row).

Checked against the files on 2026-12-07; each is still missing.

- **`DESIGN.md`, the Tag entry** (Components, Form controls): the strong
  variant (`Tag::strong()`), the "Link edited" tag, and the change chip.
  From dbmanager-ui §13.4.
- **`DESIGN.md`, the icon list** (Components, Icons): the set lists 20
  icons; `crates/fm-ui/assets/icons/` holds 22. `minus` and `pencil`
  (added by dbmanager U15) are missing.
- **`DESIGN.md`, a "Sheet sections" paragraph** under the Database
  Manager's layout: two chapters (Fields, Linked objects); Linked objects
  with viewing and editing groups and Add link to…; focusable headings;
  the save bar's jump links; only what is linked is shown, empty reverse
  relations included. From dbmanager-ui §13.4.
- **`PRODUCT.md`, the Pipeline bullet** still says "four steps … The steps
  themselves are not written yet". It should say five steps; step 4, Check
  database, is real, never changes the database, and writes
  `database-check-report.txt` in the folder; the others are stubs. From
  pipeline-dbcheck-ui §9.
- **`PRODUCT.md`, the many-to-many line** "many-to-many relations are
  checklists of every object on the other side" becomes "…shown as their
  links, edited as a checklist; a relation with no links waits under Add
  link to…". From dbmanager-ui §13.4.

(The `DESIGN.md` items of gpui-migration-ui §12.4, owed by U17, are in the
file: the reason rule, the Help text entry with the dashed underline. Not
carried.)

## 3. Visual follow-ups (ui-designer's, then ui-implementer's)

None blocks anything. All were left for later by the critiques of layout
L6's renders.

### 3.1 Copy (requests to the planner: `text.rs` is the backend's)

Planned: the four Database Manager items → **M1**; the two Pipeline items →
**M2**; the manual text and images that quote them → **M4**. Decisions (in
the task plans): the empty hint drops its recent-list sentence; the
placeholder names no button and ends with a period; a visible link group's
delete line names no column; the copy keeps a table's name as configured,
and the example (all four inline and documented copies) gives `genre`
`display_name = "Genres"` (`book`, `member`, `loan` keep the fallback); the
Run all body gains a per-step `run_all_note` for Check database; the
report error drops the trailing ` (os error N)`, in `fm-pipeline`'s
`dbcheck` (the message is built there, not in `text.rs`).

Database Manager (`crates/filemanager/src/tools/dbmanager/text.rs`):
- the empty state's intro says "Choose one of the recent databases below",
  but the Recent list is above it;
- "Choose an object from the list, or create one with New" names a button
  that reads "New author" / "New book", and has no final period;
- the delete dialog's "(via author_id)" and "(via book_id)" show column
  names where the other lines use labels ("via Author");
- a table whose display name is lower case (the example's `genre`, no
  `display_name`) gives "genre has no objects." and "No genre match":
  decide whether the copy capitalises the name or `examples/dbmanager/example.toml`
  gives `genre` a `display_name`.

Pipeline (`crates/filemanager/src/tools/pipeline/text.rs`):
- the Run all dialog does not say that step 4 writes
  `database-check-report.txt` in each folder;
- the report error shows "Access is denied. (os error 5)." with the raw OS
  code and a period after the parenthesis.

### 3.2 Database Manager views

Planned: → **U2** (the frame: notices, header, config problems) and **U4**
(the sheet: Change…/Choose…, the heading offset), on the contract of **M1**
(paths in mono: M1 adds `Notice::sentence()` / `Notice::path()` and
`text::BACKUP_LABEL`; the path goes on a line of its own under the
banner's sentence, **inside** the banner through U1's `Banner::path`, by
the ui-designer's ruling in §9; this is not rich text, which §6 still
defers). The shortcuts popover item → **U1** (a shared widget). The `edit-config` item is **resolved as a model item**: fixture
models arm no config watcher and the real one lags by its debounce, so the
snapshot stayed `Missing`; M1 reloads the config as soon as the starter is
created and keeps the `StarterCreated` notice. The Change…/Choose… item is
view-only (`choose` is computed in `view/values.rs`).

From the critique of L6's first green run (run 47434880369, head b8e3d1f):
- On the create form, an unset Publisher offers "Change…" while an unset
  Author offers "Choose…". They should agree (check the model's `choose`
  flag for nullable references).
- Paths in mono: the backup notice's path and the header's "Backup:" line,
  and the starter-config notice's path, are in body text.
- `dbmanager-edit-config`: right after "Created a starter config…", the
  header still says "No config file…". Check whether the header waits for
  the watcher's reload (scenario timing) or keeps stale state (model; then
  a backend item).
- The collapsed config problems panel has no tone icon or colour for its
  error count.
- The shortcuts popover cuts a half-visible row at its bottom edge with no
  sign that it scrolls.
- The "Fields" section heading sits 2 px right of "Linked objects".

### 3.3 Pipeline views

Planned: all three → **U3** (view and scenario only; no model change). The
Running icon is ruled as correct (`circle`; the spinner is on the Run
button) and `DESIGN.md` is corrected in **U1**.

From the same critique:
- The status column's x position moves between rows ("Not run" vs
  "Waiting", and row 4 with its longer description), because it follows
  the Run button's width and the text. Give the status column a fixed
  width. The old images had the same problem.
- In the 1000×700 scenarios (`pipeline-chosen`, `-bad`, `-running`,
  `-ran`, `-runall`), step 5 is cut at the window's bottom edge. Either
  accept it (the view scrolls) or give those scenarios a taller window.
- The Running status shows the `circle` icon; `DESIGN.md`'s status table
  says spinner. Check whether that is only the harness's reduce-motion
  freeze.

### 3.4 Cosmetic items from the last critique (PR #66, the committed renders)

Planned: the bold tag → **U1** (the Tag widget); the reference offset →
**U4**; the partial rows → **U5** (scenario framing; the app's scrolling
does not change, see §9 rulings).

- Partial rows at the top of a list after scrolling.
- The current table's Read-only tag is drawn bold.
- Reference text sits 4 px right of input text.

## 4. Screenshot scenarios (ui-designer's; `crates/fm-shoot/src/scenarios/`)

Planned: items 1–3 → **U5** (both candidates are added, as critique-only
scenarios with no manual image; M4 is unchanged). Item 4 is a view change
(`view/values.rs` renders the known default with `raw_text`; the
allowed-values labels and the bool kind are already in the view's
`FieldView`) → **U4**; no model change.

- `dbmanager-create` and `dbmanager-edit-config` render the clicked button
  ("New book", "Edit config") in its hover fill: park the pointer in those
  scenarios too (U23's `park_pointer`).
- Two candidate scenarios, `dbmanager-reference-changed` (a book with its
  Author picked anew) and `dbmanager-add-link` (book 4 "A Short Winter",
  Add link to… open), were to be decided at L6's critique; neither was
  added, and no decision is recorded.
- `crates/fm-shoot/src/scenarios/dbmanager.rs` still has 10 fixed
  `Step::Wait(ms)` steps (3700f9d replaced the others). Each becomes
  `WaitFor(tag)` where the awaited element carries a tag.
- From the U8 review, for a critique: a read-only field's known default on
  the create form is raw text (a bool default reads 0/1, an allowed-values
  field shows the stored value, not its label); selects and checkboxes with
  an unknown database default get no "Database default" cue. Not recorded
  as checked by L6's critique.

## 5. Tests

### 5.1 Drawn text in view tests (backend first, then UI)

Planned: the probe text record → **M3** (`tag_with_text`, `tagged_text`,
`probe::text`); the views and the three tests adopting it → **U4**.

Three U15 tests in
`crates/filemanager/src/tools/dbmanager/view/tests/sections.rs` check the
copy (the `text::` function's output for the counts the model reports)
rather than the label drawn, because `fm_ui::probe` records bounds and
tooltips, not an element's text. Owed: either a `probe` text record
(`crates/fm-ui/src/probe.rs`, the implementer's), or the tests reading the
drawn string another way. From dbmanager-ui §13.4 (U15 review of c4f1efd,
minor).

## 6. Accepted gaps (recorded so they are not rediscovered as bugs)

Not to be fixed unless the human reopens them.

- **`tarpack-build`'s reason is empty while the overwrite confirmation is
  open** (decided 2026-12-04, planner). The model is locked, so
  `can_build()` is false and the button is disabled, but
  `build_reason(session)` sees a buildable session and gives no reason.
  The modal covers the button, so it cannot be hovered, and the tooltip
  still has its `what`. No test asserts a reason in that state.
- **A jump-link screenshot may cut a row at the sheet's top** (decided
  2026-12-07, ui-designer). `dbmanager-m2m`, `-link-fields` and
  `-link-remove` end at the sheet's scroll limit, where the app's own jump
  puts them; a partial row at a scrolling pane's edge is the app's real
  behaviour. Scenarios that choose their own scroll position are framed on
  a gap (U5). The critique of ab27cf3 (2026-12-08) confirms it and
  records it as backlog item B5 (§8.1).
- **Rich text in banners is deferred** (gpui-migration-ui V11, A16): the
  Schedule result banner's backup path is in the body face, not mono.
  Reopen if a later critique finds another sentence that must carry a path
  inline.

## 7. Windows checks never run by hand

The CI items owed since layout L1–L3 were confirmed by L6's green
`windows-build` runs on PR #66 (47443691896; 47534977933 on the head
d9a36e0). These were not:

- **The exe's icon in Explorer** has never been checked. `build.rs` embeds
  it and the self-check runs, but nobody has looked at the downloaded
  artifact in Explorer.
- **`docs/dbmanager-e2e.md` and the three Pipeline report-file checks**
  (write denied through ACLs; a report replaced, also while open in an
  editor, never half-written and no `.database-check-report.*.tmp` left;
  no `Temporary` attribute on the written report). L6 step 7; **waived by
  the owner on 2026-12-07** (AskUserQuestion: "Skip it"). Not owed; listed
  so nobody reads them as passed. `docs/dbmanager-e2e.md` stays a release
  checklist.
- **`cargo run -p fm-ui --example dialog_check`** (`docs/gpui-dialogs-check.md`):
  a manual check, never part of CI; layout §5.1 listed it.
- **The spike's `CHECKLIST.md` run on Windows 11** (gpui-migration D10:
  live dialogs, drop, close, theme switch, a display scale other than 100%,
  the feel of 10,000 rows). The checklist is on the `spike/gpui-migration`
  branch, not on main. Any FAIL reopens the behaviour's owner.

## 8. Open questions for the human

- **Q1 Live announcements** (gpui-migration-ui §11 Q1, 2026-12-02; not
  blocking). V2 says announcements are not rendered. gpui-pre 0.3.12 builds
  an AccessKit tree, and an element can set `live` through
  `.a11y_synthetic_children(...)`, keyed by the models'
  `announcement_generation()`, so a shell live region is possible as a UI
  task plus a Narrator check by hand. Keep V2, or add the live region? If
  V2 stays, the models' unread `announcement()` /
  `announcement_generation()` could be removed (a backend item).
  Screen-reader support is not a requirement (`CLAUDE.md`, Invariants), so
  the default is to keep V2.
- **Q6 Larger (paid) runners** (layout §8.2). CI uses the free
  `windows-2025` runners. Larger runners are billed per minute. Nothing is
  planned; if wanted, the planner first uses recent warm timings to say
  which job is the long pole.
- **Q7 Which "links" the user missed** (§10, 2026-12-07; asked with the
  approval of M5). §10 plans the reading "list a junction that carries data
  as a table of its own, with both keys as links". The user's words ("the
  many to many tables with data don't have the links anymore") also fit a
  second reading: since U16, a relation's opened viewing list under Linked
  objects shows only the other objects' names, and a link's own values
  (role, position) appear only under Edit links. If that is what was meant,
  the fix is in the viewing list (a model and view change: each viewing row
  carries its link values), and M5 may not be wanted at all. Both can be
  done; they do not conflict.
- **Q8 The label of a listed junction's objects** (§10). With no `label`,
  they read `contribution #1, 2` (the key), because a label template can
  only name the table's own columns. Keep it (the sheet shows both linked
  objects), or plan a default label built from the two sides' labels
  ("The Quiet Harbour · Okafor, Tomas"), which needs a session change
  (reading two other tables for every list page)?
  The ui-designer's view (2026-12-07): **plan the side labels**, as a
  backend task of its own after M5 (no view change, so no U-task). Reasons:
  the object list is how a table is scanned and searched, and a column of
  `contribution #1, 2`, `#2, 3` says nothing until each row is opened,
  so the listed junction is only half useful; the sheet's header echoes it
  ("contribution" over "contribution #1, 2"); and the two linked objects
  *are* what a junction row means. Shape: the two sides' own labels in
  junction column order, joined by " · " (the copy's existing separator;
  a comma would collide with labels like "Okafor, Tomas"), so "The Quiet
  Harbour · Okafor, Tomas"; a side whose row is missing (a dangling key)
  or whose label is empty shows that side's key the way the default label
  does (`#9`), never a blank; a `label` in the junction's entry still wins;
  order stays by key (rows grouped by book); search matches what is shown
  (the side labels), or the task says why it cannot. The cost is two
  batched lookups per list page (one per side, at most a page of keys), not
  a read per row. Until then the key labels are acceptable: the sheet shows
  both objects by name. If the human prefers to keep the keys, nothing else
  changes.
  **Answered 2026-12-07 by the user: "Linked names (Recommended)".**
  Planned as M6 (§10.7).

### 8.1 Backlog from the critique of the final renders (2026-12-08)

From the ui-designer's critique of PR #70 at ab27cf3 (`windows-build`
47959114645), dated 2026-12-08. Its verdict: good enough to ship, nothing
must be fixed before the merge. The six items below are backlog, as the
critique states them, each with its owner. Nothing is planned for them; an
item runs only after it is written into a task plan and the human approves
it.

- **B1 Pipeline row wrap** (2026-12-08; view, ui-implementer): keep the
  status and Run as one cluster that wraps together, or indent the wrapped
  Run to the text column, so Run never lands under the step number apart
  from its status. It only shows for windows 800–811 px wide.
- **B2 Plain values in the value column** (2026-12-08; view,
  ui-implementer): start "Not set", "Set automatically", muted known
  defaults and the struck-through old reference at the input-text x (905,
  that is input border plus `SPACE_2`), not at the cell edge (897). Then a
  reference no longer jumps 8 px when it is set.
- **B3 Bound hints on read-only values** (2026-12-08; view,
  ui-implementer; check with the ui-designer): drop the range and format
  hints under values the user cannot edit (the junction's position "1 to
  99", the existing book's ISBN "13 digits…").
- **B4 Labels made only of keys** (2026-12-08; §10.7; model and copy,
  planner and implementer): a side with no label shows as `<side display
  name> #<key>`, in lists, titles and the check report. So `#1 · #2` becomes
  `book #1 · author #2`, and the report's `jj "#1 · #2" (#1)` becomes
  `jj "a #1 · b #2" (#1)`; the app already uses that form for a whole row
  (`author #1`, `loan #1`). A change to D10, with no view change. This
  answers §10.7's open note.
- **B5 Jump-link top edge** (2026-12-08; app scroll, low): a "scroll into
  view" that ends at the limit can cut a text line in half
  (`dbmanager-m2m`). Leave it as accepted (§6), unless the jump learns to
  snap to a gap.
- **B6 Shortcuts scrollbar thumb contrast** (2026-12-08; fm-ui theme,
  low; ui-implementer): the thumb is faint on its track. Consider one step
  darker in both themes if it gets missed in use.

## 9. Task index

Every plan below is **approved 2026-12-07 by the user (AskUserQuestion: "Approve all")**; M7 and M4's M7 amendment were approved 2026-12-08 (§11). The human approves the
set in one go. The M-plans are the planner's; the U-plans are the
ui-designer's (written 2026-12-07; the planner proposed U1–U4, and the
ui-designer split its U2 into U2 (frame) and U4 (sheet) and renumbered the
scenario task U5).

| Plan | Owner | Covers | Depends on | Wave |
| --- | --- | --- | --- | --- |
| [M1 — Database Manager: copy fixes, the example's genre name, notice paths, the starter reload](../tasks/followups/M1-dbmanager-copy-and-notices.md) | implementer | §3.1 (Database Manager, 4 items); the contract for §3.2 "paths in mono"; §3.2 `edit-config` (model) | none | 1 |
| [M2 — Pipeline: the Run all note, the report error without the OS code](../tasks/followups/M2-pipeline-copy.md) | implementer | §3.1 (Pipeline, 2 items) | none | 1 |
| [M3 — `fm_ui::probe`: record drawn text](../tasks/followups/M3-probe-drawn-text.md) | implementer | §5.1 (backend half) | none | 1 |
| [U1 — Shared widgets and the design docs](../tasks/followups/U1-shared-widgets-and-docs.md) | ui-implementer | §2 (all five); §3.2 shortcuts popover (a scrollbar); §3.4 bold tag (Tag weight); `Banner::path` for §3.2's paths; `DESIGN.md`'s Running row (§3.3) | none | 1 |
| [U3 — Pipeline: fixed status and Run columns, 1000×900 scenarios](../tasks/followups/U3-pipeline-columns-and-scenarios.md) | ui-implementer | §3.3 (all three) | none | 1 |
| [U2 — Database Manager frame](../tasks/followups/U2-dbmanager-frame.md) | ui-implementer | first, M1's view-test fallout; §3.2 paths in mono (notices, header backup line, and the open-failure banner), collapsed config problems tone; the config line's state tags for U5 | M1, U1 | 2 |
| [U4 — Database Manager sheet](../tasks/followups/U4-dbmanager-sheet.md) | ui-implementer | §3.2 Change…/Choose…, "Fields" offset; §3.4 reference offset; §4 item 4; §5.1 (UI half); the sheet and picker tags for U5 | U2, M1, M3 | 3 |
| [U5 — Database Manager scenarios](../tasks/followups/U5-dbmanager-scenarios.md) (**amended for §10, amendment approved 2026-12-07**; A1–A3 accepted by the ui-designer with refinements, §10.6; **A4 for M6, approved 2026-12-07**) | ui-implementer | §4 items 1–3 (both candidates added, critique only); §3.4 partial rows (scenario framing); §10: M5's and M6's view-test fallout, `contribution` in `dbmanager-tables`, critique-only `dbmanager-junction` | U2, U4, M1, M5, M6 | 4 |
| [M5 — Database Manager: list a junction that carries data, read-only, both keys as links](../tasks/followups/M5-list-junctions-with-data.md) (**approved 2026-12-07**) | implementer | §10 | U4 landed and its re-review closed | 3b |
| [M6 — Database Manager: name a listed junction's objects after the two objects they link](../tasks/followups/M6-junction-row-labels.md) (**approved 2026-12-07**) | implementer | §10.7 (Q8) | M5 landed | 3c |
| [M7 — Screenshot harness: a tag wait only accepts a frame drawn after it began](../tasks/followups/M7-harness-fresh-frame-wait.md) (**approved 2026-12-08**) | implementer | §11 (from U5's review, 60c8ca4) | none (U5 landed; disjoint from U5's scenario files) | 4b |
| [M4 — The manual: images and the text that quotes changed copy](../tasks/followups/M4-manual-images.md) (**amended for §10, amendment approved 2026-12-07; amended again for M6, approved 2026-12-07; amended for M7 (depends on M7), proposed**) | implementer | the manual after §3–§4 and §10 | everything above (M7 included), and a green `windows-build` run of the branch head | 5 |

### Order and parallelism

- **Wave 1** runs in parallel. Its file sets are disjoint: M1 is
  `crates/filemanager/src/tools/dbmanager/{text,model,tests,sample_data}.rs`,
  `crates/fm-dbmanager/` (test data and tests), `examples/dbmanager/example.toml`,
  `docs/dbmanager*.md`; M2 is `crates/filemanager/src/tools/pipeline/{text,tests,fixtures}.rs`,
  `crates/fm-pipeline/src/dbcheck/`, `docs/pipeline.md`; M3 is
  `crates/fm-ui/src/probe.rs` and one line of `CLAUDE.md`; U1 is
  `crates/fm-ui/src/widgets/{tag,banner,shortcuts_help,tests}.rs`,
  `DESIGN.md`, `PRODUCT.md`; U3 is `crates/filemanager/src/tools/pipeline/view/`
  and `crates/fm-shoot/src/scenarios/pipeline.rs`. Each run commits only its
  own paths (`git commit -- <path>…`).
- **M1 leaves known view tests red** (the example's `genre` display name
  changes `"No genre match"`, `"genre has no objects."` and one tooltip in
  `view/tests/checklist.rs` and `view/tests/linked_objects.rs`, which are
  the ui-implementer's). M1's handback lists them all; **U2's first step
  updates them**. M1 and U2 therefore land on the same branch, and the
  branch is not merged between them. Wave-1 tasks that finish after M1
  may see those tests red; their plans say so.
- **Wave 2**: U2, after M1 (notice parts, `BACKUP_LABEL`, the starter
  reload) and U1 (`Banner::path`).
- **Wave 3**: U4, after U2 (both edit `crates/filemanager/src/tools/dbmanager/view/`
  and its tests; the view tests must be green first) and M3 (`probe::text`).
- **Wave 4**: U5, after U2 and U4: its `WaitFor(tag)` steps wait on the
  tags they add (`db-config-missing`, `db-config-path`, `db-sheet-new`,
  `db-sheet-lookup`, `db-sheet-settled`, `db-picker-settled`).
- **Wave 3b (§10)**: M5, after U4's re-review is closed and U4 has landed
  (its files are disjoint from U4's, but it turns one view test red, and
  U4's reviewer must see the view tests green). M5 and U5 land on the same
  branch and the branch is not merged between them: U5's first step (its
  amendment A1) fixes the view test. U5 does not start until M5 has landed
  and the amendment is approved.
- **Wave 3c (§10.7)**: M6, after M5 has landed (it changes M5's code and
  two of M5's test expectations), and before U5: U5's `dbmanager-junction`
  render is where the new labels are critiqued, and U5's A1 also absorbs
  any view-test fallout of M6. M5, M6 and U5 land on the same branch; the
  branch is not merged between them. U5 starts only after M6 has landed
  and the M6 amendments are approved.
- **Wave 4b (§11)**: M7, any time after U5 has landed (60c8ca4). Its files
  (`crates/fm-shoot/src/{lib,steps,tests}.rs`, `crates/fm-ui/src/probe.rs`,
  the Database Manager's `fixtures.rs` module doc, one line of `CLAUDE.md`)
  are disjoint from U5's scenario files, so it may run while the
  ui-designer amends U5 and while that amendment is implemented. It must
  land before M4: M4's images come from the harness run on the branch head.
- **Wave 5**: M4, last, on the green `windows-build` run of the branch's
  final head (CI runs on pull requests only, so the whole project is one
  PR). The two new scenarios get no manual image, so M4 is unchanged.
- Every run ends with the reviewer, as usual.

### The ui-designer's rulings (2026-12-07, `/impeccable shape`)

- **Paths in mono under a notice (M1's `Notice::sentence` / `Notice::path`
  split): accepted, with the placement made exact.** The path goes on a
  line of its own under the sentence, **inside** the banner's border, in
  `mono_small_muted`, through a new `Banner::path(Option<..>)` (U1).
  Reason: banners stack 8 px apart and each has its own Dismiss; a path
  outside a border could belong to the banner above or below and would
  outlive its dismissed banner. The open-failure banner, which draws its
  path below today, moves it inside too (U2), so the app has one rule. This
  is not rich text: the sentence stays one plain string. **M1 needs no
  change** (its API serves this placement as written; its context sentence
  "the way the open-failure banner shows its file today" describes today's
  code, which U2 then changes).
- **Renaming only `genre` to "Genres" in the example config: accepted.**
  The copy keeps a table's name as configured (no capitalising), and the
  example deliberately shows tables with and without a display name;
  `book`, `member` and `loan` stay as they are, so the e2e checklist and the
  manual's quoted lines hold. **M1 needs no change.** Residual, not
  blocking: a lower-case fallback name still reads awkwardly in the copy
  that lower-cases or pluralises it (for example `checklist_no_match` on a
  genre's book checklist reads "No book match"); a copy fix there would be
  a new planner item.
- **Pipeline Running icon**: `circle` is right; the spinner is on the Run
  button, and a second spinner in the status would be a second motion in
  one row. `DESIGN.md` is corrected (U1); no view change.
- **Pipeline scenario height**: the six whole-page scenarios go to
  1000×900 rather than accepting a cut step 5 (U3).
- **Shortcuts popover**: a vertical scrollbar, always visible while the
  table overflows, from gpui-component and the existing theme mapping; no
  fade, no new vocabulary (U1).
- **Partial rows after scrolling**: a scenario framing issue, not a view
  defect. Scenarios that choose their scroll position put the pane's edge in
  a gap (U5); the jump-link scenarios at the scroll limit are accepted (§6).
- **The two candidate scenarios**: both added, for critique only, with no
  manual image (U5).
- **Change… / Choose…**: Choose… exactly when the field has no object,
  on create and edit forms, nullable or not, field rows and link fields
  (U4).
- **Reference inset** (amended 2026-12-07 after review of `ccbb35a`): the
  4 px inset (`REFERENCE_INSET = SPACE_3 - SPACE_2`) applies in field rows
  only, where nothing clips and the label column's 8 px gap holds it and
  the 3 px focus band. Link fields take no inset (inline, a 4 px gap to
  their label, no value column), and the link-field reference box loses its
  `overflow_hidden`, so its hover fill and full focus ring show. U4's
  `db-sheet-settled` is also off while a save or any model request (the
  link-conflict re-read) runs (U4).

### Requests to the planner (not blocking; nothing is planned for them)

- `text::change_reference_tooltip` reads "Choose another author" also when
  the field is unset (the button then reads Choose…). A form such as
  "Choose an author" for an unset field would be a copy change in
  `crates/filemanager/src/tools/dbmanager/text.rs`, with a view switch in
  `view/values.rs` and `view/link_fields.rs` after it.

### Left in the backlog

- **§6 Accepted gaps**: decided not to fix unless the human reopens them.
- **§7 Windows checks never run by hand**: they need a person at a Windows 11
  machine (the exe icon in Explorer, the live dialogs, the e2e list
  the owner waived); an agent here runs on Linux and cannot do them.
- **§8 Open questions for the human**: Q1 and Q6 wait for the human's
  answer; nothing is planned until then.
- **§8.1 Backlog from the critique of the final renders** (2026-12-08):
  B1–B6, nothing planned. The critique is done; only M4 remains.

## 10. Junction tables with data (added 2026-12-07; approved 2026-12-07)

### 10.1 The request

The user, 2026-12-07: "The junction tables should only show the links to
the other tables if they have other data besides the forigen keys." Context:
on the main exe they saw that "the many to many tables with data don't have
the links anymore". The orchestrator's reading, planned here: a
many-to-many junction with columns besides its two foreign keys (the
example's `contribution`, with `role` and `position`) appears in the Tables
list by default, read-only unless the config says otherwise, and its rows
show both keys as followable links; a pure junction (`book_genre`) stays
unlisted. Another reading is possible; it is Q7 (§8).

### 10.2 What is there today (origin/main)

- A junction is listed only when its `[tables.<junction>]` entry sets a
  `mode` (`crates/fm-dbmanager/src/model/resolve.rs`, `table_info`), since
  dbmanager M5; `docs/dbmanager-config.md` ("The junction table itself")
  documents it. The example sets none, so `contribution` is not listed.
- Only a **declared** junction can carry data: detection requires no
  column besides the two keys and an optional rowid alias
  (`model/m2m.rs`, `detected`).
- A listed junction's key columns are links (`model/fields.rs`
  `forced_reason`; `session/read.rs` `link`); the app draws them with the
  existing reference link. No test asserts it.
- A key into an unlisted junction is a plain read-only field
  (`fk_into_unlisted_junction_is_plain`).
- An explicit `mode = "read-only"` on a junction also makes its link fields
  read-only (tested), although the config doc says the table `mode` "only
  controls that listing".
- Related, not the ask: since #64 (dbmanager U16) a relation under Linked
  objects is a closed group ("Genres · N linked"), whose opened list shows
  names only; link values show only under Edit links. Q7.

### 10.3 Decisions (planner, 2026-12-07)

- **D1 "Other data"**: a column that is not one of the two relation
  columns, not a rowid alias, not a primary-key column (a surrogate id is
  identity, not data), and not hidden by the config (its field entry or
  `defaults.field_mode`). Generated, blob, untyped and foreign-key columns
  count. Reason: what the user would see on the junction's sheet besides
  the two links; a hidden column must not cause a listing that then shows
  nothing but keys.
- **D2 When it is listed by default**: no valid `mode` in its
  `[tables.<junction>]` entry, it shows data, its relation is not hidden,
  both side tables are viewable (listed or pickable), and
  `defaults.table_mode` is not `hidden`. Reason: a hidden relation or a
  hidden side means the config wants those links out of sight; listing the
  junction would show them (or a hidden table's keys) anyway.
- **D3 How**: read-only, whatever `defaults.table_mode` says (unless it is
  `hidden`); no create, no delete, no diagnostic. The table's own copy of
  its fields is read-only; **the relation's link fields keep their modes**,
  so the sides' Contributors and Contributions stay editable. Reason: links
  are edited from the sides, with staging, link conflicts and the
  backup; a second, editable path to the same rows would bypass that.
- **D4 Overrides are the existing keys**: `[tables.<junction>] mode =
  "hidden"` unlists it; `"editable"` lists it editable; `"read-only"` lists
  it with link fields read-only (unchanged, now documented); `"pickable"`
  warns and unlists; the relation's `mode = "hidden"` unlists it;
  `enabled = false` makes it an ordinary table. No new config key. The doc's
  untrue sentence about `read-only` goes.
- **D5 The model says what a listed junction is**: `ResolvedTable` and
  `TableView` gain `link_table` (the two side tables' names in junction
  column order, and `listed_by_default`). Additive; the views compile
  unchanged.
- **D6 Copy**: the read-only reason of a junction listed by default is
  `text::junction_read_only(a, b)` = "Links between {a} and {b}. Change
  them on either side, under Linked objects." (example: "Links between book
  and Authors. ..."), shown where the sheet already shows a read-only
  reason. "This table is read-only in the config." would be untrue: the
  config said nothing.
- **D7 Effects**: keys into a listed junction become links (into a pure
  junction they stay plain); Referenced by is unchanged (no "contribution ·
  via Book" group on the sides; the relation is already under Linked
  objects); the delete impact is unchanged (contribution rows stay a link
  group with "The values stored on these links are lost."); the database
  check and the Pipeline's step 4 check a junction listed by default as a
  table (the existing rule for listed junctions), so its relation columns
  gain the foreign-key check and its rows come in table order; the count
  of tables checked does not change.
- **D8 The example**: the config gains comments saying why `contribution`
  is listed and `book_genre` is not, and display names "Book" and "Author"
  on `contribution.book_id` and `.author_id`, so the new table's sheet
  reads like the rest of the example. No `display_name` for `contribution`
  itself (the example keeps tables with and without one, by M1's ruling;
  the Tables list shows `contribution`). The starter config gains a
  commented note on unlisting.

### 10.4 Tasks and order

- **M5** (implementer): D1–D8 in `fm-dbmanager`, the app's `text.rs` and
  backend tests, the example and starter configs, and the docs
  (`docs/dbmanager-config.md`, `docs/dbmanager.md`, `docs/pipeline.md`,
  `docs/dbmanager-e2e.md` step 2, a bullet in the manual's "Tables and
  objects"). Includes the missing `link: Some(..)` session test. After U4's
  re-review closes.
- **U5, amended** (A1–A3): first, the view test M5 turns red
  (`render_fixes.rs::table_rows_without_a_tag_stay_one_line`: `contribution`
  now has a Read-only tag under `Loaded`) and any other test failing only
  because of the new row; `dbmanager-tables` asserts the new row; a third
  critique-only scenario, `dbmanager-junction` (a contribution object:
  both links and the reason line). 28 scenarios.
- **M4, amended**: every Database Manager image showing the Tables pane
  gains the `contribution` row; M4 still copies the images from the final
  run, checks the alt texts and searches for "contribution". No new manual
  image.
- No U6: no view changes. The Tables list, the read-only sheet, the
  reference links and the reason line already exist.

### 10.5 Handoff to the ui-designer

The planner cannot run the `ui-designer`. Before the amendment is
approved, the orchestrator runs it on this:

- Request: list a many-to-many junction that carries data (§10.1); no
  view changes are planned.
- Depends on: M5 (the model and copy contract: `TableView.link_table`,
  `text::junction_read_only`). U5's amendment consumes it and runs after
  it.
- Already decided (do not reopen without the planner): D1–D8, including
  the copy of D6 and the read-only default.
- For the ui-designer: (1) confirm no view needs to change for a read-only
  junction's sheet (its Linked objects is empty; its object list labels
  read `contribution #1, 2`, see Q8); (2) accept or rework U5's amendment
  A1–A3 (the planner wrote it into a ui-designer plan at the orchestrator's
  request), especially the `dbmanager-junction` scenario; (3) say whether
  D6's sentence under the title reads right in the sheet header.

### 10.6 The ui-designer's review (2026-12-07; part of the proposal, approved 2026-12-07)

Read against the views on this branch (`view/sheet_header.rs`,
`view/table_nav.rs`, `view/linked_objects.rs`, `view/values.rs`). No
`/impeccable shape` (no new surface) and no `/impeccable critique` (nothing
new can be rendered before M5, and the harness needs Windows); U5's
`dbmanager-junction` render is where the critique happens.

- **(1) No view change; no U6.** Confirmed. A contribution object is a
  read-only sheet like any other: eyebrow `contribution`, the title, the
  Read-only tag, D6's reason in the header's muted line, Book and Author
  drawn by the existing reference link (keyboard: each is a Tab stop and
  Enter follows it, as today), Role and Position as read-only values. Its
  Linked objects section is not drawn at all (`present` is false with no
  groups), so there is no empty section to design. No Delete, and New is
  refused with the table's reason, as for every read-only table. The
  Tables list row is the existing name plus Read-only tag under it (the
  layout `read_only_tag_sits_under_the_table_name` already covers). The one
  weak spot is Q8's label, which is copy from the model, not a view.
- **(2) U5's A1–A3: accepted**, with three refinements written into U5:
  A1's new test also checks the geometry of the first tagged row among
  untagged ones (tag under the name, aligned, the name keeps the row's
  width); A3 opens the object by its keys through the model's list, not by
  the label string, so Q8's answer cannot break the scenario; and A3 names
  what the critique looks at (the reason line's wrap under the tag, the
  eyebrow/title echo, the links' affordance on a read-only sheet).
- **(3) D6 reads right; keep it.** It is drawn only in the sheet header,
  under the tag, in the muted small style; the Tables list shows no reason
  (only the tag, and the table's `description` as the row's tooltip, which
  `contribution` has none of). "Links between book and Authors" mixes a
  bare table name with a display name because the example does (M1's
  ruling keeps tables with and without `display_name`), and the sentence
  names each table exactly as the Tables list does, which is what the
  reader needs to find them. The copy already inserts table names bare and
  unquoted everywhere ("Search book", "3 rows in contribution (via Book)",
  "book has no objects yet."); quoting them, or switching to object names
  ("a book and an author"), would break that rule or fail when
  `object_name` is unset. A real config with display names on both sides
  reads naturally ("Links between Books and Authors."). Not blocking, for
  the planner if wanted: the second sentence could name the side headings
  ("Change them under Contributors on a book, or Contributions on an
  author."), which is more direct but needs the headings in
  `LinkTableView`; D6 as written is good enough to ship.
- **Q8: recommend the side labels**, as a separate backend task after M5
  (see Q8 in §8 for the reasons and the shape). No view change either way.

### 10.7 Junction row labels (Q8; added 2026-12-07; approved 2026-12-07 by the user (AskUserQuestion: "Approve (Recommended)"))

The user chose "Linked names" for Q8. Planned as **M6** (implementer),
after M5 and before U5. Decisions (D9–D14, restated in full in M6):

- **D9** Every listed junction (by default or by `mode`), no other table.
- **D10** Label: a configured `label` that renders non-empty wins; else
  the two sides' own template labels in junction column order, joined by
  `" · "`; a missing or empty side shows `#<value>`, or the side table's
  display name when that value is hidden (hidden relation column, or the
  side's identity hidden); a NULL relation column's part is left out; both
  NULL falls back to today's `<display name> #<key>`. The `name`/`title`/
  `label` column default does not apply to a listed junction (one rule; a
  `label` entry restores a column).
- **D11** Model: `ResolvedTable.side_label: Option<SideLabel>` (`Some`
  exactly when `link_table` is); `TableView` gains no field, its
  `searchable` becomes true when either side is searchable.
- **D12** Search: when the junction has no searchable label of its own, a
  row matches when either side's row matches the text as that side's own
  search does (an `EXISTS` per side, in `sql.rs`). Not matched: `#<value>`,
  text across both sides, label literals. Reason: the shown string is
  assembled outside SQL; matching per side is exact, indexed by the side's
  key, and agrees with how each side is already searched.
- **D13** One labelling function in `read.rs`, at most one `IN` query per
  side per slice of rows, used by lists (and so the picker and Referenced
  by lists), `LinkTarget`, the sheet title (`ObjectView.label`), the delete
  impact's root and `Rows` samples, and the database check's `name_row`
  (only for rows with a finding, so at most two point lookups each). The
  check's forms stay `{display} "{label}" (#{key})`; the Pipeline's report
  shows `contribution "The Quiet Harbour · Okafor, Tomas" (#1, 2)`.
- **D14** Unchanged: key order (with no configured `label` or `order_by`; a configured label orders by its columns, as for any table), link groups and their samples, the impact
  token, Referenced-by groups, `M2mOption` labels, the check's findings,
  counts and order, the example and starter configs, the app's `text.rs`.
- **Amendments**: U5 gains A4 (depends on M6; A1 absorbs M6's fallout; A3's
  critique looks at the new title and the searchable list; the scenario
  still opens by key). M4 depends on M6 and searches for `contribution #`
  and ` · `; no image changes because of M6. No view change, so no U-task
  and no ui-designer run is needed; the critique of `dbmanager-junction`
  sees the result.
- **Open note for U5's critique** (2026-12-07, from M6's review, 9a7a553;
  not blocking, nothing planned). **Answered 2026-12-08 by the critique of
  ab27cf3: show a side with no label as `<side display name> #<key>`
  (backlog item B4, §8.1; planner and implementer; nothing planned yet).** when neither side has a label of its own,
  the side label is made of two keys, and a database-check finding then
  reads like `jj "#1 · #2" (#1)` (a rowid junction: the quoted label is the
  two side keys, the parenthesis the junction's own key). Correct by D10,
  but it reads as noise. The example cannot show it (both sides have
  labels), so the `dbmanager-junction` render will not; the critique should
  note whether this form, in lists, titles and the Pipeline's report, needs
  a change (for example the side table's name before the key, `a #1 · b
  #2`), which would be a new planner item.

## 11. Harness: a tag wait sees only a fresh frame (added 2026-12-07; approved 2026-12-08)

### 11.1 The request

U5's review (60c8ca4) found that the real screenshot player's
`wait_for_tag` (`crates/fm-shoot/src/lib.rs`) checks `probe::bounds(tag)`
before it draws any frame, so a `WaitFor` (or `Click`, or `clip`) right
after a model change is answered from the frame drawn before the change.
The test player (`steps::test_player`) redraws on every effect flush, so
the scenario tests cannot see it. Known cases: `dbmanager-junction` (a stale
`db-list-row-0` lets the next `Call` run before the contribution list has
loaded; it can panic), `dbmanager-picker` (a stale `db-picker-settled`;
timing-dependent) and `dbmanager-referenced-by` (works around it with a
scenario-level `WaitIdle`). The review also found stale docs: the
Database Manager fixtures' module doc still tells scenarios to add
`Step::Wait(200/300)`, and the harness's crate doc still offers
`Step::Wait(ms)` as the answer to async fixtures.

### 11.2 Decisions (planner, 2026-12-07)

- **D15** Freshness is counted, not inferred: `fm_ui::probe::frame()` (test
  and `test-support` builds only) exposes the per-thread counter that
  `begin_frame` advances. A tag wait records it on entry and accepts a tag
  only once the counter has moved past that value. Reason: in gpui-pre
  0.3.12 the next-frame callbacks run before the draw, and a window that is
  not dirty is presented without a draw, so "a frame callback ran" does not
  prove "a frame was drawn after the wait".
- **D16** Each attempt calls `Window::refresh()` before waiting for the
  frame, so a draw is always due and the wait cannot stall on a clean
  window.
- **D17** The test player's `wait_for_tag` applies the same rule (refresh,
  a frame begun after the call, then the tag), so the two players agree.
- **D18** Scenarios are untouched by M7 (they are the ui-implementer's):
  `dbmanager-junction` and `dbmanager-picker` are fixed by the harness
  alone; `dbmanager-referenced-by`'s `WaitIdle` becomes redundant and stays
  until the ui-implementer chooses to drop it. A scenario the stricter wait
  breaks is reported, not patched by M7.
- **D19** Tests: four `fm-shoot` tests that fail on the old waits (a stale
  tag, a fresh frame before returning, a moved tag, the test player's stale
  tag), driven on a test window with simulated frames, and one probe test
  for `frame`. The real harness's proof is the next `windows-build` run.

### 11.3 Tasks

- [M7](../tasks/followups/M7-harness-fresh-frame-wait.md), wave 4b, before
  M4. No visual change and no new UI state: no ui-designer run is needed.
- **Amendment to M4** (Depends on only): M4 also waits for M7, because its
  images come from the harness. Proposed with M7.
