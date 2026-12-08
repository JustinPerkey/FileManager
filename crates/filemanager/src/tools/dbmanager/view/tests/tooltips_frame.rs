//! View tests of the frame, navigation and list tooltips (U19): every button
//! of the frame says what it does, and why it is disabled; a table's item in
//! the Tables list shows its config description.

use super::*;

use fm_ui::probe;
use fm_ui::text::{button_tooltip, key_hint};

use crate::app::dev_mode::DevMode;

/// The ids this task owns, plus the banners' dismiss and details buttons.
const OWNED: &[&str] = &[
    "db-empty-open",
    "db-empty-recent",
    "db-recent",
    "db-open",
    "db-reload",
    "db-close",
    "db-edit-config",
    "db-config-closed-edit",
    "db-busy-try-again",
    "db-schema-reload",
    "db-config-changed-reload",
    "db-config-problems-toggle",
    "db-nav-disclosure",
    "db-back",
    "db-forward",
    "db-crumb-table",
    "db-new",
    "db-list-retry",
    "db-clear-search",
    "db-page-prev",
    "db-page-next",
    "db-gone-back",
    "db-create-closed-back",
    "db-sheet-failed-retry",
];

fn owned(id: &str) -> bool {
    OWNED.iter().any(|o| id.starts_with(o))
        || id.ends_with("dismiss")
        || id.ends_with("details")
        || id.contains("-dismiss")
        || id.contains("-details")
}

/// Draws a fresh frame and asserts that some of this task's controls are
/// drawn and every one has a tooltip.
fn all_explained(cx: &mut VisualTestContext, state: &str) {
    assert!(no_unexplained(cx, state) > 0, "{state}: no control drawn");
}

/// Draws a fresh frame and asserts that none of this task's controls lacks a
/// tooltip; returns how many are drawn (a state may draw none).
fn no_unexplained(cx: &mut VisualTestContext, state: &str) -> usize {
    probe::begin_frame();
    draw(cx);
    let controls: Vec<_> = probe::controls()
        .into_iter()
        .filter(|c| owned(&c.id))
        .collect();
    let missing: Vec<_> = controls
        .iter()
        .filter(|c| c.tooltip.as_deref().is_none_or(|t| t.trim().is_empty()))
        .map(|c| c.id.as_str())
        .collect();
    assert!(missing.is_empty(), "{state}: no tooltip on {missing:?}");
    controls.len()
}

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

fn data(cx: &mut VisualTestContext, host: &Host) -> super::super::workspace::Data {
    host.model
        .read_with(cx, |m, _| super::super::workspace::Data::read(m))
}

fn recent_path(cx: &mut VisualTestContext, host: &Host) -> String {
    snapshot(cx, host)
        .recent
        .first()
        .cloned()
        .expect("a recent database")
}

#[gpui::test]
fn frame_buttons_have_tooltips(cx: &mut TestAppContext) {
    // No database, with and without recent databases.
    let (_host, vcx) = started(cx, DbmanagerFixture::Empty);
    all_explained(vcx, "empty");
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    close(vcx, &host);
    all_explained(vcx, "empty with recent");
    assert!(has(vcx, "db-empty-recent-0"));
    let path = recent_path(vcx, &host);
    assert_eq!(
        tip(vcx, "db-empty-recent-0"),
        Some(text::open_recent_tooltip(&path))
    );
    // An open failure (the restore failed), with the state warning.
    let (_host, vcx) = started(cx, DbmanagerFixture::StateWarning);
    assert!(has(vcx, "db-open-failed") && has(vcx, "db-banner-state-warning"));
    all_explained(vcx, "open failure and state warning");
    // A database open, developer mode on, at three pane widths.
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    vcx.update(|_, cx| DevMode::toggle(cx));
    for width in [1400.0, 1000.0, 700.0] {
        resize(vcx, &host, width, 800.0);
        all_explained(vcx, "open");
    }
    let (_host, vcx) = started(cx, DbmanagerFixture::ConfigFailClosed);
    all_explained(vcx, "config failed closed");
    let (_host, vcx) = started(cx, DbmanagerFixture::Diagnostics);
    all_explained(vcx, "config problems");
    // An object, then saving.
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    all_explained(vcx, "object open");
    type_into(vcx, "db-edit-pages", "400");
    host.model.update(vcx, DbmanagerModel::save);
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(host.model.read_with(vcx, |m, _| m.saving()));
    all_explained(vcx, "saving");
    // A gone object.
    let (host, vcx) = with_members(cx, 0);
    all_explained(vcx, "list");
    click(vcx, "db-list-row-0");
    idle(vcx, &host);
    host.env.exec("DELETE FROM loan; DELETE FROM member;");
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    assert!(has(vcx, "db-gone-back"));
    all_explained(vcx, "gone");
    // The create-closed sheet.
    let (_host, vcx) = closed_new_place(cx);
    assert!(has(vcx, "db-create-closed-back"));
    all_explained(vcx, "create closed");
    // A failed sheet.
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    host.env
        .exec("DROP TABLE contribution; DROP TABLE loan; DROP TABLE book_genre; DROP TABLE book;");
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    assert!(has(vcx, "db-sheet-failed"));
    all_explained(vcx, "failed sheet");
    // The notice banner, after the first save's backup.
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    click(vcx, "db-save");
    idle(vcx, &host);
    assert!(has(vcx, "db-notice"));
    all_explained(vcx, "notice");
}

