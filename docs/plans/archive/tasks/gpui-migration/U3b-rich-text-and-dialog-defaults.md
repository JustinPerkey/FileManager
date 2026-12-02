# U3b — Dialog defaults: a shared Cancel label, the dialog centred, `Disclosure::track_focus`

Status: done (archived). Previous status: approved as a plan (2026-11-23); rescoped 2026-12-02 by the
ui-designer after the U6 critique. **Rich text is not built** (deferred: the
confirmations put paths in the `extra` region instead, U6 option 2). This
task runs before U8.
Project: gpui-migration   Depends on: U3 (landed), U5 and U7 (landed), U6 (landed, 67e7b50)

The file name keeps "rich-text" so links stay valid; nothing in this task
builds rich text.

## Goal

Give every confirmation the shared "Cancel" label through a
`ConfirmSpec::new` constructor, centre the confirmation dialog vertically
in the window as today's is, and let `Disclosure` track a focus handle.

## Context

Shared widgets (U2, U3) are in `apps/filemanager/src/widgets/`.
`dialog.rs` holds `ConfirmSpec { title, body, extra, cancel_label, confirm,
busy, wide }` (all fields `pub`) and `sync_confirm(window, cx, key, spec,
on_confirm, on_cancel)`, which opens gpui-component's `Dialog` through
`window.open_dialog` and builds it in `build(..)`: width 448 px (wide
640 px, never wider than the window less 24 px each side), padding 24,
title `h2`, body `body`, an optional `extra` region (scrolls past half the
window height), footer Cancel then the confirming button. Focus starts on
Cancel; Escape and Enter are routed by the module.

**Today's dialogs construct `ConfirmSpec` literally**, each naming its
cancel label:

- `tools/pipeline/view/mod.rs` `confirm_spec`: `text::CANCEL` (pipeline's
  `text.rs`, "Cancel");
- `tools/schedule/view/mod.rs` `confirm_spec`: a private `const CANCEL:
  &str = "Cancel"` in the view (the view writing copy);
- `tools/tarpack/view/mod.rs` `overwrite_spec`: `text::OVERWRITE_CANCEL`
  ("Cancel");
- `app/view/close_prompt.rs` `spec`: `KEEP_EDITING` ("Keep editing": a
  real non-default label, stays);
- `widgets/tests.rs` `spec(title)`: `"Cancel"`.

**Position (decided 2026-12-02, from the U6 critique).** gpui-component
anchors a dialog's top a tenth of the window down (`margin_top`, default
`viewport.height / 10`): about y=70 in a 700 px window. Today's dialog
(the React `ConfirmDialog`) is centred vertically, as Windows centres a
message box on its owner window. The dialog is the app's only modal;
centred, it lands on the same spot whether it was opened from the run bar
or a row at the bottom. gpui-component 0.10's `Dialog` has
`.centered()`: it anchors the surface at its vertical centre on the window's
middle (`Anchor::LeftCenter`, y = viewport height / 2), still capped at
the window height less a margin on each side, and stacked dialogs still
step 16 px down. A dialog whose content height changes while open moves
by half the change; that is accepted.

**`Disclosure`** (`widgets/disclosure.rs`):
`Disclosure::new(id, summary).open(b).on_toggle(..)`, `.debug_selector(..)`.
The Database Manager's config problems toggle
(`tools/dbmanager/view/config_problems.rs`, `db-config-problems-toggle`)
is hand-built from `button` because `Disclosure` cannot take a focus
handle, and F8 must focus it.

### What to build

1. **`ConfirmSpec::new`.** In `widgets/dialog.rs`:

   ```rust
   impl ConfirmSpec {
       pub fn new(title: impl Into<SharedString>, body: impl Into<SharedString>,
                  confirm: Option<ConfirmButton>) -> Self; // extra None, busy false,
                                                           // wide false, cancel_label
                                                           // = app::text::CANCEL
       pub fn extra(self, build: ExtraBuilder) -> Self;
       pub fn cancel_label(self, label: impl Into<SharedString>) -> Self;
       pub fn busy(self, busy: bool) -> Self;
       pub fn wide(self) -> Self;
   }
   ```

   All `#[must_use]`. Fields stay `pub`. Add `pub const CANCEL: &str =
   "Cancel";` to `apps/filemanager/src/app/text.rs` (the app-wide copy).
   Switch the five call sites above to `ConfirmSpec::new`; only the close
   prompt calls `.cancel_label(KEEP_EDITING)`. Delete the Schedule view's
   private `CANCEL`. Delete `CANCEL` from `tools/pipeline/text.rs` and
   `OVERWRITE_CANCEL` from `tools/tarpack/text.rs` once nothing uses them
   (fix any `tests.rs` assertion that names them); these two deletions are
   the only edits to a tool's `text.rs` in this task.
