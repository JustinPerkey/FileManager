# L5 — Turn off the `windows-build` CI job until the Database Manager is done

Status: done (archived). Previous status: approved (2026-12-03, human: the human gave the instruction
directly, "Postpone the screenshots and the exe until the database manager
is fully done").
Project: layout   Depends on: L4 (landed, 5c30236: `ci.yml` has the jobs
`linux`, `windows-test` and `windows-build`)

## Goal

Stop the `windows-build` job from running on pull requests, with every one
of its steps kept as it is, so that turning it back on is a one-line change;
and make `CLAUDE.md` and the two READMEs say so.

## Context

**The decision (the human, 2026-12-03).** No release exe and no
screenshots until the Database Manager is fully done. Its last task is the
Database Manager's documentation (gpui-migration M13). A closing task,
layout L6, turns the job back on after that and regenerates every manual
image. This task only turns the job off.

**What `windows-build` does today** (`.github/workflows/ci.yml`, the third
job). On `windows-2025`, on a Dev Drive with Defender off, it:
- builds the release exe;
- checks that `target\release\filemanager-shoot.exe` does not exist;
- runs `dumpbin /dependents` on the exe;
- runs the exe's self-check from an empty folder;
- sets the display resolution;
- runs the screenshot harness twice and compares the runs
  (`compare-runs.ps1`);
- builds the side-by-side images (this step reads
  `github.event.pull_request.base.sha`);
- uploads the `screenshots` artifact and `FileManager-<version>-x64.exe`.

**What keeps running.**
- `linux`: fmt, both clippy runs, nextest and doctests, the test-data-folder
  guard, and the dependency checks, including "GPUI test-support must not
  reach the release graph" (`cargo tree` with
  `--target x86_64-pc-windows-msvc`; it needs no Windows).
- `windows-test`: both clippy runs on MSVC, the display step, and nextest,
  including the harness's capture tests and every scenario's `steps_play`
  test. Scenario code in `crates/fm-shoot` is therefore still compiled and
  tested on Windows. Only the manual's PNGs and the exe stop being produced.

**Mechanism (planner decision).** Use a job-level `if: false`, with a
comment that names the decision and the task that removes it.
- Why not `workflow_dispatch`: it would also run `linux` and `windows-test`
  on a manual run. It would also leave the side-by-side step without
  `github.event.pull_request.base.sha`, so that step would fail on every
  manual run. Running the harness by hand is done on a Windows machine
  instead (below).
- A job skipped by `if: false` reports as "Skipped". GitHub treats a
  skipped required check as passing, so a branch rule that requires
  `windows-build` does not block merges.

**What stops being checked in CI while it is off.** Say this in
`CLAUDE.md`. The release build and its link (static CRT), the dumpbin list,
the harness-absence check in `target\release`, the self-check, and the
screenshot determinism gate. The dependency-graph checks in `linux` still
run.

**Rules that bind this task.**
- Keep the job id `windows-build`, its `runs-on`, `env` and every step byte
  for byte. The diff to `ci.yml` is the `if:` line and its comment, and
  nothing else.
- Do not touch `linux` or `windows-test`, the trigger (`pull_request`
  only), `concurrency`, or `.github/scripts/`.
- `CLAUDE.md` always describes the tree: its `ci.yml` entry, the
  Commands note about dumpbin, and the release-exe invariant must stay true
  with the job off.
- Copy is not touched (no `text.rs`).

## Files

Edit:
- `.github/workflows/ci.yml`: the `windows-build` job only.
- `CLAUDE.md`: the `.github/workflows/ci.yml` entry under Layout, the
  dumpbin note under Commands, and one clause in the release-exe invariant.
- `README.md`: the "Running the portable exe" paragraph.
- `docs/manual/screenshots/README.md`: the CI bullet.

Do not touch: anything under `crates/`, `devtools/`, `.github/scripts/`,
`docs/plans/`, the manual's text or images.

## What to build

1. **`ci.yml`.** Directly under `windows-build:` and above its existing
   comment, add:

   ```yaml
     windows-build:
       # Off since 2026-12-03 (the human's decision): no release exe and no
       # screenshots until the Database Manager is done. Every step below is
       # kept; layout L6 deletes this `if:` and its comment to turn it back on.
       if: false
       # The shipped exe and the screenshots. ...(existing comment unchanged)
   ```

   Use the same indentation as the job's other keys.

