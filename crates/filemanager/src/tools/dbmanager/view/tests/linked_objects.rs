//! View tests of U16: the Linked objects section (groups, Add link to…, the
//! reverse groups), the save bar's jump links and the focus rules, over the
//! example database: book 1 "The Quiet Harbour" has the genre Fiction, the
//! contributor Tomas Okafor and one loan; book 4 "A Short Winter" has
//! nothing linked; book 5 "Lanterns" has the genre Poetry and one loan.

use super::*;

use super::super::checklist::{self, Section};
use super::super::linked_objects::LinkedData;
use super::super::save_bar::SectionKey;
use super::super::values;
use crate::tools::dbmanager::draft::LinkStage;
use crate::tools::dbmanager::model::LinkGroup;

const GENRES: &str = "m2m:book_genre";
const CONTRIB: &str = "m2m:contribution";

fn book<'a>(cx: &'a mut TestAppContext, label: &str) -> (Host, &'a mut VisualTestContext) {
    let (host, vcx) = open_labelled(cx, "book", label, "");
    tall(vcx, &host);
    draw(vcx);
    (host, vcx)
}

fn linked(cx: &mut VisualTestContext, host: &Host) -> LinkedData {
    host.model.read_with(cx, |m, _| {
        let sections = checklist::read(m);
        let body = values::read_body(m);
        LinkedData::read(m, &sections, body.as_ref())
    })
}

fn groups(cx: &mut VisualTestContext, host: &Host) -> Vec<String> {
    linked(cx, host)
        .groups
        .into_iter()
        .map(|g| g.relation)
        .collect()
}

fn no_groups(cx: &mut VisualTestContext, host: &Host) -> bool {
    groups(cx, host).is_empty()
}

fn addable(cx: &mut VisualTestContext, host: &Host) -> Vec<String> {
    linked(cx, host)
        .addable
        .into_iter()
        .map(|(_, heading)| heading)
        .collect()
}

fn section(cx: &mut VisualTestContext, host: &Host, relation: &str) -> Section {
    host.model
        .read_with(cx, |m, _| checklist::read(m))
        .into_iter()
        .find(|s| s.relation == relation)
        .unwrap_or_else(|| panic!("no section {relation}"))
}

fn row(cx: &mut VisualTestContext, host: &Host, relation: &str, label: &str) -> usize {
    section(cx, host, relation)
        .rows
        .iter()
        .position(|r| r.label == label)
        .unwrap_or_else(|| panic!("no row {label}"))
}

fn id(prefix: &str, relation: &str, rest: &str) -> &'static str {
    leak(format!("{prefix}-{relation}{rest}"))
}

fn group_id(relation: &str) -> &'static str {
    id("db-group", relation, "")
}

fn editor_id(relation: &str) -> &'static str {
    id("db-m2m", relation, "")
}

fn heading_id(relation: &str) -> &'static str {
    id("db-group", relation, "-heading")
}

fn edit_id(relation: &str) -> &'static str {
    id("db-m2m", relation, "-edit")
}

fn done_id(relation: &str) -> &'static str {
    id("db-m2m", relation, "-done")
}

fn toggle_id(relation: &str) -> &'static str {
    id("db-linked", relation, "")
}

fn item_id(relation: &str, n: usize) -> &'static str {
    id("db-linked", relation, &format!("-item-{n}"))
}

/// The note under the section's heading, whichever it is.
fn note(cx: &mut VisualTestContext) -> Option<String> {
    ["db-linked-note", "db-linked-empty"]
        .into_iter()
        .filter(|name| has(cx, name))
        .find_map(fm_ui::probe::a11y_label)
}

fn loan_relation(cx: &mut VisualTestContext, host: &Host) -> &'static str {
    let relation = body(cx, host)
        .refs
        .iter()
        .find(|r| r.table == "loan")
        .map(|r| r.relation.clone())
        .expect("the loan relation");
    leak(relation)
}

fn refby_id(relation: &str) -> &'static str {
    id("db-refby", relation, "")
}

fn view_focus(
    cx: &mut VisualTestContext,
    host: &Host,
    pick: impl FnOnce(&DbmanagerView) -> gpui::FocusHandle,
) -> gpui::FocusHandle {
    host.view.read_with(cx, |v, _| pick(v))
}

fn is_focused(cx: &mut VisualTestContext, handle: &gpui::FocusHandle) -> bool {
    cx.update(|window, _| handle.is_focused(window))
}

