# U2 — Database Manager frame: the copy changes' test fallout, paths in mono in the notices and the header, the config problems' tone, and the tags the scenarios wait for

Status: done (archived). Landed in PR #70 (aa15c37, squash-merged to main 2026-12-08). Previous status: approved 2026-12-07 by the user (AskUserQuestion: "Approve all (Recommended)"; M1 choices: "Yes, as proposed (Recommended)").
Project: followups   Depends on: M1 (Database Manager copy, notice parts,
starter reload) and U1 (`Banner::path`), both landed on this branch. Runs
in wave 2. U4 (the Database Manager sheet) runs after you on the same
branch. U5 (the Database Manager scenarios) runs after U4 and waits on the
tags you add.

## Goal

Make the Database Manager's view tests green again after M1's copy
changes. Draw the paths of the backup and starter-config notices, the
header's backup line and the open-failure banner in the mono face, give
the collapsed config problems summary its tone icon, and tag the config
line's two states for the screenshot harness.

## Context

### The brief that shapes this task

FileManager is a quiet, dense desktop tool ("The Packing List",
`DESIGN.md`). Mono (Cascadia Mono, else Consolas) is for data the user
might paste somewhere: paths, modes, hashes. A path is never set in the
body face. Status colours (`ok`, `warn`, `danger`) appear only on status,
and always with an icon and a word. The decisions below were made by the
ui-designer (`/impeccable shape`, 2026-12-07). Do not reopen them.

### Step 0 — M1's fallout in the view tests (do this first)

M1 gave the example config's `genre` table `display_name = "Genres"`, and
changed four strings. That leaves view tests red. They are yours to update.
M1's handback lists every failing view test with its assertion and new
value. Use that list. The known ones are:

- `crates/filemanager/src/tools/dbmanager/view/tests/checklist.rs`:
  `"No genre match"` becomes `"No genres match"` (around lines 264 and
  269); `"genre has no objects."` becomes `"Genres has no objects."`
  (around line 572).
- `crates/filemanager/src/tools/dbmanager/view/tests/linked_objects.rs`:
  `text::open_object_label("Fiction", "genre")` becomes
  `text::open_object_label("Fiction", "Genres")` (around line 537).

Also check any view test that asserts the old `EMPTY_HINT`, `CHOOSE_OBJECT`,
`CHOOSE_OBJECT_OR_NEW` text or a delete line with `(via author_id)` /
`(via book_id)`. Assert through the `text::` constants and functions
wherever the test can, rather than through literals. Update the
assertions to the new copy. Do not change copy, and do not weaken a test.
After this step, `cargo test -p filemanager dbmanager` passes before you
start on the rest.

### F1 — the notices' paths, in mono, inside the banner

M1 added to `crates/filemanager/src/tools/dbmanager/model.rs`:

```rust
impl Notice {
    /// The notice's sentence without its path (a view draws `path()` below it).
    pub fn sentence(&self) -> String;
    /// The file path this notice names, if any, for a line of its own.
    pub fn path(&self) -> Option<&str>;
    pub fn copy(&self) -> String; // unchanged: sentence and path joined
}
```

| Variant | `sentence()` | `path()` |
| --- | --- | --- |
| `Backup { path }` | `text::BACKUP_SAVED` ("A backup of the database was saved first.") | `Some(path)` |
| `StarterCreated { display }` | `text::STARTER_CREATED` ("Created a starter config.") | `Some(display)` |
| `Deleted { backup: Some(p), .. }` | the deleted sentence + " " + `text::BACKUP_SAVED` | `Some(p)` |
| every other variant | `copy()` | `None` |

U1 added to `fm_ui::widgets::Banner`:
`pub fn path(self, path: Option<impl Into<SharedString>>) -> Self`. It draws
the path inside the banner, on a line of its own under the message, in
`mono_small_muted`, wrapped (debug selector `banner-path`).

In `view/banners.rs`, `fn notice`: build the banner from
`notice.sentence()` and `.path(notice.path().map(str::to_owned))` instead of
`notice.copy()` (`SharedString` takes an owned `String`, not a borrowed `&str`).
Keep the id (`db-notice-banner`), Dismiss, the wrapper's tag and selector
(`db-notice`). Nothing else in the notice changes, and the model's
announcement still uses `copy()` (not your concern).

### F2 — the open-failure banner's path goes inside it

`view/empty.rs` draws the database that could not be opened as
`mono_small_muted(slot.display)` on a line **below** the error banner,
outside its border. With F1 the app has one rule: a path a banner names is
inside it. Pass `slot.display` to the banner with `.path(Some(..))` and
remove the line below. Keep the banner's id (`db-open-failed`), its
Details and the wrapper's selector `db-open-failed`.

