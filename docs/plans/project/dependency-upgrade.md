# Project plan: bring every dependency up to its latest version (dependency-upgrade)

Status: **approved (2026-12-07, the human's answers to Q1–Q5, relayed by the
orchestrator; §7)**. Written 2026-12-07 by the planner.
**M1–M4 all landed in PR #68 (2026-12-07), each approved by the
reviewer.** What remains is Windows-only and is left to layout L6
(§3.6, "Left to L6 after M3").
Task plans: [`../tasks/dependency-upgrade/`](../tasks/dependency-upgrade/).

## 1. Request

From the human, through the orchestrator, on 2026-12-07: "Plan to update to
latest versions of packages."

Read here as: every direct Rust dependency of the workspace (root
`[workspace.dependencies]` and each crate's own `[dependencies]`,
`[dev-dependencies]` and `[build-dependencies]`), the rest of `Cargo.lock`,
and (decided in §7, Q2) the versions CI pins (GitHub Actions and
`cargo-nextest`).

No visual change is requested. There is no `-ui.md` plan and no `U` task
unless the GPUI upgrade breaks a view test (§5, M3, and the contingency in
§7).

## 2. Survey (2026-12-07, `main` at dddafa3)

Method: `cargo update --dry-run [--verbose]`; the crates.io API for the
newest release of each crate, its `rust-version` and its dependencies; the
crate sources of the new releases (changelogs where the crate ships one);
and a **trial upgrade** in a scratch copy of the repository (never in the
checkout): all bumps applied, `cargo check --workspace --all-targets`,
both clippy runs, the full test suite, the CI graph checks, and a
cross-target `cargo check -p fm-ui --all-targets --target
x86_64-pc-windows-msvc`.

### 2.1 Direct dependencies, current against latest

"Req" is the requirement in the manifest; "Locked" is `Cargo.lock`.

| Crate | Where | Req | Locked | Latest | Kind of bump | MSRV of latest |
|---|---|---|---|---|---|---|
| `gpui-pre` (lib `gpui`) | workspace | `=0.3.12` | 0.3.12 | **0.3.16** | exact pin; API breaks (§3.3) | none declared; **needs Rust ≥ 1.100** (uses `str::trim_prefix`, stable in 1.100.0, since 0.3.15) |
| `gpui-pre-platform` (lib `gpui_platform`) | workspace | `=0.3.12`, no default features | 0.3.12 | **0.3.16** | exact pin, moves with `gpui-pre` | none declared |
| `gpui-component` | workspace | `=0.10.0` | 0.10.0 | **0.13.0** | exact pin; each release pins one `gpui-pre` exactly | none declared |
| `gpui-kit-assets` | workspace | `=0.10.0` | 0.10.0 | **0.13.0** | exact pin, moves with gpui-component | none declared |
| `notify-debouncer-mini` | workspace (fm-core) | `0.7.0` | 0.7.0 | **0.8.0** | 0.x minor = breaking; API break (§3.2) | **1.91** |
| `windows` | workspace (fm-ui, fm-shoot; Windows only) | `0.62` | 0.62.2 | 0.101.0 | **hold at 0.62** (§3.4) | 1.85 |
| `zstd` | fm-tarpack | `0.14.4` | 0.14.4 | 0.14.5 | lock only; **bundled libzstd 1.5.7 → 1.6.0** | 1.64 |
| `serde_json` | fm-core, fm-dbmanager (dev), task-plan-guard | `1` | 1.0.154 | 1.0.157 | lock only | 1.71 |
| `regex` | fm-dbmanager | `1` | 1.13.1 | 1.13.2 | lock only | 1.65 |
| `sha2` | fm-dbmanager, fm-tarpack | `0.11.0` | 0.11.1 | 0.11.3 | lock only | 1.88 |
| `toml` | fm-dbmanager, fm-tarpack | `1.1.6` | 1.2.1 | 1.2.3 | lock only | 1.85 |
| `tempfile` | workspace | `3` | 3.27.0 | 3.27.0 | current | 1.63 |
| `async-channel` | workspace | `2` | 2.5.0 | 2.5.0 | current | 1.60 |
| `directories` | workspace | `6` | 6.0.0 | 6.0.0 | current | — |
| `image` (png only) | workspace (fm-shoot) | `0.25` | 0.25.10 | 0.25.10 | current | 1.88 |
| `log` | workspace | `0.4` | 0.4.35 | 0.4.35 | current | 1.71 |
| `raw-window-handle` | workspace (fm-ui, Windows) | `0.6` | 0.6.2 | 0.6.2 | current | 1.64 |
| `rusqlite` (bundled; `backup` in fm-dbmanager, fm-pipeline dev) | filemanager (optional + dev), fm-dbmanager, fm-pipeline (dev) | `0.43` | 0.43.0 (`libsqlite3-sys` 0.40.0) | 0.43.0 | current | 1.89 |
| `winresource` | filemanager (Windows build) | `0.1` | 0.1.34 | 0.1.34 | current | — |
| `serde` | fm-core, fm-dbmanager, fm-tarpack | `1` / `1.0.229` | 1.0.229 | 1.0.229 | current | 1.56 |
| `thiserror` | fm-core | `2` | 2.0.21 | 2.0.21 | current | 1.77 |
| `time` | fm-core | `0.3` | 0.3.55 | 0.3.55 | current | 1.88 |
| `flate2` | fm-tarpack | `1.1.10` | 1.1.11 | 1.1.11 | current | 1.67 |
| `liblzma` (static) | fm-tarpack | `0.4.8` | 0.4.9 | 0.4.9 (`liblzma-sys` 0.4.9 → 0.4.10 in the lock) | current; `-sys` lock only | 1.60 |
| `tar` (no default features) | fm-tarpack | `0.4.46` | 0.4.46 | 0.4.46 | current | 1.63 |

