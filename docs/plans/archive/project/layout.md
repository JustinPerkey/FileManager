# Project plan: a crate layout for the GPUI app (layout)

Status: done (archived 2026-12-07: every task landed on main by 2f914a8; what was left open is carried to [`../../project/followups.md`](../../project/followups.md)). Previous status: **approved (2026-12-02, human)**, with the answers to Q1–Q4 in
§8. L0 was dropped the same day (§5). Written 2026-12-02 by the planner.
Amended the same day at the human's request: CI "split and merge" in L3
(§3.4, §3.9). Amended again the same day: the screenshot capture fix in L3
(§3.11), then L3's review follow-up (§3.11, last bullet).
Extended the same day, after L3 landed (PR #57, 359fe3b), at the human's
request: L4, a CI speed-up with free changes only, the image-diff fix and
the determinism threshold (§3.12; Q5 answered, §8.1; Q6 open, §8.2).
L4 approved by the human on 2026-12-03 with one change: CI stays on
`pull_request` only, with no run on `main` (§3.12, item 1; §8.1).
2026-12-03, later: the human decided "Postpone the screenshots and the exe
until the database manager is fully done". L5 turns `windows-build` off,
and L6 turns it back on after the last Database Manager task and
regenerates every manual image (§3.13; both approved by the human the same
day, since the human gave the instruction directly).

Task plans: [`../tasks/layout/`](../tasks/layout/).

## 1. Request

From the human, through the coordinator, on 2026-12-02: reorganize the
project so it makes sense for a GPUI app. The human made two choices:

1. **Layered crates.**
   - Move the app from `apps/filemanager` to `crates/filemanager`, and drop
     `apps/`.
   - Split out `fm-ui`: theme, widgets, platform, jobs, and whatever else
     every tool shares. The planner decides where `app/path.rs`, `probe.rs`,
     the fonts and the assets go.
   - Split out `fm-shoot`, the dev-only screenshot harness, with its binary.
   - Keep the domain crates as they are (`fm-core`, `fm-tarpack`,
     `fm-schedule`, `fm-pipeline`, `fm-dbmanager`). Their tests stay free of
     GPUI.
2. **Redraw the agent roles by crate.**
   - The implementer owns the domain crates and the app's models, backends
     and text.
   - The ui-implementer owns the views, widgets, theme and scenarios.
   - The boundary between them is the model and text API.
   - `CLAUDE.md`, the `.claude` and `.codex` agent files (kept in sync), the
     invariants and `devtools/task-plan-guard` all follow the new paths.

Constraints the human set:

- The release exe still never contains the harness or GPUI's
  `test-support`, and CI still asserts that `filemanager-shoot.exe` is not
  in `target\release`.
- The probe `.tag()` mechanism (test and harness builds only) keeps working
  across crates.
- `fm_app` stays a lib target, unless a better name is decided now.
- The following move with the files: the static CRT, the dumpbin check,
  `.cargo/config.toml`, CI paths, the test-support check, the `include_str!`
  paths and the `CARGO_MANIFEST_DIR`-relative paths.
- Tools never import each other.
- **Windows CI is down** (a GitHub Actions outage). Merges happen without CI
  until it is back. Linux verification must stay meaningful, and each plan
  says what only Windows can confirm.
- Sequencing: this runs before gpui-migration M10, and M10 then documents
  the new layout. U15 (the theme follow-up) may run before or after; this
  plan says which. The pipeline-dbcheck and dbmanager task plans need their
  paths updated.

## 2. Facts from the code (2026-12-02, after caeeabb)

- **Same depth.** `apps/filemanager` and `crates/<name>` sit at the same
  depth. So every `include_str!("../../../../../examples/…")`,
  `CARGO_MANIFEST_DIR/../../docs/…`, `../../DESIGN.md` and
  `ancestors().nth(2)` (the workspace root) stays valid after the move
  without an edit. The same holds for `crates/fm-ui` and `crates/fm-shoot`.
  The path dependencies `../../crates/fm-core` resolve too, but are
  shortened to `../fm-core`.
- **What the shared modules depend on inside the app** (`crate::` uses):
  - `theme/`: only `fonts`.
  - `widgets/`: `theme`, `fonts`, `assets`, `app::probe`, and `app::text`
    (`CANCEL`, in `widgets/dialog.rs`).
  - `platform/` and `jobs.rs`: nothing outside themselves.
  - `app/path.rs`, `app/probe.rs`, `fonts.rs` and `assets.rs`: nothing.
  - None of them uses `tools`, `app::shell` or `lib.rs` items. **`fm-ui` can
    be cut out without breaking a cycle.**
- **What stays in the app.** `app/dev_mode.rs` and `app/guard.rs` use
  `app::shell` and `tools`, so they stay. `app/dirs.rs` (the only resolver
  of real folders) is used by tool backends, so it stays too. `app/drop.rs`
  (`DropTarget`) is the shell-to-tool contract, so it stays with the shell.
- **The harness** (`src/shoot/`, `src/bin/filemanager-shoot.rs`) uses these
  app items:
  - `AppSetup`, `init_app` and `open_main_window`;
  - `app::shell::{Shell, test_support::open}`;
  - `tools::{build, ToolId, <tool>::fixtures::*Fixture}`;
  - `theme` and `app::probe`.

  All of them are already `pub` or `cfg(any(test, feature = "shoot"))`;
  some are `pub(crate)` and must become `pub` behind the feature.
- **How the test and harness switches work today.** Probe recording,
  `platform::fake`, `jobs::WorkerGate`, `AppSetup::for_tests`, the fixtures
  and the `dirs` panics all hang on `cfg(any(test, feature = "shoot"))`.
  `cfg(test)` covers only the crate under test, so once code moves to
  another crate, a feature has to carry the switch.
- **Cross-compiling for Windows on Linux.** `cargo check --target
  x86_64-pc-windows-gnu -p filemanager` from Linux was tried (target
  installed, no mingw). It fails only in build scripts:
  - `gpui-pre` needs `x86_64-w64-mingw32-windres`;
  - `zstd-sys`, `liblzma-sys` and `libsqlite3-sys` need the mingw C
    compiler.

  With the mingw-w64 toolchain installed, clippy for the Windows target
  should run on Linux, which would lint the `#[cfg(windows)]` code. This is
  unproven. L0 was planned to prove it, then dropped (§5).
- **`.cargo/config.toml`.** Its only setting is the
  `[target.x86_64-pc-windows-msvc]` static-CRT rustflag. It names no path
  and is workspace-wide, so the move does not touch it.
- **The CI dumpbin and self-check steps** name `target\release\filemanager.exe`.
  The package and binary names do not change, so those steps do not change.
- **`devtools/task-plan-guard`** names `apps/` only in a hint message
  (`src/lib.rs`, "Scope it to a source directory (crates/, apps/, ...)") and
  in the test that pins that message (`tests/cases.rs`). Its path rules
  concern `docs/plans/` only.

## 3. Architecture *(planner decisions; §3.6–§3.8 accepted by the human, 2026-12-02)*

### 3.1 Crates

```
crates/
  fm-core, fm-tarpack, fm-schedule, fm-pipeline, fm-dbmanager
                  domain crates, unchanged; no GPUI in any dependency kind
                  (normal, build, dev)
  fm-ui/          lib fm_ui: what every tool's UI shares. Depends on GPUI,
                  gpui-component and gpui-kit-assets; may depend on fm-core;
                  never on filemanager, fm-shoot or a tool's domain crate.
  filemanager/    package and bin `filemanager`, lib `fm_app`: main.rs, lib.rs
                  (run, AppSetup, init_app), build.rs + assets/icon.ico,
                  app/ (shell, drop, guard, dirs, dev_mode, text, view/),
                  tools/ (registry and one module per tool)
  fm-shoot/       lib fm_shoot, bin `filemanager-shoot`: the harness (Scenario
                  API, player, cli, compare, scenarios/). Dev only.
devtools/task-plan-guard/
```

Dependency direction: `fm-shoot → filemanager → fm-ui → (gpui stack,
fm-core)`, and `filemanager → domain crates`. Nothing depends on
`fm-shoot`.

### 3.2 What goes in `fm-ui`

| Module | From | Why |
|---|---|---|
| `theme/` | `src/theme/` | used by widgets and every view |
| `widgets/` | `src/widgets/` | shared controls |
| `platform/` | `src/platform/` | dialogs, open/reveal, clipboard, path-loss; used by every tool's model |
| `jobs.rs` | `src/jobs.rs` | `Worker`, `spawn_thread`, `WorkerGate`; used by every model |
| `fonts.rs` | `src/fonts.rs` | theme and widgets need it |
| `assets.rs` + `assets/icons/*.svg` | `src/assets.rs`, `assets/icons/` | widgets' icons. `assets/icon.ico` stays in `filemanager` (its `build.rs` embeds it) |
| `probe.rs` | `src/app/probe.rs` | widgets and views tag elements; the harness reads the tags |
| `path.rs` | `src/app/path.rs` | `clean_path`, used by the tools' models |
| `text.rs` | the part of `src/app/text.rs` that fm-ui code shows (today `CANCEL`) | widgets must not reach into the app. The other strings (`PICK_FAILED`, developer mode, drop) stay in `app/text.rs` |
| `examples/dialog_check.rs` | `apps/filemanager/examples/` | it exercises `platform/win_dialog.rs` |

### 3.3 Features: how test and harness code is switched on across crates

- **`fm-ui` feature `test-support`** enables what tests and the harness of
  *other* crates need from fm-ui: probe recording (`Tagged`, `bounds`,
  `a11y_label`, `reset`), `platform::fake`, `jobs::WorkerGate`, and any
  fm-ui item that is `cfg(test)` today but used by the app's tests (for
  example the hooks in `widgets/middle_path.rs` and `theme/mod.rs`). These
  become `cfg(any(test, feature = "test-support"))`. Without the feature,
  `.tag()` is a pass-through and `begin_frame` a no-op, as today.
