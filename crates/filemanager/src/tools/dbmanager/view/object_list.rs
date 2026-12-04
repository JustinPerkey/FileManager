//! The object list of the current table: heading, search, rows, pager.

use gpui::prelude::*;
use gpui::{div, px, transparent_black, Entity, FocusHandle, Role, SharedString};
use gpui_component::{h_flex, v_flex};

use super::keys::{
    RowDelete, RowDown, RowEnd, RowEnter, RowHome, RowPageDown, RowPageUp, RowUp, LIST_CONTEXT,
};
use super::workspace::{Data, ListData, State};
use super::{DbmanagerView, RowKey};
use crate::tools::dbmanager::model::PAGE_SIZE;
use crate::tools::dbmanager::text;
use fm_ui::probe::{tag_with_tooltip, Tag as _};
use fm_ui::theme::tokens::{FONT_SIZE_MD, REM, SPACE_1, SPACE_2, SPACE_3};
use fm_ui::theme::{palette, DISABLED_OPACITY};
use fm_ui::widgets::button::tooltip_view;
use fm_ui::widgets::text::{h2, muted, small_muted};
use fm_ui::widgets::{button, icon, skeleton_bar, tabular, tag, text_input, IconName};

const ROW_HEIGHT: f32 = 32.0;
const SKELETON_ROWS: usize = 6;
const DOT: f32 = 6.0;

/// The list pane's content.
pub fn object_list(
    entity: &Entity<DbmanagerView>,
    data: &Data,
    state: &State,
    handle: &FocusHandle,
    heading: &FocusHandle,
    cx: &gpui::App,
) -> impl IntoElement {
    let Some(list) = data.list.as_ref() else {
        return div().into_any_element();
    };
    let p = *palette(cx);
    let head = h_flex()
        .flex_wrap()
        .items_center()
        .gap(px(SPACE_2))
        .px(px(SPACE_3))
        .pt(px(SPACE_3))
        .child(
            div()
                .id("db-list-heading")
                .track_focus(heading)
                .child(h2(list.display.clone())),
        )
        .when(list.lookup, |d| d.child(tag(text::LOOKUP_TABLE, None)));
    let search = list.searchable.then(|| {
        div()
            .flex_1()
            .min_w_0()
            .child(
                text_input(state.search)
                    .label(text::search_placeholder(&list.display))
                    .prefix(
                        div()
                            .debug_selector(|| "db-search-icon".to_string())
                            .child(icon(IconName::Search)),
                    ),
            )
            .debug_selector(|| "db-search".to_string())
            .tag("db-search")
    });
    let new = list.new_label.as_ref().map(|label| {
        let entity = entity.clone();
        let table = list.table.clone();
        button("db-new", label.clone())
            .secondary()
            .icon(IconName::Plus)
            .tooltip(text::new_object_tooltip(&list.display))
            .shortcut(fm_ui::text::key_hint(text::NEW_KEYS))
            .disabled(data.saving)
            .reason(data.saving.then_some(text::REASON_SAVING))
            .on_click(move |_, _, cx| {
                entity.update(cx, |v, cx| {
                    v.model.update(cx, |m, cx| m.new_object(&table, cx));
                });
            })
            .debug_selector("db-new")
            .tag("db-new")
    });
    let toolbar = (search.is_some() || new.is_some()).then(|| {
        h_flex()
            .items_center()
            .gap(px(SPACE_2))
            .px(px(SPACE_3))
            .children(search)
            .children(new.map(|b| div().flex_none().child(b)))
    });
    let body = body(entity, list, data.saving, state, handle, &p, cx);
    v_flex()
        .size_full()
        .gap(px(SPACE_2))
        .child(head)
        .children(toolbar)
        .child(body)
        .into_any_element()
}

