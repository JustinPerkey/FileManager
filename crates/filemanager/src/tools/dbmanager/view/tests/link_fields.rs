//! View tests of the link-field editors (U10), over the example database:
//! "The Quiet Harbour" (book 1) is linked to Tomas Okafor in
//! `m2m:contribution` with the role editor and no position; the relation's
//! link fields are `role` (a select, default "editor") and `position` (an
//! integer from 1 to 99).

use super::*;

use fm_dbmanager::model::FieldView;
use fm_dbmanager::session::ObjectKey;

use super::super::checklist::{self, Section};
use super::super::link_fields::LinkEditor;
use crate::tools::dbmanager::draft::LinkStage;

pub(super) const CONTRIB: &str = "m2m:contribution";

pub(super) fn link_tag(n: usize, field: &str) -> &'static str {
    leak(format!("db-link-{CONTRIB}-{n}-{field}"))
}

fn book(cx: &mut TestAppContext) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    edit_links(vcx, "m2m:book_genre");
    edit_links(vcx, CONTRIB);
    (host, vcx)
}

pub(super) fn contributors(cx: &mut VisualTestContext, host: &Host) -> Section {
    host.model
        .read_with(cx, |m, _| checklist::read(m))
        .into_iter()
        .find(|s| s.relation == CONTRIB)
        .expect("the contributors section")
}

fn linked_row(s: &Section) -> usize {
    s.rows.iter().position(|r| r.linked).expect("a linked row")
}

pub(super) fn unlinked_row(s: &Section) -> usize {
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
    assert_eq!(s.counts_line(), "1 linked · 1 edited");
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
    edit_links(vcx, CONTRIB);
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

// ---- U12: hints, model reads, reference link fields ----

pub(super) const PUBLISHER: &str = "publisher_id";

/// "The Quiet Harbour" over the example database with a required reference
/// link field on Contributions (Publisher), Position create-only.
pub(super) fn book_ref(cx: &mut TestAppContext) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = open_labelled_env(cx, "book", "The Quiet Harbour", &|env| {
        env.add_reference_link_field();
    });
    tall(vcx, &host);
    draw(vcx);
    edit_links(vcx, "m2m:book_genre");
    edit_links(vcx, CONTRIB);
    (host, vcx)
}

fn trigger_of(cx: &mut VisualTestContext, host: &Host, key: &ObjectKey) -> gpui::FocusHandle {
    host.view
        .read_with(cx, |v, _| {
            v.checklist.trigger(CONTRIB, key, PUBLISHER).cloned()
        })
        .expect("a Change… or Choose… button")
}

fn trigger_focused(cx: &mut VisualTestContext, host: &Host, key: &ObjectKey) -> bool {
    let handle = trigger_of(cx, host, key);
    cx.update(|window, _| handle.is_focused(window))
}

/// Presses Tab until the row's Change… or Choose… has focus.
pub(super) fn tab_to_trigger(cx: &mut VisualTestContext, host: &Host, key: &ObjectKey) {
    for _ in 0..40 {
        if trigger_focused(cx, host, key) {
            return;
        }
        press(cx, "tab");
        draw(cx);
    }
    panic!("Tab never reached the trigger");
}

fn publisher_field(
    cx: &mut VisualTestContext,
    host: &Host,
    n: usize,
) -> super::super::link_fields::LinkField {
    field_of(&contributors(cx, host), n, PUBLISHER)
        .expect("the publisher field")
        .clone()
}

fn reference_of(
    f: &super::super::link_fields::LinkField,
) -> &super::super::link_fields::LinkReference {
    match &f.editor {
        LinkEditor::Reference(r) => r,
        other => panic!("not a reference editor: {other:?}"),
    }
}

