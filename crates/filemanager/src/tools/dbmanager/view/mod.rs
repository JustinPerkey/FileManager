//! Database Manager view: the frame and everything about the session (the
//! header with the database and config status, the banners, the config
//! problems, the empty state and the first shortcuts). The panes below the
//! session (the table list, the sheet) fill the `workspace_slot` later.
//!
//! The root fills the tool area, pads itself (16 px by 24 px) and scrolls its
//! own body. Behaviour, drafts and most copy are the model's.

mod banners;
mod checklist;
mod config_problems;
mod conflict;
mod delete;
mod editors;
mod empty;
mod error_summary;
mod field_row;
mod header;
pub mod keys;
mod leave;
mod link_fields;
mod linked_objects;
mod location_bar;
mod object_list;
mod picker;
mod reference;
mod referenced_by;
mod save_bar;
mod section;
mod sheet;
mod sheet_header;
pub mod shortcuts;
mod table_nav;
#[cfg(test)]
mod tests;
mod units;
mod values;
mod workspace;

use std::collections::HashMap;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    div, px, relative, AnyElement, App, Context, Entity, FocusHandle, Focusable as _, IntoElement,
    MouseButton, NavigationDirection, Render, Role, ScrollAnchor, ScrollHandle, Subscription,
    Window,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::v_flex;

use self::save_bar::SectionKey;
use self::workspace::{Handles, Panes, Shown, State};

use self::banners::Dismissed;
use super::model::{DbmanagerModel, FocusHint, Place, PAGE_SIZE};
use super::text;
use crate::app::dev_mode::DevMode;
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{SPACE_2, SPACE_3, SPACE_4, SPACE_5};
use fm_ui::widgets::{skeleton_bar, sync_confirm};

/// How long loading lasts before the skeleton shows.
pub const SKELETON_DELAY: Duration = Duration::from_millis(150);

/// The loading skeleton's state.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Skeleton {
    /// Nothing is loading with nothing to show.
    Idle,
    /// Loading; the timer of this generation is running.
    Armed(u64),
    /// Loading has lasted [`SKELETON_DELAY`]: the bars show.
    Shown,
}

#[expect(clippy::struct_excessive_bools, reason = "independent view flags")]
pub struct DbmanagerView {
    model: Entity<DbmanagerModel>,
    /// The root: shortcuts work while focus is anywhere inside it.
    focus: FocusHandle,
    /// The error banner (focus hint `ErrorBanner`).
    error_focus: FocusHandle,
    /// The config problems' toggle (F8).
    problems_focus: FocusHandle,
    problems_open: bool,
    /// The text of the state warning that was dismissed.
    state_warning_dismissed: Option<String>,
    /// A shortcut fired and its key has not come up yet: a held key does not
    /// repeat.
    latched: bool,
    skeleton: Skeleton,
    skeleton_generation: u64,
    body_scroll: ScrollHandle,
    /// The table nav: one Tab stop, a cursor row.
    nav_focus: FocusHandle,
    /// The object list's rows: one Tab stop, a cursor row.
    list_focus: FocusHandle,
    list_heading_focus: FocusHandle,
    /// The sheet's heading (the object's h2).
    sheet_focus: FocusHandle,
    /// The save bar's two buttons: when one disables while it has focus (a
    /// save finished, Discard changes was used), focus moves to the heading.
    save_focus: FocusHandle,
    discard_focus: FocusHandle,
    /// The error summary of a refused save.
    summary_focus: FocusHandle,
    /// A refused save asked for the summary; it shows while it has items.
    summary_open: bool,
    /// The label the leave dialog is open for.
    leaving: Option<String>,
    search: Entity<InputState>,
    /// The sheet's read-only inputs.
    inputs: values::FieldInputs,
    /// The table whose search text the input shows.
    search_table: Option<String>,
    nav_cursor: usize,
    list_cursor: usize,
    /// Whether the two-pane navigator shows the table list.
    nav_open: bool,
    /// A hint the root took and no pane has acted on yet.
    pending_hint: Option<FocusHint>,
    /// The row key that just opened something keeps focus on the row in two
    /// or three panes: the next list or sheet hint is dropped.
    keep_focus: bool,
    /// What the last render drew.
    shown: Shown,
    /// Focus was inside a link picker's popover at the end of the last
    /// render: where a model-closed picker's focus goes depends on it.
    link_picker_focus: bool,
    /// The delete dialog's memory.
    delete: delete::Tracker,
    /// The many-to-many checklists' search inputs.
    checklist: checklist::Checklists,
    /// The sheet's scrolling region (`db-sheet-scroll`).
    sheet_scroll: ScrollHandle,
    /// Add link to\u{2026}'s trigger.
    add_link_focus: FocusHandle,
    /// The Fields section's heading.
    fields_heading_focus: FocusHandle,
    /// The save bar's jump links.
    jump_focus: HashMap<SectionKey, FocusHandle>,
    /// What each jump link scrolls to.
    anchors: HashMap<SectionKey, ScrollAnchor>,
    /// The jump that has not settled yet: its generation and section. A newer
    /// jump replaces it; a manual scroll clears it.
    settle: Option<(u64, SectionKey)>,
    /// The last jump's generation.
    settle_generation: u64,
    _subscriptions: Vec<Subscription>,
}

