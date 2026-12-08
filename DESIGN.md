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
    fontFamily: "Segoe UI"
    fontSize: "1.25rem"
    fontWeight: 700
    lineHeight: 1.4
  heading:
    fontFamily: "Segoe UI"
    fontSize: "1rem"
    fontWeight: 600
    lineHeight: 1.4
  body:
    fontFamily: "Segoe UI"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.4
  small:
    fontFamily: "Segoe UI"
    fontSize: "0.8125rem"
    fontWeight: 400
    lineHeight: 1.4
  mono:
    fontFamily: "Cascadia Mono, Consolas"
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

Refreshed 2026-12-02 by the `impeccable` document flow, in scan mode, for the
GPUI app (first generated 2026-09-29). Generated from
`crates/fm-ui/src/theme/tokens.rs` (normative) and `crates/fm-ui/src/widgets/`.
This file describes them and changes when they do; the front matter above is
held to `tokens.rs` by the `doc-check design` CI step (`devtools/doc-check`). Token names
here are `tokens.rs`'s fields and constants (`surface_sunken`, `SPACE_3`,
`FONT_SIZE_SM`). The values were ported unchanged from the Tauri app's
stylesheet when the app moved to GPUI (gpui-migration M9).
Updated 2026-12-07 for the follow-ups (U1).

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
has to: the confirmation dialog, menus, selects and popovers, and the drop
overlay.

**Key Characteristics:**

- A restrained palette: neutrals, one accent, and three status hues.
- System type (Segoe UI), with Cascadia Mono (else Consolas) for data:
  paths, modes, hashes, and commands. Nothing is embedded.
- A fixed scale of four type sizes, with no other size.
- Flat, tonal layering, with 1 px borders and a 6 px radius.
- The theme follows the Windows appearance, live: light and dark are both
  first-class, and there is no toggle.

## Colors

A cool neutral ground with a single working blue. Color means something here,
or it is absent.

### Primary

- **Working Blue** (`accent` `#2457c5` light / `#7aa2ff` dark): the primary
  action (**Create archive**), the current tool marker, the focus ring
  (`focus_ring`, the same value), the drop overlay's border, and a checked
  checkbox. Never decoration. `accent_text` (`#ffffff` / `#0d1530`) is the
  label on it.

### Neutral

- **Paper Grey** (`bg` `#f7f7f8` / `#16171a`): the window ground.
- **Sheet White** (`surface` `#ffffff` / `#1e2024`): content panels, the
  table, inputs, and the build and save bars.
- **Tray Grey** (`surface_sunken` `#eef0f2` / `#121316`): the sidebar, code
  and command blocks, key caps, read-only fields, row hover and the selected
  row, and the CRLF → LF marker. It is the second neutral layer.
- **Rule Grey** (`border` `#d9dce1` / `#33363d`): 1 px dividers and control
  outlines.
- **Ink** (`text` `#1b1d21` / `#e8e9ec`) and **Pencil** (`text_muted`
  `#5b616b` / `#a3a8b1`): body text and secondary text. Both pass 4.5:1 on
  all three surfaces (asserted by `theme::tests::contrast_pairs_meet_4_5`).

### Status

- **Ready Green** (`ok` `#1d7a46` / `#5fd08f`), **Caution Amber** (`warn`
  `#8a5a00` / `#f2c14e`), and **Stop Red** (`danger` `#b3261e` / `#ff8a80`).
  Each passes 4.5:1 on `surface`. They are always paired with an icon and a
  word.

### Translucent layers

- **Drop wash** (`drop_overlay`: `accent` at 0.08 light, 0.12 dark): the
  fill of the drop overlay, and nothing else.
- **Scrim** (black at `scrim_alpha`, 0.4 light, 0.6 dark): the backdrop
  behind the confirmation dialog, and nothing else.
- **Selection:** selected text in an input is `accent` at 0.3 over the
  field, with the text keeping `text` (GPUI cannot recolour selected text).

Derived values are computed once in `theme/mod.rs`: the hover and pressed
fills of the primary and danger buttons are the colour mixed 88% with
`text`, and the scrollbar thumb is `text_muted` mixed 75% over
`surface_sunken` (`#80858d` / `#7f838a`); its hover is `text_muted`.

### Named Rules