#[gpui::test]
fn link_hints_show_on_staged_rows_only(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let s = contributors(vcx, &host);
    let (linked, other) = (linked_row(&s), unlinked_row(&s));
    let hint = |n: usize, field: &str| link_tag(n, &format!("{field}-hint"));
    // A linked row with no staged change draws no hint lines.
    assert!(!has(vcx, hint(linked, "position")));
    assert!(!has(vcx, hint(linked, "role")));
    // The first keystroke stages an update: the line appears.
    type_into(vcx, link_tag(linked, "position"), "3");
    assert!(has(vcx, hint(linked, "position")));
    let s = contributors(vcx, &host);
    let position = field_of(&s, linked, "position").expect("position");
    let line = position.hint.as_deref().expect("a hint");
    assert!(line.contains(&text::hint_range("1", "99")), "{line}");
    // A staged add draws the line of each field that has a hint.
    click_box(vcx, leak(format!("db-m2m-{CONTRIB}-check-{other}")));
    draw(vcx);
    let s = contributors(vcx, &host);
    for field in ["role", "position"] {
        let f = field_of(&s, other, field).expect(field);
        assert_eq!(
            has(vcx, hint(other, field)),
            f.hint.is_some() || f.counter.is_some(),
            "{field}"
        );
    }
    assert!(has(vcx, hint(other, "position")));
}

#[test]
fn link_hint_counter() {
    use fm_dbmanager::config::FieldMode;
    use fm_dbmanager::rules::{FieldKind, FieldRule};
    let rule = |kind, nullable, min: Option<&str>, max: Option<&str>, max_length| FieldRule {
        kind,
        nullable,
        unit: None,
        min: min.map(str::to_owned),
        max: max.map(str::to_owned),
        min_length: None,
        max_length,
        pattern: None,
        allowed: None,
        empty_is_null: false,
    };
    let view = |kind, rule| FieldView {
        column: "c".into(),
        display_name: "C".into(),
        help: None,
        tooltip: None,
        mode: FieldMode::Editable,
        kind,
        declared_type: String::new(),
        rule,
        is_key: false,
        required_on_create: false,
        has_default: false,
        default_value: None,
        multiline: false,
        foreign_key: None,
    };
    let text_view = view(
        FieldKind::Text,
        rule(FieldKind::Text, true, None, None, Some(40)),
    );
    let (hint, counter) = super::super::link_fields::link_hint(&text_view, "abc");
    assert_eq!(
        hint,
        text::hint_line(&text::HintParts::read(&text_view, true))
    );
    assert_eq!(counter, Some(text::char_counter(3, 40)));
    let int_view = view(
        FieldKind::Integer,
        rule(FieldKind::Integer, false, Some("1"), Some("99"), None),
    );
    let (hint, counter) = super::super::link_fields::link_hint(&int_view, "5");
    assert!(hint.expect("a hint").contains(&text::hint_range("1", "99")));
    assert_eq!(counter, None);
}

#[gpui::test]
fn off_page_update_shows_stored_fields(cx: &mut TestAppContext) {
    let (host, vcx) = book_ref(cx);
    let s = contributors(vcx, &host);
    let linked = linked_row(&s);
    let key = s.rows[linked].key.clone();
    // Change Role: the row is a staged update.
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
    assert_eq!(
        contributors(vcx, &host).rows[linked].stage,
        Some(LinkStage::Update)
    );
    // Search so the row leaves the page.
    host.model.update(vcx, |m, cx| {
        m.set_m2m_query(CONTRIB, "zzz-nobody", false, 0, cx);
    });
    idle(vcx, &host);
    draw(vcx);
    let s = contributors(vcx, &host);
    let off = s.off_page.first().expect("the staged update, off the page");
    assert_eq!(off.key, key);
    let link = off.link.as_ref().expect("its fields");
    let find = |column: &str| {
        link.fields
            .iter()
            .find(|f| f.column == column)
            .expect(column)
    };
    // Position is create-only: its stored value as fixed text, tagged.
    let position = find("position");
    assert!(matches!(&position.editor, LinkEditor::Fixed(v) if v == text::NOT_SET));
    assert!(position.set_when_linked);
    // Publisher's stored label.
    let publisher = reference_of(find(PUBLISHER));
    assert_eq!(
        publisher.value.as_ref().map(|(_, l)| l.as_str()),
        Some("Northwind Press")
    );
    assert!(has(
        vcx,
        leak(format!("db-link-{CONTRIB}-staged-0-position"))
    ));
    assert!(has(
        vcx,
        leak(format!("db-link-{CONTRIB}-staged-0-{PUBLISHER}"))
    ));
}

