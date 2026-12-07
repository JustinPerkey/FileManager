//! View tests of the many-to-many checklists (U9), over the example
//! database: "The Quiet Harbour" (book 1) has the genre Fiction and the
//! contributor Tomas Okafor; its checklists are `m2m:book_genre` (Genres) and
//! `m2m:contribution` (Contributors).

use super::*;

use super::super::checklist::{self, Section};
use crate::tools::dbmanager::draft::LinkStage;

const GENRES: &str = "m2m:book_genre";
const CONTRIB: &str = "m2m:contribution";

fn tag_name(relation: &str, rest: &str) -> &'static str {
    leak(format!("db-m2m-{relation}-{rest}"))
}

/// "The Quiet Harbour" in a tall window.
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

fn labels(s: &Section) -> Vec<String> {
    s.rows.iter().map(|r| r.label.clone()).collect()
}

fn row_of(s: &Section, label: &str) -> usize {
    s.rows
        .iter()
        .position(|r| r.label == label)
        .unwrap_or_else(|| panic!("no row {label}: {:?}", labels(s)))
}

fn staged(cx: &mut VisualTestContext, host: &Host, relation: &str) -> Vec<(String, LinkStage)> {
    host.model.read_with(cx, |m, _| {
        m.staged_rows(relation)
            .into_iter()
            .map(|r| (r.label, r.stage))
            .collect()
    })
}

fn nothing_staged(cx: &mut VisualTestContext, host: &Host, relation: &str) -> bool {
    staged(cx, host, relation).is_empty()
}

fn query(cx: &mut VisualTestContext, host: &Host, relation: &str, search: &str, only: bool) {
    host.model
        .update(cx, |m, cx| m.set_m2m_query(relation, search, only, 0, cx));
    idle(cx, host);
    draw(cx);
}

#[gpui::test]
fn checklist_renders_page_and_counts(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    for relation in [GENRES, CONTRIB] {
        assert!(has(vcx, leak(format!("db-m2m-{relation}"))));
    }
    let s = section(vcx, &host, GENRES);
    assert_eq!(s.heading, "Genres");
    assert_eq!(s.counts_line(), "1 linked");
    assert!(s.editable && s.searchable && !s.linked_only);
    assert_eq!(
        labels(&s),
        ["Fiction", "History", "Poetry", "Science fiction"]
    );
    assert_eq!(
        s.rows.iter().map(|r| r.checked).collect::<Vec<_>>(),
        [true, false, false, false]
    );
    for n in 0..4 {
        assert!(has(vcx, leak(format!("db-m2m-{GENRES}-row-{n}"))));
        assert!(has(vcx, leak(format!("db-m2m-{GENRES}-check-{n}"))));
    }
    assert!(!has(vcx, tag_name(GENRES, "row-4")));
    // Open only on the linked row; the pager and the toolbar are there.
    assert!(has(vcx, tag_name(GENRES, "open-0")));
    assert!(!has(vcx, tag_name(GENRES, "open-1")));
    for rest in ["search", "linked-only", "prev", "next"] {
        assert!(has(vcx, tag_name(GENRES, rest)), "{rest}");
    }
    // The pager's tooltips.
    fm_ui::probe::begin_frame();
    draw(vcx);
    assert_eq!(
        fm_ui::probe::tooltip(tag_name(GENRES, "prev")).as_deref(),
        fm_ui::text::button_tooltip(
            Some(text::PREVIOUS_PAGE_TOOLTIP),
            Some(text::FIRST_PAGE),
            None
        )
        .as_deref()
    );
    assert_eq!(
        fm_ui::probe::tooltip(tag_name(GENRES, "open-0")).as_deref(),
        Some(text::open_object_label("Fiction", "Genres").as_str())
    );
    // The second relation sits below the first.
    let (first, second) = (
        bounds(vcx, tag_name(GENRES, "row-0")),
        bounds(vcx, tag_name(CONTRIB, "row-0")),
    );
    assert!(second.origin.y > first.origin.y);
    let c = section(vcx, &host, CONTRIB);
    assert_eq!(c.heading, "Contributors");
    assert_eq!(c.counts_line(), "1 linked");
}