### F3 — the header's backup line: label in the body face, file name in mono

`view/header.rs` draws `small_muted(text::backup_line(&name))` ("Backup:
library.db.2026-12-07T…bak") in a `div` with id `db-backup-line`, a
tooltip with the full path, and a tag. Draw it the way `config_line`
draws "Config: <path>" in the same title block. It is a row (`h_flex`,
`flex_wrap`, `gap_x(SPACE_1)`, `items_baseline`) of
`small(text::BACKUP_LABEL)` ("Backup:", new in M1) and
`mono_small_muted(name)`. Keep the id, the full-path tooltip
(`tooltip_view(full)`), the tag and the selector `db-backup-line`, and its
place among the header notes (after the Read-only tag). `text::backup_line`
stays in `text.rs` (M1 kept it). If nothing calls it any more, leave it
anyway: removing it is the backend's call.

### F4 — the collapsed config problems summary carries its tone

`view/config_problems.rs`: when collapsed, the panel shows only the
Disclosure "Config: 2 errors, 1 warning. Entries with errors are
read-only." (`text::problems_summary`) in the text colour. When it opens,
each row has its tone icon and word. Closed, nothing shows the status.

Decision: put the worst severity's tone icon before the toggle, in an
`h_flex` with `items_center` and `gap(SPACE_1)`. That is `x-circle` in
`danger` when `error_count > 0`, else `alert-triangle` in `warn`. The count
words are already in the toggle's label, so the status has an icon and a
word, never colour alone. The icon is decoration of the summary, not a
control: no Tab stop, no tooltip. Keep the toggle's id, tag, tooltip
(`text::PROBLEMS_WHAT`), focus handle, and the panel's outline (neutral
`border`). Tag the icon's wrapper `db-config-problems-tone` (probe tag
and debug selector). The icon stays when the panel is open (the rows under
it repeat it per row; that is fine).

### F5 — tags for the screenshot harness (U5 waits on them)

The config line (`header.rs`, `fn config_line`) is one row, tagged
`db-config-line`, in both states. U5's `dbmanager-edit-config` and
`dbmanager-no-config` scenarios need to wait for one state or the other.
Keep `db-config-line` on the row, and add:

- `db-config-missing`: on the `small(text::CONFIG_MISSING)` element, drawn
  only when the config is missing;
- `db-config-path`: on the `mono_small_muted(..)` path element, drawn only
  when it is not.

Both are probe tags (`.tag(..)`, last in the chain) with matching debug
selectors. `config_line` is used by both the header and the empty state.
Only one is drawn per frame, so the tags stay unique.

### The model and copy API you call

- `crates/filemanager/src/tools/dbmanager/model.rs`: `notice()`,
  `Notice::{sentence, path, copy}`, `snapshot()`, `error()`. Read only.
- `crates/filemanager/src/tools/dbmanager/text.rs`: `BACKUP_LABEL`,
  `BACKUP_SAVED`, `STARTER_CREATED`, `CONFIG_LABEL`, `CONFIG_MISSING`,
  `problems_summary`, `PROBLEMS_WHAT`, `SEVERITY_ERROR`,
  `SEVERITY_WARNING`. Read only. You change no string.
- `fm_ui::widgets::{Banner, icon, IconName, text::{small, mono_small_muted}}`,
  `fm_ui::theme::palette` (`danger`, `warn`), tokens `SPACE_1`, `SPACE_2`
  by name. No new token.
- `fm_ui::probe` (`.tag`). M3's `tag_with_text` / `tagged_text` /
  `probe::text` exist on this branch. You may use them in your tests, but
  U4 is the task that adopts them.

If a view needs anything else from `model.rs` or `text.rs`, stop and report
it to the planner. Do not add it.

### Rules that bind it

- Keyboard and labels: no new Tab stop and no new control. Every existing
  control keeps its label and tooltip; the every-control tooltip tests
  (`view/tests/tooltips_frame.rs`, `view/tests/tooltips_sheet.rs`) pass
  unedited.
- A path is shown in full. In the banner it wraps; the header's backup file name keeps
  its tooltip with the whole path.
