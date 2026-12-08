//! The Linked objects section: what is connected to the shown object. A
//! many-to-many relation with saved links is a group of followable links that
//! opens in place into its checklist editor; an empty one waits under Add
//! link to\u{2026}; a reverse relation shows only when something references the
//! object ("Books \u{b7} via Author \u{b7} 2").

use fm_dbmanager::model::FieldView;
use fm_dbmanager::session::{FieldValue, ObjectKey};
use fm_dbmanager::value::DbValue;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, Entity, SharedString};
use gpui_component::{h_flex, v_flex};

use super::checklist::{self, Section};
use super::referenced_by::{item_list, referenced_by, ItemList, ListKind};
use super::section::{focusable_heading, group_title, section, SectionOpts};
use super::units::Units as _;
use super::values::{default_text, Body};
use super::workspace::{Data, Handles, State};
use super::DbmanagerView;
use crate::tools::dbmanager::model::{DbmanagerModel, LinkGroup, Place, ViewError, PAGE_SIZE};
use crate::tools::dbmanager::text;
use fm_ui::probe::{tag_with_text, Tag as _};
use fm_ui::theme::tokens::{SPACE_2, SPACE_3, SPACE_4, SPACE_5};
use fm_ui::widgets::text::small_muted;
use fm_ui::widgets::{button, tabular, tag, Disclosure, IconName, MenuButton, MenuItem};

/// The viewing list of a many-to-many group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListData {
    pub open: bool,
    pub items: Vec<(ObjectKey, String)>,
    /// Each item's values line (see [`values_line`]), index-aligned with
    /// `items`.
    pub values: Vec<Option<String>>,
    pub loading: bool,
    /// The sentence of a read that failed.
    pub error: Option<String>,
    /// How many "Show more" adds.
    pub more: Option<u32>,
}

/// The visible link fields of the shown table's many-to-many `relation`.
fn link_fields_of(model: &DbmanagerModel, relation: &str) -> Vec<FieldView> {
    let (Place::Object { table, .. } | Place::New { table }) = model.place() else {
        return Vec::new();
    };
    model
        .table_view(table)
        .and_then(|t| t.many_to_many.iter().find(|m| m.relation == relation))
        .map_or_else(Vec::new, |m| m.link_fields.clone())
}

/// One item's values line: each non-empty value as "name: value" in link-field
/// order, formatted as the read view does, whitespace collapsed to single
/// spaces; `None` when no value is left.
#[must_use]
pub fn values_line(fields: &[FieldView], values: &[FieldValue]) -> Option<String> {
    let parts: Vec<String> = fields
        .iter()
        .zip(values)
        .filter_map(|(f, v)| {
            let shown = match (&v.value, &v.link) {
                (DbValue::Null, _) => return None,
                (_, Some(link)) if v.problem.is_none() && link.label.is_some() => {
                    link.label.clone().unwrap_or_default()
                }
                (value, _) => default_text(f, value),
            };
            let shown = shown.split_whitespace().collect::<Vec<_>>().join(" ");
            (!shown.is_empty()).then(|| text::linked_value(&f.display_name, &shown))
        })
        .collect();
    text::linked_values_line(&parts)
}

/// One many-to-many group the section draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub relation: String,
    pub heading: String,
    pub editing: bool,
    /// Links stored when the object was read.
    pub linked: u64,
    /// The relation is read-only.
    pub read_only: bool,
    /// The sheet has a draft, so a relation that is not read-only can be
    /// edited.
    pub can_edit: bool,
    pub other_table: String,
    pub other_display: String,
    pub list: ListData,
}

/// What the Linked objects section draws, read from the model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkedData {
    /// The shown table has a many-to-many or a reverse relation.
    pub present: bool,
    /// The many-to-many groups drawn (not hidden), in table order.
    pub groups: Vec<Group>,
    /// Add link to\u{2026}'s relations: `(relation, heading)`.
    pub addable: Vec<(String, String)>,
    /// A reverse group is drawn (a count above 0).
    pub reverse_drawn: bool,
}