#[gpui::test]
fn space_toggles_and_tags_staged(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let poetry = row_of(&section(vcx, &host, GENRES), "Poetry");
    let check = leak(format!("db-m2m-{GENRES}-check-{poetry}"));
    let undo = leak(format!("db-m2m-{GENRES}-undo-{poetry}"));
    // A click ticks and focuses the box.
    click_box(vcx, check);
    draw(vcx);
    assert_eq!(
        staged(vcx, &host, GENRES),
        [("Poetry".to_owned(), LinkStage::Add)]
    );
    assert!(has(vcx, undo));
    assert_eq!(
        section(vcx, &host, GENRES).counts_line(),
        "1 linked · 1 to add"
    );
    // Undo drops it.
    click(vcx, undo);
    draw(vcx);
    assert!(nothing_staged(vcx, &host, GENRES));
    assert!(!has(vcx, undo));
    // By key: Tab from the search input to Linked only and on to the first
    // row's box; Space unticks the linked row, Space again clears it.
    click(vcx, tag_name(GENRES, "search"));
    press(vcx, "tab");
    press(vcx, "tab");
    press(vcx, "space");
    draw(vcx);
    assert_eq!(
        staged(vcx, &host, GENRES),
        [("Fiction".to_owned(), LinkStage::Remove)]
    );
    assert!(has(vcx, tag_name(GENRES, "undo-0")));
    press(vcx, "space");
    draw(vcx);
    assert!(nothing_staged(vcx, &host, GENRES));
    assert!(!has(vcx, tag_name(GENRES, "undo-0")));
    // Unticking the linked row stages a removal.
    let fiction = leak(format!("db-m2m-{GENRES}-check-0"));
    click_box(vcx, fiction);
    draw(vcx);
    assert_eq!(
        staged(vcx, &host, GENRES),
        [("Fiction".to_owned(), LinkStage::Remove)]
    );
    let s = section(vcx, &host, GENRES);
    assert!(!s.rows[0].checked && s.rows[0].linked);
    assert_eq!(s.counts_line(), "1 linked · 1 to remove");
    // The staged removal is tagged, with Undo, and Open stays.
    assert!(has(vcx, tag_name(GENRES, "undo-0")));
    assert!(has(vcx, tag_name(GENRES, "open-0")));
}

#[gpui::test]
fn toggle_twice_clears_tag(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let check = leak(format!("db-m2m-{GENRES}-check-1"));
    let undo = leak(format!("db-m2m-{GENRES}-undo-1"));
    click_box(vcx, check);
    draw(vcx);
    assert!(has(vcx, undo));
    click_box(vcx, check);
    draw(vcx);
    assert!(!has(vcx, undo));
    assert!(nothing_staged(vcx, &host, GENRES));
    assert_eq!(section(vcx, &host, GENRES).counts_line(), "1 linked");
    // The save bar follows: nothing changed.
    assert!(!host.model.read_with(vcx, |m, _| m.dirty()));
}

