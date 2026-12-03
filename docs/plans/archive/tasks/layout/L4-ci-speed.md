# L4 — Faster CI (free changes only), a working image diff, and a determinism threshold

Status: done (archived). Previous status: approved (2026-12-03, human), with one change: CI stays on
`pull_request` only (no run on `main`), so PR runs save their own caches
(item 1).
Project: layout   Depends on: L3 (landed: PR #57, merged as 359fe3b; CI is
split into `linux`, `windows-test` and `windows-build`)

## Goal

Cut the Windows CI wall time with free changes only (no paid runners), with
every check, guard and test kept. Fix the screenshot image-diff helper, and
make the screenshot determinism check fail CI above a small threshold. Each
change comes with the CI step timing or log line that proves it.

## Context

### The workflow today (after L3)

`.github/workflows/ci.yml` runs on `pull_request` only. It has three jobs:

- **`linux`** (`ubuntu-latest`):
  - fmt, then the two clippy runs (`--workspace --exclude fm-shoot`, then
    `-p fm-shoot`);
  - the "Test data folder" step (`XDG_DATA_HOME=$(mktemp -d)`), then
    `cargo test --workspace --locked`, then "Tests must not touch the real
    user data folder";
  - the `cargo tree` guards: the domain crates and GPUI, fm-ui's
    dependencies, the release graph and `test-support`, and rfd.
- **`windows-test`** (`windows-2025`): the same two clippy runs; "Display
  resolution for the capture tests" (`.github/scripts/set-display.ps1`);
  `cargo test --workspace --locked`.
- **`windows-build`** (`windows-2025`), in this order:
  - `cargo build --release -p filemanager --locked`;
  - the `target\release\filemanager-shoot.exe` absence check;
  - dumpbin;
  - the self-check from an empty folder;
  - the display step;
  - "Screenshots": `cargo build -p fm-shoot --bin filemanager-shoot
    --locked`, two harness runs into `shots\run1` and `shots\run2`, a
    hash comparison that writes `shots\determinism.txt`, and the
    `--only no-such` negative control;
  - "Side-by-side images" (needs `github.event.pull_request.base.sha`);
  - the `screenshots` artifact (`if: always()`);
  - staging and uploading `FileManager-<version>-x64.exe`.

Every job uses `Swatinem/rust-cache@v2` with default inputs.
`.github/scripts/` holds `set-display.ps1` and `image-diff.ps1`.

### Measurements (PR #57's run on 696b2b3, cold cache)

- **The Rust cache missed on both Windows jobs.** rust-cache printed "No
  cache found":
  - its key includes the job id, and the jobs had just been renamed;
  - `windows-test` failed, so it never saved: rust-cache saves only on
    success by default.
- **`windows-test`, 17 min.** clippy took 3.7 min, then `cargo test
  --workspace` 12.7 min. Within the tests, `filemanager`'s binary took
  230 s and `fm-dbmanager`'s 158 s, and `cargo test` runs the test
  binaries one after another.
