//! View tests of U6: the values of a link under each linked object of an
//! opened many-to-many viewing group. Book 2 "Salt and Iron" has the
//! contributor Mira Castellan (role translator, position 1) and the genres
//! Fiction and History; book 1 "The Quiet Harbour" has Tomas Okafor (role
//! editor, position NULL).

use super::*;

use super::super::linked_objects::values_line;
use crate::tools::dbmanager::text;
use fm_dbmanager::model::FieldView;
use fm_dbmanager::rules::FieldKind;
use fm_dbmanager::session::{FieldValue, LinkTarget};
use fm_dbmanager::value::DbValue;

const GENRES: &str = "m2m:book_genre";
const CONTRIB: &str = "m2m:contribution";

fn item(relation: &str, n: usize) -> &'static str {
    leak(format!("db-linked-{relation}-item-{n}"))
}

fn line_id(relation: &str, n: usize) -> &'static str {
    leak(format!("db-linked-{relation}-item-{n}-values"))
}

fn open_group<'a>(
    cx: &'a mut TestAppContext,
    book: &str,
    groups: &[&str],
) -> (Host, &'a mut VisualTestContext) {
    let (host, vcx) = open_labelled(cx, "book", book, "");
    tall(vcx, &host);
    draw(vcx);
    for g in groups {
        click(vcx, leak(format!("db-linked-{g}")));
        idle(vcx, &host);
        draw(vcx);
    }
    (host, vcx)
}

fn drawn(_cx: &mut VisualTestContext, name: &'static str) -> Option<String> {
    fm_ui::probe::text(name)
}

/// The role field of the contribution relation, as the model reports it.
fn role_field(cx: &mut VisualTestContext, host: &Host) -> FieldView {
    host.model.read_with(cx, |m, _| {
        m.table_view("book")
            .and_then(|t| t.many_to_many.iter().find(|r| r.relation == CONTRIB))
            .and_then(|r| r.link_fields.iter().find(|f| f.column == "role"))
            .cloned()
            .expect("the role field")
    })
}

fn value(v: DbValue) -> FieldValue {
    FieldValue {
        column: "role".into(),
        value: v,
        checked: None,
        link: None,
        problem: None,
    }
}

#[gpui::test]
fn viewing_list_shows_link_values(cx: &mut TestAppContext) {
    let (_host, vcx) = open_group(cx, "Salt and Iron", &[CONTRIB]);
    assert_eq!(
        drawn(vcx, line_id(CONTRIB, 0)).as_deref(),
        Some("role: Translator \u{b7} position: 1")
    );
    let (_host, vcx) = open_group(cx, "The Quiet Harbour", &[CONTRIB]);
    assert_eq!(
        drawn(vcx, line_id(CONTRIB, 0)).as_deref(),
        Some("role: Editor")
    );
}

#[gpui::test]
fn empty_link_values_draw_no_line(cx: &mut TestAppContext) {
    let (host, vcx) = open_group(cx, "Salt and Iron", &[GENRES]);
    assert!(has(vcx, item(GENRES, 0)) && has(vcx, item(GENRES, 1)));
    assert!(!has(vcx, line_id(GENRES, 0)) && !has(vcx, line_id(GENRES, 1)));
    // An item whose every value is NULL or blank has no line either.
    let role = role_field(vcx, &host);
    assert_eq!(
        values_line(
            &[role.clone(), role],
            &[value(DbValue::Null), value(DbValue::Text(" \n\t ".into()))]
        ),
        None
    );
}

#[gpui::test]
fn link_values_read_like_the_read_view(cx: &mut TestAppContext) {
    let (host, vcx) = open_group(cx, "Salt and Iron", &[]);
    let role = role_field(vcx, &host);
    // An allowed value reads as its label.
    assert_eq!(
        values_line(
            std::slice::from_ref(&role),
            &[value(DbValue::Text("illustrator".into()))]
        )
        .as_deref(),
        Some("role: Illustrator")
    );
    // A bool reads as Yes or No.
    let mut flag = role.clone();
    flag.kind = FieldKind::Bool;
    flag.display_name = "primary".into();
    flag.rule.allowed = None;
    assert_eq!(
        values_line(
            &[flag.clone(), flag],
            &[
                value(DbValue::Integer("1".into())),
                value(DbValue::Integer("0".into()))
            ]
        )
        .as_deref(),
        Some(format!("primary: {} \u{b7} primary: {}", text::YES, text::NO).as_str())
    );
    // A reference reads as its target's label.
    let mut reference = role;
    reference.display_name = "editor".into();
    reference.rule.allowed = None;
    let mut v = value(DbValue::Integer("7".into()));
    v.link = Some(LinkTarget {
        table: "author".into(),
        key: None,
        label: Some("Okafor, Tomas".into()),
        navigable: true,
    });
    assert_eq!(
        values_line(&[reference], &[v]).as_deref(),
        Some("editor: Okafor, Tomas")
    );
}