#[gpui::test]
fn off_page_staged_row_in_not_saved_group_once(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let poetry = row_of(&section(vcx, &host, GENRES), "Poetry");
    click_box(vcx, leak(format!("db-m2m-{GENRES}-check-{poetry}")));
    draw(vcx);
    // On the page: no group, the row carries the tag.
    assert!(!has(vcx, tag_name(GENRES, "not-saved")));
    assert!(has(vcx, leak(format!("db-m2m-{GENRES}-undo-{poetry}"))));
    // A search that leaves the row off the page.
    query(vcx, &host, GENRES, "hist", false);
    let s = section(vcx, &host, GENRES);
    assert_eq!(labels(&s), ["History"]);
    assert_eq!(s.off_page.len(), 1);
    assert_eq!(s.off_page[0].label, "Poetry");
    assert!(has(vcx, tag_name(GENRES, "not-saved")));
    assert!(has(vcx, tag_name(GENRES, "staged-0")));
    assert!(!has(vcx, tag_name(GENRES, "staged-1")));
    assert!(has(vcx, tag_name(GENRES, "undo-off-0")));
    // Each staged row renders once: the page's own row has no undo.
    assert!(!has(vcx, tag_name(GENRES, "undo-0")));
    assert_eq!(staged(vcx, &host, GENRES).len(), 1);
    // Undo in the group drops it; the group goes away.
    click(vcx, tag_name(GENRES, "undo-off-0"));
    draw(vcx);
    assert!(nothing_staged(vcx, &host, GENRES));
    assert!(!has(vcx, tag_name(GENRES, "not-saved")));
    // Back on the page, the staged row is drawn in place, not in the group.
    click(vcx, tag_name(GENRES, "linked-only"));
    query(vcx, &host, GENRES, "", false);
    let poetry = row_of(&section(vcx, &host, GENRES), "Poetry");
    click_box(vcx, leak(format!("db-m2m-{GENRES}-check-{poetry}")));
    draw(vcx);
    assert_eq!(section(vcx, &host, GENRES).off_page.len(), 0);
}

#[gpui::test]
fn linked_only_and_search_query_model(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let state = |cx: &mut VisualTestContext| {
        host.model.read_with(cx, |m, _| {
            let s = m.m2m(GENRES).expect("state");
            (s.search.clone(), s.linked_only, s.offset)
        })
    };
    assert_eq!(state(vcx), (String::new(), false, 0));
    click_box(vcx, tag_name(GENRES, "linked-only"));
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(state(vcx), (String::new(), true, 0));
    assert_eq!(labels(&section(vcx, &host, GENRES)), ["Fiction"]);
    // Linked only is also reachable and operable by key: Tab from the search
    // input to it, Space.
    click(vcx, tag_name(GENRES, "search"));
    press(vcx, "tab");
    press(vcx, "space");
    idle(vcx, &host);
    assert_eq!(state(vcx), (String::new(), false, 0));
    // Typing searches through the model.
    type_into(vcx, tag_name(GENRES, "search"), "poe");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(state(vcx), ("poe".to_owned(), false, 0));
    assert_eq!(labels(&section(vcx, &host, GENRES)), ["Poetry"]);
    // No match, then nothing linked.
    type_into(vcx, tag_name(GENRES, "search"), "zzz");
    idle(vcx, &host);
    draw(vcx);
    let s = section(vcx, &host, GENRES);
    assert_eq!(
        s.empty_line().as_deref(),
        Some(text::checklist_no_match("Genres").as_str())
    );
    assert!(has(vcx, tag_name(GENRES, "empty")));
    query(vcx, &host, GENRES, "poe", true);
    assert_eq!(
        section(vcx, &host, GENRES).empty_line().as_deref(),
        Some(text::checklist_no_match("Genres").as_str())
    );
    // The input follows the model when it resets the search.
    let input = host
        .view
        .read_with(vcx, |v, _| v.checklist.search(GENRES).cloned())
        .expect("an input");
    assert_eq!(input.read_with(vcx, |s, _| s.value().to_string()), "poe");
    query(vcx, &host, GENRES, "", false);
    assert_eq!(input.read_with(vcx, |s, _| s.value().to_string()), "");
}

