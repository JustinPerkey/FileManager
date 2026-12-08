//! The many-to-many checklist editors of the open object (or create form):
//! one per relation, drawn inside its editing group in the Linked objects
//! section (`linked_objects.rs`). Ticking stages an add, unticking
//! a linked row stages a removal; the model owns the staging and writes
//! nothing until Save. Staged rows are never off screen: those off the
//! current page sit in the off-page group.

use std::collections::HashMap;

use fm_dbmanager::config::RelationMode;
use fm_dbmanager::session::ObjectKey;
use gpui::prelude::*;
use gpui::{
    div, px, App, Entity, FocusHandle, FontWeight, Role, SharedString, Subscription, Window,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::{h_flex, v_flex};

use super::keys::{RowPageDown, RowPageUp};
use super::link_fields::{self, LinkInputs, LinkRow, RowId};
use super::units::Units as _;
use super::workspace::Data;
use super::DbmanagerView;
use crate::tools::dbmanager::draft::{LinkStage, StagedLink};
use crate::tools::dbmanager::model::{DbmanagerModel, ObjectLoad, Place, PAGE_SIZE};
use crate::tools::dbmanager::text;
use fm_ui::probe::{tagged_text, Tag as _};
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{FONT_SIZE_SM, REM, SPACE_1, SPACE_2, SPACE_3};
use fm_ui::widgets::text::{body, muted, small_muted};
use fm_ui::widgets::{
    button, checkbox, icon, skeleton_bar, tabular, tag, text_input, Banner, CheckState, IconName,
    Tone,
};

const ROW_HEIGHT: f32 = 32.0;
/// The narrowest a row's label gets before its link fields wrap under it.
const LABEL_MIN_WIDTH: f32 = 160.0;
const SKELETON_ROWS: usize = 3;

/// The key context of a checklist's rows: `PageUp` and `PageDown` page.
pub const CONTEXT: &str = "DbChecklist";

/// The paging keys of the checklist context; `keys::ensure_bindings` calls
/// this once.
pub fn ensure_bindings(cx: &mut gpui::App) {
    cx.bind_keys([
        gpui::KeyBinding::new("pageup", RowPageUp, Some(CONTEXT)),
        gpui::KeyBinding::new("pagedown", RowPageDown, Some(CONTEXT)),
    ]);
}

/// One row of a section's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowData {
    pub key: ObjectKey,
    pub label: String,
    /// The link is stored now.
    pub linked: bool,
    /// The staged change to this row.
    pub stage: Option<LinkStage>,
    /// What the checkbox shows: the stored link with the staged change laid
    /// over it.
    pub checked: bool,
    /// "Will be removed with its fields: ...".
    pub note: Option<String>,
    /// The link's field editors (linked and staged-add rows).
    pub link: Option<LinkRow>,
}

/// A staged row that is not on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedData {
    pub key: ObjectKey,
    pub label: String,
    pub stage: LinkStage,
    pub note: Option<String>,
    pub link: Option<LinkRow>,
}

/// One relation's checklist, read from the model.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts the section draws"
)]
pub struct Section {
    pub relation: String,
    pub heading: String,
    pub other_table: String,
    pub other_display: String,
    pub editable: bool,
    /// The other table's options can be searched.
    pub searchable: bool,
    /// Links stored now.
    pub linked: u64,
    /// Staged adds, removals and edits.
    pub to_add: usize,
    pub to_remove: usize,
    pub to_update: usize,
    pub search: String,
    pub linked_only: bool,
    pub rows: Vec<RowData>,
    pub off_page: Vec<StagedData>,
    /// A page has been read.
    pub loaded: bool,
    pub loading: bool,
    /// The sentence of the last read that failed.
    pub error: Option<String>,
    pub page_offset: u64,
    pub total: u64,
    /// The link conflict notice, with the label it names.
    pub conflict: Option<String>,
}

impl Section {
    /// The sentence shown instead of rows, when the page has none.
    #[must_use]
    pub fn empty_line(&self) -> Option<String> {
        if !self.loaded || !self.rows.is_empty() {
            return None;
        }
        Some(if !self.search.is_empty() {
            text::checklist_no_match(&self.other_display)
        } else if self.linked_only {
            text::NOTHING_LINKED_YET.to_owned()
        } else {
            text::table_empty(&self.other_display)
        })
    }

    /// "3 linked · 2 to add" as the summary and chip read together.
    #[cfg(test)]
    #[must_use]
    pub fn counts_line(&self) -> String {
        text::link_counts(self.linked, self.to_add, self.to_remove, self.to_update)
    }

