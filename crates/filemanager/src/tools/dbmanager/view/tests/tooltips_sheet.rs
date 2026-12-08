//! View tests of the sheet's explanatory tooltips (U20): every button of the
//! object sheet, its editing parts and its dialogs says what it does, and why
//! it is disabled. `every_control_has_a_tooltip` is the Database Manager's
//! guarantee for the whole tool: any button drawn without a tooltip fails it.
//! A child of `view/tests.rs`.

use super::*;

use fm_dbmanager::session::{ImpactGroup, OnDeleteAction};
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

/// A fixture backend that changes what the delete says: an extra group that
/// does not block (so a blocked delete lists both kinds), and a refused
/// confirmed delete the preview did not predict (the generic block).
struct Tweaked {
    inner: FixtureDbmanager,
    other_group: bool,
    refuse_delete: bool,
}

impl DbmanagerBackend for Tweaked {
    fn session(&mut self) -> DbmanagerSnapshot {
        self.inner.session()
    }
    fn open(&mut self, path: &std::path::Path) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.inner.open(path)
    }
    fn open_recent(&mut self, index: usize) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.inner.open_recent(index)
    }
    fn open_dropped(&mut self, paths: Vec<PathBuf>) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.inner.open_dropped(paths)
    }
    fn reload(&mut self) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.inner.reload()
    }
    fn reload_config(&mut self) -> DbmanagerSnapshot {
        self.inner.reload_config()
    }
    fn edit_config_target(&mut self) -> Result<(PathBuf, bool), DbmanagerError> {
        self.inner.edit_config_target()
    }
    fn close(&mut self) -> DbmanagerSnapshot {
        self.inner.close()
    }
    fn list(&mut self, table: &str, query: &ListQuery) -> Result<ObjectPage, DbmanagerError> {
        self.inner.list(table, query)
    }
    fn object(&mut self, table: &str, key: &ObjectKey) -> Result<ObjectView, DbmanagerError> {
        self.inner.object(table, key)
    }
    fn m2m_options(
        &mut self,
        table: &str,
        key: Option<&ObjectKey>,
        relation: &str,
        query: &M2mQuery,
    ) -> Result<M2mPage, DbmanagerError> {
        self.inner.m2m_options(table, key, relation, query)
    }
    fn save(&mut self, request: SaveRequest) -> Result<SaveResult, DbmanagerError> {
        self.inner.save(request)
    }
    fn delete_preview(
        &mut self,
        table: &str,
        key: &ObjectKey,
    ) -> Result<DeleteImpact, DbmanagerError> {
        let mut impact = self.inner.delete_preview(table, key)?;
        if self.other_group {
            impact.groups.push(ImpactGroup {
                table: "loan".into(),
                table_display_name: "Loans".into(),
                hidden: false,
                via: "Book".into(),
                action: OnDeleteAction::Cascade,
                count: 3,
                depth: 2,
                truncated: false,
                sample: vec!["Loan 1".into()],
                links: false,
                link_data: false,
                blocks: false,
            });
        }
        Ok(impact)
    }
    fn delete(
        &mut self,
        table: &str,
        key: &ObjectKey,
        version: &str,
        token: &str,
        config_hash: &str,
    ) -> Result<DeleteResult, DbmanagerError> {
        if self.refuse_delete {
            return Err(DbmanagerError::new(
                DbmanagerErrorKind::DeleteBlocked,
                "refused",
            ));
        }
        self.inner.delete(table, key, version, token, config_hash)
    }
}

