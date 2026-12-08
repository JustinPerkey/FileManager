# M2 — The user manual: refresh its images after the backlog's view changes

Status: done (archived). Landed in PR #72 (2e17cb4, squash-merged to main 2026-12-08). Previous status: done. The images (b5e19be, from `windows-build` run 48129531991)
and the user-manual.md sentences of the amendment below merged to main in
PR #72 (squash 2e17cb4, 2026-12-08). Previous status: in progress (images
done, text fixes in progress); before that: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)"); not run. PR #71 merged without it at the user's word ("If the images are close enough just merge it in"); it needs a green `windows-build` run, so it waits on U8
Project: critique-backlog   Depends on: every other task of the
critique-backlog project (M1, M3, M4; U1–U8), all committed on the pull
request's branch, and a green `windows-build` run of that branch's head.

## Goal

The manual's images (`docs/manual/images/*.png`) show the app as it is after
this project, taken from the screenshots of one green CI run, and no
manual sentence contradicts them.

## Context

`docs/manual/user-manual.md` is the end-user manual; every image it
references is `images/<scenario>.png`, made by the screenshot harness
(`filemanager-shoot`, `crates/fm-shoot`). The harness needs Windows; it does
not run here. The `windows-build` CI job runs it twice and uploads the
`screenshots` artifact: `run1/` holds one PNG per scenario, `determinism.txt`
the comparison of the two runs (`docs/manual/screenshots/README.md`).
`crates/fm-shoot/src/tests.rs` checks that every image the manual references
has a scenario (`every_manual_image_has_a_scenario`) and that no PNG in
`docs/manual/images/` is unreferenced (`no_orphan_manual_images`).

What this project changed on screen (which images changed is what the run
shows; do not guess):
- Database Manager field rows: plain values ("Not set", "Set
  automatically", known defaults, a struck old reference, read-only labels)
  now start 8 px further right, where input text starts.
- Database Manager: fields the user cannot edit no longer show bound hints
  ("1 to 99", "up to 200 characters"); the config's help line stays.
- Pipeline: a step's status and Run button wrap together, which only shows
  below about 812 px window width (no scenario is that narrow).
- The jump links never leave a cut line at the sheet's top
  (`dbmanager-m2m`, `-link-fields`, `-link-remove`); scrollbar thumbs are
  one step darker.
- An opened viewing group under Linked objects shows each linked object's
  link values under its name, with the link fields' names as configured
  (the example config gives them no display names, so they are lower
  case: for example "role: Translator · position: 1").
- Tar Packager: the Windows location column's paths are truncated to the
  column's width, the same on every run (`tarpack-missing`,
  `tarpack-partial` and other tarpack images may show a few characters
  more or fewer than the checked-in ones).
- Copy: an unset reference's tooltip reads "Choose the …"; a checklist with
  no match reads "No objects in {table} match"; the junction's read-only
  sentence names the side headings ("Change them under Contributors in
  book, or under Contributions in Authors.").
- Junction labels with a side that has no label now read
  `<table> #<key>`; the example's sides all have labels, so no image shows
  it.

Rules that bind this task (`CLAUDE.md`): `docs/` other than `DESIGN.md`
and `PRODUCT.md` is the backend implementer's; the scenarios
(`crates/fm-shoot/src/scenarios/`) are the ui-implementer's and do not
change here; GitHub is reached with `gh api` (REST), never GraphQL. Commit
only your own paths with `git commit -- <path>…`.

## Steps

1. Find the head commit's latest passing `windows-build` run:
   `gh api repos/{owner}/{repo}/actions/runs?head_sha=<sha>`; take its
   `screenshots` artifact (`…/actions/runs/<id>/artifacts`, then the
   artifact's `archive_download_url`) and unpack it in the session's
   scratchpad, in a new empty folder.
2. Read `determinism.txt`: it must report no failure. If it does, stop and
   report it; do not copy images from a run whose two passes disagree.
3. For every PNG in `docs/manual/images/`, copy `run1/<same name>.png` over
   it. Copy only names already in the folder. Report the files whose bytes
   changed.
4. Read the manual's text against the new images: search for "Not set",
   "Set automatically", "to 99", "characters", "help", "Run", "scroll",
   "#", "match", "Links between", "either side", "Choose another", "Linked
   objects", "role" and "position". Alt text that describes an image's content must match it; the
   manual must not describe a bound hint under a value that cannot be
   edited.

## Amendment (2026-12-08, after the review of b5e19be): two text fixes

The images are in place; do not copy them again. Make these two edits to
`docs/manual/user-manual.md`, and nothing else:

1. **Limits only where you can edit** (around lines 742–743). The bullet
   "Choose an object to open its sheet: one row per field, with the field's
   help, limits and a note on a field that is read-only or can only be set
   when the object is created." is no longer true: a field that cannot be
   edited (a read-only table or field, a field set when created on an
   existing object) shows its help line but no range or length limits. Make
   it read along the lines of "…one row per field, with the field's help,
   its limits when you can edit it, and a note on a field that is read-only
   or can only be set when the object is created." Keep the bullet's next
   sentence (the dashed-underline help) as it is.
2. **Link values in an opened group** (the Links paragraph, around lines
   790–796, which begins "Many-to-many relations (a book's genres, its
   contributors) appear under **Linked objects** as a group…"). Add one
   sentence saying that an opened group shows each linked object's link
   values under its name, for example *role: Translator · position: 1*
   (lower case: the example config gives the link fields no display names,
   so the app shows their column names). Add no image: the
   `dbmanager-linked-values` scenario stays critique-only.

Acceptance for the amendment: the two sentences read as above; no other
line of the manual changes; `cargo test -p fm-shoot` still passes;
`git status --short` lists only `docs/manual/user-manual.md`.

## Files

Edit: `docs/manual/images/*.png` (replaced in place),
`docs/manual/user-manual.md`.
Do not edit: `crates/`, `docs/manual/screenshots/README.md` (unless a
command in it is wrong), any plan.

## Acceptance criteria

- Every PNG in `docs/manual/images/` is byte-identical to the same name in
  `run1/` of the run named in the handback (run id and head sha).
- No manual sentence quotes copy or describes a render the app no longer
  shows; the handback lists each sentence changed (or says none).
- `cargo test -p fm-shoot` passes (the two manual checks).
- `git status --short` lists only files under `docs/manual/`.

## Tests proving completion

`cargo test -p fm-shoot every_manual_image_has_a_scenario` and
`cargo test -p fm-shoot no_orphan_manual_images`, and the byte comparison of
step 3 run as a one-off script in the scratchpad (`cmp` per file), whose
output goes in the handback.

## Out of scope

- Regenerating images locally (the harness needs Windows at 100% scale).
- Changing scenarios, views or copy. A mismatch the copy would fix is
  reported, not fixed here.
- New manual images.

## Risks

- The run must be of the branch's final head; a later push makes it stale.
  Re-run this task if commits land after it.
- Artifacts expire; if the run's artifact is gone, re-run the workflow,
  do not use an older run.
