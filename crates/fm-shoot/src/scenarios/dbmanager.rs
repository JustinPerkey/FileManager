//! The 29 Database Manager scenarios: 25 for the user manual, and four for
//! critique only (`dbmanager-reference-changed`, `dbmanager-add-link`,
//! `dbmanager-junction`, `dbmanager-linked-values`). Every one starts
//! with the tool selected over a fixture backend (a real tool core over a
//! temp-dir copy of the example database).
//!
//! The example data has no "Dune": the book opened is "The Quiet Harbour"
//! (id 1: Fiction, one contributor, an editor). Where a step must find a
//! model object it drives the model through [`with_model`], as the plan
//! allows; reads and saves run on a worker, so the waits are real time
//! (`fm_app::tools::dbmanager::fixtures` gives each its length).

use gpui::{
    point, App, Context, Modifiers, MouseMoveEvent, Pixels, ScrollDelta, ScrollEvent, TouchPhase,
    Window,
};
use gpui_component::Root;

use super::super::{Scenario, Step};
use fm_app::app::shell::Shell;
use fm_app::tools::dbmanager::draft::EditorInput;
use fm_app::tools::dbmanager::fixtures::DbmanagerFixture;
use fm_app::tools::dbmanager::model::DbmanagerModel;
use fm_app::tools::dbmanager::view::DbmanagerView;
use fm_app::tools::{Backend, FixtureId, ToolId};
use fm_app::AppSetup;
use fm_ui::probe;
use fm_ui::theme::tokens::{SPACE_1, SPACE_2, SPACE_3, SPACE_4};

const WIDE: (f32, f32) = (1366.0, 800.0);

/// The tag of the last of the example's five books in the object list.
const BOOK_LAST_ROW: &str = "db-list-row-4";

/// The last of the example's three authors. The scenarios that wait on it
/// (`dbmanager-referenced-by`, `dbmanager-delete`) use the `Loaded` fixture,
/// the example config, where publisher is pickable and so not listed: author
/// is the first table shown, and row 2 is drawn once its list has loaded.
const AUTHOR_LAST_ROW: &str = "db-list-row-2";

/// The last of the example's two publishers: the table shown first under
/// `DeleteBlocked`, whose config makes publisher editable.
const PUBLISHER_LAST_ROW: &str = "db-list-row-1";

const GENRES: &str = "m2m:book_genre";
const CONTRIB: &str = "m2m:contribution";

fn with(setup: &mut AppSetup, fixture: DbmanagerFixture) {
    setup.backends.dbmanager = Backend::Fixture(FixtureId::Dbmanager(fixture));
}

type Cx<'a> = Context<'a, DbmanagerModel>;

// The harness has no domain crate, so these find an object's key (which the
// model's API takes) by the label the model has read, and use it at once.

/// Opens the listed object of `table` labelled `label`.
fn open_labelled(m: &mut DbmanagerModel, cx: &mut Cx, table: &str, label: &str) {
    let key = m
        .list_state(table)
        .and_then(|l| l.page.as_ref())
        .and_then(|p| p.items.iter().find(|i| i.label == label))
        .unwrap_or_else(|| panic!("{table} lists {label}"))
        .key
        .clone();
    m.open_object(table, key, cx);
}

/// Opens the first listed object of `table` (by key order, not by label).
fn open_first(m: &mut DbmanagerModel, cx: &mut Cx, table: &str) {
    let key = m
        .list_state(table)
        .and_then(|l| l.page.as_ref())
        .and_then(|p| p.items.first())
        .unwrap_or_else(|| panic!("{table} lists an object"))
        .key
        .clone();
    m.open_object(table, key, cx);
}

/// The key of the row of `relation`'s checklist labelled `label`.
macro_rules! row_key {
    ($m:expr, $relation:expr, $label:expr) => {
        $m.m2m($relation)
            .and_then(|s| s.page.as_ref())
            .and_then(|p| p.items.iter().find(|o| o.label == $label))
            .unwrap_or_else(|| panic!("{} lists {}", $relation, $label))
            .key
            .clone()
    };
}

/// Ticks or unticks the checklist row labelled `label`.
fn toggle(m: &mut DbmanagerModel, cx: &mut Cx, relation: &str, label: &str) {
    let key = row_key!(m, relation, label);
    m.toggle_link(relation, &key, cx);
}

/// Edits a link field of the row labelled `label`.
fn edit_link(
    m: &mut DbmanagerModel,
    cx: &mut Cx,
    (relation, label): (&str, &str),
    field: &str,
    input: EditorInput,
) {
    let key = row_key!(m, relation, label);
    m.edit_link_field(relation, &key, field, input, cx);
}

/// Runs `f` on the Database Manager's model of the window under test.
fn with_model(
    window: &mut Window,
    cx: &mut gpui::App,
    f: impl FnOnce(&mut DbmanagerModel, &mut Context<DbmanagerModel>),
) {
    let root = window
        .root::<Root>()
        .flatten()
        .expect("the window's root is a Root");
    let shell = root
        .read(cx)
        .view()
        .clone()
        .downcast::<Shell>()
        .expect("the root view is the Shell");
    let view = shell
        .read(cx)
        .tools()
        .iter()
        .find(|s| s.id == ToolId::Dbmanager)
        .expect("the Database Manager is registered")
        .view
        .clone()
        .downcast::<DbmanagerView>()
        .expect("its view");
    let model = view.read(cx).model().clone();
    model.update(cx, f);
}

fn text(
    field: &'static str,
    value: &'static str,
) -> impl Fn(&mut DbmanagerModel, &mut Context<DbmanagerModel>) {
    move |m, cx| m.edit(field, EditorInput::Text(value.to_owned()), cx)
}

