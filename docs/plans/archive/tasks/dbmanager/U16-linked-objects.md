# U16 — Database Manager: the Linked objects section and the save bar's jump links

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to running M21, then U15, then U16). Proposed (2026-12-03, ui-designer)
Amended 2026-12-04 after U15 review (of c4f1efd): two lines under "Out of scope" (Escape revert on a reference field is task U17; dead copy and test-only model API are a planner request). Nothing to build here changed.
Amended 2026-12-04 after U16 review (of a939db0): the plan now matches the code in four places, nothing to build changed. (1) `add_link_opens_an_empty_relation` takes Down, Down, Enter (Down opens the menu with Genres selected). (2) The config-reload acceptance line follows Context: the guard is gone and `has_notice` is `state.notice().is_some()`. (3) "Existing tests" records the two justified rewrites (`read_only_relation_has_no_checkboxes`, `create_form_keeps_its_bar_and_has_no_checklists`). (4) The Read-only tag follows the relation's own mode, also on a sheet with no draft; only an editable relation on a no-draft sheet shows neither.
Project: dbmanager (GPUI: gpui-migration)   Depends on: layout L3 (landed: the app is `crates/filemanager`, the shared UI (theme, widgets, probe, `fm_ui::text`) is `crates/fm-ui`, the harness is `crates/fm-shoot`), **U15 (must have landed: `view/section.rs`, the Fields section, the checklist's header with summary and chip, `Tag::strong`, `IconName::Pencil`)**, **dbmanager M21** (`docs/plans/tasks/dbmanager/M21-sections-and-linked-objects-contract.md`, its §3–§7: everything marked *(M21)* under "Model and copy", the fixture, and `config_reload_kind`). Stop and report if either is missing.

**`CLAUDE.md` is behind the code here, on purpose.** Its Status still says
the Database Manager's views are read-only, and its `view/` list lacks
several files. That drift is accepted until gpui-migration M13. Where
`CLAUDE.md` and the code disagree about these views, the code is right; do
not edit `CLAUDE.md`.

## Goal

Replace the per-relation checklists and Referenced by with one **Linked
objects** section, where a many-to-many relation with links is a group of
followable links that opens in place into its checklist editor, an empty
one waits under **Add link to…**, and the save bar's summary names each
place with changes as a jump link to it.

## Context

### Why (the human's words)

First request: "That database manager foreign key linking is a little
difficult to tell what exactly is changing. Make sure that there is a
clear differentiation for sections." (U15 did the row-level part.)

Second request (2026-12-03): "Hide many to many tables with no data. If
there is data, show it in the parent linked children section." The human
then answered, by direct answer:

1. Adding the first link to a hidden empty relation: **an "Add link to…"
   control** — empty many-to-many relations are collapsed into one small
   control (a menu listing the hidden relations); picking one opens that
   relation's checklist. Nothing is lost.
2. Where a relation with links appears: **in Referenced by, renamed
   "Linked objects"** — linked objects show as a group there, as
   followable links with their count; editing (add/remove, link fields)
   opens from that group.
3. (Earlier.) The save bar's section names are **jump links**: each moves
   focus to its place on the sheet, adding Tab stops to the save bar.
4. (2026-12-04.) An empty reverse group ("Books · via Author · none"):
   **hide it too** — Linked objects shows only what is actually linked;
   with nothing linked at all it shows "Nothing is linked yet."

Today (`view/sheet.rs`): after the Fields section (U15), each
many-to-many relation is a full checklist (`view/checklist.rs`, one block
per relation, `h2` header, toolbar, a page of every object on the other
side), linked or not; then Referenced by (`view/referenced_by.rs`: an
`h2` and one `Disclosure` per reverse relation). The save bar
(`view/save_bar.rs`) says "3 unsaved changes" without saying where.

### The design (brief excerpt)

Operate mode inside the established world ("The Packing List",
`DESIGN.md`): flat, tonal, 1 px rules, no cards, no tinted rows, no side
stripes, every state a word, never colour alone. The sheet has two
chapters, **Fields** and **Linked objects**, each a full-width rule and an
`h2`. Inside Linked objects, groups read like Referenced by's disclosures
today: a summary you open to see followable links. A many-to-many group
also offers **Edit links**, which turns it, in place, into the checklist
editor. A relation the user is working in never disappears. Only what is
linked is shown: an empty many-to-many relation waits under Add link to…,
and an empty reverse relation is not drawn at all.

**Sheet order** (`view/sheet.rs`): sheet header, error summary, conflict
panel (as today), the Fields section (U15), then the **Linked objects
section**. The per-relation `checklist(..)` children and the
`referenced_by(..)` child are removed from the sheet; both are drawn
inside Linked objects now.

**When a many-to-many relation is shown.** The model decides
(`model.link_group(relation)`); the view draws its answer:

| The relation | `LinkGroup` | Add link to… lists it |
| --- | --- | --- |
| its editor is open (the user opened it, or it holds a staged change or a link conflict) | `Editing` | no |
| saved links > 0 (the count the object was read with) | `Viewing` | no |
| no saved links, editable here | `Hidden` | yes (`model.addable_relations()`) |
| no saved links, read-only relation, or a sheet with no draft (read-only table, lookup table, read-only config) | `Hidden` | no |

The model keeps an editor open across Save of an existing object, Discard
changes and Reload, and closes it only through `close_link_editor` (Done)
or when the sheet shows another object, a new create form, or the object
just created. So a relation opened from Add link to… and left clean stays
on screen, editing and empty, until Done or leaving the object; then it
hides and is offered again. The create form has no saved links: every
relation is hidden or editing.

**Linked objects section** (`view/linked_objects.rs`, new; debug selector
`db-section-linked`).

- Drawn when the shown table has at least one many-to-many relation (the
  relations `checklist::read` returns, i.e. `TableView.many_to_many`
  non-empty) or `body.refs` is non-empty (the loaded object's table has a
  reverse relation, whatever its count; `body.refs` is empty on the
  create form). Absent only when the table has neither. So a sheet whose
  relations are all empty still draws the section: its header (with Add
  link to… when it lists any) and "Nothing is linked yet."
- Framed with U15's `section(..)`: the rule, `SPACE_3`, the header row,
  `SPACE_3`, the content; `SPACE_5` above the rule (as Fields).
- **Header row:** `h2(text::LINKED_OBJECTS_HEADING)` ("Linked objects");
  a `flex_1` spacer; **Add link to…** (below). The row wraps (Add link
  to… goes under the title when narrow). No chip here. The heading is
  not focusable.
- **Under the header**, `small_muted`: when at least one group is drawn,
  `text::LINKED_OBJECTS_NOTE` ("Objects connected to this one. Open one to
  go to it."), or `text::LINKED_OBJECTS_NOTE_VIA` (the same plus "A group
  "via" a field is changed on the other object's sheet.") when a reverse
  group is **drawn** (count above 0; a hidden, empty reverse relation
  does not count, so the "via" sentence only shows beside a "via" group
  on screen); when no group is drawn, `text::NOTHING_LINKED_YET`
  ("Nothing is linked yet."). Debug selectors `db-linked-note`,
  `db-linked-empty`.
- **Groups**, a `v_flex` with `SPACE_3` gaps: first the many-to-many
  relations whose `link_group` is not `Hidden`, in `TableView.many_to_many`
  order (the order `checklist::read` returns); then the reverse groups
  whose `RefData.count > 0`, in `body.refs` order (as today). The kinds are told apart by words and
  controls: a many-to-many summary ends in "linked" and carries Edit
  links or a Read-only tag; a reverse summary names its field ("Books ·
  via Author · 2").

**A many-to-many group, viewing** (`LinkGroup::Viewing`; container
`db-group-<relation>`, `Role::Group`, accessible name the heading;
`<relation>` is the full relation name, e.g. `m2m:book_genre`).

- Header row (`flex_wrap`, `items_center`, `SPACE_2` gaps):
  - `Disclosure::new("db-linked-<relation>", text::m2m_group_title(heading, linked))`
    ("Genres · 3 linked"; `linked` = `link_counts(relation).linked`),
    `.open(list is open)`, `.track_focus(toggle handle)`, `on_toggle` →
    `open_linked` / `close_linked`; tag `db-linked-<relation>`.
  - Editable here (`M2mView.mode != ReadOnly` and `model.draft()` is
    `Some`): **Edit links** — `button("db-m2m-<relation>-edit",
    text::EDIT_LINKS).quiet().icon(IconName::Pencil)`, tooltip
    `text::edit_links_tooltip(heading)` ("Add, remove or change Genres
    links"), on click `open_link_editor(relation)`; tag and debug
    selector `db-m2m-<relation>-edit`. While saving: disabled, tooltip
    `text::REASON_SAVING`.
  - A read-only relation (`M2mView.mode == ReadOnly`):
    `tag(text::READ_ONLY, Some(IconName::Lock))` instead, whether or not
    the sheet has a draft (the tag states the relation's own mode). An
    editable relation on a sheet with no draft (read-only table, lookup
    table, read-only config) shows neither: the sheet header already says
    why.
- The disclosure's content (open): `model.linked_list(relation)` items as
  followable links exactly as Referenced by draws its items
  (`reference_link` + `underlined`, `text::open_object_label(label,
  other_display)`, on click `open_object(other_table, key)`, disabled while
  saving with `REASON_SAVING`), indented `SPACE_3`, `SPACE_1` apart; then
  "Loading…" (`text::LOADING_MORE`) while loading, a failed read's
  sentence (`ViewError::copy`) with **Try again** (`retry_linked`), and
  **Show n more** (`text::show_n_more(n)`, `show_more_linked`) while
  `items.len() < total`. Tags `db-linked-<relation>-item-<i>`,
  `db-linked-retry-<relation>`, `db-linked-more-<relation>`. Factor the
  item list out of `referenced_by.rs` and use it for both.

**A many-to-many group, editing** (`LinkGroup::Editing`; same container
`db-group-<relation>`).

- **Header row** — the group's **focusable heading**,
  `db-group-<relation>-heading` (tag and debug selector): it tracks a
  `FocusHandle` made with `tab_stop(false)` (Tab and F6 never land on it;
  focus hints and jump links do), `Role::Heading`, accessible name the
  heading text; it always carries a 2 px border, transparent
  (`gpui::transparent_black()`) until it has focus and `focus_ring` while
  it has, `RADIUS`, `SPACE_1` padding and an equal negative horizontal
  margin (`-SPACE_1`), so its text stays aligned and focusing it moves
  nothing. Inside (`flex_wrap`, `items_center`, `SPACE_2` gaps):
  - the heading in body text at `FontWeight::SEMIBOLD` (not `h2`);
  - the summary `text::linked_count(linked)`, `small_muted`, `tabular`;
  - the chip `tag(text::link_changes(..), Some(IconName::Pencil)).strong()`
    when `link_changes` returns `Some` (U15 already draws these two; move
    them here);
  - **Done** — `button("db-m2m-<relation>-done", text::LINKS_DONE).quiet()`,
    tooltip `text::links_done_tooltip(heading)` ("Close the Genres list"),
    on click `close_link_editor(relation)`; disabled while the relation
    has a staged change (`!staged_rows(relation).is_empty()`) or a link
    conflict (`link_conflict(relation).is_some()`), tooltip then
    `text::links_done_blocked(heading)` ("Save or undo the Genres changes
    first"); disabled while saving, tooltip `REASON_SAVING`. Tag and debug
    selector `db-m2m-<relation>-done`.
- **The editor**, `SPACE_2` under the header and indented `SPACE_3`
  (`pl`): today's checklist (`checklist.rs`) without its header: the
  link-conflict banner, the off-page group, the toolbar, the read error,
  the list, in that order (U15's order). Keep the element
  `db-m2m-<relation>` (`Role::Group`, its tag and debug selector) around
  these; every `db-m2m-<relation>-…` tag inside is unchanged. Rename
  `checklist(..)` to `editor(..)` (or keep the name) and drop its header;
  the h2 and the U15 header row are gone from it. Rows, stage tags, link
  fields, "Was", Undo, Open, removal notes, paging keys: unchanged.
- No group draws a rule or an `h2` of its own.

**Add link to…** (in the section's header row).

- `MenuButton::new("db-add-link", text::ADD_LINK_TO)` ("Add link to…"),
  `.tooltip(text::ADD_LINK_TOOLTIP)` ("Pick a list with no links yet to
  add its first link"), `.track_focus(add-link handle)`,
  `.disabled(model.saving())` (and then the tooltip
  `text::REASON_SAVING` instead), `.items(..)`: one `MenuItem` per
  `addable_relations()` entry, label `M2mView.heading`, no detail, no
  tooltip; `.on_select(i)` → `open_link_editor(relations[i].relation)`.
  With no items, `MenuButton` draws nothing. Tag `db-add-link`; rows
  `db-add-link-item-<n>` (the widget's own).
- Keyboard is the menu's own (Enter, Space or Down opens; Up, Down, Home,
  End move; Enter picks; Escape closes and returns focus to the trigger;
  Tab closes).

**Reverse groups** (`view/referenced_by.rs`): the `Disclosure`s of today
(titles `text::refby_title`, items, Show more, Try again, every
`db-refby-…` tag), **only for a relation whose `RefData.count > 0`**. A
relation with a count of 0 draws nothing: today's muted "… · none" line
and its `db-refby-<relation>` debug selector are removed (the one
existing selector this task removes). The function returns the drawn
groups only — the wrapper with `h2(text::REFERENCED_BY)` is removed (the
section header replaces it). `text::REFERENCED_BY` and
`text::REFERENCED_BY_NONE` are then unused by views (the planner removes
them later; do not touch `text.rs`); a test that asserts
`REFERENCED_BY` changes to `LINKED_OBJECTS_HEADING` where it means the
section heading.

- **Which count:** `RefData.count`, the count the object was read with
  (`ObjectView.referenced_by`, as today's title uses). Filter in the view;
  `values.rs` keeps every relation in `body.refs` (the section's "drawn
  when" rule needs them). A reverse group therefore appears or hides only
  when the object is read again (a save, Reload, the config watcher's
  reload, returning to the object), never as pages load.
- **Mid-read:** an open group with a page in flight stays drawn while its
  count is above 0, whatever the pages return (an empty page leaves it as
  today). If a re-read makes the count 0, the group hides even with a
  read in flight; whatever arrives later is not drawn. Focus that was in
  it goes to the sheet's heading by the lost-focus rule (Focus, below).
- The model already refuses to open a list with a count of 0
  (`open_referenced_by`); nothing to add there.

**Focus** (`view/mod.rs`).

- `FocusHint::LinkEditor { relation }` (after Edit links or an Add link
  to… pick): when the group is drawn editing, focus its search input
  (`Checklists::search(relation)`, made public for this; the input exists
  as soon as the relation is synced) when the other table is searchable
  (`Section.searchable`), else its heading handle. Apply it after the
  render that draws the group (as `SheetHeading` waits for the sheet);
  the `MenuButton` hands focus back to its trigger as it closes, so the
  hint must win over that (apply it on the frame after `on_select`).
- `FocusHint::LinkGroup { relation }` (after Done): the group's
  disclosure toggle handle when the group is drawn (viewing); else the
  Add link to… trigger handle when drawn; else the sheet's heading.
- **Lost focus:** in `render`, beside the existing Save / Discard changes
  rule, when no hint is pending: if a handle the view keeps for a group
  (toggle, heading, Edit links, Done; or the group container's handle,
  tracked with `tab_stop(false)`, by `contains_focused`), the Add link
  to… trigger, or a jump link had focus in the last frame and is not
  drawn now, set `pending_hint = Some(FocusHint::SheetHeading)`. Reverse
  groups count as groups here: each drawn reverse group's container
  tracks a `tab_stop(false)` handle too (keyed by relation), so focus on
  its toggle or one of its links is caught when the group hides. (Cases:
  a save that empties a relation the user then closes; a reload or config
  change that hides a relation; a re-read that finds a reverse count of
  0; a jump link whose place became clean.)
- Handles: per relation, kept in `Checklists` (made in `sync`, keyed by
  relation, like the search inputs): the toggle, the heading, the group
  container; per reverse relation, its group container (kept beside them,
  keyed by relation); in `DbmanagerView`: the Add link to… trigger, the Fields
  heading, one per jump link (keyed by `SectionKey`), and a `ScrollHandle`
  for `db-sheet-scroll`. `Handles` gains what the sheet and bar need.

**Fields heading.** U15's Fields header row becomes a focusable heading
exactly like an editing group's (same border, padding, margin,
`tab_stop(false)`, `Role::Heading`); tag and debug selector
`db-section-fields-heading`; `section(..)` gains a `heading_focus:
Option<&FocusHandle>` (and an anchor, if you take that route) for it.

**Save bar** (`view/save_bar.rs`).

- `SaveBarData` gains `parts: Vec<SavePart>`, `SavePart { section:
  SectionKey, name: String, count: usize }` with `SectionKey::{Fields,
  Relation(String)}` (view-local types): `(Fields, text::FIELDS_HEADING,
  changed fields)` then, per many-to-many relation in
  `TableView.many_to_many` order, `(Relation(name), M2mView.heading,
  to_add + to_remove + to_update)`, keeping only non-zero parts; empty on
  the create form.
- `status()` (the status element's accessible name, and the whole text
  when there are no jump links) for an unblocked, not saving, dirty,
  existing object is `text::unsaved_summary(count, &pairs)` ("3 unsaved
  changes · Fields 1 · Genres 2"). Clean, blocked, saving and the create
  form are as today.
- **Visible status, dirty existing object, not blocked, not saving:** a
  wrapping `h_flex` (`flex_wrap`, `items_center`, `SPACE_1` gaps,
  `min_w_0`) inside `db-save-status`:
  `tabular(body(text::unsaved_count(count)))`, then per part a
  `muted(text::SAVE_BAR_SEPARATOR)` ("·") and the part's **jump link**.
- **Jump link:** `button(id, text::section_changes(&name, count)).quiet().shrink()`,
  `.tooltip(text::go_to_section_tooltip(&name, count))` ("Go to Genres (2
  unsaved changes)"), `.track_focus(handle)`, id, debug selector and probe
  tag `db-save-jump-fields` or `db-save-jump-m2m-<relation>`. No shortcut.
- **Tab order in the bar:** the jump links left to right, then Discard
  changes, then Save; Shift+Tab reverses.
- **Activation** (click, Enter, Space), `DbmanagerView::jump_to_section(&SectionKey, window, cx)`:
  1. scroll `db-sheet-scroll` (`view/workspace.rs`) so the target's top
     (the Fields section's rule; a relation's group header row) is at its
     top edge, or as far as the scroll range allows; the same way whether
     or not it was in view; no animation. Suggested route: the
     `ScrollHandle` tracked on `db-sheet-scroll` and a
     `gpui::ScrollAnchor::for_handle(..)` per target set with
     `.anchor_scroll(Some(..))`; `anchor.scroll_to(window, cx)`. Any
     route that meets the tests is fine.
  2. focus the target heading: the Fields heading, or
     `db-group-<relation>-heading` (a relation with changes is always
     editing, so it is drawn).
- `db-sheet-scroll` gains the probe tag `db-sheet-scroll` (and the debug
  selector) so tests can read its bounds.

**Tab order in Linked objects:** Add link to… → per many-to-many group:
viewing: toggle → Edit links → (open) its links, Show more or Try again;
editing: Done → the editor's controls in today's order → per drawn
reverse group (count above 0): toggle → its links. F6 regions unchanged; PageUp/PageDown in an
editor's list unchanged. No new shortcut.

**Config-reload notice check** (`view/banners.rs`, ~lines 131-139, in
the function that plans the banners). Today it compares
`config_reloaded_notice()` with `text::CONFIG_RELOADED` to tell a plain
"The config was reloaded." notice from one that lists removed changes,
and hides only the plain one while the config fails closed (the
`fail_closed && plain_reload` guard). M21 adds
`model.config_reload_kind() -> Option<ConfigReloadKind>` and makes the
model itself drop a plain reload notice when the config fails closed (a
notice that lists removed or discarded changes, or a gone object, stays,
shown alongside the failed-closed banner). So:

- replace the text comparison with `config_reload_kind() ==
  Some(ConfigReloadKind::Plain)`, and then remove the `fail_closed &&
  plain_reload` guard (and `plain_reload`, and `fail_closed` if nothing
  else there uses it): with M21 the model never holds a plain notice
  while failed closed, so `has_notice` is `state.notice().is_some()`.
  Update the comment above it to say the model drops that notice. If
  M21's drop is not in the model when you start, keep the guard over
  `config_reload_kind()` and report;
- `reload_to_fail_closed_replaces_the_notice_with_the_banner` (and the
  other notice tests in `view/tests.rs`) must pass unchanged.

**Not changed:** the sheet header, location bar, error summary (its items
target fields; a link issue's row is always in an open editor), conflict
panel, picker popover, delete dialog, the Fields section's content, the
checklist's rows and staging, keys and shortcuts, and the model.

### Tokens (all exist in `crates/fm-ui/src/theme/tokens.rs`; none added)

Colours through `fm_ui::theme::palette(cx)`: `border` (the section rule),
`text` (an editing group's heading, the chip), `text_muted` (summaries,
notes, the save bar's separators), `focus_ring` (a focused heading's
border). Spacing: `SPACE_1` (4), `SPACE_2` (8), `SPACE_3` (12),
`SPACE_5` (24). Type: `FONT_SIZE_SM` (notes, summaries), `FONT_SIZE_MD`
(body), `FONT_SIZE_LG` (`h2`), `FontWeight::SEMIBOLD`. `RADIUS`. No
literal colour, size or gap in a view.

### Shared components (`crates/fm-ui`, yours)

`widgets/menu_button.rs`:

- `MenuButton::track_focus(self, handle: &FocusHandle) -> Self`: the
  trigger tracks `handle`, so the view can focus it.
- `MenuButton::tooltip(self, text: impl Into<SharedString>) -> Self`: the
  trigger's tooltip (shown on hover, also when disabled) and the text
  `probe::tag_with_tooltip` records for the trigger (combined with a
  `shortcut` the way `FmButton` combines them, if both are set).
- Tests in `widgets/tests.rs`: a tracked handle focuses the trigger; the
  tooltip is recorded (`fm_ui::probe::tooltip("<id>")`).

### Component inventory (this task)

| Component | File | Shared? | States |
| --- | --- | --- | --- |
| Linked objects section | `view/linked_objects.rs` (new) | view-local | absent (no relation of either kind); nothing linked yet (with or without Add link to…); groups with note / note with "via" (only when a reverse group is drawn) |
| Many-to-many group, viewing | `view/linked_objects.rs` | view-local | closed, open, loading, more, error; editable (Edit links), read-only relation (tag, with or without a draft), editable relation with no draft (neither), saving (disabled) |
| Many-to-many group, editing | `view/linked_objects.rs` + `view/checklist.rs` (the editor) | view-local | clean (Done enabled), changed (chip, Done disabled), conflict, saving; heading focusable, focused; editor: loading, empty, no match, error, page, staged, off-page group |
| Add link to… | `view/linked_objects.rs` over `MenuButton` | view-local | absent (no items), closed, open, disabled (saving) |
| Reverse groups | `view/referenced_by.rs` | view-local | hidden (count 0), closed, loading, list, more, error; hides on a re-read to 0 (also mid-read) |
| Section frame (focusable heading added) | `view/section.rs` | view-local | heading focusable or not, focused |
| Save bar status + jump links | `view/save_bar.rs` | view-local | clean, dirty (count + jump links), blocked, saving, create; jump link: rest, hover, focus, truncated, vanished |
| `MenuButton::{track_focus, tooltip}` | `fm-ui/src/widgets/menu_button.rs` | shared | tooltip, disabled with tooltip, focused by handle |

### Model and copy (read only; `crates/filemanager/src/tools/dbmanager/`)

`model.rs`:

```rust
pub enum FocusHint { /* existing */ SheetHeading, ..,
    LinkEditor { relation: String },          // (M21)
    LinkGroup { relation: String } }          // (M21)
pub enum LinkGroup { Hidden, Viewing, Editing }   // (M21)
pub enum ConfigReloadKind { Plain, DroppedEdits, ChangedWhileEditing, ObjectGone }   // (M21)
pub struct LinkCounts { pub linked: u64, pub to_add: usize, pub to_remove: usize, pub to_update: usize }
pub struct RefList { pub open: bool, pub items: Vec<ObjectSummary>, pub total: u64,
                     pub loading: bool, pub error: Option<ViewError>, .. }
impl DbmanagerModel {
    pub fn link_group(&self, relation: &str) -> LinkGroup;                 // (M21)
    pub fn saved_link_count(&self, relation: &str) -> Option<u64>;        // (M21)
    pub fn link_editor_open(&self, relation: &str) -> bool;               // (M21)
    pub fn open_link_editor(&mut self, relation: &str, cx);               // (M21) sets LinkEditor
    pub fn close_link_editor(&mut self, relation: &str, cx);              // (M21) sets LinkGroup; no-op while changed
    pub fn addable_relations(&self) -> Vec<&M2mView>;                     // (M21)
    pub fn linked_list(&self, relation: &str) -> Option<&RefList>;        // (M21) items: ObjectSummary (key, label)
    pub fn config_reload_kind(&self) -> Option<ConfigReloadKind>;         // (M21)
    pub fn config_reloaded_notice(&self) -> Option<..>;                   // existing; no longer compared with copy
    pub fn open_linked(&mut self, relation: &str, cx);                    // (M21)
    pub fn close_linked(&mut self, relation: &str, cx);                   // (M21)
    pub fn show_more_linked(&mut self, relation: &str, cx);               // (M21)
    pub fn retry_linked(&mut self, relation: &str, cx);                   // (M21)
    pub fn link_counts(&self, relation: &str) -> LinkCounts;
    pub fn staged_rows(&self, relation: &str) -> Vec<StagedRow>;
    pub fn link_conflict(&self, relation: &str) -> Option<&LinkConflict>;
    pub fn dirty_count(&self) -> usize;
    pub fn saving(&self) -> bool;
    pub fn draft(&self) -> Option<&Draft>;
    pub fn table_view(&self, table: &str) -> Option<&TableView>;  // .many_to_many: Vec<M2mView>
    pub fn open_object(&mut self, table: &str, key: ObjectKey, cx);
    pub fn take_focus_hint(&mut self) -> Option<FocusHint>;
}
```

`M2mView` (fm-dbmanager): `relation`, `other_table`, `heading`, `mode:
RelationMode`, `link_fields`. `toggle_link`, `edit_link_field` and
`open_link_picker` also open the editor (M21), so a relation staged by a
test through the model is drawn editing. The open editors are a
model-level set (M21's private `link_editors`, not a field of
`M2mState`), so they survive a database Reload as well as Save, Discard
and a config reload; read them only through `link_editor_open` /
`link_group`. `open_link_editor` on a relation with no saved links resets
its query (no search, Linked only off, offset 0). Open viewing lists are
re-read after a save of the object and re-opened after a Reload; a list
whose relation's saved count became 0 is dropped (the group hides).

`text.rs` (existing): `READ_ONLY`, `REASON_SAVING`, `LOADING_MORE`,
`TRY_AGAIN`, `NOTHING_LINKED_YET`, `show_n_more(n)`, `open_object_label`,
`refby_title` (now only ever called with a count above 0 by a view),
`unsaved_count(n)`, `FIELDS_HEADING`, `linked_count`, `link_changes`.
Not used by any view after this task: `REFERENCED_BY`,
`REFERENCED_BY_NONE`, and (in `banners.rs`) the comparison with
`CONFIG_RELOADED` (the constant itself stays: the notice uses it). The
planner removes the unused ones later. *(M21)*:

- `LINKED_OBJECTS_HEADING` = "Linked objects";
- `LINKED_OBJECTS_NOTE` = "Objects connected to this one. Open one to go to it.";
- `LINKED_OBJECTS_NOTE_VIA` = "Objects connected to this one. Open one to go to it. A group “via” a field is changed on the other object’s sheet.";
- `ADD_LINK_TO` = "Add link to…"; `ADD_LINK_TOOLTIP` = "Pick a list with no links yet to add its first link";
- `m2m_group_title(&str, u64)` → "Genres · 3 linked";
- `EDIT_LINKS` = "Edit links"; `edit_links_tooltip(&str)` → "Add, remove or change Genres links";
- `LINKS_DONE` = "Done"; `links_done_tooltip(&str)` → "Close the Genres list"; `links_done_blocked(&str)` → "Save or undo the Genres changes first";
- `SAVE_BAR_SEPARATOR` = "·" (the middle dot alone);
- `section_changes(&str, usize)` → "Fields 1", "Genres 2";
- `go_to_section_tooltip(&str, usize)` → "Go to Fields (1 unsaved change)", "Go to Genres (2 unsaved changes)";
- `unsaved_summary(total, &[(String, usize)])` → "3 unsaved changes · Fields 1 · Genres 2".

`fixtures.rs` *(M21)*: `FixtureEnv::edit_config_genres_read_only()` (Genres
read-only from the book side).

Use these; write no sentence in a view. If one is missing, stop and
report.

## Files

Create:
- `crates/filemanager/src/tools/dbmanager/view/linked_objects.rs`
- `crates/filemanager/src/tools/dbmanager/view/tests/linked_objects.rs`

Edit:
- `view/sheet.rs` (the Linked objects child replaces the checklists and
  Referenced by; the Fields heading handle), `view/section.rs`
  (focusable heading), `view/checklist.rs` (the editor without header;
  handles in `Checklists`; `search` public), `view/referenced_by.rs`
  (groups only; shared item list), `view/save_bar.rs`,
  `view/workspace.rs` (`db-sheet-scroll`'s scroll handle and tag; `Data`
  gains the section's data; `Handles`);
- `view/mod.rs`: `mod linked_objects;`, the handles, `jump_to_section`,
  the two new hints, the lost-focus rule;
- `view/banners.rs`: the config-reload notice check (above);
- `view/tests.rs`: the line `mod linked_objects;`, a helper
  `edit_links(cx, relation)` (clicks `db-m2m-<relation>-edit` and draws),
  and existing tests that assert the Referenced by heading or the save
  bar's dirty status, updated to the new copy; `zero_count_relation_is_text`
  becomes `zero_count_reverse_relation_is_hidden` (same author "Nobody,
  Nemo": `body.refs` still holds the book relation with count 0, but
  `db-refby-<relation>` is not drawn, `db-linked-empty` shows
  `NOTHING_LINKED_YET`, and the model's `referenced_by` stays `None`;
  drop its `REFERENCED_BY_NONE` assertion);
- `view/tests/checklist.rs`, `view/tests/link_fields.rs`,
  `view/tests/picker.rs`, `view/tests/sections.rs`: where a test reaches
  a checklist control by clicking (not through the model), call
  `edit_links` first after opening the object; where it asserts a
  checklist's place on the sheet, assert it inside `db-group-<relation>`;
  change nothing else;
- `crates/fm-ui/src/widgets/menu_button.rs`, `widgets/tests.rs` (the
  `MenuButton` tests, and a test for the existing `FmButton::shrink()`,
  which the jump links use and which landed with U12 untested; do not
  change `button.rs` unless the test finds a bug, then report it).

Do not touch: `model.rs`, `draft.rs`, `text.rs`, `fixtures.rs` (report a
gap), `crates/fm-shoot/` (U14 adds the scenario steps), `theme/tokens.rs`,
`DESIGN.md` and `PRODUCT.md` (the ui-designer's, after this lands),
`docs/`, `CLAUDE.md`.

## Skill

`/impeccable` is the house method; here only `critique`, and only on
Windows.

1. Load context once with the skill's `impeccable context`
   (`--target crates/filemanager/src/tools/dbmanager/view/sheet.rs`).
2. Before the first edit, read the skill's `reference/craft-floor.md`.
   Extend the established world only: no new visual direction, no token,
   no shadow beyond the menu popover's own, no tint, no side stripe.
3. **On Windows only:** render `dbmanager-object`, `dbmanager-m2m`,
   `dbmanager-link-fields`, `dbmanager-referenced-by` (light and `--dark`;
   the m2m scenarios need their editor opened: if U14's scenarios do not
   yet click `db-m2m-<relation>-edit`, render by hand) and run
   `/impeccable critique` for: two chapters, not cards; many-to-many and
   "via" groups told apart at a glance; an editing group reads as one
   unit, not as a third section; Add link to… reads as a secondary action
   of the section; the save bar summary does not clip; jump links read as
   clickable without competing with Discard changes and Save; a focused
   heading's ring is as visible as a button's. Otherwise say in the PR,
   under "Owed (Windows)", that this critique is owed to U14's critique
   run.

## Acceptance criteria

- A loaded sheet draws, in order, `db-section-fields` then
  `db-section-linked`; no `h2` "Referenced by" and no checklist outside
  `db-section-linked`.
- Book 1 ("The Quiet Harbour"): Genres and Contributors are viewing
  groups ("Genres · 1 linked", "Contributors · 1 linked"), each with Edit
  links, then the loan reverse group ("… · via Book · 1"); the note is
  `LINKED_OBJECTS_NOTE_VIA`; no `db-m2m-<relation>` editor drawn; no Add
  link to….
- Book 4 ("A Short Winter", no links, no loans): no many-to-many group
  and no reverse group (its loan relation, count 0, is not drawn); Add
  link to… lists Genres and Contributors in that order; the line
  "Nothing is linked yet." shows; no note.
- Book 5 ("Lanterns"): Genres is a viewing group, then its loan group
  (one loan); Add link to… lists only Contributors.
- An empty reverse relation is never drawn: no "… · none" line, no
  `db-refby-<relation>`; the "via" note shows only beside a drawn reverse
  group; a sheet with relations but nothing linked shows "Nothing is
  linked yet." (also with no Add link to…, e.g. a read-only table).
- With the config failed closed after a reload, a plain "The config was
  reloaded." notice is not shown and a notice listing removed changes
  is, beside the failed-closed banner (as today). The model drops the
  plain notice (M21), so `banners.rs` has no fail-closed guard and never
  compares copy: `has_notice` is `state.notice().is_some()`. Only if
  M21's drop were missing would the guard stay, over
  `config_reload_kind()`.
- Opening a viewing group's disclosure lists its linked objects as links;
  following one opens that object.
- Edit links → the group is editing (`db-group-<relation>-heading` and
  `db-m2m-<relation>` drawn), focus is in its search input; Done (clean)
  → viewing again, focus on its disclosure toggle.
- Add link to… → pick Contributors on book 4 → the Contributors group is
  drawn editing among the many-to-many groups, "0 linked", focus in its
  search input; Add link to… no longer lists it. Done without a change →
  the group is gone, Contributors is listed again, focus is on Add link
  to….
- A staged change (tick, untick, link-field edit) keeps its group editing
  and Done disabled with `links_done_blocked`; untick every link of a
  relation → the group stays (editing) until saved and closed; tick on a
  relation opened from Add link to… → the group stays; Undo of the last
  change → Done is enabled again and the group still shows.
- Read-only relation (`edit_config_genres_read_only`): book 1's Genres is
  a viewing group with the Read-only tag and no Edit links; book 4's
  Genres is neither drawn nor listed in Add link to….
- Read-only table (`edit_config_book_read_only`): no Edit links, no Add
  link to…; links still followable; an editable relation's group shows
  no tag, a read-only relation's group shows the Read-only tag.
- Create form (New book): no many-to-many group until one is picked from
  Add link to…; picking opens its editor; ticking stages an add.
- While saving: Edit links, Add link to…, Done and the links are
  disabled, each with a tooltip.
- The save bar of a dirty existing object (not blocked, not saving)
  shows the count, then one jump link per place with changes, in sheet
  order, each labelled `text::section_changes(..)` with the tooltip
  `text::go_to_section_tooltip(..)`; the status's accessible name is
  `text::unsaved_summary(..)` and the parts sum to `dirty_count()`;
  clean, blocked, saving and the create form show no jump link.
- Activating a jump link leaves focus on its target heading, which lies
  inside `db-sheet-scroll`'s bounds afterwards, also when it was scrolled
  out of view before.
- **Keyboard and labels:** Tab walks Add link to… → each group's toggle →
  Edit links (viewing) or Done → the editor's controls (editing) → the
  reverse toggles; Tab never lands on a heading, chip, tag or note; in the
  save bar Tab goes jump links → Discard changes → Save, and Shift+Tab
  back; the Add link to… menu works by keys alone (Down opens, Enter
  picks, Escape closes back to the trigger); every new control has a
  visible label and a tooltip naming its relation where the label alone
  does not (Edit links, Done); a focused heading shows the `focus_ring`
  border; a control that disappears under the focus leaves focus on the
  sheet's heading; nothing is told by colour alone.
- Every existing probe tag and debug selector still resolves (the
  checklist's inside an editing group), except none that this task names
  as removed.
- `cargo fmt --all --check`;
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`;
  `cargo clippy -p fm-shoot --all-targets -- -D warnings`.

## Tests proving completion

In `view/tests/linked_objects.rs` (example database; books 1, 4, 5 as
above; helpers `open_labelled`, `tall`, `draw`, `click`, `has`, and the
new `edit_links`):

- `sections_in_order`: Fields then Linked objects, on book 1 and on a new
  book.
- `groups_for_books_1_4_5`: the three acceptance cases above (groups,
  titles, Add link to… items, the note, the "via" note or "Nothing is
  linked yet."; book 4 has no `db-refby-…` at all).
- `empty_reverse_groups_hide`: the author "Nobody, Nemo" (inserted as in
  `zero_count_reverse_relation_is_hidden`): no reverse group, no
  `db-linked-note`, `db-linked-empty` drawn with `NOTHING_LINKED_YET`;
  and book 4 under `edit_config_book_read_only` (a read-only table,
  nothing linked): the section is drawn with "Nothing is linked yet."
  and no Add link to….
- `viewing_group_lists_links`: open Genres on book 1 → Fiction as a link;
  click it → the Fiction object's sheet.
- `edit_links_opens_and_done_closes`: focus after each, as above.
- `add_link_opens_an_empty_relation`: by keys: focus `db-add-link`,
  Down (opens the menu, item 0, Genres, selected), Down, Enter →
  Contributors editing, search focused; Done → hidden,
  focus on `db-add-link`.
- `staged_change_keeps_the_editor`: tick, untick-all, undo cases; Done's
  disabled state and tooltip (`fm_ui::probe::tooltip`).
- `emptied_relation_hides_after_save_and_done`: book 5, untick Poetry,
  Save → the group stays editing ("0 linked"); Done → hidden, listed in
  Add link to….
- `read_only_relation_and_table`: the two fixture cases.
- `create_form_adds_through_the_menu`.
- `saving_disables_link_controls` (use the existing save-gate pattern).
- `reverse_groups_follow_the_many_to_many_groups`: on an author with
  books and contributions: "Contributions · n linked" before "Books · via
  Author · n"; the note is the "via" one.
- `save_bar_jump_links`: after a field edit, a genre ticked and Tomas
  Okafor's role edited on book 1, `db-save-jump-fields`,
  `db-save-jump-m2m-m2m:book_genre` and `db-save-jump-m2m-m2m:contribution`
  exist in that order, with labels and tooltips; none when clean and none
  on the create form.
- `jump_link_focuses_and_reveals_the_target` (default window size, not
  `tall`; assert first that the Contributors group is below the fold):
  Enter on `db-save-jump-m2m-m2m:contribution` → its heading focused and
  inside `db-sheet-scroll`; Enter on the Fields jump link → the Fields
  heading focused and in view; then Tab → the first field editor.
- `save_bar_tab_order`: jump links → `db-discard` → `db-save`, and back.
- `vanished_control_hands_focus_to_the_sheet_heading`: focus the Genres
  jump link, undo the genre's staged add through the model → the link is
  gone and the sheet's heading has focus; and focus book 5's Genres
  toggle, delete its links behind the app's back (`env.exec("DELETE FROM
  book_genre WHERE book_id = 5")`) and `reload` → the group is gone and
  the sheet's heading has focus; and on book 1, open the loan reverse
  group and focus its first link, `env.exec("DELETE FROM loan WHERE
  book_id = 1")` and `reload` → the reverse group is gone (count 0), the
  sheet's heading has focus, and the note is `LINKED_OBJECTS_NOTE` (no
  "via" sentence).
- `reverse_group_hides_mid_read`: book 1, click the loan group's toggle
  and, before running the executor (no `idle`, so its page read is still
  in flight, as `editors_read_only_while_saving` keeps its save in
  flight), delete the loan and call `reload`; then `idle` → the group is
  not drawn, whatever order the page read and the re-read finished in.
- `tab_order_through_linked_objects`: the walk in the acceptance
  criteria; no heading focused at any step.
- In `fm-ui`'s `widgets/tests.rs`: `MenuButton::track_focus` and
  `MenuButton::tooltip`; `button_shrink_fits_its_container`: a tagged
  button with a long label inside a narrow fixed-width container is no
  wider than the container with `.shrink()`, and wider without it (the
  opt-in is what fits it); with a tooltip set, `probe::tooltip` still
  returns the whole text. The ellipsis itself is checked by eye in the
  critique (Windows).

Existing checklist, link-field and picker tests pass after the
`edit_links` calls are added, with two rewrites, both justified:
`read_only_relation_has_no_checkboxes` is rewritten around the viewing
group (a read-only relation is never editing, so it has no checklist to
inspect: it asserts the group, the tag, no Edit links and followable
links), and `create_form_keeps_its_bar_and_has_no_checklists` (was
`…_has_checklists`) asserts no checklist, since on the create form
every relation is hidden until picked from Add link to… (dbmanager-ui
§13.3).

Run: `cargo test -p filemanager tools::dbmanager::view`,
`cargo test -p fm-ui`, then `cargo test --workspace`.

## States covered

Section: absent, nothing linked yet, note, note with "via". Many-to-many
group: viewing (closed, open, loading, more, error; editable, read-only
relation (tag, with or without a draft), editable relation with no
draft (neither); saving), editing (clean, changed, conflict, saving; heading
focused), hidden (listed, not listed). Add link to…: absent, closed,
open, disabled. Reverse group: hidden (count 0), closed, loading, list,
more, error, hidden by a re-read (also mid-read). Note: plain, "via" (a
drawn reverse group only), nothing linked yet. Config-reload notice:
plain (hidden while failed closed), with removed changes (shown beside
the failed-closed banner).
Create form: menu only, then editors. Save bar: clean, dirty (count and
jump links), blocked, saving, create; jump link: rest, hover, focus,
truncated, vanished under focus.

## Out of scope

- A shortcut for Add link to…, Edit links or the jump links; a jump to
  Linked objects as a whole.
- Escape on a changed reference field (Change… or Clear, picker closed)
  reverting the field: task U17 (`view/picker.rs`, `view/editors.rs`).
  Do not change reference Escape handling here.
- Removing copy or model API that no view uses (`LINK_NOT_SAVED_YET`,
  `LinkCounts::line`, `text::link_counts`, `REFERENCED_BY`,
  `REFERENCED_BY_NONE`, `refby_title`'s zero branch): the planner's,
  later. Leave them; do not call them to make them used.
- Any model, draft, copy or fixture change (M21's), new screenshot
  scenarios or their steps (U14), `DESIGN.md` and `PRODUCT.md` (the
  ui-designer's, after this lands).
