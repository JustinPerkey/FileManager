//! Hook: step 4, check the folder's database against the Database Manager
//! config's limits, and write every problem to a report file in the folder.
//!
//! The limits are checked only by [`fm_dbmanager::check_database`], which
//! opens the database read-only. The one file this step creates or changes is
//! [`REPORT_FILE_NAME`], and only a report this step wrote is replaced.

mod report;
#[cfg(test)]
mod tests;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use fm_dbmanager::{
    check_config, check_database as check_rows, escape_text, CheckError, CheckReport,
    ConfigDiagnostic, Finding, LoadedConfig, OpenError, Violation, DATABASE_EXTENSIONS,
};

use crate::{Issue, StepError, StepInput, StepOutcome};
use report::{count, Header};

/// Problems listed in the step at most; the rest are counted in `unlisted`.
/// Every problem is in the report.
pub const MAX_LISTED: usize = 10;
/// The report's file name, directly in the chosen folder.
pub const REPORT_FILE_NAME: &str = "database-check-report.txt";
/// The report's first line; an existing file is replaced only if it starts
/// with this line.
pub const REPORT_FIRST_LINE: &str = "FileManager database check report";

/// Hook: step 4, check the folder's database against the Database Manager
/// config's limits. Never writes the database; writes the report.
///
/// # Errors
///
/// [`StepError::Failed`] when the check could not read what it needed: the
/// folder's files could not be listed, the database is in use or could not
/// be opened, or a database error stopped the check part way.
pub fn check_database(input: StepInput<'_>) -> Result<StepOutcome, StepError> {
    let found = list_databases(input.root).map_err(|e| {
        StepError::Failed(format!(
            "The folder's files could not be listed: {e}. Nothing was checked."
        ))
    })?;
    let config = match &input.env.dbmanager_config {
        Some(path) => LoadedConfig::load(path),
        None => LoadedConfig::location_unknown(),
    };
    let config_problem = check_config(&config).err();
    let [database] = found.as_slice() else {
        let mut issues = vec![issue(not_found_message(&found))];
        issues.extend(config_problem.map(|e| issue(config_message(&e, &config))));
        return Ok(not_checked(issues));
    };
    if let Some(e) = config_problem {
        return Ok(not_checked(vec![issue(config_message(&e, &config))]));
    }
    run(&input, database, &config, check_rows)
}

fn issue(message: String) -> Issue {
    Issue {
        subdirectory: None,
        message,
    }
}

/// The outcome of a run that checked nothing and wrote no report.
fn not_checked(issues: Vec<Issue>) -> StepOutcome {
    StepOutcome {
        summary: "The database was not checked.".to_owned(),
        issues,
        unlisted: 0,
        report: None,
    }
}