2. **`CLAUDE.md`, Layout, the `.github/workflows/ci.yml` entry.** Keep the
   description of `windows-build`'s steps. After it, add that the job is
   **off** (`if: false`) since 2026-12-03, the human's decision: no exe or
   screenshots until the Database Manager is done; that its steps are kept;
   and that layout L6 turns it back on. Change "the Windows two run in
   parallel" so it no longer claims both run, for example "`windows-test`
   (and `windows-build`, when on) run on a ReFS Dev Drive…". Keep the entry
   in the file's existing column style.

3. **`CLAUDE.md`, Commands, the `+crt-static` bullet.** "The Windows CI job
   runs `dumpbin /dependents` … then uploads
   `FileManager-<version>-x64.exe`" becomes the `windows-build` job, with
   "(off since 2026-12-03; see Layout)" after it. Until it is back, check a
   release exe by hand on Windows: `cargo build --release -p filemanager`,
   then `dumpbin /dependents target\release\filemanager.exe`.

4. **`CLAUDE.md`, Invariants, the release-exe bullet.** "CI checks the
   dependency graph for `test-support` and asserts that
   `target\release\filemanager-shoot.exe` does not exist" stays, with the
   second half qualified: the absence check is in `windows-build`, which is
   off until the Database Manager is done. The `linux` job's graph check
   still runs. Do not reword the rule itself.

5. **`README.md`.** In "Running the portable exe", after the sentence that
   names the CI artifact, add: CI does not build the exe for now (since
   2026-12-03, until the Database Manager is done); build it with
   `cargo build --release -p filemanager` on Windows.

6. **`docs/manual/screenshots/README.md`.** The bullet "CI (the
   `windows-build` job) runs it twice …" becomes true for the job when it
   is on. Start it with "When on, CI (the `windows-build` job; off since
   2026-12-03 until the Database Manager is done) runs it twice…". Correct
   the stale parenthesis "(a difference is reported, not failed)" to what
   `compare-runs.ps1` does since L4: a size change or more than 16
   differing pixels fails; 1–16 pixels is reported. Add that, while the job
   is off, the images come from a local run on Windows at 100% scale (the
   command at the top of that README).

## Acceptance criteria

- `git diff .github/workflows/ci.yml` shows only the added comment lines
  and `if: false` under `windows-build:`.
- `ci.yml` is valid YAML. Check it with
  `python3 -c "import yaml,sys; d=yaml.safe_load(open('.github/workflows/ci.yml')); assert d['jobs']['windows-build']['if'] is False; print(sorted(d['jobs']))"`.
  It prints `['linux', 'windows-build', 'windows-test']`. If `actionlint`
  is available, it reports nothing.
- On the PR, GitHub shows `windows-build` as Skipped, and `linux` and
  `windows-test` run and pass. Paste the check-run list in the PR, for
  example from `gh api repos/{owner}/{repo}/commits/{sha}/check-runs`.
- `CLAUDE.md`, `README.md` and `docs/manual/screenshots/README.md` say the
  job is off, since when, why, and that layout L6 turns it back on. No
  sentence in them still claims that CI builds the exe or the screenshots
  on every PR.
- Nothing outside the listed files changes.

## Tests proving completion

No Rust changes. Run locally and paste the output into the PR:

```sh
cargo fmt --all --check
python3 -c "import yaml; d=yaml.safe_load(open('.github/workflows/ci.yml')); assert d['jobs']['windows-build']['if'] is False; print(sorted(d['jobs']))"
git diff --stat   # ci.yml, CLAUDE.md, README.md, docs/manual/screenshots/README.md
```

The PR's own CI run is the proof: `windows-build` is Skipped, and the other
two jobs pass.

## Out of scope

- Turning the job back on, regenerating or committing images, and the
  Windows end-to-end checks. All of that is layout L6, after the Database
  Manager is done.
- Any change to the steps of `windows-build`, to the scripts, or to the
  harness.
- `docs/tarpack-e2e.md` (a manual checklist, run at release time).

## Risks

- **A release regression goes unseen.** For example, a dependency that
  pulls in a DLL, or a link failure with `+crt-static`. Accepted by the
  human. `windows-test` still builds and links the debug test binaries on
  MSVC, and `linux` still checks the release dependency graph. L6's first
  run catches the rest, and a failure there is fixed in L6's PR.
- **The job rots.** Actions pinned by SHA do not move. `windows-2025` or
  the `dtolnay/rust-toolchain@master` stable channel can change. L6 expects
  to fix whatever its first run reports.
