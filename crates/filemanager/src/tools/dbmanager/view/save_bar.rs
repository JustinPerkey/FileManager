//! The save bar: the last item of the sheet pane, outside its scrolling
//! region. The count of unsaved changes (or why Save does nothing), Discard
//! changes and Save.

use fm_dbmanager::config::RelationMode;
use gpui::prelude::*;
use gpui::{px, Entity, FocusHandle, Role};
use gpui_component::h_flex;

use super::values::Body;
use super::DbmanagerView;
use crate::tools::dbmanager::model::{DbmanagerModel, Place};
use crate::tools::dbmanager::text;
use fm_ui::probe::Tag as _;
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{SPACE_2, SPACE_3, SPACE_4, SPACE_5};
use fm_ui::widgets::text::{body, muted};
use fm_ui::widgets::{button, tabular};

/// What the bar shows, read from the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveBarData {
    /// Changed fields plus staged link changes.
    pub count: usize,
    /// A save runs.
    pub saving: bool,
    /// Why Save does nothing now (a conflict, a save running, ...).
    pub blocked: Option<&'static str>,
    /// The bar of a new object: Cancel and Create.
    pub new: bool,
}

impl SaveBarData {
    /// The bar of the open draft; `None` when nothing on the sheet is
    /// editable (no draft).
    #[cfg(test)]
    #[must_use]
    pub fn read(model: &DbmanagerModel) -> Option<Self> {
        Self::read_with(model, super::values::read_body(model).as_ref())
    }

    /// As [`Self::read`], over the sheet `body` the caller already read. An
    /// existing object whose fields all lack an editor and whose
    /// many-to-many relations are all read-only has nothing to save: no bar.
    /// The create form keeps its bar: Create is the only way to save it.
    #[must_use]
    pub fn read_with(model: &DbmanagerModel, body: Option<&Body>) -> Option<Self> {
        let new = model.draft()?.is_new();
        if !new && body.is_some_and(|b| !b.fields.iter().any(|f| f.editor.is_some())) {
            let links_editable = match model.place() {
                Place::Object { table, .. } => model.table_view(table).is_some_and(|t| {
                    t.many_to_many
                        .iter()
                        .any(|m| m.mode != RelationMode::ReadOnly)
                }),
                _ => false,
            };
            if !links_editable {
                return None;
            }
        }
        Some(Self {
            new,
            count: model.dirty_count(),
            saving: model.saving(),
            blocked: model.save_blocked_reason(),
        })
    }

    /// The status line: the blocked reason, else the count.
    #[must_use]
    pub fn status(&self) -> String {
        match (self.blocked, self.count) {
            (Some(reason), _) => reason.to_owned(),
            (None, _) if self.new => text::NOT_SAVED_YET.to_owned(),
            (None, 0) => text::NO_UNSAVED_CHANGES.to_owned(),
            (None, n) => text::unsaved_count(n),
        }
    }

    fn clean(&self) -> bool {
        self.count == 0
    }

    /// Save does nothing: clean, or blocked by something other than the save
    /// itself (which shows as busy).
    #[must_use]
    pub fn save_disabled(&self) -> bool {
        (self.clean() && !self.new) || (self.blocked.is_some() && !self.saving)
    }

    /// Discard changes does nothing: clean, or a save runs.
    #[must_use]
    pub fn discard_disabled(&self) -> bool {
        (self.clean() && !self.new) || self.saving
    }
}

/// The bar: status at the left, Discard changes and Save at the right.
pub fn save_bar(
    entity: &Entity<DbmanagerView>,
    data: &SaveBarData,
    save_focus: &FocusHandle,
    discard_focus: &FocusHandle,
    cx: &gpui::App,
) -> impl IntoElement {
    let p = *palette(cx);
    let status = data.status();
    let status_text = if data.blocked.is_some() {
        muted(status.clone()).into_any_element()
    } else {
        tabular(body(status.clone())).into_any_element()
    };
    let discard = {
        let entity = entity.clone();
        let (id, label) = if data.new {
            ("db-cancel-new", fm_ui::text::CANCEL)
        } else {
            ("db-discard", text::DISCARD_CHANGES)
        };
        let new = data.new;
        button(id, label)
            .disabled(data.discard_disabled())
            .track_focus(discard_focus)
            .on_click(move |_, _, cx| {
                entity.update(cx, |v, cx| {
                    v.model.update(cx, |m, cx| {
                        if new {
                            m.cancel_new(cx);
                        } else {
                            m.discard(cx);
                        }
                    });
                });
            })
            .debug_selector(id)
            .tag(id)
    };
    let save = {
        let entity = entity.clone();
        let (id, label, busy_label) = if data.new {
            ("db-create", text::CREATE, text::CREATING)
        } else {
            ("db-save", text::SAVE, text::SAVING)
        };
        button(id, if data.saving { busy_label } else { label })
            .primary()
            .busy(data.saving)
            .disabled(data.save_disabled())
            .track_focus(save_focus)
            .shortcut(fm_ui::text::key_hint(text::SAVE_KEYS))
            .on_click(move |_, _, cx| {
                entity.update(cx, |v, cx| v.model.update(cx, DbmanagerModel::save));
            })
            .debug_selector(id)
            .tag(id)
    };
    h_flex()
        .id("db-save-bar")
        .role(Role::Group)
        .w_full()
        .flex_none()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(SPACE_4))
        .gap_y(px(SPACE_2))
        .px(px(SPACE_5))
        .py(px(SPACE_3))
        .bg(p.surface)
        .border_t_1()
        .border_color(p.border)
        .child(
            gpui::div()
                .id("db-save-status")
                .role(Role::Status)
                .aria_label(status)
                .child(status_text)
                .debug_selector(|| "db-save-status".to_string())
                .tag("db-save-status"),
        )
        .child(h_flex().gap(px(SPACE_2)).child(discard).child(save))
        .debug_selector(|| "db-save-bar".to_string())
        .tag("db-save-bar")
}