- **`filemanager` feature `test-support`** (renamed from `shoot` in L3)
  turns on `fm-ui/test-support`, exposes the fixtures,
  `AppSetup::for_tests` and `app::shell::test_support` to fm-shoot, and
  keeps the `app::dirs` panics. It also turns on `dep:rusqlite` and
  `dep:tempfile`, plus GPUI's `test-support` if the app's own test-support
  code needs it. `filemanager`'s `[dev-dependencies]` turn on
  `fm-ui/test-support` (and GPUI `test-support`, as today), so the app's
  tests see probe bounds.
- **`fm-shoot`** depends on `filemanager` and `fm-ui` with their
  `test-support` features, and on GPUI with `test-support`
  (`render_to_image`). It also depends on `image`.
- Resolver 2 does not unify dev-dependency features into a build that does
  not need them, and it unifies normal features only across the packages
  selected. So **`cargo build --release -p filemanager` contains no
  `test-support` anywhere**. That is the release command, and CI checks it.
- **The workspace hazard.** `fm-shoot` is a member, so a `--workspace` build
  unifies `filemanager/test-support` on. Three mitigations:
  1. `[workspace] default-members` lists every member except
     `crates/fm-shoot`, so a bare `cargo build --release` at the root is
     safe.
  2. CI and `CLAUDE.md` run clippy as `--workspace --exclude fm-shoot`
     plus a separate `-p fm-shoot` run, so the app is still linted without
     the feature. Tests run once, `cargo test --workspace`, harness
     included (§3.9): unification there is harmless, because it is its
     own invocation and the release build never shares it.
  3. A `filemanager` binary built with `test-support` panics at startup
     (`app::dirs`), as one built with `shoot` does today.

  The release invariant names `-p filemanager` explicitly.

### 3.4 CI after the move

Linux job (the only CI while Windows is down):

- `fmt`;
- `clippy --workspace --exclude fm-shoot --all-targets`;
- `clippy -p fm-shoot --all-targets`;
- `test --workspace` (one run, the harness tests included: §3.9);
- the domain-crate GPUI check (unchanged list);
- **new: `fm-ui`'s dependencies.** `fm-ui` must not depend on
  `filemanager`, `fm-shoot`, `fm-tarpack`, `fm-schedule`, `fm-pipeline` or
  `fm-dbmanager`, and `filemanager` must not depend on `fm-shoot`. Same
  `cargo tree -i` pattern as the domain-crate check, with its "did not
  match" control.
- **The test-support check, extended.** `cargo tree -p filemanager` for the
  Windows target is checked two ways:
  - `-i gpui-pre`, as today;
  - **new:** `-i fm-ui`, which must show `fm-ui feature "default"`
    (positive control) and no `test-support`.

  The negative control runs the same commands on `-p fm-shoot` and must see
  `test-support`.
