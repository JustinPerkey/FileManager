//! Delete: the sheet header's **Delete…** button, the Delete key on a list
//! item and the confirmation dialog the model drives (the impact preview, the
//! blocked form with only Close, impact changed, config changed, busy).
//!
//! The dialog opens and closes from the model observer ([`sync_dialog`]),
//! never inside `render`.

use std::rc::Rc;

use fm_dbmanager::session::{ImpactGroup, OnDeleteAction};
use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Context, FocusHandle, FontWeight, Window};
use gpui_component::v_flex;

use super::{DbmanagerView, FocusHint};
use crate::tools::dbmanager::model::{
    DbmanagerModel, DeleteDialog, DeleteDialogNotice, DeleteState, Notice, Place,
};
use crate::tools::dbmanager::text;
use fm_ui::probe::Tag as _;
use fm_ui::theme::tokens::{FONT_SIZE_MD, REM, SPACE_1, SPACE_2, SPACE_3};
use fm_ui::widgets::text::{body, small_muted};
use fm_ui::widgets::{
    button, sync_confirm, Banner, ConfirmButton, ConfirmSpec, ConfirmVariant, IconName, Tone,
};

/// The dialog's key (one dialog per tool and purpose).
pub const KEY: &str = "db-delete";

/// The view's memory of the delete: whether the last change was the running
/// delete, so the focus hint of its ending can be steered.
pub struct Tracker {
    was_deleting: bool,
    /// The last dialog state shown, kept through a re-check so the dialog
    /// stays open (busy) while the impact is read again.
    last: Option<DeleteState>,
    /// The in-dialog notice (focus hint `DeleteNotice` with a dialog open).
    pub(super) notice_focus: FocusHandle,
}

impl Tracker {
    pub fn new(cx: &mut App) -> Self {
        Self {
            was_deleting: false,
            last: None,
            notice_focus: cx.focus_handle(),
        }
    }
}

/// What the sheet header's button needs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeaderState {
    /// The open object exists and its table allows deleting.
    pub show: bool,
    /// The impact is being read.
    pub checking: bool,
    /// A save or delete runs: the button waits.
    pub disabled: bool,
    /// Why the button waits (for its tooltip); `None` when it does not.
    pub reason: Option<&'static str>,
}

impl HeaderState {
    pub fn read(model: &DbmanagerModel) -> Self {
        let show = match model.place() {
            Place::Object { table, .. } => {
                model.can_delete(table)
                    && matches!(
                        model.object(),
                        Some(crate::tools::dbmanager::model::ObjectLoad::Loaded(_))
                    )
            }
            _ => false,
        };
        let checking = matches!(model.delete_state(), Some(DeleteState::Checking { .. }));
        let reason = if checking {
            Some(text::DELETE_CHECKING)
        } else if model.saving() {
            Some(text::REASON_SAVING)
        } else if model.delete_state().is_some() {
            Some(text::REASON_DELETE)
        } else {
            None
        };
        Self {
            show,
            checking,
            disabled: reason.is_some(),
            reason,
        }
    }
}

/// **Delete…** for the sheet header; `None` when the object cannot be
/// deleted.
pub fn header_button(view: &gpui::Entity<DbmanagerView>, state: HeaderState) -> Option<AnyElement> {
    if !state.show {
        return None;
    }
    let view = view.clone();
    let label = if state.checking {
        text::DELETE_CHECKING
    } else {
        text::DELETE_ELLIPSIS
    };
    Some(
        button("db-delete-open", label)
            .danger()
            .icon(IconName::Trash)
            .busy(state.checking)
            .disabled(state.disabled && !state.checking)
            .tooltip(text::DELETE_TOOLTIP)
            .reason(state.reason)
            .debug_selector("db-delete")
            .on_click(move |_, _, cx| {
                view.update(cx, |v, cx| {
                    v.model.update(cx, DbmanagerModel::request_delete);
                });
            })
            .tag("db-delete")
            .into_any_element(),
    )
}

