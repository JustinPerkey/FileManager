//! The "Referenced by" disclosures of a loaded object.

use gpui::prelude::*;
use gpui::{div, px, Entity, SharedString};
use gpui_component::v_flex;

use super::reference::{reference_link, underlined};
use super::values::{Body, RefData};
use super::DbmanagerView;
use crate::tools::dbmanager::text;
use fm_ui::probe::Tag as _;
use fm_ui::theme::tokens::{SPACE_1, SPACE_2, SPACE_3};
use fm_ui::widgets::text::{h2, muted, small_muted};
use fm_ui::widgets::{button, Disclosure};

/// The section; nothing when the table has no reverse relation.
pub fn referenced_by(
    entity: &Entity<DbmanagerView>,
    body: &Body,
    saving: bool,
) -> Option<gpui::AnyElement> {
    if body.refs.is_empty() {
        return None;
    }
    Some(
        v_flex()
            .w_full()
            .items_start()
            .gap(px(SPACE_2))
            .child(h2(text::REFERENCED_BY))
            .children(body.refs.iter().map(|r| relation(entity, r, saving)))
            .into_any_element(),
    )
}

fn relation(entity: &Entity<DbmanagerView>, r: &RefData, saving: bool) -> gpui::AnyElement {
    let name = r.relation.clone();
    if r.count == 0 {
        return div()
            .child(muted(r.title.clone()))
            .debug_selector(move || format!("db-refby-{name}"))
            .into_any_element();
    }
    let toggle = {
        let (entity, name) = (entity.clone(), r.relation.clone());
        move |open: bool, _: &mut gpui::Window, cx: &mut gpui::App| {
            entity.update(cx, |v, cx| {
                v.model.update(cx, |m, cx| {
                    if open {
                        m.open_referenced_by(&name, cx);
                    } else {
                        m.close_referenced_by(&name, cx);
                    }
                });
            });
        }
    };
    let tag_name = format!("db-refby-{name}");
    let debug = tag_name.clone();
    let content = v_flex()
        .items_start()
        .gap(px(SPACE_1))
        .pl(px(SPACE_3))
        .children(r.items.iter().enumerate().map(|(i, (key, label))| {
            let (entity, table, key) = (entity.clone(), r.table.clone(), key.clone());
            let selector = format!("db-refby-{}-item-{i}", r.relation);
            let tag_name = selector.clone();
            underlined(
                reference_link(
                    SharedString::from(format!("db-refby-{}-item-{i}", r.relation)),
                    label.clone(),
                    text::open_object_label(label, &r.table_display),
                )
                // Nothing navigates while a save runs.
                .disabled(saving)
                .when(saving, |b| b.tooltip(text::REASON_SAVING))
                .on_click(move |_, _, cx| {
                    let (table, key) = (table.clone(), key.clone());
                    entity.update(cx, |v, cx| {
                        v.model.update(cx, |m, cx| m.open_object(&table, key, cx));
                    });
                })
                .tag(tag_name),
            )
            .debug_selector(move || selector.clone())
            .into_any_element()
        }))
        .children((r.loading).then(|| muted(text::LOADING_MORE).into_any_element()))
        .children(r.error.clone().filter(|_| !r.loading).map(|message| {
            let (entity, relation) = (entity.clone(), r.relation.clone());
            let retry = format!("db-refby-retry-{relation}");
            v_flex()
                .items_start()
                .gap(px(SPACE_1))
                .child(small_muted(message))
                .child(
                    button(SharedString::from(retry.clone()), text::TRY_AGAIN)
                        .debug_selector(retry.clone())
                        .on_click(move |_, _, cx| {
                            let relation = relation.clone();
                            entity.update(cx, |v, cx| {
                                v.model
                                    .update(cx, |m, cx| m.retry_referenced_by(&relation, cx));
                            });
                        })
                        .tag(retry),
                )
                .into_any_element()
        }))
        .children(r.more.filter(|_| r.error.is_none()).map(|n| {
            let (entity, relation) = (entity.clone(), r.relation.clone());
            let more = format!("db-refby-more-{relation}");
            button(SharedString::from(more.clone()), text::show_n_more(n))
                .debug_selector(more.clone())
                .on_click(move |_, _, cx| {
                    let relation = relation.clone();
                    entity.update(cx, |v, cx| {
                        v.model
                            .update(cx, |m, cx| m.show_more_referenced_by(&relation, cx));
                    });
                })
                .tag(more)
                .into_any_element()
        }));
    Disclosure::new(SharedString::from(tag_name.clone()), r.title.clone())
        .debug_selector(debug)
        .open(r.open)
        .on_toggle(toggle)
        .child(content)
        .tag(tag_name)
        .into_any_element()
}