    fn has_next(&self) -> bool {
        self.page_offset + u64::from(PAGE_SIZE) < self.total
    }

    fn has_prev(&self) -> bool {
        self.page_offset > 0
    }
}

/// The sections of the sheet the model shows now; none when no object (or
/// create form) is loaded.
#[must_use]
pub fn read(model: &DbmanagerModel) -> Vec<Section> {
    let table = match model.place() {
        Place::Object { table, .. } if matches!(model.object(), Some(ObjectLoad::Loaded(_))) => {
            table
        }
        Place::New { table } => table,
        _ => return Vec::new(),
    };
    let Some(view) = model.table_view(table) else {
        return Vec::new();
    };
    view.many_to_many
        .iter()
        .map(|m| {
            let state = model.m2m(&m.relation);
            let page = state.and_then(|s| s.page.as_ref());
            let staged = model.staged_rows(&m.relation);
            let editable = m.mode != RelationMode::ReadOnly;
            let rows = page.map_or_else(Vec::new, |p| {
                p.items
                    .iter()
                    .map(|o| {
                        let row = staged.iter().find(|s| s.other == o.key);
                        let change = row.map(|s| s.stage);
                        RowData {
                            key: o.key.clone(),
                            label: o.label.clone(),
                            linked: o.linked,
                            stage: change,
                            checked: match change {
                                Some(LinkStage::Add | LinkStage::Update) => true,
                                Some(LinkStage::Remove) => false,
                                None => o.linked,
                            },
                            note: row.and_then(|s| s.removal_note.clone()),
                            link: editable.then(|| page_link(model, m, o)).flatten(),
                        }
                    })
                    .collect()
            });
            let off_page = staged
                .iter()
                .filter(|s| s.off_page())
                .map(|s| StagedData {
                    key: s.other.clone(),
                    label: s.label.clone(),
                    stage: s.stage,
                    note: s.removal_note.clone(),
                    link: editable
                        .then(|| {
                            link_fields::read_row(
                                model,
                                &m.relation,
                                &s.other,
                                &s.label,
                                &m.link_fields,
                                model
                                    .staged_link(&m.relation, &s.other)
                                    .and_then(StagedLink::stored_values),
                            )
                        })
                        .flatten(),
                })
                .collect();
            let other = model.table_view(&m.other_table);
            let counts = model.link_counts(&m.relation);
            Section {
                relation: m.relation.clone(),
                heading: m.heading.clone(),
                other_table: m.other_table.clone(),
                other_display: other
                    .map_or_else(|| m.other_table.clone(), |t| t.display_name.clone()),
                editable,
                searchable: other.is_some_and(|t| t.searchable),
                linked: counts.linked,
                to_add: counts.to_add,
                to_remove: counts.to_remove,
                to_update: counts.to_update,
                search: state.map_or_default(|s| s.search.clone()),
                linked_only: state.is_some_and(|s| s.linked_only),
                rows,
                off_page,
                loaded: page.is_some(),
                loading: state.is_none_or(|s| s.loading),
                error: state
                    .and_then(|s| s.error.as_ref())
                    .map(crate::tools::dbmanager::model::ViewError::copy),
                page_offset: page.map_or(0, |p| u64::from(p.offset)),
                total: page.map_or(0, |p| p.total),
                conflict: model
                    .link_conflict(&m.relation)
                    .map(|c| text::link_conflict(&c.label)),
            }
        })
        .collect()
}

/// The link fields of a page row.
fn page_link(
    model: &DbmanagerModel,
    m: &fm_dbmanager::model::M2mView,
    o: &fm_dbmanager::session::M2mOption,
) -> Option<LinkRow> {
    link_fields::read_row(
        model,
        &m.relation,
        &o.key,
        &o.label,
        &m.link_fields,
        o.link_values.as_deref(),
    )
}

/// The checklists' search inputs, one per relation.
#[derive(Default)]
pub struct Checklists {
    searches: HashMap<String, Search>,
    /// The link-field text inputs.
    links: LinkInputs,
    /// The focus handles of each many-to-many group.
    groups: HashMap<String, GroupHandles>,
    /// The focus handle of each reverse group's container.
    reverse: HashMap<String, FocusHandle>,
}

/// One many-to-many group's focus handles.
#[derive(Clone)]
pub struct GroupHandles {
    /// The disclosure toggle of the viewing group.
    pub toggle: FocusHandle,
    /// The editing group's heading (never a Tab stop).
    pub heading: FocusHandle,
    /// The viewing group's Edit links.
    pub edit: FocusHandle,
    /// The editing group's Done.
    pub done: FocusHandle,
    /// The group's container (never a Tab stop): focus anywhere inside it is
    /// told by `contains_focused`.
    pub container: FocusHandle,
    /// The editing group's checklist editor (never a Tab stop): focus on its
    /// search, a checkbox or a link field is told by `contains_focused`.
    pub editor: FocusHandle,
}

