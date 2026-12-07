# UI project plan: the Pipeline's Check database step

Status: done (archived 2026-12-07: every task landed on main by 2f914a8; what was left open is carried to [`../../project/followups.md`](../../project/followups.md)). Previous status: approved (2026-12-03, human) (written 2026-12-02 by the `ui-designer`). **§11 and U4 (explanatory tooltips): approved (2026-12-04, the user; written by the ui-designer).** Task
plans U1, U2 and U3 approved (2026-12-03, human). Amended 2026-12-03 by the
ui-designer for the human's decision "Postpone the screenshots and the exe
until the database manager is fully done" (layout §3.13, §6.1): U3's
Windows renders and its `critique` are owed to layout L6's first run (or a
local Windows run); the images are committed by L6 (§5, §7 R1, §9).
Slug: `pipeline-dbcheck`
Backend project plan: [`pipeline-dbcheck.md`](pipeline-dbcheck.md) (its §9 is
the handoff this plan answers; H1–H9 and P1–P13 there are binding). Task
plans: [`../tasks/pipeline-dbcheck/`](../tasks/pipeline-dbcheck/) (`U1`–`U3`
here, `M1`–`M4` and `M3b` the planner's).

**Layout.** Written for the tree after layout L1–L3
([`layout.md`](layout.md)): the view is
`crates/filemanager/src/tools/pipeline/view/`; shared widgets, theme, probe
and the fake platform are in `crates/fm-ui` (`fm_ui::widgets`,
`fm_ui::theme`, `fm_ui::probe`, `fm_ui::platform::fake`); scenarios are in
`crates/fm-shoot/src/scenarios/`. Every U task depends on L3. Commands are
L3's: `cargo fmt --all --check`; `cargo clippy --workspace --exclude fm-shoot
--all-targets -- -D warnings`; `cargo clippy -p fm-shoot --all-targets -- -D
warnings`; `cargo test --workspace` (one run, the harness tests included,
layout §3.9).

**Method.** `impeccable` 4.9.0, `shape`, for a **refinement inside an
established world**. `impeccable context` loaded `PRODUCT.md` and
`DESIGN.md`. The visual system ("The Packing List") and the Pipeline's
structure are fixed by the GPUI port (gpui-migration-ui §4.2, V10, V11), so
no world workshop or concept roll ran. The discovery questions were answered
from the backend plan (H1–H9, P1–P13) and the handoff; no structured
question tool reached the human, so the decisions I made are listed in §8
for veto. `critique` runs later, on the generated screenshots (U3).

**Evidence read.** `pipeline-dbcheck.md`; its task plans M1, M2, M3, M3b,
M4; `layout.md`; `gpui-migration-ui.md` §1, §4.2, §5.2, §6; the current
view (`view/{mod,steps,run_bar,folder,tests}.rs`), `text.rs`, `model.rs`,
`fixtures.rs`; the Tar Packager's result block (`tarpack/view/build_result.rs`:
the **Show in folder** precedent); `scenarios/pipeline.rs`; the harness's
`clip` and `device_rect` (a clip is clamped to the window).

## 1. Design brief

1. **Job and audience.** The developer or tester who runs the Pipeline over
   a delivery folder many times a day (`PRODUCT.md`). Step 4 is their last
   gate before archives are packed: "is the data in this folder's database
   inside the limits?" **Mode: Operate.** They are mid-task, they know the
   data, and they want a verdict and the next move, not a tour.
2. **Outcome and proof.** The user sees at a glance whether the database
   passed, how many problems there are, the first ten of them in words they
   can act on, and a one-keystroke way to the full list (the report file).
   Proof: the three fixtures (`Database`, `DatabaseMany`, `DatabaseNoReport`)
   and a passed step each render as §4 says, keyboard only, at 1000×700 and
   in both themes, and the scenario images (U3) pass `critique`.
3. **Selected direction.** **Extend the existing step row; add nothing
   new to the vocabulary.** Step 4 is a fifth row like the others. Its
   result block keeps today's shape (summary, then the bulleted problems)
   and gains two quiet additions under it: a muted "N more problems are not
   listed here." line, and a **report row**: the file name and two secondary
   buttons, **Open report** and **Show in folder** (the Tar Packager's
   wording and folder icon). The focal moment is the status ("422
   problems", danger, with its icon), which already exists; the report row
   is the exit. No colour, token or shared widget is added.
4. **Scope and boundaries.** The Pipeline view only
   (`tools/pipeline/view/`) and its scenarios. Untouched: the model, the
   copy (`text.rs`, owned by the implementer; changes are requests, §7),
   the run bar, the folder region, the confirmation dialog, every other
   tool, `fm-ui`. Anti-goals: parsing a problem's message in the view (to
   colour the object or put the field in mono), numbering problems,
   a table of problems, a new "report" panel or card, a primary (blue)
   button in the step list, an icon or colour as the only signal.
5. **States and ranges.** Step 4 can be: not run; locked ("Runs after
   Schedule passes."); running; passed with a report; problems (1–10
   listed, 0 to millions unlisted) with a report; problems with **no**
   report (W1 or W2 first, summary ending "No report was written.");
   problems with nothing checked (N1, N2, C1–C3, O1–O3; summary "The
   database was not checked."; no report); failed (F1–F4, behind Details as
   for every step). A problem line is one line of text of any length (an
   object label, a field name, a message, and a stored value of at most 60
   characters, all escaped onto one line by M1), so it wraps. File names may
   contain U+FFFD.
6. **Interaction and layout.** Tab order is the DOM order: … step 4's **Run**
   → **Open report** → **Show in folder** → step 5's **Run**. Enter or
   Space activates. No new shortcut (the Pipeline has none; §5.2 of the GPUI
   plan). A refusal to open or reveal shows the error banner **in step 4's
   result block, under the report row** (where the user is), not at the top
   of a page that may be scrolled away (§8 V2). Everything wraps at
   800×560; nothing scrolls sideways.
7. **Constraints.** Windows only; light and dark follow the system; tokens
   from `crates/fm-ui/src/theme/tokens.rs` and the palette only; keyboard
   reachable and visibly labelled (D15 of the GPUI plan: no screen-reader
   or text-scaling work beyond what GPUI gives). The view sizes per-step
   state from `text::STEP_IDS.len()` **before** M3 adds the fifth step (U1).

## 2. Design tokens touched

None. Everything uses existing tokens by name: `SPACE_1`–`SPACE_5`,
`RADIUS`, `FONT_SIZE_MD`, `REM`, and the palette's `text`, `text_muted`,
`border`, `danger`, `focus_ring` (light and dark values unchanged in
`crates/fm-ui/src/theme/tokens.rs`). `DESIGN.md` needs no change (no token
or shared component changes).

## 3. Component inventory

All view-local, in `crates/filemanager/src/tools/pipeline/view/steps.rs`
unless stated. Shared widgets used: `fm_ui::widgets::{button, body, muted,
Banner, Tone, IconName::Folder}`.

| Component | Where | Props / inputs | States | Shared? | Task |
|---|---|---|---|---|---|
| Per-step state (`rows`, `details`) | `view/mod.rs` | `[_; text::STEP_IDS.len()]` | n/a | local | U1 |
| Step row (existing) | `steps.rs::row` | `StepView`, status, lock | as today, five rows | local | U2 (tests only) |
| Problems list (existing) | `steps.rs::result` | `report.issues` | 0 (absent), 1–10; root-level issues render as the message alone (no mono prefix) | local | U2 (tests only) |
| **Not-listed line** | `steps.rs::result`, after the problems list | `report.unlisted` | absent when 0; `text::not_listed(n)` in `muted`, at the bullets' indent (`pl(SPACE_4)`), not a list item; tag `pipeline-not-listed-{n}` | local | U2 |
| **Report row** | `steps.rs::result`, last in the block | `model.report_path(id)` | absent when `None`; else `body(text::report_label(name))` (name = `file_name().to_string_lossy()`, the path's `display()` if it has none), **Open report** (`text::OPEN_REPORT`, secondary, no icon), **Show in folder** (`text::SHOW_REPORT`, secondary, `IconName::Folder`), `h_flex().flex_wrap()`, `gap(SPACE_2)`, items centred; tags `pipeline-report-{n}`, `pipeline-open-report-{n}`, `pipeline-show-report-{n}` | local | U2 |
| **Report error banner** | `steps.rs::result`, under the report row | `model.error()` is `ViewError::Open`, and this step is the view's `report_step` | `Banner::new(Tone::Error, error.copy()).details(error.detail()).dismiss(..)`, id `("pipeline-report-error", model.error_generation())`; tag `pipeline-report-error-{n}` | local | U2 |
| `report_step: Option<StepId>` | `view/mod.rs` | set when either report button is clicked | where an Open error is drawn | local | U2 |
| Three scenarios | `crates/fm-shoot/src/scenarios/pipeline.rs` | fixtures `Database`, `DatabaseMany`, `DatabaseNoReport` | §5 | local | U3 |

`{n}` is the 1-based step number (4 for Check database), as in the existing
`pipeline-run-{n}` / `pipeline-issues-{n}` tags.

## 4. Step 4's result block, by state

Indent and spacing are today's: the block is `pl(SPACE_5 + SPACE_3)` under
the step number, `gap(SPACE_1)` between its parts.

| State (fixture) | Summary | Problems | Not-listed | Report row | Status |
|---|---|---|---|---|---|
| Passed with report (`all_pass` + a passed report, §7 R2) | S1 | none | none | yes | Passed |
| `Database` | S1 | 3 | none | yes | 3 problems |
| `DatabaseMany` | S1 | 10 | "412 more problems are not listed here." | yes | 422 problems |
| `DatabaseNoReport` | S1b ("… No report was written.") | W1 first, then 3 | none | **no** | 4 problems |
| Nothing checked (N1, C2, …) | S2 | 1–2 | none | no | n problems |
| Failed (F1–F4) | — | — | — | no | Failed, with Details (unchanged) |

Order inside the block: summary → problems list → not-listed line → report
row → report error banner. A passed step shows summary and report row only.

**Why the problems stay plain body text (handoff item 2).** The message is
one sentence from the hook (`Books "Dune" (#12), Pages: The value is below
the minimum of 1. Stored value: 0`). Splitting it into a mono object part
would be parsing in the view, and mono is for paths and commands, not for
labels mixed with prose. Ten wrapped body lines with bullets read as a
list; the subfolder prefix is simply absent for root-level issues, as the
view already does. Lines wrap (never truncate: `DESIGN.md`, "wrap, never
truncate messages the user must read").

## 5. Screenshot scenarios (U3)

| Image | Size | Fixture | Steps | Clip |
|---|---|---|---|---|
| `pipeline-dbcheck` | 1000×1000 | `PipelineFixture::Database` | SelectTool, WaitIdle | `pipeline-step-4` |
| `pipeline-dbcheck-many` | 1000×1000 | `PipelineFixture::DatabaseMany` | SelectTool, WaitIdle | `pipeline-step-4` |
| `pipeline-dbcheck-noreport` | 1000×1000 | `PipelineFixture::DatabaseNoReport` | SelectTool, WaitIdle | `pipeline-step-4` |

The window is taller than the manual's 1000×700 because step 4's block sits
below the fold there; the clip makes the image the step row only (the
harness clamps a clip to the window, so the window must contain it: about
900 px for `DatabaseMany`). The six existing `pipeline-*` images change too
(five steps). Committing the PNGs and placing them in the manual is not the
ui-implementer's (§7 R1).

**Renders owed (2026-12-03).** `windows-build` is off (layout L5) until
layout L6, which runs after the last Database Manager task. U3's scenario
code and `steps_play` test still land (tested by `linux` and
`windows-test`); the nine renders, their determinism check and the
`critique` become owed. They are supplied by a local Windows run if a
human does one, otherwise by L6's first run, which stops for the critique
(by the ui-designer, on L6's `run1`) before any PNG is committed. Fixes it
finds land in their own ui-implementer runs, each with a new task plan
written from the findings, before L6 commits the images.

## 6. Copy review (the handoff's list)

Approved as written: the title **Check database**; the description; `confirm:
None` (the step changes only its own report, which S1 or the report row
names every run; Run all's body is unchanged); N1–N2, C1–C4, O1–O3, V,
W1–W2, S1b, S2, F1–F4; `not_listed` ("1 more problem is not listed here." /
"{n} more problems are not listed here."); **Open report**; **Show in
folder** (matches the Tar Packager); `Report: {name}`; `The report could not
be opened. See Details.` (also used when Show in folder is refused: Explorer
"opening" the folder reads naturally enough, and one string keeps
`ViewError::Open` simple).

One change requested (R3 below): S1's no-problem form.

## 7. Requests to the planner

- **R1 — Images and the manual.** *(Resolved 2026-12-03: layout L6 commits
  the regenerated `pipeline-*` images, all from one `windows-build` run,
  after the human's side-by-side review; pipeline-dbcheck M5 is superseded
  by L6. The text below is the original request.)* M4 edits the manual's text only and the
  backend plan says "the UI plan's scenarios regenerate its images", but
  `docs/manual/` is the implementer's (layout §3.5), and the harness renders
  only on Windows. Please assign, after U3 lands and Windows CI produces
  the images: committing the regenerated `pipeline-empty`, `-chosen`,
  `-runall`, `-running`, `-ran` (five steps now) and the three new
  `pipeline-dbcheck*` PNGs to `docs/manual/images/`, and referencing the
  new three in the manual's Pipeline section (M4's paragraph on Check
  database is the natural place). Until then the manual's images show four
  steps.
- **R2 — A fixture behaviour that can pass with a report.** M3 adds "a
  `Behavior` that produces a report with `unlisted > 0` and a report path".
  U2 also needs a step 4 that **passes** with a report (no issues,
  `unlisted == 0`, `report: Some`). Please make that behaviour general,
  carrying `summary`, `issues`, `unlisted` and `report` (for example
  `Behavior::Report { summary, issues, unlisted, report }`), so
  `FixturePipeline::chosen().all_pass().with_behavior(StepId::CheckDatabase,
  …)` can script the passed state. U2's task plan assumes this and says to
  stop and report if it is missing.
- **R3 — S1's no-problem form (copy).** With the report row naming the file
  under the summary, `library.db: 6 tables and 1204 rows checked. Report:
  database-check-report.txt.` shows the name twice in a row. Suggested:
  `{file}: {t} tables and {r} rows checked. No problems were found.` The
  file is still named on screen on every run that wrote it (the report row
  appears exactly when the report was written), so the "an overwrite is
  never silent" argument of P12 still holds. The problems form ("Every
  problem is in {report}.") stays: it says what the file holds. **The view
  does not depend on this**: it renders whatever summary the model gives.
  If you take it, update M3's S1 row, its fixture summaries if any use it,
  and its exact-string test; U2 needs no change.

## 8. Decisions made here (the human may veto)

- **V1.** Root-level problems stay plain body text with a bullet; no mono
  prefix, no numbering (the W1/W2 line comes first and is not in the
  report, so numbers would not match the file's).
- **V2.** An Open/Show failure's banner is drawn in step 4's result block,
  under the report row, instead of at the top of the page. At 1000×700 the
  page top is scrolled out of view when the user is at step 4, so a top
  banner would be invisible. The view remembers which step's report button
  was clicked (`report_step`); any other error, and an Open error with no
  remembered step, stays at the top as today. Exactly one banner is drawn.
- **V3.** The report row shows for every run that wrote a report, passed or
  not; for a passed step it is the only thing under the summary.
- **V4.** Both report buttons are secondary (the One Blue Rule: the run
  bar's **Run next** is the region's primary). **Show in folder** carries
  the folder icon, as in the Tar Packager; **Open report** has no icon
  (there is no file icon in the set, and adding one is not worth a widget
  change).
- **V5.** Scenario images for step 4 are clips of the step row from a
  1000×1000 window (§5).

## 9. UI task index

| # | Task plan | Goal | Depends on |
|---|---|---|---|
| U1 | [`U1-step-count.md`](../tasks/pipeline-dbcheck/U1-step-count.md) | **Done** (archived). Size the view's per-step state and the step-tag lists from `text::STEP_IDS`; no visible change | layout L3 (must land **before M3**) |
| U2 | [`U2-check-database-view.md`](../tasks/pipeline-dbcheck/U2-check-database-view.md) | **Done** (archived). Five steps; the not-listed line; the report row and its actions; the inline report error banner; view tests | U1, M3, M3b (and R2) |
| U3 | [`U3-scenarios.md`](../tasks/pipeline-dbcheck/U3-scenarios.md) | **Done** (archived). Three step-4 scenarios and their `steps_play`; the renders and the `critique` of all `pipeline-*` images are owed to layout L6's first run (or a local Windows run) | U2 |
| U4 | [`U4-pipeline-tooltips.md`](../tasks/pipeline-dbcheck/U4-pipeline-tooltips.md) | **Approved (2026-12-04).** Explanatory tooltips on every Pipeline button (§11) | gpui-migration U17, M6 |
| U5 | [`U5-problem-bullets-wrap.md`](../tasks/pipeline-dbcheck/U5-problem-bullets-wrap.md) | **Approved 2026-12-04 by the user (AskUserQuestion).** A step's problem bullets wrap inside the step (hanging indent); found clipped in `pipeline-dbcheck-noreport` by the critique of layout L6's first renders (B5) | U2–U4; parallel with dbmanager U22, U23 |

Order with the backend: L3 → M1 → M2 → U1 (any time after L3, before M3)
→ M3 → M3b → U2 → U3; M4 any time after M3b. Then the `PRODUCT.md` pass
below. The images (R1) come last, from layout L6 after the Database
Manager is done, with U3's owed critique on L6's first run.

**`PRODUCT.md` (the ui-designer's, after M3 lands).** Its Pipeline bullet
says "four steps … The steps themselves are not written yet". After M3 the
ui-designer rewrites that bullet: five steps, step 4 (Check database) is
real and read-only and writes `database-check-report.txt` in the folder,
the others are still stubs. Coordinate with gpui-migration-ui's D1 pass if
it has not run yet (one edit, not two).

**Render critique follow-ups (ui-designer, 2026-12-04, from the
`critique` of layout L6's first green `windows-build` run: PR #66, run
47434880369, head b8e3d1f).** U5 is the one blocker. These items do not
block an image and are left for later:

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
- Copy (requests to the planner): the Run all dialog does not say that
  step 4 writes `database-check-report.txt` in each folder; the report
  error shows "Access is denied. (os error 5)." with the raw OS code and a
  period after the parenthesis.

## 10. Open questions

None for the human. R1 is resolved (layout L6); R2–R3 are for the
planner.

## 11. Explanatory tooltips on the Pipeline's buttons (2026-12-04, ui-designer)

Status: **approved** (2026-12-04, the user, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the ui-designer.

The human, 2026-12-04, in their words: "I want the ability to add tooltips
to fields in the toml. Also add tooltips to the buttons to explain them";
asked which buttons, the human answered, by direct answer, "Whole app".
The design (voice, composition `what. reason. Shortcut: keys`, disabled
reasons, the 60-character limit, the shared widgets, the probe test) is
[`gpui-migration-ui.md`](gpui-migration-ui.md) §12, binding here, including
§12.5's general rule for the test ("no control lacks a tooltip"; non-empty
only asserted in a state that draws buttons; amended 2026-12-04). This is
the Pipeline's inventory. Copy goes in `tools/pipeline/text.rs`.

| Control (tag) | Label | Today | Proposed | Reason when disabled |
| --- | --- | --- | --- | --- |
| `pipeline-browse` | Browse… | "Browse for the folder" | `BROWSE_TOOLTIP` "Choose the folder whose subfolders the steps process" (`BROWSE_ARIA` stays as the accessible name) | busy: `REASON_RUNNING` |
| `pipeline-run-next` (primary) | Run next: {title}[…] / Run next step | — | `RUN_NEXT_TOOLTIP` "Run the first step that has not passed yet" | `run_reason()`; nothing left: `ALL_PASSED`; busy: `REASON_RUNNING` |
| `pipeline-run-all` | Run all… / Running all… | — | `RUN_ALL_TOOLTIP` "Run the steps in order until one does not pass" | `run_reason()`; busy: `REASON_RUNNING` |
| `pipeline-run-{n}` | Run / Run… / Running… | "Run {title}" | `run_tooltip(id)` "Run {title} on every subfolder" | locked: `runs_after(previous)`; else `run_reason()`; busy: `REASON_RUNNING` |
| `pipeline-details-{n}` (disclosure) | Details | — | `disclosure_tooltip(open, DETAILS_WHAT)` (fm_ui) | — |
| `pipeline-open-report-{n}` | Open report | — | `OPEN_REPORT_TOOLTIP` "Open the report with its default app" | — |
| `pipeline-show-report-{n}` | Show in folder | — | `SHOW_REPORT_TOOLTIP` "Show the report in File Explorer" | — |
| `pipeline-retry` (banner) | Try again | — | `RETRY_TOOLTIP` "Load the Pipeline again" | — |
| Error banner Dismiss / Details | — | "Dismiss" / — | shared (fm_ui) | — |
| Confirm: Run | Run | — | `confirm_tooltip(pending)`: one step "Run the step now", all "Run every step now, in order" (`CONFIRM_STEP_TOOLTIP`, `CONFIRM_ALL_TOOLTIP`) | — |
| Confirm: Cancel | Cancel | — | `CONFIRM_CANCEL_TOOLTIP` "Close without running anything" | — |

`run_aria(id)` stays (the accessible description); the step's tooltip
becomes `run_tooltip(id)`.

**Request to the planner (M6, proposed):** the constants and functions
above in `tools/pipeline/text.rs` with the 60-character test, and
`NAV_TOOLTIP` "Run the five steps over one folder's subfolders" (the
sidebar's; gpui-migration-ui §12.6). Model: none (`run_reason`,
`next_step`, `all_passed` exist).

Task: [`U4-pipeline-tooltips.md`](../tasks/pipeline-dbcheck/U4-pipeline-tooltips.md),
after gpui-migration U17 and M6; parallel with the other tools' tooltip
tasks. No image changes (tooltips are not captured).
