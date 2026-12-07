# M1 — Refresh `Cargo.lock` to the latest semver-compatible versions

Status: approved (2026-12-07, the human's answers to the plan's questions, relayed by the orchestrator)
Project: dependency-upgrade   Depends on: none. Runs first. No other task
may edit `Cargo.lock` while it runs.

## Goal

Run a plain `cargo update`, so that every dependency the manifests already
allow moves to its newest compatible release, and prove the workspace is
unchanged in behaviour. No `Cargo.toml` changes.

## Context

**Why this comes first.** It is the lowest-risk step of the upgrade: no
manifest requirement changes, no API change in our code is expected, and
it separates "patch and minor drift" from the breaking upgrades that
follow (the file watcher crate, then the GPUI stack). If something
regresses here, the cause is one of the crates listed below, not our code.

**What moves** (surveyed 2026-12-07 with `cargo update --dry-run` on
`main` at dddafa3; the registry may have moved since, which is fine: take
whatever `cargo update` picks on the day). About 70 lock entries change.
The ones that are direct dependencies of ours, or that compile C code
into the exe:

| Crate | From | To | Why it matters |
|---|---|---|---|
| `zstd` / `zstd-safe` / `zstd-sys` | 0.14.4 / 8.3.0 / 2.1.3+zstd.1.5.7 | 0.14.5 / 8.4.0 / 2.2.0+zstd.1.6.0 | **bundled libzstd C library 1.5.7 → 1.6.0**, built with `cc` into the exe (Tar Packager `.tar.zst`) |
| `liblzma-sys` | 0.4.9 | 0.4.10 | bundled liblzma C source (Tar Packager `.tar.xz`) |
| `cc` / `find-msvc-tools` | 1.11.2 / 0.1.15 | 1.13.0 / 0.1.17 | the C build of zstd, liblzma and SQLite (static CRT on Windows via `.cargo/config.toml`) |
| `serde_json` | 1.0.154 | 1.0.157 | fm-core state store, task-plan-guard |
| `regex` (+ `regex-automata`, `regex-syntax`) | 1.13.1 | 1.13.2 | fm-dbmanager config patterns |
| `sha2` | 0.11.1 | 0.11.3 | archive checksums, dbmanager |
| `toml` (+ `toml_edit`, `toml_parser`) | 1.2.1 | 1.2.3 | the tarpack manifest and dbmanager config parsers |

Everything else in the list is transitive (GPUI's, zbus, hyper, rustls,
zerocopy, ...). The GPUI crates do not move: they are pinned with `=` in
the root `Cargo.toml`, and stay pinned in this task. `windows` stays at
0.62.2. The lock gains `windows-sys` 0.101.0 and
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

Already at their latest release and therefore unchanged: `tempfile`
3.27.0, `async-channel` 2.5.0, `directories` 6.0.0, `image` 0.25.10,
`log` 0.4.35, `raw-window-handle` 0.6.2, `rusqlite` 0.43.0
(`libsqlite3-sys` 0.40.0), `winresource` 0.1.34, `serde` 1.0.229,
`thiserror` 2.0.21, `time` 0.3.55, `flate2` 1.1.11, `liblzma` 0.4.9,
`tar` 0.4.46.

**The zstd C library change.** libzstd's frame format is the stable
RFC 8878 format; a 1.6.0 encoder writes frames every 1.x decoder reads,
and the archive writer's settings (level, window size: see
`crates/fm-tarpack/src/format.rs` and `src/archive/encode.rs`) do not
change. The archive writer verifies every archive after writing it
(`crates/fm-tarpack/src/archive/verify.rs`), and its tests round-trip
real archives in a temp directory. Compressed bytes may differ from those
produced by 1.5.7; no test may compare compressed output byte for byte
(check: `grep -rn "zstd" crates/fm-tarpack/src/**/tests.rs`; if one does,
report it rather than updating an expected byte string).

**Rules that bind this task** (from `CLAUDE.md`):
- `Cargo.lock` is committed and CI builds with `--locked`.
- GPUI crates and gpui-component are pinned exactly; this task does not
  touch those pins.
- Clippy `pedantic` with `-D warnings`; fix a new finding, or scope an
  `#[expect(clippy::<lint>, reason = "...")]`, never a crate-wide `allow`.
- Tests that touch the filesystem run in a temp directory.
- The release exe never contains `test-support`, and CI's dependency-graph
  checks stay green (commands below).
- You own `Cargo.lock`. You commit only your own paths with
  `git commit -- <path>...`.

**Toolchain.** Any stable Rust ≥ 1.92 works for this task (the Linux test
graph already holds `oo7` 0.6.0, which needs 1.92). `rustc --version`
first; if the active `stable` is older, `rustup update stable`.

## Files

- `Cargo.lock` — the only file this task changes.

