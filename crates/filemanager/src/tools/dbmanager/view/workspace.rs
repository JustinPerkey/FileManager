//! The workspace below the session: one, two or three panes by width, over a
//! plain-data copy of what the model shows (so building the panes never holds
//! a borrow of the model).

use std::collections::HashMap;

use fm_dbmanager::config::TableMode;
use fm_dbmanager::session::ObjectKey;
use gpui::prelude::*;
use gpui::{div, px, relative, AnyElement, Entity, FocusHandle, Role, ScrollAnchor, ScrollHandle};
use gpui_component::h_flex;

use super::checklist::{self, Checklists, Section};
use super::conflict::ConflictData;
use super::error_summary::{self, SummaryItem};
use super::linked_objects::LinkedData;
use super::save_bar::{SaveBarData, SectionKey};
use super::values::{Body, FieldInputs};
use super::{object_list, sheet, table_nav, DbmanagerView};
use crate::tools::dbmanager::model::{DbmanagerModel, ObjectLoad, Place};
use crate::tools::dbmanager::text;
use fm_ui::probe::Tag as _;
use fm_ui::theme::palette;
use fm_ui::theme::tokens::SPACE_5;
use fm_ui::widgets::Disclosure;

/// The shell's sidebar: 12rem, at most 40% of the window.
const SIDEBAR_WIDTH: f32 = 192.0;
const SIDEBAR_SHARE: f32 = 0.4;
/// The tool view's own horizontal padding on both sides.
const PADDING: f32 = SPACE_5 * 2.0;
/// Three panes from this workspace width.
pub const THREE_PANES_FROM: f32 = 1088.0;
/// Two panes from this workspace width.
pub const TWO_PANES_FROM: f32 = 736.0;
pub const TABLES_WIDTH: f32 = 192.0;
pub const LIST_WIDTH: f32 = 288.0;

/// How many panes show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panes {
    One,
    Two,
    Three,
}

/// The workspace's width for a window `viewport` wide.
#[must_use]
pub fn workspace_width(viewport: f32) -> f32 {
    viewport - SIDEBAR_WIDTH.min(viewport * SIDEBAR_SHARE) - PADDING
}

/// The pane count for a window `viewport` wide.
#[must_use]
pub fn panes_for(viewport: f32) -> Panes {
    let w = workspace_width(viewport);
    if w >= THREE_PANES_FROM {
        Panes::Three
    } else if w >= TWO_PANES_FROM {
        Panes::Two
    } else {
        Panes::One
    }
}

/// The sheet pane's content width (the pane less its padding) for a window
/// `viewport` wide showing `panes`.
#[must_use]
pub fn sheet_width(viewport: f32, panes: Panes) -> f32 {
    let w = workspace_width(viewport);
    let pane = match panes {
        Panes::One => w,
        Panes::Two => w - LIST_WIDTH,
        Panes::Three => w - TABLES_WIDTH - LIST_WIDTH,
    };
    pane - 2.0 * fm_ui::theme::tokens::SPACE_4
}

/// One table in the nav.
#[derive(Clone)]
pub struct NavItem {
    pub name: String,
    pub label: String,
    pub read_only: bool,
    /// The config's description: the item's tooltip.
    pub description: Option<String>,
}

/// One row of the object list.
#[derive(Clone)]
pub struct Row {
    pub key: ObjectKey,
    pub label: String,
}

/// The object list of the current table.
#[derive(Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts the list draws"
)]
pub struct ListData {
    pub table: String,
    pub display: String,
    pub lookup: bool,
    pub searchable: bool,
    /// The New button's label ("New author"); `None` when the table cannot
    /// create now.
    pub new_label: Option<String>,
    pub search: String,
    pub offset: u64,
    pub rows: Vec<Row>,
    /// A page has been read.
    pub loaded: bool,
    pub page_offset: u64,
    pub total: u64,
    pub loading: bool,
    /// The sentence of a first load that failed.
    pub error: Option<String>,
    /// The row of the current object.
    pub current: Option<usize>,
}