fn search_handle(cx: &mut VisualTestContext, host: &Host, relation: &str) -> gpui::FocusHandle {
    host.view.read_with(cx, |v, cx| {
        v.checklist
            .search(relation)
            .expect("the search input")
            .read(cx)
            .focus_handle(cx)
    })
}

fn group_handles(
    cx: &mut VisualTestContext,
    host: &Host,
    relation: &str,
) -> super::super::checklist::GroupHandles {
    host.view.read_with(cx, |v, _| {
        v.checklist.group(relation).expect("handles").clone()
    })
}

fn sheet_heading_focused(cx: &mut VisualTestContext, host: &Host) -> bool {
    let handle = view_focus(cx, host, sheet_focus);
    is_focused(cx, &handle)
}

/// Delivers the next frame: the tests have no frame loop, and the scroll
/// anchors move on it.
fn next_frame(cx: &mut VisualTestContext) {
    cx.update(gpui::Window::simulate_next_frame);
    draw(cx);
}

fn in_scroll(cx: &mut VisualTestContext, name: &'static str) -> bool {
    let (scroll, target) = (bounds(cx, "db-sheet-scroll"), bounds(cx, name));
    target.top() >= scroll.top() && target.bottom() <= scroll.bottom()
}

#[gpui::test]
fn sections_in_order(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "The Quiet Harbour");
    let (fields, linked_section) = (
        bounds(vcx, "db-section-fields"),
        bounds(vcx, "db-section-linked"),
    );
    assert!(fields.bottom() <= linked_section.top());
    host.model.update(vcx, |m, cx| m.new_object("book", cx));
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-sheet-new"));
    assert!(
        bounds(vcx, "db-section-fields").bottom() <= bounds(vcx, "db-section-linked").top(),
        "also on a new book"
    );
}

#[gpui::test]
fn groups_for_books_1_4_5(cx: &mut TestAppContext) {
    // Book 1: Genres and Contributors view, then the loan group.
    let (host, vcx) = book(cx, "The Quiet Harbour");
    assert_eq!(groups(vcx, &host), [GENRES, CONTRIB]);
    let data = linked(vcx, &host);
    assert_eq!(
        data.groups
            .iter()
            .map(|g| (g.heading.as_str(), g.linked, g.editing))
            .collect::<Vec<_>>(),
        [("Genres", 1, false), ("Contributors", 1, false)]
    );
    for relation in [GENRES, CONTRIB] {
        assert!(has(vcx, group_id(relation)), "{relation}");
        assert!(has(vcx, toggle_id(relation)));
        assert!(has(vcx, edit_id(relation)));
        assert!(!has(vcx, editor_id(relation)), "no editor drawn");
    }
    let loan = loan_relation(vcx, &host);
    assert!(has(vcx, refby_id(loan)));
    assert!(bounds(vcx, group_id(CONTRIB)).bottom() <= bounds(vcx, refby_id(loan)).top());
    assert_eq!(
        note(vcx).as_deref(),
        Some(text::LINKED_OBJECTS_NOTE_VIA),
        "a reverse group is drawn"
    );
    assert!(!has(vcx, "db-add-link"), "nothing is hidden");
    assert!(!has(vcx, "db-linked-empty"));
}

#[gpui::test]
fn book_4_has_nothing_linked(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "A Short Winter");
    assert!(no_groups(vcx, &host));
    assert_eq!(addable(vcx, &host), ["Genres", "Contributors"]);
    assert!(has(vcx, "db-add-link"));
    // No reverse group at all: the loan relation has a count of 0.
    for r in body(vcx, &host).refs {
        assert!(!has(vcx, refby_id(&r.relation)), "{}", r.relation);
    }
    assert!(!has(vcx, "db-linked-note"));
    assert_eq!(note(vcx).as_deref(), Some(text::NOTHING_LINKED_YET));
    assert!(has(vcx, "db-linked-empty"));
}

#[gpui::test]
fn book_5_has_genres_and_a_loan(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "Lanterns");
    assert_eq!(groups(vcx, &host), [GENRES]);
    let loan = loan_relation(vcx, &host);
    assert!(has(vcx, refby_id(loan)));
    assert_eq!(addable(vcx, &host), ["Contributors"]);
    assert_eq!(note(vcx).as_deref(), Some(text::LINKED_OBJECTS_NOTE_VIA));
}

