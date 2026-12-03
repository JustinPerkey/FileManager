# U3 — Screenshot scenarios for the Pipeline's Check database step

Status: done (archived). Previous status: approved (2026-12-03, human) (written 2026-12-02; amended
2026-12-03 by the ui-designer: the Windows renders and their critique are
owed, see "Windows renders and the critique: owed")
Project: pipeline-dbcheck   Depends on: layout L3, U2 (landed; it adds the
tags used here), M3 (landed: the fixtures)

## Goal

Register three screenshot scenarios that show step 4, Check database, for
the user manual, proven by their `steps_play` test; their renders and the
critique of every `pipeline-*` image are owed to a later Windows run.

## Windows renders and the critique: owed

The human decided on 2026-12-03: "Postpone the screenshots and the exe
until the database manager is fully done." CI's `windows-build` job (the
job that runs `filemanager-shoot` twice and compares the runs) is turned
off until a closing task after the last Database Manager task turns it
back on and regenerates every manual image. `linux` and `windows-test`
still run, so this task's code and its `steps_play` test land and are
tested on Linux and on Windows as before.

What this task therefore does **not** do, unless the run itself is on
Windows:

- render the nine `pipeline-*` PNGs and check that two runs agree;
- run `/impeccable critique` on them.

Both are **owed**. They are supplied by a local Windows run if a human
does one, otherwise by the first `windows-build` run of the closing task,
which stops after that run so the renders can be critiqued before any PNG
is committed. Fixes the critique finds land in their own ui-implementer
runs (each with its own task plan), before any image is committed.

If this run is on Windows, do the render and the critique as written under
"Skill" and "Acceptance criteria" (the Windows items) and report the
results; they then count as supplied. Otherwise say in the PR, under a
heading "Owed (Windows)", exactly: the nine-image render, light and dark,
with two runs that agree (same size, at most 16 differing pixels); and
the `critique` of the nine images against the brief excerpt below, with
the checks listed under "Skill".

## Context

Layout (after L1–L3): the harness is `crates/fm-shoot` (lib `fm_shoot`, bin
`filemanager-shoot`; API in `crates/fm-shoot/src/lib.rs`), with the
scenarios in `crates/fm-shoot/src/scenarios/`, which you own. The app is
`crates/filemanager` (lib `fm_app`, feature `test-support` exposes its
fixtures to the harness). The view is
`crates/filemanager/src/tools/pipeline/view/` (yours too, for view-only
fixes found by the critique).

The Pipeline now has five steps: 1 Check required files, 2 Run batch files,
3 Schedule, **4 Check database**, 5 Pack archives. Step 4 checks the folder's
database against the Database Manager's limits, lists at most 10 problems,
and writes every problem to `database-check-report.txt` in the folder.
Under its problems the view shows "N more problems are not listed here."
when some are not listed, and a report row, `Report:
database-check-report.txt` with **Open report** and **Show in folder**,
when a report was written.

Harness: `Scenario { name, size, setup: fn(&mut AppSetup), steps, clip }`;
`Step::{SelectTool(ToolId::Pipeline), Click(tag), WaitIdle, WaitFor(tag),
Wait(ms), Call(..), …}`; `clip: Some(tag)` crops the PNG to the tagged
element's bounds, **clamped to the window**, so the window must contain
the element. `Click`, `clip` and `WaitFor` resolve only `.tag("<name>")`
names (`fm_ui::probe`). The existing file
`crates/fm-shoot/src/scenarios/pipeline.rs` has six scenarios at 1000×700
over `PipelineFixture`s and a `steps_play` test; follow its pattern (its
`with` helper sets `setup.backends.pipeline`).

Fixtures (`fm_app::tools::pipeline::fixtures::PipelineFixture`, M3), each
`chosen()` (folder `C:\Deliveries\2026-10`, 12 subfolders) with steps 1–3
passed and step 5 locked:

- `Database`: step 4 found three problems and wrote its report. Summary
  `library.db: 6 tables and 1204 rows checked. Every problem is in
  database-check-report.txt.` (the planner may shorten the no-problem form
  of this sentence; take whatever the fixture says).
- `DatabaseMany`: ten listed, 412 not listed, report written.
- `DatabaseNoReport`: W1 first (`The report database-check-report.txt could
  not be written in this folder: Access is denied. (os error 5). Only the
  problems listed here are shown.`), summary ending `No report was
  written.`, no report row.

Tags from U2 (step 4 is `{n}` = 4): `pipeline-step-4` (the whole row),
`pipeline-issues-4`, `pipeline-not-listed-4`, `pipeline-report-4`,
`pipeline-open-report-4`, `pipeline-show-report-4`. Existing:
`pipeline-lock-{n}`, `pipeline-folder-note`, `pipeline-field-error`,
`dialog-confirm`.

### Scenarios to add (in this order, after the existing six)

