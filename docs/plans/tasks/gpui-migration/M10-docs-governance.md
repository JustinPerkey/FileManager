# M10 — `CLAUDE.md`, docs, invariants and agent roles for the GPUI app

Status: approved (2026-11-21); amended 2026-12-02 after M9's review (the
post-M9 state below, `README.md`, `docs/tarpack-e2e.md`, stale comments, the
copy-review rule)
Project: gpui-migration   Depends on: M9 (landed, 822f748) and M11 (landed)

## Goal

Bring the project's governing text in line with the GPUI app: `CLAUDE.md`
(status, layout, commands, invariants, "Adding a tool", working style), the
tool docs, `README.md`, and the five agent roles in both
runtimes, using the invariant texts the human approved.

## Context

FileManager is now a GPUI + gpui-component app (`apps/filemanager`, package
and binary `filemanager`, lib `fm_app`); Tauri, React, TypeScript, npm and
ts-rs are gone (M9). M9 already rewrote `CLAUDE.md`'s Status, Layout and
Commands and left a note on the Invariants section ("Being rewritten for
GPUI (gpui-migration M10)…"; remove that note). M11 replaced the
Node hook with `devtools/task-plan-guard`.

### What M9 left stale (found in M9's review; fix all of it)

`CLAUDE.md` Layout (line numbers as of 822f748):

- The `src/tools/` entry (~185–188) and the `dbmanager/`, `schedule/` and
  `pipeline/` entries (~194, 197, 201) say each tool's "view/ is a
  placeholder". Every tool's `view/` holds its real views now (list the
  files by reading `apps/filemanager/src/tools/<tool>/view/`), and the
  Database Manager's Status paragraph ("views to come", if still present)
  must match the code.
- There is no `src/tools/tarpack/` entry. Add one in the same shape as the
  others (`backend.rs`, `model.rs`, `text.rs`, `fixtures.rs`, `tests.rs`,
  `view/`).
- The `src/app/` entry (~173–174): `view/` is described as "the chrome slot:
  ui-implementer's, placeholder.rs is the plain stand-in". There is no
  `placeholder.rs`; `app/view/` holds `sidebar.rs`, `notice.rs`,
  `drop_overlay.rs`, `close_prompt.rs`, `tests.rs`. Describe what is there.
- No entries exist for `src/theme/` (`tokens.rs`, the normative token
  source; `mod.rs`: `apply`, `init`, `set_override`) and `src/widgets/` (the
  shared controls). Add both, marked ui-implementer's.
- `src/shoot/` omits `compare.rs` (`filemanager-shoot --compare`, the
  side-by-side images CI uploads).