#[gpui::test]
fn link_value_whitespace_collapses(cx: &mut TestAppContext) {
    let (host, vcx) = open_group(cx, "Salt and Iron", &[]);
    let mut note = role_field(vcx, &host);
    note.display_name = "note".into();
    note.rule.allowed = None;
    assert_eq!(
        values_line(
            &[note],
            &[value(DbValue::Text(
                "  first\r\n second\t\tthird \n".into()
            ))]
        )
        .as_deref(),
        Some("note: first second third")
    );
}

#[gpui::test]
fn values_line_is_not_a_tab_stop(cx: &mut TestAppContext) {
    let (_host, vcx) = open_group(cx, "Salt and Iron", &[CONTRIB]);
    fm_ui::probe::begin_frame();
    draw(vcx);
    let controls = fm_ui::probe::controls();
    assert!(controls.iter().any(|c| c.id == item(CONTRIB, 0)));
    assert!(!controls.iter().any(|c| c.id.ends_with("-values")));
    let tip = controls
        .iter()
        .find(|c| c.id == item(CONTRIB, 0))
        .and_then(|c| c.tooltip.clone())
        .expect("a tooltip");
    assert!(
        tip.contains(&text::open_object_label("Castellan, Mira", "Authors")),
        "{tip}"
    );
    assert!(!tip.contains("Translator"), "{tip}");
}

#[gpui::test]
fn values_line_starts_under_the_label(cx: &mut TestAppContext) {
    let (_host, vcx) = open_group(cx, "Salt and Iron", &[CONTRIB]);
    let link = bounds(vcx, item(CONTRIB, 0));
    let values = bounds(vcx, line_id(CONTRIB, 0));
    let inset = f32::from(values.origin.x - link.origin.x);
    assert!(
        (inset - super::super::reference::LINK_TEXT_INSET).abs() < 0.5,
        "inset {inset}"
    );
    assert!(values.origin.y >= link.origin.y + link.size.height);
}

#[gpui::test]
fn list_without_values_keeps_its_spacing(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled_env(cx, "book", "Salt and Iron", &|env| {
        env.exec("INSERT INTO contribution (book_id, author_id, role, position) VALUES (2, 1, 'editor', 2);");
    });
    tall(vcx, &host);
    draw(vcx);
    for g in [GENRES, CONTRIB] {
        click(vcx, leak(format!("db-linked-{g}")));
        idle(vcx, &host);
        draw(vcx);
    }
    let gap = |vcx: &mut VisualTestContext, relation: &str| {
        let (a, b) = (
            bounds(vcx, item(relation, 0)),
            bounds(vcx, item(relation, 1)),
        );
        let l = bounds(vcx, line_id(relation, 0));
        let first = (l.origin.y + l.size.height).max(a.origin.y + a.size.height);
        f32::from(b.origin.y - first)
    };
    let genres = {
        let (a, b) = (bounds(vcx, item(GENRES, 0)), bounds(vcx, item(GENRES, 1)));
        f32::from(b.origin.y - (a.origin.y + a.size.height))
    };
    assert!(
        (genres - fm_ui::theme::tokens::SPACE_1).abs() < 0.5,
        "genres gap {genres}"
    );
    let contrib = gap(vcx, CONTRIB);
    assert!(
        (contrib - fm_ui::theme::tokens::SPACE_2).abs() < 0.5,
        "contributors gap {contrib}"
    );
}

/// Guards only the two-line clamp: the probe records the full string, and
/// GPUI's laid-out (truncated) text is not exposed, so the ellipsis
/// (`.text_ellipsis()`) is checked only by the `dbmanager-linked-values`
/// screenshot.
#[gpui::test]
fn long_link_value_clamps_to_two_lines(cx: &mut TestAppContext) {
    let long = "word ".repeat(120);
    let (host, vcx) = open_labelled_env(cx, "book", "Salt and Iron", &|env| {
        env.exec("ALTER TABLE contribution ADD COLUMN note TEXT;");
        env.exec("INSERT INTO contribution (book_id, author_id, role, position) VALUES (2, 1, 'editor', 2);");
        env.exec(&format!(
            "UPDATE contribution SET note = '{long}' WHERE book_id = 2 AND author_id = 3;"
        ));
    });
    tall(vcx, &host);
    draw(vcx);
    click(vcx, leak(format!("db-linked-{CONTRIB}")));
    idle(vcx, &host);
    draw(vcx);
    let full = drawn(vcx, line_id(CONTRIB, 0)).expect("a values line");
    assert!(full.contains("note: word word"), "{full}");
    let shown = bounds(vcx, line_id(CONTRIB, 0));
    // A one-line values line (the second contributor's) is the yardstick.
    let one = bounds(vcx, line_id(CONTRIB, 1)).size.height;
    assert!(
        shown.size.height <= one * 2.0 + px(0.5),
        "{:?} vs one line {:?}",
        shown.size.height,
        one
    );
}
