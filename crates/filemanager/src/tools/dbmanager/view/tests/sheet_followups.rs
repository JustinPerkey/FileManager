//! View tests of U4: Choose… and Change… follow the state, section titles
//! and reference labels line up, defaults read as values, the database-default
//! cue, and the probe tags the screenshot harness waits for.

use super::*;

use super::super::reference::REFERENCE_INSET;
use super::super::sheet::settled;
use super::super::values::{default_text, EditorKind, Value};
use super::super::workspace::Data;
use super::checklist::book_with_link_conflict;
use super::link_fields::{
    book_ref, contributors, link_tag, tab_to_trigger, unlinked_row, CONTRIB, PUBLISHER,
};
use fm_ui::theme::tokens::{SPACE_2, SPACE_3};

/// gpui-component's focus band outside a button's border (its
/// `FOCUS_RING_WIDTH`, which is not public).
const RING_BAND: f32 = 3.0;

fn label_of(column: &str) -> Option<String> {
    fm_ui::probe::text(&format!("db-change-{column}-choice"))
}

#[gpui::test]
fn choose_when_unset_change_when_set(cx: &mut TestAppContext) {
    // The create form: a required and a nullable reference, both unset.
    let (host, vcx) = new_form(cx, "book");
    tall(vcx, &host);
    draw(vcx);
    assert_eq!(label_of("author_id").as_deref(), Some(text::CHOOSE));
    assert_eq!(label_of("publisher_id").as_deref(), Some(text::CHOOSE));
    assert!(!has(vcx, "db-clear-publisher_id"));
    // Picking one turns it into Change… with Clear.
    click(vcx, "db-change-publisher_id");
    idle(vcx, &host);
    draw(vcx);
    press(vcx, "down");
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(label_of("publisher_id").as_deref(), Some(text::CHANGE));
    assert!(has(vcx, "db-clear-publisher_id"));
    assert_eq!(label_of("author_id").as_deref(), Some(text::CHOOSE));
    let b = body(vcx, &host);
    assert!(matches!(
        field(&b, "publisher_id").editor.as_ref().map(|e| &e.kind),
        Some(EditorKind::Reference { choose: false, .. })
    ));

    // An existing book with both set offers Change…; clearing the nullable
    // one offers Choose… again.
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    assert_eq!(label_of("author_id").as_deref(), Some(text::CHANGE));
    assert_eq!(label_of("publisher_id").as_deref(), Some(text::CHANGE));
    click(vcx, "db-clear-publisher_id");
    draw(vcx);
    assert_eq!(label_of("publisher_id").as_deref(), Some(text::CHOOSE));
    assert_eq!(label_of("author_id").as_deref(), Some(text::CHANGE));
}

#[gpui::test]
fn link_field_choose_when_unset(cx: &mut TestAppContext) {
    let (host, vcx) = book_ref(cx);
    let s = contributors(vcx, &host);
    let other = unlinked_row(&s);
    click_box(vcx, leak(format!("db-m2m-{CONTRIB}-check-{other}")));
    draw(vcx);
    let key = s.rows[other].key.clone();
    let label = leak(format!("{}-choice", link_tag(other, PUBLISHER)));
    // The staged add has no publisher yet.
    assert_eq!(fm_ui::probe::text(label).as_deref(), Some(text::CHOOSE));
    click(vcx, link_tag(other, "position"));
    tab_to_trigger(vcx, &host, &key);
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    vcx.simulate_input("Harbour");
    idle(vcx, &host);
    draw(vcx);
    press(vcx, "down");
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(fm_ui::probe::text(label).as_deref(), Some(text::CHANGE));
}

#[gpui::test]
fn section_titles_share_a_left_edge(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    let fields = bounds(vcx, "db-section-fields-title");
    let linked = bounds(vcx, "db-section-linked-title");
    assert!(
        (fields.left() - linked.left()).abs() <= px(0.5),
        "Fields {fields:?} and Linked objects {linked:?} start at the same x"
    );
    // The heading's row sits as high under its rule as the unfocusable one.
    let fields_rule = bounds(vcx, "db-section-fields");
    let linked_rule = bounds(vcx, "db-section-linked");
    assert!(
        ((fields.top() - fields_rule.top()) - (linked.top() - linked_rule.top())).abs() <= px(0.5),
        "titles sit at the same height under their rules"
    );
}

