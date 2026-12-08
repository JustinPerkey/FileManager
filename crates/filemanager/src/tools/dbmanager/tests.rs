//! The Database Manager model's tests: restoring, history, lists, one object
//! with its "referenced by" and many-to-many pages, opening, dropping, the
//! copy and the fixtures. Model tests run against a [`FixtureEnv`] (a real
//! core over a database in a temp dir) and [`FakePlatform`].

use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use fm_dbmanager::config::{ConfigDiagnostic, DiagnosticSeverity, TableMode};
use fm_dbmanager::session::ObjectKey;
use fm_dbmanager::tool::{DbmanagerError, DbmanagerErrorKind, DbmanagerSnapshot};
use gpui::{AppContext as _, Context, Entity, TestAppContext};

use super::backend::DbmanagerBackend;
use super::fixtures::{DbmanagerFixture, FixtureDbmanager, FixtureEnv};
use super::model::{
    ConfigReloadKind, DbmanagerModel, FocusHint, LinkCounts, LinkGroup, ObjectLoad, PickerState,
    Place, ViewError, MAX_HISTORY, PAGE_SIZE,
};
use super::text;
use super::Hooks;
use crate::app::drop::DropTarget;
use crate::app::text::PICK_FAILED;
use crate::tools::ToolHooks as _;
use fm_ui::platform::fake::{FakePlatform, PlatformCall};
use fm_ui::platform::{self, PickError, PickKind};

// ---- helpers ----

fn start_boxed(
    cx: &mut TestAppContext,
    backend: Box<dyn DbmanagerBackend>,
) -> (Entity<DbmanagerModel>, FakePlatform) {
    cx.executor().allow_parking();
    let fake = FakePlatform::new();
    let installed = fake.clone();
    cx.update(|cx| platform::set_platform(cx, installed));
    let model = cx.new(|cx| DbmanagerModel::new(backend, cx));
    (model, fake)
}

fn start(cx: &mut TestAppContext, env: &FixtureEnv) -> (Entity<DbmanagerModel>, FakePlatform) {
    start_boxed(cx, Box::new(env.backend()))
}

fn read<R>(
    cx: &mut TestAppContext,
    model: &Entity<DbmanagerModel>,
    f: impl FnOnce(&DbmanagerModel) -> R,
) -> R {
    model.read_with(cx, |m, _| f(m))
}

fn act<R>(
    cx: &mut TestAppContext,
    model: &Entity<DbmanagerModel>,
    f: impl FnOnce(&mut DbmanagerModel, &mut Context<DbmanagerModel>) -> R,
) -> R {
    model.update(cx, f)
}

/// Runs everything queued until no request is in flight.
fn idle(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        cx.run_until_parked();
        if read(cx, model, |m| !m.loading() && !m.busy()) {
            cx.run_until_parked();
            return;
        }
        assert!(Instant::now() < deadline, "the model never went idle");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn hint(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) -> Option<FocusHint> {
    act(cx, model, |m, _| m.take_focus_hint())
}

fn loaded() -> FixtureEnv {
    FixtureEnv::new(DbmanagerFixture::Loaded)
}

fn started(cx: &mut TestAppContext) -> (FixtureEnv, Entity<DbmanagerModel>, FakePlatform) {
    let env = loaded();
    let (model, fake) = start(cx, &env);
    idle(cx, &model);
    (env, model, fake)
}

fn rowid(n: i64) -> ObjectKey {
    ObjectKey::Rowid {
        value: n.to_string(),
    }
}

fn table(name: &str) -> Place {
    Place::Table {
        table: name.to_owned(),
    }
}

fn place(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) -> Place {
    read(cx, model, |m| m.place().clone())
}

fn choose(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>, name: &str) {
    act(cx, model, |m, cx| m.choose_table(name, cx));
    idle(cx, model);
}

fn open_object(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>, name: &str, n: i64) {
    act(cx, model, |m, cx| m.open_object(name, rowid(n), cx));
    idle(cx, model);
}

fn snapshot(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) -> DbmanagerSnapshot {
    read(cx, model, |m| m.snapshot().cloned()).expect("a snapshot")
}

fn relation_to(
    cx: &mut TestAppContext,
    model: &Entity<DbmanagerModel>,
    on: &str,
    other: &str,
) -> String {
    read(cx, model, |m| {
        m.table_view(on)
            .and_then(|t| t.referenced_by.iter().find(|r| r.table == other))
            .map(|r| r.relation.clone())
    })
    .unwrap_or_else(|| panic!("{on} is referenced by {other}"))
}

// ---- restoring and history ----

#[gpui::test]
fn restores_and_resets_history_to_first_table(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    let first = read(cx, &model, |m| m.listed_tables()[0].name.clone());
    assert!(snapshot(cx, &model).open);
    assert_eq!(place(cx, &model), table(&first));
    assert!(read(cx, &model, |m| !m.can_back() && !m.can_forward()));
    let page = read(cx, &model, |m| {
        m.list_state(&first).and_then(|l| l.page.clone())
    });
    assert!(page.is_some_and(|p| p.total > 0));
    // Opening another database starts the history over.
    choose(cx, &model, "member");
    assert!(read(cx, &model, DbmanagerModel::can_back));
    let path = snapshot(cx, &model).database.unwrap().path;
    act(cx, &model, |m, cx| m.open_path(path, cx));
    idle(cx, &model);
    assert_eq!(place(cx, &model), table(&first));
    assert!(read(cx, &model, |m| !m.can_back()));
}

#[gpui::test]
fn nothing_listed_without_a_database(cx: &mut TestAppContext) {
    let env = FixtureEnv::new(DbmanagerFixture::Empty);
    let (model, _) = start(cx, &env);
    idle(cx, &model);
    assert!(!snapshot(cx, &model).open);
    assert_eq!(place(cx, &model), Place::Tables);
    assert!(read(cx, &model, |m| m.listed_tables().is_empty()));
    assert!(read(cx, &model, |m| m.object().is_none()));
}

#[gpui::test]
fn listed_tables_carry_description(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    let mut d = |name: &'static str| {
        read(cx, &model, move |m| {
            m.listed_tables()
                .iter()
                .find(|t| t.name == name)
                .unwrap_or_else(|| panic!("{name} not listed"))
                .description
                .clone()
        })
    };
    assert_eq!(
        d("book").as_deref(),
        Some("Every title the press publishes, in print or not")
    );
    assert_eq!(d("author"), None);
}

#[gpui::test]
fn listed_tables_leave_out_pickable_and_hidden(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    let names: Vec<_> = read(cx, &model, |m| {
        m.listed_tables().iter().map(|t| t.name.clone()).collect()
    });
    assert!(names.contains(&"author".to_owned()));
    assert!(!names.contains(&"publisher".to_owned()), "pickable");
    assert!(!names.contains(&"audit_log".to_owned()), "hidden");
    assert!(
        names.contains(&"contribution".to_owned()),
        "junction with data"
    );
    assert!(!names.contains(&"book_genre".to_owned()), "pure junction");
    assert!(read(cx, &model, |m| m.table_view("publisher").is_some()));
}

#[gpui::test]
fn junction_reason_names_its_sides(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    assert_eq!(
        read(cx, &model, |m| m.table_read_only_reason("contribution")).as_deref(),
        Some("Links between book and Authors. Change them under Contributors in book, or under Contributions in Authors.")
    );
    assert_eq!(
        text::junction_read_only("a", "b", "X", "Y"),
        "Links between a and b. Change them under X in a, or under Y in b."
    );
}

#[gpui::test]
fn junction_object_opens_read_only_and_follows(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    choose(cx, &model, "contribution");
    let key = read(cx, &model, |m| {
        m.list_state("contribution")
            .and_then(|l| l.page.as_ref())
            .map(|p| p.items[0].key.clone())
    })
    .expect("a list page");
    act(cx, &model, |m, cx| m.open_object("contribution", key, cx));
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.draft().is_none()), "no draft");
    act(cx, &model, |m, cx| m.follow("book_id", cx));
    idle(cx, &model);
    let Place::Object { table, key, .. } = place(cx, &model) else {
        panic!("following opens the book");
    };
    assert_eq!(table, "book");
    assert_eq!(key, rowid(1));
}

#[gpui::test]
fn junction_list_shows_side_labels_and_searches(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    choose(cx, &model, "contribution");
    let labels = |cx: &mut TestAppContext| -> Vec<String> {
        read(cx, &model, |m| {
            m.list_state("contribution")
                .and_then(|l| l.page.as_ref())
                .map_or_default(|p| p.items.iter().map(|i| i.label.clone()).collect())
        })
    };
    assert_eq!(
        labels(cx),
        [
            "The Quiet Harbour \u{b7} Okafor, Tomas",
            "Salt and Iron \u{b7} Castellan, Mira",
            "Maps of Nowhere \u{b7} Lindqvist, Ada",
        ]
    );
    act(cx, &model, |m, cx| {
        m.set_search("contribution", "okafor", cx);
    });
    idle(cx, &model);
    assert_eq!(labels(cx), ["The Quiet Harbour \u{b7} Okafor, Tomas"]);
    let key = read(cx, &model, |m| {
        m.list_state("contribution")
            .and_then(|l| l.page.as_ref())
            .map(|p| p.items[0].key.clone())
    })
    .expect("a list page");
    act(cx, &model, |m, cx| m.open_object("contribution", key, cx));
    idle(cx, &model);
    let title = read(cx, &model, |m| match m.object() {
        Some(ObjectLoad::Loaded(o)) => Some(o.label.clone()),
        _ => None,
    });
    assert_eq!(
        title.as_deref(),
        Some("The Quiet Harbour \u{b7} Okafor, Tomas")
    );
}

#[gpui::test]
fn history_push_back_forward_truncate(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    let first = place(cx, &model);
    choose(cx, &model, "book");
    open_object(cx, &model, "book", 2);
    assert!(matches!(place(cx, &model), Place::Object { .. }));
    assert_eq!(
        read(cx, &model, |m| m.history().len()),
        3,
        "first table, book, object"
    );

    act(cx, &model, DbmanagerModel::back);
    idle(cx, &model);
    assert_eq!(place(cx, &model), table("book"));
    assert!(read(cx, &model, |m| m.can_back() && m.can_forward()));
    act(cx, &model, DbmanagerModel::forward);
    idle(cx, &model);
    assert!(matches!(place(cx, &model), Place::Object { .. }));
    assert!(read(cx, &model, |m| !m.can_forward()));

    // Pushing from the middle drops the forward entries.
    act(cx, &model, DbmanagerModel::back);
    act(cx, &model, DbmanagerModel::back);
    idle(cx, &model);
    assert_eq!(place(cx, &model), first);
    choose(cx, &model, "member");
    assert_eq!(read(cx, &model, |m| m.history().len()), 2);
    assert!(read(cx, &model, |m| !m.can_forward()));
    // The same place is not pushed twice.
    choose(cx, &model, "member");
    assert_eq!(read(cx, &model, |m| m.history().len()), 2);
    // A table that is not in the database is ignored.
    choose(cx, &model, "no_such_table");
    assert_eq!(place(cx, &model), table("member"));
}

#[gpui::test]
fn history_capped_at_50(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    for i in 0..60 {
        let name = if i % 2 == 0 { "book" } else { "member" };
        act(cx, &model, |m, cx| m.choose_table(name, cx));
    }
    idle(cx, &model);
    assert_eq!(MAX_HISTORY, 50);
    assert_eq!(read(cx, &model, |m| m.history().len()), MAX_HISTORY);
    let mut steps = 0;
    while read(cx, &model, DbmanagerModel::can_back) {
        act(cx, &model, DbmanagerModel::back);
        steps += 1;
    }
    idle(cx, &model);
    assert_eq!(steps, MAX_HISTORY - 1);
    // The newest entry is still the last pushed.
    while read(cx, &model, DbmanagerModel::can_forward) {
        act(cx, &model, DbmanagerModel::forward);
    }
    assert_eq!(place(cx, &model), table("member"));
}

#[gpui::test]
fn deleted_object_entry_shows_gone(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_object(cx, &model, "member", 2);
    assert!(read(cx, &model, |m| matches!(
        m.object(),
        Some(ObjectLoad::Loaded(_))
    )));
    choose(cx, &model, "book");
    env.exec("DELETE FROM loan WHERE member_id = 2; DELETE FROM member WHERE id = 2;");
    let before = read(cx, &model, |m| m.history().to_vec());
    act(cx, &model, DbmanagerModel::back);
    idle(cx, &model);
    assert!(matches!(place(cx, &model), Place::Object { .. }));
    assert_eq!(
        read(cx, &model, |m| m.object().cloned()),
        Some(ObjectLoad::Gone)
    );
    assert_eq!(read(cx, &model, |m| m.history().to_vec()), before, "kept");
    assert!(read(cx, &model, |m| m.error().is_none()), "not an error");
}

#[gpui::test]
fn object_label_is_filled_in_when_read(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_object(cx, &model, "member", 1);
    let Place::Object { label, .. } = place(cx, &model) else {
        panic!("an object place");
    };
    assert_eq!(label, "Priya Raman");
    assert_eq!(hint(cx, &model), Some(FocusHint::SheetHeading));
    assert_eq!(hint(cx, &model), None, "once");
}

#[gpui::test]
fn place_changes_raise_focus_hints(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    assert_eq!(hint(cx, &model), None, "restoring takes no focus");
    choose(cx, &model, "book");
    assert_eq!(hint(cx, &model), Some(FocusHint::ListHeading));
    open_object(cx, &model, "book", 1);
    assert_eq!(hint(cx, &model), Some(FocusHint::SheetHeading));
    act(cx, &model, |m, cx| m.open_object("book", rowid(1), cx));
    idle(cx, &model);
    assert_eq!(hint(cx, &model), None, "no new place");
}

// ---- lists ----

#[gpui::test]
fn list_state_kept_per_table(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    choose(cx, &model, "author");
    act(cx, &model, |m, cx| m.set_search("author", "Tomas", cx));
    idle(cx, &model);
    let author = read(cx, &model, |m| m.list_state("author").cloned()).unwrap();
    assert_eq!(author.search, "Tomas");
    assert_eq!(author.page.as_ref().map(|p| p.total), Some(1));

    choose(cx, &model, "book");
    act(cx, &model, |m, cx| m.set_offset("book", 2, cx));
    idle(cx, &model);
    let book = read(cx, &model, |m| m.list_state("book").cloned()).unwrap();
    assert_eq!((book.search.as_str(), book.offset), ("", 2));
    assert_eq!(book.page.as_ref().map(|p| p.items.len()), Some(3));

    // Returning shows each as left.
    choose(cx, &model, "author");
    let again = read(cx, &model, |m| m.list_state("author").cloned()).unwrap();
    assert_eq!(again.search, "Tomas");
    assert_eq!(again.page.as_ref().map(|p| p.total), Some(1));
    // A new search starts at the first page; clearing it lists everything.
    act(cx, &model, |m, cx| m.set_search("book", "", cx));
    idle(cx, &model);
    assert_eq!(
        read(cx, &model, |m| m.list_state("book").map(|l| l.offset)),
        Some(0)
    );
    act(cx, &model, |m, cx| m.set_search("author", "", cx));
    idle(cx, &model);
    assert_eq!(
        read(cx, &model, |m| m
            .list_state("author")
            .and_then(|l| l.page.as_ref().map(|p| p.total))),
        Some(3)
    );
}

#[gpui::test]
fn only_newest_list_request_applies(cx: &mut TestAppContext) {
    let env = loaded();
    let handle = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    let (model, _) = start(cx, &env);
    handle.open();
    idle(cx, &model);
    handle.close();
    choose_without_waiting(cx, &model, "book");
    // Two searches queue behind the list read of the table choice.
    act(cx, &model, |m, cx| m.set_search("book", "Quiet", cx));
    act(cx, &model, |m, cx| m.set_search("book", "Salt", cx));
    cx.run_until_parked();
    // The choice's read and the first search answer; neither is the newest
    // request, so neither shows.
    handle.release_one();
    handle.release_one();
    cx.run_until_parked();
    let shown = read(cx, &model, |m| m.list_state("book").cloned()).unwrap();
    assert!(shown.page.is_none(), "stale answers are discarded");
    assert!(shown.loading);
    handle.release_one();
    cx.run_until_parked();
    let shown = read(cx, &model, |m| m.list_state("book").cloned()).unwrap();
    assert!(!shown.loading);
    let labels: Vec<_> = shown
        .page
        .unwrap()
        .items
        .into_iter()
        .map(|i| i.label)
        .collect();
    assert_eq!(labels, ["Salt and Iron"]);
}

fn choose_without_waiting(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>, name: &str) {
    act(cx, model, |m, cx| m.choose_table(name, cx));
}

// ---- referenced by and many-to-many ----

#[gpui::test]
fn referenced_by_closed_until_opened_and_pages(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    // Ada has 2 books; give her 30 more, and add an author nobody refers to.
    let mut sql = String::new();
    for i in 0..30 {
        write!(
            sql,
            "INSERT INTO book (title, isbn, author_id) VALUES ('Extra {i:02}', '978100000{i:04}', 1);"
        )
        .unwrap();
    }
    sql.push_str("INSERT INTO author (id, first_name, last_name) VALUES (9, 'No', 'Books');");
    env.exec(&sql);
    open_object(cx, &model, "author", 1);
    let relation = relation_to(cx, &model, "author", "book");

    assert!(
        read(cx, &model, |m| m.referenced_by(&relation).is_none()),
        "closed"
    );
    act(cx, &model, |m, cx| m.open_referenced_by(&relation, cx));
    idle(cx, &model);
    let list = read(cx, &model, |m| m.referenced_by(&relation).cloned()).unwrap();
    assert!(list.open && !list.loading);
    assert_eq!(list.total, 32);
    assert_eq!(list.items.len(), PAGE_SIZE as usize);

    act(cx, &model, |m, cx| m.show_more_referenced_by(&relation, cx));
    idle(cx, &model);
    let list = read(cx, &model, |m| m.referenced_by(&relation).cloned()).unwrap();
    assert_eq!(list.items.len(), 32);
    let mut keys: Vec<_> = list.items.iter().map(|i| i.key.clone()).collect();
    keys.dedup();
    assert_eq!(keys.len(), 32, "no row twice");
    act(cx, &model, |m, cx| m.show_more_referenced_by(&relation, cx));
    idle(cx, &model);
    assert_eq!(
        read(cx, &model, |m| m
            .referenced_by(&relation)
            .map(|l| l.items.len())),
        Some(32),
        "nothing more to show"
    );

    // A count of 0 is not openable.
    open_object(cx, &model, "author", 9);
    act(cx, &model, |m, cx| m.open_referenced_by(&relation, cx));
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.referenced_by(&relation).is_none()));
    // Entries do not outlive their object.
    act(cx, &model, DbmanagerModel::back);
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.referenced_by(&relation).is_none()));
}

#[gpui::test]
fn m2m_linked_only_defaults_by_relation_mode(cx: &mut TestAppContext) {
    let env = loaded();
    std::fs::write(
        &env.config,
        "version = 1\n[tables.genre]\nmode = \"read-only\"\n",
    )
    .unwrap();
    let (model, _) = start(cx, &env);
    idle(cx, &model);

    open_object(cx, &model, "book", 2);
    let relation = read(cx, &model, |m| {
        m.table_view("book").unwrap().many_to_many[0]
            .relation
            .clone()
    });
    let editable = read(cx, &model, |m| m.m2m(&relation).cloned()).unwrap();
    assert!(
        !editable.linked_only,
        "editable relations list every option"
    );
    let page = editable.page.unwrap();
    assert_eq!(page.total, 4);
    assert_eq!(page.linked_total, 2);

    let genre_key = ObjectKey::Primary {
        values: vec![fm_dbmanager::value::DbValue::Text("fiction".into())],
    };
    act(cx, &model, |m, cx| m.open_object("genre", genre_key, cx));
    idle(cx, &model);
    let relation = read(cx, &model, |m| {
        m.table_view("genre").unwrap().many_to_many[0]
            .relation
            .clone()
    });
    let read_only = read(cx, &model, |m| m.m2m(&relation).cloned()).unwrap();
    assert!(
        read_only.linked_only,
        "read-only relations list linked only"
    );
    assert_eq!(read_only.page.unwrap().total, 2);

    // Changing the query reads the page it names.
    act(cx, &model, |m, cx| {
        m.set_m2m_query(&relation, "", false, 0, cx);
    });
    idle(cx, &model);
    let all = read(cx, &model, |m| m.m2m(&relation).cloned()).unwrap();
    assert!(!all.linked_only);
    assert_eq!(all.page.unwrap().total, 5);
    act(cx, &model, |m, cx| {
        m.set_m2m_query(&relation, "Quiet", false, 0, cx);
    });
    idle(cx, &model);
    assert_eq!(
        read(cx, &model, |m| m
            .m2m(&relation)
            .and_then(|s| s.page.as_ref().map(|p| p.total))),
        Some(1)
    );
}

// ---- pickable ----

#[gpui::test]
fn pickable_target_opens_read_only(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    assert_eq!(
        read(cx, &model, |m| m.table_view("publisher").map(|t| t.mode)),
        Some(TableMode::Pickable)
    );
    open_object(cx, &model, "book", 1);
    act(cx, &model, |m, cx| m.follow("publisher_id", cx));
    idle(cx, &model);
    let Place::Object { table, label, .. } = place(cx, &model) else {
        panic!("following opens the publisher");
    };
    assert_eq!(
        (table.as_str(), label.as_str()),
        ("publisher", "Northwind Press")
    );
    assert!(read(cx, &model, |m| matches!(
        m.object(),
        Some(ObjectLoad::Loaded(_))
    )));
    assert_eq!(
        read(cx, &model, |m| m.table_read_only_reason("publisher")),
        Some(text::TABLE_PICKABLE.to_owned())
    );
    assert_eq!(
        read(cx, &model, |m| m.table_read_only_reason("author")),
        None
    );
    // A field that is not a reference follows nowhere.
    act(cx, &model, DbmanagerModel::back);
    idle(cx, &model);
    let before = read(cx, &model, |m| m.history().len());
    act(cx, &model, |m, cx| m.follow("title", cx));
    act(cx, &model, |m, cx| m.follow("nope", cx));
    assert_eq!(read(cx, &model, |m| m.history().len()), before);
}

// ---- drops ----

fn second_database(env: &FixtureEnv) -> PathBuf {
    let path = env.dir().join("second.db");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE note (id INTEGER PRIMARY KEY, body TEXT NOT NULL);")
        .unwrap();
    path
}

fn hooks(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) -> Hooks {
    let _ = cx;
    Hooks {
        model: model.clone(),
    }
}

#[gpui::test]
fn drop_opens_single_database(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    let hooks = hooks(cx, &model);
    let target = cx.update(|cx| hooks.drop_target(cx));
    assert_eq!(
        target,
        DropTarget::Enabled {
            label: text::DROP_LABEL.into()
        }
    );
    let second = second_database(&env);
    let dropped = second.clone();
    let (window, vcx) = cx.add_window_view(|_, _| gpui::Empty);
    let _ = window;
    vcx.update(|window, cx| hooks.dropped(vec![dropped], window, cx));
    idle(cx, &model);
    assert_eq!(snapshot(cx, &model).database.unwrap().path, second);
    assert_eq!(place(cx, &model), table("note"));
    assert_eq!(snapshot(cx, &model).recent.len(), 2);
}

#[gpui::test]
fn dropped_toml_is_banner(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    let before = snapshot(cx, &model);
    let config = env.config.clone();
    act(cx, &model, |m, cx| m.dropped(vec![config], cx));
    idle(cx, &model);
    let error = read(cx, &model, |m| m.error().cloned()).expect("a banner");
    let ViewError::Dbmanager { error: e, .. } = &error else {
        panic!("a core error: {error:?}");
    };
    assert_eq!(e.kind, DbmanagerErrorKind::ConfigNotDroppable);
    assert!(
        error
            .copy()
            .contains(before.config.display.as_deref().unwrap()),
        "names the config's location: {}",
        error.copy()
    );
    assert_eq!(snapshot(cx, &model), before, "the database stays open");
    assert_eq!(hint(cx, &model), Some(FocusHint::ErrorBanner));

    let generation = read(cx, &model, DbmanagerModel::error_generation);
    let (a, b) = (env.db.clone(), second_database(&env));
    act(cx, &model, |m, cx| m.dropped(vec![a, b], cx));
    idle(cx, &model);
    let kind = read(cx, &model, |m| match m.error() {
        Some(ViewError::Dbmanager { error, .. }) => Some(error.kind),
        _ => None,
    });
    assert_eq!(kind, Some(DbmanagerErrorKind::DropAmbiguous));
    assert!(read(cx, &model, DbmanagerModel::error_generation) > generation);
    act(cx, &model, DbmanagerModel::dismiss_error);
    assert!(read(cx, &model, |m| m.error().is_none()));
}

// ---- activation ----

#[gpui::test]
fn activated_keeps_place_and_history(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    choose(cx, &model, "book");
    open_object(cx, &model, "book", 2);
    let (history, here) = read(cx, &model, |m| (m.history().to_vec(), m.place().clone()));
    let config = env.config.clone();
    act(cx, &model, |m, cx| m.dropped(vec![config], cx));
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.error().is_some()
        && m.announcement().is_none()));
    act(cx, &model, DbmanagerModel::reload);
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.announcement().is_some()));

    act(cx, &model, DbmanagerModel::activated);
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.error().is_none()
        && m.announcement().is_none()));
    assert_eq!(read(cx, &model, |m| m.history().to_vec()), history);
    assert_eq!(place(cx, &model), here);
    assert!(read(cx, &model, |m| matches!(
        m.object(),
        Some(ObjectLoad::Loaded(_))
    )));
}

#[gpui::test]
fn reload_keeps_the_place_and_picks_up_the_config(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    choose(cx, &model, "author");
    assert!(read(cx, &model, |m| m.table_read_only_reason("author")).is_none());
    std::fs::write(
        &env.config,
        "version = 1\n[defaults]\ntable_mode = \"read-only\"\n",
    )
    .unwrap();
    assert!(
        snapshot(cx, &model).config_changed || {
            act(cx, &model, DbmanagerModel::activated);
            idle(cx, &model);
            snapshot(cx, &model).config_changed
        }
    );
    act(cx, &model, DbmanagerModel::reload);
    idle(cx, &model);
    assert_eq!(place(cx, &model), table("author"));
    assert!(read(cx, &model, |m| m.table_read_only_reason("author")).is_some());
    assert!(!snapshot(cx, &model).config_changed);
}

#[gpui::test]
fn close_database_goes_to_the_table_list(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    act(cx, &model, DbmanagerModel::close_database);
    idle(cx, &model);
    assert!(!snapshot(cx, &model).open);
    assert_eq!(place(cx, &model), Place::Tables);
    assert_eq!(
        read(cx, &model, |m| m.announcement().map(str::to_owned)),
        Some(text::CLOSED_SENTENCE.to_owned())
    );
}

#[gpui::test]
fn recent_databases_open_by_position(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    let second = second_database(&env);
    act(cx, &model, |m, cx| m.open_path(second.clone(), cx));
    idle(cx, &model);
    assert_eq!(snapshot(cx, &model).recent.len(), 2);
    act(cx, &model, |m, cx| m.open_recent(1, cx));
    idle(cx, &model);
    assert_eq!(snapshot(cx, &model).database.unwrap().path, env.db);
    // A position that is not in the list is a banner, not a panic.
    act(cx, &model, |m, cx| m.open_recent(7, cx));
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.error().is_some()));
    assert_eq!(snapshot(cx, &model).database.unwrap().path, env.db);
}

#[gpui::test]
fn superseded_open_keeps_the_backend_state(cx: &mut TestAppContext) {
    let env = FixtureEnv::new(DbmanagerFixture::Empty);
    let handle = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    let (model, _) = start(cx, &env);
    // The snapshot fetch of `new` is queued first; then A opens (stale), and
    // B (newest) fails. The backend keeps A.
    let missing = env.dir().join("missing.db");
    act(cx, &model, |m, cx| m.open_path(env.db.clone(), cx));
    act(cx, &model, |m, cx| m.open_path(missing, cx));
    handle.open();
    idle(cx, &model);
    let shown = snapshot(cx, &model);
    assert!(shown.open);
    assert_eq!(shown.database.unwrap().path, env.db);
    let first = read(cx, &model, |m| m.listed_tables()[0].name.clone());
    assert_eq!(place(cx, &model), table(&first));
    assert!(read(cx, &model, |m| m
        .list_state(&first)
        .is_some_and(|l| l.page.is_some())));
    assert!(matches!(
        read(cx, &model, |m| m.error().cloned()),
        Some(ViewError::Dbmanager { .. })
    ));
}

#[gpui::test]
fn panicked_command_refetches_snapshot(cx: &mut TestAppContext) {
    let env = FixtureEnv::new(DbmanagerFixture::Empty);
    let handle = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    let (model, _) = start(cx, &env);
    let bad = env.dir().join("panic.db");
    env.panic_on_open_of(&bad);
    act(cx, &model, |m, cx| m.open_path(env.db.clone(), cx));
    act(cx, &model, |m, cx| m.open_path(bad, cx));
    handle.open();
    idle(cx, &model);
    let shown = snapshot(cx, &model);
    assert!(shown.open);
    assert_eq!(shown.database.unwrap().path, env.db);
    assert!(matches!(
        read(cx, &model, |m| m.error().cloned()),
        Some(ViewError::Unexpected { .. })
    ));
}

