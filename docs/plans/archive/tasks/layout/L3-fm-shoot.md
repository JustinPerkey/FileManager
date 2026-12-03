# L3 — Split out `fm-shoot`; the app's `shoot` feature becomes `test-support`

Status: done (archived). Previous status: approved (2026-12-02, human); amended the same day at the human's
request: CI "split and merge" (the Windows job split in two, the harness
tests folded into the workspace test run; see "CI after this milestone").
Amended again the same day at the human's request: the screenshot capture
fix (a CI display large enough for 1366×800, a loud size check, and
deterministic captures; see "The screenshot capture fix"). It blocks
committing the regenerated manual PNGs, so it lands in this milestone.
Amended a third time the same day after review of the first two commits
(c71c29f, 696b2b3): five gaps, fixed in one follow-up commit; see "Review
follow-up".
Project: layout   Depends on: L2 (landed: `crates/fm-ui` exists)

## Goal

Move the screenshot harness from `crates/filemanager` into its own crate,
`crates/fm-shoot` (lib `fm_shoot`, bin `filemanager-shoot`). Rename the
app's feature `shoot` to `test-support`, and make the workspace, CI and
docs keep the harness and `test-support` out of the release exe. Speed CI
up while doing it: split the Windows job into two parallel jobs, and run
the harness tests in the same `cargo test` as the workspace, so the app is
compiled for tests once, not twice. Every check CI has today stays.

Fix the screenshot captures while the harness and `ci.yml` are open: the
CI display is enlarged so every scenario renders at its requested size, the
harness fails loudly when a window comes out at another size, and no hover
state from the real mouse cursor leaks into a capture, so the harness's two
CI runs produce byte-identical PNGs.

## Context

### Today (after L1 and L2)

- **The app crate.** `crates/filemanager` is package and binary
  `filemanager`, lib `fm_app`.
  - Its feature `shoot` turns on GPUI and `gpui_platform` `test-support`,
    `dep:image`, `dep:rusqlite`, `dep:tempfile` and `fm-ui/test-support`.
  - `[[bin]] filemanager-shoot` (`src/bin/filemanager-shoot.rs`) has
    `required-features = ["shoot"]`.
  - `src/shoot/` holds `mod.rs` (Scenario/Step API, `run_scenario`,
    `scenarios()`), `steps.rs`, `cli.rs`, `compare.rs`, `tests.rs`, and
    `scenarios/{mod,pipeline,schedule,tarpack}.rs`.
- **What the harness uses from the app:**
  - `AppSetup` (`for_tests`, `with_closed_worker_gate`), `init_app` and
    `open_main_window`;
  - `app::shell::{Shell, test_support::open}`;
  - `tools::{build, ToolId}` and `tools::<tool>::fixtures::*Fixture`.

  From fm-ui it uses `fm_ui::theme` (`set_override` for `--dark`) and
  `fm_ui::probe`.
- **Code inside the app** under `cfg(any(test, feature = "shoot"))`:
  - `app/dirs.rs`: the real-folder functions panic, and
    `user_documents_dir` is fake;
  - `jobs` gate use;
  - `lib.rs`: `AppSetup::for_tests`, `closed_worker_gate`;
  - `tools/mod.rs` and each `tools/<tool>/mod.rs`: `BackendSet::fixtures`
    and the fixture backends;
  - `tools/dbmanager/{backend,model}.rs`.

  About 50 lines in all. `grep -rn 'feature = "shoot"' crates/filemanager`
  lists them.
- **`shoot/tests.rs` paths.** It reads
  `concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/manual/user-manual.md")`
  and `CARGO_MANIFEST_DIR/../../docs/manual/images`. `crates/fm-shoot` is at
  the same depth, so both stay valid.
- **CI** (`.github/workflows/ci.yml`):
  - linux runs `cargo clippy --workspace …`, `cargo test --workspace …`,
    then `cargo clippy -p filemanager --features shoot --all-targets`,
    `cargo test -p filemanager --features shoot`, and the release-graph
    check (its negative control uses `--features shoot`);
  - windows runs the same, then:
    - `cargo build --release -p filemanager`;
    - the `target\release\filemanager-shoot.exe` absence check;
    - dumpbin;
    - the self-check;
    - "Screenshot harness lint and tests" (`-p filemanager --features shoot`);
    - "Screenshots": `cargo build -p filemanager --features shoot --bin
      filemanager-shoot`, then runs `target\debug\filemanager-shoot.exe`;
    - "Side-by-side images".

### Design

- **`crates/fm-shoot/Cargo.toml`:**
  - lib `fm_shoot` (`src/lib.rs`, the old `shoot/mod.rs`);
  - `[[bin]] name = "filemanager-shoot"`, path `src/main.rs` (the old
    `src/bin/filemanager-shoot.rs`);
  - dependencies:
    - `filemanager = { path = "../filemanager", features = ["test-support"] }`;
    - `fm-ui = { path = "../fm-ui", features = ["test-support"] }`;
    - `gpui` and `gpui_platform` with `test-support`;
    - `image`, and `tempfile`/`rusqlite` if the harness itself uses them;
  - `[dev-dependencies]` as its tests need;
  - `[lints] workspace = true`, workspace package fields.
  - No `required-features`: the crate is the gate.