So only three things are really outdated: the **GPUI family** (four
crates that move as one), **`notify-debouncer-mini`**, and **lock-only
drift** (about 70 entries, five of them direct dependencies, plus the
bundled zstd C library). `windows` 0.101 exists but must not be taken
(§3.4).

`cargo update --dry-run --verbose` also lists `generic-array` 0.14.7
(0.14.9 available) as held back by an upstream requirement; it is
transitive and not ours to move.

### 2.2 CI-pinned tools (`.github/workflows/ci.yml`)

| What | Pinned at | Latest known |
|---|---|---|
| `cargo-nextest` (via `taiki-e/install-action`) | 0.9.152 (2026-11-13) | 0.9.152 (crates.io, 2026-12-07): current |
| `taiki-e/install-action` | SHA 75a7c0f… = v2.90.6 (2026-11-18) | not checked (§2.3) |
| `Swatinem/rust-cache` | SHA d1527c8… = v2.9.3 (2026-10-20) | not checked |
| `samypr100/setup-dev-drive` | SHA 562171f… = v4.1.0 (2026-08-02) | not checked |
| `actions/checkout` | tag `v5` (not a SHA) | not checked |
| `actions/upload-artifact` | tag `v6` (not a SHA; `windows-build` only, which is off) | not checked |
| `dtolnay/rust-toolchain` | branch `master`, `toolchain: stable` | moving by design |

### 2.3 What this survey could not see

- **GitHub.** This session had no GitHub API access (`gh` and the REST API
  were refused for every repository outside this one), so neither the
  GitHub release notes of gpui-kit / Zed nor the latest Action releases
  were read. The GPUI assessment rests on the crate sources and the trial
  upgrade instead (§3.3), which is the stronger evidence for "does our
  code still build and pass". M4 must look the Action versions up itself.
- **The local toolchain.** The planner's environment had `stable` =
  Rust 1.97.0 (rustup reports 1.100.1 available); the GPUI trial needed
  1.100, so it ran with a separately installed `1.100.1` toolchain.
  Implementer environments may be equally stale: every task plan says to
  check `rustc --version` first.
- **Windows.** The trial ran on Linux. `#[cfg(windows)]` code was
  checked only for `fm-ui` with a cross-target `cargo check` (§3.6); the
  window, the dialogs, the screenshots and the exe were not run.

## 3. Findings and decisions

### 3.1 Lock-only drift (M1)

A plain `cargo update` moves about 70 lock entries, none of them a
requirement change. The ones that matter: `zstd-sys` 2.1.3+zstd.1.5.7 →
2.2.0+zstd.1.6.0 (the C library compiled into the exe), `liblzma-sys`
0.4.10, `cc` 1.13.0 (the C build), and the five direct crates in §2.1.
In the trial upgrade the whole suite passed with these versions (§3.7).

**As landed (M1, reviewed 2026-12-07).** Three further facts:
- `windows` stays at 0.62.2. The lock gains `windows-sys` 0.101.0 and
  `windows-link` 0.101.0, and three existing Windows-side dependents move
  from `windows-sys` 0.61.2 onto 0.101: `async-signal` 0.2.15, `polling`
  3.12.0 and `dirs-sys` 0.5.0. `dirs-sys` is the Windows code under our
  `directories` dependency (the app's real folders: `user_app_dirs` in
  `crates/filemanager/src/app/dirs.rs`, over `crates/fm-core/src/dirs.rs`); it declares `windows-sys
  ">= 0.59.0"`, so cargo unified it onto 0.101. The symbols it uses still
  exist in 0.101, and `cargo check --locked -p fm-core -p fm-ui
  --all-targets --target x86_64-pc-windows-msvc` is clean, so no code
  changes. A Windows-only `directories` regression seen in `windows-test`
  CI (wrong or missing app-data or config folder) should be traced to this
  move first.
