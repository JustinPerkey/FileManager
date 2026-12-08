//! `check_database`: every row against the config's limits, read-only.

use std::path::Path;

use super::*;
use crate::config::DiagnosticSeverity;
use crate::db::Database;
use crate::rules::FieldIssueCode as Code;
use crate::{
    check_config, check_database, escape_text, CheckError, CheckReport, Finding, OpenError,
    Violation,
};

type Outcome = (Result<CheckReport, CheckError>, Vec<Finding>);

fn run_at(db: &Path, cfg: &LoadedConfig) -> Outcome {
    let mut found = Vec::new();
    let r = check_database(db, cfg, &mut |f| found.push(f));
    (r, found)
}

fn run(f: &Fixture) -> Outcome {
    run_at(&f.db, &LoadedConfig::load(&f.cfg))
}

fn violations(found: &[Finding]) -> Vec<&Violation> {
    found
        .iter()
        .filter_map(|f| match f {
            Finding::Violation(v) => Some(v),
            Finding::ConfigError(_) => None,
        })
        .collect()
}

/// (object, field, code, value) of each violation.
fn summary(found: &[Finding]) -> Vec<(String, String, Code, Option<String>)> {
    violations(found)
        .into_iter()
        .map(|v| {
            (
                v.object.clone(),
                v.field.clone(),
                v.issue.code,
                v.value.clone(),
            )
        })
        .collect()
}

fn s(
    object: &str,
    field: &str,
    code: Code,
    value: Option<&str>,
) -> (String, String, Code, Option<String>) {
    (
        object.to_owned(),
        field.to_owned(),
        code,
        value.map(str::to_owned),
    )
}

fn listing(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

const LIMITS_SQL: &str = "
    CREATE TABLE pub(id INTEGER PRIMARY KEY, name TEXT);
    CREATE TABLE item(
      id INTEGER PRIMARY KEY, name TEXT, qty INTEGER, price REAL, flag INTEGER,
      dur INTEGER, code TEXT, kind TEXT, pub_id INTEGER REFERENCES pub(id));
    INSERT INTO pub VALUES (1, 'P');";

const LIMITS_TOML: &str = r#"
version = 1
[tables.item]
display_name = "Items"
label = "{name}"
[tables.item.fields.qty]
min = 1
max = 10
[tables.item.fields.price]
min = 0.5
max = 9.5
[tables.item.fields.flag]
type = "bool"
[tables.item.fields.dur]
type = "duration"
unit = "seconds"
min = "1m"
max = "1h"
[tables.item.fields.code]
min_length = 2
max_length = 4
pattern = '[a-z]+'
[tables.item.fields.kind]
allowed = [{ value = "a", label = "A" }, { value = "b", label = "B" }]
"#;

fn limits() -> Fixture {
    Fixture::new(LIMITS_SQL, Some(LIMITS_TOML))
}

#[test]
fn check_leaves_database_untouched() {
    let f = Fixture::example();
    let dir = f.db.parent().unwrap().to_owned();
    let bytes = std::fs::read(&f.db).unwrap();
    let before = listing(&dir);
    let (r, found) = run(&f);
    let report = r.unwrap();
    assert_eq!(std::fs::read(&f.db).unwrap(), bytes);
    assert_eq!(listing(&dir), before);
    assert_eq!(report.violations, violations(&found).len() as u64);
    // Reported to the reviewer: `cargo test -p fm-dbmanager check_leaves_database_untouched -- --nocapture`.
    eprintln!("example: {report:?} {found:#?}");
}

#[test]
fn open_read_only_creates_no_files() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path().join("t.db");
    rusqlite::Connection::open(&p)
        .unwrap()
        .execute_batch("CREATE TABLE t(id INTEGER PRIMARY KEY); INSERT INTO t VALUES (1);")
        .unwrap();
    let before = listing(tmp.path());
    let db = Database::open_read_only(&p).unwrap();
    assert_eq!(db.read_only_reason(), Some("opened read-only"));
    let n: i64 = db
        .conn()
        .query_row("SELECT count(*) FROM t", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 1);
    assert_eq!(listing(tmp.path()), before);
    drop(db);
    assert_eq!(listing(tmp.path()), before);

    let missing = tmp.path().join("missing.db");
    assert!(matches!(
        Database::open_read_only(&missing),
        Err(OpenError::NotAFile(_))
    ));
    assert!(!missing.exists());
}