- `examples/dbmanager/` (~125–129): the `validation-cases.json` sentence is
  garbled ("the shared validate vectors: Rust / used by the rules tests; the
  other files by tests through include_str!"). Say: `validation-cases.json`
  holds the validate vectors read by `crates/fm-dbmanager/src/rules/tests.rs`;
  the other files are read by tests through `include_str!`.
- The `.claude/settings.json` bullet (~39–41) lists `audit` and `polish`
  among the sub-commands the UI roles use; after this task they use `shape`
  and `critique` only.
- Check the `.github/workflows/ci.yml` entry against the workflow's step
  names (`grep -n "name:" .github/workflows/ci.yml`).

`CLAUDE.md` Working style: the last paragraph says the ui-implementer
"builds and polishes, both audit before declaring done". Rewrite it to the
`impeccable` decision below (designer: `shape` and `critique`;
ui-implementer: `critique` of screenshots; no `audit`, no `polish`).

`README.md`:

- "manifests default to `%APPDATA%\FileManager\tarpack\manifests\`" is
  false for the GPUI app: no such folder is created or used. Manifests live
  wherever the user keeps them; Open has no start folder (the system's
  default), and Create from example's save dialog starts in the loaded
  manifest's folder, else Documents, else the home folder
  (`apps/filemanager/src/tools/tarpack/model.rs`, `create_from_example`,
  `default_start_dir`). Keep "App state is in `%APPDATA%\FileManager\`" (it
  is: `fm_core::AppDirs::from_system`, one subfolder per tool), and add that
  the Database Manager reads its config from
  `%ProgramData%\FileManager\dbmanager.toml`.
- "The first is the Tar Packager" undersells the app: name the tools it
  hosts (Pipeline, Tar Packager, Schedule Creator, Database Manager), saying
  which are stubs as `CLAUDE.md`'s Status does, and keep the Tar Packager
  paragraph that follows.

`docs/tarpack-e2e.md` (the manual release checklist):

- Step 5 (~line 37): "The UI uses `navigator.clipboard.writeText` with no
  clipboard plugin." Copy now goes through `Platform::copy_text`
  (`apps/filemanager/src/platform/`, GPUI's clipboard). Reword; keep the
  check itself (paste into Notepad, exact text).
- Step 10 (~47–66) is titled "WebView2 middle truncation" and has a 200%
  text pass that records "not applied by WebView2". Retitle it "Middle
  truncation". Describe the GPUI behaviour by reading
  `apps/filemanager/src/widgets/middle_path.rs` and the Tar Packager's
  `view/entry_table.rs` and `view/build_bar.rs`: there is one table layout
  (it scrolls sideways in a narrow window and never stacks rows), so drop
  "both table layouts"; check whether focusing a row or hovering a path
  still shows the full path before keeping that sentence. Remove the 200%
  text pass: text scaling is not a requirement (the accessibility invariant
  below). Keep the failure-recording and "report a follow-up UI task"
  instructions.
- Read the rest of the file for other Tauri or WebView2 assumptions.

Stale comments in Rust files this task owns (comments only; no code):

- `apps/filemanager/src/assets.rs` (lines 1, 17, 45) cite
  `apps/desktop/src/app/icons.tsx`. Say the icons are the SVGs in
  `assets/icons/` and names are the `icons!` list (the set was first
  transcribed from the Tauri app, if you keep the history).
- Comments that describe the Tauri app as present or future: "by the Tauri
  shell now and the GPUI app later" (`crates/fm-{pipeline,schedule,tarpack}/src/session/mod.rs`),
  "The Tauri command handlers are thin glue over [`Core`]"
  (`crates/fm-tarpack/src/session/core.rs`), "the Tauri commands"
  (`apps/filemanager/src/tools/{pipeline,schedule,tarpack}/backend.rs`), and
  any other hit of `grep -rnE "Tauri|React|\.tsx|webview" crates devtools apps/filemanager/src --include=*.rs`
  outside the ui-implementer's files. A comment that states history in the
  past tense ("ported verbatim from the Tauri view") may stay.
- Leave the ui-implementer's files alone (`theme/`, `widgets/`,
  `app/view/`, `tools/*/view/`, `shoot/scenarios/`): their stale comments
  (`theme/tokens.rs`, `theme/mod.rs`, `widgets/mod.rs`, `widgets/icon.rs`,
  `app/view/sidebar.rs`) and the dead `tokens_match_tokens_css` test are a
  separate UI task, which also updates `DESIGN.md` and `PRODUCT.md`.

### Copy changes after the cutover (planner decision, 2026-12-02)

M9 deleted the tests that compared each `text.rs` with the React copy; they
were the only literal guard on much of the tool copy, and the view and model
tests reference the `text.rs` constants, so a wording change now passes every
test. This is **accepted**: there is one copy left, and a snapshot of it
would be a second copy that every intended change edits twice. Instead, the
reviewer role (both runtimes) gains a check: a diff that changes a string in
`apps/filemanager/src/app/text.rs` or any `apps/filemanager/src/tools/*/text.rs`
is a copy change; the reviewer confirms the task plan or PR says it is
intended, and greps `docs/manual/user-manual.md`, `README.md` and
`docs/*.md` for the old wording, which must be updated in the same change.

Read the code to describe it accurately: `apps/filemanager/src/` (`lib.rs`,
`app/`, `platform/`, `jobs.rs`, `tools/mod.rs`, `tools/<tool>/{backend,model,text,fixtures}.rs`,
`tools/<tool>/view/`, `theme/`, `widgets/`, `shoot/`, `bin/`), the
crates' `session` modules, `.github/workflows/ci.yml`, `.claude/agents/*.md`,
`.codex/agents/*.toml`, `.claude/settings.json`. (`docs/plans/README.md` is the planner's; see below.)

### The human's decisions this text records

- **Accessibility (approved replacement).** "Keyboard operation and labels
  are requirements. Every interactive element is keyboard reachable and
  labelled (a visible label, or a tooltip for an icon-only control).
  Screen-reader support, axe-style audits, high contrast and text scaling
  are not requirements."
- **Paths (approved rewording).** "Paths are handled as the platform's path
  type, not as display strings. Code that renders a path does not assume it
  is valid UTF-8. File dialogs are our own wrapper over the Windows common
  item dialog and return paths exactly. Exception: Explorer drop is GPUI's
  and delivers only names that are valid Unicode; a dropped name it cannot
  deliver is reported to the user, never skipped silently."
- **`impeccable`:** kept (enabled in `.claude/settings.json`) for `shape`
  (design briefs) and `critique` (of generated screenshots) only; `audit`,
  `polish` and the detectors are removed from the UI roles.
- **Screenshots:** generated by `filemanager-shoot` (feature `shoot`, dev
  profile, Windows at 100% scale); CI uploads them and never fails on image
  differences; capture never ships in the release exe.
- **Fonts:** system fonts only: Segoe UI, and Cascadia Mono falling back
  to Consolas (no font is embedded).
- **File dialogs:** the native Windows file picker with file-type filters,
  a default extension and an initial folder, through
  `apps/filemanager/src/platform/win_dialog.rs` behind `Platform`; never
  `rfd`.
- **Windows 11 only;** Linux CI builds and runs headless tests (no Linux
  window backend).
- **Dependencies:** exact pins of `gpui-pre`, `gpui-pre-platform`,
  `gpui-component`, `gpui-kit-assets`; committed `Cargo.lock`; `--locked`;
  no vendoring; an upgrade is its own reviewed change.

### Invariant changes to make in `CLAUDE.md`

| Remove or replace | With |
|---|---|
| "A type that crosses the core/UI boundary is defined once and mirrored explicitly…" | "Views use the domain crates' session types through the tool's model; there is no mirror. The core/UI boundary is each tool's `backend.rs`, `model.rs` and `text.rs`, plus `platform/`, `jobs.rs` and the non-view files of `app/`." |
| The accessibility bullet | The approved text above. |
| The paths bullet | The approved text above. |
| The core/UI boundary bullet (`apps/desktop/src/lib/`; implementer owns `lib/`) | "The backend `implementer` owns `crates/**`, `devtools/**`, the app's `Cargo.toml`, `build.rs`, `assets/`, `main.rs`, `lib.rs`, `assets.rs`, `fonts.rs`, `jobs.rs`, `platform/`, the non-view files of `app/`, `tools/mod.rs`, each tool's `backend.rs`, `model.rs`, `text.rs`, `fixtures.rs`, the harness except `shoot/scenarios/`, CI and docs. The `ui-implementer` owns `theme/`, `widgets/`, `app/view/`, each tool's `view/`, and `shoot/scenarios/`." |
| `lib/generated/` and ts-rs bullet | Removed. |
| "The `fm-*` crates never depend on tauri…" | "The `fm-*` crates never depend on `gpui-pre`, `gpui-pre-platform` or `gpui-component`. Tools never import each other; shared domain code goes in `fm-core`, shared UI code in `apps/filemanager/src/{app,platform,jobs,widgets}`." |
| "Only `tools::register` calls `invoke_handler`…" | "Tools are registered in the single list in `apps/filemanager/src/tools/mod.rs` (`build`, `ToolId`)." |
| The webview CSP bullet | Removed. |
| (new) | "No filesystem or other blocking I/O on the UI thread: models call their backend through `jobs::Worker` and run long jobs with `jobs::spawn_thread`." |
| (new) | "The release exe never contains GPUI's `test-support` feature or the screenshot harness (feature `shoot`, binary `filemanager-shoot`)." |
| (new) | "GPUI crates and gpui-component are pinned exactly; `Cargo.lock` is committed and CI uses `--locked`; no vendoring; an upgrade is its own reviewed change." |

Keep unchanged: destructive operations, temp-dir tests, fmt/clippy
pedantic, no secrets, `.claude`/`.codex` role sync, review of every change.

### "Adding a tool" (rewrite)

1. A crate `crates/fm-<tool>` with no UI dependency and `[lints] workspace = true`;
   its session logic in `src/session/`, testable without the app.
2. `apps/filemanager/src/tools/<tool>/`: `backend.rs` (trait, one method per
   operation, and the real impl over the crate's `Core`), `model.rs` (the
   view-model entity), `text.rs` (copy), `fixtures.rs`
   (`#[cfg(any(test, feature = "shoot"))]`), `mod.rs` (`ToolHooks`), and
   `view/` (UI).
3. A `ToolId` variant and an entry in `tools::build`; fixture ids in
   `BackendSet`.
4. Its screenshot scenarios in `src/shoot/scenarios/`.
5. Persisted state under the tool's own namespace in `fm-core`'s `Store`.

### Other files

- `docs/pipeline.md`, `docs/schedule.md`: replace `lib/generated`, command
  and React references with the model and backend paths; keep the "where
  the hooks go" content.
- `docs/plans/README.md` is the planner's (the task-plan guard blocks
  implementers from it); its UI task template is already updated. Leave it.
- `.claude/agents/{planner,ui-designer,ui-implementer,implementer,reviewer}.md`
  and their `.codex/agents/*.toml` twins, same change in both:
  - all: no npm, npx, Tauri, React, TypeScript, `lib/`, `lib/generated`,
    `tokens.css`, axe or jsx-a11y; ownership per the boundary bullet above.
  - ui-designer: theme mapping and component inventory against
    gpui-component; acceptance in keyboard and label terms; `impeccable`
    `shape` and `critique` (of screenshots from `filemanager-shoot`) only.
  - ui-implementer: proves work with `#[gpui::test]` view tests and
    regenerated screenshots against the parity checklist; `impeccable`
    `critique` on screenshots only; no `audit`, no `polish`.
  - implementer: owns models, backends, text, fixtures, platform, jobs,
    harness, CI.
  - reviewer: drops axe, jsx-a11y and `/impeccable audit`, and the
    "types on both sides of the boundary agree" check (no mirror); checks
    keyboard reachability and labels, the no-I/O-on-UI-thread rule, the
    release exe's feature set, screenshots against the parity list, and
    copy changes in `text.rs` (the decision above).
  - planner: its "Architectural rules to preserve" use the new invariants
    (keyboard and labels; paths as reworded; the fm-* dependency rule; no
    blocking I/O on the UI thread) and its "Before the stack exists"
    paragraph stays as is.
- All five roles, in both runtimes: in a shared checkout, commit only your
  own paths with `git commit -- <path>…`; never `git commit -a`,
  `git add -A` or `git add .`. (`docs/plans/README.md` states it since
  2026-11-28.)
- `.claude/settings.json`: unchanged (`impeccable` stays enabled; the
  hook is wired in the agent files by M11).

### Rules that bind this task

- Each `.claude` agent and its `.codex` counterpart are the same role:
  change both identically in meaning.
- Text must describe the code as it is; check every path you name exists.
- No code changes beyond comments, and comments only in files the backend
  `implementer` owns (the boundary bullet above).

## Files

Edit: `CLAUDE.md`, `README.md`, `docs/pipeline.md`, `docs/schedule.md`,
`docs/tarpack-e2e.md`, `.claude/agents/*.md`, `.codex/agents/*.toml`;
comments only in `apps/filemanager/src/assets.rs`,
`crates/fm-{pipeline,schedule,tarpack}/src/session/{mod,core}.rs`,
`apps/filemanager/src/tools/{pipeline,schedule,tarpack}/backend.rs` and any
other implementer-owned file the comment grep above finds.

Do not touch: `DESIGN.md` and `PRODUCT.md` (the ui-designer updates them),
`docs/gpui-test-ledger.md` (its rows describe the removed Tauri tests by
design; the UI task repoints the theme rows), the ui-implementer's files
(`theme/`, `widgets/`, `app/view/`, `tools/*/view/`, `shoot/scenarios/`),
anything under `docs/plans/` (the planner's), code other than comments.

## Acceptance criteria

- `grep -rniIE "npm|npx|tauri|react|typescript|ts-rs|lib/generated|tokens\.css|jsx-a11y|axe|webview|navigator\.|icons\.tsx|placeholder|filemanager-gpui|apps/desktop" CLAUDE.md README.md $(ls docs/*.md | grep -v gpui-test-ledger) docs/manual .claude/agents .codex/agents`
  returns only lines that describe history explicitly, the CI dumpbin
  check's `WebView2Loader.dll` (still forbidden), and `placeholder` used in
  an unrelated sense (for example `docs/dbmanager-config.md`'s message
  placeholders); state each remaining line in the PR.
- Every path named in `CLAUDE.md`'s layout exists, and every directory of
  `apps/filemanager/src/` has an entry (`theme/`, `widgets/`,
  `tools/tarpack/` included); no entry calls a `view/` a placeholder.
- `README.md` names no folder the app does not use.
- `docs/tarpack-e2e.md` has no WebView2 step and no 200% text pass.
- The reviewer role in both runtimes has the copy-change check.
- The invariants match the table above.
- Each `.claude` role and its `.codex` twin say the same thing (reviewer
  checks side by side).

## Tests proving completion

- `cargo test --workspace` unchanged and green (comment changes only);
  `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --
  -D warnings` still pass (doc comments are linted by pedantic:
  `doc_markdown` wants backticks around identifiers).
- The grep above and a path-existence check (a short shell loop over the
  layout's paths, output in the PR).

## Out of scope

- `DESIGN.md`, `PRODUCT.md` (ui-designer); the hook binary (M11); any code.
- The dead `theme::tests::tokens_match_tokens_css`, the comments in
  `theme/`, `widgets/` and `app/view/`, and the ledger's theme rows: a
  separate UI task.
- A snapshot test of the tool copy (declined; the reviewer check replaces
  it).

## Risks

- Role drift between runtimes: compare both files of each role line by line.
- A `README.md` or `docs/tarpack-e2e.md` sentence written from memory of the
  Tauri app: check each behaviour you describe in the code.