#[gpui::test]
fn page_keys_and_buttons_page_a_checklist(cx: &mut TestAppContext) {
    // 30 genres: two pages.
    let (host, vcx) = open_labelled(
        cx,
        "book",
        "The Quiet Harbour",
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 30) \
         INSERT INTO genre (code, name) SELECT printf('g%02d', i), printf('Genre %02d', i) FROM n;",
    );
    tall(vcx, &host);
    draw(vcx);
    edit_links(vcx, GENRES);
    let offset = |cx: &mut VisualTestContext| {
        host.model
            .read_with(cx, |m, _| m.m2m(GENRES).map(|s| s.offset))
            .unwrap()
    };
    assert_eq!(section(vcx, &host, GENRES).total, 34);
    assert!(has(vcx, tag_name(GENRES, "next")));
    click(vcx, tag_name(GENRES, "next"));
    idle(vcx, &host);
    assert_eq!(offset(vcx), 25);
    assert_eq!(section(vcx, &host, GENRES).rows.len(), 9);
    click(vcx, tag_name(GENRES, "prev"));
    idle(vcx, &host);
    assert_eq!(offset(vcx), 0);
    // PageDown with focus on a row's box (Tab from the search input: Linked
    // only, Next, the first box) pages; PageUp goes back.
    click(vcx, tag_name(GENRES, "search"));
    for _ in 0..3 {
        press(vcx, "tab");
    }
    press(vcx, "pagedown");
    idle(vcx, &host);
    assert_eq!(offset(vcx), 25);
    press(vcx, "pageup");
    idle(vcx, &host);
    assert_eq!(offset(vcx), 0);
}

#[gpui::test]
fn read_only_relation_has_no_checkboxes(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled_with(cx, "book", "The Quiet Harbour", "", &|config| {
        config.replacen(
            "[many_to_many.book_genre]\n",
            "[many_to_many.book_genre]\nmode = \"read-only\"\n",
            1,
        )
    });
    tall(vcx, &host);
    draw(vcx);
    let s = section(vcx, &host, GENRES);
    assert!(!s.editable);
    // A read-only relation is a viewing group with the tag: no Edit links, no
    // editor, and its links open the objects.
    assert!(has(vcx, leak(format!("db-group-{GENRES}"))));
    assert!(!has(vcx, tag_name(GENRES, "edit")));
    assert!(!has(vcx, leak(format!("db-m2m-{GENRES}"))));
    assert!(!has(vcx, tag_name(GENRES, "check-0")));
    let toggle = leak(format!("db-linked-{GENRES}"));
    click(vcx, toggle);
    idle(vcx, &host);
    draw(vcx);
    let item = leak(format!("db-linked-{GENRES}-item-0"));
    assert!(has(vcx, item));
    // The other relation is still editable.
    assert!(section(vcx, &host, CONTRIB).editable);
    assert!(has(vcx, tag_name(CONTRIB, "edit")));
    edit_links(vcx, CONTRIB);
    assert!(has(vcx, tag_name(CONTRIB, "check-0")));
    // The link follows.
    click(vcx, item);
    idle(vcx, &host);
    assert!(matches!(
        host.model.read_with(vcx, |m, _| m.place().clone()),
        Place::Object { ref table, .. } if table == "genre"
    ));
}

/// Opens "The Quiet Harbour" over the fixture whose first save meets a
/// changed contributor link. (The backend has its own temp dir; `host.env`
/// is not the database's.)
pub(super) fn book_with_link_conflict(cx: &mut TestAppContext) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = open_with(cx, DbmanagerFixture::LinkConflictOnSave, |_| {
        Box::new(FixtureDbmanager::from_fixture(
            DbmanagerFixture::LinkConflictOnSave,
        ))
    });
    idle(vcx, &host);
    resize(vcx, &host, 1366.0, 800.0);
    host.model.update(vcx, |m, cx| m.choose_table("book", cx));
    idle(vcx, &host);
    let key = host
        .model
        .read_with(vcx, |m, _| {
            m.list_state("book")
                .and_then(|l| l.page.as_ref())
                .and_then(|p| p.items.iter().find(|i| i.label == "The Quiet Harbour"))
                .map(|i| i.key.clone())
        })
        .expect("the book");
    host.model
        .update(vcx, |m, cx| m.open_object("book", key, cx));
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    edit_links(vcx, CONTRIB);
    (host, vcx)
}

