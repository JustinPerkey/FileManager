# M4 — The user manual: refresh its images and the text that quotes changed copy

Status: done (archived). Landed in PR #70 (aa15c37, squash-merged to main 2026-12-08). Previous status: approved 2026-12-07 by the user (AskUserQuestion: "Approve all (Recommended)"; M1 choices: "Yes, as proposed (Recommended)").
**Amended 2026-12-07 by the planner (marked "Amendment"): approved 2026-12-07 by the user (AskUserQuestion: "Approve (Recommended)").**
**Amended again 2026-12-07 by the planner for M6 (marked "Amendment (M6)"): approved 2026-12-07 by the user (AskUserQuestion: "Approve (Recommended)").**
**Amended 2026-12-07 by the planner for M7 (marked "Amendment (M7)"; the Depends line only): approved 2026-12-08 by the user (AskUserQuestion: "Approve both (Recommended)").**
Project: followups   Depends on: M1, M2, M3, (Amendment) M5, (Amendment (M6)) M6, (Amendment (M7)) M7 (the
screenshot harness's tag waits accept only a frame drawn after they began; the images
this task copies come from that harness), and every UI
task of the followups project, all committed on the pull request's branch,
and a green `windows-build` run of that branch's head.

## Goal

The manual's images (`docs/manual/images/*.png`) and the sentences that
quote copy show the app as it is after the follow-ups, taken from the
screenshots of one green CI run.

## Context

`docs/manual/user-manual.md` is the end-user manual; every image it
references is `images/<scenario>.png`, made by the screenshot harness
(`filemanager-shoot`, `crates/fm-shoot`). The harness needs Windows; it does
not run here. The `windows-build` CI job runs it twice and uploads the
`screenshots` artifact, whose `run1/` folder holds one PNG per scenario
(`docs/manual/screenshots/README.md` describes the job and the folder).
`crates/fm-shoot/src/tests.rs` checks that every image the manual references
has a scenario (`every_manual_image_has_a_scenario`) and that no PNG in
`docs/manual/images/` is unreferenced (`no_orphan_manual_images`). A
scenario does not need a manual image.

The follow-ups changed, among others, the Database Manager's delete dialog
link lines (e.g. `1 link in Contributions: Maps of Nowhere`), the example's
`genre` table display name (`Genres`), the sheet's placeholder sentence
("Choose an object from the list, or create a new one."), the backup and
starter notices (path on its own line, in mono), the Pipeline's Run all
confirmation (adds "Check database writes database-check-report.txt in the
folder.") and its no-report problem (no "(os error 5)"), and several
renders (Pipeline status column, Database Manager scenarios). Which images
changed is what the run shows; do not guess.

Amendment (2026-12-07): the Database Manager now lists a many-to-many table
whose links carry data of their own. In the example that is `contribution`,
shown in the Tables list between Genres and member with a Read-only tag, so
every Database Manager image that shows the Tables pane changes. The
manual's text about it (a bullet in "Tables and objects") was written with
the change and needs no edit here unless an image contradicts it. Check
that the alt texts that describe the Tables pane (for example
`dbmanager-tables.png`'s "The three panes: the tables, the objects of
Authors, and no object open") still hold. The new critique-only scenario
`dbmanager-junction` has no manual image; do not add one.

Amendment (M6, 2026-12-07): a listed many-to-many table's objects are now
named after the two objects they link (in the example, *The Quiet Harbour
· Okafor, Tomas*, not *contribution #1, 2*), and its list can be searched
by those names. The manual's "Tables and objects" bullet was updated with
that change. No manual image shows a contribution object or its list, so
no image changes because of it; the manual must not quote
`contribution #` anywhere.

Rules that bind this task (from `CLAUDE.md`): `docs/` other than `DESIGN.md`
and `PRODUCT.md` is the backend implementer's; the scenarios
(`crates/fm-shoot/src/scenarios/`) are the ui-implementer's and do not change
here; GitHub is reached with `gh api` (REST), never GraphQL.

## Steps

1. Find the head commit's latest `windows-build` run that passed:
   `gh api repos/{owner}/{repo}/actions/runs?head_sha=<sha>`; take its
   `screenshots` artifact (`.../actions/runs/<id>/artifacts`, then the
   artifact's `archive_download_url`) and unpack it in the session's
   scratchpad, in a new empty folder.
2. Read `determinism.txt`: it must report no failure. If it does, stop and
   report it; do not copy images from a run whose two passes disagree.
3. For every PNG in `docs/manual/images/`, copy `run1/<same name>.png` over
   it. Copy only names already in the folder, plus any image a step below
   adds. Report the list of files whose bytes changed.
4. Read the manual's text against the new copy and fix every sentence that
   quotes a changed string or describes a changed render (search for
   "via", "genre", "Run all", "os error", "Choose an object", "backup",
   "starter", and (Amendment) "contribution", "Tables", and (Amendment
   (M6)) "contribution #", " · "). Alt text that describes an image's content must match it.
5. New manual images: none are planned. If the human or the UI project asks
   for one (a new scenario shown in the manual), this task plan is updated
   first with its section and caption.

## Files

Edit: `docs/manual/images/*.png` (replaced in place), `docs/manual/user-manual.md`.

Do not edit: `crates/`, `docs/manual/screenshots/README.md` (unless a
command in it is wrong), any plan.

## Acceptance criteria

- Every PNG in `docs/manual/images/` is byte-identical to the same name in
  the `run1/` folder of the run named in your handback (run id and head
  sha).
- No manual sentence quotes copy that the app no longer shows; the handback
  lists each sentence changed.
- `cargo test -p fm-shoot` passes (the two manual checks).
- `git status --short` lists only files under `docs/manual/`.

## Tests proving completion

`cargo test -p fm-shoot every_manual_image_has_a_scenario no_orphan_manual_images`
(or `cargo test -p fm-shoot`), and the byte comparison of step 3, run as a
one-off script in the scratchpad (`cmp` per file), whose output goes in the
handback.

## Out of scope

- Regenerating images locally (the harness needs Windows at 100% scale).
- Changing scenarios, views or copy. A mismatch between the manual and the
  app that copy would fix is reported, not fixed here.
- `docs/dbmanager-e2e.md` (its copy lines were updated with the copy).

## Risks

- The run must be of the branch's final head; a later push makes it stale.
  Re-run this task if commits land after it.
- Artifacts expire (the repository's retention); if the run's artifact is
  gone, re-run the workflow, do not use an older run.