#[gpui::test]
fn config_and_database_banners_explain(cx: &mut TestAppContext) {
    // The config changed on disk: a snapshot says so, with no reload.
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    let path = host.env.dir().join("dbmanager.toml");
    let mut config = std::fs::read_to_string(&path).expect("config");
    config.push_str("\n# touched\n");
    std::fs::write(&path, config).expect("config");
    host.model.update(
        vcx,
        crate::tools::dbmanager::model::DbmanagerModel::fetch_snapshot,
    );
    idle(vcx, &host);
    assert!(has(vcx, "db-config-changed-reload"));
    assert_eq!(
        tip(vcx, "db-config-changed-reload").as_deref(),
        Some(text::CONFIG_RELOAD_TOOLTIP)
    );
    all_explained(vcx, "config changed");
    // A database that opened read-only.
    let (host, vcx) = open_with(cx, DbmanagerFixture::Loaded, |inner| {
        Box::new(ReadOnlyDb(inner))
    });
    idle(vcx, &host);
    assert!(has(vcx, "db-banner-read-only"));
    all_explained(vcx, "read-only database");
}

/// A fixture backend that says its database is read-only.
pub(super) struct ReadOnlyDb(pub(super) FixtureDbmanager);

fn read_only(mut s: DbmanagerSnapshot) -> DbmanagerSnapshot {
    s.read_only_reason = Some("the file is read-only".into());
    s
}

impl DbmanagerBackend for ReadOnlyDb {
    fn session(&mut self) -> DbmanagerSnapshot {
        read_only(self.0.session())
    }
    fn open(&mut self, path: &std::path::Path) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.0.open(path).map(read_only)
    }
    fn open_recent(&mut self, index: usize) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.0.open_recent(index).map(read_only)
    }
    fn open_dropped(&mut self, paths: Vec<PathBuf>) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.0.open_dropped(paths).map(read_only)
    }
    fn reload(&mut self) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.0.reload().map(read_only)
    }
    fn reload_config(&mut self) -> DbmanagerSnapshot {
        read_only(self.0.reload_config())
    }
    fn edit_config_target(&mut self) -> Result<(PathBuf, bool), DbmanagerError> {
        self.0.edit_config_target()
    }
    fn close(&mut self) -> DbmanagerSnapshot {
        self.0.close()
    }
    fn list(&mut self, table: &str, query: &ListQuery) -> Result<ObjectPage, DbmanagerError> {
        self.0.list(table, query)
    }
    fn object(&mut self, table: &str, key: &ObjectKey) -> Result<ObjectView, DbmanagerError> {
        self.0.object(table, key)
    }
    fn m2m_options(
        &mut self,
        table: &str,
        key: Option<&ObjectKey>,
        relation: &str,
        query: &M2mQuery,
    ) -> Result<M2mPage, DbmanagerError> {
        self.0.m2m_options(table, key, relation, query)
    }
    fn save(&mut self, request: SaveRequest) -> Result<SaveResult, DbmanagerError> {
        self.0.save(request)
    }
    fn delete_preview(
        &mut self,
        table: &str,
        key: &ObjectKey,
    ) -> Result<DeleteImpact, DbmanagerError> {
        self.0.delete_preview(table, key)
    }
    fn delete(
        &mut self,
        table: &str,
        key: &ObjectKey,
        version: &str,
        token: &str,
        config_hash: &str,
    ) -> Result<DeleteResult, DbmanagerError> {
        self.0.delete(table, key, version, token, config_hash)
    }
}

