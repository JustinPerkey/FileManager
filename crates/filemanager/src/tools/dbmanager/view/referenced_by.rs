//! The reverse groups of the Linked objects section ("Books · via Author ·
//! 2"): one disclosure per reverse relation that has linked objects, and the
//! list of followable items both kinds of group share.

use fm_dbmanager::session::ObjectKey;
use gpui::prelude::*;
use gpui::{div, px, Entity, SharedString};
use gpui_component::v_flex;

use super::checklist::Checklists;
use super::reference::{reference_link, underlined, LINK_TEXT_INSET};
use super::units::Units as _;
use super::values::{Body, RefData};
use super::DbmanagerView;
use crate::tools::dbmanager::model::DbmanagerModel;
use crate::tools::dbmanager::text;
use fm_ui::probe::tag_with_text;
use fm_ui::theme::tokens::{SPACE_1, SPACE_2, SPACE_3};
use fm_ui::widgets::text::{muted, small_muted};
use fm_ui::widgets::{button, Disclosure};

/// Which model list a group's items belong to; it names the tags and picks
/// the model calls.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    /// A reverse relation (`db-refby-…`).
    Reverse,
    /// A many-to-many relation's saved links (`db-linked-…`).
    Linked,
}

impl ListKind {
    fn prefix(self) -> &'static str {
        match self {
            Self::Reverse => "db-refby",
            Self::Linked => "db-linked",
        }
    }
}

/// What a list of followable items draws.
pub struct ItemList<'a> {
    pub kind: ListKind,
    pub relation: &'a str,
    /// The table the items belong to (a click opens one of its objects).
    pub table: &'a str,
    pub table_display: &'a str,
    pub items: &'a [(ObjectKey, String)],
    /// Each item's values line, index-aligned with `items`; empty (or `None`
    /// entries) for a list with none. Only a Linked list carries them.
    pub values: &'a [Option<String>],
    pub loading: bool,
    /// The sentence of a read that failed.
    pub error: Option<&'a str>,
    /// How many "Show more" adds.
    pub more: Option<u32>,
    pub saving: bool,
}

/// The items as followable links, then "Loading…", a failed read with Try
/// again, and Show more.
pub fn item_list(entity: &Entity<DbmanagerView>, l: &ItemList) -> gpui::AnyElement {
    let prefix = l.kind.prefix();
    let relation = l.relation;
    let kind = l.kind;
    // Items with a values line sit `SPACE_2` apart so each link and its line
    // read as one unit.
    let spaced = l.values.iter().any(Option::is_some);
    v_flex()
        .units()
        .items_start()
        .gap(px(if spaced { SPACE_2 } else { SPACE_1 }))
        .pl(px(SPACE_3))
        .children(l.items.iter().enumerate().map(|(i, (key, label))| {
            let (entity, table, key) = (entity.clone(), l.table.to_owned(), key.clone());
            let selector = format!("{prefix}-{relation}-item-{i}");
            let tag_name = selector.clone();
            let link = underlined(
                reference_link(
                    SharedString::from(selector.clone()),
                    label.clone(),
                    text::open_object_label(label, l.table_display),
                )
                // Nothing navigates while a save runs.
                .disabled(l.saving)
                .reason(l.saving.then_some(text::REASON_SAVING))
                .on_click(move |_, _, cx| {
                    let (table, key) = (table.clone(), key.clone());
                    entity.update(cx, |v, cx| {
                        v.model.update(cx, |m, cx| m.open_object(&table, key, cx));
                    });
                })
                .tag(tag_name),
            )
            .debug_selector({
                let selector = selector.clone();
                move || selector.clone()
            });
            // The link and its values line are one item: one unit for the
            // jump snap, one Tab stop (the link).
            let values = values_line(&selector, l.values.get(i).and_then(Option::as_ref));
            v_flex()
                .items_start()
                .child(link)
                .children(values)
                .into_any_element()
        }))
        .children(
            l.loading
                .then(|| muted(text::LOADING_MORE).into_any_element()),
        )
        .children(l.error.filter(|_| !l.loading).map(|message| {
            let (entity, relation) = (entity.clone(), relation.to_owned());
            let retry = format!("{prefix}-retry-{relation}");
            v_flex()
                .items_start()
                .gap(px(SPACE_1))
                .child(small_muted(message.to_owned()))
                .child(
                    button(SharedString::from(retry.clone()), text::TRY_AGAIN)
                        .tooltip(text::LIST_READ_RETRY_TOOLTIP)
                        .debug_selector(retry.clone())
                        .on_click(move |_, _, cx| {
                            let relation = relation.clone();
                            entity.update(cx, |v, cx| {
                                v.model.update(cx, |m, cx| match kind {
                                    ListKind::Reverse => m.retry_referenced_by(&relation, cx),
                                    ListKind::Linked => m.retry_linked(&relation, cx),
                                });
                            });
                        })
                        .tag(retry),
                )
                .into_any_element()
        }))
        .children(l.more.filter(|_| l.error.is_none()).map(|n| {
            let (entity, relation) = (entity.clone(), relation.to_owned());
            let more = format!("{prefix}-more-{relation}");
            button(SharedString::from(more.clone()), text::show_n_more(n))
                .tooltip(text::show_more_tooltip(n))
                .debug_selector(more.clone())
                .on_click(move |_, _, cx| {
                    let relation = relation.clone();
                    entity.update(cx, |v, cx| {
                        v.model.update(cx, |m, cx| match kind {
                            ListKind::Reverse => m.show_more_referenced_by(&relation, cx),
                            ListKind::Linked => m.show_more_linked(&relation, cx),
                        });
                    });
                })
                .tag(more)
                .into_any_element()
        }))
        .into_any_element()
}