#[gpui::test]
fn empty_reverse_groups_hide(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(
        cx,
        "author",
        "Nobody, Nemo",
        "INSERT INTO author (first_name, last_name) VALUES ('Nemo', 'Nobody');",
    );
    tall(vcx, &host);
    draw(vcx);
    for r in body(vcx, &host).refs {
        assert!(!has(vcx, refby_id(&r.relation)));
    }
    assert!(!has(vcx, "db-linked-note"));
    assert_eq!(note(vcx).as_deref(), Some(text::NOTHING_LINKED_YET));
    // A read-only table with nothing linked: the section, no Add link to….
    let (host, vcx) = open_labelled_env(cx, "book", "A Short Winter", &|env| {
        env.edit_config_book_read_only();
    });
    tall(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-section-linked"));
    assert_eq!(note(vcx).as_deref(), Some(text::NOTHING_LINKED_YET));
    assert!(!has(vcx, "db-add-link"));
}

#[gpui::test]
fn viewing_group_lists_links(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "The Quiet Harbour");
    assert!(!has(vcx, item_id(GENRES, 0)));
    click(vcx, toggle_id(GENRES));
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, item_id(GENRES, 0)));
    assert_eq!(
        fm_ui::probe::tooltip(item_id(GENRES, 0)).as_deref(),
        Some(text::open_object_label("Fiction", "Genres").as_str())
    );
    click(vcx, item_id(GENRES, 0));
    idle(vcx, &host);
    draw(vcx);
    assert!(matches!(
        place(vcx, &host),
        Place::Object { ref table, ref label, .. } if table == "genre" && label == "Fiction"
    ));
    // Back leaves the object, and the list with it.
    host.model.update(vcx, DbmanagerModel::back);
    idle(vcx, &host);
    draw(vcx);
    assert!(!has(vcx, item_id(GENRES, 0)));
}

#[gpui::test]
fn edit_links_opens_and_done_closes(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "The Quiet Harbour");
    click(vcx, edit_id(GENRES));
    draw(vcx);
    assert!(has(vcx, heading_id(GENRES)));
    assert!(has(vcx, editor_id(GENRES)));
    assert!(!has(vcx, edit_id(GENRES)), "the editor replaces the link");
    let search = search_handle(vcx, &host, GENRES);
    assert!(is_focused(vcx, &search), "focus is in the search input");
    click(vcx, done_id(GENRES));
    draw(vcx);
    assert!(!has(vcx, editor_id(GENRES)));
    assert!(has(vcx, toggle_id(GENRES)));
    let toggle = group_handles(vcx, &host, GENRES).toggle;
    assert!(
        is_focused(vcx, &toggle),
        "focus is on the disclosure toggle"
    );
}

#[gpui::test]
fn add_link_opens_an_empty_relation(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "A Short Winter");
    // By keys: the trigger, Down opens, Down again moves to Contributors,
    // Enter picks.
    let trigger = view_focus(vcx, &host, |v| v.add_link_focus.clone());
    vcx.update(|window, cx| trigger.focus(window, cx));
    draw(vcx);
    press(vcx, "down");
    draw(vcx);
    assert!(has(vcx, "db-add-link-item-1"));
    press(vcx, "down");
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(groups(vcx, &host), [CONTRIB]);
    assert!(has(vcx, heading_id(CONTRIB)) && has(vcx, editor_id(CONTRIB)));
    assert_eq!(section(vcx, &host, CONTRIB).linked, 0);
    assert_eq!(addable(vcx, &host), ["Genres"], "no longer listed");
    let search = search_handle(vcx, &host, CONTRIB);
    assert!(is_focused(vcx, &search), "focus is in the search input");
    // Done without a change: the group is gone and listed again, and focus
    // is on Add link to….
    click(vcx, done_id(CONTRIB));
    draw(vcx);
    assert!(no_groups(vcx, &host));
    assert_eq!(addable(vcx, &host), ["Genres", "Contributors"]);
    assert!(is_focused(vcx, &trigger));
}

