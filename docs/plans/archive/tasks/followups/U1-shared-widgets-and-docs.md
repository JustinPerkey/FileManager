# U1 — Shared widgets and the design docs: the Tag's weight, a path line in banners, the shortcuts popover's scrollbar, and the owed `DESIGN.md` / `PRODUCT.md` text

Status: done (archived). Landed in PR #70 (aa15c37, squash-merged to main 2026-12-08). Previous status: approved 2026-12-07 by the user (AskUserQuestion: "Approve all (Recommended)"; M1 choices: "Yes, as proposed (Recommended)").
Project: followups   Depends on: none. Runs in wave 1, beside the backend
tasks M1 (Database Manager copy), M2 (Pipeline copy), M3 (`fm_ui::probe`
text record) and U3 (Pipeline views). Their files are disjoint from yours:
M3 edits `crates/fm-ui/src/probe.rs` and one line of `CLAUDE.md`; U3 edits
`crates/filemanager/src/tools/pipeline/view/` and
`crates/fm-shoot/src/scenarios/pipeline.rs`. Commit only your own paths.

## Goal

Fix three shared widgets in `crates/fm-ui/src/widgets/` (a Tag never
inherits its row's weight; a Banner can carry a file path on its own mono
line; the shortcuts popover shows a scrollbar when it scrolls) and bring
`DESIGN.md` and `PRODUCT.md` up to date with them and with the app as it is.

## Context

### The brief that shapes this task

FileManager is a quiet, dense Windows desktop tool ("The Packing List",
`DESIGN.md`). People use it many times a day. Every change here is a
refinement inside that established system. No new token, colour, font size,
icon or copy. Mono (Cascadia Mono, else Consolas) is for data: paths,
modes, hashes, commands. Text the user must read wraps; it is never drawn
over other text and never silently clipped.

The design decisions below were made by the ui-designer (`/impeccable
shape`, inside the established world, 2026-12-07). Do not reopen them. If
one cannot be built as written, stop and report it.

### W1 — a Tag's label never inherits the weight of its row

Seen on the committed renders: in the Database Manager's table list, the
current table's row is drawn at weight 600 (`table_nav.rs`:
`.when(current, |d| d.bg(..).font_weight(FontWeight::SEMIBOLD))`). Its
Read-only tag inherits that weight and reads bold. A tag is a quiet label.
Its weight must not depend on where it sits.

In `crates/fm-ui/src/widgets/tag.rs`, `Tag::render` sets
`FontWeight::SEMIBOLD` only when `strong`, and otherwise sets nothing, so
the weight is inherited. Required: a plain tag always draws its label at
`FontWeight::NORMAL` (400), and a strong tag (`Tag::strong()`) at 600, wherever
they sit. Colour, outline, radius, padding and size stay as they are.
Change nothing in `table_nav.rs`. The fix is in the widget, so every
caller gets it.

### W2 — `Banner::path`: a file path on its own mono line inside the banner

The Database Manager's notices name a file: "A backup of the database was
saved first." with the backup file's path, and "Created a starter config."
with the config's path. Today the path is in the sentence, in the body
face. A later task (U2) draws the sentence and the path apart, from the
model's `Notice::sentence()` and `Notice::path()`.

Decision: **the path goes inside the banner, on a line of its own under the
message, in the mono face**: `mono_small_muted`, the face the header's
"Config:" path and the banner's Details already use. Why inside: banners
stack 8 px apart under the header, and each has its own Dismiss. A path
drawn outside a banner's border sits between two banners and could belong
to either, and it would stay on screen when its banner is dismissed. Inside
the border, it belongs to its message and goes away with it. This is not
rich text in a banner: the sentence stays one plain string in the body
face, and the path is a second line, as the confirmation dialog puts a
path in its `extra` region under the body.

Add to `crates/fm-ui/src/widgets/banner.rs`:

```rust
/// A file path drawn under the message on a line of its own, in the mono
/// face at small size and muted (the full text, wrapped, never truncated).
/// `None` draws nothing, so a caller can pass an `Option` through.
#[must_use]
pub fn path(mut self, path: Option<impl Into<SharedString>>) -> Self;
```