/// What the sheet shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SheetKind {
    /// A table place: no object chosen.
    None,
    /// A new object's form.
    New,
    /// A new-object place with no draft: the table can no longer create
    /// objects (a reload closed it, or history returned to it).
    CreateClosed,
    Loading,
    Gone,
    Loaded,
    /// The read failed: the banner says so.
    Failed,
}

/// Everything the panes draw.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts the panes draw"
)]
pub struct Data {
    pub tables: Vec<NavItem>,
    /// The current place's table, listed or not.
    pub table: Option<String>,
    pub table_display: Option<String>,
    pub lookup: bool,
    pub can_create: bool,
    pub current_nav: Option<usize>,
    pub list: Option<ListData>,
    pub sheet: SheetKind,
    pub object_label: Option<String>,
    pub can_back: bool,
    pub can_forward: bool,
    pub back_to: String,
    pub forward_to: String,
    pub place: Place,
    /// The loaded object's sheet.
    pub body: Option<Body>,
    /// The sentence and detail of an object read that failed.
    pub failed: Option<Failure>,
    /// The object's read failed and can be read again (the failed sheet's Try again).
    pub can_retry: bool,
    /// A save runs: navigation is refused, with the reason on show.
    pub saving: bool,
    /// A model request is in flight (a save, a re-read, a list read).
    pub busy: bool,
    /// The save bar's content; `None` when nothing on the sheet is editable.
    pub save: Option<SaveBarData>,
    /// The "creating closed" sheet's words.
    pub create_closed: Option<CreateClosed>,
    /// The object conflict panel's content.
    pub conflict: Option<ConflictData>,
    /// Every issue of the draft shown now (the error summary's items).
    pub summary: Vec<SummaryItem>,
    /// What the sheet header's Delete button needs.
    pub delete: super::delete::HeaderState,
    /// One checklist per many-to-many relation of the shown object.
    pub checklists: Vec<Section>,
    /// The Linked objects section's groups.
    pub linked: LinkedData,
}

/// A new-object place with no draft: what the sheet says.
#[derive(Clone)]
pub struct CreateClosed {
    /// The table's display name (the heading's eyebrow), when it is known.
    pub eyebrow: Option<String>,
    /// "New object" (or "New author").
    pub title: String,
    /// Why the table is read-only, when it is.
    pub reason: Option<String>,
}

/// An object read that failed.
#[derive(Clone)]
pub struct Failure {
    pub message: String,
    pub detail: String,
}