#[gpui::test]
fn focusing_a_heading_moves_nothing(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    let title = bounds(vcx, "db-section-fields-title");
    let heading = bounds(vcx, "db-section-fields-heading");
    let first = bounds(vcx, "db-field-title");
    focus_handle(vcx, &host, |v| v.fields_heading_focus.clone());
    draw(vcx);
    assert!(focused(vcx, &host, |v| v.fields_heading_focus.clone()));
    assert_eq!(bounds(vcx, "db-section-fields-title"), title);
    assert_eq!(bounds(vcx, "db-section-fields-heading"), heading);
    assert_eq!(bounds(vcx, "db-field-title"), first);
}

#[gpui::test]
fn reference_label_aligns_with_input_text(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    assert!((REFERENCE_INSET - (SPACE_3 - SPACE_2)).abs() < f32::EPSILON);
    const { assert!(REFERENCE_INSET + RING_BAND <= SPACE_2) };
    let input = bounds(vcx, "db-edit-title");
    let link = bounds(vcx, "db-follow-author_id");
    assert!(
        (link.left() - (input.left() - px(REFERENCE_INSET))).abs() <= px(0.5),
        "link {link:?} sits {REFERENCE_INSET} px left of input {input:?}"
    );
}

const GIZMO: &str = "CREATE TABLE gizmo (id INTEGER PRIMARY KEY, \
    flag BOOLEAN NOT NULL DEFAULT TRUE, off BOOLEAN NOT NULL DEFAULT 0, \
    kind TEXT NOT NULL DEFAULT 'b', plain TEXT NOT NULL DEFAULT 'x', n INTEGER NOT NULL DEFAULT 5)";

fn gizmo_config(c: &str) -> String {
    format!(
        "{c}\n[tables.gizmo.fields.flag]\nmode = \"read-only\"\ntype = \"bool\"\n\
         [tables.gizmo.fields.off]\nmode = \"read-only\"\ntype = \"bool\"\n\
         [tables.gizmo.fields.kind]\nmode = \"read-only\"\n\
         allowed = [ {{ value = \"a\", label = \"Alpha\" }}, {{ value = \"b\", label = \"Beta\" }} ]\n\
         [tables.gizmo.fields.plain]\nmode = \"read-only\"\n\
         [tables.gizmo.fields.n]\nmode = \"read-only\"\n"
    )
}

#[gpui::test]
fn default_text_reads_like_the_read_view(cx: &mut TestAppContext) {
    let (host, vcx) = open_table(cx, "gizmo", GIZMO, &gizmo_config);
    let view = host.model.read_with(vcx, |m, _| {
        m.table_view("gizmo").expect("the table").clone()
    });
    let text_of = |column: &str| {
        let f = view
            .fields
            .iter()
            .find(|f| f.column == column)
            .expect(column);
        default_text(f, f.default_value.as_ref().expect("a known default"))
    };
    assert_eq!(text_of("flag"), text::YES);
    assert_eq!(text_of("off"), text::NO);
    assert_eq!(text_of("kind"), "Beta");
    assert_eq!(text_of("plain"), "x");
    assert_eq!(text_of("n"), "5");
    // On the create form the read-only fields show those words.
    click(vcx, "db-new");
    idle(vcx, &host);
    let b = body(vcx, &host);
    for (column, words) in [("flag", "Yes"), ("off", "No"), ("kind", "Beta"), ("n", "5")] {
        assert_eq!(
            field(&b, column).value,
            Value::Automatic(words.to_owned()),
            "{column}"
        );
    }
}