- **The app's feature.** Rename `filemanager`'s `shoot` feature to
  `test-support`. Every `feature = "shoot"` in `crates/filemanager` becomes
  `feature = "test-support"`. `test-support` keeps:
  - `fm-ui/test-support`;
  - `dep:rusqlite` and `dep:tempfile` (the dbmanager fixtures);
  - GPUI `test-support` **only if** code left in the app needs it (for
    example `app::shell::test_support`). Otherwise that moves to fm-shoot.

  `dep:image` moves to fm-shoot; update the comment on `image` in the root
  `Cargo.toml`. Remove the `[[bin]] filemanager-shoot` and `src/bin/` from
  the app.
- **Visibility.** Items the harness uses that are `pub(crate)` today
  become `pub`, under `#[cfg(any(test, feature = "test-support"))]` where
  they are test-only. For example `app::shell::test_support` and the
  fixture types. Do not widen anything else.
- **Workspace.**
  - Add `default-members` to the root `Cargo.toml`, listing every member
    except `crates/fm-shoot`, so a bare `cargo build --release` at the root
    never unifies `test-support` into the app.
  - A comment says why, and that a new crate is added to the list.
  - `members` stays `["crates/*", "devtools/*"]`.
- **Why clippy excludes fm-shoot from its workspace run, and tests do
  not.** `fm-shoot` is a member, so `--workspace` unifies
  `filemanager/test-support` on for that one cargo invocation.
  - **Clippy** must still lint the app's release code paths, the ones
    under `cfg(not(any(test, feature = "test-support")))` (for example the
    real-folder branches of `app/dirs.rs`). Those vanish when the feature
    is on, so clippy keeps two runs: `--workspace --exclude fm-shoot`
    (the app without the feature) and `-p fm-shoot` (the harness, and the
    app with it). Clippy runs are check builds and cost little.
  - **Tests** are folded into one run, `cargo test --workspace --locked`.
    The app's test build then has `test-support` on, which changes nothing
    for its unit tests (they compile with `cfg(test)`, which already turns
    on every `cfg(any(test, feature = "test-support"))` item, and its
    dev-dependencies already turn on `fm-ui/test-support` and GPUI's
    `test-support`). It saves compiling the app, fm-ui and GPUI a second
    time for `-p fm-shoot` (the "shoot tests" step: 4.1 min of the current
    ~20-minute Windows job).
  - **Why this is safe for the release exe.** Cargo unifies features per
    invocation and per profile: the test run is its own invocation in the
    dev/test profile. The release exe comes from a separate
    `cargo build --release -p filemanager --locked`, which selects only
    `filemanager` and so never sees fm-shoot's request for `test-support`.
    The release-graph check (`cargo tree -p filemanager …`, below) and the
    `filemanager-shoot.exe` absence check prove it on every run, as today.
  - **What to verify while folding.** Before switching CI, check that no
    test of `crates/filemanager` depends on `test-support` being **off**:
    an integration test under `crates/filemanager/tests/` or a doctest
    (they link the lib built without `cfg(test)`, so the feature now
    reaches them). Today there is no `tests/` folder; if one exists when
    this runs, or a doctest relies on the release path, report it in the
    PR. A debug `target/debug/filemanager(.exe)` built by the test run
    carries `test-support` and panics at startup (`app::dirs`) by design;
    nothing runs it (the self-check uses `target\release`).