#[test]
fn open_read_only_errors_match_open() {
    let tmp = tempfile::tempdir().unwrap();
    let junk = tmp.path().join("junk.db");
    std::fs::write(&junk, vec![b'x'; 4096]).unwrap();
    let cases = [
        Path::new("relative.db").to_path_buf(),
        tmp.path().join("missing.db"),
        tmp.path().to_path_buf(),
        junk,
    ];
    for p in cases {
        let a = Database::open(&p).unwrap_err();
        let b = Database::open_read_only(&p).unwrap_err();
        assert_eq!(
            std::mem::discriminant(&a),
            std::mem::discriminant(&b),
            "{p:?}: {a:?} vs {b:?}"
        );
    }
}

#[test]
fn check_wal_database_in_writable_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("t.db");
    let cfg = tmp.path().join("c.toml");
    std::fs::write(&cfg, "version = 1\n[tables.t.fields.n]\nmax = 5\n").unwrap();
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))
            .unwrap();
        c.execute_batch(
            "CREATE TABLE t(id INTEGER PRIMARY KEY, n INTEGER); INSERT INTO t VALUES (1, 9);",
        )
        .unwrap();
    }
    let bytes = std::fs::read(&db).unwrap();
    let (r, found) = run_at(&db, &LoadedConfig::load(&cfg));
    assert_eq!(r.unwrap().violations, 1);
    assert_eq!(violations(&found)[0].issue.code, Code::AboveMax);
    // What SQLite leaves behind once the connection is closed: the read-only
    // connection creates the WAL side files and cannot remove them.
    assert_eq!(
        listing(tmp.path()),
        ["c.toml", "t.db", "t.db-shm", "t.db-wal"]
    );
    assert_eq!(std::fs::read(&db).unwrap(), bytes);
}

#[test]
fn check_reports_each_limit_kind() {
    let f = limits();
    f.exec(
        "INSERT INTO item VALUES
          (1, 'low', 0, 0.1, 5, 30, 'a', 'z', NULL),
          (2, 'high', 11, 9.9, 2, 7200, 'abcde', 'c', NULL),
          (3, 'odd', 'text', 5, 1, 90, 'AB', 'a', NULL),
          (4, 'prec', 5, 5.0, 1, 90.5, 'ab', 'a', NULL);",
    );
    let (r, found) = run(&f);
    let report = r.unwrap();
    assert_eq!(
        summary(&found),
        [
            s("Items \"low\" (#1)", "qty", Code::BelowMin, Some("0")),
            s("Items \"low\" (#1)", "price", Code::BelowMin, Some("0.1")),
            s("Items \"low\" (#1)", "flag", Code::NotBool, Some("5")),
            s("Items \"low\" (#1)", "dur", Code::BelowMin, Some("30s")),
            s("Items \"low\" (#1)", "code", Code::TooShort, Some("a")),
            s("Items \"low\" (#1)", "kind", Code::NotAllowed, Some("z")),
            s("Items \"high\" (#2)", "qty", Code::AboveMax, Some("11")),
            s("Items \"high\" (#2)", "price", Code::AboveMax, Some("9.9")),
            s("Items \"high\" (#2)", "flag", Code::NotBool, Some("2")),
            s("Items \"high\" (#2)", "dur", Code::AboveMax, Some("2h")),
            s("Items \"high\" (#2)", "code", Code::TooLong, Some("abcde")),
            s("Items \"high\" (#2)", "kind", Code::NotAllowed, Some("c")),
            s("Items \"odd\" (#3)", "qty", Code::WrongType, Some("text")),
            s(
                "Items \"odd\" (#3)",
                "code",
                Code::PatternMismatch,
                Some("AB")
            ),
            s("Items \"prec\" (#4)", "dur", Code::WrongType, Some("90.5")),
        ]
    );
    assert_eq!(report.violations, 15);
    assert_eq!(report.config_errors, 0);
    assert_eq!(report.tables, 2);
    assert_eq!(report.rows, 5);
}