struct Search {
    input: Entity<InputState>,
    _subscription: Subscription,
}

impl Checklists {
    /// Makes an input per relation of the shown table and keeps each showing
    /// the model's search text (a new object starts every relation again).
    pub fn sync(
        &mut self,
        model: &Entity<DbmanagerModel>,
        window: &mut Window,
        cx: &mut gpui::Context<DbmanagerView>,
    ) {
        let sections = read(model.read(cx));
        let wanted: Vec<_> = sections
            .iter()
            .flat_map(|s| {
                let rows = s.rows.iter().map(|r| (&r.key, &r.link));
                let staged = s.off_page.iter().map(|r| (&r.key, &r.link));
                rows.chain(staged)
                    .filter_map(|(key, link)| Some((key, link.as_ref()?)))
                    .flat_map(move |(key, link)| {
                        link.fields.iter().filter_map(move |f| match &f.editor {
                            link_fields::LinkEditor::Line { text, .. } => Some((
                                s.relation.clone(),
                                key.clone(),
                                f.column.clone(),
                                text.clone(),
                            )),
                            _ => None,
                        })
                    })
            })
            .collect();
        self.links.sync(&wanted, window, cx);
        self.links.sync_help(&sections, window, cx);
        let references: Vec<_> = sections
            .iter()
            .flat_map(|s| {
                let rows = s.rows.iter().map(|r| (&r.key, &r.link));
                let staged = s.off_page.iter().map(|r| (&r.key, &r.link));
                rows.chain(staged)
                    .filter_map(|(key, link)| Some((key, link.as_ref()?)))
                    .flat_map(move |(key, link)| {
                        link.fields.iter().filter_map(move |f| match &f.editor {
                            link_fields::LinkEditor::Reference(r) => Some((
                                s.relation.clone(),
                                key.clone(),
                                f.column.clone(),
                                r.picker.as_ref().map_or(0, |p| p.rows.len()),
                            )),
                            _ => None,
                        })
                    })
            })
            .collect();
        self.links.sync_refs(&references, window, cx);
        let relations: Vec<(String, String)> = {
            let m = model.read(cx);
            let (Place::Object { table, .. } | Place::New { table }) = m.place() else {
                return;
            };
            m.table_view(table).map_or_default(|t| {
                t.many_to_many
                    .iter()
                    .map(|r| {
                        let search = m.m2m(&r.relation).map(|s| s.search.clone());
                        (r.relation.clone(), search.unwrap_or_default())
                    })
                    .collect()
            })
        };
        self.sync_groups(relations.iter().map(|(r, _)| r.as_str()), cx);
        for (relation, search) in relations {
            if let Some(existing) = self.searches.get(&relation) {
                if existing.input.read(cx).value().as_ref() != search {
                    existing
                        .input
                        .update(cx, |s, cx| s.set_value(search, window, cx));
                }
                continue;
            }
            let input = cx.new(|cx| InputState::new(window, cx));
            if !search.is_empty() {
                input.update(cx, |s, cx| s.set_value(search, window, cx));
            }
            let name = relation.clone();
            let subscription = cx.subscribe_in(
                &input,
                window,
                move |this, state, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        let typed = state.read(cx).value().to_string();
                        this.model.update(cx, |m, cx| {
                            let Some(s) = m.m2m(&name) else { return };
                            if s.search != typed {
                                let linked_only = s.linked_only;
                                m.set_m2m_query(&name, &typed, linked_only, 0, cx);
                            }
                        });
                    }
                },
            );
            self.searches.insert(
                relation,
                Search {
                    input,
                    _subscription: subscription,
                },
            );
        }
    }

    /// The Change\u{2026} button's focus handle of a reference link field.
    #[must_use]
    pub fn trigger(
        &self,
        relation: &str,
        other: &ObjectKey,
        field: &str,
    ) -> Option<&gpui::FocusHandle> {
        self.links.trigger(relation, other, field)
    }

    /// Focus is inside some link picker's popover.
    #[must_use]
    pub fn picker_has_focus(&self, window: &Window, cx: &App) -> bool {
        self.links.picker_has_focus(window, cx)
    }

    /// The focus handles of a many-to-many group (made in `sync`).
    #[must_use]
    pub fn group(&self, relation: &str) -> Option<&GroupHandles> {
        self.groups.get(relation)
    }

    /// Makes the focus handles of each many-to-many group.
    fn sync_groups<'a>(
        &mut self,
        relations: impl Iterator<Item = &'a str>,
        cx: &mut gpui::Context<DbmanagerView>,
    ) {
        for relation in relations {
            self.groups
                .entry(relation.to_owned())
                .or_insert_with(|| GroupHandles {
                    toggle: cx.focus_handle(),
                    edit: cx.focus_handle(),
                    done: cx.focus_handle(),
                    heading: cx.focus_handle().tab_stop(false),
                    container: cx.focus_handle().tab_stop(false),
                    editor: cx.focus_handle().tab_stop(false),
                });
        }
    }

    /// Makes a container handle per reverse relation of the shown object.
    /// They are kept (the schema has few), so focus that was in a group that
    /// hid while the object was read again is still noticed.
    pub fn sync_reverse<'a>(
        &mut self,
        relations: impl Iterator<Item = &'a str>,
        cx: &mut gpui::Context<DbmanagerView>,
    ) {
        for relation in relations {
            self.reverse
                .entry(relation.to_owned())
                .or_insert_with(|| cx.focus_handle().tab_stop(false));
        }
    }

    /// Every many-to-many group's handles, by relation.
    pub fn groups(&self) -> impl Iterator<Item = (&String, &GroupHandles)> {
        self.groups.iter()
    }

    /// Every reverse group's container handle, by relation.
    pub fn reverse_handles(&self) -> impl Iterator<Item = (&String, &FocusHandle)> {
        self.reverse.iter()
    }

    /// How many link fields have a help focus handle (tests).
    #[cfg(test)]
    pub(super) fn help_handle_count(&self) -> usize {
        self.links.help_len()
    }

    /// A reverse group's container handle.
    #[must_use]
    pub fn reverse_handle(&self, relation: &str) -> Option<&FocusHandle> {
        self.reverse.get(relation)
    }

    /// The search input's state of `relation`.
    #[must_use]
    pub fn search(&self, relation: &str) -> Option<&Entity<InputState>> {
        self.searches.get(relation).map(|s| &s.input)
    }
}