- Paths are display strings here (the model's `display`), never parsed.
- Colours from `theme::palette` only; sizes from the tokens.
- `cargo fmt` clean; clippy `pedantic` with `-D warnings`.

## Files

Edit:
- `crates/filemanager/src/tools/dbmanager/view/tests/checklist.rs`,
  `view/tests/linked_objects.rs`, and any other view test in M1's
  handback list (Step 0).
- `crates/filemanager/src/tools/dbmanager/view/banners.rs` (F1)
- `crates/filemanager/src/tools/dbmanager/view/empty.rs` (F2)
- `crates/filemanager/src/tools/dbmanager/view/header.rs` (F3, F5)
- `crates/filemanager/src/tools/dbmanager/view/config_problems.rs` (F4)
- `crates/filemanager/src/tools/dbmanager/view/tests/frame_followups.rs`
  (new), with one `mod frame_followups;` line in `view/tests.rs`.

Do not touch: `model.rs`, `text.rs`, `draft.rs`, `fixtures.rs`,
`sample_data.rs`, `tests.rs` (the tool's, not the view's), `crates/fm-ui/`
(U1 has landed), the sheet files (`values.rs`, `field_row.rs`,
`reference.rs`, `picker.rs`, `link_fields.rs`, `section.rs`, `sheet.rs`,
`checklist.rs`, `linked_objects.rs`: U4's), `crates/fm-shoot/` (U5),
`DESIGN.md`, `PRODUCT.md`, `docs/`.

## Skill

`/impeccable critique` only, and only if you can run the harness on
Windows (`cargo run -p fm-shoot --bin filemanager-shoot -- --out shots
--only dbmanager-backup,dbmanager-edit-config,dbmanager-diagnostics,dbmanager-readonly-config`).
Load the context (`impeccable context`), read the craft floor, and extend
the established world. Do not run `shape`. If you cannot render on
Windows, say so. The branch's `windows-build` run supplies the renders.

## Acceptance criteria

- Step 0: `cargo test -p filemanager dbmanager` passes. Every assertion you
  changed is listed in the handback with its old and new value.
- After a save that made the session's first backup, the `db-notice` banner
  shows `text::BACKUP_SAVED` as its message and the backup's path under it
  (`banner-path` drawn inside `db-notice`'s bounds). After Edit config
  created the starter (fixture `ConfigMissing`, developer mode on), it
  shows `text::STARTER_CREATED` and the config's display path. A notice
  with no path (for example the config reloaded) draws no `banner-path`.
- The open-failure banner draws the failed database's display path inside
  its bounds, and no path line is drawn below it.
- The header's `db-backup-line` is two elements, the label `Backup:` and
  the file name, the second in the mono face. Its tooltip is still the
  full path.
- The collapsed config problems panel draws `db-config-problems-tone` left
  of the toggle. With errors it is `x-circle`; with warnings only, it is
  `alert-triangle`. The toggle is still the only Tab stop in the panel.
- Exactly one of `db-config-missing` / `db-config-path` is drawn when a
  config line is drawn, and it matches `ConfigStatus::Missing`. After Edit
  config creates the starter in the `ConfigMissing` fixture, once idle,
  `db-config-path` is drawn and `db-config-missing` is not (M1 reloads the
  config at once).
- Both clippy runs, `cargo fmt --all --check` and `cargo test --workspace`
  pass.

## Tests proving completion

In `crates/filemanager/src/tools/dbmanager/view/tests/frame_followups.rs`
(gpui tests over the fixtures, as the other view test modules do):

- `backup_notice_path_is_inside_the_banner`
- `starter_notice_path_and_config_line_after_edit_config` (developer mode
  on, `ConfigMissing`; also the F5 criterion)
- `notice_without_path_draws_none`
- `open_failure_path_is_inside_the_banner`
- `backup_line_label_and_mono_name` (two elements; tooltip unchanged; use
  the `controls` / `tooltip` probe reads the existing header tests use)
- `config_problems_tone_icon_by_severity` (the `Diagnostics` fixture for
  errors; a warnings-only config as an inline fixture or the existing one
  that has warnings only. If none exists, cover the warnings-only case
  with a unit test of the icon-choosing function you extract)
- `config_line_tags_by_state`

Plus the Step 0 updates. Run: `cargo test -p filemanager dbmanager`, then
`cargo test --workspace`.

## States covered

- Notices: Backup, StarterCreated, Deleted with a backup (path), Deleted
  without, ConfigReloaded (no path).
- Empty state: nothing failed; a database failed to open (error with path).
- Header: config missing, config found, backup made, read-only database.
- Config problems: none (no panel), errors, warnings only; closed and open.
- Loading: unchanged (the header and banners draw from the snapshot as
  today).

## Out of scope

- Any copy change (M1 is done; a new string is a request to the planner).
- The sheet: Change…/Choose…, reference and heading alignment, defaults,
  drawn-text tests (U4).
- The scenarios (U5).
- The delete dialog's notice banner (it names no path).
- The Schedule tool's result banner (its path stays in the sentence until
  its model splits it; an accepted gap).
