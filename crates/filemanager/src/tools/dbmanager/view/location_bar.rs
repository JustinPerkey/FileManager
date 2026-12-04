//! The location bar: Back, Forward and the breadcrumb.

use gpui::prelude::*;
use gpui::{div, px, Entity, FocusHandle, Role};
use gpui_component::h_flex;

use super::workspace::Data;
use super::DbmanagerView;
use crate::tools::dbmanager::text;
use fm_ui::theme::tokens::{FONT_SIZE_SM, REM, SPACE_2};
use fm_ui::widgets::text::small_muted;
use fm_ui::widgets::{button, IconName};

/// Back and Forward (disabled per the history) and "<Table> / <Object>". The
/// breadcrumb carries the sheet heading's focus handle only while there is
/// no heading of an object to carry it.
pub fn location_bar(
    entity: &Entity<DbmanagerView>,
    data: &Data,
    heading: Option<&FocusHandle>,
) -> impl IntoElement {
    let back = {
        let entity = entity.clone();
        button("db-back", text::BACK)
            .quiet()
            .icon(IconName::ArrowLeft)
            .disabled(!data.can_back || data.saving)
            .when(data.can_back, |b| {
                b.tooltip(text::back_tooltip(&data.back_to))
            })
            .shortcut(fm_ui::text::key_hint(text::BACK_KEYS))
            .reason(if data.saving {
                Some(text::REASON_SAVING)
            } else {
                (!data.can_back).then_some(text::NO_BACK)
            })
            .on_click(move |_, _, cx| entity.update(cx, DbmanagerView::go_back))
            .debug_selector("db-back")
            .tag("db-back")
    };
    let forward = {
        let entity = entity.clone();
        button("db-forward", text::FORWARD)
            .quiet()
            .trailing_icon(IconName::ArrowRight)
            .disabled(!data.can_forward || data.saving)
            .when(data.can_forward, |b| {
                b.tooltip(text::forward_tooltip(&data.forward_to))
            })
            .shortcut(fm_ui::text::key_hint(text::FORWARD_KEYS))
            .reason(if data.saving {
                Some(text::REASON_SAVING)
            } else {
                (!data.can_forward).then_some(text::NO_FORWARD)
            })
            .on_click(move |_, _, cx| entity.update(cx, DbmanagerView::go_forward))
            .debug_selector("db-forward")
            .tag("db-forward")
    };
    let crumb = data
        .table
        .clone()
        .zip(data.table_display.clone())
        .map(|(table, display)| {
            let entity = entity.clone();
            let accessible = match &data.object_label {
                Some(object) => text::breadcrumb(&display, object),
                None => display.clone(),
            };
            h_flex()
                .id("db-crumb")
                .role(Role::Group)
                .aria_label(accessible)
                .when_some(heading, gpui::InteractiveElement::track_focus)
                .items_center()
                .gap(px(SPACE_2))
                .text_size(px(FONT_SIZE_SM * REM))
                .child(
                    button("db-crumb-table", display.clone())
                        .quiet()
                        .disabled(data.saving)
                        .tooltip(text::crumb_tooltip(&display))
                        .reason(data.saving.then_some(text::REASON_SAVING))
                        .on_click(move |_, _, cx| {
                            entity.update(cx, |v, cx| v.crumb_table(&table, cx));
                        })
                        .debug_selector("db-crumb-table")
                        .tag("db-crumb-table"),
                )
                .children(data.object_label.clone().map(|object| {
                    h_flex()
                        .min_w_0()
                        .gap(px(SPACE_2))
                        .child(small_muted(text::CRUMB_SEPARATOR))
                        .child(div().min_w_0().truncate().child(object))
                }))
        });
    h_flex()
        .flex_wrap()
        .items_center()
        .gap(px(SPACE_2))
        .child(back)
        .child(forward)
        .children(crumb)
        .debug_selector(|| "db-location".to_string())
}
