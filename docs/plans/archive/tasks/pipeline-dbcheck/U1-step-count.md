# U1 — The Pipeline view sizes its per-step state from `STEP_IDS`

Status: done (archived). Previous status: approved (2026-12-03, human) (written 2026-12-02)
Project: pipeline-dbcheck   Depends on: layout L3 (landed). Must land
**before** M3 (M3 adds a fifth step and stops if this task has not landed).

## Goal

Make the Pipeline view and its tests follow `text::STEP_IDS` for the number
of steps, so a fifth step can be added without the view indexing past a
four-element array; no visible change.

## Context

Layout (after L1–L3): the app is `crates/filemanager` (lib `fm_app`); the
shared UI (theme, widgets, platform, jobs, probe) is `crates/fm-ui`
(`fm_ui::…`); the screenshot harness is `crates/fm-shoot` (scenarios in
`crates/fm-shoot/src/scenarios/`). You own
`crates/filemanager/src/tools/pipeline/view/` and
`crates/fm-shoot/src/scenarios/`. The model and copy
(`crates/filemanager/src/tools/pipeline/{model.rs,text.rs,fixtures.rs}`)
are the implementer's: read them, do not edit them.

The Pipeline runs a fixed sequence of steps over one folder; its copy lists
them in run order in `text::STEP_IDS` (today `[StepId; 4]`: Verify,
RunBatch, Schedule, Tarpack). A coming backend task (M3) inserts a fifth
step, Check database, between Schedule and Tarpack, and makes `STEP_IDS`
`[StepId; 5]`. Today the view hard-codes four:

- `view/mod.rs`: `rows: [FocusHandle; 4]` (one focus handle per step row)
  and `details: [bool; 4]` (each step's Details disclosure), built with
  `std::array::from_fn` and `[false; 4]`. `index(id)` finds a step's
  position in `STEP_IDS` and indexes these arrays: a fifth step would panic.
- `view/tests.rs`: `ALL_TAGS: [&str; 12]` lists `pipeline-step-1..4` and
  `pipeline-run-1..4`; `step_list_shows_lock_lines_and_note` lists
  `pipeline-lock-2..4`.
- `crates/fm-shoot/src/scenarios/pipeline.rs`, test `steps_play`: lists
  `pipeline-lock-2..4` for three scenarios.

Tags are `pipeline-step-{n}`, `pipeline-run-{n}`, `pipeline-lock-{n}` with
`n` the 1-based position in `STEP_IDS` (see `view/steps.rs`).
`VisualTestContext::debug_bounds` and the tests' `has` helper take
`&'static str`; names built at run time need a `'static` string (a small
test helper that leaks `format!` results with `Box::leak` is fine in test
code).

No tokens, widgets or copy change.

## Files

Edit:
- `crates/filemanager/src/tools/pipeline/view/mod.rs`
- `crates/filemanager/src/tools/pipeline/view/tests.rs`
- `crates/fm-shoot/src/scenarios/pipeline.rs` (its test only)

Do not touch: `model.rs`, `text.rs`, `fixtures.rs`, `tests.rs` of the
pipeline module, `crates/fm-ui`, `crates/fm-pipeline`, `docs/`.

## Skill

None needed beyond loading context: `/impeccable` is not run (no visual
change). Do not read the craft floor for this task.

## Acceptance criteria

- `PipelineView::rows` is `[FocusHandle; text::STEP_IDS.len()]` and
  `details` is `[bool; text::STEP_IDS.len()]` (or a `const STEPS: usize =
  text::STEP_IDS.len();` used for both); no literal `4` sizes per-step
  state anywhere in `view/`.
- `grep -n "; 4\]" crates/filemanager/src/tools/pipeline/view/*.rs` finds
  nothing.
- The view tests build their step tag lists (`pipeline-step-{n}`,
  `pipeline-run-{n}` for every step; `pipeline-lock-{n}` for steps 2..=last)
  from `text::STEP_IDS`, and the fixed tags (folder input, Browse, Run next,
  Run all) stay listed by name.
- The scenario test's lock list is derived from `text::STEP_IDS` the same
  way (reached as `fm_app::tools::pipeline::text::STEP_IDS`).
- A new view test, `per_step_state_matches_step_ids`, asserts
  `rows.len() == text::STEP_IDS.len()` and `details.len() ==
  text::STEP_IDS.len()`.
- Every existing view test passes unchanged in meaning; the screen looks the
  same (four steps today).
- Keyboard behaviour is unchanged: focus still moves to a step's row when it
  starts running and follows the model's focus hint after a run.

## Tests proving completion

- `crates/filemanager/src/tools/pipeline/view/tests.rs`: all existing tests,
  plus `per_step_state_matches_step_ids`.
- `crates/fm-shoot/src/scenarios/pipeline.rs`: `steps_play`.

```sh
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo test --workspace
```

## States covered

Unchanged: loading, load failure, empty, chosen, bad folder, running,
problems, failed, not implemented. This task adds no state.

## Out of scope

- Adding the fifth step, its copy or fixtures (M3).
- Any rendering of step 4's results, the "not listed" line or the report
  actions (U2).
- Scenarios and images (U3).