/// The scenario's steps: the tool selected and its header drawn, then
/// `rest`. (`SelectTool` of a later tool must be followed by a `WaitFor`.)
fn script(rest: Vec<Step>) -> &'static [Step] {
    let mut steps = vec![
        Step::SelectTool(ToolId::Dbmanager),
        Step::WaitFor("db-header"),
    ];
    steps.extend(rest);
    Box::leak(steps.into_boxed_slice())
}

/// The book list, then "The Quiet Harbour" open, then `rest`.
fn book(rest: Vec<Step>) -> &'static [Step] {
    script(book_open(
        Step::Call(|w, cx| {
            with_model(w, cx, |m, cx| {
                open_labelled(m, cx, "book", "The Quiet Harbour");
            });
        }),
        rest,
    ))
}

/// The book list, then `open` (a step that opens one book), then `rest`.
fn book_open(open: Step, rest: Vec<Step>) -> Vec<Step> {
    let mut steps = vec![
        Step::Call(|w, cx| with_model(w, cx, |m, cx| m.choose_table("book", cx))),
        // Row 0 is already drawn for the table shown first (author, three
        // rows; `ReadonlyConfig`'s fail-closed list starts no later than
        // book), so it proves nothing. The example has five books: row 4 is
        // drawn only once the book list has loaded.
        Step::WaitFor(BOOK_LAST_ROW),
        open,
        Step::WaitFor("db-sheet-title"),
        Step::WaitFor("db-sheet-settled"),
    ];
    steps.extend(rest);
    steps
}

fn scenario(
    name: &'static str,
    size: (f32, f32),
    setup: fn(&mut AppSetup),
    steps: &'static [Step],
) -> Scenario {
    Scenario {
        name,
        size,
        setup,
        steps,
        clip: None,
    }
}

fn wide(name: &'static str, setup: fn(&mut AppSetup), steps: &'static [Step]) -> Scenario {
    scenario(name, WIDE, setup, steps)
}

/// Sends `event` to the window as the harness's own steps do.
fn send(window: &mut Window, cx: &mut App, event: impl gpui::InputEvent) {
    let _ = window.dispatch_event(event.to_platform_input(), cx);
}