**The Status Is Earned Rule.** `ok`, `warn`, and `danger` appear only on
status: row status, banners, and results. They never appear on decoration,
headings, or hover. The one exception: `danger` also marks the **danger
button**, used only for an action that destroys data or discards the user's
work (Delete, Close without saving, Discard changes), and inline field
issues. Both always carry words.

**The One Blue Rule.** The accent marks one primary action per region, the
current place, and focus. A second blue button in the same region means one
of them is not primary.

## Typography

**Body Font:** Segoe UI (the Windows system font)
**Mono Font:** Cascadia Mono, else Consolas, whichever is installed
(`fm_ui::fonts::mono_family`)

**Character:** the platform's own voice, so the tool feels native to Windows,
plus a coding mono for anything the user might paste into a terminal.

### Hierarchy

The roles are the functions of `widgets::text`; all take line height 1.4
(`LINE_HEIGHT`).

- **Title** (700, `FONT_SIZE_XL` 1.25rem = 20 px; `h1`): the view heading,
  for example the manifest name.
- **Heading** (600, `FONT_SIZE_LG` 1rem = 16 px; `h2`): section titles,
  dialog titles, the errors region, a pipeline step.
- **Body** (400, `FONT_SIZE_MD` 0.875rem = 14 px; `body`, `muted`,
  `intro`): everything else. `intro` is muted and at most 546 px wide (about
  65 characters).
- **Small** (400, `FONT_SIZE_SM` 0.8125rem = 13 px; `small`,
  `small_muted`): hints, labels over paths, table headers (600), tags, key
  caps.
- **Mono** (400, body size; `mono`, and `mono_small_muted` at small size):
  paths, modes, hashes, and commands. Monospace is for data, never a
  "technical" costume.

Counts, sizes, percentages, and octal modes use tabular figures
(`text::tabular`, the `tnum` font feature).

### Named Rules

**The Four Sizes Rule.** Sizes come from the four type tokens
(`FONT_SIZE_SM`, `MD`, `LG`, `XL`, in rem of 16 px); no other size. No
component invents one.

## Layout

A fixed two-column desktop frame. A 192 px (12rem) sidebar, capped at 40% of
the window, sits beside a tool area that fills the rest and gives the active
tool's view its full height. Each view pads itself `SPACE_4` by `SPACE_5`
(16 by 24 px) and owns its own scrolling. The minimum window is 800×560. At
that size nothing scrolls sideways at window level; header actions, toolbars
and the build bar wrap onto a second line.

Spacing follows `SPACE_1…6` (4, 8, 12, 16, 24, 32 px): tight inside
groups, with a wider gap between them. Regions of a view are 12 or 16 px
apart.

**The Tar Packager** stacks, from top to bottom: the header, the banners,
the errors region, the entry table, the build result, and the build bar.
The table takes its content height and, when the window is short, shrinks
and scrolls inside itself, so the build bar stays visible without sticky
positioning. The table never reflows: under a table width of 1024 px it
scrolls sideways, and its rows are always two lines high.

**The Database Manager's panes.** The workspace width (the window, less the
sidebar and the view's padding) chooses the panes:

| Workspace width | Panes |
| --- | --- |
| ≥ 1088 px (68rem) | Tables (192 px) · Objects (288 px) · Sheet |
| 736–1088 px | two: Navigator (288 px, the table picker as a disclosure above the object list) · Sheet |
| < 736 px (46rem) | one pane per place |

- The panes are `surface`, separated by 1 px `border` rules, with no radius
  or shadow, and each scrolls on its own.
- The object sheet's property layout is label (176 px) | value when the
  sheet is at least 576 px wide, else stacked.
- The save bar is the last item of the sheet pane, outside its scrolling
  region, as the build bar is in the Tar Packager.
- Pickable (lookup) tables are not listed. Their objects open read-only,
  with a **Lookup table** tag.

