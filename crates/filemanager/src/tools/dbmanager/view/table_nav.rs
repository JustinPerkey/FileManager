//! The table nav: the listed tables, one Tab stop with a cursor row.

use gpui::prelude::*;
use gpui::{
    div, px, relative, transparent_black, Entity, FocusHandle, FontWeight, Role, SharedString,
};
use gpui_component::{h_flex, v_flex};

use super::keys::{RowDown, RowEnd, RowEnter, RowHome, RowUp, NAV_CONTEXT};
use super::workspace::Data;
use super::{DbmanagerView, RowKey};
use crate::tools::dbmanager::text;
use fm_ui::probe::{tag_with_tooltip, Tag as _};
use fm_ui::theme::tokens::{FONT_SIZE_MD, RADIUS, REM, SPACE_1, SPACE_2, SPACE_3};
use fm_ui::theme::{palette, DISABLED_OPACITY};
use fm_ui::widgets::help_tooltip;
use fm_ui::widgets::tag;
use fm_ui::widgets::text::muted;

/// The dot before the current item's label.
const DOT: f32 = 6.0;
/// Centres the dot on the first text line.
const DOT_TOP: f32 = FONT_SIZE_MD * REM * 1.4 / 2.0 - DOT / 2.0;

/// The table list, or the no-tables sentence.
pub fn table_nav(
    entity: &Entity<DbmanagerView>,
    data: &Data,
    cursor: usize,
    focused: bool,
    handle: &FocusHandle,
    cx: &gpui::App,
) -> impl IntoElement {
    let p = *palette(cx);
    if data.tables.is_empty() {
        return div()
            .p(px(SPACE_3))
            .child(muted(text::NO_TABLES))
            .debug_selector(|| "db-no-tables".to_string())
            .into_any_element();
    }
    let items = data.tables.iter().enumerate().map(|(i, item)| {
        let current = data.current_nav == Some(i);
        let ring = focused && cursor == i;
        let name = item.name.clone();
        let entity = entity.clone();
        let selector = format!("db-table-{}", item.name);
        let tip: Option<SharedString> = fm_ui::text::button_tooltip(
            item.description.as_deref(),
            data.saving.then_some(text::REASON_SAVING),
            None,
        )
        .map(Into::into);
        let row = h_flex()
            .id(("db-table", i))
            .role(Role::ListBoxOption)
            .aria_label(item.label.clone())
            .w_full()
            .items_start()
            .gap(px(SPACE_2))
            .px(px(SPACE_3))
            .py(px(SPACE_2))
            .rounded(px(RADIUS))
            .border_1()
            .border_color(if ring {
                p.focus_ring
            } else {
                transparent_black()
            })
            .text_size(px(FONT_SIZE_MD * REM))
            .line_height(relative(1.4))
            .when(current, |d| {
                d.bg(p.surface_sunken).font_weight(FontWeight::SEMIBOLD)
            })
            .when(!current, |d| d.hover(|d| d.bg(p.surface_sunken)))
            .when(data.saving, |d| d.opacity(DISABLED_OPACITY))
            .when_some(tip.clone(), |d, tip| d.tooltip(help_tooltip(tip)))
            .when(current, |d| {
                d.child(
                    div()
                        .flex_none()
                        .size(px(DOT))
                        .mt(px(DOT_TOP))
                        .rounded_full()
                        .bg(p.accent),
                )
            })
            .child(name_and_tag(&item.label, item.read_only, &item.name))
            .on_click(move |_, window, cx| {
                entity.update(cx, |v, cx| v.activate_table(&name, i, window, cx));
            })
            .debug_selector(move || selector.clone());
        tag_with_tooltip(row, format!("db-table-{}", item.name), tip)
    });
    v_flex()
        .id("db-nav")
        .role(Role::ListBox)
        .aria_label(text::TABLES_LABEL)
        .key_context(NAV_CONTEXT)
        .track_focus(handle)
        .on_action(key_action(entity, |_: &RowUp| RowKey::Up))
        .on_action(key_action(entity, |_: &RowDown| RowKey::Down))
        .on_action(key_action(entity, |_: &RowHome| RowKey::Home))
        .on_action(key_action(entity, |_: &RowEnd| RowKey::End))
        .on_action({
            let entity = entity.clone();
            move |_: &RowEnter, window, cx| entity.update(cx, |v, cx| v.nav_enter(window, cx))
        })
        .w_full()
        .gap(px(SPACE_1))
        .p(px(SPACE_2))
        .children(items)
        .tag("db-nav")
        .into_any_element()
}

/// The name, with the Read-only tag under it when the table has one: the tag
/// goes under the name so the name keeps the pane's width and breaks only at
/// word boundaries.
fn name_and_tag(label: &str, read_only: bool, table: &str) -> impl IntoElement {
    let (label_selector, tag_selector) = (
        format!("db-table-label-{table}"),
        format!("db-table-tag-{table}"),
    );
    v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(SPACE_1))
        .child(
            div()
                .whitespace_normal()
                .child(label.to_owned())
                .debug_selector(move || label_selector.clone()),
        )
        .when(read_only, |d| {
            d.child(
                h_flex()
                    .child(tag(text::READ_ONLY, None))
                    .debug_selector(move || tag_selector.clone()),
            )
        })
}

/// A row key's handler: moves the nav's cursor.
fn key_action<A: 'static>(
    entity: &Entity<DbmanagerView>,
    key: impl Fn(&A) -> RowKey + 'static,
) -> impl Fn(&A, &mut gpui::Window, &mut gpui::App) + 'static {
    let entity = entity.clone();
    move |action, _, cx| {
        let key = key(action);
        entity.update(cx, |v, cx| v.nav_key(key, cx));
    }
}