/// The regular files directly in `root` with a database extension, sorted.
/// Symlinks are skipped, as `subdirectories` skips them.
fn list_databases(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let path = entry.path();
        let is_database = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
            DATABASE_EXTENSIONS
                .iter()
                .any(|d| e.eq_ignore_ascii_case(d))
        });
        if is_database {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// N1 or N2.
fn not_found_message(found: &[PathBuf]) -> String {
    if found.is_empty() {
        return "No database was found in this folder. Put the database file (.db, .sqlite, .sqlite3 or .db3) directly in the folder, not in a subfolder.".to_owned();
    }
    let names: Vec<String> = found.iter().map(|p| file_name(p)).collect();
    format!(
        "{} database files were found in this folder: {}. Keep only one, so it is clear which to check.",
        found.len(),
        names.join(", ")
    )
}

/// C1, C2 or C3, for a [`CheckError`] about the config. Any other error
/// cannot come from the config; it is shown as C3 with its own text.
fn config_message(error: &CheckError, config: &LoadedConfig) -> String {
    let path = config.path().display();
    match error {
        CheckError::ConfigLocationUnknown => "The Database Manager config's location could not be determined, so there are no limits to check against.".to_owned(),
        CheckError::ConfigMissing(_) => format!(
            "The Database Manager config was not found at {path}, so there are no limits to check against."
        ),
        CheckError::ConfigFailClosed(reason) => format!(
            "The Database Manager config at {path} cannot be used ({reason}), so there are no limits to check against."
        ),
        other => format!(
            "The Database Manager config at {path} cannot be used ({other}), so there are no limits to check against."
        ),
    }
}

/// C4.
fn config_error_line(d: &ConfigDiagnostic, config: &Path) -> String {
    let name = file_name(config);
    let message = escape_text(&d.message);
    match d.line {
        Some(line) => format!("{name}, line {line}: {message}"),
        None => format!("{name}: {message}"),
    }
}

/// V.
fn violation_line(v: &Violation) -> String {
    let mut line = format!("{}, {}: {}", v.object, v.field, v.issue.message);
    if let Some(value) = &v.value {
        line.push_str(" Stored value: ");
        line.push_str(value);
    }
    line
}

/// The system's sentence for `error`, cut at its ` (os error N)` and without
/// trailing periods. Whatever follows the code goes too: `tempfile` appends
/// ` at path "<temp file>"` to the errors it creates.
fn error_sentence(error: &io::Error) -> String {
    let text = error.to_string();
    let head = text
        .rmatch_indices(" (os error ")
        .find(|&(at, marker)| {
            let rest = &text[at + marker.len()..];
            let rest = rest.strip_prefix('-').unwrap_or(rest);
            let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
            digits > 0 && rest[digits..].starts_with(')')
        })
        .map_or(text.as_str(), |(at, _)| &text[..at]);
    head.trim_end_matches(|c: char| c.is_whitespace() || c == '.')
        .to_string()
}

/// W1.
fn write_failed(error: &io::Error) -> String {
    let error = error_sentence(error);
    format!(
        "The report {REPORT_FILE_NAME} could not be written in this folder: {error}. Only the problems listed here are shown."
    )
}

/// W2.
fn name_taken() -> String {
    format!(
        "{REPORT_FILE_NAME} is already in this folder and was not written by this step, so it was not replaced. Rename or move it, then run this step again."
    )
}

/// The row check `run` calls: [`check_rows`], or a stand-in in tests.
type CheckFn = fn(&Path, &LoadedConfig, &mut dyn FnMut(Finding)) -> Result<CheckReport, CheckError>;

fn run(
    input: &StepInput<'_>,
    database: &Path,
    config: &LoadedConfig,
    check: CheckFn,
) -> Result<StepOutcome, StepError> {
    let file = file_name(database);
    let started = SystemTime::now();
    let mut report = report::create(input.root);
    report.header(&Header {
        file: &file,
        folder: &input.root.display().to_string(),
        config: &config.path().display().to_string(),
        started: &fm_core::time::utc_display(started),
    });
    let mut kept: Vec<Issue> = Vec::new();
    let result = check(database, config, &mut |finding| {
        let line = match &finding {
            Finding::ConfigError(d) => config_error_line(d, config.path()),
            Finding::Violation(v) => violation_line(v),
        };
        report.finding(&line);
        if kept.len() < MAX_LISTED {
            kept.push(issue(line));
        }
    });
    let counts = match result {
        Ok(counts) => counts,
        Err(e) => return failed_check(&e, &file, config),
    };
    let total = counts.config_errors + counts.violations;
    let finished = fm_core::time::utc_display(SystemTime::now());
    let mut problems = Vec::new();
    let mut persisted = false;
    if report.error().is_none() {
        match report
            .finish(counts.tables, counts.rows, &finished)
            .and_then(|w| report::persist(w, input.root))
        {
            Ok(true) => persisted = true,
            Ok(false) => problems.push(issue(name_taken())),
            Err(e) => problems.push(issue(write_failed(&e))),
        }
    } else if let Some(e) = report.abandon() {
        problems.push(issue(write_failed(&e)));
    }
    let listed = u64::try_from(kept.len()).unwrap_or(u64::MAX);
    let unlisted = u32::try_from(total.saturating_sub(listed)).unwrap_or(u32::MAX);
    problems.extend(kept);
    let checked = format!(
        "{file}: {} and {} checked.",
        count(u64::from(counts.tables), "table", "tables"),
        count(counts.rows, "row", "rows"),
    );
    let summary = match (persisted, total) {
        (false, _) => format!("{checked} No report was written."),
        (true, 0) => format!("{checked} No problems were found."),
        (true, _) => format!("{checked} Every problem is in {REPORT_FILE_NAME}."),
    };
    Ok(StepOutcome {
        summary,
        issues: problems,
        unlisted,
        report: persisted.then(|| input.root.join(REPORT_FILE_NAME)),
    })
}

/// Maps an error from `check_database` (the temp file is dropped with the
/// report, so no report is written and an earlier one stays).
fn failed_check(
    error: &CheckError,
    file: &str,
    config: &LoadedConfig,
) -> Result<StepOutcome, StepError> {
    let problem = |message: String| Ok(not_checked(vec![issue(message)]));
    match error {
        CheckError::ConfigLocationUnknown
        | CheckError::ConfigMissing(_)
        | CheckError::ConfigFailClosed(_) => problem(config_message(error, config)),
        CheckError::Open(OpenError::NotADatabase(..)) => {
            problem(format!("{file} is not a SQLite database, or it is damaged."))
        }
        CheckError::Open(OpenError::NotUnicode(_)) => problem(format!(
            "{file} cannot be opened because its name is not valid Unicode. Rename it."
        )),
        CheckError::Open(OpenError::NotAFile(_)) => {
            problem(format!("{file} is no longer in the folder."))
        }
        CheckError::Open(OpenError::Busy(_)) => Err(StepError::Failed(format!(
            "{file} is in use by another program. Nothing was checked; run this step again when it is free."
        ))),
        CheckError::Open(OpenError::NotAbsolute(_)) => Err(StepError::Failed(format!(
            "{file} could not be opened: its path is not absolute. Nothing was checked."
        ))),
        CheckError::Open(OpenError::Io(_, detail)) => Err(StepError::Failed(format!(
            "{file} could not be opened: {detail}. Nothing was checked."
        ))),
        CheckError::Interrupted {
            message,
            tables_checked,
            tables_total,
        } => Err(StepError::Failed(format!(
            "Checking {file} stopped after {tables_checked} of {tables_total} tables: {message}"
        ))),
    }
}
