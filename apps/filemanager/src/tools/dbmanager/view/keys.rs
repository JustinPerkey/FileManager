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

actions!(
    dbmanager,
    [OpenDatabase, ReloadDatabase, ShowConfigProblems]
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
    ]);
}

/// Puts the key context and the handlers on `element`, the shell chrome's
/// root, while this tool is current.
pub fn route<E: InteractiveElement>(element: E, view: &Entity<DbmanagerView>) -> E {
    let (open, reload, problems, release) =
        (view.clone(), view.clone(), view.clone(), view.clone());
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
        .capture_key_up(move |_, _, cx| release.update(cx, DbmanagerView::release_latch))
}
