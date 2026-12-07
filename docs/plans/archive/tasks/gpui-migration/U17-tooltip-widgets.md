# U17 — fm-ui: tooltip composition, disabled reasons, help tooltip and focus tip

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the ui-designer.
Project: gpui-migration (explanatory tooltips)   Depends on: **gpui-migration M14 items 1–2: `fm_ui::text::{button_tooltip, disclosure_tooltip, DISMISS_TOOLTIP, DETAILS_WHAT, SHORTCUTS_TOOLTIP, CANCEL_TOOLTIP}` and `fm_ui::probe::{record_control, controls, Control, Recorded}`.** Stop and report if any is missing. Blocks: gpui-migration U18–U20, pipeline-dbcheck U4, dbmanager U18–U20.

Amended 2026-12-04 to match M14's probe API (ui-designer): `record_control` is a wrapper element that
records at prepaint, not a call made while the button is built (item 1,
items 2 and 5, the API section and the acceptance criteria).

## Goal

Give fm-ui's shared widgets what the whole-app tooltip work needs:
composed tooltips with disabled reasons, recorded controls for tests,
tooltips on disclosures, banners, the shortcuts help button and dialogs,
and two new widgets for field help (a wrapping help tooltip and a focus
tip), then document them in `DESIGN.md`.

## Context

### The request (the human, 2026-12-04)

"I want the ability to add tooltips to fields in the toml. Also add
tooltips to the buttons to explain them". Answered by the human, by
direct answer: (1) **"Tooltip on the label"**: a Database Manager config
field can set `tooltip = "…"`; hovering the field's label, or focusing its
editor, shows the text; labels with help get a subtle dotted underline;
nothing else changes on screen. (2) **"Whole app"**: every button in every
tool and the app chrome gets an explanatory tooltip. The tools' tasks
wire the copy; this task builds the shared parts.

### Facts checked in the pinned crates

- gpui-component 0.10.0 `Button` attaches its tooltip whatever its state
  (`button.rs`, the `.map(|this| … managed_tooltip_with …)` after the
  disabled styling), so a disabled button's tooltip shows on hover. Its
  tooltip is built inside the button as `Tooltip::new(text)` with no width:
  a button tooltip cannot wrap. That is why the copy has a 60-character
  limit, and why field help needs its own builder.
- gpui lays a tooltip out with `AvailableSpace::min_size()`, and gpui's
  text wraps only with a definite width, so `max_w` alone does not wrap
  (it may, but do not rely on it): give long help text a definite width.
- Tooltips show on hover only; there is no focus tooltip. Field help on
  focus is therefore our own floating element (the focus tip).
- `Tooltip::element(builder)` and `Tooltip` being `Styled` exist in
  gpui-component 0.10.0 (`tooltip.rs`).

### The composition rule (implemented by the backend in `fm_ui::text`)

`button_tooltip(what: Option<&str>, reason: Option<&str>, keys:
Option<&str>) -> Option<String>`: `what`, then `reason`, then
"Shortcut: {keys}", joined with ". "; a part already ending in ".", "…",
"?" or "!" gets no second mark; no final period; `None` when all three are
`None`. `disclosure_tooltip(open, what)` is "Show {what}" / "Hide
{what}".

### What to build