/// Runs `f` on the model of `entity`'s view.
fn with_model(
    entity: &Entity<DbmanagerView>,
    cx: &mut App,
    f: impl FnOnce(&mut DbmanagerModel, &mut gpui::Context<DbmanagerModel>),
) {
    entity.update(cx, |v, cx| v.model.update(cx, f));
}

/// Reads `relation`'s query again with `change` applied to `(search,
/// linked_only, offset)`.
fn requery(
    entity: &Entity<DbmanagerView>,
    relation: &str,
    cx: &mut App,
    change: impl FnOnce(&mut String, &mut bool, &mut u64),
) {
    with_model(entity, cx, |m, cx| {
        let Some(s) = m.m2m(relation) else { return };
        let (mut search, mut linked_only, mut offset) = (s.search.clone(), s.linked_only, s.offset);
        change(&mut search, &mut linked_only, &mut offset);
        m.set_m2m_query(relation, &search, linked_only, offset, cx);
    });
}

/// Moves one page; the offset stays inside what the last read found.
fn page(entity: &Entity<DbmanagerView>, relation: &str, forward: bool, cx: &mut App) {
    let step = u64::from(PAGE_SIZE);
    requery(entity, relation, cx, |_, _, offset| {
        *offset = if forward {
            *offset + step
        } else {
            offset.saturating_sub(step)
        };
    });
}

