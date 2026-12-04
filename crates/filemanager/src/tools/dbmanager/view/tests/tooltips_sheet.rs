//! View tests of the sheet's explanatory tooltips (U20): every button of the
//! object sheet, its editing parts and its dialogs says what it does, and why
//! it is disabled. `every_control_has_a_tooltip` is the Database Manager's
//! guarantee for the whole tool: any button drawn without a tooltip fails it.
//! A child of `view/tests.rs`.

use super::*;

use fm_ui::probe;
use fm_ui::text::{button_tooltip, key_hint};

use super::super::checklist::{self, Section};
use crate::app::dev_mode::DevMode;

const GENRES: &str = "m2m:book_genre";
const CONTRIB: &str = "m2m:contribution";

/// Draws a fresh frame and returns the ids of the controls without a tooltip
/// and how many controls are drawn.
fn scan(cx: &mut VisualTestContext) -> (Vec<String>, usize) {
    probe::begin_frame();
    draw(cx);
    let controls = probe::controls();
    let missing = controls
        .iter()
        .filter(|c| c.tooltip.as_deref().is_none_or(|t| t.trim().is_empty()))
        .map(|c| c.id.clone())
        .collect();
    (missing, controls.len())
}

/// Every control drawn in `state` has a tooltip, and some are drawn.
fn all_explained(cx: &mut VisualTestContext, state: &str) {
    let (missing, drawn) = scan(cx);
    assert!(drawn > 0, "{state}: no control drawn");
    assert!(missing.is_empty(), "{state}: no tooltip on {missing:?}");
}

/// The tooltip as drawn by a fresh frame.
fn tip(cx: &mut VisualTestContext, tag: &'static str) -> Option<String> {
    probe::begin_frame();
    draw(cx);
    probe::tooltip(tag)
}

/// The tooltip as drawn by one draw that lets nothing run (a save in flight
/// stays in flight).
fn tip_now(cx: &mut VisualTestContext, tag: &'static str) -> Option<String> {
    probe::begin_frame();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    probe::tooltip(tag)
}

fn book(cx: &mut TestAppContext) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    (host, vcx)
}

fn section(cx: &mut VisualTestContext, host: &Host, relation: &str) -> Section {
    host.model
        .read_with(cx, |m, _| checklist::read(m))
        .into_iter()
        .find(|s| s.relation == relation)
        .unwrap_or_else(|| panic!("no section {relation}"))
}

fn tick(cx: &mut VisualTestContext, host: &Host, relation: &str, label: &str) {
    let n = section(cx, host, relation)
        .rows
        .iter()
        .position(|r| r.label == label)
        .unwrap_or_else(|| panic!("no row {label}"));
    click_box(cx, leak(format!("db-m2m-{relation}-check-{n}")));
    draw(cx);
}

/// Starts a save and draws once, so the save is still in flight.
fn saving(cx: &mut VisualTestContext, host: &Host) {
    host.model.update(cx, DbmanagerModel::save);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(host.model.read_with(cx, |m, _| m.saving()));
}

fn paired(what: &str, reason: &str) -> Option<String> {
    button_tooltip(Some(what), Some(reason), None)
}