#[gpui::test]
fn staged_change_keeps_the_editor(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "The Quiet Harbour");
    edit_links(vcx, GENRES);
    let done_tip = |cx: &mut VisualTestContext| {
        fm_ui::probe::begin_frame();
        draw(cx);
        fm_ui::probe::tooltip(done_id(GENRES))
    };
    assert_eq!(
        done_tip(vcx).as_deref(),
        Some(text::links_done_tooltip("Genres").as_str())
    );
    // Tick a row: Done is refused, with the reason.
    let poetry = row(vcx, &host, GENRES, "Poetry");
    click_box(vcx, id("db-m2m", GENRES, &format!("-check-{poetry}")));
    draw(vcx);
    assert_eq!(
        done_tip(vcx),
        fm_ui::text::button_tooltip(
            Some(&text::links_done_tooltip("Genres")),
            Some(&text::links_done_blocked("Genres")),
            None
        )
    );
    click(vcx, done_id(GENRES));
    draw(vcx);
    assert!(has(vcx, editor_id(GENRES)), "Done is disabled");
    // Untick every link: the group stays.
    let fiction = row(vcx, &host, GENRES, "Fiction");
    click_box(vcx, id("db-m2m", GENRES, &format!("-check-{fiction}")));
    draw(vcx);
    assert_eq!(
        host.model.read_with(vcx, |m, _| m.link_group(GENRES)),
        LinkGroup::Editing
    );
    // Undo both: Done is enabled again and the group still shows.
    click(vcx, id("db-m2m", GENRES, &format!("-undo-{poetry}")));
    draw(vcx);
    click(vcx, id("db-m2m", GENRES, &format!("-undo-{fiction}")));
    draw(vcx);
    assert!(host
        .model
        .read_with(vcx, |m, _| m.staged_rows(GENRES).is_empty()));
    assert!(has(vcx, editor_id(GENRES)), "the group still shows");
    assert_eq!(
        done_tip(vcx).as_deref(),
        Some(text::links_done_tooltip("Genres").as_str())
    );
    // A tick on a relation opened from Add link to… keeps its group.
    let (host, vcx) = book(cx, "A Short Winter");
    add_link(vcx, &host, 1);
    click_box(vcx, id("db-m2m", CONTRIB, "-check-0"));
    draw(vcx);
    assert_eq!(
        host.model
            .read_with(vcx, |m, _| m.staged_rows(CONTRIB)[0].stage),
        LinkStage::Add
    );
    assert_eq!(groups(vcx, &host), [CONTRIB]);
    assert!(has(vcx, editor_id(CONTRIB)));
}

#[gpui::test]
fn emptied_relation_hides_after_save_and_done(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "Lanterns");
    edit_links(vcx, GENRES);
    let poetry = row(vcx, &host, GENRES, "Poetry");
    click_box(vcx, id("db-m2m", GENRES, &format!("-check-{poetry}")));
    draw(vcx);
    click(vcx, "db-save");
    idle(vcx, &host);
    draw(vcx);
    // The group stays, editing, with no links.
    assert_eq!(groups(vcx, &host), [GENRES]);
    let data = linked(vcx, &host);
    assert!(data.groups[0].editing);
    assert_eq!(data.groups[0].linked, 0);
    assert!(has(vcx, editor_id(GENRES)));
    click(vcx, done_id(GENRES));
    draw(vcx);
    assert!(no_groups(vcx, &host));
    assert_eq!(addable(vcx, &host), ["Genres", "Contributors"]);
}

#[gpui::test]
fn read_only_relation_and_table(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled_env(cx, "book", "The Quiet Harbour", &|env| {
        env.edit_config_genres_read_only();
    });
    tall(vcx, &host);
    draw(vcx);
    let data = linked(vcx, &host);
    assert!(data.groups[0].read_only && data.groups[0].relation == GENRES);
    assert!(has(vcx, toggle_id(GENRES)));
    assert!(
        !has(vcx, edit_id(GENRES)),
        "no Edit links on a read-only relation"
    );
    assert!(has(vcx, edit_id(CONTRIB)));
    // Book 4's Genres is neither drawn nor listed.
    let (host, vcx) = open_labelled_env(cx, "book", "A Short Winter", &|env| {
        env.edit_config_genres_read_only();
    });
    tall(vcx, &host);
    draw(vcx);
    assert!(no_groups(vcx, &host));
    assert_eq!(addable(vcx, &host), ["Contributors"]);
    // A read-only table: no Edit links, no Add link to…; links still follow.
    let (host, vcx) = open_labelled_env(cx, "book", "The Quiet Harbour", &|env| {
        env.edit_config_book_read_only();
    });
    tall(vcx, &host);
    draw(vcx);
    assert!(!has(vcx, edit_id(GENRES)) && !has(vcx, edit_id(CONTRIB)));
    assert!(!has(vcx, "db-add-link"));
    click(vcx, toggle_id(GENRES));
    idle(vcx, &host);
    draw(vcx);
    click(vcx, item_id(GENRES, 0));
    idle(vcx, &host);
    assert!(matches!(
        place(vcx, &host),
        Place::Object { ref table, .. } if table == "genre"
    ));
}

