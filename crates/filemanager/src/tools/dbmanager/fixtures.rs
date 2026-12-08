//! Fixture backends for the Database Manager: tests and the screenshot
//! harness. An in-memory fixture is not practical for `SQLite` views, so each
//! fixture is a real [`Core`] over a database built from the example schema in
//! a temp dir **the fixture creates** (never a user path), with the example
//! config as the config in the same temp dir. The dir is removed when the
//! backend (and every [`FixtureEnv`] clone) is dropped.
//!
//! Display paths are fake: the temp dir is shown as `C:\Fixture` (as
//! `/fixture` off Windows), through [`Core::with_display_root`]. Backups are
//! named with the fixed stamp `20260314T093000Z`, so the backup notice reads
//! `C:\Fixture\library.db.20260314T093000Z.bak`.
//!
//! **Edits.** Saves run on the `Worker` against the real database: a save
//! (and its first-write backup) takes a few milliseconds, like a read. A
//! scenario that shows a saved sheet, a backup notice, a refused save or the
//! conflict panel waits for the tag the resulting state draws after the Save
//! click: `db-notice` and `db-backup-line` (saved, with its backup), or
//! `db-conflict` (the conflict panel). The picker's first page is a read: the
//! scenario waits for `db-picker` and `db-picker-settled`.
//! [`DbmanagerFixture::ConflictOnSave`] makes the first `book` save conflict.
//! **Links and delete.** Staging a link (tick, untick, edit a link field) and
//! opening the delete confirmation need no wait beyond the click's own read:
//! the delete preview is a read (the scenarios wait for `dialog-title`). A
//! confirmed delete is a write like a save; no scenario confirms one yet, so
//! a scenario that does waits for a tag only the deleted state draws (the
//! list's last remaining row, `db-list-row-<n>`). The linked-objects list opens on
//! `db-add-link-item-0`, and a followed or changed reference shows as
//! `db-sheet-lookup` and `db-ref-now-author_id`.
//! [`DbmanagerFixture::LinkConflictOnSave`] makes the first save that carries
//! a change to the book's contributors meet a link another program changed
//! (add: the link appears; update or remove: the link row is rewritten), so
//! the save ends in the section's link-conflict notice (`db-notice`).
//! [`DbmanagerFixture::DeleteBlocked`] has `publisher` editable with
//! `allow_delete = true` while books still reference publishers
//! (`ON DELETE RESTRICT`): deleting one is a blocked delete.
//! The `dbmanager-config-reloaded` scenario injects the file-changed signal
//! (`ToolHooks::inject_file_changed`), which rewrites the temp config so book
//! `pages` is read-only, reloads and re-checks the draft; it waits for
//! `db-notice`.
//!
//! [`DbmanagerFixture::Diagnostics`] has a config with exactly one error and
//! one warning, and [`DbmanagerFixture::ReadonlyConfig`] one with a syntax
//! error, so everything is read-only with the reason; both answer like
//! `Loaded` (the scenarios wait for the loaded list's last row,
//! `db-list-row-<n>`).
//! The config-reloaded scenario goes through the watcher's own path
//! (`inject_file_changed` rewrites the config, then reloads it as the watcher
//! does). That path is: rewrite, a `reload_config` job, a snapshot job and the
//! re-check read. Edit config opens the file with the platform (the harness's
//! fake platform, so nothing opens); the scenario waits for `db-config-path`.
//!
//! **Timing** (the harness's `Step::WaitIdle` is a short fixed settle, not
//! idle detection). The first `session` call opens a tiny database and
//! introspects it, and every list or object read queries it, all on the
//! `Worker`: a few milliseconds each, not instant. A scenario that shows a
//! loaded list or object waits with `Step::WaitFor` on a tag the resulting
//! state draws (`db-header`, `db-list-row-<n>`, `db-sheet-title`,
//! `db-sheet-settled`, `db-sheet-new`). A `WaitFor` directly after the step
//! that starts a read never sees the frame from before that step: the harness
//! forces a frame begun after the wait. A state that arrives on the `Worker`
//! can still be later than that frame, so the tag must be one only that state
//! draws. [`DbmanagerFixture::Empty`] opens nothing and answers within the
//! settle (`db-config-missing`). [`DbmanagerFixture::EmptyRecent`]'s first
//! `session` call opens and closes the example database (a few milliseconds:
//! the scenario waits for `db-empty-recent-0` after `SelectTool`).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use fm_core::AppDirs;
use fm_dbmanager::session::{
    DeleteImpact, DeleteResult, ListQuery, M2mPage, M2mQuery, ObjectKey, ObjectPage, ObjectView,
    SaveRequest, SaveResult,
};
use fm_dbmanager::tool::{Core, DbmanagerError, DbmanagerErrorKind, DbmanagerSnapshot};