| Name | Size | Fixture | Steps | Clip | Shows |
|---|---|---|---|---|---|
| `pipeline-dbcheck` | 1000×1000 | `Database` | `SelectTool(ToolId::Pipeline)`, `WaitFor("pipeline-report-4")`, `WaitIdle` | `pipeline-step-4` | the step with three problems, its summary, the report row |
| `pipeline-dbcheck-many` | 1000×1000 | `DatabaseMany` | same | `pipeline-step-4` | ten problems, "412 more problems are not listed here.", the report row; status "422 problems" |
| `pipeline-dbcheck-noreport` | 1000×1000 | `DatabaseNoReport` | `SelectTool`, `WaitFor("pipeline-issues-4")`, `WaitIdle` | `pipeline-step-4` | W1 first, "No report was written.", no report row |

Why 1000×1000 and a clip: at the manual's 1000×700 step 4's block is below
the fold (about 900 px down for `DatabaseMany`); the clip makes the image
the step row alone, at the same 1000 px width as the other Pipeline
images.

The existing six images change because there are now five steps
(`pipeline-empty`, `-chosen`, `-runall`, `-running`, `-ran`; `-bad` too).
Keep their scenarios as they are.

### The design they must show (brief excerpt)

Operate mode, "The Packing List": neutral surfaces, status colour only on
status with an icon and a word, 1 px rules, body text for messages (they
wrap, never truncate), mono only for paths. Step 4's problems are plain
bulleted body lines with no subfolder prefix; the not-listed line is muted,
under the list; the report row is body text plus two secondary buttons
(**Show in folder** with the folder icon); no blue button in the step list.

## Files

Edit: `crates/fm-shoot/src/scenarios/pipeline.rs` (the three scenarios and
their `steps_play` assertions; the module doc's count).
May edit: `crates/filemanager/src/tools/pipeline/view/` for view-only
fixes the critique finds (name each in the PR).

Do not touch: harness code outside `scenarios/`, models, `text.rs`,
fixtures (report a gap), `crates/fm-ui` (report a widget gap),
`docs/manual/` (committing images is assigned separately), `docs/plans/`.

## Skill

**Only when this run is on Windows** (otherwise none; the critique below is
owed, see "Windows renders and the critique: owed"). The checks are written
out so whoever runs it later runs the same critique.

1. Load context once with the skill's `impeccable context`.
2. `/impeccable critique` on the nine `pipeline-*` PNGs, light and `--dark`,
   against the brief excerpt above and the other Pipeline images (same
   header, step row, status and button vocabulary). Check in particular:
   the step-4 clip contains the whole row down to the report row; ten
   wrapped problem lines read as a list; the not-listed line is visibly
   secondary but legible; the report buttons align with the label at
   1000 px; dark theme contrast of the muted line.
3. If you change the view, read `reference/craft-floor.md` first; extend
   the established world only.

## Acceptance criteria

- `scenarios::pipeline::all()` returns nine scenarios, the three above
  after the existing six, with the sizes, fixtures, steps and clips in the
  table.
- `steps_play` asserts, after playing each new scenario:
  `pipeline-dbcheck` and `pipeline-dbcheck-many` draw `pipeline-report-4`;
  only `pipeline-dbcheck-many` draws `pipeline-not-listed-4`;
  `pipeline-dbcheck-noreport` draws `pipeline-issues-4` and not
  `pipeline-report-4`; none opens `dialog-confirm`; all three draw
  `pipeline-folder-note`. The existing assertions keep holding with five
  steps (their lock list is derived from `STEP_IDS` since U1).
- The PR has an "Owed (Windows)" section listing the render and the
  critique, as "Windows renders and the critique: owed" says, unless this
  run is on Windows and did both.
- Windows items, **owed** (they are not part of this task's acceptance
  unless the run is on Windows):
  - `cargo run -p fm-shoot --bin filemanager-shoot -- --out shots
    --only pipeline-empty,pipeline-chosen,pipeline-bad,pipeline-runall,pipeline-running,pipeline-ran,pipeline-dbcheck,pipeline-dbcheck-many,pipeline-dbcheck-noreport`
    (`--only` takes exact names, comma separated), and again with
    `--dark`, writes nine PNGs and exits 0; two runs agree (each image the
    same size, at most 16 differing pixels: CI's determinism rule);
  - the critique's findings are fixed in the view or reported.
- fmt, both clippy runs (pedantic, `-D warnings`) and `cargo test
  --workspace` pass.

## Tests proving completion

`fm_shoot`'s `scenarios::pipeline::tests::steps_play`, run by
`cargo test -p fm-shoot scenarios::pipeline` and by `cargo test
--workspace`.

```sh
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo test --workspace
```

## States covered

Problems with report (`pipeline-dbcheck`), many problems with the
not-listed line (`pipeline-dbcheck-many`), problems with no report
(`pipeline-dbcheck-noreport`); and, through the existing six, empty,
chosen, bad folder, confirmation, running and not implemented with five
steps.

## Out of scope

- CI changes: `windows-build` stays off (not yours).
- Committing the PNGs to `docs/manual/images/` and referencing them in the
  manual (assigned by the planner).
- A scenario of a passed check (no fixture for it; the manual describes it
  in words).
- Any copy or model change.