impl DbmanagerView {
    /// The Delete key on the object list: asks to delete the row under the
    /// cursor, when its table allows deleting.
    pub(super) fn delete_focused(&mut self, cx: &mut Context<Self>) {
        let Some(table) = self.current_table(cx) else {
            return;
        };
        let model = self.model.read(cx);
        if !model.can_delete(&table) {
            return;
        }
        let Some(item) = model
            .list_state(&table)
            .and_then(|l| l.page.as_ref())
            .and_then(|p| p.items.get(self.list_cursor))
            .map(|i| (i.key.clone(), i.label.clone()))
        else {
            return;
        };
        self.model
            .update(cx, |m, cx| m.request_delete_of(&table, item.0, &item.1, cx));
    }
}

/// Follows the model's delete state: opens, updates or closes the dialog.
/// Cheap to call on every change.
pub fn sync_dialog(view: &mut DbmanagerView, window: &mut Window, cx: &mut Context<DbmanagerView>) {
    let state = view.model.read(cx).delete_state().cloned();
    let (confirm, cancel) = (view.model.downgrade(), view.model.downgrade());
    match &state {
        Some(
            s @ (DeleteState::Confirm(_) | DeleteState::Blocked(_) | DeleteState::Deleting(_)),
        ) => {
            view.delete.last = Some(s.clone());
        }
        Some(DeleteState::Checking { .. }) => {}
        None => view.delete.last = None,
    }
    let notice_focus = view.delete.notice_focus.clone();
    let spec = state.as_ref().and_then(|s| {
        spec(
            s,
            view.delete.last.as_ref(),
            &notice_focus,
            view.model.read(cx),
        )
    });
    sync_confirm(
        window,
        cx,
        KEY,
        spec,
        move |_: &mut Window, cx: &mut App| {
            confirm.update(cx, DbmanagerModel::confirm_delete).ok();
        },
        move |_: &mut Window, cx: &mut App| {
            cancel.update(cx, DbmanagerModel::cancel_delete).ok();
        },
    );
    let deleting = matches!(state, Some(DeleteState::Deleting(_)));
    let ended = view.delete.was_deleting && !deleting;
    view.delete.was_deleting = deleting;
    if ended {
        // The model hints `DeleteNotice` when a delete ends. A dialog still
        // open keeps focus itself; otherwise focus goes to the list after
        // a success and to the sheet after a conflict. The hint reaches
        // `pending_hint` in the next draw, so steer it after that.
        steer_hint(window, cx.entity(), state.is_some(), 3);
    }
}

/// Turns the `DeleteNotice` hint the view parked into the focus move it
/// stands for. The hint is parked by a draw, so wait for it for a few frames.
fn steer_hint(
    window: &mut Window,
    view: gpui::Entity<DbmanagerView>,
    dialog_open: bool,
    frames: u8,
) {
    window.on_next_frame(move |window, cx| {
        let parked = view.read(cx).pending_hint == Some(FocusHint::DeleteNotice);
        if !parked {
            if frames > 1 {
                steer_hint(window, view, dialog_open, frames - 1);
            }
            return;
        }
        view.update(cx, |v, cx| {
            let deleted = matches!(v.model.read(cx).notice(), Some(Notice::Deleted { .. }));
            if dialog_open {
                // The dialog stays: its notice (when it has one) takes focus.
                v.pending_hint = None;
                let has_notice = matches!(
                    v.model.read(cx).delete_state(),
                    Some(DeleteState::Confirm(d)) if d.notice.is_some()
                );
                if has_notice {
                    v.delete.notice_focus.focus(window, cx);
                }
            } else {
                v.pending_hint = Some(if deleted {
                    FocusHint::ListHeading
                } else {
                    FocusHint::SheetHeading
                });
            }
            cx.notify();
        });
    });
}