use super::backend::{DbmanagerBackend, RealDbmanager};

use super::sample_data::{EXAMPLE_CONFIG, SCHEMA};

/// The example config with `publisher` editable and deletable.
static DELETE_BLOCKED_CONFIG: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    let text = EXAMPLE_CONFIG.replacen(
        "mode = \"pickable\"",
        "mode = \"editable\"\nallow_delete = true",
        1,
    );
    assert_ne!(
        text, EXAMPLE_CONFIG,
        "the example config has the pickable line"
    );
    text
});

/// Which screenshot state a fixture starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DbmanagerFixture {
    /// No database, the example config: the empty state.
    Empty,
    /// Nothing open, the example config, and two recent databases
    /// (`library.db`, then `archive.db`): as after Close database.
    EmptyRecent,
    /// The example database was the most recent one and is restored open
    /// (`loaded`).
    Loaded,
    /// A restored database and no config file: everything editable, with the
    /// notice.
    ConfigMissing,
    /// A restored database and a config that cannot be used: everything
    /// read-only, with the reason.
    ConfigFailClosed,
    /// The most recent database is gone: nothing is open, the state warning
    /// says which and why.
    StateWarning,
    /// As `Loaded`, but another program changes the saved book (its revision)
    /// just before the first save reaches the database, so that save ends in
    /// the conflict panel. Only a `book` save is disturbed, once.
    ConflictOnSave,
    /// As `Loaded`, but another program changes the book's contributor link
    /// that the first save changes, so that save ends in a link conflict.
    LinkConflictOnSave,
    /// As `Loaded`, but `publisher` is editable and may be deleted, while a
    /// book still references it: deleting a publisher is blocked.
    DeleteBlocked,
    /// As `Loaded`, with a config holding exactly one error (an unknown table
    /// mode) and one warning (an entry for a table that does not exist).
    Diagnostics,
    /// As `Loaded`, with a config that has a syntax error: everything is
    /// read-only, with the reason.
    ReadonlyConfig,
}

/// The config of [`DbmanagerFixture::Diagnostics`].
const DIAGNOSTICS_CONFIG: &str =
    "version = 1\n\n[defaults]\ntable_mode = \"bogus\"\n\n[tables.ghost]\nmode = \"editable\"\n";

/// The config of [`DbmanagerFixture::ReadonlyConfig`].
const SYNTAX_ERROR_CONFIG: &str = "version = 1\n[tables\n";

/// A temp dir with a database, a config and a state folder, shared by the
/// backends made from it.
#[derive(Clone)]
pub struct FixtureEnv {
    dir: Arc<tempfile::TempDir>,
    /// The example database (it exists except in `StateWarning`).
    pub db: PathBuf,
    /// The app-wide config file (absent in `ConfigMissing`).
    pub config: PathBuf,
    dirs: AppDirs,
    /// Test hook: an `open` of this path on any backend of this env panics.
    panic_open_of: Arc<Mutex<Option<PathBuf>>>,
    /// Test hook: how many more `object` reads fail with `Busy` (0: none).
    fail_object_reads: Arc<AtomicUsize>,
}

/// The fixed time every fixture backup is named with (2026-03-14 09:30:00 UTC).
pub(super) const FIXTURE_BACKUP_TIME: Duration = Duration::from_secs(1_773_480_600);

/// The stamp of [`FIXTURE_BACKUP_TIME`] in a backup's name.
pub const FIXTURE_BACKUP_STAMP: &str = "20260314T093000Z";

pub(super) fn shown_root() -> PathBuf {
    PathBuf::from(if cfg!(windows) {
        r"C:\Fixture"
    } else {
        "/fixture"
    })
}

