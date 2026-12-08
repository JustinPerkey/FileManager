//! View tests of U15: the Fields section, changed references, the stage
//! tags, Undo tooltips, "Was: ..." and the checklist header, over the example
//! database: "The Quiet Harbour" (book 1) has the genre Fiction and the
//! contributor Tomas Okafor.

use super::*;

use super::super::checklist::{self, Section};
use super::super::values::EditorKind;
use crate::tools::dbmanager::draft::{self, EditorInput, LinkStage};

const GENRES: &str = "m2m:book_genre";
const CONTRIB: &str = "m2m:contribution";

fn book(cx: &mut TestAppContext) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    edit_links(vcx, GENRES);
    edit_links(vcx, CONTRIB);
    (host, vcx)
}

fn section(cx: &mut VisualTestContext, host: &Host, relation: &str) -> Section {
    host.model
        .read_with(cx, |m, _| checklist::read(m))
        .into_iter()
        .find(|s| s.relation == relation)
        .unwrap_or_else(|| panic!("no section {relation}"))
}

fn row_labelled(s: &Section, label: &str) -> usize {
    s.rows
        .iter()
        .position(|r| r.label == label)
        .unwrap_or_else(|| panic!("no row {label}"))
}

fn name(relation: &str, rest: &str) -> &'static str {
    leak(format!("db-m2m-{relation}-{rest}"))
}

fn check(cx: &mut VisualTestContext, relation: &str, n: usize) {
    click_box(cx, name(relation, &format!("check-{n}")));
    draw(cx);
}

fn first_unlinked(s: &Section) -> usize {
    s.rows.iter().position(|r| !r.linked).expect("unlinked row")
}

#[gpui::test]
fn fields_section_comes_first(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    assert!(has(vcx, "db-section-fields"));
    let fields = bounds(vcx, "db-section-fields");
    assert!(fields.bottom() <= bounds(vcx, "db-m2m-m2m:book_genre").origin.y);
    assert!(fields.bottom() <= bounds(vcx, "db-m2m-m2m:contribution").origin.y);
    assert!(fields.bottom() <= bounds(vcx, "db-section-linked").origin.y);
    assert!(has(vcx, "db-sheet-fields"));
    host.model.update(vcx, |m, cx| m.new_object("book", cx));
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-sheet-new"));
    assert!(has(vcx, "db-section-fields"));
    assert!(bounds(vcx, "db-section-fields").bottom() <= bounds(vcx, "db-section-linked").origin.y);
}

#[gpui::test]
fn fields_chip_counts_changed_fields(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    assert!(!has(vcx, "db-section-fields-chip"), "none when clean");
    type_into(vcx, "db-edit-pages", "401");
    assert!(has(vcx, "db-section-fields-chip"));
    let changed = body(vcx, &host)
        .fields
        .iter()
        .filter(|f| f.editor.as_ref().is_some_and(|e| e.changed))
        .count();
    assert_eq!(changed, 1);
    assert_eq!(text::edited_count(changed), "1 edited");
    assert_eq!(
        fm_ui::probe::text("db-section-fields-chip"),
        Some(text::edited_count(changed))
    );
    // The create form never has the chip, whatever is typed.
    host.model.update(vcx, |m, cx| {
        m.discard(cx);
        m.new_object("book", cx);
    });
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    type_into(vcx, "db-edit-pages", "12");
    assert!(has(vcx, "db-sheet-new"));
    assert!(!has(vcx, "db-section-fields-chip"));
}

fn ref_parts(vcx: &mut VisualTestContext, column: &str) -> (bool, bool, bool) {
    (
        has(vcx, leak(format!("db-ref-was-{column}"))),
        has(vcx, leak(format!("db-ref-now-{column}"))),
        has(vcx, leak(format!("db-follow-{column}"))),
    )
}

