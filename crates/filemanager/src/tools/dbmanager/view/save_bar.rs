//! The save bar: the last item of the sheet pane, outside its scrolling
//! region. The count of unsaved changes (or why Save does nothing), Discard
//! changes and Save.

use gpui::prelude::*;
use gpui::{px, Entity, FocusHandle, Role};
use gpui_component::h_flex;

use super::DbmanagerView;
use crate::tools::dbmanager::model::DbmanagerModel;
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
}

impl SaveBarData {
    /// The bar of the open draft; `None` when nothing on the sheet is
    /// editable (no draft).
    #[must_use]
    pub fn read(model: &DbmanagerModel) -> Option<Self> {
        model.draft()?;
        Some(Self {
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
        self.clean() || (self.blocked.is_some() && !self.saving)
    }

    /// Discard changes does nothing: clean, or a save runs.
    #[must_use]
    pub fn discard_disabled(&self) -> bool {
        self.clean() || self.saving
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
        button("db-discard", text::DISCARD_CHANGES)
            .disabled(data.discard_disabled())
            .track_focus(discard_focus)
            .on_click(move |_, _, cx| {
                entity.update(cx, |v, cx| v.model.update(cx, DbmanagerModel::discard));
            })
            .debug_selector("db-discard")
            .tag("db-discard")
    };
    let save = {
        let entity = entity.clone();
        button(
            "db-save",
            if data.saving {
                text::SAVING
            } else {
                text::SAVE
            },
        )
        .primary()
        .busy(data.saving)
        .disabled(data.save_disabled())
        .track_focus(save_focus)
        .shortcut(fm_ui::text::key_hint(text::SAVE_KEYS))
        .on_click(move |_, _, cx| {
            entity.update(cx, |v, cx| v.model.update(cx, DbmanagerModel::save));
        })
        .debug_selector("db-save")
        .tag("db-save")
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