impl LinkedData {
    /// The section's data over the already read `sections` and `body`.
    #[must_use]
    pub fn read(model: &DbmanagerModel, sections: &[Section], body: Option<&Body>) -> Self {
        let refs = body.map_or_default(|b| b.refs.as_slice());
        let groups = sections
            .iter()
            .filter_map(|s| {
                let editing = match model.link_group(&s.relation) {
                    LinkGroup::Hidden => return None,
                    LinkGroup::Editing => true,
                    LinkGroup::Viewing => false,
                };
                let list = model.linked_list(&s.relation);
                let left = list.map_or(0, |l| l.total.saturating_sub(l.items.len() as u64));
                Some(Group {
                    relation: s.relation.clone(),
                    heading: s.heading.clone(),
                    editing,
                    linked: s.linked,
                    read_only: !s.editable,
                    can_edit: s.editable && model.draft().is_some(),
                    other_table: s.other_table.clone(),
                    other_display: s.other_display.clone(),
                    list: ListData {
                        open: list.is_some_and(|l| l.open),
                        items: list.map_or_else(Vec::new, |l| {
                            l.items
                                .iter()
                                .map(|i| (i.key.clone(), i.label.clone()))
                                .collect()
                        }),
                        values: list.map_or_else(Vec::new, |l| {
                            let fields = link_fields_of(model, &s.relation);
                            (0..l.items.len())
                                .map(|i| values_line(&fields, l.values_of(i)))
                                .collect()
                        }),
                        loading: list.is_some_and(|l| l.loading),
                        error: list.and_then(|l| l.error.as_ref()).map(ViewError::copy),
                        more: list.and_then(|l| {
                            (l.open && left > 0 && !l.items.is_empty()).then(|| {
                                u32::try_from(left.min(u64::from(PAGE_SIZE))).unwrap_or(PAGE_SIZE)
                            })
                        }),
                    },
                })
            })
            .collect();
        Self {
            present: !sections.is_empty() || !refs.is_empty(),
            groups,
            addable: model
                .addable_relations()
                .into_iter()
                .map(|m| (m.relation.clone(), m.heading.clone()))
                .collect(),
            reverse_drawn: refs.iter().any(|r| r.count > 0),
        }
    }

    /// Any group (of either kind) is drawn.
    #[must_use]
    pub fn any_group(&self) -> bool {
        !self.groups.is_empty() || self.reverse_drawn
    }
}

/// The section; `None` when the table has neither kind of relation.
pub fn linked_objects(
    entity: &Entity<DbmanagerView>,
    data: &Data,
    state: &State,
    handles: &Handles,
    cx: &gpui::App,
) -> Option<AnyElement> {
    let linked = &data.linked;
    if !linked.present {
        return None;
    }
    let body = data.body.as_ref()?;
    let note = if linked.any_group() {
        let (copy, id) = if linked.reverse_drawn {
            (text::LINKED_OBJECTS_NOTE_VIA, "db-linked-note")
        } else {
            (text::LINKED_OBJECTS_NOTE, "db-linked-note")
        };
        (copy, id)
    } else {
        (text::NOTHING_LINKED_YET, "db-linked-empty")
    };
    let note = div()
        .id(note.1)
        .role(gpui::Role::Paragraph)
        .aria_label(note.0)
        .child(small_muted(note.0))
        .debug_selector(move || note.1.to_string())
        .tag(note.1);
    let groups = v_flex()
        .units()
        .w_full()
        .gap(px(SPACE_3))
        .children(linked.groups.iter().map(|g| {
            let section = data.checklists.iter().find(|s| s.relation == g.relation);
            group(entity, g, section, state, handles, data, cx)
        }))
        .children(referenced_by(entity, body, data.saving, state.checklist));
    let content = v_flex()
        .units()
        .w_full()
        .gap(px(SPACE_2))
        .child(note)
        .when(linked.any_group(), |c| c.child(groups));
    Some(
        section(
            "linked",
            text::LINKED_OBJECTS_HEADING,
            SectionOpts {
                trailing: add_link(entity, linked, data.saving, handles),
                ..SectionOpts::default()
            },
            content,
            cx,
        )
        // 24 px above the rule: the body's gap is 16.
        .mt(px(SPACE_5 - SPACE_4))
        .into_any_element(),
    )
}

