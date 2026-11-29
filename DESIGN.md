---
name: FileManager
description: A quiet, dense Windows desktop utility whose tools show exactly what they will write before they write it.
colors:
  bg: "#f7f7f8"
  surface: "#ffffff"
  surface-sunken: "#eef0f2"
  border: "#d9dce1"
  text: "#1b1d21"
  text-muted: "#5b616b"
  accent: "#2457c5"
  accent-text: "#ffffff"
  ok: "#1d7a46"
  warn: "#8a5a00"
  danger: "#b3261e"
  focus-ring: "#2457c5"
  bg-dark: "#16171a"
  surface-dark: "#1e2024"
  surface-sunken-dark: "#121316"
  border-dark: "#33363d"
  text-dark: "#e8e9ec"
  text-muted-dark: "#a3a8b1"
  accent-dark: "#7aa2ff"
  accent-text-dark: "#0d1530"
  ok-dark: "#5fd08f"
  warn-dark: "#f2c14e"
  danger-dark: "#ff8a80"
  focus-ring-dark: "#7aa2ff"
typography:
  title:
    fontFamily: "Segoe UI, system-ui, sans-serif"
    fontSize: "1.25rem"
    fontWeight: 600
    lineHeight: 1.25
  body:
    fontFamily: "Segoe UI, system-ui, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.4
  mono:
    fontFamily: "Cascadia Mono, Consolas, monospace"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.4
rounded:
  md: "6px"
spacing:
  "1": "4px"
  "2": "8px"
  "3": "12px"
  "4": "16px"
  "5": "24px"
  "6": "32px"
components:
  tool-nav-item:
    backgroundColor: "transparent"
    textColor: "{colors.text}"
    rounded: "{rounded.md}"
    padding: "8px 12px"
  tool-nav-item-current:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.md}"
    padding: "8px 12px"
---

# Design System: FileManager

Generated 2026-09-29 by the `impeccable` document flow, in scan mode, from
`apps/desktop/src/styles/` as landed in U1. The normative source is
`apps/desktop/src/styles/tokens.css`; this file describes it and must change
with it. Sections marked **Landed** describe code. Sections marked
**Planned (U*n*)** describe vocabulary that the approved UI plan adds in a
later task; they are rules for that task, not yet code.

## Overview

**Creative North Star: "The Packing List"**

The interface is a checked packing list for a crate that is about to ship.
Each line says what goes in, where it will land, and whether it is ready. The
system is quiet so that the list can be loud: neutral surfaces, one blue
accent for the action and the current place, and status colors reserved for
status. It is dense by design, because the user comes back many times a day
and wants the whole picture in one viewport.

Depth comes from tone, not shadow. The sidebar sits one step darker than the
content, panels are separated by 1 px borders, and nothing floats unless it
has to: the confirmation dialog, menus and popovers, and the drop overlay.

**Key Characteristics:**

- A restrained palette: neutrals, one accent, and three status hues.
- System UI type (Segoe UI), with Cascadia Mono for data: paths, modes,
  hashes, and commands.
- A fixed rem scale, with no fluid type.
- Flat, tonal layering, with 1 px borders and a 6 px radius.
- The theme follows the system: light and dark are both first-class.

## Colors

A cool neutral ground with a single working blue. Color means something here,
or it is absent.

### Primary

- **Working Blue** (`#2457c5` light / `#7aa2ff` dark): the primary action
  (**Create archive**), the current tool marker, the focus ring, and the drop
  overlay's border. Never decoration.

### Neutral

- **Paper Grey** (`--bg` `#f7f7f8` / `#16171a`): the window ground.
- **Sheet White** (`--surface` `#ffffff` / `#1e2024`): content panels, table,
  and build bar.
- **Tray Grey** (`--surface-sunken` `#eef0f2` / `#121316`): the sidebar, code
  and command blocks, and the CRLF → LF marker. It is the second neutral layer.
- **Rule Grey** (`--border` `#d9dce1` / `#33363d`): 1 px dividers and control
  outlines.
- **Ink** (`--text` `#1b1d21` / `#e8e9ec`) and **Pencil** (`--text-muted`
  `#5b616b` / `#a3a8b1`): body text and secondary text. Both pass AA on all
  three surfaces (asserted by `tokens.test.ts`).

### Status

- **Ready Green** (`--ok` `#1d7a46` / `#5fd08f`), **Caution Amber** (`--warn`
  `#8a5a00` / `#f2c14e`), and **Stop Red** (`--danger` `#b3261e` / `#ff8a80`).
  Each passes AA on `--surface`. They are always paired with an icon and a
  word.

### Named Rules

**The Status Is Earned Rule.** `--ok`, `--warn`, and `--danger` appear only
on status: row status, banners, and results. They never appear on
decoration, headings, or hover.