impl FixtureEnv {
    /// Builds the temp dir for `fixture`: the database from the example
    /// schema, the config, and (for the states that restore a database) the
    /// recent list naming it.
    ///
    /// # Panics
    /// If the temp dir or the database cannot be created.
    #[must_use]
    pub fn new(fixture: DbmanagerFixture) -> Self {
        let dir = tempfile::tempdir().expect("a temp dir for the fixture");
        let db = dir.path().join("library.db");
        let config = dir.path().join("dbmanager.toml");
        let dirs = AppDirs::at(dir.path().join("state"));
        rusqlite::Connection::open(&db)
            .and_then(|c| c.execute_batch(SCHEMA))
            .expect("the example database");
        let text = match fixture {
            DbmanagerFixture::Empty
            | DbmanagerFixture::EmptyRecent
            | DbmanagerFixture::Loaded
            | DbmanagerFixture::StateWarning
            | DbmanagerFixture::ConflictOnSave
            | DbmanagerFixture::LinkConflictOnSave => Some(EXAMPLE_CONFIG),
            DbmanagerFixture::DeleteBlocked => Some(DELETE_BLOCKED_CONFIG.as_str()),
            DbmanagerFixture::Diagnostics => Some(DIAGNOSTICS_CONFIG),
            DbmanagerFixture::ReadonlyConfig => Some(SYNTAX_ERROR_CONFIG),
            DbmanagerFixture::ConfigMissing => None,
            DbmanagerFixture::ConfigFailClosed => Some("version = 2\n"),
        };
        if let Some(text) = text {
            std::fs::write(&config, text).expect("the fixture config");
        }
        let env = Self {
            dir: Arc::new(dir),
            db,
            config,
            dirs,
            panic_open_of: Arc::new(Mutex::new(None)),
            fail_object_reads: Arc::new(AtomicUsize::new(0)),
        };
        if fixture == DbmanagerFixture::EmptyRecent {
            let archive = env.dir().join("archive.db");
            rusqlite::Connection::open(&archive)
                .and_then(|c| c.execute_batch(SCHEMA))
                .expect("the second example database");
            let mut core = env.core();
            core.open(&archive).expect("open the second database");
            core.open(&env.db).expect("open the example database");
        } else if fixture != DbmanagerFixture::Empty {
            // Remember the database as an earlier run would have.
            env.core().open(&env.db).expect("open the example database");
        }
        if fixture == DbmanagerFixture::StateWarning {
            std::fs::remove_file(&env.db).expect("remove the example database");
        }
        env
    }

    /// A fresh core over this env's state, as a new run would make.
    #[must_use]
    pub fn core(&self) -> Core {
        Core::new(&self.dirs, Some(self.config.clone()))
            .with_display_root(self.dir.path(), &shown_root())
            .with_backup_time(UNIX_EPOCH + FIXTURE_BACKUP_TIME)
    }

    /// A backend over a fresh core; it keeps the temp dir alive.
    #[must_use]
    pub fn backend(&self) -> FixtureDbmanager {
        FixtureDbmanager {
            real: RealDbmanager::with_core(self.core()),
            env: self.clone(),
            conflict_on_save: false,
            link_conflict_on_save: false,
            close_on_start: false,
        }
    }

    /// A backend over a core that has no config location.
    #[must_use]
    pub fn backend_without_config_path(&self) -> RealDbmanager {
        RealDbmanager::with_core(
            Core::new(&self.dirs, None)
                .with_display_root(self.dir.path(), &shown_root())
                .with_backup_time(UNIX_EPOCH + FIXTURE_BACKUP_TIME),
        )
    }

    /// Makes an `open` of `path` through a backend of this env panic.
    ///
    /// # Panics
    /// If the hook's lock is poisoned.
    pub fn panic_on_open_of(&self, path: &Path) {
        *self.panic_open_of.lock().unwrap() = Some(path.to_path_buf());
    }

    /// Makes the next `count` `object` reads through any backend of this env
    /// fail with a `Busy` error (another program holds a lock), without
    /// reaching the core; reads after that go through again. Only `object`
    /// is affected: not `list`, `m2m_options` or any write.
    pub fn fail_object_reads(&self, count: usize) {
        self.fail_object_reads.store(count, Ordering::SeqCst);
    }

    /// The temp dir.
    #[must_use]
    pub fn dir(&self) -> &Path {
        self.dir.path()
    }

    /// Rewrites the config so the book's `pages` field is read-only (the
    /// `dbmanager-config-reloaded` scenario).
    ///
    /// # Panics
    /// If the config cannot be written.
    pub fn edit_config_book_pages_read_only(&self) {
        let text = EXAMPLE_CONFIG.replacen(
            "[tables.book.fields.pages]\n",
            "[tables.book.fields.pages]\nmode = \"read-only\"\n",
            1,
        );
        assert_ne!(text, EXAMPLE_CONFIG, "the example config has the table");
        std::fs::write(&self.config, text).expect("the edited fixture config");
    }

    /// Rewrites the config so the book table is read-only: Books is still
    /// listed and browsable, and no book can be created, edited or deleted.
    ///
    /// # Panics
    /// If the config cannot be written.
    pub fn edit_config_book_read_only(&self) {
        let text = EXAMPLE_CONFIG.replacen(
            "[tables.book]\n",
            "[tables.book]\nmode = \"read-only\"\n",
            1,
        );
        assert_ne!(text, EXAMPLE_CONFIG, "the example config has the table");
        std::fs::write(&self.config, text).expect("the edited fixture config");
    }

