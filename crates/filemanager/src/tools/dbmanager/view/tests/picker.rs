//! View tests of the reference picker (U7): Change…, the popover, its keys
//! and its states, over the example database's `book.publisher_id`
//! (nullable, to the pickable `publisher` table) and `book.author_id`
//! (required).

use super::*;

use crate::tools::dbmanager::draft::Input;

const FIELD: &str = "publisher_id";

/// "The Quiet Harbour" in a tall window, after `prepare` ran on the database.
fn book<'a>(cx: &'a mut TestAppContext, prepare: &str) -> (Host, &'a mut VisualTestContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", prepare);
    tall(vcx, &host);
    draw(vcx);
    (host, vcx)
}

/// Opens the picker of `publisher_id` with a click and lets its read finish.
fn open_picker(cx: &mut VisualTestContext, host: &Host) {
    click(cx, "db-change-publisher_id");
    idle(cx, host);
    draw(cx);
}

fn picker_rows(cx: &mut VisualTestContext, host: &Host) -> Vec<String> {
    host.model.read_with(cx, |m, _| {
        m.picker()
            .map(|p| p.items.iter().map(|i| i.label.clone()).collect())
            .unwrap_or_default()
    })
}

fn is_open(cx: &mut VisualTestContext, host: &Host) -> bool {
    host.model.read_with(cx, |m, _| m.picker().is_some())
}

fn search_focused(cx: &mut VisualTestContext, host: &Host) -> bool {
    let handle = host.view.read_with(cx, |v, cx| {
        v.inputs
            .picker(FIELD)
            .expect("a picker")
            .search()
            .read(cx)
            .focus_handle(cx)
    });
    cx.update(|window, _| handle.is_focused(window))
}

fn trigger_focused(cx: &mut VisualTestContext, host: &Host) -> bool {
    let handle = host
        .view
        .read_with(cx, |v, _| v.inputs.trigger(FIELD).cloned())
        .expect("a trigger");
    cx.update(|window, _| handle.is_focused(window))
}

fn row_focused(cx: &mut VisualTestContext, host: &Host, n: usize) -> bool {
    let handle = host.view.read_with(cx, |v, _| {
        v.inputs
            .picker(FIELD)
            .and_then(|p| p.row_handle(n))
            .expect("a row")
    });
    cx.update(|window, _| handle.is_focused(window))
}

fn reference(cx: &mut VisualTestContext, host: &Host, column: &str) -> Option<String> {
    host.model
        .read_with(cx, |m, _| match m.draft().and_then(|d| d.input(column)) {
            Some(Input::Reference(Some(p))) => Some(p.label.clone()),
            Some(Input::Reference(None)) => None,
            other => panic!("not a reference editor: {other:?}"),
        })
}

fn many_publishers() -> String {
    use std::fmt::Write as _;
    let mut sql = String::new();
    for n in 10..42 {
        write!(
            sql,
            "INSERT INTO publisher (id, name) VALUES ({n}, 'Press {n}');"
        )
        .expect("write to a string");
    }
    sql
}

#[gpui::test]
fn change_opens_picker_with_focus_in_search(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "");
    assert!(has(vcx, "db-change-publisher_id"));
    assert!(has(vcx, "db-change-author_id"), "a required reference too");
    assert!(!has(vcx, "db-picker"));
    assert_eq!(
        fm_ui::probe::tooltip("db-change-publisher_id").as_deref(),
        Some("Choose another publisher")
    );
    assert_eq!(
        fm_ui::probe::tooltip("db-change-author_id").as_deref(),
        Some("Choose another author")
    );
    open_picker(vcx, &host);
    assert!(is_open(vcx, &host));
    for name in ["db-picker", "db-picker-search", "db-picker-row-0"] {
        assert!(has(vcx, name), "{name}");
    }
    assert!(search_focused(vcx, &host), "focus is in the search input");
    assert_eq!(
        picker_rows(vcx, &host),
        ["Harbour Books", "Northwind Press"]
    );
    // The current reference carries the mark and no row is the stored one's
    // twin: the mark is part of the data.
    let current = host.model.read_with(vcx, |m, _| {
        super::super::values::read_body(m)
            .and_then(|b| b.fields.into_iter().find(|f| f.column == FIELD))
            .and_then(|f| f.editor)
            .and_then(|e| e.picker)
            .map(|p| p.rows.iter().map(|r| r.current).collect::<Vec<_>>())
    });
    assert_eq!(current, Some(vec![false, true]));
}