1. **`FmButton`** (`widgets/button.rs`)
   - `pub fn reason(mut self, reason: Option<impl Into<SharedString>>) ->
     Self`: stored; part of the tooltip **only while** the button is
     disabled or busy.
   - `tooltip_text()` becomes `fm_ui::text::button_tooltip(tooltip,
     reason_if_inert, shortcut)`. Existing callers that set only a tooltip
     or only a shortcut get exactly today's text (the backend keeps
     `shortcut_tooltip`'s forms; your existing tests stay).
   - **Recording the control.** M14's API is
     `record_control<E: IntoElement>(element: E, id: impl
     Into<SharedString>, tooltip: Option<SharedString>)`: it returns
     `element` wrapped in `Recorded<E::Element>`, which records
     `Control { id, tooltip }` at **prepaint** (test and `test-support`
     builds); in a release build it returns `element.into_element()`
     unchanged. Call it unconditionally (both cfgs have it). It must be a
     wrapper: views render during layout, before the Shell's
     `begin_frame` runs in prepaint, so anything recorded while the
     button is built would carry the previous frame's stamp and never
     show up in `controls()`.
   - `impl RenderOnce for FmButton`: take `let id = self.id.to_string();`
     and `let tooltip = self.tooltip_text();` (already
     `Option<SharedString>`) first, then return
     `crate::probe::record_control(self.into_button(cx), id, tooltip)`. So every `FmButton` drawn as an
     element (including the dialog's, the banner's, the disclosure
     toggle) is recorded once, tagged or not; `FmButton::tag` keeps
     wrapping the `FmButton` itself, so the tag stays outside the record.
   - `into_button` does **not** record (it returns a `Button`, which a
     gpui-component `Popover::trigger` needs as is: the trigger must be
     `Selectable`, which a wrapper is not). Say so in its doc comment: a
     caller that hands the `Button` to a popover records the control by
     wrapping its own whole element in `record_control`, with the
     button's id and `tooltip_text()`. Inside fm-ui those callers are
     `MenuButton` (item 2) and `ShortcutsHelp` (item 5); the Database
     Manager's reference picker (`picker.rs`) is dbmanager U20's.
2. **`MenuButton`** (`widgets/menu_button.rs`): `.reason(..)` passed to its
   trigger. Record the trigger by wrapping the **whole element** the menu
   button returns (the `div` around the popover, today passed to
   `tag_with_tooltip`): `record_control(wrapper, id, tooltip)` with the
   trigger's id and its `tooltip_text()` (so the reason is in it), inside
   the existing tag: `tag_with_tooltip(record_control(wrapper, id.clone(),
   tooltip.clone()), id, tooltip)`. The empty menu (no items, today an
   empty `div`) records nothing.
3. **`Disclosure`** (`widgets/disclosure.rs`): `.tooltip_what(what)`:
   the toggle's tooltip is `disclosure_tooltip(self.open, what)`;
   `pub fn tag(self, name)` (test and `test-support`: tags the **toggle**
   through `FmButton::tag`, so `probe::tooltip(name)` reads it; release:
   pass-through), shadowing the blanket `Tag::tag` as `FmButton::tag` does.
   Callers that use the blanket tag today keep compiling (they now record
   the toggle's bounds instead of the whole disclosure's; check the
   dbmanager tests that read a disclosure tag's bounds, and keep them
   green — if one needs the whole block's bounds, keep the blanket tag on
   a wrapper `div` instead and say so in your report).
4. **`Banner`** (`widgets/banner.rs`): Dismiss stays icon-only with the
   accessible name "Dismiss" and tooltip `fm_ui::text::DISMISS_TOOLTIP`;
   the Details toggle gets `.tooltip_what(fm_ui::text::DETAILS_WHAT)`.
5. **`ShortcutsHelp`** (`widgets/shortcuts_help.rs`): the trigger's
   tooltip `fm_ui::text::SHORTCUTS_TOOLTIP`. Its trigger also goes to a
   `Popover` through `into_button`, so wrap the whole element it returns
   in `record_control(element, id, Some(SHORTCUTS_TOOLTIP.into()))`
   (keep any tag it has outside the record).
6. **Confirm dialog** (`widgets/dialog.rs`): `ConfirmSpec::confirm_tooltip
   (text)` and `ConfirmSpec::cancel_tooltip(text)` (builder methods; do
   **not** add a field to `ConfirmButton`, whose struct literals are in
   every tool); Cancel's default tooltip is `fm_ui::text::CANCEL_TOOLTIP`;
   the confirm button has no tooltip unless set.