- the rfd check (unchanged);

Windows: **two parallel jobs** (§3.9), every current check kept.
- `windows-test`: the same two clippy runs; the display-resolution script
  (§3.11), because the harness's capture tests open real windows; the one
  `test --workspace`.
- `windows-build`: the release build `-p filemanager`; the
  `filemanager-shoot.exe` absence check right after it; dumpbin and
  self-check unchanged; the display-resolution step (§3.11); the
  screenshots through `-p fm-shoot` (the exe
  path `target\debug\filemanager-shoot.exe` is unchanged); side-by-side
  images; both artifact uploads unchanged (package `filemanager`).

### 3.5 Ownership (the human's choice 2, made concrete)

| Owner | Paths |
|---|---|
| backend `implementer` | domain crates; `devtools/**`; `.github/`, `.cargo/`, every `Cargo.toml`, `Cargo.lock`; `crates/fm-ui/src/{lib.rs, platform/, jobs.rs, probe.rs, path.rs, text.rs}`, `crates/fm-ui/examples/`; `crates/filemanager/` except `src/app/view/` and `src/tools/*/view/` (that is `build.rs`, `assets/icon.ico`, `main.rs`, `lib.rs`, the non-view files of `app/`, `tools/mod.rs`, each tool's `backend.rs`, `model.rs`, `text.rs`, `fixtures.rs`, `draft.rs`, `mod.rs`, `tests.rs`); `crates/fm-shoot/` except `src/scenarios/`; docs except `DESIGN.md`, `PRODUCT.md` |
| `ui-implementer` | `crates/fm-ui/src/{theme/, widgets/, fonts.rs, assets.rs}` and `crates/fm-ui/assets/icons/`; `crates/filemanager/src/app/view/` and `crates/filemanager/src/tools/*/view/`; `crates/fm-shoot/src/scenarios/` |

**The boundary** is the public API of each tool's `model.rs` and `text.rs`,
`app/text.rs` and `fm_ui::text`, plus what views call in `fm_ui::probe`.
- A view needs something a model lacks: that is a request to the planner.
- The implementer needs a visual change: that is a request to the
  ui-designer.

Changes from today's split:
- **fonts and assets** move to the ui-implementer. They are visual, and
  R2 already let it add icons.
- Ownership is stated by crate path.

`fm-ui` is the only crate with two owners (Q1: the human chose one crate).

### 3.6 `fm_app` keeps its name *(accepted, Q2)*

The lib stays `fm_app` (package and binary `filemanager`), matching `fm_ui`,
`fm_core` and `fm_shoot`. Renaming it `filemanager` would give lib and bin
the same name, which makes `cargo doc` warn about an output collision, and
would touch every `fm_app::` for no gain.

### 3.7 The app's feature is renamed `shoot` → `test-support` *(accepted, Q2)*

Once the harness lives in `fm-shoot`, `filemanager`'s feature no longer
means "the harness". It means "fixtures, fake platform, test hooks for other
crates", which is what `test-support` means across the ecosystem. It also
matches fm-ui's feature, and the CI grep for `test-support` then catches all
of them. The rename costs about 50 mechanical `cfg` edits (L3).

### 3.8 Pipeline-dbcheck and Database Manager tasks wait for the layout *(accepted, Q4)*

No other implementer or ui-implementer run happens while L1–L3 are in
flight. Each of them moves most files, and an in-flight branch would
conflict everywhere. The planner-owned live task plans that name app paths
are amended in this commit to the post-L3 paths, and they now depend on L3:
- pipeline-dbcheck M1–M4;
- gpui-migration M10 and M13.

The ui-designer amends its own (§6).

### 3.9 CI: split and merge *(the human, 2026-12-02; built in L3)*

The Windows job took about 20 minutes, in series: tests 6.4, the harness
tests 4.1, the release build 3.4, the screenshots 2.7, the rest clippy,
setup and the small checks. Two changes, no check dropped:

- **Merge.** The harness tests run in the same `cargo test --workspace` as
  everything else, so the app, fm-ui and GPUI are compiled for tests once
  (today `--features shoot` compiles them a second time). `--workspace`
  then unifies `filemanager/test-support` on, which the app's unit tests
  already have through `cfg(test)` and its dev-dependencies. Test code
  cannot reach the release exe through this: cargo unifies features per
  invocation, and the release exe is built by its own
  `cargo build --release -p filemanager`, still guarded by the
  release-graph `cargo tree` check and the `filemanager-shoot.exe`
  absence check. Clippy is **not** merged: with the feature on, the
  app's release-only code (`cfg(not(any(test, feature = "test-support")))`)
  would go unlinted, so clippy keeps its two runs (check builds, cheap).
- **Split.** The Windows job becomes `windows-test` (clippy, tests) and
  `windows-build` (release build, absence check, dumpbin, self-check,
  screenshots, side-by-side, artifacts), in parallel. `windows-build` no
  longer reuses the test build's artifacts for the dev harness build, so
  it compiles that itself (unmeasured; likely 3–4 min).

Expected: both Windows jobs near 11–12 minutes, so wall time drops from
about 20 to about 12; Linux loses the second test compile. The first PR
run after Actions returns reports the real times (§5.1). If branch
protection requires the old `windows` check by name, the human updates it
to the two new names.

### 3.10 Tools never import each other

This invariant already holds. L2 adds a source test in `filemanager`:
`crates/filemanager/src/tools/<a>/` names no `tools::<b>` for another tool
`<b>`. fm-ui cannot import a tool by construction (no dependency edge, and
CI checks it).

### 3.11 Screenshot capture fix *(the human, 2026-12-02; built in L3)*

**Findings** (PR #55's CI `screenshots` artifact, `filemanager-shoot` in
the windows job):

1. Every Tar Packager scenario rendered at 1024×720 instead of its
   1366×800 `SIZE`, and its clipped images shrank to match (`buildbar`
   832×96; `dev-result`, `result-partial` 769×354; `dev` 769×91). Pipeline
   and Schedule (1000×700) were right. The GitHub Windows runner's display
   is about 1024×768 and clamps the window. In `tarpack-loaded` the Owner
   and Actions columns are scrolled off. The harness never compared the
   window it got with the size it asked for, so nothing failed.
2. `tarpack-loaded` (box 640,694–641,695) and `tarpack-dropped`
   (427,135–429,136) differ by 1–2 px between the harness's two runs.
   `tarpack-loaded` shows a hover on the `ca.pem` row although its steps
   never move the pointer: the real cursor leaks into captures.

This blocks committing the regenerated manual PNGs (the coordinator's "M8
step 2"): images taken now would be wrong-sized and unstable.

**Decision (the human): enlarge the CI screen.** The planned 1366×800
images stay. Rejected: shrinking the Tar Packager scenarios to fit the
runner's screen (the manual would show a cramped table), and capturing
off-screen (GPUI has no headless renderer on Windows).

**Design (planner).** In L3, because L3 already moves the harness into
`fm-shoot` and rewrites `ci.yml`:

- **CI.** `windows-build` gets a step before "Screenshots" that sets the
  primary display to at least 1600×900 (1920×1080 first), through
  `Add-Type` over `EnumDisplaySettings` / `ChangeDisplaySettingsEx`, with
  `Set-DisplayResolution` as a fallback; it prints the resolution before
  and after and fails the job below 1600×900. 1600×900 rather than
  1366×800, because the scenario size is the client area (the frame and
  title bar add to it) and the cursor needs screen space outside the
  window. Which route works on `windows-2025` is proven only by the next
  CI run (§5.1).
- **Loud size check.** The harness fails a scenario whose window client
  area is smaller than requested, naming the scenario, the requested and
  the actual size, and exits non-zero (the existing `FAIL` path). This
  cannot silently recur.
- **Deterministic captures.** The harness parks the real cursor at a
  screen corner outside the window before the window opens
  (`fm-shoot/src/cursor.rs`, `SetCursorPos` over the workspace `windows`
  crate, the harness's only `unsafe`), and fails a scenario if the cursor
  is over the window after the first frame. Hover from a scenario's own
  synthetic clicks is unchanged. The geometry and the size check are pure
  functions tested on Linux.
- **The 1–2 px boxes.** Expected to vanish with the cursor fix and the
  larger window (the `tarpack-loaded` box sits where the 1024×720 table's
  horizontal scrollbar was; gpui-component fades scrollbars on a timer).
  If any remain, L3's CI determinism loop prints each differing pair's
  pixel bounding box and count, and the implementer maps it to an element
  (scrollbar, caret, transition, a `Step::Wait` timing) and reports it. A
  scenario change, if needed, is the ui-implementer's, routed through the
  planner.
- **Determinism stays reported, not failed** in L3. The CI step only
  reports `DIFFERENT` pairs. Superseded by L4 (§3.12, item 6; Q5
  answered, §8.1).
- **Review follow-up (2026-12-02, after c71c29f and 696b2b3).**
  - The display code moves into `.github/scripts/set-display.ps1`, run by
    **both** Windows jobs. `windows-test` needs it too: with the fold, the
    harness's `#[cfg(windows)]` capture tests (real 1000×700 windows) run
    there, and on a ~1024×768 screen the cursor has no corner outside the
    window plus its 64 px margin, so they fail. Giving that job the same
    display was chosen over skipping the tests or shrinking the margin.
  - The pixel diagnostics use `LockBits` in a C# helper beside the script,
    not per-pixel `GetPixel` (minutes per 1366×800 pair).
  - `no_direct_system_dirs` scans `fm-shoot/src` too (planned, missed).
  - `ToolId::ALL` names the registry order, so the harness test no longer
    hard-codes Pipeline as the first tool; `test_player`'s doc says its
    `WaitIdle` is a fixed 100 ms approximation.
  - `CLAUDE.md`'s clippy invariant ("both CI jobs", "the windows job") is
    corrected in L3 to name `linux` and `windows-test`; it is one
    sentence, so it is not left to M10.

### 3.12 CI speed, free changes only *(the human, 2026-12-02; built in L4)*

**Request.** CI still takes too long. Use cheap, free changes only, each
proved by CI step timings. Paid or larger runners are not planned (Q6,
§8.2).

**Measured** (PR #57 on 696b2b3, cold):
- rust-cache missed on both Windows jobs: the renamed jobs changed its
  key, and the failed `windows-test` never saved.
- `windows-test` 17 min: clippy 3.7, `cargo test --workspace` 12.7
  (`filemanager` 230 s, `fm-dbmanager` 158 s, the test binaries run one
  after another).
- `windows-build` 23 min: release build 12.3 (5.7 warm on PR #56),
  "Screenshots" 8.3 (the fm-shoot debug compile included), cache save 1–3.
- `linux` 4.5 min (warm).
- Before L3, one warm Windows job took 29 min.

**Planner findings (from the code and the workflow).**
- **Every new PR is cold.** The workflow runs on `pull_request` only, and
  GitHub scopes caches by ref: a PR restores its own caches or `main`'s,
  never another PR's. CI never runs on `main`, so a new PR has nothing to
  restore. "Warm" happens only on a later push to the same PR. The planner
  proposed a run on `main` to seed a shared cache; **the human declined
  it** (2026-12-03, §8.1). Each PR's first run stays cold, a known cost.
- **The release and harness builds cannot share artifacts.** They differ
  in profile (fat LTO, `codegen-units = 1`) and in features
  (`test-support`). A merged build would change the exe or let
  `test-support` into it, so it is rejected. They can **overlap** instead:
  two invocations with two target directories, so features cannot unify.
- **nextest is safe for this suite.** It has no doctests, no `#[ignore]`
  and no `harness = false`. Process-wide state is limited to a logger
  `OnceLock` and a `cfg(test)` list, and per-process isolation only
  strengthens both. The harness's five Windows capture tests open real
  windows and move the one real cursor, so they get a nextest test group
  with `max-threads = 1`.
- **Defender and the Dev Drive go together.** The runner image's Defender
  exclusions cannot cover the Dev Drive's new drive letter, so real-time
  scanning is turned off before building.

**Decisions (planner; items as numbered in L4).**
1. **Cache** (as amended by the human, 2026-12-03).
   - The trigger stays `pull_request` only, with no `save-if`. PR runs are
     the only runs, so they save their own caches.
   - rust-cache gets `cache-on-failure: true`, so a failed run still
     leaves a warm cache for the PR's next push (PR #57's `windows-test`
     saved nothing).
   - A later push with an unchanged `Cargo.lock` restores the exact key,
     so rust-cache skips the 1–3 min save. Only a PR's first run, or a run
     after a lock change, pays it.
   - Job ids are kept, so the keys stay stable.
   - A `concurrency` group per PR number cancels that PR's superseded
     runs.
   - Known cost: every PR's caches share the repository's 10 GB budget,
     and least-recently-used eviction can re-cold an idle PR.
2. **Defender.** Real-time scanning is turned off on both Windows jobs by a
   script that warns, never fails, if Defender refuses.
3. **Dev Drive.** `samypr100/setup-dev-drive` creates a ReFS drive. The
   checkout is copied there and run from there, with `CARGO_HOME` and
   `TEMP`/`TMP` on it; `RUSTUP_HOME` stays. rust-cache gets
   `workspaces: <copy>`, because it resolves the workspace root but joins
   the target as a relative path, so an absolute target or
   `CARGO_TARGET_DIR` route is avoided. There is a stated fallback with
   `CARGO_HOME` left on `C:`.
4. **nextest** (`taiki-e/install-action`, pinned) in all three jobs. A
   `ci` profile with `fail-fast = false`, `retries = 0` and no kill
   timeout, plus `cargo test --doc --workspace` so a future doctest is
   never skipped. The linux XDG guards wrap both commands.
5. **`CARGO_PROFILE_DEV_DEBUG=line-tables-only`** in CI's debug and test
   builds. Smaller PDBs, faster links, a smaller cache. The release profile
   is untouched.
6. **The image-diff fix and the threshold (Q5).** `image-diff.ps1`
   references the `System.Private.Windows.*` and `System.Drawing*`
   assemblies, and has a self-test. The comparison loop moves to
   `compare-runs.ps1`, also with a self-test. A size change, a missing
   image, or more than 16 differing pixels fails the job. 1–16 pixels is
   reported. A helper failure fails closed.
7. **Overlap.** The release exe and the harness build in parallel in
   `windows-build` (the harness into `target-shoot`). It is kept only if
   it saves at least 1.5 min, measured on the L4 PR. **Dropped
   (2026-12-03):** on warm runs, `windows-build` took 10.8 min with the
   overlap (2277c87) and 10.4 min built sequentially (74d023c). The two
   cargo runs probably compete for the four cores. 5dd6a03 reverted to one
   `target`.

Every guard step stays. No test is skipped, filtered or retried. Actions
are pinned by SHA at releases at least 14 days old. The release exe is
still built only by `cargo build --release -p filemanager`, in its own
invocation.

**Rejected.**
- Moving the screenshots into `windows-test`: it would become the long
  pole at about 13–14 min.
- `paths-ignore` for docs-only PRs: required checks would never report.
- Changing the release profile.

**Expected, PR runs only.**

| Run | `windows-test` | `windows-build` | `linux` | Wall time |
|---|---|---|---|---|
| A PR's first run (cold; saves its cache) | 12–14 min | 15–17 min (19–20 without item 7) | 8–10 min | **about 15–17 min** (23 today) |
| Later pushes to the same PR (warm; no save) | 9–11 min | 9–12 min (11–13 without item 7) | about 4 min | **about 11–12 min**, 13 at most (29 before L3) |

The L4 PR measures both rows itself, on its first run and on a later push
(§5.2).

**Measured on the L4 PR (2026-12-03).**

| Run | `windows-test` | `windows-build` | `linux` | Wall time |
|---|---|---|---|---|
| 879b3bf, first run (cold) | 10.1 min | 14.9 min | 6.0 min | **15 min** |
| 2277c87, later push (warm, overlap, no cache save) | 6.6 min | 10.8 min | 2.6 min | **10.8 min** |
| 74d023c, warm, sequential (two target dirs) | — | 10.4 min | — | **10.4 min** |

- **Cold.** 15 min, at the bottom of the expected range.
- **Warm.** 10.4–10.8 min, below the expected 11–12. `windows-build` is
  the long pole.
- **nextest.** 1171 tests on Linux in 3.3 min. 1176 on Windows in 6.1 min
  cold: the extra five are the capture tests.
- **The final layout** (5dd6a03, item 7 reverted) ran cold. Its warm time
  is the L4 PR's last run, which the coordinator reports after merging,
  for the archive note.

### 3.13 `windows-build` off until the Database Manager is done *(the human, 2026-12-03; L5, L6)*

**Decision (the human, 2026-12-03):** "Postpone the screenshots and the
exe until the database manager is fully done."

**What it means (planner, from the orchestrator's reading).**
- **CI.** The `windows-build` job stops running on pull requests. It is
  the job that builds the release exe, runs dumpbin and the self-check,
  runs the harness twice through the determinism gate, builds the
  side-by-side images, and uploads the exe. Its steps stay intact.
  `linux` and `windows-test` are unchanged. `windows-test`'s capture
  tests and every scenario's `steps_play` are tests, not the manual's
  screenshots, so scenario code in `fm-shoot` still lands and is still
  tested on Windows.
- **Mechanism: job-level `if: false`,** with a comment naming the decision
  (L5). Turning it back on means deleting that line and its comment.
  - Rejected: `workflow_dispatch`. A manual run would also run `linux` and
    `windows-test`, and "Side-by-side images" needs
    `github.event.pull_request.base.sha`, which a dispatch run lacks.
  - A skipped job reports "Skipped", which GitHub counts as passing for a
    required check, so merges are not blocked.
- **What stops being checked while it is off.** The release link (static
  CRT), dumpbin, the absence of `filemanager-shoot.exe` in
  `target\release`, the self-check, and screenshot determinism.
  `linux`'s release-graph `cargo tree` checks still run. `CLAUDE.md` says
  so (L5).
- **Task order.** Work whose deliverable is regenerated manual images or
  the exe/release check moves after the last Database Manager task
  (gpui-migration M13). It is folded into one closing task, **L6**, so
  that every image comes from one run on one commit:
  - **"M8 step 2"**: committing the manual's regenerated PNGs after the
    human reviews the side-by-side images (§3.11, §5.1). It was never a
    task plan of its own;
  - **pipeline-dbcheck M5**: the five-step Pipeline images and the three
    `pipeline-dbcheck*` images. M5 is superseded by L6;
  - **gpui-migration M13's images and Windows check**: the `dbmanager-*`
    images and running `docs/dbmanager-e2e.md`. M13 is amended to docs
    only: it writes the chapter without image lines, and writes the
    checklist without running it.
- **Docs that assume a CI exe** (reviewer's P3 on L5, 2026-12-03).
  `docs/tarpack-e2e.md` (the "CI artifact name" field and step 1) gets a
  parenthesis for a local `cargo build --release -p filemanager` now. It is
  a one-line change, so it rides in the next docs task, pipeline-dbcheck
  M4, rather than a task of its own. L6 removes it, and re-reads
  `README.md`'s "Running the portable exe" sentences that lead with the
  CI artifact.
- **Not moved.** Scenario tasks: pipeline-dbcheck U3 and dbmanager U14
  (the ui-designer's). Their code and `steps_play` tests land as planned.
  Only their Windows renders and the `critique` of those renders become
  owed, and L6's first run supplies them (§6.1).
- **Changed under L6 by dependency-upgrade M4** (2026-12-07; recorded by
  the planner, from the reviewer of M4). The steps above have not run since
  then:
  - `actions/upload-artifact` is now v7 and `actions/checkout` v7. Both
    are unverified in `windows-build` until L6's first run.
  - From checkout v6, the auth header lives in a file under
    `$RUNNER_TEMP`, linked by `includeIf "gitdir:<GITHUB_WORKSPACE>/.git"`.
    So the side-by-side step's `git fetch --no-tags --depth=1 origin
    $env:BASE_SHA` and `git archive`, which run in the Dev Drive copy
    made by `.github/scripts/use-dev-drive.ps1`, run without the token.
    That works while the repository is public. If it becomes private, run
    the fetch in `$GITHUB_WORKSPACE`, or have `use-dev-drive.ps1`
    re-point the credentials.
  - The GPUI upgrade (dependency-upgrade M3) also lands before L6. Expect
    pixel drift in the regenerated images. In the exe's `dumpbin` list,
    `d3d11.dll` and `d3dcompiler_47.dll` are system DLLs and allowed.

## 4. Rules for every task plan here

1. Each milestone leaves the workspace green on Linux:
   - `cargo fmt --all --check`;
   - `cargo clippy` with `-D warnings` (pedantic), split as §3.4 says from
     L3 on;
   - `cargo test` (from L3 on, one `--workspace` run, §3.9);
   - every Linux CI step of the milestone's `ci.yml`, run locally with its
     output pasted into the PR. With Windows CI down, the PR also lists
     what only Windows can confirm.
2. Moves are `git mv`, so history follows the file. No behaviour change, no
   refactor beyond the moves and the imports they force. Comments that name
   an old path are updated.
3. `Cargo.lock` changes only by adding or renaming workspace packages; no
   dependency version changes (no `cargo update`). CI keeps `--locked`.
4. Tests that touch the filesystem stay in temp dirs. The `app::dirs`
   source guard keeps covering every crate that could reach the real
   folders.
5. `CLAUDE.md`'s Layout and Commands are updated in the milestone that
   changes them, so `CLAUDE.md` always describes the tree. The invariants,
   roles, "Adding a tool" and Working style are rewritten in gpui-migration
   M10, after L3.
6. The release exe never contains `test-support` or the harness.
7. The domain crates gain no dependency.

## 5. Milestones

| # | Task plan | Goal | Depends on |
|---|---|---|---|
| L0 | [`L0-windows-lint-on-linux.md`](../tasks/layout/L0-windows-lint-on-linux.md) | **Dropped** (archived, 2026-12-02). Was: lint the `#[cfg(windows)]` code from Linux (clippy for `x86_64-pc-windows-gnu` with mingw-w64) | — |
| L1 | [`L1-move-app.md`](../tasks/layout/L1-move-app.md) | **Done** (archived). `git mv apps/filemanager crates/filemanager`; `apps/` gone; manifests, docs and the guard's hint follow | none |
| L2 | [`L2-fm-ui.md`](../tasks/layout/L2-fm-ui.md) | **Done** (archived). Split `crates/fm-ui` (§3.2) with its `test-support` feature; the app imports it; dependency and tools-isolation checks | L1 |
| L3 | [`L3-fm-shoot.md`](../tasks/layout/L3-fm-shoot.md) | **Done** (archived). Split `crates/fm-shoot` with the `filemanager-shoot` bin; the app's feature `shoot` → `test-support`; `default-members`; CI split and merge (§3.9: two parallel Windows jobs, harness tests in the workspace test run); the screenshot capture fix (§3.11: CI display ≥ 1600×900, loud size check, cursor parked) | L2 |
| L4 | [`L4-ci-speed.md`](../tasks/layout/L4-ci-speed.md) | **Done** (archived). Free CI speed-ups (§3.12): PR caches kept on failure, superseded runs cancelled, Defender off, Dev Drive, nextest, less debug info, overlapped release/harness builds; the `image-diff.ps1` fix and the determinism threshold (Q5) | L3 (landed, 359fe3b) |
| L5 | [`L5-defer-windows-build.md`](../tasks/layout/L5-defer-windows-build.md) | **Done** (archived). `windows-build` off with `if: false` (steps kept); `CLAUDE.md`, `README.md` and the screenshots README say so (§3.13) | L4 (landed, 5c30236) |
| L6 | [`L6-reenable-windows-build.md`](../tasks/layout/L6-reenable-windows-build.md) | **Done** (landed with PR #66, 2f914a8; archived). Step 7, the Windows hand check (`docs/dbmanager-e2e.md`, the Pipeline report-file checks), waived by the owner on 2026-12-07 (AskUserQuestion: "Skip it"); not run. Was approved 2026-12-03 (human). The closing task: `windows-build` back on; the exe checks and §5.1's owed items; every manual image regenerated from one run (the old "M8 step 2", pipeline-dbcheck M5, M13's 25 `dbmanager-*` images); `docs/dbmanager-e2e.md` run by a human (§3.13) | L5; gpui-migration M13 (the last Database Manager task); dbmanager U14; pipeline-dbcheck M4, U3 |
| M10 | gpui-migration [`M10-docs-governance.md`](../tasks/gpui-migration/M10-docs-governance.md) | Re-sequenced: after L3, documents the new layout, the by-crate ownership (§3.5) and the invariants in `CLAUDE.md` and both runtimes' roles | L3 |

**Order:** L1 → L2 → L3 → M10. L4 follows L3. It shares no file with
M10 except `CLAUDE.md`'s `ci.yml` and `.github/scripts/` entries, so it
may run before or after M10. Whichever lands second rebases those lines.

**L5 and L6 (2026-12-03, §3.13).** L5 runs now. It touches `ci.yml`,
`CLAUDE.md`, `README.md` and `docs/manual/screenshots/README.md`, and
shares no file with the tasks in flight except `CLAUDE.md`, whose `ci.yml`
entry and Commands bullet only L5 edits. L6 runs last, after
gpui-migration M13 and every scenario task (pipeline-dbcheck U3, dbmanager
U14). Merge it before the next view change, so the committed images match
the views.

**Merging (the human, Q3).** L1, L2 and L3 each merge on the Linux checks
plus review, without waiting for Windows. Windows-only breakage is found
when GitHub Actions returns. Each PR lists what only Windows can confirm,
and §5.1 keeps the running list.

**L0 dropped (planner, 2026-12-02).** It was a stopgap that would have let
Linux lint the Windows-only code while Windows CI is down. With merges no
longer gated on Windows, there are three reasons to drop it:
- **No lasting value.** Once Actions is back, the windows job lints the
  same code for the real target (MSVC) and also builds and runs it, so a
  GNU lint would be redundant.
- **Real cost.** It would add mingw-w64 and a second GPUI compile to every
  Linux run.
- **Unproven.** It might not work at all.

Its plan is archived. If Actions stays down for long, it can be revived
from the archive as a standalone task.
- **U15** (the ui-designer's post-M9 theme follow-up,
  `gpui-migration-ui.md` §10.1) runs **after L3**. It edits
  `theme/tests.rs`, `theme/tokens.rs` and `widgets/` comments, which L2
  moves, so running it after L3 gives its plan final paths and avoids a
  conflicting move. It may run beside M10, since they share no file.
- **pipeline-dbcheck M1–M4** and **gpui-migration M13** run after L3.
- **The ui-designer's dbmanager U tasks and gpui-migration U13** run after
  L3, once their paths are amended (§6).

### 5.1 What only Windows can confirm (owed until Windows CI is back)

**2026-12-07 (closed with L6).** L6's two green `windows-build` runs on
PR #66 (47443691896, and 47534977933 on the head d9a36e0) confirmed the
CI items below. The by-hand items (the Pipeline report-file checks on
Windows, `docs/dbmanager-e2e.md`) were waived by the owner on 2026-12-07
and not run; `dialog_check` and the exe's icon in Explorer were never
checked by hand. What is left is carried to
[`../../project/followups.md`](../../project/followups.md).

**2026-12-03:** the `windows-test` items are confirmed by every PR run
since L3. The `windows-build` items (the release build, dumpbin, the
absence check, the self-check, the harness renders, the capture fix's
sizes and determinism, and the PNG commit) stay owed until L6's first
run (§3.13). L6 restates them and reports each as pass or fail.

The planner keeps this list here. When Windows CI returns, one Windows run
on `main` (or the first PR after) must pass the whole windows job.
Specifically:

- `#[cfg(windows)]` code compiles and passes clippy **for the MSVC target**
  (`platform/win_dialog.rs`, `win_shell.rs`, `path_loss.rs`'s
  `gpui_message_texts_are_pinned`, `build.rs`'s icon embedding).
- `cargo build --release -p filemanager` links with the static CRT, and
  `dumpbin /dependents` lists no forbidden DLL.
- `target\release\filemanager-shoot.exe` does not exist after the release
  build.
- `filemanager.exe --self-check` exits 0 from an empty folder, and the icon
  is embedded.
- `filemanager-shoot` renders every scenario (a moved crate can break tag
  resolution only at run time: probe recording needs `fm-ui/test-support`),
  and `--only no-such` exits non-zero.
- `cargo run -p fm-ui --example dialog_check` works (`docs/gpui-dialogs-check.md`).
- L3's two Windows jobs run in parallel and pass; their times against the
  ~20-minute baseline (§3.9).
- L3's capture fix (§3.11): the display step reaches at least 1600×900
  and logs the route that worked; every `tarpack-*` full-window image is
  1366×800 and `tarpack-loaded` shows the Owner and Actions columns with no
  hover; `determinism.txt` lists only `identical:`. Only then are the
  manual's regenerated PNGs committed.
- L3's review follow-up: `windows-test`'s display step reaches at least
  1600×900 and the harness's five capture tests pass there.
- pipeline-dbcheck M3's review (2026-12-03), manual checks a human runs
  with the exe (L6 step 7): Check database's report write fails as W1 on
  a folder made read-only through Windows ACLs; the report
  (`NamedTempFile::persist`) replaces an earlier one, including one held
  open by an editor, or reports W1, never leaving it half-written or a
  `.database-check-report.*.tmp` behind; the written
  `database-check-report.txt` does not keep the temp file's temporary
  attribute.

The human decided (Q3) not to wait for these. They are confirmed when
Actions returns. A failure then is fixed as a follow-up of the milestone
that caused it, and the planner writes that follow-up's task plan.

### 5.2 Owed after L4 merges

- Nothing waits for a run on `main`; there is none. The L4 PR's first
  run gives the cold column of its timing table, and a later push to the
  same PR the warm column. They are checked against §3.12's expected
  15–17 min (cold) and 11–12 min (warm) wall times.
- Later PRs only confirm those numbers. If they drift, for example from
  cache eviction, the planner revisits Q6 with them.
- From L4 on, the scenario task plans whose acceptance says the two runs
  are "byte-identical (reported)" (the ui-designer's dbmanager U14, and
  pipeline-dbcheck U3 and M5) are judged against the Q5 threshold:
  - a size change or more than 16 differing pixels fails CI;
  - 1–16 pixels is reported in `determinism.txt` as `DIFFERENT: … (within
    tolerance …)`.

  The `identical:` and `DIFFERENT:` prefixes those plans read are kept.

## 6. Handoff to the ui-designer

### 6.1 2026-12-03: `windows-build` off (§3.13)

```
Request
  The human postponed the screenshots and the exe until the Database
  Manager is done (2026-12-03). windows-build is off (L5) until L6, which
  runs after gpui-migration M13.
Affected UI task plans (yours; amend their acceptance, the planner has not):
  - pipeline-dbcheck U3: code and steps_play still land and are tested by
    windows-test. "On Windows: … writes nine PNGs … two runs
    byte-identical" and the critique of the nine pipeline-* PNGs become
    owed. Supplied by a local Windows run if a human does one, otherwise by
    L6's first run (L6 stops after that run for the critique).
  - dbmanager U14: same. "exits 0 on Windows CI; two runs byte-identical",
    "CI harness runs green" and the critique of the 25 renders become owed
    to L6's first run (or a local Windows run).
  - pipeline-dbcheck-ui.md R1 and dbmanager-ui.md §8/§9: the images are
    committed by layout L6, not by pipeline-dbcheck M5 (superseded) or
    gpui-migration M13 (now docs only).
Constraints
  L6 takes every PNG from run1 of one green windows-build run; the human
  reviews side-by-side before any PNG is committed; view or scenario fixes
  from the critique land in their own ui-implementer runs before L6 commits.
```

### 6.0 Earlier handoff (2026-12-02)


```
HANDOFF: ui-designer — layout (docs/plans/project/layout.md)

When
  After the human approves this plan. Amend your task plans before any of
  them runs after L3; none may run while L1–L3 are in flight.

Request
  1. Path updates in your live task plans, to the post-L3 layout:
     apps/filemanager/src/theme/, widgets/, fonts.rs, assets.rs, assets/icons/
       -> crates/fm-ui/src/… and crates/fm-ui/assets/icons/
     apps/filemanager/src/app/probe.rs -> crates/fm-ui/src/probe.rs (fm_ui::probe)
     apps/filemanager/src/shoot/scenarios/ -> crates/fm-shoot/src/scenarios/
     apps/filemanager/src/shoot/ -> crates/fm-shoot/src/
     every other apps/filemanager/ -> crates/filemanager/
     crate::{theme,widgets,fonts,assets,app::probe} in the app -> fm_ui::…
     commands: `-p filemanager-gpui` -> `-p filemanager`;
       `cargo clippy|test -p filemanager(-gpui) --features shoot …` -> `… -p fm-shoot …`;
       `cargo run -p filemanager --features shoot --bin filemanager-shoot` ->
       `cargo run -p fm-shoot --bin filemanager-shoot`
     Plans affected (live, with old paths): dbmanager U5, U6, U7, U8, U9, U10,
     U11, U12, U14; gpui-migration U13 (U14 has landed: archive it).
  2. U15 (gpui-migration-ui.md §10.1): write it for after L3, with fm-ui paths.
  3. Ownership changes for your roles: the ui-implementer now owns fonts.rs,
     assets.rs and assets/icons/ (in fm-ui), besides theme/, widgets/, the
     views and scenarios/.

Constraints already established
  §3.3 (probe recording needs fm-ui's test-support; view tests get it from
  filemanager's dev-dependency), §3.5 (ownership), §4.
```

## 7. Risks

1. **Merging without Windows CI.**
   - L2 moves the only `unsafe` and `#[cfg(windows)]` code in the app.
   - Accepted by the human (Q3).
   - Mitigation: the code moves byte for byte, and only its `crate::`
     paths change, which review can check by eye. The owed Windows list is
     §5.1.
2. **Probe tags stop resolving silently.** If probe recording ends up off in
   a build that needs it, `bounds` returns `None`, and harness scenarios
   fail only at run time on Windows.
   - Linux cover: the app's view tests that read `fm_ui::probe::bounds`
     and `a11y_label` run on Linux.
   - L2's acceptance: those tests still pass, and a test fails if
     `fm-ui/test-support` is not enabled in the app's tests.
3. **Feature leaks into the release.** Covered by §3.3's three
   mitigations and §3.4's extended check. On Linux, the check runs with
   `--target x86_64-pc-windows-msvc` and needs no Windows.
4. **`cfg(test)` across crates.** An fm-ui item that is `cfg(test)` today
   but used by the app's tests no longer compiles there. The compiler finds
   each one; L2 converts it to `cfg(any(test, feature = "test-support"))`.
5. **Plans and branches in flight.** Handled by the freeze in §3.8 and the
   amendments in §6.

## 8. Questions

### 8.1 Answered (the human, 2026-12-02)

- **Q1 → one `fm-ui` crate.** Two owners, by module (§3.5). No
  `fm-platform` split.
- **Q2 → accepted.**
  - The lib stays `fm_app` (§3.6).
  - The app's feature `shoot` is renamed `test-support` (§3.7, in L3).
- **Q3 → merge all now.**
  - L1, L2 and L3 merge on the Linux checks plus review, without waiting
    for Windows.
  - Breakage is found when Actions returns (§5.1).
  - L0 is no longer a gate; the planner dropped it (§5).
- **Q4 → accepted.** pipeline-dbcheck waits for the layout (§3.8); its
  task plans keep the post-L3 paths.
- **Approval.** The plan and the L1–L3 task plans are approved.

- **Screenshot capture (2026-12-02) → enlarge the CI screen** (§3.11),
  with a loud size check and deterministic captures, built in L3.
- **Q5 → fail above a threshold** (2026-12-02, after L3's first green
  run).
  - 28 of 30 images were identical. The other two differed by 1–2
    anti-aliased glyph pixels.
  - CI fails if any image's size differs between the two runs, or if more
    than 16 pixels differ. 1–16 pixels is only reported.
  - The image-diff helper must work for this. If it fails, the check fails
    closed with a clear message.
  - Built in L4 (§3.12, item 6).
- **A CI run on `main` → declined** (2026-12-03, approving L4). CI stays
  on `pull_request` only, so no shared cache is seeded:
  - each new PR's first run is cold (about 15–17 min wall time after L4);
  - its later pushes are warm (about 11–12 min).

  This is a known cost, not an open question.
- **Approval.** L4 is approved with that change.
- **Screenshots and the exe → postponed** (2026-12-03): "Postpone the
  screenshots and the exe until the database manager is fully done."
  `windows-build` is off (L5) until the closing task L6, after the last
  Database Manager task (§3.13). L5 and L6 are approved by that
  instruction.

### 8.2 Open

- **Q6 — larger (paid) runners?** L4 uses free changes only, on the
  standard `windows-2025` runners (4 vCPU; free for this public
  repository).
  - Larger GitHub-hosted runners (8–16+ cores) would shorten the compile
    steps further, but they are billed per minute, even for public
    repositories.
  - Whether to pay for them is the human's decision, not the planner's.
    Nothing is planned for them.
  - If the human wants them, the planner would first use L4's warm timings
    to say which job is the long pole and what a larger runner would
    likely save.
