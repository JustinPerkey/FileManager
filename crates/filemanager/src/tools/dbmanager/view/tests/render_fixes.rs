//! Layout tests of U22: the reference link at the left of its value cell, the
//! Read-only tag under a table name, and the conflict panel's message inside
//! the panel.

use super::*;

use super::super::reference::REFERENCE_INSET;
use super::link_fields::{
    book_ref, contributors, link_tag, tab_to_trigger, unlinked_row, CONTRIB, PUBLISHER,
};

/// The follow link's label starts where input text starts: its button is
/// pulled left of the value cell by `REFERENCE_INSET`, and is no wider than
/// its content.
fn assert_starts_left(vcx: &mut VisualTestContext, column: &'static str) {
    let cell = bounds(vcx, leak(format!("db-field-value-{column}")));
    let link = bounds(vcx, leak(format!("db-follow-{column}")));
    assert!(
        (link.left() - (cell.left() - px(REFERENCE_INSET))).abs() <= px(1.0),
        "{column}: link {link:?} starts {REFERENCE_INSET} px left of the cell {cell:?}"
    );
    assert!(
        link.size.width < cell.size.width / 2.0,
        "{column}: link {link:?} is narrower than half of {cell:?}"
    );
}

#[gpui::test]
fn reference_link_starts_at_its_value_cell(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    assert_starts_left(vcx, "author_id");
    assert_starts_left(vcx, "publisher_id");
    let cell = bounds(vcx, "db-field-value-author_id");
    let change = bounds(vcx, "db-change-author_id");
    assert!(
        (change.right() - cell.right()).abs() <= px(1.0),
        "Change… stays at the right: {change:?} in {cell:?}"
    );
}

#[gpui::test]
fn reference_link_starts_at_its_value_cell_when_read_only(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::ReadonlyConfig);
    resize(vcx, &host, 1366.0, 800.0);
    host.model.update(vcx, |m, cx| m.choose_table("book", cx));
    idle(vcx, &host);
    let key = host
        .model
        .read_with(vcx, |m, _| {
            m.list_state("book")
                .and_then(|l| l.page.as_ref())
                .and_then(|p| p.items.first())
                .map(|i| i.key.clone())
        })
        .expect("a book");
    host.model
        .update(vcx, |m, cx| m.open_object("book", key, cx));
    idle(vcx, &host);
    assert!(
        !has(vcx, "db-change-author_id"),
        "no Change… when read-only"
    );
    assert_starts_left(vcx, "author_id");
}

#[gpui::test]
fn link_field_reference_is_not_clipped(cx: &mut TestAppContext) {
    let (host, vcx) = book_ref(cx);
    let s = contributors(vcx, &host);
    let other = unlinked_row(&s);
    click_box(vcx, leak(format!("db-m2m-{CONTRIB}-check-{other}")));
    draw(vcx);
    let key = s.rows[other].key.clone();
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
    let name = link_tag(other, PUBLISHER);
    let follow = format!("{name}-follow");
    let link = bounds(vcx, leak(follow.clone()));
    let control = bounds(vcx, leak(format!("{follow}-box")));
    let label = fm_ui::probe::bounds(&format!("{name}-label")).expect("the label's tag");
    assert!(
        (link.left() - control.left()).abs() <= px(1.0),
        "link {link:?} starts at the left of its box {control:?}"
    );
    assert!(
        link.right() <= control.right() + px(1.0),
        "link {link:?} stays inside its box {control:?}"
    );
    assert!(
        link.left() - label.right() >= px(3.0),
        "link {link:?} leaves room for its focus band after the label {label:?}"
    );
    assert!(
        link.size.width < control.size.width,
        "link {link:?} is narrower than its box {control:?}"
    );
}

fn table_names(vcx: &mut VisualTestContext) -> Vec<&'static str> {
    [
        "author",
        "book",
        "genre",
        "publisher",
        "contribution",
        "member",
    ]
    .into_iter()
    .filter(|n| has(vcx, leak(format!("db-table-{n}"))))
    .collect()
}