#[gpui::test]
fn changed_reference_shows_old_and_new(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    assert_eq!(ref_parts(vcx, "author_id"), (false, false, true));
    // Pick another author through the picker.
    click(vcx, "db-change-author_id");
    idle(vcx, &host);
    draw(vcx);
    let (n, label) = host.model.read_with(vcx, |m, _| {
        let p = m.picker().expect("the picker");
        let stored = match m.draft().and_then(|d| d.input("author_id")) {
            Some(draft::Input::Reference(Some(p))) => p.label.clone(),
            other => panic!("no author: {other:?}"),
        };
        p.items
            .iter()
            .enumerate()
            .find(|(_, i)| i.label != stored)
            .map(|(n, i)| (n, i.label.clone()))
            .expect("another author")
    });
    click(vcx, leak(format!("db-picker-row-{n}")));
    draw(vcx);
    assert_eq!(ref_parts(vcx, "author_id"), (true, true, false));
    let b = body(vcx, &host);
    let f = field(&b, "author_id");
    assert!(matches!(
        &f.value,
        super::super::values::Value::Reference { .. }
    ));
    assert!(matches!(
        f.editor.as_ref().map(|e| &e.kind),
        Some(EditorKind::Reference { staged: Some(s), .. }) if *s == label
    ));
    // The old part is bounds-left of the arrow and the new part.
    assert!(
        bounds(vcx, "db-ref-was-author_id").right() <= bounds(vcx, "db-ref-now-author_id").origin.x
    );
    // Clear on the nullable reference: now is Not set.
    assert_eq!(ref_parts(vcx, "publisher_id"), (false, false, true));
    click(vcx, "db-clear-publisher_id");
    draw(vcx);
    assert_eq!(ref_parts(vcx, "publisher_id"), (true, true, false));
    let b = body(vcx, &host);
    assert!(matches!(
        field(&b, "publisher_id").editor.as_ref().map(|e| &e.kind),
        Some(EditorKind::Reference { staged: None, .. })
    ));
    // Reverting the field (what Escape in a field does) brings the link back.
    host.model
        .update(vcx, |m, cx| m.revert_field("publisher_id", cx));
    draw(vcx);
    assert_eq!(ref_parts(vcx, "publisher_id"), (false, false, true));
    // Discard brings the author back too.
    host.model.update(vcx, DbmanagerModel::discard);
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(ref_parts(vcx, "author_id"), (false, false, true));
}

#[gpui::test]
fn create_form_reference_has_no_old_part(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    host.model.update(vcx, |m, cx| m.new_object("book", cx));
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    click(vcx, "db-change-author_id");
    idle(vcx, &host);
    draw(vcx);
    click(vcx, "db-picker-row-0");
    draw(vcx);
    assert_eq!(ref_parts(vcx, "author_id"), (false, false, false));
}

/// Stages an add of the first unlinked genre, a removal of Fiction and an
/// edit of Tomas Okafor's role; returns the three row numbers.
fn stage_three(vcx: &mut VisualTestContext, host: &Host) -> (usize, usize, usize) {
    let genres = section(vcx, host, GENRES);
    let (add, remove) = (first_unlinked(&genres), row_labelled(&genres, "Fiction"));
    check(vcx, GENRES, add);
    check(vcx, GENRES, remove);
    let contributors = section(vcx, host, CONTRIB);
    let edit = contributors
        .rows
        .iter()
        .position(|r| r.linked)
        .expect("Tomas");
    let key = contributors.rows[edit].key.clone();
    host.model.update(vcx, |m, cx| {
        m.edit_link_field(
            CONTRIB,
            &key,
            "role",
            EditorInput::Choice(Some("translator".to_owned())),
            cx,
        );
    });
    draw(vcx);
    (add, remove, edit)
}

