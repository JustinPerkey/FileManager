//! View tests of the link-field editors (U10), over the example database:
//! "The Quiet Harbour" (book 1) is linked to Tomas Okafor in
//! `m2m:contribution` with the role editor and no position; the relation's
//! link fields are `role` (a select, default "editor") and `position` (an
//! integer from 1 to 99).

use super::*;

use super::super::checklist::{self, Section};
use super::super::link_fields::LinkEditor;
use crate::tools::dbmanager::draft::LinkStage;

const CONTRIB: &str = "m2m:contribution";

fn link_tag(n: usize, field: &str) -> &'static str {
    leak(format!("db-link-{CONTRIB}-{n}-{field}"))
}

fn book(cx: &mut TestAppContext) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    (host, vcx)
}

fn contributors(cx: &mut VisualTestContext, host: &Host) -> Section {
    host.model
        .read_with(cx, |m, _| checklist::read(m))
        .into_iter()
        .find(|s| s.relation == CONTRIB)
        .expect("the contributors section")
}

fn linked_row(s: &Section) -> usize {
    s.rows.iter().position(|r| r.linked).expect("a linked row")
}

fn unlinked_row(s: &Section) -> usize {
    s.rows
        .iter()
        .position(|r| !r.linked)
        .expect("an unlinked row")
}

fn field_of<'a>(
    s: &'a Section,
    n: usize,
    column: &str,
) -> Option<&'a super::super::link_fields::LinkField> {
    s.rows[n]
        .link
        .as_ref()?
        .fields
        .iter()
        .find(|f| f.column == column)
}

#[gpui::test]
fn link_fields_on_linked_and_added_rows(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let s = contributors(vcx, &host);
    let (linked, other) = (linked_row(&s), unlinked_row(&s));
    // The linked row has both editors; an unlinked row has none.
    assert!(matches!(
        field_of(&s, linked, "role").map(|f| &f.editor),
        Some(LinkEditor::Select { selected: Some(v), .. }) if v == "editor"
    ));
    assert!(matches!(
        field_of(&s, linked, "position").map(|f| &f.editor),
        Some(LinkEditor::Line { text, mono: true }) if text.is_empty()
    ));
    assert!(has(vcx, link_tag(linked, "role")) && has(vcx, link_tag(linked, "position")));
    assert!(s.rows[other].link.is_none());
    assert!(!has(vcx, link_tag(other, "role")));
    // Nothing is edited yet.
    assert!(!field_of(&s, linked, "role").expect("role").edited);
    // The tooltip names the field and the object.
    let label = s.rows[linked].label.clone();
    assert_eq!(
        fm_ui::probe::tooltip(link_tag(linked, "position")),
        Some(text::link_field_label(
            &field_of(&s, linked, "position")
                .expect("position")
                .display_name,
            &label,
        ))
    );
    // Ticking a row stages an add with the default prefilled.
    click_box(vcx, leak(format!("db-m2m-{CONTRIB}-check-{other}")));
    draw(vcx);
    let s = contributors(vcx, &host);
    assert_eq!(
        s.rows[other].stage,
        Some(LinkStage::Add),
        "ticked row is a staged add"
    );
    assert!(matches!(
        field_of(&s, other, "role").map(|f| &f.editor),
        Some(LinkEditor::Select { selected: Some(v), .. }) if v == "editor"
    ));
    assert!(has(vcx, link_tag(other, "role")) && has(vcx, link_tag(other, "position")));
    // Unticking again takes the editors away.
    click_box(vcx, leak(format!("db-m2m-{CONTRIB}-check-{other}")));
    draw(vcx);
    assert!(!has(vcx, link_tag(other, "position")));
}