// ---- the open dialog ----

#[gpui::test]
fn open_passes_database_filters(cx: &mut TestAppContext) {
    let (env, model, fake) = started(cx);
    act(cx, &model, DbmanagerModel::open);
    idle(cx, &model);
    let calls = fake.calls();
    let [PlatformCall::Pick(spec)] = calls.as_slice() else {
        panic!("one dialog: {calls:?}");
    };
    assert_eq!(spec.kind, PickKind::File);
    let filters: Vec<_> = spec
        .filters
        .iter()
        .map(|f| (f.name.as_str(), f.patterns.clone()))
        .collect();
    assert_eq!(
        filters,
        [
            (
                "SQLite database",
                vec![
                    "*.db".to_owned(),
                    "*.sqlite".into(),
                    "*.sqlite3".into(),
                    "*.db3".into()
                ]
            ),
            ("All files", vec!["*.*".to_owned()]),
        ]
    );
    assert_eq!(spec.start_dir.as_deref(), Some(env.db.parent().unwrap()));
    assert!(
        read(cx, &model, |m| m.error().is_none()),
        "a cancel changes nothing"
    );

    // A pick opens it.
    let second = second_database(&env);
    fake.answer_pick(Ok(Some(second.clone())));
    act(cx, &model, DbmanagerModel::open);
    idle(cx, &model);
    assert_eq!(snapshot(cx, &model).database.unwrap().path, second);
}

#[gpui::test]
fn open_dialog_error_shows_dialog_failure_copy(cx: &mut TestAppContext) {
    let (_env, model, fake) = started(cx);
    fake.answer_pick(Err(PickError::Failed {
        detail: "no shell".into(),
    }));
    act(cx, &model, DbmanagerModel::open);
    idle(cx, &model);
    let error = read(cx, &model, |m| m.error().cloned()).unwrap();
    assert_eq!(error.copy(), PICK_FAILED);
    assert_eq!(error.detail(), "no shell");
}

// ---- loading, failures ----

#[gpui::test]
fn loading_is_observable_with_closed_gate(cx: &mut TestAppContext) {
    let handle = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    let env = loaded();
    let (model, _) = start(cx, &env);
    cx.run_until_parked();
    assert!(read(cx, &model, |m| m.loading() && m.snapshot().is_none()));
    handle.open();
    idle(cx, &model);
    assert!(read(cx, &model, |m| !m.loading() && m.snapshot().is_some()));
}

/// Panics in `list` once.
struct Flaky {
    inner: FixtureDbmanager,
    panic_list: bool,
    /// Fails every list read that asks for a referenced-by entry, while set.
    fail_referencing: Arc<std::sync::atomic::AtomicBool>,
    /// Panics every referenced-by list read, while set.
    panic_referencing: Arc<std::sync::atomic::AtomicBool>,
    /// Counts the referenced-by list reads.
    referencing_calls: Arc<std::sync::atomic::AtomicUsize>,
    /// The offset of each referenced-by list read.
    referencing_offsets: Arc<std::sync::Mutex<Vec<u32>>>,
    /// Fails every `m2m_options` read with `Busy`, while set.
    fail_m2m: Arc<std::sync::atomic::AtomicBool>,
    /// Panics every `m2m_options` read, while set.
    panic_m2m: Arc<std::sync::atomic::AtomicBool>,
}

impl DbmanagerBackend for Flaky {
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
    fn list(
        &mut self,
        table: &str,
        query: &fm_dbmanager::session::ListQuery,
    ) -> Result<fm_dbmanager::session::ObjectPage, DbmanagerError> {
        assert!(!std::mem::take(&mut self.panic_list), "list blew up");
        if query.referencing.is_some() {
            self.referencing_calls
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.referencing_offsets.lock().unwrap().push(query.offset);
            assert!(
                !self
                    .panic_referencing
                    .load(std::sync::atomic::Ordering::SeqCst),
                "referencing blew up"
            );
        }
        if query.referencing.is_some()
            && self
                .fail_referencing
                .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err(DbmanagerError::new(DbmanagerErrorKind::Busy, "locked"));
        }
        self.inner.list(table, query)
    }
    fn object(
        &mut self,
        table: &str,
        key: &ObjectKey,
    ) -> Result<fm_dbmanager::session::ObjectView, DbmanagerError> {
        self.inner.object(table, key)
    }
    fn m2m_options(
        &mut self,
        table: &str,
        key: Option<&ObjectKey>,
        relation: &str,
        query: &fm_dbmanager::session::M2mQuery,
    ) -> Result<fm_dbmanager::session::M2mPage, DbmanagerError> {
        use std::sync::atomic::Ordering::SeqCst;
        assert!(!self.panic_m2m.load(SeqCst), "m2m blew up");
        if self.fail_m2m.load(SeqCst) {
            return Err(DbmanagerError::new(DbmanagerErrorKind::Busy, "locked"));
        }
        self.inner.m2m_options(table, key, relation, query)
    }
    fn save(
        &mut self,
        request: fm_dbmanager::session::SaveRequest,
    ) -> Result<fm_dbmanager::session::SaveResult, DbmanagerError> {
        self.inner.save(request)
    }
    fn delete_preview(
        &mut self,
        table: &str,
        key: &ObjectKey,
    ) -> Result<fm_dbmanager::session::DeleteImpact, DbmanagerError> {
        self.inner.delete_preview(table, key)
    }
    fn delete(
        &mut self,
        table: &str,
        key: &ObjectKey,
        version: &str,
        token: &str,
        config_hash: &str,
    ) -> Result<fm_dbmanager::session::DeleteResult, DbmanagerError> {
        self.inner.delete(table, key, version, token, config_hash)
    }
}

#[gpui::test]
fn a_panicking_list_read_is_not_a_banner(cx: &mut TestAppContext) {
    let env = loaded();
    let flaky = Flaky {
        inner: env.backend(),
        panic_list: true,
        fail_referencing: Arc::default(),
        panic_referencing: Arc::default(),
        referencing_calls: Arc::default(),
        referencing_offsets: Arc::default(),
        fail_m2m: Arc::default(),
        panic_m2m: Arc::default(),
    };
    let (model, _) = start_boxed(cx, Box::new(flaky));
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.error().is_none()), "not the banner");
    let unexpected = read(cx, &model, |m| match m.place() {
        Place::Table { table } => m.list_state(table).and_then(|l| l.error.clone()),
        _ => None,
    });
    assert!(
        matches!(unexpected, Some(ViewError::Unexpected { .. })),
        "{unexpected:?}"
    );
    // The worker still serves later calls.
    choose(cx, &model, "member");
    assert!(read(cx, &model, |m| {
        m.list_state("member").is_some_and(|l| l.page.is_some())
    }));
}

#[gpui::test]
fn list_database_error_is_on_the_list_state(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    env.exec("DROP TABLE loan;");
    choose(cx, &model, "book");
    let error = read(cx, &model, |m| {
        m.list_state("book").and_then(|l| l.error.clone())
    });
    let Some(ViewError::Dbmanager {
        error,
        config_location,
    }) = error
    else {
        panic!("no database error on the list: {error:?}");
    };
    assert_eq!(error.kind, DbmanagerErrorKind::SchemaChanged);
    let expected = read(cx, &model, |m| {
        m.snapshot().and_then(|s| s.config.display.clone())
    });
    assert_eq!(config_location, expected);
    assert!(read(cx, &model, |m| m.error().is_none()));
}

#[gpui::test]
fn a_read_error_is_a_banner(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    env.exec("DROP TABLE loan;");
    choose(cx, &model, "book");
    open_object(cx, &model, "book", 1);
    // The schema changed behind the session's back.
    let kind = read(cx, &model, |m| match m.error() {
        Some(ViewError::Dbmanager { error, .. }) => Some(error.kind),
        _ => None,
    });
    assert_eq!(kind, Some(DbmanagerErrorKind::SchemaChanged));
    assert_eq!(
        read(cx, &model, |m| m.object().cloned()),
        Some(ObjectLoad::Failed)
    );
}

#[gpui::test]
fn list_failure_is_on_the_list_state(cx: &mut TestAppContext) {
    let env = loaded();
    let flaky = Flaky {
        inner: env.backend(),
        panic_list: true,
        fail_referencing: Arc::default(),
        panic_referencing: Arc::default(),
        referencing_calls: Arc::default(),
        referencing_offsets: Arc::default(),
        fail_m2m: Arc::default(),
        panic_m2m: Arc::default(),
    };
    let (model, _) = start_boxed(cx, Box::new(flaky));
    idle(cx, &model);
    let (error, banner, gen) = read(cx, &model, |m| {
        let table = match m.place() {
            Place::Table { table } => table.clone(),
            other => panic!("not a table: {other:?}"),
        };
        (
            m.list_state(&table).and_then(|l| l.error.clone()),
            m.error().cloned(),
            m.error_generation(),
        )
    });
    assert!(
        matches!(error, Some(ViewError::Unexpected { .. })),
        "{error:?}"
    );
    assert!(banner.is_none());
    assert_eq!(gen, 0);
    assert_ne!(hint(cx, &model), Some(FocusHint::ErrorBanner));
}

#[gpui::test]
fn list_retry_clears_error(cx: &mut TestAppContext) {
    let env = loaded();
    let flaky = Flaky {
        inner: env.backend(),
        panic_list: true,
        fail_referencing: Arc::default(),
        panic_referencing: Arc::default(),
        referencing_calls: Arc::default(),
        referencing_offsets: Arc::default(),
        fail_m2m: Arc::default(),
        panic_m2m: Arc::default(),
    };
    let (model, _) = start_boxed(cx, Box::new(flaky));
    idle(cx, &model);
    let name = read(cx, &model, |m| match m.place() {
        Place::Table { table } => table.clone(),
        other => panic!("not a table: {other:?}"),
    });
    assert!(read(cx, &model, |m| m
        .list_state(&name)
        .unwrap()
        .error
        .is_some()));
    act(cx, &model, |m, cx| m.set_offset(&name, 0, cx));
    assert!(
        read(cx, &model, |m| m.list_state(&name).unwrap().error.is_none()),
        "cleared when the read starts"
    );
    idle(cx, &model);
    let (error, page) = read(cx, &model, |m| {
        let l = m.list_state(&name).unwrap();
        (l.error.clone(), l.page.is_some())
    });
    assert!(error.is_none());
    assert!(page);
}

#[gpui::test]
fn save_failure_is_not_a_list_error(cx: &mut TestAppContext) {
    let env = loaded();
    let (mut backend, _saves) = Recording::new(&env);
    backend.busy_once = true;
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "330");
    save_and_idle(cx, &model);
    assert_eq!(error_kind(cx, &model), Some(DbmanagerErrorKind::Busy));
    assert!(read(cx, &model, |m| {
        m.list_state("book").is_some_and(|l| l.page.is_some())
            && m.list_state("book").is_some_and(|l| l.error.is_none())
    }));
}

#[gpui::test]
fn back_forward_place_follow_cursor(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    let neighbours = |cx: &mut TestAppContext, model: &Entity<DbmanagerModel>| {
        read(cx, model, |m| {
            (m.back_place().cloned(), m.forward_place().cloned())
        })
    };
    assert_eq!(neighbours(cx, &model), (None, None));
    choose(cx, &model, "author");
    choose(cx, &model, "book");
    choose(cx, &model, "author");
    assert_eq!(
        neighbours(cx, &model),
        (Some(table("book")), None),
        "newest"
    );
    act(cx, &model, DbmanagerModel::back);
    idle(cx, &model);
    assert_eq!(place(cx, &model), table("book"));
    assert_eq!(
        neighbours(cx, &model),
        (Some(table("author")), Some(table("author")))
    );
    act(cx, &model, DbmanagerModel::back);
    idle(cx, &model);
    act(cx, &model, DbmanagerModel::back);
    idle(cx, &model);
    assert_eq!(neighbours(cx, &model).0, None, "oldest");
    assert!(read(cx, &model, |m| m.forward_place().is_some()));
}

#[gpui::test]
fn back_place_agrees_with_can_back(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    choose(cx, &model, "author");
    choose(cx, &model, "book");
    open_object(cx, &model, "book", 1);
    for step in 0..6 {
        let agree = read(cx, &model, |m| {
            m.back_place().is_some() == m.can_back()
                && m.forward_place().is_some() == m.can_forward()
        });
        assert!(agree, "step {step}");
        if step < 3 {
            act(cx, &model, DbmanagerModel::back);
        } else {
            act(cx, &model, DbmanagerModel::forward);
        }
        idle(cx, &model);
    }
}

#[test]
fn copy_nav_strings() {
    assert_eq!(text::TABLES_LABEL, "Tables");
    assert_eq!(text::TABLES_PLACE, "Tables");
    assert_eq!(text::CRUMB_SEPARATOR, "/");
    assert_eq!(
        text::breadcrumb("book", "Dune"),
        format!("book {} Dune", text::CRUMB_SEPARATOR)
    );
}

// ---- the fixtures ----

fn state_of(cx: &mut TestAppContext, fixture: DbmanagerFixture) -> DbmanagerSnapshot {
    let env = FixtureEnv::new(fixture);
    let (model, _) = start(cx, &env);
    idle(cx, &model);
    snapshot(cx, &model)
}

#[gpui::test]
fn fixtures_cover_the_screenshot_states(cx: &mut TestAppContext) {
    use fm_dbmanager::config::ConfigStatus;

    let empty = state_of(cx, DbmanagerFixture::Empty);
    assert!(!empty.open && empty.database.is_none() && empty.recent.is_empty());
    assert_eq!(empty.config.status, ConfigStatus::Loaded);

    let loaded = state_of(cx, DbmanagerFixture::Loaded);
    assert!(loaded.open && loaded.state_warning.is_none());
    let shown = loaded.database.unwrap().display;
    assert!(
        shown.contains("fixture") || shown.contains("Fixture"),
        "{shown}"
    );
    assert!(shown.ends_with("library.db"));

    let missing = state_of(cx, DbmanagerFixture::ConfigMissing);
    assert!(missing.open);
    assert_eq!(missing.config.status, ConfigStatus::Missing);
    assert_eq!(
        text::config_notice(&missing).as_deref(),
        Some(text::CONFIG_MISSING)
    );

    let closed = state_of(cx, DbmanagerFixture::ConfigFailClosed);
    assert!(closed.open);
    let reason = closed.config_fail_closed.clone().expect("a reason");
    assert!(text::config_notice(&closed)
        .unwrap()
        .contains(reason.trim_end_matches('.')));
    assert!(closed.tables.iter().all(|t| !t.can_create));

    let recent_state = |cx: &mut TestAppContext| {
        let backend = FixtureDbmanager::from_fixture(DbmanagerFixture::EmptyRecent);
        let (model, _) = start_boxed(cx, Box::new(backend));
        idle(cx, &model);
        model
    };
    let model = recent_state(cx);
    let recent = snapshot(cx, &model);
    assert!(!recent.open && recent.database.is_none() && recent.state_warning.is_none());
    assert_eq!(recent.config.status, ConfigStatus::Loaded);
    assert_eq!(recent.recent.len(), 2);
    assert!(recent.recent[0].ends_with("library.db"));
    assert!(recent.recent[1].ends_with("archive.db"));
    assert!(recent
        .recent
        .iter()
        .all(|e| { e.contains("fixture") || e.contains("Fixture") }));
    let model = recent_state(cx);
    act(cx, &model, |m, cx| m.open_recent(1, cx));
    idle(cx, &model);
    let archive = snapshot(cx, &model);
    assert!(archive.open);
    assert!(archive.database.unwrap().display.ends_with("archive.db"));

    let warned = state_of(cx, DbmanagerFixture::StateWarning);
    assert!(!warned.open);
    assert!(warned.state_warning.is_some());
    assert_eq!(warned.recent.len(), 1, "the entry stays");
}

#[gpui::test]
fn fixture_dir_is_removed_with_the_backend(cx: &mut TestAppContext) {
    let env = loaded();
    let dir = env.dir().to_path_buf();
    let (model, _) = start(cx, &env);
    idle(cx, &model);
    drop(env);
    assert!(dir.exists(), "the model's backend keeps it alive");
    cx.update(|_| drop(model));
    cx.run_until_parked();
    // The worker owns the backend; give it a moment to stop.
    let deadline = Instant::now() + Duration::from_secs(5);
    while dir.exists() && Instant::now() < deadline {
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!dir.exists(), "removed at the end");
}

// ---- the copy ----

#[test]
fn every_error_kind_has_a_sentence() {
    for kind in DbmanagerErrorKind::ALL {
        let e = DbmanagerError::new(kind, "detail");
        let copy = text::error_message(&e, Some("C:\\cfg\\dbmanager.toml"));
        assert!(copy.ends_with('.'), "{kind:?}: {copy}");
        assert!(copy.len() > 10, "{kind:?}");
        assert_ne!(copy, "detail");
    }
    let e = DbmanagerError::new(DbmanagerErrorKind::ConfigNotDroppable, "x");
    assert!(text::error_message(&e, Some("C:\\cfg\\dbmanager.toml"))
        .contains("C:\\cfg\\dbmanager.toml"));
    for kind in [
        DbmanagerErrorKind::ValidationFailed,
        DbmanagerErrorKind::Conflict,
        DbmanagerErrorKind::NotEditable,
        DbmanagerErrorKind::DatabaseReadOnly,
        DbmanagerErrorKind::BackupFailed,
        DbmanagerErrorKind::ConstraintFailed,
        DbmanagerErrorKind::ConfigChangedOnDisk,
    ] {
        let copy = text::error_message(&DbmanagerError::new(kind, "d"), None);
        assert!(copy.contains("Nothing was changed"), "{kind:?}: {copy}");
    }
}

#[test]
fn file_names_and_sentences() {
    assert_eq!(text::file_name("C:\\data\\library.db"), "library.db");
    assert_eq!(text::file_name("/a/b.db"), "b.db");
    assert_eq!(text::opened_sentence("C:\\x\\a.db"), "Opened a.db.");
    assert_eq!(
        text::database_read_only("the file is read-only"),
        "This database is read-only: the file is read-only."
    );
    assert_eq!(
        text::config_fail_closed("the config could not be read: gone."),
        "Everything is read-only: the config could not be read: gone."
    );
}

// ---- editing: helpers ----

use std::sync::{Arc, Mutex};

use fm_dbmanager::rules::FieldIssueCode;
use fm_dbmanager::session::{FieldInput, SaveRequest, SaveResult};
use fm_dbmanager::value::DbValue;

use super::draft::{EditorInput, Input};
use super::model::{Nav, Notice};

/// Forwards to a fixture backend, records every save request, and can answer
/// the first save `Busy`.
struct Recording {
    inner: FixtureDbmanager,
    saves: Arc<Mutex<Vec<SaveRequest>>>,
    busy_once: bool,
    /// Every delete call as (version, token, config hash).
    deletes: super::tests::DeleteLog,
    /// Answers the next delete with this error instead of running it.
    delete_error_once: Option<DbmanagerError>,
    /// Panics the next config reload, while set.
    panic_reload_config: bool,
}

impl Recording {
    fn new(env: &FixtureEnv) -> (Self, Arc<Mutex<Vec<SaveRequest>>>) {
        let saves = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                inner: env.backend(),
                saves: saves.clone(),
                busy_once: false,
                deletes: Arc::new(Mutex::new(Vec::new())),
                delete_error_once: None,
                panic_reload_config: false,
            },
            saves,
        )
    }
}

impl DbmanagerBackend for Recording {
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
        assert!(!self.panic_reload_config, "reload blew up");
        self.inner.reload_config()
    }
    fn edit_config_target(&mut self) -> Result<(PathBuf, bool), DbmanagerError> {
        self.inner.edit_config_target()
    }
    fn close(&mut self) -> DbmanagerSnapshot {
        self.inner.close()
    }
    fn list(
        &mut self,
        table: &str,
        query: &fm_dbmanager::session::ListQuery,
    ) -> Result<fm_dbmanager::session::ObjectPage, DbmanagerError> {
        self.inner.list(table, query)
    }
    fn object(
        &mut self,
        table: &str,
        key: &ObjectKey,
    ) -> Result<fm_dbmanager::session::ObjectView, DbmanagerError> {
        self.inner.object(table, key)
    }
    fn m2m_options(
        &mut self,
        table: &str,
        key: Option<&ObjectKey>,
        relation: &str,
        query: &fm_dbmanager::session::M2mQuery,
    ) -> Result<fm_dbmanager::session::M2mPage, DbmanagerError> {
        self.inner.m2m_options(table, key, relation, query)
    }
    fn save(&mut self, request: SaveRequest) -> Result<SaveResult, DbmanagerError> {
        self.saves.lock().unwrap().push(request.clone());
        if std::mem::take(&mut self.busy_once) {
            return Err(DbmanagerError::new(DbmanagerErrorKind::Busy, "locked"));
        }
        self.inner.save(request)
    }
    fn delete_preview(
        &mut self,
        table: &str,
        key: &ObjectKey,
    ) -> Result<fm_dbmanager::session::DeleteImpact, DbmanagerError> {
        self.inner.delete_preview(table, key)
    }
    fn delete(
        &mut self,
        table: &str,
        key: &ObjectKey,
        version: &str,
        token: &str,
        config_hash: &str,
    ) -> Result<fm_dbmanager::session::DeleteResult, DbmanagerError> {
        self.deletes.lock().unwrap().push((
            version.to_owned(),
            token.to_owned(),
            config_hash.to_owned(),
        ));
        if let Some(e) = self.delete_error_once.take() {
            return Err(e);
        }
        self.inner.delete(table, key, version, token, config_hash)
    }
}

type Attempt = Box<dyn Fn(&mut DbmanagerModel, &mut Context<DbmanagerModel>)>;

/// The book list and book `n` open, on a started model.
fn open_book(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>, n: i64) {
    choose(cx, model, "book");
    open_object(cx, model, "book", n);
}

fn type_in(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>, field: &str, text: &str) {
    act(cx, model, |m, cx| {
        m.edit(field, EditorInput::Text(text.to_owned()), cx);
    });
}

fn save_and_idle(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) {
    act(cx, model, DbmanagerModel::save);
    idle(cx, model);
}

fn stored(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>, column: &str) -> DbValue {
    read(cx, model, |m| match m.object() {
        Some(ObjectLoad::Loaded(view)) => view
            .fields
            .iter()
            .find(|f| f.column == column)
            .map(|f| f.value.clone())
            .expect("the field"),
        other => panic!("no loaded object: {other:?}"),
    })
}

fn dirty(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) -> bool {
    read(cx, model, DbmanagerModel::dirty)
}

fn error_kind(
    cx: &mut TestAppContext,
    model: &Entity<DbmanagerModel>,
) -> Option<DbmanagerErrorKind> {
    read(cx, model, |m| match m.error() {
        Some(ViewError::Dbmanager { error, .. }) => Some(error.kind),
        _ => None,
    })
}

fn issue_codes(
    cx: &mut TestAppContext,
    model: &Entity<DbmanagerModel>,
    field: &str,
) -> Vec<FieldIssueCode> {
    read(cx, model, |m| {
        m.draft()
            .map_or_default(|d| d.issues(field).iter().map(|i| i.code).collect())
    })
}

/// A new book with the required fields filled in (author picked).
fn fill_new_book(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>, isbn: &str) {
    act(cx, model, |m, cx| m.new_object("book", cx));
    idle(cx, model);
    type_in(cx, model, "title", "Created Book");
    type_in(cx, model, "isbn", isbn);
    act(cx, model, |m, cx| m.open_picker("author_id", cx));
    idle(cx, model);
    act(cx, model, |m, cx| m.pick(rowid(1), cx));
}

// ---- editing: validation and save ----

#[gpui::test]
fn edit_validates_on_change(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    assert!(!dirty(cx, &model));
    type_in(cx, &model, "pages", "abc");
    assert!(dirty(cx, &model));
    assert_eq!(
        issue_codes(cx, &model, "pages"),
        vec![FieldIssueCode::NotInteger]
    );
    assert!(read(cx, &model, |m| !m.draft().unwrap().shown("pages")));
    type_in(cx, &model, "pages", "321");
    assert_eq!(issue_codes(cx, &model, "pages").len(), 0);
    act(cx, &model, |m, cx| m.blur("pages", cx));
    type_in(cx, &model, "pages", "0");
    assert_eq!(
        issue_codes(cx, &model, "pages"),
        vec![FieldIssueCode::BelowMin],
        "the config's bounds apply"
    );
    assert!(read(cx, &model, |m| m.draft().unwrap().shown("pages")));
}

#[gpui::test]
fn save_refused_with_issues_shows_all(cx: &mut TestAppContext) {
    let env = loaded();
    let (backend, saves) = Recording::new(&env);
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "abc");
    type_in(cx, &model, "price", "x");
    hint(cx, &model);
    act(cx, &model, DbmanagerModel::save);
    idle(cx, &model);
    assert_eq!(hint(cx, &model), Some(FocusHint::ErrorSummary));
    assert!(saves.lock().unwrap().is_empty(), "nothing was sent");
    let shown = read(cx, &model, |m| m.draft().unwrap().summary().len());
    assert_eq!(shown, 2);
    assert!(!read(cx, &model, DbmanagerModel::saving));
    assert!(snapshot(cx, &model).backup_path.is_none());
}

#[gpui::test]
fn required_on_create_missing_refuses(cx: &mut TestAppContext) {
    let env = loaded();
    let (backend, saves) = Recording::new(&env);
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    choose(cx, &model, "book");
    act(cx, &model, |m, cx| m.new_object("book", cx));
    idle(cx, &model);
    hint(cx, &model);
    act(cx, &model, DbmanagerModel::save);
    idle(cx, &model);
    assert_eq!(hint(cx, &model), Some(FocusHint::ErrorSummary));
    assert!(saves.lock().unwrap().is_empty());
    for field in ["title", "isbn", "author_id"] {
        assert_eq!(
            issue_codes(cx, &model, field),
            vec![FieldIssueCode::Required],
            "{field}"
        );
    }
    assert!(matches!(place(cx, &model), Place::New { .. }));
}

#[gpui::test]
fn save_sends_changed_fields_with_hash(cx: &mut TestAppContext) {
    let env = loaded();
    let (backend, saves) = Recording::new(&env);
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "330");
    type_in(cx, &model, "price", "24.50");
    type_in(cx, &model, "price", "24.5");
    save_and_idle(cx, &model);
    let sent = saves.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].table, "book");
    assert_eq!(sent[0].config_hash, snapshot(cx, &model).config.hash);
    assert!(sent[0].version.is_some() && sent[0].key.is_some());
    assert_eq!(sent[0].changes.len(), 1, "price is not a change");
    assert_eq!(sent[0].changes[0].column, "pages");
    assert_eq!(
        sent[0].changes[0].input,
        FieldInput::Value {
            value: DbValue::Integer("330".into())
        }
    );
}

#[gpui::test]
fn saving_refuses_navigation_and_disables_drop(cx: &mut TestAppContext) {
    let env = loaded();
    let handle = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    let (model, _) = start(cx, &env);
    handle.open();
    idle(cx, &model);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "330");
    handle.close();
    act(cx, &model, DbmanagerModel::save);
    assert!(read(cx, &model, DbmanagerModel::saving));
    assert_eq!(
        read(cx, &model, DbmanagerModel::drop_availability),
        Err(text::REASON_SAVING)
    );
    let before = place(cx, &model);
    act(cx, &model, DbmanagerModel::back);
    act(cx, &model, |m, cx| m.choose_table("member", cx));
    act(cx, &model, |m, cx| m.new_object("author", cx));
    act(cx, &model, |m, cx| m.dropped(vec![env.db.clone()], cx));
    type_in(cx, &model, "pages", "999");
    assert_eq!(place(cx, &model), before);
    assert!(read(cx, &model, |m| m.leave_request().is_none()));
    assert_eq!(
        read(cx, &model, |m| m.draft().unwrap().value("pages")),
        Some(DbValue::Integer("330".into())),
        "editors are read-only while saving"
    );
    assert_eq!(
        read(cx, &model, DbmanagerModel::save_blocked_reason),
        Some(text::REASON_SAVING)
    );
    handle.open();
    idle(cx, &model);
    assert!(!read(cx, &model, DbmanagerModel::saving));
    assert_eq!(read(cx, &model, DbmanagerModel::drop_availability), Ok(()));
}

