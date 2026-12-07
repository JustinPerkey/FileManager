# UI project plan: the Database Manager view

Status: done (archived 2026-12-07: every task landed on main by 2f914a8; what was left open is carried to [`../../project/followups.md`](../../project/followups.md)). Previous status: **design confirmed; implementation layer rewritten for GPUI (2026-11-21, ui-designer: §5, §8, §12 and the U tasks); the rewrite is approved (2026-11-21).** **§14 (field tooltips and button tooltips) and U18–U20: approved (2026-12-04, the user; written by the ui-designer).** Amended 2026-11-18 for the M5 review: FKs
into hidden or unlisted tables arrive as plain read-only fields (no
non-navigable link case), and config patterns are restricted to a
Rust/JS-common subset (examples here stay inside it). Written 2026-11-16 by the `ui-designer`.
Revised the same day for the human's final answers and the planner's contract
revision (`dbmanager.md` §2.4, §2.7–§2.11, §7.1):

- one fixed app-wide config, which reloads by itself;
- pickable tables;
- recent databases instead of database/config pairs;
- `configHash` on every write;
- developer-mode Edit config (M13);
- a prompt on closing the window with unsaved edits (M14, new task U13).

The human confirmed this plan's design questions (§11).

**Amended 2026-12-04 after U14 review (ui-designer).** §9's table is
restated in terms of the example database (`examples/dbmanager/schema.sql`,
`example.toml`), as `crates/fm-shoot/src/scenarios/dbmanager.rs` does: book
1 "The Quiet Harbour" (Audiobook length `7h30m`) for "Dune", Northwind Press
for Acme Press, the picker search "as", a validation set without the
create-only ISBN (Pages 0, Audiobook length "90ms", Price 5000), and
`dbmanager-link-remove` on book 2 "Salt and Iron". §13.6 records what the
review leaves owed. U14's task plan is amended to match.