**The One Blue Rule.** The accent marks one primary action per region, the
current place, and focus. A second blue button in the same region means one
of them is not primary.

**Planned (dbmanager U1): the one exception to the Status Is Earned Rule.**
`--danger` also marks the **danger button** (below), used only for an action
that destroys data or discards the user's work (Delete, Discard changes in
the leave dialog), and inline field issues. Both always carry words. Form
checkboxes take `accent-color: var(--accent)`: a checked box is a state,
like focus.

## Typography

**Body Font:** Segoe UI (with `system-ui`, then `sans-serif`)
**Mono Font:** Cascadia Mono (with Consolas, then `monospace`)

**Character:** the platform's own voice, so the tool feels native to Windows,
plus a coding mono for anything the user might paste into a terminal.

### Hierarchy

- **Title** (600, 1.25rem): the view heading, for example the manifest name.
- **Body** (400, 0.875rem, line-height 1.4): everything else. Set on `body`.
- **Mono** (400, 0.875rem): paths, modes, hashes, and commands. Monospace is
  for data, never a "technical" costume.

**Landed (U2).** Four size tokens fix the scale, so no component invents a
size: `--font-size-sm` 0.8125rem, `--font-size-md` 0.875rem (body),
`--font-size-lg` 1rem, and `--font-size-xl` 1.25rem (title). Counts, sizes,
percentages, and octal modes use `font-variant-numeric: tabular-nums`.

### Named Rules

**The rem Rule.** Sizes are in rem so that the 200% text setting scales
everything. There is no `clamp()` and no viewport-based type.

## Layout

A fixed two-column desktop frame. A 12rem sidebar (capped at 40% of the
window) sits beside a main area that fills the rest and gives the active
tool's view its full height. Each view owns its own scrolling. The Tar
Packager view stacks, from top to bottom: the header, the banners, the
error region, the entry table (the only region that grows), and a sticky build bar
(static, not sticky, in a view under 30rem tall, where it would cover most of it). The
minimum window is 800×560. At that size, and at 200% text, nothing scrolls
horizontally at page level; toolbars wrap onto a second line.

Spacing follows the `--space-1…6` scale (4, 8, 12, 16, 24, 32 px): tight
inside groups, with a wider gap between them. The view is padded
`--space-4 --space-5`.

**Planned (dbmanager U3): the Database Manager's panes.** Pickable (lookup)
tables are not listed. Their objects open read-only, with a **Lookup table**
tag. The tool's
workspace is an inline-size container:

| Workspace width | Panes |
| --- | --- |
| ≥ 68rem | Tables (12rem) · Objects (18rem) · Sheet |
| 46–68rem | two: Navigator (18rem, with the table picker as a disclosure) · Sheet |
| < 46rem | one pane per place |

- The panes are `--surface`, separated by 1 px `--border` rules, and each
  scrolls on its own. Under 34rem tall the view scrolls as a whole.
- The object sheet's property layout is label | value at ≥ 36rem sheet
  width, else stacked.
- A sticky save bar sits at the foot of the sheet, as the build bar does in
  the Tar Packager.

## Elevation & Depth

Flat. Depth is tonal: `--surface-sunken` is below and `--surface` is above,
separated by 1 px `--border`. No component has a shadow at rest. Only
surfaces that float over content have one: the **Recent** menu (landed, U2),
the confirmation dialog (landed, U5, `ConfirmDialog`), and the shortcuts popover (landed,
U6, `ShortcutsHelp`). **Planned (dbmanager):** the shared `MenuButton` list and `ShortcutsHelp`
popover (U1), and the Database Manager's object picker (U7), join them.
They share one soft, offset shadow, `--shadow-overlay` (landed, U2):
`0 8px 24px rgb(0 0 0 / 0.18)` in light and `rgb(0 0 0 / 0.5)` in dark. The
dialog also sits over a dimmed backdrop,
`--scrim` (`rgb(0 0 0 / 0.4)` light, `rgb(0 0 0 / 0.6)` dark), used for
nothing else.

## Shapes

One radius, `--radius` 6 px, on controls, panels, the marker, and the tool
nav items. Borders are 1 px. The only thicker line is the 2 px dashed drop
overlay border, and the 2 px focus outline with a 2 px offset.

## Components

### Navigation (landed, U1)

- **Style:** full-width text buttons in the Tray Grey sidebar, with 8×12 px
  padding.
- **Current:** a `--surface` fill, a 1 px `--border` outline, and weight 600,
  with `aria-current="page"`.
- **Current marker:** a 6 px `--accent` dot before the label (a `::before`
  pseudo-element), so the state is not carried by weight and fill alone.
  There is no thick side border.