#[gpui::test]
fn save_success_clears_draft_and_rereads(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    // The list the user came from, read before the save.
    let label_before = read(cx, &model, |m| {
        m.list_state("book")
            .and_then(|l| l.page.as_ref())
            .and_then(|p| p.items.iter().find(|i| i.key == rowid(1)))
            .map(|i| i.label.clone())
    });
    assert_eq!(label_before.as_deref(), Some("The Quiet Harbour"));
    type_in(cx, &model, "title", "A New Title");
    type_in(cx, &model, "pages", "330");
    save_and_idle(cx, &model);
    assert!(!dirty(cx, &model));
    assert!(read(cx, &model, |m| m.draft().is_some()), "a clean draft");
    assert_eq!(stored(cx, &model, "pages"), DbValue::Integer("330".into()));
    assert_eq!(
        read(cx, &model, |m| m.announcement().map(str::to_owned)),
        Some("Saved.".into())
    );
    let label_after = read(cx, &model, |m| {
        m.list_state("book")
            .and_then(|l| l.page.as_ref())
            .and_then(|p| p.items.iter().find(|i| i.key == rowid(1)))
            .map(|i| i.label.clone())
    });
    assert_eq!(
        label_after.as_deref(),
        Some("A New Title"),
        "the list page was read again"
    );
    assert!(read(cx, &model, |m| m.error().is_none()
        && m.conflict().is_none()));
}

#[gpui::test]
fn first_save_shows_backup_notice(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 1);
    assert!(read(cx, &model, |m| m.notice().is_none()));
    type_in(cx, &model, "pages", "330");
    save_and_idle(cx, &model);
    let notice = read(cx, &model, |m| m.notice().cloned());
    let Some(Notice::Backup { path }) = notice else {
        panic!("expected the backup notice, got {notice:?}");
    };
    assert!(path.contains(".bak"));
    let backup = snapshot(cx, &model)
        .backup_path
        .expect("the snapshot was read again");
    assert!(backup.exists());
    assert_eq!(
        std::fs::read_dir(env.dir())
            .unwrap()
            .filter(|e| e
                .as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".bak"))
            .count(),
        1
    );
    // A second successful save clears the notice without a dismiss.
    type_in(cx, &model, "pages", "331");
    save_and_idle(cx, &model);
    assert!(
        read(cx, &model, |m| m.notice().is_none()),
        "only the first save has one, and the next save clears it"
    );
    act(cx, &model, DbmanagerModel::dismiss_notice);
    assert!(read(cx, &model, |m| m.notice().is_none()));
}

#[gpui::test]
fn server_validation_replaces_inline_until_edited(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    choose(cx, &model, "book");
    fill_new_book(cx, &model, "9780000000011");
    assert!(issue_codes(cx, &model, "isbn").is_empty(), "valid locally");
    save_and_idle(cx, &model);
    assert!(matches!(place(cx, &model), Place::New { .. }));
    assert_eq!(hint(cx, &model), Some(FocusHint::ErrorSummary));
    let shown = read(cx, &model, |m| {
        m.draft()
            .unwrap()
            .shown_issues("isbn")
            .iter()
            .map(|i| i.code)
            .collect::<Vec<_>>()
    });
    assert_eq!(shown, vec![FieldIssueCode::Unique]);
    type_in(cx, &model, "isbn", "9780000000105");
    assert!(read(cx, &model, |m| m
        .draft()
        .unwrap()
        .shown_issues("isbn")
        .is_empty()));
}

#[gpui::test]
fn conflict_panel_reapply_and_discard(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "title", "Mine");
    env.exec("UPDATE book SET title = 'Theirs', summary = 'edited elsewhere' WHERE id = 1");
    save_and_idle(cx, &model);
    let panel = read(cx, &model, |m| m.conflict().cloned()).expect("the conflict panel");
    assert_eq!(panel.label, "The Quiet Harbour");
    assert_eq!(panel.diff.fields.len(), 1);
    assert_eq!(panel.diff.fields[0].yours, "Mine");
    assert_eq!(panel.diff.fields[0].now, "Theirs");
    assert_eq!(panel.diff.others_changed, 1);
    assert!(dirty(cx, &model), "the draft is kept");
    // Save is refused until one is chosen.
    assert_eq!(
        read(cx, &model, DbmanagerModel::save_blocked_reason),
        Some("Resolve the conflict first.")
    );
    save_and_idle(cx, &model);
    assert!(read(cx, &model, |m| m.conflict().is_some()));
    // Re-apply: the draft sits on the new version and saves.
    act(cx, &model, DbmanagerModel::reapply);
    assert!(read(cx, &model, |m| m.conflict().is_none()));
    assert!(dirty(cx, &model));
    save_and_idle(cx, &model);
    assert_eq!(stored(cx, &model, "title"), DbValue::Text("Mine".into()));
    assert!(!dirty(cx, &model));
    // Discard: the other program's value is loaded.
    type_in(cx, &model, "title", "Mine again");
    env.exec("UPDATE book SET title = 'Theirs again' WHERE id = 1");
    save_and_idle(cx, &model);
    assert!(read(cx, &model, |m| m.conflict().is_some()));
    act(cx, &model, DbmanagerModel::discard_mine);
    assert!(read(cx, &model, |m| m.conflict().is_none()));
    assert!(!dirty(cx, &model));
    assert_eq!(
        stored(cx, &model, "title"),
        DbValue::Text("Theirs again".into())
    );
}

#[gpui::test]
fn config_changed_on_save_rechecks_without_retry(cx: &mut TestAppContext) {
    let env = loaded();
    let (backend, saves) = Recording::new(&env);
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "400");
    type_in(cx, &model, "title", "Kept edit");
    let old_hash = snapshot(cx, &model).config.hash;
    env.edit_config_book_pages_read_only();
    save_and_idle(cx, &model);
    assert_eq!(
        saves.lock().unwrap().len(),
        1,
        "never retried automatically"
    );
    assert_eq!(stored(cx, &model, "pages"), DbValue::Integer("320".into()));
    assert_eq!(
        stored(cx, &model, "title"),
        DbValue::Text("The Quiet Harbour".into())
    );
    assert_ne!(snapshot(cx, &model).config.hash, old_hash);
    let Some(Notice::ConfigChangedWhileEditing { dropped }) =
        read(cx, &model, |m| m.notice().cloned())
    else {
        panic!("expected the config-changed notice");
    };
    assert_eq!(dropped.len(), 1, "pages is read-only now: {dropped:?}");
    assert_eq!(
        read(cx, &model, DbmanagerModel::config_reload_kind),
        Some(ConfigReloadKind::ChangedWhileEditing)
    );
    assert_eq!(
        read(cx, &model, DbmanagerModel::dirty_count),
        1,
        "the title edit stays"
    );
    assert!(read(cx, &model, |m| m
        .draft()
        .unwrap()
        .input("pages")
        .is_none()));
    // The next save carries the new hash and goes through.
    save_and_idle(cx, &model);
    assert_eq!(saves.lock().unwrap().len(), 2);
    assert_eq!(
        stored(cx, &model, "title"),
        DbValue::Text("Kept edit".into())
    );
}

#[gpui::test]
fn schema_changed_and_busy_banners(cx: &mut TestAppContext) {
    let env = loaded();
    let (backend, _saves) = Recording::new(&env);
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "330");
    env.exec("CREATE TABLE zz_new (a)");
    save_and_idle(cx, &model);
    assert_eq!(
        error_kind(cx, &model),
        Some(DbmanagerErrorKind::SchemaChanged)
    );
    assert!(dirty(cx, &model), "the draft is kept");
    assert!(!read(cx, &model, DbmanagerModel::can_try_again));
    // Busy offers Try again.
    let env = loaded();
    let (mut backend, _saves) = Recording::new(&env);
    backend.busy_once = true;
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "330");
    save_and_idle(cx, &model);
    assert_eq!(error_kind(cx, &model), Some(DbmanagerErrorKind::Busy));
    assert!(read(cx, &model, DbmanagerModel::can_try_again));
    assert!(dirty(cx, &model));
}

#[gpui::test]
fn busy_try_again_repeats_request(cx: &mut TestAppContext) {
    let env = loaded();
    let (mut backend, saves) = Recording::new(&env);
    backend.busy_once = true;
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "330");
    save_and_idle(cx, &model);
    act(cx, &model, DbmanagerModel::try_again);
    idle(cx, &model);
    let sent = saves.lock().unwrap().clone();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0], sent[1], "the same request");
    assert_eq!(stored(cx, &model, "pages"), DbValue::Integer("330".into()));
    assert!(read(cx, &model, |m| m.error().is_none() && !m.can_try_again()));
}

// ---- editing: leaving ----

#[gpui::test]
fn dirty_navigation_asks_and_confirm_discards(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 1);
    let here = place(cx, &model);
    type_in(cx, &model, "pages", "330");
    // Every way out asks, and nothing moves.
    let attempts: Vec<(Attempt, Nav)> = vec![
        (
            Box::new(|m, cx| m.choose_table("member", cx)),
            Nav::Go(table("member")),
        ),
        (Box::new(DbmanagerModel::back), Nav::Back),
        (
            Box::new(|m, cx| m.open_object("book", rowid(2), cx)),
            Nav::Go(Place::Object {
                table: "book".into(),
                key: rowid(2),
                label: "Salt and Iron".into(),
            }),
        ),
        (
            Box::new(|m, cx| m.new_object("author", cx)),
            Nav::Go(Place::New {
                table: "author".into(),
            }),
        ),
        (Box::new(|m, cx| m.open_recent(0, cx)), Nav::OpenRecent(0)),
        (Box::new(DbmanagerModel::close_database), Nav::CloseDatabase),
        (Box::new(DbmanagerModel::reload), Nav::Reload),
        (
            Box::new({
                let db = env.db.clone();
                move |m, cx| m.open_path(db.clone(), cx)
            }),
            Nav::OpenPath(env.db.clone()),
        ),
        (
            Box::new({
                let db = env.db.clone();
                move |m, cx| m.dropped(vec![db.clone()], cx)
            }),
            Nav::Dropped(vec![env.db.clone()]),
        ),
    ];
    for (go, expected) in attempts {
        act(cx, &model, |m, cx| go(m, cx));
        idle(cx, &model);
        let request = read(cx, &model, |m| m.leave_request().cloned()).expect("asked");
        assert_eq!(request.label, "The Quiet Harbour");
        if let (Nav::Go(Place::Object { .. }), Nav::Go(Place::Object { table, key, .. })) =
            (&request.action, &expected)
        {
            assert!(
                matches!(&request.action, Nav::Go(Place::Object { table: t, key: k, .. }) if t == table && k == key)
            );
        } else {
            assert_eq!(request.action, expected);
        }
        assert_eq!(place(cx, &model), here);
        assert!(dirty(cx, &model));
    }
    // The reference cannot be followed here, but the fixture's author link
    // is a navigation too.
    act(cx, &model, |m, cx| m.choose_table("member", cx));
    act(cx, &model, DbmanagerModel::confirm_leave);
    idle(cx, &model);
    assert_eq!(place(cx, &model), table("member"));
    assert!(read(cx, &model, |m| m.draft().is_none()
        && m.leave_request().is_none()));
    // Back and Close ask too, and Close goes once confirmed.
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "331");
    act(cx, &model, DbmanagerModel::close_database);
    act(cx, &model, DbmanagerModel::confirm_leave);
    idle(cx, &model);
    assert!(!snapshot(cx, &model).open);
    assert_eq!(stored_pages_after_discard(&env), "320");
}

/// The database still holds the stored pages of book 1.
fn stored_pages_after_discard(env: &FixtureEnv) -> String {
    rusqlite::Connection::open(&env.db)
        .unwrap()
        .query_row("SELECT pages FROM book WHERE id = 1", [], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap()
        .to_string()
}

#[gpui::test]
fn following_a_reference_asks_when_dirty(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "330");
    act(cx, &model, |m, cx| m.follow("author_id", cx));
    assert!(read(cx, &model, |m| matches!(
        m.leave_request().map(|r| &r.action),
        Some(Nav::Go(Place::Object { table, .. })) if table == "author"
    )));
    act(cx, &model, DbmanagerModel::cancel_leave);
    act(cx, &model, DbmanagerModel::discard);
    act(cx, &model, |m, cx| m.follow("author_id", cx));
    idle(cx, &model);
    assert!(matches!(place(cx, &model), Place::Object { table, .. } if table == "author"));
}

#[gpui::test]
fn cancel_leave_keeps_draft(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "330");
    let here = place(cx, &model);
    act(cx, &model, |m, cx| m.choose_table("member", cx));
    assert!(read(cx, &model, |m| m.leave_request().is_some()));
    act(cx, &model, DbmanagerModel::cancel_leave);
    assert!(read(cx, &model, |m| m.leave_request().is_none()));
    assert!(dirty(cx, &model));
    assert_eq!(place(cx, &model), here);
    assert_eq!(
        read(cx, &model, |m| m.draft().unwrap().value("pages")),
        Some(DbValue::Integer("330".into()))
    );
    // Discard changes reverts without asking.
    act(cx, &model, DbmanagerModel::discard);
    assert!(!dirty(cx, &model));
    act(cx, &model, |m, cx| m.choose_table("member", cx));
    assert!(read(cx, &model, |m| m.leave_request().is_none()));
}

// ---- editing: create ----

#[gpui::test]
fn create_prefills_defaults_and_replaces_place(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    choose(cx, &model, "book");
    let history_before = read(cx, &model, |m| m.history().len());
    act(cx, &model, |m, cx| m.new_object("book", cx));
    idle(cx, &model);
    assert_eq!(hint(cx, &model), Some(FocusHint::SheetHeading));
    assert!(matches!(place(cx, &model), Place::New { .. }));
    read(cx, &model, |m| {
        let d = m.draft().expect("a draft");
        assert!(d.is_new() && !d.dirty());
        assert!(
            matches!(d.input("format"), Some(Input::Text(s) | Input::Choice(Some(s))) if s == "paperback")
        );
        assert!(matches!(d.input("in_print"), Some(Input::Bool(Some(true)))));
        assert!(
            d.input("revision").is_none(),
            "read-only fields have no editor"
        );
        assert!(d.input("isbn").is_some(), "create-only fields do");
    });
    act(cx, &model, DbmanagerModel::close_picker);
    act(cx, &model, DbmanagerModel::cancel_leave);
    // Fill in the required fields and create.
    type_in(cx, &model, "title", "Created Book");
    type_in(cx, &model, "isbn", "9780000000105");
    act(cx, &model, |m, cx| m.open_picker("author_id", cx));
    idle(cx, &model);
    act(cx, &model, |m, cx| m.pick(rowid(1), cx));
    hint(cx, &model);
    save_and_idle(cx, &model);
    assert_eq!(hint(cx, &model), Some(FocusHint::SheetHeading));
    let here = place(cx, &model);
    assert!(
        matches!(&here, Place::Object { table, label, .. } if table == "book" && label == "Created Book")
    );
    assert_eq!(
        read(cx, &model, |m| m.history().len()),
        history_before + 1,
        "the New entry was replaced, not pushed"
    );
    assert!(read(cx, &model, |m| !m.draft().unwrap().is_new()));
    assert_eq!(
        read(cx, &model, |m| m.announcement().map(str::to_owned)),
        Some("Created Created Book.".into())
    );
    assert_eq!(
        stored(cx, &model, "format"),
        DbValue::Text("paperback".into())
    );
    // The list the user came from has it.
    assert!(read(cx, &model, |m| m
        .list_state("book")
        .and_then(|l| l.page.as_ref())
        .is_some_and(|p| p
            .items
            .iter()
            .any(|i| i.label == "Created Book"))));
}

#[gpui::test]
fn new_button_noun_uses_object_name(cx: &mut TestAppContext) {
    assert_eq!(text::new_button(Some("book")), "New book");
    assert_eq!(text::new_button(None), "New");
    assert_eq!(text::new_button(Some("  ")), "New");
    assert_eq!(text::new_title(Some("book")), "New book");
    assert_eq!(text::new_title(None), "New object");
    let (_env, model, _) = started(cx);
    let (with, without) = read(cx, &model, |m| {
        (
            m.table_view("book").and_then(|t| t.object_name.clone()),
            m.table_view("book").map(|t| t.can_create),
        )
    });
    assert_eq!(with.as_deref(), Some("book"));
    assert_eq!(without, Some(true));
    act(cx, &model, |m, cx| m.new_object("book", cx));
    idle(cx, &model);
    assert_eq!(read(cx, &model, DbmanagerModel::draft_label), "New book");
    // A table that cannot create refuses.
    assert!(!read(cx, &model, |m| m.can_create("publisher")));
    let before = place(cx, &model);
    act(cx, &model, |m, cx| m.new_object("publisher", cx));
    assert_eq!(place(cx, &model), before);
}

#[gpui::test]
fn cancel_new_goes_back(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    choose(cx, &model, "book");
    act(cx, &model, |m, cx| m.new_object("book", cx));
    idle(cx, &model);
    type_in(cx, &model, "title", "Half a title");
    assert!(dirty(cx, &model));
    act(cx, &model, DbmanagerModel::cancel_new);
    idle(cx, &model);
    assert_eq!(place(cx, &model), table("book"));
    assert!(read(cx, &model, |m| m.draft().is_none()
        && m.leave_request().is_none()));
}

// ---- editing: inputs and the picker ----

#[gpui::test]
fn edit_inputs_convert_per_kind(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    let value = |cx: &mut TestAppContext, field: &str| {
        read(cx, &model, |m| m.draft().unwrap().value(field))
    };
    type_in(cx, &model, "pages", " 12 ");
    assert_eq!(value(cx, "pages"), Some(DbValue::Integer("12".into())));
    type_in(cx, &model, "pages", "");
    assert_eq!(
        value(cx, "pages"),
        Some(DbValue::Null),
        "empty nullable is not set"
    );
    type_in(cx, &model, "price", " 2.5");
    assert_eq!(value(cx, "price"), Some(DbValue::Real("2.5".into())));
    type_in(cx, &model, "title", "  padded  ");
    assert_eq!(
        value(cx, "title"),
        Some(DbValue::Text("  padded  ".into())),
        "text is not trimmed"
    );
    act(cx, &model, |m, cx| {
        m.edit("in_print", EditorInput::Bool(Some(false)), cx);
    });
    assert_eq!(value(cx, "in_print"), Some(DbValue::Integer("0".into())));
    act(cx, &model, |m, cx| {
        m.edit("in_print", EditorInput::Bool(None), cx);
    });
    assert_eq!(
        issue_codes(cx, &model, "in_print"),
        vec![FieldIssueCode::Required]
    );
    act(cx, &model, |m, cx| {
        m.edit("format", EditorInput::Choice(Some("ebook".into())), cx);
    });
    assert_eq!(value(cx, "format"), Some(DbValue::Text("ebook".into())));
    act(cx, &model, |m, cx| {
        m.edit("format", EditorInput::Choice(None), cx);
    });
    assert_eq!(
        issue_codes(cx, &model, "format"),
        vec![FieldIssueCode::Required]
    );
    // An input of the wrong kind for a field is ignored.
    act(cx, &model, |m, cx| {
        m.edit("title", EditorInput::Bool(Some(true)), cx);
    });
    assert_eq!(value(cx, "title"), Some(DbValue::Text("  padded  ".into())));
    // A duration is canonical once it loses focus, and 1h 30m over 7h30m is a change.
    type_in(cx, &model, "audio_length", "7h 30m");
    assert!(
        !read(cx, &model, |m| m.draft().unwrap().changed("audio_length")),
        "7h30m is stored"
    );
    type_in(cx, &model, "audio_length", "8h 15m");
    act(cx, &model, |m, cx| m.blur("audio_length", cx));
    assert!(read(cx, &model, |m| matches!(
        m.draft().unwrap().input("audio_length"),
        Some(Input::Text(s)) if s == "8h15m"
    )));
    // Escape reverts one field.
    act(cx, &model, |m, cx| m.revert_field("title", cx));
    assert!(!read(cx, &model, |m| m.draft().unwrap().changed("title")));
    // Stored-value problems never block other fields: nothing else to check
    // here, a clean field has no issues.
    assert_eq!(issue_codes(cx, &model, "summary").len(), 0);
}

#[gpui::test]
fn picker_has_its_own_query_and_keeps_list_state(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    choose(cx, &model, "book");
    act(cx, &model, |m, cx| m.set_search("book", "Salt", cx));
    idle(cx, &model);
    open_object(cx, &model, "book", 2);
    let list_before = read(cx, &model, |m| m.list_state("book").cloned());
    act(cx, &model, |m, cx| m.open_picker("author_id", cx));
    idle(cx, &model);
    let picker = read(cx, &model, |m| m.picker().cloned()).expect("the picker");
    assert_eq!(picker.table, "author");
    assert_eq!(picker.field, "author_id");
    assert_eq!((picker.items.len(), picker.total), (3, 3));
    assert!(!picker.loading && picker.error.is_none());
    // The newest search wins, and the table's own list is untouched.
    act(cx, &model, |m, cx| m.picker_search("Tomas", cx));
    act(cx, &model, |m, cx| m.picker_search("Ada", cx));
    idle(cx, &model);
    let picker = read(cx, &model, |m| m.picker().cloned()).unwrap();
    assert_eq!(picker.search, "Ada");
    assert_eq!(picker.items.len(), 1);
    assert_eq!(
        read(cx, &model, |m| m.list_state("book").cloned()),
        list_before
    );
    // Nothing more to show.
    act(cx, &model, DbmanagerModel::picker_more);
    idle(cx, &model);
    assert_eq!(read(cx, &model, |m| m.picker().unwrap().items.len()), 1);
    act(cx, &model, DbmanagerModel::close_picker);
    assert_eq!(
        hint(cx, &model),
        Some(FocusHint::PickerTrigger("author_id".into()))
    );
    assert!(read(cx, &model, |m| m.picker().is_none()));
    assert!(!dirty(cx, &model), "closing picks nothing");
}

#[gpui::test]
fn picker_pages_by_25(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    env.exec(
        "WITH RECURSIVE n(i) AS (SELECT 10 UNION ALL SELECT i + 1 FROM n WHERE i < 69) \
         INSERT INTO author (id, first_name, last_name) SELECT i, 'F', 'L' || i FROM n;",
    );
    open_book(cx, &model, 1);
    act(cx, &model, |m, cx| m.open_picker("author_id", cx));
    idle(cx, &model);
    let (loaded_now, total) = read(cx, &model, |m| {
        let p = m.picker().unwrap();
        (p.items.len(), p.total)
    });
    assert_eq!((loaded_now, total), (25, 63));
    act(cx, &model, DbmanagerModel::picker_more);
    idle(cx, &model);
    assert_eq!(read(cx, &model, |m| m.picker().unwrap().items.len()), 50);
}

#[gpui::test]
fn pick_stages_reference_and_hints_trigger(cx: &mut TestAppContext) {
    let env = loaded();
    let (backend, saves) = Recording::new(&env);
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    open_book(cx, &model, 1);
    act(cx, &model, |m, cx| m.open_picker("author_id", cx));
    idle(cx, &model);
    hint(cx, &model);
    act(cx, &model, |m, cx| m.pick(rowid(2), cx));
    assert_eq!(
        hint(cx, &model),
        Some(FocusHint::PickerTrigger("author_id".into()))
    );
    assert!(read(cx, &model, |m| m.picker().is_none()));
    assert!(read(cx, &model, |m| m
        .draft()
        .unwrap()
        .changed("author_id")));
    assert!(read(cx, &model, |m| matches!(
        m.draft().unwrap().input("author_id"),
        Some(Input::Reference(Some(p))) if p.key == rowid(2) && p.label == "Okafor, Tomas"
    )));
    save_and_idle(cx, &model);
    let sent = saves.lock().unwrap().clone();
    assert_eq!(sent[0].changes.len(), 1);
    assert_eq!(
        sent[0].changes[0].input,
        FieldInput::Reference {
            key: Some(rowid(2))
        }
    );
}

#[gpui::test]
fn clear_reference_only_when_nullable(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    act(cx, &model, |m, cx| m.clear_reference("author_id", cx));
    assert!(!dirty(cx, &model), "author is required");
    act(cx, &model, |m, cx| m.clear_reference("publisher_id", cx));
    assert!(read(cx, &model, |m| m
        .draft()
        .unwrap()
        .changed("publisher_id")));
    assert!(matches!(
        read(cx, &model, |m| m
            .draft()
            .unwrap()
            .input("publisher_id")
            .cloned()),
        Some(Input::Reference(None))
    ));
    assert_eq!(read(cx, &model, DbmanagerModel::dirty_count), 1);
}

// ---- editing: the close guard ----

#[gpui::test]
fn unsaved_work_reports_draft_for_close_guard(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    let hooks = hooks(cx, &model);
    assert_eq!(cx.update(|cx| hooks.unsaved_work(cx)).len(), 0);
    type_in(cx, &model, "pages", "330");
    let items = cx.update(|cx| hooks.unsaved_work(cx));
    assert_eq!(
        items,
        vec![gpui::SharedString::from(
            "Database Manager: your changes to \u{201c}The Quiet Harbour\u{201d} are not saved."
        )]
    );
    act(cx, &model, DbmanagerModel::discard);
    assert_eq!(cx.update(|cx| hooks.unsaved_work(cx)).len(), 0);
}

#[gpui::test]
fn close_guard_holds_window_with_dirty_draft(cx: &mut TestAppContext) {
    use crate::app::shell::test_support::open;
    use crate::tools::{self, ToolSlot};

    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "330");
    let given = model.clone();
    let (shell, vcx) = open(cx, move |window, app| {
        tools::build(window, app)
            .into_iter()
            .map(|slot| {
                if slot.id == tools::ToolId::Dbmanager {
                    ToolSlot {
                        hooks: Box::new(Hooks {
                            model: given.clone(),
                        }),
                        ..slot
                    }
                } else {
                    slot
                }
            })
            .collect()
    });
    assert!(!vcx.simulate_close(), "held");
    let request = shell.read_with(vcx, |s, _| s.close_request().cloned());
    assert_eq!(
        request.map(|r| r.items),
        Some(vec![(
            tools::ToolId::Dbmanager,
            "Database Manager: your changes to \u{201c}The Quiet Harbour\u{201d} are not saved."
                .into()
        )])
    );
}

// ---- editing: reloads ----

#[gpui::test]
fn reload_rebases_draft_and_drops_read_only_fields(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "400");
    type_in(cx, &model, "title", "Edited");
    cx.update(|cx| model.update(cx, DbmanagerModel::inject_file_changed));
    idle(cx, &model);
    let Some(Notice::ConfigReloaded { dropped }) = read(cx, &model, |m| m.notice().cloned()) else {
        panic!("expected the reload notice");
    };
    assert_eq!(dropped.len(), 1);
    assert!(read(cx, &model, |m| m.notice().unwrap().copy())
        .starts_with("The config was reloaded. These changes no longer apply and were removed: "));
    assert_eq!(
        read(cx, &model, DbmanagerModel::dirty_count),
        1,
        "the title edit stays"
    );
    assert!(read(cx, &model, |m| m
        .draft()
        .unwrap()
        .input("pages")
        .is_none()));
}

#[gpui::test]
fn reload_with_changed_object_raises_the_conflict(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "title", "Mine");
    env.exec("UPDATE book SET title = 'Theirs' WHERE id = 1");
    act(cx, &model, DbmanagerModel::recheck_after_reload);
    idle(cx, &model);
    let panel = read(cx, &model, |m| m.conflict().cloned()).expect("a conflict");
    assert_eq!(panel.diff.fields[0].now, "Theirs");
    assert!(dirty(cx, &model));
    assert_eq!(
        read(cx, &model, |m| m.notice().unwrap().copy()),
        "The config was reloaded."
    );
}

#[gpui::test]
fn reload_with_gone_object_drops_the_draft(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 4);
    type_in(cx, &model, "title", "Mine");
    env.exec("DELETE FROM book WHERE id = 4");
    act(cx, &model, DbmanagerModel::recheck_after_reload);
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.draft().is_none()));
    assert!(matches!(
        read(cx, &model, |m| m.object().cloned()),
        Some(ObjectLoad::Gone)
    ));
    assert!(matches!(
        read(cx, &model, |m| m.notice().cloned()),
        Some(Notice::ConfigReloadedGone { .. })
    ));
    assert_eq!(
        read(cx, &model, DbmanagerModel::config_reload_kind),
        Some(ConfigReloadKind::ObjectGone)
    );
}

// ---- opening ----

#[gpui::test]
fn racing_open_still_raises_list_heading_hint(cx: &mut TestAppContext) {
    // Through the gate: open(A) is queued, then a fetch; they run in order.
    let env = FixtureEnv::new(DbmanagerFixture::Empty);
    let handle = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    let (model, _) = start(cx, &env);
    act(cx, &model, |m, cx| m.open_path(env.db.clone(), cx));
    act(cx, &model, DbmanagerModel::activated);
    handle.open();
    idle(cx, &model);
    assert_eq!(hint(cx, &model), Some(FocusHint::ListHeading));

    // Deterministically: the fetch's snapshot is applied first, so the
    // open's own snapshot is dropped as older, but the database changed.
    let env = FixtureEnv::new(DbmanagerFixture::Empty);
    let (model, _) = start(cx, &env);
    idle(cx, &model);
    act(cx, &model, |m, cx| m.open_path(env.db.clone(), cx));
    idle(cx, &model);
    let mut opened = snapshot(cx, &model);
    opened.database.as_mut().unwrap().path = env.dir().join("other.db");
    hint(cx, &model);
    act(cx, &model, |m, cx| m.race_open_for_tests(&opened, cx));
    idle(cx, &model);
    assert_eq!(hint(cx, &model), Some(FocusHint::ListHeading));
    assert!(snapshot(cx, &model).open);
}

