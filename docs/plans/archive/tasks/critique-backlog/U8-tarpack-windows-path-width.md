# U8 — Tar Packager: the Windows location column truncates its path to the column's width, not to a width it measured itself

Status: done (archived). Landed in PR #72 (2e17cb4, squash-merged to main 2026-12-08). Previous status: done in 191992e and e51eaf2 (test fixes), reviewed and approved on PR #72. Previous status: approved by the user on 2026-12-08 ("Do u8 and the images"). PR #71
merged before it, with this gate red (the two renders differed only in how many
characters the Windows paths keep); it lands in the follow-up PR #72.
Project: critique-backlog   Depends on: none (no model or copy change). It
may run beside any other task; its files are the Tar Packager's view and
one shared widget.

## Goal

The entry table's "Windows location" cells show the same middle-truncated
path on every run, whatever the frame timing, so the screenshot harness's
two passes agree.

## Context

**The failure.** PR #71's `windows-build` failed its determinism gate twice
in a row (runs 48121486188 and 48124305019). The two harness passes
differed on `tarpack-missing` (4653 px, box 574,157–722,398) and
`tarpack-partial` (2859 px, box 574,157–722,284); in the second run only
`tarpack-partial` differed. The box is the Windows location column. One
pass shows `C:\Builds…\gateway-bin`, the other `C:\Bui…\gateway-bin`: about
3 characters of width. The five green runs before had no tarpack
difference, and the checked-in manual images match one outcome for one
image and the other for the other, so both outcomes have happened before.
**This is pre-existing**: PR #71 did not touch the Tar Packager or
`middle_path.rs` (their last changes are in #65 and earlier); the PR only
changed timing. It still blocks the merge.

**The code.**
- `crates/filemanager/src/tools/tarpack/view/entry_table.rs`: the column
  widths do **not** depend on content. `column_widths(width)` gives fixed
  Status, Mode, Owner and Actions widths and splits the rest of the table
  width (at least `MIN_WIDTH`, 1024) in three for File, Windows location and
  Linux target. `width` is the sheet's width, measured by the sheet's
  `on_prepaint` (`self.width`, `None` on the first frame, so the first frame
  uses `MIN_WIDTH`); a change calls `cx.notify()`, and the next render's
  `set_width` refreshes the `DataTable` when the widths changed.
- `view/entry_cells.rs`, `windows_cell` (around line 119) draws the path
  with `fm_ui::widgets::MiddlePath::new(path).id(("tarpack-windows-path",
  row))` in `cell()` (`w_full`, `min_w_0`).
- `crates/fm-ui/src/widgets/middle_path.rs`, `MiddlePath`: it keeps its own
  measured width in `window.use_keyed_state((id, "width"))`, `None` until
  measured (so the first frame draws the **whole** path), sets it in
  `on_prepaint` when it changed by more than 0.5 px, and truncates with
  `middle_truncate(display, floor(width / advance))` a frame later.
- By contrast the Linux target column (`target_cell`) is computed from the
  known column width: `entry_table.rs` passes
  `px(self.widths[3] - 2.0 * SPACE_2)` and `target_shown(path, width,
  advance)` (with `mono_advance`) truncates to it in the same frame. It is
  deterministic.

**The likely cause** (to confirm, not to assume): the Windows cell's text
depends on a width `MiddlePath` measured itself, one or more frames behind
the column widths, inside a `DataTable` that is refreshed when the widths
change. Which measurement is the last one before the harness's capture
depends on frame timing (the first frame at `MIN_WIDTH`, the measured
sheet width, the table's refresh, the path's own re-measure). The
coordinator's reading was that the column's width depends on the path's
text; the code above does not show that, but the first unmeasured frame
does draw the whole path, so check it as part of the diagnosis.

**The fix (decided here).** Compute the Windows path's truncation from the
known column width, the way the Linux target column does, so the text is a
pure function of the column width and the font, drawn right in the frame
the widths change:
- **Shared widget (an additive change, said explicitly):**
  `fm_ui::widgets::MiddlePath` gains `pub fn width(mut self, width: Pixels)
  -> Self`. With a width set, it truncates to it at render, does not read
  or write its keyed width state and registers no `on_prepaint`. Without
  it, it behaves as today (the header's manifest path and the build bar's
  output path keep the self-measuring mode). Document both modes on the
  type.
- **Tar Packager:** `windows_cell` takes the inner width, and
  `entry_table.rs` passes `px(self.widths[2] - 2.0 * SPACE_2)`, the same
  inner-width rule as column 3 (check the cell padding the table applies:
  if the inner width differs from the target column's rule, use the real
  one and say so in a comment).
- If the diagnosis shows the column width itself varies between runs (for
  example the sheet's measured width differs), fix that instead or as
  well, and report it in the handback; do not stop at the widget change.

Rules (`CLAUDE.md`): `crates/fm-ui/src/widgets/` and
`crates/filemanager/src/tools/*/view/` are the ui-implementer's; paths are
display strings here and are never parsed (unchanged); the tooltip (the
whole path) and keyboard behaviour do not change; `.tag` goes last in a
chain; `cargo fmt` clean, clippy pedantic with `-D warnings`.

## Files

Edit: `crates/fm-ui/src/widgets/middle_path.rs`,
`crates/fm-ui/src/widgets/tests.rs`,
`crates/filemanager/src/tools/tarpack/view/entry_cells.rs`,
`view/entry_table.rs`, `view/tests.rs`.
Do not edit: the scenarios (`tarpack-missing` and `tarpack-partial` stay
as they are), the Tar Packager's model and text, the manual images (the
project's last task refreshes them).

## Skill

`/impeccable critique` of `tarpack-missing`, `tarpack-partial`,
`tarpack-loaded` and `tarpack-ready` from the branch's `windows-build` run
(the Windows location column: the truncation should read as it did in one
of the earlier outcomes, drive and file name kept).

## Acceptance criteria

- **The determinism gate is green**: `windows-build` passes, with
  `determinism.txt` reporting no difference on any tarpack image, on two
  consecutive runs of the branch head (re-run the workflow once).
- In the entry table, the Windows location cells of two rows whose paths
  differ in length have the same width, and each row's shown text is
  `middle_truncate(path, floor(inner / advance))` for that column's inner
  width.
- The shown text does not change across extra frames (draw again, run
  until parked, draw again).
- The shown text does not depend on the order of measurement: a table
  first drawn at `MIN_WIDTH` and then resized to its final width shows the
  same text as one drawn at the final width from the start.
- `MiddlePath` without `.width(..)` behaves as before (its existing tests
  pass); with `.width(..)` its first frame is already truncated.
- The tooltip of a truncated path is still the whole path.

## Tests proving completion

- `crates/fm-ui/src/widgets/tests.rs`: `middle_path_with_width_truncates_on_the_first_frame`,
  `middle_path_with_width_is_stable_across_frames`.
- `crates/filemanager/src/tools/tarpack/view/tests.rs`:
  `windows_column_width_ignores_path_length`,
  `windows_path_text_stable_across_frames`,
  `windows_path_text_independent_of_first_width` (read the drawn text with
  a probe text tag on the path, `tag_with_text`, or through a pure
  `windows_shown`-style helper plus the cell's bounds).
- Run: `cargo test -p fm-ui`, `cargo test -p filemanager tarpack`, then
  `cargo test --workspace`, `cargo fmt --all --check`,
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
  `cargo clippy -p fm-shoot --all-targets -- -D warnings`; then the
  `windows-build` runs above.

## States covered

Unassigned (`none`), assigned and found, assigned and missing (second
line), a path shorter than the column, a path much longer; the first frame
and after resize.

## Out of scope

The header's and build bar's paths (they keep the self-measuring mode
unless the diagnosis shows they are also nondeterministic in a scenario;
then report it); other columns; the manual images (M2 refreshes
`tarpack-missing.png` and `tarpack-partial.png` if they change).

## Risks

- `DataTable` may cache rows; with the width passed in at render, a
  refreshed table redraws the right text, but check that `t.refresh(cx)`
  re-renders visible cells when only the widths changed.
- The harness's capture could still race other self-measuring widgets;
  if the gate fails on another image afterwards, report it rather than
  widening this task.