#[test]
fn link_fields_use_model_reads() {
    let source = include_str!("../link_fields.rs");
    for name in ["fn stored_input", "fn stored_text", "fn stored_has_editor"] {
        assert!(!source.contains(name), "{name} is the model's");
    }
}

#[gpui::test]
fn reference_link_field_picks_by_keyboard(cx: &mut TestAppContext) {
    let (host, vcx) = book_ref(cx);
    let s = contributors(vcx, &host);
    let other = unlinked_row(&s);
    let key = s.rows[other].key.clone();
    click_box(vcx, leak(format!("db-m2m-{CONTRIB}-check-{other}")));
    draw(vcx);
    let f = publisher_field(vcx, &host, other);
    assert!(f.required, "Required on an add");
    assert!(reference_of(&f).choose, "Choose… with no value");
    assert_eq!(
        reference_of(&f).change_tooltip,
        text::choose_reference_tooltip(Some("publisher"), "Publishers")
    );
    // Save refuses while Publisher is missing: nothing is written.
    click(vcx, "db-save");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(
        contributors(vcx, &host).rows[other].stage,
        Some(LinkStage::Add)
    );
    assert_ne!(
        publisher_field(vcx, &host, other).issues,
        Vec::<String>::new()
    );
    click(vcx, link_tag(other, "position"));
    tab_to_trigger(vcx, &host, &key);
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert!(host.model.read_with(vcx, |m, _| m.picker().is_some()));
    vcx.simulate_input("Harbour");
    idle(vcx, &host);
    draw(vcx);
    press(vcx, "down");
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    let f = publisher_field(vcx, &host, other);
    assert_eq!(
        reference_of(&f).value.as_ref().map(|(_, l)| l.as_str()),
        Some("Harbour Books")
    );
    assert!(f.edited);
    assert!(!reference_of(&f).choose);
    assert_eq!(
        reference_of(&f).change_tooltip,
        text::change_reference_tooltip(Some("publisher"), "Publishers")
    );
    assert!(
        trigger_focused(vcx, &host, &key),
        "focus is back on the control"
    );
    assert!(!save_data(vcx, &host).save_disabled(), "Save is enabled");
    click(vcx, "db-save");
    idle(vcx, &host);
    let written = host.model.read_with(vcx, |m, _| {
        m.m2m(CONTRIB)
            .and_then(|s| s.page.as_ref())
            .and_then(|p| p.items.iter().find(|o| o.key == key))
            .and_then(|o| o.link_values.clone())
    });
    let label = written
        .and_then(|v| v.into_iter().find(|f| f.column == PUBLISHER))
        .and_then(|f| f.link)
        .and_then(|l| l.label);
    assert_eq!(
        label.as_deref(),
        Some("Harbour Books"),
        "the link is written"
    );
}

#[test]
fn link_hint_target_rule() {
    use super::super::{link_hint_target, LinkHintTarget};
    // Focus elsewhere stays, whatever is drawn.
    for (trigger, sheet) in [(true, true), (true, false), (false, true), (false, false)] {
        assert_eq!(link_hint_target(false, trigger, sheet), None);
    }
    assert_eq!(
        link_hint_target(true, true, true),
        Some(LinkHintTarget::Trigger)
    );
    assert_eq!(
        link_hint_target(true, true, false),
        Some(LinkHintTarget::Trigger)
    );
    assert_eq!(
        link_hint_target(true, false, true),
        Some(LinkHintTarget::SheetHeading)
    );
    assert_eq!(link_hint_target(true, false, false), None);
}

/// Ticks an unlinked author, opens Publisher's picker by keyboard.
fn open_added_picker(cx: &mut VisualTestContext, host: &Host) -> (usize, ObjectKey) {
    let s = contributors(cx, host);
    let other = unlinked_row(&s);
    let key = s.rows[other].key.clone();
    click_box(cx, leak(format!("db-m2m-{CONTRIB}-check-{other}")));
    draw(cx);
    // Position is the control before Publisher's in the row's Tab order.
    click(cx, link_tag(other, "position"));
    tab_to_trigger(cx, host, &key);
    press(cx, "enter");
    idle(cx, host);
    draw(cx);
    assert!(host.model.read_with(cx, |m, _| m.picker().is_some()));
    (other, key)
}