- **CI after this milestone.** Keep every check the current `ci.yml` has;
  only where they run and how they are grouped changes.
  - **linux** (one job, as today):
    - `cargo fmt --all --check`;
    - `cargo clippy --workspace --exclude fm-shoot --all-targets --locked -- -D warnings`;
    - `cargo clippy -p fm-shoot --all-targets --locked -- -D warnings`;
    - the test data folder (`XDG_DATA_HOME`), then **one**
      `cargo test --workspace --locked` (the harness tests included), then
      "Tests must not touch the real user data folder";
    - the domain-crate GPUI check, the fm-ui dependency check (L2), the
      release-graph check and the rfd check.
  - The release-graph check:
    - its positive check stays `cargo tree -p filemanager` (no features)
      for `gpui-pre` and `fm-ui`;
    - its negative control becomes `cargo tree -p fm-shoot …` (must show
      `test-support`);
    - add `cargo tree -p filemanager -i fm-shoot`, which must match nothing
      (the app never depends on the harness).
  - **windows**, split into two jobs that run in parallel, both
    `runs-on: windows-2025`, each with its own checkout, toolchain and
    `Swatinem/rust-cache@v2` (its default cache key includes the job id,
    so the two caches stay separate: keep that, since the two jobs build
    different things):
    - **`windows-test`** (lint and tests; the only place the
      `#[cfg(windows)]` code is linted and tested):
      - `cargo clippy --workspace --exclude fm-shoot --all-targets --locked -- -D warnings`;
      - `cargo clippy -p fm-shoot --all-targets --locked -- -D warnings`
        (was half of "Screenshot harness lint and tests");
      - `cargo test --workspace --locked` (the fold: replaces both
        `cargo test --workspace` and the harness's `cargo test`).
    - **`windows-build`** (the shipped exe and the screenshots):
      - `cargo build --release -p filemanager --locked`;
      - the `target\release\filemanager-shoot.exe` absence check, right
        after the release build and before anything else is built;
      - dumpbin;
      - the self-check;
      - **new:** "Display resolution for the screenshots" (see "The
        screenshot capture fix", part (a));
      - "Screenshots": `cargo build -p fm-shoot --bin filemanager-shoot
        --locked` (dev profile; the exe is still
        `target\debug\filemanager-shoot.exe`), the two runs, the
        determinism list, the `--only no-such` negative control;
      - "Side-by-side images";
      - the screenshots artifact and the exe artifact
        (`FileManager-<version>-x64.exe`), unchanged.
    - **Action versions.** Every job (`linux`, `windows-test`,
      `windows-build`) uses `actions/checkout@v5`, and every upload uses
      `actions/upload-artifact@v6`, as `ci.yml` does today (the v4
      versions ran on the deprecated Node 20 runtime);
      `Swatinem/rust-cache@v2` is already on Node 24. Add no action that
      declares Node 20 (`runs.using: node20` in its `action.yml`); check
      any new one before adding it. `upload-artifact@v6` cannot upload to
      the same artifact name twice in a run, so each name is uploaded by
      exactly one step of one job: `screenshots` and the exe
      (`FileManager-<version>-x64.exe`), both only in `windows-build`.
      `windows-test` and `linux` upload nothing; any upload added later
      needs a new, unique name.
    - The jobs share nothing and need no `needs:`. A PR needs both green
      (if branch protection names the old `windows` check, the PR lists
      the new names `windows-test` and `windows-build` for the human to
      update the rule).
  - **Expected time** (from the current run: test 6.4 min, shoot tests
    4.1, release 3.4, screenshots 2.7, on a job of about 20 minutes):
    `windows-test` ≈ setup + clippy + one test run of about 7 minutes;
    `windows-build` ≈ setup + release 3.4 + a fresh dev build of the
    harness (it used to reuse the test build's artifacts; unmeasured,
    likely 3–4 min) + screenshots 2.7 + dumpbin, self-check, artifacts.
    Both should land near 11–12 minutes, so the Windows wall time drops
    from about 20 to about 12. Linux loses the separate harness test
    compile too. Report the measured times in the first PR run after
    Actions is back.
- `app/dirs.rs`'s doc says the main `filemanager` binary built with
  `--features shoot` panics at startup by design. Make it
  `--features test-support`, and say the harness is `fm-shoot`. Its source
  guard `no_direct_system_dirs` also scans `CARGO_MANIFEST_DIR/../fm-shoot/src`.

### The screenshot capture fix

**What the CI screenshots of PR #55 showed** (the windows job's
`screenshots` artifact):

1. **Clamped window.** Every Tar Packager scenario (`SIZE` = `(1366.0,
   800.0)` in `scenarios/tarpack.rs`) rendered at 1024×720, and its clipped
   images shrank with it (`buildbar` 832×96, `dev-result` and
   `result-partial` 769×354, `dev` 769×91). Pipeline and Schedule
   (1000×700) were correct. Cause: the GitHub Windows runner's display is
   about 1024×768, and Windows clamps a window to the screen. In
   `tarpack-loaded` the table's Owner and Actions columns are scrolled off.
   Nothing failed: the harness never compares the window it got with the
   size it asked for.
2. **Non-deterministic images.** Two PNGs differ between the harness's two
   runs: `tarpack-loaded` (bounding box 640,694–641,695) and
   `tarpack-dropped` (427,135–429,136), 1–2 px each. `tarpack-loaded` also
   shows a hover highlight on the `ca.pem` row although its steps
   (`SelectTool`, `WaitFor("tarpack-header")`, `WaitIdle`) never move the
   pointer: the real mouse cursor sits over the window (the runner's
   cursor is near the screen centre, and the window is centred), so the OS
   sends the window real mouse moves.

**The human's decision (2026-12-02): enlarge the CI screen.** The planned
1366×800 images stay; no scenario size changes. Three parts:

**(a) CI: set the display before the harness runs.** In `windows-build`,
a new step **"Display resolution for the screenshots"** (`shell: pwsh`)
runs right before "Screenshots". (The review follow-up moves its body into
a script that `windows-test` runs too; see "Review follow-up", item 1.)

- It sets the primary display to a mode of **at least 1600×900** (try
  1920×1080 first, then 1600×900, then the largest mode the adapter lists
  that is at least that size). Why more than 1366×800: the scenario size
  is the window's *client* area; the title bar and frame add about 40 px of
  height and 16 px of width, and the cursor must be parked on the screen
  outside the window (b), so the screen must be strictly larger than the
  window.
- Route: `Add-Type` a small C# class over `user32.dll`
  (`EnumDisplaySettings` with a `DEVMODE` struct to list the modes,
  `ChangeDisplaySettingsEx(null, ref devmode, IntPtr.Zero,
  CDS_UPDATEREGISTRY, IntPtr.Zero)` with `DM_PELSWIDTH | DM_PELSHEIGHT`
  to set one; `DISP_CHANGE_SUCCESSFUL` is 0). If that returns an error for
  every candidate, try the `Set-DisplayResolution -Width … -Height …
  -Force` cmdlet (present on Windows Server images) as a fallback. Both
  routes are standard; which one works on `windows-2025` is proven only on
  the next CI run.
- It then **reads the resolution back** (for example
  `[System.Windows.Forms.Screen]::PrimaryScreen.Bounds` after
  `Add-Type -AssemblyName System.Windows.Forms`, or `GetSystemMetrics`
  `SM_CXSCREEN`/`SM_CYSCREEN` through the same C# class) and prints it:
  `display: <width>x<height> (before: <width>x<height>)`. It also prints
  the modes it tried and each return code, so a failure can be diagnosed
  from the log alone.
- It **fails the job** (`exit 1`, with a `Write-Error` naming the
  resolution it got) if the result is smaller than 1600×900. It does not
  depend on (c): the harness's own check would catch a small screen too,
  but this step names the cause sooner.
- The display scale must stay 100% (the harness already fails otherwise);
  the step does not touch DPI.

**(b) The harness: deterministic captures.** Put this in a new module
`crates/fm-shoot/src/cursor.rs` (`pub(crate)`), called from `lib.rs`'s
`run_scenario`/`drive`:

- **Park the cursor before the window opens.** In `run_scenario`, inside
  the `.run(...)` closure and before `open_main_window`, move the real
  cursor to a point of the primary display that is outside the rectangle
  the window will occupy (GPUI centres it: `Bounds::centered(None, size,
  cx)` in `fm_app::open_main_window`; allow a margin of 64 px around that
  rectangle for the frame and title bar). Then the window never sees the
  real cursor and no hover, tooltip or cursor shape depends on it.
  Hover from a scenario's own `Click` steps (synthetic `MouseMoveEvent`s
  through `Window::dispatch_event`) is unaffected: it is part of the
  scenario and is the same in every run.
- **Pure geometry, tested on Linux.** `fn park_point(screen: Rect, avoid:
  Rect) -> Option<(i32, i32)>` (a plain struct of `i32` x, y, width,
  height in physical pixels; no GPUI or Win32 types) returns the first
  screen corner (top-left, top-right, bottom-left, bottom-right, each one
  pixel inside the screen) that is outside `avoid`, or `None` if `avoid`
  covers all four.
- **Windows-only effect.** `#[cfg(windows)] fn park(point)` calls
  `SetCursorPos` and reads back `GetCursorPos`, and returns an error if
  they differ. Use the workspace `windows` crate (already pinned at 0.62
  with `Win32_Foundation` and `Win32_UI_WindowsAndMessaging`; add it to
  `crates/fm-shoot/Cargo.toml` under `[target.'cfg(windows)'.dependencies]`
  as `windows = { workspace = true }`, so `Cargo.lock` gains no version).
  The `unsafe` call carries a `// SAFETY:` comment. On other platforms the
  module's effectful function is a no-op returning `Ok(())` (capture is
  Windows only anyway).