/// The editor of one relation, without a header: the group's heading row
/// (in `linked_objects.rs`) comes above it.
pub fn editor(
    entity: &Entity<DbmanagerView>,
    section: &Section,
    checklists: &Checklists,
    data: &Data,
    cx: &App,
) -> gpui::AnyElement {
    let relation = section.relation.clone();
    let name = format!("db-m2m-{relation}");
    let toolbar = toolbar(entity, section, checklists, cx);
    let notice = section.conflict.clone().map(|message| {
        let (reapply, discard) = (entity.clone(), entity.clone());
        let (a, b) = (relation.clone(), relation.clone());
        let banner = Banner::new(Tone::Warn, message).id(SharedString::from(format!(
            "db-m2m-{relation}-conflict-banner"
        )));
        banner.action(
            h_flex()
                .flex_wrap()
                .gap(px(SPACE_2))
                .child(
                    button(
                        SharedString::from(format!("db-m2m-{relation}-reapply")),
                        text::LINK_REAPPLY,
                    )
                    .tooltip(text::LINK_REAPPLY_TOOLTIP)
                    .on_click(move |_, _, cx| {
                        let a = a.clone();
                        with_model(&reapply, cx, move |m, cx| m.reapply_link(&a, cx));
                    })
                    .debug_selector(format!("db-m2m-{relation}-reapply"))
                    .tag(format!("db-m2m-{relation}-reapply")),
                )
                .child(
                    button(
                        SharedString::from(format!("db-m2m-{relation}-discard")),
                        text::LINK_DISCARD,
                    )
                    .tooltip(text::LINK_DISCARD_TOOLTIP)
                    .on_click(move |_, _, cx| {
                        let b = b.clone();
                        with_model(&discard, cx, move |m, cx| m.discard_link(&b, cx));
                    })
                    .debug_selector(format!("db-m2m-{relation}-discard"))
                    .tag(format!("db-m2m-{relation}-discard")),
                ),
        )
    });
    // A failed read: its sentence and Try again, directly under the toolbar.
    let error = section
        .error
        .as_ref()
        .filter(|_| !section.loading)
        .map(|e| error_block(entity, section, e));
    let not_saved = (!section.off_page.is_empty())
        .then(|| not_saved_group(entity, section, checklists, data, cx));
    let rows = rows(entity, section, checklists, data, cx);
    let (page_entity, page_entity_up) = (entity.clone(), entity.clone());
    let (down, up) = (relation.clone(), relation.clone());
    let list = v_flex()
        .units()
        .id(SharedString::from(format!("db-m2m-{relation}-list")))
        .role(Role::List)
        .aria_label(section.heading.clone())
        .key_context(CONTEXT)
        .on_action(move |_: &RowPageDown, _, cx| {
            if section_can_page(&page_entity, &down, true, cx) {
                page(&page_entity, &down, true, cx);
            }
        })
        .on_action(move |_: &RowPageUp, _, cx| {
            if section_can_page(&page_entity_up, &up, false, cx) {
                page(&page_entity_up, &up, false, cx);
            }
        })
        .w_full()
        .when(!section.rows.is_empty(), |d| {
            d.border_t_1().border_color(palette(cx).border)
        })
        .children(rows);
    let debug = name.clone();
    v_flex()
        .units()
        .id(SharedString::from(name.clone()))
        .role(Role::Group)
        .aria_label(section.heading.clone())
        .when_some(checklists.group(&relation), |d, f| d.track_focus(&f.editor))
        .w_full()
        .gap(px(SPACE_2))
        .children(notice)
        .children(not_saved)
        .child(toolbar)
        .children(error)
        .child(list)
        .debug_selector(move || debug.clone())
        .tag(name)
        .into_any_element()
}

/// `PageUp` and `PageDown` move only when the page exists.
fn section_can_page(
    entity: &Entity<DbmanagerView>,
    relation: &str,
    forward: bool,
    cx: &App,
) -> bool {
    let model = entity.read(cx).model.read(cx);
    model.m2m(relation).is_some_and(|s| {
        s.page.as_ref().is_some_and(|p| {
            if forward {
                u64::from(p.offset) + u64::from(PAGE_SIZE) < p.total
            } else {
                p.offset > 0
            }
        })
    })
}