fn assert_closed_to_heading(cx: &mut VisualTestContext, host: &Host, n: usize) {
    draw(cx);
    assert!(host.model.read_with(cx, |m, _| m.picker().is_none()));
    assert!(!has(cx, "db-picker"));
    assert!(!has(cx, link_tag(n, PUBLISHER)) || n == usize::MAX);
    assert!(
        focused(cx, host, sheet_focus),
        "the sheet heading has focus"
    );
    assert!(host.view.read_with(cx, |v, _| v.pending_hint().is_none()));
}

#[gpui::test]
fn link_picker_closed_by_undo_focuses_sheet_heading(cx: &mut TestAppContext) {
    let (host, vcx) = book_ref(cx);
    let (other, key) = open_added_picker(vcx, &host);
    host.model
        .update(vcx, |m, cx| m.undo_link(CONTRIB, &key, cx));
    assert_closed_to_heading(vcx, &host, other);
}

fn sheet_focus(v: &DbmanagerView) -> gpui::FocusHandle {
    v.sheet_focus.clone()
}

/// Opens Change… on Publisher of the existing link by keyboard.
fn open_existing_picker(cx: &mut VisualTestContext, host: &Host) -> (usize, ObjectKey) {
    let s = contributors(cx, host);
    let linked = linked_row(&s);
    let key = s.rows[linked].key.clone();
    // Role is the control before Publisher's; Escape closes its popup.
    click(cx, link_tag(linked, "role"));
    press(cx, "escape");
    tab_to_trigger(cx, host, &key);
    press(cx, "enter");
    idle(cx, host);
    draw(cx);
    assert!(host.model.read_with(cx, |m, _| m.picker().is_some()));
    (linked, key)
}

#[gpui::test]
fn link_picker_closed_by_removal_focuses_sheet_heading(cx: &mut TestAppContext) {
    let (host, vcx) = book_ref(cx);
    let (linked, key) = open_existing_picker(vcx, &host);
    host.model
        .update(vcx, |m, cx| m.toggle_link(CONTRIB, &key, cx));
    assert_closed_to_heading(vcx, &host, linked);
    // The row stays drawn, struck, without its editors.
    assert!(has(vcx, leak(format!("db-m2m-{CONTRIB}-row-{linked}"))));
}

#[gpui::test]
fn link_picker_close_then_save_bar_fallback(cx: &mut TestAppContext) {
    let (host, vcx) = book_ref(cx);
    let (_, key) = open_added_picker(vcx, &host);
    host.model
        .update(vcx, |m, cx| m.undo_link(CONTRIB, &key, cx));
    draw(vcx);
    type_into(vcx, "db-edit-pages", "400");
    vcx.update(|window, cx| host.view.read(cx).discard_focus.clone().focus(window, cx));
    draw(vcx);
    press(vcx, "enter");
    draw(vcx);
    assert!(focused(vcx, &host, sheet_focus), "the fallback still works");
}

#[gpui::test]
fn reference_link_field_escape_returns_focus(cx: &mut TestAppContext) {
    let (host, vcx) = book_ref(cx);
    let (linked, key) = open_existing_picker(vcx, &host);
    assert!(
        !has(vcx, leak(format!("{}-clear", link_tag(linked, PUBLISHER)))),
        "the field is not nullable: no Clear"
    );
    press(vcx, "escape");
    draw(vcx);
    assert!(host.model.read_with(vcx, |m, _| m.picker().is_none()));
    assert!(
        trigger_focused(vcx, &host, &key),
        "focus is back on Change…"
    );
    assert_eq!(contributors(vcx, &host).rows[linked].stage, None);
}