/// Opens `label` of `table` over the fixture `fixture` seen through
/// [`Tweaked`], in a tall window, and presses Delete: the dialog is open.
fn delete_dialog_via<'a>(
    cx: &'a mut TestAppContext,
    fixture: DbmanagerFixture,
    (table, label): (&str, &str),
    (other_group, refuse_delete): (bool, bool),
) -> (Host, &'a mut VisualTestContext) {
    let (host, vcx) = open_with(cx, fixture, |inner| {
        Box::new(Tweaked {
            inner,
            other_group,
            refuse_delete,
        })
    });
    idle(vcx, &host);
    resize(vcx, &host, 1366.0, 1200.0);
    host.model.update(vcx, |m, cx| m.choose_table(table, cx));
    idle(vcx, &host);
    let key = host
        .model
        .read_with(vcx, |m, _| {
            m.list_state(table)
                .and_then(|l| l.page.as_ref())
                .and_then(|p| p.items.iter().find(|i| i.label == label))
                .map(|i| i.key.clone())
        })
        .unwrap_or_else(|| panic!("no {label} in {table}"));
    host.model
        .update(vcx, |m, cx| m.open_object(table, key, cx));
    idle(vcx, &host);
    click(vcx, "db-delete");
    idle(vcx, &host);
    (host, vcx)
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
            .map_or_default(|b| b.refs.into_iter().map(|r| r.relation).collect::<Vec<_>>())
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

/// The states of "States covered" the first test does not reach: Referenced
/// by loading, error and more; a staged link-field edit, a link conflict, a
/// checklist error and a second page; the blocked deletes.
#[gpui::test]
#[expect(clippy::too_many_lines, reason = "one row per state of the tool")]
fn every_control_has_a_tooltip_in_the_remaining_states(cx: &mut TestAppContext) {
    // Referenced by: loading (the read is held), more, error.
    let gate = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    gate.open();
    let (host, vcx) = open_labelled(cx, "author", "Lindqvist, Ada", "");
    tall(vcx, &host);
    let relation = host.model.read_with(vcx, |m, _| {
        super::super::values::read_body(m)
            .and_then(|b| b.refs.into_iter().next())
            .map(|r| r.relation)
            .expect("a reverse relation")
    });
    gate.close();
    click(vcx, leak(format!("db-refby-{relation}")));
    draw(vcx);
    assert!(host.model.read_with(vcx, |m, _| m
        .referenced_by(&relation)
        .is_some_and(|l| l.loading)));
    all_explained(vcx, "referenced by loading");
    gate.open();
    idle(vcx, &host);
    drop((host, vcx));

    let mut many = String::new();
    for i in 0..30 {
        use std::fmt::Write as _;
        write!(
            many,
            "INSERT INTO book (title, isbn, author_id) VALUES ('Extra {i:02}', '97800000001{i:02}', 1);"
        )
        .expect("write to a string");
    }
    let (host, vcx) = open_labelled(cx, "author", "Lindqvist, Ada", &many);
    tall(vcx, &host);
    let relation = host.model.read_with(vcx, |m, _| {
        super::super::values::read_body(m)
            .and_then(|b| b.refs.into_iter().find(|r| r.count > 25))
            .map(|r| r.relation)
            .expect("the books relation")
    });
    click(vcx, leak(format!("db-refby-{relation}")));
    idle(vcx, &host);
    let more = leak(format!("db-refby-more-{relation}"));
    assert!(has(vcx, more));
    all_explained(vcx, "referenced by more");
    assert_eq!(
        tip(vcx, more),
        Some(text::show_more_tooltip(7)),
        "Show more says how many"
    );
    drop((host, vcx));

    let (host, vcx) = open_labelled(cx, "author", "Lindqvist, Ada", "");
    tall(vcx, &host);
    let relation = host.model.read_with(vcx, |m, _| {
        super::super::values::read_body(m)
            .and_then(|b| b.refs.into_iter().next())
            .map(|r| r.relation)
            .expect("a reverse relation")
    });
    host.env.exec("ALTER TABLE book RENAME TO book_away;");
    click(vcx, leak(format!("db-refby-{relation}")));
    idle(vcx, &host);
    assert!(has(vcx, leak(format!("db-refby-retry-{relation}"))));
    all_explained(vcx, "referenced by error");
    assert_eq!(
        tip(vcx, leak(format!("db-refby-retry-{relation}"))).as_deref(),
        Some(text::LIST_READ_RETRY_TOOLTIP)
    );
    drop((host, vcx));

    // A staged link-field edit (a linked contributor's position).
    let (host, vcx) = book(cx);
    edit_links(vcx, CONTRIB);
    let n = section(vcx, &host, CONTRIB)
        .rows
        .iter()
        .position(|r| r.linked)
        .expect("a linked contributor");
    type_into(vcx, leak(format!("db-link-{CONTRIB}-{n}-position")), "3");
    all_explained(vcx, "staged link-field edit");
    // A checklist read error, with its Try again.
    host.env.exec("ALTER TABLE genre RENAME TO genre_away;");
    edit_links(vcx, GENRES);
    click_box(vcx, leak(format!("db-m2m-{GENRES}-linked-only")));
    idle(vcx, &host);
    draw(vcx);
    let retry = leak(format!("db-m2m-{GENRES}-retry"));
    assert!(has(vcx, retry));
    all_explained(vcx, "checklist error");
    assert_eq!(
        tip(vcx, retry).as_deref(),
        Some(text::LIST_READ_RETRY_TOOLTIP)
    );
    drop((host, vcx));

    // A link conflict: Re-apply and Discard it.
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::LinkConflictOnSave, |_| {
        Box::new(FixtureDbmanager::from_fixture(
            DbmanagerFixture::LinkConflictOnSave,
        ))
    });
    edit_links(vcx, CONTRIB);
    tick(vcx, &host, CONTRIB, "Okafor, Tomas");
    click(vcx, "db-save");
    idle(vcx, &host);
    draw(vcx);
    let (reapply, discard) = (
        leak(format!("db-m2m-{CONTRIB}-reapply")),
        leak(format!("db-m2m-{CONTRIB}-discard")),
    );
    assert!(has(vcx, reapply) && has(vcx, discard));
    all_explained(vcx, "link conflict");
    assert_eq!(
        tip(vcx, reapply).as_deref(),
        Some(text::LINK_REAPPLY_TOOLTIP)
    );
    assert_eq!(
        tip(vcx, discard).as_deref(),
        Some(text::LINK_DISCARD_TOOLTIP)
    );
    drop((host, vcx));

    // A checklist with a second page.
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
    let (prev, next) = (
        leak(format!("db-m2m-{GENRES}-prev")),
        leak(format!("db-m2m-{GENRES}-next")),
    );
    all_explained(vcx, "checklist, first of two pages");
    assert_eq!(
        tip(vcx, next).as_deref(),
        Some(text::NEXT_PAGE_TOOLTIP),
        "Next is free with a page to go to"
    );
    click(vcx, next);
    idle(vcx, &host);
    all_explained(vcx, "checklist, last of two pages");
    assert_eq!(tip(vcx, prev).as_deref(), Some(text::PREVIOUS_PAGE_TOOLTIP));
    assert_eq!(
        tip(vcx, next),
        paired(text::NEXT_PAGE_TOOLTIP, text::LAST_PAGE)
    );
    drop((host, vcx));

    // Blocked deletes: blocking groups with others, and the generic block.
    let (host, vcx) = delete_dialog_via(
        cx,
        DbmanagerFixture::DeleteBlocked,
        ("publisher", "Northwind Press"),
        (true, false),
    );
    assert!(has(vcx, "db-delete-blocking"));
    assert!(has(vcx, "db-delete-heading-blocking"));
    assert!(has(vcx, "db-delete-groups"), "the other groups are listed");
    all_explained(vcx, "blocked delete, blocking and other groups");
    assert_eq!(
        tip(vcx, "dialog-cancel").as_deref(),
        Some(text::DELETE_CLOSE_TOOLTIP)
    );
    drop((host, vcx));

    let (host, vcx) = delete_dialog_via(
        cx,
        DbmanagerFixture::Loaded,
        ("member", "Jonas Weber"),
        (false, true),
    );
    click(vcx, "dialog-confirm");
    idle(vcx, &host);
    assert!(
        host.model.read_with(vcx, |m, _| matches!(
            m.delete_state(),
            Some(crate::tools::dbmanager::model::DeleteState::Blocked(d)) if d.generic_block()
        )),
        "the generic block"
    );
    all_explained(vcx, "blocked delete, generic");
    assert_eq!(
        tip(vcx, "dialog-cancel").as_deref(),
        Some(text::DELETE_CLOSE_TOOLTIP)
    );
}