// ---- many-to-many staging ----

use super::draft::{LinkStage, RebaseOutcome};
use super::model::{DeleteState, StagedRow};

const GENRES: &str = "m2m:book_genre";
const CONTRIB: &str = "m2m:contribution";

fn gk(code: &str) -> ObjectKey {
    ObjectKey::Primary {
        values: vec![DbValue::Text(code.into())],
    }
}

fn db_count(env: &FixtureEnv, sql: &str) -> i64 {
    rusqlite::Connection::open(&env.db)
        .unwrap()
        .query_row(sql, [], |r| r.get(0))
        .unwrap()
}

fn toggle(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>, rel: &str, key: &ObjectKey) {
    act(cx, model, |m, cx| m.toggle_link(rel, key, cx));
}

fn edit_link(
    cx: &mut TestAppContext,
    model: &Entity<DbmanagerModel>,
    rel: &str,
    key: &ObjectKey,
    field: &str,
    text: &str,
) {
    act(cx, model, |m, cx| {
        m.edit_link_field(rel, key, field, EditorInput::Text(text.to_owned()), cx);
    });
}

fn rows(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>, rel: &str) -> Vec<StagedRow> {
    read(cx, model, |m| m.staged_rows(rel))
}

#[gpui::test]
fn counts_line_reflects_staging(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 2);
    let line = |cx: &mut TestAppContext| read(cx, &model, |m| m.link_counts(GENRES));
    let counts = |linked, to_add, to_remove| LinkCounts {
        linked,
        to_add,
        to_remove,
        to_update: 0,
    };
    assert_eq!(line(cx), counts(2, 0, 0));
    assert!(!dirty(cx, &model));
    toggle(cx, &model, GENRES, &gk("poetry"));
    toggle(cx, &model, GENRES, &gk("sci-fi"));
    toggle(cx, &model, GENRES, &gk("fiction"));
    assert_eq!(line(cx), counts(2, 2, 1));
    assert!(dirty(cx, &model), "staged links make the draft dirty");
    assert_eq!(read(cx, &model, DbmanagerModel::dirty_count), 3);
    assert!(read(cx, &model, |m| m.unsaved_description().is_some()));
    act(cx, &model, |m, cx| m.undo_link(GENRES, &gk("poetry"), cx));
    toggle(cx, &model, GENRES, &gk("fiction"));
    assert_eq!(line(cx), counts(2, 1, 0));
    assert_eq!(read(cx, &model, DbmanagerModel::dirty_count), 1);
}

#[gpui::test]
fn staged_rows_off_page_shown_once(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    toggle(cx, &model, GENRES, &gk("history"));
    act(cx, &model, |m, cx| {
        m.set_m2m_query(GENRES, "Poetry", false, 0, cx);
    });
    idle(cx, &model);
    toggle(cx, &model, GENRES, &gk("poetry"));
    let staged = rows(cx, &model, GENRES);
    assert_eq!(staged.len(), 2, "each staged row once: {staged:?}");
    let history = staged.iter().find(|r| r.other == gk("history")).unwrap();
    let poetry = staged.iter().find(|r| r.other == gk("poetry")).unwrap();
    assert!(history.off_page() && !history.on_page);
    assert!(poetry.on_page);
    assert_eq!(history.stage, LinkStage::Add);
    assert_eq!(history.label, "History");
    // The off-page row can be undone from its group.
    act(cx, &model, |m, cx| m.undo_link(GENRES, &gk("history"), cx));
    assert_eq!(rows(cx, &model, GENRES).len(), 1);
}

#[gpui::test]
fn removal_with_fields_is_announced_before_save(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 2);
    toggle(cx, &model, CONTRIB, &rowid(3));
    let staged = rows(cx, &model, CONTRIB);
    assert_eq!(staged.len(), 1);
    assert_eq!(staged[0].stage, LinkStage::Remove);
    let note = staged[0].removal_note.clone().expect("a removal note");
    assert!(
        note.starts_with("Will be removed with its fields: "),
        "{note}"
    );
    assert!(note.contains("Translator") && note.contains('1'), "{note}");
    assert_eq!(
        db_count(&env, "SELECT COUNT(*) FROM contribution WHERE book_id = 2"),
        1,
        "nothing is written before Save"
    );
    // A link with no fields has no note.
    toggle(cx, &model, GENRES, &gk("fiction"));
    assert!(rows(cx, &model, GENRES)[0].removal_note.is_none());
    // Ticking again undoes it.
    toggle(cx, &model, CONTRIB, &rowid(3));
    assert_eq!(rows(cx, &model, CONTRIB).len(), 0);
}

#[gpui::test]
fn save_sends_links_with_fields_in_one_request(cx: &mut TestAppContext) {
    let env = loaded();
    let (backend, saves) = Recording::new(&env);
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "333");
    toggle(cx, &model, GENRES, &gk("poetry"));
    toggle(cx, &model, GENRES, &gk("fiction"));
    toggle(cx, &model, CONTRIB, &rowid(3));
    edit_link(cx, &model, CONTRIB, &rowid(3), "position", "2");
    edit_link(cx, &model, CONTRIB, &rowid(2), "position", "4");
    save_and_idle(cx, &model);
    let sent = saves.lock().unwrap().clone();
    assert_eq!(sent.len(), 1, "one request");
    let request = &sent[0];
    assert_eq!(request.changes.len(), 1);
    let genres = request.links.iter().find(|l| l.relation == GENRES).unwrap();
    assert_eq!(genres.add[0].other, gk("poetry"));
    assert_eq!(genres.remove[0].other, gk("fiction"));
    assert!(genres.remove[0].version.is_some(), "carries the version");
    let contrib = request
        .links
        .iter()
        .find(|l| l.relation == CONTRIB)
        .unwrap();
    assert_eq!(contrib.add[0].other, rowid(3));
    assert_eq!(contrib.add[0].fields.len(), 1, "only the edited field");
    assert_eq!(contrib.update[0].other, rowid(2));
    assert_ne!(contrib.update[0].version, "");
    assert!(read(cx, &model, |m| m.error().is_none()));
    assert!(!dirty(cx, &model), "staging is cleared by the save");
    assert_eq!(rows(cx, &model, GENRES).len(), 0);
    assert_eq!(
        db_count(
            &env,
            "SELECT COUNT(*) FROM book_genre WHERE book_id = 1 AND genre_code = 'poetry'"
        ),
        1
    );
    assert_eq!(
        db_count(
            &env,
            "SELECT COUNT(*) FROM book_genre WHERE book_id = 1 AND genre_code = 'fiction'"
        ),
        0
    );
    assert_eq!(
        db_count(
            &env,
            "SELECT position FROM contribution WHERE book_id = 1 AND author_id = 3"
        ),
        2
    );
    assert_eq!(
        db_count(
            &env,
            "SELECT position FROM contribution WHERE book_id = 1 AND author_id = 2"
        ),
        4
    );
    assert_eq!(read(cx, &model, |m| m.link_counts(GENRES).linked), 1);
}

#[gpui::test]
fn link_errors_attach_to_rows(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 1);
    toggle(cx, &model, GENRES, &gk("poetry"));
    // The genre goes away behind the model's back.
    env.exec("DELETE FROM book_genre WHERE genre_code = 'poetry'; DELETE FROM genre WHERE code = 'poetry'");
    save_and_idle(cx, &model);
    assert_eq!(hint(cx, &model), Some(FocusHint::ErrorSummary));
    assert!(read(cx, &model, |m| m.error().is_none()), "no banner");
    let issues = read(cx, &model, |m| {
        m.staged_link(GENRES, &gk("poetry"))
            .map(|l| l.link_issues().len())
    });
    assert_eq!(issues, Some(1), "the row carries the link-level issue");
    let summary = read(cx, &model, |m| m.draft().unwrap().links().summary());
    assert_eq!(summary.len(), 1);
    assert_eq!(summary[0].other, gk("poetry"));
    assert!(dirty(cx, &model), "the change is kept");
}

#[gpui::test]
fn save_with_link_conflict_is_handled_not_bannered(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 1);
    edit_link(cx, &model, CONTRIB, &rowid(2), "position", "3");
    env.exec("UPDATE contribution SET role = 'translator' WHERE book_id = 1 AND author_id = 2");
    save_and_idle(cx, &model);
    assert!(read(cx, &model, |m| m.error().is_none()), "no banner");
    assert!(read(cx, &model, |m| m.conflict().is_none()));
    let conflict = read(cx, &model, |m| m.link_conflict(CONTRIB).cloned()).expect("handled");
    assert_eq!(conflict.other, rowid(2));
    assert!(conflict.notice().ends_with(
        "link was changed by another program. Nothing was saved. Your change to it was set aside."
    ));
}

#[gpui::test]
fn link_conflict_keeps_other_edits_and_offers_reapply(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "331");
    toggle(cx, &model, GENRES, &gk("poetry"));
    edit_link(cx, &model, CONTRIB, &rowid(2), "position", "3");
    env.exec("UPDATE contribution SET role = 'translator' WHERE book_id = 1 AND author_id = 2");
    save_and_idle(cx, &model);
    assert_eq!(
        db_count(&env, "SELECT pages FROM book WHERE id = 1"),
        320,
        "nothing was saved"
    );
    let conflict = read(cx, &model, |m| m.link_conflict(CONTRIB).cloned()).unwrap();
    assert_eq!(conflict.rebased.outcome, RebaseOutcome::Staged);
    assert!(read(cx, &model, |m| m
        .staged_link(CONTRIB, &rowid(2))
        .is_none()));
    assert!(read(cx, &model, |m| m.link_conflict(GENRES).is_none()));
    assert_eq!(
        read(cx, &model, DbmanagerModel::dirty_count),
        2,
        "the pages edit and the genre add stay"
    );
    // Re-apply: an update against the fresh version, then it saves.
    act(cx, &model, |m, cx| m.reapply_link(CONTRIB, cx));
    assert!(read(cx, &model, |m| m.link_conflict(CONTRIB).is_none()));
    let staged = read(cx, &model, |m| {
        m.staged_link(CONTRIB, &rowid(2))
            .map(super::draft::StagedLink::stage)
    });
    assert_eq!(staged, Some(LinkStage::Update));
    save_and_idle(cx, &model);
    assert!(read(cx, &model, |m| m.error().is_none()));
    assert_eq!(
        db_count(
            &env,
            "SELECT position FROM contribution WHERE book_id = 1 AND author_id = 2"
        ),
        3
    );
    assert_eq!(db_count(&env, "SELECT pages FROM book WHERE id = 1"), 331);
    assert_eq!(
        db_count(
            &env,
            "SELECT COUNT(*) FROM contribution WHERE book_id = 1 AND role = 'translator'"
        ),
        1,
        "the other program's role stands"
    );
    // Discard it: the change is dropped and the rest saves.
    edit_link(cx, &model, CONTRIB, &rowid(2), "position", "9");
    env.exec("UPDATE contribution SET role = 'illustrator' WHERE book_id = 1 AND author_id = 2");
    save_and_idle(cx, &model);
    assert!(read(cx, &model, |m| m.link_conflict(CONTRIB).is_some()));
    act(cx, &model, |m, cx| m.discard_link(CONTRIB, cx));
    assert!(read(cx, &model, |m| m.link_conflict(CONTRIB).is_none()));
    assert!(!dirty(cx, &model));
    // An add that finds the link already there, with no values: a notice.
    toggle(cx, &model, CONTRIB, &rowid(3));
    env.exec("INSERT INTO contribution (book_id, author_id, role) VALUES (1, 3, 'editor')");
    save_and_idle(cx, &model);
    assert!(read(cx, &model, |m| m.link_conflict(CONTRIB).is_some()));
    act(cx, &model, |m, cx| m.reapply_link(CONTRIB, cx));
    assert_eq!(
        read(cx, &model, |m| m.notice().map(Notice::copy)),
        Some(text::LINK_ALREADY_LINKED.to_owned())
    );
    assert!(!dirty(cx, &model), "nothing left to stage");
    act(cx, &model, DbmanagerModel::dismiss_notice);
    assert!(read(cx, &model, |m| m.notice().is_none()));
}

#[gpui::test]
fn create_forms_stage_adds_too(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    choose(cx, &model, "book");
    fill_new_book(cx, &model, "9780000000130");
    let page = read(cx, &model, |m| m.m2m(GENRES).and_then(|s| s.page.clone()));
    assert_eq!(page.expect("a page for the new object").linked_total, 0);
    toggle(cx, &model, GENRES, &gk("poetry"));
    assert_eq!(
        read(cx, &model, |m| m.link_counts(GENRES)),
        LinkCounts {
            linked: 0,
            to_add: 1,
            to_remove: 0,
            to_update: 0
        }
    );
    save_and_idle(cx, &model);
    assert!(read(cx, &model, |m| m.error().is_none()));
    assert!(matches!(place(cx, &model), Place::Object { .. }));
    assert_eq!(
        db_count(
            &env,
            "SELECT COUNT(*) FROM book_genre WHERE genre_code = 'poetry' AND book_id = (SELECT id FROM book WHERE isbn = '9780000000130')"
        ),
        1
    );
    assert_eq!(read(cx, &model, |m| m.link_counts(GENRES).linked), 1);
}

// ---- delete ----

fn delete_dialog(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) -> DeleteState {
    read(cx, model, |m| m.delete_state().cloned()).expect("a delete state")
}

type DeleteLog = Arc<Mutex<Vec<(String, String, String)>>>;

fn member_recording(cx: &mut TestAppContext) -> (FixtureEnv, Entity<DbmanagerModel>, DeleteLog) {
    let env = loaded();
    let (backend, _) = Recording::new(&env);
    let deletes = backend.deletes.clone();
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    (env, model, deletes)
}

#[gpui::test]
fn delete_previews_then_confirms(cx: &mut TestAppContext) {
    let (env, model, deletes) = member_recording(cx);
    open_object(cx, &model, "member", 2);
    act(cx, &model, DbmanagerModel::request_delete);
    assert!(matches!(
        read(cx, &model, |m| m.delete_state().cloned()),
        Some(DeleteState::Checking { .. })
    ));
    idle(cx, &model);
    let DeleteState::Confirm(dialog) = delete_dialog(cx, &model) else {
        panic!("expected the confirmation");
    };
    assert_eq!(dialog.label, "Jonas Weber");
    assert!(!dialog.discards_draft);
    assert!(dialog.impact.groups.iter().any(|g| g.table == "loan"));
    assert!(deletes.lock().unwrap().is_empty(), "nothing before Confirm");
    assert_eq!(
        db_count(&env, "SELECT COUNT(*) FROM member WHERE id = 2"),
        1
    );
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    let calls = deletes.lock().unwrap().clone();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, dialog.impact.version);
    assert_eq!(calls[0].1, dialog.impact.token);
    assert_eq!(calls[0].2, snapshot(cx, &model).config.hash);
    assert_eq!(
        db_count(&env, "SELECT COUNT(*) FROM member WHERE id = 2"),
        0
    );
    assert!(read(cx, &model, |m| m.delete_state().is_none()));
}

#[gpui::test]
fn blocked_delete_offers_only_close(cx: &mut TestAppContext) {
    let env = FixtureEnv::new(DbmanagerFixture::DeleteBlocked);
    let (backend, _) = Recording::new(&env);
    let deletes = backend.deletes.clone();
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    open_object(cx, &model, "publisher", 1);
    assert!(read(cx, &model, |m| m.can_delete("publisher")));
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    let DeleteState::Blocked(dialog) = delete_dialog(cx, &model) else {
        panic!("expected the blocked state");
    };
    assert_ne!(dialog.blocking_groups().len(), 0);
    assert_eq!(dialog.blocking_groups()[0].table, "book");
    assert!(!dialog.generic_block());
    // Confirm does nothing when blocked; Close ends it.
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    assert!(deletes.lock().unwrap().is_empty());
    assert!(matches!(
        read(cx, &model, |m| m.delete_state().cloned()),
        Some(DeleteState::Blocked(_))
    ));
    act(cx, &model, DbmanagerModel::cancel_delete);
    assert!(read(cx, &model, |m| m.delete_state().is_none()));
    assert_eq!(
        db_count(&env, "SELECT COUNT(*) FROM publisher WHERE id = 1"),
        1
    );
}

#[gpui::test]
fn unpredicted_block_shows_the_generic_line(cx: &mut TestAppContext) {
    let env = loaded();
    let (mut backend, _) = Recording::new(&env);
    backend.delete_error_once = Some(DbmanagerError::new(
        DbmanagerErrorKind::DeleteBlocked,
        "refused",
    ));
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    open_object(cx, &model, "member", 2);
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    let DeleteState::Blocked(dialog) = delete_dialog(cx, &model) else {
        panic!("expected the blocked state");
    };
    assert!(dialog.generic_block());
    assert_eq!(
        text::DELETE_BLOCKED_GENERIC,
        "This object cannot be deleted."
    );
}

#[gpui::test]
fn impact_changed_keeps_dialog_with_new_token(cx: &mut TestAppContext) {
    let (env, model, deletes) = member_recording(cx);
    open_object(cx, &model, "member", 2);
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    let DeleteState::Confirm(first) = delete_dialog(cx, &model) else {
        panic!("expected the confirmation");
    };
    let _ = hint(cx, &model);
    env.exec(
        "INSERT INTO loan (id, book_id, member_id, loan_period, returned) VALUES (9, 1, 2, 100, 0)",
    );
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    let DeleteState::Confirm(second) = delete_dialog(cx, &model) else {
        panic!("stays open");
    };
    assert_eq!(
        second.notice,
        Some(super::model::DeleteDialogNotice::ImpactChanged)
    );
    assert_eq!(
        second.notice.unwrap().copy(),
        "What this delete affects changed. Review it again."
    );
    assert_ne!(second.impact.token, first.impact.token);
    assert_eq!(hint(cx, &model), Some(FocusHint::DeleteNotice));
    assert_eq!(
        db_count(&env, "SELECT COUNT(*) FROM member WHERE id = 2"),
        1
    );
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    let calls = deletes.lock().unwrap().clone();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].1, second.impact.token, "the new token");
    assert_eq!(
        db_count(&env, "SELECT COUNT(*) FROM member WHERE id = 2"),
        0
    );
}

#[gpui::test]
fn delete_conflict_shows_current(cx: &mut TestAppContext) {
    let (env, model, _) = member_recording(cx);
    open_object(cx, &model, "member", 2);
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    env.exec("UPDATE member SET name = 'Changed Name' WHERE id = 2");
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.delete_state().is_none()), "closes");
    assert!(matches!(place(cx, &model), Place::Object { .. }));
    assert_eq!(
        db_count(&env, "SELECT COUNT(*) FROM member WHERE id = 2"),
        1
    );
    assert_eq!(
        read(cx, &model, |m| m.notice().map(Notice::copy)),
        Some(
            "\u{201c}Jonas Weber\u{201d} was changed by another program. Nothing was deleted. Review it and try again."
                .to_owned()
        )
    );
    assert_eq!(
        stored(cx, &model, "name"),
        DbValue::Text("Changed Name".into()),
        "the sheet shows the current object"
    );
    assert!(read(cx, &model, |m| m.error().is_none()));
    assert!(read(cx, &model, |m| m.conflict().is_none()), "clean draft");
    // A dirty draft is kept, and the conflict panel is raised against current.
    type_in(cx, &model, "name", "My Edit");
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    env.exec("UPDATE member SET name = 'Changed Again' WHERE id = 2");
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.delete_state().is_none()), "closes");
    assert!(
        matches!(
            read(cx, &model, |m| m.notice().cloned()),
            Some(Notice::DeleteConflict { .. })
        ),
        "the notice"
    );
    assert!(dirty(cx, &model), "the edits survive");
    let panel = read(cx, &model, |m| m.conflict().cloned()).expect("the conflict panel");
    assert!(
        panel
            .diff
            .fields
            .iter()
            .any(|f| f.yours == "My Edit" && f.now == "Changed Again"),
        "against current"
    );
    assert_eq!(
        db_count(&env, "SELECT COUNT(*) FROM member WHERE id = 2"),
        1
    );
}

#[gpui::test]
fn delete_config_changed_reruns_preview(cx: &mut TestAppContext) {
    let (env, model, deletes) = member_recording(cx);
    open_object(cx, &model, "member", 2);
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    let old_hash = snapshot(cx, &model).config.hash;
    env.edit_config_book_pages_read_only();
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    assert_eq!(deletes.lock().unwrap().len(), 1, "never retried");
    let DeleteState::Confirm(dialog) = delete_dialog(cx, &model) else {
        panic!("stays open on the new preview");
    };
    assert_eq!(
        dialog.notice.map(super::model::DeleteDialogNotice::copy),
        Some("The config changed and was reloaded. Review the delete again.")
    );
    assert_eq!(
        db_count(&env, "SELECT COUNT(*) FROM member WHERE id = 2"),
        1
    );
    assert_ne!(snapshot(cx, &model).config.hash, old_hash);
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    let calls = deletes.lock().unwrap().clone();
    assert_eq!(calls.len(), 2);
    assert_ne!(calls[1].2, old_hash, "the new hash");
    assert_eq!(
        db_count(&env, "SELECT COUNT(*) FROM member WHERE id = 2"),
        0
    );
}

#[gpui::test]
fn delete_config_changed_rechecks_draft(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "331");
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    env.edit_config_book_pages_read_only();
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    assert!(
        read(cx, &model, |m| m.draft().unwrap().input("pages").is_none()),
        "the draft follows the new rules"
    );
}

#[gpui::test]
fn save_blocked_while_link_reread_in_flight(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "331");
    assert_eq!(read(cx, &model, DbmanagerModel::save_blocked_reason), None);
    act(cx, &model, |m, cx| {
        m.begin_link_conflict(
            fm_dbmanager::session::LinkRef {
                relation: CONTRIB.to_owned(),
                other: rowid(2),
            },
            cx,
        );
    });
    assert_eq!(
        read(cx, &model, DbmanagerModel::save_blocked_reason),
        Some(text::REASON_LINK_CHECK)
    );
    idle(cx, &model);
    assert_eq!(read(cx, &model, DbmanagerModel::save_blocked_reason), None);
}

#[gpui::test]
fn delete_success_replaces_place_and_notices(cx: &mut TestAppContext) {
    let (env, model, _) = member_recording(cx);
    open_object(cx, &model, "member", 2);
    let history = read(cx, &model, |m| m.history().len());
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    assert_eq!(place(cx, &model), table("member"), "replaced by the table");
    assert_eq!(read(cx, &model, |m| m.history().len()), history);
    assert!(read(cx, &model, |m| m.object().is_none()));
    let Some(Notice::Deleted {
        label,
        related,
        backup,
        ..
    }) = read(cx, &model, |m| m.notice().cloned())
    else {
        panic!("expected the deleted notice");
    };
    assert_eq!(label, "Jonas Weber");
    assert_eq!(related, 1, "one loan was cleared");
    assert!(backup.is_some_and(|p| p.contains(".bak")), "first write");
    let copy = read(cx, &model, |m| m.notice().map(Notice::copy)).unwrap();
    assert!(
        copy.starts_with("Deleted \u{201c}Jonas Weber\u{201d} and 1 related row."),
        "{copy}"
    );
    let page = read(cx, &model, |m| {
        m.list_state("member").and_then(|l| l.page.clone())
    })
    .unwrap();
    assert!(page.items.iter().all(|i| i.key != rowid(2)), "list re-read");
    assert!(snapshot(cx, &model).backup_path.is_some());
    assert_eq!(
        db_count(&env, "SELECT COUNT(*) FROM member WHERE id = 2"),
        0
    );
}

#[gpui::test]
fn delete_with_dirty_draft_warns(cx: &mut TestAppContext) {
    let (_env, model, _) = member_recording(cx);
    open_object(cx, &model, "member", 2);
    type_in(cx, &model, "name", "Edited");
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    let DeleteState::Confirm(dialog) = delete_dialog(cx, &model) else {
        panic!("expected the confirmation");
    };
    assert!(dialog.discards_draft);
    assert_eq!(
        text::DELETE_DISCARDS_DRAFT,
        "Your unsaved changes to it are discarded."
    );
    // Cancel keeps the draft.
    act(cx, &model, DbmanagerModel::cancel_delete);
    assert!(dirty(cx, &model));
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    assert_eq!(place(cx, &model), table("member"));
    assert!(!dirty(cx, &model));
}

#[gpui::test]
fn pickable_tables_never_delete(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_object(cx, &model, "publisher", 1);
    assert!(!read(cx, &model, |m| m.can_delete("publisher")));
    act(cx, &model, DbmanagerModel::request_delete);
    assert!(read(cx, &model, |m| m.delete_state().is_none()));
    act(cx, &model, |m, cx| {
        m.request_delete_of("publisher", rowid(2), "Harbour Books", cx);
    });
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.delete_state().is_none()));
    // A table that is not deletable in the config never does either.
    assert!(!read(cx, &model, |m| m.can_delete("genre")));
}

#[gpui::test]
fn request_delete_of_list_item_keeps_place(cx: &mut TestAppContext) {
    let (env, model, _) = member_recording(cx);
    choose(cx, &model, "member");
    act(cx, &model, |m, cx| {
        m.request_delete_of("member", rowid(3), "Lena Fischer", cx);
    });
    idle(cx, &model);
    let DeleteState::Confirm(dialog) = delete_dialog(cx, &model) else {
        panic!("expected the confirmation");
    };
    assert!(!dialog.discards_draft);
    assert_eq!(dialog.label, "Lena Fischer");
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    assert_eq!(place(cx, &model), table("member"), "the place stays");
    let page = read(cx, &model, |m| {
        m.list_state("member").and_then(|l| l.page.clone())
    })
    .unwrap();
    assert!(page.items.iter().all(|i| i.key != rowid(3)), "list re-read");
    assert!(matches!(
        read(cx, &model, |m| m.notice().cloned()),
        Some(Notice::Deleted { .. })
    ));
    assert_eq!(
        db_count(&env, "SELECT COUNT(*) FROM member WHERE id = 3"),
        0
    );
}

#[gpui::test]
fn delete_notice_hint_is_raised(cx: &mut TestAppContext) {
    let (_env, model, _) = member_recording(cx);
    choose(cx, &model, "member");
    act(cx, &model, |m, cx| {
        m.request_delete_of("member", rowid(3), "Lena Fischer", cx);
    });
    idle(cx, &model);
    let _ = hint(cx, &model);
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    assert_eq!(hint(cx, &model), Some(FocusHint::DeleteNotice));
}

// ---- M12c follow-up: leaving cancels a link re-read ----

#[gpui::test]
fn leaving_cancels_link_reread(cx: &mut TestAppContext) {
    let env = loaded();
    let handle = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    let (model, _) = start(cx, &env);
    handle.open();
    idle(cx, &model);
    open_book(cx, &model, 1);
    handle.close();
    // 1. The re-read of a link conflict starts and waits at the gate.
    act(cx, &model, |m, cx| {
        m.begin_link_conflict(
            fm_dbmanager::session::LinkRef {
                relation: CONTRIB.to_owned(),
                other: rowid(2),
            },
            cx,
        );
    });
    assert_eq!(
        read(cx, &model, DbmanagerModel::save_blocked_reason),
        Some(text::REASON_LINK_CHECK)
    );
    // 2. The user goes to a new book, whose draft exists at once.
    act(cx, &model, |m, cx| m.new_object("book", cx));
    assert!(matches!(place(cx, &model), Place::New { .. }));
    assert_eq!(
        read(cx, &model, DbmanagerModel::save_blocked_reason),
        None,
        "the re-read no longer holds this place's save"
    );
    // 3. The gate opens: the old answer arrives and is dropped.
    handle.open();
    idle(cx, &model);
    toggle(cx, &model, CONTRIB, &rowid(2));
    assert!(read(cx, &model, |m| m
        .staged_link(CONTRIB, &rowid(2))
        .is_some()));
    assert!(read(cx, &model, |m| m.link_conflict(CONTRIB).is_none()));
    assert!(read(cx, &model, |m| m.draft().is_some()));
    assert_eq!(read(cx, &model, DbmanagerModel::save_blocked_reason), None);
}

// ---- the config file: watcher, reload, Edit config ----

fn config_hash(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) -> String {
    snapshot(cx, model).config.hash
}