    /// Rewrites the config so Genres (`book_genre`) is read-only from both
    /// sides: book 1 then has a read-only Genres relation with Fiction
    /// linked, book 4 a read-only one with none.
    ///
    /// Call it before the model starts, or follow it with
    /// `config_file_changed` (not `inject_file_changed`, which rewrites the
    /// config its own way).
    ///
    /// # Panics
    /// If the config cannot be written.
    pub fn edit_config_genres_read_only(&self) {
        let text = EXAMPLE_CONFIG.replacen(
            "[many_to_many.book_genre]\n",
            "[many_to_many.book_genre]\nmode = \"read-only\"\n",
            1,
        );
        assert_ne!(text, EXAMPLE_CONFIG, "the example config has the relation");
        std::fs::write(&self.config, text).expect("the edited fixture config");
    }

    /// Gives the `contribution` junction a required reference link field:
    /// `publisher_id INTEGER NOT NULL REFERENCES publisher(id)` (no default;
    /// existing links get publisher 1), shown as "Publisher", and makes its
    /// Position create-only. The config names the junction's pair
    /// (`columns = ["book_id", "author_id"]`), which a third FK requires.
    ///
    /// Call it before the model starts, or follow it with a full reload
    /// (`DbmanagerModel::reload`): the schema is read when a session opens,
    /// so a config-file reload alone does not see the new column.
    ///
    /// Not meant to be combined with `LinkConflictOnSave`: its
    /// `disturb_contributors` inserts a contribution row without
    /// `publisher_id`.
    ///
    /// # Panics
    /// If the database or the config cannot be changed.
    pub fn add_reference_link_field(&self) {
        self.exec(
            "BEGIN;
             CREATE TABLE contribution_new (
               book_id INTEGER NOT NULL REFERENCES book(id) ON DELETE CASCADE,
               author_id INTEGER NOT NULL REFERENCES author(id) ON DELETE CASCADE,
               role TEXT NOT NULL DEFAULT 'editor',
               position INTEGER,
               publisher_id INTEGER NOT NULL REFERENCES publisher(id),
               PRIMARY KEY (book_id, author_id)) WITHOUT ROWID;
             INSERT INTO contribution_new
               SELECT book_id, author_id, role, position, 1 FROM contribution;
             DROP TABLE contribution;
             ALTER TABLE contribution_new RENAME TO contribution;
             COMMIT;",
        );
        let mut text = std::fs::read_to_string(&self.config)
            .expect("the fixture has a config (use it with the example config's fixtures)");
        for (anchor, extra) in [
            (
                "[many_to_many.contribution]\n",
                "columns = [\"book_id\", \"author_id\"]\n",
            ),
            (
                "[tables.contribution.fields.position]\n",
                "mode = \"create-only\"\n",
            ),
        ] {
            let edited = text.replacen(anchor, &format!("{anchor}{extra}"), 1);
            assert_ne!(edited, text, "the config has {anchor:?}");
            text = edited;
        }
        text.push_str(
            "\n[tables.contribution.fields.publisher_id]\ndisplay_name = \"Publisher\"\n",
        );
        std::fs::write(&self.config, text).expect("the edited fixture config");
    }

    /// Runs `sql` on the database from a second connection (tests change
    /// data behind the model's back).
    ///
    /// # Panics
    /// If the SQL fails.
    pub fn exec(&self, sql: &str) {
        let conn = rusqlite::Connection::open(&self.db).expect("open the fixture database");
        conn.execute_batch("PRAGMA foreign_keys = OFF;")
            .expect("pragma");
        conn.execute_batch(sql).expect("fixture SQL");
    }
}

/// A [`DbmanagerBackend`] over a real core and a database in a temp dir of
/// its own.
pub struct FixtureDbmanager {
    real: RealDbmanager,
    env: FixtureEnv,
    conflict_on_save: bool,
    link_conflict_on_save: bool,
    /// `EmptyRecent`: the first `session` call closes what it opened.
    close_on_start: bool,
}

impl FixtureDbmanager {
    /// The fixture a screenshot state names.
    #[must_use]
    pub fn from_fixture(fixture: DbmanagerFixture) -> Self {
        let mut backend = FixtureEnv::new(fixture).backend();
        backend.conflict_on_save = fixture == DbmanagerFixture::ConflictOnSave;
        backend.link_conflict_on_save = fixture == DbmanagerFixture::LinkConflictOnSave;
        backend.close_on_start = fixture == DbmanagerFixture::EmptyRecent;
        backend
    }
}