#[expect(
    clippy::too_many_lines,
    reason = "one match over the list's states, each a short element"
)]
fn body(
    entity: &Entity<DbmanagerView>,
    list: &ListData,
    saving: bool,
    state: &State,
    handle: &FocusHandle,
    p: &fm_ui::theme::Palette,
    _cx: &gpui::App,
) -> gpui::AnyElement {
    if !list.loaded {
        if let Some(error) = &list.error {
            return message_with_action(
                error.clone(),
                button("db-list-retry", text::TRY_AGAIN)
                    .tooltip(text::LIST_RETRY_TOOLTIP)
                    .debug_selector("db-list-retry")
                    .on_click({
                        let entity = entity.clone();
                        let (table, offset) = (list.table.clone(), list.offset);
                        move |_, _, cx| {
                            entity.update(cx, |v, cx| v.retry_list(&table, offset, cx));
                        }
                    })
                    .tag("db-list-retry"),
            );
        }
        return v_flex()
            .id("db-list-loading")
            .role(Role::Status)
            .aria_label(text::LOADING)
            .w_full()
            .children((0..SKELETON_ROWS).map(|i| {
                div()
                    .h(px(ROW_HEIGHT))
                    .px(px(SPACE_3))
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .w_full()
                            .child(skeleton_bar(if i % 2 == 0 { 0.8 } else { 0.55 }, false)),
                    )
            }))
            .debug_selector(|| "db-list-skeleton".to_string())
            .into_any_element();
    }
    if list.rows.is_empty() {
        if list.search.is_empty() {
            return v_flex()
                .px(px(SPACE_3))
                .child(muted(text::list_empty(&list.display)))
                .debug_selector(|| "db-list-empty".to_string())
                .into_any_element();
        }
        return message_with_action(
            text::list_no_match(&list.search),
            button("db-clear-search", text::CLEAR_SEARCH)
                .tooltip(text::CLEAR_SEARCH_TOOLTIP)
                .debug_selector("db-clear-search")
                .on_click({
                    let entity = entity.clone();
                    move |_, window, cx| {
                        entity.update(cx, |v, cx| v.clear_search(window, cx));
                    }
                })
                .tag("db-clear-search"),
        );
    }
    let rows = list.rows.iter().enumerate().map(|(i, row)| {
        let current = list.current == Some(i);
        let ring = state.list_focused && state.list_cursor == i;
        let label = SharedString::from(row.label.clone());
        let entity = entity.clone();
        let row = h_flex()
            .id(("db-list-row", i))
            .role(Role::ListBoxOption)
            .aria_label(label.clone())
            .w_full()
            .h(px(ROW_HEIGHT))
            .px(px(SPACE_3))
            .gap(px(SPACE_2))
            .items_center()
            .border_1()
            .border_color(if ring {
                p.focus_ring
            } else {
                transparent_black()
            })
            .text_size(px(FONT_SIZE_MD * REM))
            .when(current, |d| d.bg(p.surface_sunken))
            .when(!current, |d| d.hover(|d| d.bg(p.surface_sunken)))
            .when(saving, |d| {
                d.opacity(DISABLED_OPACITY)
                    .tooltip(tooltip_view(text::REASON_SAVING.into()))
            })
            .when(current, |d| {
                d.child(div().flex_none().size(px(DOT)).rounded_full().bg(p.accent))
            })
            .child(
                div()
                    .id(("db-list-label", i))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(!saving, |d| d.tooltip(tooltip_view(label.clone())))
                    .child(label),
            )
            .on_click(move |_, window, cx| {
                entity.update(cx, |v, cx| v.activate_row(i, window, cx));
            })
            .debug_selector(move || format!("db-list-row-{i}"));
        tag_with_tooltip(
            row,
            format!("db-list-row-{i}"),
            saving.then(|| text::REASON_SAVING.into()),
        )
    });
    let rows = v_flex()
        .id("db-list")
        .role(Role::ListBox)
        .aria_label(list.display.clone())
        .key_context(LIST_CONTEXT)
        .track_focus(handle)
        .on_action(key_action(entity, |_: &RowUp| RowKey::Up))
        .on_action(key_action(entity, |_: &RowDown| RowKey::Down))
        .on_action(key_action(entity, |_: &RowHome| RowKey::Home))
        .on_action(key_action(entity, |_: &RowEnd| RowKey::End))
        .on_action({
            let entity = entity.clone();
            move |_: &RowEnter, window, cx| {
                entity.update(cx, |v, cx| {
                    let row = v.list_cursor;
                    v.activate_row(row, window, cx);
                });
            }
        })
        .on_action({
            let entity = entity.clone();
            move |_: &RowDelete, _, cx| entity.update(cx, DbmanagerView::delete_focused)
        })
        .on_action({
            let entity = entity.clone();
            move |_: &RowPageDown, window, cx| entity.update(cx, |v, cx| v.page(true, window, cx))
        })
        .on_action({
            let entity = entity.clone();
            move |_: &RowPageUp, window, cx| entity.update(cx, |v, cx| v.page(false, window, cx))
        })
        .w_full()
        .children(rows)
        .debug_selector(|| "db-list".to_string())
        .tag("db-list");
    // The rows scroll; the pager stays below them.
    v_flex()
        .w_full()
        .flex_1()
        .min_h_0()
        .child(
            div()
                .id("db-list-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(rows),
        )
        .child(pager(entity, list))
        .into_any_element()
}

