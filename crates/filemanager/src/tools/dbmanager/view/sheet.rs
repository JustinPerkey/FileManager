//! The sheet pane's shell: the location bar and what is below it (nothing
//! chosen, loading, gone). A loaded object's fields are a later task's.

use gpui::prelude::*;
use gpui::{div, px, Entity, Role};
use gpui_component::v_flex;

use super::conflict::conflict_panel;
use super::error_summary::error_summary;
use super::field_row::{field_row, TWO_COLUMNS_FROM};
use super::linked_objects::linked_objects;
use super::location_bar::location_bar;
use super::save_bar::save_bar;
use super::save_bar::SectionKey;
use super::section::{section, SectionOpts};
use super::sheet_header::{closed_header, sheet_header};
use super::units::Units as _;
use super::workspace::{Data, Handles, SheetKind, State};
use super::DbmanagerView;
use crate::tools::dbmanager::model::DbmanagerModel;
use crate::tools::dbmanager::text;
use fm_ui::probe::Tag as _;
use fm_ui::theme::tokens::{SPACE_2, SPACE_3, SPACE_4, SPACE_5};
use fm_ui::widgets::text::muted;
use fm_ui::widgets::{button, skeleton_bar, Banner, Tone};

const SKELETON_FIELDS: usize = 4;

/// The open object's body is loaded and nothing under it is loading or
/// saving: no save or request runs, no
/// open linked list, open checklist page or open referenced-by list is
/// waiting for a read.
pub(super) fn settled(data: &Data) -> bool {
    data.sheet == SheetKind::Loaded
        && !data.saving
        && !data.busy
        && !data
            .linked
            .groups
            .iter()
            .any(|g| g.list.open && g.list.loading)
        && !data.linked.groups.iter().any(|g| {
            g.editing
                && data
                    .checklists
                    .iter()
                    .any(|c| c.relation == g.relation && c.loading)
        })
        && !data
            .body
            .as_ref()
            .is_some_and(|b| b.refs.iter().any(|r| r.open && r.loading))
}

/// The Fields section: a rule, the heading and, on an existing object with
/// changed fields, the "n edited" chip.
fn fields_section(
    entity: &Entity<DbmanagerView>,
    body: &super::values::Body,
    state: &State,
    data: &Data,
    handles: &Handles,
    cx: &gpui::App,
) -> impl IntoElement {
    let new = data.sheet == SheetKind::New;
    let two = state.sheet_width >= TWO_COLUMNS_FROM;
    let changed = body
        .fields
        .iter()
        .filter(|f| f.editor.as_ref().is_some_and(|e| e.changed))
        .count();
    section(
        "fields",
        text::FIELDS_HEADING,
        SectionOpts {
            chip: (!new && changed > 0).then(|| text::edited_count(changed)),
            heading_focus: Some(handles.fields_heading),
            anchor: handles.anchors.get(&SectionKey::Fields).cloned(),
            ..SectionOpts::default()
        },
        v_flex()
            .units()
            .w_full()
            .gap(px(SPACE_2))
            .children(
                body.fields
                    .iter()
                    .map(|f| field_row(entity, f, state.inputs, two, data.saving, new, cx)),
            )
            .debug_selector(|| "db-sheet-fields".to_string()),
        cx,
    )
    // 24 px above the rule: the body's gap is 16.
    .mt(px(SPACE_5 - SPACE_4))
}

/// The save bar, when the sheet shows an object with a draft. It sits below
/// the sheet's scrolling region.
pub fn bar(
    entity: &Entity<DbmanagerView>,
    data: &Data,
    handles: &Handles,
    cx: &gpui::App,
) -> Option<impl IntoElement> {
    if !matches!(data.sheet, SheetKind::Loaded | SheetKind::New) {
        return None;
    }
    data.save.as_ref().map(|save| {
        save_bar(
            entity,
            save,
            handles.save,
            handles.discard,
            handles.jumps,
            cx,
        )
    })
}

