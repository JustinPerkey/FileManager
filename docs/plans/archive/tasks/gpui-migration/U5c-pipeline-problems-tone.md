# U5c — Pipeline: Problems(n) in the danger tone

Status: done (archived). Previous status: approved as a plan (2026-12-02; ui-designer decision from the U6 critique)
Project: gpui-migration   Depends on: U5 (landed), U6 (landed, 67e7b50)

## Goal

Show a Pipeline step's `Problems(n)` status in the danger tone with the
alert-triangle icon, as today's app does.

## Context

The Pipeline's step rows (`apps/filemanager/src/tools/pipeline/view/steps.rs`)
show a status: an icon and a word in a tone, through the shared
`widgets::status::status(StatusTone, IconName, word)` (tones `Ok`, `Warn`,
`Danger`, `Muted`). `fn tone(StepStatus) -> (StatusTone, IconName)` maps
the model's `StepStatus { Running, NotImplemented, Failed, Passed,
Problems(u32), Waiting, NotRun }`. The word comes from
`tools/pipeline/text.rs` (`status_label`, "2 problems").

The tone table, decided 2026-12-02:

| Status | Tone | Icon |
|---|---|---|
| Passed | `Ok` | `CheckCircle` |
| Problems(n) | **`Danger`** (was `Warn`) | `AlertTriangle` |
| Failed | `Danger` | `XCircle` |
| Not implemented | `Warn` | `Info` (unchanged, 67e7b50) |
| Running | `Muted` (with busy) | `Circle` |
| Waiting, Not run | `Muted` | `Circle` |

Why: Problems means the step ran and did not pass. The next step stays
locked ("Runs after <title> passes.") and Run all stops there: the same
consequence as Failed, so the same Stop Red as today's React view
(`tone: "error"`). The icon and the word ("2 problems") tell it from
Failed, so nothing rests on colour alone. Amber stays for Not implemented,
which is not a finding about the user's files. `danger` (`#b3261e` light,
`#ff8a80` dark) passes AA on `surface` in both themes, as `warn` does.

No manual image shows Problems, so no scenario changes.

### Rules that bind this task

- Colours only through `StatusTone` (no colour literal outside `theme`).
- fmt (linux job), clippy pedantic `-D warnings`, `cargo test --workspace`.

## Files

Edit: `apps/filemanager/src/tools/pipeline/view/steps.rs` (the `tone` arm
for `Problems(_)` and its unit test). Edit
`apps/filemanager/src/tools/pipeline/view/tests.rs` only if a view test
names the tone.

Do not touch: models, `text.rs`, widgets, `docs/plans/`.

## Skill

None beyond a look: run the Pipeline view test that renders the `Demo`
fixture's "2 problems" row, or `filemanager-shoot` with a temporary local
scenario on Windows, and check the word and icon read in red in light and
dark. Do not commit a new scenario.

## Acceptance criteria

- `Problems(n)` renders `StatusTone::Danger` with `IconName::AlertTriangle`;
  every other status is unchanged.
- The issues list under the row, its accessible label and the focus after
  a run are unchanged.

## Tests proving completion

- `tools::pipeline::view::steps::tests::every_status_has_a_tone_and_icon`,
  updated: `tone(StepStatus::Problems(2)) == (StatusTone::Danger,
  IconName::AlertTriangle)`; `Failed` is `(Danger, XCircle)`;
  `NotImplemented` stays `(Warn, Info)`.
- The existing Pipeline view tests (the "2 problems" label and
  `pipeline-issues-2` list) still pass.

## States covered

Ran with problems; passed, failed, not implemented, running, waiting and
not run unchanged.

## Out of scope

The Tar Packager's and Schedule Creator's statuses.