/// Search, Linked only and the pager.
#[expect(clippy::too_many_lines, reason = "three controls, each a short chain")]
fn toolbar(
    entity: &Entity<DbmanagerView>,
    section: &Section,
    checklists: &Checklists,
    _cx: &App,
) -> impl IntoElement {
    let relation = section.relation.clone();
    let search = section
        .searchable
        .then(|| checklists.searches.get(&relation))
        .flatten()
        .map(|s| {
            let id = format!("db-m2m-{relation}-search");
            div()
                .flex_1()
                .min_w(px(160.0))
                .child(
                    text_input(&s.input)
                        .label(text::search_placeholder(&section.other_display))
                        .prefix(
                            div()
                                .debug_selector(|| "db-m2m-search-icon".to_string())
                                .child(icon(IconName::Search)),
                        ),
                )
                .debug_selector({
                    let id = id.clone();
                    move || id.clone()
                })
                .tag(id)
        });
    let linked_only = {
        let (entity, relation) = (entity.clone(), relation.clone());
        let id = format!("db-m2m-{relation}-linked-only");
        div()
            .flex_none()
            .child(
                checkbox(
                    SharedString::from(id.clone()),
                    text::LINKED_ONLY,
                    if section.linked_only {
                        CheckState::Checked
                    } else {
                        CheckState::Unchecked
                    },
                )
                .on_change(move |next, _, cx| {
                    requery(&entity, &relation, cx, |_, linked_only, offset| {
                        *linked_only = next == CheckState::Checked;
                        *offset = 0;
                    });
                }),
            )
            .debug_selector({
                let id = id.clone();
                move || id.clone()
            })
            .tag(id)
    };
    let step = |suffix: &'static str,
                label: &'static str,
                tip: &'static str,
                reason: &'static str,
                name: IconName,
                enabled: bool,
                forward: bool| {
        let (entity, relation) = (entity.clone(), relation.clone());
        let id = format!("db-m2m-{relation}-{suffix}");
        button(SharedString::from(id.clone()), label)
            .quiet()
            .icon_only(name, tip)
            .accessible_name(label)
            .disabled(!enabled)
            .reason(Some(reason))
            .on_click(move |_, _, cx| page(&entity, &relation, forward, cx))
            .debug_selector(id.clone())
            .tag(id)
    };
    let last = section.page_offset + section.rows.len() as u64;
    let pager = h_flex()
        .flex_none()
        .items_center()
        .gap(px(SPACE_1))
        .children((section.loaded && !section.rows.is_empty()).then(|| {
            tabular(div().child(small_muted(text::page_range(
                section.page_offset + 1,
                last,
                section.total,
            ))))
        }))
        .when(section.loading && section.loaded, |d| {
            d.child(small_muted(text::LOADING_MORE))
        })
        .child(step(
            "prev",
            text::PREVIOUS_PAGE,
            text::PREVIOUS_PAGE_TOOLTIP,
            text::FIRST_PAGE,
            IconName::ChevronLeft,
            section.has_prev(),
            false,
        ))
        .child(step(
            "next",
            text::NEXT_PAGE,
            text::NEXT_PAGE_TOOLTIP,
            text::LAST_PAGE,
            IconName::ChevronRight,
            section.has_next(),
            true,
        ));
    h_flex()
        .flex_wrap()
        .items_center()
        .gap(px(SPACE_2))
        .children(search)
        .child(linked_only)
        .child(div().flex_1().min_w_0())
        .child(pager)
}

/// The staged rows that are not on the page.
fn not_saved_group(
    entity: &Entity<DbmanagerView>,
    section: &Section,
    checklists: &Checklists,
    data: &Data,
    cx: &App,
) -> impl IntoElement {
    let p = *palette(cx);
    v_flex()
        .units()
        .w_full()
        // The parent's gap and this make SPACE_3 before the toolbar.
        .pb(px(SPACE_3 - SPACE_2))
        .child(
            div()
                .py(px(SPACE_1))
                .text_size(px(FONT_SIZE_SM * REM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text)
                .child(tagged_text(
                    format!("db-m2m-{}-off-page-heading", section.relation),
                    text::off_page_heading(section.off_page.len()),
                )),
        )
        .child(
            v_flex()
                .units()
                .w_full()
                .border_t_1()
                .border_color(p.border)
                .children(section.off_page.iter().enumerate().map(|(n, s)| {
                    let id = RowId {
                        relation: &section.relation,
                        n: &format!("staged-{n}"),
                    };
                    row_frame(
                        format!("db-m2m-{}-staged-{n}", section.relation),
                        label_text(&s.label, s.stage == LinkStage::Remove),
                        Some(s.stage),
                        s.note.as_deref(),
                        LinkParts::new(entity, &id, &s.key, s.link.as_ref(), checklists, data, cx),
                        vec![undo_button(
                            entity,
                            section,
                            &UndoTarget {
                                key: &s.key,
                                label: &s.label,
                                stage: s.stage,
                            },
                            &format!("off-{n}"),
                            data,
                        )],
                        cx,
                    )
                })),
        )
        .debug_selector({
            let id = format!("db-m2m-{}-not-saved", section.relation);
            move || id.clone()
        })
}

fn stage_tag(stage: LinkStage) -> gpui::AnyElement {
    let label = match stage {
        LinkStage::Add => text::LINK_WILL_BE_ADDED,
        LinkStage::Update => text::LINK_EDITED,
        LinkStage::Remove => text::LINK_WILL_BE_REMOVED,
    };
    let icon = match stage {
        LinkStage::Add => IconName::Plus,
        LinkStage::Update => IconName::Pencil,
        LinkStage::Remove => IconName::Minus,
    };
    tag(label, Some(icon)).into_any_element()
}

/// The row an Undo button reverts.
struct UndoTarget<'a> {
    key: &'a ObjectKey,
    label: &'a str,
    stage: LinkStage,
}