impl Data {
    #[expect(
        clippy::too_many_lines,
        reason = "one read of the model into plain data"
    )]
    pub fn read(model: &DbmanagerModel) -> Self {
        let place = model.place().clone();
        let tables: Vec<NavItem> = model
            .listed_tables()
            .into_iter()
            .map(|t| NavItem {
                name: t.name.clone(),
                label: t.display_name.clone(),
                read_only: t.mode == TableMode::ReadOnly,
                description: t.description.clone(),
            })
            .collect();
        let table = match &place {
            Place::Tables => None,
            Place::Table { table } | Place::Object { table, .. } | Place::New { table } => {
                model.table_view(table).map(|t| t.name.clone())
            }
        };
        let view = table.as_deref().and_then(|t| model.table_view(t));
        let table_display = view.map(|t| t.display_name.clone());
        let lookup = view.is_some_and(|t| t.mode == TableMode::Pickable);
        let current_nav = table
            .as_deref()
            .and_then(|t| tables.iter().position(|i| i.name == t));
        let current_key = match &place {
            Place::Object { key, .. } => Some(key),
            _ => None,
        };
        let list = view.map(|t| {
            let state = model.list_state(&t.name);
            let page = state.and_then(|s| s.page.as_ref());
            let rows: Vec<Row> = page.map_or_else(Vec::new, |p| {
                p.items
                    .iter()
                    .map(|i| Row {
                        key: i.key.clone(),
                        label: i.label.clone(),
                    })
                    .collect()
            });
            let loading = state.is_none_or(|s| s.loading);
            let error = state
                .and_then(|s| s.error.as_ref())
                .map(crate::tools::dbmanager::model::ViewError::copy);
            ListData {
                table: t.name.clone(),
                display: t.display_name.clone(),
                lookup: t.mode == TableMode::Pickable,
                searchable: t.searchable,
                new_label: model
                    .can_create(&t.name)
                    .then(|| text::new_button(t.object_name.as_deref())),
                search: state.map_or_default(|s| s.search.clone()),
                offset: state.map_or(0, |s| s.offset),
                current: current_key.and_then(|k| rows.iter().position(|r| &r.key == k)),
                rows,
                loaded: page.is_some(),
                page_offset: page.map_or(0, |p| u64::from(p.offset)),
                total: page.map_or(0, |p| p.total),
                loading,
                error,
            }
        });
        let sheet = match &place {
            Place::Tables | Place::Table { .. } => SheetKind::None,
            Place::New { table } => {
                if model
                    .draft()
                    .is_some_and(|d| d.is_new() && d.table() == table)
                {
                    SheetKind::New
                } else {
                    SheetKind::CreateClosed
                }
            }
            Place::Object { .. } => match model.object() {
                Some(ObjectLoad::Loaded(_)) => SheetKind::Loaded,
                Some(ObjectLoad::Gone) => SheetKind::Gone,
                Some(ObjectLoad::Failed) => SheetKind::Failed,
                Some(ObjectLoad::Loading) | None => SheetKind::Loading,
            },
        };
        let object_label = match (&place, model.object()) {
            (Place::Object { .. }, Some(ObjectLoad::Loaded(v))) if !v.label.is_empty() => {
                Some(v.label.clone())
            }
            (Place::Object { label, .. }, _) if !label.is_empty() => Some(label.clone()),
            _ => None,
        };
        let name = |p: Option<&Place>| p.map_or_default(|p| place_name(model, p));
        let body = super::values::read_body(model);
        let checklists = checklist::read(model);
        let linked = LinkedData::read(model, &checklists, body.as_ref());
        let (back_to, forward_to) = (name(model.back_place()), name(model.forward_place()));
        Self {
            tables,
            table,
            table_display,
            lookup,
            can_create: view.is_some_and(|t| t.can_create),
            current_nav,
            list,
            sheet,
            object_label,
            can_back: model.can_back(),
            can_forward: model.can_forward(),
            back_to,
            forward_to,
            place,
            save: SaveBarData::read_with(model, body.as_ref()),
            body,
            failed: (sheet == SheetKind::Failed).then(|| {
                model.error().map_or_else(
                    || Failure {
                        message: text::UNEXPECTED.to_owned(),
                        detail: String::new(),
                    },
                    |e| Failure {
                        message: e.copy(),
                        detail: e.detail().to_owned(),
                    },
                )
            }),
            can_retry: model.can_retry_object(),
            saving: model.saving(),
            busy: model.busy(),
            create_closed: match model.place() {
                Place::New { table } if sheet == SheetKind::CreateClosed => Some(CreateClosed {
                    eyebrow: model.table_view(table).map(|t| t.display_name.clone()),
                    title: model.draft_label(),
                    reason: model.table_read_only_reason(table),
                }),
                _ => None,
            },
            conflict: ConflictData::read(model),
            summary: error_summary::read(model),
            delete: super::delete::HeaderState::read(model),
            checklists,
            linked,
        }
    }
}

/// How a place is named in the Back and Forward tooltips.
pub(super) fn place_name(model: &DbmanagerModel, place: &Place) -> String {
    let display = |table: &str| {
        model
            .table_view(table)
            .map_or_else(|| table.to_owned(), |t| t.display_name.clone())
    };
    match place {
        Place::Tables => text::TABLES_PLACE.to_owned(),
        Place::Table { table } | Place::New { table } => display(table),
        Place::Object { table, label, .. } => {
            if label.is_empty() {
                display(table)
            } else {
                label.clone()
            }
        }
    }
}