#[gpui::test]
fn change_opens_with_the_keyboard(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "");
    let trigger = host
        .view
        .read_with(vcx, |v, _| v.inputs.trigger(FIELD).cloned())
        .expect("a trigger");
    vcx.update(|window, cx| trigger.focus(window, cx));
    draw(vcx);
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert!(is_open(vcx, &host));
    assert!(search_focused(vcx, &host));
}

#[gpui::test]
fn typing_searches_through_model(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "");
    open_picker(vcx, &host);
    vcx.simulate_input("Harbour");
    idle(vcx, &host);
    draw(vcx);
    let search = host
        .model
        .read_with(vcx, |m, _| m.picker().map(|p| p.search.clone()));
    assert_eq!(search.as_deref(), Some("Harbour"));
    assert_eq!(picker_rows(vcx, &host), ["Harbour Books"]);
    assert!(has(vcx, "db-picker-row-0"));
    assert!(!has(vcx, "db-picker-row-1"));
    // The table's own list state is not disturbed.
    let list = host.model.read_with(vcx, |m, _| {
        m.list_state("publisher").map(|l| l.search.clone())
    });
    assert!(list.is_none_or(|s| s.is_empty()));
}

#[gpui::test]
fn enter_picks_and_tags_edited(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "");
    open_picker(vcx, &host);
    vcx.simulate_input("Harbour");
    idle(vcx, &host);
    draw(vcx);
    press(vcx, "down");
    assert!(row_focused(vcx, &host, 0), "Down moves to the first row");
    press(vcx, "up");
    assert!(search_focused(vcx, &host), "Up goes back to the search");
    press(vcx, "down");
    press(vcx, "enter");
    draw(vcx);
    assert!(!is_open(vcx, &host));
    assert!(!has(vcx, "db-picker"));
    assert_eq!(
        reference(vcx, &host, FIELD).as_deref(),
        Some("Harbour Books")
    );
    assert!(changed(vcx, &host, FIELD));
    let b = body(vcx, &host);
    let f = field(&b, FIELD);
    assert!(f.editor.as_ref().is_some_and(|e| e.changed));
    assert!(trigger_focused(vcx, &host), "focus returns to Change…");
    assert!(
        host.view.read_with(vcx, |v, _| v.pending_hint().is_none()),
        "the hint was acted on"
    );
}

#[gpui::test]
fn click_picks(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "");
    open_picker(vcx, &host);
    click(vcx, "db-picker-row-0");
    draw(vcx);
    assert_eq!(
        reference(vcx, &host, FIELD).as_deref(),
        Some("Harbour Books")
    );
    assert!(!is_open(vcx, &host));
    // Enter in the search input picks the first result.
    open_picker(vcx, &host);
    vcx.simulate_input("North");
    idle(vcx, &host);
    press(vcx, "enter");
    draw(vcx);
    assert_eq!(
        reference(vcx, &host, FIELD).as_deref(),
        Some("Northwind Press")
    );
    assert!(!changed(vcx, &host, FIELD), "back to the stored reference");
}

#[gpui::test]
fn escape_closes_and_refocuses_change(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "");
    open_picker(vcx, &host);
    press(vcx, "escape");
    draw(vcx);
    assert!(!is_open(vcx, &host));
    assert!(!has(vcx, "db-picker"));
    assert!(trigger_focused(vcx, &host));
    assert!(!changed(vcx, &host, FIELD));
    // From a row too.
    open_picker(vcx, &host);
    press(vcx, "down");
    assert!(row_focused(vcx, &host, 0));
    press(vcx, "escape");
    draw(vcx);
    assert!(!is_open(vcx, &host));
    assert!(trigger_focused(vcx, &host));
}