#[gpui::test]
fn link_select_by_keyboard(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let s = contributors(vcx, &host);
    let linked = linked_row(&s);
    // Position follows Role in the Tab order: Shift+Tab reaches Role.
    click(vcx, link_tag(linked, "position"));
    press(vcx, "shift-tab");
    draw(vcx);
    press(vcx, "enter");
    draw(vcx);
    press(vcx, "down");
    press(vcx, "enter");
    draw(vcx);
    let s = contributors(vcx, &host);
    assert_eq!(s.rows[linked].stage, Some(LinkStage::Update));
    let role = field_of(&s, linked, "role").expect("role");
    assert!(role.edited, "Role is Edited");
    assert!(
        matches!(&role.editor, LinkEditor::Select { selected: Some(v), .. } if v == "translator")
    );
}

#[gpui::test]
fn row_checkbox_by_keyboard(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let s = contributors(vcx, &host);
    let other = unlinked_row(&s);
    assert_eq!(other, 0, "the first row is unlinked in the example data");
    let stage = |vcx: &mut VisualTestContext| contributors(vcx, &host).rows[other].stage;
    // From the section's search: Linked only, then the first row's checkbox.
    click(vcx, leak(format!("db-m2m-{CONTRIB}-search")));
    press(vcx, "tab");
    press(vcx, "tab");
    press(vcx, "space");
    draw(vcx);
    assert_eq!(stage(vcx), Some(LinkStage::Add), "Will be added");
    assert!(has(vcx, leak(format!("db-m2m-{CONTRIB}-undo-{other}"))));
    press(vcx, "space");
    draw(vcx);
    assert_eq!(stage(vcx), None, "Space again undoes it");
}

#[gpui::test]
fn m2m_error_sits_below_the_off_page_group(cx: &mut TestAppContext) {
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
    click_box(vcx, leak(format!("db-m2m-{GENRES}-check-{other}")));
    draw(vcx);
    // Search so the staged row is off the page.
    host.model.update(vcx, |m, cx| {
        m.set_m2m_query(GENRES, "zzz-nothing", false, 0, cx);
    });
    idle(vcx, &host);
    draw(vcx);
    let group = leak(format!("db-m2m-{GENRES}-not-saved"));
    assert!(has(vcx, group), "the staged row is in the off-page group");
    // The next read fails.
    host.env.exec("ALTER TABLE genre RENAME TO genre_away;");
    click_box(vcx, leak(format!("db-m2m-{GENRES}-linked-only")));
    idle(vcx, &host);
    draw(vcx);
    let retry = leak(format!("db-m2m-{GENRES}-retry"));
    assert!(has(vcx, retry), "the read failed");
    assert!(has(vcx, group), "a staged change is never off screen");
    assert!(
        bounds(vcx, group).bottom() <= bounds(vcx, retry).origin.y,
        "the off-page group sits above the toolbar and the error"
    );
}

/// A link field's help handle shows the focus tip while focus is inside the
/// field's control, and the handles follow the rows: none is kept for an
/// object that is no longer shown. Every `draw` here redraws anyway, so this
/// proves what is rendered, not that a focus change triggers the redraw.
#[gpui::test]
fn link_help_tip_follows_focus_and_handles_follow_the_object(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let s = contributors(vcx, &host);
    let n = linked_row(&s);
    let role = link_tag(n, "role");
    let tip = leak(format!("{role}-label-tip"));
    let fresh = |cx: &mut VisualTestContext| {
        fm_ui::probe::begin_frame();
        draw(cx);
    };
    let handles = |cx: &mut VisualTestContext| {
        host.view
            .read_with(cx, |v, _| v.checklist.help_handle_count())
    };
    fresh(vcx);
    assert!(fm_ui::probe::bounds(tip).is_none(), "no tip at rest");
    assert!(handles(vcx) > 0, "a handle for the field with help");
    // Focus in: the tip shows. Focus out: it goes.
    click(vcx, role);
    press(vcx, "escape");
    fresh(vcx);
    assert!(fm_ui::probe::bounds(tip).is_some(), "the tip shows");
    press(vcx, "tab");
    fresh(vcx);
    assert!(fm_ui::probe::bounds(tip).is_none(), "the tip goes");
    // Another object: the handles of this one are dropped.
    host.model
        .update(vcx, |m, cx| m.choose_table("publisher", cx));
    idle(vcx, &host);
    fresh(vcx);
    assert_eq!(handles(vcx), 0, "no handle for a field no longer shown");
}