- `libloading` 0.7.4 was dropped from the lock: `dlib` now shares
  `libloading` 0.8.9.
- Decoding a `.tar.zst` with an older system zstd was **not** exercised:
  the Linux host had no `zstd` binary, so
  `system_tar::extracts_with_system_tar_preserving_modes` skipped that
  case (`.tar.xz` was extracted with the system `xz`). The 1.6.0 frame
  header is still pinned by `zstd_frame_window_is_bounded`, which passed.
  Cross-version zstd decode is left to the manual end-to-end check
  (`docs/tarpack-e2e.md`) once L6 produces an exe.

libzstd 1.6.0 keeps the RFC 8878 frame format, and our encoder settings
do not change. `fm-tarpack`'s `zstd_frame_window_is_bounded` test pins
the frame header we write (single segment, window ≤ 8 MiB, checksum), and
`system_tar::extracts_with_system_tar_preserving_modes` extracts with the
host's `tar` and `zstd` when they exist. Decision: take 1.6.0; a failure
of the frame test stops M1 and comes back here.

### 3.2 `notify-debouncer-mini` 0.8 / notify 9 (M2)

Breaking for us in one way: the handler receives a
`DebouncedEventBatch` (`Events(Vec<DebouncedEvent>)` or `Rescan`,
`#[non_exhaustive]`) instead of a `Vec<DebouncedEvent>`. The trial
compile failed in exactly the two handler closures of
`crates/fm-core/src/watch.rs`; nothing else uses the crate. MSRV 1.91.

**Decision: a `Rescan` (and any unknown future variant) counts as a
change of the watched file.** A rescan means events may have been missed,
so the file may have changed unseen. The Database Manager compares the
config's hash on reload, so an unchanged file does nothing visible; the
Tar Packager shows its "changed on disk" banner, from which the user
reloads. Rescans are rare (OS buffer overflow); a rare spurious banner is
better than a missed edit.

**Order: M2 before M3.** gpui-component 0.13 depends on notify 9. With M2
first, the end state has one `notify` in the lock; with M3 alone it would
hold notify 8 (ours) and 9 (gpui-component's).

**As landed (M2, ee4896f, reviewed 2026-12-07).**
- Lock: `notify-debouncer-mini` 0.7.0 → 0.8.0; added `notify` 9.0.0 and
  `xxhash-rust` 0.8.21. `notify` 8.2.2 stays, now only for gpui-component
  0.10, and M3 removes it. No other crate moved.
- Code: `batch_touches_file` in `crates/fm-core/src/watch.rs`. `Events`
  uses the existing settled-change rule, and `Rescan | _` counts as a
  change. The wildcard is required because `DebouncedEventBatch` is
  `#[non_exhaustive]`; an unknown future variant takes the safe side, as
  a rescan does.
- Visible effect: after a rescan the Tar Packager can rarely show its
  "manifest changed on disk" banner. Builds are unaffected, because
  `begin_build` refuses only on a real sha256 difference. The Database
  Manager shows nothing (it compares the config hash).
- Test gap, accepted: no test pushes a `Rescan` through the handler
  closures themselves, because the debouncer cannot emit one on demand.
  The pure function's unit tests cover the mapping.

**Lesson from M2: raising `rust-version` unlocks MSRV-gated lints.**
Moving to 1.92 switched on clippy's `duration_suboptimal_units`
(`Duration::from_hours` is stable since 1.91). That flagged one site,
`crates/fm-tarpack/src/archive/tests.rs:612`, which the orchestrator fixed
with `Duration::from_hours(24)`. M3 raises `rust-version` to 1.100, which
may unlock more such lints. M3's clippy runs (both commands, on a ≥ 1.100
toolchain) are therefore a real gate, not a formality. `#[cfg(windows)]`
code is not linted on Linux, so `windows-test` CI stays authoritative for
it.

M3 proved the point: at `rust-version = "1.100"` the pedantic, MSRV-gated
`clippy::map_unwrap_or` fired at about 29 sites, ten of them in
ui-implementer paths (see "As landed (M3)" in §3.3). The M3 trial had run
clippy with `rust-version` still at 1.90, so it missed them.

**Rule (from M2 and M3).** A task that raises `rust-version` must have its
trial, and its implementer, run both clippy commands with the bumped
`rust-version` already in the manifest, on a toolchain at least that new.
Lint sites in the task owner's paths are fixed in the task. Lint sites in
another role's paths are listed by the planner in the task plan before it
is approved:
- a mechanical, behaviour-identical, clippy-suggested fix with no visual
  decision (for example `cargo clippy --fix`) may land in the same task,
  recorded as a deviation from ownership by path, provided the reviewer
  confirms it is behaviour-identical and no other role is editing those
  files at the time;