fn undo_button(
    entity: &Entity<DbmanagerView>,
    section: &Section,
    target: &UndoTarget<'_>,
    n: &str,
    data: &Data,
) -> gpui::AnyElement {
    let (entity, relation, key) = (entity.clone(), section.relation.clone(), target.key.clone());
    let tooltip = match target.stage {
        LinkStage::Add => text::undo_add_tooltip(target.label),
        LinkStage::Remove => text::undo_remove_tooltip(target.label),
        LinkStage::Update => text::undo_edit_tooltip(target.label),
    };
    let id = format!("db-m2m-{}-undo-{n}", section.relation);
    button(SharedString::from(id.clone()), text::LINK_UNDO)
        .quiet()
        .icon(IconName::Undo)
        .tooltip(tooltip)
        .reason(data.saving.then_some(text::REASON_SAVING))
        .disabled(data.saving)
        .on_click(move |_, _, cx| {
            let (relation, key) = (relation.clone(), key.clone());
            with_model(&entity, cx, move |m, cx| m.undo_link(&relation, &key, cx));
        })
        .debug_selector(id.clone())
        .tag(id)
        .into_any_element()
}

/// A row's frame: 32 px minimum, a rule under it, `lead` and the stage tag
/// in the label cell, the trailing parts after, the removal note below.
fn row_frame(
    id: String,
    lead: gpui::AnyElement,
    stage: Option<LinkStage>,
    note: Option<&str>,
    link: LinkParts,
    trailing: Vec<gpui::AnyElement>,
    cx: &App,
) -> gpui::AnyElement {
    let p = *palette(cx);
    v_flex()
        .units()
        .id(SharedString::from(id.clone()))
        .w_full()
        .border_b_1()
        .border_color(p.border)
        .child(
            // The link fields follow the label (and its checkbox) in the Tab
            // order and wrap under it when the sheet is narrow.
            h_flex()
                .units()
                .w_full()
                .min_h(px(ROW_HEIGHT))
                .flex_wrap()
                .items_center()
                .gap_x(px(SPACE_2))
                .child(
                    h_flex()
                        .flex_1()
                        .min_w(px(LABEL_MIN_WIDTH))
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(SPACE_2))
                        .child(lead)
                        .children(stage.map(|stage| {
                            div().child(stage_tag(stage)).debug_selector({
                                let id = format!("{id}-stage");
                                move || id.clone()
                            })
                        }))
                        .debug_selector({
                            let id = format!("{id}-label");
                            move || id.clone()
                        }),
                )
                .children(link.fields)
                .child(h_flex().items_center().gap(px(SPACE_2)).children(trailing)),
        )
        .children(link.hints)
        .children(link.issues)
        .children(note.map(|n| div().pb(px(SPACE_1)).child(small_muted(n.to_owned()))))
        .debug_selector({
            let id = id.clone();
            move || id.clone()
        })
        .tag(id)
        .into_any_element()
}

/// A row's link-field parts: the editors, and the issues under the row.
struct LinkParts {
    fields: Option<gpui::AnyElement>,
    hints: Option<gpui::AnyElement>,
    issues: Option<gpui::AnyElement>,
}

impl LinkParts {
    fn new(
        entity: &Entity<DbmanagerView>,
        id: &RowId<'_>,
        other: &ObjectKey,
        link: Option<&LinkRow>,
        checklists: &Checklists,
        data: &Data,
        cx: &App,
    ) -> Self {
        Self {
            fields: link.and_then(|l| {
                link_fields::fields(entity, id, other, l, &checklists.links, data.saving, cx)
            }),
            hints: link.and_then(|l| link_fields::hints(id, l)),
            issues: link.and_then(|l| link_fields::issues(id, l, cx)),
        }
    }
}

/// A label, struck through when its link is to be removed.
fn label_text(label: &str, struck: bool) -> gpui::AnyElement {
    div()
        .when(struck, gpui::Styled::line_through)
        .child(body(label.to_owned()))
        .into_any_element()
}