/// The focus handles the panes use.
pub struct Handles<'a> {
    pub nav: &'a FocusHandle,
    pub list: &'a FocusHandle,
    pub list_heading: &'a FocusHandle,
    pub sheet: &'a FocusHandle,
    /// The error summary.
    pub summary: &'a FocusHandle,
    /// The save bar's Save and Discard changes buttons.
    pub save: &'a FocusHandle,
    pub discard: &'a FocusHandle,
    /// Add link to\u{2026}'s trigger.
    pub add_link: &'a FocusHandle,
    /// The Fields section's heading.
    pub fields_heading: &'a FocusHandle,
    /// The save bar's jump links.
    pub jumps: &'a HashMap<SectionKey, FocusHandle>,
    /// The sheet's scroll container.
    pub scroll: &'a ScrollHandle,
    /// The scroll targets of the jump links.
    pub anchors: &'a HashMap<SectionKey, ScrollAnchor>,
}

/// What the view drew, for F6 and the focus hints.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts the view drew"
)]
pub struct Shown {
    pub nav: bool,
    pub list: bool,
    pub sheet: bool,
    /// The sheet shows its loading state (no heading yet).
    pub sheet_loading: bool,
}

/// What the panes need from the view's state.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts the panes draw"
)]
pub struct State<'a> {
    pub panes: Panes,
    pub nav_open: bool,
    pub nav_cursor: usize,
    pub nav_focused: bool,
    pub list_cursor: usize,
    pub list_focused: bool,
    pub search: &'a Entity<gpui_component::input::InputState>,
    pub inputs: &'a FieldInputs,
    /// The checklists' search inputs.
    pub checklist: &'a Checklists,
    /// The sheet pane's content width.
    pub sheet_width: f32,
    /// A refused save asked for the error summary and it still has items.
    pub summary_open: bool,
}