/// The sheet pane's content.
#[expect(clippy::too_many_lines, reason = "one match over the sheet's states")]
pub fn sheet(
    entity: &Entity<DbmanagerView>,
    data: &Data,
    state: &State,
    handles: &Handles,
    cx: &gpui::App,
) -> impl IntoElement {
    let heading = handles.sheet;
    let body = match data.sheet {
        SheetKind::None => {
            let sentence = if data.can_create {
                text::CHOOSE_OBJECT_OR_NEW
            } else {
                text::CHOOSE_OBJECT
            };
            Some(
                div()
                    .child(muted(sentence))
                    .debug_selector(|| "db-sheet-choose".to_string())
                    .into_any_element(),
            )
        }
        SheetKind::Loading => Some(
            v_flex()
                .id("db-sheet-loading")
                .role(Role::Status)
                .aria_label(text::LOADING)
                .w_full()
                .gap(px(SPACE_3))
                .children((0..SKELETON_FIELDS).map(|_| {
                    v_flex()
                        .w_full()
                        .gap(px(SPACE_2))
                        .child(div().w_full().child(skeleton_bar(0.25, false)))
                        .child(div().w_full().child(skeleton_bar(0.7, true)))
                }))
                .debug_selector(|| "db-sheet-loading".to_string())
                .into_any_element(),
        ),
        SheetKind::Gone => {
            let entity = entity.clone();
            Some(
                v_flex()
                    .items_start()
                    .gap(px(SPACE_3))
                    .child(muted(text::OBJECT_GONE))
                    .child(
                        button("db-gone-back", text::BACK)
                            .tooltip(text::GONE_BACK_TOOLTIP)
                            .shortcut(fm_ui::text::key_hint(text::BACK_KEYS))
                            .debug_selector("db-gone-back")
                            .on_click(move |_, _, cx| entity.update(cx, DbmanagerView::go_back))
                            .tag("db-gone-back"),
                    )
                    .debug_selector(|| "db-sheet-gone".to_string())
                    .into_any_element(),
            )
        }
        SheetKind::CreateClosed => data.create_closed.as_ref().map(|closed| {
            let entity = entity.clone();
            v_flex()
                .items_start()
                .gap(px(SPACE_3))
                .child(closed_header(
                    closed.eyebrow.as_deref(),
                    &closed.title,
                    heading,
                ))
                .child(muted(text::CREATE_NOT_ALLOWED))
                .children(closed.reason.clone().map(muted))
                .child(
                    button("db-create-closed-back", text::BACK)
                        .tooltip(text::CREATE_CLOSED_BACK_TOOLTIP)
                        .debug_selector("db-create-closed-back")
                        .on_click(move |_, _, cx| {
                            entity
                                .update(cx, |v, cx| v.model.update(cx, DbmanagerModel::cancel_new));
                        })
                        .tag("db-create-closed-back"),
                )
                .debug_selector(|| "db-sheet-create-closed".to_string())
                .into_any_element()
        }),
        SheetKind::Loaded | SheetKind::New => data.body.as_ref().map(|body| {
            let new = data.sheet == SheetKind::New;
            let frame = v_flex()
                .units()
                .w_full()
                .gap(px(SPACE_4))
                .child(sheet_header(
                    body,
                    heading,
                    (!new)
                        .then(|| super::delete::header_button(entity, data.delete))
                        .flatten(),
                ))
                .children(
                    (state.summary_open && !data.summary.is_empty())
                        .then(|| error_summary(entity, &data.summary, handles.summary, cx)),
                )
                .children(
                    data.conflict
                        .as_ref()
                        .map(|conflict| conflict_panel(entity, conflict, cx)),
                )
                .child(fields_section(entity, body, state, data, handles, cx))
                .children(linked_objects(entity, data, state, handles, cx))
                .debug_selector(move || {
                    if new {
                        "db-sheet-new"
                    } else {
                        "db-sheet-loaded"
                    }
                    .to_string()
                });
            // The probe tags are drawn only in their state: the create form, and
            // an object whose body and lists have all been read.
            // The settled marker is out of the layout (absolute, empty), so
            // it adds no gap.
            let marker = (!new && settled(data)).then(|| {
                div()
                    .absolute()
                    .size_0()
                    .debug_selector(|| "db-sheet-settled".to_string())
                    .tag("db-sheet-settled")
            });
            let frame = frame.children(marker);
            if new {
                frame.tag("db-sheet-new").into_any_element()
            } else {
                frame.into_any_element()
            }
        }),
        SheetKind::Failed => data.failed.as_ref().map(|failure| {
            let banner =
                Banner::new(Tone::Error, failure.message.clone()).id("db-sheet-failed-banner");
            let banner = if failure.detail.is_empty() {
                banner
            } else {
                banner.details(failure.detail.clone())
            };
            let banner = if data.can_retry {
                let entity = entity.clone();
                banner.action(
                    button("db-sheet-failed-retry", text::TRY_AGAIN)
                        .tooltip(text::SHEET_RETRY_TOOLTIP)
                        .debug_selector("db-sheet-failed-retry")
                        .on_click(move |_, _, cx| {
                            entity.update(cx, |v, cx| {
                                v.model.update(cx, DbmanagerModel::retry_object);
                            });
                        })
                        .tag("db-sheet-failed-retry"),
                )
            } else {
                banner
            };
            div()
                .w_full()
                .child(banner)
                .debug_selector(|| "db-sheet-failed".to_string())
                .into_any_element()
        }),
    };
    v_flex()
        .units()
        .w_full()
        .gap(px(SPACE_4))
        .p(px(SPACE_4))
        .child(location_bar(
            entity,
            data,
            (data.body.is_none() && data.sheet != SheetKind::CreateClosed).then_some(heading),
        ))
        .children(body)
}