/// Add link to\u{2026}: a menu of the relations that wait with no links.
fn add_link(
    entity: &Entity<DbmanagerView>,
    linked: &LinkedData,
    saving: bool,
    handles: &Handles,
) -> Option<AnyElement> {
    if linked.addable.is_empty() {
        return None;
    }
    let relations: Vec<String> = linked.addable.iter().map(|(r, _)| r.clone()).collect();
    let entity = entity.clone();
    Some(
        MenuButton::new("db-add-link", text::ADD_LINK_TO)
            .tooltip(text::ADD_LINK_TOOLTIP)
            .reason(saving.then_some(text::REASON_SAVING))
            .track_focus(handles.add_link)
            .disabled(saving)
            .items(
                linked
                    .addable
                    .iter()
                    .map(|(_, heading)| MenuItem {
                        label: heading.clone().into(),
                        ..MenuItem::default()
                    })
                    .collect(),
            )
            .on_select(move |i, _, cx| {
                if let Some(relation) = relations.get(i).cloned() {
                    entity.update(cx, |v, cx| {
                        v.model
                            .update(cx, |m, cx| m.open_link_editor(&relation, cx));
                    });
                }
            })
            .into_any_element(),
    )
}

/// One many-to-many group, viewing or editing.
fn group(
    entity: &Entity<DbmanagerView>,
    g: &Group,
    checklist_section: Option<&Section>,
    state: &State,
    handles: &Handles,
    data: &Data,
    cx: &gpui::App,
) -> AnyElement {
    let name = format!("db-group-{}", g.relation);
    let debug = name.clone();
    let focus = state.checklist.group(&g.relation);
    let container = v_flex()
        .units()
        .id(SharedString::from(name.clone()))
        .role(gpui::Role::Group)
        .aria_label(g.heading.clone())
        .w_full()
        .gap(px(SPACE_2));
    let container = match focus {
        Some(f) => container.track_focus(&f.container),
        None => container,
    };
    let body = match (g.editing, checklist_section) {
        (true, Some(s)) => editing(entity, g, s, state, handles, data, cx),
        _ => viewing(entity, g, state, data, cx),
    };
    container
        .child(body)
        .debug_selector(move || debug.clone())
        .tag(name)
        .into_any_element()
}

/// A viewing group: the disclosure and Edit links (or Read-only), then the
/// linked objects when it is open.
fn viewing(
    entity: &Entity<DbmanagerView>,
    g: &Group,
    state: &State,
    data: &Data,
    _cx: &gpui::App,
) -> AnyElement {
    let relation = &g.relation;
    let id = format!("db-linked-{relation}");
    let toggle = {
        let (entity, relation) = (entity.clone(), relation.clone());
        move |open: bool, _: &mut gpui::Window, cx: &mut gpui::App| {
            entity.update(cx, |v, cx| {
                v.model.update(cx, |m, cx| {
                    if open {
                        m.open_linked(&relation, cx);
                    } else {
                        m.close_linked(&relation, cx);
                    }
                });
            });
        }
    };
    let disclosure = Disclosure::new(
        SharedString::from(id.clone()),
        text::m2m_group_title(&g.heading, g.linked),
    )
    .tooltip_what(text::LIST_WHAT)
    .debug_selector(id.clone())
    .open(g.list.open)
    .on_toggle(toggle);
    let disclosure = match state.checklist.group(relation) {
        Some(f) => disclosure.track_focus(&f.toggle),
        None => disclosure,
    };
    let edit = (g.can_edit).then(|| {
        let (entity, rel) = (entity.clone(), relation.clone());
        let edit_id = format!("db-m2m-{relation}-edit");
        let saving = data.saving;
        button(SharedString::from(edit_id.clone()), text::EDIT_LINKS)
            .quiet()
            .icon(IconName::Pencil)
            .disabled(saving)
            .tooltip(text::edit_links_tooltip(&g.heading))
            .reason(saving.then_some(text::REASON_SAVING))
            .when_some(state.checklist.group(relation), |b, f| {
                b.track_focus(&f.edit)
            })
            .on_click(move |_, _, cx| {
                let rel = rel.clone();
                entity.update(cx, |v, cx| {
                    v.model.update(cx, |m, cx| m.open_link_editor(&rel, cx));
                });
            })
            .debug_selector(edit_id.clone())
            .tag(edit_id)
    });
    let header = h_flex()
        .flex_wrap()
        .items_center()
        .gap(px(SPACE_2))
        .child(disclosure.tag(id))
        .children(edit)
        .children(
            g.read_only
                .then(|| tag(text::READ_ONLY, Some(IconName::Lock))),
        );
    let list = g.list.open.then(|| {
        item_list(
            entity,
            &ItemList {
                kind: ListKind::Linked,
                relation,
                table: &g.other_table,
                table_display: &g.other_display,
                items: &g.list.items,
                values: &g.list.values,
                loading: g.list.loading,
                error: g.list.error.as_deref(),
                more: g.list.more,
                saving: data.saving,
            },
        )
    });
    v_flex()
        .units()
        .w_full()
        .gap(px(fm_ui::theme::tokens::SPACE_1))
        .child(header)
        .children(list)
        .into_any_element()
}