- anything else goes to that role (the ui-implementer for view, widget,
  theme and scenario paths) as its own task, ordered before the bump lands.

**Local toolchain in this container.** Up to M2, the default `stable`
was 1.97, whose clippy raised unrelated `doc_markdown` findings, so
verification used a separately installed `+1.100.1` (which has no
rustfmt). During M3 the implementer ran `rustup update stable`: the
default `stable` is now 1.100.1, so plain `cargo` (including `cargo fmt`
and `cargo clippy`) is at least 1.100 and `+1.100.1` is no longer
needed.

### 3.3 The GPUI family (M3)

**Which versions go together.** gpui-component pins `gpui-pre` exactly,
release by release (crates.io dependency data):

| gpui-component / gpui-kit-assets | gpui-pre / gpui-pre-platform | windows | Rust |
|---|---|---|---|
| 0.10.0 (today) | =0.3.12 | gpui-component: ^0.58; GPUI: ^0.62 | ≤ 1.97 works |
| 0.11.0 (2026-11-23) | =0.3.14 | ^0.58; ^0.62 | ≤ 1.97 works |
| 0.12.0 (2026-11-30) | =0.3.15 | ^0.62; ^0.62 | **≥ 1.100** |
| 0.13.0 (2026-12-07) | =0.3.16 | ^0.62; ^0.62 | **≥ 1.100** |

(`gpui-pre` 0.3.13 has no matching gpui-component.) Target: **0.13.0 with
0.3.16**, the newest consistent set, released today. 0.11.0 with 0.3.14
was the fallback if Rust 1.100 was not wanted; the human chose 0.13.0 /
0.3.16 (§7, Q1).

**Rust 1.100.** `gpui-pre-macros` 0.3.15 and later call
`str::trim_prefix`, stable since Rust 1.100.0. GPUI declares no
`rust-version`, so cargo does not warn: on an older toolchain the build
fails inside `gpui-pre-macros` with `E0658 use of unstable library
feature trim_prefix_suffix`. CI uses latest stable (1.100.1 today), so
CI is fine. **Decision (§7, Q1): set the workspace `rust-version` to "1.100"
in M3**, so an old toolchain gets cargo's clear "requires rustc 1.100"
message. `rust-toolchain.toml` stays on the `stable` channel (CLAUDE.md:
"latest stable, not pinned"); a contributor whose installed `stable` is
older runs `rustup update stable`.

**API breaks found by the trial upgrade** (each fixed in the scratch copy
to find the next; all in backend-owned files):

1. GPUI 0.3.16 adds a blanket `impl<T: Element> IntoElement for T`
   (`gpui-pre` `src/element.rs`). Our own `IntoElement` impls for
   `probe::Recorded<E>` and `probe::Tagged<E>`
   (`crates/fm-ui/src/probe.rs`) now conflict (E0119). Fix: delete both
   impls and the unused import; the blanket impl does the same thing.