#[gpui::test]
fn database_default_cue_on_select_and_checkbox(cx: &mut TestAppContext) {
    let config = |c: &str| {
        format!(
            "{c}\n[tables.gizmo.fields.kind]\nallowed = [ {{ value = \"a\", label = \"Alpha\" }}, {{ value = \"b\", label = \"Beta\" }} ]\n\
             [tables.gizmo.fields.flag]\ntype = \"bool\"\n"
        )
    };
    let (host, vcx) = open_table(
        cx,
        "gizmo",
        "CREATE TABLE gizmo (id INTEGER PRIMARY KEY, \
         kind TEXT DEFAULT (lower('A')) CHECK (kind IN ('a','b')), \
         flag INTEGER DEFAULT (1+0) NOT NULL, note TEXT DEFAULT (lower('X')))",
        &config,
    );
    click(vcx, "db-new");
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    let b = body(vcx, &host);
    assert!(matches!(
        field(&b, "kind").editor.as_ref().map(|e| &e.kind),
        Some(EditorKind::Select { .. })
    ));
    assert!(matches!(
        field(&b, "flag").editor.as_ref().map(|e| &e.kind),
        Some(EditorKind::Check { .. })
    ));
    assert!(has(vcx, "db-default-cue-kind"));
    assert!(has(vcx, "db-default-cue-flag"));
    assert!(
        !has(vcx, "db-default-cue-note"),
        "an input keeps its placeholder"
    );
    assert_eq!(
        field(&b, "note").editor.as_ref().unwrap().placeholder,
        Some(text::DATABASE_DEFAULT)
    );
    // It is text, not a control: no new control is drawn for it.
    assert!(!fm_ui::probe::controls()
        .iter()
        .any(|c| c.id.contains("default-cue")));
    // Touching the checkbox takes its cue away; the select keeps its own.
    click_box(vcx, "db-edit-flag");
    draw(vcx);
    assert!(!has(vcx, "db-default-cue-flag"));
    assert!(has(vcx, "db-default-cue-kind"));
    // Choosing a select value takes the select's cue away.
    click(vcx, "db-edit-kind");
    draw(vcx);
    press(vcx, "down");
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert!(
        host.model
            .read_with(vcx, |m, _| m.draft().is_some_and(|d| d.changed("kind"))),
        "the select changed"
    );
    assert!(!has(vcx, "db-default-cue-kind"));
    // Never on an existing object: save the row, then reopen it.
    type_into(vcx, "db-edit-note", "n");
    click(vcx, "db-create");
    idle(vcx, &host);
    draw(vcx);
    assert!(matches!(place(vcx, &host), Place::Object { .. }));
    assert!(has(vcx, "db-edit-flag"), "the existing gizmo's checkbox");
    assert!(!has(vcx, "db-default-cue-flag") && !has(vcx, "db-default-cue-kind"));
}

#[gpui::test]
fn database_default_cue_joins_the_hint(cx: &mut TestAppContext) {
    let config = |c: &str| {
        format!("{c}\n[tables.gizmo.fields.flag]\ntype = \"bool\"\nhelp = \"Armed or not\"\n")
    };
    let (host, vcx) = open_table(
        cx,
        "gizmo",
        "CREATE TABLE gizmo (id INTEGER PRIMARY KEY, flag INTEGER DEFAULT (1+0) NOT NULL)",
        &config,
    );
    click(vcx, "db-new");
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    let b = body(vcx, &host);
    let hint = field(&b, "flag")
        .hint
        .clone()
        .expect("the help is the hint");
    assert_eq!(
        fm_ui::probe::text("db-default-cue-flag"),
        Some(format!(
            "{}{}{hint}",
            text::DATABASE_DEFAULT,
            text::HINT_SEPARATOR
        ))
    );
}