#[gpui::test]
fn clear_sets_not_set(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "");
    assert!(has(vcx, "db-clear-publisher_id"));
    assert!(!has(vcx, "db-clear-author_id"), "a required reference");
    assert_eq!(
        fm_ui::probe::tooltip("db-clear-publisher_id").as_deref(),
        Some(text::clear_field("Publisher").as_str())
    );
    click(vcx, "db-clear-publisher_id");
    draw(vcx);
    assert_eq!(reference(vcx, &host, FIELD), None);
    assert!(changed(vcx, &host, FIELD));
    assert!(!has(vcx, "db-clear-publisher_id"), "nothing left to clear");
    assert!(trigger_focused(vcx, &host));
    let b = body(vcx, &host);
    let e = field(&b, FIELD).editor.clone().expect("an editor");
    assert!(e.changed);
    assert!(matches!(
        e.kind,
        super::super::values::EditorKind::Reference {
            staged: None,
            clearable: false,
            ..
        }
    ));
}

#[gpui::test]
fn summary_item_focuses_change_on_reference(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "");
    // Pick an author that is deleted behind the app's back: the save is
    // refused with an issue on the reference.
    click(vcx, "db-change-author_id");
    idle(vcx, &host);
    vcx.simulate_input("Okafor");
    idle(vcx, &host);
    press(vcx, "enter");
    draw(vcx);
    assert_eq!(
        reference(vcx, &host, "author_id").as_deref(),
        Some("Okafor, Tomas")
    );
    host.env.exec("DELETE FROM author WHERE id = 2;");
    click(vcx, "db-save");
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-error-summary"));
    let items = host
        .model
        .read_with(vcx, |m, _| super::super::error_summary::read(m));
    let at = items
        .iter()
        .position(|i| i.column == "author_id")
        .expect("an issue on the author");
    let name: &'static str = leak(format!("db-summary-item-{at}"));
    click(vcx, name);
    draw(vcx);
    let handle = host
        .view
        .read_with(vcx, |v, _| v.inputs.trigger("author_id").cloned())
        .expect("a trigger");
    assert!(vcx.update(|window, _| handle.is_focused(window)));
}

#[gpui::test]
fn show_more_appends(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, &many_publishers());
    open_picker(vcx, &host);
    assert_eq!(picker_rows(vcx, &host).len(), 25);
    assert!(has(vcx, "db-picker-more"));
    click(vcx, "db-picker-more");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(picker_rows(vcx, &host).len(), 34);
    assert!(!has(vcx, "db-picker-more"), "everything is shown");
}

#[gpui::test]
fn picker_states_render(cx: &mut TestAppContext) {
    // A gate lets the test see the loading state: the picker's read is held.
    let gate = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    gate.open();
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, |b| Box::new(b));
    draw(vcx);
    gate.close();
    click(vcx, "db-change-publisher_id");
    draw(vcx);
    assert!(host
        .model
        .read_with(vcx, |m, _| m.picker().is_some_and(|p| p.loading)));
    assert!(has(vcx, "db-picker-loading"));
    assert!(!has(vcx, "db-picker-empty"));
    gate.open();
    idle(vcx, &host);
    draw(vcx);
    assert!(!has(vcx, "db-picker-loading"));
    // No match.
    vcx.simulate_input("zzz");
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-picker-empty"));
    assert!(!has(vcx, "db-picker-row-0"));
    let empty = host.model.read_with(vcx, |m, _| {
        super::super::values::read_body(m)
            .and_then(|b| b.fields.into_iter().find(|f| f.column == FIELD))
            .and_then(|f| f.editor)
            .and_then(|e| e.picker)
            .and_then(|p| p.empty)
    });
    assert_eq!(empty.as_deref(), Some(text::PICKER_NO_MATCH));
    press(vcx, "escape");
    draw(vcx);
    // Error, with Try again.
    host.env
        .exec("ALTER TABLE publisher RENAME TO publisher_away;");
    click(vcx, "db-change-publisher_id");
    idle(vcx, &host);
    draw(vcx);
    let error = host.model.read_with(vcx, |m, _| {
        m.picker()
            .and_then(|p| p.error.as_ref())
            .map(crate::tools::dbmanager::model::ViewError::copy)
    });
    assert!(error.is_some(), "the read failed");
    assert!(has(vcx, "db-picker-error"));
    assert!(has(vcx, "db-picker-retry"));
    assert!(!has(vcx, "db-picker-row-0"));
}