**Sheet sections.** The object sheet has two chapters, each under a
full-width 1 px rule with a heading: **Fields**, then **Linked
objects**. Linked objects holds one group per relation with links:
many-to-many groups (viewing, or editing as a checklist with its
search, pages and per-link stage tags) and reverse references ("via"
a field, edited on the other object's sheet). A relation with no links
is not drawn as an empty group. It waits under **Add link to…**, a
menu at the right of the Linked objects heading. Reverse relations
with no rows are not listed. Section and group headings can take focus
(never by Tab): the save bar's jump links ("Genres 2") and the focus
hint land on them. A heading's text starts at its column's left edge,
like every value under it.

## Elevation & Depth

Flat. Depth is tonal: `surface_sunken` is below and `surface` is above,
separated by 1 px `border`. No component has a shadow at rest.

Only surfaces that float over content have one: the confirmation dialog,
the menu button's list (the Recent menus), the select's list, the shortcuts
popover, and the Database Manager's pickers. Their shadow is
gpui-component's own fixed dialog and popover shadow. FileManager has no
shadow token and sets no shadow of its own; a custom overlay shadow would
need gpui-component support first. The dialog also sits over the scrim,
which is used for nothing else.

## Shapes

One radius, `RADIUS` 6 px, on controls, panels, banners, menus, the marker,
and the tool nav items. Borders are 1 px. The only thicker lines are the
2 px dashed accent frame of the drop overlay, inset 8 px from the window
edge, and the focus ring, which is gpui-component's ring drawn in
`focus_ring`. Table rows and panes have no radius.

## Components

The shared widgets are in `crates/fm-ui/src/widgets/` (`fm_ui::widgets`);
the shell's views are in `crates/filemanager/src/app/view/`, and each
tool's in `crates/filemanager/src/tools/<tool>/view/`. Every interactive
widget is reachable with Tab, activates with Enter or Space, and has a
visible label or, when it is icon-only, a tooltip.

### Navigation (`app/view/sidebar.rs`)

- **Style:** full-width text items in the Tray Grey sidebar, 4 px apart,
  with 8×12 px padding, a 1 px transparent border and the body size.
- **Current:** a `surface` fill, a 1 px `border` outline, and weight 600.
- **Current marker:** a 6 px `accent` dot before the label, so the state is
  not carried by weight and fill alone. There is no thick side border.
- **Hover:** a `surface` fill.
- **Keys:** Up and Down move between tools and wrap, Home and End jump,
  Enter and Space show the focused tool.

### Buttons (`button`)

`button(id, label)` returns an `FmButton` over gpui-component's `Button`,
which supplies focus, Enter and Space, the ring and the tooltip.

- **Shape:** `RADIUS`, 1 px border, body size, 30 px high (at least
  24×24 px), padding 4 by 12 px; an icon sits 4 px before the label.
- **Primary** (`.primary()`): `accent` fill, `accent_text` label. One per
  region (for example, **Create archive**).
- **Secondary** (the default): `surface` fill, `border` outline, `text`
  label.
- **Quiet** (`.quiet()`): transparent, with no border until hover. Use it
  for row actions, dismiss and the help button.
- **Danger** (`.danger()`): a `danger` label and 1 px `danger` border on
  `surface`, with no fill; hover and pressed `surface_sunken` (`danger` on
  it is asserted ≥ 4.5:1). It is never primary and never sits beside a
  second danger button.
- **Icon-only** (`.icon_only(icon, tooltip)`): the tooltip is its label.
- **States:** hover, pressed, focus (the ring), disabled (`text_muted` on
  `surface_sunken` with a `border` outline at 55% opacity; a disabled quiet
  button stays transparent at 45%, so it never reads as more clickable than
  its enabled neighbours), and busy (`.busy(true)`: the disabled colours at
  full opacity plus a spinner, the label unchanged; it stays focusable and
  ignores activation).
- **Shortcut** (`.shortcut(keys)`): the tooltip reads "Shortcut: <keys>",
  appended to any tooltip the button already has.
- **Reason** (`.reason(Some(text))`): why the button is inert. It joins the
  tooltip only while the button is disabled or busy. The tooltip is composed
  by `fm_ui::text::button_tooltip` as what, reason, shortcut, joined with
  ". " (no second mark after ".", "…", "?" or "!"; no final period). Example,
  disabled: "Choose a file. Wait for the save to finish. Shortcut: Ctrl+O";
  enabled: "Choose a file. Shortcut: Ctrl+O". A disabled button's tooltip
  still shows on hover. A button's tooltip does not wrap, so its text stays
  within 60 characters.
- **Menu trigger:** a `chevron-down` icon, never a glyph.
- **Shrink** (`.shrink()`): opt-in. The button shrinks to its container
  and its label ends in an ellipsis when it does not fit; icons keep their
  room. Use it only for a label that may not fit, with the whole text in
  its tooltip; never on a primary action. The Database Manager's save bar
  jump links ("Genres 2", one per place with changes, the tooltip "Go to
  Genres (2 unsaved changes)") use it.

### Icons (`icon`)

One authored SVG set in `crates/fm-ui/assets/icons/`, embedded in the exe by
the `icons!` list in `crates/fm-ui/src/assets.rs`: a 16 px grid, 1.5 px
stroke, round joins, drawn in the colour of the surrounding text and sized
to it. The set: `check-circle`, `alert-triangle`, `circle`, `x-circle`,
`info`, `chevron-down`, `chevron-left`, `chevron-right`, `folder`, `copy`,
`x`, `keyboard`, `arrow-left`, `arrow-right`, `lock`, `plus`, `minus`,
`pencil`, `trash`, `search`, `undo` and `check`. An icon is never the only content of a control
without a tooltip. There are no Unicode or emoji stand-ins.

### Form controls

- **Text input** (`text_input(&state)`, multi-line `text_area`): at least
  32 px high, padding 4 by 8 px, `surface`, 1 px `border`, `RADIUS`; the
  placeholder in `text_muted`; focus is the ring; `.invalid(true)` turns the
  border `danger`; `.mono()` for paths.
- **Read-only is marked, not faded** (`.read_only(true)`): `surface_sunken`,
  no border, full-strength `text`, still focusable and selectable. Read-only
  values the user may copy are read-only inputs.
- **Disabled** inputs are at 60% opacity.
- **Checkbox** (`checkbox(id, label, CheckState)`): a visible label after
  the box; checked takes `accent`. A nullable boolean that is not set shows
  a dash plus the words "Not set". Click and Space cycle unchecked, checked,
  not set.
- **Select** (`select(id, label, options, selected)`): a trigger that looks
  like a secondary control (at least 24 px high, padding 4 by 8 px) opening
  a list; Enter, Space or Down opens, Up and Down move, Enter picks, Escape
  closes.
- **Tag** (`tag(label, icon)`): small size, `text_muted`, weight 400
  wherever it sits (it never takes its row's weight), 1 px `border`,
  `RADIUS`, padding 0 by 4 px. Each tag is a word, never a colour
  alone: Read-only (with `lock`), Lookup table, Key, Set when created,
  Edited, Required, Not saved yet, Set when linked, and a link's stage:
  Will be added (`plus`), Link edited (`pencil`), Will be removed
  (`minus`).
- **Strong tag** (`.strong()`): the label and icon in `text` at weight
  600; outline, radius, padding and size unchanged. It is the **change
  chip** only: a pencil and a count of unsaved changes, after a section
  or group heading ("1 edited", "2 to add · 1 to remove").

### Menu button (`MenuButton`)

A secondary button with a trailing chevron that opens a list under it,
right-aligned to the trigger. Both Recent menus (Tar Packager, Database
Manager) use it.

- The list is a gpui-component popover: `surface`, 1 px `border`, `RADIUS`,
  padding 4 px, 256 to 512 px wide, scrolling past 60% of the window
  height; gpui-component's popover shadow.
- Items have padding 4 by 12 px, with an optional second line in
  `text_muted` at small size; a disabled item is faded and skipped. The
  selected item is `surface_sunken` with a 2 px `focus_ring` border inside
  it.
- Keys: Up and Down move, Home and End jump, Enter picks; Escape and Tab
  close it and focus returns to the trigger. An empty menu is not drawn.
- **Tooltip** (`.tooltip(text)`): the trigger's tooltip, shown on hover
  also when the trigger is disabled (the reason it is); a `.shortcut(keys)`
  is appended to it as on a button.
- **Reason** (`.reason(Some(text))`): why the trigger is disabled, in its
  tooltip while it is, composed as on a button.
- **Focus** (`.track_focus(&handle)`): the trigger tracks a view's focus
  handle, so the view can put focus back on it (the Database Manager's
  Add link to… gets focus back after Done closes a relation it opened).

### Confirmation dialog (`dialog::sync_confirm`, `ConfirmSpec`)

The only modal in the app, driven by model state: a view passes
`Some(spec)` to open or update it and `None` to close it.

- 448 px wide (640 px with `wide`), `surface`, 1 px `border`, `RADIUS`,
  padding 24 px, centred in the window over the scrim. Title at heading
  size, then the body sentences, then actions right-aligned 8 px apart.
- **Tooltips:** Cancel's is "Close without changing anything"
  (`ConfirmSpec::cancel_tooltip(text)` replaces it); the confirm button has
  none unless `ConfirmSpec::confirm_tooltip(text)` sets one.
- Paths never sit inline in the body: they follow it in the `extra`
  region, each a `small_muted` label ("Folder", "XML file to update") over
  the path in `mono`.
- Focus starts on Cancel; Tab cycles inside; Escape cancels. Focus returns
  to the opener when the opener had focus (opened from the keyboard).
- Variants: a custom cancel label ("Keep editing"); a single-button form for
  outcomes that cannot be confirmed (a blocked delete); a danger confirm
  with an icon; a busy confirm, during which Cancel and Escape do nothing;
  the wide size.
- **The close prompt** (`app/view/close_prompt.rs`): when a tool reports
  unsaved work, closing the window keeps it open and shows "Close
  FileManager with unsaved changes?", one line per tool, **Keep editing**
  (focused) and **Close without saving** (danger). There is no Save in the
  prompt.

### Banners (`Banner`, `Tone`)

`Banner::new(Tone::{Info, Warn, Error}, message)`: a `surface` panel with a
1 px border in the tone colour, `RADIUS`, padding 8 by 12 px, the tone icon,
and the message in `text`. Optional: an action button, details, and a quiet
icon-only Dismiss (accessible name "Dismiss", tooltip "Hide this message")
at the right; the Details toggle's tooltip is "Show the technical detail".
A file path a message names goes under it, inside the banner, on a line
of its own in `mono_small_muted` (`.path(..)`), wrapped and never
truncated. The sentence itself stays plain text: there is no inline
mono in a banner. There is no tinted fill
and no thick left stripe. Banners sit below the view header in a fixed
order (command error, changed on disk, state warning). The shell's notice
(`app/view/notice.rs`) is a warn banner at the top of the tool area.

### Status (`status`, `StatusTone`)

An icon and a word in the tone's colour, 4 px apart: `Ok` (`ok`), `Warn`
(`warn`), `Danger` (`danger`), `Muted` (`text_muted`). The Pipeline's steps:

| Status | Tone | Icon |
| --- | --- | --- |
| Passed | ok | `check-circle` |
| Problems (n) | danger | `alert-triangle` |
| Failed | danger | `x-circle` |
| Not implemented | warn | `info` |
| Running… | muted | `circle` |
| Waiting, Not run | muted | `circle` |

While a step runs, its Run button (and Run next, or Run all) shows the
busy spinner. The status beside it adds no second motion.

Problems and Failed share Stop Red because both stop the run; the icon and
the word tell them apart. Not implemented is amber: it is not a finding
about the user's files.

### Shortcuts help and keys (`ShortcutsHelp`, `kbd`)

- **Help button.** A quiet button with the `keyboard` icon and the visible
  label "Keyboard shortcuts". It is the last header action.
- **Popover.** A gpui-component popover, not modal, right-aligned under the
  button: `surface`, 1 px `border`, `RADIUS`, padding 12 by 16 px, at most
  576 px wide, scrolling past 70% of the window height, with a vertical scrollbar shown
  whenever it scrolls (thumb `text_muted` mixed 75% over `surface_sunken`,
  `#80858d` / `#7f838a`; hover `text_muted`). A heading, then a
  table of keys, action and "active when" (`text_muted`, small) with no row
  rules. Escape closes it and returns focus to the button. Each tool
  supplies its own rows.
- **Keys.** `kbd(key)` is mono at small size on `surface_sunken`, 1 px
  `border`, `RADIUS`, padding 0 by 4 px. A chord joins keys with "+";
  alternatives are joined by "or" in `text_muted`. In the help table, a row's
  alternatives wrap after an "or" when they do not fit; a chord never breaks
  across lines.
- **Key names are copy.** Every key name a user reads (a help row, a
  "Shortcut: <keys>" tooltip) comes from the tool's `text.rs`, one `*_KEYS`
  constant per shortcut shared by the help row and the button's tooltip, so
  the two cannot disagree; alternatives are joined by " or " ("F5 or
  Ctrl+R"). The key binding spec (`KeyBinding::new("ctrl-o", …)`) is code,
  not copy.

### Data table (Tar Packager `EntryTable`)

The table is the product's signature component, built on gpui-component's
virtual `DataTable`, so 10,000 rows cost only the rows on screen.

- **A ruled sheet, not a card.** On `surface`, with 1 px rules above and
  below the header and under each row; no side borders, no radius, no
  wrapper. The header row is small, 600, `text_muted`.
- **Fixed columns.** Status 116 px, Mode 132 px, Owner 80 px, Actions
  176 px; File, Windows location and Linux target share the rest. Under a
  1024 px table width the columns keep their 1024 px widths and the table
  scrolls sideways.
- **Fixed rows.** One row height, two text lines; content never changes it.
  Status is an icon plus a word in its tone (Ready, Missing, Unassigned).
  Mono for location, target, and mode (symbolic over octal, muted).
- **Selection.** The table is one Tab stop. Hover and the selected row are
  `surface_sunken`; no side stripe. Up, Down, Home, End and the page keys
  move; Enter browses for the selected file; Delete clears it; Left and
  Right scroll sideways.
- **Middle truncation** (`MiddlePath`): a Windows path keeps the drive and
  the file name and loses its middle; the full path is the cell's tooltip.
  A Linux target longer than two lines is truncated the same way.

### Other shared widgets

- **Disclosure** (`Disclosure`): a quiet button with a chevron that shows or
  hides content (warnings, paths, the Database Manager's table picker). Its
  tooltip (`.tooltip_what(what)`) is "Show {what}" closed and "Hide {what}"
  open. `Disclosure::tag(name)` tags the toggle.
- **Help text** (`help_tooltip`, `FocusTip`): a 1 px dashed `text_muted`
  underline under a label's text marks a label with help (a solid underline
  marks a link). Hover shows the help tooltip, which wraps at 360 px
  (`HELP_MAX_WIDTH`) and keeps line breaks; while the field has focus, the
  focus tip shows the same box above the label (below it when there is no
  room above). The box is gpui-component's tooltip box: popover fill,
  `border`, `RADIUS`, small text, its shadow. The focus tip takes no focus
  and no pointer events and appears without delay or animation.
- **Step number** (`step_number`): a 24 px circle on `surface_sunken`, 1 px
  `border`, small size.
- **Skeleton** (`skeleton_bar`): grey bars shown only after 150 ms of
  loading.
- **Drop overlay** (`app/view/drop_overlay.rs`): the drop wash over the
  whole window, the 2 px dashed accent frame, and a `surface` plate at
  heading size with `folder` and what a drop does, or `info` and why it
  cannot. It takes no focus and no pointer events.

## Do's and Don'ts

### Do:

- **Do** take every colour from `theme/tokens.rs`, through
  `theme::palette`. The only colour literals in the UI are in
  `theme/tokens.rs` and `theme/mod.rs`.
- **Do** take every type size, gap and padding from the tokens: the four
  type sizes and `SPACE_1…6`. Fixed component dimensions (control heights,
  dialog and menu widths, table columns) are named constants beside the
  component that uses them.
- **Do** pair every status colour with an icon and a word.
- **Do** middle-truncate Windows paths, keeping the drive and the file
  name, with the full path as the tooltip.
- **Do** wrap, never truncate, messages the user must read in full: the
  extraction command, the SHA-256, and warning text.
- **Do** give values the user copies a Copy button; plain text is not
  selectable.
- **Do** use tabular figures for counts, sizes, percentages and modes.

### Don't:

- **Don't** use a coloured side border thicker than 1 px on nav items, rows,
  banners, or callouts.
- **Don't** add shadows, gradients, or glass to panels at rest.
- **Don't** use Unicode glyphs (`▾`, `✓`, `⚠`) as icons.
- **Don't** open a modal for anything but a confirmation: an overwrite, an
  apply or run that changes files, a delete, discarding unsaved changes, or
  closing the window with unsaved changes. Pickers, menus and help are
  non-modal overlays.
- **Don't** animate for decoration. The busy spinner is the only motion;
  overlays and progress appear without transitions.
- **Don't** write a key name as a string literal in a view; it comes from
  the tool's `text.rs`.