2. **Centre the dialog.** In `build(..)`, call `.centered()` on the
   `Dialog`. Nothing else about size, padding or focus changes.
3. **`Disclosure::track_focus(&FocusHandle)`** (from the dbmanager U2
   review, 2026-11-27): a builder that puts the handle on the toggle
   button, so a caller can focus the toggle and keep keyboard focus on it.
   Switch `config_problems.rs`'s hand-built toggle to `Disclosure` with it,
   keeping the selector and tag `db-config-problems-toggle`, its summary
   text, and F8's behaviour (opens the panel and focuses the toggle).

### Rules that bind this task

- No colour literal outside `theme`. Copy comes from `text.rs` /
  `app::text`; views write none. Every interactive element stays keyboard
  reachable and labelled; focus stays visible.
- fmt (linux job), clippy pedantic `-D warnings`, `cargo test --workspace`,
  and `cargo clippy -p filemanager-gpui --features shoot --all-targets -- -D warnings`.

## Files

Edit:

- `apps/filemanager/src/widgets/{dialog.rs,disclosure.rs,tests.rs}`;
- `apps/filemanager/src/app/text.rs` (only `CANCEL`);
- `apps/filemanager/src/app/view/close_prompt.rs`;
- `apps/filemanager/src/tools/pipeline/view/mod.rs`,
  `tools/schedule/view/mod.rs`, `tools/tarpack/view/mod.rs`;
- `apps/filemanager/src/tools/dbmanager/view/config_problems.rs` (and its
  view test file if a selector-based test needs it);
- `tools/pipeline/text.rs` and `tools/tarpack/text.rs`: only the two
  deletions in item 1.

Do not touch: models, other `text.rs` content, `docs/plans/`.

## Skill

`/impeccable critique`, extending the established world (no new visual
decisions): load context once (`impeccable context`), then compare the
regenerated `pipeline-runall` and `tarpack-replace` PNGs (light and `dark-`,
from the CI `screenshots` artifact or `filemanager-shoot --only pipeline-`
/ `--only tarpack-` on Windows at 100%) with `docs/manual/images/`. The
dialog's vertical centre should be within a few pixels of today's.

## Acceptance criteria

- Every confirmation in the app is built with `ConfirmSpec::new`; no view
  or tool `text.rs` defines a "Cancel" string; Cancel reads "Cancel"
  everywhere except the close prompt ("Keep editing").
- The dialog's vertical centre is the window's vertical centre (±1 px) for
  a short body and for a body with a tall `extra`; a dialog taller than
  the window is capped inside it and its `extra` region scrolls.
- Focus still starts on Cancel; Escape cancels; Enter acts on the focused
  button; Tab cycles inside; busy makes Escape and Cancel inert (U3's
  tests still pass).
- `Disclosure` with `track_focus`: Tab reaches the toggle, Enter/Space
  toggle it, focus stays on it; F8 in the Database Manager opens the
  problems and focuses the toggle.

## Tests proving completion

- `widgets::tests::confirm_spec_new_defaults_cancel` (label "Cancel",
  `extra` none, not busy, not wide; `.cancel_label("Keep editing")`
  overrides).
- `widgets::tests::dialog_is_centred_vertically` (`VisualTestContext`,
  window 1000×700: `cx.debug_bounds("dialog-0")`'s centre y is 350 ±1 for a
  one-line body, and again for a spec whose `extra` is 300 px tall; and in a
  1000×300 window the surface stays inside the window).
- `widgets::tests::disclosure_track_focus_keeps_focus_on_toggle`.
- Existing: `confirm_focus_starts_on_cancel_and_escape_cancels`,
  `confirm_button_confirms`, `busy_confirm_is_inert`,
  `single_button_form_has_only_cancel`, the close prompt, Pipeline,
  Schedule and Tar Packager confirmation tests, and
  `config_problems_expand_with_f8`, all still green.

## States covered

Confirmation open (short, tall, wide, single-button, busy), close prompt,
Disclosure open and closed with focus.

## Out of scope

- Rich text (`widgets/rich.rs`, `Rich` runs in `Banner` and `ConfirmSpec`):
  deferred, not planned. The Schedule result banner's backup path stays in
  the body face (accepted difference).
- Paths in the confirmations: the Pipeline's is done (67e7b50); the
  Schedule Creator's is U8's.