- **Check it held.** In `drive`, next to the existing 100%-scale check
  after `FIRST_FRAME`, read the cursor again (Windows only) and fail the
  scenario if it is inside the window's bounds (`Window::bounds()`, screen
  coordinates): `the mouse cursor is over the window at (<x>, <y>);
  captures would show hover state`. If `park_point` returns `None`, fail
  the scenario the same way: `no point of the <w>x<h> display is outside
  the window; the display is too small for a <w>x<h> scenario`.

**(c) The harness: fail loudly on a wrong window size.** In `drive`, after
`FIRST_FRAME`, beside the scale check, compare `Window::viewport_size()`
(logical pixels, at scale 1.0 already checked) with the scenario's `size`
(pass `scenario.size` into `drive`). If either dimension is **smaller**
than requested (compare after rounding both to whole pixels), the scenario
fails with:

```
window client area is <aw>x<ah>, the scenario asks for <rw>x<rh>; the display is too small (or the window was resized)
```

The harness already prints `FAIL <scenario>: <reason>` and exits non-zero
when any scenario fails (`cli.rs`), so the line names the scenario, the
requested and the actual size. Put the comparison in a pure function
`fn check_client_size(requested: (f32, f32), actual: (f32, f32)) ->
Result<(), Failure>` in `lib.rs` so Linux tests cover it. A window larger
than requested is not a failure (it cannot happen with a fixed
`Windowed` bounds, and a crop would still be right).

**Diagnosing the 1–2 px differences.** The cursor is the likely cause of
the `tarpack-loaded` hover, but the two tiny boxes may have another cause.
After (a)–(c), the next CI run's `shots\determinism.txt` must list only
`identical:` lines. If a `DIFFERENT:` line remains:

- Extend the CI determinism loop (diagnostics only, it still does not fail
  the job) to print, for each `DIFFERENT` pair, the size of both images and
  the bounding box and count of the differing pixels. PowerShell with
  `System.Drawing.Bitmap` (`Add-Type -AssemblyName System.Drawing`) is
  enough; do not add a harness flag for it.
- Map the box to the element under it in the run1 image (open the
  artifact) and check, in this order: a scrollbar (gpui-component fades its
  scrollbars in and out on a timer: at 1024×720 `tarpack-loaded` had a
  horizontal scrollbar near y≈694, which disappears at 1366×800); a text
  caret (inputs blink on a timer); a hover or press transition; a timed
  state the scenario waits for with `Step::Wait(ms)` (`tarpack-dropped`
  waits 200 ms after `Drop`, and the synthetic drop at the window centre
  leaves the pointer there).
- If the cause is a timer the harness cannot control, report it in the PR
  with the box and the element, and leave the scenario unchanged (scenario
  content is the ui-implementer's; the planner routes a fix). Do not mask
  it by cropping, blurring or retrying.

**Order inside this milestone.** Do the move and the CI split first, then
this fix as its own commit in the same PR, so the move stays a pure move in
review.

### Review follow-up (2026-12-02)

The review of c71c29f and 696b2b3 found five gaps. Fix them in **one
follow-up commit** on the same branch; nothing else in this plan changes.

1. **The capture tests need the enlarged display too (P1).**
   `crates/fm-shoot/src/tests.rs` has `#[cfg(windows)] mod capture`: five
   tests that call `run_scenario` on real windows (1000×700 scenarios).
   With the fold, they run in `windows-test`'s `cargo test --workspace`,
   and that job has no display step. On the runner's ~1024×768 screen, the
   window rectangle grown by `cursor::MARGIN` (64 px) covers every corner,
   `park_point` returns `None`, and all five tests fail.
   - Move the display code out of `ci.yml` into **one script**,
     `.github/scripts/set-display.ps1`. It takes `-MinWidth` and
     `-MinHeight` (defaults 1600 and 900). If the display is already at
     least that large, it logs it and changes nothing. Otherwise it keeps
     today's behaviour: 1920×1080 first, then 1600×900, then the largest listed mode at least
     that large, with `Set-DisplayResolution -Force` as the fallback; it
     prints the resolution before and after, each mode tried and its return
     code; it exits non-zero below the minimum. The C# (`Add-Type`) lives in
     the script (or in a `.cs` file beside it that the script loads), not
     in `ci.yml`.
   - `windows-test` runs it in a step **"Display resolution for the
     capture tests"** (`shell: pwsh`, `./.github/scripts/set-display.ps1`)
     **before** `cargo test --workspace --locked`.
   - `windows-build`'s "Display resolution for the screenshots" step runs
     the same script, still right before "Screenshots".
   - `ci.yml` then contains no `ChangeDisplaySettings` or `DEVMODE` text
     (one home for it).
   - Do not skip, `#[ignore]` or shrink the capture tests, and do not
     lower `MARGIN` to make them pass on a small screen.
2. **The source guard must cover fm-shoot (P2).** This plan already says
   it ("Its source guard `no_direct_system_dirs` also scans
   `CARGO_MANIFEST_DIR/../fm-shoot/src`"), and c71c29f missed it. In
   `crates/filemanager/src/app/dirs.rs`'s `no_direct_system_dirs`, add a
   third `rs_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../fm-shoot/src"), &mut files)`
   beside the `../fm-ui/src` one, with a comment that the harness cannot
   resolve real folders either.
3. **Two older review notes (P3).**
   - `every_tool_after_the_first_waits_for_its_view`
     (`crates/fm-shoot/src/tests.rs`) hard-codes `ToolId::Pipeline` as the
     tool that needs no `WaitFor`. Use the registry's first tool instead.
     The order lives only in `fm_app::tools::build` today, which needs a
     window. Add `pub const ALL: [ToolId; 4]` on `ToolId` in
     `crates/filemanager/src/tools/mod.rs` (display order), make
     `registry_order_and_labels` assert that `build`'s ids equal
     `ToolId::ALL`, and have the fm-shoot test compare with
     `ToolId::ALL[0]`. (This touches the app's `tools/mod.rs`, the
     implementer's file; it is the only app change in this follow-up
     besides `dirs.rs`.)
   - The doc comment of `test_player` (`crates/fm-shoot/src/steps.rs`)
     says it stands in for the real player. Add that its `WaitIdle` is a
     fixed 100 ms pass of the loop (`pass(vcx, 100)`), which only
     approximates the real `WaitIdle` (three presented frames, each after
     a 30 ms pause), so a scenario that passes under `test_player` can
     still fail to settle in the real harness.
4. **Fast pixel diagnostics (P3).** The determinism loop in `ci.yml`
   compares PNGs with `Bitmap.GetPixel` per pixel, which takes minutes per
   1366×800 pair. Replace it with a C# helper compiled by `Add-Type`
   that uses `Bitmap.LockBits` (`PixelFormat.Format32bppArgb`, read both
   buffers with `Marshal.Copy`, compare `int`s) and returns the sizes,
   the bounding box and the count of differing pixels. Put it in
   `.github/scripts/` next to `set-display.ps1` (for example
   `image-diff.ps1`, called by the loop for each `DIFFERENT` pair). The
   output lines and the rule stay: diagnostics only, a difference never
   fails the job. A size mismatch is reported as such without a pixel
   comparison.
5. **A stale invariant (P3, cheap: do it here).** `CLAUDE.md`'s invariant
   says "both CI jobs run clippy with `-D warnings` … and the windows job
   covers `#[cfg(windows)]` code". There are now three jobs. Change that
   sentence to: the `linux` and `windows-test` jobs run clippy with
   `-D warnings`, so a pedantic finding fails the build, and
   `windows-test` covers `#[cfg(windows)]` code. Touch no other invariant
   (the docs milestone rewrites them).

Also add `.github/scripts/` to `CLAUDE.md`'s layout (one line: the
PowerShell helpers CI runs: display resolution, image diff).

### Docs

`CLAUDE.md`:
- Layout: a `crates/fm-shoot/` block replaces the app's `src/shoot/` and
  `src/bin/` entries; the app's block names feature `test-support`.
- Commands:
  - `cargo run -p fm-shoot --bin filemanager-shoot -- --out shots`;
  - `cargo clippy -p fm-shoot --all-targets -- -D warnings`;
  - the workspace clippy line with `--exclude fm-shoot`; the test line
    `cargo test --workspace` (it runs the harness tests too, and is safe:
    the release build is its own `-p filemanager` invocation);
  - the release command `cargo build --release -p filemanager`.
- Layout: the `.github/workflows/ci.yml` line names the jobs `linux`,
  `windows-test` (clippy, tests) and `windows-build` (release build,
  dumpbin, self-check, screenshots, artifacts), the Windows two in
  parallel.
- The existing invariant bullet "The release exe never contains GPUI's
  `test-support` or the screenshot harness: the release build is `cargo
  build --release -p filemanager` with default features, and CI asserts
  `target\release\filemanager-shoot.exe` does not exist". Add: "the harness
  is the `fm-shoot` crate, not a default member". Leave the other
  invariants for the docs milestone.

Also:
- `docs/manual/screenshots/README.md` (commands; scenario path
  `crates/fm-shoot/src/scenarios/`; API in `crates/fm-shoot/src/lib.rs`;
  the feature wording);
- `README.md` if it names the harness;
- `docs/gpui-test-ledger.md`: extend L2's header line with `shoot::` tests
  living in `crates/fm-shoot` (one line, no row rewrites).
- `docs/manual/screenshots/README.md` also says: the display must be larger
  than the biggest scenario (1366×800 client area; CI sets at least
  1600×900), the harness fails a scenario whose window is smaller than
  requested, and it parks the mouse cursor outside the window, so do not
  move the mouse during a local run.
- `CLAUDE.md`'s `crates/fm-shoot/` layout entry mentions `cursor.rs` (parks
  the cursor; the harness's one `unsafe` call, Windows only), and the
  `ci.yml` line mentions the display-resolution step in `windows-build`.

### Rules

- `git mv` for every moved file.
- No behaviour change in the harness (same flags, output lines, exit
  codes, 60 s child timeout), **except** the capture fix: the cursor is
  parked, and two new failure reasons (wrong window size, cursor over the
  window) can appear in the existing `FAIL <name>: <reason>` lines.
- fmt and clippy pedantic with `-D warnings`.
- Tests stay in temp dirs.
- The release exe never contains `test-support` or the harness.
- `Cargo.lock` adds `fm-shoot`, with no version changes.
- `CLAUDE.md` describes the tree after the change.

## Files

- **Create:** `crates/fm-shoot/Cargo.toml`; `crates/fm-shoot/src/cursor.rs`
  (the capture fix).
- **Move:**
  - `crates/filemanager/src/shoot/mod.rs` → `crates/fm-shoot/src/lib.rs`;
  - `shoot/{steps,cli,compare,tests}.rs` → `crates/fm-shoot/src/`;
  - `shoot/scenarios/` → `crates/fm-shoot/src/scenarios/`;
  - `src/bin/filemanager-shoot.rs` → `crates/fm-shoot/src/main.rs`.
- **Edit:**
  - root `Cargo.toml` (`default-members`, the `image` comment);
  - `crates/filemanager/Cargo.toml`;
  - `crates/filemanager/src/lib.rs` (drop `pub mod shoot`);
  - every `feature = "shoot"` site in `crates/filemanager`;
  - the visibility of harness-used items;
  - `app/dirs.rs` (doc, guard scope);
  - `crate::` → `fm_app::` / `fm_ui::` imports in the moved files. In
    `scenarios/` (the ui-implementer's), import lines only.
  - `crates/fm-shoot/src/lib.rs` for the capture fix (`check_client_size`,
    the cursor calls in `run_scenario` and `drive`) and its tests in
    `crates/fm-shoot/src/tests.rs`;
  - `.github/workflows/ci.yml` (also the new "Display resolution for the
    screenshots" step and the determinism diagnostics), `Cargo.lock`, `CLAUDE.md`,
  - review follow-up: create `.github/scripts/set-display.ps1` and the
    image-diff helper beside it; edit `.github/workflows/ci.yml`,
    `crates/filemanager/src/app/dirs.rs` (guard scope),
    `crates/filemanager/src/tools/mod.rs` (`ToolId::ALL` and its test),
    `crates/fm-shoot/src/tests.rs`, `crates/fm-shoot/src/steps.rs` (doc
    only), `CLAUDE.md` (the clippy invariant sentence, the scripts line);
    `docs/manual/screenshots/README.md`, `docs/gpui-test-ledger.md` (header
    line).
- **Do not touch:** `docs/plans/**`; `DESIGN.md`, `PRODUCT.md`; scenario
  content; the domain crates; fm-ui beyond what a compile error forces
  (report it).

## Acceptance criteria

- `crates/fm-shoot` exists; `crates/filemanager` has no `src/shoot/`, no
  `src/bin/`, no `filemanager-shoot` target, and no `feature = "shoot"`
  anywhere (`grep -rn '"shoot"' crates/` is empty).
- `cargo metadata --no-deps`:
  - package `filemanager` has targets lib `fm_app` and bin `filemanager`
    only;
  - package `fm-shoot` has lib `fm_shoot` and bin `filemanager-shoot`;
  - `default-members` excludes `fm-shoot`.
- `cargo build --release -p filemanager` on Linux produces no
  `target/release/filemanager-shoot` (the Linux analogue of the CI check;
  show `ls target/release` in the PR).
- The release-graph check passes with the new negative control. The app's
  graph does not contain `fm-shoot`.
- `fm_shoot`'s tests pass on Linux, including `every_manual_image_has_a_scenario`
  and `no_orphan_manual_images`, which read `docs/manual/` through the
  manifest-relative paths.
- Every Linux CI step passes locally (output in the PR).
- `ci.yml` has jobs `linux`, `windows-test` and `windows-build`, and no
  `cargo test -p fm-shoot` step; every check of today's `ci.yml` is still
  in one of them. The PR has a table: each old step → its new job and step.
- Every job uses `actions/checkout@v5`; every upload is
  `actions/upload-artifact@v6` with a name no other step uploads; no
  action in `ci.yml` declares Node 20.
- `cargo test --workspace --locked` runs the `fm_shoot` tests (their names
  appear in its output) and every test of the other crates.
- **Capture fix, in code:**
  - `fm_shoot::check_client_size` exists and `drive` calls it after
    `FIRST_FRAME` with the scenario's `size`; a smaller window fails the
    scenario with the message above (scenario, requested and actual size
    in the `FAIL` line), and the harness exits non-zero.
  - `run_scenario` parks the cursor (`cursor.rs`) before
    `open_main_window`; `drive` fails the scenario if the cursor is over
    the window; on non-Windows both are no-ops.
  - `crates/fm-shoot/Cargo.toml` takes `windows` from the workspace, under
    `[target.'cfg(windows)'.dependencies]`; `Cargo.lock` gains no version.
  - No scenario's `size`, steps or `clip` changes.
- **Capture fix, in CI:** `windows-build` has the step "Display resolution
  for the screenshots" right before "Screenshots"; it prints the
  resolution before and after and the modes it tried, and exits non-zero
  if the result is below 1600×900. The determinism loop prints, for each
  `DIFFERENT` pair, both sizes and the differing pixels' bounding box and
  count, and still does not fail the job on a difference.
- **Review follow-up:**
  - `.github/scripts/set-display.ps1` exists and is the only home of the
    display code; `windows-test` runs it before `cargo test --workspace
    --locked`, `windows-build` before "Screenshots"; `grep -n
    'ChangeDisplaySettings\|DEVMODE' .github/workflows/ci.yml` is empty.
  - `no_direct_system_dirs` scans `crates/fm-ui/src` **and**
    `crates/fm-shoot/src` (explicit criterion). Check it bites: put
    `UserDirs::new` in a scratch line of an fm-shoot source file, see the
    test fail naming that file, remove the line (say so in the PR).
  - `ToolId::ALL` exists; `registry_order_and_labels` checks `build`
    against it; `every_tool_after_the_first_waits_for_its_view` names no
    `ToolId::Pipeline` (`grep -n 'ToolId::Pipeline' crates/fm-shoot/src/tests.rs`
    shows no hit in that test).
  - `test_player`'s doc states the fixed 100 ms `WaitIdle` and that it only
    approximates the real wait.
  - `ci.yml` contains no `GetPixel`; the image diff uses `LockBits` in the
    helper under `.github/scripts/`.
  - `CLAUDE.md`'s clippy invariant names `linux` and `windows-test`, not
    "both CI jobs" / "the windows job".

## Tests proving completion

```sh
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets --locked -- -D warnings
cargo clippy -p fm-shoot --all-targets --locked -- -D warnings
cargo test --workspace --locked          # the harness tests included (the fold)
cargo build --release -p filemanager --locked && ls target/release
```

Plus the CI cargo-tree steps, run by hand.

New tests in `crates/fm-shoot/src/tests.rs` (they run on Linux, inside the
workspace test run):

- `client_size_smaller_fails`: `check_client_size((1366.0, 800.0),
  (1024.0, 720.0))` is an `Err` whose text contains `1024x720` and
  `1366x800`; also each dimension alone smaller (`(1366.0, 720.0)`,
  `(1024.0, 800.0)`) fails.
- `client_size_exact_or_larger_passes`: equal sizes pass; `(1366.4,
  800.0)` against `(1366.0, 800.0)` passes (rounding); a larger window
  passes.
- `park_point_avoids_the_window`: for a 1920×1080 screen and a centred
  1382×840 window plus margin, the point is a corner outside the window;
  for a window covering the whole screen, `None`; for a window touching
  the top-left corner, the next free corner is chosen.
- `failure_names_the_scenario`: the `FAIL <name>: <reason>` line the CLI
  prints for a failed child carries the scenario name (extend the existing
  CLI test if one covers the `FAIL` line; do not duplicate it).

On Linux, none of this can show the clamp or the hover; that is Windows
only (below).

Review follow-up, on Linux: `cargo test --workspace --locked` passes with
the extended guard, the new `ToolId::ALL` check and the changed fm-shoot
test. The PowerShell scripts cannot run on Linux CI; if `pwsh` is
available locally, run `image-diff` on two small PNGs (one pixel apart)
and paste its output; otherwise list it under "Only Windows can confirm".

**Only Windows can confirm** (list in the PR; owed until Windows CI is
back):
- that the two Windows jobs run in parallel and both pass, and their times;
- the full windows jobs:
  - MSVC clippy;
  - the release build;
  - the absence of `target\release\filemanager-shoot.exe`;
  - dumpbin;
  - self-check;
- `cargo run -p fm-shoot --bin filemanager-shoot -- --out shots`
  rendering every scenario, plus `--only no-such` exiting non-zero;
- `--compare`.
- **The capture fix** (the next CI run of `windows-build`; report each in
  the PR, or in a follow-up comment once Actions runs):
  - the "Display resolution" step's log shows which route worked and a
    resulting resolution of at least 1600×900;
  - every `tarpack-*` full-window image in the artifact is 1366×800, the
    clipped ones are wider than before (`buildbar` wider than 832), and
    Pipeline and Schedule images are still 1000×700;
  - `tarpack-loaded` shows the Owner and Actions columns and no hover
    highlight on any row;
  - `shots\determinism.txt` lists only `identical:` lines; if not, the
    diagnostics above and the cause found (or the box and element, if the
    cause is a timer the harness cannot control);
  - no scenario fails with the new size or cursor reasons.
  - review follow-up: `windows-test`'s display step logs at least
    1600×900 and the five `capture` tests pass there; the image-diff
    helper finishes in seconds per pair (if any pair differs).
  The manual's regenerated PNGs are committed only after this run is
  green (that is a later task, not this milestone).

## Merging

Windows CI is down (a GitHub Actions outage). The human decided on
2026-12-02 that this milestone merges on **the Linux checks above plus
review**, without waiting for Windows.
- Do not hold the PR for Windows.
- Do not try to run the Windows job some other way.
- List in the PR every item under "Only Windows can confirm"; they are
  checked when Actions returns.

## Out of scope

- Changing any scenario, flag or output (the capture fix adds failure
  reasons and a CI step, nothing else).
- Committing regenerated manual PNGs (`docs/manual/images/`); that waits
  for the CI run that proves the capture fix.
- Making a determinism difference fail the job (it stays reported only).
- Splitting fm-ui further.
- Rewriting the other invariants, the agent roles and "Adding a tool" (the
  docs milestone that follows).

## Risks

- **Feature unification.** Anyone who runs `cargo build --release
  --workspace` gets an app built with `test-support`. It panics at startup
  (`app::dirs`), so it cannot ship silently. The documented release command
  is `-p filemanager`, and `default-members` protects the bare command.
- **The fold hides a release-path compile error in tests.** With
  `test-support` on in the test run, code only compiled without the
  feature is not built by `cargo test`. It is still built by the clippy
  run without fm-shoot and by the release build, so a break there still
  fails CI.
- **Harness-only API widening.** Keep new `pub` items behind
  `cfg(any(test, feature = "test-support"))`, so the release lib's API does
  not grow.
- **The display cannot be changed on the runner.** If neither route
  changes the hosted runner's resolution (no adapter mode that large, or
  the session is not interactive), the new step fails the job with the
  modes it saw. Do not lower the scenario sizes or loosen the size check;
  report it in the PR so the planner can take it back to the human (the
  alternatives then are smaller images or a different capture route).
- **Both Windows jobs change their own runner's display.** Each job has
  its own VM, so the two steps do not interfere; the script must be
  idempotent (a display already large enough is left as is and logged).
- **Parking the cursor on a developer's machine** moves their mouse during
  a local run; the screenshots README says so.
- **CI step and job names** referenced by docs (`docs/manual/screenshots/README.md`
  says "the windows job"): keep the step names; update the doc to
  `windows-build`.