#[gpui::test]
fn editing_link_field_tags_edited(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let linked = linked_row(&contributors(vcx, &host));
    type_into(vcx, link_tag(linked, "position"), "3");
    let s = contributors(vcx, &host);
    assert_eq!(s.rows[linked].stage, Some(LinkStage::Update));
    let position = field_of(&s, linked, "position").expect("position");
    assert!(position.edited);
    assert!(!field_of(&s, linked, "role").expect("role").edited);
    assert!(matches!(&position.editor, LinkEditor::Line { text, .. } if text == "3"));
    // The model holds the edit; the row is tagged Edited with an Undo.
    let key = s.rows[linked].key.clone();
    let held = host.model.read_with(vcx, |m, _| {
        m.staged_link(CONTRIB, &key)
            .map(|l| (l.stage(), l.changed("position")))
    });
    assert_eq!(held, Some((LinkStage::Update, true)));
    assert!(has(vcx, tag_name_undo(linked)));
    assert_eq!(s.counts, "1 linked");
    // A choice goes through the model the same way.
    host.model.update(vcx, |m, cx| {
        m.edit_link_field(
            CONTRIB,
            &key,
            "role",
            crate::tools::dbmanager::draft::EditorInput::Choice(Some("translator".to_owned())),
            cx,
        );
    });
    draw(vcx);
    let s = contributors(vcx, &host);
    let role = field_of(&s, linked, "role").expect("role");
    assert!(role.edited);
    assert!(
        matches!(&role.editor, LinkEditor::Select { selected: Some(v), .. } if v == "translator")
    );
    // Undo puts the stored values back.
    click(vcx, tag_name_undo(linked));
    draw(vcx);
    let s = contributors(vcx, &host);
    assert_eq!(s.rows[linked].stage, None);
    assert!(!field_of(&s, linked, "position").expect("position").edited);
    assert!(matches!(
        &field_of(&s, linked, "position").expect("position").editor,
        LinkEditor::Line { text, .. } if text.is_empty()
    ));
}

fn tag_name_undo(n: usize) -> &'static str {
    leak(format!("db-m2m-{CONTRIB}-undo-{n}"))
}

#[gpui::test]
fn create_only_link_field_read_only_on_existing(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled_with(cx, "book", "The Quiet Harbour", "", &|config| {
        config.replace(
            "[tables.contribution.fields.role]\n",
            "[tables.contribution.fields.role]\nmode = \"create-only\"\n",
        )
    });
    tall(vcx, &host);
    draw(vcx);
    let s = contributors(vcx, &host);
    let (linked, other) = (linked_row(&s), unlinked_row(&s));
    // On the existing link: the value as text and "Set when linked".
    let role = field_of(&s, linked, "role").expect("role");
    assert!(matches!(&role.editor, LinkEditor::Fixed(v) if v == "Editor"));
    assert!(role.set_when_linked);
    assert!(field_of(&s, linked, "position").is_some_and(|f| !f.set_when_linked));
    // Editing the link keeps the field fixed.
    type_into(vcx, link_tag(linked, "position"), "2");
    let s = contributors(vcx, &host);
    let role = field_of(&s, linked, "role").expect("role");
    assert!(matches!(&role.editor, LinkEditor::Fixed(v) if v == "Editor"));
    assert!(role.set_when_linked);
    // On a staged add it is an editor, with no tag.
    click_box(vcx, leak(format!("db-m2m-{CONTRIB}-check-{other}")));
    draw(vcx);
    let s = contributors(vcx, &host);
    let role = field_of(&s, other, "role").expect("role");
    assert!(matches!(&role.editor, LinkEditor::Select { .. }));
    assert!(!role.set_when_linked);
}

#[gpui::test]
fn removal_with_fields_line_and_undo(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let linked = linked_row(&contributors(vcx, &host));
    click_box(vcx, leak(format!("db-m2m-{CONTRIB}-check-{linked}")));
    draw(vcx);
    let s = contributors(vcx, &host);
    assert_eq!(s.rows[linked].stage, Some(LinkStage::Remove));
    // The line names each field with its stored value, before Save; the
    // editors are gone.
    assert_eq!(
        s.rows[linked].note.as_deref(),
        Some("Will be removed with its fields: role Editor, position Not set.")
    );
    assert!(s.rows[linked].link.is_none());
    assert!(!has(vcx, link_tag(linked, "role")));
    assert!(has(vcx, tag_name_undo(linked)));
    assert!(host.model.read_with(vcx, |m, _| m.dirty()));
    // Undo restores the row with its editors.
    click(vcx, tag_name_undo(linked));
    draw(vcx);
    let s = contributors(vcx, &host);
    assert_eq!(s.rows[linked].stage, None);
    assert!(s.rows[linked].note.is_none());
    assert!(s.rows[linked].checked);
    assert!(has(vcx, link_tag(linked, "role")) && has(vcx, link_tag(linked, "position")));
    assert!(!host.model.read_with(vcx, |m, _| m.dirty()));
}