#[gpui::test]
fn read_only_tag_sits_under_the_table_name(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::ReadonlyConfig);
    resize(vcx, &host, 1366.0, 800.0);
    let names = table_names(vcx);
    assert!(!names.is_empty(), "the tables are listed");
    for name in names {
        let row = bounds(vcx, leak(format!("db-table-{name}")));
        let label = bounds(vcx, leak(format!("db-table-label-{name}")));
        let tag = bounds(vcx, leak(format!("db-table-tag-{name}")));
        assert!(tag.top() >= label.bottom(), "{name}: tag under the name");
        assert!(
            (tag.left() - label.left()).abs() <= px(1.0),
            "{name}: tag aligned with the name"
        );
        // The row's content edge: its padding (12 px) and 1 px border.
        let edge = row.right() - px(12.0 + 1.0);
        assert!(
            (label.right() - edge).abs() <= px(1.0),
            "{name}: the name has the row's full width: {label:?} in {row:?}"
        );
    }
}

/// The listed tables whose mode is read-only: the ones the workspace draws
/// a Read-only tag on (`Data::read`: `t.mode == TableMode::ReadOnly`).
fn read_only_tables(vcx: &mut VisualTestContext, host: &Host) -> Vec<String> {
    host.model.read_with(vcx, |m, _| {
        m.listed_tables()
            .into_iter()
            .filter(|t| t.mode == fm_dbmanager::config::TableMode::ReadOnly)
            .map(|t| t.name.clone())
            .collect()
    })
}

#[gpui::test]
fn table_rows_without_a_tag_stay_one_line(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    resize(vcx, &host, 1366.0, 800.0);
    let skip = read_only_tables(vcx, &host);
    let names: Vec<_> = table_names(vcx)
        .into_iter()
        .filter(|n| !skip.iter().any(|s| s == n))
        .collect();
    assert!(!names.is_empty(), "the tables are listed");
    for name in names {
        assert!(!has(vcx, leak(format!("db-table-tag-{name}"))), "{name}");
        let row = bounds(vcx, leak(format!("db-table-{name}")));
        let label = bounds(vcx, leak(format!("db-table-label-{name}")));
        // One line plus the row padding (8 px each) and the 1 px borders.
        let expected = label.size.height + px(16.0 + 2.0);
        assert!(
            (row.size.height - expected).abs() <= px(1.0),
            "{name}: {row:?} is one line"
        );
        assert!(label.size.height < px(25.0), "{name}: one line");
    }
}

#[gpui::test]
fn junction_listed_with_a_tag(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    resize(vcx, &host, 1366.0, 800.0);
    assert!(has(vcx, "db-table-contribution"));
    assert!(has(vcx, "db-table-tag-contribution"));
    assert!(!has(vcx, "db-table-book_genre"));
    let row = bounds(vcx, "db-table-contribution");
    let label = bounds(vcx, "db-table-label-contribution");
    let tag = bounds(vcx, "db-table-tag-contribution");
    assert!(tag.top() >= label.bottom(), "tag under the name");
    assert!(
        (tag.left() - label.left()).abs() <= px(1.0),
        "tag aligned with the name"
    );
    let edge = row.right() - px(12.0 + 1.0);
    assert!(
        (label.right() - edge).abs() <= px(1.0),
        "the name has the row's full width: {label:?} in {row:?}"
    );
}

#[gpui::test]
fn conflict_message_wraps_inside_the_panel(cx: &mut TestAppContext) {
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, |b| Box::new(b));
    type_into(vcx, "db-edit-pages", "400");
    host.env
        .exec("UPDATE book SET title = 'Theirs', summary = 'edited elsewhere' WHERE id = 1");
    click(vcx, "db-save");
    idle(vcx, &host);
    assert!(has(vcx, "db-conflict"));
    let columns: Vec<String> = host
        .model
        .read_with(vcx, |m, _| super::super::conflict::ConflictData::read(m))
        .expect("a conflict")
        .rows
        .into_iter()
        .map(|r| r.column)
        .collect();
    for width in [1366.0, 1000.0] {
        resize(vcx, &host, width, 4000.0);
        draw(vcx);
        let panel = bounds(vcx, "db-conflict");
        let message = bounds(vcx, "db-conflict-message");
        assert!(
            message.right() <= panel.right() - px(12.0),
            "{width}: message {message:?} inside {panel:?}"
        );
        if width < 1100.0 {
            assert!(message.size.height > px(25.0), "{width}: the message wraps");
        }
        for column in &columns {
            let row = bounds(vcx, leak(format!("db-conflict-{column}")));
            assert!(
                row.left() >= panel.left() && row.right() <= panel.right(),
                "{width}: {column} {row:?} inside {panel:?}"
            );
        }
    }
}