/// Unticks the linked contributor and saves: the fixture changes that link
/// first.
fn conflict(cx: &mut TestAppContext) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = book_with_link_conflict(cx);
    let okafor = row_of(&section(vcx, &host, CONTRIB), "Okafor, Tomas");
    click_box(vcx, leak(format!("db-m2m-{CONTRIB}-check-{okafor}")));
    draw(vcx);
    click(vcx, "db-save");
    idle(vcx, &host);
    draw(vcx);
    (host, vcx)
}

#[gpui::test]
fn link_conflict_banner_actions(cx: &mut TestAppContext) {
    let (host, vcx) = conflict(cx);
    let s = section(vcx, &host, CONTRIB);
    assert_eq!(
        s.conflict.as_deref(),
        Some(
            "Okafor, Tomas\u{2019}s link was changed by another program. Nothing was saved. Your change to it was set aside."
        )
    );
    assert!(host.model.read_with(vcx, |m, _| m.error().is_none()));
    // Only that section carries the notice.
    assert!(section(vcx, &host, GENRES).conflict.is_none());
    assert!(has(vcx, tag_name(CONTRIB, "reapply")));
    assert!(has(vcx, tag_name(CONTRIB, "discard")));
    assert!(!has(vcx, tag_name(GENRES, "reapply")));
    click(vcx, tag_name(CONTRIB, "reapply"));
    idle(vcx, &host);
    draw(vcx);
    assert!(section(vcx, &host, CONTRIB).conflict.is_none());
    assert!(!has(vcx, tag_name(CONTRIB, "reapply")));
}

#[gpui::test]
fn link_conflict_discard_drops_the_notice(cx: &mut TestAppContext) {
    let (host, vcx) = conflict(cx);
    assert!(has(vcx, tag_name(CONTRIB, "discard")));
    click(vcx, tag_name(CONTRIB, "discard"));
    idle(vcx, &host);
    draw(vcx);
    assert!(section(vcx, &host, CONTRIB).conflict.is_none());
    assert!(!has(vcx, tag_name(CONTRIB, "discard")));
    assert!(nothing_staged(vcx, &host, CONTRIB));
}

#[gpui::test]
fn options_read_error_inline_and_try_again(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let retry = tag_name(GENRES, "retry");
    assert!(!has(vcx, retry));
    host.env.exec("ALTER TABLE genre RENAME TO genre_away;");
    // Linked only reads the relation again, and the read fails.
    click_box(vcx, tag_name(GENRES, "linked-only"));
    idle(vcx, &host);
    draw(vcx);
    let expected = host.model.read_with(vcx, |m, _| {
        m.m2m(GENRES)
            .and_then(|s| s.error.as_ref())
            .map(crate::tools::dbmanager::model::ViewError::copy)
    });
    assert!(expected.is_some());
    assert_eq!(section(vcx, &host, GENRES).error, expected);
    assert!(has(vcx, retry));
    assert!(host.model.read_with(vcx, |m, _| m.error().is_none()));
    // The earlier page stays below the message.
    assert!(has(vcx, tag_name(GENRES, "row-0")));
    // The other relation is unaffected.
    assert!(!has(vcx, tag_name(CONTRIB, "retry")));
    // The session keeps reporting a changed schema until it is reloaded, so
    // Try again fails the same way; it must start a read.
    host.env.exec("ALTER TABLE genre_away RENAME TO genre;");
    let hits = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let sub = vcx.update(|_, cx| {
        let h = hits.clone();
        cx.observe(&host.model, move |_, _| h.set(h.get() + 1))
    });
    click(vcx, retry);
    idle(vcx, &host);
    assert!(hits.get() > 0, "Try again started no read");
    drop(sub);
    assert!(section(vcx, &host, GENRES).error.is_some() && has(vcx, retry));
    assert!(host.model.read_with(vcx, |m, _| m.error().is_none()));
}

/// The config of `genre` with its `name` read-only, and the relation's mode
/// line (empty: editable).
fn genre_config(config: &str, relation_mode: &str) -> String {
    config
        .replacen(
            "[tables.genre.fields.code]\n",
            "[tables.genre.fields.name]\nmode = \"read-only\"\n\n[tables.genre.fields.code]\n",
            1,
        )
        .replacen(
            "[many_to_many.book_genre]\n",
            &format!("[many_to_many.book_genre]\n{relation_mode}"),
            1,
        )
}