/// What the dialog shows for `state`; `None` while checking.
pub(super) fn spec(
    state: &DeleteState,
    last: Option<&DeleteState>,
    notice_focus: &FocusHandle,
    model: &DbmanagerModel,
) -> Option<ConfirmSpec> {
    let (dialog, blocked, busy) = match state {
        // A re-check inside an open dialog keeps it, busy; a first check has
        // no dialog yet.
        DeleteState::Checking { .. } => match last {
            Some(DeleteState::Confirm(d) | DeleteState::Deleting(d)) => (d, false, true),
            _ => return None,
        },
        DeleteState::Confirm(d) => (d, false, false),
        DeleteState::Blocked(d) => (d, true, false),
        DeleteState::Deleting(d) => (d, false, true),
    };
    let table = model
        .table_view(&dialog.table)
        .map_or_else(|| dialog.table.clone(), |t| t.display_name.clone());
    let spec = if blocked {
        let description = if dialog.generic_block() {
            text::DELETE_BLOCKED_GENERIC
        } else {
            text::DELETE_BLOCKED_DESCRIPTION
        };
        ConfirmSpec::new(text::delete_blocked_title(&dialog.label), description, None)
            .cancel_label(text::DELETE_CLOSE)
            .cancel_tooltip(text::DELETE_CLOSE_TOOLTIP)
    } else {
        let other: u64 = dialog.impact.groups.iter().map(|g| g.count).sum();
        let description = match model
            .snapshot()
            .and_then(|s| s.backup_path.as_ref())
            .and_then(|p| p.file_name())
        {
            Some(file) => {
                text::delete_description_backup_exists(&table, other, &file.to_string_lossy())
            }
            None => text::delete_description(&table, other),
        };
        ConfirmSpec::new(
            text::delete_title(&dialog.label),
            description,
            Some(ConfirmButton {
                label: text::DELETE.into(),
                variant: ConfirmVariant::Danger,
                icon: Some(IconName::Trash),
            }),
        )
        .confirm_tooltip(text::DELETE_CONFIRM_TOOLTIP)
        .cancel_tooltip(text::DELETE_CANCEL_TOOLTIP)
    };
    let dialog = dialog.clone();
    let notice_focus = notice_focus.clone();
    Some(
        spec.wide()
            .busy(busy)
            .extra(Rc::new(move |_: &mut Window, _: &mut App| {
                extra(&dialog, blocked, &notice_focus)
            })),
    )
}

/// The scrolling region: the notice, the dirty-draft line, the groups and
/// the triggers line.
fn extra(dialog: &DeleteDialog, blocked: bool, notice_focus: &FocusHandle) -> AnyElement {
    let mut column = v_flex().w_full().gap(px(SPACE_3));
    if let Some(notice) = dialog.notice {
        column = column.child(notice_banner(notice, notice_focus));
    }
    if dialog.discards_draft && !blocked {
        column = column.child(
            div()
                .child(body(text::DELETE_DISCARDS_DRAFT))
                .debug_selector(|| "db-delete-draft".to_string()),
        );
    }
    if blocked {
        let blocking = dialog.blocking_groups();
        if !blocking.is_empty() {
            column = column.child(groups(&blocking, "db-delete-blocking"));
        }
        let others = dialog.other_groups();
        if !others.is_empty() {
            column = column
                .child(body(text::IF_IT_COULD_BE_DELETED))
                .child(groups(&others, "db-delete-groups"));
        }
    } else if dialog.impact.groups.is_empty() {
        column = column.child(
            div()
                .child(body(text::NOTHING_REFERENCES_IT))
                .debug_selector(|| "db-delete-nothing".to_string()),
        );
    } else {
        let all: Vec<&ImpactGroup> = dialog.impact.groups.iter().collect();
        column = column.child(groups(&all, "db-delete-groups"));
    }
    if dialog.impact.has_triggers {
        column = column.child(
            div()
                .child(Banner::new(Tone::Warn, text::TRIGGERS_WARNING).id("db-delete-triggers"))
                .debug_selector(|| "db-delete-triggers".to_string()),
        );
    }
    column.into_any_element()
}

fn notice_banner(notice: DeleteDialogNotice, focus: &FocusHandle) -> impl IntoElement {
    div()
        .id("db-delete-notice-focus")
        .track_focus(focus)
        .child(Banner::new(Tone::Warn, notice.copy()).id("db-delete-notice-banner"))
        .debug_selector(|| "db-delete-notice".to_string())
        .tag("db-delete-notice")
}

/// The headings a group can sit under, in the order they show.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Heading {
    Blocking,
    Deleted,
    Links,
    Cleared,
    Reset,
    Hidden,
}

impl Heading {
    const ALL: [Self; 6] = [
        Self::Blocking,
        Self::Deleted,
        Self::Links,
        Self::Cleared,
        Self::Reset,
        Self::Hidden,
    ];