- **`windows-build`, 23 min.**
  - The release build took 12.3 min (5.7 min warm on PR #56).
  - "Screenshots" took 8.3 min, including the fm-shoot debug compile.
  - The post-job rust-cache save took 1–3 min.
- **`linux`, 4.5 min** (warm).
- **Before L3** (PR #56), the single warm Windows job took 29 min.

Later, on the first green L3 run (PR #57, merged as 359fe3b):

- **`image-diff.ps1` fails to compile on the runner.** The try/catch in
  "Screenshots" contained the failure, so the step did not fail:
  `error CS0012: The type 'IImage' is defined in an assembly that is not
  referenced. You must add a reference to assembly
  'System.Private.Windows.GdiPlus, Version=10.0.0.0'` at `new Bitmap(a)`.
  On the runner's PowerShell, `System.Drawing.Common` moved GDI+ types into
  `System.Private.Windows.GdiPlus` (and `System.Private.Windows.Core`).
  The script references only the assemblies of `Bitmap` and `Rectangle`.
- **Determinism.** 28 of 30 images were byte-identical across the two runs.
  The other two differ by 1–2 anti-aliased text pixels, with colour deltas
  up to about 40:
  - `tarpack-loaded` at (982,760), in the "Add at least" text;
  - `tarpack-dropped` at (427–428,135), in the "README.md" text.

  This is glyph rasterization noise, not state.

### Facts from the code (checked 2026-12-02)

- **The repository is public.** Standard GitHub-hosted runners cost nothing.
  The workflow has no `push` trigger, so CI never runs on `main`. GitHub
  scopes caches by ref:
  - a `pull_request` run can restore caches saved by its own PR or by the
    base branch (`main`);
  - it cannot restore another PR's cache.

  So **every new PR starts cold**. "Warm" happens only on a later push to
  the same PR. The human declined a run on `main` (2026-12-03), so this
  stays: each PR's first run is cold, and its later pushes are warm. That
  is a known cost.
- **Tests.** About 1,190 `#[test]` / `#[gpui::test]` functions:
  - `filemanager` 527, `fm-dbmanager` 303, `fm-tarpack` 161, `fm-ui` 93,
    `fm-shoot` 35, `fm-core` 22, `fm-schedule` 20, `fm-pipeline` 18,
    `task-plan-guard` 9 (`tests/cases.rs`);
  - no `#[ignore]`, one `should_panic`, no `harness = false` target;
  - no doc comment holds a code block, so there are **no doctests today**.
- **Process-per-test (cargo-nextest) is safe here.**
  - The process-wide state is `fm_ui::platform::path_loss`'s `LOGGER`
    (`OnceLock`, "installs once per process") and the `cfg(test)`
    `LOOKUP_THREADS` in `crates/filemanager/src/tools/tarpack/model.rs`.
    A fresh process per test only makes both more isolated.
  - Thread-locals (`fm_ui::probe`, `widgets/middle_path.rs`,
    `fm_dbmanager::tool::core`) are per test either way.
  - No test reads its thread name, `RUST_TEST_THREADS` or
    `CARGO_BIN_EXE_*`.
  - Zed, the source of GPUI, runs its `#[gpui::test]` suite under nextest.
- **The harness's capture tests** are the `#[cfg(windows)] mod capture` in
  `crates/fm-shoot/src/tests.rs`: `capture_writes_png`,
  `dark_run_writes_png`, `clip_crops_to_element_bounds`,
  `unknown_clip_fails_the_scenario` and
  `missing_click_selector_fails_the_run`.
  - Each calls `fm_shoot::run_scenario`, which opens a real 1000×700
    window and parks the real mouse cursor outside it
    (`crates/fm-shoot/src/cursor.rs`).
  - Under `cargo test` they run as threads of one process. Under nextest
    they would be separate processes with real windows and one shared
    cursor. **Run them one at a time** (a nextest test group). That is
    stricter than today, never looser.
- **The release build and the harness build share no artifacts.**
  - The release build is `--release` with `lto = true` and
    `codegen-units = 1` (root `Cargo.toml`), with default features.
  - The harness build is a debug build with `filemanager/test-support`,
    `fm-ui/test-support` and GPUI's `test-support`.
  - Profile and features differ, so every crate compiles twice. No profile
    change can merge them without either changing the shipped exe or
    unifying `test-support` into it, and both are forbidden.

  What is free: **run them at the same time** in separate target
  directories (item 7). The fat-LTO link of the release build is
  single-threaded for minutes, and the other cores sit idle during it.

### Rules that bind this task

- **No test is skipped, ignored, filtered out or weakened.**
  - No `--skip`, no `default-filter`, no retries (`retries = 0`). A flaky
    test that would pass on a retry stays red.
  - The number of tests run equals what `cargo test --workspace` ran.
- **Every guard step stays,** with its name and its logic:
  - fmt and both clippy runs (with `-D warnings`) in `linux` and
    `windows-test`;
  - the XDG "Test data folder" and "Tests must not touch the real user
    data folder" steps around the test run in `linux`;
  - the domain-crate, fm-ui, release-graph/`test-support` and rfd
    `cargo tree` guards;
  - the absence check, dumpbin and the self-check;
  - the harness's `--only no-such` negative control.
- **The release-exe invariants hold.**
  - The release exe is built only by `cargo build --release -p filemanager
    --locked`, in its own invocation, with default features.
  - `target\release\filemanager-shoot.exe` must not exist after it, and
    CI still checks that.
  - Nothing here adds a feature, a profile setting or a `RUSTFLAGS` that
    reaches the release build. A `RUSTFLAGS` variable would drop
    `.cargo/config.toml`'s `+crt-static`, so set none.
  - `CARGO_PROFILE_DEV_*` touches only debug and test builds.
- **Actions are pinned.**
  - Every action this task adds or edits is pinned by its full commit SHA,
    with a `# vX.Y.Z (YYYY-MM-DD)` comment.
  - Each one is at a release published **at least 14 days before** the PR
    is opened. Record each release date in the PR description.
  - The same rule applies to the cargo-nextest version:
    `tool: cargo-nextest@X.Y.Z`.
  - Actions this task does not otherwise touch (`actions/checkout@v5`,
    `dtolnay/rust-toolchain@master`, `actions/upload-artifact@v6`) stay as
    they are.
- **No paid or larger runners.** The runner labels stay `ubuntu-latest`
  and `windows-2025`.
- **Tests stay in temporary directories.** Moving `TEMP`/`TMP` to the Dev
  Drive moves where those directories live, not whether they are temporary.
- **Fail closed.** A CI speed tweak that cannot apply (Defender refuses)
  warns and carries on. A check that cannot run (the image diff) fails the
  job with a message naming why. Never let a check pass because it could
  not run.
- **Code style.** No Rust source changes are expected. If one turns out to
  be needed, fmt and clippy pedantic with `-D warnings` apply.
- **CLAUDE.md.** Update its Layout and Commands in this PR wherever this
  task changes them (the `ci.yml` entry, `.github/scripts/`, the new
  `.config/nextest.toml`). Change no other part of `CLAUDE.md`.

## The changes

Numbered so that the PR and its timings can refer to them.

### 1. Keep the cache on failure, and cancel superseded runs

The trigger stays `pull_request` only: no `push` trigger, no run on
`main` (the human, 2026-12-03). PR runs are the only runs, so they must
save their caches. Do not add `save-if`.

- Pin every `Swatinem/rust-cache` use (all three jobs) to a SHA, with
  `cache-on-failure: true`. A red run still saves what it compiled, so the
  PR's next push is warm even after a failure. That is what went wrong on
  PR #57: `windows-test` failed and saved nothing.
- When a later push restores the exact key (same `Cargo.lock`, toolchain
  and `CARGO_*` variables), rust-cache skips the save. So only a PR's
  first run, or a run after `Cargo.lock` changes, pays the 1–3 min
  post-job save.
- Keep the job ids `linux`, `windows-test` and `windows-build`. Renaming
  one re-colds its cache.
- "Side-by-side images" keeps `BASE_SHA: ${{
  github.event.pull_request.base.sha }}` unchanged. Every run is a PR run.
- Add workflow-level `concurrency`:

  ```yaml
  concurrency:
    group: ci-${{ github.event.pull_request.number }}
    cancel-in-progress: true
  ```

  A new push to a PR cancels that PR's superseded run. Runs of different
  PRs never cancel each other.

**Proof.**
- **First run of the L4 PR.** rust-cache logs "No cache found" (the new
  `CARGO_*` variables and paths change the key). Each job's post step logs
  that it saved, including the failed jobs if one fails.
- **The next push to the same PR.** Each rust-cache step logs a restore
  ("Cache restored from key …", a full hit when `Cargo.lock` is
  unchanged). The post step logs that the cache is up to date and skips
  the save.

### 2. Turn Windows Defender real-time scanning off (both Windows jobs)

New script, `.github/scripts/defender-off.ps1`, run as the first step of
both Windows jobs (before checkout is fine, after is fine; before any
cargo command is required). It:

- prints `Get-MpComputerStatus | Select-Object AMRunningMode,
  RealTimeProtectionEnabled` and `Get-MpPreference | Select-Object
  DisableRealtimeMonitoring, ExclusionPath`;
- runs `Set-MpPreference -DisableRealtimeMonitoring $true`;
- prints the status again.

If the cmdlets are missing or refuse (tamper protection, no Defender
service), it writes `::warning::` with the error and exits 0. It is a speed
tweak, not a check.

Why this matters even if the image already excludes its own drives: the
Dev Drive (item 3) gets a **new** drive letter, which no existing exclusion
covers. Record the printed `ExclusionPath` in the PR either way.

**Proof.**
- The before/after lines in the log.
- In the timing table (see "Acceptance criteria"): the release build, the
  test build and the `fm-dbmanager` test binary's time. The SQLite tests
  create, back up and delete many files, which is what real-time scanning
  slows down most.

### 3. A Dev Drive (ReFS) for the workspace, the target dir, `CARGO_HOME` and `TEMP` (both Windows jobs)

Use `samypr100/setup-dev-drive`, pinned (rules above).

- Size: 50 GB, dynamically expanding (VHDX), ReFS. Turn on the native
  Dev Drive designation if the pinned version offers it; a Dev Drive
  needs at least 50 GB.
- Use the input names documented at the pinned tag. The one output this
  task relies on is the drive's root in the `DEV_DRIVE` environment
  variable; confirm that name at the pinned tag.

Then a new script, `.github/scripts/use-dev-drive.ps1`, run right after
the action and before `dtolnay/rust-toolchain`:

- copies the checkout to the drive:
  `Copy-Item -Recurse $env:GITHUB_WORKSPACE "$env:DEV_DRIVE\ws"`. Include
  `.git`: "Side-by-side images" runs `git fetch` and `git archive` there.
  `actions/checkout` cannot clone outside `GITHUB_WORKSPACE`, so the copy
  is the established route; astral-sh/uv's CI does the same;
- appends to `$env:GITHUB_ENV`:
  - `FM_WS=<DEV_DRIVE>\ws`;
  - `CARGO_HOME=<DEV_DRIVE>\.cargo`;
  - `TEMP` and `TMP` = `<DEV_DRIVE>\tmp` (create the folder);
- prints `Get-Volume` for the drive (expect `FileSystemType` ReFS),
  `fsutil devdrv query <DEV_DRIVE>`, and the free space on `C:`.

`RUSTUP_HOME` stays where it is: the runner's preinstalled toolchains live
there, and moving it would download stable again on every run.

Every later `run:` step of both Windows jobs gets
`working-directory: ${{ env.FM_WS }}`. A job-level
`defaults.run.working-directory` cannot be used, because it is evaluated
before the step that sets `FM_WS`. Concretely:

- relative paths in steps (`target\release\…`, `target\debug\…`,
  `./.github/scripts/…`, `shots\…`, `dist-artifact\…`) then resolve on the
  drive unchanged;
- `actions/upload-artifact` paths are relative to `GITHUB_WORKSPACE`, not
  to the working directory. Write them as `${{ env.FM_WS }}/shots/` and
  `${{ env.FM_WS }}/dist-artifact/${{ env.ARTIFACT_NAME }}`;
- rust-cache gets `workspaces: ${{ env.FM_WS }}`. rust-cache resolves the
  workspace root to an absolute path and joins the relative target
  (default `target`). It reads `CARGO_HOME` from the environment, so its
  cached registry paths follow item 3's `CARGO_HOME`. Do not use
  `CARGO_TARGET_DIR` for this, and do not give rust-cache an absolute
  `-> <target>` path: it joins the target onto the root, so an absolute
  target produces a wrong path.

After `dtolnay/rust-toolchain` and the nextest install (item 4), add a
step "Toolchain on the Dev Drive" that prints `$env:CARGO_HOME`, `cargo
-V`, `(Get-Command cargo).Source` and `(Get-Command cargo-nextest).Source`.

**Fallback.** If moving `CARGO_HOME` breaks the toolchain or the nextest
install on the runner, keep `CARGO_HOME` at its default. Keep the
workspace, target and `TEMP` on the drive, and say so in the PR.

**Proof.**
- rust-cache's log lists its cache paths. They must name
  `<DEV_DRIVE>\.cargo\…` (or `C:\…\.cargo\…` with the fallback) and
  `<DEV_DRIVE>\ws\target`.
- `Get-Volume` shows ReFS.
- The compile steps' times against the baseline (see "Acceptance
  criteria").

### 4. cargo-nextest for the workspace tests (all three jobs)

Install with `taiki-e/install-action`, pinned, `tool: cargo-nextest@X.Y.Z`,
in every job, after the toolchain. Replace each `cargo test --workspace
--locked` with:

```
cargo nextest run --workspace --locked --profile ci
cargo test --doc --workspace --locked
```

- The doctest run stays, although there are no doctests today: a doctest
  added later must not go unrun. It reuses the libraries the nextest build
  compiled; record its time.
- In `linux`, the XDG "Test data folder" step stays before both commands,
  and "Tests must not touch the real user data folder" stays right after
  both. nextest passes the environment, including `XDG_DATA_HOME`, to
  every test process.
- In `windows-test`, the display step stays before the tests (the capture
  tests need it).

New file `.config/nextest.toml` at the workspace root:

```toml
[profile.ci]
# Report every failure, not only the first; never retry; no timeouts that
# kill a test (slow-timeout only reports).
fail-fast = false
retries = 0
slow-timeout = { period = "60s" }
failure-output = "immediate-final"

[test-groups]
# The harness's capture tests open real windows and move the one real
# mouse cursor: run them one at a time.
capture = { max-threads = 1 }

[[profile.default.overrides]]
filter = 'package(fm-shoot) & test(/^tests::capture::/)'
test-group = 'capture'
```

- `profile.ci` inherits the overrides of `profile.default`.
- Do not set `test-threads`. The default (logical CPUs) is the measured
  baseline; a later change may tune it with its own measurement.
- nextest matches `test()` against the full test path inside the crate.
  The capture tests live in `mod capture` inside fm-shoot's `mod tests`
  (`crates/fm-shoot/src/tests.rs`), so their names start with
  `tests::capture::`. A filter of `^capture::` matches nothing.
- Off Windows, the filter matches nothing (the module is
  `#[cfg(windows)]`). That is expected, not an error. Do not add
  `default-filter`.

`cargo test --workspace` stays the documented local command in `CLAUDE.md`.
Add one line saying that CI runs the same tests with `cargo nextest run
--workspace --profile ci` plus `cargo test --doc --workspace`.

**Proof.**
- **Same tests.** On Linux, `cargo nextest list --workspace --locked`
  (count the lines) equals the sum of `cargo test --workspace --locked --
  --list` counts. Paste both numbers in the PR.
- On `windows-test`, nextest's summary ("N tests run: N passed …")
  matches the sum of the `test result: ok. N passed` lines of the last
  `cargo test` run on Windows (PR #57's green run). If the Actions logs are not
  reachable from the implementer's session, put the nextest number in the
  PR and ask the coordinator for the old one.
- **Faster.** The test step's time, and nextest's slowest tests (its
  `SLOW` lines and per-test times), against the 12.7 min baseline
  (230 s + 158 s for the two big binaries).

### 5. Less debug info in CI's debug and test builds (all three jobs)

Set the job-level `env: CARGO_PROFILE_DEV_DEBUG: line-tables-only` in
`linux`, `windows-test` and `windows-build`.

- The `test` profile inherits `dev`, so test builds get it too.
- Backtraces keep file and line numbers.
- The MSVC linker writes much smaller PDBs, and the cache shrinks.
- It does not touch `[profile.release]`, so the release exe is unchanged
  (dumpbin and the self-check still prove it).
- rust-cache hashes `CARGO_*` variables into its key, so the first run with
  it is cold by design.

**Proof.** The compile parts of the clippy-free steps (test build, harness
build) against the baseline. Record rust-cache's logged cache size (there is
no earlier save to compare with).

### 6. Fix `image-diff.ps1`, and fail CI on a real determinism difference

**The human's decision (Q5, 2026-12-02).** CI fails if any image's size
differs between the harness's two runs, or if **more than 16 pixels**
differ. Up to 16 differing pixels is reported, not failed.

**6a. `.github/scripts/image-diff.ps1` compiles on the runner.**
- Reference every assembly the C# needs. After `Add-Type -AssemblyName
  System.Drawing`, touch `[System.Drawing.Bitmap]` so it loads. Then pass
  `-ReferencedAssemblies` the unique, non-empty `Location`s of:
  - `[System.Drawing.Bitmap].Assembly` and `[System.Drawing.Rectangle].Assembly`;
  - every non-dynamic assembly loaded in `[AppDomain]::CurrentDomain`
    whose name starts with `System.Drawing` or `System.Private.Windows`;
  - `System.Private.Windows.GdiPlus.dll` and
    `System.Private.Windows.Core.dll` from the folder of
    `[System.Drawing.Bitmap].Assembly.Location`, if they exist. They may
    not be loaded yet when `Add-Type` compiles.
- **Machine-readable output.** Keep the two human lines (sizes; differing
  pixels and box) and add one last line:
  `RESULT size=same|different pixels=<n> box=<x0>,<y0>-<x1>,<y1>|none`.
- **It fails loudly.** Any compile, load or decode error propagates:
  `$ErrorActionPreference = 'Stop'`, and the script exits non-zero. The
  header comment "Never fails" goes; the caller decides what a failure
  means.
- **`-SelfTest` switch.**
  - It draws two 8×6 bitmaps in a temp folder: white, and the same with
    two pixels changed at (1,1) and (6,4). It saves both as PNG, runs
    `Compare` and asserts `pixels=2 box=1,1-6,4`.
  - It also checks a 8×6 against an 8×7 PNG, which must give
    `size=different`.
  - It prints `image-diff self-test: ok`, or throws.

**6b. The determinism check becomes `.github/scripts/compare-runs.ps1`.**
Move the comparison loop out of the "Screenshots" step into this script.
Parameters: `-Run1`, `-Run2`, `-Out` (the `determinism.txt` path), and
`-MaxPixels` (default 16, the threshold's one home).

- Compare the **union** of PNG names in both folders:
  - a name missing from either folder: `MISSING in runN: <name>`, a
    failure;
  - equal hashes: `identical: <name>`;
  - otherwise run `image-diff.ps1`, parse its `RESULT` line, and write
    `DIFFERENT: <name>` followed by the helper's lines.
- **Verdict per differing pair:**
  - `size=different` fails;
  - `pixels > MaxPixels` fails;
  - `1..MaxPixels` passes, and the line says `(within tolerance: n ≤ 16)`.
- **Fail closed.** If the helper throws, exits non-zero or prints no
  parsable `RESULT` line, write `  diff failed: <error>` and **fail**,
  with the message `image diff failed for <name>; the determinism check
  cannot run`. No PNGs at all is a failure too: `no screenshots were
  written`.
- **Output.** Always write `determinism.txt` and print it before deciding.
  Then exit 1 with a summary naming each failing image and why, or exit 0.
  Keep the `identical:` and `DIFFERENT:` line prefixes; other plans read
  `determinism.txt` by them.
- **`-SelfTest` switch.** It builds pairs in a temp folder (through
  `image-diff.ps1`'s bitmap code, or its own `System.Drawing` calls) and
  asserts the verdicts:
  - an identical pair passes;
  - a pair with 2 differing pixels passes (reported);
  - a pair with 17 differing pixels fails;
  - a pair of different sizes fails;
  - a name missing from one folder fails.

  It prints `compare-runs self-test: ok`, or exits 1.

**6c. The "Screenshots" step** keeps its build line, its two harness runs
and its `--only no-such` negative control. Its order becomes:

1. `./.github/scripts/image-diff.ps1 -SelfTest`, then
   `./.github/scripts/compare-runs.ps1 -SelfTest`. Either failing fails the
   step: the gate must be proven working before it judges real images.
2. Build, then the two runs (a scenario that fails still fails the job, as
   today).
3. `compare-runs.ps1 -Run1 shots\run1 -Run2 shots\run2 -Out
   shots\determinism.txt`.
4. The negative control.
5. Exit non-zero if a scenario failed, or `compare-runs` failed. Name each
   reason. Run the negative control before exiting, as today.

The `screenshots` artifact upload keeps `if: always()`, so
`determinism.txt` and both runs are there to inspect when the step fails.

**Proof.**
- The step log shows both `self-test: ok` lines.
- With today's two noisy images, `determinism.txt` reads `DIFFERENT:
  tarpack-loaded.png` with a pixel count and a box near (982,760) and
  `(within tolerance …)`, and the same for `tarpack-dropped.png` near
  (427–428,135). It no longer says `diff failed`.
- The job is green with them.
- If a run happens to be fully identical, the self-tests are the proof
  that the helper works. Say so in the PR.

### 7. Build the harness while the release exe builds (`windows-build`)

**Outcome (2026-12-03): dropped.** Measured on warm runs of the L4 PR, the
overlap was slower than the same two builds one after the other.
`windows-build` took 10.8 min with it (2277c87) and 10.4 min without it
(74d023c). The two cargo runs probably compete for the runner's four
cores. 5dd6a03 went back to the old layout: one `target`, and the build
line back in "Screenshots". The rest of this section is the specification
as it was tried.

Replace the separate release build and the build line inside "Screenshots"
with one step, "Build the release exe and the harness (in parallel)":

- Start `cargo build -p fm-shoot --bin filemanager-shoot --locked` in the
  background:
  - with its own target directory, `CARGO_TARGET_DIR=target-shoot`, set
    for that process only;
  - output to `target-shoot.log`;
  - for example `Start-Process -PassThru -NoNewWindow
    -RedirectStandardOutput … -RedirectStandardError …`, or
    `Start-ThreadJob`.
- In the foreground, run `cargo build --release -p filemanager --locked`,
  unchanged and in its own invocation, into `target`.
- Wait for the background build. Print its log. Fail the step if either
  build failed, naming which one.

Then:

- The harness exe is `target-shoot\debug\filemanager-shoot.exe`. Update
  the three places that run it ("Screenshots" twice, the negative control,
  "Side-by-side images").
- "Screenshots" no longer builds.
- The absence check stays right after this step, unchanged. It checks
  `target\release\filemanager-shoot.exe`, which still must not exist, and
  now also cannot, since the harness builds elsewhere.
- rust-cache in `windows-build` gets two workspace entries:
  `${{ env.FM_WS }} -> target` and `${{ env.FM_WS }} -> target-shoot`.
- Two invocations, two target directories: features cannot unify between
  them. The release graph guard in `linux` keeps proving the release side.

**Keep it only if it pays.** Compare two **warm** runs of the L4 PR, so
the cache contents match:

1. Push item 7 first. That run is cold and saves both target
   directories.
2. Push again: the warm time with the overlap.
3. Push a commit that runs the same two builds, with the same two target
   directories, **one after the other** (the harness build moved after
   the release build, in the foreground): the warm time without the
   overlap.

Keep item 7 only if the job is at least 1.5 min faster with it.
Otherwise go back to the old layout (one `target`, the build line back in
"Screenshots"). Put both numbers in the PR either way.

**Result.**

| Warm run | `windows-build` | Build step | Screenshots |
|---|---|---|---|
| 2277c87, overlap | 10.8 min | 5.7 min (parallel) | 3.1 min |
| 74d023c, sequential, two target dirs | 10.4 min | 4.85 min (both builds) | 2.75 min |

Sequential was 0.4 min faster, so the 1.5 min bar was not met, and item 7
was dropped (5dd6a03).

## Files

Create:
- `.config/nextest.toml`
- `.github/scripts/defender-off.ps1`
- `.github/scripts/use-dev-drive.ps1`
- `.github/scripts/compare-runs.ps1`

Edit:
- `.github/workflows/ci.yml`
- `.github/scripts/image-diff.ps1`
- `CLAUDE.md`:
  - the `.github/scripts/` entry lists the four helpers;
  - the `ci.yml` entry says tests run under cargo-nextest, the Dev Drive,
    and the screenshot determinism
    threshold (a size change or more than 16 differing pixels fails);
  - a `.config/nextest.toml` entry;
  - the one Commands line from item 4.

Do not touch: any Rust source, `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`,
`[profile.release]`, any scenario, `.github/scripts/set-display.ps1`.

## Acceptance criteria

- `ci.yml` has every step it had before, by name or by a stated
  replacement:
  - test → nextest plus doctest (item 4);
  - the determinism loop → `compare-runs.ps1` (item 6);
  - with item 7 kept, the release build becomes the parallel build step.

  The PR lists the step names before and after.
- Every Windows `run:` step after the Dev Drive setup has
  `working-directory: ${{ env.FM_WS }}`. Every artifact path is prefixed
  with `${{ env.FM_WS }}`.
- Every action added or edited is pinned by SHA, with a version and date
  comment at least 14 days old. The PR lists each one with its release
  date, plus cargo-nextest's version and date.
- **All three jobs pass on the L4 PR,** on its first (cold) run and on a
  later (warm) push. On them:
  - nextest's test count equals the old `cargo test` count (item 4);
  - `linux`'s XDG guard passes;
  - the absence check, dumpbin and the self-check pass;
  - both self-tests print `ok`;
  - `determinism.txt` shows counts and boxes, not `diff failed`.
- **A timing table in the PR.** Rows: each changed step and each job's
  total, plus the post-job cache save. Columns: baseline (696b2b3, cold) |
  L4 PR first run (cold) | L4 PR later push (warm). The implementer fills
  in all three. For a warm baseline, the only measurement is PR #56's
  5.7 min release build. The baseline column and the L4 first run
  (879b3bf, cold, recorded 2026-12-03) so far:

  | Step | Baseline (696b2b3, cold) | L4 first run (879b3bf, cold) | L4 later push (2277c87, warm) |
  |---|---|---|---|
  | windows-test: clippy (both runs) | 3.7 min | — | — |
  | windows-test: tests | 12.7 min, `cargo test` (filemanager 230 s, fm-dbmanager 158 s) | nextest: 1176 tests in 6.1 min | — |
  | windows-test: total | 17 min | 10.1 min | 6.6 min |
  | windows-build: release build | 12.3 min (5.7 warm, PR #56) | 10.4 min, the parallel step (release exe and harness together) | 5.7 min, the parallel step |
  | windows-build: Screenshots | 8.3 min (harness compile included) | 2.6 min (no compile) | 3.1 min (no compile) |
  | windows-build: post cache save | 1–3 min | — | none (exact key restored) |
  | windows-build: total | 23 min | 14.9 min | 10.8 min |
  | linux: tests | — | nextest: 1171 tests in 3.3 min | — |
  | linux: total | 4.5 min (warm) | 6.0 min (cold) | 2.6 min |
  | **Wall time** | 23 min | **15 min** | **10.8 min** |

  - **The cells marked —** were not reported.
  - **Test counts.** Windows runs 5 more tests than Linux (1176 against
    1171): those are the five `#[cfg(windows)]` capture tests, and CI
    confirmed they ran in the `capture` group.
  - **Against the expected times.** The cold run is inside the expected
    15–17 min. The warm run beats the expected 11–12 min.
  - **What these runs used.** The warm numbers come from 2277c87, which
    still had item 7's overlap. The sequential comparison run, 74d023c,
    took 10.4 min, with `windows-build` as the long pole (item 7's
    "Result").
  - **The final layout.** 5dd6a03 is item 7 reverted to one `target`, and
    its run was cold. The final layout's own warm time is this PR's last
    run, the commit that records these numbers. The coordinator reports it
    after merging, for the archive note.

- **Expected, PR runs only.**

  | Run | `windows-test` | `windows-build` | `linux` | Wall time |
  |---|---|---|---|---|
  | A PR's first run (cold, saves its cache) | 12–14 min | 15–17 min (19–20 without item 7) | 8–10 min | **about 15–17 min** (today 23) |
  | Later pushes to the same PR (warm, exact key, no save) | 9–11 min | 9–12 min (11–13 without item 7) | about 4 min | **about 11–12 min**, 13 at most (today: not measured; 29 before L3) |

  A later push after a `Cargo.lock` change restores a partial cache and
  saves again, so it lands between the two rows.

  A result outside these ranges is not a failure of the task, but the PR
  explains which item fell short, from its step timings.

## Tests proving completion

- Local, on Linux, pasted into the PR:
  - `cargo fmt --all --check`;
  - both clippy runs with `-D warnings`;
  - `cargo nextest run --workspace --locked --profile ci` (install the
    pinned version locally) and `cargo test --doc --workspace --locked`,
    both green;
  - the test-count comparison from item 4;
  - `cargo nextest show-config test-groups --profile ci`, showing the
    `capture` group (empty on Linux, as expected);
  - `actionlint .github/workflows/ci.yml`, if available, otherwise a YAML
    parse (`python3 -c 'import yaml,sys;yaml.safe_load(open(sys.argv[1]))'
    .github/workflows/ci.yml`).
- On Windows CI (the L4 PR's run): everything in "Acceptance criteria".
  The self-tests in item 6 are the tests of the two PowerShell scripts.
  They run on every Windows run.
- Nothing is owed after merge: the L4 PR's own cold run and warm push
  give every number. The next PRs only confirm them.

## Out of scope

- Larger or paid runners (a human decision, not planned here).
- A `push` trigger or any run on `main`, and `save-if` (declined by the
  human, 2026-12-03).
- Changing `[profile.release]`, the release command, or anything that
  reaches the exe.
- Merging the release build and the harness build (impossible without
  touching the exe; see Context).
- Moving the screenshots into `windows-test`. It would make that job the
  long pole (about 13–14 min) to save `windows-build` about 4.
- Pinning the actions this task does not otherwise edit.
- `paths-ignore` for docs-only PRs. Required checks that never report
  would block merges.
- Tuning nextest's `test-threads`.
- Changing any scenario, or regenerating the manual's images.

## Risks

- **The Dev Drive action's inputs or outputs differ from this plan** (the
  input names, the `DEV_DRIVE` variable). Read the README at the pinned
  tag. The plan's requirements are what matters: ReFS, ≥ 50 GB dynamic,
  the drive root in an environment variable. The step "Toolchain on the
  Dev Drive" and rust-cache's logged cache paths show whether it worked.
  The `CARGO_HOME` fallback is in item 3.
- **Disk space.** The VHDX grows on `C:`. If `C:`'s free space (printed by
  `use-dev-drive.ps1`) is too small for a debug, test and clippy target of
  the GPUI app, the job fails with a disk-full error. Then lower the
  drive size or report it. Do not delete checks to make room.
- **A test that passed only by sharing a process with others.** None was
  found. If nextest turns one up, it is a real test-isolation bug: report
  it to the planner, do not add retries or skips.
- **Capture tests and the real cursor.** They are serialized by the
  `capture` group. If one still fails under nextest, report the failure
  text. Do not drop the group or the tests.
- **Defender cannot be turned off** on a future image. The step warns and
  the run is only slower. Nothing breaks.
- **The tolerance hides a real change.** A state change (hover, focus,
  scroll, a missing row) changes far more than 16 pixels, or the size.
  The threshold covers only the 1–2 px glyph noise seen so far. The count
  is printed for every differing pair, so creeping noise stays visible.
- **Cache budget.** Every PR saves its own caches: three jobs, several GB
  for each Windows job. The repository's 10 GB limit evicts the least
  recently used caches first, so an older PR left idle while others run
  may come back cold. That is a known cost of PR-only CI. Do not try to
  work around it in this task (no `save-if`, no main run).
- **Branch protection.** If it requires the checks by name, nothing
  changes: the job names are kept.