### Buttons (Landed, U2)

- **Shape:** `--radius`, 1 px border, `--font-size-md`, at least 24×24 px, and
  padding `--space-1 --space-3`.
- **Primary:** `--accent` fill, `--accent-text` label. There is one per region
  (for example, **Create archive**).
- **Secondary:** `--surface` fill, `--border` outline, `--text` label. This is
  the default.
- **Quiet:** transparent, with no border until hover. Use it for row actions
  and dismiss.
- **States:** hover, active, focus-visible (the global 2 px ring), disabled
  (`--text-muted` on `--surface-sunken` at 55% opacity, `not-allowed` cursor;
  a disabled quiet button stays transparent at 45% opacity, so it never reads
  as more clickable than its enabled neighbours), and busy
  (`aria-busy="true"`, label unchanged).
- **Menu trigger:** a chevron icon, never the `▾` glyph.
- **Danger (Planned, dbmanager U1):** `--danger` label and 1 px `--danger`
  border on `--surface`, with no fill; hover and active `--surface-sunken`
  (`--danger` on it is asserted ≥ 4.5:1). It is never primary and never
  sits beside a second danger button.

### Icons (Landed, U2)

One authored inline-SVG set in `src/app/icons.tsx`: a 16 px grid, 1.5 px
stroke, round joins, and `currentColor`. **Planned (dbmanager U1)** adds
`arrow-left`, `arrow-right`, `lock`, `plus`, `trash`, `search`,
`chevron-left`, `chevron-right`, `undo` and `check`. It is `aria-hidden` unless it is the
only content, which is never the case in this app. There are no Unicode or
emoji stand-ins.

### Form controls (Planned, dbmanager U1)

- **`.input`** on `input`, `textarea` and `select`:
  - `min-height: 2rem`, padding `--space-1 --space-2`, `--surface`, 1 px
    `--border`, `--radius`;
  - the placeholder in `--text-muted`;
  - focus: the 2 px ring with a 1 px offset;
  - `aria-invalid`: a `--danger` border;
  - an optional prefix (one-line fields): a decorative icon in `--text-muted`
    inside the border before the text; a click on it focuses the field.
- **Read-only is marked, not faded:** `--surface-sunken`, no border,
  full-strength `--text`, still focusable and selectable.
- **Disabled** is at 60% opacity. **Textareas** resize vertically.
- **`.checkbox`:** 1rem square (it scales at 200%), `accent-color:
  var(--accent)`. A nullable boolean that is not set shows `indeterminate`
  plus the words "Not set".
- **Tags** (Database Manager, view-local): `--font-size-sm`, `--text-muted`,
  1 px `--border`, `--radius`, padding `0 --space-1`. Each tag is a word
  (Read-only with a lock icon, Edited, Required, Will be added, Will be
  removed), never a colour alone.

### Menu button (Planned, dbmanager U1)

`app/MenuButton.tsx`: a secondary button with a trailing chevron that opens
a `role="menu"` list under it:

- the list is `--surface`, 1 px `--border`, `--radius`, `--shadow-overlay`,
  min 16rem, scrolling at 60vh;
- items are quiet buttons with an optional second line in `--text-muted`;
- keys: ArrowDown opens; Up/Down wrap; Home/End jump; Escape and Tab close
  and refocus the trigger.

It uses the classes `.menu-button*`. The Tar Packager's Recent menu is a
tool-local predecessor and keeps its `.tarpack .menu*` classes until it is
migrated.

### Confirmation dialog (Landed, U5; extended, Planned dbmanager U1)

`ConfirmDialog` is a native modal `<dialog>`; focus starts on Cancel, Escape
cancels, and focus returns to the opener. The extension adds:

- a custom cancel label ("Keep editing", "Close");
- a single-button form for outcomes that cannot be confirmed (a blocked
  delete);
- the danger confirm variant with an icon;
- a busy confirm, during which Cancel and Escape are inert and focus rests on
  the dialog;
- a wide size, `min(40rem, …)`;
- a scrolling content region below the short description. The region is not
  part of the description.

**Planned (dbmanager U13): the close prompt.** `app/closeGuard.tsx` holds a
module-level registry of unsaved work (`registerUnsavedWork`). The app shell
renders one `CloseGuard`, which intercepts the window close (M14's
`guardWindowClose`).

- When any tool reports unsaved work, the guard keeps the window open and
  shows this dialog:
  - "Close FileManager with unsaved changes?";
  - one line per tool;
  - **Keep editing** (focused) and **Close without saving** (danger).
- There is no Save in the prompt.

### Banners (Landed, U2)

