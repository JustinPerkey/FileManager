# M5 — The manual's Pipeline images for five steps and Check database

Status: done (archived). Previous status: **superseded (2026-12-03) by layout L6** (`docs/plans/tasks/layout/L6-reenable-windows-build.md`).
Do not run this plan. The human decided on 2026-12-03: "Postpone the
screenshots and the exe until the database manager is fully done." The CI
job that renders the images (`windows-build`) is off until then (layout
L5). L6 turns it back on after the last Database Manager task, regenerates
every manual image from one run, and adds this task's three
`pipeline-dbcheck*` image lines with the alt text below. This file stays
live until L6 lands, then moves to the archive. Previous status: approved
(2026-12-03, human) (added 2026-12-02 for the UI plan's request R1).
Project: pipeline-dbcheck   Depends on: layout L3 (landed); M4 (landed: the
manual's Check database paragraph); U3 (landed: the three `pipeline-dbcheck*`
scenarios); a Windows run of the screenshot harness on a commit that
contains U3 (the `windows-build` CI job's `screenshots` artifact, or a
Windows machine; see "Getting the images")

## Goal

Replace the manual's Pipeline screenshots with the harness's output for the
five-step Pipeline, and add the three Check database images to the
manual's Pipeline section, so the manual shows what the app shows.

## Context

Layout (after layout L1–L3): the app is `crates/filemanager`; the
screenshot harness is `crates/fm-shoot` (bin `filemanager-shoot`, scenarios
in `crates/fm-shoot/src/scenarios/`). Workspace runs: `cargo test --workspace
--locked` (the harness's tests included), `cargo clippy --workspace
--exclude fm-shoot --all-targets -- -D warnings` and `cargo clippy -p
fm-shoot --all-targets -- -D warnings`. CI's Windows job `windows-build`
runs the harness twice and uploads `shots/` as the `screenshots` artifact
(`shots/run1/<scenario>.png`, `shots/determinism.txt`,
`shots/side-by-side/`). `docs/manual/screenshots/README.md` describes the
harness.

The Pipeline gained step 4, Check database (it checks the folder's
database against the Database Manager's limits, lists at most 10 problems,
and writes every problem to `database-check-report.txt` in the folder). The
manual (`docs/manual/user-manual.md`) has its paragraph about it (M4), but
its images still show four steps: only Windows renders them, and the
scenarios that draw step 4 came later (U3).

**What changes:**
- the existing Pipeline images, which now show five steps: every
  `docs/manual/images/pipeline-*.png` the manual uses today
  (`pipeline-empty`, `-chosen`, `-runall`, `-running`, `-ran`, `-bad`; take
  each one whose harness output differs from the committed file);
- three new images, clips of step 4's row (U3):
  - `pipeline-dbcheck`: three problems and the report row;
  - `pipeline-dbcheck-many`: ten problems, "412 more problems are not
    listed here.", the report row;
  - `pipeline-dbcheck-noreport`: the "could not be written" problem first,
    no report row.

**The tests that bind images to the manual** (in `crates/fm-shoot`):
`every_manual_image_has_a_scenario` (every `images/<name>.png` the manual
references has a scenario of that name) and `no_orphan_manual_images` (every
PNG in `docs/manual/images/` is referenced by the manual). So a PNG and its
reference land in the same commit.

### Rules that bind this task

1. Images are the harness's output, byte for byte: never edited, cropped or
   re-encoded by hand. Take them from `run1` of one harness run (both runs
   should be identical: check `determinism.txt` and say in the PR if any
   `pipeline-*` line reads `DIFFERENT`).
2. All the Pipeline images come from the same commit's run, and that commit
   contains U3 and nothing later that changes the Pipeline view.
3. The manual's prose stays M4's; this task adds image lines and their alt
   text only, plus at most one short lead-in sentence per image if the
   paragraph needs it to read well.
4. Alt text says what the image shows, in plain words, like the manual's
   other images (`![The Tar Packager with no manifest open](images/tarpack-empty.png)`).
5. No code changes.

### Getting the images

- **Preferred:** the `screenshots` artifact of a green `windows-build` run
  on the commit that landed U3 (or a later commit that does not change the
  Pipeline view). Name the run's URL and commit in the PR.
- **If Windows CI is still down:** a human on Windows 11 at 100% display
  scale runs
  `cargo run -p fm-shoot --bin filemanager-shoot -- --out shots --only pipeline-empty,pipeline-chosen,pipeline-runall,pipeline-running,pipeline-ran,pipeline-bad,pipeline-dbcheck,pipeline-dbcheck-many,pipeline-dbcheck-noreport`
  twice (`--out shots/run1`, `--out shots/run2`), and hands over `run1` with
  the commit hash. An agent cannot do this from Linux: stop and report that
  the images are owed, rather than committing anything else.

### What to build

1. Copy the `pipeline-*.png` files listed above from `run1` into
   `docs/manual/images/`, replacing the old ones.
2. In the manual's Pipeline section, under M4's Check database paragraph,
   add the three new images in this order with alt text:
   - `pipeline-dbcheck`: "Check database found three problems and wrote its
     report";
   - `pipeline-dbcheck-many`: "Ten problems listed, the rest counted and in
     the report";
   - `pipeline-dbcheck-noreport`: "The report could not be written, so the
     step does not pass".
   The ui-designer may change these words before approval.

## Files

Edit: `docs/manual/images/pipeline-*.png` (replace), add
`docs/manual/images/pipeline-dbcheck.png`, `pipeline-dbcheck-many.png`,
`pipeline-dbcheck-noreport.png`; `docs/manual/user-manual.md` (the image
lines only).

Do not touch: code, scenarios, `docs/plans/`, other images.

## Acceptance criteria

- The listed PNGs are byte-identical to `run1` of the named run (the PR
  lists each file with its SHA-256 from the artifact and from the commit).
- The manual references the three new images in its Pipeline section.
- `cargo test -p fm-shoot --locked` passes on Linux
  (`every_manual_image_has_a_scenario`, `no_orphan_manual_images`), and
  `cargo test --workspace --locked` passes.
- The PR includes the `side-by-side/` images of the run for the six changed
  images, for the human's review.

## Tests proving completion

```sh
cargo test -p fm-shoot --locked
cargo test --workspace --locked
git diff --stat   # only docs/manual/images/pipeline-*.png and user-manual.md
```

## Out of scope

- Changing scenarios or the view (U3, U2).
- The dark-theme images (the manual uses light only).

## Risks

- Windows CI may still be down: this task then waits for a Windows run (see
  "Getting the images"); it blocks nothing else in this plan.
- A later view change would make the images stale again; rule 2 keeps them
  consistent with each other.