#[gpui::test]
#[expect(clippy::too_many_lines, reason = "one row per state of the tool")]
fn every_control_has_a_tooltip(cx: &mut TestAppContext) {
    // The frame: no database, with recent ones, developer mode, the config
    // states.
    let (_host, vcx) = started(cx, DbmanagerFixture::Empty);
    all_explained(vcx, "no database");
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    vcx.update(|_, cx| DevMode::toggle(cx));
    for width in [1400.0, 1000.0, 700.0] {
        resize(vcx, &host, width, 800.0);
        all_explained(vcx, "database open");
    }
    let (_host, vcx) = started(cx, DbmanagerFixture::ConfigFailClosed);
    all_explained(vcx, "config failed closed");
    let (_host, vcx) = started(cx, DbmanagerFixture::Diagnostics);
    all_explained(vcx, "config problems");
    // A list: loading, empty, error.
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    host.model.update(vcx, |m, cx| m.choose_table("member", cx));
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    all_explained(vcx, "list loading");
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    host.env.exec("ALTER TABLE loan RENAME TO loan_away;");
    host.model.update(vcx, |m, cx| m.choose_table("member", cx));
    idle(vcx, &host);
    host.model
        .update(vcx, |m, cx| m.set_offset("member", 25, cx));
    idle(vcx, &host);
    assert!(has(vcx, "db-list-retry"));
    all_explained(vcx, "list error");
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    host.env.exec("DELETE FROM loan; DELETE FROM member;");
    host.model.update(vcx, DbmanagerModel::reload);
    host.model.update(vcx, |m, cx| m.choose_table("member", cx));
    idle(vcx, &host);
    assert!(has(vcx, "db-list-empty"));
    all_explained(vcx, "list empty");

    // The sheet: read-only, editable, dirty, saving.
    let (host, vcx) = open_labelled(cx, "publisher", "Northwind Press", "");
    all_explained(vcx, "pickable object (read-only)");
    drop((host, vcx));
    let (host, vcx) = book(cx);
    all_explained(vcx, "object");
    type_into(vcx, "db-edit-pages", "400");
    all_explained(vcx, "dirty");
    // Referenced by and Linked objects, closed then open.
    let refs = host.model.read_with(vcx, |m, _| {
        super::super::values::read_body(m)
            .map(|b| b.refs.into_iter().map(|r| r.relation).collect::<Vec<_>>())
            .unwrap_or_default()
    });
    for relation in &refs {
        click(vcx, leak(format!("db-refby-{relation}")));
        idle(vcx, &host);
    }
    all_explained(vcx, "referenced by open");
    click(vcx, leak(format!("db-linked-{GENRES}")));
    idle(vcx, &host);
    all_explained(vcx, "linked list open");
    // Link editing: editing, a staged add, a staged removal and edit.
    edit_links(vcx, GENRES);
    edit_links(vcx, CONTRIB);
    all_explained(vcx, "linking, viewing the checklists");
    tick(vcx, &host, GENRES, "Poetry");
    all_explained(vcx, "staged add");
    tick(vcx, &host, CONTRIB, "Okafor, Tomas");
    all_explained(vcx, "staged remove");
    saving(vcx, &host);
    all_explained(vcx, "saving");
    idle(vcx, &host);

    // A reference picker: loading, results, more, error.
    let gate = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    gate.open();
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    gate.close();
    click(vcx, "db-change-publisher_id");
    draw(vcx);
    assert!(has(vcx, "db-picker-loading"));
    all_explained(vcx, "picker loading");
    gate.open();
    idle(vcx, &host);
    all_explained(vcx, "picker results");
    host.env
        .exec("ALTER TABLE publisher RENAME TO publisher_away;");
    press(vcx, "escape");
    draw(vcx);
    click(vcx, "db-change-publisher_id");
    idle(vcx, &host);
    assert!(has(vcx, "db-picker-retry"));
    all_explained(vcx, "picker error");
    let mut many = String::new();
    for n in 10..42 {
        use std::fmt::Write as _;
        write!(
            many,
            "INSERT INTO publisher (id, name) VALUES ({n}, 'Press {n}');"
        )
        .expect("write to a string");
    }
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", &many);
    tall(vcx, &host);
    click(vcx, "db-change-publisher_id");
    idle(vcx, &host);
    assert!(has(vcx, "db-picker-more"));
    all_explained(vcx, "picker more");

    // A save blocked by a conflict, and the object conflict panel.
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, |b| Box::new(b));
    type_into(vcx, "db-edit-pages", "400");
    host.env
        .exec("UPDATE book SET title = 'Theirs', summary = 'edited elsewhere' WHERE id = 1");
    click(vcx, "db-save");
    idle(vcx, &host);
    assert!(has(vcx, "db-conflict"));
    all_explained(vcx, "object conflict");

    // The error summary.
    let (host, vcx) = book(cx);
    type_into(vcx, "db-edit-pages", "not a number");
    click(vcx, "db-save");
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-summary-item-0"));
    all_explained(vcx, "error summary");

    // The create form: clean, dirty, blocked.
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    click(vcx, "db-new");
    idle(vcx, &host);
    assert!(has(vcx, "db-create"));
    all_explained(vcx, "create form");
    type_into(vcx, "db-edit-title", "A new one");
    all_explained(vcx, "create form dirty");
    click(vcx, "db-create");
    idle(vcx, &host);
    all_explained(vcx, "create form after a try");

    // The dialogs: the leave prompt, then the delete dialog's states.
    let (host, vcx) = book(cx);
    type_into(vcx, "db-edit-pages", "400");
    host.model.update(vcx, |m, cx| m.choose_table("author", cx));
    vcx.run_until_parked();
    all_explained(vcx, "leave dialog");
    drop((host, vcx));

    let handle = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    handle.open();
    let (host, vcx) = open_labelled(cx, "member", "Jonas Weber", "");
    host.model.update(vcx, DbmanagerModel::request_delete);
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    all_explained(vcx, "delete checking");
    idle(vcx, &host);
    all_explained(vcx, "delete confirm");
    handle.close();
    click(vcx, "dialog-confirm");
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    all_explained(vcx, "deleting");
    handle.open();
    idle(vcx, &host);
}

