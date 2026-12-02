# U12 — Database Manager: Edit config, reload notices, the complete keyboard map and help

Status: approved (2026-11-21) (rewritten 2026-11-21 for GPUI; scope reduced by the human's decision: no screen-reader, 200% text or `/impeccable audit` work; the React version is in git history)
Project: dbmanager (GPUI: gpui-migration)   Depends on: layout L3 (the app is `crates/filemanager`, the shared UI (theme, widgets, probe, `fm_ui::text`) is `crates/fm-ui`, the harness is `crates/fm-shoot`), U2–U11 (landed), gpui-migration M12d (landed), gpui-migration M12f (landed: the copy in `tools/dbmanager/text.rs`), gpui-migration U13 (key-cap labels from `text.rs`; needs M3d)

## Goal

Finish the Database Manager's views: developer mode's **Edit config**, the
starter-config and config-reloaded notices, and the complete keyboard map
with its shortcuts help, checked end to end by keyboard alone.

## Context

FileManager (Windows 11, GPUI + gpui-component). The Database Manager's one
app-wide config (`%ProgramData%\FileManager\dbmanager.toml`) reloads by
itself when it changes; the model then re-checks the open draft and shows a
notice (gpui-migration M12d). Developer mode (Ctrl+Alt+Shift+D, app-wide,
off at launch, never listed in help) adds **Edit config**, which opens the
config in the system editor after creating a commented starter file if
there is none.

Rules: views render and call; copy from `text.rs`; every interactive
element keyboard reachable and labelled; plain keys act only on the focused
list; Ctrl/Alt chords work inside inputs; held keys do not repeat actions.

### Model (M12d, plus earlier parts)

```rust
impl DbmanagerModel {
    pub fn can_edit_config(&self, cx: &App) -> bool;  pub fn edit_config(&mut self, cx);
    pub fn config_reloaded_notice(&self) -> Option<&str>;
    pub fn notice(&self) -> Option<&Notice>;  pub fn dismiss_notice(&mut self, cx);
}
```

Developer mode: `crate::app::dev_mode::DevMode::is_on(cx)`; observe with
`cx.observe_global::<DevMode>`. Copy (`text.rs`): "Edit config", "Created a
starter config at <display>.", "The config was reloaded." / "…These
changes no longer apply and were removed: <names>.", the Edit-config
failure messages.

### The keyboard map (bind in key context `Dbmanager`)

| Keys | Action | When |
|---|---|---|
| Ctrl+O | Open database… | always |
| F5 or Ctrl+R | Reload | a database is open |
| Ctrl+E | Edit config | developer mode is on (row shown only then) |
| F8 | Show config problems | the config has problems |
| Ctrl+S | Save (Create on a new object) | the sheet has unsaved changes |
| Ctrl+N | New object | the table allows creating |
| Ctrl+F | Search objects | the table is searchable |
| Alt+Left, Alt+Right (and mouse back/forward) | Back, Forward | history allows |
| F6, Shift+F6 | Move between Tables, Objects and the sheet | a database is open |
| Up, Down, Home, End | Move in the table list and the object list | focus is in a list |
| PageUp, PageDown | Previous / next page | focus is in the object list |
| Enter | Open the focused table or object | focus is on a list item |
| Delete | Delete the focused object… | focus on an object and the table allows deleting |
| Esc | Undo the edit in the focused field; close the picker or a menu | a changed field, or an open picker or menu, has focus |

Most rows exist from U2–U11; this task adds Ctrl+E and checks every row.
The table's words and keys are `text::SHORTCUTS` in
`tools/dbmanager/text.rs` (gpui-migration M3d, one row per `*_KEYS`
constant, so Back and Forward are two rows). `view/shortcuts.rs` drops its
`BOUND` filter and maps every row, the `dev_only` ones (Ctrl+E) only when
developer mode is on, as the Tar Packager's `rows(dev)` does.

**Key-cap labels (app-wide rule, 2026-12-02; gpui-migration U13).** Key
names a user reads are copy from `tools/dbmanager/text.rs`, never string
literals in the view: a button's hint is
`.shortcut(fm_ui::text::key_hint(text::<ACTION>_KEYS))` (the button
adds "Shortcut: "), and the help rows come from `text::SHORTCUTS` through
`view/shortcuts.rs`'s `rows()`, which lists only the rows whose keys are in
its `const BOUND: &[Keys]` (`fm_ui::text::Keys`). The source check
`crates/filemanager/tests/key_labels.rs` fails on `.shortcut("…")` or a
literal in `keys:`. Key binding specs in `keys.rs` (`"ctrl-s"`) stay as
they are.

### Look

- **Edit config**: a header action after Close database (secondary),
  shown only when `can_edit_config(cx)`; `.shortcut(key_hint(text::EDIT_CONFIG_KEYS))`
  (tooltip "Shortcut: Ctrl+E"). Also
  the action of the "config failed closed" banner in developer mode.
- **Notices** (U6's notice banner slot): the starter-config notice and the
  config-reloaded notice (Info, dismissible). When the reload ends in
  fail-closed, the failed-closed banner replaces the notice.

Debug selectors: `db-edit-config`.

**Before this runs (from the U2 review, 2026-11-27).**

- The model has `set_shortcuts_open(bool)`, as the Tar Packager's has
  (`DbmanagerModel::set_shortcuts_open` in
  `crates/filemanager/src/tools/dbmanager/model.rs`, landed). Call it from
  `ShortcutsHelp::on_open_change`, so Escape does nothing in the view while
  the help is open.
- **Escape** calls the model's `escape()` (`DbmanagerModel::escape`, landed), which does
  nothing while the help is open. Never bind the key to `dismiss_notice`
  or `cancel_leave` directly: those are the buttons' handlers and always
  work.
- Shortcuts work wherever focus is in the window (landed). The chrome root
  (`crates/filemanager/src/app/view/mod.rs`) carries the **current tool's**
  key context and calls that tool's `view::keys::route(element, &view, …)`;
  this tool's is `crates/filemanager/src/tools/dbmanager/view/keys.rs`
  (`ensure_bindings`, `route`). Add this tool's shortcuts there, not on the
  tool's own root. Handlers do nothing while a dialog is open
  (`window.has_active_dialog(cx)`); the deepest key context on the focused
  path wins, so text inputs and lists keep their own keys. The Tar
  Packager's `tools/tarpack/view/keys.rs` and its view's `shortcut_parts()`
  are the worked example.

**Hosting rules (after the U3 and U4 reviews, 2026-11-23).**

- **Sizing.** The chrome hosts the tool view in a `flex_1` / `min_h_0`
  column and cannot style it. So this task's root view is `size_full`, adds
  its own padding (16 px vertical, 24 px horizontal: `SPACE_4` / `SPACE_5`
  from `fm_ui::theme::tokens`), and handles its own scrolling (an
  `overflow_y_scroll` region inside the root, not the root's parent).
- **Confirmations.** If this view shows a confirmation, call `sync_confirm`
  only from a model observer (`cx.observe(&model, …)`), never inside
  `render`. Opening or closing a dialog during render re-enters the window.

**Scenario tags (planner rule, 2026-11-22, after M4).** The screenshot
harness resolves `Step::Click` and `Scenario::clip` only by `.tag("<name>")`
names (`fm_ui::probe`, `crates/fm-ui/src/probe.rs`); GPUI's debug selectors cannot be
read outside `VisualTestContext`, so they do not work in the harness. Every
element a scenario clicks or clips therefore carries `.tag("<name>")` as the
**outermost (last) call of its builder chain**, using the names this plan
lists (where this plan says "debug selector", read "tag"). If a
`VisualTestContext` view test also clicks the element, add
`.debug_selector(..)` with the same name as well.

## Files

Paths are under `crates/filemanager/src/`.

Edit: `tools/dbmanager/view/{header.rs,banners.rs,keys.rs,shortcuts.rs,tests.rs}`.
Do not touch: model, draft, text, fixtures, other tools, the domain crates (`crates/fm-core`,
`crates/fm-dbmanager`, …), fm-ui's non-visual modules (`platform/`,
`jobs.rs`, `probe.rs`, `path.rs`, `text.rs`), `crates/fm-shoot`,
`docs/plans/`.

## Skill

None here; U14 critiques `dbmanager-edit-config`, `-config-reloaded` and
`-shortcuts`.

## Acceptance criteria

- Edit config follows developer mode live; Ctrl+E works only then.
- Every row of the map works as stated (one test per row); the help shows
  the table, with the Ctrl+E row only in developer mode and no
  Ctrl+Alt+Shift+D row.
- A keyboard-only walk (open a database from Recent, choose a table, open
  an object, edit, save, follow a reference, Back, open a checklist row,
  start a delete and cancel) needs no mouse: written as one test.
- No colour literal outside `fm_ui::theme`; fmt; clippy pedantic `-D warnings`;
  `cargo test --workspace --exclude fm-shoot`;
  `cargo clippy -p fm-shoot --all-targets -- -D warnings` and
  `cargo test -p fm-shoot` (the harness builds every view).

## Tests proving completion

`tools/dbmanager/view/tests.rs`: `edit_config_follows_dev_mode`,
`edit_config_opens_with_system` (`FakePlatform` logs the open),
`starter_and_reloaded_notices_render`, one `key_<row>` test per map row,
`help_lists_the_map_without_dev_chord`, `keyboard_only_walk`.

Two more routing tests (added after the U4b review, 2026-11-29), against the
real view rather than a stand-in:

- `typing_in_a_field_is_not_a_shortcut`: with focus in an object-sheet text
  input, typing letters and the input's own Ctrl chords (Ctrl+A, Ctrl+C,
  Ctrl+V, Ctrl+Z) edits the field and fires no tool action.
- `ctrl_o_behind_a_dialog_does_nothing`: open a dialog (for example the
  delete confirmation), move focus back to an element inside the tool view,
  press Ctrl+O; no picker opens and the model is unchanged.

Known and accepted (U4b): a key released while a dialog has focus leaves
the held-key latch armed for up to 1.1 s. Do not test it as a defect.

## States covered

Developer mode on/off; starter created; config reloaded (with and without
dropped edits); reload to fail-closed.

## Out of scope

Scenarios (U14).