#[gpui::test]
fn list_states_have_tooltips(cx: &mut TestAppContext) {
    // The list loading (a draw before the read lands), then an empty list.
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    host.model.update(vcx, |m, cx| m.choose_table("member", cx));
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    no_unexplained(vcx, "loading list");
    idle(vcx, &host);
    host.env.exec("DELETE FROM loan; DELETE FROM member;");
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    assert!(has(vcx, "db-list-empty"));
    no_unexplained(vcx, "empty list");
    // No search match, and the list read error.
    let (host, vcx) = with_members(cx, 30);
    all_explained(vcx, "paging");
    type_into(vcx, "db-search", "zzzzzz");
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-clear-search"));
    all_explained(vcx, "no match");
    assert_eq!(
        tip(vcx, "db-clear-search").as_deref(),
        Some(text::CLEAR_SEARCH_TOOLTIP)
    );
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    host.env.exec("ALTER TABLE loan RENAME TO loan_away;");
    host.model.update(vcx, |m, cx| m.choose_table("member", cx));
    idle(vcx, &host);
    host.model
        .update(vcx, |m, cx| m.set_offset("member", 25, cx));
    idle(vcx, &host);
    assert!(has(vcx, "db-list-retry"));
    all_explained(vcx, "list error");
    assert_eq!(
        tip(vcx, "db-list-retry").as_deref(),
        Some(text::LIST_RETRY_TOOLTIP)
    );
}

#[gpui::test]
fn reload_tooltip_and_saving_reason(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    assert_eq!(
        tip(vcx, "db-reload"),
        button_tooltip(
            Some(text::RELOAD_TOOLTIP),
            None,
            Some(&key_hint(text::RELOAD_KEYS))
        )
    );
    let (host2, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    drop(host);
    tall(vcx, &host2);
    type_into(vcx, "db-edit-pages", "400");
    host2.model.update(vcx, DbmanagerModel::save);
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(host2.model.read_with(vcx, |m, _| m.saving()));
    assert_eq!(
        tip_now(vcx, "db-reload"),
        button_tooltip(
            Some(text::RELOAD_TOOLTIP),
            Some(text::REASON_SAVING),
            Some(&key_hint(text::RELOAD_KEYS))
        )
    );
}

#[gpui::test]
fn back_forward_say_why_disabled(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    let d = data(vcx, &host);
    assert!(!d.can_back && !d.can_forward);
    // Nothing to name: the reason stands alone, then the key.
    for (tag, reason, keys) in [
        ("db-back", text::NO_BACK, text::BACK_KEYS),
        ("db-forward", text::NO_FORWARD, text::FORWARD_KEYS),
    ] {
        assert_eq!(
            tip(vcx, tag),
            button_tooltip(None, Some(reason), Some(&key_hint(keys))),
            "{tag}"
        );
    }
    // The crumb names its table once one is open.
    host.model.update(vcx, |m, cx| m.choose_table("author", cx));
    idle(vcx, &host);
    let shown = display(vcx, &host, "author");
    assert_eq!(
        tip(vcx, "db-crumb-table"),
        Some(text::crumb_tooltip(&shown))
    );
}

#[gpui::test]
fn back_tooltip_names_place_and_key(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    host.model.update(vcx, |m, cx| m.choose_table("author", cx));
    idle(vcx, &host);
    host.model.update(vcx, |m, cx| m.choose_table("book", cx));
    idle(vcx, &host);
    let d = data(vcx, &host);
    assert!(d.can_back);
    assert_eq!(
        tip(vcx, "db-back"),
        button_tooltip(
            Some(&text::back_tooltip(&d.back_to)),
            None,
            Some(&key_hint(text::BACK_KEYS))
        )
    );
    assert!(tip(vcx, "db-back").is_some_and(|t| t.contains("Alt+Left")));
}

#[gpui::test]
fn pager_tooltips(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 60);
    assert_eq!(
        tip(vcx, "db-page-prev"),
        button_tooltip(
            Some(text::PREVIOUS_PAGE_TOOLTIP),
            Some(text::FIRST_PAGE),
            None
        )
    );
    let label = |tag: &str| fm_ui::probe::a11y_label(tag);
    assert_eq!(label("db-page-prev").as_deref(), Some(text::PREVIOUS_PAGE));
    assert_eq!(
        tip(vcx, "db-page-next"),
        Some(text::NEXT_PAGE_TOOLTIP.to_owned())
    );
    assert_eq!(label("db-page-next").as_deref(), Some(text::NEXT_PAGE));
    click(vcx, "db-page-next");
    idle(vcx, &host);
    assert_eq!(
        tip(vcx, "db-page-prev"),
        Some(text::PREVIOUS_PAGE_TOOLTIP.to_owned())
    );
    assert_eq!(label("db-page-prev").as_deref(), Some(text::PREVIOUS_PAGE));
    assert_eq!(label("db-page-next").as_deref(), Some(text::NEXT_PAGE));
}