/// Pumps the executor until `done` holds (events from the real watcher come
/// from another thread).
fn wait_until(
    cx: &mut TestAppContext,
    model: &Entity<DbmanagerModel>,
    what: &str,
    done: impl Fn(&DbmanagerModel) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        cx.run_until_parked();
        if read(cx, model, |m| done(m) && !m.busy()) {
            return;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[gpui::test]
fn first_snapshot_arms_watcher_once(cx: &mut TestAppContext) {
    // Off unless asked: a plain fixture model never arms.
    let (_env, plain, _) = started(cx);
    assert_eq!(read(cx, &plain, |m| m.watch_arms), 0);

    let env = loaded();
    cx.executor().allow_parking();
    let fake = FakePlatform::new();
    cx.update(|cx| platform::set_platform(cx, fake));
    let backend = Box::new(env.backend());
    let model = cx.new(|cx| DbmanagerModel::new(backend, cx).with_config_watcher());
    idle(cx, &model);
    wait_until(cx, &model, "the watcher", DbmanagerModel::config_watched);
    assert_eq!(read(cx, &model, |m| m.watch_arms), 1);
    // Later snapshots do not arm it again.
    act(cx, &model, DbmanagerModel::fetch_snapshot);
    idle(cx, &model);
    assert_eq!(read(cx, &model, |m| m.watch_arms), 1);
    cx.update(|_| drop(model));
    cx.run_until_parked();
}

#[gpui::test]
fn no_config_path_never_arms_watcher(cx: &mut TestAppContext) {
    let env = loaded();
    cx.executor().allow_parking();
    let fake = FakePlatform::new();
    cx.update(|cx| platform::set_platform(cx, fake));
    let backend = Box::new(env.backend_without_config_path());
    let model = cx.new(|cx| DbmanagerModel::new(backend, cx).with_config_watcher());
    idle(cx, &model);
    assert!(snapshot(cx, &model).config.path.is_none());
    act(cx, &model, DbmanagerModel::fetch_snapshot);
    idle(cx, &model);
    assert_eq!(read(cx, &model, |m| m.watch_arms), 0);
    assert!(!read(cx, &model, DbmanagerModel::config_watched));
}

#[gpui::test]
fn config_edit_reloads_and_rechecks_draft(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    act(cx, &model, DbmanagerModel::arm_config_watcher);
    wait_until(cx, &model, "the watcher", DbmanagerModel::config_watched);
    // Let the watch settle before the edit.
    std::thread::sleep(Duration::from_millis(300));
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "400");
    type_in(cx, &model, "title", "Edited");
    let before = config_hash(cx, &model);
    env.edit_config_book_pages_read_only();
    wait_until(cx, &model, "the reload notice", |m| m.notice().is_some());
    assert_ne!(config_hash(cx, &model), before);
    let Some(Notice::ConfigReloaded { dropped }) = read(cx, &model, |m| m.notice().cloned()) else {
        panic!("expected the reload notice");
    };
    assert_eq!(dropped.len(), 1);
    assert_eq!(read(cx, &model, DbmanagerModel::dirty_count), 1);
    assert!(read(cx, &model, |m| m.config_reloaded_notice().is_some()));
    // Drop the model (and its watcher) before the temp dir goes.
    cx.update(|_| drop(model));
    cx.run_until_parked();
}

#[gpui::test]
fn inject_file_changed_reloads(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    let before = config_hash(cx, &model);
    cx.update(|cx| model.update(cx, DbmanagerModel::inject_file_changed));
    idle(cx, &model);
    assert_ne!(config_hash(cx, &model), before);
    assert_eq!(
        read(cx, &model, DbmanagerModel::config_reload_kind),
        Some(ConfigReloadKind::Plain)
    );
    assert_eq!(
        read(cx, &model, |m| m.table_view("book").and_then(|t| t
            .fields
            .iter()
            .find(|f| f.column == "pages")
            .map(|f| f.mode))),
        Some(fm_dbmanager::config::FieldMode::ReadOnly)
    );
    assert!(
        snapshot(cx, &model).open,
        "the database stays open, not reopened"
    );
    // The same hash again changes nothing and raises no notice.
    act(cx, &model, DbmanagerModel::dismiss_notice);
    cx.update(|cx| model.update(cx, DbmanagerModel::config_file_changed));
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.notice().is_none()));
}

#[gpui::test]
fn reload_drops_edits_that_no_longer_apply(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "400");
    cx.update(|cx| model.update(cx, DbmanagerModel::inject_file_changed));
    idle(cx, &model);
    let copy = read(cx, &model, DbmanagerModel::config_reloaded_notice).expect("a notice");
    assert!(
        copy.starts_with(
            "The config was reloaded. These changes no longer apply and were removed: "
        ),
        "{copy}"
    );
    assert_eq!(
        read(cx, &model, DbmanagerModel::config_reload_kind),
        Some(ConfigReloadKind::DroppedEdits)
    );
    assert!(!dirty(cx, &model));
}

#[gpui::test]
fn reload_closes_creating_on_a_clean_new_form(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    // Start on the Books table, so Back returns to it.
    choose(cx, &model, "book");
    act(cx, &model, |m, cx| m.new_object("book", cx));
    idle(cx, &model);
    assert_eq!(
        place(cx, &model),
        Place::New {
            table: "book".into()
        }
    );
    assert!(read(cx, &model, |m| m.draft().is_some()));
    assert!(read(cx, &model, |m| m.can_create("book")));
    env.edit_config_book_read_only();
    cx.update(|cx| model.update(cx, DbmanagerModel::config_file_changed));
    idle(cx, &model);
    assert!(!read(cx, &model, |m| m.can_create("book")));
    assert_eq!(
        read(cx, &model, |m| m.table_read_only_reason("book")),
        Some(text::TABLE_READ_ONLY.to_owned())
    );
    assert_eq!(
        place(cx, &model),
        Place::New {
            table: "book".into()
        }
    );
    assert!(read(cx, &model, |m| m.draft().is_none()));
    let Some(Notice::ConfigReloaded { dropped }) = read(cx, &model, |m| m.notice().cloned()) else {
        panic!("expected the reload notice");
    };
    assert_eq!(dropped, Vec::<String>::new());
    act(cx, &model, DbmanagerModel::cancel_new);
    idle(cx, &model);
    assert_eq!(
        place(cx, &model),
        Place::Table {
            table: "book".into()
        }
    );
    assert!(read(cx, &model, |m| m.draft().is_none()));
}

#[gpui::test]
fn reload_waits_for_running_save(cx: &mut TestAppContext) {
    let env = loaded();
    let handle = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    let (model, _) = start(cx, &env);
    handle.open();
    idle(cx, &model);
    open_book(cx, &model, 1);
    type_in(cx, &model, "title", "Saved first");
    handle.close();
    act(cx, &model, DbmanagerModel::save);
    cx.update(|cx| model.update(cx, DbmanagerModel::inject_file_changed));
    cx.run_until_parked();
    assert!(read(cx, &model, DbmanagerModel::saving));
    // Only the save may run: the config edit and reload wait behind it.
    handle.release_one();
    cx.run_until_parked();
    assert_eq!(
        std::fs::read_to_string(&env.config).unwrap(),
        super::sample_data::EXAMPLE_CONFIG,
        "the config is not touched while the save is queued ahead"
    );
    handle.open();
    idle(cx, &model);
    assert_eq!(
        db_count(
            &env,
            "SELECT COUNT(*) FROM book WHERE title = 'Saved first'"
        ),
        1
    );
    assert!(read(cx, &model, |m| m.error().is_none()));
    assert!(read(cx, &model, |m| !m.saving()));
}

#[gpui::test]
fn edit_config_needs_dev_mode(cx: &mut TestAppContext) {
    use crate::app::dev_mode::DevMode;

    let (env, model, fake) = started(cx);
    cx.update(DevMode::init);
    assert!(!cx.update(|cx| model.read(cx).can_edit_config(cx)));
    act(cx, &model, DbmanagerModel::edit_config);
    idle(cx, &model);
    assert!(fake.calls().is_empty(), "nothing opened");
    assert!(read(cx, &model, |m| m.notice().is_none()));
    cx.update(DevMode::toggle);
    assert!(cx.update(|cx| model.read(cx).can_edit_config(cx)));
    drop(env);
}

#[gpui::test]
fn edit_config_opens_with_system_and_notices_creation(cx: &mut TestAppContext) {
    use crate::app::dev_mode::DevMode;

    let env = FixtureEnv::new(DbmanagerFixture::ConfigMissing);
    let (model, fake) = start(cx, &env);
    idle(cx, &model);
    cx.update(DevMode::init);
    cx.update(DevMode::toggle);
    assert!(!env.config.exists());
    act(cx, &model, DbmanagerModel::edit_config);
    idle(cx, &model);
    assert!(env.config.is_file(), "the starter was created");
    assert_eq!(
        fake.calls(),
        vec![PlatformCall::OpenWithSystem(env.config.clone())]
    );
    let copy = read(cx, &model, |m| m.notice().map(Notice::copy)).expect("a notice");
    assert!(copy.starts_with("Created a starter config at "), "{copy}");
    assert!(copy.contains("dbmanager.toml"), "{copy}");
    // An existing file is opened as it is, with no notice.
    act(cx, &model, DbmanagerModel::dismiss_notice);
    let text = std::fs::read_to_string(&env.config).unwrap();
    act(cx, &model, DbmanagerModel::edit_config);
    idle(cx, &model);
    assert_eq!(fake.calls().len(), 2);
    assert!(read(cx, &model, |m| m.notice().is_none()));
    assert_eq!(std::fs::read_to_string(&env.config).unwrap(), text);
}

#[gpui::test]
fn edit_config_opener_failure_shows_opener_failed(cx: &mut TestAppContext) {
    use crate::app::dev_mode::DevMode;
    use fm_ui::platform::OpenError;

    let (_env, model, fake) = started(cx);
    cx.update(DevMode::init);
    cx.update(DevMode::toggle);
    fake.answer_open(Err(OpenError {
        detail: "no handler for .toml".to_owned(),
    }));
    act(cx, &model, DbmanagerModel::edit_config);
    idle(cx, &model);
    let Some(ViewError::Dbmanager { error, .. }) = read(cx, &model, |m| m.error().cloned()) else {
        panic!("expected the banner");
    };
    assert_eq!(error.kind, DbmanagerErrorKind::OpenerFailed);
    assert_eq!(error.message, "no handler for .toml");
}

#[gpui::test]
fn fixtures_build_diagnostics_and_readonly_config_states(cx: &mut TestAppContext) {
    let diagnostics = state_of(cx, DbmanagerFixture::Diagnostics);
    assert!(diagnostics.open);
    assert_eq!(diagnostics.error_count, 1, "{:?}", diagnostics.diagnostics);
    assert_eq!(
        diagnostics.warning_count, 1,
        "{:?}",
        diagnostics.diagnostics
    );

    let readonly = state_of(cx, DbmanagerFixture::ReadonlyConfig);
    assert!(readonly.open);
    assert!(readonly.config_fail_closed.is_some());
    assert!(readonly.tables.iter().all(|t| !t.can_create));
    assert!(text::config_notice(&readonly).is_some());
}

#[test]
fn problems_copy_text() {
    assert_eq!(
        text::problems_summary(2, 1),
        "Config: 2 errors, 1 warning. Entries with errors are read-only."
    );
    assert_eq!(text::problems_summary(0, 2), "Config: 2 warnings.");
    let d = |line, col, table: Option<&str>, column: Option<&str>| ConfigDiagnostic {
        severity: DiagnosticSeverity::Error,
        message: String::new(),
        line,
        col,
        table: table.map(Into::into),
        column: column.map(Into::into),
    };
    assert_eq!(
        text::position(&d(Some(12), Some(3), None, None)),
        "Line 12, column 3"
    );
    assert_eq!(
        text::position(&d(None, None, Some("book"), Some("isbn"))),
        "Table book, field isbn"
    );
    assert_eq!(text::position(&d(None, None, None, None)), "");
}

#[gpui::test]
fn state_warning_dismissal_sticks_until_it_changes(cx: &mut TestAppContext) {
    let env = FixtureEnv::new(DbmanagerFixture::StateWarning);
    let (model, _) = start(cx, &env);
    idle(cx, &model);
    let warning = read(cx, &model, |m| m.state_warning().map(String::from)).expect("a warning");
    act(cx, &model, DbmanagerModel::dismiss_state_warning);
    assert_eq!(
        read(cx, &model, |m| m.state_warning().map(String::from)),
        None
    );
    // The same text stays dismissed across a reload.
    act(cx, &model, DbmanagerModel::reload);
    idle(cx, &model);
    assert_eq!(
        read(cx, &model, |m| m.state_warning().map(String::from)),
        None
    );
    // A different text shows again.
    act(cx, &model, |m, _| {
        m.state_warning_dismissed = Some(format!("not {warning}"));
    });
    assert_eq!(
        read(cx, &model, |m| m.state_warning().map(String::from)),
        Some(warning)
    );
}

#[gpui::test]
fn escape_ignored_while_shortcuts_open(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "330");
    act(cx, &model, |m, cx| m.choose_table("member", cx));
    assert!(read(cx, &model, |m| m.leave_request().is_some()));
    act(cx, &model, |m, cx| m.set_shortcuts_open(true, cx));
    act(cx, &model, DbmanagerModel::escape);
    assert!(
        read(cx, &model, |m| m.leave_request().is_some()),
        "the help took the key"
    );
    act(cx, &model, |m, cx| m.set_shortcuts_open(false, cx));
    act(cx, &model, DbmanagerModel::escape);
    assert!(read(cx, &model, |m| m.leave_request().is_none()));
    // A notice is held the same way.
    act(cx, &model, |m, cx| {
        m.notice = Some(Notice::LinkAlreadyGone);
        m.set_shortcuts_open(true, cx);
    });
    act(cx, &model, DbmanagerModel::escape);
    assert!(read(cx, &model, |m| m.notice().is_some()));
    act(cx, &model, |m, cx| m.set_shortcuts_open(false, cx));
    act(cx, &model, DbmanagerModel::escape);
    assert!(read(cx, &model, |m| m.notice().is_none()));
}

#[gpui::test]
fn buttons_work_while_shortcuts_open(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "330");
    act(cx, &model, |m, cx| m.choose_table("member", cx));
    act(cx, &model, |m, cx| m.set_shortcuts_open(true, cx));
    act(cx, &model, DbmanagerModel::cancel_leave);
    assert!(read(cx, &model, |m| m.leave_request().is_none()));
    act(cx, &model, |m, _| m.notice = Some(Notice::LinkAlreadyGone));
    act(cx, &model, DbmanagerModel::dismiss_notice);
    assert!(read(cx, &model, |m| m.notice().is_none()));
}

// ---- M12f: the copy the remaining views quote ----

mod copy_m21 {
    use super::text;

    #[test]
    fn copy_sections() {
        assert_eq!(text::FIELDS_HEADING, "Fields");
        assert_eq!(text::linked_count(1), "1 linked");
        assert_eq!(text::linked_count(0), "0 linked");
        assert_eq!(text::linked_count(3), "3 linked");
        assert_eq!(text::link_changes(0, 0, 0), None);
        assert_eq!(
            text::link_changes(2, 1, 1),
            Some("2 to add \u{b7} 1 to remove \u{b7} 1 edited".to_owned())
        );
        assert_eq!(text::link_changes(0, 0, 3), Some("3 edited".to_owned()));
        assert_eq!(text::link_counts(3, 0, 0, 0), "3 linked");
        assert_eq!(
            text::link_counts(2, 2, 1, 1),
            "2 linked \u{b7} 2 to add \u{b7} 1 to remove \u{b7} 1 edited"
        );
        assert_eq!(text::edited_count(1), "1 edited");
        assert_eq!(text::edited_count(3), "3 edited");
        assert_eq!(
            text::off_page_heading(2),
            "Unsaved changes not shown below (2)"
        );
        assert_eq!(text::was_value("translator"), "Was: translator");
        assert_eq!(text::undo_add_tooltip("Fantasy"), "Undo adding Fantasy");
        assert_eq!(
            text::undo_remove_tooltip("Fantasy"),
            "Undo removing Fantasy"
        );
        assert_eq!(
            text::undo_edit_tooltip("Fantasy"),
            "Undo the edits to Fantasy\u{2019}s link"
        );
    }

    #[test]
    fn copy_save_bar() {
        assert_eq!(text::SAVE_BAR_SEPARATOR, "\u{b7}");
        assert_eq!(text::section_changes("Fields", 1), "Fields 1");
        assert_eq!(text::section_changes("Genres", 2), "Genres 2");
        assert_eq!(
            text::go_to_section_tooltip("Fields", 1),
            "Go to Fields (1 unsaved change)"
        );
        assert_eq!(
            text::go_to_section_tooltip("Genres", 2),
            "Go to Genres (2 unsaved changes)"
        );
        assert_eq!(text::unsaved_summary(3, &[]), "3 unsaved changes");
        assert_eq!(
            text::unsaved_summary(3, &[("Fields".to_owned(), 1), ("Genres".to_owned(), 2)]),
            "3 unsaved changes \u{b7} Fields 1 \u{b7} Genres 2"
        );
    }

    #[test]
    fn copy_linked_objects() {
        assert_eq!(text::LINKED_OBJECTS_HEADING, "Linked objects");
        assert_eq!(
            text::LINKED_OBJECTS_NOTE,
            "Objects connected to this one. Open one to go to it."
        );
        assert_eq!(
            text::LINKED_OBJECTS_NOTE_VIA,
            "Objects connected to this one. Open one to go to it. A group \u{201c}via\u{201d} a field is changed on the other object\u{2019}s sheet."
        );
        assert_eq!(text::ADD_LINK_TO, "Add link to\u{2026}");
        assert_eq!(
            text::ADD_LINK_TOOLTIP,
            "Pick a list with no links yet to add its first link"
        );
        assert_eq!(text::m2m_group_title("Genres", 3), "Genres \u{b7} 3 linked");
        assert_eq!(text::EDIT_LINKS, "Edit links");
        assert_eq!(
            text::edit_links_tooltip("Genres"),
            "Add, remove or change Genres links"
        );
        assert_eq!(text::LINKS_DONE, "Done");
        assert_eq!(text::links_done_tooltip("Genres"), "Close the Genres list");
        assert_eq!(
            text::links_done_blocked("Genres"),
            "Save or undo the Genres changes first"
        );
    }
}

mod copy_m12f {
    use fm_dbmanager::rules::{FieldIssue, FieldIssueCode as C, FieldKind};
    use fm_dbmanager::session::{ImpactGroup, OnDeleteAction, ValueProblem};

    use super::super::text::{self, IssueContext};

    fn issue(code: C, limit: Option<&str>) -> FieldIssue {
        FieldIssue {
            code,
            message: "own".into(),
            limit: limit.map(str::to_owned),
        }
    }

    fn group(action: OnDeleteAction, count: u64) -> ImpactGroup {
        ImpactGroup {
            table: "book".into(),
            table_display_name: "Books".into(),
            hidden: false,
            via: "Author".into(),
            action,
            count,
            depth: 1,
            truncated: false,
            sample: vec!["Dune".into(), "Emma".into()],
            links: false,
            link_data: false,
            blocks: false,
        }
    }

    #[test]
    fn copy_unknown_object_is_object_gone() {
        use fm_dbmanager::tool::{DbmanagerError, DbmanagerErrorKind};
        let e = DbmanagerError::new(DbmanagerErrorKind::UnknownObject, "d");
        assert_eq!(text::error_message(&e, None), text::OBJECT_GONE);
    }

    #[test]
    fn copy_table_crumb_lookup() {
        assert_eq!(text::table_crumb_lookup("Genres"), "Table: Genres (lookup)");
    }

    #[test]
    fn copy_removal_with_fields_ends_with_full_stop() {
        let parts = vec![
            ("Role".to_owned(), "translator".to_owned()),
            ("Position".to_owned(), "1".to_owned()),
        ];
        assert_eq!(
            text::removal_with_fields(&parts),
            "Will be removed with its fields: Role translator, Position 1."
        );
    }

    #[test]
    fn copy_list_and_location_strings() {
        assert_eq!(text::list_empty("Books"), "Books has no objects yet.");
        assert_eq!(
            text::list_no_match("du"),
            "No objects match \u{201c}du\u{201d}."
        );
        assert_eq!(text::page_range(26, 50, 312), "26\u{2013}50 of 312");
        assert_eq!(text::table_crumb("Books"), "Table: Books");
        assert_eq!(text::search_placeholder("Books"), "Search Books");
        assert_eq!(text::back_tooltip("Books"), "Back to Books");
        assert_eq!(text::forward_tooltip("Books"), "Forward to Books");
        assert_eq!(text::breadcrumb("Books", "Dune"), "Books / Dune");
        assert_eq!(text::LOADING_MORE, "Loading\u{2026}");
        assert_eq!(text::LOADING, "Loading");
    }

    #[test]
    fn copy_hints_and_stored_values() {
        assert_eq!(text::hint_range("1", "10000"), "1 to 10000");
        assert_eq!(text::hint_at_least("1m"), "at least 1m");
        assert_eq!(text::hint_at_most("100h"), "at most 100h");
        assert_eq!(text::hint_up_to_chars(200), "up to 200 characters");
        assert_eq!(text::bytes(12), "12 bytes");
        assert_eq!(
            text::open_object_label("Dune", "Books"),
            "Open Dune in Books"
        );
        assert_eq!(text::show_n_more(25), "Show 25 more");
    }

    #[test]
    fn copy_problem_message() {
        let p = |p, k| text::problem_message(p, k, "abc");
        assert_eq!(
            p(ValueProblem::WrongType, FieldKind::Integer),
            "The stored value is not a whole number: abc."
        );
        assert_eq!(
            p(ValueProblem::WrongType, FieldKind::Real),
            "The stored value is not a number: abc."
        );
        assert_eq!(
            p(ValueProblem::WrongType, FieldKind::Text),
            "The stored value is not text: abc."
        );
        assert_eq!(
            p(ValueProblem::WrongType, FieldKind::Bool),
            "The stored value is not a yes/no value: abc."
        );
        assert_eq!(
            p(ValueProblem::WrongType, FieldKind::Duration),
            "The stored value is not a duration: abc."
        );
        assert_eq!(
            p(ValueProblem::NotBool, FieldKind::Bool),
            "Stored value is abc, not 0 or 1. Tick or clear the box to replace it."
        );
        assert_eq!(
            p(ValueProblem::OutOfBounds, FieldKind::Integer),
            "The stored value is outside this field's limits."
        );
        assert_eq!(
            p(ValueProblem::DanglingReference, FieldKind::Integer),
            "Refers to a missing object (abc)."
        );
    }

    #[test]
    fn copy_issue_message_covers_every_code() {
        let cases = [
            (C::Required, None, "Enter a value."),
            (
                C::WrongType,
                None,
                "This kind of value can't be entered here.",
            ),
            (C::NotInteger, None, "Enter a whole number, like 42."),
            (C::NotReal, None, "Enter a number, like 3.5."),
            (C::NotBool, None, "Tick or clear the box."),
            (
                C::NotDuration,
                None,
                "Enter a duration like 1h30m or 1h 30m, or a number of minutes.",
            ),
            (
                C::DurationPrecision,
                Some("minutes"),
                "Must be whole minutes.",
            ),
            (C::BelowMin, Some("3"), "Must be at least 3."),
            (C::AboveMax, Some("9"), "Must be at most 9."),
            (C::TooShort, Some("2"), "Must be at least 2 characters."),
            (C::TooShort, Some("1"), "Can't be empty."),
            (C::TooLong, Some("5"), "Must be at most 5 characters."),
            (
                C::PatternMismatch,
                None,
                "Doesn't match the expected format.",
            ),
            (C::NotAllowed, None, "Choose one of the listed values."),
            (C::Unique, None, "Another object already has this value."),
            (
                C::ReferenceMissing,
                None,
                "The chosen object no longer exists. Choose another.",
            ),
            (C::NotEditable, None, "This field can't be changed."),
            (
                C::UnknownField,
                None,
                "This field is no longer available. Reload to continue.",
            ),
        ];
        let ctx = IssueContext {
            unit: Some("minutes"),
            ..IssueContext::default()
        };
        for (code, limit, want) in cases {
            assert_eq!(text::issue_message(&issue(code, limit), &ctx), want);
        }
        let reference = IssueContext {
            reference: true,
            ..IssueContext::default()
        };
        assert_eq!(
            text::issue_message(&issue(C::Required, None), &reference),
            "Choose an object."
        );
        let link = IssueContext {
            link_level: true,
            ..IssueContext::default()
        };
        assert_eq!(
            text::issue_message(&issue(C::NotAllowed, None), &link),
            "own"
        );
        assert_eq!(
            text::issue_message(&issue(C::ReferenceMissing, None), &link),
            "This object no longer exists."
        );
        let help = IssueContext {
            pattern_help: Some("letters only"),
            ..IssueContext::default()
        };
        assert_eq!(
            text::issue_message(&issue(C::PatternMismatch, None), &help),
            "Doesn't match the expected format: letters only."
        );
    }

    #[test]
    fn copy_editor_strings() {
        assert_eq!(text::char_counter(12, 200), "12 / 200");
        assert_eq!(text::clear_field("Title"), "Set Title to Not set");
        assert_eq!(text::stored_not_allowed("x"), "Stored: x (not allowed)");
        assert_eq!(
            text::duration_hint("minutes"),
            "Like 1h30m or 1h 30m. A plain number counts minutes."
        );
        assert_eq!(text::EDITED, "Edited");
        assert_eq!(text::LINK_EDITED, "Link edited");
        assert_eq!(text::NOT_SAVED_YET, "Not saved yet");
    }

    #[test]
    fn copy_create_not_allowed() {
        assert_eq!(
            text::CREATE_NOT_ALLOWED,
            "New objects can no longer be created in this table."
        );
    }

    #[test]
    fn copy_error_summary_heading() {
        assert_eq!(
            text::ERROR_SUMMARY_HEADING,
            "Nothing was saved. Fix the problems below and save again."
        );
    }

    #[test]
    fn copy_unsaved_count_singular_and_plural() {
        assert_eq!(text::unsaved_count(1), "1 unsaved change");
        assert_eq!(text::unsaved_count(3), "3 unsaved changes");
        assert_eq!(
            text::field_issue_line("Title", "Enter a value."),
            "Title: Enter a value."
        );
    }

    #[test]
    fn copy_picker_create_checklist_strings() {
        assert_eq!(text::table_empty("Books"), "Books has no objects.");
        assert_eq!(
            text::new_object_tooltip("Books"),
            "Open a blank form for a new object in Books"
        );
        assert_eq!(
            text::change_reference_tooltip(Some("author"), "Authors"),
            "Choose another author"
        );
        assert_eq!(
            text::change_reference_tooltip(None, "Authors"),
            "Choose another object in Authors"
        );
        assert_eq!(
            text::change_reference_tooltip(Some("  "), "Authors"),
            "Choose another object in Authors"
        );
        assert_eq!(
            text::choose_reference_tooltip(Some("author"), "Authors"),
            "Choose the author"
        );
        assert_eq!(
            text::choose_reference_tooltip(Some("  "), "Authors"),
            "Choose an object in Authors"
        );
        assert_eq!(
            text::choose_reference_tooltip(None, "Authors"),
            "Choose an object in Authors"
        );
        assert_eq!(
            text::checklist_no_match("Genres"),
            "No objects in Genres match"
        );
        assert_eq!(text::checklist_no_match("book"), "No objects in book match");
        assert_eq!(text::link_field_label("Role", "Ann"), "Role for Ann");
    }

    #[test]
    fn copy_delete_description_with_and_without_backup() {
        assert_eq!(
            text::delete_description("Books", 0),
            "This deletes it from Books. A backup of the database is saved first."
        );
        assert_eq!(
            text::delete_description("Books", 4),
            "This deletes it from Books and changes 4 other rows. A backup of the database is saved first."
        );
        assert_eq!(
            text::delete_description("Books", 1),
            "This deletes it from Books and changes 1 other row. A backup of the database is saved first."
        );
        assert_eq!(
            text::delete_description_backup_exists("Books", 4, "a.bak"),
            "This deletes it from Books and changes 4 other rows. This session's backup is a.bak."
        );
        assert_eq!(
            text::delete_description_backup_exists("Books", 0, "a.bak"),
            "This deletes it from Books. This session's backup is a.bak."
        );
        assert_eq!(text::at_least(5), "at least 5");
        assert_eq!(text::and_n_more(3), "and 3 more");
    }

    #[test]
    fn copy_impact_line_groups() {
        assert_eq!(
            text::impact_line(&group(OnDeleteAction::Cascade, 2)),
            "2 objects in Books (via Author): Dune, Emma"
        );
        let mut g = group(OnDeleteAction::SetNull, 3);
        g.table_display_name = "Loans".into();
        g.via = "Member".into();
        g.sample = vec!["a".into()];
        assert_eq!(
            text::impact_line(&g),
            "3 objects in Loans will have Member cleared: a, and 2 more"
        );
        let mut h = group(OnDeleteAction::Cascade, 2);
        h.hidden = true;
        h.table_display_name = "audit_log".into();
        h.via = "author_id".into();
        h.sample.clear();
        assert_eq!(text::impact_line(&h), "2 rows in audit_log (via author_id)");
        let mut one = group(OnDeleteAction::Restrict, 1);
        one.truncated = true;
        assert_eq!(
            text::impact_line(&one),
            "at least 1 object in Books (via Author): Dune, Emma"
        );
    }
}

mod copy_m12h {
    use fm_dbmanager::config::FieldMode;
    use fm_dbmanager::rules::FieldKind;
    use fm_dbmanager::session::ValueProblem;

    use super::super::text::{self, HintParts};
    use super::*;

    fn book_field(cx: &mut TestAppContext, column: &str) -> (fm_dbmanager::model::FieldView, bool) {
        let (_env, model, _) = started(cx);
        let view = read(cx, &model, |m| m.table_view("book").cloned()).unwrap();
        let editable = view.mode == TableMode::Editable;
        let f = view.fields.iter().find(|f| f.column == column).unwrap();
        (f.clone(), editable)
    }