#[gpui::test]
fn link_errors_attach_to_row(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let linked = linked_row(&contributors(vcx, &host));
    // Typing does not show the issue yet.
    type_into(vcx, link_tag(linked, "position"), "100");
    let s = contributors(vcx, &host);
    assert!(field_of(&s, linked, "position").is_some_and(|f| f.issues.is_empty()));
    assert!(!has(vcx, link_tag(linked, "position-issue")));
    // Leaving the field shows it, under its row.
    press(vcx, "tab");
    draw(vcx);
    let s = contributors(vcx, &host);
    let issues = &field_of(&s, linked, "position").expect("position").issues;
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert!(has(vcx, link_tag(linked, "position-issue")));
    let (row, issue) = (
        bounds(vcx, leak(format!("db-m2m-{CONTRIB}-row-{linked}"))),
        bounds(vcx, link_tag(linked, "position-issue")),
    );
    assert!(issue.origin.y > row.origin.y && issue.bottom() <= row.bottom());
    // Correcting the value clears it.
    type_into(vcx, link_tag(linked, "position"), "5");
    press(vcx, "tab");
    draw(vcx);
    let s = contributors(vcx, &host);
    assert!(field_of(&s, linked, "position").is_some_and(|f| f.issues.is_empty()));
    assert!(!has(vcx, link_tag(linked, "position-issue")));
}

#[gpui::test]
fn link_level_issue_shows_on_a_relation_without_link_fields(cx: &mut TestAppContext) {
    const GENRES: &str = "m2m:book_genre";
    let (host, vcx) = book(cx);
    let s = host
        .model
        .read_with(vcx, |m, _| checklist::read(m))
        .into_iter()
        .find(|s| s.relation == GENRES)
        .expect("the genres section");
    let other = s
        .rows
        .iter()
        .position(|r| !r.linked)
        .expect("an unlinked genre");
    // The relation has no link fields: a staged add shows no editors.
    click_box(vcx, leak(format!("db-m2m-{GENRES}-check-{other}")));
    draw(vcx);
    // The genre goes away before Save: the backend refuses the link.
    host.env.exec("DELETE FROM genre;");
    click(vcx, "db-save");
    idle(vcx, &host);
    draw(vcx);
    let s = host
        .model
        .read_with(vcx, |m, _| checklist::read(m))
        .into_iter()
        .find(|s| s.relation == GENRES)
        .expect("the genres section");
    let row = s.rows[other].link.as_ref().expect("the link's issues");
    assert_eq!(row.fields.len(), 0);
    assert!(!row.issues.is_empty(), "{row:?}");
    assert!(has(vcx, leak(format!("db-link-{GENRES}-{other}-issue"))));
}

#[gpui::test]
fn tab_order_checkbox_editors_undo_open(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let linked = linked_row(&contributors(vcx, &host));
    let state = |vcx: &mut VisualTestContext| contributors(vcx, &host).rows[linked].stage;
    // Forward from the last editor: Undo (shown once the row is edited).
    type_into(vcx, link_tag(linked, "position"), "3");
    press(vcx, "tab");
    press(vcx, "enter");
    draw(vcx);
    assert_eq!(state(vcx), None, "Tab from the editors reaches Undo");
    // With nothing staged there is no Undo: the editors are followed by Open.
    click(vcx, link_tag(linked, "position"));
    press(vcx, "tab");
    press(vcx, "enter");
    idle(vcx, &host);
    assert!(
        matches!(place(vcx, &host), Place::Object { ref table, .. } if table == "author"),
        "Tab from the editors reaches Open: {:?}",
        place(vcx, &host)
    );
}

#[gpui::test]
fn shift_tab_from_the_editors_reaches_the_row_checkbox(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let linked = linked_row(&contributors(vcx, &host));
    click(vcx, link_tag(linked, "position"));
    // Position, then Role, then the row's checkbox.
    press(vcx, "shift-tab");
    press(vcx, "shift-tab");
    press(vcx, "space");
    draw(vcx);
    assert_eq!(
        contributors(vcx, &host).rows[linked].stage,
        Some(LinkStage::Remove)
    );
}