/// With no later place, Forward says so even while a save runs: that reason
/// wins over `REASON_SAVING`, and the shortcut stays. Back is the same at the
/// oldest place, which is an object once the history has dropped its first
/// entries.
#[gpui::test]
fn no_forward_or_back_wins_over_saving(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    type_into(vcx, "db-edit-pages", "400");
    assert!(host
        .model
        .read_with(vcx, |m, _| !m.can_forward() && m.can_back()));
    saving(vcx, &host);
    assert_eq!(
        tip_now(vcx, "db-forward"),
        button_tooltip(
            None,
            Some(text::NO_FORWARD),
            Some(&key_hint(text::FORWARD_KEYS))
        )
    );
    // Back has a place to go: the reason is the save.
    let back = tip_now(vcx, "db-back").expect("a tooltip");
    assert!(back.contains(text::REASON_SAVING), "{back}");
    idle(vcx, &host);
    drop((host, vcx));

    // Past the history's cap the oldest entry is an object: go Back to it,
    // so there is nothing to go back to, and save there.
    let (host, vcx) = book(cx);
    let keys: Vec<_> = host.model.read_with(vcx, |m, _| {
        m.list_state("book")
            .and_then(|l| l.page.as_ref())
            .map(|p| p.items.iter().take(2).map(|i| i.key.clone()).collect())
            .expect("the book list")
    });
    for n in 0..=crate::tools::dbmanager::model::MAX_HISTORY {
        let key = keys[n % 2].clone();
        host.model
            .update(vcx, |m, cx| m.open_object("book", key, cx));
        idle(vcx, &host);
    }
    while host.model.read_with(vcx, |m, _| m.can_back()) {
        host.model.update(vcx, DbmanagerModel::back);
        idle(vcx, &host);
    }
    assert!(host.model.read_with(vcx, |m, _| {
        !m.can_back() && matches!(m.place(), Place::Object { .. })
    }));
    tall(vcx, &host);
    draw(vcx);
    type_into(vcx, "db-edit-pages", "401");
    saving(vcx, &host);
    assert_eq!(
        tip_now(vcx, "db-back"),
        button_tooltip(None, Some(text::NO_BACK), Some(&key_hint(text::BACK_KEYS)))
    );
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
    assert_eq!(
        tip(vcx, "dialog-cancel").as_deref(),
        Some(text::DELETE_CLOSE_TOOLTIP)
    );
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
    assert_eq!(
        tip_now(vcx, "db-save"),
        button_tooltip(
            Some(text::SAVE_TOOLTIP),
            Some(text::REASON_SAVING),
            Some(&key_hint(text::SAVE_KEYS))
        )
    );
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
    let change = text::change_reference_tooltip(Some("publisher"), "Publishers");
    assert_eq!(
        tip(vcx, "db-change-publisher_id").as_deref(),
        Some(change.as_str())
    );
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
fn unset_reference_says_choose_the(cx: &mut TestAppContext) {
    // The create form: Author is unset, so "Choose…" and "Choose the author".
    let (host, vcx) = book(cx);
    click(vcx, "db-new");
    idle(vcx, &host);
    assert_eq!(
        tip(vcx, "db-change-author_id").as_deref(),
        Some("Choose the author")
    );
    // After a pick the button reads "Change…" with the change tooltip.
    click(vcx, "db-change-author_id");
    idle(vcx, &host);
    host.model.update(vcx, |m, cx| {
        let key = m.picker().expect("the picker is open").items[0].key.clone();
        m.pick(key, cx);
    });
    idle(vcx, &host);
    assert_eq!(
        tip(vcx, "db-change-author_id").as_deref(),
        Some("Choose another author")
    );
}

#[gpui::test]
fn cleared_reference_says_choose_then_reverts(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let change = text::change_reference_tooltip(Some("publisher"), "Publishers");
    assert_eq!(
        tip(vcx, "db-change-publisher_id").as_deref(),
        Some(change.as_str())
    );
    click(vcx, "db-clear-publisher_id");
    idle(vcx, &host);
    assert_eq!(
        tip(vcx, "db-change-publisher_id").as_deref(),
        Some("Choose the publisher")
    );
    host.model
        .update(vcx, |m, cx| m.revert_field("publisher_id", cx));
    idle(vcx, &host);
    assert_eq!(
        tip(vcx, "db-change-publisher_id").as_deref(),
        Some(change.as_str())
    );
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
