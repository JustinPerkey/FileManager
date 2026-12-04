//! The save bar: the last item of the sheet pane, outside its scrolling
//! region. The count of unsaved changes (or why Save does nothing), Discard
//! changes and Save.

use std::collections::HashMap;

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
use fm_ui::theme::tokens::{SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5};
use fm_ui::widgets::text::{body, muted};
use fm_ui::widgets::{button, tabular};

/// A place on the sheet that can hold changes: where a jump link goes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SectionKey {
    /// The Fields section.
    Fields,
    /// A many-to-many relation's group (the full relation name).
    Relation(String),
}

impl SectionKey {
    /// The jump link's id, debug selector and probe tag.
    #[must_use]
    pub fn jump_id(&self) -> String {
        match self {
            Self::Fields => "db-save-jump-fields".to_owned(),
            Self::Relation(relation) => format!("db-save-jump-m2m-{relation}"),
        }
    }
}

/// One place with unsaved changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavePart {
    pub section: SectionKey,
    /// "Fields", or the relation's heading.
    pub name: String,
    pub count: usize,
}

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
    /// The places with changes, in sheet order (empty on the create form).
    pub parts: Vec<SavePart>,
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
            parts: if new { Vec::new() } else { parts(model, body) },
        })
    }

    /// The bar shows the count with a jump link per place: an existing
    /// object, changes, nothing blocking.
    #[must_use]
    pub fn shows_jump_links(&self) -> bool {
        !self.new && self.blocked.is_none() && !self.clean() && !self.parts.is_empty()
    }

    /// The status line: the blocked reason, else the count.
    #[must_use]
    pub fn status(&self) -> String {
        match (self.blocked, self.count) {
            (Some(reason), _) => reason.to_owned(),
            (None, _) if self.new => text::NOT_SAVED_YET.to_owned(),
            (None, 0) => text::NO_UNSAVED_CHANGES.to_owned(),
            (None, n) if self.shows_jump_links() => text::unsaved_summary(
                n,
                &self
                    .parts
                    .iter()
                    .map(|p| (p.name.clone(), p.count))
                    .collect::<Vec<_>>(),
            ),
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

    /// Why Save does nothing, for its tooltip: clean, else the bar's blocked
    /// reason (which is `REASON_SAVING` while a save runs, as the button is
    /// busy then). `None` when it can run.
    #[must_use]
    pub fn save_reason(&self) -> Option<&'static str> {
        if self.clean() && !self.new {
            Some(text::NO_UNSAVED_CHANGES)
        } else {
            self.blocked
        }
    }

    /// Discard changes does nothing: clean, or a save runs.
    #[must_use]
    pub fn discard_disabled(&self) -> bool {
        (self.clean() && !self.new) || self.saving
    }
}

/// The places with changes: the Fields section, then each many-to-many
/// relation of the shown table, keeping the non-zero ones.
fn parts(model: &DbmanagerModel, body: Option<&Body>) -> Vec<SavePart> {
    let fields = body.map_or(0, |b| {
        b.fields
            .iter()
            .filter(|f| f.editor.as_ref().is_some_and(|e| e.changed))
            .count()
    });
    let mut parts = vec![SavePart {
        section: SectionKey::Fields,
        name: text::FIELDS_HEADING.to_owned(),
        count: fields,
    }];
    if let Place::Object { table, .. } = model.place() {
        if let Some(view) = model.table_view(table) {
            for m in &view.many_to_many {
                let c = model.link_counts(&m.relation);
                parts.push(SavePart {
                    section: SectionKey::Relation(m.relation.clone()),
                    name: m.heading.clone(),
                    count: c.to_add + c.to_remove + c.to_update,
                });
            }
        }
    }
    parts.retain(|p| p.count > 0);
    parts
}

/// A jump link: the part's place and count, quiet, shrinking to the bar.
fn jump_link(
    entity: &Entity<DbmanagerView>,
    part: &SavePart,
    handle: Option<&FocusHandle>,
) -> impl IntoElement {
    let id = part.section.jump_id();
    let key = part.section.clone();
    let entity = entity.clone();
    button(
        gpui::SharedString::from(id.clone()),
        text::section_changes(&part.name, part.count),
    )
    .quiet()
    .shrink()
    .tooltip(text::go_to_section_tooltip(&part.name, part.count))
    .when_some(handle, fm_ui::widgets::FmButton::track_focus)
    .on_click(move |_, window, cx| {
        let key = key.clone();
        entity.update(cx, |v, cx| v.jump_to_section(&key, window, cx));
    })
    .debug_selector(id.clone())
    .tag(id)
}

/// Discard changes (Cancel on the create form).
fn discard_button(
    entity: &Entity<DbmanagerView>,
    data: &SaveBarData,
    discard_focus: &FocusHandle,
) -> impl IntoElement {
    let entity = entity.clone();
    let (id, label) = if data.new {
        ("db-cancel-new", fm_ui::text::CANCEL)
    } else {
        ("db-discard", text::DISCARD_CHANGES)
    };
    let new = data.new;
    let what = if new {
        text::CANCEL_NEW_TOOLTIP
    } else {
        text::DISCARD_TOOLTIP
    };
    let reason = if data.saving {
        Some(text::REASON_SAVING)
    } else {
        (!new).then_some(text::NO_UNSAVED_CHANGES)
    };
    button(id, label)
        .disabled(data.discard_disabled())
        .tooltip(what)
        .reason(reason)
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
}

/// Save (Create on the create form).
fn save_button(
    entity: &Entity<DbmanagerView>,
    data: &SaveBarData,
    save_focus: &FocusHandle,
) -> impl IntoElement {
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
        .tooltip(if data.new {
            text::CREATE_TOOLTIP
        } else {
            text::SAVE_TOOLTIP
        })
        .reason(data.save_reason())
        .shortcut(fm_ui::text::key_hint(text::SAVE_KEYS))
        .on_click(move |_, _, cx| {
            entity.update(cx, |v, cx| v.model.update(cx, DbmanagerModel::save));
        })
        .debug_selector(id)
        .tag(id)
}

/// The bar: status at the left, Discard changes and Save at the right.
pub fn save_bar(
    entity: &Entity<DbmanagerView>,
    data: &SaveBarData,
    save_focus: &FocusHandle,
    discard_focus: &FocusHandle,
    jumps: &HashMap<SectionKey, FocusHandle>,
    cx: &gpui::App,
) -> impl IntoElement {
    let p = *palette(cx);
    let status = data.status();
    let status_text = if data.blocked.is_some() {
        muted(status.clone()).into_any_element()
    } else if data.shows_jump_links() {
        h_flex()
            .flex_wrap()
            .items_center()
            .gap(px(SPACE_1))
            .min_w_0()
            .child(tabular(body(text::unsaved_count(data.count))))
            .children(data.parts.iter().flat_map(|part| {
                [
                    muted(text::SAVE_BAR_SEPARATOR).into_any_element(),
                    jump_link(entity, part, jumps.get(&part.section)).into_any_element(),
                ]
            }))
            .into_any_element()
    } else {
        tabular(body(status.clone())).into_any_element()
    };
    let discard = discard_button(entity, data, discard_focus);
    let save = save_button(entity, data, save_focus);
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
                .min_w_0()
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