#[gpui::test]
fn picker_empty_table_says_so(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "DELETE FROM publisher;");
    open_picker(vcx, &host);
    assert!(has(vcx, "db-picker-empty"));
    assert!(!has(vcx, "db-picker-more"));
    let empty = host.model.read_with(vcx, |m, _| {
        super::super::values::read_body(m)
            .and_then(|b| b.fields.into_iter().find(|f| f.column == FIELD))
            .and_then(|f| f.editor)
            .and_then(|e| e.picker)
            .and_then(|p| p.empty)
    });
    assert_eq!(empty, Some(text::table_empty("Publishers")));
}

/// Where focus is inside the open picker.
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Search,
    /// The Show more button's own focus.
    More,
    /// Inside the panel on none of the above.
    Other,
    Row,
    Outside,
}

fn stop(cx: &mut VisualTestContext, host: &Host) -> Stop {
    if search_focused(cx, host) {
        return Stop::Search;
    }
    let (panel, more, rows) = host.view.read_with(cx, |v, _| {
        let ui = v.inputs.picker(FIELD).expect("a picker");
        let rows: Vec<_> = (0..64).map_while(|n| ui.row_handle(n)).collect();
        (ui.panel(), ui.more(), rows)
    });
    cx.update(|window, cx| {
        if rows.iter().any(|h| h.is_focused(window)) {
            Stop::Row
        } else if more.is_focused(window) {
            Stop::More
        } else if panel.contains_focused(window, cx) {
            Stop::Other
        } else {
            Stop::Outside
        }
    })
}

#[gpui::test]
fn tab_stays_inside_the_popover(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, &many_publishers());
    open_picker(vcx, &host);
    assert!(has(vcx, "db-picker-more"), "the data shows Show more");
    assert_eq!(stop(vcx, &host), Stop::Search);
    // The panel's Tab stops are the search input and Show more; result rows
    // are reached by the arrow keys. Tab wraps forward, Shift+Tab backward.
    for (key, expected) in [
        ("tab", Stop::More),
        ("tab", Stop::Search),
        ("shift-tab", Stop::More),
        ("shift-tab", Stop::Search),
    ] {
        press(vcx, key);
        draw(vcx);
        assert!(is_open(vcx, &host), "{key} keeps the popover open");
        assert!(!trigger_focused(vcx, &host), "{key} did not leave");
        assert_eq!(stop(vcx, &host), expected, "{key}");
    }
    press(vcx, "escape");
    draw(vcx);
    assert!(!is_open(vcx, &host), "Escape still closes it after Tab");
    assert!(trigger_focused(vcx, &host));
}

#[gpui::test]
fn click_on_panel_keeps_typing_in_search(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "");
    open_picker(vcx, &host);
    // The panel's padding: just inside its top-left corner.
    let panel = bounds(vcx, "db-picker");
    let padding = panel.origin + gpui::point(px(2.0), px(2.0));
    vcx.simulate_click(padding, Modifiers::none());
    vcx.run_until_parked();
    draw(vcx);
    assert!(search_focused(vcx, &host), "focus went to the search input");
    vcx.simulate_input("North");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(picker_rows(vcx, &host), ["Northwind Press"]);
    // The empty state's text: nothing matches.
    vcx.simulate_input("zzz");
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-picker-empty"));
    let empty = bounds(vcx, "db-picker-empty").center();
    vcx.simulate_click(empty, Modifiers::none());
    vcx.run_until_parked();
    draw(vcx);
    assert!(search_focused(vcx, &host));
    vcx.simulate_input("q");
    idle(vcx, &host);
    let search = host.model.read_with(vcx, |m, _| {
        m.picker().map(|p| p.search.clone()).unwrap_or_default()
    });
    assert!(search.ends_with('q'), "the model searched for {search}");
}

#[gpui::test]
fn enter_waits_for_the_current_search(cx: &mut TestAppContext) {
    let gate = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    gate.open();
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, |b| Box::new(b));
    draw(vcx);
    click(vcx, "db-change-publisher_id");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(picker_rows(vcx, &host).len(), 2);
    // A new search is held: the old rows stay but are stale.
    gate.close();
    vcx.simulate_input("North");
    draw(vcx);
    assert!(host
        .model
        .read_with(vcx, |m, _| m.picker().is_some_and(|p| p.loading)));
    let before = reference(vcx, &host, FIELD);
    press(vcx, "enter");
    draw(vcx);
    assert!(is_open(vcx, &host), "Enter does nothing while loading");
    assert_eq!(reference(vcx, &host, FIELD), before);
    gate.open();
    idle(vcx, &host);
    draw(vcx);
    press(vcx, "enter");
    draw(vcx);
    assert_eq!(
        reference(vcx, &host, FIELD).as_deref(),
        Some("Northwind Press")
    );
}