#[gpui::test]
fn stage_tags_sit_with_the_label(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let (add, remove, edit) = stage_three(vcx, &host);
    let genres = section(vcx, &host, GENRES);
    assert_eq!(genres.rows[add].stage, Some(LinkStage::Add));
    assert_eq!(genres.rows[remove].stage, Some(LinkStage::Remove));
    assert_eq!(
        section(vcx, &host, CONTRIB).rows[edit].stage,
        Some(LinkStage::Update)
    );
    for (relation, n) in [(GENRES, add), (GENRES, remove), (CONTRIB, edit)] {
        let cell = bounds(vcx, name(relation, &format!("row-{n}-label")));
        let stage = bounds(vcx, name(relation, &format!("row-{n}-stage")));
        let check = bounds(vcx, name(relation, &format!("check-{n}")));
        let undo = bounds(vcx, name(relation, &format!("undo-{n}")));
        assert!(cell.contains(&stage.origin) && cell.contains(&check.origin));
        assert!(stage.right() <= cell.right() + px(0.5));
        assert!(
            stage.origin.x >= check.right() || stage.origin.y >= check.bottom(),
            "the tag follows the checkbox"
        );
        assert!(
            cell.right() <= undo.origin.x || cell.bottom() <= undo.origin.y,
            "Undo is after the label cell: {relation} {n} {cell:?} {undo:?}"
        );
    }
}

#[gpui::test]
fn undo_tooltips_name_the_change(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let (add, remove, edit) = stage_three(vcx, &host);
    let genres = section(vcx, &host, GENRES);
    let contributors = section(vcx, &host, CONTRIB);
    let tip =
        |relation: &str, n: usize| fm_ui::probe::tooltip(name(relation, &format!("undo-{n}")));
    assert_eq!(
        tip(GENRES, add),
        Some(text::undo_add_tooltip(&genres.rows[add].label))
    );
    assert_eq!(
        tip(GENRES, remove),
        Some(text::undo_remove_tooltip("Fiction"))
    );
    assert_eq!(
        tip(CONTRIB, edit),
        Some(text::undo_edit_tooltip(&contributors.rows[edit].label))
    );
    assert_eq!(
        text::undo_remove_tooltip("Fiction"),
        "Undo removing Fiction"
    );
}

#[gpui::test]
fn edited_link_field_shows_was(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let (_, _, edit) = stage_three(vcx, &host);
    let s = section(vcx, &host, CONTRIB);
    let role = s.rows[edit]
        .link
        .as_ref()
        .and_then(|l| l.fields.iter().find(|f| f.column == "role"))
        .expect("role");
    let expected = host.model.read_with(vcx, |m, _| {
        let view = m
            .table_view("book")
            .and_then(|t| t.many_to_many.iter().find(|r| r.relation == CONTRIB))
            .and_then(|r| r.link_fields.iter().find(|f| f.column == "role"))
            .expect("the role view");
        let option = m
            .m2m(CONTRIB)
            .and_then(|st| st.page.as_ref())
            .and_then(|p| p.items.iter().find(|o| o.key == s.rows[edit].key))
            .expect("the option");
        let stored = option
            .link_values
            .as_deref()
            .and_then(|v| v.iter().find(|v| v.column == "role"));
        text::was_value(&draft::stored_text(view, stored))
    });
    assert_eq!(role.was.as_deref(), Some(expected.as_str()));
    assert!(
        has(vcx, leak(format!("db-link-{CONTRIB}-{edit}-role-hint"))),
        "a changed field with no hint still has its line"
    );
    // A new contributor, edited: no Was.
    let add = first_unlinked(&s);
    check(vcx, CONTRIB, add);
    let key = section(vcx, &host, CONTRIB).rows[add].key.clone();
    host.model.update(vcx, |m, cx| {
        m.edit_link_field(
            CONTRIB,
            &key,
            "role",
            EditorInput::Choice(Some("translator".to_owned())),
            cx,
        );
    });
    draw(vcx);
    let s = section(vcx, &host, CONTRIB);
    let fields = &s.rows[add].link.as_ref().expect("link fields").fields;
    assert!(fields.iter().all(|f| f.was.is_none()));
    assert!(fields.iter().any(|f| f.edited));
}