/// An editing group: the focusable heading row, then the checklist editor.
fn editing(
    entity: &Entity<DbmanagerView>,
    g: &Group,
    s: &Section,
    state: &State,
    handles: &Handles,
    data: &Data,
    cx: &gpui::App,
) -> AnyElement {
    let relation = &g.relation;
    let chip = s
        .editable
        .then(|| text::link_changes(s.to_add, s.to_remove, s.to_update))
        .flatten()
        .map(|c| {
            let id = format!("db-m2m-{relation}-chip");
            tag_with_text(
                div()
                    .child(tag(c.clone(), Some(IconName::Pencil)).strong())
                    .debug_selector({
                        let id = id.clone();
                        move || id.clone()
                    }),
                id,
                c,
            )
        });
    let blocked = s.to_add + s.to_remove + s.to_update > 0 || s.conflict.is_some();
    let done_id = format!("db-m2m-{relation}-done");
    let done = {
        let (entity, rel) = (entity.clone(), relation.clone());
        button(SharedString::from(done_id.clone()), text::LINKS_DONE)
            .quiet()
            .disabled(blocked || data.saving)
            .tooltip(text::links_done_tooltip(&g.heading))
            .reason(if data.saving {
                Some(text::REASON_SAVING.to_owned())
            } else {
                blocked.then(|| text::links_done_blocked(&g.heading))
            })
            .when_some(state.checklist.group(relation), |b, f| {
                b.track_focus(&f.done)
            })
            .on_click(move |_, _, cx| {
                let rel = rel.clone();
                entity.update(cx, |v, cx| {
                    v.model.update(cx, |m, cx| m.close_link_editor(&rel, cx));
                });
            })
            .debug_selector(done_id.clone())
            .tag(done_id)
    };
    let row = h_flex()
        .flex_wrap()
        .items_center()
        .gap(px(SPACE_2))
        .child(group_title(g.heading.clone()))
        .child(tabular(small_muted(text::linked_count(g.linked))))
        .children(chip)
        .child(done);
    let heading = match state.checklist.group(relation) {
        Some(f) => focusable_heading(
            &format!("db-group-{relation}-heading"),
            g.heading.clone(),
            &f.heading,
            handles
                .anchors
                .get(&super::save_bar::SectionKey::Relation(relation.clone())),
            cx,
            row,
        )
        .into_any_element(),
        None => row.into_any_element(),
    };
    v_flex()
        .units()
        .w_full()
        .gap(px(SPACE_2))
        .child(heading)
        .child(div().w_full().pl(px(SPACE_3)).child(checklist::editor(
            entity,
            s,
            state.checklist,
            data,
            cx,
        )))
        .into_any_element()
}
