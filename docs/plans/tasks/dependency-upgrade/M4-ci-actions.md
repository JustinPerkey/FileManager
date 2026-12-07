# M4 — Refresh the versions CI pins (GitHub Actions, cargo-nextest)

Status: approved (2026-12-07, the human's answers to the plan's questions, relayed by the orchestrator)
Project: dependency-upgrade   Depends on: none in code. Run it after
dependency-upgrade M3 has landed, so that one PR never changes both the
dependencies and the CI machinery. May run at the same time as any task
that does not edit `.github/`.

## Goal

Bring every version `.github/workflows/ci.yml` pins up to its latest
release, pin the two actions that use a moving tag to a commit SHA, and
keep every job's behaviour the same.

## Context

**What CI pins today** (`.github/workflows/ci.yml`, 2026-12-07):

| Action / tool | Used in | Pinned at |
|---|---|---|
| `actions/checkout` | all three jobs | tag `@v5` (moving) |
| `dtolnay/rust-toolchain` | all three jobs | branch `@master`, input `toolchain: stable` |
| `taiki-e/install-action` | all three jobs | SHA `75a7c0f87bd666af3cdb75c5b9e9d03ab6044e6f` (v2.90.6, 2026-11-18) |
| `cargo-nextest` (installed by the above) | all three jobs | `tool: cargo-nextest@0.9.152` (2026-11-13) |
| `Swatinem/rust-cache` | all three jobs | SHA `d1527c8f67ef9af357290475d4af4b0fab8f12e0` (v2.9.3, 2026-10-20) |
| `samypr100/setup-dev-drive` | `windows-test`, `windows-build` | SHA `562171fe8df7401fdf582d766cd3b6ab80d5b1a0` (v4.1.0, 2026-08-02) |
| `actions/upload-artifact` | `windows-build` (off) | tag `@v6` (moving) |

`cargo-nextest` 0.9.152 was the newest release on crates.io on
2026-12-07; check again. The planner could not read GitHub releases
(no API access from its session), so the latest release of each action
is for you to look up.

**The pinning convention in this file**, which you keep: a third-party
action is pinned by full commit SHA with a trailing comment
`# vX.Y.Z (YYYY-MM-DD)` naming the release and its date; the nextest pin
has `# YYYY-MM-DD`. Layout L4 introduced it.

**Rules that bind this task** (from `CLAUDE.md` and the workflow):
- CI runs on `pull_request` only; a new push cancels the PR's superseded
  run. Do not change triggers, `concurrency`, job names, runners
  (`ubuntu-latest`, `windows-2025`), or any `run:` script.
- `windows-build` stays off (`if: false` and its comment): layout L6
  turns it back on. Update its `uses:` lines anyway, so they match the
  other jobs.
- `dtolnay/rust-toolchain@master` with `toolchain: stable` is how CI
  tracks the latest stable Rust; leave it as it is.
- You own `.github/`. Commit only your own paths.

## Files

- `.github/workflows/ci.yml`: `uses:` lines and their comments, and the
  `tool: cargo-nextest@...` input. Nothing else.
- `CLAUDE.md`: only if a line there names a version you change (today
  none does; it says "the actions L4 added are pinned by SHA").

## Acceptance criteria

1. Every third-party action (`taiki-e/install-action`,
   `Swatinem/rust-cache`, `samypr100/setup-dev-drive`) is on the SHA of
   its latest release, with the `# vX.Y.Z (date)` comment updated; the
   same SHA everywhere the action is used.
2. `actions/checkout` and `actions/upload-artifact` are on the SHA of
   their latest release in the major you choose, with the same comment
   format. If that is a new major, read its release notes and say in your
   report what changed for the inputs we use (`checkout`: none;
   `upload-artifact`: `name`, `path`, `if-no-files-found`).
3. `cargo-nextest` is on its latest release, the same in all three jobs,
   with its date comment. If its release notes change the `ci` profile's
   keys (`.config/nextest.toml`: `fail-fast`, `retries`, `slow-timeout`,
   `failure-output`, `test-groups`, overrides), report it.
4. `git diff` touches only `uses:` lines, their comments, and the nextest
   `tool:` line.
5. The workflow still parses: `actionlint` if available, otherwise
   `python3 -c "import yaml,sys; yaml.safe_load(open('.github/workflows/ci.yml'))"`.
6. On the PR, the `linux` and `windows-test` jobs pass; `windows-build`
   is skipped.

## Tests proving completion

The CI run of the PR (criterion 6). Locally only criterion 5 can be
checked; nothing in this task changes Rust code.

## Out of scope

- Any Rust dependency (M1–M3), turning `windows-build` on (layout L6),
  the PowerShell scripts in `.github/scripts/`, new CI steps.

## Risks

- A new action major can change defaults (for example the cache key of
  `rust-cache`, or `checkout`'s credential handling). A changed cache key
  only costs one cold run; anything else, report.
- `upload-artifact` runs only in `windows-build`, which is off: a broken
  input there will not show until L6. Read its release notes.