`--surface` fill with a 1 px border in the tone color, a tone icon, and the
message in `--text`. The tone is also stated in the accessible name. There is
no tinted fill and no thick left stripe. Banners sit below the view header in
a fixed order (command error, changed on disk, state warning). Only the error
banner is a live region (`role="alert"`); the view announces info and warn
banners through its always-mounted polite announcer, because a region that
mounts with its text is not reliably read.

### Shortcuts help and keys (Landed, U6; shared, Planned dbmanager U1)

**Planned (dbmanager U1):** `app/ShortcutsHelp.tsx` is the shared version.
It takes a `shortcuts` list and uses the classes `.shortcuts-help*`, with the
same values as below. The Tar Packager keeps its tool-local copy until it is
migrated.

- **Help button.** A quiet `Button` with the `keyboard` icon and the visible
  label "Keyboard shortcuts". It is the last header action, or sits beside
  the `h1` when no manifest is open.
- **Popover.** Native `popover="auto"`, `role="dialog"`, not modal;
  `--surface`, 1 px `--border`, `--radius`, `--shadow-overlay`, padding
  `--space-3 --space-4`. Anchored under the button in windows at least 40rem
  tall where anchor positioning is supported, else pinned to the top right.
  It scrolls inside itself. Escape closes it and returns focus to the button.
- **Keys.** `<kbd>` is inline-block, `--font-mono` at `--font-size-sm`, on
  `--surface-sunken` with a 1 px `--border` and `--radius`, padding
  `0 --space-1`. A chord joins keys with an `aria-hidden` "+"; alternatives
  are joined by "or" in `--text-muted`. The "active when" column is
  `--text-muted` at `--font-size-sm`.
- **Hints on controls.** Every button with a shortcut has `aria-keyshortcuts`
  and a `title` "Shortcut: …" (Clear appends it to its own `title`).

### Data table (Landed, U3; focused row U6)

The table is the product's signature component. It uses the body size, sticky
headers on `--surface`, 1 px row rules, and mono for path, target, and mode.
Row hover is `--surface-sunken`. Each row status is an icon plus a word in its
status color.

- **A ruled sheet, not a card.** On `--surface`, with 1 px rules above and
  below the header and under each row; no side borders, no radius, no
  wrapper, no scroll box of its own. The view scrolls; the header sticks.
- **Reflow, not sideways scroll.** Below a table width of 64rem (including
  the default 1000 px window) each row stacks into labelled lines; it is
  still a table. Cell labels are in the UI font; mono is on the data only.
- **Fixed columns on wide windows.** At 64rem and wider: `table-layout:
  fixed` with `rem` widths in a `<colgroup>` (Status 7.25, Mode 8.25,
  Owner 5, Actions 11; File, Windows location, and Linux target share the
  rest), so content never moves a column.
- **Sticky edges follow the view padding.** The view's block padding is
  `--view-pad-block`; the sticky header and the build bar are offset by its
  negative, because the browser sticks to the scroll container's content
  box. Exception: under `max-height: 30rem` the build bar is static and the
  view's `scroll-padding-bottom` is 0.
- **Focused row.** Roving focus: one row in the tab order, Up/Down move,
  Enter browses, Delete clears. The focused row gets the global ring inset
  (`outline-offset: -2px`) and the `--surface-sunken` fill, and shows its
  full Windows path. No side stripe. Up/Down scrolls the new row into view
  with `block: "nearest"` (instant under reduced motion), clear of the
  sticky header and bar; a row taller than half the window (200% text with
  its path revealed) uses `block: "start"` instead, so its top aligns under
  the header and its name stays readable.
- **Middle truncation by CSS**, keeping the drive and the file name; a
  keyboard-focused row shows the full path.

## Do's and Don'ts

### Do:

- **Do** take every color from `tokens.css`. The only hex in `src/` lives
  there.
- **Do** pair every status color with an icon and a word.
- **Do** middle-truncate Windows paths, keeping the drive and the file name,
  with the full path in `title` and in visually hidden text.
- **Do** wrap, never truncate, messages the user must read in full: the
  extraction command, the SHA-256, and warning text.
- **Do** theme browser surfaces from tokens: `::selection`, `scrollbar-color`,
  and tabular numerals.

### Don't:

- **Don't** use a colored side border thicker than 1 px on nav items, rows,
  banners, or callouts.
- **Don't** add shadows, gradients, or glass to panels at rest.
- **Don't** use Unicode glyphs (`▾`, `✓`, `⚠`) as icons.
- **Don't** open a modal for anything but a confirmation: an overwrite, an
  apply or run that changes files, a delete, discarding unsaved changes, or
  closing the window with unsaved changes.
  Pickers, menus and help are non-modal overlays.
- **Don't** animate for decoration. Motion shows state in 120–200 ms, and not
  at all under `prefers-reduced-motion`.