#[gpui::test]
fn create_form_adds_through_the_menu(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    host.model.update(vcx, |m, cx| m.new_object("book", cx));
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    assert!(
        groups(vcx, &host).is_empty(),
        "no group until one is picked"
    );
    assert!(has(vcx, "db-add-link"));
    assert_eq!(note(vcx).as_deref(), Some(text::NOTHING_LINKED_YET));
    add_link(vcx, &host, 0);
    assert_eq!(groups(vcx, &host), [GENRES]);
    assert!(has(vcx, editor_id(GENRES)));
    click_box(vcx, id("db-m2m", GENRES, "-check-0"));
    draw(vcx);
    let staged = host.model.read_with(vcx, |m, _| {
        m.staged_rows(GENRES)
            .iter()
            .map(|r| r.stage)
            .collect::<Vec<_>>()
    });
    assert_eq!(staged, [LinkStage::Add]);
}

#[gpui::test]
fn saving_disables_link_controls(cx: &mut TestAppContext) {
    // Book 1 without contributions: Genres views, Contributors waits.
    let (host, vcx) = open_labelled(
        cx,
        "book",
        "The Quiet Harbour",
        "DELETE FROM contribution WHERE book_id = 1;",
    );
    tall(vcx, &host);
    draw(vcx);
    click(vcx, toggle_id(GENRES));
    idle(vcx, &host);
    draw(vcx);
    type_into(vcx, "db-edit-pages", "400");
    host.model.update(vcx, DbmanagerModel::save);
    fm_ui::probe::begin_frame();
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(host.model.read_with(vcx, |m, _| m.saving()));
    let waiting = |what: &str| {
        fm_ui::text::button_tooltip(Some(what), Some(text::REASON_SAVING), None).expect("a tooltip")
    };
    for name in [edit_id(GENRES), "db-add-link"] {
        let what = if name == "db-add-link" {
            text::ADD_LINK_TOOLTIP.to_owned()
        } else {
            text::edit_links_tooltip("Genres")
        };
        assert_eq!(fm_ui::probe::tooltip(name), Some(waiting(&what)), "{name}");
    }
    assert_eq!(
        fm_ui::probe::tooltip(item_id(GENRES, 0)),
        Some(waiting(&text::open_object_label("Fiction", "Genres"))),
    );
    click(vcx, edit_id(GENRES));
    assert_eq!(
        host.model.read_with(vcx, |m, _| m.link_group(GENRES)),
        LinkGroup::Viewing,
        "Edit links is disabled"
    );
    idle(vcx, &host);
}

#[gpui::test]
fn saving_disables_done(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "The Quiet Harbour");
    edit_links(vcx, GENRES);
    type_into(vcx, "db-edit-pages", "400");
    host.model.update(vcx, DbmanagerModel::save);
    fm_ui::probe::begin_frame();
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(host.model.read_with(vcx, |m, _| m.saving()));
    assert_eq!(
        fm_ui::probe::tooltip(done_id(GENRES)),
        fm_ui::text::button_tooltip(
            Some(&text::links_done_tooltip("Genres")),
            Some(text::REASON_SAVING),
            None
        )
    );
    click(vcx, done_id(GENRES));
    assert!(has(vcx, editor_id(GENRES)));
    idle(vcx, &host);
}

#[gpui::test]
fn reverse_groups_follow_the_many_to_many_groups(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "author", "Okafor, Tomas", "");
    tall(vcx, &host);
    draw(vcx);
    let data = linked(vcx, &host);
    assert_eq!(data.groups.len(), 1);
    let group = &data.groups[0];
    assert_eq!(group.heading, "Contributions");
    assert_eq!(
        text::m2m_group_title(&group.heading, group.linked),
        "Contributions \u{b7} 1 linked"
    );
    let books = body(vcx, &host)
        .refs
        .into_iter()
        .find(|r| r.table == "book")
        .expect("the books relation");
    assert!(books.count > 0);
    assert!(books.title.contains("via Author"), "{}", books.title);
    assert!(
        bounds(vcx, group_id(leak(group.relation.clone()))).bottom()
            <= bounds(vcx, refby_id(leak(books.relation.clone()))).top()
    );
    assert_eq!(note(vcx).as_deref(), Some(text::LINKED_OBJECTS_NOTE_VIA));
}

/// Types Tomas Okafor's position, ticks Poetry and edits a field: three
/// places with changes.
fn three_places(cx: &mut VisualTestContext, host: &Host) {
    type_into(cx, "db-edit-pages", "400");
    edit_links(cx, GENRES);
    edit_links(cx, CONTRIB);
    let poetry = row(cx, host, GENRES, "Poetry");
    click_box(cx, id("db-m2m", GENRES, &format!("-check-{poetry}")));
    draw(cx);
    let okafor = row(cx, host, CONTRIB, "Okafor, Tomas");
    type_into(
        cx,
        leak(format!("db-link-{CONTRIB}-{okafor}-position")),
        "2",
    );
}