    #[gpui::test]
    fn copy_sheet_tags(_cx: &mut TestAppContext) {
        assert_eq!(text::KEY_TAG, "Key");
        assert_eq!(text::SET_WHEN_CREATED_TAG, "Set when created");
    }

    #[gpui::test]
    fn copy_refby_title(_cx: &mut TestAppContext) {
        assert_eq!(
            text::refby_title("Books", "Author", 2),
            "Books \u{b7} via Author \u{b7} 2"
        );
        assert_eq!(
            text::refby_title("Books", "Author", 0),
            "Books \u{b7} via Author \u{b7} 0"
        );
    }

    #[gpui::test]
    fn copy_hint_line_order_and_parts(_cx: &mut TestAppContext) {
        let all = HintParts {
            help: Some("  Help.  "),
            min: Some("1"),
            max: Some("9"),
            max_length: Some(5),
            duration_unit: Some("minutes"),
            leave_empty: true,
        };
        assert_eq!(
            text::hint_line(&all).unwrap(),
            [
                "Help.".to_owned(),
                "1 to 9".to_owned(),
                "up to 5 characters".to_owned(),
                text::duration_hint("minutes"),
                text::HINT_LEAVE_EMPTY.to_owned(),
            ]
            .join(text::HINT_SEPARATOR)
        );
        let only = |p: HintParts<'_>| text::hint_line(&p);
        assert_eq!(
            only(HintParts {
                min: Some("1"),
                max: Some("9"),
                ..HintParts::default()
            })
            .as_deref(),
            Some("1 to 9")
        );
        assert_eq!(
            only(HintParts {
                min: Some("1"),
                ..HintParts::default()
            })
            .as_deref(),
            Some("at least 1")
        );
        assert_eq!(
            only(HintParts {
                max: Some("9"),
                ..HintParts::default()
            })
            .as_deref(),
            Some("at most 9")
        );
        assert_eq!(
            only(HintParts {
                help: Some("  \n"),
                ..HintParts::default()
            }),
            None
        );
        assert_eq!(only(HintParts::default()), None);
        assert_eq!(
            only(HintParts {
                duration_unit: Some("minutes"),
                ..HintParts::default()
            }),
            Some(text::duration_hint("minutes"))
        );
    }

    #[gpui::test]
    fn hint_parts_read_leave_empty_rule(cx: &mut TestAppContext) {
        let (mut f, _) = book_field(cx, "title");
        f.mode = FieldMode::Editable;
        f.kind = FieldKind::Text;
        f.rule.nullable = true;
        f.foreign_key = None;
        assert!(HintParts::read(&f, true).leave_empty);
        assert!(!HintParts::read(&f, false).leave_empty, "read-only table");
        for mode in [FieldMode::ReadOnly, FieldMode::CreateOnly] {
            let mut g = f.clone();
            g.mode = mode;
            assert!(!HintParts::read(&g, true).leave_empty, "{mode:?}");
        }
        let mut g = f.clone();
        g.rule.nullable = false;
        assert!(!HintParts::read(&g, true).leave_empty, "not nullable");
        let (author, _) = book_field(cx, "author_id");
        let mut g = f.clone();
        g.foreign_key = author.foreign_key;
        assert!(g.foreign_key.is_some());
        assert!(!HintParts::read(&g, true).leave_empty, "reference");
        for kind in [FieldKind::Bool, FieldKind::Blob] {
            let mut g = f.clone();
            g.kind = kind;
            assert!(!HintParts::read(&g, true).leave_empty, "{kind:?}");
        }
        let mut g = f;
        g.kind = FieldKind::Duration;
        assert!(HintParts::read(&g, true).duration_unit.is_none());
    }

    #[gpui::test]
    fn hint_line_matches_book_pages(cx: &mut TestAppContext) {
        let (f, editable) = book_field(cx, "pages");
        assert!(editable);
        assert_eq!(
            text::hint_line(&HintParts::read(&f, true)).as_deref(),
            Some("1 to 10000 \u{b7} Leave empty for not set")
        );
    }

    #[gpui::test]
    fn copy_problem_line(_cx: &mut TestAppContext) {
        let plain = text::problem_message(ValueProblem::NotBool, FieldKind::Bool, "2");
        assert_eq!(
            text::problem_line(ValueProblem::NotBool, FieldKind::Bool, "2", false),
            plain
        );
        assert_eq!(
            text::problem_line(ValueProblem::NotBool, FieldKind::Bool, "2", true),
            format!("{plain} {}", text::OTHER_FIELDS_CAN_BE_SAVED)
        );
    }
}

// ---- referenced by: its own error ----

type FailFlag = Arc<std::sync::atomic::AtomicBool>;

fn set_fail(flag: &FailFlag, on: bool) {
    flag.store(on, std::sync::atomic::Ordering::SeqCst);
}

/// Author 1 open, with 32 books; the referenced-by read fails while the flag
/// is set.
fn refs_flaky(cx: &mut TestAppContext) -> (Entity<DbmanagerModel>, FailFlag, String, FixtureEnv) {
    let (model, flag, _, _, rel, env) = refs_probe(cx);
    (model, flag, rel, env)
}

type CallCount = Arc<std::sync::atomic::AtomicUsize>;

/// As [`refs_flaky`], also returning the panic flag and the read counter.
fn refs_probe(
    cx: &mut TestAppContext,
) -> (
    Entity<DbmanagerModel>,
    FailFlag,
    FailFlag,
    CallCount,
    String,
    FixtureEnv,
) {
    let (model, flag, panic, calls, _offsets, rel, env) = refs_probe_offsets(cx);
    (model, flag, panic, calls, rel, env)
}

type Offsets = Arc<std::sync::Mutex<Vec<u32>>>;

/// As [`refs_probe`], also returning the offset of each referenced-by read.
fn refs_probe_offsets(
    cx: &mut TestAppContext,
) -> (
    Entity<DbmanagerModel>,
    FailFlag,
    FailFlag,
    CallCount,
    Offsets,
    String,
    FixtureEnv,
) {
    let env = loaded();
    let mut sql = String::new();
    for i in 0..30 {
        write!(
            sql,
            "INSERT INTO book (title, isbn, author_id) VALUES ('Extra {i:02}', '978100000{i:04}', 1);"
        )
        .unwrap();
    }
    env.exec(&sql);
    let flag = FailFlag::default();
    let panic = FailFlag::default();
    let calls = CallCount::default();
    let offsets = Offsets::default();
    let flaky = Flaky {
        inner: env.backend(),
        panic_list: false,
        fail_referencing: flag.clone(),
        panic_referencing: panic.clone(),
        referencing_calls: calls.clone(),
        referencing_offsets: offsets.clone(),
        fail_m2m: Arc::default(),
        panic_m2m: Arc::default(),
    };
    let (model, _) = start_boxed(cx, Box::new(flaky));
    idle(cx, &model);
    open_object(cx, &model, "author", 1);
    let relation = relation_to(cx, &model, "author", "book");
    (model, flag, panic, calls, offsets, relation, env)
}

fn ref_error(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>, rel: &str) -> bool {
    read(cx, model, |m| m.referenced_by(rel).unwrap().error.is_some())
}

#[gpui::test]
fn refby_failure_is_on_the_ref_list(cx: &mut TestAppContext) {
    let (model, flag, rel, _env) = refs_flaky(cx);
    set_fail(&flag, true);
    let gen = read(cx, &model, DbmanagerModel::error_generation);
    let _ = hint(cx, &model);
    act(cx, &model, |m, cx| m.open_referenced_by(&rel, cx));
    idle(cx, &model);
    assert!(ref_error(cx, &model, &rel));
    assert!(read(cx, &model, |m| m.error().is_none()));
    assert_eq!(read(cx, &model, DbmanagerModel::error_generation), gen);
    assert_ne!(hint(cx, &model), Some(FocusHint::ErrorBanner));
}

#[gpui::test]
fn refby_retry_clears_error(cx: &mut TestAppContext) {
    let (model, flag, rel, _env) = refs_flaky(cx);
    set_fail(&flag, true);
    act(cx, &model, |m, cx| m.open_referenced_by(&rel, cx));
    idle(cx, &model);
    assert!(ref_error(cx, &model, &rel));
    set_fail(&flag, false);
    act(cx, &model, |m, cx| m.retry_referenced_by(&rel, cx));
    assert!(!ref_error(cx, &model, &rel), "cleared when the read starts");
    idle(cx, &model);
    let list = read(cx, &model, |m| m.referenced_by(&rel).cloned()).unwrap();
    assert!(list.error.is_none());
    assert_eq!(list.items.len(), PAGE_SIZE as usize);
    assert_eq!(list.total, 32);
}

#[gpui::test]
fn refby_show_more_failure_keeps_items(cx: &mut TestAppContext) {
    let (model, flag, rel, _env) = refs_flaky(cx);
    act(cx, &model, |m, cx| m.open_referenced_by(&rel, cx));
    idle(cx, &model);
    set_fail(&flag, true);
    act(cx, &model, |m, cx| m.show_more_referenced_by(&rel, cx));
    idle(cx, &model);
    let list = read(cx, &model, |m| m.referenced_by(&rel).cloned()).unwrap();
    assert_eq!(list.items.len(), PAGE_SIZE as usize, "kept");
    assert!(list.error.is_some());
    assert!(read(cx, &model, |m| m.error().is_none()));
    set_fail(&flag, false);
    act(cx, &model, |m, cx| m.retry_referenced_by(&rel, cx));
    idle(cx, &model);
    let list = read(cx, &model, |m| m.referenced_by(&rel).cloned()).unwrap();
    assert_eq!(list.items.len(), 32);
    assert!(list.error.is_none());
}

#[gpui::test]
fn refby_retry_rereads_the_failed_offset(cx: &mut TestAppContext) {
    let (model, flag, _panic, _calls, offsets, rel, _env) = refs_probe_offsets(cx);
    let seen = || offsets.lock().unwrap().clone();
    set_fail(&flag, true);
    act(cx, &model, |m, cx| m.open_referenced_by(&rel, cx));
    idle(cx, &model);
    set_fail(&flag, false);
    act(cx, &model, |m, cx| m.retry_referenced_by(&rel, cx));
    idle(cx, &model);
    assert_eq!(seen(), vec![0, 0]);
    let list = read(cx, &model, |m| m.referenced_by(&rel).cloned()).unwrap();
    assert_eq!(list.items.len(), PAGE_SIZE as usize);
    set_fail(&flag, true);
    act(cx, &model, |m, cx| m.show_more_referenced_by(&rel, cx));
    idle(cx, &model);
    set_fail(&flag, false);
    act(cx, &model, |m, cx| m.retry_referenced_by(&rel, cx));
    idle(cx, &model);
    assert_eq!(seen(), vec![0, 0, PAGE_SIZE, PAGE_SIZE]);
    let list = read(cx, &model, |m| m.referenced_by(&rel).cloned()).unwrap();
    assert_eq!(list.items.len(), 32);
    assert!(list.error.is_none());
}

#[gpui::test]
fn retry_referenced_by_is_inert_without_error(cx: &mut TestAppContext) {
    use std::sync::atomic::Ordering::SeqCst;
    let (model, flag, _panic, calls, rel, _env) = refs_probe(cx);
    // Never opened.
    act(cx, &model, |m, cx| m.retry_referenced_by(&rel, cx));
    assert!(read(cx, &model, |m| m.referenced_by(&rel).is_none()
        && !m.loading()));
    assert_eq!(calls.load(SeqCst), 0);
    // Open, no error.
    act(cx, &model, |m, cx| m.open_referenced_by(&rel, cx));
    idle(cx, &model);
    assert_eq!(calls.load(SeqCst), 1);
    act(cx, &model, |m, cx| m.retry_referenced_by(&rel, cx));
    assert!(!read(cx, &model, |m| m
        .referenced_by(&rel)
        .unwrap()
        .loading));
    assert_eq!(calls.load(SeqCst), 1, "no read without an error");
    // Loading: the second retry starts nothing.
    set_fail(&flag, true);
    act(cx, &model, |m, cx| m.show_more_referenced_by(&rel, cx));
    idle(cx, &model);
    assert!(ref_error(cx, &model, &rel));
    assert_eq!(calls.load(SeqCst), 2);
    set_fail(&flag, false);
    act(cx, &model, |m, cx| {
        m.retry_referenced_by(&rel, cx);
        m.retry_referenced_by(&rel, cx);
    });
    assert!(read(cx, &model, |m| m.referenced_by(&rel).unwrap().loading));
    idle(cx, &model);
    assert_eq!(calls.load(SeqCst), 3, "one read, not two");
    assert_eq!(
        read(cx, &model, |m| m.referenced_by(&rel).unwrap().items.len()),
        32
    );
    // Closed after a failure.
    set_fail(&flag, true);
    act(cx, &model, |m, cx| m.open_referenced_by(&rel, cx));
    idle(cx, &model);
    assert!(ref_error(cx, &model, &rel));
    let before = calls.load(SeqCst);
    act(cx, &model, |m, cx| m.close_referenced_by(&rel, cx));
    act(cx, &model, |m, cx| m.retry_referenced_by(&rel, cx));
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.referenced_by(&rel).is_none()
        && !m.loading()));
    assert_eq!(calls.load(SeqCst), before, "closed: no read");
}

#[gpui::test]
fn refby_panic_is_unexpected_on_the_ref_list(cx: &mut TestAppContext) {
    let (model, _flag, panic, _calls, rel, _env) = refs_probe(cx);
    panic.store(true, std::sync::atomic::Ordering::SeqCst);
    let gen = read(cx, &model, DbmanagerModel::error_generation);
    act(cx, &model, |m, cx| m.open_referenced_by(&rel, cx));
    idle(cx, &model);
    let error = read(cx, &model, |m| m.referenced_by(&rel).unwrap().error.clone());
    assert!(
        matches!(error, Some(ViewError::Unexpected { .. })),
        "{error:?}"
    );
    assert!(read(cx, &model, |m| m.error().is_none()));
    assert_eq!(read(cx, &model, DbmanagerModel::error_generation), gen);
}

#[gpui::test]
fn save_failure_is_not_a_refby_error(cx: &mut TestAppContext) {
    let env = loaded();
    let (mut backend, _saves) = Recording::new(&env);
    backend.busy_once = true;
    let (model, _) = start_boxed(cx, Box::new(backend));
    idle(cx, &model);
    choose(cx, &model, "author");
    open_object(cx, &model, "author", 1);
    let rel = relation_to(cx, &model, "author", "book");
    act(cx, &model, |m, cx| m.open_referenced_by(&rel, cx));
    idle(cx, &model);
    type_in(cx, &model, "first_name", "Zed");
    save_and_idle(cx, &model);
    assert_eq!(error_kind(cx, &model), Some(DbmanagerErrorKind::Busy));
    let list = read(cx, &model, |m| m.referenced_by(&rel).cloned()).unwrap();
    assert!(list.error.is_none());
    assert!(list.items.len() > 1);
}

#[test]
fn shortcut_rows_use_keys_constants() {
    let all: [fm_ui::text::Keys; 15] = [
        text::OPEN_KEYS,
        text::RELOAD_KEYS,
        text::EDIT_CONFIG_KEYS,
        text::SHOW_PROBLEMS_KEYS,
        text::SAVE_KEYS,
        text::NEW_KEYS,
        text::SEARCH_KEYS,
        text::BACK_KEYS,
        text::FORWARD_KEYS,
        text::PANES_KEYS,
        text::LIST_KEYS,
        text::PAGE_KEYS,
        text::OPEN_ITEM_KEYS,
        text::DELETE_KEYS,
        text::ESCAPE_KEYS,
    ];
    assert_eq!(text::SHORTCUTS.len(), 15);
    for (row, keys) in text::SHORTCUTS.iter().zip(all) {
        assert_eq!(row.keys, keys);
        assert_eq!(row.dev_only, keys == text::EDIT_CONFIG_KEYS);
    }
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a, b, "every constant is used once");
        }
    }
}

#[test]
fn today_bound_rows_keep_their_keys() {
    use fm_ui::text::key_hint;
    let hints: Vec<String> = [
        text::OPEN_KEYS,
        text::RELOAD_KEYS,
        text::SHOW_PROBLEMS_KEYS,
        text::SEARCH_KEYS,
        text::BACK_KEYS,
        text::FORWARD_KEYS,
        text::PANES_KEYS,
    ]
    .into_iter()
    .map(key_hint)
    .collect();
    assert_eq!(
        hints,
        [
            "Ctrl+O",
            "F5 or Ctrl+R",
            "F8",
            "Ctrl+F",
            "Alt+Left",
            "Alt+Right",
            "F6 or Shift+F6"
        ]
    );
}

// ---- many-to-many: its own error ----

/// Book 1 open with a `Flaky` backend; returns the model and the two flags.
fn m2m_flaky(cx: &mut TestAppContext) -> (Entity<DbmanagerModel>, FailFlag, FailFlag) {
    let env = loaded();
    let fail = FailFlag::default();
    let panic = FailFlag::default();
    let flaky = Flaky {
        inner: env.backend(),
        panic_list: false,
        fail_referencing: Arc::default(),
        panic_referencing: Arc::default(),
        referencing_calls: Arc::default(),
        referencing_offsets: Arc::default(),
        fail_m2m: fail.clone(),
        panic_m2m: panic.clone(),
    };
    let (model, _) = start_boxed(cx, Box::new(flaky));
    idle(cx, &model);
    choose(cx, &model, "book");
    (model, fail, panic)
}

fn m2m_state(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) -> super::model::M2mState {
    read(cx, model, |m| m.m2m(GENRES).cloned()).expect("the genres relation")
}

#[gpui::test]
fn m2m_failure_is_on_the_m2m_state(cx: &mut TestAppContext) {
    let (model, fail, _) = m2m_flaky(cx);
    set_fail(&fail, true);
    let gen = read(cx, &model, DbmanagerModel::error_generation);
    let _ = hint(cx, &model);
    open_object(cx, &model, "book", 1);
    let state = m2m_state(cx, &model);
    assert!(
        matches!(
            state.error,
            Some(ViewError::Dbmanager { ref error, .. }) if error.kind == DbmanagerErrorKind::Busy
        ),
        "{:?}",
        state.error
    );
    assert!(read(cx, &model, |m| m.error().is_none()));
    assert_eq!(read(cx, &model, DbmanagerModel::error_generation), gen);
    assert_ne!(hint(cx, &model), Some(FocusHint::ErrorBanner));
}

#[gpui::test]
fn m2m_retry_clears_error(cx: &mut TestAppContext) {
    let (model, fail, _) = m2m_flaky(cx);
    set_fail(&fail, true);
    open_object(cx, &model, "book", 1);
    assert!(m2m_state(cx, &model).error.is_some());
    set_fail(&fail, false);
    let state = m2m_state(cx, &model);
    act(cx, &model, |m, cx| {
        m.set_m2m_query(GENRES, &state.search, state.linked_only, state.offset, cx);
    });
    assert!(
        m2m_state(cx, &model).error.is_none(),
        "cleared at the start"
    );
    idle(cx, &model);
    let state = m2m_state(cx, &model);
    assert!(state.page.is_some());
    assert!(state.error.is_none());
}

#[gpui::test]
fn m2m_failure_keeps_the_last_page(cx: &mut TestAppContext) {
    let (model, fail, _) = m2m_flaky(cx);
    open_object(cx, &model, "book", 1);
    let first = m2m_state(cx, &model).page;
    assert!(first.is_some());
    set_fail(&fail, true);
    act(cx, &model, |m, cx| {
        m.set_m2m_query(GENRES, "", false, 0, cx);
    });
    idle(cx, &model);
    let state = m2m_state(cx, &model);
    assert_eq!(state.page, first);
    assert!(state.error.is_some());
}

#[gpui::test]
fn m2m_panic_is_unexpected_on_the_m2m_state(cx: &mut TestAppContext) {
    let (model, _, panic) = m2m_flaky(cx);
    panic.store(true, std::sync::atomic::Ordering::SeqCst);
    let gen = read(cx, &model, DbmanagerModel::error_generation);
    let _ = hint(cx, &model);
    open_object(cx, &model, "book", 1);
    let error = m2m_state(cx, &model).error;
    assert!(
        matches!(error, Some(ViewError::Unexpected { .. })),
        "{error:?}"
    );
    assert!(read(cx, &model, |m| m.error().is_none()));
    assert_eq!(read(cx, &model, DbmanagerModel::error_generation), gen);
    assert_ne!(hint(cx, &model), Some(FocusHint::ErrorBanner));
}

// ---- link-field reads and the link-field picker ----

fn started_with_reference_link(
    cx: &mut TestAppContext,
) -> (FixtureEnv, Entity<DbmanagerModel>, FakePlatform) {
    let env = loaded();
    env.add_reference_link_field();
    let (model, fake) = start(cx, &env);
    idle(cx, &model);
    (env, model, fake)
}

fn contribution_link_fields(
    cx: &mut TestAppContext,
    model: &Entity<DbmanagerModel>,
) -> Vec<fm_dbmanager::model::FieldView> {
    read(cx, model, |m| {
        m.table_view("book")
            .expect("the book view")
            .many_to_many
            .iter()
            .find(|s| s.relation == CONTRIB)
            .expect("the contribution side")
            .link_fields
            .clone()
    })
}

fn check_reference_link_fields(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) {
    let fields = contribution_link_fields(cx, model);
    let publisher = fields
        .iter()
        .find(|f| f.column == "publisher_id")
        .expect("the publisher link field");
    assert_eq!(publisher.display_name, "Publisher");
    assert_eq!(publisher.foreign_key.as_ref().unwrap().table, "publisher");
    assert!(publisher.required_on_create);
    let position = fields.iter().find(|f| f.column == "position").unwrap();
    assert_eq!(position.mode, fm_dbmanager::config::FieldMode::CreateOnly);
}

fn open_link_picker(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>, other: i64) {
    act(cx, model, |m, cx| {
        m.open_link_picker(CONTRIB, &rowid(other), "publisher_id", cx);
    });
    idle(cx, model);
}

fn picker_link(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) -> Option<PickerState> {
    read(cx, model, |m| m.picker().cloned())
}

fn contrib_publisher(env: &FixtureEnv, author: i64) -> i64 {
    db_count(
        env,
        &format!(
            "SELECT publisher_id FROM contribution WHERE book_id = 1 AND author_id = {author}"
        ),
    )
}

fn link_trigger(other: i64) -> FocusHint {
    FocusHint::LinkPickerTrigger {
        relation: CONTRIB.into(),
        other: rowid(other),
        field: "publisher_id".into(),
    }
}

#[gpui::test]
fn reference_link_fixture_resolves(cx: &mut TestAppContext) {
    let (env, model, _) = started_with_reference_link(cx);
    check_reference_link_fields(cx, &model);
    drop(model);

    // After the model started, followed by a full reload.
    let env2 = loaded();
    let (model, _) = start(cx, &env2);
    idle(cx, &model);
    env2.add_reference_link_field();
    act(cx, &model, DbmanagerModel::reload);
    idle(cx, &model);
    check_reference_link_fields(cx, &model);
    drop(env);
}

#[gpui::test]
fn link_picker_on_staged_add_picks_and_saves(cx: &mut TestAppContext) {
    let (env, model, _) = started_with_reference_link(cx);
    open_book(cx, &model, 1);
    toggle(cx, &model, CONTRIB, &rowid(3));
    let codes = read(cx, &model, |m| {
        m.staged_link(CONTRIB, &rowid(3))
            .unwrap()
            .issues("publisher_id")
            .iter()
            .map(|i| i.code)
            .collect::<Vec<_>>()
    });
    assert!(codes.contains(&FieldIssueCode::Required));
    assert!(!read(cx, &model, |m| m.draft().unwrap().links().can_save()));
    save_and_idle(cx, &model);
    assert_eq!(db_count(&env, "SELECT COUNT(*) FROM contribution"), 3);

    open_link_picker(cx, &model, 3);
    let picker = picker_link(cx, &model).expect("the picker");
    assert_eq!(picker.link, Some((CONTRIB.to_owned(), rowid(3))));
    assert_eq!(picker.field, "publisher_id");
    assert_eq!(picker.table, "publisher");
    assert_eq!(picker.items.len(), 2);
    hint(cx, &model);
    act(cx, &model, |m, cx| m.pick(rowid(2), cx));
    assert!(picker_link(cx, &model).is_none());
    assert_eq!(hint(cx, &model), Some(link_trigger(3)));
    assert!(read(cx, &model, |m| {
        let l = m.staged_link(CONTRIB, &rowid(3)).unwrap();
        l.changed("publisher_id")
            && matches!(
                l.input("publisher_id"),
                Some(Input::Reference(Some(p))) if p.key == rowid(2) && p.label == "Harbour Books"
            )
    }));
    save_and_idle(cx, &model);
    assert_eq!(contrib_publisher(&env, 3), 2);
}

#[gpui::test]
fn link_picker_on_existing_link_stages_update(cx: &mut TestAppContext) {
    let (env, model, _) = started_with_reference_link(cx);
    open_book(cx, &model, 1);
    let version = read(cx, &model, |m| {
        m.m2m(CONTRIB)
            .and_then(|s| s.page.as_ref())
            .and_then(|p| p.items.iter().find(|o| o.key == rowid(2)))
            .and_then(|o| o.link_version.clone())
    });
    open_link_picker(cx, &model, 2);
    assert!(picker_link(cx, &model).is_some());
    act(cx, &model, |m, cx| m.pick(rowid(1), cx));
    assert!(
        read(cx, &model, |m| m.staged_link(CONTRIB, &rowid(2)).is_none()),
        "the stored publisher stages nothing"
    );
    open_link_picker(cx, &model, 2);
    act(cx, &model, |m, cx| m.pick(rowid(2), cx));
    let staged_version = read(cx, &model, |m| {
        m.staged_link(CONTRIB, &rowid(2))
            .and_then(|l| l.version().map(str::to_owned))
    });
    assert!(staged_version.is_some());
    assert_eq!(staged_version, version);
    save_and_idle(cx, &model);
    assert_eq!(contrib_publisher(&env, 2), 2);
}

#[gpui::test]
fn clear_link_reference_needs_nullable(cx: &mut TestAppContext) {
    let (_env, model, _) = started_with_reference_link(cx);
    open_book(cx, &model, 1);
    toggle(cx, &model, CONTRIB, &rowid(3));
    open_link_picker(cx, &model, 3);
    act(cx, &model, |m, cx| m.pick(rowid(2), cx));
    act(cx, &model, |m, cx| {
        m.clear_link_reference(CONTRIB, &rowid(3), "publisher_id", cx);
    });
    assert!(read(cx, &model, |m| matches!(
        m.staged_link(CONTRIB, &rowid(3)).unwrap().input("publisher_id"),
        Some(Input::Reference(Some(p))) if p.key == rowid(2)
    )));
}

#[gpui::test]
fn link_picker_refused_on_create_only_fk_of_existing_link(cx: &mut TestAppContext) {
    let env = loaded();
    env.add_reference_link_field();
    let text = std::fs::read_to_string(&env.config).unwrap();
    let edited = text.replacen(
        "[tables.contribution.fields.publisher_id]\n",
        "[tables.contribution.fields.publisher_id]\nmode = \"create-only\"\n",
        1,
    );
    assert_ne!(text, edited);
    std::fs::write(&env.config, edited).unwrap();
    let (model, _) = start(cx, &env);
    idle(cx, &model);
    open_book(cx, &model, 1);

    open_link_picker(cx, &model, 2);
    assert!(
        picker_link(cx, &model).is_none(),
        "existing link, create-only"
    );
    open_link_picker(cx, &model, 1);
    assert!(picker_link(cx, &model).is_none(), "unlinked, not staged");
    toggle(cx, &model, CONTRIB, &rowid(3));
    open_link_picker(cx, &model, 3);
    assert!(picker_link(cx, &model).is_some(), "a staged add");
    act(cx, &model, DbmanagerModel::close_picker);

    // A row staged for removal (author 2 is linked): use the default config.
    let (_env2, model2, _) = started_with_reference_link(cx);
    open_book(cx, &model2, 1);
    toggle(cx, &model2, CONTRIB, &rowid(2));
    open_link_picker(cx, &model2, 2);
    assert!(picker_link(cx, &model2).is_none(), "staged for removal");

    // While a save runs the picker is gone.
    toggle(cx, &model2, CONTRIB, &rowid(2));
    toggle(cx, &model2, CONTRIB, &rowid(3));
    open_link_picker(cx, &model2, 3);
    act(cx, &model2, |m, cx| m.pick(rowid(1), cx));
    open_link_picker(cx, &model2, 3);
    assert!(picker_link(cx, &model2).is_some());
    act(cx, &model2, DbmanagerModel::save);
    assert!(picker_link(cx, &model2).is_none());
    assert_eq!(
        read(cx, &model2, DbmanagerModel::save_blocked_reason),
        Some(text::REASON_SAVING)
    );
    act(cx, &model2, |m, cx| {
        m.open_link_picker(CONTRIB, &rowid(3), "publisher_id", cx);
    });
    assert!(
        picker_link(cx, &model2).is_none(),
        "refused while the save runs"
    );
    idle(cx, &model2);
}