impl FixtureDbmanager {
    /// Changes the first contributor link `request` touches behind its back:
    /// an added link appears, an edited or removed one is rewritten.
    fn disturb_contributors(&self, request: &SaveRequest) {
        let Some(ObjectKey::Rowid { value: book }) = &request.key else {
            return;
        };
        let book = book.parse::<i64>().unwrap_or(0);
        for change in request
            .links
            .iter()
            .filter(|c| c.relation == "m2m:contribution")
        {
            let touched = change
                .add
                .iter()
                .map(|a| (&a.other, true))
                .chain(change.update.iter().map(|u| (&u.other, false)))
                .chain(change.remove.iter().map(|r| (&r.other, false)))
                .next();
            if let Some((ObjectKey::Rowid { value }, add)) = touched {
                let author = value.parse::<i64>().unwrap_or(0);
                self.env.exec(&if add {
                    format!(
                        "INSERT INTO contribution (book_id, author_id, role) VALUES ({book}, {author}, 'editor')"
                    )
                } else {
                    format!(
                        "UPDATE contribution SET position = COALESCE(position, 0) + 1 WHERE book_id = {book} AND author_id = {author}"
                    )
                });
                return;
            }
        }
    }
}

impl DbmanagerBackend for FixtureDbmanager {
    fn session(&mut self) -> DbmanagerSnapshot {
        if std::mem::take(&mut self.close_on_start) {
            self.real.session();
            return self.real.close();
        }
        self.real.session()
    }

    fn open(&mut self, path: &Path) -> Result<DbmanagerSnapshot, DbmanagerError> {
        let hook = self.env.panic_open_of.lock().ok().and_then(|g| g.clone());
        assert!(hook.as_deref() != Some(path), "fixture open panicked");
        self.real.open(path)
    }

    fn open_recent(&mut self, index: usize) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.real.open_recent(index)
    }

    fn open_dropped(&mut self, paths: Vec<PathBuf>) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.real.open_dropped(paths)
    }

    fn reload(&mut self) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.real.reload()
    }

    fn reload_config(&mut self) -> DbmanagerSnapshot {
        self.real.reload_config()
    }

    fn edit_config_target(&mut self) -> Result<(PathBuf, bool), DbmanagerError> {
        self.real.edit_config_target()
    }

    fn close(&mut self) -> DbmanagerSnapshot {
        self.real.close()
    }

    fn list(&mut self, table: &str, query: &ListQuery) -> Result<ObjectPage, DbmanagerError> {
        self.real.list(table, query)
    }

    fn object(&mut self, table: &str, key: &ObjectKey) -> Result<ObjectView, DbmanagerError> {
        let counter = &self.env.fail_object_reads;
        let mut armed = false;
        loop {
            let left = counter.load(Ordering::SeqCst);
            if left == 0 {
                break;
            }
            if counter
                .compare_exchange(left, left - 1, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
            {
                armed = true;
                break;
            }
        }
        if armed {
            return Err(DbmanagerError::new(
                DbmanagerErrorKind::Busy,
                "the database is locked by another program",
            ));
        }
        self.real.object(table, key)
    }

    fn m2m_options(
        &mut self,
        table: &str,
        key: Option<&ObjectKey>,
        relation: &str,
        query: &M2mQuery,
    ) -> Result<M2mPage, DbmanagerError> {
        self.real.m2m_options(table, key, relation, query)
    }

    fn save(&mut self, request: SaveRequest) -> Result<SaveResult, DbmanagerError> {
        if request.table == "book" && std::mem::take(&mut self.conflict_on_save) {
            if let Some(ObjectKey::Rowid { value }) = &request.key {
                self.env.exec(&format!(
                    "UPDATE book SET revision = revision + 1 WHERE id = {}",
                    value.parse::<i64>().unwrap_or(0)
                ));
            }
        }
        if request.table == "book" && std::mem::take(&mut self.link_conflict_on_save) {
            self.disturb_contributors(&request);
        }
        self.real.save(request)
    }

    fn delete_preview(
        &mut self,
        table: &str,
        key: &ObjectKey,
    ) -> Result<DeleteImpact, DbmanagerError> {
        self.real.delete_preview(table, key)
    }

    fn delete(
        &mut self,
        table: &str,
        key: &ObjectKey,
        version: &str,
        token: &str,
        config_hash: &str,
    ) -> Result<DeleteResult, DbmanagerError> {
        self.real.delete(table, key, version, token, config_hash)
    }

    fn simulate_config_edit(&mut self) {
        self.env.edit_config_book_pages_read_only();
    }
}