#[gpui::test]
fn save_bar_hidden_when_nothing_is_editable(cx: &mut TestAppContext) {
    // Every field of a genre is read-only (the code is create-only), and so
    // is its relation: nothing to save, no bar.
    let (host, vcx) = open_labelled_with(cx, "genre", "Fiction", "", &|c| {
        genre_config(c, "mode = \"read-only\"\n")
    });
    tall(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-sheet-loaded"));
    assert!(!has(vcx, "db-save-bar"));
    assert!(host.model.read_with(vcx, |m, _| m.draft().is_some()));
}

#[gpui::test]
fn save_bar_returns_when_a_relation_is_editable(cx: &mut TestAppContext) {
    // The same fields, but the relation is editable: the bar is back.
    let (host, vcx) = open_labelled_with(cx, "genre", "Fiction", "", &|c| genre_config(c, ""));
    tall(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-save-bar"));
}

#[gpui::test]
fn create_form_keeps_its_bar_and_has_no_checklists(cx: &mut TestAppContext) {
    // Both relations of a book read-only: the create form still has its bar
    // (Create is the only way to save it), and no checklist is drawn.
    let (host, vcx) = open_labelled_with(cx, "book", "The Quiet Harbour", "", &|c| {
        c.replacen(
            "[many_to_many.book_genre]\n",
            "[many_to_many.book_genre]\nmode = \"read-only\"\n",
            1,
        )
        .replacen(
            "[many_to_many.contribution]\n",
            "[many_to_many.contribution]\nmode = \"read-only\"\n",
            1,
        )
    });
    host.model.update(vcx, |m, cx| m.new_object("book", cx));
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    assert!(matches!(
        host.model.read_with(vcx, |m, _| m.place().clone()),
        Place::New { .. }
    ));
    assert!(has(vcx, "db-save-bar"));
    // Both relations are read-only: no editor, nothing to add.
    assert!(!has(vcx, leak(format!("db-m2m-{GENRES}"))));
    assert!(!has(vcx, "db-add-link"));
    assert!(has(vcx, "db-linked-empty"));
}

#[gpui::test]
fn nothing_linked_and_empty_states(cx: &mut TestAppContext) {
    // "A Short Winter" has no genre.
    let (host, vcx) = open_labelled(cx, "book", "A Short Winter", "");
    tall(vcx, &host);
    draw(vcx);
    add_link(vcx, &host, 0);
    let s = section(vcx, &host, GENRES);
    assert_eq!(s.counts_line(), "0 linked");
    assert_eq!(s.rows.len(), 4);
    assert!(s.empty_line().is_none());
    query(vcx, &host, GENRES, "", true);
    assert_eq!(
        section(vcx, &host, GENRES).empty_line().as_deref(),
        Some(text::NOTHING_LINKED_YET)
    );
    assert!(has(vcx, tag_name(GENRES, "empty")));
    assert!(!has(vcx, tag_name(GENRES, "row-0")));
    // A table with no objects at all.
    host.env.exec("DELETE FROM book_genre; DELETE FROM genre;");
    query(vcx, &host, GENRES, "", false);
    assert_eq!(
        section(vcx, &host, GENRES).empty_line().as_deref(),
        Some(text::table_empty("Genres").as_str())
    );
}

#[gpui::test]
fn requery_keeps_the_old_page_while_loading(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    edit_links(vcx, GENRES);
    // A read in flight: the old page stays until the answer.
    host.model
        .update(vcx, |m, cx| m.set_m2m_query(GENRES, "", true, 0, cx));
    let s = section(vcx, &host, GENRES);
    assert!(s.loading);
    draw(vcx);
    assert!(has(vcx, tag_name(GENRES, "row-0")), "the old page stays");
    idle(vcx, &host);
}