#[gpui::test]
fn blocked_delete_dialogs_have_tooltips(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::DeleteBlocked);
    resize(vcx, &host, 1366.0, 800.0);
    host.model
        .update(vcx, |m, cx| m.choose_table("publisher", cx));
    idle(vcx, &host);
    let key = host
        .model
        .read_with(vcx, |m, _| {
            m.list_state("publisher")
                .and_then(|l| l.page.as_ref())
                .and_then(|p| p.items.first())
                .map(|i| i.key.clone())
        })
        .expect("a publisher");
    host.model
        .update(vcx, |m, cx| m.open_object("publisher", key, cx));
    idle(vcx, &host);
    click(vcx, "db-delete");
    idle(vcx, &host);
    assert!(has(vcx, "db-delete-blocking"));
    all_explained(vcx, "blocked delete (blocking groups)");
}

#[gpui::test]
fn save_bar_tooltips_and_reasons(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    // Clean: the reason sits between the tooltip and the key.
    assert_eq!(
        tip(vcx, "db-save"),
        button_tooltip(
            Some(text::SAVE_TOOLTIP),
            Some(text::NO_UNSAVED_CHANGES),
            Some(&key_hint(text::SAVE_KEYS))
        )
    );
    assert_eq!(
        tip(vcx, "db-discard"),
        paired(text::DISCARD_TOOLTIP, text::NO_UNSAVED_CHANGES)
    );
    // Dirty: the shortcut, no reason.
    type_into(vcx, "db-edit-pages", "400");
    assert_eq!(
        tip(vcx, "db-save"),
        button_tooltip(
            Some(text::SAVE_TOOLTIP),
            None,
            Some(&key_hint(text::SAVE_KEYS))
        )
    );
    assert_eq!(
        tip(vcx, "db-discard").as_deref(),
        Some(text::DISCARD_TOOLTIP)
    );
    // Saving: both wait, and say so.
    saving(vcx, &host);
    let save = tip_now(vcx, "db-save").expect("a tooltip");
    assert!(save.starts_with(text::SAVE_TOOLTIP), "{save}");
    assert!(save.contains(text::REASON_SAVING), "{save}");
    assert_eq!(
        tip_now(vcx, "db-discard"),
        paired(text::DISCARD_TOOLTIP, text::REASON_SAVING)
    );
    assert_eq!(
        tip_now(vcx, "db-delete"),
        paired(text::DELETE_TOOLTIP, text::REASON_SAVING)
    );
    idle(vcx, &host);

    // Blocked by a conflict: the bar's reason, and the panel's buttons.
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, |b| Box::new(b));
    type_into(vcx, "db-edit-pages", "400");
    host.env
        .exec("UPDATE book SET title = 'Theirs', summary = 'edited elsewhere' WHERE id = 1");
    click(vcx, "db-save");
    idle(vcx, &host);
    let blocked = tip(vcx, "db-save").expect("a tooltip");
    assert!(blocked.contains(text::REASON_CONFLICT), "{blocked}");
    assert_eq!(
        tip(vcx, "db-reapply").as_deref(),
        Some(text::REAPPLY_TOOLTIP)
    );
    assert_eq!(
        tip(vcx, "db-discard-mine").as_deref(),
        Some(text::DISCARD_MINE_TOOLTIP)
    );
    drop((host, vcx));

    // The create form: Cancel and Create.
    let (host, vcx) = book(cx);
    click(vcx, "db-new");
    idle(vcx, &host);
    assert_eq!(
        tip(vcx, "db-cancel-new").as_deref(),
        Some(text::CANCEL_NEW_TOOLTIP)
    );
    assert_eq!(
        tip(vcx, "db-create"),
        button_tooltip(
            Some(text::CREATE_TOOLTIP),
            None,
            Some(&key_hint(text::SAVE_KEYS))
        )
    );
}