2. `App::open_window` now returns `Task<anyhow::Result<WindowHandle<V>>>`
   and opens the window on a later tick; its builder closure must be
   `'static`; the synchronous `open_window_sync` is crate-private. Callers:
   `open_main_window` and `run_with` in `crates/filemanager/src/lib.rs`;
   the test `init_app_with_closed_gate_shows_loading` in
   `crates/filemanager/src/app/tests.rs`; `run_scenario` in
   `crates/fm-shoot/src/lib.rs`; two tests in `crates/fm-shoot/src/tests.rs`;
   and `crates/fm-ui/examples/dialog_check.rs` (Windows only). Fix:
   `open_main_window` returns the `Task`; callers await it in a
   `cx.spawn` (app, harness, example) or with
   `cx.foreground_executor().block_test(task)` (tests; `block_test` is on
   `ForegroundExecutor`, behind GPUI's `test-support`). The self-check's
   500 ms timer starts after the window has opened.

With those two fixes the whole workspace compiled on Linux and the tests
passed. The trial's clippy runs were clean, **but they ran with
`rust-version` still at 1.90**. With `rust-version = "1.100"` in effect,
the MSRV-gated pedantic lint `clippy::map_unwrap_or` fires at about 29
`.map(..).unwrap_or_default()` sites. Ten of them are in ui-implementer
paths: `crates/filemanager/src/tools/dbmanager/view/{checklist,link_fields,linked_objects,mod,picker,workspace}.rs`,
`crates/filemanager/src/tools/pipeline/view/mod.rs`, and
`crates/filemanager/src/tools/dbmanager/view/tests/{keys,picker,tooltips_sheet}.rs`.
The earlier claim here, that no view, widget, theme or scenario file
needed a change, was wrong. The M3 task plan said the same and was not
corrected before M3 ran. How it was handled: "As landed (M3)" below; the
general rule: "Lesson from M2" in §3.2.

**gpui-component's new `gpui-pre` feature.** From 0.12.0 gpui-component
makes `gpui-pre` an optional dependency behind its default feature
`gpui-pre` (an alternative backend, `gpui-fast`, is behind another
feature). We keep gpui-component's default features, so nothing changes
for us; M3 must not set `default-features = false` on it.

**What did not change and is pinned by our tests.** The two GPUI log
messages the path-loss logger matches
(`crates/fm-ui/src/platform/path_loss.rs`: "dragged file name is not
UTF-16", "unable to read file name of dragged file") are unchanged in
`gpui-pre-windows` 0.3.16 (`src/clipboard.rs`). The Windows-only test
`gpui_message_texts_are_pinned` will confirm it in `windows-test`.

**Rendering.** gpui-component 0.10 → 0.13 and GPUI's own stack (taffy
0.15 → 0.16, tiny-skia 0.12, usvg 0.49) may change pixels. On Linux the
view tests (bounds, tags, tooltips, keyboard) are the only proof; the
screenshots are Windows-only and `windows-build` is off (§6). The
reviewer's findings after M3 sharpen this to *expect* drift (§3.6, "Left
to L6").

**As landed (M3, 285aec8, reviewed 2026-12-07).**
- Pins: `gpui-pre` =0.3.16, `gpui-pre-platform` =0.3.16,
  `gpui-component` =0.13.0, `gpui-kit-assets` =0.13.0. `windows` stays
  "0.62"; `rust-version` = "1.100". The `windows` 0.58 family and `notify`
  8.2.2 are gone from the lock.
- `crates/fm-ui/src/probe.rs`: its two `IntoElement` impls (`Recorded`,
  `Tagged`) are deleted; GPUI's blanket impl replaces them.
- Async `open_window`:
  - `open_main_window` returns a `Task`;
  - `run_with` starts the self-check timer only after the window has
    opened, and on `Err` prints, marks the run failed and quits;
  - the harness's `run_scenario` awaits the window in its task;
  - the three tests (the app's closed-gate test and fm-shoot's two
    dark-flag tests) resolve it with `block_test`;
  - `crates/fm-ui/examples/dialog_check.rs` moved its whole dialog
    sequence, and the `--click` early return, into the task that awaits
    the window, so no dialog can show before its owner window exists.
- `CLAUDE.md`: its four version strings updated.
- **Deviation from ownership by path.** The implementer fixed the
  `map_unwrap_or` sites with `cargo clippy --fix` (to `map_or_default`),
  including the ten in ui-implementer paths listed above. The reviewer
  confirmed every change is behaviour-identical: still lazy, same types,
  no visual decision. The reviewer ruled it acceptable to land them
  without a ui-implementer run because:
  - no ui-implementer was running, so there was no conflict over those
    files;
  - the edit is clippy's own suggestion;
  - a separate UI task for a mechanical lint fix would have cost a run
    and changed nothing a user sees.
  
  Recorded here as an accepted exception, not a precedent beyond the
  rule in §3.2.

### 3.4 `windows` stays at 0.62

The root `Cargo.toml` says `windows` is "Same version GPUI uses on
Windows". GPUI 0.3.16 (`gpui-pre`, `gpui-pre-windows`) still requires
`windows ^0.62`, and gpui-component 0.12+ moved from ^0.58 to ^0.62. So
the requirement stays `"0.62"` (0.62.2 is the newest 0.62.x), the comment
stays true, and M3 *removes* the `windows` 0.58 family from the exe's
graph (the trial lock for `x86_64-pc-windows-msvc` held only 0.62.2).
`windows` 0.101 would put a second copy of the crate in the exe and
expose our COM dialog and shell code (`win_dialog.rs`, `win_shell.rs`,
fm-shoot's `cursor.rs`) to any API change between the two, for no gain;
it waits for GPUI to move.

### 3.5 `rust-version`

`[workspace.package] rust-version = "1.90"` is already untrue on `main`:
the Linux test graph holds `oo7` 0.6.0 (1.92, through `gpui-pre-linux`)
and `notify-types` 2.3.1 (1.91). Nothing in CI tests an old toolchain.
Decision (§7, Q1): M2 raises it to "1.92", M3 to "1.100". The alternative,
dropping the field, loses cargo's clear message.

### 3.6 What can be proved where

| Check | Linux (implementer) | `windows-test` CI | `windows-build` CI (off until layout L6) | Human on Windows |
|---|---|---|---|---|
| fmt, both clippy runs, nextest, doctests | yes | yes (incl. `#[cfg(windows)]`) | — | — |
| `#[cfg(windows)]` code compiles | partly: `cargo check -p fm-ui --all-targets --target x86_64-pc-windows-msvc` works on Linux with `rustup target add x86_64-pc-windows-msvc` (no C dependency in fm-ui's graph); the app, fm-shoot and the domain crates cannot be cross-checked (zstd, liblzma and SQLite need MSVC) | yes | — | — |
| Windows-only tests (`gpui_message_texts_are_pinned`, notify's Windows backend, `win_dialog`/`win_shell`) | no | yes | — | — |
| Release exe links, `dumpbin` shows no CRT/zstd/liblzma/sqlite3 DLL, self-check | no | no | yes | by hand (`CLAUDE.md`, Commands) |
| Screenshots, determinism gate, side-by-side with the manual's PNGs | no | no | yes | — |
| Real dialogs (`docs/gpui-dialogs-check.md`), Explorer drop, end-to-end checks (`docs/tarpack-e2e.md`, `docs/dbmanager-e2e.md`) | no | no | no | yes |

**Left to L6 after M3** (the reviewer's findings; §7, Q5: no manual step
before L6):
- **The renderer moved.** The Windows DirectX renderer moved from
  `gpui-pre-windows` into a new crate, `gpui-pre-d3d11`, which is on by
  default. Its shaders changed: `alpha_correction.hlsl` was removed, a
  colour-space comment changed, a depth buffer and quad culling were
  added.
- **The rest of the stack moved too:** taffy 0.16, tiny-skia 0.12,
  usvg/resvg 0.49, harfrust 0.12 and gpui-component 0.13.
- **Expect real pixel drift** in text anti-aliasing, gradients and
  icons, and possibly spacing; not only noise.
- **At L6:**
  - run `dumpbin /dependents` on the release exe. `d3d11.dll` and
    `d3dcompiler_47.dll` are system DLLs and allowed; the CRT, `zstd*`,
    `liblzma*`, `sqlite3*` and `WebView2Loader.dll` stay forbidden;
  - re-check that the self-check opens the window, draws, comes to the
    foreground and exits 0;
  - rerun `docs/gpui-dialogs-check.md`, both with and without `--click`;
  - do a keyboard pass through the Database Manager: the picker, the
    checklists and the save bar;
  - regenerate the manual's screenshots.
- **CI after M4 (reviewer's finding).** The `windows-build` job has not
  run since M4, so `actions/upload-artifact` v7 and the rest of the job
  are unverified until L6's first run.
- **The side-by-side step's `git` calls now run without the token (M4).**
  `actions/checkout` v6 and later stores the auth header in a file under
  `$RUNNER_TEMP`, which `.git/config` links with
  `includeIf "gitdir:<GITHUB_WORKSPACE>/.git"`; it is no longer stored in
  `.git/config` itself. `windows-build`'s side-by-side step (`ci.yml`, about
  lines 308–311) runs `git fetch --no-tags --depth=1 origin $env:BASE_SHA`
  and `git archive` inside the Dev Drive copy made by
  `.github/scripts/use-dev-drive.ps1`. That path does not match the
  `includeIf`, so the fetch is unauthenticated. The repository is public,
  so fetching a reachable SHA still works. If the repository became
  private, the step would break; the fix would be to run the fetch in
  `$GITHUB_WORKSPACE`, or to have `use-dev-drive.ps1` re-point the
  credentials.

### 3.7 Trial results

On the scratch copy with M1 + M3 applied (notify left at 0.7 so GPUI
could be judged alone) and Rust 1.100.1, after the two fixes of §3.3:
- `cargo check --workspace --all-targets`: clean.
- `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
  and `cargo clippy -p fm-shoot --all-targets -- -D warnings`: clean
  (pedantic), **but with `rust-version` still at 1.90**. At 1.100,
  `map_unwrap_or` fires (§3.3, corrected after M3).
- `cargo test --workspace`: **all 1,634 tests pass** (852 in the app,
  including every view test; 336 in fm-tarpack, including
  `zstd_frame_window_is_bounded` on libzstd 1.6.0; the harness's
  `steps_play*` and dark-flag tests; doctests). The host had no `zstd`
  binary, so the system-`tar` extraction test skipped its zstd case.
- the four dependency-graph steps of the `linux` job: all pass.
- `cargo check -p fm-ui --all-targets --target x86_64-pc-windows-msvc`
  (cross-target, on Linux): `win_dialog.rs` and `win_shell.rs` compile
  unchanged; the only error is the expected one in
  `examples/dialog_check.rs` (`open_window` returns a `Task`).
- For the exe's target, the lock holds one `windows` (0.62.2); `windows`
  0.58 is gone.

Then M2 on top (notify-debouncer-mini 0.8, the `watch.rs` change of
§3.2): `notify` 8 left the lock (one `notify`, v9), fm-core's clippy was
clean and its 24 tests passed.

What the trial did not do: run anything on Windows (the window, the
dialogs, the capture tests, the exe, `dumpbin`).

### 3.8 As landed (M4, reviewed 2026-12-07)

| Action / tool | Before | After | SHA | Uses |
|---|---|---|---|---|
| `actions/checkout` | tag `v5` | v7.0.1 | `3d3c42e5aac5ba805825da76410c181273ba90b1` | 3 |
| `actions/upload-artifact` | tag `v6` | v7.0.2 | `cf430e030ddbb5b0abf93d22962f4752f3646cd9` | 2, both in `windows-build` |
| `taiki-e/install-action` | v2.90.6 | v2.90.16 | `ba5e746c23a7afe3397118297613968c6e2d46e6` | 3 |
| `Swatinem/rust-cache` | v2.9.3 | unchanged: already the latest | — | — |
| `samypr100/setup-dev-drive` | v4.1.0 | unchanged: already the latest | — | — |
| `cargo-nextest` | 0.9.152 | unchanged: already the latest | — | — |

- `dtolnay/rust-toolchain@master` with `toolchain: stable` stays, by the
  human's decision (§7, Q2). It is the only action not pinned by SHA.
- Each SHA was checked against its upstream tag with `git ls-remote`.
  The tags are lightweight, so the tag SHA is the commit SHA.
- Only the `linux` and `windows-test` jobs can verify this on the PR;
  `windows-build` stays skipped (`if: false`) until L6. The two
  checkout-related risks for L6 are in §3.6, "Left to L6 after M3".

## 4. Cross-cutting rules (bind every task)

- `Cargo.lock` stays committed; every command runs with `--locked` once
  the task's own `cargo update` is done; CI uses `--locked`.
- GPUI crates and gpui-component stay pinned **exactly** (`=`), and move
  only in M3, together, as their own reviewed change.
- Clippy `pedantic` with `-D warnings`, `cargo fmt` clean; fix findings,
  or a scoped `#[expect(clippy::<lint>, reason = "...")]`.
- CI's four dependency-graph steps in the `linux` job stay green (quoted
  in each task plan): domain crates never depend on `gpui-pre`,
  `gpui-pre-platform` or `gpui-component`; fm-ui depends on no domain
  crate but fm-core and never on the app; `test-support` never reaches the
  release graph; `rfd` never reaches the app; nothing depends on fm-shoot.
- The exe keeps the static CRT and imports no `zstd*`, `liblzma*`,
  `sqlite3*` or CRT DLL. Until L6 turns `windows-build` back on, this is
  proved only when L6 turns that job back on (§7, Q5).
- Tests touch only temp directories; unit-test data is inline.
- Every task ends with the `reviewer`.
- Ownership by path (CLAUDE.md): every file M1–M4 touch is the backend
  implementer's (`Cargo.toml`s, `Cargo.lock`, fm-core, fm-ui's
  `probe.rs`/`platform/`/`examples/`, the app outside `view/`, fm-shoot
  outside `scenarios/`, `.github/`, docs). The views, widgets, theme and
  scenarios are not touched.

## 5. Milestones

Low risk to high risk. Each is one implementer run, ends with the
reviewer, and leaves `main` green.

| # | Task plan | What | Risk | Depends on |
|---|---|---|---|---|
| M1 | [M1-lockfile-refresh.md](../tasks/dependency-upgrade/M1-lockfile-refresh.md) | `cargo update`: lock-only, no manifest change | low (C libraries: zstd 1.6.0) | none |
| M2 | [M2-notify-debouncer-0-8.md](../tasks/dependency-upgrade/M2-notify-debouncer-0-8.md) | notify-debouncer-mini 0.8 in fm-core's watcher; `rust-version` 1.92 | low–medium (watcher timing; Windows backend only in CI) | M1 |
| M3 | [M3-gpui-0-3-16.md](../tasks/dependency-upgrade/M3-gpui-0-3-16.md) | gpui-pre/-platform 0.3.16, gpui-component/gpui-kit-assets 0.13.0, `windows` held at 0.62, `rust-version` 1.100, the two API fixes, CLAUDE.md | **high** (async window opening; rendering; Windows behaviour seen only in CI and by hand) | M2 |
| M4 | [M4-ci-actions.md](../tasks/dependency-upgrade/M4-ci-actions.md) | refresh the GitHub Actions (§7, Q2) and the nextest pin, SHA-pin the two tag-pinned actions | low, CI-only | none (any time; best after M3 so CI changes one thing at a time) |

**No UI pipeline.** The trial found no change needed in any
ui-implementer path. A pure API-compatibility fix is not a design change,
so it would not go to the ui-designer in any case. If M3's implementer
finds a view test that fails because of the upgrade (a changed size,
focus order or tooltip of a gpui-component widget), the rule is: the
implementer does not edit `src/app/view/`, `src/tools/*/view/`, fm-ui's
`theme/`/`widgets/`, or `crates/fm-shoot/src/scenarios/`; it reports the
failure, and the planner writes a `U` task for the ui-implementer
(compile-only fixes), or, if the widget now behaves or looks different
in a way the design cares about, hands it to the ui-designer. M3 does not
land with a failing test.

**Interleaving with other live work.**
- M3 edits `crates/fm-ui/src/probe.rs`, `crates/filemanager/src/lib.rs`,
  `crates/filemanager/src/app/tests.rs` and `crates/fm-shoot/src/{lib,tests}.rs`:
  it must not run at the same time as any task editing those files.
- **Layout L6** (turn `windows-build` back on, check the exe, regenerate
  every manual image) waits for the last Database Manager task. If M3
  lands **before** L6, L6's first green run proves the upgraded exe and
  captures the manual's images with the new GPUI: one regeneration, not
  two. Decided: M3 runs before L6 (§7, Q4).

## 6. Risks

1. **Async window opening (M3).** The window now opens after
   `open_window` returns. Anything that assumed the window exists right
   after the call (the harness's cursor parking, `win_dialog`'s owner
   capture inside the builder, the self-check timer) must move into the
   awaited continuation. The harness and the dialog owner run only on
   Windows: `windows-test` (capture tests) and, for the dialogs, L6 (§7, Q5)
   prove them.
2. **Rendering drift (M3).** Not visible on Linux; the manual's PNGs are
   already stale since the GPUI cutover and are regenerated by L6.
3. **Rust 1.100 (M3).** Every contributor and agent environment needs
   stable ≥ 1.100. A stale `stable` fails with a clear cargo message once
   `rust-version` is set.
4. **Weekly GPUI churn.** gpui-pre and gpui-component release every week;
   by the time M3 runs there may be a 0.3.17/0.14.0. M3 takes the versions
   named in its plan (§7, Q1); a newer pair is
   a new trial, not an in-flight change.
5. **The exe's static linking is unproved in CI** while `windows-build` is
   off (M1's `cc`/zstd/liblzma changes, M3's GPUI). L6 closes it; no
   manual check in between (§7, Q5).
6. **notify 9's Windows backend (M2)** is new code (shared parent
   watches, no idle polling); proved by `windows-test`'s watcher tests
   only.

## 7. Decisions (the human, 2026-12-07)

The human answered Q1–Q5 in the main conversation on 2026-12-07; the
orchestrator relayed the answers to the planner. M1–M4 are approved.

- **Q1 — Rust 1.100 and `rust-version`: yes.** GPUI 0.3.16 /
  gpui-component 0.13.0 need Rust ≥ 1.100, and CI's latest stable already
  meets that. `rust-version` goes to "1.92" in M2 (notify 9 needs 1.91;
  the Linux test graph already needs 1.92) and to "1.100" in M3, so that
  an old toolchain gets cargo's clear error. M3 targets **exactly**
  `gpui-pre`/`gpui-pre-platform` =0.3.16 and
  `gpui-component`/`gpui-kit-assets` =0.13.0, not whatever is newest when
  it runs. The trial proved this pair; a newer pair would need a new trial.
  The 0.11.0 / 0.3.14 fallback is dropped. `windows` stays at 0.62.
- **Q2 — GitHub Actions: yes, M4 is in scope.** Every action is
  SHA-pinned, including `actions/checkout` and `actions/upload-artifact`,
  which are on moving tags today. `dtolnay/rust-toolchain@master` with
  `toolchain: stable` stays as it is, because that is how CI tracks the
  latest stable Rust that M3 relies on.
- **Q3 — Hold nothing back beyond `windows` 0.62.** GPUI 0.3.16 and
  gpui-component 0.13.0 require `windows ^0.62`, so 0.101 would only add a
  second copy (§3.4).
- **Q4 — M3 runs before layout L6.** L6's first green `windows-build`
  run then proves the upgraded exe, and the manual's images are
  regenerated once, on the new GPUI.
- **Q5 — No manual Windows step after M3; L6 covers it.** The real file
  dialogs (`docs/gpui-dialogs-check.md`), the self-check and `dumpbin`
  on a release exe wait for L6. After each of M1–M4, the `windows-test`
  CI job still covers clippy and the tests on Windows (Windows-only code,
  capture tests, `gpui_message_texts_are_pinned`, notify's Windows
  backend). The cost is accepted: a regression that only the real
  window, a real dialog or the exe's link shows will first be seen in L6.