/// An item's values line, drawn under its link and tagged `{item}-values`;
/// `None` for an item with none.
fn values_line(item: &str, line: Option<&String>) -> Option<gpui::Div> {
    let line = line?;
    let name = format!("{item}-values");
    Some(
        div()
            .pl(px(LINK_TEXT_INSET))
            .max_w_full()
            .child(tag_with_text(
                div()
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(small_muted(line.clone()))
                    .debug_selector({
                        let name = name.clone();
                        move || name.clone()
                    }),
                name,
                line.clone(),
            )),
    )
}

/// The reverse groups that have linked objects (count above 0), in the
/// object's order; none for a table with no reverse relation or a sheet with
/// none linked. A relation with a count of 0 draws nothing.
pub fn referenced_by(
    entity: &Entity<DbmanagerView>,
    body: &Body,
    saving: bool,
    checklists: &Checklists,
) -> Vec<gpui::AnyElement> {
    body.refs
        .iter()
        .filter(|r| r.count > 0)
        .map(|r| relation(entity, r, saving, checklists))
        .collect()
}

fn relation(
    entity: &Entity<DbmanagerView>,
    r: &RefData,
    saving: bool,
    checklists: &Checklists,
) -> gpui::AnyElement {
    let toggle = {
        let (entity, name) = (entity.clone(), r.relation.clone());
        move |open: bool, _: &mut gpui::Window, cx: &mut gpui::App| {
            entity.update(cx, |v, cx| {
                v.model.update(cx, |m: &mut DbmanagerModel, cx| {
                    if open {
                        m.open_referenced_by(&name, cx);
                    } else {
                        m.close_referenced_by(&name, cx);
                    }
                });
            });
        }
    };
    let tag_name = format!("db-refby-{}", r.relation);
    let debug = tag_name.clone();
    let content = item_list(
        entity,
        &ItemList {
            kind: ListKind::Reverse,
            relation: &r.relation,
            table: &r.table,
            table_display: &r.table_display,
            items: &r.items,
            values: &[],
            loading: r.loading,
            error: r.error.as_deref(),
            more: r.more,
            saving,
        },
    );
    let disclosure = Disclosure::new(SharedString::from(tag_name.clone()), r.title.clone())
        .tooltip_what(text::LIST_WHAT)
        .debug_selector(debug)
        .open(r.open)
        .on_toggle(toggle)
        .tag(tag_name);
    // The container tracks a handle that is not a Tab stop: a group that
    // disappears under focus is noticed by it.
    // The toggle and the list are siblings, so each is a unit of its own.
    let container = v_flex()
        .units()
        .items_start()
        .gap(px(SPACE_1))
        .id(SharedString::from(format!("db-refby-group-{}", r.relation)));
    match checklists.reverse_handle(&r.relation) {
        Some(handle) => container.track_focus(handle),
        None => container,
    }
    .child(disclosure)
    .when(r.open, |c| c.child(content))
    .into_any_element()
}
