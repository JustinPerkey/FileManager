# Project plan: follow-ups left by the landed plans (followups)

Status: **backlog; nothing approved, no task plan yet.** Written 2026-12-07
by the planner, when every task of the `dbmanager`, `gpui-migration`,
`layout` and `pipeline-dbcheck` plans had landed on main (2f914a8, PR #66
and PR #67) and those plans, project and task, moved to
`docs/plans/archive/`. This plan keeps what they left open, so that it is
not lost with them. Each item names where it came from (archived, history
only) and whose it is. An item runs only after it is written into a task
plan (`docs/plans/tasks/followups/M<n>-*.md` by the planner, `U<n>-*.md` by
the ui-designer) and the human approves it.

Slug: `followups`. No `-ui.md` plan: the UI items below are the
ui-designer's to shape and plan, and are carried here verbatim from the
ui-designer's own archived plans (sections 3.2, 3.3, 3.4, 4 and the
`DESIGN.md`/`PRODUCT.md` half of section 2). A UI item that grows into a
design (a new state, a new layout) gets its own `followups-ui.md`.

## 1. Where the items came from

| Archived plan | Section | Items here |
| --- | --- | --- |
| [`dbmanager-ui.md`](../archive/project/dbmanager-ui.md) | §8 "Render critique follow-ups" and "U8 review follow-ups" (after the task index), §13.4, §13.6 "Owed after the U14 review" | 2, 3.1, 3.2, 4, 5.1 |
| [`pipeline-dbcheck-ui.md`](../archive/project/pipeline-dbcheck-ui.md) | §9 "`PRODUCT.md`" and "Render critique follow-ups" | 2, 3.1, 3.3 |
| [`gpui-migration-ui.md`](../archive/project/gpui-migration-ui.md) | §12.4 (`DESIGN.md` owed by U17), §12.5 (tarpack known gap), §9 V11 / A16, §11 Q1 | 2, 6, 8 |
| [`gpui-migration.md`](../archive/project/gpui-migration.md) | §2 "Still open", D10 | 7 |
| [`layout.md`](../archive/project/layout.md) | §5.1, §8.2 Q6 | 7, 8 |
| [`L6-reenable-windows-build.md`](../archive/tasks/layout/L6-reenable-windows-build.md) | step 7 (waived), "What this run also confirms" | 7 |
| The ui-designer's critique of the last renders (PR #66) | — | 3.4 |

## 2. Docs owed (ui-designer's: `DESIGN.md`, `PRODUCT.md`)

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

- Partial rows at the top of a list after scrolling.
- The current table's Read-only tag is drawn bold.
- Reference text sits 4 px right of input text.

## 4. Screenshot scenarios (ui-designer's; `crates/fm-shoot/src/scenarios/`)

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

## 9. Task index

None yet. When the human picks items, the planner and the ui-designer
write task plans under `docs/plans/tasks/followups/` and list them here.