7. **Help tooltip** (new `widgets/help.rs`, exported from `widgets`):
   `pub fn help_tooltip(text: SharedString) -> impl Fn(&mut Window, &mut
   App) -> AnyView + 'static`. It builds gpui-component's `Tooltip`
   (`Tooltip::element`) so its box, fill, border, radius and text size are
   gpui-component's own, the same as every button tooltip. The text keeps
   its line breaks. When its widest line, shaped at the tooltip's text size
   (`window.text_system()`), is wider than `HELP_MAX_WIDTH = 360.0` px, the
   text gets that definite width and wraps (`whitespace_normal`); shorter
   text keeps its natural width.
8. **Focus tip** (same file): `FocusTip::new(text)`, an element the field
   draws while its editor has focus. It draws the same box as the help
   tooltip (reuse the tooltip's look: copy gpui-component's tooltip styling
   through `cx.theme()` — popover fill, `border`, `radius`, `text_sm`,
   `shadow_md` — or render the `Tooltip` view itself inside, whichever
   keeps the two identical), inside `deferred(anchored())` with no
   explicit position, so it is anchored where it is laid out: the caller
   puts it as the **first child of the label**, and the tip's bottom-left
   sits on the label's top-left (`anchor(Corner::BottomLeft)`),
   `snap_to_window`, flipping below the label when it does not fit above
   (if `anchored`'s own fit logic cannot flip to below the label's
   bottom, take the label's height as an offset; report what you chose). No focus handle, no pointer events
   (`occlude` off; it must never swallow a click), no delay, no
   animation. Tag it in test builds: `FocusTip::tag(name)`, so tests can
   find it.
9. **`DESIGN.md`**: Buttons: the reason rule and the composition, with one
   example; Menu button: `.reason`; Disclosure: its tooltip; Banners: the
   Dismiss tooltip "Hide this message"; Confirmation dialog: the
   tooltips; a new **"Help text"** entry under Components: "a 1 px dashed
   `text_muted` underline under a label's text marks a label with help
   (a solid underline marks a link); hover shows the help tooltip, which
   wraps at 360 px; while the field has focus, the focus tip shows the
   same box above the label". Keep `theme::design_md_matches_tokens`
   green (no token changes).

### Tokens

None added or changed. `text_muted` is used by the tool tasks for the
underline; the tooltip box is gpui-component's (its popover colours come
from our palette mapping already).

### Component inventory (this task)

| Component | File | Shared | States |
| --- | --- | --- | --- |
| `FmButton` | `widgets/button.rs` | shared | enabled / disabled with reason / busy with reason / icon-only / with shortcut |
| `MenuButton` | `widgets/menu_button.rs` | shared | closed / open / disabled with reason |
| `Disclosure` | `widgets/disclosure.rs` | shared | closed ("Show …") / open ("Hide …") |
| `Banner` | `widgets/banner.rs` | shared | dismiss / details / action |
| `ShortcutsHelp` | `widgets/shortcuts_help.rs` | shared | closed / open |
| Confirm dialog | `widgets/dialog.rs` | shared | confirm / single-button / busy |
| `help_tooltip`, `FocusTip` | `widgets/help.rs` (new) | shared | short / wrapped / multi-line; above / flipped |

### API you call (backend; read only)

`crates/fm-ui/src/text.rs`: `button_tooltip`, `shortcut_tooltip`,
`disclosure_tooltip`, `DISMISS_TOOLTIP`, `DETAILS_WHAT`,
`SHORTCUTS_TOOLTIP`, `CANCEL_TOOLTIP`, `CANCEL`.
`crates/fm-ui/src/probe.rs`: `record_control(element, id, tooltip) ->
Recorded<E::Element>` (release: `E::Element`), `controls() ->
Vec<Control>` (the latest frame's records, in prepaint order, duplicates
kept), `Control { id: String, tooltip: Option<String> }`,
`tag_with_tooltip`, `tooltip`, `reset`.

## Files

Edit: `crates/fm-ui/src/widgets/{button.rs, menu_button.rs,
disclosure.rs, banner.rs, shortcuts_help.rs, dialog.rs, mod.rs,
tests.rs}`; create `crates/fm-ui/src/widgets/help.rs`; edit `DESIGN.md`.