#[gpui::test]
fn new_button_tooltip_and_saving(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    let books = display(vcx, &host, "book");
    let what = text::new_object_tooltip(&books);
    assert_eq!(
        tip(vcx, "db-new"),
        button_tooltip(Some(&what), None, Some(&key_hint(text::NEW_KEYS)))
    );
    type_into(vcx, "db-edit-pages", "400");
    host.model.update(vcx, DbmanagerModel::save);
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        tip_now(vcx, "db-new"),
        button_tooltip(
            Some(&what),
            Some(text::REASON_SAVING),
            Some(&key_hint(text::NEW_KEYS))
        )
    );
}

#[gpui::test]
fn banner_actions_explain(cx: &mut TestAppContext) {
    // Schema changed: Reload.
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    host.env.exec("CREATE TABLE zz_new (a)");
    click(vcx, "db-save");
    idle(vcx, &host);
    assert!(has(vcx, "db-schema-reload"));
    assert_eq!(
        tip(vcx, "db-schema-reload").as_deref(),
        Some(text::SCHEMA_RELOAD_TOOLTIP)
    );
    all_explained(vcx, "schema changed");
    // Busy: Try again.
    let saves = Arc::new(AtomicUsize::new(0));
    let counted = saves.clone();
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, move |inner| {
        Box::new(Scripted {
            inner,
            busy_once: true,
            saves: counted,
        })
    });
    type_into(vcx, "db-edit-pages", "400");
    click(vcx, "db-save");
    idle(vcx, &host);
    assert!(has(vcx, "db-busy-try-again"));
    assert_eq!(
        tip(vcx, "db-busy-try-again").as_deref(),
        Some(text::BUSY_RETRY_TOOLTIP)
    );
    all_explained(vcx, "busy");
    // Config failed closed, developer mode: Edit config with its key.
    let (_host, vcx) = started(cx, DbmanagerFixture::ConfigFailClosed);
    vcx.update(|_, cx| DevMode::toggle(cx));
    assert_eq!(
        tip(vcx, "db-config-closed-edit"),
        button_tooltip(
            Some(text::EDIT_CONFIG_TOOLTIP),
            None,
            Some(&key_hint(text::EDIT_CONFIG_KEYS))
        )
    );
}

#[gpui::test]
fn disclosures_explain(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Diagnostics);
    assert_eq!(
        tip(vcx, "db-config-problems-toggle"),
        Some(fm_ui::text::disclosure_tooltip(false, text::PROBLEMS_WHAT))
    );
    click(vcx, "db-config-problems-toggle");
    assert_eq!(
        tip(vcx, "db-config-problems-toggle"),
        Some(fm_ui::text::disclosure_tooltip(true, text::PROBLEMS_WHAT))
    );
    // The nav disclosure shows at the two-pane width, with a table chosen.
    let (host2, vcx) = started(cx, DbmanagerFixture::Loaded);
    drop(host);
    resize(vcx, &host2, 1000.0, 800.0);
    host2.model.update(vcx, |m, cx| m.choose_table("book", cx));
    idle(vcx, &host2);
    assert!(has(vcx, "db-nav-disclosure"));
    let open = host2.view.read_with(vcx, |v, _| v.nav_open);
    assert_eq!(
        tip(vcx, "db-nav-disclosure"),
        Some(fm_ui::text::disclosure_tooltip(open, text::TABLES_WHAT))
    );
}

#[gpui::test]
fn table_item_shows_description(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    let description = |t: &str| {
        host.model.read_with(&*vcx, |m, _| {
            m.table_view(t).and_then(|v| v.description.clone())
        })
    };
    let book = description("book").expect("book has a description");
    assert!(description("author").is_none());
    assert_eq!(tip(vcx, "db-table-book"), Some(book.clone()));
    assert_eq!(tip(vcx, "db-table-author"), None);
    type_into(vcx, "db-edit-pages", "400");
    host.model.update(vcx, DbmanagerModel::save);
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(host.model.read_with(vcx, |m, _| m.saving()));
    assert_eq!(
        tip_now(vcx, "db-table-book"),
        button_tooltip(Some(&book), Some(text::REASON_SAVING), None)
    );
    assert_eq!(
        tip_now(vcx, "db-table-author").as_deref(),
        Some(text::REASON_SAVING)
    );
}
