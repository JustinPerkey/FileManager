# UI project plan: porting FileManager's interface to GPUI + gpui-component

Status: **approved (2026-11-21)**, as written, including V1–V8 and 25 objects per page (written 2026-11-21 by the `ui-designer`). U15 approved (2026-12-03, human). U16 approved (2026-12-03, human: it implements the probe contract approved in gpui-migration M3e, for R9). **§12 (explanatory tooltips, whole app) and tasks U17–U20: approved (2026-12-04, the user; written by the ui-designer).**
Backend project plan: [`gpui-migration.md`](gpui-migration.md) (its §13 is the
handoff this plan answers; D1–D26 there are binding). Task plans:
[`../tasks/gpui-migration/`](../tasks/gpui-migration/) (`U1`–`U12` have landed and
are archived in [`../archive/tasks/gpui-migration/`](../archive/tasks/gpui-migration/)); the
Database Manager's GPUI tasks are in [`dbmanager-ui.md`](dbmanager-ui.md) §12
and [`../tasks/dbmanager/`](../tasks/dbmanager/).

**Layout (amended 2026-12-02 for the planner's [`layout.md`](layout.md)).**
After layout L1–L3 the paths in this plan read as follows; the live task
plans (U13, U15, U16) are written with them and depend on L3, and the archived
ones keep the paths of their time:
- `apps/filemanager/src/{theme,widgets}/`, `fonts.rs`, `assets.rs`,
  `assets/icons/` → `crates/fm-ui/src/…`, `crates/fm-ui/assets/icons/`
  (`fm_ui::theme`, `fm_ui::widgets`); `app/probe.rs` → `fm_ui::probe`;
  `app::text::CANCEL` → `fm_ui::text::CANCEL`;
- `apps/filemanager/src/shoot/` → `crates/fm-shoot/src/` (scenarios in
  `crates/fm-shoot/src/scenarios/`);
- every other `apps/filemanager/` → `crates/filemanager/` (lib `fm_app`);
- `-p filemanager-gpui` → `-p filemanager`; the app's feature `shoot` →
  `test-support`; harness lint and tests are `-p fm-shoot`, the workspace
  runs `--workspace --exclude fm-shoot`.
- Ownership (layout §3.5): the ui-implementer owns `crates/fm-ui/src/{theme/,
  widgets/, fonts.rs, assets.rs}`, `crates/fm-ui/assets/icons/`, the views
  (`crates/filemanager/src/app/view/`, `tools/*/view/`) and
  `crates/fm-shoot/src/scenarios/`.

**Method.** `impeccable` 4.9.0, `shape`, for a *port inside an established
world*. `impeccable context` loaded the root `PRODUCT.md` and `DESIGN.md`
(target `apps/desktop`, the only app it knows today). The structure and the
visual system were fixed by the human (D3, D7), so no world workshop or
concept roll ran: the discovery questions were answered from D1–D26 and the
spike report. No structured question tool reached the human; assumptions are
marked *(assumed)*. `critique` is used later, on generated screenshots only
(D16), by each scenario task.

**Evidence read.** `spike/gpui/REPORT.md`, `tokens.rs`, `theme.rs`,
`widgets.rs`, `pipeline_screen.rs`, `check.rs` on `spike/gpui-migration`;
`apps/desktop/src/styles/*.css`; the React views in `apps/desktop/src/`;
`docs/manual/images/*.png` (30) and `docs/manual/screenshots/shoot.js`,
`mock.js`; the backend task plans M3a–M13.

## 1. Design brief

1. **Job and audience.** Unchanged from `PRODUCT.md`: developers and testers
   who rebuild packages, run the pipeline, merge schedules and fix SQLite
   data many times a day, beside an editor and a terminal. **Mode: Operate.**
2. **Outcome and proof.** The user opens the GPUI exe and finds the same
   tool, in the same place, with the same words, colours and states as
   yesterday. Proof: every manual image regenerates from the GPUI app with
   the same layout and token colours (±1 per channel, geometry within about
   2 px of today's, text widths free: D7), and every action is still reachable
   by keyboard and labelled (D15).
3. **Selected direction.** **Port, not redesign.** "The Packing List"
   (`DESIGN.md`) stays: neutral tonal layers, one working blue, status
   colours only on status, 1 px rules, 6 px radius, Segoe UI with Cascadia
   Mono for data. Each React component is transcribed onto a gpui-component
   control or a small widget of ours in `crates/fm-ui/src/widgets/`,
   styled from `theme/tokens.rs`. Where GPUI cannot match, the difference is
   named in §4.6 and accepted, never improvised around.
4. **Scope and boundaries.** Theme, shared widgets, shell views, the views of
   the four tools, and the screenshot scenarios. Untouched: product
   behaviour and copy (they live in each tool's `model.rs`/`text.rs`, owned
   by the backend `implementer`), the token values, the structure of every
   screen. Anti-goals: new chrome, a theme toggle, tinted banner fills,
   shadows at rest, decoration added "because GPUI can", any behaviour in a
   view that the model should own (a missing model need is a request to the
   planner, §8).
5. **States and ranges.** As today (each tool's parity checklist, §4): load,
   restore failure, empty, typed/browsed/dropped input, busy, confirmation,
   success, error with details, partial failure; tables from 0 to 10,000
   rows; Windows paths of any length, possibly with U+FFFD in their display
   form.
6. **Interaction and layout.** The two-column frame (12rem sidebar, the
   tool's view filling the rest); each view owns its scrolling; overlays are
   the confirmation dialog (modal, scrim), menus and the shortcuts popover
   (non-modal), and the drop overlay. Keyboard maps are in §5.
7. **Constraints.** Windows 11 only; light and dark follow the system, live,
   no toggle; min window 800×560; screenshots at scale 1, 1000×700 (1366×800
   for the Tar Packager and most Database Manager shots). Keyboard reachable
   and labelled (visible label, or a tooltip for an icon-only control); no
   screen-reader, axe, high-contrast or text-scaling work (D15, D20).
   Announcements the React views made in visually hidden live regions are
   **not rendered** (nothing a sighted user saw is lost) *(assumed; §9 V2)*.

## 2. Theme mapping

### 2.1 Tokens

`crates/fm-ui/src/theme/tokens.rs` (before layout L2,
`apps/filemanager/src/theme/tokens.rs`) is the normative source since M9;
`DESIGN.md` describes it. It is the spike's `tokens.rs`, ported: one
`Colors` struct per theme (`LIGHT`, `DARK`), every `tokens.css` custom
property by the same name in `snake_case`, and the scales as constants.

| `tokens.css` | `tokens.rs` | Light | Dark |
|---|---|---|---|
| `--bg` | `Colors::bg` | `#f7f7f8` | `#16171a` |
| `--surface` | `surface` | `#ffffff` | `#1e2024` |
| `--surface-sunken` | `surface_sunken` | `#eef0f2` | `#121316` |
| `--border` | `border` | `#d9dce1` | `#33363d` |
| `--text` | `text` | `#1b1d21` | `#e8e9ec` |
| `--text-muted` | `text_muted` | `#5b616b` | `#a3a8b1` |
| `--accent` | `accent` | `#2457c5` | `#7aa2ff` |
| `--accent-text` | `accent_text` | `#ffffff` | `#0d1530` |
| `--ok` | `ok` | `#1d7a46` | `#5fd08f` |
| `--warn` | `warn` | `#8a5a00` | `#f2c14e` |
| `--danger` | `danger` | `#b3261e` | `#ff8a80` |
| `--focus-ring` | `focus_ring` | `#2457c5` | `#7aa2ff` |
| `--drop-overlay` | `drop_overlay: (Rgb, f32)` | `rgb(36 87 197) / 0.08` | `rgb(122 162 255) / 0.12` |
| `--shadow-overlay` | `shadow_overlay_alpha` (kept, **not applied**: D12) | 0.18 | 0.5 |
| `--scrim` | `scrim_alpha` | 0.4 | 0.6 |
| `--space-1…6` | `SPACE_1…SPACE_6` | 4, 8, 12, 16, 24, 32 px | same |
| `--radius` | `RADIUS` | 6 px | same |
| `--font-size-sm/md/lg/xl` | `FONT_SIZE_SM/MD/LG/XL` (rem) | 0.8125, 0.875, 1, 1.25 | same |
| `--font-ui` | `FONT_UI` | `"Segoe UI"` | same |
| `--font-mono` | `FONT_MONO` | `fm_app::fonts::mono_family(cx)`: Cascadia Mono, else Consolas, from the system (D28; nothing embedded) | same |
| body line height | `LINE_HEIGHT` | 1.4 | same |
| rem | `REM` | 16 px | same |

Derived values, computed once in `theme/mod.rs` (no hex anywhere else in
`src/`): **hover/active fill of primary and danger** =
`color-mix(in srgb, X 88%, --text)` (`Rgb::over(0.88, text)`); **65ch** =
546 px (`65 × 0.6 × 14 px`, the spike's approximation); **disabled button**
= `surface_sunken` fill, `text_muted` label, `border` outline, opacity 0.55;
**disabled quiet button** = transparent, opacity 0.45; **disabled input** =
opacity 0.6.

### 2.2 gpui-component slots

`theme::apply(mode, cx)`: `Theme::change(mode, None, cx)` then
`Theme::update(cx, …)` (a mode change reloads colours, so colours go in the
second call). The spike's mapping, kept slot for slot:

| Slots | Token |
|---|---|
| `font_family` / `mono_font_family` | `FONT_UI` / `fonts::mono_family(cx)` |
| `font_size` | **16 px** (the window rem; gap 8: body size is set on elements) |
| `mono_font_size` | 14 px |
| `radius`, `radius_lg` | 6 px |
| `shadow` | `false` (dialog and popover shadows stay gpui-kit's fixed ones: D12) |
| `background` | `bg` |
| `foreground`, `caret`, `popover_foreground`, `accent_foreground`, `button_foreground`, `secondary_foreground`, `sidebar_foreground`, `sidebar_accent_foreground` | `text` |
| `border`, `input`, `sidebar_border`, `table_row_border`, `window_border`, `title_bar_border`, `scrollbar_thumb` | `border` |
| `muted`, `accent`, `sidebar`, `button_hover`, `button_active`, `secondary_hover`, `secondary_active`, `list_hover`, `list_active`, `table_hover`, `table_active`, `scrollbar`, `title_bar` | `surface_sunken` |
| `muted_foreground`, `table_head_foreground`, `scrollbar_thumb_hover` | `text_muted` |
| `popover`, `button`, `secondary`, `sidebar_accent`, `colors.list`, `list_even`, `table`, `table_even`, `table_head` | `surface` |
| `list_head` | `bg` |
| `primary`, `button_primary`, `sidebar_primary`, `link`, `info`, `ring`, `progress_bar`, `drag_border`, `list_active_border`, `table_active_border` | `accent` (`ring` = `focus_ring`, equal values) |
| `selection` | `accent` at **alpha 0.3** (planner correction after the U1 review, 2026-11-22; confirmed by the ui-designer, 2026-11-23). Selected text keeps `text` (A10), and on full `accent` that is 2.61:1 light and 2.05:1 dark. At 0.3 over `surface` it is 10.55:1 and 7.61:1. gpui-component applies the same 0.3 cap itself, but only when it loads a theme config, which we bypass by writing slots directly. Today's CSS used `accent` with `accent_text` text, which GPUI cannot set |
| `primary_hover/active`, `button_primary_hover/active`, `link_hover/active` | accent mixed 88% with text |
| `primary_foreground`, `button_primary_foreground`, `sidebar_primary_foreground`, `info_foreground`, `success_foreground`, `warning_foreground`, `danger_foreground`, `button_danger_foreground` | `accent_text` |
| `danger`, `button_danger` | `danger`; hover/active: danger mixed 88% with text |
| `success` / `warning` | `ok` / `warn` |
| `overlay` (dialog scrim) | black at `scrim_alpha` |
| `drop_target` | `drop_overlay` |
| any slot not listed | unused: left at gpui-component's value, never shown by our widgets |

Note on the danger button: `DESIGN.md` plans an **outline** danger button
(`danger` label and border on `surface`, no fill; hover `surface_sunken`).
Our `widgets::button` draws that on the element; the `button_danger*` slots
above only cover gpui-component internals.

### 2.3 Set on elements (gap 9)

Input fill (`surface`, not the slot's `bg`); disabled opacities (§2.1);
read-only input (`surface_sunken`, no border, full `text`); text colour of a
selection (not settable: accepted, §4.6); focus-ring thickness and offset
(gpui-component's ring in `focus_ring`; accepted); the 2 px dashed drop
border; `65ch`; tabular numerals (§4.6).

### 2.4 Fonts, rem, live appearance

- Segoe UI is the system font (always present on Windows 11). The mono font
  is Cascadia Mono, falling back to Consolas, resolved from the installed
  fonts by M3a's `fm_app::fonts::mono_family(cx)` (D28, 2026-11-21: the
  earlier decision to embed Cascadia Mono was reversed; nothing is
  embedded).
- `Theme::font_size` stays 16 px; every text element sets its size from the
  four `FONT_SIZE_*` tokens (body = MD = 14 px, line height 1.4).
- `theme::init(window, cx)`, called from the chrome slot: applies the theme
  for `window.appearance()` and follows `window.observe_window_appearance`
  live (`Light`/`VibrantLight` → light, `Dark`/`VibrantDark` → dark).
- `theme::set_override(Option<ThemeMode>, cx)`: a global that, when set, wins
  over the system appearance. Only the screenshot harness calls it (`--dark`,
  request R3). There is no user toggle.

### 2.5 Tests (U1; amended by U15, 2026-12-02)

- ~~`tokens_match_tokens_css`~~ (U1): compared `tokens.rs` with the Tauri
  app's `tokens.css`. Dead since M9 deleted the CSS; **U15 removes it**.
  What it guarded that still means something is checked on `tokens.rs`
  itself (`theme::tokens::tests`): `scales_strictly_increase`
  (`SPACE_1..6`, `FONT_SIZE_SM..XL`), `alphas_are_fractions` (`scrim_alpha`,
  `drop_overlay` alpha, both themes, in (0, 1]) and
  `fonts_are_the_system_fonts` (`FONT_UI` "Segoe UI", `FONT_MONO`
  Cascadia Mono then Consolas, `REM` 16, `LINE_HEIGHT` 1.4).
- `design_md_matches_tokens`: the `colors`, `rounded`, `spacing` and
  `typography` of `DESIGN.md`'s front matter equal `tokens.rs`. U15 adds
  typography: `title` XL, `heading` LG, `body` MD, `small` SM, `mono` MD,
  each `lineHeight` = `LINE_HEIGHT`, `fontFamily` = `FONT_UI` (`FONT_MONO`
  for `mono`); two negative tests prove it fails on a wrong size and a
  missing group. This keeps `DESIGN.md` honest now that `tokens.rs` is
  the only source.
- `contrast_pairs_meet_4_5` (the cheap guard of `tokens.test.ts`, not an
  accessibility gate): `text` and `text_muted` on `bg`, `surface`,
  `surface_sunken`; `accent_text` on `accent`; `ok`, `warn`, `danger` on
  `surface`; `danger` on `surface_sunken`; both themes.
- `apply_sets_slots_from_tokens`, `override_wins_over_appearance`,
  `appearance_change_reapplies`.

## 3. Component inventory

Every interactive widget is keyboard reachable (Tab, plus Enter/Space for
buttons and checkboxes, with key-down **and** key-up in tests: gap 7) and
labelled. Element names follow `<scope>-<thing>` (`tarpack-build`,
`dialog-confirm`) and are listed in each task plan. Scenarios click and clip
only by `.tag("<name>")` (the harness's probe, `fm_ui::probe`), called last
in the builder chain; view tests in `VisualTestContext` use
`.debug_selector(..)` with the same name (planner note, 2026-11-22, after
M4).

### 3.1 Shared widgets (`crates/fm-ui/src/widgets/`, U2 and U3)

| Widget | File | Over | API (sketch) | States | Replaces |
|---|---|---|---|---|---|
| Text styles | `text.rs` | `div` | `h1`, `h2` (lg 600), `body`, `muted`, `small` (sm), `small_muted`, `mono`, `mono_small_muted`, `intro` (max 546 px); each returns a `Typo` element (as built, U2) | — | `.tool-view h1`, `*__intro`, `.mono`, `.num` |
| Icon | `icon.rs` | gpui-component `Icon` + our SVGs | `icon(IconName)` at 1em of the surrounding size, `currentColor` | — | `app/icons.tsx` |
| Button | `button.rs` | gpui-component `Button` | `button(id, label)`, `.primary()`, `.quiet()`, `.danger()`, `.icon(IconName)`, `.icon_flip()` (mirrors the icon), `.icon_only(IconName, tooltip)`, `.disabled(b)`, `.busy(b)` (gpui-component `Spinner`, not `.loading()`), `.shortcut(hint)` (tooltip "Shortcut: …"), `.on_click` | default (secondary), hover, active, focus, disabled, busy (the disabled colours at full opacity, plus a spinner; focusable, inert: U2 review, 2026-11-23), primary, quiet, danger | `app/Button.tsx` |
| Text input | `input.rs` | `Input` + `InputState` | `text_input(&state)`, `.mono()`, `.invalid(b)`, `.read_only(b)`, `.disabled(b)`; multiline is a separate `text_area(&Entity<TextareaState>)`, because gpui-component 0.10 has no multiline `InputState` (as built, U2) | default, focus, invalid, read-only (selectable), disabled, placeholder | `.pipeline__input`, `.schedule__input`, `.input` |
| Checkbox | `checkbox.rs` | `Checkbox` | `checkbox(id, label, CheckState)`; `CheckState::{Unchecked, Checked, NotSet}` with `next()`; "Not set" word beside | ticked, clear, not set, disabled, read-only | `.checkbox` |
| Select | `select.rs` | gpui-component `Select` | `select(id, label, options, selected)`; values are `SharedString` ids, the open/closed state is kept per id, `.on_pick(..)`, `.width(..)` (as built, U2) | closed, open, disabled | `FormatPicker`, allowed-values `<select>` |
| Tag | `tag.rs` | `div` | `tag(label, Option<IconName>)` | — | dbmanager tags |
| Banner | `banner.rs` | `div` | `Banner::new(Tone, message)`, `.id(..)`, `.action(button)`, `.dismiss(handler)`, `.details(text)`; `Tone::{Info, Warn, Error}` | info, warn, error, with details open/closed | `app/Banner.tsx` |
| Disclosure | `disclosure.rs` | `div` + `Button` | `Disclosure::new(id, summary).open(b).on_toggle(..)`, `.debug_selector(..)` | open, closed | `<details>` |
| Status | `status.rs` | `div` | `status(StatusTone, IconName, word)`; tones Ok, Warn, Danger, Muted | — | `.pipeline__status--*`, `EntryStatus` |
| Step number | `step_number.rs` | `div` | `step_number(n)` | — | `.pipeline__step-number`, `.schedule__step-number` |
| Skeleton | `skeleton.rs` | `div` | `skeleton_bar(fraction, wide)` | — | `.skeleton__bar` |
| Middle path | `middle_path.rs` | custom element | `MiddlePath::new(display)`; pure `middle_truncate(text, max_chars)`: the result is exactly `max` characters when truncated, at least 3 head characters, the separator stays with the name, and the whole name is kept while it fits (as built, U2); mono advance from the text system; full path as tooltip | fits, truncated | `MiddlePath.tsx`, `pathParts.ts` |
| Key cap | `kbd.rs` | `div` | `kbd(key)`, `chord(&[&str])` | — | `<kbd>` |
| Confirm dialog | `dialog.rs` | `window.open_dialog` | `ConfirmSpec { title, body, extra, cancel_label, confirm: Option<ConfirmButton{label, Danger/Primary, icon}>, busy, wide }`, built with `ConfirmSpec::new(title, body, confirm)` (Cancel label from `app::text::CANCEL` by default; U3b); centred vertically in the window (gpui-component `.centered()`, decided 2026-12-02, U3b); `sync_confirm(window, cx, Option<ConfirmSpec>, on_confirm, on_cancel)` opens/updates/closes from model state | open, busy (Escape and Cancel inert), single-button, wide, closed | `app/ConfirmDialog.tsx` (+ planned extension) |
| Menu button | `menu_button.rs` | `Button::dropdown_menu` | `MenuButton::new(id, label).items(Vec<MenuItem{label, detail, tooltip, disabled}>).on_select(..)` | closed, open, empty (not rendered), item disabled | Recent menu, planned `MenuButton` |
| Shortcuts help | `shortcuts_help.rs` | `Popover` | `ShortcutsHelp::new(id, rows).on_open_change(..)`; `ShortcutRow { keys: Vec<Vec<&str>>, action, when }` | closed, open | `ShortcutsHelp.tsx` |

Sizes (from `controls.css`): button padding 4/12 px, 1 px border, radius 6,
body size, height 30 px (the spike's measured value); input min height
32 px, padding 4/8; dialog 448 px wide (wide: 640 px), padding 24, title lg
600, actions right-aligned with gap 8; menu list min 256 px, max 512 px,
items sm with a muted second line, right-aligned under its trigger, the
selected row a 2 px `focus_ring` border inside the row on `surface_sunken`;
popover padding 12/16; shortcuts help right-aligned under its button, its
table with no row rules and self-sizing columns (U3 review, 2026-11-23); banner padding
8/12, gap 8/12, 1 px border in the tone colour on `surface`, tone icon, the
message in `text`, quiet "Dismiss" (icon-only, tooltip "Hide this message", §12.4) at the
right; tag sm, `text_muted`, 1 px border, radius 6, padding 0/4; kbd mono sm
on `surface_sunken`, 1 px border, padding 0/4.

### 3.2 Shell views (`crates/filemanager/src/app/view/`, U4)

| View | File | Renders | States |
|---|---|---|---|
| Chrome | `mod.rs` | `theme::init`; the two-column frame; the notice; the drop overlay; the close prompt | — |
| Sidebar | `sidebar.rs` | one nav item per `Shell::tools()` | current (surface fill, border, 600, 6 px accent dot), hover (surface), focus |
| Notice | `notice.rs` | `Shell::notice()` as a warn `Banner` at the top of the tool area, dismiss → `Shell::dismiss_notice` | none, shown |
| Drop overlay | `drop_overlay.rs` | `Shell::drag_over()`: full-window `drop_overlay` fill, 2 px dashed accent border inset 8 px, a surface plate (lg) with `folder` + label, or `info` + reason | hidden (also when the current tool's target is `DropTarget::None`: no overlay is drawn at all, confirmed and tested in U4, 2026-11-23), enabled, disabled (also while a modal dialog is open: the Shell reports Disabled with "Close the open dialog first." and refuses the drop; the human's decision, 2026-11-21) |
| Close prompt | `close_prompt.rs` | `Shell::close_request()` as a confirm dialog | hidden, shown |

### 3.3 Tool views

Per tool, in its `view/` folder; the inventories are in each task plan and,
for the Database Manager, in `dbmanager-ui.md` §12.2.

| Tool | Views | Task |
|---|---|---|
| Pipeline | `PipelineView` (header, load failure, folder field, error banner, run bar, steps list with results, run confirmation) | U5 |
| Schedule Creator | `ScheduleView` (header, banners, two file steps, apply row, result banner, apply confirmation) | U7 |
| Tar Packager | frame and states, `ManifestHeader` + Recent menu, banners, empty state, `ManifestErrors` region (`DiagnosticList`), `DropResult` | U9 |
| Tar Packager | `EntryTable` (`DataTable`), `EntryStatus`, `EolMarker`, `MiddlePath` cells | U10 |
| Tar Packager | `BuildBar`, `FormatPicker`, `BuildProgress`, overwrite dialog, `BuildResult`, `BuildReport`, `FailureList`, shortcuts and `ShortcutsHelp` | U11 |

## 4. Parity checklists

Geometry is at 1000×700 unless stated; px are logical. "Copy" names the
source the view takes its words from. Every list below is the acceptance
reference for its tool's view and scenario tasks.

### 4.1 Shell

- Window ground `bg`. Sidebar 192 px (12rem, at most 40% of the window),
  `surface_sunken`, 1 px `border` on its right, padding 12/8, items stacked
  with a 4 px gap, full width, padding 8/12, radius 6, 1 px transparent
  border, label in `text` at body size.
- Current item: `surface` fill, `border` outline, weight 600, a 6 px `accent`
  dot 8 px before the label. Hover: `surface` fill. No side stripe.
- Tool area: fills the rest; the view inside pads 16/24 and owns its
  scrolling.
- Order and labels: Pipeline, Tar Packager, Schedule Creator, then Database
  Manager (registry). Copy: the registry labels.
- Keyboard: Tab reaches the current nav item first, then the view; Up/Down
  move focus between nav items and wrap; Home/End jump; Enter/Space select.
  Ctrl+Alt+Shift+D toggles developer mode anywhere (the Shell's binding).
- Drop overlay, notice and close prompt as §3.2; close prompt copy: title
  "Close FileManager with unsaved changes?", one line per
  `CloseRequest` item, **Keep editing** (focused) and **Close without
  saving** (danger). It is the only shell copy the views own (M3b).
- Developer mode has no visible surface of its own, as today (§9 V3).

### 4.2 Pipeline (1000×700; reference `pipeline-*.png`)

- Header: h1 "Pipeline" (xl, 700), intro (muted, max 546 px), 4 px apart.
  Regions 16 px apart.
- Load failure: error banner with **Try again**; nothing else.
- Folder: title "Folder" (lg 600); row: mono input (flex, min 32 px high)
  and **Browse…** 12 px apart; under it the note (muted: "12 subfolders")
  or the field error (`danger`) and the input's `danger` border.
- Error banner (model `error()`), re-shown on a new `error_generation`.
- Run bar: **Run next: <step>** (primary) and **Run all…**, 12 px apart;
  the reason or "All steps passed." in muted beside them.
- Steps: a list with a 1 px rule above and under each row; row padding 12/0;
  head = step number (24 px circle, `surface_sunken`, 1 px border, sm), the
  title (lg 600) and description (muted), the lock line (sm muted "Runs after
  <title> passes."), the status (min 144 px: icon + word in its tone, as
  today: Passed ok/check-circle, Problems danger/alert-triangle, Failed
  danger/x-circle, Not implemented warn/info, Running muted with busy,
  Waiting and Not run muted/circle; decided 2026-12-02, V10), and **Run** or
  **Run…** (confirm). Results indented 36 px: summary, then the issues list.
- Confirmation: modal, title and body sentences from `text.rs`; the folder
  below them in the dialog's `extra` region, a `small_muted` "Folder" label
  over the path in `mono` (U6's option 2, 67e7b50; V11); **Cancel**
  focused, confirm primary.
- Keyboard: Enter in the folder input commits; Escape reverts unsaved
  typing; Tab order header → input → Browse → run bar → each step's Run.
  After a run, focus follows `focus_hint` (the step row, or Run next).
- Copy: `tools/pipeline/text.rs`.

### 4.3 Schedule Creator (1000×700; reference `schedule-*.png`)

- Header and intro as the Pipeline; error banner; load failure with Try
  again.
- Two steps 16 px apart, each: title row (step number + lg 600 label), the
  file row (mono input + **Browse…**), the field error in `danger`.
- Apply row: 12 px top padding and a 1 px rule above; **Add to XML…**
  (primary; busy "Adding…"), the reason in muted beside it.
- Result: info banner with the result sentence and the backup path line,
  dismissible (`dismiss_result`).
- Confirmation: modal; the body sentence names no path; the two paths
  follow in the dialog's `extra` region, each a `small_muted` label
  ("Schedule file", "XML file to update") over the path in `mono`, as the
  Pipeline's folder (V11, U8); confirm "Update"; when the same pair was
  applied before, the duplicate warning is part of its body, as today
  (planner correction, 2026-11-22: not a banner beside the result).
- Drop: overlay label/reason from the model's drop target.
- Keyboard as the Pipeline; focus after apply follows `focus_hint`.
- Copy: `tools/schedule/text.rs`.

### 4.4 Tar Packager (1366×800; reference `tarpack-*.png`)

- View padding 16/24; regions 12 px apart; whole view on `bg`.
- No manifest: title bar (h1 "Tar Packager" + **Keyboard shortcuts**), the
  empty state (max 546 px: sentence, **Open manifest…** primary and
  **Create from example…**, muted hint), the Recent list when there is one.
- Header: h1 = manifest name; under it the manifest path, mono sm muted,
  middle-truncated; actions right: **Open…**, **Recent** (menu button),
  **Reload**, **Edit in editor** (developer mode), **Keyboard shortcuts**
  (quiet, keyboard icon). Actions wrap under the title when narrow.
- Banners in order: command error, changed on disk (warn, **Reload**),
  state warning (info, as today; dismissible). Skeleton (two bars) only after 150 ms
  of loading.
- Errors region: `surface`, 1 px `danger` border; heading (lg 600) with
  x-circle, consequence line, **Show errors**/**Hide errors**; the report
  (diagnostics: position mono muted, message) scrolls within 40% of the view
  height. Warnings: a bordered disclosure with a warn icon.
- Drop result: bordered `surface` box, lines with tone icons, a "paths"
  disclosure, quiet Dismiss.
- Entry table (§4.6 D13): a ruled sheet on `surface`: header row sm 600
  muted with 1 px rules above and below; rows with a 1 px rule under; row
  hover and focus `surface_sunken`; no side borders or radius. Columns:
  Status 116 px, File, Windows location, Linux target, Mode 132 px, Owner
  80 px, Actions 176 px; File/Windows/Linux share the rest equally at table
  widths ≥ 1024 px and keep their 1024 px widths (≈ 173 px each) below,
  where the table **scrolls sideways**. Row height fixed at two text lines
  plus 16 px padding (56 px). Status: icon + word (Ready ok, Missing danger,
  Unassigned muted). File: name, plus the `CRLF → LF` marker (mono, muted,
  `surface_sunken`, bordered). Windows location: `MiddlePath`, mono; a note
  in `danger` under it when missing. Linux target: mono, up to two lines.
  Mode: symbolic over octal (muted), mono. Owner. Actions: quiet **Browse…**
  and **Clear**.
- Build result between the table and the bar: `surface`, 1 px border,
  padding 12; heading lg 600 with a tone icon; path, facts, hint (sm muted);
  copy rows with a **Copy** button and a "Copied" label; the extraction
  command (developer mode) as a `surface_sunken` mono block; the report
  under a 1 px rule, scrolling within 40% of the view height.
- Build bar: full width under the table, `surface`, 1 px rule above,
  padding 12/24; left: "Output:" (sm muted), the output `MiddlePath`, mono
  sm, **Choose…** with folder icon, "Format" + the format select; right: the
  status (reason sm muted, left-out note with warn icon, or progress: label
  sm, a 6 px `surface_sunken` track with an `accent` fill, percent sm) and
  **Create archive** (primary). Wraps onto two lines when narrow.
- Overwrite dialog: title, `overwriteBody` naming the file, **Cancel**
  focused, **Replace** primary.
- Keyboard: §5.3.
- Copy: `tools/tarpack/text.rs`.

### 4.5 Database Manager

`dbmanager-ui.md` §12 (its GPUI parity list) is the reference.

### 4.6 Accepted differences (all screens)

| # | Difference | Source |
|---|---|---|
| A1 | Dialog, menu and popover shadows are gpui-kit's fixed ones, not `--shadow-overlay` | D12 |
| A2 | The Tar Packager table never stacks rows; below 1024 px it scrolls sideways | D13 |
| A3 | Rows have one fixed height (two lines). A focused row no longer expands to show its full Windows path: the full path is the cell's tooltip; a Linux target longer than two lines is middle-truncated with its tooltip | gap 5, D13 |
| A4 | Focus returns to the opener after a dialog only when the opener had focus (opened from the keyboard); a mouse press does not focus a button | gap 7 |
| A5 | Text renders with DirectWrite and Segoe UI (not Chromium/Inter); widths differ, colours and boxes do not | D7, gap 10 |
| A6 | Middle truncation is ours, exact for mono text (all truncated paths are mono) | gap 6 |
| A7 | Plain text is not selectable. Values the user copies have Copy buttons (report, SHA-256, extraction command, paths in the build result); read-only form values are read-only inputs, which are selectable | risk 6 |
| A8 | `tabular-nums`: applied through GPUI font features (`tnum`) where the pinned GPUI exposes them on text; otherwise proportional digits | risk 6 |
| A9 | The focus ring is gpui-component's, in `focus_ring`; its thickness and offset may differ from 2 px / 2 px | gap 9 |
| A10 | The selection's text colour is not set (only its fill), so the fill is `accent` at alpha 0.3 to keep `text` readable (2026-11-22) | gap 9 |
| A11 | The drop border is dashed if the pinned GPUI has a dashed border style; otherwise a solid 2 px accent line | risk 6 |
| A12 | gpui-component's dialog close icon ("Close") is hidden where the API allows it; otherwise it stays, labelled | B8 |
| A13 | Motion: no fade-in on the drop overlay and no progress-fill transition (they were 120 ms) | — |
| A14 | Height-based rules for 200% text (the Tar Packager's static build bar under 30rem, the Database Manager's whole-view scroll under 34rem) are dropped: at 100% the 560 px minimum window never reaches them | D15, D20 |
| A15 | Visually hidden live-region announcements are not rendered | D15 |
| A16 | The Schedule result banner's backup path is in the body face, not mono: a banner takes plain text and rich text is deferred (V11) | 2026-12-02 |
| A17 | Confirmation paths sit under the body in labelled `mono` lines (the dialog's `extra` region) instead of inline mono runs in the sentence | V11 |

## 5. Keyboard maps

### 5.1 Shell

| Keys | Action | When |
|---|---|---|
| Up, Down, Home, End | Move between tools | focus in the sidebar |
| Enter, Space | Show the focused tool | a nav item focused |
| Ctrl+Alt+Shift+D | Developer mode on/off (never listed in help) | always |

### 5.2 Pipeline and Schedule Creator

Tab order as §4.2/§4.3; Enter commits a typed path; Escape reverts unsaved
typing in a path field; in a dialog Escape cancels and Tab cycles. No other
shortcuts, as today.

### 5.3 Tar Packager

Bound in the view's key context, gated by `TarpackModel::shortcut(s, cx)`,
run with `run_shortcut`; held keys do not repeat an action:

| Keys | Action | When |
|---|---|---|
| Ctrl+O | Open manifest… | always |
| F5 or Ctrl+R | Reload manifest | a manifest is open |
| Ctrl+E | Edit in editor | developer mode, a manifest is open |
| Ctrl+Enter | Create archive | the archive can be built |
| F8 | Show errors | the manifest has errors |
| Up, Down | Move between files | focus in the table |
| Enter | Browse… for the focused file | a row focused |
| Delete | Clear the focused file | the row has a file |
| Esc | Dismiss the drop result, else the build result | a result shows; not while the shortcuts popover is open |

### 5.4 Database Manager

`dbmanager-ui.md` §3.11, with §12's GPUI notes.

## 6. Screenshot scenarios

Each scenario is `crates/fm-shoot/src/scenarios/<tool>.rs`, named as
the PNG stem, with a fixture state from the tool's `fixtures.rs` and the
`FakePlatform`. Selectors are the `.tag(..)` names of §3 and the task plans.

| Image | Size | Fixture | Steps |
|---|---|---|---|
| `pipeline-empty` | 1000×700 | `empty()` | WaitIdle |
| `pipeline-chosen` | 1000×700 | `chosen()` (12 subfolders) | WaitIdle |
| `pipeline-bad` | 1000×700 | `bad()` | WaitIdle |
| `pipeline-runall` | 1000×700 | `chosen()` | Click `pipeline-run-all`, WaitIdle |
| `pipeline-running` | 1000×700 | `chosen()`, Verify takes 30 s | Click `pipeline-run-next`, Wait 600 |
| `pipeline-ran` | 1000×700 | `chosen()`, Verify answers Not implemented | Click `pipeline-run-next`, WaitIdle |
| `schedule-empty` | 1000×700 | `empty()` | SelectTool, WaitIdle |
| `schedule-ready` | 1000×700 | `ready()` | SelectTool, WaitIdle |
| `schedule-bad` | 1000×700 | `bad()` | SelectTool, WaitIdle |
| `schedule-confirm` | 1000×700 | `ready()` | SelectTool, Click `schedule-apply`, WaitIdle |
| `schedule-notimpl` | 1000×700 | `ready()`, apply → ParseNotImplemented | …confirm, Click `dialog-confirm`, WaitIdle |
| `tarpack-empty` | 1366×800 | empty | SelectTool, WaitIdle |
| `tarpack-loaded` | 1366×800 | loaded | SelectTool, WaitIdle |
| `tarpack-recent` | 1366×800 | loaded | Click `tarpack-recent`, WaitIdle |
| `tarpack-shortcuts` | 1366×800 | loaded | Click `tarpack-shortcuts`, WaitIdle |
| `tarpack-drag` | 1366×800 | loaded | DragEnter `C:\Builds\gateway` |
| `tarpack-dropped` | 1366×800 | loaded | Drop the four gateway paths, WaitIdle |
| `tarpack-partial` | 1366×800 | partial | WaitIdle |
| `tarpack-ready` | 1366×800 | ready | WaitIdle |
| `tarpack-buildbar` | 1366×800, **clip** `tarpack-build-bar` | ready | WaitIdle |
| `tarpack-building` | 1366×800 | ready, slow build | Click `tarpack-build`, Wait until progress shows |
| `tarpack-result` | 1366×800 | ready | Click `tarpack-build`, WaitIdle |
| `tarpack-result-partial` | **clip** `tarpack-build-result` | partial | Click `tarpack-build`, WaitIdle |
| `tarpack-replace` | 1366×800 | ready, output exists | Click `tarpack-build`, WaitIdle |
| `tarpack-errors` | 1366×800 | errors | WaitIdle |
| `tarpack-withheld` | 1366×800 | withheld | WaitIdle |
| `tarpack-missing` | 1366×800 | missing | WaitIdle |
| `tarpack-changed` | 1366×800 | ready | Watcher(Tarpack), WaitIdle |
| `tarpack-dev` | **clip** `tarpack-header` | ready | Keys `ctrl-alt-shift-d`, WaitIdle |
| `tarpack-dev-result` | **clip** `tarpack-build-result` | ready | Keys `ctrl-alt-shift-d`, Click `tarpack-build`, WaitIdle |

Four of today's images are crops of one region (`tarpack-buildbar` 1159×54,
`tarpack-dev` 1111×50, `tarpack-dev-result` 1111×333,
`tarpack-result-partial` 1111×359). The harness of M4 has no crop:
**request R1**. The Database Manager's 25 scenarios are in `dbmanager-ui.md`
§9 and its U14.

## 7. UI task index

Rows marked **Done** (archived) or **Archived** link to the plan's record in [`../archive/tasks/gpui-migration/`](../archive/tasks/gpui-migration/), which is history only (`docs/plans/README.md`). The other rows are live.

| # | Task plan | Goal | Depends on |
|---|---|---|---|
| U1 | [`U1-theme.md`](../archive/tasks/gpui-migration/U1-theme.md) | **Done** (archived). `theme/`: tokens, gpui-component mapping, live light/dark, tests | M3a |
| U2 | [`U2-widgets-controls.md`](../archive/tasks/gpui-migration/U2-widgets-controls.md) | **Done** (archived). Shared controls: text styles, icon, button, input, checkbox, select, tag, banner, disclosure, status, step number, skeleton, middle path, kbd | U1, M3a |
| U3 | [`U3-widgets-overlays.md`](../archive/tasks/gpui-migration/U3-widgets-overlays.md) | **Done** (archived). Shared overlays: confirm dialog (extended), menu button, shortcuts help | U2 |
| U3b | [`U3b-rich-text-and-dialog-defaults.md`](../archive/tasks/gpui-migration/U3b-rich-text-and-dialog-defaults.md) | **Done** (archived). Dialog defaults: `ConfirmSpec::new` with the shared Cancel label, the dialog centred vertically, `Disclosure::track_focus` (rich text deferred, V11) | U3, U5, U7; before U8 |
| U3c | [`U3c-input-prefix-slot.md`](../archive/tasks/gpui-migration/U3c-input-prefix-slot.md) | **Done** (archived). `FmInput::prefix` (a leading icon; first user: the dbmanager list search) | U2; before the dbmanager U3 follow-up adopts it |
| U4 | [`U4-shell.md`](../archive/tasks/gpui-migration/U4-shell.md) | **Done** (archived). Chrome: sidebar and current marker, tool area, notice, drop overlay, close prompt | U3, M3b |
| U4b | [`U4b-tool-shortcuts-window-wide.md`](../archive/tasks/gpui-migration/U4b-tool-shortcuts-window-wide.md) | **Done** (archived). Tool shortcuts fire wherever focus is: the chrome root carries the current tool's key context and handlers (decided 2026-11-27) | U4, U9; before U11 and dbmanager U12 |
| U5 | [`U5-pipeline-views.md`](../archive/tasks/gpui-migration/U5-pipeline-views.md) | **Done** (archived). Pipeline views | U4, M5 |
| U5b | [`U5b-pipeline-followups.md`](../archive/tasks/gpui-migration/U5b-pipeline-followups.md) | **Done** (archived). U5 review follow-ups: tags on banner actions, optional accessible label, hidden-view focus, cleaned folder text, long names | U5 |
| U5c | [`U5c-pipeline-problems-tone.md`](../archive/tasks/gpui-migration/U5c-pipeline-problems-tone.md) | **Done** (archived). Problems(n) in the danger tone with the alert-triangle icon, as today (V10) | U5, U6 |
| U6 | [`U6-pipeline-scenarios.md`](../archive/tasks/gpui-migration/U6-pipeline-scenarios.md) | **Done** (archived). Six Pipeline scenarios; `shell-sample` removed | U5, M4 |
| U7 | [`U7-schedule-views.md`](../archive/tasks/gpui-migration/U7-schedule-views.md) | **Done** (archived). Schedule Creator views | U4, M6 |
| U8 | [`U8-schedule-scenarios.md`](../archive/tasks/gpui-migration/U8-schedule-scenarios.md) | **Done** (archived). Five Schedule scenarios | U7, U6, M4 |
| U8b | [`U8b-loading-view-tests.md`](../archive/tasks/gpui-migration/U8b-loading-view-tests.md) | **Done** (archived). Loading-state view tests for Pipeline, Schedule and Tar Packager with the Worker gate | M4e |
| U9 | [`U9-tarpack-frame-header.md`](../archive/tasks/gpui-migration/U9-tarpack-frame-header.md) | **Done** (archived). Tar Packager frame, states, header, Recent, banners, empty state, errors region, drop result | U4, M7a |
| U9b | [`U9b-tarpack-header-followups.md`](../archive/tasks/gpui-migration/U9b-tarpack-header-followups.md) | **Done** (archived). U9 review follow-ups: trailing chevron flip, Edit in editor in the errors region, open ledger rows | U9, after U10 |
| U10 | [`U10-tarpack-entry-table.md`](../archive/tasks/gpui-migration/U10-tarpack-entry-table.md) | **Done** (archived). The entry table (scrolls inside itself; the body does not scroll: decided 2026-11-23) | U9, M7a |
| U11 | [`U11-tarpack-build.md`](../archive/tasks/gpui-migration/U11-tarpack-build.md) | **Done** (archived). Build bar, progress, overwrite, result, report, developer extras, shortcuts and help | U10, M7b |
| U12 | [`U12-tarpack-scenarios.md`](../archive/tasks/gpui-migration/U12-tarpack-scenarios.md) | **Done** (archived). 19 Tar Packager scenarios | U11, U8, M4, R1 |
| U13 | [`U13-key-labels-from-text.md`](../archive/tasks/gpui-migration/U13-key-labels-from-text.md) | **Done** (archived). Key-cap labels from `text.rs` everywhere (V12): button hints, help rows, the source check | layout L3, M3d (R8, helpers in `fm_ui::text`), U11, dbmanager U2 and U3 |
| U14 | [`U14-tarpack-ledger-closeout.md`](../archive/tasks/gpui-migration/U14-tarpack-ledger-closeout.md) | **Done** (archived). The last three open Tar Packager ledger rows as view tests: the drop result with Full paths open (labels, Tab stops), the table through a drop, row buttons inert while building. Every other open row was settled by decision in the ledger (2026-12-02) | U10, U11, U12, M7a, M7b; before M8 |
| U15 | [`U15-theme-after-cutover.md`](../archive/tasks/gpui-migration/U15-theme-after-cutover.md) | **Done** (archived). After the cutover (§10.1): the dead `tokens_match_tokens_css` replaced by checks in `tokens.rs`; `design_md_matches_tokens` extended to type sizes, line height and fonts; `shadow_overlay_alpha` removed (V13); stale CSS/React comments; the four ledger rows | layout L3, M9, D1 (the ui-designer's `DESIGN.md`/`PRODUCT.md` pass, §10.2); beside M10 |
| U16 | [`U16-button-tooltip-probe.md`](../archive/tasks/gpui-migration/U16-button-tooltip-probe.md) | **Done** (archived). R9's widget side: `FmButton`'s inherent `tag(self, name)` and `MenuButton` (trigger and rows) record their tooltip through `fm_ui::probe::tag_with_tooltip`, so `probe::tooltip(name)` resolves; view tests are R9's acceptance | layout L3, M3e (the probe side), U13; before dbmanager U12 |
| U17–U20 | see §12.8 | **Approved (2026-12-04); landed.** Explanatory tooltips: fm-ui widgets, shell, Schedule Creator, Tar Packager | M14 |
| U21 | see §12.8 | **Approved (2026-12-04); landed (d0b1a13).** `FmButton` gives the probe its accessible name; tests cover the fourth tool and icon-only buttons' names (D31) | M28 (same PR) |

Order with the backend (gpui-migration §9.2): U1, U2, U3 after M3a; U4
after M3b; U5 after M5, U6 after M4; U7 after M6; U9–U11 after M7a/M7b.
M8 waits for U1–U12 and U14 (the last open ledger rows). The Database Manager's tasks (dbmanager U2–U12, U14)
need U3 and U4 and their M12 parts; M13 waits for them. Review follow-ups
interleave the same way: M12g before the dbmanager U3 follow-up, M12h
before the dbmanager U4 follow-up (and before U5, which uses `hint_line`).
R9 runs M3e (the probe) → U16 (the widgets) → dbmanager U12, which
stops if either has not landed. U16 shares no file with M10 or U15.

Every U task fills its rows of `docs/gpui-test-ledger.md` (created in M3a):
`ported` to a named Rust test, or `dropped: <reason>`.

## 8. Requests to the planner

- **R1 Crop in the harness (M4, M8).** Add `clip: Option<&'static str>` to
  `shoot::Scenario`: when set, the PNG is cropped to that tag's (`.tag(..)`; originally "debug selector's")
  bounds (plus nothing). Four manual images are crops (§6). M8's acceptance
  "every PNG is the harness output at the scenario's size" then reads "…at
  the scenario's size or clip".
- **R2 Icon files are visual (M3a ownership).** Let the ui-implementer add
  SVGs to `apps/filemanager/assets/icons/` and their names to the `icons!`
  list in `src/assets.rs` (one line per icon). The Database Manager needs ten
  more (`arrow-left`, `arrow-right`, `lock`, `plus`, `trash`, `search`,
  `chevron-left`, `chevron-right`, `undo`, `check`; dbmanager U2).
- **R3 Dark screenshots (M4).** The harness's `--dark` calls
  `fm_app::theme::set_override(Some(ThemeMode::Dark), cx)` before the first
  frame (U1 provides it), rather than forcing the window appearance.
- **R4 Database Manager editor and picker API (M12b, M12c).** The views
  need: `pub enum EditorInput { Text(String), Bool(Option<bool>), Choice(Option<String>) }`
  with `edit(field, EditorInput, cx)` and `edit_link_field(relation, other,
  field, EditorInput, cx)`; a reference picker held in the model
  (`open_picker(field)`, `picker() -> Option<&PickerState>` with search
  text, items, total, loading, error, `picker_search(text)`, `picker_more()`,
  `pick(key)`, `clear_reference(field)`, `close_picker()`), using its own
  list query (it must not disturb the table's list state); and
  `request_delete_of(table, key, label, cx)` for the Delete key on a list
  item that is not the open object.
- **R5 Consumable focus hints (M5, M6, M7a, M12a).** `focus_hint()` returns
  the last hint for ever, so a repeated hint (Run next twice) cannot be told
  from an old one. Replace it with `take_focus_hint(&mut self) ->
  Option<FocusHint>` (cleared on read). The Database Manager's model needs
  hints for: `SheetHeading`, `ListHeading`, `ErrorSummary`, `ErrorBanner`,
  `PickerTrigger(field)`, `DeleteNotice`.
- **R6 Scenario fixtures (M12b–M12d).** For the Database Manager's
  scenarios: a config edit that makes book `pages` read-only (for
  `dbmanager-config-reloaded`); a config where `publisher` is editable with
  `allow_delete = true` and is still referenced (`dbmanager-delete-blocked`);
  a config with one error and one warning (`dbmanager-diagnostics`); a
  config with a syntax error (`dbmanager-readonly-config`).
- **R8 Key-cap labels in `text.rs` (new backend task, suggested
  `M3d-key-cap-labels.md`; V12).** U13 and dbmanager U6, U8 and U12 need:
  - **Amended 2026-12-02 for the layout plan:** the four helpers below
    (`Keys`, `KEYS_OR`, `key_hint`, `shortcut_tooltip`) go in
    **`fm_ui::text`** (`crates/fm-ui/src/text.rs`, implementer-owned), not
    `app::text`. `widgets/button.rs` moves to fm-ui in L2 and must call
    `shortcut_tooltip`, and fm-ui never depends on the app. The views call
    `fm_ui::text::key_hint`; the tools' `*_KEYS` constants stay in their
    `text.rs` and are typed `fm_ui::text::Keys`. The test becomes
    `fm_ui`'s `text::tests::key_hint_joins_chords_and_alternatives`. Read
    `app::text` below as `fm_ui::text`.
  - `app::text`: `pub type Keys = &'static [&'static [&'static str]];`
    (alternatives of chords, each chord its key names in order);
    `pub const KEYS_OR: &str = " or ";`;
    `pub fn key_hint(keys: Keys) -> String` (chord keys joined by `+`,
    alternatives by `KEYS_OR`: `&[&["F5"], &["Ctrl", "R"]]` →
    "F5 or Ctrl+R"); `pub fn shortcut_tooltip(tip: Option<&str>, keys: &str)
    -> String` ("Shortcut: F8", or "<tip>. Shortcut: F8", the strings
    `widgets/button.rs` builds today).
  - `tools/tarpack/text.rs`: one `Keys` constant per row of `SHORTCUTS`
    (`OPEN_KEYS`, `RELOAD_KEYS`, `EDIT_KEYS`, `BUILD_KEYS` Ctrl+Enter,
    `SHOW_ERRORS_KEYS` F8, `MOVE_KEYS` Up/Down, `BROWSE_KEYS` Enter,
    `CLEAR_KEYS` Delete, `DISMISS_KEYS` Esc), and the rows use them.
    Remove the unused prebuilt hints `SHOW_ERRORS_HINT`,
    `CREATE_ARCHIVE_HINT`, `OPEN_HINT` (their test at `tests.rs` ~3032
    goes with them). Keep `BROWSE_KEY` and `CLEAR_KEY` until U13 switches
    `entry_cells.rs` and deletes them.
  - `tools/dbmanager/text.rs`: the same for dbmanager U12's whole keyboard
    map, as a `SHORTCUTS` table with tarpack's `ShortcutRow` shape (keys,
    action, when, `dev_only`: Ctrl+E is) and U12's wording, one row per
    `Keys` constant (U12's "Back, Forward" row is two rows, Back and
    Forward, as the view lists them today); `Keys`
    constants `OPEN_KEYS`, `RELOAD_KEYS`, `EDIT_CONFIG_KEYS`,
    `SHOW_PROBLEMS_KEYS`, `SAVE_KEYS`, `NEW_KEYS`, `SEARCH_KEYS`,
    `BACK_KEYS`, `FORWARD_KEYS`, `PANES_KEYS` (F6, Shift+F6), `LIST_KEYS`,
    `PAGE_KEYS`, `OPEN_ITEM_KEYS`, `DELETE_KEYS`, `ESCAPE_KEYS`.
    `new_object_tooltip` takes its "(Ctrl+N)" from `key_hint(NEW_KEYS)`.
    *(Superseded 2026-12-03 by dbmanager M16: `new_object_tooltip` has no
    keys; the New button adds them with `.shortcut(..)`, `dbmanager-ui.md`
    §10.)*
    Remove `SAVE_SHORTCUT` and `EDIT_CONFIG_SHORTCUT` (the button adds
    "Shortcut: ").
  - Test: `app::text::tests::key_hint_joins_chords_and_alternatives`; each
    tool's text test that every row's keys are one of its `*_KEYS`
    constants.
- **R7 A close request for scenarios (M3b).** `Shell::request_close(window,
  cx)`: the same path as the window's should-close hook, so the
  `dbmanager-close-prompt` scenario (and view tests) can raise the prompt.
- **R9 The rendered tooltip through a probe tag (2026-12-03; for
  dbmanager U12).** gpui-migration §13.3 note 1 asks for a view test that
  reads a rendered button's tooltip through its probe tag and compares it
  with `shortcut_tooltip(tip, &key_hint(X_KEYS))`. The probe cannot do that
  today:
  - `fm_ui::probe::Tagged` records only bounds, and the label from the
    inner element's `write_a11y_info` at prepaint;
  - `fm_ui::widgets::button` (`FmButton`, and `MenuButton`) is a
    `RenderOnce` component; `#[derive(IntoElement)]` makes it a
    `gpui::ViewElement`, which keeps the default `write_a11y_info` (writes
    nothing), so `a11y_label` is `None` for a tagged button, and there is
    no tooltip anywhere in the probe. (gpui-component's own `Button` does
    set `aria_description` to its tooltip, gpui-component 0.10.0
    `src/button/button.rs`, but on its inner element, which `Tagged` never
    sees.)

  Request: `pub fn fm_ui::probe::tooltip(name: &str) -> Option<String>`
  (test and `test-support` builds only, same latest-frame rule as `bounds`
  and `a11y_label`): the full tooltip text, shortcut included, of the
  element tagged `name`, for tagged `FmButton`s and `MenuButton`s. The
  mechanism is the planner's. If it needs a change in
  `crates/fm-ui/src/widgets/` (the ui-implementer's: for example the
  button exposing its tooltip text to the probe), say so and I write that
  part as a ui task before dbmanager U12; U12 stops if R9 has not landed.
  Test: a tagged button with `.shortcut(..)` and one with `.tooltip(..)`
  and `.shortcut(..)` return the text `tooltip_text()` gives; an untagged
  or undrawn one returns `None`.

  **Answered (2026-12-03).** The planner's M3e adds
  `fm_ui::probe::tag_with_tooltip(element, name, tooltip)` (every build; a
  pass-through outside test and `test-support`) and `probe::tooltip(name)`
  (approved by the human). The widget side is **U16**
  ([`U16-button-tooltip-probe.md`](../archive/tasks/gpui-migration/U16-button-tooltip-probe.md)):
  `FmButton` gets an inherent `tag(self, name)` that shadows the blanket
  `Tag::tag` with the same return type per `cfg`, so views keep
  `.tag("x")`; `MenuButton` records its trigger's `tooltip_text()` on its
  wrapper's tag and each row's `MenuItem::tooltip` on `<id>-item-<n>`.
  A tag applied after `.into_any_element()` records no tooltip; U12's
  tests then fail loudly. Order: M3e → U16 → dbmanager U12.

## 9. Decisions made here (the human may veto)

- **V1** The danger button is the outline variant `DESIGN.md` planned
  (`danger` label and border, no fill), not the spike's filled one.
- **V2** Announcements (visually hidden today) are not rendered. *(Planner note, 2026-11-22: so the Tar Packager announcer race fix, `archive/tasks/tarpack/U8-announce-race-fix.md`, applies to the Tauri frontend only and ends at the cutover; the GPUI port has no announcer to carry it.)* *(2026-12-02: the five `useAnnouncer` ledger rows are dropped under V2, A15 and D15. Reopening V2 is §11 Q1.)*
- **V3** Developer mode has no visible indicator, as today.
- **V4** The path-loss notice is a warn banner at the top of the tool area,
  above the current tool's view, until dismissed.
- **V5** Tar Packager rows are a fixed two lines high; the full Windows
  path of a row is its cell's tooltip (A3).
- **V6** Tar Packager layout: the table takes its content height and
  shrinks to scroll inside itself when the window is short; header,
  banners and errors sit above it, the result and the build bar below it, so
  the bar stays visible (today's sticky bar, without sticky positioning).
- **V7** The Tar Packager's Recent menu and shortcuts help use the shared
  `MenuButton` and `ShortcutsHelp` (the React tool-local copies are not
  ported as such).
- **V9 The confirmation dialog is centred vertically (2026-12-02, from
  the U6 critique).** gpui-component places a dialog a tenth of the window
  down (about y=70 at 700 px); today's sits in the middle. Matched, in U3b:
  it is one builder call (`.centered()`), the dialog is the app's only
  modal, Windows centres a message box on its owner, and centred keeps the
  dialog on the same spot whether it was opened from the run bar or from
  the fourth step row. A dialog whose content height changes while it
  is open (a live `sync_confirm` update) moves by half the change;
  accepted.
- **V10 Pipeline Problems(n) is danger, not warn (2026-12-02).** §4.2 had
  warn since the first draft with no recorded reason, and U5 followed it.
  Problems means the step ran and did not pass: the next step stays locked
  and Run all stops there, the same consequence as Failed, so it takes
  Stop Red as today. The icon (alert-triangle, not Failed's x-circle) and
  the word "2 problems" tell it from Failed. Warn stays for Not implemented
  (67e7b50): "not built yet" is not a finding about the user's files, and
  sharing amber with Problems blurred the two. Done in U5c.
- **V11 Confirmation paths: the `extra` region, not rich text
  (2026-12-02).** U6 chose option (2) (67e7b50): paths sit below the body
  sentences, each under a `small_muted` label, in `mono`. The Schedule
  Creator follows it (U8). Rich text (`Rich` runs in banners and dialogs)
  is deferred, not planned: its only remaining use is the Schedule result
  banner's backup path (A16). Reopen it if a later critique finds another
  sentence that must carry a path inline.
- **V12 Key-cap labels are copy (2026-12-02, from the U9–U11 and dbmanager
  U2 reviews).** Every key name a user reads (a button's "Shortcut: F8"
  tooltip, a shortcuts help row, a tooltip like "New object in Books
  (Ctrl+N)") comes from the tool's `text.rs` (or `app::text` for the
  shell): one `*_KEYS` constant per shortcut, used by both the help row
  and the button hint through `app::text::key_hint`, so the two can never
  disagree. Reasons: "F5 or Ctrl+R" carries a word; tarpack's `text.rs`
  already held hints the views ignored while passing their own literals
  (drift had begun); and key names are text a localised build would change
  ("Strg"). Not copy, and stays inline: GPUI keystroke specs in
  `KeyBinding::new("ctrl-o", ..)` and the `+` that joins a chord inside
  `key_hint`. Views never write a key name as a string literal; U13's
  source check enforces it. Backend half: R8.
- **V13 No shadow token (2026-12-02, U15).** `tokens.rs` drops
  `shadow_overlay_alpha`. D12 accepted gpui-component's fixed dialog and
  popover shadow, so the value was never drawn; it stayed only for the
  CSS comparison test M9 made dead. A value in the normative source that
  nothing draws misdescribes the system. `DESIGN.md`'s Elevation names the
  fixed shadow and no token. Reopen if a custom overlay shadow is ever
  wanted (it would need gpui-component support first).
- **V8** Database Manager tasks stay in `docs/plans/tasks/dbmanager/` under
  their old numbers (rewritten in place); U1 and U13 are superseded (merged
  into gpui-migration U2/U3/U4 and dbmanager U6); a new U14 holds its
  scenarios.

## 10. `DESIGN.md` and `PRODUCT.md` for M10

Applied by the ui-designer when M9 lands (with M10), not before: until then
they describe the shipping Tauri app.

`DESIGN.md`:

- Header: "Generated from `crates/fm-ui/src/theme/tokens.rs` (normative)
  and `crates/fm-ui/src/widgets/`." Every "Landed (U*n*)" / "Planned" tag is replaced by
  the GPUI facts.
- Elevation: the overlay shadow is gpui-kit's fixed one (D12); the scrim
  keeps `--scrim`.
- Typography: Segoe UI and Cascadia Mono (else Consolas), all system fonts; sizes as
  tokens; the rem Rule becomes "sizes come from the four type tokens; no
  other size".
- Layout: the Tar Packager table scrolls sideways under 1024 px and never
  reflows; rows are two lines high.
- Components: the widget names of §3.1 replace the React names; the danger
  button is landed; MenuButton and ShortcutsHelp are shared and used by the
  Tar Packager.
- Shortcuts help and keys: key names come from each tool's `text.rs` as
  `*_KEYS` constants, shared by the help row and the button tooltip
  ("Shortcut: <keys>", alternatives joined by " or "); the key binding
  spec is code (V12).
- Status: the Pipeline's tone table (V10): Problems danger/alert-triangle,
  Not implemented warn/info.
- Confirm dialog: centred vertically (V9); paths in labelled mono lines
  below the body (V11).
- Do's and Don'ts: "take every colour from `theme/tokens.rs`"; drop
  `::selection`/`scrollbar-color`/`prefers-reduced-motion` wording; keep the
  rest.

`PRODUCT.md`:

- Platform: "desktop (native, GPUI)"; "Windows 11 only".
- Capabilities: no webview or CSP; "all filesystem work happens in Rust; the
  views render each tool's model"; paths: display strings only for display;
  dialogs are the Windows file picker with filters; a dropped name that is
  not valid Unicode is reported.
- Accessibility & Inclusion: "Every interactive element is keyboard
  reachable and labelled (a visible label, or a tooltip for an icon-only
  control). Nothing is conveyed by colour or icon alone. Screen-reader
  support, axe-style audits, high contrast and text scaling are not
  requirements." (D15)

### 10.1 Request from the planner after M9 (2026-12-02)

*Written by the planner from M9's review; the ui-designer owns the answer
(a `U<n>` task plan under `docs/plans/tasks/gpui-migration/`, suggested
name `U15-theme-after-cutover.md`) and the `DESIGN.md` / `PRODUCT.md`
edits.* M9 has landed (822f748), so the "when M9 lands" condition of §10
is met.

**Sequencing, amended 2026-12-02 for the planner's
[`layout.md`](layout.md):** U15 runs **after layout L3**. L2 moves
`theme/`, `widgets/`, `fonts.rs` and `assets.rs` into `crates/fm-ui`
(`crates/fm-ui/src/…`, tests included), and the app to
`crates/filemanager`. Write U15 with those paths, using
`cargo test -p fm-ui theme::` for the theme tests. It shares no file with
M10, so it may run beside it.

Findings to cover:

1. **Dead test.** `theme::tests::tokens_match_tokens_css`
   (`apps/filemanager/src/theme/tests.rs`, ~line 100) parses
   `apps/desktop/src/styles/tokens.css`; M9 deleted that file, so the test
   now always takes its early return and asserts only that `apps/desktop/`
   is gone. It tests nothing. Delete it and its CSS helpers (`block`,
   `rgba`, `rem`, `shadow_alpha`, `check`, if nothing else uses them), and
   keep what it guarded that still has meaning, as checks on `tokens.rs`
   itself. The planner's suggestions, for the ui-designer to settle:
   - `design_md_matches_tokens` also compares the type sizes and font
     families of `DESIGN.md`'s `typography` front matter with
     `FONT_SIZE_MD`, `FONT_SIZE_XL`, `FONT_UI` and `FONT_MONO` (§2.5 already
     promises type sizes; the code checks only colours, radius and
     spacing);
   - a plain test that `LIGHT` and `DARK` keep `shadow_overlay_alpha` and
     `scrim_alpha` in (0, 1], that `SPACE_1..SPACE_6` and
     `FONT_SIZE_SM..FONT_SIZE_XL` strictly increase, and that
     `FONT_UI == "Segoe UI"` and `FONT_MONO == ["Cascadia Mono", "Consolas"]`
     (D28);
   - `contrast_pairs_meet_4_5`, `apply_sets_every_slot` and the others stay.
   Update §2.5 of this plan to match.
2. **Ledger.** `docs/gpui-test-ledger.md`, section `styles/tokens.test.ts`
   (rows ~135–139): four rows credit `tokens_match_tokens_css` and are
   marked done. Repoint each to the test that now covers it, or mark it
   `dropped: <reason>` (for example "dark hooks define identical values":
   there is one dark set, `tokens::DARK`, and no CSS hooks).
3. **Stale comments in ui-implementer files** (comments only):
   `theme/tokens.rs` lines 1–4 ("Rust transcription of …tokens.css", the
   test that "cannot drift"), line 34 ("every colour token of
   `tokens.css`") and line 53 ("hold it to `tokens.css`");
   `theme/mod.rs` line 1 (`styles/tokens.css`) and ~151 ("1rem as in
   tokens.css"); `widgets/mod.rs` line 1 ("transcribed from the React
   components and `controls.css`": fine as history if past tense);
   `widgets/icon.rs` ~57 ("as in `icons.tsx`"); `app/view/sidebar.rs` ~187
   ("as they do in the Tauri app"). `tokens.rs` is now the normative source
   (`CLAUDE.md` says so). `assets.rs` (lines 1, 17, 45) cites `icons.tsx`
   too. Under the layout plan's ownership it is the ui-implementer's
   (`crates/fm-ui/src/assets.rs`), so it belongs here.
4. **`DESIGN.md` and `PRODUCT.md`.** Apply §10 above. Known stale lines:
   `DESIGN.md` ~70–71 (header: "from `apps/desktop/src/styles/`", "normative
   source is `…tokens.css`"), ~261 (`src/app/icons.tsx`), ~401 ("take every
   color from `tokens.css`"); `PRODUCT.md` ~14–15 (Tauri v2, React page,
   WebView2) and ~80–83 (webview, CSP, `apps/desktop/src/lib/`). After the
   edit, `grep -niE "tokens\.css|tauri|react|webview|icons\.tsx|apps/desktop" DESIGN.md PRODUCT.md`
   returns only lines that state history. `design_md_matches_tokens` must
   stay green (the front matter is its input).

Acceptance the planner needs: `cargo test -p fm-ui theme::` green
with no test that can pass vacuously; fmt and clippy pedantic clean; the
ledger has no row naming a test that does not exist.

### 10.2 Answer to §10.1 (ui-designer, 2026-12-02)

- **U15** ([`U15-theme-after-cutover.md`](../archive/tasks/gpui-migration/U15-theme-after-cutover.md))
  covers findings 1–3 with the layout's paths and runs after L3. Settled:
  - the checks on `tokens.rs` are a `#[cfg(test)] mod tests` inside
    `tokens.rs` (`scales_strictly_increase`, `alphas_are_fractions`,
    `fonts_are_the_system_fonts`), as the planner suggested, minus the
    shadow alpha: `shadow_overlay_alpha` is removed instead (V13);
  - `design_md_matches_tokens` covers the five typography groups (size,
    line height, families), with two negative tests;
  - ledger: "dark hooks define identical values" and "%s defines the
    overlay shadow" become `dropped`; "--scrim" and "type-size tokens"
    are repointed to the new tests (U15 has the exact rows);
  - the comment sweep is wider than §10.1's list (`input.rs`, `button.rs`,
    `text.rs`, `dialog.rs` and the Tar Packager's `errors.rs` also cite
    `controls.css` or `base.css`); U15's table lists every hit.
- **D1, `DESIGN.md` and `PRODUCT.md`: edited by the ui-designer, not by an
  implementer.** They are the `impeccable` context files and design prose
  (§10 above: header, Landed/Planned tags, component names, Do's and
  Don'ts, the Platform and Capabilities sections), written with
  `/impeccable document`; dictating them through a task plan would be
  writing them twice. They are **not** edited in the 2026-12-02 planning
  run, which was limited to `docs/plans/`, and because they must name
  `crates/fm-ui` paths that exist only after L2/L3. **Order: L3 → D1 →
  U15** (U15's test reads the front matter D1 writes). D1 changes the front
  matter only in `typography`:
  - `title`: `fontFamily "Segoe UI"`, `1.25rem`, weight **700** (was 600;
    `h1` is bold in the code and was in the Tauri app's CSS), line height
    **1.4** (was 1.25; the code and the old CSS use 1.4);
  - new `heading` (`h2`): `"Segoe UI"`, `1rem`, 600, 1.4;
  - `body`: `"Segoe UI"`, `0.875rem`, 400, 1.4;
  - new `small`: `"Segoe UI"`, `0.8125rem`, 400, 1.4;
  - `mono`: `"Cascadia Mono, Consolas"`, `0.875rem`, 400, 1.4;
  - the CSS fallbacks (`system-ui, sans-serif`, `monospace`) go: the app
    names exactly these families (D28).

  D1 also applies §10's prose list, describes Elevation per V13, and runs
  `cargo test -p fm-ui theme::design_md_matches_tokens` before committing
  so the existing checks stay green. Done when
  `grep -niE "tokens\.css|tauri|react|webview|icons\.tsx|apps/desktop" DESIGN.md PRODUCT.md`
  returns only history lines.

## 11. Open questions

None that block. The vetoable decisions are in §9. Two gaps from the
tooltip reviews (2026-12-04), Q17 (the shell tests build three probe
states, so U18 never covers the Database Manager's sidebar item) and Q18
(`probe::a11y_label` sees no `FmButton`, so icon-only buttons' accessible
names cannot be asserted from drawn elements), were answered by the user
on 2026-12-04, "Fix both (Recommended)"
([`gpui-migration.md`](gpui-migration.md) D31): backend M28, then U21
(§12.8), in one PR.

- **Q1 Live announcements are possible after all (2026-12-02; not
  blocking, V2 stands until the human says otherwise).** V2 was recorded
  as *assumed*, and D15 dropped screen-reader work. A check of the pinned
  crates shows the limit is the decision, not GPUI: gpui-pre 0.3.12 builds
  an AccessKit tree every frame (`accesskit` 0.24, `accesskit_windows`
  0.34), and `accesskit_windows` raises `UIA_LiveRegionChangedEvent` for a
  node whose `live` is not `Off` when it is added or its name changes. GPUI
  has no `.live()` builder, but an element with an id and a role can set it
  through `.a11y_synthetic_children(|b| b.parent_node().set_live(Live::Polite))`,
  with the text as its `aria_label`. A repeat of the same text (the React
  announcer's clear-then-set race) needs a new node: key the element's id
  by the model's `announcement_generation()`. The models already expose
  `announcement()` and `announcement_generation()` (Pipeline, Schedule,
  Database Manager, Tar Packager; developer mode's two strings are
  constants in `app/text.rs`, read on the `DevMode` change), so a
  shell announcer would be a UI task with no backend request, plus a
  Narrator check on Windows by hand (the test platform builds no live
  tree). **Question for the human:** keep V2 (no announcements; the
  `useAnnouncer` ledger rows stay dropped), or reverse it after the
  cutover with a shell live region? If V2 stays, the backend planner may
  want the unread `announcement*` methods removed in M9.

## 12. Explanatory tooltips, whole app (2026-12-04, ui-designer)

Status: **approved** (2026-12-04, the user, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the ui-designer.

### 12.1 The request and the answers

The human, 2026-12-04, in their words: "I want the ability to add tooltips
to fields in the toml. Also add tooltips to the buttons to explain them".
Two questions were answered by the human, by direct answer:

1. **Field tooltips → "Tooltip on the label (Recommended)".** A field
   entry in `dbmanager.toml` can set, for example,
   `tooltip = "Pages in the print edition"`. Hovering the field's label,
   or focusing its editor, shows the text. Labels with help get a subtle
   dotted underline so users know to hover. Nothing else changes on
   screen.
2. **Which buttons → "Whole app".** Every button in every tool (Pipeline,
   Tar Packager, Schedule Creator, Database Manager) and the app chrome
   gets an explanatory tooltip.

Where each part lives:

- **This section** is the home of the cross-cutting design: the voice, how
  a tooltip is composed, disabled reasons, length, the shared widget
  changes, the field-help widgets in fm-ui, the test, and the inventory and
  copy for the shell, the Schedule Creator and the Tar Packager. Tasks
  gpui-migration U17–U20.
- **[`dbmanager-ui.md`](dbmanager-ui.md) §14**: the field help (config key,
  label, focus), the Database Manager's button inventory and its backend
  requests. Tasks dbmanager U18–U20.
- **[`pipeline-dbcheck-ui.md`](pipeline-dbcheck-ui.md) §11**: the
  Pipeline's button inventory and copy. Task pipeline-dbcheck U4.

### 12.2 Design brief (`/impeccable shape`, no answer round)

`shape` ran on 2026-12-04 inside the established world (`DESIGN.md`, "The
Packing List"); no human answer round was possible from the ui-designer
run, so the human's two answers above are the discovery, and the
assumptions are marked.

- **Job and audience.** Operate mode. The people who rebuild packages and
  keep the database correct, many short visits a day (`PRODUCT.md`). They
  know their data; they do not always know what a button will do to it
  (Reload: the config too? Discard: links too? Create archive: does it
  replace?). The config maintainer knows what a field means; the person
  editing it does not.
- **Outcome.** Hovering any button says, in one line, what will happen and
  anything irreversible about it; a disabled button says why. A field
  whose config entry has a `tooltip` explains itself on demand, by mouse
  (hover the label) or keyboard (focus its editor), without new Tab stops
  and without making the sheet taller.
- **Direction.** Extend the world, change nothing at rest. No new tokens.
  Tooltips are gpui-component's tooltip (its popover fill, border, radius
  and fixed shadow, which `DESIGN.md` already accepts for floating
  surfaces). The only new mark at rest is a 1 px dashed `text_muted`
  underline under a field label that has help: quieter than the reference
  link's solid underline, so the two never read alike. (GPUI draws dashed,
  not dotted borders; dashed is the closest it has. *Assumed acceptable.*)
- **Scope.** Every `FmButton` drawn by the app (including menu-button
  triggers, disclosure toggles, the shortcuts help button, banner actions
  and dismisses, dialog buttons) and the sidebar's tool items. **Not
  buttons, unchanged:** list and table rows, checklist rows, menu items
  (they keep their path tooltips), checkboxes, selects, inputs.
- **Anti-goals.** No tooltip that repeats its label ("Save" → "Save"). No
  tooltip that is the only place a reason is given where the reason is
  already shown as text today (it stays shown). No delay or animation of
  our own; no keyboard shortcut to show a tooltip.

### 12.3 The voice and the composition (binding on every tool)

- **What happens, not what it is.** An imperative phrase that starts with
  the verb the user would use, then the consequence that matters: "Write
  the archive and verify it before replacing anything". Plain, short,
  exact (`PRODUCT.md`). No final period on a one-part tooltip (today's
  "Shortcut: Ctrl+O" style).
- **Length.** The explanatory part is at most **60 characters** in its
  copy constant (a formatted one: at most 60 not counting the inserted
  data). A reason is at most 60. GPUI cannot wrap a button's tooltip (the
  button's `Tooltip` is built inside gpui-component with no width), so a
  long line runs wide: worst case explanation + reason + shortcut stays
  under about 130 characters, which fits the 800 px minimum window at the
  tooltip's 14 px. The backend tests the limits (§12.7).
- **Composed by one function** (backend, `fm_ui::text::button_tooltip`):
  `what`, then the `reason` (only while the button is disabled or busy),
  then "Shortcut: {keys}", joined as sentences with ". ". A part that
  already ends in ".", "…", "?" or "!" is not given a second mark (". " is
  then just " "), and the whole line has no final period of its own. So:
  - enabled: "Read the manifest again from disk. Shortcut: F5 or Ctrl+R";
  - disabled: "Write the archive and verify it before replacing anything.
    A build is running. Shortcut: Ctrl+Enter";
  - no shortcut, disabled: "Choose where the archive is written. Open a
    manifest first".
  `fm_ui::text::shortcut_tooltip` keeps its two forms and gains the same
  "no double period" rule; `FmButton` uses `button_tooltip`.
- **Disabled buttons say why.** Every button that can be disabled passes
  its reason. The reason is the copy the tool already has where one exists
  (`REASON_*`, `run_reason`, `apply_reason`, `build_reason`, the save
  bar's `blocked`); new reasons are listed per tool. gpui-component shows a
  button's tooltip on hover also while it is disabled (its tooltip is
  attached whatever the state; checked in gpui-component 0.10.0
  `button.rs`), so this works without a wrapper. A disabled button takes
  no focus; the reasons that matter most stay visible as text beside the
  control, as today.
- **Busy buttons.** The label already says what runs ("Saving…"). A busy
  button's tooltip is its explanation plus, where the tool has one, the
  busy reason.
- **Icon-only buttons.** Unchanged rule: the tooltip is the only visible
  name, and it now explains ("Hide this message"); the accessible name
  stays the short label ("Dismiss").
- **Tooltips that carry data** (a recent file's path, "Back to Genres",
  "Open Ann in Authors") keep their data; the data is the explanation.
- **Keyboard.** Button tooltips show on hover only (gpui-component has no
  focus tooltip). That is unchanged by this work and accepted: every
  button keeps its visible label (or, icon-only, its accessible name), the
  shortcut is also listed in each tool's shortcuts help, and the reasons
  that block work are visible text. Field help is the one place where
  focus shows the text (dbmanager-ui §14), because there the text exists
  nowhere else.

### 12.4 Shared widgets (fm-ui; task gpui-migration U17)

Built on what exists; gpui-component supplies the tooltip itself.

| Component | File | Change | States |
| --- | --- | --- | --- |
| `FmButton` | `widgets/button.rs` | `.reason(Option<text>)`: shown in the tooltip only while disabled or busy. `tooltip_text()` composes with `fm_ui::text::button_tooltip`. Its element is wrapped in `probe::record_control(element, id, tooltip_text)`, M14's wrapper that records at prepaint (test and `test-support` builds; a pass-through in release), so a frame's buttons can be listed with their tooltips whether or not they are tagged. `into_button` does not record: a popover trigger cannot take a wrapper, so `MenuButton`, `ShortcutsHelp` and the dbmanager reference picker wrap their whole element instead | enabled / disabled with reason / busy / icon-only |
| `MenuButton` | `widgets/menu_button.rs` | `.reason(..)` passed to its trigger; tooltip and shortcut as today | closed / open / disabled with reason |
| `Disclosure` | `widgets/disclosure.rs` | `.tooltip_what(what)`: the toggle's tooltip is `fm_ui::text::disclosure_tooltip(open, what)` ("Show the technical detail" / "Hide the technical detail"); `.tag(name)` on the `Disclosure` that tags the toggle through `FmButton::tag` (records the tooltip; replaces the blanket `Tag::tag` use) | closed / open |
| `Banner` | `widgets/banner.rs` | Dismiss: icon-only, accessible name "Dismiss", tooltip `fm_ui::text::DISMISS_TOOLTIP`; its Details toggle `.tooltip_what(fm_ui::text::DETAILS_WHAT)` | with / without action, details, dismiss |
| `ShortcutsHelp` | `widgets/shortcuts_help.rs` | the trigger's tooltip `fm_ui::text::SHORTCUTS_TOOLTIP` | closed / open |
| Confirm dialog | `widgets/dialog.rs` | `ConfirmSpec::confirm_tooltip(text)` and `::cancel_tooltip(text)` (builders; `ConfirmButton`'s fields do not change, so no caller breaks); Cancel defaults to `fm_ui::text::CANCEL_TOOLTIP`; the confirm button has no tooltip until its caller sets one (the tool tests catch a missing one) | confirm / single-button / busy |
| **Help tooltip** (new) | `widgets/help.rs` | `help_tooltip(text)`: a tooltip builder (gpui-component `Tooltip::element`) whose text wraps at **360 px** (`HELP_MAX_WIDTH`, a named constant) when its single-line width is wider, measured with the window's text system; shorter text keeps its natural width. Line breaks in the text are kept | short / wrapped / multi-line |
| **Focus tip** (new) | `widgets/help.rs` | `FocusTip::new(text)`: the same box as the help tooltip, drawn as a non-modal floating element (`deferred(anchored())`) whose bottom-left sits on the anchor's top-left (the field label), flipping below when there is no room and snapped to the window; no focus, no pointer events, no delay, no animation | shown / flipped |

The help tooltip and the focus tip look exactly like gpui-component's
tooltip (its popover fill, `border`, radius, `text_sm`), so a field's
help reads the same whether it came by hover or by focus.

**`DESIGN.md` is owed** by U17 (the ui-implementer, when the widgets
land): Buttons gain the reason rule and the composition; the Disclosure,
Banner and dialog entries gain their tooltips; a new "Help text" entry
describes the dashed label underline, the help tooltip and the focus tip
(the underline itself is drawn by dbmanager U18, but it is a system rule:
"a dashed `text_muted` underline marks a label with help; a solid
underline marks a link"). `theme::design_md_matches_tokens` must stay
green (no token changes).

### 12.5 The test (every task)

Each tool's view tests gain one test per state the tool can show (the
fixtures already drive them): draw the frame, read
`fm_ui::probe::controls()` (backend request, §12.7), and assert that every
control drawn has a non-empty tooltip ("no control lacks a tooltip"); then assert the exact tooltip of a
few named ones through `fm_ui::probe::tooltip(tag)` (an enabled one with
a shortcut, a disabled one with its reason, an icon-only one). New
buttons added later are caught automatically, because the record is made
by `FmButton` itself, not by the tag.

**General rule (amended 2026-12-04, planner, after the U20 review; binds
every tooltip task of every tool).** The every-control check is "no control
lacks a tooltip". Assert that `controls()` is non-empty only for a state
that draws buttons; a state that draws none (a tool's Loading state, for
one) checks only that no control lacks a tooltip, since asserting
non-empty there would fail on a correct view.

**Tar Packager, decided 2026-12-04 (planner).** Row Browse and Clear
(`tarpack-browse-{row}`, `tarpack-clear-{row}`) are disabled while a build
runs and carry `REASON_BUILDING` then (the §12.6 table said "—", against
§12.3). Known gap, accepted: while the overwrite confirmation is open,
`tarpack-build` is disabled with no reason (the model is locked, but
`build_reason(session)` sees a buildable session); the modal covers the
button, so nobody can hover it, and its `what` is still drawn. Not fixed.

### 12.6 Inventory and copy: shell, Schedule Creator, Tar Packager

"Today" is the tooltip drawn now (`—` = none, "Shortcut: …" = only the
shortcut). Copy names are proposals for the backend; the wording is the
design.

**Shell** (`app/view/`; copy in `app/text.rs` unless noted)

| Control (tag) | Label | Today | Proposed tooltip | Reason when disabled |
| --- | --- | --- | --- | --- |
| Sidebar item (`tool-nav-pipeline`) | Pipeline | — | "Run the five steps over one folder's subfolders" (`pipeline::text::NAV_TOOLTIP`) | — |
| Sidebar item (`tool-nav-tarpack`) | Tar Packager | — | "Build a Linux tar archive from a TOML manifest" (`tarpack::text::NAV_TOOLTIP`) | — |
| Sidebar item (`tool-nav-schedule`) | Schedule Creator | — | "Add a schedule from a text file to an XML file" (`schedule::text::NAV_TOOLTIP`) | — |
| Sidebar item (`tool-nav-dbmanager`) | Database Manager | — | "View and edit the objects in a SQLite database" (`dbmanager::text::NAV_TOOLTIP`) | — |
| Shell notice Dismiss | (icon) | "Dismiss" | `fm_ui::text::DISMISS_TOOLTIP` "Hide this message" | — |
| Close prompt: Keep editing | Keep editing | — | `CLOSE_KEEP_TOOLTIP` "Go back to FileManager with your changes kept" | — |
| Close prompt: Close without saving | Close without saving | — | `CLOSE_DISCARD_TOOLTIP` "Close FileManager and lose the unsaved changes" | — |

The sidebar's tooltip reaches the view through a new
`ToolSlot::summary: &'static str` filled from each tool's
`text::NAV_TOOLTIP` (registry change, backend).

**Shared (fm_ui::text)**

| Constant | Text |
| --- | --- |
| `DISMISS_TOOLTIP` | "Hide this message" |
| `DETAILS_WHAT` | "the technical detail" |
| `SHORTCUTS_TOOLTIP` | "List this tool's keyboard shortcuts" |
| `CANCEL_TOOLTIP` | "Close without changing anything" |
| `disclosure_tooltip(open, what)` | "Show {what}" / "Hide {what}" |

**Schedule Creator** (`tools/schedule/view/`; copy in `schedule/text.rs`)

| Control (tag) | Label | Today | Proposed tooltip | Reason when disabled |
| --- | --- | --- | --- | --- |
| `schedule-text-browse` | Browse… | "Browse for the schedule file" | `TEXT_BROWSE_TOOLTIP` "Choose the schedule text file to read" | while applying: `REASON_APPLYING` |
| `schedule-xml-browse` | Browse… | "Browse for the XML file" | `XML_BROWSE_TOOLTIP` "Choose the XML file the schedule is added to" | while applying: `REASON_APPLYING` |
| `schedule-apply` | Add to XML… / Adding… | — | `ADD_TOOLTIP` "Add the schedule to the XML file, after a backup" | `apply_reason` (`REASON_NO_TEXT`, `REASON_NO_XML`, `REASON_FIX_PATHS`); busy: `REASON_APPLYING` |
| `schedule-retry` | Try again | — | `RETRY_TOOLTIP` "Load the Schedule Creator again" | — |
| Result and error banner Dismiss | (icon) | "Dismiss" | shared | — |
| Error banner Details | Details | — | shared (`DETAILS_WHAT`) | — |
| Confirm: Update | Update | — | `CONFIRM_TOOLTIP` "Back up the XML file, then add the schedule to it" | busy: none |
| Confirm: Cancel | Cancel | — | `CONFIRM_CANCEL_TOOLTIP` "Close without changing the XML file" | — |

The two `*_BROWSE_LABEL` constants stay as the accessible names; the
tooltips become the new constants.

**Tar Packager** (`tools/tarpack/view/`; copy in `tarpack/text.rs`)

| Control (tag) | Label | Today | Proposed tooltip | Reason when disabled |
| --- | --- | --- | --- | --- |
| `tarpack-open` (empty, primary) | Open manifest… | Shortcut: Ctrl+O | `OPEN_TOOLTIP` "Choose a manifest TOML file to open" + Ctrl+O | — |
| `tarpack-create-example` | Create from example… | — | `CREATE_EXAMPLE_TOOLTIP` "Save the example manifest as a new file and open it" | — |
| `tarpack-open` (header) | Open… | Shortcut: Ctrl+O | `OPEN_TOOLTIP` + Ctrl+O | — |
| `tarpack-recent` | Recent | — | `RECENT_TOOLTIP` "Open a manifest you used recently" | — |
| `tarpack-reload` | Reload | Shortcut: F5 or Ctrl+R | `RELOAD_TOOLTIP` "Read the manifest again from disk" + keys | — |
| `tarpack-edit` (dev) | Edit in editor | Shortcut: Ctrl+E | `EDIT_TOOLTIP` "Open the manifest in your default editor" + Ctrl+E | — |
| `tarpack-errors-edit` (dev) | Edit in editor | — | `EDIT_TOOLTIP` + Ctrl+E (same action, same key) | — |
| `tarpack-shortcuts` | Keyboard shortcuts | — | shared | — |
| `tarpack-errors-toggle` | Show errors / Hide errors | — | `errors_toggle_tooltip(expanded)` "Show the manifest's errors" / "Hide the list of errors" | — |
| `tarpack-warnings` (disclosure) | n warnings | — | `disclosure_tooltip(open, WARNINGS_WHAT)`, `WARNINGS_WHAT` "the manifest's warnings" | — |
| `tarpack-show-errors` | Show errors | Shortcut: F8 | `SHOW_ERRORS_TOOLTIP` "Go to the manifest's errors" + F8 | building: `REASON_BUILDING` |
| `tarpack-choose-output` | Choose… | — | `CHOOSE_OUTPUT_TOOLTIP` "Choose where the archive is written" | no manifest: `REASON_NO_MANIFEST`; building: `REASON_BUILDING` |
| `tarpack-build` (primary) | Create archive | Shortcut: Ctrl+Enter | `BUILD_TOOLTIP` "Write the archive and verify it before replacing anything" + Ctrl+Enter | `build_reason(session)`; busy: `REASON_BUILDING` |
| `tarpack-browse-{row}` | Browse… | "Browse… for {source}. Shortcut: Enter" | `browse_tip(source)` reworded "Choose the Windows file for {source}" + Enter | building: `REASON_BUILDING` |
| `tarpack-clear-{row}` | Clear | "Forget this file (nothing is deleted). Shortcut: Delete" | unchanged (`CLEAR_TIP` already explains) | building: `REASON_BUILDING` |
| `tarpack-changed-reload` (banner) | Reload | — | `CHANGED_RELOAD_TOOLTIP` "Read the changed manifest from disk" | — |
| `tarpack-drop-dismiss` (icon) | Dismiss drop result | "Dismiss" | `DROP_DISMISS_TOOLTIP` "Hide this drop result" (accessible name unchanged) | — |
| `tarpack-drop-paths` (disclosure) | Full paths | — | `disclosure_tooltip(open, FULL_PATHS_WHAT)`, "the dropped items' full paths" | — |
| `tarpack-result-dismiss` (icon) | Dismiss result | "Dismiss result" | `RESULT_DISMISS_TOOLTIP` "Hide this build result" (accessible name `RESULT_DISMISS`) | — |
| `tarpack-copy-sha` | Copy | — | `COPY_SHA256_TOOLTIP` "Copy the SHA-256 to the clipboard" | — |
| `tarpack-copy-command` | Copy | — | `COPY_COMMAND_TOOLTIP` "Copy the extraction command to the clipboard" | — |
| `tarpack-copy-report` | Copy report | — | `COPY_REPORT_TOOLTIP` "Copy the build report to the clipboard" | — |
| `tarpack-reveal` | Show in folder | — | `REVEAL_TOOLTIP` "Show the archive in File Explorer" | — |
| `tarpack-build-details` (disclosure) | Details | — | `disclosure_tooltip(open, DETAILS_WHAT)` | — |
| `tarpack-build-warnings` (disclosure) | n warnings | — | `disclosure_tooltip(open, BUILD_WARNINGS_WHAT)`, "the build's warnings" | — |
| Error banner Dismiss / Details | — | "Dismiss" / — | shared | — |
| Overwrite confirm: Replace | Replace | — | `OVERWRITE_TOOLTIP` "Replace the existing file with the new archive" | — |
| Overwrite confirm: Cancel | Cancel | — | `OVERWRITE_CANCEL_TOOLTIP` "Close without writing the archive" | — |


### 12.7 Requests to the planner (backend; for gpui-migration M14, proposed)

Grouped per file. Copy limits: every new explanatory constant ≤ 60
characters (formatted ones: their fixed text), every new reason ≤ 60; one
test per `text.rs` that asserts it.

1. **`crates/fm-ui/src/text.rs`**: `button_tooltip(what: Option<&str>,
   reason: Option<&str>, keys: Option<&str>) -> Option<String>` (§12.3,
   with tests for the punctuation rule and every combination);
   `shortcut_tooltip` keeps its forms and never doubles a period;
   `disclosure_tooltip(open: bool, what: &str) -> String`;
   `DISMISS_TOOLTIP`, `DETAILS_WHAT`, `SHORTCUTS_TOOLTIP`,
   `CANCEL_TOOLTIP` (§12.6).
2. **`crates/fm-ui/src/probe.rs`**: `controls() -> Vec<Control>`
   (`Control { id: String, tooltip: Option<String> }`) and a way to record
   a control, test and `test-support` builds only, under the latest-frame
   rule of tags; tests. **Amended 2026-12-04 to match M14's probe API:**
   M14 adds `record_control(element, id, tooltip) -> Recorded<E::Element>`
   (release: the element unchanged), a wrapper element that records at
   prepaint like `tag_with_tooltip`, instead of the `record_control(id,
   tooltip)` call proposed here: views render during layout, before the
   Shell's `begin_frame` in prepaint, so a call made at render time would
   carry the previous frame's stamp and never show up in `controls()`.
   U17, U18 and dbmanager U20 are amended to match.
3. **`crates/filemanager/src/app/text.rs`**: `CLOSE_KEEP_TOOLTIP`,
   `CLOSE_DISCARD_TOOLTIP`.
4. **`crates/filemanager/src/tools/mod.rs`** and each tool's `mod.rs`:
   `ToolSlot::summary: &'static str`, from each tool's
   `text::NAV_TOOLTIP` (the four constants are in §12.6; dbmanager's and
   pipeline's land with their own copy milestones, or here if the planner
   prefers one change).
5. **`crates/filemanager/src/tools/schedule/text.rs`**: the §12.6
   Schedule Creator constants.
6. **`crates/filemanager/src/tools/tarpack/text.rs`**: the §12.6 Tar
   Packager constants; `browse_tip` reworded; `errors_toggle_tooltip`.
7. **Docs**: `docs/manual/user-manual.md` only if it quotes a changed
   tooltip (none known; the reviewer checks).

The Pipeline's copy is pipeline-dbcheck-ui §11; the Database Manager's
(including the config key) is dbmanager-ui §14.6.

### 12.8 UI tasks (gpui-migration)

| # | Task plan | Goal | Depends on |
|---|---|---|---|
| U17 | [`U17-tooltip-widgets.md`](../tasks/gpui-migration/U17-tooltip-widgets.md) | **Approved (2026-12-04); landed (df28dda).** fm-ui: `FmButton::reason` and the composed tooltip, control recording, `MenuButton::reason`, `Disclosure::{tooltip_what, tag}`, banner and help-button tooltips, dialog tooltips, the help tooltip and focus tip; `DESIGN.md` | M14 (items 1–2) |
| U18 | [`U18-shell-tooltips.md`](../tasks/gpui-migration/U18-shell-tooltips.md) | **Approved (2026-12-04); landed (ce61b94).** Sidebar item and close-prompt tooltips | U17, M14 (items 2–4) |
| U19 | [`U19-schedule-tooltips.md`](../tasks/gpui-migration/U19-schedule-tooltips.md) | **Approved (2026-12-04); landed (0f26b5b).** Every Schedule Creator button | U17, M14 (item 5) |
| U20 | [`U20-tarpack-tooltips.md`](../tasks/gpui-migration/U20-tarpack-tooltips.md) | **Approved (2026-12-04); landed (41eae82).** Every Tar Packager button | U17, M14 (item 6) |
| U21 | [`U21-button-names-and-four-tools.md`](../tasks/gpui-migration/U21-button-names-and-four-tools.md) | **Approved (2026-12-04); landed (d0b1a13).** Proposed 2026-12-04 (written by the planner at the orchestrator's request; no design decision, no visual change; D31). `FmButton::tag` and its render pass `name()` to the probe (`tag_named`, `record_named_control`); tests: the sidebar tooltip test covers all four tools, the navigation tests M28 broke are fixed for four tools, the Database Manager pager's and the Tar Packager's Dismiss accessible names asserted from drawn elements | M28; **runs right after M28, same PR** |

U18, U19 and U20 touch disjoint files and can run in parallel after U17,
beside pipeline-dbcheck U4 and dbmanager U18–U20.

### 12.9 What the screenshot critique must verify (layout L6, or dbmanager U14's owed run)

The harness captures no hover state, so tooltips appear in no manual image
and the images do not change, except the dashed underline under Database
Manager labels that have help once the example config carries a `tooltip`
(dbmanager-ui §14.8). L6's `critique` checks that underline only. A
by-hand Windows check (added to `docs/dbmanager-e2e.md` by the backend,
dbmanager M23) hovers one button per tool, one disabled button, and one
field label, and confirms the tooltip fits the 800×560 window.