/// The workspace element and what it shows.
#[expect(
    clippy::too_many_lines,
    reason = "one match over the pane counts, each building its panes"
)]
pub fn workspace(
    entity: &Entity<DbmanagerView>,
    data: &Data,
    state: &State,
    handles: &Handles,
    cx: &gpui::App,
) -> (AnyElement, Shown) {
    let p = *palette(cx);
    let tables = || {
        table_nav::table_nav(
            entity,
            data,
            state.nav_cursor,
            state.nav_focused,
            handles.nav,
            cx,
        )
    };
    let list =
        || object_list::object_list(entity, data, state, handles.list, handles.list_heading, cx);
    let sheet = || sheet::sheet(entity, data, state, handles, cx);
    // A pane scrolls on its own, except the list pane: its rows scroll and
    // the pager stays below them.
    let pane = |id: &'static str, width: Option<f32>, scroll: bool| {
        div()
            .id(id)
            .h_full()
            .min_h_0()
            .when(scroll, gpui::StatefulInteractiveElement::overflow_y_scroll)
            .when(!scroll, gpui::Styled::overflow_hidden)
            .bg(p.surface)
            .when_some(width, |d, w| d.w(px(w)).flex_none().border_r_1())
            .when(width.is_none(), |d| d.flex_1().min_w_0())
            .border_color(p.border)
    };
    // The sheet pane: its content scrolls and the save bar stays below it.
    let sheet_pane = || {
        pane("db-sheet", None, false)
            .flex()
            .flex_col()
            .child(
                div()
                    .id("db-sheet-scroll")
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(handles.scroll)
                    .on_scroll({
                        let entity = entity.clone();
                        move |_, _, cx| entity.update(cx, |v, _| v.disarm_settle())
                    })
                    .capture_key_down({
                        let entity = entity.clone();
                        move |_, _, cx| entity.update(cx, |v, _| v.disarm_settle())
                    })
                    .child(sheet())
                    .debug_selector(|| "db-sheet-scroll".to_string())
                    .tag("db-sheet-scroll"),
            )
            .children(sheet::bar(entity, data, handles, cx))
    };
    let has_list = data.list.is_some();
    let (children, shown): (Vec<AnyElement>, Shown) = match state.panes {
        Panes::Three => (
            vec![
                pane("db-pane-nav", Some(TABLES_WIDTH), true)
                    .child(tables())
                    .debug_selector(|| "db-pane-nav".to_string())
                    .tag("db-pane-nav")
                    .into_any_element(),
                pane("db-pane-list", Some(LIST_WIDTH), false)
                    .children(has_list.then(list))
                    .debug_selector(|| "db-pane-list".to_string())
                    .tag("db-pane-list")
                    .into_any_element(),
                sheet_pane()
                    .debug_selector(|| "db-sheet".to_string())
                    .tag("db-sheet")
                    .into_any_element(),
            ],
            Shown {
                nav: true,
                list: has_list,
                sheet: true,
                ..Shown::default()
            },
        ),
        Panes::Two => {
            let summary = match (&data.table_display, data.lookup) {
                (Some(name), true) => Some(text::table_crumb_lookup(name)),
                (Some(name), false) => Some(text::table_crumb(name)),
                (None, _) => None,
            };
            let open = state.nav_open || summary.is_none();
            let nav = match summary {
                Some(summary) => {
                    let entity = entity.clone();
                    Disclosure::new("db-nav-disclosure", summary)
                        .tooltip_what(text::TABLES_WHAT)
                        .tag("db-nav-disclosure")
                        .debug_selector("db-nav-disclosure")
                        .open(open)
                        .on_toggle(move |open, _, cx| {
                            entity.update(cx, |v, cx| v.set_nav_open(open, cx));
                        })
                        .child(tables())
                        .into_any_element()
                }
                None => tables().into_any_element(),
            };
            (
                vec![
                    pane("db-pane-nav", Some(LIST_WIDTH), false)
                        .child(
                            gpui_component::v_flex()
                                .size_full()
                                .gap(px(fm_ui::theme::tokens::SPACE_2))
                                .p(px(fm_ui::theme::tokens::SPACE_3))
                                .child(
                                    div()
                                        .id("db-nav-scroll")
                                        .flex_none()
                                        .max_h(relative(0.5))
                                        .overflow_y_scroll()
                                        .child(nav),
                                )
                                .children(has_list.then(|| div().flex_1().min_h_0().child(list()))),
                        )
                        .debug_selector(|| "db-pane-nav".to_string())
                        .tag("db-pane-nav")
                        .into_any_element(),
                    sheet_pane()
                        .debug_selector(|| "db-sheet".to_string())
                        .tag("db-sheet")
                        .into_any_element(),
                ],
                Shown {
                    nav: open,
                    list: has_list,
                    sheet: true,
                    ..Shown::default()
                },
            )
        }
        Panes::One => {
            let which = match data.place {
                Place::Tables => 0,
                Place::Table { .. } => 1,
                Place::Object { .. } | Place::New { .. } => 2,
            };
            let (element, shown) = match which {
                0 => (
                    pane("db-pane-nav", None, true)
                        .child(tables())
                        .debug_selector(|| "db-pane-nav".to_string())
                        .tag("db-pane-nav")
                        .into_any_element(),
                    Shown {
                        nav: true,
                        ..Shown::default()
                    },
                ),
                1 if has_list => (
                    pane("db-pane-list", None, false)
                        .child(list())
                        .debug_selector(|| "db-pane-list".to_string())
                        .tag("db-pane-list")
                        .into_any_element(),
                    Shown {
                        list: true,
                        ..Shown::default()
                    },
                ),
                _ => (
                    sheet_pane()
                        .debug_selector(|| "db-sheet".to_string())
                        .tag("db-sheet")
                        .into_any_element(),
                    Shown {
                        sheet: true,
                        ..Shown::default()
                    },
                ),
            };
            (vec![element], shown)
        }
    };
    let element = h_flex()
        .id("db-workspace")
        .role(Role::Group)
        .flex_1()
        .min_h(px(240.0))
        .items_stretch()
        .border_t_1()
        .border_color(p.border)
        .children(children)
        .debug_selector(|| "db-workspace".to_string())
        .tag("db-workspace");
    let shown = Shown {
        sheet_loading: shown.sheet && data.sheet == SheetKind::Loading,
        ..shown
    };
    (element.into_any_element(), shown)
}