/// Scrolls the sheet (`db-sheet-scroll`) so the element tagged `tag` has its
/// top `gap` below the sheet's top, with one wheel event of a pixel delta
/// computed from the laid-out bounds. `gap` is the space the sheet leaves
/// between two neighbours there, so the pane's edge falls in that gap and
/// cuts through no row. Does nothing when `tag` is already within that
/// distance of the top.
///
/// # Panics
///
/// When either tag is not drawn in the latest frame.
fn scroll_sheet_to(window: &mut Window, cx: &mut App, tag: &str, gap: f32) {
    let sheet = probe::bounds("db-sheet-scroll").expect("db-sheet-scroll is drawn");
    let target = probe::bounds(tag).unwrap_or_else(|| panic!("{tag} is drawn"));
    let by = f32::from(target.origin.y - sheet.origin.y) - gap;
    if by <= 0.0 {
        return;
    }
    send(
        window,
        cx,
        ScrollEvent {
            position: sheet.center(),
            delta: ScrollDelta::Pixels(point(Pixels::ZERO, gpui::px(-by))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
            ..ScrollEvent::default()
        },
    );
}

/// Moves the pointer to a point with no hover effect (the sidebar's empty
/// area, 40 px above the window's bottom), which clears the hover that a
/// click or a wheel event left on the control or row under it.
fn park_pointer(window: &mut Window, cx: &mut App) {
    let at = point(
        gpui::px(96.0),
        window.viewport_size().height - gpui::px(40.0),
    );
    send(
        window,
        cx,
        MouseMoveEvent {
            position: at,
            pressed_button: None,
            modifiers: Modifiers::none(),
        },
    );
}

/// The relation of the author table's "book" reverse reference.
fn author_book_relation(window: &mut Window, cx: &mut App) -> String {
    let relation = std::cell::RefCell::new(String::new());
    with_model(window, cx, |m, _| {
        *relation.borrow_mut() = m
            .table_view("author")
            .and_then(|t| t.referenced_by.iter().find(|r| r.table == "book"))
            .map(|r| r.relation.clone())
            .expect("authors are referenced by books");
    });
    relation.take()
}

/// The sheet scrolled to the open referenced-by group.
fn scroll_to_refby(window: &mut Window, cx: &mut App) {
    let relation = author_book_relation(window, cx);
    scroll_sheet_to(window, cx, &format!("db-refby-{relation}"), SPACE_3);
}

/// A block of the sheet (a probe tag) and the gap the sheet leaves above it.
type Block = (String, f32);

/// The author sheet's blocks in order, those drawn in the latest frame, built
/// from the model's table view. The gaps are the code's: a section's title
/// sits `SPACE_3` under the section's rule (`view/section.rs`); the section
/// body's gap is `SPACE_3` above the first field row and the fields' gap
/// `SPACE_2` between rows (`view/sheet.rs`); the linked section's content gap
/// is `SPACE_2` above its first group and the groups' gap `SPACE_3` between
/// groups (`view/linked_objects.rs`); the title sits `SPACE_1` under the eyebrow (`view/sheet_header.rs`).
fn author_blocks(window: &mut Window, cx: &mut App) -> Vec<Block> {
    let blocks = std::cell::RefCell::new(Vec::new());
    with_model(window, cx, |m, _| {
        let t = m.table_view("author").expect("author is listed");
        let drawn = |tag: &str| probe::bounds(tag).is_some();
        let mut v: Vec<Block> = vec![
            ("db-sheet-title".into(), SPACE_1),
            ("db-section-fields-title".into(), SPACE_3),
        ];
        v.extend(t.fields.iter().enumerate().map(|(i, f)| {
            let gap = if i == 0 { SPACE_3 } else { SPACE_2 };
            (format!("db-field-{}", f.column), gap)
        }));
        v.push(("db-section-linked-title".into(), SPACE_3));
        let groups = t
            .many_to_many
            .iter()
            .map(|r| format!("db-group-{}", r.relation))
            .chain(
                t.referenced_by
                    .iter()
                    .map(|r| format!("db-refby-{}", r.relation)),
            )
            .filter(|tag| drawn(tag));
        v.extend(groups.enumerate().map(|(i, tag)| {
            let gap = if i == 0 { SPACE_2 } else { SPACE_3 };
            (tag, gap)
        }));
        v.retain(|(tag, _)| drawn(tag));
        *blocks.borrow_mut() = v;
    });
    blocks.take()
}

/// The block that straddles the sheet's top edge (its top more than half a
/// pixel above it, its bottom more than half a pixel below), with its top
/// relative to the sheet's.
fn straddler(blocks: &[Block]) -> Option<(&Block, f32)> {
    let sheet = probe::bounds("db-sheet-scroll")?;
    blocks.iter().find_map(|b| {
        let r = probe::bounds(&b.0)?;
        let top = f32::from(r.origin.y - sheet.origin.y);
        let bottom = f32::from(r.bottom() - sheet.origin.y);
        (top < -0.5 && bottom > 0.5).then_some((b, top))
    })
}

/// Scrolls the sheet up (once) so the block that straddles its top edge sits
/// its gap below it: the block is whole, and the edge falls in the gap above
/// it. Does nothing when no block straddles the edge.
fn snap_sheet_top(window: &mut Window, cx: &mut App, blocks: &[Block]) {
    let Some(((_, gap), top)) = straddler(blocks) else {
        return;
    };
    let sheet = probe::bounds("db-sheet-scroll").expect("db-sheet-scroll is drawn");
    send(
        window,
        cx,
        ScrollEvent {
            position: sheet.center(),
            delta: ScrollDelta::Pixels(point(Pixels::ZERO, gpui::px(gap - top))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
            ..ScrollEvent::default()
        },
    );
}

/// The referenced-by group's frame: when the sheet stopped at its end (the
/// group is not `SPACE_3` under the top), the top edge is snapped into a gap.
fn snap_refby(window: &mut Window, cx: &mut App) {
    let relation = author_book_relation(window, cx);
    let sheet = probe::bounds("db-sheet-scroll").expect("db-sheet-scroll is drawn");
    let group = probe::bounds(&format!("db-refby-{relation}")).expect("the group is drawn");
    if (f32::from(group.origin.y - sheet.origin.y) - SPACE_3).abs() <= 1.0 {
        return;
    }
    let blocks = author_blocks(window, cx);
    snap_sheet_top(window, cx, &blocks);
}

/// Panics unless no block straddles the sheet's top edge and the
/// referenced-by group's top and its two items are wholly in the sheet.
fn check_refby_frame(window: &mut Window, cx: &mut App) {
    let relation = author_book_relation(window, cx);
    let blocks = author_blocks(window, cx);
    if let Some(((tag, _), top)) = straddler(&blocks) {
        panic!("{tag} straddles the sheet's top edge (its top is {top} px below it)");
    }
    let sheet = probe::bounds("db-sheet-scroll").expect("db-sheet-scroll is drawn");
    for tag in [
        format!("db-refby-{relation}"),
        format!("db-refby-{relation}-item-0"),
        format!("db-refby-{relation}-item-1"),
    ] {
        let b = probe::bounds(&tag).unwrap_or_else(|| panic!("{tag} is drawn"));
        assert!(
            b.origin.y >= sheet.origin.y && b.bottom() <= sheet.bottom(),
            "{tag} is not wholly in the sheet: {b:?} vs {sheet:?}"
        );
    }
}

/// Guard: the typed search reached the picker's model before the wait.
fn picker_searched(window: &mut Window, cx: &mut App) {
    with_model(window, cx, |m, _| {
        assert_eq!(
            m.picker().map(|p| p.search.as_str()),
            Some("as"),
            "dbmanager-picker: the typed search reached the picker"
        );
    });
}

/// The sheet scrolled to the Linked objects heading, so its Add link to…
/// button is on screen to be clicked.
fn scroll_to_linked(window: &mut Window, cx: &mut App) {
    scroll_sheet_to(window, cx, "db-section-linked-title", SPACE_4);
}

/// The sheet scrolled to the first of the three invalid fields.
fn scroll_to_pages(window: &mut Window, cx: &mut App) {
    scroll_sheet_to(window, cx, "db-field-pages", SPACE_2);
}

/// A dirty draft: the book's title edited.
fn dirty() -> Vec<Step> {
    vec![
        Step::Call(|w, cx| with_model(w, cx, text("title", "The Quiet Harbour, revised"))),
        Step::WaitIdle,
    ]
}

/// The 29 scenarios, in the plan's order.
#[must_use]
#[expect(clippy::too_many_lines, reason = "one entry per manual image")]
pub fn all() -> Vec<Scenario> {
    use DbmanagerFixture as F;
    vec![
        scenario(
            "dbmanager-empty",
            (1000.0, 700.0),
            |s| with(s, F::EmptyRecent),
            script(vec![Step::WaitFor("db-empty-recent-0"), Step::WaitIdle]),
        ),
        wide(
            "dbmanager-no-config",
            |s| with(s, F::ConfigMissing),
            script(vec![Step::WaitFor("db-config-missing"), Step::WaitIdle]),
        ),
        wide(
            "dbmanager-tables",
            |s| with(s, F::Loaded),
            script(vec![
                Step::Click("db-table-author"),
                Step::WaitFor(AUTHOR_LAST_ROW),
                Step::Call(park_pointer),
                Step::WaitIdle,
            ]),
        ),
        wide("dbmanager-object", |s| with(s, F::Loaded), book(vec![])),
        scenario(
            "dbmanager-object-two-pane",
            (1000.0, 700.0),
            |s| with(s, F::Loaded),
            book(vec![]),
        ),
        scenario(
            "dbmanager-narrow",
            (800.0, 560.0),
            |s| with(s, F::Loaded),
            book(vec![]),
        ),
        wide(
            "dbmanager-picker",
            |s| with(s, F::Loaded),
            book(vec![
                Step::Click("db-change-author_id"),
                Step::WaitFor("db-picker"),
                Step::Click("db-picker-search"),
                Step::Type("as"),
                Step::Call(picker_searched),
                // The settled marker of the unfiltered first page is still
                // the latest frame's: a frame must draw the loading (or the
                // filtered) picker first, so the wait sees only the "as"
                // result.
                Step::WaitIdle,
                Step::WaitFor("db-picker-settled"),
                Step::WaitIdle,
            ]),
        ),
        // The ISBN is create-only in the example config, so the third miss
        // is the price (above its bound).
        wide(
            "dbmanager-validation",
            |s| with(s, F::Loaded),
            book(vec![
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| {
                        for (field, value) in
                            [("pages", "0"), ("audio_length", "90ms"), ("price", "5000")]
                        {
                            m.edit(field, EditorInput::Text(value.to_owned()), cx);
                            m.blur(field, cx);
                        }
                    });
                }),
                Step::WaitIdle,
                Step::Call(scroll_to_pages),
                Step::WaitIdle,
                Step::Call(park_pointer),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-m2m",
            |s| with(s, F::Loaded),
            book(vec![
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| {
                        toggle(m, cx, GENRES, "Poetry");
                        toggle(m, cx, GENRES, "History");
                        toggle(m, cx, GENRES, "Fiction");
                    });
                }),
                Step::WaitIdle,
                Step::Click("db-save-jump-m2m-m2m:book_genre"),
                Step::WaitIdle,
                Step::Call(park_pointer),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-link-fields",
            |s| with(s, F::Loaded),
            book(vec![
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| {
                        let mira = (CONTRIB, "Castellan, Mira");
                        let tomas = (CONTRIB, "Okafor, Tomas");
                        toggle(m, cx, CONTRIB, mira.1);
                        let role = EditorInput::Choice(Some("translator".into()));
                        edit_link(m, cx, mira, "role", role);
                        edit_link(m, cx, mira, "position", EditorInput::Text("1".into()));
                        edit_link(m, cx, tomas, "position", EditorInput::Text("2".into()));
                    });
                }),
                Step::WaitIdle,
                Step::Click("db-save-jump-m2m-m2m:contribution"),
                Step::WaitIdle,
                Step::Call(park_pointer),
                Step::WaitIdle,
            ]),
        ),
        // "Salt and Iron": Castellan, Mira is a translator at position 1;
        // unticking her names those stored values (edits made before an
        // untick are dropped from the note).
        wide(
            "dbmanager-link-remove",
            |s| with(s, F::Loaded),
            script(book_open(
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| {
                        open_labelled(m, cx, "book", "Salt and Iron");
                    });
                }),
                vec![
                    Step::Call(|w, cx| {
                        with_model(w, cx, |m, cx| toggle(m, cx, CONTRIB, "Castellan, Mira"));
                    }),
                    Step::WaitIdle,
                    Step::Click("db-save-jump-m2m-m2m:contribution"),
                    Step::WaitIdle,
                    Step::Call(park_pointer),
                    Step::WaitIdle,
                ],
            )),
        ),
        wide(
            "dbmanager-create",
            |s| with(s, F::Loaded),
            script(vec![
                Step::Call(|w, cx| with_model(w, cx, |m, cx| m.choose_table("book", cx))),
                Step::WaitFor(BOOK_LAST_ROW),
                Step::Click("db-new"),
                Step::WaitFor("db-sheet-new"),
                Step::Call(park_pointer),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-conflict",
            |s| with(s, F::ConflictOnSave),
            book(vec![
                Step::Call(|w, cx| with_model(w, cx, text("pages", "330"))),
                Step::WaitIdle,
                Step::Click("db-save"),
                Step::WaitFor("db-conflict"),
            ]),
        ),
        wide(
            "dbmanager-pickable",
            |s| with(s, F::Loaded),
            book(vec![
                Step::Click("db-follow-publisher_id"),
                Step::WaitFor("db-sheet-lookup"),
                Step::WaitFor("db-sheet-settled"),
                Step::Call(park_pointer),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-referenced-by",
            |s| with(s, F::Loaded),
            script(vec![
                Step::Call(|w, cx| with_model(w, cx, |m, cx| m.choose_table("author", cx))),
                Step::WaitFor(AUTHOR_LAST_ROW),
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| {
                        open_labelled(m, cx, "author", "Lindqvist, Ada");
                    });
                }),
                Step::WaitFor("db-sheet-title"),
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| {
                        let relation = m
                            .table_view("author")
                            .and_then(|t| t.referenced_by.iter().find(|r| r.table == "book"))
                            .map(|r| r.relation.clone())
                            .expect("authors are referenced by books");
                        m.open_referenced_by(&relation, cx);
                    });
                }),
                Step::WaitFor("db-sheet-settled"),
                Step::Call(scroll_to_refby),
                Step::WaitIdle,
                // At 800 px the sheet ends before the group can sit a gap
                // under its top: a row may be cut. Snap the edge to a gap.
                Step::Call(snap_refby),
                Step::WaitIdle,
                Step::Call(check_refby_frame),
                Step::Call(park_pointer),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-delete",
            |s| with(s, F::Loaded),
            script(vec![
                Step::Call(|w, cx| with_model(w, cx, |m, cx| m.choose_table("author", cx))),
                Step::WaitFor(AUTHOR_LAST_ROW),
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| {
                        open_labelled(m, cx, "author", "Lindqvist, Ada");
                    });
                }),
                Step::WaitFor("db-sheet-title"),
                Step::Click("db-delete"),
                Step::WaitFor("dialog-title"),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-delete-blocked",
            |s| with(s, F::DeleteBlocked),
            script(vec![
                Step::Call(|w, cx| with_model(w, cx, |m, cx| m.choose_table("publisher", cx))),
                // Publisher is the first table in schema order, so it is the
                // one already open and `choose_table` does nothing; its two
                // rows are drawn once the list has loaded.
                Step::WaitFor(PUBLISHER_LAST_ROW),
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| {
                        open_labelled(m, cx, "publisher", "Northwind Press");
                    });
                }),
                Step::WaitFor("db-sheet-title"),
                Step::Click("db-delete"),
                Step::WaitFor("dialog-title"),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-diagnostics",
            |s| with(s, F::Diagnostics),
            script(vec![
                Step::Click("db-config-problems-toggle"),
                Step::WaitIdle,
                Step::Call(park_pointer),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-readonly-config",
            |s| with(s, F::ReadonlyConfig),
            book(vec![]),
        ),
        wide(
            "dbmanager-config-reloaded",
            |s| with(s, F::Loaded),
            book(vec![
                Step::Call(|w, cx| with_model(w, cx, text("pages", "330"))),
                Step::WaitIdle,
                Step::Watcher(ToolId::Dbmanager),
                Step::WaitFor("db-notice"),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-edit-config",
            |s| with(s, F::ConfigMissing),
            script(vec![
                Step::Keys("ctrl-alt-shift-d"),
                Step::WaitIdle,
                Step::Click("db-edit-config"),
                Step::WaitFor("db-notice"),
                Step::WaitFor("db-config-path"),
                Step::Call(park_pointer),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-backup",
            |s| with(s, F::Loaded),
            book(vec![
                Step::Call(|w, cx| with_model(w, cx, text("pages", "330"))),
                Step::WaitIdle,
                Step::Click("db-save"),
                Step::WaitFor("db-notice"),
                Step::WaitFor("db-backup-line"),
            ]),
        ),
        wide("dbmanager-leave", |s| with(s, F::Loaded), {
            let mut steps = dirty();
            steps.extend([Step::Click("db-list-row-2"), Step::WaitFor("dialog-title")]);
            book(steps)
        }),
        wide("dbmanager-close-prompt", |s| with(s, F::Loaded), {
            let mut steps = dirty();
            steps.extend([
                Step::Call(|window, cx| {
                    let root = window
                        .root::<Root>()
                        .flatten()
                        .expect("the window's root is a Root");
                    let shell = root
                        .read(cx)
                        .view()
                        .clone()
                        .downcast::<Shell>()
                        .expect("the root view is the Shell");
                    shell.update(cx, |shell, cx| shell.request_close(window, cx));
                }),
                Step::WaitIdle,
            ]);
            book(steps)
        }),
        wide(
            "dbmanager-shortcuts",
            |s| with(s, F::Loaded),
            script(vec![
                Step::WaitFor(AUTHOR_LAST_ROW),
                Step::Click("db-shortcuts"),
                Step::WaitFor("db-shortcuts-popover"),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-reference-changed",
            |s| with(s, F::Loaded),
            book(vec![
                Step::Click("db-change-author_id"),
                Step::WaitFor("db-picker"),
                Step::WaitFor("db-picker-settled"),
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| {
                        let key = m
                            .picker()
                            .and_then(|p| p.items.iter().find(|i| i.label == "Okafor, Tomas"))
                            .expect("the picker lists Okafor, Tomas")
                            .key
                            .clone();
                        m.pick(key, cx);
                    });
                }),
                Step::WaitFor("db-ref-now-author_id"),
                Step::Call(park_pointer),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-add-link",
            |s| with(s, F::Loaded),
            script(book_open(
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| {
                        open_labelled(m, cx, "book", "A Short Winter");
                    });
                }),
                vec![
                    Step::Call(scroll_to_linked),
                    Step::WaitIdle,
                    Step::Click("db-add-link"),
                    Step::WaitFor("db-add-link-item-0"),
                    Step::Call(park_pointer),
                    Step::WaitIdle,
                ],
            )),
        ),
        wide(
            "dbmanager-junction",
            |s| with(s, F::Loaded),
            script(vec![
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| m.choose_table("contribution", cx));
                }),
                // Author's list (the table shown first) also draws row 0, and
                // its frame is still the latest: a frame must draw
                // contribution's list first (the place is set by the call
                // above), so the wait sees only contribution's row 0.
                Step::WaitIdle,
                Step::WaitFor("db-list-row-0"),
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| open_first(m, cx, "contribution"));
                }),
                Step::WaitFor("db-sheet-settled"),
                Step::Call(park_pointer),
                Step::WaitIdle,
            ]),
        ),
        wide(
            "dbmanager-linked-values",
            |s| with(s, F::Loaded),
            script(book_open(
                Step::Call(|w, cx| {
                    with_model(w, cx, |m, cx| {
                        open_labelled(m, cx, "book", "Salt and Iron");
                    });
                }),
                vec![
                    Step::Call(|w, cx| {
                        with_model(w, cx, |m, cx| {
                            m.open_linked(GENRES, cx);
                            m.open_linked(CONTRIB, cx);
                        });
                    }),
                    Step::WaitFor("db-linked-m2m:contribution-item-0-values"),
                    Step::Call(scroll_to_linked),
                    Step::WaitIdle,
                    Step::Call(park_pointer),
                    Step::WaitIdle,
                ],
            )),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::steps::test_player::{play, settle};
    use fm_app::app::shell::test_support::open;
    use fm_app::tools::dbmanager::model::{ObjectLoad, Place};

    fn drawn(tag: &str) -> bool {
        fm_ui::probe::bounds(tag).is_some()
    }

    #[test]
    fn twenty_nine_scenarios_with_unique_names() {
        let all = all();
        assert_eq!(all.len(), 29);
        let mut names: Vec<_> = all.iter().map(|s| s.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 29);
        assert!(all.iter().all(|s| s.name.starts_with("dbmanager-")));
        let size = |name: &str| all.iter().find(|s| s.name == name).unwrap().size;
        assert_eq!(size("dbmanager-empty"), (1000.0, 700.0));
        assert_eq!(size("dbmanager-object-two-pane"), (1000.0, 700.0));
        assert_eq!(size("dbmanager-narrow"), (800.0, 560.0));
        assert_eq!(size("dbmanager-object"), WIDE);
    }

    #[test]
    fn no_fixed_waits() {
        for s in all() {
            assert!(
                !s.steps.iter().any(|st| matches!(st, Step::Wait(_))),
                "{} has a fixed wait",
                s.name
            );
        }
    }

    /// The `Call`'s function pointer is compared with `park_pointer` as an
    /// address.
    #[test]
    fn clicked_scenarios_park_the_pointer() {
        let park = park_pointer as fn(&mut Window, &mut App) as usize;
        let all = all();
        for name in [
            "dbmanager-create",
            "dbmanager-edit-config",
            "dbmanager-tables",
            "dbmanager-pickable",
            "dbmanager-reference-changed",
            "dbmanager-add-link",
            "dbmanager-junction",
            "dbmanager-linked-values",
        ] {
            let steps = all.iter().find(|s| s.name == name).expect(name).steps;
            let [.., Step::Call(f), Step::WaitIdle] = steps else {
                panic!("{name} ends with Call, WaitIdle");
            };
            assert_eq!(*f as usize, park, "{name}: the Call parks the pointer");
        }
    }

    /// The test player resolves loads synchronously and cannot reproduce the
    /// stale-tag race; this pins the order that prevents it.
    #[test]
    fn fresh_frame_before_ambiguous_waits() {
        let all = all();
        let steps = |name: &str| all.iter().find(|s| s.name == name).expect(name).steps;
        let junction = steps("dbmanager-junction");
        let at = junction
            .windows(3)
            .position(|w| {
                matches!(
                    w,
                    [
                        Step::Call(_),
                        Step::WaitIdle,
                        Step::WaitFor("db-list-row-0")
                    ]
                )
            })
            .expect("Call, WaitIdle, WaitFor(db-list-row-0)");
        assert!(
            at <= 2,
            "it is the first list wait, right after the script's own"
        );
        let picker = steps("dbmanager-picker");
        assert!(
            picker.windows(4).any(|w| matches!(
                w,
                [
                    Step::Type("as"),
                    Step::Call(_),
                    Step::WaitIdle,
                    Step::WaitFor("db-picker-settled")
                ]
            )),
            "Type, Call, WaitIdle, WaitFor(db-picker-settled)"
        );
    }

    #[gpui::test]
    #[expect(clippy::too_many_lines, reason = "one table of per-scenario checks")]
    fn steps_play(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        let mut misses: Vec<String> = Vec::new();
        for s in all() {
            let mut setup = AppSetup::for_tests();
            (s.setup)(&mut setup);
            let (backends, platform) = (setup.backends, setup.platform);
            let (_, vcx) = open(cx, move |window, cx| {
                cx.set_global(backends);
                fm_ui::platform::set_platform_rc(cx, platform);
                fm_app::tools::build(window, cx)
            });
            vcx.update(|window, _| window.activate_window());
            // The harness renders at the scenario's size.
            vcx.simulate_resize(gpui::size(gpui::px(s.size.0), gpui::px(s.size.1)));
            let handle = *vcx.cx.windows().last().expect("a window");
            for step in s.steps {
                play(vcx, handle, step).unwrap_or_else(|e| panic!("{}: {e}", s.name));
            }
            settle(vcx);
            let name = s.name;
            let count = std::cell::Cell::new(0);
            vcx.update(|window, cx| {
                with_model(window, cx, |m, _| count.set(m.dirty_count()));
            });
            let dirty = match name {
                "dbmanager-validation" | "dbmanager-m2m" => 3,
                "dbmanager-link-fields" => 2,
                "dbmanager-reference-changed"
                | "dbmanager-link-remove"
                | "dbmanager-conflict"
                | "dbmanager-leave"
                | "dbmanager-close-prompt" => 1,
                _ => 0,
            };
            assert_eq!(count.get(), dirty, "{name}: unsaved changes");
            if name == "dbmanager-link-remove" {
                let note = std::cell::RefCell::new(None);
                vcx.update(|window, cx| {
                    with_model(window, cx, |m, _| {
                        *note.borrow_mut() = m
                            .staged_rows(CONTRIB)
                            .first()
                            .map(|r| r.removal_note.clone());
                    });
                });
                let note = note
                    .take()
                    .flatten()
                    .expect("a staged removal with a note")
                    .to_lowercase();
                assert!(
                    note.contains("translator") && note.contains('1'),
                    "{name}: removal note: {note}"
                );
            }
            if name == "dbmanager-validation" {
                let issues = std::cell::Cell::new(0);
                vcx.update(|window, cx| {
                    with_model(window, cx, |m, _| {
                        issues.set(m.draft().map_or(0, |d| {
                            ["pages", "audio_length", "price"]
                                .iter()
                                .filter(|f| !d.shown_issues(f).is_empty())
                                .count()
                        }));
                    });
                });
                assert_eq!(issues.get(), 3, "{name}: fields with an issue");
            }
            let gap = |tag: &str, want: f32, misses: &mut Vec<String>| {
                let sheet = fm_ui::probe::bounds("db-sheet-scroll").expect("the sheet scrolls");
                let b = fm_ui::probe::bounds(tag).unwrap_or_else(|| panic!("{name}: {tag} drawn"));
                let got = f32::from(b.origin.y - sheet.origin.y);
                if (got - want).abs() > 1.0 {
                    misses.push(format!(
                        "{name}: {tag} is {got} px below the top, not {want}"
                    ));
                }
            };
            if name == "dbmanager-validation" {
                gap("db-field-pages", SPACE_2, &mut misses);
            }
            if name == "dbmanager-reference-changed" {
                let changed = std::cell::Cell::new(0);
                vcx.update(|window, cx| {
                    with_model(window, cx, |m, _| changed.set(m.dirty_count()));
                });
                assert_eq!(changed.get(), 1, "{name}: one changed field");
                assert!(drawn("db-ref-now-author_id"), "{name}: the new value");
                assert!(drawn("db-save-status"), "{name}: the save bar");
            }
            if name == "dbmanager-add-link" {
                assert!(drawn("db-add-link-item-0"), "{name}: the menu is open");
            }
            if name == "dbmanager-linked-values" {
                assert_eq!(
                    fm_ui::probe::text("db-linked-m2m:contribution-item-0-values").as_deref(),
                    Some("role: Translator \u{b7} position: 1"),
                    "{name}: the values line"
                );
            }
            if name == "dbmanager-picker" {
                let facts = std::cell::RefCell::new(None);
                vcx.update(|window, cx| {
                    with_model(window, cx, |m, _| {
                        *facts.borrow_mut() = m.picker().map(|p| {
                            let mut labels: Vec<_> =
                                p.items.iter().map(|i| i.label.clone()).collect();
                            labels.sort();
                            (p.search.clone(), p.loading, p.error.is_some(), labels)
                        });
                    });
                });
                let (search, loading, error, labels) = facts.take().expect("a picker");
                assert_eq!(search, "as", "{name}: search");
                assert!(!loading && !error, "{name}: settled, no error");
                assert_eq!(labels, ["Castellan, Mira", "Okafor, Tomas"], "{name}");
                assert!(drawn("db-picker-row-1"), "{name}: row 1");
                assert!(!drawn("db-picker-row-2"), "{name}: no row 2");
            }
            if name == "dbmanager-junction" {
                assert!(drawn("db-follow-book_id"), "{name}: Book link");
                assert!(drawn("db-follow-author_id"), "{name}: Author link");
                let facts = std::cell::RefCell::new(None);
                vcx.update(|window, cx| {
                    with_model(window, cx, |m, _| {
                        let label = |view: &fm_app::tools::dbmanager::model::ObjectLoad,
                                     c: &str| {
                            let ObjectLoad::Loaded(v) = view else {
                                return None;
                            };
                            let f = v.fields.iter().find(|f| f.column == c)?;
                            f.link.as_ref()?.label.clone()
                        };
                        let place = match m.place() {
                            Place::Object { table, key, label } => {
                                Some((table.clone(), key.clone(), label.clone()))
                            }
                            _ => None,
                        };
                        let loaded = m.object().and_then(|o| match o {
                            ObjectLoad::Loaded(v) => Some(v.key.clone()),
                            _ => None,
                        });
                        let book = m.object().and_then(|o| label(o, "book_id"));
                        let author = m.object().and_then(|o| label(o, "author_id"));
                        *facts.borrow_mut() =
                            Some((place, loaded, book, author, m.draft().is_none()));
                    });
                });
                let (place, loaded, book, author, no_draft) =
                    facts.take().expect("the facts were read");
                let (table, key, title) = place.expect("the place is an object");
                assert_eq!(table, "contribution", "{name}: table");
                assert_eq!(title, "The Quiet Harbour \u{b7} Okafor, Tomas", "{name}");
                assert_eq!(loaded, Some(key), "{name}: the loaded view's key");
                assert_eq!(book.as_deref(), Some("The Quiet Harbour"), "{name}: Book");
                assert_eq!(author.as_deref(), Some("Okafor, Tomas"), "{name}: Author");
                assert!(no_draft, "{name}: no draft");
            }
            if name == "dbmanager-referenced-by" {
                let open = std::cell::Cell::new(false);
                vcx.update(|window, cx| {
                    with_model(window, cx, |m, _| {
                        let relation = m
                            .table_view("author")
                            .and_then(|t| t.referenced_by.iter().find(|r| r.table == "book"))
                            .map(|r| r.relation.clone())
                            .expect("a relation");
                        open.set(
                            m.referenced_by(&relation)
                                .is_some_and(|l| l.open && l.total == 2),
                        );
                    });
                });
                assert!(open.get(), "{name}: the via group is open with 2 books");
            }
            if matches!(
                name,
                "dbmanager-m2m" | "dbmanager-link-fields" | "dbmanager-link-remove"
            ) {
                // The jump link scrolls through `on_next_frame`; a test
                // window has no vsync, so it is driven by hand (a real
                // window runs it on the frame after the click).
                vcx.update(Window::simulate_next_frame);
                vcx.update(|window, cx| window.draw(cx).clear(cx));
            }
            let inside_sheet = |tag: &str| {
                let sheet = fm_ui::probe::bounds("db-sheet-scroll").expect("the sheet scrolls");
                let b = fm_ui::probe::bounds(tag).unwrap_or_else(|| panic!("{name}: {tag} drawn"));
                (b, sheet)
            };
            let whole = |tag: &str, misses: &mut Vec<String>| {
                let (b, sheet) = inside_sheet(tag);
                if b.origin.y < sheet.origin.y || b.bottom() > sheet.bottom() {
                    misses.push(format!(
                        "{name}: {tag} not wholly in the sheet: {b:?} vs {sheet:?}"
                    ));
                }
            };
            // The group drawn is `db-group-{relation}` (view mode: the
            // scenarios stage through the model and never open the
            // checklist editor). The jump puts its top at the sheet's top
            // (at most 32 px down). The sheet ends right after these
            // groups, so at 800 px it cannot always scroll that far: then
            // it is at its end, and the whole group is in view.
            let near_top = |tag: &str, misses: &mut Vec<String>| {
                let (b, sheet) = inside_sheet(tag);
                let gap = f32::from(b.origin.y - sheet.origin.y);
                let at_end = b.bottom() <= sheet.bottom();
                if gap < 0.0 || !(gap <= 32.0 || at_end) {
                    misses.push(format!("{name}: {tag} is {gap} px below the sheet's top"));
                }
            };
            match name {
                "dbmanager-diagnostics" => {
                    assert!(drawn("db-config-problem-0"), "{name}: error row");
                    assert!(drawn("db-config-problem-1"), "{name}: warning row");
                }
                "dbmanager-m2m" => near_top("db-group-m2m:book_genre", &mut misses),
                "dbmanager-link-fields" => near_top("db-group-m2m:contribution", &mut misses),
                "dbmanager-link-remove" => {
                    near_top("db-group-m2m:contribution", &mut misses);
                    whole("db-m2m-m2m:contribution-undo-0", &mut misses);
                }
                "dbmanager-referenced-by" => {
                    let relation = std::cell::RefCell::new(String::new());
                    vcx.update(|window, cx| {
                        *relation.borrow_mut() = author_book_relation(window, cx);
                    });
                    let relation = relation.take();
                    whole(&format!("db-refby-{relation}"), &mut misses);
                    whole(&format!("db-refby-{relation}-item-0"), &mut misses);
                    whole(&format!("db-refby-{relation}-item-1"), &mut misses);
                    let blocks = std::cell::RefCell::new(Vec::new());
                    vcx.update(|window, cx| *blocks.borrow_mut() = author_blocks(window, cx));
                    let blocks = blocks.take();
                    if let Some(((tag, _), top)) = straddler(&blocks) {
                        misses.push(format!("{name}: {tag} straddles the top edge ({top})"));
                    }
                }
                "dbmanager-validation" => {
                    for field in ["pages", "price", "audio_length"] {
                        whole(&format!("db-field-{field}"), &mut misses);
                    }
                }
                _ => {}
            }
            let mut expect = |what: &str, tag: &str, yes: bool| {
                if drawn(tag) != yes {
                    misses.push(format!("{name}: {what} ({tag}) drawn: {}", !yes));
                }
            };
            let has = |list: &[&str]| list.contains(&name);
            expect("empty state", "db-empty", name == "dbmanager-empty");
            expect(
                "sheet",
                "db-sheet-title",
                !matches!(
                    name,
                    "dbmanager-empty"
                        | "dbmanager-no-config"
                        | "dbmanager-tables"
                        | "dbmanager-diagnostics"
                        | "dbmanager-edit-config"
                        | "dbmanager-shortcuts"
                ),
            );
            expect("picker", "db-picker", name == "dbmanager-picker");
            expect(
                "conflict panel",
                "db-conflict",
                name == "dbmanager-conflict",
            );
            expect(
                "a notice",
                "db-notice",
                has(&[
                    "dbmanager-backup",
                    "dbmanager-config-reloaded",
                    "dbmanager-edit-config",
                ]),
            );
            expect(
                "the header's backup line",
                "db-backup-line",
                name == "dbmanager-backup",
            );
            expect(
                "shortcuts popover",
                "db-shortcuts-popover",
                name == "dbmanager-shortcuts",
            );
            expect(
                "a dialog",
                "dialog-title",
                has(&[
                    "dbmanager-delete",
                    "dbmanager-delete-blocked",
                    "dbmanager-leave",
                    "dbmanager-close-prompt",
                ]),
            );
            expect(
                "a dialog's confirm button",
                "dialog-confirm",
                has(&[
                    "dbmanager-delete",
                    "dbmanager-leave",
                    "dbmanager-close-prompt",
                ]),
            );
            if name == "dbmanager-referenced-by" {
                // (a) the group is `SPACE_3` under the top, or the sheet is at
                // its end give or take the snap: 200 px more moves the group
                // up by less than 200 px.
                let relation = std::cell::RefCell::new(String::new());
                vcx.update(|window, cx| {
                    *relation.borrow_mut() = author_book_relation(window, cx);
                });
                let tag = format!("db-refby-{}", relation.take());
                let top = || {
                    let sheet = fm_ui::probe::bounds("db-sheet-scroll").expect("the sheet");
                    let b = fm_ui::probe::bounds(&tag).expect("the group is drawn");
                    f32::from(b.origin.y - sheet.origin.y)
                };
                let before = top();
                if (before - SPACE_3).abs() > 1.0 {
                    vcx.update(|window, cx| {
                        let sheet = fm_ui::probe::bounds("db-sheet-scroll").expect("the sheet");
                        send(
                            window,
                            cx,
                            ScrollEvent {
                                position: sheet.center(),
                                delta: ScrollDelta::Pixels(point(Pixels::ZERO, gpui::px(-200.0))),
                                modifiers: Modifiers::none(),
                                touch_phase: TouchPhase::Moved,
                                ..ScrollEvent::default()
                            },
                        );
                        window.refresh();
                    });
                    settle(vcx);
                    let moved = before - top();
                    assert!(
                        moved < 200.0,
                        "{name}: the sheet was not at its end ({moved} px more)"
                    );
                }
            }
            if name == "dbmanager-tables" {
                assert!(drawn("db-table-author"), "{name}: Authors listed");
                assert!(!drawn("db-table-publisher"), "{name}: no Publishers");
                assert!(drawn("db-table-contribution"), "{name}: contribution");
                // The tag is a `debug_selector`, not a probe tag.
                assert!(
                    vcx.debug_bounds("db-table-tag-contribution").is_some(),
                    "{name}: its tag"
                );
                assert!(!drawn("db-table-book_genre"), "{name}: no book_genre");
            }
            if name == "dbmanager-edit-config" {
                assert!(drawn("db-config-path"), "{name}: the config path");
                assert!(!drawn("db-config-missing"), "{name}: config exists");
            }
        }
        assert!(misses.is_empty(), "{misses:#?}");
    }
}
