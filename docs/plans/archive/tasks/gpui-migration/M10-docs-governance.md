# M10 — `CLAUDE.md`, docs, invariants and agent roles for the GPUI app and its crate layout

Status: done (archived). Previous status: approved (2026-11-21). Amended 2026-12-02 twice:
1. after M9's review: the post-M9 state, `README.md`,
   `docs/tarpack-e2e.md`, stale comments, the copy-review rule;
2. re-sequenced after the layout milestones L1–L3, adding the by-crate
   ownership and the layout invariants (the human's choice of 2026-12-02).

Project: gpui-migration   Depends on: M9 (landed, 822f748), M11 (landed),
layout L3 (landed: `crates/fm-ui` and `crates/fm-shoot` exist)

## Goal

Bring the project's governing text in line with the GPUI app and its crate
layout, using the invariant texts the human approved:
- `CLAUDE.md`: status, layout, commands, invariants, "Adding a tool",
  working style;
- the tool docs and `README.md`;
- the five agent roles in both runtimes.

## Context

### The tree this text describes

FileManager is a GPUI + gpui-component app. Tauri, React, TypeScript, npm
and ts-rs are gone (gpui-migration M9). The layout milestones L1–L3
reorganised the crates:

```
crates/
  fm-core, fm-tarpack, fm-schedule, fm-pipeline, fm-dbmanager
                domain crates; no GPUI in any dependency kind (CI checks it)
  fm-ui/        lib fm_ui: theme/, widgets/, fonts.rs, assets.rs + assets/icons/,
                platform/, jobs.rs, probe.rs, path.rs, text.rs, examples/dialog_check.rs;
                feature `test-support` (probe recording, FakePlatform, WorkerGate);
                depends on no tool crate and not on filemanager (CI checks it)
  filemanager/  package and bin `filemanager`, lib `fm_app`: main.rs, lib.rs,
                build.rs + assets/icon.ico, app/ (shell, drop, guard, dirs,
                dev_mode, text, view/), tools/ (registry; one module per tool);
                feature `test-support` (fixtures, AppSetup::for_tests, the
                harness's hooks)
  fm-shoot/     lib fm_shoot, bin `filemanager-shoot`: the screenshot harness
                (Scenario API, steps, cli, compare, scenarios/); not a default member
devtools/task-plan-guard/
```

L1–L3 kept `CLAUDE.md`'s Layout and Commands current as they moved files,
and L3 extended the release-exe invariant. M9 left a note on the
Invariants section ("Being rewritten for GPUI (gpui-migration M10)…");
remove it. M11 replaced the Node hook with `devtools/task-plan-guard`.

**Read the code to describe it accurately:**
- `crates/filemanager/src/` (`lib.rs`, `app/`, `tools/mod.rs`,
  `tools/<tool>/{backend,model,text,fixtures}.rs`, `tools/<tool>/view/`);
- `crates/fm-ui/src/`;
- `crates/fm-shoot/src/`;
- the domain crates' `session` modules;
- the root `Cargo.toml` (`members`, `default-members`);
- `.github/workflows/ci.yml`;
- `.claude/agents/*.md`, `.codex/agents/*.toml`, `.claude/settings.json`.

`docs/plans/README.md` is the planner's (see below).

### What is still stale (found in M9's review; check each against the post-L3 tree, fix what remains)

`CLAUDE.md` Layout:

- **Views.** Entries that say a tool's "view/ is a placeholder". Every
  tool's `view/` holds its real views; list the files by reading
  `crates/filemanager/src/tools/<tool>/view/`. The Database Manager's Status
  paragraph ("views to come", if present) must match the code.
- **Tar Packager.** A `tools/tarpack/` entry in the same shape as the
  others (`backend.rs`, `model.rs`, `text.rs`, `fixtures.rs`, `tests.rs`,
  `view/`), if missing.
- **`app/view/`.** It holds `sidebar.rs`, `notice.rs`, `drop_overlay.rs`,
  `close_prompt.rs` and `tests.rs`, not a `placeholder.rs`. Describe what is
  there.
- **`examples/dbmanager/`.** The garbled `validation-cases.json` sentence.
  Say: `validation-cases.json` holds the validate vectors read by
  `crates/fm-dbmanager/src/rules/tests.rs`; the other files are read by
  tests through `include_str!`.
- **`.claude/settings.json` bullet.** It lists `audit` and `polish` among
  the sub-commands the UI roles use; after this task they use `shape` and
  `critique` only.
- **CI entry.** Check it against the workflow's step names
  (`grep -n "name:" .github/workflows/ci.yml`).

`CLAUDE.md` Working style: the last paragraph says the ui-implementer
"builds and polishes, both audit before declaring done". Rewrite it to the
`impeccable` decision below:
- the designer: `shape` and `critique`;
- the ui-implementer: `critique` of screenshots;
- no `audit`, no `polish`.

`README.md`:

- **The manifests claim is false.** "manifests default to
  `%APPDATA%\FileManager\tarpack\manifests\`": no such folder is created or
  used.
  - Manifests live wherever the user keeps them.
  - Open has no start folder (the system's default).
  - Create from example's save dialog starts in the loaded manifest's
    folder, else Documents, else the home folder
    (`crates/filemanager/src/tools/tarpack/model.rs`,
    `create_from_example`, `default_start_dir`).
  - Keep "App state is in `%APPDATA%\FileManager\`". It is true:
    `fm_core::AppDirs::from_system`, one subfolder per tool.
  - Add that the Database Manager reads its config from
    `%ProgramData%\FileManager\dbmanager.toml`.
- **The tool list.** "The first is the Tar Packager" undersells the app.
  Name the tools it hosts (Pipeline, Tar Packager, Schedule Creator,
  Database Manager), saying which are stubs as `CLAUDE.md`'s Status does,
  and keep the Tar Packager paragraph that follows.

`docs/tarpack-e2e.md` (the manual release checklist):

- **Step 5** (~line 37): "The UI uses `navigator.clipboard.writeText` with
  no clipboard plugin." Copy now goes through `Platform::copy_text`
  (`crates/fm-ui/src/platform/`, GPUI's clipboard). Reword; keep the check
  itself (paste into Notepad, exact text).
- **Step 10** (~47–66) is titled "WebView2 middle truncation" and has a
  200% text pass that records "not applied by WebView2".
  - Retitle it "Middle truncation".
  - Describe the GPUI behaviour by reading
    `crates/fm-ui/src/widgets/middle_path.rs` and the Tar Packager's
    `view/entry_table.rs` and `view/build_bar.rs`.
  - There is one table layout (it scrolls sideways in a narrow window and
    never stacks rows), so drop "both table layouts".
  - Check whether focusing a row or hovering a path still shows the full
    path before keeping that sentence.
  - Remove the 200% text pass: text scaling is not a requirement (the
    accessibility invariant below).
  - Keep the failure-recording and "report a follow-up UI task"
    instructions.
- Read the rest of the file for other Tauri or WebView2 assumptions.

Stale comments in Rust files the backend implementer owns (comments only;
no code):

- **Comments that describe the Tauri app as present or future:**
  - "by the Tauri shell now and the GPUI app later"
    (`crates/fm-{pipeline,schedule,tarpack}/src/session/mod.rs`);
  - "The Tauri command handlers are thin glue over [`Core`]"
    (`crates/fm-tarpack/src/session/core.rs`);
  - "the Tauri commands"
    (`crates/filemanager/src/tools/{pipeline,schedule,tarpack}/backend.rs`);
  - any other hit of
    `grep -rnE "Tauri|React|\.tsx|webview" crates devtools --include=*.rs`
    in an implementer-owned file (ownership table below).

  A comment that states history in the past tense ("ported verbatim from
  the Tauri view") may stay.
- **Leave the ui-implementer's files alone.** Their stale comments are a
  separate UI task, which also handles the dead `tokens_match_tokens_css`
  test, the ledger's theme rows, `DESIGN.md` and `PRODUCT.md`. They are:
  - `crates/fm-ui/src/assets.rs` (`icons.tsx`);
  - `theme/tokens.rs`, `theme/mod.rs`, `widgets/mod.rs`, `widgets/icon.rs`;
  - `crates/filemanager/src/app/view/sidebar.rs`.

### Copy changes after the cutover (planner decision, 2026-12-02)

M9 deleted the tests that compared each `text.rs` with the React copy. They
were the only literal guard on much of the tool copy, and the view and
model tests reference the `text.rs` constants, so a wording change now
passes every test. This is **accepted**: there is one copy left, and a
snapshot of it would be a second copy that every intended change edits
twice.

Instead, the reviewer role (both runtimes) gains a check:
- a diff that changes a string in `crates/filemanager/src/app/text.rs`,
  `crates/fm-ui/src/text.rs` or any `crates/filemanager/src/tools/*/text.rs`
  is a copy change;
- the reviewer confirms the task plan or PR says it is intended;
- the reviewer greps `docs/manual/user-manual.md`, `README.md` and
  `docs/*.md` for the old wording, which must be updated in the same change.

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
- **`impeccable`.** Kept (enabled in `.claude/settings.json`) for `shape`
  (design briefs) and `critique` (of generated screenshots) only. `audit`,
  `polish` and the detectors are removed from the UI roles.
- **Screenshots.** Generated by `filemanager-shoot` (crate `fm-shoot`, dev
  profile, Windows at 100% scale). CI uploads them and never fails on image
  differences. Capture never ships in the release exe.
- **Fonts.** System fonts only: Segoe UI, and Cascadia Mono falling back to
  Consolas (no font is embedded).
- **File dialogs.** The native Windows file picker with file-type filters, a
  default extension and an initial folder, through
  `crates/fm-ui/src/platform/win_dialog.rs` behind `Platform`; never `rfd`.
- **Windows 11 only.** Linux CI builds and runs headless tests (no Linux
  window backend).
- **Dependencies.**
  - Exact pins of `gpui-pre`, `gpui-pre-platform`, `gpui-component` and
    `gpui-kit-assets`.
  - A committed `Cargo.lock`, and `--locked`.
  - No vendoring; an upgrade is its own reviewed change.
- **Layered crates and ownership by crate** (2026-12-02):
  - the implementer owns the domain crates and the app's models, backends
    and text;
  - the ui-implementer owns views, widgets, theme and scenarios;
  - the boundary is the model and text API.

  The ownership bullet below makes it concrete.

### Invariant changes to make in `CLAUDE.md`

| Remove or replace | With |
|---|---|
| "A type that crosses the core/UI boundary is defined once and mirrored explicitly…" | "Views use the domain crates' session types through the tool's model; there is no mirror. The boundary between the two implementers is the public API of each tool's `model.rs` and `text.rs`, of `crates/filemanager/src/app/text.rs` and `fm_ui::text`, and the `fm_ui::probe` tags views set. A view that needs something a model lacks is a request to the planner." |
| The accessibility bullet | The approved text above. |
| The paths bullet | The approved text above. |
| The core/UI boundary bullet (`apps/desktop/src/lib/`; implementer owns `lib/`) | "The backend `implementer` owns the domain crates (`fm-core`, `fm-tarpack`, `fm-schedule`, `fm-pipeline`, `fm-dbmanager`), `devtools/**`, `.github/`, `.cargo/`, every `Cargo.toml` and `Cargo.lock`; in `crates/fm-ui`, `lib.rs`, `platform/`, `jobs.rs`, `probe.rs`, `path.rs`, `text.rs` and `examples/`; all of `crates/filemanager` except `src/app/view/` and `src/tools/*/view/`; all of `crates/fm-shoot` except `src/scenarios/`; and the docs except `DESIGN.md` and `PRODUCT.md`. The `ui-implementer` owns, in `crates/fm-ui`, `theme/`, `widgets/`, `fonts.rs`, `assets.rs` and `assets/icons/`; `crates/filemanager/src/app/view/` and `src/tools/*/view/`; and `crates/fm-shoot/src/scenarios/`." |
| `lib/generated/` and ts-rs bullet | Removed. |
| "The `fm-*` crates never depend on tauri…" | "The domain crates (`fm-core`, `fm-tarpack`, `fm-schedule`, `fm-pipeline`, `fm-dbmanager`) never depend on `gpui-pre`, `gpui-pre-platform` or `gpui-component`, not even in their tests. `fm-ui` depends on no domain crate but `fm-core`, and never on `filemanager` or `fm-shoot`. Nothing depends on `fm-shoot`. Tools never import each other (a test in `crates/filemanager` checks it); shared domain code goes in `fm-core`, shared UI code in `fm-ui`." |
| "Only `tools::register` calls `invoke_handler`…" | "Tools are registered in the single list in `crates/filemanager/src/tools/mod.rs` (`build`, `ToolId`)." |
| The webview CSP bullet | Removed. |
| (new) | "No filesystem or other blocking I/O on the UI thread: models call their backend through `fm_ui::jobs::Worker` and run long jobs with `fm_ui::jobs::spawn_thread`." |
| The release-exe bullet (as L3 left it) | Keep it, and make sure it says that the release build is `cargo build --release -p filemanager` with default features; that the harness is the `fm-shoot` crate, which is not in `default-members`; that the `test-support` features of `filemanager` and `fm-ui` and GPUI's `test-support` never reach that build (CI checks the graph); and that CI asserts `target\release\filemanager-shoot.exe` does not exist. |
| (new) | "GPUI crates and gpui-component are pinned exactly; `Cargo.lock` is committed and CI uses `--locked`; no vendoring; an upgrade is its own reviewed change." |

Keep unchanged:
- destructive operations;
- temp-dir tests;
- fmt/clippy pedantic (say a new crate is added to `default-members`);
- no secrets;
- `.claude`/`.codex` role sync;
- review of every change.

### "Adding a tool" (rewrite)

1. A crate `crates/fm-<tool>` with no UI dependency and `[lints] workspace
   = true`. Its session logic goes in `src/session/`, testable without the
   app.
   - Add it to `default-members` in the root `Cargo.toml`.
   - Add it to the domain-crate list of CI's "must not depend on the GPUI
     stack" step and of the fm-ui dependency check.
2. `crates/filemanager/src/tools/<tool>/`:
   - `backend.rs` (trait, one method per operation, and the real impl over
     the crate's `Core`);
   - `model.rs` (the view-model entity);
   - `text.rs` (copy);
   - `fixtures.rs` (`#[cfg(any(test, feature = "test-support"))]`);
   - `mod.rs` (`ToolHooks`);
   - `view/` (UI, the ui-implementer's).
3. A `ToolId` variant and an entry in `tools::build`; fixture ids in
   `BackendSet`.
4. Its screenshot scenarios in `crates/fm-shoot/src/scenarios/`.
5. Persisted state under the tool's own namespace in `fm-core`'s `Store`.

### Other files

- `docs/pipeline.md`, `docs/schedule.md`: replace `lib/generated`, command
  and React references with the model and backend paths; keep the "where
  the hooks go" content.
- `docs/plans/README.md` is the planner's, and the task-plan guard blocks
  implementers from it. Leave it.
- `.claude/agents/{planner,ui-designer,ui-implementer,implementer,reviewer}.md`
  and their `.codex/agents/*.toml` twins, same change in both:
  - **all:** no npm, npx, Tauri, React, TypeScript, `lib/`,
    `lib/generated`, `tokens.css`, axe or jsx-a11y. Ownership per the
    boundary bullet above, by crate path.
  - **ui-designer:** theme mapping and component inventory against
    gpui-component; acceptance in keyboard and label terms; `impeccable`
    `shape` and `critique` (of screenshots from `filemanager-shoot`) only.
    Its UI task plans name fm-ui paths for theme and widgets.
  - **ui-implementer:**
    - proves work with `#[gpui::test]` view tests and regenerated
      screenshots against the parity checklist;
    - `impeccable` `critique` on screenshots only; no `audit`, no `polish`;
    - may add icons (`crates/fm-ui/assets/icons/` and the `icons!` list).
  - **implementer:** owns the domain crates, models, backends, text,
    fixtures, platform, jobs, probe, the harness except scenarios,
    manifests and CI.
  - **reviewer:**
    - drops axe, jsx-a11y and `/impeccable audit`, and the "types on both
      sides of the boundary agree" check (there is no mirror);
    - checks keyboard reachability and labels, the no-I/O-on-UI-thread
      rule, the release exe's feature set, crate dependency direction
      (`fm-shoot → filemanager → fm-ui`, domain crates free of GPUI),
      ownership by crate path, screenshots against the parity list, and
      copy changes in `text.rs` (the decision above).
  - **planner:** its "Architectural rules to preserve" use the new
    invariants:
    - keyboard and labels;
    - paths as reworded;
    - the domain-crate and fm-ui dependency rules;
    - no blocking I/O on the UI thread;
    - the release exe's feature set.

    Its "Before the stack exists" paragraph stays as is.
- All five roles, in both runtimes: in a shared checkout, commit only your
  own paths with `git commit -- <path>…`; never `git commit -a`,
  `git add -A` or `git add .`. (`docs/plans/README.md` has stated it since
  2026-11-28.)
- `.claude/settings.json`: unchanged (`impeccable` stays enabled, and the
  hook command names `devtools/task-plan-guard`, which did not move).

### Rules that bind this task

- Each `.claude` agent and its `.codex` counterpart are the same role:
  change both identically in meaning.
- Text must describe the code as it is; check every path you name exists.
- No code changes beyond comments, and comments only in files the backend
  `implementer` owns (the ownership bullet above).

## Files

Edit:
- `CLAUDE.md`, `README.md`, `docs/pipeline.md`, `docs/schedule.md`,
  `docs/tarpack-e2e.md`;
- `.claude/agents/*.md`, `.codex/agents/*.toml`;
- comments only in:
  - `crates/fm-{pipeline,schedule,tarpack}/src/session/{mod,core}.rs`;
  - `crates/filemanager/src/tools/{pipeline,schedule,tarpack}/backend.rs`;
  - any other implementer-owned file the comment grep above finds.

Do not touch:
- `DESIGN.md` and `PRODUCT.md` (the ui-designer updates them);
- `docs/gpui-test-ledger.md` (its rows describe the removed Tauri tests by
  design; the UI task repoints the theme rows);
- the ui-implementer's files (ownership bullet);
- anything under `docs/plans/` (the planner's);
- code other than comments.

## Acceptance criteria

- **The stale-term grep.** This command:
  `grep -rniIE "npm|npx|tauri|react|typescript|ts-rs|lib/generated|tokens\.css|jsx-a11y|axe|webview|navigator\.|icons\.tsx|placeholder|filemanager-gpui|apps/|features shoot" CLAUDE.md README.md $(ls docs/*.md | grep -v gpui-test-ledger) docs/manual .claude/agents .codex/agents`

  returns only:
  - lines that describe history explicitly;
  - the CI dumpbin check's `WebView2Loader.dll` (still forbidden);
  - `placeholder` used in an unrelated sense (for example
    `docs/dbmanager-config.md`'s message placeholders).

  State each remaining line in the PR.
- **Layout.**
  - Every path named in `CLAUDE.md`'s layout exists.
  - Every crate under `crates/` and every directory of
    `crates/filemanager/src/`, `crates/fm-ui/src/` and
    `crates/fm-shoot/src/` has an entry.
  - No entry calls a `view/` a placeholder.
- `README.md` names no folder the app does not use.
- `docs/tarpack-e2e.md` has no WebView2 step and no 200% text pass.
- The reviewer role in both runtimes has the copy-change check and the
  crate-direction check.
- The invariants match the table above; the ownership bullet matches the
  tree.
- Each `.claude` role and its `.codex` twin say the same thing (the
  reviewer checks side by side).

## Tests proving completion

- These run unchanged and green (comment changes only):
  - `cargo test --workspace --exclude fm-shoot` and `cargo test -p fm-shoot`;
  - `cargo fmt --all --check`;
  - `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
    and `cargo clippy -p fm-shoot --all-targets -- -D warnings`.

  Doc comments are linted by pedantic: `doc_markdown` wants backticks
  around identifiers.
- The grep above, and a path-existence check (a short shell loop over the
  layout's paths, output in the PR).

## Out of scope

- `DESIGN.md`, `PRODUCT.md` (ui-designer); the hook binary (M11, whose hint
  text L1 updated); any code; any move (L1–L3).
- The dead `theme::tests::tokens_match_tokens_css`, the comments in the
  ui-implementer's files, and the ledger's theme rows: a separate UI task.
- A snapshot test of the tool copy (declined; the reviewer check replaces
  it).

## Risks

- Role drift between runtimes: compare both files of each role line by line.
- A `README.md` or `docs/tarpack-e2e.md` sentence written from memory of the
  Tauri app: check each behaviour you describe in the code.
- Describing the layout from this plan instead of the tree: L1–L3 may have
  made choices within their briefs (for example re-exports). Describe what
  exists.