/// A row key's handler: moves the list's cursor.
fn key_action<A: 'static>(
    entity: &Entity<DbmanagerView>,
    key: impl Fn(&A) -> RowKey + 'static,
) -> impl Fn(&A, &mut gpui::Window, &mut gpui::App) + 'static {
    let entity = entity.clone();
    move |action, _, cx| {
        let key = key(action);
        entity.update(cx, |v, cx| v.list_key(key, cx));
    }
}

fn message_with_action(message: String, action: impl IntoElement) -> gpui::AnyElement {
    v_flex()
        .items_start()
        .gap(px(SPACE_2))
        .px(px(SPACE_3))
        .child(muted(message))
        .child(action)
        .into_any_element()
}

/// The range and the two page buttons.
fn pager(entity: &Entity<DbmanagerView>, list: &ListData) -> impl IntoElement {
    let first_shown = list.page_offset + 1;
    let last_shown = list.page_offset + list.rows.len() as u64;
    let has_prev = list.page_offset > 0;
    let has_next = list.page_offset + u64::from(PAGE_SIZE) < list.total;
    let step = |id: &'static str,
                label: &'static str,
                tip: &'static str,
                reason: &'static str,
                icon: IconName,
                enabled: bool,
                forward: bool| {
        let entity = entity.clone();
        button(id, label)
            .quiet()
            .icon_only(icon, tip)
            .accessible_name(label)
            .disabled(!enabled)
            .reason(Some(reason))
            .on_click(move |_, window, cx| {
                entity.update(cx, |v, cx| v.page(forward, window, cx));
            })
            .debug_selector(id)
            .tag(id)
    };
    h_flex()
        .px(px(SPACE_3))
        .py(px(SPACE_1))
        .gap(px(SPACE_2))
        .items_center()
        .justify_between()
        .child(
            h_flex()
                .gap(px(SPACE_2))
                .items_center()
                .child(tabular(div().child(small_muted(text::page_range(
                    first_shown,
                    last_shown,
                    list.total,
                )))))
                .when(list.loading, |d| d.child(small_muted(text::LOADING_MORE))),
        )
        .child(
            h_flex()
                .gap(px(SPACE_1))
                .child(step(
                    "db-page-prev",
                    text::PREVIOUS_PAGE,
                    text::PREVIOUS_PAGE_TOOLTIP,
                    text::FIRST_PAGE,
                    IconName::ChevronLeft,
                    has_prev,
                    false,
                ))
                .child(step(
                    "db-page-next",
                    text::NEXT_PAGE,
                    text::NEXT_PAGE_TOOLTIP,
                    text::LAST_PAGE,
                    IconName::ChevronRight,
                    has_next,
                    true,
                )),
        )
}