#[gpui::test]
fn save_bar_jump_links(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "The Quiet Harbour");
    let jumps = [
        "db-save-jump-fields",
        "db-save-jump-m2m-m2m:book_genre",
        "db-save-jump-m2m-m2m:contribution",
    ];
    for name in jumps {
        assert!(!has(vcx, name), "none when clean");
    }
    three_places(vcx, &host);
    let mut left = f32::MIN;
    for (name, (place, n)) in jumps
        .iter()
        .zip([("Fields", 1), ("Genres", 1), ("Contributors", 1)])
    {
        assert!(has(vcx, name), "{name}");
        let x: f32 = bounds(vcx, name).left().into();
        assert!(x > left, "{name} comes in sheet order");
        left = x;
        assert_eq!(
            fm_ui::probe::tooltip(name).as_deref(),
            Some(text::go_to_section_tooltip(place, n).as_str())
        );
    }
    let data = save_data(vcx, &host);
    assert_eq!(
        data.parts.iter().map(|p| p.count).sum::<usize>(),
        data.count
    );
    assert_eq!(
        status(vcx),
        "3 unsaved changes \u{b7} Fields 1 \u{b7} Genres 1 \u{b7} Contributors 1"
    );
    // Discarding makes them go.
    click(vcx, "db-discard");
    draw(vcx);
    for name in jumps {
        assert!(!has(vcx, name), "none when clean");
    }
    // The create form has none.
    host.model.update(vcx, |m, cx| m.new_object("book", cx));
    idle(vcx, &host);
    tall(vcx, &host);
    type_into(vcx, "db-edit-title", "A new one");
    for name in jumps {
        assert!(!has(vcx, name), "none on the create form");
    }
}

#[gpui::test]
fn jump_link_focuses_and_reveals_the_target(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    draw(vcx);
    type_into(vcx, "db-edit-pages", "400");
    // A change to Tomas Okafor's link, through the model: its group is below
    // the fold of the default window.
    let key = host
        .model
        .read_with(vcx, |m, _| {
            m.m2m(CONTRIB)
                .and_then(|s| s.page.as_ref())
                .and_then(|p| p.items.iter().find(|o| o.label == "Okafor, Tomas"))
                .map(|o| o.key.clone())
        })
        .expect("Okafor");
    host.model
        .update(vcx, |m, cx| m.toggle_link(CONTRIB, &key, cx));
    draw(vcx);
    let target = heading_id(CONTRIB);
    assert!(
        !in_scroll(vcx, target),
        "the Contributors group is below the fold"
    );
    let jump = view_focus(vcx, &host, |v| {
        v.jump_focus
            .get(&SectionKey::Relation(CONTRIB.to_owned()))
            .cloned()
            .expect("a jump handle")
    });
    vcx.update(|window, cx| jump.focus(window, cx));
    press(vcx, "enter");
    next_frame(vcx);
    let heading = group_handles(vcx, &host, CONTRIB).heading;
    assert!(is_focused(vcx, &heading), "the heading has focus");
    assert!(in_scroll(vcx, target), "and is in view");
    // The Fields link goes back up.
    let fields = view_focus(vcx, &host, |v| {
        v.jump_focus
            .get(&SectionKey::Fields)
            .cloned()
            .expect("handle")
    });
    vcx.update(|window, cx| fields.focus(window, cx));
    press(vcx, "enter");
    next_frame(vcx);
    let heading = view_focus(vcx, &host, |v| v.fields_heading_focus.clone());
    assert!(is_focused(vcx, &heading));
    assert!(in_scroll(vcx, "db-section-fields-heading"));
    // Tab goes to the first field editor.
    press(vcx, "tab");
    draw(vcx);
    let first = host.view.read_with(vcx, |v, cx| {
        match v.inputs.get("title").expect("the title input") {
            values::FieldInput::Line(s) => s.read(cx).focus_handle(cx),
            values::FieldInput::Area(s) => s.read(cx).focus_handle(cx),
        }
    });
    assert!(is_focused(vcx, &first));
}