/// The page's rows, or the state that stands for them.
fn rows(
    entity: &Entity<DbmanagerView>,
    section: &Section,
    checklists: &Checklists,
    data: &Data,
    cx: &App,
) -> Vec<gpui::AnyElement> {
    if !section.loaded {
        if section.error.is_some() && !section.loading {
            // The error block sits under the toolbar, not among the rows.
            return Vec::new();
        }
        return vec![v_flex()
            .id(SharedString::from(format!(
                "db-m2m-{}-loading",
                section.relation
            )))
            .role(Role::Status)
            .aria_label(text::LOADING)
            .w_full()
            .children((0..SKELETON_ROWS).map(|i| {
                div().h(px(ROW_HEIGHT)).flex().items_center().child(
                    div()
                        .w_full()
                        .child(skeleton_bar(if i % 2 == 0 { 0.6 } else { 0.4 }, false)),
                )
            }))
            .debug_selector({
                let id = format!("db-m2m-{}-loading", section.relation);
                move || id.clone()
            })
            .into_any_element()];
    }
    let mut out: Vec<gpui::AnyElement> = Vec::new();
    if let Some(line) = section.empty_line() {
        out.push(
            div()
                .py(px(SPACE_2))
                .child(muted(line))
                .debug_selector({
                    let id = format!("db-m2m-{}-empty", section.relation);
                    move || id.clone()
                })
                .into_any_element(),
        );
    }
    out.extend(
        section
            .rows
            .iter()
            .enumerate()
            .map(|(n, row)| page_row(entity, section, checklists, n, row, data, cx)),
    );
    out
}

/// The failed read: its sentence and Try again.
fn error_block(entity: &Entity<DbmanagerView>, section: &Section, error: &str) -> gpui::AnyElement {
    let (entity, relation) = (entity.clone(), section.relation.clone());
    let id = format!("db-m2m-{relation}-retry");
    v_flex()
        .items_start()
        .gap(px(SPACE_1))
        .py(px(SPACE_2))
        .child(small_muted(error.to_owned()))
        .child(
            button(SharedString::from(id.clone()), text::TRY_AGAIN)
                .tooltip(text::LIST_READ_RETRY_TOOLTIP)
                .on_click(move |_, _, cx| {
                    requery(&entity, &relation, cx, |_, _, _| {});
                })
                .debug_selector(id.clone())
                .tag(id),
        )
        .into_any_element()
}

/// A row of the page: a checkbox (editable relation) or the linked status.
fn page_row(
    entity: &Entity<DbmanagerView>,
    section: &Section,
    checklists: &Checklists,
    n: usize,
    row: &RowData,
    data: &Data,
    cx: &App,
) -> gpui::AnyElement {
    let relation = &section.relation;
    let struck = row.stage == Some(LinkStage::Remove);
    let open = row.linked.then(|| {
        let (entity, table, key) = (entity.clone(), section.other_table.clone(), row.key.clone());
        let oid = format!("db-m2m-{relation}-open-{n}");
        button(SharedString::from(oid.clone()), text::OPEN_ACTION)
            .quiet()
            .tooltip(text::open_object_label(&row.label, &section.other_display))
            .on_click(move |_, _, cx| {
                let (table, key) = (table.clone(), key.clone());
                with_model(&entity, cx, move |m, cx| m.open_object(&table, key, cx));
            })
            .debug_selector(oid.clone())
            .tag(oid)
            .into_any_element()
    });
    let lead = if section.editable {
        let (entity, relation, key) = (entity.clone(), relation.clone(), row.key.clone());
        let cid = format!("db-m2m-{}-check-{n}", section.relation);
        div()
            .when(struck, gpui::Styled::line_through)
            .child(
                checkbox(
                    SharedString::from(cid.clone()),
                    row.label.clone(),
                    if row.checked {
                        CheckState::Checked
                    } else {
                        CheckState::Unchecked
                    },
                )
                .disabled(data.saving)
                .on_change(move |_, _, cx| {
                    let (relation, key) = (relation.clone(), key.clone());
                    with_model(&entity, cx, move |m, cx| m.toggle_link(&relation, &key, cx));
                }),
            )
            .debug_selector({
                let cid = cid.clone();
                move || cid.clone()
            })
            .tag(cid)
            .into_any_element()
    } else {
        label_text(&row.label, false)
    };
    let mut trailing: Vec<gpui::AnyElement> = Vec::new();
    if !section.editable && row.linked {
        trailing.push(
            h_flex()
                .gap(px(SPACE_1))
                .items_center()
                .child(icon(IconName::Check))
                .child(small_muted(text::LINKED))
                .into_any_element(),
        );
    }
    if let Some(stage) = row.stage {
        trailing.push(undo_button(
            entity,
            section,
            &UndoTarget {
                key: &row.key,
                label: &row.label,
                stage,
            },
            &n.to_string(),
            data,
        ));
    }
    trailing.extend(open);
    let id = RowId {
        relation,
        n: &n.to_string(),
    };
    row_frame(
        format!("db-m2m-{relation}-row-{n}"),
        lead,
        row.stage,
        row.note.as_deref(),
        LinkParts::new(
            entity,
            &id,
            &row.key,
            row.link.as_ref(),
            checklists,
            data,
            cx,
        ),
        trailing,
        cx,
    )
}