#[gpui::test]
fn delete_tooltip_and_reasons(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "member", "Jonas Weber", "");
    assert_eq!(tip(vcx, "db-delete").as_deref(), Some(text::DELETE_TOOLTIP));
    // A save runs.
    type_into(vcx, "db-edit-name", "Jonas W.");
    saving(vcx, &host);
    assert_eq!(
        tip_now(vcx, "db-delete"),
        paired(text::DELETE_TOOLTIP, text::REASON_SAVING)
    );
    idle(vcx, &host);
    // The impact is being read: busy, with its own reason.
    host.model.update(vcx, DbmanagerModel::request_delete);
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        tip_now(vcx, "db-delete"),
        paired(text::DELETE_TOOLTIP, text::DELETE_CHECKING)
    );
    idle(vcx, &host);
    // A delete is open: the button waits for it.
    assert!(has(vcx, "dialog-confirm"));
    assert_eq!(
        tip(vcx, "db-delete"),
        paired(text::DELETE_TOOLTIP, text::REASON_DELETE)
    );
}

#[gpui::test]
fn reference_controls_saving_reason(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let change = tip(vcx, "db-change-publisher_id").expect("a tooltip");
    assert!(change.starts_with("Choose another"), "{change}");
    assert!(!change.contains(text::REASON_SAVING));
    let clear = tip(vcx, "db-clear-publisher_id").expect("Clear is shown");
    // Change… is recorded as a control exactly once.
    probe::begin_frame();
    draw(vcx);
    let ids: Vec<_> = probe::controls()
        .into_iter()
        .filter(|c| c.id == "db-change-publisher_id")
        .collect();
    assert_eq!(ids.len(), 1, "{ids:?}");
    type_into(vcx, "db-edit-pages", "400");
    saving(vcx, &host);
    assert_eq!(
        tip_now(vcx, "db-change-publisher_id"),
        paired(&change, text::REASON_SAVING)
    );
    assert_eq!(
        tip_now(vcx, "db-clear-publisher_id"),
        paired(&clear, text::REASON_SAVING)
    );
    idle(vcx, &host);
}