#[gpui::test]
fn save_bar_tab_order(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "The Quiet Harbour");
    three_places(vcx, &host);
    let handles: Vec<gpui::FocusHandle> = host.view.read_with(vcx, |v, _| {
        let mut all: Vec<_> = [
            SectionKey::Fields,
            SectionKey::Relation(GENRES.to_owned()),
            SectionKey::Relation(CONTRIB.to_owned()),
        ]
        .iter()
        .map(|k| v.jump_focus.get(k).cloned().expect("a jump handle"))
        .collect();
        all.push(v.discard_focus.clone());
        all.push(v.save_focus.clone());
        all
    });
    vcx.update(|window, cx| handles[0].focus(window, cx));
    for (i, handle) in handles.iter().enumerate() {
        assert!(is_focused(vcx, handle), "forward step {i}");
        press(vcx, "tab");
        draw(vcx);
    }
    // Back from Save to the first jump link.
    vcx.update(|window, cx| handles[4].focus(window, cx));
    for i in (0..4).rev() {
        press(vcx, "shift-tab");
        draw(vcx);
        assert!(is_focused(vcx, &handles[i]), "backward step {i}");
    }
}

#[gpui::test]
fn vanished_control_hands_focus_to_the_sheet_heading(cx: &mut TestAppContext) {
    // A jump link whose place became clean.
    let (host, vcx) = book(cx, "The Quiet Harbour");
    let key = host
        .model
        .read_with(vcx, |m, _| {
            m.m2m(GENRES)
                .and_then(|s| s.page.as_ref())
                .and_then(|p| p.items.iter().find(|o| o.label == "Poetry"))
                .map(|o| o.key.clone())
        })
        .expect("Poetry");
    host.model
        .update(vcx, |m, cx| m.toggle_link(GENRES, &key, cx));
    draw(vcx);
    let jump = view_focus(vcx, &host, |v| {
        v.jump_focus
            .get(&SectionKey::Relation(GENRES.to_owned()))
            .cloned()
            .expect("a jump handle")
    });
    vcx.update(|window, cx| jump.focus(window, cx));
    draw(vcx);
    assert!(is_focused(vcx, &jump));
    host.model
        .update(vcx, |m, cx| m.undo_link(GENRES, &key, cx));
    draw(vcx);
    assert!(!has(vcx, "db-save-jump-m2m-m2m:book_genre"));
    assert!(sheet_heading_focused(vcx, &host), "the jump link vanished");

    // A group a reload hid.
    let (host, vcx) = book(cx, "Lanterns");
    let toggle = group_handles(vcx, &host, GENRES).toggle;
    vcx.update(|window, cx| toggle.focus(window, cx));
    draw(vcx);
    assert!(is_focused(vcx, &toggle));
    host.env.exec("DELETE FROM book_genre WHERE book_id = 5;");
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    draw(vcx);
    assert!(!has(vcx, group_id(GENRES)));
    assert!(sheet_heading_focused(vcx, &host), "the group was hidden");

    // A reverse group whose count became 0.
    let (host, vcx) = book(cx, "The Quiet Harbour");
    let loan = loan_relation(vcx, &host);
    click(vcx, refby_id(loan));
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, id("db-refby", loan, "-item-0")));
    // Tab until focus is inside the reverse group (its toggle, then its link).
    let container = host.view.read_with(vcx, |v, _| {
        v.checklist.reverse_handle(loan).cloned().expect("a handle")
    });
    vcx.update(gpui::Window::focus_next);
    for _ in 0..60 {
        if vcx.update(|window, cx| container.contains_focused(window, cx)) {
            break;
        }
        press(vcx, "tab");
        draw(vcx);
    }
    press(vcx, "tab");
    draw(vcx);
    assert!(vcx.update(|window, cx| container.contains_focused(window, cx)));
    host.env.exec("DELETE FROM loan WHERE book_id = 1;");
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    draw(vcx);
    assert!(!has(vcx, refby_id(loan)));
    assert!(sheet_heading_focused(vcx, &host), "the reverse group hid");
    assert_eq!(note(vcx).as_deref(), Some(text::LINKED_OBJECTS_NOTE));
}

#[gpui::test]
fn reverse_group_hides_mid_read(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "The Quiet Harbour");
    let loan = loan_relation(vcx, &host);
    // Open the list through the model, without parking the executor: the
    // page read is still in flight.
    host.model
        .update(vcx, |m, cx| m.open_referenced_by(loan, cx));
    assert!(
        host.model
            .read_with(vcx, |m, _| m.referenced_by(loan).is_some_and(|l| l.loading)),
        "the read is in flight"
    );
    host.env.exec("DELETE FROM loan WHERE book_id = 1;");
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    draw(vcx);
    assert!(!has(vcx, refby_id(loan)), "the group is not drawn");
    assert!(!has(vcx, id("db-refby", loan, "-item-0")));
}