**Amended 2026-12-03 (ui-designer).** For the human's decision "Postpone
the screenshots and the exe until the database manager is fully done"
(layout §3.13, §6.1): U14's Windows renders and its `critique` are owed to
layout L6's first run (or a local Windows run), and L6, not gpui-migration
M13, commits the images (§8, §9). For the review of gpui-migration U13
(gpui-migration §13.3, note 1): U12 adds view tests that tie each rendered
shortcut button's tooltip to its `*_KEYS` constant, in this tool and the
Tar Packager; they need planner request R9 (`fm_ui::probe::tooltip`,
gpui-migration-ui.md §8), built by gpui-migration M3e (the probe) and U16
(the widgets record their tooltip).
**Amended 2026-12-03 (ui-designer), for the human's feedback on linking**
("difficult to tell what exactly is changing … clear differentiation for
sections"): §13 is the design (section rules and headings, old → new
references, stage tags with icons, per-section change chips, the save
bar's summary); task U15, after U12 and a backend copy task (§13.5). No
token changes. §3.4.2, §3.5, §3.6 and §3.7 carry pointers; where they
differ, §13 wins.
**Amended 2026-12-03 (ui-designer), for the human's second request**
("Hide many to many tables with no data. If there is data, show it in the
parent linked children section."; two answers, §13.7): the sheet has two
sections, **Fields** and **Linked objects** (Referenced by renamed and
joined by the many-to-many relations as groups; a relation with no links
is hidden and offered under **Add link to…**; editing opens in place from
a group). §13 is rewritten for it; U15 keeps the row-level changes and a
new task U16 does the section, both after backend task M21 (§13.5).
§2.3, §3.5, §3.6 and §3.10 carry pointers.

Backend project plan: [`dbmanager.md`](dbmanager.md) (its §7 is the handoff
this plan answers). Task plans: [`../tasks/dbmanager/`](../tasks/dbmanager/)
`U1`–`U13`; landed and superseded ones are archived in
[`../archive/tasks/dbmanager/`](../tasks/dbmanager/).

**Migration to GPUI (2026-11-21, planner).** The human decided to replace
the Tauri + React UI with GPUI and gpui-component
([`gpui-migration.md`](gpui-migration.md), §11 and §13 there). The design in
this plan (structure, places and history, drafts, saving, creating,
deleting, copy, keyboard map) carries over; the human confirmed it. Its
implementation layer is superseded and is rewritten by the ui-designer for
GPUI:

- **"Stack (decided)" below is historical.** Views go in
  `crates/filemanager/src/tools/dbmanager/view/` (ui-implementer); tokens in
  `crates/fm-ui/src/theme/tokens.rs` (`fm_ui::theme::tokens`). *(Paths
  amended 2026-12-02 for the planner's [`layout.md`](layout.md): the app
  moved from `apps/filemanager` to `crates/filemanager` in L1; L2 splits
  the theme, widgets, probe and `fm_ui::text` into `crates/fm-ui`; L3
  moves the screenshot harness to `crates/fm-shoot` and renames the app's
  feature `shoot` to `test-support`. The live U tasks are written with the
  post-L3 paths and depend on L3; the key-cap helpers `key_hint` and
  `shortcut_tooltip` are `fm_ui::text`'s, gpui-migration-ui.md R8.)*
- **File dialogs** are the native Windows picker with filters (Open
  database: "SQLite database", then "All files"), gpui-migration M3c.
- **No Tauri commands and no `lib/dbmanager.ts`:** views call the model
  `crates/filemanager/src/tools/dbmanager/model.rs` (gpui-migration M12a–M12d),
  which holds places, history, lists, **the draft and staged link changes**,
  save, conflicts, delete and the config reload's re-check. The "view store"
  of §3.2 is that model.
- **No `lib/dbmanagerValidation.ts` (dbmanager M11 dropped):** the model
  validates with `fm_dbmanager::rules::validate` as the user types. Config
  patterns may use the full Rust `regex` syntax (dbmanager M15); examples
  here need not stay in the old common subset.
- **`onConfigChanged`, `guardWindowClose`, `closeWindow`** are replaced by
  the model's automatic reload (M12d) and the GPUI shell's close guard
  (gpui-migration M3b; dbmanager registers its draft in M12b).
- **Web-only checks are dropped (D15, D20):** `aria-*` wiring, axe,
  jsx-a11y, `/impeccable audit`, the 200% text pass and container-query
  breakpoints (width-based layout instead). Keyboard operation, labels and
  the shortcuts help stay.
- **Screenshots** (§9) come from the Rust harness, scenario names unchanged;
  they feed gpui-migration M13, not dbmanager M12. *(2026-12-03: M13 is
  now text only; layout L6 renders and commits the images.)*
- U1 merges into the migration's shared-widget tasks; U2–U11 are
  rewritten against M12a–M12d; U12 becomes Edit config, the reload notices
  and the keyboard map; U13 is folded into gpui-migration U4 and U6 here;
  U14 is new (scenarios). **§12 is the GPUI implementation; it wins over
  earlier sections where they differ.**

**Method.** `impeccable` 4.9.0. The launcher (`impeccable context`) ran from
`apps/desktop` and loaded the root `PRODUCT.md` and `DESIGN.md`; no surface
brief existed. `/impeccable shape` was followed for a *whole surface inside an
established world*: the visual system ("The Packing List", `DESIGN.md`) stays
fixed, and only the structure was open. `concept-seed --scope surface --mode
operate` ran and dealt three of the seven structures in §1.1.

**Substitution, stated up front.** This plan was written by a subagent with no
structured question tool and no decision page, so the discovery round and the
structure lock could not be put to the human. Discovery was answered from the
backend plan's §1 and §7 (the human's own answers are recorded there), and the
structure was chosen by the designer (§1.1). Assumptions are marked
*(assumed)*. The human has since confirmed the structure and every open
design question (§11).

**Stack (historical; see the migration note above).** Tauri v2 shell; React + TypeScript + Vite in
`apps/desktop/src/`; tokens in `apps/desktop/src/styles/tokens.css`. The
backend `implementer` owns `apps/desktop/src/lib/`; the `ui-implementer` owns
the rest of `apps/desktop/src/`. **No U task starts before M10 lands.** Inline
validation uses M11's `lib/dbmanagerValidation.ts`, so U5 onwards also depend
on M11. The config reload event and Edit config come from **M13**, and the
window-close wrappers from **M14**. M12 (docs, manual, screenshots) runs after
the last U task.

## 1. Design brief

1. **Job and audience.** A developer or tester keeps the data in a SQLite file
   correct: fixes a value, adds a row, links two objects, removes a stale one.
   They know the data; they do not want to write SQL or squint at a grid of
   foreign-key integers. They come back often, alongside their editor and a
   terminal *(assumed, from `PRODUCT.md` Users)*. **Visitor mode: Operate.**
2. **Outcome and proof.** The task is to find an object, see it whole, change
   it, and save it, without ever wondering what will be written. The proof on
   screen: every field typed and labelled by its display name, references
   shown as the referenced object's **label** (never a bare id), the object's
   whole neighbourhood (what it points to, what points to it, what it is linked
   with) on one sheet, unsaved changes marked field by field, and a delete that
   lists exactly what else goes with it. What is uniquely true here:
   - **one app-wide config** decides what is editable. It lives at
     `%ProgramData%\FileManager\dbmanager.toml`, the user never chooses it,
     and it reloads by itself;
   - so the sheet must show *why* a field is read-only;
   - without a config file everything is editable, so the editable state is
     the calm default, and read-only is the marked exception.
3. **Selected direction.** Extend the established world. Structure (§1.1): a
   **master–detail editor** of up to three panes, *Tables | Objects | Object
   sheet*, collapsing to two and then one as the window narrows. Navigation is
   **history-first**: every place (a table, an object, a new-object form) is a
   history entry, so following a reference and coming back with **Back**
   (Alt+Left, the mouse back button) is the primary way to move. The focal
   point is the **object sheet**: an object's label as its title, a property
   sheet of typed fields, then its many-to-many checklists, then what
   references it. A sticky **save bar** at the foot of the sheet holds the
   unsaved-change count, **Discard changes**, and **Save**; **Delete…** sits in
   the sheet's header, far from Save.
4. **Scope and boundaries.** Production-ready Database Manager view with every
   state below, in twelve tasks. Unchanged: the tokens' values, the app shell,
   the backend contract (requests in §10 go to the planner), the other tools'
   views. Anti-goals:
   - a spreadsheet grid of rows and columns, or raw ids where a label exists;
   - SQL, column types, or affinity shown as the primary text (the declared
     type may appear as a muted hint, never as the label);
   - decoration, cards around panes, colored side stripes;
   - a modal for anything but a confirmation;
   - any second copy of the truth: labels, kinds, modes, bounds and units come
     from the backend views.
5. **States and ranges.**
   - Tables: 0 to about 50 listed; display names from 1 to about 40
     characters; some read-only.
   - Objects per table: 0 to millions; lists are paged (25 per page; 100 in the first draft, settled at 25 on 2026-11-21 to match the backend and the U tasks), never
     loaded whole. Labels from 1 character to a few hundred, possibly with
     U+FFFD where the stored text is not valid UTF-8.
   - Fields per object: 1 to about 60. Text values up to thousands of
     characters (multiline). Integers up to 19 digits (strings, never JS
     numbers).
   - Many-to-many: the other side may have thousands of objects (paged, 25 per
     page), any number linked, 0 to about 6 link fields.
   - Delete impact: 0 to 10 000+ affected rows across many groups.
   - Session states: nothing open, opening, open, read-only database, the
     config (loaded with diagnostics / missing / failed closed, so everything
     is read-only), config reloaded automatically, schema changed, busy,
     restore failed.
6. **Interaction and layout.** §2 (layout) and §3 (interaction model).
7. **Constraints and open decisions.** WCAG 2.2 AA; keyboard first; 800×560
   minimum window; 200% text; light and dark; the CSP and capabilities do not
   change (the Open dialog and drag-drop only). The jsx-a11y lint passes
   without disabled rules except the documented `ShortcutsHelp` exception. The
   open questions are in §11; the builder must not invent answers to them.

### 1.1 Structures considered (the surface roll)

Seven grounded structures, ordered by resonance:

1. **Master–detail panes**: Tables | Objects | Object sheet, like Explorer or
   Outlook.
2. **Drill-down navigator + sheet**: one left column that shows tables, then a
   table's objects, beside the sheet.
3. **Page per place, with history**: every object is a page; references are
   links; Back and Forward and a breadcrumb do the moving, like a browser or a
   wiki.
4. **Index-card drawer**: tables as tabs across the top, an alphabetical index
   strip, the object as a card.
5. **Multi-document tabs**: each opened object in a tab, a table tree on the
   left, like an IDE.
6. **Relationship map**: the object in the centre, its references and
   referrers around it as nodes; you move by following edges.
7. **List with inspector**: a full-width dense list; the object opens in a
   right-hand inspector drawer.

The roll dealt **6 (lead), 3 and 1**. With no human to lock a card, the
designer chose:

- **Frame: 1**, master–detail panes. It is the only dealt structure that
  carries thousands of objects, dense typed editing, keyboard-first movement,
  and the 200% text setting.
- **Raised by 3 (page per place):** history is the navigation model, not an
  afterthought. Every place is a history entry; following a reference pushes
  one; Back and Forward work by keyboard and mouse; the sheet shows a
  breadcrumb *Table / Object*. In the one-column layout, the panes *are*
  pages.
- **Raised by 6 (relationship map):** the object's neighbourhood is
  first-class. Links out sit on their fields as followable labels; many-to-many
  checklists and "Referenced by" sit on the same sheet, each with its count, so
  the whole neighbourhood is visible without leaving the object.
- **6 declined as the frame:** a node layout fails density, keyboard order and
  200% text on a working screen with typed forms.
- **Catalog challengers declined:** the vertical media feed, the zoo guide
  map, the Crouwel grid specimen and the boarding-pass board are visual worlds.
  At surface scope the world is settled, so none applies. Kept from the
  boarding-pass board: *a changed item reflows in place*. Staged link changes
  stay in place in their row, with words saying what will happen.

The human may steer this choice (§11, question 1).

## 2. Layout

### 2.1 Regions, top to bottom

1. **Session header.**
   - `h1`: the database file name ("library.db"), or "Database Manager" when
     nothing is open.
   - Under it: the full database path, in mono at `--font-size-sm` and
     `--text-muted`, wrapping (`overflow-wrap: anywhere`).
   - The **config status line** comes from `session.config`, and shows even
     when no database is open. It is a status, not a choice:

     | `config.status` | Line |
     | --- | --- |
     | `loaded` | "Config: " + the path in mono |
     | `missing` | "No config file: everything is editable unless the database prevents it." |
     | `failClosed` | "Config: {path} has a problem, so everything is read-only." When `path` is null: "Config location unknown, so everything is read-only." |

   - A **Read-only** tag when the database is open read-only.
   - The backup line once a backup exists ("Backup:
     library.db.20261116T101500Z.bak", full path in `title` and visually
     hidden text).
   - Actions on the right, wrapping onto a second line when narrow: **Open
     database…**, **Recent** (a menu of recent databases), **Reload**,
     **Close database**, **Edit config** (developer mode only,
     `useDevMode()`), **Keyboard shortcuts**.
2. **Banners**, in a fixed order:
   1. command error;
   2. config failed closed (everything read-only);
   3. no config file (calm, info, dismissible per session, no prompt);
   4. config changed on disk (the fallback, only when the watcher missed it);
   5. schema changed;
   6. read-only database;
   7. state warning;
   8. notices: config reloaded, backup created, deleted, starter config
      created.

   Then the **config problems** panel (diagnostics), when there are any,
   with a database open or not.
3. **Workspace**, the only region that grows: the panes (2.2).

### 2.2 Panes and breakpoints

The workspace is an inline-size container (`container-type: inline-size`).
Breakpoints are in `rem`, so the 200% text setting moves to a narrower layout
on its own.

| Workspace width | Layout | At the default 1000×700 window |
| --- | --- | --- |
| ≥ 68rem | three panes: **Tables** (12rem) · **Objects** (18rem) · **Sheet** (the rest) | at 1366 px and wider |
| 46–68rem | two panes: **Navigator** (18rem: the table picker as a disclosure above the object list) · **Sheet** | yes (≈ 47.5rem) |
| < 46rem | one pane: whichever the current place needs: the table list, the object list, or the sheet; Back moves between them | at 800×560, and at 200% text |

- Panes sit on `--surface` and are separated by 1 px `--border` rules: no
  cards, no radius on the panes, no shadow.
- Each pane scrolls on its own. In windows under 34rem tall, the whole view
  scrolls instead, the panes do not scroll separately, and the save bar is
  static.
- The sheet's property layout is two columns (label 11rem | value) when the
  sheet is at least 36rem wide (its own container), and stacked (label above
  value) below that.
- The **save bar** is sticky at the bottom of the sheet pane, offset by the
  pane's padding as the tarpack build bar is.
- Nothing scrolls horizontally at page level at 800×560 or at 200% text.

### 2.3 The sheet, top to bottom

1. A **location bar**: **Back** and **Forward** (quiet, arrow icons, labelled
   "Back" / "Forward", with `title` "Back to Dune (Alt+Left)"), and the
   breadcrumb *Books / Dune*. The table part is a button that goes to the
   table's place.
2. A **sheet header**:
   - an eyebrow: the table's display name;
   - `h2`: the object's label, or "New object" on a create form;
   - tags: **Read-only** (lock icon + word, when the table or the database is
     read-only, with a one-line reason under the title) and **Not saved yet**
     on a create form;
   - **Delete…**, when `TableView.canDelete` and the object exists.
3. The **conflict panel** or the **error summary**, when there is one.
4. **Fields**: the property sheet (§3.4).
5. **Many-to-many sections**, one per `M2mView`, in order (§3.6).
6. **Referenced by**: one disclosure per `ReverseRelationView` (§3.5).

   *(2026-12-03, §13.3: items 5 and 6 become one section, **Linked
   objects**: many-to-many groups with links (or open for editing) first,
   then the reverse groups; empty many-to-many relations are hidden and
   offered under **Add link to…**.)*
7. The **save bar** (sticky): the status text, **Discard changes** and
   **Save** (**Create** on a create form). It is hidden when nothing on the
   sheet is editable.

## 3. Interaction model

### 3.1 Places and history

```ts
type Place =
  | { kind: "tables" }                                   // no table chosen
  | { kind: "table"; table: string }                     // a table's objects, no object open
  | { kind: "object"; table: string; key: ObjectKey; label: string }
  | { kind: "new"; table: string };
```

- History is `{ entries: Place[]; index }`, capped at 50 entries (the oldest
  is dropped).
- **Push:** choosing a table, opening an object, following a reference, New.
- **Replace:** after a create (new → the created object), after a delete (the
  object → its table).
- Pushing truncates the forward entries.
- Opening a database resets history to its first listed table (or `tables`
  when it lists none).
- Each table remembers its own list state (search text, offset) for the whole
  session, so coming back to a table shows it as it was left.
- Objects are identified in UI state by `objectId(table, key)`. This is a
  local helper, `table + "\u0000" + JSON.stringify(key)`, the same technique
  as `lib`'s `linkKey`. Keys stay opaque; nothing reads inside them.
- **Back** / **Forward**: the buttons, Alt+Left / Alt+Right, and the mouse
  back/forward buttons (`mouseup` with `button` 3 / 4, default prevented).
- A history entry whose object has since been deleted opens the "no longer
  exists" state; it is not removed.

### 3.2 The view store

The view's state lives in a module-level store
(`tools/dbmanager/store.ts`, read through `useSyncExternalStore`), not in
component state. Switching to another tool and back keeps the place, the
history and any unsaved draft. Nothing is lost, so no prompt is needed. Tests
call `resetDbmanagerStore()`.

### 3.3 Drafts, dirty state, and leaving

- One draft at a time: the open object's (or new object's) edits, keyed by
  column, plus staged link changes (§3.6).
- A field is **changed** when its editor value, converted to a `DbValue` (and
  normalised by `validateField` when valid), differs from the stored value.
  Typing "1h 30m" over a stored "1h30m" is not a change.
- **Dirty** = any changed field or any staged link change. The save bar says
  "3 unsaved changes", and each changed field shows an **Edited** tag.
- **Escape** in a changed field reverts that field. For a reference
  field "in the field" means on its Change…/Choose… or Clear button with
  the picker closed; focus then rests on Change…. With the picker open,
  Escape only closes it (one press, one effect). *(Clarified 2026-12-04
  after the U15 review: reference fields never had this; task U17.)*
- **Discard changes** reverts everything, without asking: the edits are on
  screen, and nothing has been written.
- **Leaving a dirty draft asks first**: opening another object, following a
  reference, Back/Forward, choosing a table, New, opening a database (Open,
  Recent, drop), and Close database. The dialog is the shared
  `ConfirmDialog`:
  - title "Discard unsaved changes?";
  - body "Your changes to “Dune” are not saved. If you leave now, they are
    discarded.";
  - **Keep editing** (focused), **Discard changes** (danger variant).
- **Reload, the automatic config reload (`onConfigChanged`, M13), a
  `ConfigChangedOnDisk` refusal and resolving a schema change keep the
  draft.** The view re-reads the session and the object afterwards:
  - same version → the draft is rebased; edits to fields that are gone or no
    longer editable are dropped, and a notice lists them;
  - a different version → the conflict panel;
  - the object or table is gone → the draft is dropped with a notice.

  The user did not cause the reload, so it must never cost them their work.
  Each re-check ends in one notice:
  - "The config was reloaded." when the draft is unaffected;
  - "The config was reloaded. These changes no longer apply and were removed:
    {names}." when edits were dropped.
- **Closing the window with a dirty draft asks** (U13, M14):
  - the shared `CloseGuard` in the app shell asks every registered tool
    whether it has unsaved work, through `guardWindowClose`;
  - if any tool does, the window stays open and the dialog "Close FileManager
    with unsaved changes?" opens. Its body names the tool and the object
    ("Database Manager: your changes to “Dune” are not saved."), with **Keep
    editing** (focused) and **Close without saving** (danger), which calls
    `closeWindow()`.
  - The guard works even when another tool is showing, because the draft
    lives in the store.

### 3.4 Fields

Every field row has a label (`FieldView.displayName`), tags, the editor or the
value, a hint line, and then issues and problems.

- **Tags:**
  - **Read-only**, with a lock icon. It appears only when the table is
    editable and this field is not; in a read-only table, the header carries
    it once.
  - **Set when created**, on create-only fields of an existing object.
  - **Key**, on `isKey` fields (muted).
  - **Required**, on a create form for `requiredOnCreate`.
  - **Edited**, on a changed field.
- **The calm editable state:** inputs on `--surface` with a 1 px `--border`.
- **The marked read-only state:** the value in a native read-only input (or a
  read-only text block for multiline) on `--surface-sunken`, with no border,
  at full text strength. It stays focusable and selectable, and the lock tag
  says why. It never takes the disabled look.
- **Editors by kind** (`FieldView.kind`, `rule`):

  | Kind / rule | Editor | Notes |
  | --- | --- | --- |
  | integer | text input, `inputmode="numeric"`, tabular numerals | trimmed; empty means not set |
  | real | text input, `inputmode="decimal"` | trimmed; empty means not set |
  | text | text input, or a textarea when `multiline` | not trimmed; a live counter "12 / 200" when `maxLength` is set |
  | integer or text with `rule.allowed` | `<select>` of the allowed labels | nullable adds "Not set"; a stored value outside the list appears as a selected extra option "Stored: X (not allowed)" |
  | bool | a checkbox labelled by the field (§3.4.1) | |
  | duration | text input | hint "Like 1h30m or 1h 30m. A plain number counts {unit}."; on blur, a valid entry is shown in canonical form (`canonicalDuration`) |
  | FK (`foreignKey` set) | the reference control (§3.4.2) | |
  | blob | read-only "{n} bytes" | never editable |
  | any | read-only text of the value | never editable |

- **Hints** (`--text-muted`, `--font-size-sm`, joined by " · "):
  `FieldView.help`; bounds ("1 to 10000", "at least 0", "up to 200
  characters", durations as "1m to 100h"); the unit for durations; "Leave
  empty for not set" on nullable fields where empty means null.
- **Inline validation** (M11 `validateField`):
  - runs on every change;
  - is shown after the field first loses focus, or after a Save attempt;
  - issues show as an `x-circle` icon and text in `--danger`, with
    `aria-invalid` on the field and the issue tied to it through
    `aria-describedby`.
- **Stored-value problems** (`FieldValue.problem`) show as an
  `alert-triangle` icon in `--warn` and text in `--text`. They never block
  saving other fields. Editing the field replaces the value, and the problem
  line is then replaced by the new value's own validation.

#### 3.4.1 Booleans

- A non-nullable bool is a plain checkbox. Its label is the field name, and
  its state is ticked or clear.
- **A nullable bool that is null** shows the checkbox in the *indeterminate*
  state with the word **Not set** beside it, tied to the checkbox by
  `aria-describedby`. Clicking it, or pressing Space, ticks it. A quiet
  **Clear** button (accessible name "Clear {field}") sets it back to not set;
  it is shown only when the field is nullable, editable, and not already null.
- **notBool** (a stored value other than 0/1): the checkbox is indeterminate,
  and the problem line reads "Stored value is {raw}, not 0 or 1. Tick or clear
  the box to replace it."

#### 3.4.2 References (FK fields)

- **The value** is the referenced object's label as a followable link: a
  button styled as an underlined `--text` link with an arrow icon, accessible
  name "Open Herbert, Frank in Authors". Following it pushes a place.
- **Dangling reference:** the stored value in mono and "Missing object",
  plus the problem line.
- **A FK into a hidden table or an unlisted junction** is not a reference at
  all for the UI: it arrives as a plain read-only field (no `foreignKey`, no
  `link`) and renders like any read-only value. Every `ForeignKeyView` the UI
  receives has a listed target, `navigable: true`, and a
  `tableDisplayName`.
- **A pickable target** (a lookup table, `TableView.mode === "pickable"`) is
  an ordinary followable link. Its object opens **read-only** (§3.12).
- **NULL:** "Not set".
- **Editable:** **Change…** opens the **object picker** (a non-modal popover
  with a search combobox over `list(targetTable, …)`, 25 per page, "Show
  more", and **Clear** for nullable fields). Picking stages a `Reference`
  change, and the link shows the new label with the **Edited** tag.
  **Clear** stages `Reference { key: null }`.
- A required reference on a create form shows **Choose…** in place of a link.
- *(2026-12-03, §13.3)* A changed reference on an existing object shows
  **old → new** (old struck and muted, an arrow, new in `text` 600), not
  the new label alone.

### 3.5 Referenced by

- One disclosure per `ReverseRelationView`: "Books · via Author · 2". The
  count comes from `ObjectView.referencedBy`.
- Count 0 renders as plain text ending "none", not as a button.
- Opening a disclosure loads `list(rel.table, { referencing: { relation,
  key }, offset, limit: 25 })`. Each item is a followable link, followed by
  "Show 25 more" while more remain.
- Closed by default, so opening an object costs one read, not one per
  relation.
- *(2026-12-03, §13.3, second request)* The section is renamed **Linked
  objects** and also holds the many-to-many groups (before these); its
  note is `LINKED_OBJECTS_NOTE` / `LINKED_OBJECTS_NOTE_VIA`. The reverse
  disclosures themselves are unchanged.

### 3.6 Many-to-many checklists and link fields

*(2026-12-03, §13.3: each checklist is its own ruled section with a
change chip; the counts line counts edits too; stage tags carry an icon
and sit beside the label; the update tag reads "Link edited"; an edited
link field shows "Was: …"; the off-page group is renamed "Unsaved changes
not shown below (n)" and moves above the toolbar; Undo names its change in
a tooltip. §13 wins where it differs from this section.)*
*(2026-12-03, §13.3, second request: a relation is no longer always a
checklist. With saved links it is a group in Linked objects, "Genres · 3
linked", whose links can be followed; **Edit links** opens, in place, the
checklist described below (it is that group's editor). With none it is
hidden and offered under **Add link to…**. A relation with a staged
change or a link conflict is always in its editor. Read-only relations
never open an editor: their linked objects are the group's links, so the
read-only checklist below (check icon, "Linked") is no longer drawn. The
create form shows editors only for the relations picked in Add link
to….)*

- **Section header:** `M2mView.heading` (`h3`), the line "3 linked" (from
  `ObjectView.manyToMany`, adjusted by staged changes: "3 linked · 2 to add ·
  1 to remove"), and a **Read-only** tag for read-only relations.
- **Toolbar:**
  - search, shown only when the other table is searchable;
  - a **Linked only** checkbox. It is off by default on editable relations
    and on by default on read-only ones (nothing can be ticked there);
  - the pager: "26–50 of 312" with Previous/Next page buttons.
- **Rows** come from `m2mOptions(table, key, relation, { search, offset,
  limit: 25, linkedOnly })`:
  - **Editable:** a native checkbox labelled by the option's label. Linked
    rows also get a quiet **Open** button ("Open Fantasy in Genres").
  - **Read-only:** no checkbox. Linked rows show a check icon and the word
    **Linked** plus **Open**; unlinked rows show only their label.
- **Staging** (nothing is written until Save):
  - Ticking an unlinked row stages an **add** and tags the row **Will be
    added**.
  - Unticking a linked row stages a **remove** and tags it **Will be
    removed**, with the label struck through.
  - Toggling again undoes the staged change exactly, keeping the link's
    original values and version.
  - Staged changes are keyed by `linkKey(relation, other)`.
- **Staged rows are never off screen.** A staged row renders in its place when
  it is on the current page. Otherwise it renders in a **Not saved yet**
  group at the top of the list, with its full editors and an **Undo** button.
  Each staged row renders exactly once. "Full" means every shown link field,
  as on the page: an off-page staged update also shows its read-only and
  create-only (**Set when linked**) fields, read from the staged link's own
  stored values (§10 decision 7).
- **Link fields** (`M2mView.linkFields`):
  - Rows that are linked or staged for add show their link-field editors
    inline after the label, each with a visible short label ("Role",
    "Position") and an accessible name that adds the object ("Role for Ada
    Lovelace"). They wrap under the label when the sheet is narrow.
  - The editors are the same as the field editors (§3.4), with the same hints
    and inline validation. Two kinds need saying (decided 2026-12-03, from
    the U10 review; §10 decisions 6 and 8):
    - **Hints and the length counter** are kept, not dropped. They are the
      §3.4 hint line (`text::hint_line` over `HintParts::read`, with the
      duration unit when the field has an editor) and the "12 / 200"
      counter for text with `maxLength`. A row is too narrow for them
      beside a 160 px control, so they go under the row, one line per link
      field that has an editor and a hint or counter: the field's short
      label (13 px, `text`), then the hint (13 px, `text_muted`), the
      counter right-aligned (tabular). They show only on **staged** rows
      (add or update, on the page or in Not saved yet). A plain linked row
      shows none: its stored values are already accepted, and a page of 25
      linked rows would otherwise carry 50 hint lines. The first keystroke
      in an unstaged row stages an update and its hints appear under it;
      the focused control does not move.
    - **Reference (FK) link fields** get the §3.4.2 reference control: the
      label as a followable link, **Change…** (or **Choose…** on an add
      with no value), and **Clear** in the picker when nullable. The picker
      is the same popover (§3.4.2), opened for that row's link field;
      picking stages the link's add or update. A required-on-create FK link
      field on an add is tagged **Required** like any other. The config is
      not narrowed: `docs/dbmanager-config.md` already promises "a picker,
      like any FK field", and forbidding such fields would make a junction
      with a `NOT NULL` FK column unlinkable.
  - A new add is prefilled from each link field's `defaultValue`;
    `requiredOnCreate` link fields are marked **Required**.
  - Create-only link fields are editable only on a staged add; on an existing
    link they are read-only with **Set when linked**.
  - An edited existing link is tagged **Edited**, and stages an **update**
    carrying its `linkVersion`.
  - Unticking a link that has link fields shows, before Save: "Will be removed
    with its fields: Role translator, Position 1." The line is reversible with
    **Undo** or by ticking again.
- **Create forms** show the checklists too: nothing is linked, so ticking
  stages adds.
- **Save** sends every staged change in `SaveRequest.links`, in one
  transaction with the field changes.
- **`linkErrors`** attach to their row: by `linkKey`, field by field, and
  link-level `issues` on the row itself. They also appear in the sheet's
  error summary.
- **A `Conflict` with `conflictLink`:**
  1. The view re-reads that one option with `m2mOptions(…, { only: other,
     … })`, and also the relation's current page.
  2. It **rebases** the staged change for that link (table below).
  3. It keeps every other edit, and shows a notice on the section: "Ada
     Lovelace's link was changed by another program. Nothing was saved. Your
     change to it was set aside." with **Re-apply my change** and **Discard
     it**.

  | Staged change | The link now is | Re-apply stages |
  | --- | --- | --- |
  | add | linked | an update of the user's link-field values against the fresh `linkVersion` (no fields: nothing to do; the notice says it is already linked) |
  | update | not linked | an add with the user's values |
  | update | linked, new version | an update against the fresh version |
  | remove | not linked | nothing (already gone; the notice says so) |
  | remove | linked, new version | a remove with the fresh version |

### 3.7 Saving

*(2026-12-03, §13.3: the dirty status names the sections, "3 unsaved
changes · Fields 1 · Genres 2".)*

1. **Ctrl+S** or **Save**. If any changed field or staged link has inline
   issues, or `missingRequiredOnCreate` reports a missing field, nothing is
   sent. Every issue is shown, and the error summary takes focus. Save is
   not disabled for issues: it stays enabled and refuses (the error summary
   says why); it is disabled only when clean or blocked (a conflict, a
   delete, a save running, a link re-check: `save_blocked_reason`).
2. Otherwise the view builds the `SaveRequest`: only the changed fields,
   `links`, and `configHash` = the `session.config.hash` the draft was last
   checked against. While saving:
   - editors are read-only, so focus stays where it is;
   - Save is busy ("Saving…");
   - navigation and other writes are disabled;
   - the drop zone says "Wait for the save to finish".
3. **Success:**
   - the sheet takes `result.object`, and the draft clears;
   - the view announces "Saved." (create: "Created {label}.", and the place is
     replaced by the new object). *(GPUI, 2026-12-03: announcements are not
     drawn (§12.1), and there is no saved notice; the success is the clean
     bar, "No unsaved changes", the focus move of item 6, and for a create
     the new object in place of the form. See §10, decisions 2026-12-03.)*
   - the current list page and the open checklists are re-read, because labels
     may have changed;
   - if `backupCreated` is set, the **backup** banner appears and the session
     is re-read so the header shows the backup line.
4. **Errors** (copy in §7.1):
   - **`ValidationFailed`:** the server's issues replace the inline ones on
     those fields until they are edited again, and the error summary takes
     focus.
   - **`Conflict`:** the conflict panel (below), or the link rebase (§3.6)
     when `conflictLink` is set.
   - **`ConfigChangedOnDisk`:** the config changed and the backend has already
     reloaded it.
     1. Re-read the session, so the request picks up the new `config.hash`.
     2. Re-check the draft as for a reload (§3.3).
     3. Show the sheet banner "The config changed while you were editing and
        was reloaded. Nothing was saved. Check your changes and save again.".

     The view never retries automatically: the user saves again under rules
     they have seen.
   - **`SchemaChanged`:** a banner with **Reload**.
   - **`Busy`:** a banner with **Try again**, which repeats the same save.
   - **Anything else:** the error banner, with Details.
5. **The conflict panel** (object changed elsewhere):
   - the message: "“Dune” was changed by another program after you opened it.
     Nothing was saved.";
   - a list of the user's changed fields, each with "Yours: …" and "Now: …",
     and "2 other fields changed too" for unedited fields that differ;
   - **Re-apply my changes** (rebase onto `current`, then Save again) and
     **Discard my changes** (load `current`);
   - Save is disabled until one of the two is chosen, with the reason "Resolve
     the conflict first.".
6. **Focus after Save:** it stays where it was. If it was on Save, which
   disables once nothing is dirty, it moves to the sheet's `h2`.

### 3.8 Creating

- **New** (plus icon; accessible name "New object in Books"; Ctrl+N) sits in
  the object list's toolbar, only when `TableView.canCreate`. *(GPUI,
  2026-12-03: its tooltip is "New object in Books. Shortcut: Ctrl+N", the
  tip `new_object_tooltip` plus the button's `.shortcut(..)`.)*
- It pushes `{ kind: "new", table }`. The sheet shows "New object" under the
  table eyebrow, with a **Not saved yet** tag.
- **Fields on the create form:**
  - editable and create-only fields are editors;
  - read-only fields show "Set automatically" (or their known default);
  - fields with a `defaultValue` are prefilled with it;
  - fields with `hasDefault` but no known value show the placeholder
    "Database default".
- The checklists are available. "Referenced by" is not shown.
- The bar shows "Not saved yet", **Cancel** (discards and goes Back) and
  **Create** (primary, Ctrl+S).

**The New button's noun.** It reads "New {objectName}" when
`TableView.objectName` is set ("New author"); the form title is then "New
author". Otherwise it reads "New", with the accessible name "New object in
{displayName}", and the title "New object".

**A new-object place with no draft (ui-designer, 2026-12-03, from the U8
review at f4fe5a7).** `Place::New` can hold no draft: a config reload makes
the table non-creatable while a clean create form is open
(`recheck_after_reload` drops the clean draft and keeps the place), or
Back/Forward returns to a `Place::New` after the table became non-creatable
(`start_new_draft` returns early). U8 drew a blank sheet with no save bar,
so only the location bar's Back left it. Decision: **the place stays, and
the view draws a "creating closed" state**, like a history entry whose
object was deleted (§3.1: it opens the "no longer exists" state and is not
removed). The model does not leave the place on its own: a place that
changes under the user without a click is worse than one that says why.

- The sheet heading stays "New object" (`draft_label`), under the table
  eyebrow; no **Not saved yet** tag (nothing is being made), no save bar,
  no fields, no checklists.
- Body, in body text (it wraps): `text::CREATE_NOT_ALLOWED`, "New objects
  can no longer be created in this table."; under it, when there is one,
  `table_read_only_reason(table)` (for example "This table is read-only in
  the config.", or the database's or fail-closed reason). A table that is
  merely `allow_create = false`, or is gone, has no reason line.
- One **Back** button (`text::BACK`, tag `db-create-closed-back`), which
  calls `cancel_new`: it goes Back, or to the first listed table when there
  is no Back entry (`cancel_new` needs no draft).
- Focus: entering the place hints `SheetHeading`, as for any new form; Tab
  reaches Back. Ctrl+S and Ctrl+N do nothing here (no draft; the table
  cannot create). The config-reloaded notice, if the reload caused it,
  shows as usual.
- **Backend change, small:** the copy constant `text::CREATE_NOT_ALLOWED`
  and a fixture helper for the tests, `FixtureEnv::edit_config_book_read_only`
  (§10, decision 5). No model change: `cancel_new`, `draft_label` and
  `table_read_only_reason` exist. The view work is in U12 (item 16).

### 3.9 Deleting

- **Delete…** (danger variant, trash icon) is in the sheet header. The
  **Delete** key also starts it on a focused object-list item. Both are shown
  only when `TableView.canDelete`.
- It first calls `deletePreview`: the button is busy, "Checking…". Then it
  opens the **delete dialog**: a wide `ConfirmDialog` that starts on **Cancel**
  and has **Delete** in the danger variant. Its contents are in §7.3.
- **Blocked** (`impact.blocked`): the dialog says why, lists the blocking
  groups first under "Blocking the delete" (§7.3), and offers only
  **Close**.
- **`ImpactChanged`:** the dialog stays open with `error.impact`, a warn
  notice takes focus ("What this delete affects changed. Review it again."),
  and Delete uses the new token.
- **`DeleteBlocked`:** the dialog switches to the blocked state.
- **`Conflict`:** the dialog closes and the sheet shows the current object
  with "“Dune” was changed by another program. Nothing was deleted. Review it
  and try again.".
- **Success:**
  - the place is replaced by the table;
  - the banner reads "Deleted “Lovelace, Ada” and 9 related rows." plus the
    backup line when `backupCreated` is set;
  - the list re-reads, and focus moves to the object list heading.
- If the object being deleted has a dirty draft, the dialog adds "Your unsaved
  changes to it are discarded."
- **The confirmed delete carries `configHash`.**
  `deleteObject(table, key, impact.version, impact.token, session.config.hash)`.
  On `ConfigChangedOnDisk`, the dialog re-reads the session, runs the preview
  again, and stays open with the notice "The config changed and was
  reloaded. Review the delete again.".
- Pickable tables never offer Delete (`canDelete` is false).

### 3.10 Focus rules

| Event | Focus goes to |
| --- | --- |
| Enter on a list item (two or three panes) | stays on the item; the sheet loads beside it; announce "Opened Dune." |
| Enter on a list item (one pane) | the sheet's `h2` |
| Following a reference, Back, Forward, a breadcrumb | the destination's heading: the sheet's `h2`, or the object list's `h2` for a table place |
| Choosing a table | the object list's `h2` (the table's display name) |
| A save or command error | the error summary, or the error banner (as the Schedule view does) |
| A dialog opens / closes | the dialog's first button (Cancel) / the control that opened it (shared `ConfirmDialog`) |
| The picker closes | the **Change…** button |
| The model closes a link-field picker because its row lost that editor (undo, toggle, discard, a page or reload that drops the row or field, a link conflict, a re-applied change that stages a removal) | only if focus was in that picker: the row's **Change…**/**Choose…** when drawn, else the sheet's `h2`; if focus was elsewhere it stays there (§10 decision 10) |
| A delete succeeds | the object list's `h2` |
| The close prompt opens / Keep editing | Keep editing / the element focused before the close request |

*(2026-12-03: §13.3 adds the rows for Edit links, Add link to…, Done,
the save bar's jump links, and a group that disappears under the focus.)*

Headings that take focus have `tabIndex={-1}`. The view has one
always-mounted polite announcer, as the other tools do.

### 3.11 Keyboard map

| Keys | Action | Active when |
| --- | --- | --- |
| Ctrl+O | Open database… | always |
| F5 or Ctrl+R | Reload (re-reads the config and the database) | a database is open |
| Ctrl+E | Edit config | developer mode is on |
| F8 | Show config problems | the config has problems |
| Ctrl+S | Save (Create on a new object) | the sheet has unsaved changes |
| Ctrl+N | New object | the table allows creating |
| Ctrl+F | Search objects | the table is searchable |
| Alt+Left, Alt+Right (and the mouse back/forward buttons) | Back, Forward | history allows |
| F6, Shift+F6 | Move between Tables, Objects and the sheet | a database is open |
| Up, Down, Home, End | Move in the table list and the object list | focus is in a list |
| PageUp, PageDown | Previous / next page | focus is in the object list or a checklist (U9; §10 decision 9) |
| Enter | Open the focused table or object | focus is on a list item |
| Delete | Delete the focused object… (opens the confirmation) | focus is on an object-list item and the table allows deleting |
| Esc | Undo the edit in the focused field; close the picker or a menu | a changed field, or an open picker or menu, has focus |
| Tab, Shift+Tab | Next / previous control; in a multi-line field they leave the field (they do not indent, so the field is no keyboard trap) | always |
| Ctrl+], Ctrl+[ | Indent / outdent the current line | focus is in a multi-line field |

- Every button with a shortcut has `aria-keyshortcuts` and a `title`
  "Shortcut: …".
- Shortcuts with Ctrl or Alt work from anywhere in the view, including inside
  inputs. Plain keys
  (Delete, Enter, PageUp/PageDown) act only on the list that has focus.
- F5 and Ctrl+R always have their default prevented, so the webview never
  reloads the page.

### 3.12 Pickable tables

- **Not in the table list.** `session.tables` includes pickable tables with
  `mode: "pickable"`; the table list leaves them out.
- **Where they appear:** in FK pickers (U7), as followable links (U4), and as
  the other side of checklists (U9).
- **Following a link to a pickable object** pushes an ordinary `object`
  place:
  - the objects pane shows that table's object list (searchable, paged, no
    New), headed "{displayName}" with the tag **Lookup table**;
  - the table list has no current item; the two-pane disclosure reads "Table:
    {displayName} (lookup)";
  - the sheet is entirely read-only: the reason line "This is a lookup table:
    its objects can be picked, but not changed here.", no save bar, no
    Delete…;
  - its checklists and Referenced by are read-only.
- **Back** returns to where the user came from, as for any place.

## 4. Design tokens touched

**No new tokens.** Every color is an existing token, used for these roles:

| Token | Use in this view |
| --- | --- |
| `--surface` | panes, editable inputs, menus, picker, dialogs |
| `--surface-sunken` | read-only values, the current list item, row hover, skeleton bars, `kbd` |
| `--border` | pane rules, input outlines, tags |
| `--text` / `--text-muted` | labels and values / hints, eyebrow, paths, counts |
| `--accent` | Save/Create (the one primary per region), the current-item dot, checkbox `accent-color`, focus ring |
| `--danger` | the danger button variant (Delete, Discard changes in the leave dialog), inline issues, the invalid input border |
| `--warn` | stored-value problems, warnings, the trigger notice |
| `--ok` | not used |
| `--shadow-overlay` | the object picker popover, the shared menu and shortcuts popover, dialogs |
| `--scrim` | the dialog backdrop |

The light and dark values are unchanged (see `DESIGN.md` and `tokens.css`;
in GPUI, `crates/fm-ui/src/theme/tokens.rs`). **GPUI:** `--shadow-overlay`
is not applied (gpui-kit's fixed shadow, D12; `tokens.rs` drops the value
in gpui-migration U15, V13 there); the `danger` on
`surface_sunken` contrast check is in gpui-migration U1.
U1 adds one assertion to `tokens.test.ts`: `--danger` on `--surface-sunken`
meets 4.5:1 in both themes, because the danger button's hover sits on it
(light ≈ 6.0:1, dark ≈ 8:1).

`DESIGN.md` is updated in this commit with the shared components below,
marked **Planned (dbmanager U1)**. U1 flips them to **Landed**.

## 5. Component inventory

**GPUI (2026-11-21).** The React inventory is superseded. Shared widgets are
in `crates/fm-ui/src/widgets/` (gpui-migration U2, U3; their names are in
`gpui-migration-ui.md` §3.1); the shell's close prompt is gpui-migration U4.
View-local views are in `crates/filemanager/src/tools/dbmanager/view/`
(ui-implementer); behaviour and copy are in the tool's `model.rs`,
`draft.rs` and `text.rs` (backend implementer, gpui-migration M12a–M12d).
**Tools never import each other.** The Tar Packager uses the same shared
`MenuButton` and `ShortcutsHelp`.

### 5.1 Shared (gpui-migration U2, U3, U4; dbmanager U2 for icons)

| Widget | Used here for | States |
|---|---|---|
| `button` (`.danger()`, `.quiet()`, `.icon`, `.icon_only`, `.busy`, `.shortcut`) | every action; Delete… and Discard changes (danger) | default, hover, active, focus, disabled, busy |
| `sync_confirm` + `ConfirmSpec` (`cancel_label`, `confirm: None` single-button, `ConfirmVariant::Danger`, icon, `busy`, `wide`, `extra` scrolling region) | leave dialog, delete dialog, blocked delete | open, busy, closed |
| close prompt (gpui-migration U4) | "Close FileManager with unsaved changes?", fed by the model's `unsaved_work` | hidden, shown |
| `MenuButton` | Recent databases | closed, open, empty |
| `ShortcutsHelp` | the §3.11 list | closed, open |
| `text_input` (`.mono`, `.invalid`, `.read_only`, `.multiline`) | field and link-field editors, read-only values, search | default, focus, invalid, read-only, disabled |
| `checkbox` + `CheckState::NotSet` | booleans, checklist rows, Linked only | ticked, clear, not set, disabled |
| `select` | allowed-values fields | closed, open, disabled |
| `tag` | Read-only (lock), Edited, Required, Key, Set when created, Set when linked, Will be added, Will be removed, Not saved yet, Lookup table; U15 adds `.strong()` (the change chip) and the words Link edited | — |
| `MenuButton` | Recent; U16: Add link to… (the hidden empty relations), and adds `track_focus` and `tooltip` (§13.4) | — |
| `Banner`, `Disclosure`, `skeleton_bar`, `kbd`, `text::*` | banners, Referenced by, Details, skeletons | — |
| icons (dbmanager U2 adds) | `arrow-left`, `arrow-right`, `lock`, `plus`, `trash`, `search`, `chevron-left`, `chevron-right`, `undo`, `check`; U15 adds `minus`, `pencil` | — |

### 5.2 View-local (`tools/dbmanager/view/`)

| View | File | Model it reads (M12a–d) | States | Task |
|---|---|---|---|---|
| `DbmanagerView` (frame, banners, layout mode) | `mod.rs`, `banners.rs` | `snapshot`, `loading`, `error`, `notice` | loading, nothing open, open | U2 |
| Session header | `header.rs` | `snapshot` (database, config, backup), `open`, `open_recent`, `reload`, `close_database` | nothing open, open, read-only database, backup; config loaded / missing / failed closed | U2 |
| Empty state | `empty.rs` | `snapshot.recent`, `open`, `open_recent` | no recent, recent | U2 |
| Config problems | `config_problems.rs` | `snapshot.diagnostics`, counts | none, warnings, errors | U2 |
| Workspace (pane layout) | `workspace.rs` | `place` | three / two / one pane | U3 |
| Table nav | `table_nav.rs` | `listed_tables`, `place`, `choose_table` | none listed, list, current is a lookup table; an item's tooltip is the table's `description` (§14.3a) | U3, U19 |
| Object list | `object_list.rs` | `list_state`, `set_search`, `set_offset`, `open_object`, `new_object`, `request_delete_of` | first load, loading, empty, no match, error, page, current item | U3 (U8 New, U11 Delete key) |
| Location bar | `location_bar.rs` | `can_back`, `can_forward`, `back`, `forward`, `place` | — | U3 |
| Object sheet | `sheet.rs`, `section.rs` (U15: the section frame and header row; U16: focusable heading) | `object`, `place`, table view | empty, loading, gone, error, read, edit, create | U3 shell, U4 read, U5–U8, U15 Fields section, U16 Linked objects |
| Linked objects section | `linked_objects.rs` (U16) | `link_group`, `saved_link_count`, `link_editor_open`, `open_link_editor`, `close_link_editor`, `addable_relations`, `linked_list`, `open_linked`, `close_linked`, `show_more_linked`, `retry_linked` (M21) | absent, nothing linked yet, groups; many-to-many group: viewing (closed, open, loading, more, error, read-only), editing (clean, changed: chip, Done disabled); Add link to…: hidden, closed, open, disabled (saving) | U16 |
| Field row and editors | `field_row.rs`, `editors.rs` | `draft`, `edit`, `blur`, `revert_field` | read-only, editable, changed, invalid, problem | U4, U5, U15 (Edited tag icon) |
| Reference field and picker | `reference.rs`, `picker.rs` | `follow`, `open_picker`, `picker`, `picker_search`, `picker_more`, `pick`, `clear_reference`, `close_picker` | link, not set, dangling, staged (old → new, §13); picker loading, results, no match, error, more | U4, U7, U15 |
| Referenced by | `referenced_by.rs` | `referenced_by`, `open_referenced_by`, `show_more_referenced_by`, `retry_referenced_by` (M12h) | none, closed, loading, list, more, error; drawn as groups inside Linked objects (§13) | U4, U16 |
| Save bar, error summary, conflict panel | `save_bar.rs`, `error_summary.rs`, `conflict.rs` | `dirty_count`, `save`, `saving`, `discard`, `conflict`, `reapply`, `discard_mine` | clean, dirty (per-place summary and jump links, §13), saving, blocked; shown | U6, U16 |
| Leave dialog | `leave.rs` | `leave_request`, `confirm_leave`, `cancel_leave` | hidden, shown | U6 |
| Checklist and link fields | `checklist.rs`, `link_fields.rs` | `m2m`, `set_m2m_query`, `toggle_link`, `edit_link_field`, `undo_link`, `staged_rows`, `link_counts`, `link_conflict`, `reapply_link`, `discard_link`; `StagedLink::stored_values`, `draft::{stored_input, stored_text, field_has_editor}`, `open_link_picker`, `clear_link_reference` (§10 decisions 7, 8) | loading, empty, no match, error, read-only, page, staged, conflict; link field: editable, read-only, set when linked, required, edited, invalid, hint, reference; change chip, stage tags with icons, Was line, off-page heading (§13; `LinkCounts.to_update`); drawn only as an editing group's editor (§13.3) | U9, U10, U12, U15, U16 |
| Delete dialog | `delete.rs` | `request_delete`, `delete_state`, `confirm_delete`, `cancel_delete` | checking, confirmable, blocked, impact changed, config changed, deleting | U11 |
| Keys and help | `keys.rs`, `shortcuts.rs` | the model's methods above | — | U2 (first rows), U12 (complete) |

## 6. States, by surface

| Surface | Loading | Empty | Error | Success |
| --- | --- | --- | --- | --- |
| Session | `aria-busy`, "Opening library.db…", header actions disabled | "Open a SQLite database" + recent databases + drop hint (one database file) + the config line | restore failed (warn banner + Try again); the database slot error (error banner); config failed closed (error banner, everything read-only); Edit config failed (`OpenerFailed`) | the header and workspace; config missing (calm info banner); config reloaded (notice) |
| Table list | (comes with the session) | "This database has no tables to show. The config may hide them." | — | the list, with Read-only tags; pickable tables left out |
| Object list | 6 skeleton rows on first load; afterwards the old items stay with `aria-busy` and "Loading…" | "Books has no objects yet." + New; "No objects match “xyz”." + Clear search | an inline error line + Try again | the page, pager, current item |
| Sheet | skeleton field rows | "Choose an object from the list" (+ "or create one with New" when allowed) | "This object no longer exists…" + Back; "New objects can no longer be created in this table." (+ the read-only reason) + Back (§3.8, a new-object place with no draft); a read error + Try again | read, edit, create |
| Referenced by | "Loading…" in the open disclosure | "none" | an inline error + Try again | links + Show more |
| Checklist | skeleton rows | "Genres has no objects." / "Nothing is linked yet." (linked only) / "No genres match" | an inline error + Try again | the page, staged rows |
| Picker | "Loading…" | "No objects match" / "Authors has no objects." | an inline error + Try again | options + Show more |
| Delete dialog | Delete… busy "Checking…" | — (no impact: "Nothing else references it.") | a preview error goes to the banner; ImpactChanged / DeleteBlocked in the dialog | confirmable or blocked |

## 7. Copy

Voice, per `PRODUCT.md`: plain, short and exact. Every write failure says
nothing was changed.

### 7.1 Errors (`DbmanagerErrorKind`)

`errorMessage(error, context)` keeps one entry per kind in a `Record` over the
closed union. `context` is `"read"` or `"write"`; only the entries marked
differ by context. The technical `message` goes in a **Details** disclosure, as
in the other tools.

| Kind | Copy |
| --- | --- |
| `NoDatabase` | Open a database first. |
| `NotAbsolute` | Enter the full path, starting with the drive letter, for example C:\\. |
| `NotAFile` | No file was found at this path. |
| `DatabaseUnreadable` | This file could not be opened as a SQLite database. Check that it is a SQLite file and that you can read it. |
| `OpenerFailed` | The config file could not be opened in an editor. Open it yourself: {session.config.path}. |
| `DropAmbiguous` | Drop one database file at a time. Nothing was changed. |
| `ConfigNotDroppable` | The config can't be chosen by dropping it: the app always uses {session.config.path, or "its fixed config file"}. Nothing was changed. |
| `UnknownTable` | This table is no longer available. Reload to see the current tables. |
| `UnknownObject` | This object no longer exists. Another program may have deleted it. |
| `UnknownRelation` | This relation is no longer available. Reload to continue. |
| `NotEditable` | This is read-only, so it can't be changed. Nothing was changed. |
| `ValidationFailed` | Nothing was saved. Fix the problems below and save again. |
| `Conflict` | “{label}” was changed by another program after you opened it. Nothing was saved. *(delete: Nothing was deleted.)* |
| `SchemaChanged` | The database's structure changed. Reload to continue. Nothing was changed. |
| `ConfigChangedOnDisk` | The config changed while you were editing and was reloaded. Nothing was changed. Check your changes and save again. *(delete: Review the delete again.)* |
| `DatabaseReadOnly` | The database is open read-only, so it can't be changed. Nothing was changed. |
| `Busy` | The database is busy: another program is using it. *(write: Nothing was changed.)* Try again in a moment. |
| `BackupFailed` | The backup copy could not be written, so nothing was changed. Check that the database's folder is writable and has free space. |
| `ImpactChanged` | What this delete affects changed. Nothing was deleted. Review it again. |
| `DeleteBlocked` | Other objects still reference this one, and the database does not allow deleting it while they do. Nothing was deleted. |
| `ConstraintFailed` | The database refused the change: one of its own rules (a constraint or trigger) failed. Nothing was changed. See Details. |
| `Io` | *(read)* The database could not be read. See Details. *(write)* The change could not be written. Nothing was changed. See Details. |
| *Unexpected* | Something went wrong. See Details. |

### 7.2 Field issues (`FieldIssueCode`) and stored-value problems

`issueMessage(issue, field)`, one entry per code. `{limit}` is `issue.limit`.

| Code | Copy |
| --- | --- |
| `required` | Enter a value. *(bool: not reached; reference: Choose an object.)* |
| `wrongType` | This kind of value can't be entered here. |
| `notInteger` | Enter a whole number, like 42. |
| `notReal` | Enter a number, like 3.5. |
| `notBool` | Tick or clear the box. |
| `notDuration` | Enter a duration like 1h30m or 1h 30m, or a number of {unit}. |
| `durationPrecision` | Must be whole {limit}. *(for example "Must be whole minutes.")* |
| `belowMin` | Must be at least {limit}. |
| `aboveMax` | Must be at most {limit}. |
| `tooShort` | Must be at least {limit} characters. *(limit 1: Can't be empty.)* |
| `tooLong` | Must be at most {limit} characters. |
| `patternMismatch` | Doesn't match the expected format{help ? ": " + help : ""}. The pattern itself is shown in mono below: `{limit}`. |
| `notAllowed` | Choose one of the listed values. *(a link-level issue: the issue's own `message`)* |
| `unique` | Another object already has this value. |
| `referenceMissing` | The chosen object no longer exists. Choose another. *(link level: This object no longer exists.)* |
| `notEditable` | This field can't be changed. |
| `unknownField` | This field is no longer available. Reload to continue. |

`problemMessage(fieldValue, field)` covers `ValueProblem`:

| Problem | Copy |
| --- | --- |
| `wrongType` | The stored value is not {a whole number \| a number \| text \| a yes/no value \| a duration}: {raw}. |
| `notBool` | Stored value is {raw}, not 0 or 1. Tick or clear the box to replace it. |
| `outOfBounds` | The stored value is outside this field's limits. |
| `danglingReference` | Refers to a missing object ({raw}). |

Every problem line ends with "Other fields can still be saved." only the first
time it appears on a sheet.

### 7.3 Confirmations and notices

- **Leave a dirty draft:** §3.3.
- **Delete, confirmable.**
  - Title: Delete “{label}”?
  - Description: This deletes it from {table display name}{ and changes N
    other rows}. A backup of the database is saved first. *(when a backup
    already exists: This session's backup is {file name}.)*
  - The impact, grouped and in this order (each line names the count, the
    table and the via):
    - **Also deleted:** "2 objects in Books (via Author): Dune, Emma";
    - **Links removed:** "Contributions: 1 link (Dune). The values stored on
      these links are lost." (the second sentence only when `linkData`);
    - **Reference cleared:** "3 objects in Loans will have Member cleared:
      …";
    - **Reference reset to its default:** the same shape;
    - **Not shown in this tool:** "2 rows in audit_log (via author_id)", with
      no samples.
  - A group with depth ≥ 2 ends "(through the objects above)". A truncated
    count reads "at least 10000". Samples are followed by "and N more".
  - `hasTriggers`: a warn line, "This database has triggers. They may change
    or delete more than is listed here."
  - Buttons: **Cancel** · **Delete**.
- **Delete, blocked.**
  - Title: “{label}” can't be deleted.
  - Description: Other objects still reference it, and the database does not
    allow deleting it while they do. Change or delete those first.
  - **Blocking:** the blocking groups first, under their own heading
    **Blocking the delete** (every group that blocks, whatever its action;
    a blocking group with depth ≥ 2 ends "(through the objects listed
    below)", since the objects it is reached through are in the second
    list); then "If it could be deleted, this would also happen:" and the
    rest under the headings above. *(2026-12-04, from the M13 review: the
    blocking groups had shown under "Also deleted"; fixed by U20.)*
  - Button: **Close**.
- **No impact:** "Nothing else references it."
- **Banners:**
  - Backup: "A backup of the database was saved before this first change:
    {path}." The header's backup line follows `session.backupPath`:
    - Reload keeps it, and no second backup is taken;
    - Close and Open clear it, and the backup notice is removed with it.
  - Config failed closed: "Everything is read-only: {configFailClosed}. Fix
    the config file ({config.path}); it reloads by itself." Action:
    **Edit config** in developer mode only. Not dismissible.
  - No config file (`config.status === "missing"`, info, dismissible for the
    session, no prompt): "No config file was found, so everything is
    editable unless the database prevents it. An administrator can add one
    at {config.path}."
  - Config changed on disk (the fallback, when `configChanged` is still true
    after a session read, which means the watcher missed it): "The config
    file changed on disk. Reload to apply it." Action: **Reload**.
  - Config reloaded (notice, from `onConfigChanged`): "The config was
    reloaded." plus, when a draft lost edits, " These changes no longer apply
    and were removed: {names}." When the new status is `failClosed`, the
    failed-closed banner replaces the plain "The config was reloaded."
    notice only; a notice that lists removed changes ({names}) stays,
    shown alongside the failed-closed banner, so the user still learns
    what was dropped. (Corrected 2026-12-04 to match the code, from the U12
    re-review.)
  - Starter config created (notice, from `editConfig` with `created: true`):
    "A starter config was created at {path} and opened in your editor. It
    changes nothing until you edit it."
  - A dropped `.toml`: the `ConfigNotDroppable` error banner. The current
    database stays open, and nothing else changes.
  - Schema changed: "The database's structure changed. Reload to continue."
    Action: **Reload**.
  - Read-only database: "This database is open read-only: {reason}. You can
    browse it but not change it."
  - State warning: the backend's `stateWarning` text.
  - Deleted: "Deleted “{label}”{ and N related rows}."
  - Reload notice (dropped edits): "After the reload, these changes no longer
    apply and were removed: {field names}."
- **Close prompt (U13):**
  - title "Close FileManager with unsaved changes?";
  - body: one line per tool with unsaved work ("Database Manager: your
    changes to “Dune” are not saved.");
  - **Keep editing** (focused) · **Close without saving** (danger).
- **Config problems:** the summary reads "Config: 2 errors, 1 warning.
  Entries with errors are read-only." Each item shows the severity word and
  icon, then "Line 12, column 3" (or "Table book, field isbn"), then the
  message.

## 8. UI task index

**GPUI (2026-11-21).** The tasks are rewritten in place for
`apps/filemanager` (now `crates/filemanager`, with `crates/fm-ui` and
`crates/fm-shoot`: every live task below also depends on layout L3,
2026-12-02). Backend milestones are those of
[`gpui-migration.md`](gpui-migration.md) (M12a reads and navigation; M12b
drafts, save, create, conflicts, leave and close guard; M12c links and
delete; M12d config watch and Edit config). Shared widgets and the shell
come from gpui-migration U3 and U4.

Rows marked **Done** (archived) or **Archived** link to the plan's record in [`../archive/tasks/dbmanager/`](../tasks/dbmanager/), which is history only (`docs/plans/README.md`). The other rows are live.

| # | Task plan | Goal | Depends on |
|---|---|---|---|
| U1 | [`U1-shared-controls.md`](../tasks/dbmanager/U1-shared-controls.md) | **Archived.** **Superseded:** merged into gpui-migration U2, U3 (and the ten icons into U2 here) | — |
| U2 | [`U2-view-and-session.md`](../tasks/dbmanager/U2-view-and-session.md) | **Done** (archived). View frame, session header with config status, empty state, Open/Recent/Reload/Close, banners, config problems, first shortcuts; the ten new icons | gpui-migration U4, M12a |
| U3 | [`U3-navigator-and-history.md`](../tasks/dbmanager/U3-navigator-and-history.md) | **Done** (archived). Width-based panes, table nav, paged searchable object list, Back/Forward, location bar, sheet shell | U2, M12a |
| U4 | [`U4-object-sheet-read.md`](../tasks/dbmanager/U4-object-sheet-read.md) | **Done** (archived). Sheet read view: typed values, tags, problems, followable references, pickable read-only, Referenced by; review follow-up (2026-12-02): copy from `text.rs` only, Referenced by's own error | U3, M12a; follow-up after gpui-migration M12h |
| U5 | [`U5-field-editors.md`](../tasks/dbmanager/U5-field-editors.md) | Field editors over the model's draft, Edited tags, inline issues | L3, U4, M12b (with R4), M12h |
| U6 | [`U6-save-and-conflicts.md`](../tasks/dbmanager/U6-save-and-conflicts.md) | Save bar, error summary, conflict panel, leave dialog, notices (backup, reload re-check), close-prompt line | L3, U5, M12b |
| U7 | [`U7-reference-picker.md`](../tasks/dbmanager/U7-reference-picker.md) | FK editing with the object picker | L3, U6, M12b (with R4), M16 |
| U8 | [`U8-create.md`](../tasks/dbmanager/U8-create.md) | New object: button, create form, Create/Cancel | L3, U7, M12b, M16 |
| U9 | [`U9-m2m-checklist.md`](../tasks/dbmanager/U9-m2m-checklist.md) | Checklists: paging, search, linked only, staged add/remove, Not saved yet group, link conflicts | L3, U8, M12c, M16 |
| U10 | [`U10-link-fields.md`](../tasks/dbmanager/U10-link-fields.md) | Link-field editors, removal with data, link errors | L3, U9, M12c |
| U11 | [`U11-delete.md`](../tasks/dbmanager/U11-delete.md) | Delete… and the Delete key, impact dialog, blocked, impact changed, config changed | L3, U6, M12c |
| U12 | [`U12-keyboard-and-audit.md`](../tasks/dbmanager/U12-keyboard-and-audit.md) | Edit config, config-reloaded and starter notices, the complete keyboard map, F6 regions, shortcuts help; rendered shortcut tooltips tied to their `*_KEYS` (this tool and the Tar Packager); the "creating closed" state of a new-object place with no draft (§3.8) and the U8 review's create tests | L3, U2–U11, M12d, gpui-migration U13, R9 (gpui-migration M3e and U16), §10 decision 5 (backend: `text::CREATE_NOT_ALLOWED`, `edit_config_book_read_only`); link-field follow-ups from the U10 review (hints, off-page stored values, the FK link picker: §10 decisions 6–8, backend for 7 and 8) |
| U13 | [`U13-window-close-guard.md`](../tasks/dbmanager/U13-window-close-guard.md) | **Archived.** **Superseded:** the prompt is gpui-migration U4; the dbmanager line is tested in U6 | — |
| U15 | [`U15-sections-and-changes.md`](../tasks/dbmanager/U15-sections-and-changes.md) | **Done (c4f1efd + f2c4955, reviewed, on the branch; approved by the human 2026-12-04).** The Fields section (rule, heading, chip), old → new references, stage tags with icons, "Was" on edited link fields, the off-page group renamed and moved, Undo tooltips, the checklist's change chip, `Tag::strong`, icons `minus` and `pencil` (§13) | L3, U12, M21 items 1–2 (§13.5) |
| U16 | [`U16-linked-objects.md`](../tasks/dbmanager/U16-linked-objects.md) | **Done (a939db0 + fa63294, reviewed, on the branch; approved by the human 2026-12-04).** The Linked objects section: many-to-many groups (viewing, editing in place), empty relations hidden behind Add link to…, reverse groups; the save bar's jump links; `MenuButton::{track_focus, tooltip}` (§13) | L3, U15, M21 items 3–6 (§13.5) |
| U17 | [`U17-reference-escape-revert.md`](../tasks/dbmanager/U17-reference-escape-revert.md) | **Done (334b91a, reviewed, on the branch; approved by the human 2026-12-04).** Escape on a changed reference's Change…/Clear (picker closed) reverts the field; with the picker open it only closes it; focus on Change… after (from the U15 review) | L3, U15 (with its review fixes); independent of U16 |
| U14 | [`U14-scenarios.md`](../tasks/dbmanager/U14-scenarios.md) | The 25 screenshot scenarios of §9 and their `steps_play`; the renders and their `critique` are owed to layout L6's first run (or a local Windows run) | L3, U12, gpui-migration U12, M4, R1, R6, R7, M16 |
| U18 | [`U18-field-help.md`](../tasks/dbmanager/U18-field-help.md) | **Approved (2026-12-04); landed (5fe1f47, follow-ups 33b1358).** Field help from the config's `tooltip` key: dashed label underline, hover help, focus tip (§14) | gpui-migration U17, M23 |
| U19 | [`U19-frame-tooltips.md`](../tasks/dbmanager/U19-frame-tooltips.md) | **Approved (2026-12-04); landed (f86f558, follow-ups 61a40ac).** Explanatory tooltips: frame, navigation, lists (§14.5) | gpui-migration U17, M23, M24; same PR as M24 |
| U20 | [`U20-sheet-tooltips.md`](../tasks/dbmanager/U20-sheet-tooltips.md) | **Approved (2026-12-04); landed (fd3b618).** Explanatory tooltips: the sheet, editing parts, pickers, links, dialogs (§14.5); the tool-wide every-control test | gpui-migration U17, M24, U18, U19 |
| U21 | [`U21-sheet-retry.md`](../tasks/dbmanager/U21-sheet-retry.md) | **Approved (2026-12-04); landed (c4992ff).** The failed sheet's Try again reads the object again (`dbmanager.md` §8.1 item 13); view tests (§14.7) | M26 |
| U22 | [`U22-render-fixes.md`](../tasks/dbmanager/U22-render-fixes.md) | **Approved 2026-12-04 by the user (AskUserQuestion).** Four layout fixes from the critique of L6's first renders: reference value left-aligned (B1), Read-only tag under the table name (B2), shortcuts keys wrap after "or" (B3, fm-ui widget and `DESIGN.md`), conflict message wraps (B4) | U14, U18–U21; parallel with U23 and pipeline-dbcheck U5 |
| U23 | [`U23-scenario-framing.md`](../tasks/dbmanager/U23-scenario-framing.md) | **Approved 2026-12-04 by the user (AskUserQuestion).** Scenarios end on their subject: diagnostics expanded; m2m, link-fields, link-remove by the save bar's jump link; referenced-by and validation scrolled (B6); no harness or model gap | U14; parallel with U22 |

U9/U10 and U11 may run in parallel once U8 (resp. U6) and M12c land.
**Shared working tree (planner, 2026-12-03, at the orchestrator's
request).** Runs share one checkout. U11 may run beside one of U7, U9 or
U10, never U8 (both edit `object_list.rs`, `sheet_header.rs`,
`shortcuts.rs`, `keys.rs`). To make those pairs disjoint, U7, U9, U10 and
U11 keep their tests in child modules `view/tests/<x>.rs` (one `mod <x>;`
line appended to `view/tests.rs`), touch `view/mod.rs` only for named
registration lines, and only U11 edits `keys.rs`. Each task plan says so.
gpui-migration M13 (now text only: the chapter without image lines, the
checklist written but not run) runs after U14. Layout L6 runs after M13:
it turns `windows-build` back on, and its first run supplies U14's owed
renders. L6 then stops; the ui-designer critiques the `dbmanager-*`
renders in that run's `run1`, light and dark, with the checks in U14's
"Skill" section; fixes land in their own ui-implementer runs, each with a
new task plan written from the findings; then L6 commits the images after
the human's side-by-side review.

**Review follow-ups (planner, 2026-12-03, from the U6 review at cefa3f2
and the U7/U11 reviews at 9df8a46 and 1eaa8e5; no change of scope or
design).**

- The save bar hides on an existing object with no field editor and no
  editable relation (U6 hid it only with no draft, so an editable table
  whose fields are all read-only showed a permanent "No unsaved changes"
  bar). Placed in U9, where the checklists' editability is known; the
  create form keeps its bar.
- U12 takes the rest: links that stay live while saving (Referenced by,
  the reference follow link) and a navigation test that proves the view
  (Forward included); test clean-up (`draft_matches` vs `read_body`,
  summary clicks on select and checkbox fields, `focused_editor`, a wrong
  comment, `banners::plan`); the help-rows test once `BOUND` goes; the
  tooltip guard skipping `view/tests/`; and, optionally, moving U11's
  three-frame `steer_hint` for `DeleteNotice` into `follow_focus_hint`.
- File-list gaps found by the U7 and U11 runs (`editors.rs`'s Reference
  arm; `sheet.rs`, `workspace.rs` `Data.delete`, the third argument of
  `sheet_header`, the existing `shortcut_rows_are_the_sessions` test; U7
  made `FmButton::into_button` pub in fm-ui) are written into U8, U9, U10
  and U12. U14 was checked: its tags exist in the code (except
  `db-edit-config`, which U12 adds) and its file list holds.
- **`CLAUDE.md` drift is accepted until gpui-migration M13.** Its Status
  ("read-only; the editing controls are to come") and its `view/` list
  are behind the code. It is not refreshed earlier: the list changes
  again with every U task through U12, and UI runs share a tree, so one
  refresh at M13 (after U14) is cheaper and conflict-free. Every live U
  task plan says the code wins over `CLAUDE.md` for these views, and M13
  names the refresh explicitly.

**U8 review follow-ups (ui-designer, 2026-12-03, from the review of
f4fe5a7; U8 approved).** U9 is running and does not change.

- U12 item 16: the "creating closed" state (§3.8), with its test; it
  waits on §10 decision 5 (backend copy and fixture: dbmanager M18).
- U12 items 17–19: Ctrl+N from the list's search input; Ctrl+S on the
  create form (clean and filled) and Create/Cancel activated from focus;
  no "Created <label>." in the drawn tree after a create.
- U14's critique list: a read-only field's known default on the create
  form is raw text (a bool default reads 0/1, an allowed-values field
  shows the stored value, not its label); selects and checkboxes with an
  unknown database default get no "Database default" cue.

**Render critique follow-ups (ui-designer, 2026-12-04, from the
`critique` of layout L6's first green `windows-build` run: PR #66, run
47434880369, head b8e3d1f).** The blockers are U22 (view) and U23
(scenarios); L6 commits the images after both land and a new run is
reviewed. These items do not block an image and are left for later:

- Copy (requests to the planner; `text.rs` is the backend's):
  - the empty state's intro says "Choose one of the recent databases
    below", but the Recent list is above it;
  - "Choose an object from the list, or create one with New" names a
    button that reads "New author" / "New book", and has no final period;
  - the delete dialog's "(via author_id)" and "(via book_id)" show column
    names where the other lines use labels ("via Author").
- On the create form, an unset Publisher offers "Change…" while an unset
  Author offers "Choose…". They should agree (check the model's `choose`
  flag for nullable references).
- Paths in mono: the backup notice's path and the header's "Backup:" line,
  and the starter-config notice's path, are in body text.
- `dbmanager-edit-config`: right after "Created a starter config…", the
  header still says "No config file…". Check whether the header waits for
  the watcher's reload (scenario timing) or keeps stale state (model).
- The collapsed config problems panel has no tone icon or colour for its
  error count.
- `dbmanager-create` and `dbmanager-edit-config` render the clicked button
  ("New book", "Edit config") in its hover fill: park the pointer in those
  scenarios too (U23's `park_pointer`).
- The shortcuts popover cuts a half-visible row at its bottom edge with no
  sign that it scrolls.
- The "Fields" section heading sits 2 px right of "Linked objects".

## 9. Screenshot scenarios for the manual (committed by layout L6)

*(Heading amended 2026-12-03: gpui-migration M13 is now text only; layout
L6 renders these from one `windows-build` run and commits them; §8.)*

Rust harness scenarios named `dbmanager-*` (dbmanager U14), built on the
example schema and config (`examples/dbmanager/`) through the fixture backend. The windows are 1366×800 (three panes) unless
noted; 1000×700 is the default window (two panes).

| Shot | Window | Shows |
| --- | --- | --- |
| `dbmanager-empty` | 1000×700 | nothing open: the empty state with two recent databases and the config line |
| `dbmanager-no-config` | 1366×800 | a database open with no config file: the calm "No config file" banner and the header line |
| `dbmanager-tables` | 1366×800 | the three panes: the table rail (a read-only table tagged Read-only; Publishers absent, because it is pickable), Authors' object list, no object open |
| `dbmanager-object` | 1366×800 | book 1 "The Quiet Harbour": Author as a link, Publisher, Format (enum), In print (checkbox), Audiobook length `7h30m` (duration with hint), Revision read-only, the Genres checklist below (after U16: the Linked objects section) |
| `dbmanager-object-two-pane` | 1000×700 | the same book in the two-pane layout |
| `dbmanager-narrow` | 800×560 | one pane: the sheet with Back |
| `dbmanager-picker` | 1366×800 | the Author picker open on "The Quiet Harbour", searching "as" |
| `dbmanager-validation` | 1366×800 | inline issues on "The Quiet Harbour": Pages "0" below the minimum, Audiobook length "90ms" (`durationPrecision`), Price "5000" above the maximum 1000 (the ISBN is create-only, so it is not edited), with the Edited tags and the save bar "3 unsaved changes" |
| `dbmanager-m2m` | 1366×800 | the Genres checklist on "The Quiet Harbour": Poetry and History ticked, Fiction unticked, "2 to add · 1 to remove" |
| `dbmanager-link-fields` | 1366×800 | the Contributors checklist on "The Quiet Harbour": Castellan, Mira ticked, being added as translator with position 1; the existing Okafor, Tomas given position 2 |
| `dbmanager-link-remove` | 1366×800 | book 2 "Salt and Iron": Castellan, Mira (translator, position 1) unticked with no edits, so the note shows the stored values: "Will be removed with its fields: Role translator, Position 1" + Undo |
| `dbmanager-create` | 1366×800 | a new book: defaults prefilled, Required tags, the Create button |
| `dbmanager-conflict` | 1366×800 | the conflict panel after a save: Yours / Now |
| `dbmanager-pickable` | 1366×800 | the publisher "Northwind Press" opened from "The Quiet Harbour"'s link: the Lookup table tag, the read-only reason line, no save bar, Back |
| `dbmanager-referenced-by` | 1366×800 | the author "Lindqvist, Ada" with "Books · via Author · 2" opened |
| `dbmanager-delete` | 1366×800 | the delete dialog for the author "Lindqvist, Ada": also deleted, links removed with link data lost, through the objects above |
| `dbmanager-delete-blocked` | 1366×800 | the blocked dialog for the publisher "Northwind Press" (a mock config making `publisher` editable with delete allowed) |
| `dbmanager-diagnostics` | 1366×800 | the config problems panel expanded: one error with line/col, one warning |
| `dbmanager-readonly-config` | 1366×800 | a config with a syntax error: the everything-read-only banner and read-only fields |
| `dbmanager-config-reloaded` | 1366×800 | a dirty book after the automatic reload: the notice "The config was reloaded. These changes no longer apply and were removed: Pages." |
| `dbmanager-edit-config` | 1366×800 | developer mode: Edit config in the header and the "starter config was created" notice |
| `dbmanager-backup` | 1366×800 | the backup banner after the first save, the backup line in the header |
| `dbmanager-leave` | 1366×800 | the "Discard unsaved changes?" dialog |
| `dbmanager-close-prompt` | 1366×800 | the "Close FileManager with unsaved changes?" dialog (the mock fires a close request) |
| `dbmanager-shortcuts` | 1366×800 | the keyboard shortcuts popover |

Accessible names the shots rely on:

- **Header and session:** "Open database…", "Recent", "Reload", "Close
  database", "Edit config" (developer mode), "Keyboard shortcuts".
- **Navigation:** "Back", "Forward", "New {objectName}" or "New"
  (accessible name "New object in {table}"), "Search {table}", "Linked
  only".
- **Sheet:** "Save", "Create", "Discard changes", "Delete…", "Change…",
  "Clear", "Show more".
- **Dialogs and banners:** "Delete", "Cancel", "Close", "Keep editing",
  "Re-apply my changes", "Discard my changes", "Close without saving".

## 10. Requests to the planner (contract)

**Applied (`dbmanager.md` §8.4):**

1. `configFailClosed`;
2. the pinned client names;
3. `session()` is cheap after the first call;
4. `objectName`;
5. `M2mQuery.only`, which U9 now uses for a link conflict instead of paging.

**Settled by the planner (`dbmanager.md` §2.8, §8.3; M10, M13):**

1. `reload()` keeps `backupPath` and takes no second backup. `close()` and
   `open()` start a fresh session and clear it. The header line and the
   backup notice follow the snapshot.
2. `dbmanager://config-changed` fires only after the reload completes, so
   `session()` from the handler sees the new state.
3. A dropped `.toml` is refused with the new kind `ConfigNotDroppable`,
   before any open, and the current database stays open. There are now 22
   kinds.

**Decisions after the planner's check of U5–U12 and U14 against commit
158f0ea (2026-12-03, ui-designer).** Each task plan named here is updated
and carries a dated note.

1. **No saved notice (U6).** `Notice` has no saved variant and gets none.
   A save's success is the clean save bar ("No unsaved changes"), Save
   disabled and focus on the sheet heading. (Corrected 2026-12-03, from
   the U6 review: that focus move is the view's, not the model's. The
   model hints `SheetHeading` only after a create; after a save, the view
   (`view/mod.rs`) parks `SheetHeading` itself when Save or Discard
   disabled itself under focus.) `announcement()` is not
   drawn (§12.1; whether to draw announcements at all is
   `gpui-migration-ui.md` §11 Q1). No backend change.
2. **No "Created <label>." notice (U8).** Same rule: the created object
   replacing the form is the feedback. No backend change.
3. **Checklist read errors are per relation (U9)**, as the object list,
   Referenced by and the picker already are. **Backend request:**
   `M2mState` gains `pub error: Option<ViewError>`; `m2m_done` sets it
   on a failed read instead of `fail_db`/`fail` (the global banner), and
   `fetch_m2m` clears it when a read starts; `page` keeps the last page.
   Try again is `set_m2m_query` with the state's current values (no new
   method). A model test that a successful re-read clears the error.
4. **New uses `.tooltip(..)` plus `.shortcut(..)` (U8, U12).** **Backend
   request (copy):** `text::new_object_tooltip(table)` returns "New object
   in {table}" with no keys (drop the `key_hint(NEW_KEYS)` suffix); the
   button adds ". Shortcut: Ctrl+N". Update its text test
   (`copy_picker_create_checklist_strings`) and the docs that quote the
   old "(Ctrl+N)" form, if any outside the archive.

**Planner, 2026-12-03:** decisions 3 and 4, the Change… tooltip U7 asked
for (`text::change_reference_tooltip`) and U14's two-recent fixture
(`DbmanagerFixture::EmptyRecent`) are one backend task,
[`M16-ui-contract-gaps.md`](../tasks/dbmanager/M16-ui-contract-gaps.md)
(`dbmanager.md` §5), ordered before U7. No doc outside `docs/plans/`
quotes the old "(Ctrl+N)" tooltip; the archived M3d and U13 do, as history.

5. **A new-object place with no draft draws "creating closed" (U12,
   2026-12-03, ui-designer, from the U8 review at f4fe5a7; §3.8).**
   **Backend request (copy and fixture), for the planner to write as a
   backend task before U12:**
   - `text::CREATE_NOT_ALLOWED: &str = "New objects can no longer be
     created in this table."`, with a line in the copy test;
   - `FixtureEnv::edit_config_book_read_only(&self)`, like
     `edit_config_book_pages_read_only`: the example config with
     `mode = "read-only"` added under `[tables.book]`, so a view test can
     make Books non-creatable and reload.

   No model change (`cancel_new` works without a draft). U12 stops and
   reports if either is missing.

   **Planner, 2026-12-03:** written as the backend task
   [`M18-create-closed-copy.md`](../tasks/dbmanager/M18-create-closed-copy.md)
   (`dbmanager.md` §5), ordered before U12. No doc outside `docs/plans/`
   quotes the string. M18 touches no `view/` file.

6. **Link fields keep their hints and the length counter (U12,
   2026-12-03, ui-designer, from the U10 review at 5114ee2; §3.6).** U10's
   plan left them out; that was an omission, not a decision. They show
   under staged rows only (§3.6 says how and why). **No backend change:**
   `text::hint_line`, `text::HintParts::read`, `text::duration_hint` (via
   `hint_line`) and `text::char_counter` exist and are public. The view
   work is U12 item 20.
7. **The view reads stored link values from the model, not its own copy
   (U12, 2026-12-03, ui-designer, from the U10 review; §3.6).** Two
   findings, one fix. (a) An off-page staged update in Not saved yet draws
   only its editable fields, because the view has no stored values there.
   (b) `view/link_fields.rs` copies `draft.rs`'s private
   `input_from_value` and `shown_text` (as `stored_input`,
   `stored_text`) and its own `stored_has_editor`, which already disagrees
   with `draft.rs`'s `has_editor` on FK fields. Confirmed: the view must
   read these from the model, so the editor state, the shown text and
   "has an editor" have one source. **Backend request (model reads, for the
   planner to write as a backend task before U12):**
   - `StagedLink::stored_values(&self) -> Option<&[FieldValue]>`: the
     link's values as read when it was staged (`LinkBase::values`); `None`
     for an add;
   - in `draft.rs`, made public (free functions, documented):
     `pub fn stored_input(view: &FieldView, value: Option<&FieldValue>) -> Input`
     (the editor state of a stored value: a missing value is NULL, not the
     default; references from `FieldValue.link`; it is `initial_input` for
     the `Some` case), `pub fn stored_text(view: &FieldView, value:
     Option<&FieldValue>) -> String` (a stored value as read: "Not set",
     "{n} bytes" for a blob, the reference label or
     `text::REFERENCE_UNNAMED`, Yes/No, an allowed value's label, the text),
     and `pub fn field_has_editor(view: &FieldView, new: bool) -> bool` (today's
     private `has_editor`). `StagedLink::removal_values` uses `stored_text`,
     so the removal line and the row agree;
   - the fixture for the view test is decision 8's
     `add_reference_link_field` (its Position is create-only);
   - model tests: `stored_values` is `Some` for an update and a remove and
     `None` for an add; `stored_text` of each kind (a bool, an allowed
     value, a blob, a reference with and without a label, NULL);
     `field_has_editor` of a create-only field is true only when `new`.

   No change to `edit_link_field`. The view work is U12 item 21.
8. **Reference (FK) link fields get the picker (U12, 2026-12-03,
   ui-designer, from the U10 review; §3.6).** Today an FK link field draws
   read-only text: on a staged add it shows "Not set" with no way to set
   it, and when it is also required on create the add carries an unfixable
   "Enter a value." issue, Save stays blocked, and the field shows no
   **Required** tag. Decided: offer the picker; do not forbid such fields in
   the config (§3.6 says why). The domain already accepts it
   (`fm-dbmanager`'s `session/links.rs` resolves `Reference` changes of link
   fields through `resolve_references`), and `draft.rs` already builds a
   `Reference` editor for FK link fields on an add. **Backend request
   (model and fixture, for the planner, same task as decision 7):**
   - `PickerState` gains `pub link: Option<(String, ObjectKey)>`: the
     relation and the other object when the picker serves a link field
     (`field` is then the link field's column); `None` for an object field,
     as today;
   - `pub fn open_link_picker(&mut self, relation: &str, other: &ObjectKey,
     field: &str, cx)`: opens the picker over the link field's
     `foreign_key` target and reads its first page; does nothing while a
     write runs, when the relation is not editable, or when that row's
     field has no editor (`field_has_editor`: a create-only field on an
     existing link);
   - `pick(key, cx)` and a new `pub fn clear_link_reference(&mut self,
     relation: &str, other: &ObjectKey, field: &str, cx)` stage the
     reference on the link (an existing link not yet staged becomes an
     update from its page option, as `edit_link_field` does; an off-page
     staged row uses its own state), through a `StagedLinks` /
     `StagedLink` reference setter like `Draft::set_reference`; the
     staged field is then **Edited** and its issues follow, as for other
     link fields;
   - `FocusHint::LinkPickerTrigger { relation: String, other: ObjectKey,
     field: String }`, hinted by `pick` and `close_picker` when the picker
     served a link field (`PickerTrigger(field)` stays for object fields);
   - the picker closes (with that hint) when its link stops having that
     editor: `undo_link` or `toggle_link` of that link, a reload that
     drops it, or `set_m2m_query` that takes an unstaged row off the page;
   - a fixture: `FixtureEnv::add_reference_link_field(&self)` recreates
     `contribution` in the fixture's temp database with an extra
     `publisher_id INTEGER NOT NULL REFERENCES publisher(id)` (no
     default, so it is required on create; existing rows get publisher
     1), and in the fixture's config adds `columns = ["book_id",
     "author_id"]` to `[many_to_many.contribution]` (with a third FK the
     pair must be named; `docs/dbmanager-config.md`) and `mode =
     "create-only"` to `[tables.contribution.fields.position]` (so an
     existing link has a Set-when-linked field for decision 7's view
     test), so a view
     test can reload and find the Contributors and Contributions
     checklists with a required FK link field "Publisher" (check that the
     resolved `M2mView.link_fields` has it with `foreign_key` set and
     `required_on_create`);
   - model tests: opening, picking and clearing on a staged add and on an
     existing link (stages an update carrying its `linkVersion`); a
     required FK link field on an add blocks Save until picked, and
     saving after the pick writes the link; refused on a create-only FK
     field of an existing link; closes on `undo_link`.

   The view work is U12 item 22. Until it lands, a required-on-create FK
   link field cannot be added from the UI (known; the example database
   has none).

   **Planner, 2026-12-03:** decisions 7 and 8 are one backend task,
   [`M19-link-field-reads-and-picker.md`](../tasks/dbmanager/M19-link-field-reads-and-picker.md)
   (`dbmanager.md` §5), ordered before U12. Two additions the request
   implied: `StagedLinks::set_reference` (the staging setter), and the
   fixture's `display_name = "Publisher"` (the column's name is
   otherwise `publisher_id`). The fixture changes the schema, so a view
   test calls it before the view starts or follows it with a full reload
   (`DbmanagerModel::reload`); a config-file reload does not re-read the
   schema (U12 item 22 now says so). M19 touches no `view/` file. The
   U10 reviewer's gap B3 (link-level `issues` from a save) needs no new
   fixture: `FixtureEnv::exec` deleting the other object of a staged add
   gives `ReferenceMissing` (model test `link_errors_attach_to_rows`, on
   Genres); M19 adds the Contributors counterpart.

9. **The PageUp/PageDown help row names checklists (U12 item 24,
   2026-12-03, ui-designer).** U9 binds PageUp/PageDown in a checklist
   (`"DbChecklist"`), so the help row's "when" text, "Focus is in the
   object list", is now wrong by omission. Decided: change it. **Backend
   request (copy, `tools/dbmanager/text.rs`, the `PAGE_KEYS` row of
   `SHORTCUTS`):** `when: "Focus is in the object list"` becomes
   `when: "Focus is in the object list or a checklist"`. The action,
   "Previous or next page", stays (it was already neutral), and so do the
   keys. No other row changes: Up/Down/Home/End are not bound in
   checklists. Nothing outside `text.rs` quotes the string (the manual has
   no Database Manager shortcut table); U12's help test compares against
   `text::SHORTCUTS` itself, so it follows the change with no edit. §3.11
   is updated.
10. **Focus when the model closes a link-field picker (U12 item 22,
   2026-12-03, ui-designer, from M19).** The model closes a link picker by
   itself, hinting `FocusHint::LinkPickerTrigger { relation, other, field }`,
   when that row stops having that editor (`undo_link`, `toggle_link` to a
   removal, `discard`, a page read that drops an unstaged row, a reload
   that drops the staging, field or relation, a link conflict that sets
   the change aside, `reapply_link` re-staging a removal on that row). The hinted Change…/Choose… may then not be drawn.
   No §3.10 rule covered it. Decided, in this order:
   1. **Focus elsewhere stays.** If focus was not inside that picker's
      popover (its panel, search or rows) at the last draw before the
      close, the hint is dropped and focus does not move. A close the
      user did not cause never takes focus from where they are working
      (a config-watcher reload, an async page or conflict read).
   2. **The trigger, when it is still drawn.** If focus was in the
      popover and the hinted row's Change…/Choose… is drawn, focus it (as
      after a pick or Escape).
   3. **Else the sheet's `h2`.** The same fallback as a save-bar button
      that disables under focus (§3.7 item 6) and a place change: it is
      always a focus stop in the same pane, and Tab/F6 continue from it.
      While the sheet loads it waits, as `SheetHeading` does; if no sheet
      is drawn (a reload left the place), the hint is dropped.
   Not chosen: the row's checkbox (the view holds no focus handle for it,
   and the row may be off the page or gone) and the checklist's heading
   (not a focus stop; making it one would add a Tab stop per relation).
   Either way the hint is consumed in that draw: it never stays parked in
   the view's `pending_hint`, where it would block the save bar's
   fallback, and focus is never left on the closed popover's handles.
   No backend change: M19's hint carries what the view needs. The view
   work and its tests are U12 item 22.
   **Planner note (2026-12-03, M19 review of a061b35).** The close-site
   list above gained `reapply_link` ("Re-apply my change" on a link
   conflict can re-stage a removal on the picker's row); the backend
   change is dbmanager M20. M20 also decides that a delete dialog closes
   no picker (link pickers stay under the modal, as object-field pickers
   already do) and that the staleness check ignores the dialog and a
   running write, so a background read during the dialog no longer closes
   a link picker whose row is unchanged. Nothing changes for the view:
   rules 1–3 apply whatever closed the picker, so U12 item 22 is
   unaffected.

No requests remain from the Tauri contract. The GPUI requests are in
`gpui-migration-ui.md` §8; the latest, **R9** (2026-12-03,
`fm_ui::probe::tooltip`, for U12's tooltip tests), is answered: the
probe side is gpui-migration M3e, the widget side gpui-migration U16; both
land before U12.

## 11. Questions for the human: answered (2026-11-16)

1. **Structure:** three panes with Back/Forward history. **Confirmed.**
2. **Opening from the list:** the arrow keys move and Enter opens.
   **Confirmed.**
3. **Delete key:** on a focused object, it opens the delete confirmation.
   **Yes** (U11).
4. **Window close with unsaved edits:** prompt. **Yes**, through M14's
   `guardWindowClose` / `closeWindow` (U13).
5. **No config:** show a clear banner, with no prompt. (The question was
   about "Open without config", which no longer exists: the config is fixed.
   A missing config file gives the calm "No config file" banner, §7.3.)

No questions remain open.

## 12. GPUI implementation (2026-11-21)

This section turns §1–§9 into GPUI terms. Where it differs from an earlier
section, it wins. The design (structure, places, drafts, copy, keyboard map)
is unchanged.

### 12.1 What changes

- **State lives in the model** (`tools/dbmanager/model.rs`, `draft.rs`):
  places, history, list states, the draft, staged links, the picker, save,
  conflicts, delete, notices and the config re-check (§3.2's "store").
  Views render it and call its methods; they own focus, layout, key
  bindings and purely visual state (hover, scroll, which disclosure is
  open when the model does not hold it).
- **Validation** is `fm_dbmanager::rules::validate`, called by the model as
  the user types; config patterns are full Rust `regex`.
- **Copy** is in `tools/dbmanager/text.rs` (§7's tables are its spec).
- **Layout is width-based**, not container queries: the workspace width is
  the window width minus the sidebar (192 px, at most 40%) minus the view's
  48 px padding. ≥ 1088 px (68rem): three panes; 736–1088 px: two panes;
  below 736 px (46rem): one pane. At 1366×800 → three; 1000×700 → two;
  800×560 → one. The sheet's property layout is two columns (label 176 px)
  when the sheet is at least 576 px (36rem) wide, else stacked.
- **The save bar** is the last item of the sheet pane's column, outside its
  scrolling region, so it stays visible (no sticky positioning). The
  under-34rem whole-view scroll is dropped (the 560 px minimum window never
  reaches it).
- **Labels and keys:** `aria-*` wiring goes. Every control has a visible
  label or a tooltip; buttons with shortcuts carry the tooltip "Shortcut:
  …". Accessible names that added context ("Open Herbert, Frank in
  Authors", "Role for Ada Lovelace", "New object in Books") become the
  control's tooltip. F5/Ctrl+R need no default prevention (no webview).
- **Announcements** (the polite announcer) are not rendered. Focus moves
  (§3.10) come from the model's focus hints (`take_focus_hint`, request R5
  in `gpui-migration-ui.md`).
- **Dialogs** are `widgets::dialog::sync_confirm`; their shadow is
  gpui-kit's fixed one. Focus returns to the opener only when it was
  opened from the keyboard.
- **Pickers and menus** are gpui-component popovers anchored under their
  trigger.
- **Mouse back/forward** buttons: GPUI's `MouseButton::Navigate(Back|Forward)`.
- **Dropped:** the 200% text pass, axe, jsx-a11y, `/impeccable audit` (D15,
  D16, D20).

### 12.2 Parity list (the reference for the views and U14)

- Frame: the tool view pads 16/24; session header, banners (8 px apart),
  config problems, then the workspace, 12 px apart. Panes on `surface`,
  1 px `border` rules between them, no radius or shadow; the workspace has a
  1 px border rule above it and fills the remaining height; each pane
  scrolls on its own.
- Header: h1 (20 px 700) = database file name or "Database Manager"; the
  path mono 13 px muted, wrapping; the config line 13 px (path in mono); the
  Read-only tag; the backup line (13 px muted, mono name, full path as
  tooltip); actions right, 8 px apart, wrapping: Open database…, Recent,
  Reload, Close database, Edit config (developer mode), Keyboard shortcuts.
- Table nav (three panes: 192 px column; two panes: a disclosure "Table:
  Books" above the object list in an 288 px navigator): items like the tool
  sidebar's (padding 8/12, radius 6; current: `surface_sunken` fill, 600,
  the accent dot), a Read-only tag on read-only tables.
- Object list (288 px): heading (16 px 600) = table display name with the
  Lookup table tag when pickable; toolbar (search input with `search` icon,
  New); rows 32 px high (label, wrapping off, end-ellipsis; tooltip full
  label), current row `surface_sunken` + dot; pager "26–50 of 312" with
  `chevron-left`/`chevron-right` icon-only buttons (tooltips "Previous
  page", "Next page").
- Sheet: location bar (Back/Forward quiet with arrow icons, tooltips "Back
  to Dune (Alt+Left)"; breadcrumb Table / Object, the table part a quiet
  button); eyebrow (13 px muted) table name; h2 (20 px 600) the label; tags;
  Delete… (danger, trash icon) right; then fields (rows 8 px apart:
  label 14 px 600 | value; hint line 13 px muted; issue lines `danger` with
  `x-circle`; problem lines `warn` icon + `text`), checklists, Referenced by;
  the save bar (`surface`, 1 px rule above, padding 12/24): status text,
  Discard changes, Save/Create (primary).
- Read-only values are read-only inputs (`surface_sunken`, no border, full
  text, selectable), never the disabled look.
- Accepted differences: those of `gpui-migration-ui.md` §4.6 (A1, A4, A5,
  A7, A8, A9, A12, A14, A15).

### 12.3 Keyboard map (GPUI)

§3.11 holds, bound in the view's key context `Dbmanager` with
`KeyBinding`s; Ctrl/Alt chords work inside inputs; plain keys (Up, Down,
Home, End, PageUp, PageDown, Enter, Delete) act on the focused list only;
held keys do not repeat an action. F6/Shift+F6 cycle focus between the
table nav, the object list and the sheet's first control. Escape reverts the
focused changed field (`revert_field`), else closes the picker or menu;
with a picker open it only closes it (a reference field: §3, task U17).
In a multi-line field Tab and Shift+Tab move focus on and back (the view
captures gpui-component's `IndentInline` / `OutdentInline`: U12's
`editors::tab_leaves`), and Ctrl+] / Ctrl+[ (the input's own `Indent` /
`Outdent` bindings) indent and outdent the line (corrected 2026-12-04, U12
re-review).

Key-cap labels are copy (gpui-migration-ui.md V12, 2026-12-02): the help
rows and every button hint take their key names from `text::SHORTCUTS` and
the `*_KEYS` constants in `tools/dbmanager/text.rs` (gpui-migration M3d);
views write none. gpui-migration U13 moves the landed header and empty
state onto them; U6, U8 and U12 bind theirs the same way.

### 12.4 Model requests

Listed in `gpui-migration-ui.md` §8: R4 (the `EditorInput` editor API, the
picker in the model, `request_delete_of`), R5 (consumable focus hints with
the variants this view needs), R6 (scenario fixtures), R7
(`Shell::request_close` for the close-prompt scenario).

## 13. Sections and visible changes on the sheet (2026-12-03, ui-designer)

**The request (the human, verbatim):** "That database manager foreign key
linking is a little difficult to tell what exactly is changing. Make sure
that there is a clear differentiation for sections."

**Second request, same day (the human, verbatim):** "Hide many to many
tables with no data. If there is data, show it in the parent linked
children section." Two questions were answered by direct answer (§13.7):
an empty relation is added through one **Add link to…** control, and a
relation with links shows as a group in the linked-objects section (today's
Referenced by, renamed **Linked objects**), editing opening from that
group. On 2026-12-04 the human answered the last open question (§13.7,
item 5): an empty reverse group hides too, so Linked objects shows only
what is actually linked. This section is the design with both requests
and that answer folded in; nothing of it is implemented yet.

**Method.** `/impeccable shape` (4.9.0), launcher `impeccable context`
run from the repository root with `--target` the sheet; it loaded
`PRODUCT.md` and `DESIGN.md`. A refinement inside the established world
("The Packing List"): no new visual world, no new token. No structured
question tool and no screenshots (Windows only, postponed), so the brief
is designed from the code at the U12 working tree (`view/sheet.rs`,
`field_row.rs`, `picker.rs`, `checklist.rs`, `link_fields.rs`,
`referenced_by.rs`, `save_bar.rs`, and for the second request also
`model.rs`, `text.rs` and fm-ui's `menu_button.rs` and `disclosure.rs`) and
the tokens; assumptions are marked *(assumed)*, and U14's critique
verifies the result (§13.6). The second request's discovery was the
human's two answers; shape was run again (context reloaded) and the
direction below extends the first one.

### 13.1 What the code does today (the findings the design answers)

1. **The sheet has no section structure.** Fields, each checklist and
   Referenced by are siblings in one column 16 px apart. The fields have no
   heading at all; a checklist heading and "Referenced by" are the same
   16 px 600 `h2`; there is no rule between them. A checklist's ruled rows
   start straight under the last field row, so the eye cannot tell where
   the object's own values stop and its links start.
2. **A changed reference loses its old value.** After Change… the field
   shows only the new label (plain text) and an Edited tag; what it was is
   gone until Discard. Clear shows "Not set" the same way.
3. **The three kinds of staged link change look alike.** Will be added,
   Will be removed and Edited are the same muted outlined tag with no icon,
   placed at the row's far right after the link-field editors, so on a
   wide sheet they sit far from the label they describe, and they move as
   the editors wrap. Only removal has a second cue (strike-through).
4. **"Edited" means two things in one row.** A staged update's row tag is
   "Edited" (`LINK_EDITED`), and each changed link field in that row also
   carries "Edited".
5. **A link-field edit does not say what it was.** The editor shows the
   new value; the stored one is not on screen.
6. **Counts hide updates.** The section line is "3 linked · 2 to add · 1 to
   remove"; a staged update is not counted, so a relation with only edited
   links reads as unchanged at its header.
7. **"Not saved yet" names two different things:** the create form's
   status (save bar, sheet header tag) and the checklist's group of staged
   rows that are not on the page. The group also sits between the toolbar
   (search, pager) and the list the toolbar controls.
8. **The save bar counts but does not locate.** "3 unsaved changes" with
   no hint of which sections hold them, though they may be scrolled away.
9. **Referenced by does not say it is read-only navigation.** Nothing
   tells the user that a change made on this sheet does not touch it.
10. **Undo is anonymous.** Every staged row's Undo reads "Undo" with no
    tooltip naming what it undoes.

For the second request (2026-12-03):

11. **Every many-to-many relation is a full checklist, linked or not.** A
    book with no genres still draws the Genres heading, a toolbar and a
    page of every genre, so an object with three relations shows three
    long lists, mostly of things it is not linked to. What the object *is*
    linked to is a checked box somewhere in them (or behind Linked only).
12. **Links are in two places.** Objects that point here (reverse
    foreign keys) are in Referenced by at the foot; objects linked through
    a junction are in the checklists above it. Both answer "what is
    connected to this object", in two different shapes.

### 13.2 Design brief

1. **Job and audience.** The Database Manager user (`PRODUCT.md`): someone
   who links two objects or repoints a reference several times a day and
   must be sure, before Save, of exactly what will be written. Visitor mode:
   **Operate.** Success is that a glance at the sheet answers "what is
   this object connected to, what is about to change, and where" without
   reading every row.
2. **Outcome and proof.** Four things are unmistakable on one sheet:
   - **which section you are in:** the object's own **Fields**, and
     **Linked objects** (everything connected to it);
   - **what it is linked to:** each relation with links is one group,
     "Genres · 3 linked", whose links can be followed; a many-to-many
     relation with no links takes no space (it waits in **Add link
     to…**), nor does a reverse relation with none; with nothing linked
     at all the section says "Nothing is linked yet.";
   - **what each change is:** a repointed reference shows *old → new*; a
     link change says whether it is an add, a removal or an edit of the
     link's fields, by icon, word and position (never colour); an edited
     link field says what it was;
   - **where the unsaved changes are:** each changed group's header counts
     its own, and the save bar names the places.
3. **Selected direction: "sections are chapters of the packing list; links
   are one chapter".** No cards and no tinted panels (`DESIGN.md`: flat,
   tonal, 1 px rules). Two chapters, each opening with a full-width 1 px
   `border` rule and a header row, 24 px apart: Fields, then Linked
   objects. Inside Linked objects, groups read like Referenced by's
   disclosures today: a summary line you open to see followable links. A
   many-to-many group also offers **Edit links**, which turns it, in
   place, into the checklist editor (search, pager, staged rows, link
   fields, Undo). A pending-change **chip** (an outlined tag in
   full-strength `text`, pencil icon) sits in the header of Fields or of
   any group that holds unsaved changes. The focal moment is the change
   itself: struck-through old value, arrow, new value; and a stage tag
   (plus / minus / pencil + word) right after the row's label. The save
   bar's place names are jump links (§13.7).
   Implementation consequence: view work, one new tag variant, two icons,
   two small `MenuButton` options, and model state, reads and copy from
   the backend (§13.5).
4. **Scope and boundaries.** The object sheet of an existing object and
   the create form, in all three pane layouts. Untouched: the sheet header,
   location bar, error summary, conflict panel, save bar's buttons, the
   picker popover's content, keys, F6 regions, existing probe tags (except
   the Referenced by heading, which is replaced), and the staging
   behaviour (Undo, Escape revert, pickers, conflicts). Anti-goals:
   colour-coded change states, side stripes, tinted rows, a diff view or
   a "review changes" modal, a modal editor for links, and hiding a
   relation the user is working in.
5. **States and ranges.** Fields: always. Linked objects: 0–5
   many-to-many relations *(assumed typical)* and 0–n reverse relations;
   any of them hidden (an empty one of either kind). Links per relation: 0 to
   thousands (counted, paged by 25). Staged changes per relation: 0 to
   dozens. Labels: 1 to ~200 characters, any script; they wrap, never
   clip. Read-only sheet or lookup table: groups to follow, no Edit links,
   no Add link to…, never a chip. Create form: nothing is linked yet; the
   section offers only Add link to… (and the editors the user opens).
   Saving: links and editors disabled as today.
6. **Interaction and layout.** See §13.3. New Tab stops: the save bar's
   jump links, **Add link to…**, each group's **Edit links** / **Done**,
   and each many-to-many group's disclosure toggle (a Referenced by toggle
   is one today). Headings that jump links target take focus only from
   them. Chips, tags and notes are text.
7. **Constraints.** Tokens only from `tokens.rs`; four type sizes; no
   shadow besides the menu popover's own; icons from the authored set (two
   added: `minus`, `pencil`); copy from `tools/dbmanager/text.rs` only;
   the view never builds a sentence.

### 13.3 The design, part by part

**Section frame (both sections).**

- The sheet's loaded body is: sheet header, error summary, conflict panel
  (as today), then two sections: **Fields** and **Linked objects**.
- Each section: a full-width 1 px `border` rule on top, `SPACE_3` (12 px)
  below the rule to the header row, `SPACE_3` between header and content.
  Sections are `SPACE_5` (24 px) apart (the gap above each rule).
- Header row (wrapping): the section title as `h2` (16 px, 600), then
  what the section adds to it (below).
- **Focusable heading** (the target of a jump link: the Fields header row,
  and an editing group's header row; never the Linked objects heading): it
  tracks a focus handle with `tab_stop(false)`, so Tab and F6 never land on
  it. It carries a 2 px border, transparent until it has focus and
  `focus_ring` while it has, `RADIUS`, `SPACE_1` padding and an equal
  negative horizontal margin, so the text stays aligned and focusing it
  moves nothing. From a focused heading, Tab goes to the next control in
  element order.
- **Pending-change chip:** `tag(label, Some(IconName::Pencil)).strong()`,
  a new tag variant: the same outline, radius, padding and 13 px size, but
  the label and icon in `text` (not `text_muted`) at weight 600. Used only
  for these chips.

**Fields section** (task U15).

- Title "Fields" (`text::FIELDS_HEADING`). No summary. Chip
  `text::edited_count(n)` ("1 edited") when n changed fields > 0 on an
  existing object; never on the create form.
- Field rows unchanged except references (below) and the Edited tag,
  which gains the `pencil` icon (everywhere it appears on the sheet).
- The header row becomes a focusable heading in U16 (the jump target).

**A changed reference (object field)** (U15).

- Unchanged: the followable link as today.
- Changed (after a pick or Clear, on an existing object): the value line
  reads **old → new**, then Change… and Clear as today:
  - old: the stored label in `text_muted`, struck through; "Not set"
    (muted, not struck) when it was NULL; a dangling stored value as its
    raw value in mono, struck, then "Missing object" muted;
  - an `arrow-right` icon in `text_muted`, 4 px either side;
  - new: the staged label in `text`, weight 600 (not a link: it is not
    saved yet), or "Not set" in `text`, 600, after Clear.
  - The line wraps between parts when narrow; a part's own text wraps.
- Escape in the field (or Discard) reverts to the plain link. "In the
  field": focus on Change… or Clear with the picker closed; focus then
  rests on Change… (from Clear too, which may vanish). With the picker
  open, Escape only closes it. *(Corrected 2026-12-04 after the U15
  review: U15 assumed this already worked; it did not, because reference
  fields bypass `editors::editor`'s Escape wrapper. Built by U17.)*
- Create form: no old part; the chosen label alone, as today.

**Linked objects section** (U16).

- Replaces both the per-relation checklist sections and Referenced by.
  Drawn when the shown table has at least one many-to-many relation, or
  the loaded object's table has at least one reverse relation (whatever
  their counts); absent only for a table with neither (as Referenced by
  is today with no reverse relation). So a sheet whose relations are all
  empty still shows the section, with "Nothing is linked yet." (and Add
  link to… when it lists any). *(Changed 2026-12-04 with §13.7 item 5:
  before, the section was absent when it had no group and nothing to
  offer.)*
- **Header row:** `h2` "Linked objects" (`text::LINKED_OBJECTS_HEADING`);
  a flexible gap; then **Add link to…** (below), right-aligned, wrapping
  under the title when narrow. No chip on this header: the groups carry
  them.
- **Under the header**, small and `text_muted`: when at least one group
  is drawn, the note `text::LINKED_OBJECTS_NOTE` ("Objects connected to
  this one. Open one to go to it."), or `text::LINKED_OBJECTS_NOTE_VIA`
  (the same plus "A group "via" a field is changed on the other object's
  sheet.") when a reverse group is drawn among them (a hidden, empty
  reverse relation does not count: the "via" sentence explains only a
  group on screen); when no group is drawn, `text::NOTHING_LINKED_YET`
  ("Nothing is linked yet.").
- **Groups, in this order**, `SPACE_3` apart: first the many-to-many
  relations that are shown (in `TableView.many_to_many` order), then the
  reverse relations (in `TableView.referenced_by` order, as today). The
  two kinds are told apart by words and controls, never colour: a
  many-to-many summary ends in "linked" ("Genres · 3 linked") and carries
  **Edit links** or a **Read-only** tag; a reverse summary names the field
  it comes through ("Books · via Author · 2", as today) and has no edit
  control; the note says what "via" means. Only reverse relations with a
  count above 0 are drawn (below).

**When a many-to-many relation is shown ("has data").** The model decides
(`DbmanagerModel::link_group`, §13.5 item 4); the view draws its answer:

| The relation | Group | Add link to… lists it |
| --- | --- | --- |
| its editor is open (the user opened it, or it holds a staged change or a link conflict) | **Editing** | no |
| saved links > 0 (`ObjectView.many_to_many` count) | **Viewing** | no |
| no saved links, editable here (relation editable, the sheet has a draft) | hidden | **yes** |
| no saved links, read-only relation, or a sheet with no draft (read-only table, lookup table, read-only config) | hidden | no |

- "Saved links" is the count the object was read with, so a group never
  appears or vanishes as pages load or rows are ticked. A relation with
  only staged adds, or whose links are all staged for removal, is in its
  editor (a staged change keeps the editor open) and stays until the
  change is saved or undone **and** the user closes it.
- **The create form** has no saved links: every relation is hidden or
  editing; the editable ones are listed in Add link to….
- An open editor stays open across Save (of an existing object), Discard
  changes and Reload; it closes only by **Done**, or when the sheet shows
  another object or a new create form (and after Create, which shows the
  new object). So a relation opened from Add link to… and left clean stays
  on screen, editing and empty, until the user presses Done or leaves the
  object; it then hides again and is offered again.
- The model still reads every relation's first checklist page when an
  object opens, as today (cheap, and it keeps `link_counts` current); a
  hidden relation's page is simply not drawn.

**A many-to-many group, viewing** (`db-group-<relation>`).

- Header row (wrapping, `SPACE_2` gaps): a `Disclosure` whose summary is
  `text::m2m_group_title(heading, linked)` ("Genres · 3 linked"; closed by
  default; tag `db-linked-<relation>`); then, when the relation is
  editable here, **Edit links**: `button(.., text::EDIT_LINKS).quiet()`
  with `IconName::Pencil` and the tooltip `text::edit_links_tooltip(heading)`
  ("Add, remove or change Genres links"); tag `db-m2m-<relation>-edit`.
  A read-only relation shows the **Read-only** tag (lock) instead, also on
  a sheet with no draft: the tag states the relation's own mode. An
  editable relation on a sheet with no draft (read-only table, lookup
  table, read-only config) shows neither Edit links nor the tag; the
  sheet header already says why. *(Decided 2026-12-04 after the U16
  review of a939db0, matching the code; U16's plan had said a no-draft
  sheet shows neither for every relation. No follow-up: the code already
  does this.)*
- Opened: the linked objects as followable links (the Referenced by item
  look: underlined link, opens the object), indented `SPACE_3`, 25 at a
  time with **Show 25 more** while more remain, a muted "Loading…" and a
  failed read's sentence with **Try again**, as Referenced by does. Read
  through the model's linked list (§13.5 item 4). Tags
  `db-linked-<relation>-item-<i>`, `db-linked-more-<relation>`,
  `db-linked-retry-<relation>`.
- While saving: the links and Edit links are disabled with the tooltip
  `text::REASON_SAVING` (as today's links).

**A many-to-many group, editing** (the editor; `db-group-<relation>` with
`db-m2m-<relation>` inside it, as today).

- **Header row** (the group's focusable heading, `db-group-<relation>-heading`;
  wrapping, `SPACE_2` gaps): the relation's heading in body text at weight
  600; the summary `text::linked_count(linked)` (small, muted, tabular);
  the chip `text::link_changes(add, remove, update)` when any; then
  **Done**: `button(.., text::LINKS_DONE).quiet()` with the tooltip
  `text::links_done_tooltip(heading)` ("Close the Genres list"); tag
  `db-m2m-<relation>-done`. While the relation holds a staged change or a
  link conflict, Done is disabled with the tooltip
  `text::links_done_blocked(heading)` ("Save or undo the Genres changes
  first"); while saving, with `REASON_SAVING`.
- **Under it, indented `SPACE_3`:** today's checklist without its old
  header, in this order: the link-conflict banner, the off-page group
  ("Unsaved changes not shown below (n)", moved above the toolbar), the
  toolbar (search when searchable, Linked only, the pager), the read
  error with Try again, and the list (a ruled sheet: a rule above the
  first row as well as under every row). Rows, stage tags, link fields,
  "Was: …", Undo and its tooltip, Open, the removal note, PageUp/PageDown
  and every existing `db-m2m-<relation>-…` tag are as U9–U12 and U15 left
  them. Linked only starts off (as for any editable relation).
- Nothing else of the per-relation sections of the first design remains:
  no rule and no `h2` per relation; the group's header row replaces both.

**Add link to…** (`db-add-link`).

- A `MenuButton` (the house menu: secondary button, trailing chevron,
  popover list; as Recent) labelled `text::ADD_LINK_TO` ("Add link to…"),
  with the tooltip `text::ADD_LINK_TOOLTIP` ("Pick a list with no links
  yet to add its first link"). Its items are the relations Add link to…
  lists (table above), in `TableView.many_to_many` order, each labelled
  by its `M2mView.heading`; no detail line. With no such relation, it is
  not drawn (`MenuButton` draws nothing with no items).
- Keyboard: the menu's own (Enter, Space or Down opens; Up, Down, Home,
  End move; Enter picks; Escape closes and returns focus to the trigger;
  Tab closes). While saving the trigger is disabled with `REASON_SAVING`.
- **Picking a relation** opens its editor (`open_link_editor`): the group
  appears in its place among the many-to-many groups, editing, empty
  ("0 linked"), Linked only off, so the page lists every object that can
  be linked; focus goes to its search field when the other table is
  searchable, else to the group's heading.

**Reverse groups** (`referenced_by.rs`, under the Linked objects header):
the disclosures of today (summary, count, the items, Show 25 more, Try
again, tags `db-refby-…`), **only for a reverse relation whose count is
above 0** (2026-12-04, §13.7 item 5). A relation with a count of 0 is not
drawn at all: no "Books · via Author · none" line, no tag; nothing offers
it (a reverse link is made on the other object's sheet). No rule, no `h2`
of their own any more.

- **Which count.** The count the object was read with
  (`ObjectView.referenced_by`, as the summary's count is today), so a
  reverse group appears or hides only when the object is read again (a
  save of this object, Reload, the config watcher's automatic reload, a
  return to the object), never as its pages load. A reverse object added
  or removed behind the app's back shows at the next re-read, as the
  count does today.
- **Mid-read.** A group that is open and reading (a page in flight, Show
  25 more pressed) stays drawn as long as its count is above 0, whatever
  the pages return (a page that comes back empty because rows went away
  behind the app's back leaves the group as today, with its count, until
  the next re-read). If a re-read makes the count 0, the group hides even
  if a page read is still in flight; a page that then arrives is not
  drawn (the model's list may still hold it; the view draws by count).
  If focus was in the group (its toggle or a link), the lost-focus rule
  hands it to the sheet's heading (focus rules below).
- **Opening is unchanged:** the model already refuses to open a reverse
  list whose count is 0 (`open_referenced_by`).

**Save bar** (U16).

- Dirty, existing object, not blocked, not saving: the status is a
  wrapping row (`SPACE_1` gaps, items centred) that reads "3 unsaved
  changes · Fields 1 · Genres 2": the count `text::unsaved_count(total)`
  in body text, then, per place with changes in sheet order (Fields, then
  the many-to-many relations in `TableView.many_to_many` order), a muted
  `text::SAVE_BAR_SEPARATOR` ("·") and that place's **jump link**.
  `total` is `dirty_count()`; the parts sum to it (Fields = changed
  fields; a relation = add + remove + update). The status element's
  accessible name is `text::unsaved_summary(total, parts)`, the same
  words in one string.
- **Jump link:** `button(id, text::section_changes(name, n)).quiet().shrink()`
  with the tooltip `text::go_to_section_tooltip(name, n)` ("Go to Genres
  (2 unsaved changes)"). Ids, probe tags and debug selectors:
  `db-save-jump-fields`, `db-save-jump-m2m-<relation>`. A label too long
  for the bar ends in an ellipsis; the tooltip carries the whole name. No
  shortcut.
- **Targets:** Fields → the Fields heading; a relation → its group's
  heading (`db-group-<relation>-heading`). A relation with changes is
  always editing, so its heading is always drawn.
- **Tab order in the bar:** the jump links left to right, then Discard
  changes, then Save; Shift+Tab reverses.
- **Activation** (click, Enter, Space): the sheet's scroll area
  (`db-sheet-scroll`) scrolls so the target's top (the Fields rule, or
  the group's header row) is at its top edge, or as far as the scroll
  range allows; the same way whether or not it was already in view; no
  animation. Then focus moves to the target heading, which shows the
  focus ring. Focus stays in the sheet.
- A jump link that disappears while it has focus hands focus to the
  sheet's heading (the Save and Discard changes rule).
- Clean, blocked, saving and the create form: no jump links; as today.

**Error summary.** Unchanged: its items move focus to fields. A link
issue belongs to a staged row, whose relation is editing, so whatever a
link error points at is drawn.

**Focus rules added to §3.10.**

| Event | Focus goes to |
| --- | --- |
| Edit links, or a relation picked in Add link to… | the editor's search field when the other table is searchable, else the group's heading (`FocusHint::LinkEditor`) |
| Done | the group's disclosure toggle; if the relation hid (no saved links), the Add link to… trigger (`FocusHint::LinkGroup`) |
| A jump link | the target heading |
| A group (many-to-many or reverse), a link in it, Add link to… or a jump link disappears while it (or a control inside it) has focus (a save emptied a relation, a reload, the config changed, a re-read found a reverse count of 0) | the sheet's heading |

**Tab order in Linked objects:** Add link to… → per many-to-many group:
viewing: disclosure toggle → Edit links → (open) its links, Show 25 more
or Try again; editing: Done → the editor's controls in today's order
(conflict actions, off-page rows, search, Linked only, pager, rows) → per
drawn reverse group (count above 0): its toggle → its links. F6 regions are unchanged (the
sheet is one region); PageUp/PageDown page an editor's list as today. No
new shortcut.

**Large data and names.** Counts are tabular and come from the model
(thousands are normal). Viewing lists read 25 at a time. Labels wrap
inside their cell; a summary that does not fit wraps; nothing is clipped
but a jump link's label (ellipsis, tooltip whole). Labels come from the
model as strings (no path or byte handling here).

### 13.4 Tokens and shared components

**No token is added or changed.** Used: `border` (section and list rules,
tag outline), `text` (chip, new value, off-page heading, an editing
group's title), `text_muted` (old value, arrow, summaries, notes, the save
bar's separators), `focus_ring` (a focused heading), `RADIUS`, `SPACE_1`,
`SPACE_2`, `SPACE_3`, `SPACE_5`, `FONT_SIZE_SM`, `FONT_SIZE_MD`,
`FONT_SIZE_LG`. `DESIGN.md`'s front matter is unchanged.

Shared (`crates/fm-ui`, ui-implementer): `Tag::strong()`; icons `minus`
and `pencil` (16 px grid, 1.5 px stroke, round joins, like the set) — U15.
`MenuButton::track_focus(&FocusHandle)` (puts the handle on the trigger, so
a focus hint can land there) and `MenuButton::tooltip(text)` (the
trigger's tooltip, also when disabled, recorded for `probe::tooltip`) —
U16. `FmButton::shrink()` (opt-in: the button shrinks to its container
and its label ends in an ellipsis; icons keep their room) landed with U12
without a widget test; U16, which uses it for the jump links and already
edits `widgets/tests.rs`, adds that test. **`DESIGN.md` prose is owed**
after U16 lands (the ui-designer's). *Done 2026-12-04 after the U16
review:* the Menu button entry (`MenuButton::tooltip`, `track_focus`) and
the Buttons entry (`shrink()`, used by the save bar's jump links).
Still owed:
the Tag entry (strong variant, Link edited, the chip), the icon list,
and a "Sheet sections" paragraph
under the Database Manager's layout (two chapters; Linked objects with
viewing and editing groups and Add link to…; focusable headings; the save
bar's jump links; only what is linked is shown, empty reverse
relations included). **`PRODUCT.md`'s line** "many-to-many relations are
checklists of every object on the other side" is owed the same update
("…shown as their links, edited as a checklist; a relation with no links
waits under Add link to…").

**Test fidelity owed (U15 review of c4f1efd, minor).** Three U15 tests in
`view/tests/sections.rs` check the copy (the `text::` function's output
for the counts the model reports) rather than the label actually drawn,
because there is no text probe: `fm_ui::probe` records bounds and
tooltips, not an element's text. Owed: either a `probe` text record
(fm-ui's `probe.rs`, the backend implementer's, so a planner request),
or the tests reading the drawn string another way; until then they stay
as they are. Not part of U16 or U17.

### 13.5 Backend request (for the planner to write as backend task M21, before U15)

The planner may split M21; U15 needs items 1 and 2, U16 items 3–6 and 8. Copy
lives in `crates/filemanager/src/tools/dbmanager/text.rs`, each item with a
line in the copy test.

1. `LinkCounts` gains `pub to_update: usize` (staged updates of the
   relation; `StagedLinks::counts` returns it too), and `LinkCounts::line`
   appends " · 1 edited" for it, so `to_add + to_remove + to_update` per
   relation plus the changed fields equals `dirty_count()` (a model test
   says so).
2. Copy:
   - `pub const FIELDS_HEADING: &str = "Fields";`
   - `pub fn linked_count(linked: u64) -> String` → "3 linked";
   - `pub fn link_changes(to_add: usize, to_remove: usize, to_update: usize) -> Option<String>`
     → "2 to add · 1 to remove · 1 edited" (non-zero parts, middle dot;
     `None` when all are 0); `link_counts` is `linked_count` plus these
     parts;
   - `pub fn edited_count(n: usize) -> String` → "1 edited";
   - `pub fn off_page_heading(n: usize) -> String` → "Unsaved changes not
     shown below (2)";
   - `pub fn was_value(old: &str) -> String` → "Was: translator";
   - `pub fn undo_add_tooltip(label: &str)` → "Undo adding Fantasy",
     `undo_remove_tooltip(label)` → "Undo removing Fantasy",
     `undo_edit_tooltip(label)` → "Undo the edits to Fantasy\u{2019}s link"
     (all `-> String`);
   - `LINK_EDITED` becomes "Link edited"; `EDITED` stops aliasing it and
     stays "Edited" (its own literal). `NOT_SAVED_YET` stops aliasing
     `LINK_NOT_SAVED_YET` and stays "Not saved yet"; `LINK_NOT_SAVED_YET`
     stays until U15 lands (the current view uses it) and is removed in
     the planner's next copy task. The test asserting the two aliases
     (`tests.rs`) changes accordingly.
   - *(Withdrawn 2026-12-03: `REFERENCED_BY_NOTE`; item 5's notes replace
     it.)*
3. Copy for the save bar's jump links:
   - `pub const SAVE_BAR_SEPARATOR: &str = "\u{b7}";`
   - `pub fn section_changes(section: &str, n: usize) -> String` → "Fields
     1", "Genres 2";
   - `pub fn go_to_section_tooltip(section: &str, n: usize) -> String` →
     "Go to Fields (1 unsaved change)", "Go to Genres (2 unsaved changes)"
     (the parenthesis is `unsaved_count(n)`);
   - `pub fn unsaved_summary(total: usize, parts: &[(String, usize)]) -> String`
     → "3 unsaved changes · Fields 1 · Genres 2" (`unsaved_count(total)`
     alone when `parts` is empty), each part built with `section_changes`.
4. **Model, for the second request** (`model.rs`; model tests for each):
   - `pub fn saved_link_count(&self, relation: &str) -> Option<u64>`: the
     relation's count in the loaded object's `ObjectView.many_to_many`;
     `None` on the create form or with no loaded object. It changes only
     when the object is read again (a save, a reload), never with staging
     or page reads.
   - The editor's open state (*as M21 built it, 2026-12-04:* a private
     model-level set `link_editors`, not a field of `M2mState`, because a
     database Reload clears `m2ms` and the editor must survive it; below,
     "`editing`" means "in that set").
     `pub fn link_editor_open(&self, relation: &str) -> bool` is `editing`
     (while the relation is editable here), or the relation has a staged
     change, or it has a link conflict.
     `pub fn open_link_editor(&mut self, relation: &str, cx)`: only for a
     relation that is editable (`mode != ReadOnly`) on a sheet with a
     draft, not while saving; sets `editing`, and sets
     `FocusHint::LinkEditor { relation }`. `pub fn close_link_editor(&mut
     self, relation: &str, cx)`: does nothing while the relation has a
     staged change or a link conflict, or while saving; else clears
     `editing` and sets `FocusHint::LinkGroup { relation }`. `toggle_link`,
     `edit_link_field` and `open_link_picker` also set `editing` (so a
     relation staged by any route is open). `editing` survives a save of
     an existing object, Discard, Reload and `keep_m2m` re-reads; it starts
     false whenever `init_m2m` starts a relation afresh (another object, a
     new create form, after Create).
   - `pub enum LinkGroup { Hidden, Viewing, Editing }` and `pub fn
     link_group(&self, relation: &str) -> LinkGroup`: `Editing` when
     `link_editor_open`; else `Viewing` when `saved_link_count > 0`; else
     `Hidden`.
   - `pub fn addable_relations(&self) -> Vec<&M2mView>`: the shown table's
     relations that are `Hidden`, editable (`mode != ReadOnly`), on a
     sheet with a draft, in `TableView.many_to_many` order (listed while
     saving too; the view disables the trigger).
   - The viewing list, a twin of Referenced by's: `pub fn
     linked_list(&self, relation: &str) -> Option<&RefList>` (or a twin
     type whose items are key and label), `open_linked`, `close_linked`,
     `show_more_linked`, `retry_linked` (each `(&mut self, relation: &str,
     cx)`); M21 returns a `RefList` (items `ObjectSummary`, key and
     label). It reads `m2m_options(table, Some(key), relation, M2mQuery {
     search: None, offset, limit: PAGE_SIZE, linked_only: true, only:
     None })`, appending pages; closed by default; cleared when the place
     changes; an open list is read again from offset 0 after a save of
     this object and after a reload. Not offered on the create form.
   - `FocusHint::LinkEditor { relation: String }` and
     `FocusHint::LinkGroup { relation: String }` (the view resolves them:
     §13.3, focus rules).
5. **Copy, for the second request:**
   - `pub const LINKED_OBJECTS_HEADING: &str = "Linked objects";`
   - `pub const LINKED_OBJECTS_NOTE: &str = "Objects connected to this one. Open one to go to it.";`
   - `pub const LINKED_OBJECTS_NOTE_VIA: &str = "Objects connected to this one. Open one to go to it. A group \u{201c}via\u{201d} a field is changed on the other object\u{2019}s sheet.";`
   - `pub const ADD_LINK_TO: &str = "Add link to\u{2026}";`
   - `pub const ADD_LINK_TOOLTIP: &str = "Pick a list with no links yet to add its first link";`
   - `pub fn m2m_group_title(heading: &str, linked: u64) -> String` →
     "Genres · 3 linked" (`linked_count` after the middle dot);
   - `pub const EDIT_LINKS: &str = "Edit links";` and `pub fn
     edit_links_tooltip(heading: &str) -> String` → "Add, remove or change
     Genres links";
   - `pub const LINKS_DONE: &str = "Done";`, `pub fn
     links_done_tooltip(heading: &str) -> String` → "Close the Genres
     list", `pub fn links_done_blocked(heading: &str) -> String` → "Save
     or undo the Genres changes first";
   - `REFERENCED_BY` stays until U16 lands (the current view and a test
     use it) and is removed in the planner's next copy task;
     `NOTHING_LINKED_YET` ("Nothing is linked yet.") is reused as is.
   - *(2026-12-04, §13.7 item 5: hiding empty reverse groups changes
     nothing here or in items 1–4 and 6: the reverse counts are already in
     `ObjectView.referenced_by` and reach the view as `RefData.count`; the
     model already refuses to open a zero-count list. Not for M21: after
     U16 lands, `REFERENCED_BY_NONE` ("none") and `refby_title`'s zero
     branch are no longer drawn by any view; the planner's next copy task
     may remove them with `REFERENCED_BY`.)*
6. **Fixture:** `FixtureEnv::edit_config_genres_read_only()`: the example
   config with `mode = "read-only"` under `[many_to_many.book_genre]` (book
   1 then has a read-only Genres relation with Fiction linked; book 4, "A
   Short Winter", a read-only Genres relation with none). The example data
   already has a book with no links in either relation (book 4) and one
   with links in only one (book 5, "Lanterns": Poetry, no contributors).
7. **Docs (planner's call):** `docs/dbmanager-config.md`, "Where the
   checklist appears", may say that a relation with no links is offered
   under Add link to… rather than drawn; the user manual's Database
   Manager chapter, if it describes the sheet, the same. No doc outside
   `docs/plans/` quotes any string of items 2, 3 or 5 (checked
   2026-12-03).

8. **Added by the planner in M21 (§7, from the U12 re-review), consumed
   by U16:** `pub enum ConfigReloadKind { Plain, DroppedEdits,
   ChangedWhileEditing, ObjectGone }` and `config_reload_kind()`; the
   model drops a plain "The config was reloaded." notice itself when the
   config fails closed (a notice listing removed changes stays). U16
   moves `view/banners.rs` off comparing the notice's text with
   `text::CONFIG_RELOADED` onto `config_reload_kind()` and drops the
   now-redundant guard. Also from M21: once it lands, the checklist's
   counts line already reads "… · 1 edited" and the update tag "Link
   edited", before U15 draws the new header.

9. **Request (2026-12-04, from the U15 review of c4f1efd; for the
   planner's next copy/cleanup task, not done in U16):** dead or
   test-only API to remove or justify:
   - `text::LINK_NOT_SAVED_YET` ("Not saved yet") is used by no view;
     only the copy test (`dbmanager/tests.rs`, ~line 3913) asserts it.
   - `LinkCounts::line()` (`model.rs`, ~line 329) and `text::link_counts`
     are called only from tests (the checklist header draws
     `text::linked_count` and `text::link_changes`).
   - After U16 lands: `text::REFERENCED_BY`, `text::REFERENCED_BY_NONE`
     and `refby_title`'s zero branch (item 5's note above).
   Remove each with its copy-test line, or keep it with a reason.

### 13.6 What U14's critique must verify (renders owed to layout L6)

Added to U14's "Skill" checks as (e)–(j): on `dbmanager-object`,
`dbmanager-m2m`, `dbmanager-link-fields`, `dbmanager-link-remove`,
`dbmanager-validation` and `dbmanager-referenced-by`, light and dark:
the two sections (Fields, Linked objects) read as chapters without
looking like cards; the strong chip is visibly stronger than ordinary
tags but weaker than the `h2`; the struck old reference and the arrow
read as "was → now" at 100% and do not look like a followable link;
stage tags sit beside their labels at 1366 px and wrap cleanly at
800 px; the save bar summary fits or wraps without clipping; the jump
links read as clickable at rest without competing with Discard changes
and Save, and a focused heading's ring is as visible as a button's;
many-to-many and "via" groups are told apart at a glance; an editing
group reads as one unit (its header, then the indented editor) and not as
a third section; Add link to… reads as a secondary action of the section,
not as competing with Save. A scenario showing a repointed reference
(`dbmanager-reference-changed`) and one showing Add link to… open on book
4 (`dbmanager-add-link`) are candidate additions, decided at that
critique, not now.

**Owed after the U14 review (amended 2026-12-04).** Recorded from the
review of commit 74fc863, in U14's task plan too ("Owed after the
review"):

- the two candidate scenarios above, `dbmanager-reference-changed` (a
  book with its Author picked anew) and `dbmanager-add-link` (book 4 "A
  Short Winter", Add link to… open), decided at layout L6's critique;
- the remaining fixed `Wait(ms)` steps in
  `crates/fm-shoot/src/scenarios/dbmanager.rs` become `WaitFor(tag)`
  wherever the awaited element carries a tag;
- a copy observation, owed by the ui-designer: a table whose display
  name is lower case (the example's `genre`, no `display_name`) gives
  "genre has no objects." and "No genre match"; to decide whether the copy
  capitalises the name or the example config gives `genre` a
  `display_name`.

### 13.7 Open questions for the human

Answered on 2026-12-03 by the human, by direct answer, when approving
this section:

1. *Should ordinary (non-reference) changed fields also show "Was: …"?*
   **No.** "Was: …" is for references and link fields only; an ordinary
   changed field shows only its Edited tag (as proposed).
2. *Should the save bar's section names jump to their section?* **Yes,
   jump links:** each section name in the save bar summary moves focus to
   that section's heading, and they add Tab stops to the save bar.
   Designed in §13.3 (Focusable heading; Save bar), copy in §13.5 item 3.

Request and answers of 2026-12-03 (second request), the human, by direct
answer. The request: "Hide many to many tables with no data. If there is
data, show it in the parent linked children section."

3. *How is the first link added to a hidden, empty relation?* **"Add
   link… button (Recommended)":** empty many-to-many relations are
   collapsed into one small "Add link to…" control (a menu listing the
   hidden relations); picking one opens that relation's checklist.
   Nothing is lost. Designed in §13.3 (Add link to…).
4. *Where does a relation with links appear?* **"In Referenced by
   (Recommended)":** linked objects show as a group in the linked-objects
   section ("Referenced by", renamed to something like "Linked objects")
   as followable links with their count; editing (add/remove, link
   fields) opens from that group. Designed in §13.3 (Linked objects
   section; viewing and editing groups).

Answered on 2026-12-04 by the human, by direct answer (with approval of
this section and of the M21 / U15 / U16 split):

5. *Should an empty reverse group ("Books · via Author · none") also
   hide?* **"Hide them too (Recommended)":** Linked objects shows only
   what is actually linked; with nothing linked at all it shows "Nothing
   is linked yet." Designed in §13.3 (Linked objects section; Reverse
   groups); no backend change (§13.5 item 5's note); U16 carries it.

No question is open.

**Owed (ui-designer), after U16 lands:** the `DESIGN.md` and
`PRODUCT.md` prose of §13.4, including the Buttons entry for
`FmButton::shrink()` (from the U12 re-review, 2026-12-04).

**Tasks:** [`U15-sections-and-changes.md`](../tasks/dbmanager/U15-sections-and-changes.md)
(the Fields section, old → new references, stage tags, Undo tooltips,
"Was", the off-page group, the change chips, `Tag::strong` and the two
icons), after U12 and M21 items 1–2; then
[`U16-linked-objects.md`](../tasks/dbmanager/U16-linked-objects.md) (the
Linked objects section, viewing and editing groups, Add link to…, the
save bar's jump links, the `MenuButton` options), after U15 and M21
items 3–6. Split on 2026-12-03 because one run would carry both a
row-level change and a restructuring of the sheet.

## 14. Field tooltips and button tooltips (2026-12-04, ui-designer)

Status: **approved** (2026-12-04, the user, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the ui-designer.

### 14.1 The request and the answers

The human, 2026-12-04, in their words: "I want the ability to add tooltips
to fields in the toml. Also add tooltips to the buttons to explain them".
Answered by the human, by direct answer:

1. **Field tooltips → "Tooltip on the label (Recommended)".** A field
   entry in `dbmanager.toml` can set, for example,
   `tooltip = "Pages in the print edition"`. Hovering the field's label, or
   focusing its editor, shows the text. Labels with help get a subtle
   dotted underline so users know to hover. Nothing else changes on screen.
2. **Which buttons → "Whole app".** Every button in every tool and the app
   chrome gets an explanatory tooltip.

The whole-app rules (voice, composition, disabled reasons, length, the
shared widgets, the help tooltip and focus tip, the probe test) are
[`gpui-migration-ui.md`](gpui-migration-ui.md) §12, binding here. This
section is the Database Manager's part: the field help and this tool's
buttons.

### 14.2 What the code does today (the findings the design answers)

- **A field already has `help`.** `[tables.<t>.fields.<c>] help = "…"` is
  parsed (`config/raw.rs`), carried as `FieldView::help`, and drawn as the
  first part of the hint line under the value (`text::hint_line`, e.g.
  "13 digits, starting 978 or 979. · Up to 13 characters"). The new
  `tooltip` key is separate and does not change `help`: `help` stays the
  always-visible short line, `tooltip` is the longer explanation on
  demand. (Q1: answered "keep both", §14.9.)
- **Link fields are field entries.** A junction's link fields are
  configured with `[tables.<junction>.fields.<column>]` and arrive as
  `M2mView::link_fields: Vec<FieldView>`, so a `tooltip` key reaches them
  with no extra config work.
- **Tables have an unused `description`.** `TableView::description` is
  parsed and documented ("shown with the table") but nothing draws it.
  Answered (Q2, 2026-12-04): it becomes the tooltip of the table's item
  in the Tables list (§14.3a).
- **Many-to-many headings** come from `[many_to_many.<j>] headings`; a
  tooltip there would be a new per-side key. Not in scope (Q2, as
  recommended).
- **Tooltips on controls today:** Change…/Choose… ("Choose another
  author"), Clear ("Clear Publisher"), follow links ("Open Ann in
  Authors"), a link-field control's box ("Role for Ann"), Back/Forward
  ("Back to Genres (Alt+Left)", the key inline), New ("New object in
  Books. Shortcut: Ctrl+N"), Undo, Edit links, Done, Add link to…, the
  jump links. While a save runs several buttons *replace* their tooltip
  with `REASON_SAVING`; under §12.3 the reason is appended instead.

### 14.3 Field help: the design

- **The config key.** `tooltip = "<text>"` on any field entry, including a
  junction's link-field entries. Nothing else gains a `tooltip` key (an
  unknown key in a table or many-to-many entry stays an error, as today).
- **The mark.** A field label whose field has a tooltip gets a 1 px dashed
  underline in `text_muted`, under the label's text only (not the tags row,
  not the full 176 px column). It is the only change at rest. A solid
  underline still means a link; dashed means "hover for help".
- **Hover.** Hovering the underlined label shows the help in the help
  tooltip (`fm_ui::widgets::help_tooltip`: gpui-component's tooltip, text
  wrapping at 360 px, line breaks kept), with gpui-component's normal
  delay.
- **Keyboard, with no new Tab stop.** While focus is anywhere in the
  field's value area (its editor, a read-only input, the follow link, a
  checkbox, Change…/Choose…, Clear, the select), the **focus tip**
  (`fm_ui::widgets::FocusTip`) floats above the label, its bottom-left on
  the label's top-left, flipping below when there is no room. It takes no
  focus and no pointer events, appears with no delay and goes when focus
  leaves the field. Escape keeps its meaning (revert, close the picker);
  the tip is not dismissable on its own. While the tip shows, the label's
  hover tooltip is off, so the text is never shown twice.
- **Read-only fields.** The same: underline and hover always; the focus
  tip whenever the value has a focusable element (read-only text values
  are read-only inputs, so most do). A value with nothing to focus ("Not
  set", "Set automatically", a blob size, a label that cannot be followed,
  a missing object) has hover only. Accepted: the human ruled out new Tab
  stops, and these are display values (Q3: answered "hover only", §14.9).
- **Create form.** The same as an object's sheet.
- **Link fields** (a checklist row's or an add row's link fields): their
  small label gets the dashed underline and the hover help; the focus tip
  shows while the link field's control has focus, anchored on that label.
  A **checkbox link field** has no separate label (the box carries it):
  its existing box tooltip "Role for Ann" gains the help as a second line,
  shown with `help_tooltip` so it wraps.
- **With an existing control tooltip.** The help is never merged into a
  button's tooltip: Change… still says "Choose another author", Clear
  still says what it clears. The help belongs to the label (hover) and the
  field (focus). The only merge is the checkbox link field above.
- **Length and text.** The config keeps the text as written, trimmed at
  both ends; internal line breaks (a TOML multi-line string) are kept and
  shown as line breaks. A blank (all-whitespace) `tooltip` is an error
  that rejects the field entry, the same rule as `help`. More than
  **400 characters** is a warning, and the text is cut at 400 with "…".
  At 360 px that is at most about eight lines.
- **What the view needs** (backend, §14.6): `FieldView::tooltip:
  Option<String>` (trimmed, cut). The view maps it into `FieldData` and
  the link field's view data (`view/values.rs`, `view/link_fields.rs` are
  the ui-implementer's).

### 14.3a Table descriptions in the Tables list (Q2, answered 2026-12-04)

- **Source.** The table entry's existing `description` key
  (`TableView::description`, already parsed and read by
  `DbmanagerModel::listed_tables`). No new key.
- **Where.** The table's item in the Tables list (`view/table_nav.rs`),
  on hover, through the help tooltip (`fm_ui::widgets::help_tooltip`:
  wraps at 360 px, keeps line breaks). Nothing changes at rest: no
  underline or mark on the item (the list is a navigation list, not a
  label; every item with a description simply has a tooltip).
- **While a save runs** the item already has the tooltip `REASON_SAVING`.
  It now composes: `fm_ui::text::button_tooltip(description,
  Some(REASON_SAVING), None)` (the description, then the reason, one
  ". " between, no doubled period). An item with no description keeps
  today's behaviour: no tooltip at rest, `REASON_SAVING` while saving.
- **Keyboard.** The Tables list is one Tab stop with a cursor row
  (arrow keys); gpui-component has no focus tooltip, and the items are
  not buttons, so the description is hover only, like Q3's display
  values. No new Tab stop, no new key.
- **Text.** The model trims it, keeps internal line breaks, and cuts it at
  400 characters plus "…" with a config warning: the same rule as the
  field `tooltip` (§14.6, M23).
- **Not** in the location bar, the list heading or the sheet header.

### 14.4 States

| Surface | States |
| --- | --- |
| Field label | no help (as today) / help: underline, hover tooltip / help, field focused: focus tip, no hover tooltip |
| Focus tip | above the label / flipped below (no room above) / gone when focus leaves the field (it stays while a save runs, if focus stays) |
| Help text | one line / wrapped at 360 px / with line breaks / cut at 400 with "…" (config warning shown in Config problems) |
| Config | key valid / blank → entry error, field read-only, problem listed / too long → warning |
| Tables list item | no description: no tooltip (saving: the reason) / description: help tooltip on hover / description while saving: description then the reason |
| Blocked delete dialog | blocking groups under "Blocking the delete" (never "Also deleted") / a blocking group with depth ≥ 2: "(through the objects listed below)" / the other groups under "If it could be deleted…" with their usual headings |

Loading, empty and error states of the sheet are unchanged: help only
exists on drawn fields.

### 14.5 Database Manager buttons: inventory and copy

"Today" is the tooltip drawn now. Copy goes in `tools/dbmanager/text.rs`
(names are proposals). Shortcuts are appended by the widget (§12.3).
Shared ones (`DISMISS_TOOLTIP`, `DETAILS_WHAT`, `SHORTCUTS_TOOLTIP`,
`CANCEL_TOOLTIP`, `disclosure_tooltip`) are `fm_ui::text`'s.

**Frame, navigation and lists (task U19)**

| Control (tag) | Label | Today | Proposed | Reason when disabled |
| --- | --- | --- | --- | --- |
| `db-empty-open` (primary) | Open database… | Shortcut: Ctrl+O | `OPEN_TOOLTIP` "Choose a SQLite database file to open" + Ctrl+O | — |
| `db-empty-recent-{i}` | file name | the path | `open_recent_tooltip(path)` "Open {path}" | — |
| `db-recent` | Recent | — | `RECENT_TOOLTIP` "Open a database you used recently" | — |
| `db-open` | Open database… | Shortcut: Ctrl+O | `OPEN_TOOLTIP` + Ctrl+O | — |
| `db-reload` | Reload | Shortcut (saving: the reason only) | `RELOAD_TOOLTIP` "Read the config and the database again" + F5 or Ctrl+R | saving: `REASON_SAVING` |
| `db-close` | Close database | — | `CLOSE_TOOLTIP` "Close the open database" | — |
| `db-edit-config` (dev) | Edit config | Shortcut: Ctrl+E | `EDIT_CONFIG_TOOLTIP` "Open the config in your editor (a starter if none)" + Ctrl+E | — |
| `db-config-closed-edit` (banner, dev) | Edit config | — | `EDIT_CONFIG_TOOLTIP` + Ctrl+E | — |
| `db-shortcuts` | Keyboard shortcuts | — | shared | — |
| `db-busy-try-again` (banner) | Try again | — | `BUSY_RETRY_TOOLTIP` "Send the refused request again" | — |
| `db-schema-reload` (banner) | Reload | — | `SCHEMA_RELOAD_TOOLTIP` "Read the changed database structure" | — |
| `db-config-changed-reload` (banner) | Reload | — | `CONFIG_RELOAD_TOOLTIP` "Read the changed config now" | — |
| Banner Dismiss / Details (all banners) | — | "Dismiss" / — | shared | — |
| `db-config-problems-toggle` | n errors, n warnings | — | `disclosure_tooltip(open, PROBLEMS_WHAT)`, "the config's problems" | — |
| `db-nav-disclosure` | table name | — | `disclosure_tooltip(open, TABLES_WHAT)`, "the list of tables" | — |
| `db-back` | Back | "Back to {place} (Alt+Left)" | `back_tooltip(place)` "Back to {place}" + Alt+Left (the key leaves the string; `.shortcut(BACK_KEYS)`) | nothing behind: `NO_BACK` "Nothing to go back to"; saving: `REASON_SAVING`. With nothing behind there is no "what" (no `back_tooltip`), only `NO_BACK` and the key, and `NO_BACK` wins over `REASON_SAVING` (amended 2026-12-04 by the planner to match the implementation, 61a40ac) |
| `db-forward` | Forward | "Forward to {place} (Alt+Right)" | `forward_tooltip(place)` "Forward to {place}" + Alt+Right | `NO_FORWARD` "Nothing to go forward to"; saving. As Back: with nothing ahead, no "what", only `NO_FORWARD` and the key, and `NO_FORWARD` wins over `REASON_SAVING` |
| `db-crumb-table` | table name | — (saving: reason) | `crumb_tooltip(table)` "Show the list of {table}" | saving |
| `db-new` | New {object} | "New object in {table}. Shortcut: Ctrl+N" | `new_object_tooltip(table)` "Open a blank form for a new object in {table}" + Ctrl+N | saving |
| `db-list-retry` | Try again | — | `LIST_RETRY_TOOLTIP` "Read this page of the list again" | — |
| `db-clear-search` | Clear search | — | `CLEAR_SEARCH_TOOLTIP` "Empty the search and list every object" | — |
| `db-page-prev`, `db-page-next` (icon) | Previous page / Next page | the label | `PREVIOUS_PAGE_TOOLTIP` "Show the previous page of objects" / `NEXT_PAGE_TOOLTIP` "Show the next page of objects" | `FIRST_PAGE` "This is the first page" / `LAST_PAGE` "This is the last page" |
| `db-gone-back` | Back | — | `GONE_BACK_TOOLTIP` "Go back to where you were" + Alt+Left | — |
| `db-create-closed-back` | Back | — | `CREATE_CLOSED_BACK_TOOLTIP` "Leave this form; nothing was created" | — |
| `db-sheet-failed-retry` (banner) | Try again | — | `SHEET_RETRY_TOOLTIP` "Read this object again" | — |
| `db-table-{name}` (Tables list item; a list row, not a button) | table display name | saving: `REASON_SAVING` | the table's config `description`, in `help_tooltip` (§14.3a); none when unset | saving: `REASON_SAVING`, appended |


**The sheet and its editing parts (task U20)**

| Control (tag) | Label | Today | Proposed | Reason when disabled |
| --- | --- | --- | --- | --- |
| `db-delete` | Delete… / Checking… | — | `DELETE_TOOLTIP` "See what deleting this object affects, then confirm" | saving: `REASON_SAVING`; a delete open: `REASON_DELETE`; busy checking: `DELETE_CHECKING` |
| `db-save` (primary) | Save / Saving… | Shortcut: Ctrl+S | `SAVE_TOOLTIP` "Write every change on this sheet in one step" + Ctrl+S | clean: `NO_UNSAVED_CHANGES`; else the bar's `blocked` |
| `db-discard` | Discard changes | — | `DISCARD_TOOLTIP` "Put every field and link back as stored" | clean: `NO_UNSAVED_CHANGES`; saving |
| `db-create` (primary) | Create / Creating… | Shortcut: Ctrl+S | `CREATE_TOOLTIP` "Add the new object to the database" + Ctrl+S | the bar's `blocked` |
| `db-cancel-new` | Cancel | — | `CANCEL_NEW_TOOLTIP` "Close the form without creating anything" | saving |
| Jump links | "Genres 2" | "Go to Genres (2 unsaved changes)" | unchanged | — |
| `db-reapply` (primary) | Re-apply my changes | — | `REAPPLY_TOOLTIP` "Keep your values over the newer stored ones" | — |
| `db-discard-mine` | Discard my changes | — | `DISCARD_MINE_TOOLTIP` "Drop your values and show the stored ones" | — |
| Delete dialog: Delete (danger) | Delete | — | `DELETE_CONFIRM_TOOLTIP` "Delete it and everything listed above" | busy: none |
| Delete dialog: Cancel | Cancel | — | `DELETE_CANCEL_TOOLTIP` "Close without deleting anything" | — |
| Blocked delete: Close | Close | — | `DELETE_CLOSE_TOOLTIP` "Close this message" | — |
| Leave dialog: Discard changes (danger) | Discard changes | — | `LEAVE_DISCARD_TOOLTIP` "Drop the unsaved changes and go on" | — |
| Leave dialog: Keep editing | Keep editing | — | `LEAVE_KEEP_TOOLTIP` "Stay here with your changes kept" | — |
| Change…/Choose… (object and link fields) | Change… | "Choose another author" | unchanged (`change_reference_tooltip`) | saving: `REASON_SAVING` |
| Clear (reference, bool) | Clear | "Clear Publisher" | `clear_field(field)` reworded "Set {field} to Not set" | saving |
| Follow link (`db-follow-{col}`, refby items, link fields) | label | "Open Ann in Authors" | unchanged | saving (appended, no longer replacing) |
| `db-picker-retry` | Try again | — | `PICKER_RETRY_TOOLTIP` "Search again" | — |
| `db-picker-more` | Show more | — | `PICKER_MORE_TOOLTIP` "Add the next objects to this list" | busy: none |
| Referenced by: disclosure | title | — | `disclosure_tooltip(open, LIST_WHAT)`, "this list" | — |
| Referenced by / linked: Try again | Try again | — | `LIST_READ_RETRY_TOOLTIP` "Read this list again" | — |
| Referenced by / linked: Show n more | Show n more | — | `show_more_tooltip(n)` "Add {n} more objects to this list"; for 1, "Add 1 more object to this list" (M24, accepted) | — |
| `db-add-link` | Add link to… | the hint (saving: reason) | unchanged `ADD_LINK_TOOLTIP` | saving (appended) |
| Many-to-many group disclosure | "Genres · 3 linked" | — | `disclosure_tooltip(open, LIST_WHAT)` | — |
| Edit links | Edit links | "Add, remove or change Genres links" | unchanged | saving (appended) |
| Done | Done | "Close the Genres list" / blocked text | unchanged; blocked becomes the reason | `links_done_blocked(heading)`; saving |
| Link conflict: Re-apply my change | — | — | `LINK_REAPPLY_TOOLTIP` "Stage your change to this link again" | — |
| Link conflict: Discard it | — | — | `LINK_DISCARD_TOOLTIP` "Drop your change to this link" | — |
| Checklist pager (icon) | Previous / Next page | the label | as the list's pager | first / last page |
| Undo | Undo | "Undo adding Ann" etc. | unchanged | saving (appended) |
| Checklist Open | Open | "Open Ann in Authors" | unchanged | — |
| Error summary items | the issue line | — | `SUMMARY_ITEM_TOOLTIP` "Go to this field" | — |

**Delete dialog fix, same task (U20; from the M13 review, 2026-12-04).**
In a blocked delete, `Heading::of` (`view/delete.rs`) sends every
Cascade/Restrict/NoAction group to `Heading::Deleted`, and the blocking
list reuses it, so Northwind Press's 2 books, which block the delete and
are not deleted, show under "Also deleted". The fix: a new first heading,
`BLOCKING_DELETE` **"Blocking the delete"**, chosen for every group with
`ImpactGroup::blocks` before any other rule; a blocking group with
depth ≥ 2 shows `THROUGH_BELOW` **"(through the objects listed below)"**
instead of `THROUGH_ABOVE`. The confirmable dialog is unchanged (no group
blocks there).

### 14.6 Requests to the planner (backend)

**M23 (proposed): the field `tooltip` key.**

- `crates/fm-dbmanager/src/config/`: parse `tooltip` (string) on a field
  entry; blank is an error rejecting the entry (as `help`); trim; keep
  internal line breaks; more than 400 characters is a **warning** (a
  `ConfigDiagnostic`, kind and wording the planner's) and the text is cut
  to 400 characters plus "…". Table, many-to-many and defaults entries do
  not accept it (unknown key, as today).
- `crates/fm-dbmanager/src/model/`: `ResolvedField::tooltip`,
  `FieldView::tooltip: Option<String>` (object fields and link fields).
- Tests: parse, blank, over-length, link field, not on a table entry.
- `docs/dbmanager-config.md`: the Fields table gains `tooltip` ("text shown
  when the label is hovered or the field has focus; up to 400
  characters"), the error list gains the blank `tooltip`, the warning is
  listed, and a sentence on `help` (always shown under the field) vs
  `tooltip` (on demand). `examples/dbmanager/example.toml`: add
  `tooltip = "Pages in the print edition"` to `[tables.book.fields.pages]`
  and one on a link field (`contribution.role`, e.g. "What this person
  did for the book"); `starter.toml`: one commented example line.
  `docs/dbmanager.md` if it lists the field keys. `docs/dbmanager-e2e.md`:
  the by-hand hover check of gpui-migration-ui §12.9.
- **Table `description` (Q2, answered 2026-12-04).** No new key. Apply
  the `tooltip` rule to the existing `description` on a table entry: trim
  it, keep internal line breaks, more than 400 characters is the same
  warning (naming `description`) and a cut to 400 plus "…"; blank stays
  the error it is today. `TableView::description` carries the result (no
  new field: the view reads it through `DbmanagerModel::listed_tables`,
  which already returns `&TableView`). Tests: trim, over-length.
  `examples/dbmanager/example.toml`: add a description to
  `[tables.book]`: `description = "Every title the press publishes,
  in print or not"` (dbmanager U19's test reads it through the fixtures;
  `DELETE_BLOCKED_CONFIG` and the other fixture configs built from the
  example keep it). `docs/dbmanager-config.md`: the table keys row for
  `description` says "shown as the tooltip of the table in the Tables
  list; up to 400 characters" instead of "shown with the table"; the
  warning is listed with the field `tooltip`'s.
- No new copy: the help text and the description are the config's.

**M24 (proposed; may merge with M23): the Database Manager's tooltip
copy.** In `tools/dbmanager/text.rs`, every constant and function named in
§14.5's Proposed and Reason columns, with the 60-character test of
gpui-migration-ui §12.7; `back_tooltip`/`forward_tooltip` lose the inline
key (the view adds `BACK_KEYS`/`FORWARD_KEYS` through `.shortcut`);
`clear_field` and `new_object_tooltip` reworded; `NAV_TOOLTIP` (§12.6).
Existing tests that quote the old strings change with them.

Also in M24 (2026-12-04), the delete dialog's blocked heading (§14.5,
"Delete dialog fix"), next to the U11 delete constants in `text.rs`:

- `pub const BLOCKING_DELETE: &str = "Blocking the delete";`
- `pub const THROUGH_BELOW: &str = "(through the objects listed below)";`

`docs/dbmanager-e2e.md` step 8: the Northwind Press check reads "lists,
under *Blocking the delete*, *2 objects in book (via Publisher): The
Quiet Harbour, Salt and Iron*", and says the dialog shows no *Also
deleted*. No model change: `DeleteDialog::blocking_groups`,
`other_groups` and `ImpactGroup::{blocks, depth}` are what the view reads.

### 14.7 UI tasks (dbmanager)

The every-control test follows `gpui-migration-ui.md` §12.5's general rule
(amended 2026-12-04, planner): "no control lacks a tooltip"; `controls()` is
asserted non-empty only in a state that draws buttons (a Loading state draws
none). The sheet's Try again (`db-sheet-failed-retry`), which could not
be reached in a test, is decided (the user, 2026-12-04, `dbmanager.md`
§8.1 item 13: it re-reads the object): backend M26, then U21 below.

| # | Task plan | Goal | Depends on |
|---|---|---|---|
| U18 | [`U18-field-help.md`](../tasks/dbmanager/U18-field-help.md) | **Approved (2026-12-04); landed (5fe1f47, follow-ups 33b1358).** Field help: dashed label underline, hover help, focus tip; link fields; create form | gpui-migration U17, M23 |
| U19 | [`U19-frame-tooltips.md`](../tasks/dbmanager/U19-frame-tooltips.md) | **Approved (2026-12-04); landed (f86f558, follow-ups 61a40ac).** Tooltips on every button of the frame, the navigation and the lists (§14.5, first table), and the table description on each Tables list item (§14.3a) | gpui-migration U17, M23 (the `description` rule and the example's description), M24; **lands in the same PR as M24** (M24 drops Back/Forward's inline keys, U19 adds them back as shortcuts) |
| U20 | [`U20-sheet-tooltips.md`](../tasks/dbmanager/U20-sheet-tooltips.md) | **Approved (2026-12-04); landed (fd3b618).** Tooltips on every button of the sheet, its editing parts, pickers, links, dialogs (§14.5, second table), and the blocked delete's "Blocking the delete" heading | gpui-migration U17, M24, **after U18 and U19** |
| U21 | [`U21-sheet-retry.md`](../tasks/dbmanager/U21-sheet-retry.md) | **Approved (2026-12-04); landed (c4992ff; accepted deviation: the button also carries `.debug_selector("db-sheet-failed-retry")` for the test helpers).** Proposed 2026-12-04 (written by the planner at the orchestrator's request; wiring and tests only, no design decision: the control and its copy are approved). The failed sheet draws Try again when `can_retry_object()` and its click calls `retry_object`; view tests: drawn on a failed sheet with tooltip `SHEET_RETRY_TOOLTIP`, a click re-reads the object, a second failure shows it again | dbmanager M26; may run beside gpui-migration U21 |

Amended 2026-12-04 to match M14's probe API (ui-designer): the reference
picker's Change…/Choose… goes to a popover through `into_button`, which
does not record, so U20 wraps the picker's element in
`probe::record_control(element, id, tooltip)`; U19 lands in the same PR
as M24; `show_more_tooltip(1)` is singular (M24's choice, accepted).

U18, U19 and U20 edit disjoint view files; each adds one child test
module (`view/tests/field_help.rs`, `tooltips_frame.rs`,
`tooltips_sheet.rs`) and one `mod` line in `view/tests.rs`, which is the
only shared line (the second to land rebases it). U18 and U19 run in
parallel; U20 runs last because it carries the tool-wide test that
**every** control drawn has a tooltip, in every state.

### 14.8 What U14's critique (layout L6) must verify

- With M23's example config, the Books sheet shows a dashed underline
  under "Pages" (and the contribution role's label in its checklist rows),
  in `text_muted`, under the text only, in both themes; it must not read
  as a link (compare with the Author reference's solid underline in the
  same image).
- No other pixel changes from the tooltips (they are not captured; the
  table description is a tooltip, so no image shows it).
- The delete fix does change one image: on `dbmanager-delete-blocked`,
  Northwind Press's 2 books sit under "Blocking the delete", with no
  "Also deleted" heading (U14 critique check (m)).

These are written into [`U14-scenarios.md`](../tasks/dbmanager/U14-scenarios.md)
as critique checks (k)–(l) (2026-12-04), applying once U18 and M23 land,
and (m), applying once U20 lands.

### 14.9 Questions for the human: answered (2026-12-04)

Answered by **the human, by direct answer**, on 2026-12-04, together with
the approval of the plan ("Approve (Recommended)": backend tasks first,
then gpui-migration U17, then the per-tool tasks in parallel; the human
was told the delete dialog's heading fix goes in the same pass):

- **Q1 `help` and `tooltip` → "Keep both (Recommended)".** A field can
  already have `help`, shown under the field all the time; `help` stays
  the short always-visible line and `tooltip` is the longer explanation
  on demand (§14.3). The alternative (one key, `help` moved under the
  label) was not taken.
- **Q2 Table and relation help → "Yes, from description
  (Recommended)".** Each table's existing config `description` becomes the
  tooltip of its item in the Tables list; no new key (§14.3a, M23, U19).
  Many-to-many headings get no tooltip key.
- **Q3 Values with nothing to focus → "Hover only (Recommended)".** A
  read-only field showing "Not set", a blob size or an unfollowable label
  has hover help only; no new Tab stops (§14.3).