#[gpui::test]
fn link_group_tooltips(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    // Add link to… (a menu button), the group's disclosure and Edit links.
    host.model.update(vcx, |m, cx| m.open_linked(GENRES, cx));
    idle(vcx, &host);
    assert_eq!(
        tip(vcx, leak(format!("db-linked-{GENRES}"))),
        Some(fm_ui::text::disclosure_tooltip(true, text::LIST_WHAT))
    );
    assert_eq!(
        tip(vcx, leak(format!("db-m2m-{GENRES}-edit"))).as_deref(),
        Some(text::edit_links_tooltip("Genres").as_str())
    );
    // Saving: Edit links keeps its tooltip and adds the reason.
    type_into(vcx, "db-edit-pages", "400");
    saving(vcx, &host);
    assert_eq!(
        tip_now(vcx, leak(format!("db-m2m-{GENRES}-edit"))),
        paired(&text::edit_links_tooltip("Genres"), text::REASON_SAVING)
    );
    idle(vcx, &host);
}

#[gpui::test]
fn checklist_tooltips(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    edit_links(vcx, GENRES);
    let name = |rest: &str| -> &'static str { leak(format!("db-m2m-{GENRES}-{rest}")) };
    // The pager at the first (and only) page.
    assert_eq!(
        tip(vcx, name("prev")),
        paired(text::PREVIOUS_PAGE_TOOLTIP, text::FIRST_PAGE)
    );
    assert_eq!(
        tip(vcx, name("next")),
        paired(text::NEXT_PAGE_TOOLTIP, text::LAST_PAGE)
    );
    // Done: free, then blocked by a staged change.
    assert_eq!(
        tip(vcx, name("done")),
        Some(text::links_done_tooltip("Genres"))
    );
    tick(vcx, &host, GENRES, "Poetry");
    assert_eq!(
        tip(vcx, name("done")),
        paired(
            &text::links_done_tooltip("Genres"),
            &text::links_done_blocked("Genres")
        )
    );
    // Undo of the staged add, then while saving.
    let poetry = section(vcx, &host, GENRES)
        .rows
        .iter()
        .position(|r| r.label == "Poetry")
        .expect("a Poetry row");
    let undo = name(&format!("undo-{poetry}"));
    let label = "Poetry";
    assert_eq!(
        tip(vcx, undo).as_deref(),
        Some(text::undo_add_tooltip(label).as_str())
    );
    saving(vcx, &host);
    assert_eq!(
        tip_now(vcx, undo),
        paired(&text::undo_add_tooltip(label), text::REASON_SAVING)
    );
    assert_eq!(
        tip_now(vcx, name("done")),
        paired(&text::links_done_tooltip("Genres"), text::REASON_SAVING)
    );
    idle(vcx, &host);
}

#[gpui::test]
fn dialog_buttons_explain(cx: &mut TestAppContext) {
    // The delete dialog.
    let (host, vcx) = open_labelled(cx, "member", "Jonas Weber", "");
    click(vcx, "db-delete");
    idle(vcx, &host);
    assert_eq!(
        tip(vcx, "dialog-confirm").as_deref(),
        Some(text::DELETE_CONFIRM_TOOLTIP)
    );
    assert_eq!(
        tip(vcx, "dialog-cancel").as_deref(),
        Some(text::DELETE_CANCEL_TOOLTIP)
    );
    click(vcx, "dialog-cancel");
    idle(vcx, &host);
    drop((host, vcx));

    // The leave dialog.
    let (host, vcx) = book(cx);
    type_into(vcx, "db-edit-pages", "400");
    host.model.update(vcx, |m, cx| m.choose_table("author", cx));
    vcx.run_until_parked();
    assert_eq!(
        tip(vcx, "dialog-confirm").as_deref(),
        Some(text::LEAVE_DISCARD_TOOLTIP)
    );
    assert_eq!(
        tip(vcx, "dialog-cancel").as_deref(),
        Some(text::LEAVE_KEEP_TOOLTIP)
    );
}

#[gpui::test]
fn summary_items_explain(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    type_into(vcx, "db-edit-pages", "not a number");
    click(vcx, "db-save");
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-error-summary"));
    assert_eq!(
        tip(vcx, "db-summary-item-0").as_deref(),
        Some(text::SUMMARY_ITEM_TOOLTIP)
    );
}