Rendering, in the message column (the `v_flex` that holds the message
and the Details): the message, then the path, then Details. The path element is
`mono_small_muted(path)`, with `min_w_0` and normal white-space so a long
path wraps inside the banner. It does not overflow the border. It
carries the debug selector `banner-path`. The icon stays top-aligned with
the message's first line, as today. The path is not interactive (no Tab
stop, no tooltip): it is displayed in full.

### W3 — the shortcuts popover shows that it scrolls

Seen in `dbmanager-shortcuts`. At 1366×800 the popover is capped at 70% of
the window height (`MAX_HEIGHT_SHARE`). Its table scrolls, but the last
visible row is cut in half at the bottom edge, and nothing shows that more
rows follow.

Decision: **the table's scrolling region gets a vertical scrollbar that is
always visible while the table overflows**. A scrollbar is the platform's
own sign, and on Windows the user expects it. A fade or a "more" line
would be new vocabulary for one popover. The scrollbar is
gpui-component's own (`gpui_component::scroll`): `ScrollableElement`
(`overflow_y_scrollbar`, `vertical_scrollbar`) or a `Scrollbar::vertical(&handle)`
with `.mode(ScrollbarMode::Always)` over the region's `ScrollHandle`.
Choose whichever gives "always shown while it overflows" in gpui-component
0.10.0. The default mode follows the system setting and may hide the bar
until the pointer moves, and that is not enough here: the screenshot and
a keyboard user both need to see it at rest. Colours come from the theme
mapping that already exists in `crates/fm-ui/src/theme/mod.rs` (the
gpui-component theme's `scrollbar` = `surface_sunken`, `scrollbar_thumb` =
`border`, `scrollbar_thumb_hover` = `text_muted`). Set no colour in the
widget. Keep the scrolling region's id (`{id}-rows`). The table's columns
must not be drawn under the bar: leave room on the right for it (the bar's
width, as a named constant beside the widget, if gpui-component overlays
it). When the table fits, no scrollbar is drawn. The popover's cap, width,
padding, heading and Escape behaviour are unchanged. The popover is the
same widget for the Tar Packager's help, whose rows fit today, so it must
not change visually.

Add the debug selector `{id}-scrollbar` on the element that holds the bar
(a wrapper `div` if needed), so a test can find it.

### The docs

`DESIGN.md` describes `crates/fm-ui/src/theme/tokens.rs` (normative) and
the shared widgets. It changes when they do. `theme::tests::design_md_matches_tokens`
holds its front matter to the tokens. Do not touch the front matter.
`PRODUCT.md` is the durable product truth. Edit only the sentences named
below. Every other line stays as it is.

`DESIGN.md`:

1. **Components → Form controls → Tag**: replace the bullet with:
   > - **Tag** (`tag(label, icon)`): small size, `text_muted`, weight 400
   >   wherever it sits (it never takes its row's weight), 1 px `border`,
   >   `RADIUS`, padding 0 by 4 px. Each tag is a word, never a colour
   >   alone: Read-only (with `lock`), Lookup table, Key, Set when created,
   >   Edited, Required, Not saved yet, Set when linked, and a link's stage:
   >   Will be added (`plus`), Link edited (`pencil`), Will be removed
   >   (`minus`).
   > - **Strong tag** (`.strong()`): the label and icon in `text` at weight
   >   600; outline, radius, padding and size unchanged. It is the **change
   >   chip** only: a pencil and a count of unsaved changes, after a section
   >   or group heading ("1 edited", "2 to add · 1 to remove").
2. **Components → Icons**: the set gains `minus` and `pencil`. The sentence
   lists 22 names: `check-circle`, `alert-triangle`, `circle`,
   `x-circle`, `info`, `chevron-down`, `chevron-left`, `chevron-right`,
   `folder`, `copy`, `x`, `keyboard`, `arrow-left`, `arrow-right`, `lock`,
   `plus`, `minus`, `pencil`, `trash`, `search`, `undo` and `check`. Check
   the list against `crates/fm-ui/assets/icons/` and the `icons!` list in
   `crates/fm-ui/src/assets.rs`. They must agree.
3. **Components → Banners**: after the sentence about Dismiss, add:
   > A file path a message names goes under it, inside the banner, on a line
   > of its own in `mono_small_muted` (`.path(..)`), wrapped and never
   > truncated. The sentence itself stays plain text: there is no inline
   > mono in a banner.
4. **Components → Status**, the Pipeline table: the Running row becomes
   `| Running… | muted | `circle` |`, and add under the table:
   > While a step runs, its Run button (and Run next, or Run all) shows the
   > busy spinner. The status beside it adds no second motion.
   This records the app as it is (`tools/pipeline/view/steps.rs`, `fn
   tone`): the status already draws `circle`, and the spinner is on the
   button. The harness's reduce-motion freeze is not involved.
5. **Components → Shortcuts help and keys → Popover**: after "scrolling
   past 70% of the window height", add ", with a vertical scrollbar shown
   whenever it scrolls".
6. **Layout → The Database Manager's panes**: add a paragraph after the
   bullets:
   > **Sheet sections.** The object sheet has two chapters, each under a
   > full-width 1 px rule with a heading: **Fields**, then **Linked
   > objects**. Linked objects holds one group per relation with links:
   > many-to-many groups (viewing, or editing as a checklist with its
   > search, pages and per-link stage tags) and reverse references ("via"
   > a field, edited on the other object's sheet). A relation with no links
   > is not drawn as an empty group. It waits under **Add link to…**, a
   > menu at the right of the Linked objects heading. Reverse relations
   > with no rows are not listed. Section and group headings can take focus
   > (never by Tab): the save bar's jump links ("Genres 2") and the focus
   > hint land on them. A heading's text starts at its column's left edge,
   > like every value under it.

`PRODUCT.md` (both in **Capabilities and Constraints** / **Positioning**):

7. The Pipeline bullet ("The third tool, and the first in the navigation,
   is the **Pipeline** …") becomes:
   > - The third tool, and the first in the navigation, is the **Pipeline**
   >   (`pipeline`): the user chooses one folder, and five steps run over its
   >   subfolders in order: check required files, run each subfolder's batch
   >   file, the schedule step, check the database, and tar packing. The user
   >   goes step by step ("Run next"; each step unlocks once the one before it
   >   passes) or runs them all at once (stopping at the first that does not
   >   pass); the ones that change things ask first. Step 4, **Check
   >   database**, is real: it checks every row of the folder's database
   >   against the Database Manager's config, never changes the database, and
   >   writes `database-check-report.txt` in the folder. The other four steps
   >   are not written yet; the UI says so ("Not implemented"), and since
   >   that is not a pass, the steps after step 1 stay locked until it is.
8. In **Positioning**, the bullet "many-to-many relations are checklists of
   every object on the other side;" becomes:
   > - many-to-many relations are shown as their links and edited as a
   >   checklist; a relation with no links waits under Add link to…;
9. Add one line under the header note at the top of each file you change:
   "Updated 2026-12-07 for the follow-ups (U1)" in the style of the
   existing note. In `DESIGN.md` it goes after "Refreshed 2026-12-02 …".

### API used (read only)

- `fm_ui::widgets::text::{mono_small_muted, small, small_muted, h2}`,
  `fm_ui::theme::palette`, the tokens `SPACE_1…4`, `RADIUS`, `FONT_SIZE_SM`,
  `REM` (by name, from `crates/fm-ui/src/theme/tokens.rs`).
- gpui-component 0.10.0's `scroll` module (`ScrollableElement`,
  `Scrollbar`, `ScrollbarMode`), as described in W3.
- No model, no tool `text.rs`, no `fm_ui::text` change. The strings "Keyboard
  shortcuts", "Dismiss" and "Details" stay where they are.

### Rules that bind it

- Ownership: you edit `crates/fm-ui/src/widgets/` and the two docs, nothing
  in `crates/filemanager/` (no caller of `Banner::path` is added here; U2
  does it) and not `crates/fm-ui/src/{probe,text,lib,jobs,path}.rs` or
  `platform/` (the backend's).
- `Banner::path` is additive: no existing `Banner` call changes, and a
  banner without a path renders exactly as today.
- Colours only through `theme::palette` or the gpui-component theme mapping.
  Sizes from tokens. A fixed dimension is a named constant beside its
  widget.
- Keyboard: no new Tab stop. The scrollbar is not a Tab stop; the table
  still scrolls with the wheel, and the popover keeps its Escape and focus
  return. Every existing control keeps its label and tooltip.
- `cargo fmt` clean; clippy `pedantic` with `-D warnings`.

## Files

Edit:
- `crates/fm-ui/src/widgets/tag.rs` (W1)
- `crates/fm-ui/src/widgets/banner.rs` (W2)
- `crates/fm-ui/src/widgets/shortcuts_help.rs` (W3)
- `crates/fm-ui/src/widgets/tests.rs` (the tests below)
- `DESIGN.md`, `PRODUCT.md` (items 1–9)

Do not touch: anything under `crates/filemanager/`, `crates/fm-shoot/`,
`crates/fm-ui/src/probe.rs` (M3), `crates/fm-ui/src/theme/` (no token
changes), `docs/`, `CLAUDE.md`.

## Skill

`/impeccable critique`, only on screenshots, and only if you can run the
harness on Windows: `cargo run -p fm-shoot --bin filemanager-shoot -- --out
shots --only dbmanager-shortcuts,dbmanager-readonly-config,tarpack-shortcuts`.
Load the context first (`impeccable context`), read the craft floor, and
extend the established world (`DESIGN.md`). Do not run `shape`: the
decisions are above. If you cannot render on Windows (Linux has no
window), say so in the handback. The branch's `windows-build` run supplies
the renders, and the ui-designer critiques them.

## Acceptance criteria

- A plain `tag(..)` inside a parent at weight 600 draws its label at weight
  400. A `.strong()` tag draws at 600. Colours are unchanged
  (`label_color`).
- `Banner::new(Tone::Info, "Created a starter config.").path(Some("C:\\x\\dbmanager.toml"))`
  draws the path under the message, inside the banner's bounds, in the
  mono face. `.path(None::<&str>)` and no `.path` draw no path element.
  A path of 300 characters wraps inside the banner at an 800 px window
  (its bounds stay within the banner's).
- With more rows than fit in 70% of the window height, the open shortcuts
  popover draws `{id}-scrollbar`, inside the popover's bounds, at its
  right. The rows region (`{id}-rows`) ends inside the popover. With two
  rows, no scrollbar is drawn (or, if gpui-component always lays out the
  layer, it draws no thumb; say which in the handback). Escape still
  closes the popover and returns focus to the button.
- `DESIGN.md` and `PRODUCT.md` read as items 1–9 say;
  `theme::tests::design_md_matches_tokens` passes; the icon list matches
  the files in `crates/fm-ui/assets/icons/`.
- `cargo fmt --all --check`,
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`,
  `cargo clippy -p fm-shoot --all-targets -- -D warnings` and
  `cargo test --workspace` pass. (If M1 has already landed on the branch,
  the view tests its handback lists may be red. They are U2's to fix.
  Confirm that no other test fails.)

## Tests proving completion

In `crates/fm-ui/src/widgets/tests.rs`:

- `tag_weight_is_its_own` — a plain tag in a semibold row: weight 400;
  strong: 600 (read the weight the widget sets, through the same seam the
  existing `label_color` test uses, or by rendering and reading the style;
  add a `pub(crate)` helper beside `label_color` if needed).
- `banner_path_is_its_own_line` — the path is drawn (`banner-path`), below
  the message and within the banner's bounds; none without a path.
- `banner_long_path_wraps_inside` — a 300-character path at an 800 px
  window stays inside the banner.
- `shortcuts_scrollbar_when_it_scrolls` — 40 rows in a 600 px tall window:
  `{id}-scrollbar` is drawn inside the popover; 2 rows: none (or no thumb,
  as above).
- The existing shortcuts and banner tests pass unedited.

Run: `cargo test -p fm-ui widgets`, then `cargo test --workspace`.

## States covered

- Tag: plain and strong, in a normal and a semibold parent.
- Banner: with and without a path, short and long path, with Dismiss and
  Details (the path sits between the message and Details).
- Shortcuts popover: fits (no bar), overflows (bar), dark and light (theme
  mapping only).
- No loading, empty or error state is involved: these are static widgets.

## Out of scope

- Any caller of `Banner::path` (U2: the Database Manager's notices and its
  open-failure banner). The Schedule result banner's path stays as it is
  (an accepted gap until its model splits sentence and path).
- Scrollbars anywhere else (menus, pickers, panes).
- The Database Manager's table list, sheet and header (U2, U4).
- Any copy, token or icon change.