#[test]
fn check_reports_duration_precision_and_required() {
    let f = Fixture::new(
        "CREATE TABLE t(id INTEGER PRIMARY KEY, name TEXT, d INTEGER);
         INSERT INTO t VALUES (1, NULL, 90), (2, 'ok', 120);",
        Some(
            "version = 1\n[tables.t.fields.d]\ntype = \"duration\"\nunit = \"seconds\"\nmin = \"1m\"\n",
        ),
    );
    // NOT NULL on a column holding NULL: only a schema edit can make it so.
    f.exec(
        "PRAGMA writable_schema = ON;
         UPDATE sqlite_master SET sql = replace(sql, 'name TEXT', 'name TEXT NOT NULL') WHERE name = 't';",
    );
    let (r, found) = run(&f);
    r.unwrap();
    assert_eq!(
        summary(&found),
        [s("t #1", "name", Code::Required, None)],
        "{found:#?}"
    );
}

#[test]
fn check_reports_dangling_reference() {
    let f = limits();
    f.exec("INSERT INTO item VALUES (1, 'x', 5, 5.0, 1, 90, 'ab', 'a', 77), (2, 'y', 5, 5.0, 1, 90, 'ab', 'a', 1);");
    let (r, found) = run(&f);
    r.unwrap();
    let v = violations(&found);
    assert_eq!(v.len(), 1, "{found:#?}");
    assert_eq!(v[0].object, "Items \"x\" (#1)");
    assert_eq!(v[0].field, "pub_id");
    assert_eq!(v[0].issue.code, Code::ReferenceMissing);
    assert_eq!(v[0].issue.message, "The referenced pub does not exist.");
    assert_eq!(v[0].value.as_deref(), Some("77"));
}

#[test]
fn check_reports_dangling_reference_on_any_field() {
    let f = Fixture::new(
        "CREATE TABLE author(id INTEGER PRIMARY KEY);
         CREATE TABLE book(id INTEGER PRIMARY KEY, author REFERENCES author(id));
         INSERT INTO author VALUES (1);",
        Some("version = 1\n"),
    );
    f.exec("PRAGMA foreign_keys = OFF; INSERT INTO book VALUES (1, 77), (2, 1);");
    let (r, found) = run(&f);
    r.unwrap();
    let v = violations(&found);
    assert_eq!(v.len(), 1, "{found:#?}");
    assert_eq!(v[0].object, "book #1");
    assert_eq!(v[0].field, "author");
    assert_eq!(v[0].issue.code, Code::ReferenceMissing);
}

#[test]
fn check_listed_junction_is_checked_once() {
    let f = Fixture::new(
        "CREATE TABLE ja(id INTEGER PRIMARY KEY);
         CREATE TABLE jb(id INTEGER PRIMARY KEY);
         CREATE TABLE jj(a_id INTEGER NOT NULL REFERENCES ja(id), b_id INTEGER NOT NULL REFERENCES jb(id),
                         w INTEGER, PRIMARY KEY (a_id, b_id));
         INSERT INTO ja VALUES (1); INSERT INTO jb VALUES (2);
         INSERT INTO jj VALUES (1, 2, 99);",
        Some(
            "version = 1\n[many_to_many.jj]\n[tables.jj]\ndisplay_name = \"Links\"\nmode = \"editable\"\n\
             [tables.jj.fields.w]\nmax = 5\n",
        ),
    );
    let db = Database::open_read_only(&f.db).unwrap();
    let schema = crate::schema::introspect(&db).unwrap();
    let model = crate::resolve(&schema, LoadedConfig::load(&f.cfg).report());
    drop(db);
    assert!(
        model.tables().any(|t| t.display_name == "Links"),
        "jj must be a listed table"
    );
    let (r, found) = run(&f);
    let report = r.unwrap();
    let v = violations(&found);
    assert_eq!(v.len(), 1, "{found:#?}");
    assert_eq!(report.violations, 1);
    assert_eq!(v[0].object, "Links \"ja #1 \u{b7} jb #2\" (#1)");
    // ja, jb and jj, each once.
    assert_eq!(report.tables, 3);
}