Do not touch: `crates/fm-ui/src/{text.rs, probe.rs, lib.rs}` (backend:
report a gap), `theme/` (no token change), any tool or app view (the
tools' tasks wire the copy), `PRODUCT.md`, `docs/`, `CLAUDE.md`.

## Skill

`/impeccable critique` cannot run on this task (no screenshot of a hover
state exists and Windows renders are owed to layout L6). Read
`reference/craft-floor.md` before editing; extend the established world
(`DESIGN.md`), do not run `shape`.

## Acceptance criteria

- `button("b", "Open").tooltip("Choose a file").shortcut("Ctrl+O")`
  gives "Choose a file. Shortcut: Ctrl+O"; with `.disabled(true)
  .reason(Some("Wait for the save to finish"))` it gives "Choose a file.
  Wait for the save to finish. Shortcut: Ctrl+O"; enabled, the reason is
  not shown; `.busy(true)` shows it.
- A disabled button's tooltip is still recorded by `probe::tooltip` and
  shown on hover (VisualTestContext: hover a disabled button and see the
  tooltip view).
- `probe::controls()` lists every `FmButton` drawn in the latest frame,
  tagged or not, including a `MenuButton` trigger, a disclosure toggle,
  the shortcuts help button, a banner's dismiss and a dialog's two
  buttons, with their composed tooltips; each exactly once (a menu
  button's or the help button's trigger is not listed twice), with the
  button's own id. After a redraw without one of them, it is gone.
- Wrapping keeps identity: the existing tests that read a button's
  `probe::a11y_label`, its tag's bounds and tooltip, and focus by
  `track_focus` stay green.
- A disclosure's toggle tooltip is "Show {what}" closed and "Hide {what}"
  open; `Disclosure::tag(name)` makes `probe::tooltip(name)` return it.
- A banner's Dismiss tooltip is `DISMISS_TOOLTIP`, its accessible name
  "Dismiss"; its Details toggle says "Show the technical detail".
- The shortcuts help button's tooltip is `SHORTCUTS_TOOLTIP`.
- A dialog with `.confirm_tooltip(a).cancel_tooltip(b)` shows `a` and `b`;
  without `cancel_tooltip`, Cancel shows `CANCEL_TOOLTIP`.
- `help_tooltip` with a 30-character text is one line narrower than
  360 px; with a 300-character text it is 360 px wide (content) and
  several lines; a text with "\n" shows two lines.
- `FocusTip` draws above its anchor; with the anchor near the window's
  top it draws below it; it never takes focus (focus stays where it was
  after it appears) and a click on it reaches what is under it.
- Keyboard: no widget gains or loses a Tab stop.
- `DESIGN.md` describes all of the above; `cargo test -p fm-ui` green.

## Tests proving completion

In `crates/fm-ui/src/widgets/tests.rs` (and the unit tests in
`button.rs`): `reason_shows_only_when_inert`,
`tooltip_composition_with_reason_and_shortcut`,
`disabled_button_tooltip_shows_on_hover`, `controls_lists_every_button`,
`controls_lists_popover_triggers_once`,
`disclosure_tooltip_follows_open`, `disclosure_tag_records_tooltip`,
`banner_dismiss_and_details_tooltips`, `shortcuts_help_tooltip`,
`dialog_button_tooltips`, `help_tooltip_wraps_long_text`,
`help_tooltip_keeps_line_breaks`, `focus_tip_flips_and_takes_no_focus`.

```sh
cargo test -p fm-ui
cargo clippy -p fm-ui --all-targets -- -D warnings
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

(The workspace clippy and `cargo test --workspace` must stay green: every
tool still builds, since nothing a caller uses changes signature.)

## States covered

Buttons: enabled, disabled with and without a reason, busy, icon-only.
Disclosure: closed, open. Dialog: confirm, single-button, busy. Help
tooltip: short, wrapped, multi-line. Focus tip: above, flipped. There is
no loading, empty or error state in these widgets.

## Out of scope

The copy of any tool (their tasks); the dashed label underline and the
field-help wiring (dbmanager U18); screenshots (no hover state is
captured); any token change.