/// The row keys.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RowKey {
    Up,
    Down,
    Home,
    End,
}

/// Where the cursor goes for `key` from `from` in a list of `len`; it stops
/// at the ends.
fn move_cursor(key: RowKey, from: usize, len: usize) -> usize {
    let last = len.saturating_sub(1);
    match key {
        RowKey::Up => from.saturating_sub(1),
        RowKey::Down => (from + 1).min(last),
        RowKey::Home => 0,
        RowKey::End => last,
    }
}

impl DbmanagerView {
    /// The model the view shows: the screenshot harness's scenarios drive it
    /// directly where clicking would take many steps.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn model(&self) -> &Entity<DbmanagerModel> {
        &self.model
    }

    pub fn new(model: Entity<DbmanagerModel>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        keys::ensure_bindings(cx);
        cx.observe_in(&model, window, |this, _, window, cx| {
            this.model_changed(window, cx);
        })
        .detach();
        let search = cx.new(|cx| InputState::new(window, cx));
        let nav_focus = cx.focus_handle().tab_stop(true);
        let list_focus = cx.focus_handle().tab_stop(true);
        let subscriptions = vec![
            cx.observe_global::<DevMode>(|_, cx| cx.notify()),
            cx.subscribe_in(&search, window, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.search_typed(cx);
                }
            }),
            cx.on_focus_in(&nav_focus, window, |_, _, cx| cx.notify()),
            cx.on_focus_out(&nav_focus, window, |_, _, _, cx| cx.notify()),
            cx.on_focus_in(&list_focus, window, |_, _, cx| cx.notify()),
            cx.on_focus_out(&list_focus, window, |_, _, _, cx| cx.notify()),
        ];
        Self {
            model,
            focus: cx.focus_handle(),
            error_focus: cx.focus_handle(),
            problems_focus: cx.focus_handle(),
            problems_open: false,
            state_warning_dismissed: None,
            latched: false,
            skeleton: Skeleton::Idle,
            skeleton_generation: 0,
            body_scroll: ScrollHandle::new(),
            nav_focus,
            list_focus,
            list_heading_focus: cx.focus_handle(),
            sheet_focus: cx.focus_handle(),
            save_focus: cx.focus_handle(),
            discard_focus: cx.focus_handle(),
            summary_focus: cx.focus_handle().tab_stop(true),
            summary_open: false,
            leaving: None,
            search,
            inputs: values::FieldInputs::default(),
            search_table: None,
            nav_cursor: 0,
            list_cursor: 0,
            nav_open: false,
            pending_hint: None,
            keep_focus: false,
            shown: Shown::default(),
            link_picker_focus: false,
            delete: delete::Tracker::new(cx),
            checklist: checklist::Checklists::default(),
            sheet_scroll: ScrollHandle::new(),
            add_link_focus: cx.focus_handle(),
            fields_heading_focus: cx.focus_handle().tab_stop(false),
            jump_focus: HashMap::new(),
            anchors: HashMap::new(),
            settle: None,
            settle_generation: 0,
            _subscriptions: subscriptions,
        }
    }

    /// The model changed: follows its leave question (the dialog opens and
    /// closes here, never inside `render`), then redraws.
    fn model_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        delete::sync_dialog(self, window, cx);
        let request = self.model.read(cx).leave_request().cloned();
        let label = request.as_ref().map(|r| r.label.clone());
        if label != self.leaving {
            let (confirm, cancel) = (self.model.downgrade(), self.model.downgrade());
            sync_confirm(
                window,
                cx,
                leave::KEY,
                request.as_ref().map(leave::spec),
                move |_: &mut Window, cx: &mut App| {
                    confirm.update(cx, DbmanagerModel::confirm_leave).ok();
                },
                move |_: &mut Window, cx: &mut App| {
                    cancel.update(cx, DbmanagerModel::cancel_leave).ok();
                },
            );
            self.leaving = label;
        }
        cx.notify();
    }

    /// Moves focus to the editor of `column` (an error summary item): the
    /// text input itself, or the select or checkbox inside its wrapper.
    fn focus_field(&mut self, column: &str, window: &mut Window, cx: &mut Context<Self>) {
        // A reference field has no input: its Change… button takes focus.
        if let Some(trigger) = self.inputs.trigger(column).cloned() {
            trigger.focus(window, cx);
            return;
        }
        match self.inputs.get(column).cloned() {
            Some(values::FieldInput::Line(state)) => {
                state.update(cx, |s, cx| s.focus(window, cx));
            }
            Some(values::FieldInput::Area(state)) => {
                state.update(cx, |s, cx| s.focus(window, cx));
            }
            None => {
                if let Some(handle) = self.inputs.handle(column).cloned() {
                    handle.focus(window, cx);
                    window.focus_next(cx);
                }
            }
        }
    }

    /// Ctrl+S: saves a dirty draft, or creates the new object (the model
    /// refuses while it cannot).
    fn save_shortcut(&mut self, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let can = model.dirty() || matches!(model.place(), Place::New { .. });
        if can && self.take_latch() {
            self.model.update(cx, DbmanagerModel::save);
        }
    }

    /// Ctrl+N: opens the create form of the current table when it allows
    /// creating (the model asks first when the draft is dirty).
    fn new_shortcut(&mut self, cx: &mut Context<Self>) {
        let Some(table) = self.current_table(cx) else {
            return;
        };
        let model = self.model.read(cx);
        let open = matches!(model.place(), Place::New { .. });
        if !open && model.can_create(&table) && self.take_latch() {
            self.model.update(cx, |m, cx| m.new_object(&table, cx));
        }
    }

    /// The one place the model's focus hint is taken (it can be read once).
    /// This view acts on the error banner's; the others wait in
    /// `pending_hint` for the pane they belong to ([`Self::apply_pane_hint`]).
    fn follow_focus_hint(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(hint) = self.model.update(cx, |m, _| m.take_focus_hint()) else {
            return;
        };
        if hint == FocusHint::ErrorBanner {
            self.error_focus.focus(window, cx);
        } else if hint == FocusHint::ErrorSummary {
            self.summary_open = true;
            self.summary_focus.focus(window, cx);
        } else if let FocusHint::LinkPickerTrigger {
            relation,
            other,
            field,
        } = hint
        {
            self.link_picker_closed(&relation, &other, &field, window, cx);
        } else {
            self.pending_hint = Some(hint);
        }
    }

    /// The model closed a link picker (an undo, a removal, a reload, a
    /// conflict) or a pick handled elsewhere left the hint: focus that was in
    /// the popover goes to the row's Change\u{2026} when it is drawn, else the
    /// sheet heading; focus that was elsewhere stays. The hint never stays
    /// pending.
    fn link_picker_closed(
        &mut self,
        relation: &str,
        other: &fm_dbmanager::session::ObjectKey,
        field: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let was_in_picker = std::mem::take(&mut self.link_picker_focus);
        let trigger = self.checklist.trigger(relation, other, field).cloned();
        match link_hint_target(was_in_picker, trigger.is_some(), self.shown.sheet) {
            Some(LinkHintTarget::Trigger) => {
                if let Some(trigger) = trigger {
                    trigger.focus(window, cx);
                }
            }
            Some(LinkHintTarget::SheetHeading) => {
                // `apply_pane_hint` waits while the sheet loads, and drops
                // the hint when no sheet is drawn.
                self.pending_hint = Some(FocusHint::SheetHeading);
            }
            None => {}
        }
    }

    /// Moves focus to the list or sheet heading a pending hint names, when
    /// that pane shows. A row key in two or three panes keeps focus on the
    /// row. A handled hint is cleared; other kinds stay for their owners.
    /// A hint whose pane is not drawn is dropped (`ListHeading` falls back to
    /// the nav when the list is hidden; when neither is drawn, the hint is
    /// cleared).
    fn apply_pane_hint(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The h2 does not exist while the object loads: wait for it.
        if self.shown.sheet_loading && self.pending_hint == Some(FocusHint::SheetHeading) {
            return;
        }
        let target = match self.pending_hint {
            Some(FocusHint::ListHeading) => {
                if self.shown.list {
                    Some(self.list_heading_focus.clone())
                } else if self.shown.nav {
                    Some(self.nav_focus.clone())
                } else {
                    None
                }
            }
            Some(FocusHint::SheetHeading) => self.shown.sheet.then(|| self.sheet_focus.clone()),
            _ => return,
        };
        self.pending_hint = None;
        let keep = std::mem::take(&mut self.keep_focus);
        if !keep {
            if let Some(handle) = target {
                handle.focus(window, cx);
            }
        }
    }

    /// A save bar jump link: scrolls the place with changes to the top of
    /// the sheet and focuses its heading.
    fn jump_to_section(&mut self, key: &SectionKey, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(anchor) = self.anchors.get(key) {
            anchor.scroll_to(window, cx);
            // The anchor's scroll is applied at the start of the next frame
            // and clamped while that frame lays out; the settle looks at the
            // frame after.
            self.settle_generation += 1;
            let generation = self.settle_generation;
            self.settle = Some((generation, key.clone()));
            let weak = cx.entity().downgrade();
            window.on_next_frame(move |window, _| {
                window.on_next_frame(move |window, cx| {
                    weak.update(cx, |v, cx| v.settle_after_jump(generation, window, cx))
                        .ok();
                });
            });
        }
        let heading = match key {
            SectionKey::Fields => Some(self.fields_heading_focus.clone()),
            SectionKey::Relation(relation) => {
                self.checklist.group(relation).map(|g| g.heading.clone())
            }
        };
        if let Some(heading) = heading {
            heading.focus(window, cx);
        }
        cx.notify();
    }

    /// A wheel or key scroll of the sheet: nothing a jump armed is adjusted
    /// any more.
    fn disarm_settle(&mut self) {
        self.settle = None;
    }

    /// After a jump: when the scroll limit stopped the anchor short of the
    /// sheet's top and the top edge cuts a unit, moves the content down so
    /// the edge falls at that unit's top. Runs once.
    fn settle_after_jump(&mut self, generation: u64, _window: &mut Window, cx: &mut Context<Self>) {
        let Some((armed, key)) = self.settle.clone() else {
            return;
        };
        if armed != generation {
            return;
        }
        self.settle = None;
        let half = px(0.5);
        let offset = self.sheet_scroll.offset();
        let max = self.sheet_scroll.max_offset();
        if (-offset.y - max.y).abs() > half {
            return;
        }
        let viewport = self.sheet_scroll.bounds();
        let target_bottom = units::heading(&match &key {
            SectionKey::Fields => "db-section-fields-heading".to_owned(),
            SectionKey::Relation(relation) => format!("db-group-{relation}-heading"),
        })
        .map(|b| b.bottom());
        let Some(delta) = units::snap_delta(
            &units::leaves(),
            viewport.top(),
            viewport.bottom(),
            target_bottom,
        ) else {
            return;
        };
        let mut moved = offset;
        moved.y = (offset.y + delta).min(px(0.));
        self.sheet_scroll.set_offset(moved);
        cx.notify();
    }

    /// Makes the handles and scroll anchors the sheet needs this frame.
    fn sync_link_handles(&mut self, data: &workspace::Data, cx: &Context<Self>) {
        if let Some(save) = &data.save {
            for part in &save.parts {
                self.jump_focus
                    .entry(part.section.clone())
                    .or_insert_with(|| cx.focus_handle());
            }
        }
        let scroll = &self.sheet_scroll;
        self.anchors
            .entry(SectionKey::Fields)
            .or_insert_with(|| ScrollAnchor::for_handle(scroll.clone()));
        for s in &data.checklists {
            self.anchors
                .entry(SectionKey::Relation(s.relation.clone()))
                .or_insert_with(|| ScrollAnchor::for_handle(scroll.clone()));
        }
    }

    /// A control of the Linked objects section or a jump link had focus in
    /// the last frame and is not drawn now.
    fn link_focus_lost(&self, data: &workspace::Data, window: &Window, cx: &App) -> bool {
        let linked = &data.linked;
        let group_lost = self.checklist.groups().any(|(relation, h)| {
            match linked.groups.iter().find(|g| &g.relation == relation) {
                None => h.container.contains_focused(window, cx),
                Some(g) if g.editing => h.toggle.is_focused(window),
                Some(g) => {
                    h.heading.is_focused(window)
                        || h.done.is_focused(window)
                        || h.editor.contains_focused(window, cx)
                        || (!g.can_edit && h.edit.is_focused(window))
                }
            }
        });
        let reverse_lost = self.checklist.reverse_handles().any(|(relation, h)| {
            let drawn = data.body.as_ref().is_some_and(|b| {
                b.refs
                    .iter()
                    .any(|r| &r.relation == relation && r.count > 0)
            });
            !drawn && h.contains_focused(window, cx)
        });
        let add_lost = linked.addable.is_empty() && self.add_link_focus.is_focused(window);
        let jump_lost = self.jump_focus.iter().any(|(key, h)| {
            let drawn = data
                .save
                .as_ref()
                .is_some_and(|s| s.shows_jump_links() && s.parts.iter().any(|p| &p.section == key));
            !drawn && h.is_focused(window)
        });
        group_lost || reverse_lost || add_lost || jump_lost
    }

    /// Acts on a link editor hint once the sheet is drawn: the editor's
    /// search (else its heading), or the group's toggle (else Add link to\u{2026},
    /// else the sheet's heading).
    fn apply_link_hint(
        &mut self,
        data: &workspace::Data,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.pending_hint.clone() {
            Some(FocusHint::LinkEditor { relation }) => {
                self.pending_hint = None;
                if !data
                    .linked
                    .groups
                    .iter()
                    .any(|g| g.relation == relation && g.editing)
                {
                    return;
                }
                let searchable = data
                    .checklists
                    .iter()
                    .any(|s| s.relation == relation && s.searchable);
                let input = searchable
                    .then(|| self.checklist.search(&relation).cloned())
                    .flatten();
                if let Some(input) = input {
                    input.update(cx, |s, cx| s.focus(window, cx));
                } else if let Some(g) = self.checklist.group(&relation) {
                    g.heading.focus(window, cx);
                }
            }
            Some(FocusHint::LinkGroup { relation }) => {
                self.pending_hint = None;
                let viewing = data
                    .linked
                    .groups
                    .iter()
                    .any(|g| g.relation == relation && !g.editing);
                if let Some(toggle) = viewing
                    .then(|| self.checklist.group(&relation).map(|g| g.toggle.clone()))
                    .flatten()
                {
                    toggle.focus(window, cx);
                } else if !data.linked.addable.is_empty() {
                    self.add_link_focus.focus(window, cx);
                } else {
                    self.pending_hint = Some(FocusHint::SheetHeading);
                }
            }
            _ => {}
        }
    }

    /// The hint waiting for a pane (a test reads it).
    #[cfg(test)]
    fn pending_hint(&self) -> Option<&FocusHint> {
        self.pending_hint.as_ref()
    }

    fn panes(window: &Window) -> Panes {
        workspace::panes_for(f32::from(window.viewport_size().width))
    }

    /// The table the lists and sheet are about.
    fn current_table(&self, cx: &Context<Self>) -> Option<String> {
        let model = self.model.read(cx);
        match model.place() {
            Place::Tables => None,
            Place::Table { table } | Place::Object { table, .. } | Place::New { table } => {
                model.table_view(table).map(|t| t.name.clone())
            }
        }
    }

    fn set_nav_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.nav_open = open;
        cx.notify();
    }

    /// A table row was clicked or Enter was pressed on it.
    fn activate_table(
        &mut self,
        name: &str,
        row: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.model.read(cx).saving() {
            return;
        }
        self.nav_cursor = row;
        self.nav_focus.focus(window, cx);
        self.nav_open = false;
        self.keep_focus = Self::panes(window) != Panes::One;
        self.model.update(cx, |m, cx| m.choose_table(name, cx));
        cx.notify();
    }

    /// An object row was clicked or Enter was pressed on it.
    fn activate_row(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(table) = self.current_table(cx) else {
            return;
        };
        let key = self
            .model
            .read(cx)
            .list_state(&table)
            .and_then(|l| l.page.as_ref())
            .and_then(|p| p.items.get(row))
            .map(|i| i.key.clone());
        let Some(key) = key else {
            return;
        };
        if self.model.read(cx).saving() {
            return;
        }
        self.list_cursor = row;
        self.list_focus.focus(window, cx);
        self.keep_focus = Self::panes(window) != Panes::One;
        self.model
            .update(cx, |m, cx| m.open_object(&table, key, cx));
        cx.notify();
    }

    fn nav_names(&self, cx: &Context<Self>) -> Vec<String> {
        self.model
            .read(cx)
            .listed_tables()
            .into_iter()
            .map(|t| t.name.clone())
            .collect()
    }

    fn list_len(&self, cx: &Context<Self>) -> usize {
        let Some(table) = self.current_table(cx) else {
            return 0;
        };
        self.model
            .read(cx)
            .list_state(&table)
            .and_then(|l| l.page.as_ref())
            .map_or(0, |p| p.items.len())
    }

    fn nav_key(&mut self, key: RowKey, cx: &mut Context<Self>) {
        let len = self.nav_names(cx).len();
        self.nav_cursor = move_cursor(key, self.nav_cursor, len);
        cx.notify();
    }

    fn list_key(&mut self, key: RowKey, cx: &mut Context<Self>) {
        let len = self.list_len(cx);
        self.list_cursor = move_cursor(key, self.list_cursor, len);
        cx.notify();
    }

    fn nav_enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let row = self.nav_cursor;
        if let Some(name) = self.nav_names(cx).get(row).cloned() {
            self.activate_table(&name, row, window, cx);
        }
    }

    /// Page keys and the pager buttons: the next or previous page of the
    /// current list, when there is one.
    fn page(&mut self, forward: bool, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(table) = self.current_table(cx) else {
            return;
        };
        let page = u64::from(PAGE_SIZE);
        let Some((offset, total)) = self
            .model
            .read(cx)
            .list_state(&table)
            .and_then(|l| l.page.as_ref().map(|p| (u64::from(p.offset), p.total)))
        else {
            return;
        };
        let to = if forward {
            if offset + page >= total {
                return;
            }
            offset + page
        } else {
            if offset == 0 {
                return;
            }
            offset.saturating_sub(page)
        };
        self.list_cursor = 0;
        self.model.update(cx, |m, cx| m.set_offset(&table, to, cx));
    }

    fn retry_list(&mut self, table: &str, offset: u64, cx: &mut Context<Self>) {
        self.model
            .update(cx, |m, cx| m.set_offset(table, offset, cx));
    }

    fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(table) = self.current_table(cx) else {
            return;
        };
        self.search
            .update(cx, |s, cx| s.set_value(String::new(), window, cx));
        self.model.update(cx, |m, cx| m.set_search(&table, "", cx));
    }

    /// The search input changed (typing, or the view setting it): the
    /// model's text follows unless it already has it.
    fn search_typed(&mut self, cx: &mut Context<Self>) {
        let Some(table) = self.current_table(cx) else {
            return;
        };
        if self.search_table.as_deref() != Some(table.as_str()) {
            return;
        }
        let typed = self.search.read(cx).value().to_string();
        let same = self
            .model
            .read(cx)
            .list_state(&table)
            .is_some_and(|l| l.search == typed);
        if !same {
            self.list_cursor = 0;
            self.model
                .update(cx, |m, cx| m.set_search(&table, &typed, cx));
        }
    }

    /// Makes the input show the current table's search text when the table
    /// changed.
    fn sync_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let table = self.current_table(cx);
        if self.search_table == table {
            return;
        }
        let text = table
            .as_deref()
            .and_then(|t| self.model.read(cx).list_state(t))
            .map_or_default(|l| l.search.clone());
        // Not yet in step: a change event of this set must not reach the
        // model for the old table.
        self.search_table = None;
        self.search
            .update(cx, |s, cx| s.set_value(text, window, cx));
        self.search_table = table;
    }

    fn back_shortcut(&mut self, cx: &mut Context<Self>) {
        if self.take_latch() {
            self.model.update(cx, DbmanagerModel::back);
        }
    }

    fn forward_shortcut(&mut self, cx: &mut Context<Self>) {
        if self.take_latch() {
            self.model.update(cx, DbmanagerModel::forward);
        }
    }

    fn go_back(&mut self, cx: &mut Context<Self>) {
        self.model.update(cx, DbmanagerModel::back);
    }

    fn go_forward(&mut self, cx: &mut Context<Self>) {
        self.model.update(cx, DbmanagerModel::forward);
    }

    fn crumb_table(&mut self, table: &str, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.choose_table(table, cx));
    }

    /// Ctrl+F: the search input, when the current table has one showing.
    fn search_shortcut(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let searchable = self.current_table(cx).is_some_and(|t| {
            self.model
                .read(cx)
                .table_view(&t)
                .is_some_and(|v| v.searchable)
        });
        if searchable && self.shown.list && self.take_latch() {
            let handle = self.search.read(cx).focus_handle(cx);
            handle.focus(window, cx);
        }
    }

    /// F6 and Shift+F6: the next or previous shown region among the table
    /// nav, the object list and the sheet's first control. One pane: nothing.
    fn region_shortcut(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let mut regions: Vec<FocusHandle> = Vec::new();
        if self.shown.nav {
            regions.push(self.nav_focus.clone());
        }
        if self.shown.list {
            regions.push(if self.list_len(cx) > 0 {
                self.list_focus.clone()
            } else {
                self.list_heading_focus.clone()
            });
        }
        if self.shown.sheet {
            regions.push(self.sheet_focus.clone());
        }
        if Self::panes(window) == Panes::One || regions.len() < 2 || !self.take_latch() {
            return;
        }
        let current = if self.shown.list
            && self
                .search
                .read(cx)
                .focus_handle(cx)
                .contains_focused(window, cx)
        {
            regions
                .iter()
                .position(|h| h == &self.list_focus || h == &self.list_heading_focus)
        } else {
            regions.iter().position(|h| h.contains_focused(window, cx))
        };
        let len = regions.len();
        let to = match (current, forward) {
            (Some(i), true) => (i + 1) % len,
            (Some(i), false) => (i + len - 1) % len,
            (None, true) => 0,
            (None, false) => len - 1,
        };
        regions[to].focus(window, cx);
    }

    /// Starts the skeleton's timer while something loads with nothing to show,
    /// and forgets it when that ends.
    fn track_skeleton(&mut self, waiting: bool, cx: &mut Context<Self>) {
        if !waiting {
            self.skeleton = Skeleton::Idle;
            return;
        }
        if self.skeleton != Skeleton::Idle {
            return;
        }
        self.skeleton_generation += 1;
        let generation = self.skeleton_generation;
        self.skeleton = Skeleton::Armed(generation);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SKELETON_DELAY).await;
            this.update(cx, |v, cx| {
                if v.skeleton == Skeleton::Armed(generation) {
                    v.skeleton = Skeleton::Shown;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Takes the latch for a shortcut; `false` for a repeat of a held key.
    fn take_latch(&mut self) -> bool {
        !std::mem::replace(&mut self.latched, true)
    }

    /// A key came up anywhere in the window: the next shortcut is a press.
    fn release_latch(&mut self, _cx: &mut Context<Self>) {
        self.latched = false;
    }

    fn open_shortcut(&mut self, cx: &mut Context<Self>) {
        if self.take_latch() {
            self.model.update(cx, DbmanagerModel::open);
        }
    }

    fn reload_shortcut(&mut self, cx: &mut Context<Self>) {
        let open = self
            .model
            .read(cx)
            .snapshot()
            .is_some_and(|s| s.open && s.database.is_some());
        if open && self.take_latch() {
            self.model.update(cx, DbmanagerModel::reload);
        }
    }

    /// Ctrl+E: opens the config in the system editor, in developer mode.
    fn edit_config_shortcut(&mut self, cx: &mut Context<Self>) {
        if self.model.read(cx).can_edit_config(cx) && self.take_latch() {
            self.model.update(cx, DbmanagerModel::edit_config);
        }
    }

    /// Escape, when nothing above took it: the model's own (cancels a
    /// pending leave, dismisses the notice). Returns whether it did anything,
    /// so the key can go on when it did not.
    fn escape_shortcut(&mut self, cx: &mut Context<Self>) -> bool {
        let state = |m: &DbmanagerModel| (m.leave_request().is_some(), m.notice().is_some());
        let before = state(self.model.read(cx));
        self.model.update(cx, DbmanagerModel::escape);
        before != state(self.model.read(cx))
    }

    fn problems_shortcut(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let any = self
            .model
            .read(cx)
            .snapshot()
            .is_some_and(|s| !s.diagnostics.is_empty());
        if any && self.take_latch() {
            self.problems_open = true;
            self.problems_focus.focus(window, cx);
            cx.notify();
        }
    }
}

/// Where focus goes when the model closes a link picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LinkHintTarget {
    /// The row's Change\u{2026} or Choose\u{2026}.
    Trigger,
    /// The sheet's heading.
    SheetHeading,
}

/// The choice after the model closed a link picker: focus that was not in
/// the popover stays (`None`); focus that was goes to the trigger when it is
/// drawn, else the sheet heading when a sheet is drawn, else nowhere.
fn link_hint_target(
    was_in_picker: bool,
    trigger_drawn: bool,
    sheet_drawn: bool,
) -> Option<LinkHintTarget> {
    if !was_in_picker {
        None
    } else if trigger_drawn {
        Some(LinkHintTarget::Trigger)
    } else if sheet_drawn {
        Some(LinkHintTarget::SheetHeading)
    } else {
        None
    }
}

/// The skeleton: two bars while loading.
fn skeleton() -> impl IntoElement {
    v_flex()
        .id("db-skeleton")
        .debug_selector(|| "db-skeleton".to_string())
        .w_full()
        .gap(px(SPACE_2))
        .role(Role::Status)
        .aria_label(text::LOADING)
        .child(skeleton_bar(0.6, true))
        .child(skeleton_bar(0.4, false))
}

impl Render for DbmanagerView {
    #[expect(
        clippy::too_many_lines,
        reason = "the frame: header, banners, workspace, root"
    )]
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = values::read_body(self.model.read(cx));
        self.inputs.sync(body.as_ref(), window, cx);
        self.checklist.sync(&self.model, window, cx);
        self.checklist.sync_reverse(
            body.iter()
                .flat_map(|b| b.refs.iter())
                .map(|r| r.relation.as_str()),
            cx,
        );
        // After the syncs: a link picker's hint needs to know whether its
        // trigger is drawn.
        self.follow_focus_hint(window, cx);
        let p = *palette(cx);
        units::clear();
        let entity = cx.entity();
        let model = self.model.clone();
        let state = self.model.read(cx);
        let snapshot = state.snapshot();

        let open_slot = snapshot
            .filter(|s| s.open)
            .and_then(|s| s.database.as_ref());
        // The last database failed to open: nothing is open.
        let failed = snapshot
            .filter(|s| !s.open)
            .and_then(|s| s.database.as_ref())
            .filter(|d| d.error.is_some());
        let waiting = state.loading() && open_slot.is_none();
        // A first load that failed has no snapshot and no end: show the
        // empty state with the error rather than a skeleton forever.
        let stuck = snapshot.is_none() && state.error().is_some();
        let skeleton_wanted = waiting && !stuck;
        let diagnostics_open = self.problems_open;
        let dismissed = Dismissed {
            state_warning: self.state_warning_dismissed.as_deref(),
        };

        let mut body = v_flex().w_full().gap(px(SPACE_3));
        body = body.child(header::header(
            &model,
            &header::HeaderProps {
                snapshot,
                open: open_slot,
                saving: state.saving(),
                can_edit_config: state.can_edit_config(cx),
            },
        ));
        body = body.children(banners::banners(
            &entity,
            &model,
            state,
            dismissed,
            &self.error_focus,
            state.can_edit_config(cx),
        ));
        if let Some(s) = snapshot {
            body = body.children(config_problems::config_problems(
                &entity,
                s,
                diagnostics_open,
                &self.problems_focus,
                cx,
            ));
        }
        let is_open = open_slot.is_some();
        let (workspace, shown): (Option<AnyElement>, Option<Shown>) = if is_open {
            let data = workspace::Data::read(state);
            self.sync_link_handles(&data, cx);
            let workspace_state = State {
                panes: Self::panes(window),
                nav_open: self.nav_open,
                nav_cursor: self.nav_cursor,
                nav_focused: self.nav_focus.is_focused(window),
                list_cursor: self.list_cursor,
                list_focused: self.list_focus.is_focused(window),
                search: &self.search,
                inputs: &self.inputs,
                checklist: &self.checklist,
                sheet_width: workspace::sheet_width(
                    f32::from(window.viewport_size().width),
                    Self::panes(window),
                ),
                summary_open: self.summary_open && !data.summary.is_empty(),
            };
            // A bar button that disabled itself under the focus hands it to
            // the sheet's heading, so focus is never left on a dead control.
            if let Some(save) = &data.save {
                let lost = (save.save_disabled() && self.save_focus.is_focused(window))
                    || (save.discard_disabled() && self.discard_focus.is_focused(window));
                if lost && self.pending_hint.is_none() {
                    self.pending_hint = Some(FocusHint::SheetHeading);
                }
            }
            // A control of the Linked objects section, or a jump link, that
            // vanished under the focus hands it to the sheet's heading too.
            if self.pending_hint.is_none() && self.link_focus_lost(&data, window, cx) {
                self.pending_hint = Some(FocusHint::SheetHeading);
            }
            // The summary is done with when nothing is left in it.
            if data.summary.is_empty() {
                self.summary_open = false;
            }
            // The cursor rests on the current row while the list is not
            // focused.
            if !workspace_state.nav_focused {
                self.nav_cursor = data.current_nav.unwrap_or(0);
            }
            if !workspace_state.list_focused {
                self.list_cursor = data.list.as_ref().and_then(|l| l.current).unwrap_or(0);
            }
            let handles = Handles {
                nav: &self.nav_focus,
                list: &self.list_focus,
                list_heading: &self.list_heading_focus,
                sheet: &self.sheet_focus,
                summary: &self.summary_focus,
                save: &self.save_focus,
                discard: &self.discard_focus,
                add_link: &self.add_link_focus,
                fields_heading: &self.fields_heading_focus,
                jumps: &self.jump_focus,
                scroll: &self.sheet_scroll,
                anchors: &self.anchors,
            };
            let (element, shown) =
                workspace::workspace(&entity, &data, &workspace_state, &handles, cx);
            self.apply_link_hint(&data, window, cx);
            (Some(element), Some(shown))
        } else if skeleton_wanted {
            (
                (self.skeleton == Skeleton::Shown).then(|| skeleton().into_any_element()),
                None,
            )
        } else {
            (
                Some(empty::empty_state(&model, snapshot, failed).into_any_element()),
                None,
            )
        };
        self.shown = shown.unwrap_or_default();
        self.sync_search(window, cx);
        self.apply_pane_hint(window, cx);
        self.link_picker_focus = self.checklist.picker_has_focus(window, cx);

        self.track_skeleton(skeleton_wanted, cx);

        let root = v_flex()
            .id("db-root")
            .track_focus(&self.focus)
            .size_full()
            .px(px(SPACE_5))
            .py(px(SPACE_4))
            .bg(p.bg)
            .text_color(p.text)
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                cx.listener(|this, _, _, cx| this.go_back(cx)),
            )
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Forward),
                cx.listener(|this, _, _, cx| this.go_forward(cx)),
            );
        if is_open {
            // The session part scrolls inside its own share; the panes below
            // take the rest and scroll on their own.
            root.child(
                div()
                    .id("db-body")
                    .flex_none()
                    .max_h(relative(0.4))
                    .overflow_y_scroll()
                    .track_scroll(&self.body_scroll)
                    .pb(px(SPACE_3))
                    .child(body),
            )
            .children(workspace)
        } else {
            root.child(
                div()
                    .id("db-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.body_scroll)
                    .child(
                        v_flex()
                            .min_h_full()
                            .gap(px(SPACE_3))
                            .child(body.flex_none())
                            .children(workspace),
                    ),
            )
        }
    }
}