#[gpui::test]
fn link_picker_closes_when_reapply_restages_a_removal(cx: &mut TestAppContext) {
    let (env, model, _) = started_with_reference_link(cx);
    open_book(cx, &model, 1);
    toggle(cx, &model, CONTRIB, &rowid(2));
    env.exec("UPDATE contribution SET role = 'translator' WHERE book_id = 1 AND author_id = 2");
    save_and_idle(cx, &model);
    let conflict = read(cx, &model, |m| m.link_conflict(CONTRIB).cloned()).expect("conflict");
    assert_eq!(conflict.rebased.outcome, RebaseOutcome::Staged);
    assert!(read(cx, &model, |m| m
        .staged_link(CONTRIB, &rowid(2))
        .is_none()));
    open_link_picker(cx, &model, 2);
    assert!(picker_link(cx, &model).is_some());
    hint(cx, &model);
    act(cx, &model, |m, cx| m.reapply_link(CONTRIB, cx));
    let stage = read(cx, &model, |m| {
        m.staged_link(CONTRIB, &rowid(2))
            .map(super::draft::StagedLink::stage)
    });
    assert_eq!(stage, Some(LinkStage::Remove));
    assert!(picker_link(cx, &model).is_none());
    assert_eq!(hint(cx, &model), Some(link_trigger(2)));
}

#[gpui::test]
fn link_picker_stays_under_the_delete_dialog(cx: &mut TestAppContext) {
    let (_env, model, _) = started_with_reference_link(cx);
    open_book(cx, &model, 1);
    open_link_picker(cx, &model, 2);
    assert!(picker_link(cx, &model).is_some());
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    assert!(read(cx, &model, |m| m.delete_state().is_some()));
    assert!(picker_link(cx, &model).is_some());
    act(cx, &model, |m, cx| {
        m.set_m2m_query(CONTRIB, "", false, 0, cx);
    });
    idle(cx, &model);
    assert!(picker_link(cx, &model).is_some());
    act(cx, &model, DbmanagerModel::cancel_delete);
    assert!(read(cx, &model, |m| m.delete_state().is_none()));
    assert!(picker_link(cx, &model).is_some());
    act(cx, &model, |m, cx| m.pick(rowid(2), cx));
    let stage = read(cx, &model, |m| {
        m.staged_link(CONTRIB, &rowid(2))
            .map(super::draft::StagedLink::stage)
    });
    assert_eq!(stage, Some(LinkStage::Update));

    act(cx, &model, |m, cx| m.undo_link(CONTRIB, &rowid(2), cx));
    open_link_picker(cx, &model, 2);
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    act(cx, &model, |m, cx| {
        m.set_m2m_query(CONTRIB, "Castellan", false, 0, cx);
    });
    idle(cx, &model);
    assert!(picker_link(cx, &model).is_none());
}

#[gpui::test]
fn link_picker_closes_when_its_link_loses_the_editor(cx: &mut TestAppContext) {
    let (_env, model, _) = started_with_reference_link(cx);
    open_book(cx, &model, 1);

    // (a) undo of a staged add.
    toggle(cx, &model, CONTRIB, &rowid(3));
    open_link_picker(cx, &model, 3);
    assert!(picker_link(cx, &model).is_some());
    hint(cx, &model);
    act(cx, &model, |m, cx| m.undo_link(CONTRIB, &rowid(3), cx));
    assert!(picker_link(cx, &model).is_none());
    assert_eq!(hint(cx, &model), Some(link_trigger(3)));

    // (b) a linked row ticked off.
    open_link_picker(cx, &model, 2);
    assert!(picker_link(cx, &model).is_some());
    toggle(cx, &model, CONTRIB, &rowid(2));
    assert!(picker_link(cx, &model).is_none());
    toggle(cx, &model, CONTRIB, &rowid(2));

    // (c) the page no longer holds the unstaged row.
    open_link_picker(cx, &model, 2);
    assert!(picker_link(cx, &model).is_some());
    act(cx, &model, |m, cx| {
        m.set_m2m_query(CONTRIB, "Castellan", false, 0, cx);
    });
    idle(cx, &model);
    assert!(picker_link(cx, &model).is_none());

    // (d) a staged row stays when it leaves the page.
    toggle(cx, &model, CONTRIB, &rowid(3));
    open_link_picker(cx, &model, 3);
    act(cx, &model, |m, cx| {
        m.set_m2m_query(CONTRIB, "Okafor", false, 0, cx);
    });
    idle(cx, &model);
    assert!(picker_link(cx, &model).is_some());

    // (f) close_picker hints the link trigger.
    hint(cx, &model);
    act(cx, &model, DbmanagerModel::close_picker);
    assert_eq!(hint(cx, &model), Some(link_trigger(3)));

    // (e) discard closes it.
    open_link_picker(cx, &model, 3);
    assert!(picker_link(cx, &model).is_some());
    act(cx, &model, DbmanagerModel::discard);
    assert!(picker_link(cx, &model).is_none());
}

#[gpui::test]
fn link_errors_attach_to_rows_with_link_fields(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 1);
    toggle(cx, &model, CONTRIB, &rowid(3));
    env.exec("DELETE FROM contribution WHERE author_id = 3; DELETE FROM author WHERE id = 3");
    save_and_idle(cx, &model);
    assert_eq!(hint(cx, &model), Some(FocusHint::ErrorSummary));
    assert!(read(cx, &model, |m| m.error().is_none()), "no banner");
    let codes = read(cx, &model, |m| {
        m.staged_link(CONTRIB, &rowid(3))
            .unwrap()
            .link_issues()
            .iter()
            .map(|i| i.code)
            .collect::<Vec<_>>()
    });
    assert_eq!(codes, vec![FieldIssueCode::ReferenceMissing]);
    let summary = read(cx, &model, |m| m.draft().unwrap().links().summary());
    assert_eq!(summary.len(), 1);
    assert_eq!(summary[0].other, rowid(3));
    assert_eq!(summary[0].issues.len(), 1);
    assert_eq!(summary[0].fields.len(), 0);
    assert!(dirty(cx, &model));
}

// ---- M21: sections, linked objects, reload notices ----

fn group(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>, rel: &str) -> LinkGroup {
    read(cx, model, |m| m.link_group(rel))
}

fn addable(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) -> Vec<String> {
    read(cx, model, |m| {
        m.addable_relations()
            .iter()
            .map(|v| v.relation.clone())
            .collect()
    })
}

fn linked_labels(
    cx: &mut TestAppContext,
    model: &Entity<DbmanagerModel>,
    rel: &str,
) -> Vec<String> {
    read(cx, model, |m| {
        m.linked_list(rel)
            .map_or_default(|l| l.items.iter().map(|i| i.label.clone()).collect())
    })
}

#[gpui::test]
fn link_counts_and_changed_fields_sum_to_dirty_count(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 2);
    type_in(cx, &model, "title", "Changed");
    toggle(cx, &model, GENRES, &gk("poetry"));
    toggle(cx, &model, GENRES, &gk("fiction"));
    edit_link(cx, &model, CONTRIB, &rowid(3), "position", "5");
    assert_eq!(
        read(cx, &model, |m| m.link_counts(GENRES)),
        LinkCounts {
            linked: 2,
            to_add: 1,
            to_remove: 1,
            to_update: 0
        }
    );
    let contrib = read(cx, &model, |m| m.link_counts(CONTRIB));
    assert_eq!(contrib.to_update, 1);
    assert_eq!(contrib.linked, 1);
    let sum = read(cx, &model, |m| {
        let relations: Vec<String> = m
            .table_view("book")
            .unwrap()
            .many_to_many
            .iter()
            .map(|r| r.relation.clone())
            .collect();
        let links: usize = relations
            .iter()
            .map(|r| {
                let c = m.link_counts(r);
                c.to_add + c.to_remove + c.to_update
            })
            .sum();
        m.draft().unwrap().changed_columns().len() + links
    });
    assert_eq!(sum, read(cx, &model, DbmanagerModel::dirty_count));
    assert_eq!(sum, 4);
}

#[gpui::test]
fn saved_link_count_changes_only_with_a_read(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 2);
    let count = |cx: &mut TestAppContext| read(cx, &model, |m| m.saved_link_count(GENRES));
    assert_eq!(count(cx), Some(2));
    toggle(cx, &model, GENRES, &gk("poetry"));
    act(cx, &model, |m, cx| m.set_m2m_query(GENRES, "", true, 0, cx));
    idle(cx, &model);
    assert_eq!(count(cx), Some(2));
    save_and_idle(cx, &model);
    assert_eq!(count(cx), Some(3));
    act(cx, &model, |m, cx| m.new_object("book", cx));
    idle(cx, &model);
    assert_eq!(count(cx), None);
}

#[gpui::test]
fn link_groups_hide_view_and_edit(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 4);
    let relations: Vec<String> = read(cx, &model, |m| {
        m.table_view("book")
            .unwrap()
            .many_to_many
            .iter()
            .map(|r| r.relation.clone())
            .collect()
    });
    assert_eq!(group(cx, &model, GENRES), LinkGroup::Hidden);
    assert_eq!(group(cx, &model, CONTRIB), LinkGroup::Hidden);
    assert_eq!(addable(cx, &model), relations);

    open_book(cx, &model, 5);
    assert_eq!(group(cx, &model, GENRES), LinkGroup::Viewing);
    assert_eq!(group(cx, &model, CONTRIB), LinkGroup::Hidden);
    assert_eq!(addable(cx, &model), vec![CONTRIB.to_owned()]);
    // Narrow the page, as a user of the checklist might have.
    act(cx, &model, |m, cx| {
        m.set_m2m_query(CONTRIB, "x", true, 0, cx);
    });
    idle(cx, &model);
    let _ = hint(cx, &model);
    act(cx, &model, |m, cx| m.open_link_editor(CONTRIB, cx));
    idle(cx, &model);
    assert_eq!(group(cx, &model, CONTRIB), LinkGroup::Editing);
    assert_eq!(
        hint(cx, &model),
        Some(FocusHint::LinkEditor {
            relation: CONTRIB.to_owned()
        })
    );
    assert_eq!(addable(cx, &model), Vec::<String>::new());
    let state = read(cx, &model, |m| m.m2m(CONTRIB).cloned()).unwrap();
    assert!(!state.linked_only && state.search.is_empty() && state.offset == 0);
    act(cx, &model, |m, cx| m.close_link_editor(CONTRIB, cx));
    assert_eq!(group(cx, &model, CONTRIB), LinkGroup::Hidden);
    assert_eq!(
        hint(cx, &model),
        Some(FocusHint::LinkGroup {
            relation: CONTRIB.to_owned()
        })
    );
}

#[gpui::test]
fn link_editor_stays_open_while_changed_and_across_save_and_discard(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 5);
    act(cx, &model, |m, cx| m.open_link_editor(CONTRIB, cx));
    toggle(cx, &model, CONTRIB, &rowid(1));
    let _ = hint(cx, &model);
    act(cx, &model, |m, cx| m.close_link_editor(CONTRIB, cx));
    assert_eq!(group(cx, &model, CONTRIB), LinkGroup::Editing);
    assert_eq!(hint(cx, &model), None, "a refused Done raises no hint");
    act(cx, &model, DbmanagerModel::discard);
    assert_eq!(group(cx, &model, CONTRIB), LinkGroup::Editing);
    toggle(cx, &model, CONTRIB, &rowid(1));
    save_and_idle(cx, &model);
    assert_eq!(read(cx, &model, |m| m.saved_link_count(CONTRIB)), Some(1));
    assert_eq!(group(cx, &model, CONTRIB), LinkGroup::Editing);
    act(cx, &model, |m, cx| m.close_link_editor(CONTRIB, cx));
    assert_eq!(group(cx, &model, CONTRIB), LinkGroup::Viewing);
}

#[gpui::test]
fn staging_opens_the_editor(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 4);
    toggle(cx, &model, GENRES, &gk("fiction"));
    assert!(read(cx, &model, |m| m.link_editor_open(GENRES)));
    act(cx, &model, |m, cx| m.undo_link(GENRES, &gk("fiction"), cx));
    assert!(read(cx, &model, |m| m.link_editor_open(GENRES)));
    open_object(cx, &model, "book", 3);
    open_object(cx, &model, "book", 4);
    assert_eq!(group(cx, &model, GENRES), LinkGroup::Hidden);
}

#[gpui::test]
fn editor_survives_reload_and_closes_after_create(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 5);
    act(cx, &model, |m, cx| m.open_link_editor(CONTRIB, cx));
    act(cx, &model, DbmanagerModel::reload);
    idle(cx, &model);
    assert_eq!(group(cx, &model, CONTRIB), LinkGroup::Editing);

    act(cx, &model, |m, cx| m.new_object("book", cx));
    idle(cx, &model);
    for rel in [GENRES, CONTRIB] {
        assert_ne!(group(cx, &model, rel), LinkGroup::Editing);
    }
    fill_new_book(cx, &model, "9780000000208");
    act(cx, &model, |m, cx| m.open_link_editor(GENRES, cx));
    assert_eq!(group(cx, &model, GENRES), LinkGroup::Editing);
    toggle(cx, &model, GENRES, &gk("fiction"));
    save_and_idle(cx, &model);
    assert!(matches!(place(cx, &model), Place::Object { .. }));
    assert_eq!(read(cx, &model, |m| m.saved_link_count(GENRES)), Some(1));
    assert_eq!(group(cx, &model, GENRES), LinkGroup::Viewing);
}

#[gpui::test]
fn linked_list_pages_like_referenced_by(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 2);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    let list = read(cx, &model, |m| m.linked_list(GENRES).cloned()).expect("a list");
    assert!(list.open && !list.loading && list.error.is_none());
    assert_eq!(list.total, 2);
    let mut labels = linked_labels(cx, &model, GENRES);
    labels.sort();
    assert_eq!(labels, vec!["Fiction".to_owned(), "History".to_owned()]);
    // Everything is loaded: showing more and retrying do nothing.
    act(cx, &model, |m, cx| m.show_more_linked(GENRES, cx));
    act(cx, &model, |m, cx| m.retry_linked(GENRES, cx));
    assert!(read(cx, &model, |m| !m
        .linked_list(GENRES)
        .unwrap()
        .loading));
    act(cx, &model, |m, cx| m.close_linked(GENRES, cx));
    assert!(read(cx, &model, |m| m.linked_list(GENRES).is_none()));
    // Closed: both are no-ops.
    act(cx, &model, |m, cx| m.show_more_linked(GENRES, cx));
    act(cx, &model, |m, cx| m.retry_linked(GENRES, cx));
    assert!(read(cx, &model, |m| m.linked_list(GENRES).is_none()));

    // Reopen, then save an add: the list is read again.
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    toggle(cx, &model, GENRES, &gk("poetry"));
    save_and_idle(cx, &model);
    assert_eq!(linked_labels(cx, &model, GENRES).len(), 3);

    // No saved links, and the create form: nothing opens.
    open_book(cx, &model, 4);
    act(cx, &model, |m, cx| m.open_linked(CONTRIB, cx));
    assert!(read(cx, &model, |m| m.linked_list(CONTRIB).is_none()));
    act(cx, &model, |m, cx| m.new_object("book", cx));
    idle(cx, &model);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    assert!(read(cx, &model, |m| m.linked_list(GENRES).is_none()));
}

#[gpui::test]
fn read_only_relation_views_but_never_edits(cx: &mut TestAppContext) {
    let env = loaded();
    env.edit_config_genres_read_only();
    let (model, _) = start(cx, &env);
    idle(cx, &model);
    open_book(cx, &model, 1);
    assert_eq!(group(cx, &model, GENRES), LinkGroup::Viewing);
    let _ = hint(cx, &model);
    act(cx, &model, |m, cx| m.open_link_editor(GENRES, cx));
    assert!(!read(cx, &model, |m| m.link_editor_open(GENRES)));
    assert_eq!(hint(cx, &model), None);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    assert_eq!(
        linked_labels(cx, &model, GENRES),
        vec!["Fiction".to_owned()]
    );
    open_book(cx, &model, 4);
    assert_eq!(group(cx, &model, GENRES), LinkGroup::Hidden);
    let names = addable(cx, &model);
    assert!(!names.contains(&GENRES.to_owned()));
    assert!(names.contains(&CONTRIB.to_owned()));
}

#[gpui::test]
fn fail_closed_reload_drops_the_plain_notice(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 1);
    cx.update(|cx| model.update(cx, DbmanagerModel::inject_file_changed));
    idle(cx, &model);
    assert_eq!(
        read(cx, &model, DbmanagerModel::config_reload_kind),
        Some(ConfigReloadKind::Plain)
    );
    std::fs::write(&env.config, "this = [is not a config").unwrap();
    cx.update(|cx| model.update(cx, DbmanagerModel::config_file_changed));
    idle(cx, &model);
    assert!(snapshot(cx, &model).config_fail_closed.is_some());
    assert!(read(cx, &model, |m| m.notice().is_none()));
    assert_eq!(read(cx, &model, DbmanagerModel::config_reload_kind), None);
    act(cx, &model, DbmanagerModel::escape);
    assert!(read(cx, &model, |m| m.notice().is_none()));
}

#[gpui::test]
fn fail_closed_reload_keeps_dropped_edits_notice(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 1);
    type_in(cx, &model, "title", "Changed");
    std::fs::write(&env.config, "this = [is not a config").unwrap();
    cx.update(|cx| model.update(cx, DbmanagerModel::config_file_changed));
    idle(cx, &model);
    assert!(snapshot(cx, &model).config_fail_closed.is_some());
    assert_eq!(
        read(cx, &model, DbmanagerModel::config_reload_kind),
        Some(ConfigReloadKind::DroppedEdits)
    );
    let copy = read(cx, &model, DbmanagerModel::config_reloaded_notice).unwrap();
    assert!(copy.contains("title"), "{copy}");
}

#[gpui::test]
fn config_reload_kind_for_each_notice(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    assert_eq!(read(cx, &model, DbmanagerModel::config_reload_kind), None);
    open_book(cx, &model, 1);
    type_in(cx, &model, "pages", "400");
    cx.update(|cx| model.update(cx, DbmanagerModel::inject_file_changed));
    idle(cx, &model);
    assert_eq!(
        read(cx, &model, DbmanagerModel::config_reload_kind),
        Some(ConfigReloadKind::DroppedEdits)
    );
    // A different config with nothing edited: the plain notice.
    env.edit_config_genres_read_only();
    cx.update(|cx| model.update(cx, DbmanagerModel::config_file_changed));
    idle(cx, &model);
    assert_eq!(
        read(cx, &model, DbmanagerModel::config_reload_kind),
        Some(ConfigReloadKind::Plain)
    );
    // ObjectGone and ChangedWhileEditing are asserted in the tests that
    // already produce them.
}

// ---- M21: the viewing list's error, reopen and paging ----

fn linked_list_state(
    cx: &mut TestAppContext,
    model: &Entity<DbmanagerModel>,
) -> super::model::RefList {
    read(cx, model, |m| m.linked_list(GENRES).cloned()).expect("a linked list")
}

#[gpui::test]
fn linked_failure_is_on_the_linked_list(cx: &mut TestAppContext) {
    let (model, fail, _) = m2m_flaky(cx);
    open_object(cx, &model, "book", 2);
    set_fail(&fail, true);
    let gen = read(cx, &model, DbmanagerModel::error_generation);
    let _ = hint(cx, &model);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    let list = linked_list_state(cx, &model);
    assert!(list.open && !list.loading);
    assert_eq!(list.items.len(), 0);
    assert!(
        matches!(
            list.error,
            Some(ViewError::Dbmanager { ref error, .. }) if error.kind == DbmanagerErrorKind::Busy
        ),
        "{:?}",
        list.error
    );
    assert!(read(cx, &model, |m| m.error().is_none()));
    assert_eq!(read(cx, &model, DbmanagerModel::error_generation), gen);
    assert_ne!(hint(cx, &model), Some(FocusHint::ErrorBanner));
}

#[gpui::test]
fn linked_retry_clears_error(cx: &mut TestAppContext) {
    let (model, fail, _) = m2m_flaky(cx);
    open_object(cx, &model, "book", 2);
    set_fail(&fail, true);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    assert!(linked_list_state(cx, &model).error.is_some());
    set_fail(&fail, false);
    act(cx, &model, |m, cx| m.retry_linked(GENRES, cx));
    let list = linked_list_state(cx, &model);
    assert!(list.error.is_none(), "cleared when the read starts");
    assert!(list.loading);
    idle(cx, &model);
    let list = linked_list_state(cx, &model);
    assert!(list.error.is_none());
    assert_eq!(list.total, 2);
    let mut labels = linked_labels(cx, &model, GENRES);
    labels.sort();
    assert_eq!(labels, vec!["Fiction".to_owned(), "History".to_owned()]);
}

#[gpui::test]
fn linked_panic_is_unexpected_on_the_linked_list(cx: &mut TestAppContext) {
    let (model, _, panic) = m2m_flaky(cx);
    open_object(cx, &model, "book", 2);
    let gen = read(cx, &model, DbmanagerModel::error_generation);
    panic.store(true, std::sync::atomic::Ordering::SeqCst);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    let list = linked_list_state(cx, &model);
    assert!(
        matches!(list.error, Some(ViewError::Unexpected { .. })),
        "{:?}",
        list.error
    );
    assert!(read(cx, &model, |m| m.error().is_none()));
    assert_eq!(read(cx, &model, DbmanagerModel::error_generation), gen);
}

#[gpui::test]
fn linked_list_reopens_after_reload(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 2);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    act(cx, &model, DbmanagerModel::reload);
    idle(cx, &model);
    let list = linked_list_state(cx, &model);
    assert!(list.open && !list.loading && list.error.is_none());
    assert_eq!(list.items.len(), 2);
    // Never opened: stays closed.
    assert!(read(cx, &model, |m| m.linked_list(CONTRIB).is_none()));
}

#[gpui::test]
fn linked_list_does_not_reopen_when_its_links_are_gone(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    open_book(cx, &model, 5);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    assert_eq!(linked_labels(cx, &model, GENRES).len(), 1);
    env.exec("DELETE FROM book_genre WHERE book_id = 5;");
    act(cx, &model, DbmanagerModel::reload);
    idle(cx, &model);
    assert_eq!(read(cx, &model, |m| m.saved_link_count(GENRES)), Some(0));
    assert!(read(cx, &model, |m| m.linked_list(GENRES).is_none()));
    assert_eq!(group(cx, &model, GENRES), LinkGroup::Hidden);
}

/// Book 4 open with 30 genres linked to it; `m2m_options` fails while the
/// flag is set.
fn linked_flaky(cx: &mut TestAppContext) -> (Entity<DbmanagerModel>, FailFlag, FixtureEnv) {
    let env = loaded();
    let mut sql = String::new();
    for i in 0..30 {
        write!(
            sql,
            "INSERT INTO genre (code, name) VALUES ('extra-{i:02}', 'Extra {i:02}');\
             INSERT INTO book_genre (book_id, genre_code) VALUES (4, 'extra-{i:02}');"
        )
        .unwrap();
    }
    env.exec(&sql);
    let fail = FailFlag::default();
    let flaky = Flaky {
        inner: env.backend(),
        panic_list: false,
        fail_referencing: Arc::default(),
        panic_referencing: Arc::default(),
        referencing_calls: Arc::default(),
        referencing_offsets: Arc::default(),
        fail_m2m: fail.clone(),
        panic_m2m: Arc::default(),
    };
    let (model, _) = start_boxed(cx, Box::new(flaky));
    idle(cx, &model);
    choose(cx, &model, "book");
    open_object(cx, &model, "book", 4);
    (model, fail, env)
}

#[gpui::test]
fn show_more_linked_appends_the_next_page(cx: &mut TestAppContext) {
    let (model, _fail, _env) = linked_flaky(cx);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    let first = linked_list_state(cx, &model);
    assert_eq!(first.items.len(), PAGE_SIZE as usize);
    assert_eq!(first.total, 30);
    act(cx, &model, |m, cx| m.show_more_linked(GENRES, cx));
    idle(cx, &model);
    let all = linked_list_state(cx, &model);
    assert_eq!(all.items.len(), 30);
    assert_eq!(all.items[..first.items.len()], first.items[..]);
    let keys: std::collections::HashSet<_> = all.items.iter().map(|i| i.key.clone()).collect();
    assert_eq!(keys.len(), 30, "no duplicates");
    act(cx, &model, |m, cx| m.show_more_linked(GENRES, cx));
    assert!(!linked_list_state(cx, &model).loading);
}

#[gpui::test]
fn linked_retry_after_failed_reread_starts_over(cx: &mut TestAppContext) {
    let (model, fail, _env) = linked_flaky(cx);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    let first = linked_list_state(cx, &model);
    assert_eq!(first.items.len(), PAGE_SIZE as usize);
    assert_eq!(first.total, 30);
    let removed = first.items[0].key.clone();
    toggle(cx, &model, GENRES, &removed);
    set_fail(&fail, true);
    save_and_idle(cx, &model);
    let stale = linked_list_state(cx, &model);
    assert!(stale.error.is_some());
    assert_eq!(stale.items.len(), PAGE_SIZE as usize);
    set_fail(&fail, false);
    act(cx, &model, |m, cx| m.retry_linked(GENRES, cx));
    idle(cx, &model);
    let list = linked_list_state(cx, &model);
    assert!(list.error.is_none());
    assert_eq!(list.total, 29);
    assert_eq!(list.items.len(), PAGE_SIZE as usize);
    assert!(list.items.iter().all(|i| i.key != removed));
    let keys: std::collections::HashSet<_> = list.items.iter().map(|i| i.key.clone()).collect();
    assert_eq!(keys.len(), list.items.len(), "no duplicates");
}

#[gpui::test]
fn linked_show_more_failure_keeps_items(cx: &mut TestAppContext) {
    let (model, fail, _env) = linked_flaky(cx);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    assert_eq!(
        linked_list_state(cx, &model).items.len(),
        PAGE_SIZE as usize
    );
    set_fail(&fail, true);
    act(cx, &model, |m, cx| m.show_more_linked(GENRES, cx));
    idle(cx, &model);
    let list = linked_list_state(cx, &model);
    assert_eq!(list.items.len(), PAGE_SIZE as usize, "kept");
    assert!(list.error.is_some());
    assert!(read(cx, &model, |m| m.error().is_none()));
    set_fail(&fail, false);
    act(cx, &model, |m, cx| m.retry_linked(GENRES, cx));
    idle(cx, &model);
    let list = linked_list_state(cx, &model);
    assert_eq!(list.items.len(), 30);
    assert!(list.error.is_none());
}

mod copy_tooltips {
    use super::text;
    use fm_ui::text::TOOLTIP_MAX_CHARS;

    fn check(name: &str, s: &str) {
        assert!(!s.is_empty(), "{name} is empty");
        assert!(
            s.chars().count() <= TOOLTIP_MAX_CHARS,
            "{name} is longer than {TOOLTIP_MAX_CHARS}: {s}"
        );
        assert!(!s.ends_with('.'), "{name} ends with a period: {s}");
    }