#[test]
fn check_reports_link_field_on_junction() {
    let f = Fixture::example();
    f.exec("INSERT INTO contribution VALUES (2, 1, 'editor', 500), (3, 3, 'nonsense', 1);");
    let (r, found) = run(&f);
    let report = r.unwrap();
    let v = summary(&found);
    assert!(
        v.contains(&s(
            "contribution \"Salt and Iron \u{b7} Lindqvist, Ada\" (#2, 1)",
            "position",
            Code::AboveMax,
            Some("500")
        )),
        "{v:#?}"
    );
    assert!(
        v.contains(&s(
            "contribution \"Maps of Nowhere \u{b7} Castellan, Mira\" (#3, 3)",
            "role",
            Code::NotAllowed,
            Some("nonsense")
        )),
        "{v:#?}"
    );
    assert!(report.tables >= 2);
}

#[test]
fn check_skips_hidden_tables_and_columns() {
    let f = Fixture::example();
    // audit_log is hidden, author.internal_note is hidden; example.toml gives
    // internal_note no limits, so give it some through a new config.
    let toml = format!("{EXAMPLE}\n[tables.audit_log.fields.message]\nmax_length = 1\n");
    std::fs::write(&f.cfg, toml).unwrap();
    f.exec("INSERT INTO audit_log VALUES (3, 'far too long'); UPDATE author SET internal_note = 'x' WHERE id = 1;");
    let (r, found) = run(&f);
    r.unwrap();
    assert!(
        violations(&found)
            .iter()
            .all(|v| !v.object.contains("audit") && v.field != "internal_note"),
        "{found:#?}"
    );
}

#[test]
fn check_includes_read_only_tables() {
    let f = Fixture::new(
        "CREATE TABLE t(id INTEGER PRIMARY KEY, n INTEGER); INSERT INTO t VALUES (1, 50);",
        Some("version = 1\n[tables.t]\nmode = \"read-only\"\n[tables.t.fields.n]\nmax = 10\n"),
    );
    let (r, found) = run(&f);
    r.unwrap();
    assert_eq!(
        summary(&found),
        [s("t #1", "n", Code::AboveMax, Some("50"))]
    );
}

#[test]
fn check_order_is_stable() {
    let f = Fixture::new(
        "CREATE TABLE b(id INTEGER PRIMARY KEY, x INTEGER, y INTEGER);
         CREATE TABLE a(id INTEGER PRIMARY KEY, x INTEGER);
         CREATE TABLE j(a_id INTEGER NOT NULL REFERENCES a(id), b_id INTEGER NOT NULL REFERENCES b(id),
                        w INTEGER, PRIMARY KEY (a_id, b_id));
         INSERT INTO b VALUES (2, 99, 99), (1, 99, 99);
         INSERT INTO a VALUES (1, 99);
         INSERT INTO j VALUES (1, 2, 99), (1, 1, 99);",
        Some(
            "version = 1\n\
             [tables.b]\nfield_order = [\"y\", \"x\"]\n\
             [tables.b.fields.x]\nmax = 5\n[tables.b.fields.y]\nmax = 5\n\
             [tables.a.fields.x]\nmax = 5\n[tables.j.fields.w]\nmax = 5\n\
             [many_to_many.j]\n",
        ),
    );
    let (r, found) = run(&f);
    r.unwrap();
    let got: Vec<(String, String)> = violations(&found)
        .into_iter()
        .map(|v| (v.object.clone(), v.field.clone()))
        .collect();
    let want: Vec<(String, String)> = [
        ("b #1", "y"),
        ("b #1", "x"),
        ("b #2", "y"),
        ("b #2", "x"),
        ("a #1", "x"),
        ("j \"a #1 \u{b7} b #2\" (#1)", "w"),
        ("j \"a #1 \u{b7} b #1\" (#2)", "w"),
    ]
    .iter()
    .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
    .collect();
    assert_eq!(got, want);
    assert_eq!(run(&f).1, found);
}

