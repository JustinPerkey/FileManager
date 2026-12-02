# U4b — Tool shortcuts work wherever focus is in the window

Status: done (archived). Previous status: approved (2026-11-27; a planner decision after the dbmanager U2 review). Landed as 925e7e2, approved 2026-11-29; see "Record" below.
Project: gpui-migration   Depends on: U4 and U9 (landed). Lands before U11 and dbmanager U12.

## Goal

Make each tool's shortcuts (Ctrl+O, F5, F8, Ctrl+E, Ctrl+Enter, Escape for
results; the Database Manager's later ones) fire wherever focus is in the
window, as today's window-level listeners did. Keep the sidebar's arrow-key
navigation, and keep text fields' and tables' own keys.

## Context

In GPUI a key binding fires only when its key context is on the focused
element's path. Today each tool view puts its key context and `on_action`
handlers on its own root, so they fire only while focus is inside the tool
view. After a sidebar click, focus stays on the sidebar item: U5 made that so
Up and Down work. So Ctrl+O, F5 and F8 then do nothing. The React app
listened on `window`, so they always worked.

The chrome is `apps/filemanager/src/app/view/` (ui-implementer's). It holds
the sidebar and hosts the current tool's view, which the Shell gives it as
an `AnyView` through `Shell::tool_view(id)`. The Shell is
`apps/filemanager/src/app/shell.rs` and carries the key context `"Shell"`.
The tool views are in `apps/filemanager/src/tools/<tool>/view/`.

**Decision (planner, 2026-11-27):** the chrome puts the **current tool's**
key context, and that tool's shortcut handlers, on the **chrome root**,
which is an ancestor of both the sidebar and the tool view. The
alternative, moving focus into the tool on `activated`, would break the
sidebar's arrow-key navigation.

**Conflict check.** In GPUI, when several bindings match a keystroke, the
one in the **deepest** key context on the focused path wins. So:

- **Text inputs** keep their own keys: characters, Delete, Backspace,
  Home/End and gpui-component's input bindings. Shortcuts with Ctrl or a
  function key do not clash with typing. Escape in an input is the input's
  own key, if gpui-component binds it.
- **Tables and lists** keep Up, Down, Enter and Delete in their own
  context.
- **Dialogs** have their own contexts (`Root`'s dialog layer is outside the
  chrome root). A tool shortcut must not fire behind a modal: the handlers
  check `window.has_active_dialog(cx)` and do nothing while one is open.
- **The developer-mode chord** stays the app-level keystroke interceptor
  (unchanged).

If the deepest-context rule does not hold in the pinned GPUI for some key,
stop and report it with the key.

### What to build

- **Each tool view module exposes its shortcuts**, for example in
  `tools/<tool>/view/shortcuts.rs`: the key context name and a function
  that attaches the tool's `on_action` handlers to an element, forwarding
  to the tool view or model. Today the Tar Packager has shortcuts (U9) and
  the Pipeline and Schedule Creator have none; the Database Manager adds
  its own in dbmanager U12, the same way.
- **The chrome root** sets `.key_context(<current tool's context>)` and
  attaches the current tool's handlers. It switches both when the current
  tool changes.
- **Remove the duplicates:** move the tool's shortcut handlers from its own
  root to this route, so no action fires twice. Keep row-level keys where
  they are.
- **Tests:**
  - `tool_shortcut_fires_after_sidebar_click`: click a sidebar item, then
    Ctrl+O on the Tar Packager opens its dialog (via `FakePlatform`), and
    focus stays on the sidebar item;
  - `typing_in_a_field_is_not_a_shortcut`: in a focused text input, typed
    characters and Delete edit the text, and no tool action fires;
  - `shortcut_does_nothing_behind_a_dialog`;
  - `sidebar_arrows_still_move`.

### Conflicts with U11's bindings (from the U11 review, 2026-11-28)

U11 landed before this task, so this task moves its pieces too:

- **(a) Bindings.** The Tar Packager's actions are bound on its view root.
  Move them to the chrome-level key context and route them to the current
  tool. The model's gating (`shortcut(..)` / `run_shortcut(..)`) stays
  exactly as it is.
- **(b) The held-key latch.** Its release listeners (`on_key_up`,
  `on_modifiers_changed`) sit on the view root. With focus in the sidebar
  they never fire, so a second press within 1.1 s is dropped.
  - Move the release detection to a **window-level, capture-phase** key
    listener, or own the latch at the chrome.
  - That also fixes the reviewer's P3: a press is no longer dropped when
    focus leaves the view mid-press.
  - Do the same for the Database Manager's latch (dbmanager U2).
  - Tests: `second_press_after_release_works_from_sidebar` and
    `focus_leaving_mid_press_does_not_drop_next_press`.
- **(c) Escape.** Keep the `Tarpack > DataTable` Escape override: Escape
  with the table focused dismisses the result. A chrome-level Escape
  binding must not beat that deeper binding, and must not take Escape from
  dialogs or popovers, which keep their own Escape. Test:
  `escape_in_popover_closes_popover_not_result`.

### Rules that bind this task

- Views call only their model. Every interactive element stays keyboard
  reachable and labelled. Tags go last in a builder chain.
- No change to models, backends, `src/app/shell.rs` or `src/tools/mod.rs`.
  If a Shell hook is needed, stop and report it.
- fmt (linux job), clippy pedantic `-D warnings`, `cargo test --workspace`.

## Files

Edit: `apps/filemanager/src/app/view/` (the chrome root), and
`apps/filemanager/src/tools/tarpack/view/` (move its shortcut handlers to
the new route). Add a `shortcuts.rs` per tool view where needed.

## Skill

None. Do not run `impeccable`.

## Acceptance criteria

- The four tests pass, and the existing shortcut tests pass unchanged or
  moved, with no action firing twice.

## Tests proving completion

The four named tests and the existing Tar Packager shortcut tests.

## States covered

Focus in the sidebar, in the tool view, in a text field, and behind a
dialog.

## Out of scope

- New shortcuts.
- The Database Manager's own shortcuts (dbmanager U12).

## Record (925e7e2, approved 2026-11-29)

The routing API this task exposed, which later tasks bind against:

- Each tool with shortcuts makes its key module public, as `pub mod keys` in
  `tools/<tool>/view/mod.rs` (Tar Packager, Database Manager). It holds
  `ensure_bindings(cx)` and `route(element, &view, …)`, the function that
  `app/view/mod.rs` calls on the chrome root for the current tool.
- The tool view has `shortcut_parts()`, which returns what the handlers need
  (Tar Packager: the model and the `keys::SharedLatch`), so the chrome root
  can route without reaching into private view fields. A tool that adds
  shortcuts follows the same shape.
- Accepted limitation: a key released while a dialog has focus is not seen,
  so the held-key latch stays armed for up to 1.1 s (its timeout). Not a
  defect.
