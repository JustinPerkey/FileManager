use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use fm_dbmanager::{
    CheckError, ConfigDiagnostic, DiagnosticSeverity, Finding, LoadedConfig, OpenError,
};
use tempfile::TempDir;

use super::report::{Header, Report};
use super::{
    check_database, config_error_line, failed_check, list_databases, run, write_failed,
    REPORT_FILE_NAME, REPORT_FIRST_LINE,
};
use crate::{StepEnv, StepError, StepInput, StepOutcome};

const LIMIT_TOML: &str = "version = 1\n[tables.t.fields.n]\nmax = 10\n";

/// A chosen folder and, beside it, a folder with the config.
struct Case {
    root: TempDir,
    config_dir: TempDir,
}

impl Case {
    fn new() -> Case {
        Case {
            root: tempfile::tempdir().unwrap(),
            config_dir: tempfile::tempdir().unwrap(),
        }
    }

    fn root(&self) -> &Path {
        self.root.path()
    }

    fn config(&self) -> PathBuf {
        self.config_dir.path().join("dbmanager.toml")
    }

    fn write_config(&self, text: &str) {
        fs::write(self.config(), text).unwrap();
    }

    /// A database `name` with table `t(id, n)` holding `values` in `n`.
    fn database(&self, name: &str, values: &[Option<i64>]) {
        let conn = rusqlite::Connection::open(self.root().join(name)).unwrap();
        conn.execute_batch("CREATE TABLE t(id INTEGER PRIMARY KEY, n INTEGER);")
            .unwrap();
        for v in values {
            conn.execute("INSERT INTO t(n) VALUES (?1)", [v]).unwrap();
        }
    }

    fn run_with(&self, env: &StepEnv) -> Result<StepOutcome, StepError> {
        check_database(StepInput {
            root: self.root(),
            subdirectories: &[],
            env,
        })
    }

    fn run(&self) -> Result<StepOutcome, StepError> {
        self.run_with(&StepEnv {
            dbmanager_config: Some(self.config()),
        })
    }

    fn report_path(&self) -> PathBuf {
        self.root().join(REPORT_FILE_NAME)
    }

    fn report_text(&self) -> String {
        fs::read_to_string(self.report_path()).unwrap()
    }
}