#[gpui::test]
fn sheet_settled_and_picker_settled_tags(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-sheet-settled"));
    assert!(!has(vcx, "db-sheet-loading") && !has(vcx, "db-sheet-new"));
    assert!(!has(vcx, "db-picker-settled"), "no picker is open");
    // A list that is still loading unsettles the sheet.
    let mut data = host.model.read_with(vcx, |m, _| Data::read(m));
    assert!(settled(&data));
    data.linked.groups[0].list.open = true;
    data.linked.groups[0].list.loading = true;
    assert!(!settled(&data));
    // The picker is settled once its rows are read.
    click(vcx, "db-change-author_id");
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-picker"));
    assert!(has(vcx, "db-picker-settled"));
    // The create form has its own tag and is not "settled".
    host.model.update(vcx, |m, cx| {
        m.discard(cx);
        m.new_object("book", cx);
    });
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-sheet-new"));
    assert!(!has(vcx, "db-sheet-settled"));
    assert!(!has(vcx, "db-sheet-lookup"), "only a lookup table's object");
}

#[gpui::test]
fn lookup_tag_is_drawn_for_a_lookup_object(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "publisher", "Northwind Press", "");
    tall(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-sheet-lookup"));
    assert!(has(vcx, "db-sheet-settled"));
}

/// An existing link whose nullable Publisher is NULL: its reference field
/// offers Choose…, and Change… once one is picked.
#[gpui::test]
fn link_field_choose_for_an_existing_null_link(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled_env(cx, "book", "The Quiet Harbour", &|env| {
        env.add_reference_link_field();
        env.exec(
            "BEGIN;
             CREATE TABLE contribution_new (
               book_id INTEGER NOT NULL REFERENCES book(id) ON DELETE CASCADE,
               author_id INTEGER NOT NULL REFERENCES author(id) ON DELETE CASCADE,
               role TEXT NOT NULL DEFAULT 'editor',
               position INTEGER,
               publisher_id INTEGER REFERENCES publisher(id),
               PRIMARY KEY (book_id, author_id)) WITHOUT ROWID;
             INSERT INTO contribution_new
               SELECT book_id, author_id, role, position, NULL FROM contribution;
             DROP TABLE contribution;
             ALTER TABLE contribution_new RENAME TO contribution;
             COMMIT;",
        );
    });
    tall(vcx, &host);
    draw(vcx);
    edit_links(vcx, "m2m:book_genre");
    edit_links(vcx, CONTRIB);
    let s = contributors(vcx, &host);
    let linked = s.rows.iter().position(|r| r.linked).expect("a linked row");
    let key = s.rows[linked].key.clone();
    let choice = leak(format!("{}-choice", link_tag(linked, PUBLISHER)));
    assert_eq!(fm_ui::probe::text(choice).as_deref(), Some(text::CHOOSE));
    click(vcx, link_tag(linked, "position"));
    tab_to_trigger(vcx, &host, &key);
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    press(vcx, "down");
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(fm_ui::probe::text(choice).as_deref(), Some(text::CHANGE));
}

#[gpui::test]
fn picker_and_sheet_not_settled_while_loading(cx: &mut TestAppContext) {
    let gate = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    gate.open();
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, |b| Box::new(b));
    draw(vcx);
    assert!(has(vcx, "db-sheet-settled"));
    // The picker's read is held.
    gate.close();
    click(vcx, "db-change-publisher_id");
    draw(vcx);
    assert!(has(vcx, "db-picker") && has(vcx, "db-picker-loading"));
    assert!(!has(vcx, "db-picker-settled"));
    assert!(!has(vcx, "db-sheet-settled"), "a request is in flight");
    gate.open();
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-picker-settled") && has(vcx, "db-sheet-settled"));
    press(vcx, "escape");
    idle(vcx, &host);
    // Another object is read: the skeleton, not settled.
    let other = host
        .model
        .read_with(vcx, |m, _| {
            m.list_state("book")
                .and_then(|l| l.page.as_ref())
                .and_then(|p| p.items.iter().find(|i| i.label != "The Quiet Harbour"))
                .map(|i| i.key.clone())
        })
        .expect("another book");
    gate.close();
    host.model
        .update(vcx, |m, cx| m.open_object("book", other, cx));
    draw(vcx);
    assert!(has(vcx, "db-sheet-loading"));
    assert!(!has(vcx, "db-sheet-settled"));
    gate.open();
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-sheet-settled") && !has(vcx, "db-sheet-loading"));
}