#[test]
fn check_sink_gets_every_finding_in_order() {
    let f = Fixture::new(
        "CREATE TABLE t(id INTEGER PRIMARY KEY, n INTEGER);
         INSERT INTO t VALUES (1, 50), (2, 51), (3, 52), (4, 53), (5, 54);",
        Some("version = 1\n[tables.t.fields.n]\nmax = 10\n"),
    );
    let (r, found) = run(&f);
    let report = r.unwrap();
    assert_eq!(report.violations, 5);
    assert_eq!(found.len(), 5);
    let keys: Vec<&str> = violations(&found)
        .iter()
        .map(|v| v.object.as_str())
        .collect();
    assert_eq!(keys, ["t #1", "t #2", "t #3", "t #4", "t #5"]);
    // A sink that keeps only the first 2.
    let mut kept = Vec::new();
    let r = check_database(&f.db, &LoadedConfig::load(&f.cfg), &mut |x| {
        if kept.len() < 2 {
            kept.push(x);
        }
    })
    .unwrap();
    assert_eq!(r.violations, 5);
    assert_eq!(kept, found[..2]);
}

#[test]
fn check_reports_config_errors_and_checks_rows() {
    let f = Fixture::new(
        "CREATE TABLE t(id INTEGER PRIMARY KEY, n INTEGER, m INTEGER); INSERT INTO t VALUES (1, 50, 1);",
        Some("version = 1\n[tables.t.fields.n]\nmax = 10\n[tables.t.fields.m]\nmin = \"x\"\n"),
    );
    let (r, found) = run(&f);
    let report = r.unwrap();
    assert_eq!(report.config_errors, 1);
    assert_eq!(report.violations, 1);
    let Finding::ConfigError(d) = &found[0] else {
        panic!("{found:#?}")
    };
    assert_eq!(d.severity, DiagnosticSeverity::Error);
    assert!(matches!(found[1], Finding::Violation(_)));

    // A warning (missing `version`) is not passed.
    let g = Fixture::new(
        "CREATE TABLE t(id INTEGER PRIMARY KEY);",
        Some("[tables.t]\nobject_name = \"thing\"\n"),
    );
    let (r, found) = run(&g);
    assert_eq!(r.unwrap().config_errors, 0);
    assert_eq!(found, Vec::<Finding>::new());
}

#[test]
fn check_refuses_missing_config() {
    let f = Fixture::new("CREATE TABLE t(id INTEGER PRIMARY KEY);", None);
    let cfg = LoadedConfig::load(&f.cfg);
    assert_eq!(
        check_config(&cfg),
        Err(CheckError::ConfigMissing(f.cfg.clone()))
    );
    let gone = f.db.with_file_name("gone.db");
    let (r, found) = run_at(&gone, &cfg);
    assert_eq!(r, Err(CheckError::ConfigMissing(f.cfg.clone())));
    assert_eq!(found, Vec::<Finding>::new());
}

#[test]
fn check_refuses_fail_closed_config() {
    let f = Fixture::new(
        "CREATE TABLE t(id INTEGER PRIMARY KEY);",
        Some("version = 2\n"),
    );
    let cfg = LoadedConfig::load(&f.cfg);
    let gone = f.db.with_file_name("gone.db");
    let (r, _) = run_at(&gone, &cfg);
    assert!(
        matches!(r, Err(CheckError::ConfigFailClosed(ref m)) if m.contains("version 2")),
        "{r:?}"
    );
}