fn listing(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

fn messages(o: &StepOutcome) -> Vec<&str> {
    o.issues.iter().map(|i| i.message.as_str()).collect()
}

fn no_temp_files(dir: &Path) {
    let temps: Vec<String> = listing(dir)
        .into_iter()
        .filter(|n| Path::new(n).extension().is_some_and(|e| e == "tmp"))
        .collect();
    assert_eq!(temps, Vec::<String>::new());
}

const N1: &str = "No database was found in this folder. Put the database file (.db, .sqlite, .sqlite3 or .db3) directly in the folder, not in a subfolder.";
const S2: &str = "The database was not checked.";

/// Replaces the two time lines' values.
fn mask_times(text: &str) -> String {
    text.split("\r\n")
        .map(|l| {
            if l.starts_with("Started: ") {
                "Started: T"
            } else if l.starts_with("Finished: ") {
                "Finished: T"
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\r\n")
}

#[test]
fn passes_clean_database() {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    c.database("library.db", &[Some(1), Some(10), None]);
    let o = c.run().unwrap();
    assert_eq!(o.issues, []);
    assert_eq!(o.unlisted, 0);
    assert_eq!(o.report, Some(c.report_path()));
    assert_eq!(
        o.summary,
        "library.db: 1 table and 3 rows checked. No problems were found."
    );
    let expected = format!(
        "FileManager database check report\r\nDatabase: library.db\r\nFolder: {}\r\nConfig: {}\r\nStarted: T\r\n\r\nNo problems were found.\r\n\r\nFinished: T\r\nResult: 1 table and 3 rows checked, no problems.\r\n",
        c.root().display(),
        c.config().display()
    );
    assert_eq!(mask_times(&c.report_text()), expected);
    let text = c.report_text();
    let started = text.lines().nth(4).unwrap();
    assert!(started.ends_with(" UTC"), "{started}");
    no_temp_files(c.root());
}

#[test]
fn no_database_found() {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    let o = c.run().unwrap();
    assert_eq!(messages(&o), [N1]);
    assert_eq!(o.summary, S2);
    assert_eq!((o.unlisted, o.report), (0, None));
    assert_eq!(listing(c.root()), Vec::<String>::new());
}

#[test]
fn several_databases_found() {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    // Not databases: opening any of them would be O1, not N2.
    fs::write(c.root().join("b.SQLITE"), "junk").unwrap();
    fs::write(c.root().join("a.db"), "junk").unwrap();
    let o = c.run().unwrap();
    assert_eq!(
        messages(&o),
        ["2 database files were found in this folder: a.db, b.SQLITE. Keep only one, so it is clear which to check."]
    );
    assert_eq!(o.summary, S2);
    assert_eq!(listing(c.root()), ["a.db", "b.SQLITE"]);
}

#[test]
fn no_database_and_missing_config() {
    let c = Case::new();
    let o = c.run().unwrap();
    assert_eq!(
        messages(&o),
        [
            N1.to_owned(),
            format!(
                "The Database Manager config was not found at {}, so there are no limits to check against.",
                c.config().display()
            )
        ]
    );
    assert_eq!(o.summary, S2);
    assert_eq!(listing(c.root()), Vec::<String>::new());
}

#[test]
fn extension_case_and_backups() {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    c.database("LIBRARY.DB", &[Some(1)]);
    fs::write(c.root().join("library.db.20261201T101010Z.bak"), "x").unwrap();
    fs::write(c.root().join("notes.txt"), "x").unwrap();
    let o = c.run().unwrap();
    assert_eq!(o.issues, []);
    assert!(o
        .summary
        .starts_with("LIBRARY.DB: 1 table and 1 row checked."));
    assert!(c.report_text().contains("Database: LIBRARY.DB\r\n"));
    // A second run, now with the report in the folder, still sees one database.
    assert_eq!(c.run().unwrap().issues, []);
}

#[test]
fn database_directory_and_subfolder_ignored() {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    fs::create_dir(c.root().join("library.db")).unwrap();
    fs::create_dir(c.root().join("sub")).unwrap();
    fs::write(c.root().join("sub").join("inner.db"), "x").unwrap();
    fs::write(c.root().join(REPORT_FILE_NAME), REPORT_FIRST_LINE).unwrap();
    assert_eq!(list_databases(c.root()).unwrap(), Vec::<PathBuf>::new());
    let o = c.run().unwrap();
    assert_eq!(messages(&o), [N1]);
}

#[test]
fn config_location_unknown() {
    let c = Case::new();
    c.database("library.db", &[Some(1)]);
    let o = c.run_with(&StepEnv::default()).unwrap();
    assert_eq!(
        messages(&o),
        ["The Database Manager config's location could not be determined, so there are no limits to check against."]
    );
    assert_eq!(o.summary, S2);
    assert_eq!(o.report, None);
}

#[test]
fn config_missing() {
    let c = Case::new();
    c.database("library.db", &[Some(1)]);
    let o = c.run().unwrap();
    assert_eq!(
        messages(&o),
        [format!(
            "The Database Manager config was not found at {}, so there are no limits to check against.",
            c.config().display()
        )]
    );
    assert_eq!(o.summary, S2);
    assert_eq!(listing(c.root()), ["library.db"]);
}

#[test]
fn config_fail_closed() {
    let c = Case::new();
    c.database("library.db", &[Some(1)]);
    c.write_config("this is = = not toml");
    let reason = {
        let loaded = LoadedConfig::load(&c.config());
        fm_dbmanager::check_config(&loaded).unwrap_err()
    };
    let CheckError::ConfigFailClosed(reason) = reason else {
        panic!("{reason:?}")
    };
    let o = c.run().unwrap();
    assert_eq!(
        messages(&o),
        [format!(
            "The Database Manager config at {} cannot be used ({reason}), so there are no limits to check against.",
            c.config().display()
        )]
    );
    assert_eq!(o.summary, S2);
    assert_eq!(listing(c.root()), ["library.db"]);
}

const BAD_CONFIG: &str =
    "version = 1\n[tables.t.fields.n]\nmax = 10\n[tables.t.fields.id]\nmin = \"x\"\n";

#[test]
fn config_errors_listed_and_rows_checked() {
    let c = Case::new();
    c.write_config(BAD_CONFIG);
    c.database("library.db", &[Some(50)]);
    let o = c.run().unwrap();
    assert_eq!(o.issues.len(), 2, "{o:?}");
    let first = &o.issues[0].message;
    assert_eq!(
        first,
        "dbmanager.toml, line 5: table `t`, field `id`: `min` is not a valid duration: expected digits, found `x`"
    );
    assert!(o.issues[1].message.starts_with("t #1, n: "), "{o:?}");
    assert_eq!(o.issues[0].subdirectory, None);
    assert_eq!(o.report, Some(c.report_path()));
    assert_eq!(
        o.summary,
        "library.db: 1 table and 1 row checked. Every problem is in database-check-report.txt."
    );
    let text = c.report_text();
    assert!(text.contains(&format!("\r\n1. {first}\r\n")));
}

#[test]
fn not_a_database() {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    fs::write(c.root().join("library.db"), vec![b'x'; 4096]).unwrap();
    let o = c.run().unwrap();
    assert_eq!(
        messages(&o),
        ["library.db is not a SQLite database, or it is damaged."]
    );
    assert_eq!(o.summary, S2);
    assert_eq!(o.report, None);
    assert_eq!(listing(c.root()), ["library.db"]);
}

#[test]
fn violation_message_format() {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    c.database("library.db", &[Some(50)]);
    let o = c.run().unwrap();
    assert_eq!(
        messages(&o),
        ["t #1, n: The value is above the maximum of 10. Stored value: 50"]
    );
    assert_eq!(o.issues[0].subdirectory, None);
    assert!(!o.issues.is_empty() && o.unlisted == 0);
}

/// 2 config errors and 23 violations.
fn many(c: &Case) {
    c.write_config(
        "version = 1\n[tables.t.fields.n]\nmax = 10\n[tables.t.fields.id]\nmin = \"x\"\nmax = \"y\"\n",
    );
    let values: Vec<Option<i64>> = (0..23).map(|i| Some(100 + i)).collect();
    c.database("library.db", &values);
}

#[test]
fn lists_ten_counts_unlisted() {
    let c = Case::new();
    many(&c);
    let o = c.run().unwrap();
    assert_eq!(o.issues.len(), 10, "{o:?}");
    assert_eq!(o.unlisted, 15);
    assert!(o.issues[..2]
        .iter()
        .all(|i| i.message.starts_with("dbmanager.toml")));
    assert!(o.issues[2..].iter().all(|i| i.message.starts_with("t #")));
    assert_eq!(
        o.issues[9].message,
        "t #8, n: The value is above the maximum of 10. Stored value: 107"
    );
    assert!(o.report.is_some());
}

#[test]
fn report_has_every_finding_in_order() {
    let c = Case::new();
    many(&c);
    let o = c.run().unwrap();
    let text = c.report_text();
    let numbered: Vec<&str> = text
        .split("\r\n")
        .filter(|l| l.chars().next().is_some_and(|ch| ch.is_ascii_digit()))
        .collect();
    assert_eq!(numbered.len(), 25);
    for (i, line) in numbered.iter().enumerate() {
        assert!(line.starts_with(&format!("{}. ", i + 1)), "{line}");
    }
    for (i, issue) in o.issues.iter().enumerate() {
        assert_eq!(numbered[i], format!("{}. {}", i + 1, issue.message));
    }
    assert_eq!(
        numbered[24],
        "25. t #23, n: The value is above the maximum of 10. Stored value: 122"
    );
    assert!(text.contains("Result: 1 table and 23 rows checked, 25 problems.\r\n"));
}

#[test]
fn report_format_no_problems() {
    // Also the plural of a single problem.
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    c.database("library.db", &[Some(11)]);
    let o = c.run().unwrap();
    assert_eq!(o.unlisted, 0);
    let expected = format!(
        "FileManager database check report\r\nDatabase: library.db\r\nFolder: {}\r\nConfig: {}\r\nStarted: T\r\n\r\n1. t #1, n: The value is above the maximum of 10. Stored value: 11\r\n\r\nFinished: T\r\nResult: 1 table and 1 row checked, 1 problem.\r\n",
        c.root().display(),
        c.config().display()
    );
    assert_eq!(mask_times(&c.report_text()), expected);
}

#[test]
fn report_replaces_own_report() {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    c.database("library.db", &[Some(1)]);
    fs::write(
        c.report_path(),
        format!("{REPORT_FIRST_LINE}\r\nearlier\r\n"),
    )
    .unwrap();
    let o = c.run().unwrap();
    assert_eq!(o.report, Some(c.report_path()));
    assert!(!c.report_text().contains("earlier"));
    no_temp_files(c.root());
}

#[test]
fn report_name_taken_by_other_file() {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    c.database("library.db", &[Some(1)]);
    fs::write(c.report_path(), b"my own notes\n").unwrap();
    let o = c.run().unwrap();
    assert_eq!(
        messages(&o),
        ["database-check-report.txt is already in this folder and was not written by this step, so it was not replaced. Rename or move it, then run this step again."]
    );
    assert_eq!(
        o.summary,
        "library.db: 1 table and 1 row checked. No report was written."
    );
    assert_eq!(o.report, None);
    assert_eq!(fs::read(c.report_path()).unwrap(), b"my own notes\n");
    no_temp_files(c.root());
}

#[test]
fn report_name_taken_by_directory() {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    c.database("library.db", &[Some(11)]);
    fs::create_dir(c.report_path()).unwrap();
    let o = c.run().unwrap();
    assert_eq!(o.issues.len(), 2);
    assert!(o.issues[0]
        .message
        .starts_with("database-check-report.txt is already"));
    assert!(o.issues[1].message.starts_with("t #1"));
    assert_eq!(o.report, None);
    assert!(c.report_path().is_dir());
    no_temp_files(c.root());
}

#[cfg(unix)]
#[test]
fn report_folder_not_writable() {
    use std::os::unix::fs::PermissionsExt;
    let c = Case::new();
    many(&c);
    let restore = fs::metadata(c.root()).unwrap().permissions();
    fs::set_permissions(c.root(), fs::Permissions::from_mode(0o555)).unwrap();
    let probe = fs::write(c.root().join("probe"), "x");
    if probe.is_ok() {
        fs::set_permissions(c.root(), restore).unwrap();
        eprintln!("skipped: permission bits do not apply (running as root?)");
        return;
    }
    let o = c.run();
    fs::set_permissions(c.root(), restore).unwrap();
    let o = o.unwrap();
    assert_eq!(o.issues.len(), 11, "{o:?}");
    assert!(
        o.issues[0].message.starts_with(
            "The report database-check-report.txt could not be written in this folder: "
        ),
        "{}",
        o.issues[0].message
    );
    assert!(o.issues[0]
        .message
        .ends_with(". Only the problems listed here are shown."));
    assert!(!o.issues[0].message.contains("(os error"));
    assert_eq!(o.unlisted, 15);
    assert_eq!(
        o.summary,
        "library.db: 1 table and 23 rows checked. No report was written."
    );
    assert_eq!(o.report, None);
    assert_eq!(listing(c.root()), ["library.db"]);
}

/// Fails every write after `left` bytes.
#[derive(Debug)]
struct FailAfter {
    left: usize,
    written: Vec<u8>,
}

impl Write for FailAfter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.len() > self.left {
            return Err(io::Error::other("disk full"));
        }
        self.left -= buf.len();
        self.written.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn report_write_fails_part_way() {
    let mut r = Report::new(FailAfter {
        left: 120,
        written: Vec::new(),
    });
    r.header(&Header {
        file: "a.db",
        folder: "F",
        config: "C",
        started: "S",
    });
    assert!(r.error().is_none());
    r.finding(&"x".repeat(200));
    assert!(r.error().is_some());
    // Later writes are skipped, and the first error is kept.
    r.finding("later");
    let err = r.finish(1, 1, "T").unwrap_err();
    assert_eq!(err.to_string(), "disk full");

    let mut r = Report::new(FailAfter {
        left: 1_000,
        written: Vec::new(),
    });
    r.header(&Header {
        file: "a.db",
        folder: "F",
        config: "C",
        started: "S",
    });
    r.finding("one");
    let w = r.finish(2, 5, "T").unwrap();
    assert_eq!(
        String::from_utf8(w.written).unwrap(),
        "FileManager database check report\r\nDatabase: a.db\r\nFolder: F\r\nConfig: C\r\nStarted: S\r\n\r\n1. one\r\n\r\nFinished: T\r\nResult: 2 tables and 5 rows checked, 1 problem.\r\n"
    );
}

#[test]
fn no_report_when_not_checked() {
    let old = format!("{REPORT_FIRST_LINE}\r\nan earlier report\r\n");
    // No database; a config that cannot be used; not a database.
    for setup in 0..3 {
        let c = Case::new();
        match setup {
            0 => c.write_config(LIMIT_TOML),
            1 => c.database("library.db", &[Some(1)]),
            _ => {
                c.write_config(LIMIT_TOML);
                fs::write(c.root().join("library.db"), vec![b'x'; 4096]).unwrap();
            }
        }
        fs::write(c.report_path(), &old).unwrap();
        let before = listing(c.root());
        let o = c.run().unwrap();
        assert_eq!(o.report, None, "case {setup}");
        assert_eq!(o.summary, S2);
        assert_eq!(fs::read_to_string(c.report_path()).unwrap(), old);
        assert_eq!(listing(c.root()), before);
    }
}

#[test]
fn busy_database_fails() {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    c.database("library.db", &[Some(1)]);
    let old = format!("{REPORT_FIRST_LINE}\r\nold\r\n");
    fs::write(c.report_path(), &old).unwrap();
    let other = rusqlite::Connection::open(c.root().join("library.db")).unwrap();
    other.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    let e = c.run().unwrap_err();
    let StepError::Failed(m) = e else {
        panic!("{e:?}")
    };
    assert!(m.contains("in use by another program"), "{m}");
    drop(other);
    assert_eq!(fs::read_to_string(c.report_path()).unwrap(), old);
    no_temp_files(c.root());
}

#[test]
fn failures_map_to_their_copy() {
    let c = Case::new();
    let config = LoadedConfig::load(&c.config());
    let fail = |e: CheckError| failed_check(&e, "library.db", &config).unwrap_err();
    let p = || c.root().join("library.db");
    assert_eq!(
        fail(CheckError::Open(OpenError::Busy(p()))),
        StepError::Failed("library.db is in use by another program. Nothing was checked; run this step again when it is free.".into())
    );
    assert_eq!(
        fail(CheckError::Open(OpenError::Io(
            p(),
            "disk I/O error".into()
        ))),
        StepError::Failed(
            "library.db could not be opened: disk I/O error. Nothing was checked.".into()
        )
    );
    assert_eq!(
        fail(CheckError::Open(OpenError::NotAbsolute(PathBuf::from(
            "library.db"
        )))),
        StepError::Failed(
            "library.db could not be opened: its path is not absolute. Nothing was checked.".into()
        )
    );
    assert_eq!(
        fail(CheckError::Interrupted {
            message: "database is corrupt".into(),
            tables_checked: 2,
            tables_total: 6
        }),
        StepError::Failed(
            "Checking library.db stopped after 2 of 6 tables: database is corrupt".into()
        )
    );
    let problem = |e: CheckError| failed_check(&e, "library.db", &config).unwrap();
    assert_eq!(
        messages(&problem(CheckError::Open(OpenError::NotUnicode(p())))),
        ["library.db cannot be opened because its name is not valid Unicode. Rename it."]
    );
    assert_eq!(
        messages(&problem(CheckError::Open(OpenError::NotAFile(p())))),
        ["library.db is no longer in the folder."]
    );
    assert_eq!(
        messages(&problem(CheckError::ConfigLocationUnknown)),
        ["The Database Manager config's location could not be determined, so there are no limits to check against."]
    );
}

#[test]
fn folder_that_cannot_be_listed_fails() {
    let c = Case::new();
    let gone = c.root().join("gone");
    let env = StepEnv::default();
    let e = check_database(StepInput {
        root: &gone,
        subdirectories: &[],
        env: &env,
    })
    .unwrap_err();
    let StepError::Failed(m) = e else {
        panic!("{e:?}")
    };
    assert!(
        m.starts_with("The folder's files could not be listed: "),
        "{m}"
    );
    assert!(m.ends_with(". Nothing was checked."), "{m}");
}

#[test]
fn leaves_folder_untouched_but_report() {
    let c = Case::new();
    many(&c);
    fs::write(c.root().join("notes.txt"), "keep").unwrap();
    fs::create_dir(c.root().join("sub")).unwrap();
    let bytes = |n: &str| fs::read(c.root().join(n)).unwrap();
    let (db, notes) = (bytes("library.db"), bytes("notes.txt"));
    let before = listing(c.root());
    c.run().unwrap();
    let mut after = listing(c.root());
    after.retain(|n| n != REPORT_FILE_NAME);
    assert_eq!(after, before);
    assert_eq!(bytes("library.db"), db);
    assert_eq!(bytes("notes.txt"), notes);
}

fn diagnostic(line: Option<u32>, message: &str) -> ConfigDiagnostic {
    ConfigDiagnostic {
        severity: DiagnosticSeverity::Error,
        message: message.to_owned(),
        line,
        col: None,
        table: None,
        column: None,
    }
}

#[test]
fn config_error_line_forms() {
    let c = Case::new();
    let config = c.config();
    assert_eq!(
        config_error_line(&diagnostic(Some(3), "bad\nvalue"), &config),
        "dbmanager.toml, line 3: bad\\nvalue"
    );
    assert_eq!(
        config_error_line(&diagnostic(None, "bad\nvalue"), &config),
        "dbmanager.toml: bad\\nvalue"
    );
}

#[cfg(unix)]
#[test]
fn non_unicode_database_name_is_o2() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let c = Case::new();
    c.write_config(LIMIT_TOML);
    let name = OsStr::from_bytes(b"\xff.db");
    let conn = rusqlite::Connection::open(c.root().join(name)).unwrap();
    conn.execute_batch("CREATE TABLE t(id INTEGER PRIMARY KEY, n INTEGER);")
        .unwrap();
    drop(conn);
    let o = c.run().unwrap();
    assert_eq!(
        messages(&o),
        ["\u{FFFD}.db cannot be opened because its name is not valid Unicode. Rename it."]
    );
    assert_eq!(o.report, None);
    assert!(!c.report_path().exists());
    no_temp_files(c.root());
}

/// Runs the step's check with `check` standing in for the row check, over a
/// folder holding an earlier report; returns the error and checks the earlier
/// report is unchanged and no temp file is left.
fn failing_run(check: super::CheckFn) -> StepError {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    c.database("library.db", &[Some(1)]);
    let old = format!("{REPORT_FIRST_LINE}\r\nold\r\n");
    fs::write(c.report_path(), &old).unwrap();
    let env = StepEnv {
        dbmanager_config: Some(c.config()),
    };
    let input = StepInput {
        root: c.root(),
        subdirectories: &[],
        env: &env,
    };
    let config = LoadedConfig::load(&c.config());
    let e = run(&input, &c.root().join("library.db"), &config, check).unwrap_err();
    assert_eq!(fs::read_to_string(c.report_path()).unwrap(), old);
    no_temp_files(c.root());
    e
}

#[test]
fn earlier_report_survives_open_failure() {
    let e = failing_run(|database, _, _| {
        Err(CheckError::Open(OpenError::Io(
            database.to_path_buf(),
            "disk I/O error".into(),
        )))
    });
    assert_eq!(
        e,
        StepError::Failed(
            "library.db could not be opened: disk I/O error. Nothing was checked.".into()
        )
    );
}

#[test]
fn earlier_report_survives_interrupted_check() {
    let e = failing_run(|_, _, sink| {
        sink(Finding::ConfigError(diagnostic(
            Some(1),
            "seen before the stop",
        )));
        Err(CheckError::Interrupted {
            message: "database disk image is malformed".into(),
            tables_checked: 1,
            tables_total: 4,
        })
    });
    assert_eq!(
        e,
        StepError::Failed(
            "Checking library.db stopped after 1 of 4 tables: database disk image is malformed"
                .into()
        )
    );
}

#[test]
fn earlier_report_survives_corrupt_table_page() {
    let c = Case::new();
    c.write_config(LIMIT_TOML);
    c.database("library.db", &[Some(1), Some(2)]);
    let old = format!("{REPORT_FIRST_LINE}\r\nold\r\n");
    fs::write(c.report_path(), &old).unwrap();
    // Page 1 holds the schema; page 2 is table `t`'s root. Overwrite it.
    let db = c.root().join("library.db");
    let mut bytes = fs::read(&db).unwrap();
    assert!(bytes.len() >= 8192, "the database has a second page");
    bytes[4096..8192].fill(0xFF);
    fs::write(&db, bytes).unwrap();
    let e = c.run().unwrap_err();
    let StepError::Failed(m) = e else {
        panic!("{e:?}")
    };
    assert!(
        m.starts_with("Checking library.db stopped after 0 of 1 tables: "),
        "{m}"
    );
    assert!(m.contains("malformed"), "{m}");
    assert_eq!(fs::read_to_string(c.report_path()).unwrap(), old);
    no_temp_files(c.root());
}

#[cfg(unix)]
#[test]
fn earlier_report_survives_unreadable_database() {
    use std::os::unix::fs::PermissionsExt;

    let c = Case::new();
    c.write_config(LIMIT_TOML);
    c.database("library.db", &[Some(1)]);
    let old = format!("{REPORT_FIRST_LINE}\r\nold\r\n");
    fs::write(c.report_path(), &old).unwrap();
    let db = c.root().join("library.db");
    fs::set_permissions(&db, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::File::open(&db).is_ok() {
        eprintln!("skipped: permission bits do not apply (running as root?)");
        return;
    }
    let e = c.run().unwrap_err();
    fs::set_permissions(&db, fs::Permissions::from_mode(0o600)).unwrap();
    let StepError::Failed(m) = e else {
        panic!("{e:?}")
    };
    assert!(
        m.starts_with("library.db could not be opened: ") && m.ends_with(". Nothing was checked."),
        "{m}"
    );
    assert_eq!(fs::read_to_string(c.report_path()).unwrap(), old);
    no_temp_files(c.root());
}

#[test]
fn write_failed_drops_the_os_code() {
    let head = "The report database-check-report.txt could not be written in this folder: ";
    let tail = " Only the problems listed here are shown.";
    for (raw, shown) in [
        ("Access is denied. (os error 5)", "Access is denied."),
        ("Permission denied (os error 13)", "Permission denied."),
        ("disk full", "disk full."),
        (
            "Permission denied (os error 13) at path \"/data/.tmpAb12Cd\"",
            "Permission denied.",
        ),
        ("code (os error x) stays", "code (os error x) stays."),
    ] {
        assert_eq!(
            write_failed(&io::Error::other(raw)),
            format!("{head}{shown}{tail}")
        );
    }
}

#[test]
fn write_failed_from_a_tempfile_error() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing");
    let error = tempfile::Builder::new()
        .tempfile_in(&missing)
        .expect_err("the folder does not exist");
    let message = write_failed(&error);
    assert!(!message.contains("(os error"), "{message}");
    assert!(!message.contains("at path"), "{message}");
    assert!(!message.contains(".tmp"), "{message}");
}

#[test]
fn write_failed_from_a_raw_os_error() {
    let message = write_failed(&io::Error::from_raw_os_error(13));
    assert!(!message.contains("(os error"), "{message}");
    assert!(!message.contains(".."), "{message}");
    let (before, _) = message.split_once(" Only").unwrap();
    assert!(
        before.ends_with('.') && !before.ends_with(".."),
        "{message}"
    );
}