Do not edit any `Cargo.toml`, any source file, `CLAUDE.md` or the CI
workflow. If a test or lint fails because of an update, stop and report
which crate and which test; do not fix code in this task, and do not hold
a crate back with `cargo update --precise` without reporting why.

## Acceptance criteria

1. `git diff --stat` lists `Cargo.lock` only.
2. `cargo update --dry-run` afterwards reports nothing left to update
   except the deliberately held crates (the `gpui-pre*` family,
   `gpui-component`, `gpui-kit-assets`, `notify-debouncer-mini`,
   `windows` 0.101, `generic-array` 0.14.x behind an upstream pin); list
   the "Unchanged ... (available: ...)" lines of
   `cargo update --dry-run --verbose` in your report.
3. All of these pass, run from the workspace root:
   ```sh
   cargo fmt --all --check
   cargo clippy --workspace --exclude fm-shoot --all-targets --locked -- -D warnings
   cargo clippy -p fm-shoot --all-targets --locked -- -D warnings
   cargo nextest run --workspace --locked --profile ci   # or: cargo test --workspace --locked
   cargo test --doc --workspace --locked
   ```
4. The `linux` job's dependency-graph checks pass. Run each step's script
   from `.github/workflows/ci.yml` verbatim (steps "fm-* crates must not
   depend on the GPUI stack", "fm-ui must not depend on the app or a
   tool's domain crate", "GPUI test-support must not reach the release
   graph", "rfd must not reach the GPUI app"). The core commands are:
   ```sh
   cargo tree --locked -p <fm-core|fm-tarpack|fm-schedule|fm-pipeline|fm-dbmanager> -i <gpui-pre|gpui-pre-platform|gpui-component> -e normal,build,dev   # must say "did not match any packages"
   cargo tree --locked -p fm-ui -i <filemanager|fm-tarpack|fm-schedule|fm-pipeline|fm-dbmanager> -e normal,build,dev  # same
   cargo tree --locked -p filemanager -e features,normal,build --target x86_64-pc-windows-msvc -i <gpui-pre|fm-ui>   # no "test-support"
   cargo tree --locked -p filemanager -i fm-shoot --target all     # "did not match any packages"
   cargo tree --locked -p filemanager -i rfd --target all          # "did not match any packages"
   ```
5. The test run leaves no `FileManager` folder in the data folder: run the
   tests with `XDG_DATA_HOME=$(mktemp -d)` and check that folder after.

## Tests proving completion

No new tests. The existing suite is the proof, in particular:
- `crates/fm-tarpack/src/archive/tests.rs` and
  `crates/fm-tarpack/src/session/tests.rs` (zstd and xz round trips,
  verification). Two of them watch the libzstd 1.6.0 change directly:
  `zstd_frame_window_is_bounded` reads the frame header the new library
  writes (magic, no window descriptor in a single-segment frame, window
  ≤ 8 MiB, checksum flag), and `system_tar::extracts_with_system_tar_preserving_modes`
  extracts every format with the system `tar` and the system `zstd`/`xz`
  (an older decoder than 1.6.0 on most Linux hosts). That second test
  prints `skipped ...` and passes when a helper is missing: in your
  report, say whether `zstd --version` and `xz --version` worked on your
  host, so the reviewer knows whether cross-version decoding was really
  exercised. If `zstd_frame_window_is_bounded` fails, stop and report it:
  it means 1.6.0 writes a different frame header, which is a decision for
  the planner (hold `zstd-sys` back, or change the encoder settings), not
  a test to loosen;
- `crates/fm-dbmanager` tests (SQLite, toml, regex);
- `crates/fm-core` tests (state store, `serde_json`, the file watcher).

Commands: acceptance criterion 3.

## Out of scope

- Any `Cargo.toml` change, including `rust-version` (M2, M3).
- `notify-debouncer-mini` 0.8 (M2), the GPUI stack (M3), CI actions (M4).
- Regenerating screenshots or building the release exe.

## Risks

- **Only Linux is proved locally.** `#[cfg(windows)]` code and the C
  build under MSVC with `+crt-static` are covered by CI's `windows-test`
  job (clippy and nextest on `windows-2025`). The `windows-build` job
  (release exe, `dumpbin /dependents`, self-check) is off until layout L6
  turns it back on, so nothing in CI proves the exe still imports no
  `zstd*`/`liblzma*`/`sqlite3*`/CRT DLL. The `-sys` crates keep static
  linking across these patch releases, so the risk is low; say in your
  report that the dumpbin check is left to layout L6, which turns
  `windows-build` back on; no manual Windows check is planned before it.
- **zstd 1.6.0.** See Context. Archives built by the exe are extracted on
  a Linux target with its own zstd; frames stay format-compatible.
  `docs/tarpack-e2e.md` is the manual end-to-end check once an exe exists.
- **`cc` 1.13.** A new `cc` can change compiler flags. On Linux the build
  either works or fails loudly; on Windows only `windows-test` shows it.
