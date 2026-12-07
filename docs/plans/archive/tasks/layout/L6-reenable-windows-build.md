# L6 — Turn `windows-build` back on, check the exe, and regenerate every manual image

Status: done (archived). Previous status: done (landed with PR #66, merged to main at 2f914a8). Steps 1-6
done: the job is back on (95a29d5); the 58 images are `run1` of run
47443691896 with their image lines (c319aef, b7764d4); the second run, on
the PR's head d9a36e0 (run 47534977933), is green in all three jobs. Step 7,
the Windows hand check (`docs/dbmanager-e2e.md` and the three Pipeline
report-file checks under "The Pipeline's report file on Windows"), was
**waived by the owner on 2026-12-07** (AskUserQuestion: "Skip it") and was
not run; nothing from it is recorded as passed. The exe's icon in Explorer
was never checked by hand.
Previous status: approved (2026-12-03, human: the human's decision "Postpone the
screenshots and the exe until the database manager is fully done" asks for
this closing task). Do not start it before every task listed under
"Depends on" has landed.
Progress (2026-12-05): step 1 done (95a29d5). The human approved the 58
screenshots after the side-by-side review, and the ui-designer's critique found
them ok to commit; the images are `run1` of run 47443691896 (head 62a2d5f,
all three jobs green). Steps 4 and 5 done in one commit; step 6 (second run)
and step 7 (Windows check) remain.
Project: layout   Depends on: L5 (landed: `windows-build` is off with
`if: false`); **the last Database Manager task**, gpui-migration M13
(landed: `docs/dbmanager.md`, the manual's Database Manager chapter with no
image lines, `docs/dbmanager-e2e.md`); dbmanager U14 (landed: the 25
`dbmanager-*` scenarios); pipeline-dbcheck M4 and U3 (landed: the manual's
Check database paragraph, and the three `pipeline-dbcheck*` scenarios).
If any of these has not landed, stop and report.

## Goal

Turn the `windows-build` CI job back on. Prove the release exe on its first
green run. Then replace every image in the user manual with the harness's
output from one run, add the image lines for the images that are new since
the last commit of images, and run the Database Manager's Windows
end-to-end check with that run's exe.

## Context

**Why this task exists.** On 2026-12-03 the human decided: no release exe
and no screenshots until the Database Manager is done. L5 turned the
`windows-build` job off with a job-level `if: false` and a comment
(`.github/workflows/ci.yml`). Three pieces of work waited for this task:
- the manual's PNGs, which have not been regenerated since the GPUI
  cutover;
- the Pipeline's Check database images;
- the Database Manager's images and its Windows check.

This task does all three on one run.

**What `windows-build` does** (`.github/workflows/ci.yml`, unchanged
since L4). On `windows-2025`, on a Dev Drive with Defender off, it:
- builds the release exe (`cargo build --release -p filemanager --locked`);
- fails if `target\release\filemanager-shoot.exe` exists;
- runs `dumpbin /dependents` on the exe and fails on `vcruntime*`,
  `msvcp*`, `api-ms-win-crt-*`, `zstd*`, `liblzma*`, `sqlite3*` or
  `WebView2Loader.dll`;
- runs `filemanager.exe --self-check` alone in an empty folder;
- sets the display to at least 1600×900;
- self-tests the two image scripts;
- builds `filemanager-shoot` and runs it twice (`shots/run1`, `shots/run2`);
- runs `compare-runs.ps1`, which writes `shots/determinism.txt`, one
  `identical: <name>` or `DIFFERENT: <name>` line per image. A size change,
  or more than 16 differing pixels, fails; 1–16 pixels is reported
  "within tolerance";
- checks that `--only no-such` exits non-zero;
- builds `shots/side-by-side/`, with the PNGs committed at the PR's base
  next to this run's `run1`;
- uploads `shots/` as the `screenshots` artifact, and the exe as
  `FileManager-<version>-x64.exe`.

**The manual and its tests.** The manual is `docs/manual/user-manual.md`,
and its images are `docs/manual/images/*.png`. Each image's file stem is
the scenario's name. Two tests in `crates/fm-shoot/src/tests.rs` bind
images to the manual:
- `every_manual_image_has_a_scenario`: every `images/<name>.png` the manual
  references is a registered scenario;
- `no_orphan_manual_images`: every PNG in the folder is referenced.

So a new PNG and its reference land in the same commit. Nothing tests that
a referenced PNG exists, so check it yourself (acceptance below).

Today the folder holds 30 images: 19 `tarpack-*`, 5 `schedule-*` and 6
`pipeline-*`. They predate the GPUI cutover and were never regenerated
from the GPUI app.

**The new images and where they go.**

1. **Pipeline, Check database** (three clips of step 4's row). Put them
   under the manual's Check database paragraph in the Pipeline section, in
   this order:
   - `pipeline-dbcheck`, alt "Check database found three problems and wrote
     its report";
   - `pipeline-dbcheck-many`, alt "Ten problems listed, the rest counted
     and in the report";
   - `pipeline-dbcheck-noreport`, alt "The report could not be written, so
     the step does not pass".

   The six existing `pipeline-*` images now show five steps. They are
   replaced like every other image.

2. **Database Manager, the 25 `dbmanager-*` scenarios.** They go in the
   chapter M13 wrote. Place each image once, under the paragraph that
   describes the state it shows; the table below says what each shows.
   - Alt text says what the image shows in plain words, like the manual's
     other images (`![The Tar Packager with no manifest open](images/tarpack-empty.png)`).
   - If the chapter has no paragraph for a state, add at most one short
     lead-in sentence for its image. Do not rewrite M13's prose.
   - Every one of the 25 must be referenced, so that `no_orphan_manual_images`
     holds with all 25 committed.

   The table follows the committed renders (`docs/manual/images/`, from
   run 47443691896) and the example database (`examples/dbmanager/`): the
   book is "The Quiet Harbour", the publisher Northwind Press. Where the
   table and a rendered image disagree, the alt text follows the image.

   | Image | What it shows |
   | --- | --- |
   | `dbmanager-empty` | nothing open: the empty state with two recent databases (library.db, archive.db) and the config line |
   | `dbmanager-no-config` | a database open with no config file: the header line "No config file: everything is editable unless the database prevents it." and every table listed |
   | `dbmanager-tables` | the three panes: the table list, Authors' objects, no object open |
   | `dbmanager-object` | the book "The Quiet Harbour": its Author link, the ISBN set when created, the format enum, the read-only id, the Publisher link, pages and price |
   | `dbmanager-object-two-pane` | the same book in the two-pane layout |
   | `dbmanager-narrow` | one pane: the sheet with Back |
   | `dbmanager-picker` | the Author picker open on a book, searching "as": Castellan, Mira and Okafor, Tomas |
   | `dbmanager-validation` | inline problems on three fields (pages, price, Audiobook length) and the save bar "3 unsaved changes" |
   | `dbmanager-m2m` | the Genres checklist with "2 to add · 1 to remove" |
   | `dbmanager-link-fields` | a contributor being added with link fields (role, position) |
   | `dbmanager-link-remove` | on "Salt and Iron", a contributor unticked: removed with its fields, and Undo |
   | `dbmanager-create` | a new book: defaults filled in, Required tags, Create |
   | `dbmanager-conflict` | the conflict panel after a save: Yours / Now |
   | `dbmanager-pickable` | a lookup table's object (Northwind Press) opened from a link: read-only, with Back |
   | `dbmanager-referenced-by` | an author with "book · via Author · 2" opened |
   | `dbmanager-delete` | the delete dialog for an author, with its impact |
   | `dbmanager-delete-blocked` | the delete dialog when the delete is blocked |
   | `dbmanager-diagnostics` | the config problems panel: one error with line and column, one warning |
   | `dbmanager-readonly-config` | a config with a syntax error: everything read-only |
   | `dbmanager-config-reloaded` | after the automatic config reload: changes that no longer apply were removed |
   | `dbmanager-edit-config` | developer mode: Edit config, and the starter-config notice |
   | `dbmanager-backup` | the backup notice after the first save |
   | `dbmanager-leave` | the "Discard unsaved changes?" dialog |
   | `dbmanager-close-prompt` | the "Close FileManager with unsaved changes?" dialog |
   | `dbmanager-shortcuts` | the keyboard shortcuts list |

   If `crates/fm-shoot/src/scenarios/dbmanager.rs` registers a different
   set, follow the code. List the difference in the PR; it is a gap in
   dbmanager U14, so report it rather than writing scenarios.

**The Database Manager's Windows check.** `docs/dbmanager-e2e.md` (M13)
is a manual checklist. It must be run on Windows 11 with the CI exe copied
alone into a folder. An agent on Linux cannot run it. A human runs it, and
the results (build number, each item) go into the PR.

**The Pipeline's report file on Windows.** Owed since pipeline-dbcheck
M3's review (2026-12-03). A human checks these with the same exe in step 7,
on a folder holding exactly one SQLite database (`.db`), with a usable
Database Manager config at `%ProgramData%\FileManager\dbmanager.toml`
(the step checks nothing without one). Pipeline step 4, Check database, writes
`database-check-report.txt` in that folder through a temp file
(`.database-check-report.*.tmp`) that it then renames over the report.
Report each as pass or fail in the PR:
- with write denied to the user on the folder through its ACLs
  (Properties > Security, or `icacls <folder> /deny %USERNAME%:(W)`),
  the step does not pass, lists "The report database-check-report.txt
  could not be written in this folder: … Only the problems listed here
  are shown." first, and the folder holds no new file;
- with an earlier report in the folder, a new run replaces it; with that
  report open in an editor (Notepad, VS Code), the run replaces it or
  shows that same could-not-be-written problem; either way the file is
  never half-written and no `.database-check-report.*.tmp` file is left;
- the written report does not keep the temporary attribute:
  `(Get-Item database-check-report.txt).Attributes` in PowerShell does
  not include `Temporary`.

**Changed since L5 by the dependency upgrade (2026-12-07).** Several
pieces of work landed while `windows-build` was off and have never run
in it.
- **CI actions.** `actions/checkout` is now v7.0.1, `actions/upload-artifact`
  v7.0.2 (used only in `windows-build`) and `taiki-e/install-action`
  v2.90.16, all pinned by SHA. In `windows-build` they are unverified
  until this task's first run.
- **The side-by-side step runs `git` without the token.** From checkout
  v6 on, the auth header is no longer in `.git/config`. It lives in a
  file under `$RUNNER_TEMP`, linked by
  `includeIf "gitdir:<GITHUB_WORKSPACE>/.git"`. The side-by-side step's
  `git fetch --no-tags --depth=1 origin $env:BASE_SHA` and `git archive`
  run in the Dev Drive copy made by `.github/scripts/use-dev-drive.ps1`
  (`ci.yml`, about lines 308–311). That path does not match the
  `includeIf`, so they run unauthenticated. This works while the
  repository is public, because a reachable SHA can be fetched
  anonymously. If the fetch fails with an authentication error (for
  example, if the repository is private), fix it here in `ci.yml` or the
  script: run the fetch in `$GITHUB_WORKSPACE`, or have
  `use-dev-drive.ps1` re-point the credentials to the copy.
- **New GPUI.** The app now uses `gpui-pre` 0.3.16 and `gpui-component`
  0.13.0. The Windows DirectX renderer moved into a new, default-on crate,
  `gpui-pre-d3d11`, and its shaders changed: `alpha_correction.hlsl` was
  removed, and a depth buffer and quad culling were added. taffy 0.16,
  tiny-skia 0.12, usvg/resvg 0.49 and harfrust 0.12 came with it.
  **Expect real pixel drift** against the committed images: text
  anti-aliasing, gradients and icons, and possibly spacing. The human's
  side-by-side review (step 3) judges it; drift alone is not a failure.
- **`dumpbin /dependents`.** `d3d11.dll` and `d3dcompiler_47.dll` may now
  appear. They are Windows system DLLs and are allowed. The forbidden
  list is unchanged: `vcruntime*`, `msvcp*`, `api-ms-win-crt-*`, `zstd*`,
  `liblzma*`, `sqlite3*`, `WebView2Loader.dll`.
- **Checks no one has run on the new GPUI.** The human decided these wait
  for this task: the real window, the real file dialogs, and keyboard use
  of the Database Manager. They are in "What this run also confirms" and
  in step 7.

**What this run also confirms.** These items were owed since the layout
milestones L1–L3. Report each as pass or fail in the PR:
- the release exe links with the static CRT, and dumpbin lists no
  forbidden DLL;
- `filemanager-shoot.exe` is not in `target\release`;
- the self-check exits 0 from an empty folder, and the exe's icon is
  embedded (the self-check step's exe shows the icon in Explorer; a human
  can confirm it on the downloaded artifact);
- every scenario renders, and `--only no-such` exits non-zero;
- every `tarpack-*` full-window image is 1366×800, and `tarpack-loaded`
  shows the Owner and Actions columns with no hover;
- `determinism.txt` has no failing line;
- the self-check opens the window, draws, comes to the foreground and
  exits 0. CI shows the exit code. A human confirms the rest with the
  artifact exe in step 7;
- dumpbin lists no forbidden DLL; `d3d11.dll` and `d3dcompiler_47.dll`
  are allowed (see above).

**Rules that bind this task.**
1. Images are the harness's output, byte for byte: never edited, cropped or
   re-encoded by hand. All of them come from `run1` of one green
   `windows-build` run, on one commit. That commit is this PR's head,
   after the CI change, and it contains every task under "Depends on".
2. The human reviews the side-by-side images before any PNG is committed
   (step 3 below). Any `DIFFERENT:` line in `determinism.txt` is named in
   the PR.
3. The manual uses the light images only. `--dark` renders are not
   committed.
4. The manual's prose is not rewritten. This task adds image lines, alt
   text, and at most one lead-in sentence per new image.
5. No Rust code changes, except a fix that the first run proves necessary
   in CI or the scripts (see Risks). A scenario or view that renders wrong
   is reported, not fixed here: the scenarios and views belong to the
   ui-implementer.
6. Paths in docs are written as they are; this task adds no path handling.

## Files

Edit:
- `.github/workflows/ci.yml`: delete the `if: false` line under
  `windows-build:` and the three comment lines L5 added above it. Nothing
  else.
- `CLAUDE.md`: remove what L5 added, so that the `ci.yml` entry, the
  dumpbin note under Commands and the release-exe invariant describe a job
  that runs. Restore "the Windows two run in parallel". Also the Status
  paragraph's Database Manager sentence (its manual screenshots and Windows
  check "come later, with layout L6": say instead that its Windows check is
  `docs/dbmanager-e2e.md`) and the Layout entry for `docs/dbmanager-e2e.md`
  (run with the exe of a green `windows-build` run, not "the CI run that
  turns windows-build back on").
- `README.md`: remove L5's sentence that CI does not build the exe. Then
  re-read the whole "Running the portable exe" paragraph (it leads with
  "`FileManager-<version>-x64.exe` (the CI artifact, or
  `target/release/filemanager.exe` …)" and "GitHub downloads the CI
  artifact as …"). Those sentences must be true again with the job on.
  Fix any that are not.
- `docs/tarpack-e2e.md`: its header field "CI artifact name" and step 1
  ("Copy the CI artifact exe …") assume the exe is the CI artifact.
  pipeline-dbcheck M4 adds a parenthesis to each for while the job is
  off: "(or "local build" while CI's `windows-build` is off)" and "(while
  CI's `windows-build` job is off: `target\release\filemanager.exe` from
  `cargo build --release -p filemanager` on Windows)". Remove both, so
  the checklist names the CI artifact only. If M4 has not added them,
  check that the two lines read correctly and leave them.
- `docs/manual/screenshots/README.md`: remove "When on" and the "off
  since" clause from the CI bullet. Keep L5's corrected threshold wording.
- `docs/dbmanager-e2e.md`: its intro says the check is "run later, with
  the exe of the CI run that turns `windows-build` back on". Say instead
  that it is run with the exe of a green `windows-build` run.
- `docs/manual/images/*.png`: replace all 30, and add the 3
  `pipeline-dbcheck*` and the 25 `dbmanager-*`.
- `docs/manual/user-manual.md`: image lines only (rule 4).

Do not touch: `crates/**` (rule 5), `.github/scripts/**` unless the first
run proves a fix necessary, `docs/plans/`, `DESIGN.md`, `PRODUCT.md`.

## What to do

1. **Turn the job on.** Make the `ci.yml`, `CLAUDE.md`, `README.md`,
   `docs/tarpack-e2e.md`, `docs/dbmanager-e2e.md` and screenshots-README
   edits. Open the PR.
2. **First run.** Wait for `windows-build` on the PR's head.
   - If it fails, fix the cause in this PR when it is in `ci.yml` or
     `.github/scripts/`. A failure in Rust code, a scenario or a view is
     reported to the orchestrator with the log, and this task stops. The
     fix goes to the owner of that code, and this task resumes on a commit
     that contains it.
   - When it is green, put in the PR: the run's URL, the head commit, the
     step times, `determinism.txt` in full, and the pass/fail list under
     "What this run also confirms".
3. **Stop for review.** Report to the orchestrator:
   - the run URL;
   - that the `screenshots` artifact's `side-by-side/` folder is ready for
     the human's review;
   - that `run1` is ready for the ui-designer's `critique` of the
     `pipeline-*` and `dbmanager-*` renders, which pipeline-dbcheck U3 and
     dbmanager U14 owe.

   Commit no PNG until the orchestrator says the review is done. If the
   review leads to view or scenario fixes, they land first, in their
   owners' runs. Steps 2 and 3 then repeat on a commit that contains them.
4. **Take the images.** Download `run1` from the approved run's
   `screenshots` artifact:
   `gh api repos/{owner}/{repo}/actions/runs/{run_id}/artifacts`, then
   `gh api repos/{owner}/{repo}/actions/artifacts/{artifact_id}/zip > shots.zip`.
   Unzip it outside the repository. If artifacts cannot be downloaded in
   your environment, stop and ask the orchestrator for the `run1` folder.
   Copy into `docs/manual/images/`:
   - every PNG in `run1` whose name is already in the folder (all 30);
   - the 3 `pipeline-dbcheck*`;
   - the 25 `dbmanager-*`.

   Copy nothing else: `run1` also holds scenarios the manual does not use.
5. **Reference the new images** in `user-manual.md`, as "Context"
   describes.
6. **Second run.** Push. On the new run, check that `side-by-side/` shows
   every committed image identical to `run1`, and that `determinism.txt` has
   no failing line. Paste both results in the PR.
7. **The Windows check.** Ask the orchestrator for a human to run
   `docs/dbmanager-e2e.md` and the three checks under "The Pipeline's
   report file on Windows" with the second run's
   `FileManager-<version>-x64.exe`. The human also runs these, which the
   dependency upgrade left to this task:
   - `docs/gpui-dialogs-check.md`, with `cargo run -p fm-ui --example
     dialog_check -- <folder>` both without and with `--click`;
   - the exe started normally: the window opens, draws and comes to the
     foreground;
   - a keyboard-only pass through the Database Manager's reference picker,
     link checklists and save bar: reachable by Tab, operable by keyboard,
     focus visible.

   Record all results in the PR. Until they are in, the PR is not ready
   to merge.

## Acceptance criteria

- `ci.yml` differs from L5's version only by the removed `if: false` and
  its three comment lines. `windows-build` runs on the PR and is green.
- `CLAUDE.md`, `README.md`, `docs/manual/screenshots/README.md`,
  `docs/tarpack-e2e.md` and `docs/dbmanager-e2e.md` no longer say the job is off: `grep -rn
  "2026-12-03\|is off\|while CI" CLAUDE.md README.md docs
  --exclude-dir=plans` shows no line about `windows-build` being off (check
  each hit). `CLAUDE.md`'s `ci.yml` entry describes the
  three jobs as they run.
- The PR lists every PNG in `docs/manual/images/` with its SHA-256 from
  the artifact's `run1` and from the commit, and the two match. All of them
  come from one run, on the head commit that run built.
- `docs/manual/images/` holds exactly 58 PNGs: the 30 replaced, plus 3
  `pipeline-dbcheck*`, plus 25 `dbmanager-*`. Each is referenced by the
  manual, and every `images/<name>.png` the manual references exists. Check
  it with the command under "Tests". If U14 registered a different
  `dbmanager-*` set, the count follows the code and the PR says why.
- The three `pipeline-dbcheck*` images are under the Check database
  paragraph, in the order given. Each `dbmanager-*` image is in the
  Database Manager chapter, under the paragraph about its state.
- The PR holds: the human's side-by-side review outcome, `determinism.txt`
  from both runs, the "What this run also confirms" list, and the
  `docs/dbmanager-e2e.md` results, the three Pipeline report-file
  checks, the dialog check (with and without `--click`), the window
  check, and the Database Manager keyboard pass (step 7).
- `cargo test --workspace --locked` passes, `every_manual_image_has_a_scenario`
  and `no_orphan_manual_images` included.

## Tests proving completion

```sh
cargo fmt --all --check
cargo test -p fm-shoot --locked
cargo test --workspace --locked
# every referenced image exists, and the count:
grep -o 'images/[A-Za-z0-9_-]*\.png' docs/manual/user-manual.md | sort -u \
  | while read -r p; do test -f "docs/manual/$p" || echo "missing: $p"; done
ls docs/manual/images/*.png | wc -l    # 58
git diff --stat   # ci.yml, CLAUDE.md, README.md, tarpack-e2e.md, dbmanager-e2e.md, the screenshots README, user-manual.md, images
```

Proof on Windows: the two green `windows-build` runs, and the human's
`docs/dbmanager-e2e.md` results.

## Out of scope

- The scenarios and views, including the fixes from the critique. They
  belong to the ui-implementer, in their own runs.
- The dark images; running `docs/tarpack-e2e.md` (a release checklist, run when a
  release is cut). The dialog check is not a CI step, but the human runs
  it in step 7.
- Any change to the steps of `windows-build` beyond what its first run
  proves necessary.

## Risks

- **The job has rotted while it was off.** For example, the runner image,
  the stable toolchain, or a new dependency that imports a forbidden DLL.
  Fix `ci.yml` or script causes here. A forbidden DLL, or a link failure,
  is a backend bug: report it with the dumpbin output.
- **A render is wrong.** For example, a clamped window size, or a scenario
  that fails. The harness fails loudly on a wrong window size. A failing
  scenario is reported to its owner (rule 5), and this task waits.
- **New GPUI, never run on Windows in this job.** A real-window,
  dialog or renderer failure (a blank window, a dialog with no owner, a
  shader error) is a backend bug in the GPUI upgrade. Report it with the
  log; do not work around it here.
- **Determinism.** A `DIFFERENT: … (within tolerance …)` line passes CI.
  Name it in the PR. The human decides at review whether that image is
  acceptable.
- **Images go stale again.** A view change merged after the run makes the
  committed images out of date. Rule 1 keeps them consistent with one
  another. Merge this PR before the next change to a view.