/// Picks the first row of the open picker.
fn pick_first(cx: &mut VisualTestContext, host: &Host) {
    open_picker(cx, host);
    press(cx, "down");
    press(cx, "enter");
    draw(cx);
}

#[gpui::test]
fn escape_on_changed_reference_reverts(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "");
    click(vcx, "db-clear-publisher_id");
    draw(vcx);
    assert!(changed(vcx, &host, FIELD));
    press(vcx, "escape");
    draw(vcx);
    assert!(!changed(vcx, &host, FIELD));
    assert!(has(vcx, "db-clear-publisher_id"));
    assert!(trigger_focused(vcx, &host));
    // A picked publisher too.
    pick_first(vcx, &host);
    assert!(changed(vcx, &host, FIELD));
    assert!(trigger_focused(vcx, &host));
    press(vcx, "escape");
    draw(vcx);
    assert!(!changed(vcx, &host, FIELD));
    assert!(trigger_focused(vcx, &host));
}

#[gpui::test]
fn escape_with_picker_open_only_closes(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "");
    click(vcx, "db-clear-publisher_id");
    draw(vcx);
    open_picker(vcx, &host);
    assert!(is_open(vcx, &host));
    press(vcx, "escape");
    draw(vcx);
    assert!(!is_open(vcx, &host));
    assert!(changed(vcx, &host, FIELD), "closing does not revert");
    assert!(trigger_focused(vcx, &host));
    press(vcx, "escape");
    draw(vcx);
    assert!(!changed(vcx, &host, FIELD));
}

#[gpui::test]
fn escape_on_clear_reverts_and_focuses_change(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "UPDATE book SET publisher_id = NULL WHERE id = 1");
    pick_first(vcx, &host);
    assert!(changed(vcx, &host, FIELD));
    assert!(has(vcx, "db-clear-publisher_id"));
    press(vcx, "tab");
    draw(vcx);
    assert!(!trigger_focused(vcx, &host), "focus moved to Clear");
    press(vcx, "escape");
    draw(vcx);
    assert!(!changed(vcx, &host, FIELD));
    assert!(!has(vcx, "db-clear-publisher_id"));
    assert!(trigger_focused(vcx, &host));
}

#[gpui::test]
fn escape_on_reference_stops_at_a_changed_field(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx, "");
    type_into(vcx, "db-edit-title", "The Quiet Harbour II");
    click(vcx, "db-save");
    idle(vcx, &host);
    tall(vcx, &host);
    assert!(has(vcx, "db-notice"), "the backup notice");
    click(vcx, "db-clear-publisher_id");
    draw(vcx);
    let (escapes_before, cancels_before) = (escapes(), cancels());
    press(vcx, "escape");
    draw(vcx);
    assert!(!changed(vcx, &host, FIELD));
    assert_eq!(escapes(), escapes_before, "no Escape reached the frame");
    assert_eq!(cancels(), cancels_before, "no Cancel reached the frame");
    assert!(has(vcx, "db-notice"), "the notice stays");
    press(vcx, "escape");
    draw(vcx);
    assert!(!has(vcx, "db-notice"), "an unchanged field lets it through");
}

#[gpui::test]
fn escape_reverts_a_reference_on_the_create_form(cx: &mut TestAppContext) {
    let (host, vcx) = new_form(cx, "book");
    tall(vcx, &host);
    draw(vcx);
    assert_eq!(reference(vcx, &host, FIELD), None);
    pick_first(vcx, &host);
    assert!(changed(vcx, &host, FIELD));
    press(vcx, "escape");
    draw(vcx);
    assert!(!changed(vcx, &host, FIELD));
    assert_eq!(reference(vcx, &host, FIELD), None);
    assert!(trigger_focused(vcx, &host));
}