#[gpui::test]
fn sheet_not_settled_while_a_list_loads(cx: &mut TestAppContext) {
    let gate = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    gate.open();
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, |b| Box::new(b));
    draw(vcx);
    let loan = host
        .model
        .read_with(vcx, |m, _| {
            super::super::values::read_body(m)
                .expect("a body")
                .refs
                .iter()
                .find(|r| r.table == "loan")
                .map(|r| r.relation.clone())
        })
        .expect("the loan relation");
    for toggle in [
        "db-linked-m2m:book_genre".to_owned(),
        format!("db-refby-{loan}"),
    ] {
        gate.close();
        click(vcx, leak(toggle.clone()));
        draw(vcx);
        assert!(!has(vcx, "db-sheet-settled"), "{toggle} is loading");
        gate.open();
        idle(vcx, &host);
        draw(vcx);
        assert!(has(vcx, "db-sheet-settled"), "{toggle} is read");
    }
}

#[gpui::test]
fn sheet_not_settled_while_saving(cx: &mut TestAppContext) {
    let gate = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    gate.open();
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, |b| Box::new(b));
    draw(vcx);
    type_into(vcx, "db-edit-pages", "401");
    assert!(has(vcx, "db-sheet-settled"));
    gate.close();
    press(vcx, "ctrl-s");
    draw(vcx);
    assert!(host.model.read_with(vcx, |m, _| m.saving()));
    assert!(!has(vcx, "db-sheet-settled"));
    gate.open();
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-sheet-settled"));
}

#[gpui::test]
fn sheet_not_settled_during_link_reread(cx: &mut TestAppContext) {
    let gate = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    gate.open();
    let (host, vcx) = book_with_link_conflict(cx);
    let s = contributors(vcx, &host);
    let okafor = s
        .rows
        .iter()
        .position(|r| r.label == "Okafor, Tomas")
        .expect("Tomas");
    click_box(vcx, leak(format!("db-m2m-{CONTRIB}-check-{okafor}")));
    draw(vcx);
    assert!(has(vcx, "db-sheet-settled"));
    // The save and then the re-read after the conflict are held in turn.
    gate.close();
    click(vcx, "db-save");
    draw(vcx);
    assert!(!has(vcx, "db-sheet-settled"), "saving");
    gate.release_one();
    // Let the save's callback run: the save ends, the conflict is found and
    // the re-read is sent, which the closed gate holds.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while host.model.read_with(vcx, |m, _| m.saving()) {
        vcx.run_until_parked();
        assert!(std::time::Instant::now() < deadline, "the save never ended");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    draw(vcx);
    assert!(!host.model.read_with(vcx, |m, _| m.saving()));
    assert!(host.model.read_with(vcx, |m, _| m.busy()), "the re-read");
    assert!(!has(vcx, "db-sheet-settled"), "the re-read is held");
    gate.open();
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-sheet-settled"));
    assert!(
        contributors(vcx, &host).conflict.is_some(),
        "the link conflict is shown"
    );
}

/// A referenced-by link is not pulled left like a value-cell link: it sits
/// exactly the list's `SPACE_3` indent under its heading button.
#[gpui::test]
fn referenced_by_link_is_not_inset(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    let loan = host
        .model
        .read_with(vcx, |m, _| {
            super::super::values::read_body(m)
                .expect("a body")
                .refs
                .iter()
                .find(|r| r.table == "loan")
                .map(|r| r.relation.clone())
        })
        .expect("the loan relation");
    click(vcx, leak(format!("db-refby-{loan}")));
    idle(vcx, &host);
    draw(vcx);
    let group = bounds(vcx, leak(format!("db-refby-{loan}")));
    let item = bounds(vcx, leak(format!("db-refby-{loan}-item-0")));
    assert!(
        (item.left() - (group.left() + px(SPACE_3))).abs() <= px(1.0),
        "item {item:?} starts one list indent ({SPACE_3} px) in from its heading {group:?}, not pulled left"
    );
}