    #[test]
    fn tooltip_copy_fits() {
        check("OPEN_TOOLTIP", text::OPEN_TOOLTIP);
        check("RECENT_TOOLTIP", text::RECENT_TOOLTIP);
        check("RELOAD_TOOLTIP", text::RELOAD_TOOLTIP);
        check("CLOSE_TOOLTIP", text::CLOSE_TOOLTIP);
        check("EDIT_CONFIG_TOOLTIP", text::EDIT_CONFIG_TOOLTIP);
        check("BUSY_RETRY_TOOLTIP", text::BUSY_RETRY_TOOLTIP);
        check("SCHEMA_RELOAD_TOOLTIP", text::SCHEMA_RELOAD_TOOLTIP);
        check("CONFIG_RELOAD_TOOLTIP", text::CONFIG_RELOAD_TOOLTIP);
        check("PROBLEMS_WHAT", text::PROBLEMS_WHAT);
        check("TABLES_WHAT", text::TABLES_WHAT);
        check("NO_BACK", text::NO_BACK);
        check("NO_FORWARD", text::NO_FORWARD);
        check("LIST_RETRY_TOOLTIP", text::LIST_RETRY_TOOLTIP);
        check("CLEAR_SEARCH_TOOLTIP", text::CLEAR_SEARCH_TOOLTIP);
        check("PREVIOUS_PAGE_TOOLTIP", text::PREVIOUS_PAGE_TOOLTIP);
        check("NEXT_PAGE_TOOLTIP", text::NEXT_PAGE_TOOLTIP);
        check("FIRST_PAGE", text::FIRST_PAGE);
        check("LAST_PAGE", text::LAST_PAGE);
        check("GONE_BACK_TOOLTIP", text::GONE_BACK_TOOLTIP);
        check(
            "CREATE_CLOSED_BACK_TOOLTIP",
            text::CREATE_CLOSED_BACK_TOOLTIP,
        );
        check("SHEET_RETRY_TOOLTIP", text::SHEET_RETRY_TOOLTIP);
        check("DELETE_TOOLTIP", text::DELETE_TOOLTIP);
        check("SAVE_TOOLTIP", text::SAVE_TOOLTIP);
        check("DISCARD_TOOLTIP", text::DISCARD_TOOLTIP);
        check("CREATE_TOOLTIP", text::CREATE_TOOLTIP);
        check("CANCEL_NEW_TOOLTIP", text::CANCEL_NEW_TOOLTIP);
        check("REAPPLY_TOOLTIP", text::REAPPLY_TOOLTIP);
        check("DISCARD_MINE_TOOLTIP", text::DISCARD_MINE_TOOLTIP);
        check("DELETE_CONFIRM_TOOLTIP", text::DELETE_CONFIRM_TOOLTIP);
        check("DELETE_CANCEL_TOOLTIP", text::DELETE_CANCEL_TOOLTIP);
        check("DELETE_CLOSE_TOOLTIP", text::DELETE_CLOSE_TOOLTIP);
        check("LEAVE_DISCARD_TOOLTIP", text::LEAVE_DISCARD_TOOLTIP);
        check("LEAVE_KEEP_TOOLTIP", text::LEAVE_KEEP_TOOLTIP);
        check("PICKER_RETRY_TOOLTIP", text::PICKER_RETRY_TOOLTIP);
        check("PICKER_MORE_TOOLTIP", text::PICKER_MORE_TOOLTIP);
        check("LIST_WHAT", text::LIST_WHAT);
        check("LIST_READ_RETRY_TOOLTIP", text::LIST_READ_RETRY_TOOLTIP);
        check("LINK_REAPPLY_TOOLTIP", text::LINK_REAPPLY_TOOLTIP);
        check("LINK_DISCARD_TOOLTIP", text::LINK_DISCARD_TOOLTIP);
        check("SUMMARY_ITEM_TOOLTIP", text::SUMMARY_ITEM_TOOLTIP);
        check("open_recent_tooltip", &text::open_recent_tooltip(""));
        check("crumb_tooltip", &text::crumb_tooltip(""));
        check(
            "show_more_tooltip",
            &text::show_more_tooltip(0).replace('0', ""),
        );
        check("back_tooltip", &text::back_tooltip(""));
        check("forward_tooltip", &text::forward_tooltip(""));
        check("new_object_tooltip", &text::new_object_tooltip(""));
        check("clear_field", &text::clear_field(""));
    }

    #[test]
    fn tooltip_copy_exact() {
        assert_eq!(text::OPEN_TOOLTIP, "Choose a SQLite database file to open");
        assert_eq!(text::RECENT_TOOLTIP, "Open a database you used recently");
        assert_eq!(
            text::RELOAD_TOOLTIP,
            "Read the config and the database again"
        );
        assert_eq!(text::CLOSE_TOOLTIP, "Close the open database");
        assert_eq!(
            text::EDIT_CONFIG_TOOLTIP,
            "Open the config in your editor (a starter if none)"
        );
        assert_eq!(text::BUSY_RETRY_TOOLTIP, "Send the refused request again");
        assert_eq!(
            text::SCHEMA_RELOAD_TOOLTIP,
            "Read the changed database structure"
        );
        assert_eq!(text::CONFIG_RELOAD_TOOLTIP, "Read the changed config now");
        assert_eq!(text::PROBLEMS_WHAT, "the config's problems");
        assert_eq!(text::TABLES_WHAT, "the list of tables");
        assert_eq!(text::NO_BACK, "Nothing to go back to");
        assert_eq!(text::NO_FORWARD, "Nothing to go forward to");
        assert_eq!(text::LIST_RETRY_TOOLTIP, "Read this page of the list again");
        assert_eq!(
            text::CLEAR_SEARCH_TOOLTIP,
            "Empty the search and list every object"
        );
        assert_eq!(
            text::PREVIOUS_PAGE_TOOLTIP,
            "Show the previous page of objects"
        );
        assert_eq!(text::NEXT_PAGE_TOOLTIP, "Show the next page of objects");
        assert_eq!(text::FIRST_PAGE, "This is the first page");
        assert_eq!(text::LAST_PAGE, "This is the last page");
        assert_eq!(text::GONE_BACK_TOOLTIP, "Go back to where you were");
        assert_eq!(
            text::CREATE_CLOSED_BACK_TOOLTIP,
            "Leave this form; nothing was created"
        );
        assert_eq!(text::SHEET_RETRY_TOOLTIP, "Read this object again");
        assert_eq!(
            text::DELETE_TOOLTIP,
            "See what deleting this object affects, then confirm"
        );
        assert_eq!(
            text::SAVE_TOOLTIP,
            "Write every change on this sheet in one step"
        );
        assert_eq!(
            text::DISCARD_TOOLTIP,
            "Put every field and link back as stored"
        );
        assert_eq!(text::CREATE_TOOLTIP, "Add the new object to the database");
        assert_eq!(
            text::CANCEL_NEW_TOOLTIP,
            "Close the form without creating anything"
        );
        assert_eq!(
            text::REAPPLY_TOOLTIP,
            "Keep your values over the newer stored ones"
        );
        assert_eq!(
            text::DISCARD_MINE_TOOLTIP,
            "Drop your values and show the stored ones"
        );
        assert_eq!(
            text::DELETE_CONFIRM_TOOLTIP,
            "Delete it and everything listed above"
        );
        assert_eq!(
            text::DELETE_CANCEL_TOOLTIP,
            "Close without deleting anything"
        );
        assert_eq!(text::DELETE_CLOSE_TOOLTIP, "Close this message");
        assert_eq!(
            text::LEAVE_DISCARD_TOOLTIP,
            "Drop the unsaved changes and go on"
        );
        assert_eq!(text::LEAVE_KEEP_TOOLTIP, "Stay here with your changes kept");
        assert_eq!(text::PICKER_RETRY_TOOLTIP, "Search again");
        assert_eq!(
            text::PICKER_MORE_TOOLTIP,
            "Add the next objects to this list"
        );
        assert_eq!(text::LIST_WHAT, "this list");
        assert_eq!(text::LIST_READ_RETRY_TOOLTIP, "Read this list again");
        assert_eq!(
            text::LINK_REAPPLY_TOOLTIP,
            "Stage your change to this link again"
        );
        assert_eq!(text::LINK_DISCARD_TOOLTIP, "Drop your change to this link");
        assert_eq!(text::SUMMARY_ITEM_TOOLTIP, "Go to this field");
        assert_eq!(text::open_recent_tooltip("/a/b.db"), "Open /a/b.db");
        assert_eq!(text::crumb_tooltip("Books"), "Show the list of Books");
        assert_eq!(text::show_more_tooltip(1), "Add 1 more object to this list");
        assert_eq!(
            text::show_more_tooltip(3),
            "Add 3 more objects to this list"
        );
    }

    #[test]
    fn delete_headings() {
        assert_eq!(text::BLOCKING_DELETE, "Blocking the delete");
        assert_eq!(text::THROUGH_BELOW, "(through the objects listed below)");
    }
}

// ---- M25: opening an object reads its table's list when none was read ----

/// The list of `table` is read, at its default state, and shows `key`.
fn assert_list_shows(
    cx: &mut TestAppContext,
    model: &Entity<DbmanagerModel>,
    table: &str,
    key: &ObjectKey,
) {
    let state = read(cx, model, |m| m.list_state(table).cloned()).expect("a list state");
    assert!(!state.loading && state.error.is_none());
    assert_eq!((state.search.as_str(), state.offset), ("", 0));
    let page = state.page.expect("a page");
    assert!(page.items.iter().any(|i| &i.key == key));
}

#[gpui::test]
fn linked_object_opens_its_tables_list(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 2);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    let key = read(cx, &model, |m| {
        m.linked_list(GENRES).unwrap().items[0].key.clone()
    });
    assert!(read(cx, &model, |m| m.list_state("genre").is_none()));
    act(cx, &model, |m, cx| m.open_object("genre", key.clone(), cx));
    idle(cx, &model);
    assert_list_shows(cx, &model, "genre", &key);
}

#[gpui::test]
fn follow_opens_the_targets_list(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_object(cx, &model, "book", 1);
    assert!(read(cx, &model, |m| m.list_state("publisher").is_none()));
    act(cx, &model, |m, cx| m.follow("publisher_id", cx));
    idle(cx, &model);
    let Place::Object { table, key, .. } = place(cx, &model) else {
        panic!("following opens the publisher");
    };
    assert_eq!(table, "publisher");
    assert_list_shows(cx, &model, "publisher", &key);
}

#[gpui::test]
fn object_entry_list_is_loading_until_read(cx: &mut TestAppContext) {
    let env = loaded();
    let handle = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    let (model, _) = start(cx, &env);
    handle.open();
    idle(cx, &model);
    handle.close();
    assert!(read(cx, &model, |m| m.list_state("publisher").is_none()));
    act(cx, &model, |m, cx| m.open_object("publisher", rowid(1), cx));
    cx.run_until_parked();
    let state = read(cx, &model, |m| m.list_state("publisher").cloned()).expect("a list state");
    assert!(state.loading);
    // The object's read was queued first: it answers before the list's.
    handle.release_one();
    cx.run_until_parked();
    assert!(read(cx, &model, |m| matches!(
        m.object(),
        Some(ObjectLoad::Loaded(_))
    )));
    assert!(read(cx, &model, |m| m
        .list_state("publisher")
        .unwrap()
        .loading));
    handle.open();
    idle(cx, &model);
    assert_list_shows(cx, &model, "publisher", &rowid(1));
}

#[gpui::test]
fn object_entry_keeps_an_existing_list_state(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    choose(cx, &model, "author");
    act(cx, &model, |m, cx| m.set_search("author", "Tomas", cx));
    idle(cx, &model);
    let before = read(cx, &model, |m| m.list_state("author").cloned()).unwrap();
    assert_eq!(before.search, "Tomas");
    let key = before.page.as_ref().unwrap().items[0].key.clone();
    act(cx, &model, |m, cx| m.open_object("author", key, cx));
    idle(cx, &model);
    let same = |cx: &mut TestAppContext| {
        let now = read(cx, &model, |m| m.list_state("author").cloned()).unwrap();
        // The whole state, `seq` included: a re-read would bump it.
        assert_eq!(now, before);
    };
    same(cx);
    open_object(cx, &model, "book", 1);
    act(cx, &model, DbmanagerModel::back);
    idle(cx, &model);
    same(cx);
}

// ---- M26: reading a failed object again ----

fn object_is(
    cx: &mut TestAppContext,
    model: &Entity<DbmanagerModel>,
    f: fn(&ObjectLoad) -> bool,
) -> bool {
    read(cx, model, |m| m.object().is_some_and(f))
}

fn busy_error(cx: &mut TestAppContext, model: &Entity<DbmanagerModel>) -> bool {
    read(cx, model, |m| {
        matches!(
            m.error(),
            Some(ViewError::Dbmanager { error, .. }) if error.kind == DbmanagerErrorKind::Busy
        )
    })
}

#[gpui::test]
fn failed_object_read_can_be_retried(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    env.fail_object_reads(1);
    open_object(cx, &model, "book", 1);
    assert!(object_is(cx, &model, |o| matches!(o, ObjectLoad::Failed)));
    assert!(busy_error(cx, &model));
    assert!(read(cx, &model, DbmanagerModel::can_retry_object));
    assert!(!read(cx, &model, DbmanagerModel::can_try_again));
    let (at, history) = (
        place(cx, &model),
        read(cx, &model, |m| m.history().to_vec()),
    );
    let _ = hint(cx, &model);
    act(cx, &model, DbmanagerModel::retry_object);
    idle(cx, &model);
    assert!(object_is(cx, &model, |o| matches!(
        o,
        ObjectLoad::Loaded(_)
    )));
    assert!(read(cx, &model, |m| m.error().is_none()));
    assert!(!read(cx, &model, DbmanagerModel::can_retry_object));
    // The label is filled in by the successful read; table and key stay.
    let (
        Place::Object {
            table: t0, key: k0, ..
        },
        Place::Object {
            table: t1, key: k1, ..
        },
    ) = (at, place(cx, &model))
    else {
        panic!("an object place");
    };
    assert_eq!((t0, k0), (t1, k1));
    assert_eq!(read(cx, &model, |m| m.history().len()), history.len());
    assert!(read(cx, &model, |m| m.draft().is_some()));
    assert_eq!(hint(cx, &model), Some(FocusHint::SheetHeading));
}

#[gpui::test]
fn retried_object_read_is_loading_until_read(cx: &mut TestAppContext) {
    let env = loaded();
    let handle = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    let (model, _) = start(cx, &env);
    handle.open();
    idle(cx, &model);
    env.fail_object_reads(1);
    act(cx, &model, |m, cx| m.open_object("book", rowid(1), cx));
    idle(cx, &model);
    assert!(read(cx, &model, DbmanagerModel::can_retry_object));
    handle.close();
    act(cx, &model, DbmanagerModel::retry_object);
    cx.run_until_parked();
    assert!(object_is(cx, &model, |o| matches!(o, ObjectLoad::Loading)));
    assert!(!read(cx, &model, DbmanagerModel::can_retry_object));
    handle.open();
    idle(cx, &model);
    assert!(object_is(cx, &model, |o| matches!(
        o,
        ObjectLoad::Loaded(_)
    )));
}

#[gpui::test]
fn retried_object_read_that_fails_again_stays_failed(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    env.fail_object_reads(2);
    open_object(cx, &model, "book", 1);
    let generation = read(cx, &model, DbmanagerModel::error_generation);
    act(cx, &model, DbmanagerModel::retry_object);
    idle(cx, &model);
    assert!(object_is(cx, &model, |o| matches!(o, ObjectLoad::Failed)));
    assert!(busy_error(cx, &model));
    assert!(read(cx, &model, DbmanagerModel::error_generation) > generation);
    assert!(read(cx, &model, DbmanagerModel::can_retry_object));
}

#[gpui::test]
fn retry_object_does_nothing_off_a_failed_sheet(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    // Armed, so any object read made by a retry would be spent and show.
    env.fail_object_reads(1);
    let check = |cx: &mut TestAppContext| {
        let before = (place(cx, &model), read(cx, &model, |m| m.object().cloned()));
        assert!(!read(cx, &model, DbmanagerModel::can_retry_object));
        act(cx, &model, DbmanagerModel::retry_object);
        idle(cx, &model);
        let after = (place(cx, &model), read(cx, &model, |m| m.object().cloned()));
        assert_eq!(before, after);
    };
    check(cx); // Tables
    choose(cx, &model, "book");
    check(cx); // Table
    act(cx, &model, |m, cx| m.new_object("book", cx));
    idle(cx, &model);
    check(cx);
    // New. Gone object: read book 1 once with the hook disarmed.
    env.fail_object_reads(0);
    open_object(cx, &model, "book", 1);
    assert!(object_is(cx, &model, |o| matches!(
        o,
        ObjectLoad::Loaded(_)
    )));
    env.fail_object_reads(1);
    check(cx); // Loaded
    env.exec("DELETE FROM contribution WHERE book_id = 1; DELETE FROM loan WHERE book_id = 1; DELETE FROM book WHERE id = 1;");
    env.fail_object_reads(0);
    act(cx, &model, DbmanagerModel::reload);
    idle(cx, &model);
    assert!(object_is(cx, &model, |o| matches!(o, ObjectLoad::Gone)));
    env.fail_object_reads(1);
    check(cx);
    // Gone. The armed failure is still unspent: no retry made a read.
    open_object(cx, &model, "book", 2);
    assert!(object_is(cx, &model, |o| matches!(o, ObjectLoad::Failed)));
}

#[gpui::test]
fn leaving_drops_a_retried_read(cx: &mut TestAppContext) {
    let env = loaded();
    let handle = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    let (model, _) = start(cx, &env);
    handle.open();
    idle(cx, &model);
    env.fail_object_reads(1);
    act(cx, &model, |m, cx| m.open_object("book", rowid(1), cx));
    idle(cx, &model);
    handle.close();
    act(cx, &model, DbmanagerModel::retry_object);
    cx.run_until_parked();
    act(cx, &model, |m, cx| m.choose_table("author", cx));
    handle.open();
    idle(cx, &model);
    assert_eq!(place(cx, &model), table("author"));
    assert!(read(cx, &model, |m| m.object().is_none()));
}

#[gpui::test]
fn fail_object_reads_counts_and_spares_other_reads(cx: &mut TestAppContext) {
    let (env, model, _) = started(cx);
    env.fail_object_reads(1);
    choose(cx, &model, "book");
    assert!(read(cx, &model, |m| m
        .list_state("book")
        .unwrap()
        .page
        .is_some()));
    open_object(cx, &model, "book", 1);
    assert!(object_is(cx, &model, |o| matches!(o, ObjectLoad::Failed)));
    open_object(cx, &model, "book", 2);
    assert!(object_is(cx, &model, |o| matches!(
        o,
        ObjectLoad::Loaded(_)
    )));
    env.fail_object_reads(1);
    let mut backend = env.backend();
    let key = rowid(1);
    backend.open(&env.db).expect("open the database");
    let first = backend.object("book", &key).expect_err("armed read fails");
    assert_eq!(first.kind, DbmanagerErrorKind::Busy);
    assert!(backend.object("book", &key).is_ok());
}

// ---- fixed backup name ----

fn fixture_backup_shown(name: &str) -> String {
    super::fixtures::shown_root()
        .join(format!(
            "library.db.{}{name}.bak",
            super::fixtures::FIXTURE_BACKUP_STAMP
        ))
        .to_string_lossy()
        .into_owned()
}

#[gpui::test]
fn fixture_backup_notice_is_fixed(cx: &mut TestAppContext) {
    let mut copies = Vec::new();
    for _ in 0..2 {
        let (_env, model, _) = started(cx);
        open_book(cx, &model, 1);
        type_in(cx, &model, "pages", "330");
        save_and_idle(cx, &model);
        let notice = read(cx, &model, |m| m.notice().cloned());
        let Some(Notice::Backup { path }) = notice else {
            panic!("expected the backup notice, got {notice:?}");
        };
        assert_eq!(path, fixture_backup_shown(""));
        let backup = snapshot(cx, &model).backup_path.expect("a backup");
        assert_eq!(
            backup.file_name().unwrap().to_string_lossy(),
            format!("library.db.{}.bak", super::fixtures::FIXTURE_BACKUP_STAMP)
        );
        copies.push(read(cx, &model, |m| m.notice().map(Notice::copy)).unwrap());
    }
    assert_eq!(copies[0], copies[1]);
}

#[gpui::test]
fn fixture_delete_notice_backup_is_fixed(cx: &mut TestAppContext) {
    let (_env, model, _) = member_recording(cx);
    open_object(cx, &model, "member", 2);
    act(cx, &model, DbmanagerModel::request_delete);
    idle(cx, &model);
    act(cx, &model, DbmanagerModel::confirm_delete);
    idle(cx, &model);
    let Some(Notice::Deleted { backup, .. }) = read(cx, &model, |m| m.notice().cloned()) else {
        panic!("expected the deleted notice");
    };
    assert_eq!(backup, Some(fixture_backup_shown("")));
}

#[test]
fn fixture_stamp_matches_time() {
    let at = std::time::UNIX_EPOCH + super::fixtures::FIXTURE_BACKUP_TIME;
    assert_eq!(
        super::fixtures::FIXTURE_BACKUP_STAMP,
        fm_core::time::utc_stamp(at)
    );
}

#[test]
fn only_fixtures_set_display_root_or_backup_time() {
    fn walk(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("read dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    walk(&root, &mut files);
    let allowed = root.join("tools/dbmanager/fixtures.rs");
    let mut bad = Vec::new();
    for file in files {
        if file == allowed {
            continue;
        }
        let text = std::fs::read_to_string(&file).expect("read source");
        if text.contains(concat!("with_", "backup_time"))
            || text.contains(concat!("with_", "display_root"))
        {
            bad.push(file);
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

// ---- followups M1: copy, notice paths, the starter reload ----

mod copy_followups {
    use super::*;
    use crate::tools::dbmanager::model::Notice;
    use fm_dbmanager::session::{ImpactGroup, OnDeleteAction};

    #[test]
    fn empty_hint_names_no_recent_list() {
        assert_eq!(
            text::EMPTY_HINT,
            "Open a SQLite database file, or drop one on the window."
        );
        assert!(!text::EMPTY_HINT.contains("below"));
    }

    #[test]
    fn choose_object_sentences_end_with_a_period() {
        assert_eq!(text::CHOOSE_OBJECT, "Choose an object from the list.");
        assert_eq!(
            text::CHOOSE_OBJECT_OR_NEW,
            "Choose an object from the list, or create a new one."
        );
    }

    fn link_group(table: &str, via: &str, count: u64, sample: &[&str]) -> ImpactGroup {
        ImpactGroup {
            table: "x".into(),
            table_display_name: table.into(),
            hidden: false,
            via: via.into(),
            action: OnDeleteAction::Cascade,
            count,
            depth: 1,
            truncated: false,
            sample: sample.iter().map(|s| (*s).to_owned()).collect(),
            links: true,
            link_data: false,
            blocks: false,
        }
    }

    #[test]
    fn impact_line_link_group_names_no_column() {
        assert_eq!(
            text::impact_line(&link_group(
                "Contributions",
                "author_id",
                1,
                &["Maps of Nowhere"]
            )),
            "1 link in Contributions: Maps of Nowhere"
        );
        assert_eq!(
            text::impact_line(&link_group("Genres", "book_id", 2, &["Fiction", "History"])),
            "2 links in Genres: Fiction, History"
        );
    }

    #[test]
    fn notice_sentence_and_path() {
        let backup = Notice::Backup {
            path: "a.bak".into(),
        };
        assert_eq!(backup.sentence(), text::BACKUP_SAVED);
        assert_eq!(backup.path(), Some("a.bak"));
        assert_eq!(backup.copy(), text::backup_notice("a.bak"));
        let starter = Notice::StarterCreated {
            display: "c.toml".into(),
        };
        assert_eq!(starter.sentence(), text::STARTER_CREATED);
        assert_eq!(starter.path(), Some("c.toml"));
        assert_eq!(starter.copy(), text::starter_created("c.toml"));
        let deleted = Notice::Deleted {
            label: "Dune".into(),
            related: 2,
            at_least: false,
            backup: Some("b.bak".into()),
        };
        assert_eq!(
            deleted.sentence(),
            format!(
                "{} {}",
                text::deleted_notice("Dune", 2, false, None),
                text::BACKUP_SAVED
            )
        );
        assert_eq!(deleted.path(), Some("b.bak"));
        assert_eq!(
            deleted.copy(),
            text::deleted_notice("Dune", 2, false, Some("b.bak"))
        );
        let plain = Notice::Deleted {
            label: "Dune".into(),
            related: 0,
            at_least: false,
            backup: None,
        };
        assert_eq!(plain.sentence(), plain.copy());
        assert_eq!(plain.path(), None);
        for n in [
            Notice::LinkAlreadyGone,
            Notice::ConfigReloaded { dropped: vec![] },
            Notice::DeleteConflict { label: "x".into() },
        ] {
            assert_eq!(n.sentence(), n.copy());
            assert_eq!(n.path(), None);
        }
    }

    #[test]
    fn backup_label_text() {
        assert_eq!(text::BACKUP_LABEL, "Backup:");
    }

    #[gpui::test]
    fn example_genre_has_a_display_name(cx: &mut TestAppContext) {
        let (_env, model, _fake) = started(cx);
        let name = read(cx, &model, |m| {
            m.table_view("genre").map(|t| t.display_name.clone())
        });
        assert_eq!(name.as_deref(), Some("Genres"));
    }

    #[gpui::test]
    fn edit_config_starter_reloads_the_config(cx: &mut TestAppContext) {
        use crate::app::dev_mode::DevMode;
        use fm_dbmanager::config::ConfigStatus;

        let env = FixtureEnv::new(DbmanagerFixture::ConfigMissing);
        let (model, _fake) = start(cx, &env);
        idle(cx, &model);
        cx.update(DevMode::init);
        cx.update(DevMode::toggle);
        act(cx, &model, DbmanagerModel::edit_config);
        idle(cx, &model);
        assert!(env.config.is_file());
        let status = read(cx, &model, |m| m.snapshot().map(|s| s.config.status));
        assert!(
            status.is_some_and(|s| s != ConfigStatus::Missing),
            "{status:?}"
        );
        let starter = |cx: &mut TestAppContext| {
            read(cx, &model, |m| {
                matches!(m.notice(), Some(Notice::StarterCreated { .. }))
            })
        };
        assert!(starter(cx));
        act(cx, &model, DbmanagerModel::config_file_changed);
        idle(cx, &model);
        assert!(starter(cx));
    }

    #[gpui::test]
    fn failed_starter_reload_does_not_stay_pending(cx: &mut TestAppContext) {
        use crate::app::dev_mode::DevMode;

        let env = FixtureEnv::new(DbmanagerFixture::ConfigMissing);
        let (mut backend, _saves) = Recording::new(&env);
        backend.panic_reload_config = true;
        let (model, _fake) = start_boxed(cx, Box::new(backend));
        idle(cx, &model);
        cx.update(DevMode::init);
        cx.update(DevMode::toggle);
        act(cx, &model, DbmanagerModel::edit_config);
        idle(cx, &model);
        assert!(
            read(cx, &model, |m| m.error().is_some()),
            "the reload failed"
        );
        assert!(!read(cx, &model, DbmanagerModel::starter_reload_pending));
    }
}

fn link_value_columns(values: &[fm_dbmanager::session::FieldValue]) -> Vec<&str> {
    values.iter().map(|v| v.column.as_str()).collect()
}

#[gpui::test]
fn viewing_list_keeps_link_values(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    act(cx, &model, |m, cx| m.open_linked(CONTRIB, cx));
    idle(cx, &model);
    let list = read(cx, &model, |m| m.linked_list(CONTRIB).cloned()).expect("a list");
    assert_eq!(list.items.len(), 1);
    assert_eq!(list.values.len(), list.items.len());
    let expected: Vec<String> = read(cx, &model, |m| {
        m.table_view("book")
            .unwrap()
            .many_to_many
            .iter()
            .find(|v| v.relation == CONTRIB)
            .unwrap()
            .link_fields
            .iter()
            .map(|f| f.column.clone())
            .collect()
    });
    assert_eq!(expected, vec!["role".to_owned(), "position".to_owned()]);
    let values = list.values_of(0);
    assert_eq!(link_value_columns(values), vec!["role", "position"]);
    assert_eq!(values[0].value, DbValue::Text("editor".into()));
    assert_eq!(values[1].value, DbValue::Null);
    assert!(list.values_of(1).is_empty(), "out of range");
}

#[gpui::test]
fn viewing_list_without_link_fields_has_empty_values(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 2);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    let list = linked_list_state(cx, &model);
    assert_eq!(list.items.len(), 2);
    assert_eq!(list.values.len(), list.items.len());
    assert!((0..2).all(|i| list.values_of(i).is_empty()));
}

#[gpui::test]
fn show_more_appends_link_values(cx: &mut TestAppContext) {
    let (model, _fail, _env) = linked_flaky(cx);
    act(cx, &model, |m, cx| m.open_linked(GENRES, cx));
    idle(cx, &model);
    let first = linked_list_state(cx, &model);
    assert_eq!(first.values.len(), PAGE_SIZE as usize);
    act(cx, &model, |m, cx| m.show_more_linked(GENRES, cx));
    idle(cx, &model);
    let all = linked_list_state(cx, &model);
    assert_eq!(all.items.len(), 30);
    assert_eq!(all.values.len(), all.items.len());
    assert_eq!(all.values[..first.values.len()], first.values[..]);
}

#[gpui::test]
fn referenced_by_list_has_no_values(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_object(cx, &model, "author", 1);
    let relation = relation_to(cx, &model, "author", "book");
    act(cx, &model, |m, cx| m.open_referenced_by(&relation, cx));
    idle(cx, &model);
    let list = read(cx, &model, |m| m.referenced_by(&relation).cloned()).unwrap();
    assert_ne!(list.items.len(), 0);
    assert_eq!(list.values.len(), 0);
    assert_eq!(list.values_of(0).len(), 0);
}

#[gpui::test]
fn link_values_follow_a_saved_edit(cx: &mut TestAppContext) {
    let (_env, model, _) = started(cx);
    open_book(cx, &model, 1);
    act(cx, &model, |m, cx| m.open_linked(CONTRIB, cx));
    idle(cx, &model);
    act(cx, &model, |m, cx| {
        m.edit_link_field(
            CONTRIB,
            &rowid(2),
            "role",
            EditorInput::Choice(Some("translator".into())),
            cx,
        );
    });
    save_and_idle(cx, &model);
    let list = read(cx, &model, |m| m.linked_list(CONTRIB).cloned()).expect("a list");
    assert_eq!(list.values.len(), list.items.len());
    assert_eq!(
        list.values_of(0)[0].value,
        DbValue::Text("translator".into())
    );
}

#[test]
fn copy_linked_values_line() {
    assert_eq!(text::linked_value("Role", "editor"), "Role: editor");
    assert_eq!(text::linked_values_line(&[]), None);
    assert_eq!(
        text::linked_values_line(&["Role: editor".to_owned(), "Position: 1".to_owned()]),
        Some("Role: editor \u{b7} Position: 1".to_owned())
    );
}
