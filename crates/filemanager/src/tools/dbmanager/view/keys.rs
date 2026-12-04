//! The session's shortcuts. The actions belong to the key context
//! `Dbmanager`, which the shell chrome's root sets while this tool is current
//! ([`route`]), so they work wherever focus is in the window (inputs
//! included: they are chords or function keys). Nothing fires behind a modal
//! dialog, and the held-key latch is released by a capture-phase key-up on the
//! chrome root.

use gpui::prelude::*;
use gpui::{actions, App, Entity, KeyBinding};
use gpui_component::WindowExt as _;

use super::DbmanagerView;

pub const CONTEXT: &str = "Dbmanager";

/// The key contexts of the table nav and the object list; their row keys
/// are bound here and handled on those elements.
pub const NAV_CONTEXT: &str = "DbNav";
pub const LIST_CONTEXT: &str = "DbList";

actions!(
    dbmanager,
    [
        OpenDatabase,
        ReloadDatabase,
        ShowConfigProblems,
        GoBack,
        GoForward,
        FocusSearch,
        NextRegion,
        PreviousRegion,
        SaveChanges,
        NewObject,
        EditConfig,
        DismissEscape
    ]
);

actions!(
    dbmanager_rows,
    [
        RowUp,
        RowDown,
        RowHome,
        RowEnd,
        RowEnter,
        RowPageUp,
        RowPageDown,
        RowDelete
    ]
);

#[derive(Default)]
struct Bound;

impl gpui::Global for Bound {}

/// Binds the keys once per app.
pub fn ensure_bindings(cx: &mut App) {
    if cx.has_global::<Bound>() {
        return;
    }
    cx.set_global(Bound);
    cx.bind_keys([
        KeyBinding::new("ctrl-o", OpenDatabase, Some(CONTEXT)),
        KeyBinding::new("f5", ReloadDatabase, Some(CONTEXT)),
        KeyBinding::new("ctrl-r", ReloadDatabase, Some(CONTEXT)),
        KeyBinding::new("f8", ShowConfigProblems, Some(CONTEXT)),
        KeyBinding::new("alt-left", GoBack, Some(CONTEXT)),
        KeyBinding::new("alt-right", GoForward, Some(CONTEXT)),
        KeyBinding::new("ctrl-f", FocusSearch, Some(CONTEXT)),
        KeyBinding::new("f6", NextRegion, Some(CONTEXT)),
        KeyBinding::new("shift-f6", PreviousRegion, Some(CONTEXT)),
        KeyBinding::new("ctrl-s", SaveChanges, Some(CONTEXT)),
        KeyBinding::new("ctrl-n", NewObject, Some(CONTEXT)),
        KeyBinding::new("ctrl-e", EditConfig, Some(CONTEXT)),
        KeyBinding::new("escape", DismissEscape, Some(CONTEXT)),
    ]);
    for context in [NAV_CONTEXT, LIST_CONTEXT] {
        cx.bind_keys([
            KeyBinding::new("up", RowUp, Some(context)),
            KeyBinding::new("down", RowDown, Some(context)),
            KeyBinding::new("home", RowHome, Some(context)),
            KeyBinding::new("end", RowEnd, Some(context)),
            KeyBinding::new("enter", RowEnter, Some(context)),
            KeyBinding::new("pageup", RowPageUp, Some(context)),
            KeyBinding::new("pagedown", RowPageDown, Some(context)),
        ]);
    }
    cx.bind_keys([KeyBinding::new("delete", RowDelete, Some(LIST_CONTEXT))]);
    super::picker::ensure_bindings(cx);
    super::checklist::ensure_bindings(cx);
}

/// Puts the key context and the handlers on `element`, the shell chrome's
/// root, while this tool is current.
pub fn route<E: InteractiveElement>(element: E, view: &Entity<DbmanagerView>) -> E {
    let (open, reload, problems, release) =
        (view.clone(), view.clone(), view.clone(), view.clone());
    let (back, forward, search, next, previous) = (
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
    );
    let (save, new) = (view.clone(), view.clone());
    let (edit, escape) = (view.clone(), view.clone());
    element
        .key_context(CONTEXT)
        .on_action(move |_: &OpenDatabase, window, cx| {
            if window.has_active_dialog(cx) {
                cx.propagate();
                return;
            }
            open.update(cx, DbmanagerView::open_shortcut);
        })
        .on_action(move |_: &ReloadDatabase, window, cx| {
            if window.has_active_dialog(cx) {
                cx.propagate();
                return;
            }
            reload.update(cx, DbmanagerView::reload_shortcut);
        })
        .on_action(move |_: &ShowConfigProblems, window, cx| {
            if window.has_active_dialog(cx) {
                cx.propagate();
                return;
            }
            problems.update(cx, |v, cx| v.problems_shortcut(window, cx));
        })
        .on_action(move |_: &GoBack, window, cx| {
            if window.has_active_dialog(cx) {
                cx.propagate();
                return;
            }
            back.update(cx, DbmanagerView::back_shortcut);
        })
        .on_action(move |_: &GoForward, window, cx| {
            if window.has_active_dialog(cx) {
                cx.propagate();
                return;
            }
            forward.update(cx, DbmanagerView::forward_shortcut);
        })
        .on_action(move |_: &FocusSearch, window, cx| {
            if window.has_active_dialog(cx) {
                cx.propagate();
                return;
            }
            search.update(cx, |v, cx| v.search_shortcut(window, cx));
        })
        .on_action(move |_: &NextRegion, window, cx| {
            if window.has_active_dialog(cx) {
                cx.propagate();
                return;
            }
            next.update(cx, |v, cx| v.region_shortcut(true, window, cx));
        })
        .on_action(move |_: &PreviousRegion, window, cx| {
            if window.has_active_dialog(cx) {
                cx.propagate();
                return;
            }
            previous.update(cx, |v, cx| v.region_shortcut(false, window, cx));
        })
        .on_action(move |_: &SaveChanges, window, cx| {
            if window.has_active_dialog(cx) {
                cx.propagate();
                return;
            }
            save.update(cx, DbmanagerView::save_shortcut);
        })
        .on_action(move |_: &NewObject, window, cx| {
            if window.has_active_dialog(cx) {
                cx.propagate();
                return;
            }
            new.update(cx, DbmanagerView::new_shortcut);
        })
        .on_action(move |_: &EditConfig, window, cx| {
            if window.has_active_dialog(cx) {
                cx.propagate();
                return;
            }
            edit.update(cx, DbmanagerView::edit_config_shortcut);
        })
        .on_action(move |_: &DismissEscape, window, cx| {
            if window.has_active_dialog(cx) {
                cx.propagate();
                return;
            }
            if !escape.update(cx, DbmanagerView::escape_shortcut) {
                cx.propagate();
            }
        })
        .capture_key_up(move |_, _, cx| release.update(cx, DbmanagerView::release_latch))
}