#[test]
fn check_refuses_unknown_config_location() {
    let cfg = LoadedConfig::location_unknown();
    assert_eq!(check_config(&cfg), Err(CheckError::ConfigLocationUnknown));
    let (r, _) = run_at(Path::new("/nonexistent/x.db"), &cfg);
    assert_eq!(r, Err(CheckError::ConfigLocationUnknown));
}

#[test]
fn check_config_accepts_loaded() {
    let f = Fixture::example();
    assert_eq!(check_config(&LoadedConfig::load(&f.cfg)), Ok(()));
}

#[test]
fn check_busy_database() {
    let f = Fixture::example();
    let other = rusqlite::Connection::open(&f.db).unwrap();
    other.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    let start = std::time::Instant::now();
    let (r, found) = run(&f);
    assert!(start.elapsed() < std::time::Duration::from_secs(15));
    assert_eq!(found, Vec::<Finding>::new());
    match r {
        Err(CheckError::Open(OpenError::Busy(_))) => {}
        Err(CheckError::Interrupted { message, .. }) => {
            assert!(message.contains("in use by another program"), "{message}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn check_streams_large_table() {
    let f = Fixture::new(
        "CREATE TABLE t(id INTEGER PRIMARY KEY, n INTEGER);
         WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c WHERE x < 10000)
         INSERT INTO t SELECT x, x FROM c;",
        Some("version = 1\n[tables.t.fields.n]\nmax = 9000\n"),
    );
    let mut count = 0u64;
    let r = check_database(&f.db, &LoadedConfig::load(&f.cfg), &mut |_| count += 1).unwrap();
    assert_eq!(r.rows, 10_000);
    assert_eq!(r.violations, 1000);
    assert_eq!(count, 1000);
}

#[test]
fn check_names_rows() {
    let f = Fixture::new(
        "CREATE TABLE lab(id INTEGER PRIMARY KEY, name TEXT, n INTEGER);
         CREATE TABLE nolab(id INTEGER PRIMARY KEY, n INTEGER);
         CREATE TABLE hl(id INTEGER PRIMARY KEY, name TEXT, n INTEGER);
         CREATE TABLE hn(id INTEGER PRIMARY KEY, n INTEGER);
         CREATE TABLE ja(id INTEGER PRIMARY KEY);
         CREATE TABLE jb(id INTEGER PRIMARY KEY);
         CREATE TABLE jj(a_id INTEGER NOT NULL REFERENCES ja(id), b_id INTEGER NOT NULL REFERENCES jb(id),
                         w INTEGER, PRIMARY KEY (a_id, b_id));
         INSERT INTO lab VALUES (12, 'Dune', 99);
         INSERT INTO nolab VALUES (12, 99);
         INSERT INTO hl VALUES (7, 'Hid', 99), (8, 'Den', 99);
         INSERT INTO hn VALUES (7, 99), (8, 99);
         INSERT INTO ja VALUES (1); INSERT INTO jb VALUES (2);
         INSERT INTO jj VALUES (1, 2, 99);",
        Some(
            "version = 1\n\
             [tables.lab]\ndisplay_name = \"Books\"\nlabel = \"{name}\"\n[tables.lab.fields.n]\nmax = 5\n\
             [tables.nolab]\ndisplay_name = \"Plain\"\n[tables.nolab.fields.n]\nmax = 5\n\
             [tables.hl]\nlabel = \"{name}\"\n[tables.hl.fields.id]\nmode = \"hidden\"\n[tables.hl.fields.n]\nmax = 5\n\
             [tables.hn]\n[tables.hn.fields.id]\nmode = \"hidden\"\n[tables.hn.fields.n]\nmax = 5\n\
             [many_to_many.jj]\n[tables.jj.fields.w]\nmax = 5\n",
        ),
    );
    let (r, found) = run(&f);
    r.unwrap();
    let objects: Vec<&str> = violations(&found)
        .iter()
        .map(|v| v.object.as_str())
        .collect();
    assert_eq!(
        objects,
        [
            "Books \"Dune\" (#12)",
            "Plain #12",
            "hl \"Hid\" (row 1)",
            "hl \"Den\" (row 2)",
            "hn row 1",
            "hn row 2",
            "jj \"ja #1 \u{b7} jb #2\" (#1)",
        ]
    );
}

#[test]
fn check_value_text_is_cut_at_60() {
    let f = Fixture::new(
        "CREATE TABLE t(id INTEGER PRIMARY KEY, s TEXT);",
        Some("version = 1\n[tables.t.fields.s]\nmax_length = 1\n"),
    );
    let sixty = "x".repeat(60);
    let sixty_one = "y".repeat(61);
    f.exec(&format!(
        "INSERT INTO t VALUES (1, '{sixty}'), (2, '{sixty_one}');"
    ));
    let (r, found) = run(&f);
    r.unwrap();
    let v = violations(&found);
    assert_eq!(v[0].value.as_deref(), Some(sixty.as_str()));
    let cut = format!("{}…", "y".repeat(59));
    assert_eq!(v[1].value.as_deref(), Some(cut.as_str()));
}

#[test]
fn check_value_label_and_field_are_escaped() {
    let f = Fixture::new(
        "CREATE TABLE t(id INTEGER PRIMARY KEY, name TEXT, s TEXT);",
        Some(
            "version = 1\n[tables.t]\nlabel = \"{name}\"\n\
             [tables.t.fields.s]\nmax_length = 1\ndisplay_name = \"A\\tB\"\n",
        ),
    );
    f.exec(
        "INSERT INTO t VALUES (1, 'a' || char(13) || 'b\\', 'p' || char(10) || 'q' || char(9) || char(27));",
    );
    let (r, found) = run(&f);
    r.unwrap();
    let v = violations(&found);
    assert_eq!(v[0].field, "A\\tB");
    assert_eq!(v[0].value.as_deref(), Some("p\\nq\\t\\u{1b}"));
    assert_eq!(v[0].object, "t \"a\\rb\\\\\" (#1)");
    for x in &v {
        assert!(
            !x.object.contains(['\n', '\r', '\t']) && !x.value.as_deref().unwrap().contains('\n')
        );
    }
}

#[test]
fn escape_text_cases() {
    assert_eq!(escape_text("plain é…"), "plain é…");
    assert_eq!(escape_text("a\\b"), "a\\\\b");
    assert_eq!(escape_text("\r\n\t"), "\\r\\n\\t");
    assert_eq!(escape_text("\u{1}\u{7f}\u{85}"), "\\u{1}\\u{7f}\\u{85}");
    assert_eq!(escape_text(""), "");
}

#[test]
fn check_listed_junction_checks_relation_columns() {
    let f = Fixture::example();
    f.exec(
        "PRAGMA foreign_keys = OFF; INSERT INTO contribution VALUES (9, 1, 'editor', 1); PRAGMA foreign_keys = ON;",
    );
    let (r, found) = run(&f);
    let report = r.unwrap();
    let v = summary(&found);
    assert!(
        v.contains(&s(
            "contribution \"book #9 \u{b7} Lindqvist, Ada\" (#9, 1)",
            "Book",
            Code::ReferenceMissing,
            Some("9")
        )),
        "{v:#?}"
    );
    // Seven listed tables and book_genre; the same count as before contribution was listed.
    assert_eq!(report.tables, 8);
}

#[test]
fn check_unlisted_junction_keeps_key_names() {
    // Hiding the table unlists the junction: its link-field findings keep `{display} #{key}`.
    let f = Fixture::new(
        SCHEMA,
        Some(&format!(
            "{EXAMPLE}\n[tables.contribution]\nmode = \"hidden\"\n"
        )),
    );
    f.exec("INSERT INTO contribution VALUES (2, 1, 'editor', 500);");
    let (r, found) = run(&f);
    r.unwrap();
    let v = summary(&found);
    assert!(
        v.contains(&s(
            "contribution #2, 1",
            "position",
            Code::AboveMax,
            Some("500")
        )),
        "{v:#?}"
    );
}
