//! The report file's text and its atomic write.
//!
//! [`Report`] streams the report to any writer: lines end in CRLF, and the
//! first write error is kept while every later write is skipped, so one
//! failure never stops the check. The file side (a temp file in the folder,
//! synced, then renamed over an earlier report of ours) is [`create`] and
//! [`persist`].

use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Write};
use std::path::Path;

use tempfile::{Builder, NamedTempFile};

use super::{REPORT_FILE_NAME, REPORT_FIRST_LINE};

const EOL: &str = "\r\n";

/// "1 table", "3 tables".
pub(super) fn count(n: u64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The report's header lines.
pub(super) struct Header<'a> {
    pub file: &'a str,
    pub folder: &'a str,
    pub config: &'a str,
    pub started: &'a str,
}

/// The report text written to `W`; see the module comment.
pub(super) struct Report<W: Write> {
    out: Option<W>,
    error: Option<io::Error>,
    findings: u64,
}

impl<W: Write> Report<W> {
    /// A report that writes to `out`.
    pub fn new(out: W) -> Self {
        Report {
            out: Some(out),
            error: None,
            findings: 0,
        }
    }

    /// A report with nothing to write to: `error` is why.
    pub fn failed(error: io::Error) -> Self {
        Report {
            out: None,
            error: Some(error),
            findings: 0,
        }
    }

    fn put(&mut self, text: &str) {
        let Some(out) = self.out.as_mut() else { return };
        if let Err(e) = out.write_all(text.as_bytes()) {
            // Dropping the writer removes a temp file at once.
            self.out = None;
            self.error = Some(e);
        }
    }

    /// The header, and the blank line after it.
    pub fn header(&mut self, h: &Header<'_>) {
        let text = format!(
            "{REPORT_FIRST_LINE}{EOL}Database: {}{EOL}Folder: {}{EOL}Config: {}{EOL}Started: {}{EOL}{EOL}",
            h.file, h.folder, h.config, h.started
        );
        self.put(&text);
    }

    /// The next numbered finding.
    pub fn finding(&mut self, line: &str) {
        self.findings += 1;
        let text = format!("{}. {line}{EOL}", self.findings);
        self.put(&text);
    }

    /// Writes the footer and flushes. Returns the writer, or the first error
    /// met, from any write.
    ///
    /// # Errors
    ///
    /// The first write or flush error.
    pub fn finish(mut self, tables: u32, rows: u64, finished: &str) -> io::Result<W> {
        let problems = if self.findings == 0 {
            self.put(&format!("No problems were found.{EOL}"));
            "no problems".to_owned()
        } else {
            count(self.findings, "problem", "problems")
        };
        self.put(&format!(
            "{EOL}Finished: {finished}{EOL}Result: {} and {} checked, {problems}.{EOL}",
            count(u64::from(tables), "table", "tables"),
            count(rows, "row", "rows"),
        ));
        if let Some(e) = self.error {
            return Err(e);
        }
        let mut out = self.out.expect("a writer when there is no error");
        out.flush()?;
        Ok(out)
    }

    /// Gives up the report; the error met so far, if any.
    pub fn abandon(self) -> Option<io::Error> {
        self.error
    }

    /// The error met so far, if any.
    pub fn error(&self) -> Option<&io::Error> {
        self.error.as_ref()
    }
}

/// A report writing to a new temp file in `folder`. If the file cannot be
/// created, the report holds that error instead.
pub(super) fn create(folder: &Path) -> Report<BufWriter<NamedTempFile>> {
    match Builder::new()
        .prefix(".database-check-report.")
        .suffix(".tmp")
        .tempfile_in(folder)
    {
        Ok(file) => Report::new(BufWriter::new(file)),
        Err(e) => Report::failed(e),
    }
}

/// Syncs `file` and renames it over `folder/REPORT_FILE_NAME`, unless that
/// name holds something that is not a report of ours.
///
/// Returns `Ok(true)` when it was written and `Ok(false)` when the name is
/// taken (the temp file is removed). On `Err` the temp file is removed too.
///
/// The check "is it ours?" and the rename are not atomic: a file put there
/// in between would be replaced. Accepted: the window is milliseconds, in a
/// folder this step is processing.
pub(super) fn persist(file: BufWriter<NamedTempFile>, folder: &Path) -> io::Result<bool> {
    let temp = file.into_inner().map_err(io::IntoInnerError::into_error)?;
    temp.as_file().sync_all()?;
    let target = folder.join(REPORT_FILE_NAME);
    if !replaceable(&target)? {
        return Ok(false);
    }
    temp.persist(&target).map_err(|e| e.error)?;
    Ok(true)
}

/// Whether `target` is absent or a regular file (not a symlink) that starts
/// with the report's first line.
fn replaceable(target: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(target) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(e),
        Ok(meta) if !meta.is_file() => Ok(false),
        Ok(_) => {
            let mut head = Vec::new();
            File::open(target)?.take(256).read_to_end(&mut head)?;
            let end = head
                .iter()
                .position(|b| matches!(b, b'\r' | b'\n'))
                .unwrap_or(head.len());
            Ok(&head[..end] == REPORT_FIRST_LINE.as_bytes())
        }
    }
}