    fn of(group: &ImpactGroup) -> Self {
        if group.blocks {
            Self::Blocking
        } else if group.hidden {
            Self::Hidden
        } else if group.links {
            Self::Links
        } else {
            match group.action {
                OnDeleteAction::SetNull => Self::Cleared,
                OnDeleteAction::SetDefault => Self::Reset,
                _ => Self::Deleted,
            }
        }
    }

    /// The selector suffix of the heading's element.
    fn key(self) -> &'static str {
        match self {
            Self::Blocking => "blocking",
            Self::Deleted => "deleted",
            Self::Links => "links",
            Self::Cleared => "cleared",
            Self::Reset => "reset",
            Self::Hidden => "hidden",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Blocking => text::BLOCKING_DELETE,
            Self::Deleted => text::ALSO_DELETED,
            Self::Links => text::LINKS_REMOVED,
            Self::Cleared => text::REFERENCE_CLEARED,
            Self::Reset => text::REFERENCE_RESET,
            Self::Hidden => text::NOT_SHOWN_IN_TOOL,
        }
    }
}

/// `groups` under their headings; a heading and each line are their own
/// elements. `name` is the debug selector of the whole list.
fn groups(groups: &[&ImpactGroup], name: &'static str) -> impl IntoElement {
    let mut column = v_flex().w_full().gap(px(SPACE_3));
    for heading in Heading::ALL {
        let members: Vec<&&ImpactGroup> = groups
            .iter()
            .filter(|g| Heading::of(g) == heading)
            .collect();
        if members.is_empty() {
            continue;
        }
        let mut section = v_flex().w_full().gap(px(SPACE_1));
        section = section.child(
            div()
                .text_size(px(FONT_SIZE_MD * REM))
                .font_weight(FontWeight::SEMIBOLD)
                .child(heading.title())
                .debug_selector(move || format!("db-delete-heading-{}", heading.key())),
        );
        for g in members {
            let mut line = v_flex()
                .w_full()
                .gap(px(SPACE_1 / 2.0))
                .child(body(text::impact_line(g)));
            if g.link_data {
                line = line.child(small_muted(text::LINKS_DATA_LOST));
            }
            if let Some(through) = through_line(g) {
                line = line.child(small_muted(through));
            }
            section = section.child(line);
        }
        column = column.child(section);
    }
    div()
        .gap(px(SPACE_2))
        .child(column)
        .debug_selector(move || name.to_string())
}

/// The note on a group reached through other objects: a blocking group's
/// route is listed below it (in the second list), another's above it.
fn through_line(group: &ImpactGroup) -> Option<&'static str> {
    (group.depth > 1).then_some(if group.blocks {
        text::THROUGH_BELOW
    } else {
        text::THROUGH_ABOVE
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(action: OnDeleteAction, blocks: bool) -> ImpactGroup {
        ImpactGroup {
            table: "book".into(),
            table_display_name: "Books".into(),
            hidden: false,
            via: "publisher".into(),
            action,
            count: 2,
            depth: 1,
            truncated: false,
            sample: Vec::new(),
            links: false,
            link_data: false,
            blocks,
        }
    }

    #[test]
    fn heading_of_blocking_group() {
        let mut hidden = group(OnDeleteAction::Cascade, true);
        hidden.hidden = true;
        let mut links = group(OnDeleteAction::Cascade, true);
        links.links = true;
        for g in [
            group(OnDeleteAction::Restrict, true),
            group(OnDeleteAction::NoAction, true),
            hidden,
            links,
        ] {
            assert!(Heading::of(&g) == Heading::Blocking);
            assert_eq!(Heading::of(&g).title(), text::BLOCKING_DELETE);
        }
        assert!(Heading::of(&group(OnDeleteAction::Restrict, false)) == Heading::Deleted);
    }

    #[test]
    fn deep_blocking_group_points_below() {
        let mut blocking = group(OnDeleteAction::Restrict, true);
        blocking.depth = 2;
        assert_eq!(through_line(&blocking), Some(text::THROUGH_BELOW));
        let mut other = group(OnDeleteAction::Cascade, false);
        other.depth = 2;
        assert_eq!(through_line(&other), Some(text::THROUGH_ABOVE));
        assert_eq!(through_line(&group(OnDeleteAction::Restrict, true)), None);
    }
}