#[gpui::test]
fn off_page_group_heading_and_place(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let genres = section(vcx, &host, GENRES);
    check(vcx, GENRES, first_unlinked(&genres));
    host.model.update(vcx, |m, cx| {
        m.set_m2m_query(GENRES, "zzz-nothing", false, 0, cx);
    });
    idle(vcx, &host);
    draw(vcx);
    let s = section(vcx, &host, GENRES);
    assert_eq!(s.off_page.len(), 1);
    assert_eq!(
        text::off_page_heading(s.off_page.len()),
        "Unsaved changes not shown below (1)"
    );
    assert_eq!(
        fm_ui::probe::text(&format!("db-m2m-{GENRES}-off-page-heading")),
        Some(text::off_page_heading(s.off_page.len()))
    );
    let group = bounds(vcx, name(GENRES, "not-saved"));
    assert!(group.bottom() <= bounds(vcx, name(GENRES, "search")).origin.y);
    assert!(has(vcx, name(GENRES, "undo-off-0")));
    assert!(has(vcx, name(GENRES, "staged-0")));
}

#[gpui::test]
fn checklist_chip_matches_counts(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let chip = |vcx: &mut VisualTestContext, relation: &str| has(vcx, name(relation, "chip"));
    for relation in [GENRES, CONTRIB] {
        let s = section(vcx, &host, relation);
        assert_eq!(s.linked, 1);
        assert_eq!(text::link_changes(s.to_add, s.to_remove, s.to_update), None);
        assert!(!chip(vcx, relation), "none when clean");
    }
    stage_three(vcx, &host);
    let g = section(vcx, &host, GENRES);
    assert_eq!((g.to_add, g.to_remove, g.to_update), (1, 1, 0));
    assert_eq!(
        text::link_changes(g.to_add, g.to_remove, g.to_update).as_deref(),
        Some("1 to add \u{b7} 1 to remove")
    );
    let c = section(vcx, &host, CONTRIB);
    assert_eq!((c.to_add, c.to_remove, c.to_update), (0, 0, 1));
    assert_eq!(
        text::link_changes(c.to_add, c.to_remove, c.to_update).as_deref(),
        Some("1 edited")
    );
    assert!(chip(vcx, GENRES) && chip(vcx, CONTRIB));
    for (relation, s) in [(GENRES, &g), (CONTRIB, &c)] {
        assert_eq!(
            fm_ui::probe::text(&format!("db-m2m-{relation}-chip")),
            text::link_changes(s.to_add, s.to_remove, s.to_update)
        );
    }
}

#[gpui::test]
fn tab_order_through_a_staged_row_is_unchanged(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let s = section(vcx, &host, CONTRIB);
    let linked = s.rows.iter().position(|r| r.linked).expect("Tomas");
    type_into(
        vcx,
        leak(format!("db-link-{CONTRIB}-{linked}-position")),
        "3",
    );
    assert_eq!(
        section(vcx, &host, CONTRIB).rows[linked].stage,
        Some(LinkStage::Update)
    );
    // Tab from Position reaches Undo, not the stage tag.
    press(vcx, "tab");
    press(vcx, "enter");
    draw(vcx);
    assert_eq!(
        section(vcx, &host, CONTRIB).rows[linked].stage,
        None,
        "the first Tab after Position reaches Undo"
    );
    // Stage again; two Tabs reach Open, which asks before leaving.
    type_into(
        vcx,
        leak(format!("db-link-{CONTRIB}-{linked}-position")),
        "4",
    );
    press(vcx, "tab");
    press(vcx, "tab");
    press(vcx, "enter");
    draw(vcx);
    idle(vcx, &host);
    assert!(
        host.model
            .read_with(vcx, |m, _| m.leave_request().is_some()),
        "the second Tab reaches Open"
    );
}

#[gpui::test]
fn shift_tab_from_position_reaches_the_checkbox_in_two_stops(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let s = section(vcx, &host, CONTRIB);
    let linked = s.rows.iter().position(|r| r.linked).expect("Tomas");
    type_into(
        vcx,
        leak(format!("db-link-{CONTRIB}-{linked}-position")),
        "3",
    );
    press(vcx, "shift-tab");
    press(vcx, "shift-tab");
    press(vcx, "space");
    draw(vcx);
    assert_eq!(
        section(vcx, &host, CONTRIB).rows[linked].stage,
        Some(LinkStage::Remove),
        "Role, then the checkbox; the stage tag is no stop"
    );
}