#[gpui::test]
fn tab_order_through_linked_objects(cx: &mut TestAppContext) {
    // Book 5: Add link to… (Contributors), the Genres group, the loan group.
    let (host, vcx) = book(cx, "Lanterns");
    let loan = loan_relation(vcx, &host);
    let add = view_focus(vcx, &host, |v| v.add_link_focus.clone());
    let genres = group_handles(vcx, &host, GENRES);
    let headings = |cx: &mut VisualTestContext, host: &Host| {
        let (fields, genres) = (
            view_focus(cx, host, |v| v.fields_heading_focus.clone()),
            group_handles(cx, host, GENRES).heading,
        );
        is_focused(cx, &fields) || is_focused(cx, &genres) || sheet_heading_focused(cx, host)
    };
    vcx.update(|window, cx| add.focus(window, cx));
    draw(vcx);
    assert!(is_focused(vcx, &add) && !headings(vcx, &host));
    press(vcx, "tab");
    draw(vcx);
    assert!(is_focused(vcx, &genres.toggle), "the group's toggle");
    press(vcx, "tab");
    draw(vcx);
    assert!(is_focused(vcx, &genres.edit), "then Edit links");
    assert!(!headings(vcx, &host));
    press(vcx, "tab");
    draw(vcx);
    // The loan group's toggle: its disclosure button.
    let container = host.view.read_with(vcx, |v, _| {
        v.checklist.reverse_handle(loan).cloned().expect("a handle")
    });
    assert!(
        vcx.update(|window, cx| container.contains_focused(window, cx)),
        "then the reverse group's toggle"
    );
    assert!(!headings(vcx, &host));
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert!(
        has(vcx, id("db-refby", loan, "-item-0")),
        "the loan toggle opened"
    );
    // Editing: Done first, then the search.
    vcx.update(|window, cx| genres.edit.focus(window, cx));
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    let search = search_handle(vcx, &host, GENRES);
    assert!(is_focused(vcx, &search));
    vcx.update(|window, cx| add.focus(window, cx));
    press(vcx, "tab");
    draw(vcx);
    let done = group_handles(vcx, &host, GENRES).done;
    assert!(is_focused(vcx, &done), "Done comes first");
    assert!(!headings(vcx, &host));
    press(vcx, "tab");
    draw(vcx);
    assert!(is_focused(vcx, &search), "then the editor's controls");
    assert!(!headings(vcx, &host));
}

#[gpui::test]
fn editor_control_lost_when_the_group_turns_read_only(cx: &mut TestAppContext) {
    // (a) Editing turns to viewing while focus is in the editor's search.
    let (host, vcx) = book(cx, "The Quiet Harbour");
    edit_links(vcx, GENRES);
    let search = search_handle(vcx, &host, GENRES);
    vcx.update(|window, cx| search.focus(window, cx));
    draw(vcx);
    assert!(is_focused(vcx, &search));
    host.env.edit_config_genres_read_only();
    host.model.update(vcx, DbmanagerModel::config_file_changed);
    idle(vcx, &host);
    draw(vcx);
    assert!(!has(vcx, editor_id(GENRES)), "the editor is gone");
    assert!(sheet_heading_focused(vcx, &host), "the search vanished");

    // (b) Edit links disappears while it has focus.
    let (host, vcx) = book(cx, "The Quiet Harbour");
    let edit = group_handles(vcx, &host, GENRES).edit;
    vcx.update(|window, cx| edit.focus(window, cx));
    draw(vcx);
    assert!(is_focused(vcx, &edit));
    host.env.edit_config_genres_read_only();
    host.model.update(vcx, DbmanagerModel::config_file_changed);
    idle(vcx, &host);
    draw(vcx);
    assert!(!has(vcx, edit_id(GENRES)), "Edit links is gone");
    assert!(sheet_heading_focused(vcx, &host), "Edit links vanished");
}

#[gpui::test]
fn add_link_trigger_lost_when_nothing_is_addable(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "A Short Winter");
    let trigger = view_focus(vcx, &host, |v| v.add_link_focus.clone());
    vcx.update(|window, cx| trigger.focus(window, cx));
    draw(vcx);
    assert!(is_focused(vcx, &trigger));
    host.env
        .exec("INSERT INTO book_genre SELECT 4, code FROM genre LIMIT 1;");
    host.env
        .exec("INSERT INTO contribution (book_id, author_id) SELECT 4, id FROM author LIMIT 1;");
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(addable(vcx, &host).len(), 0);
    assert!(!has(vcx, "db-add-link"));
    assert!(sheet_heading_focused(vcx, &host), "the trigger vanished");
}
