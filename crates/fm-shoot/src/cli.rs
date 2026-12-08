//! The `filemanager-shoot` command line and its child-process runner, in the
//! library so they are testable.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

/// How long one scenario's child process may run before it is killed.
pub const CHILD_TIMEOUT: Duration = Duration::from_secs(60);

/// The parsed command line.
#[derive(Debug)]
pub struct Args {
    pub out: PathBuf,
    pub only: Option<Vec<String>>,
    pub prefix: String,
    pub dark: bool,
    /// `--compare <old> <new> <out>`: write side-by-side images instead.
    pub compare: Option<[PathBuf; 3]>,
    /// `--check-manual <manual-dir>`: check the manual's images, no window.
    pub check_manual: Option<PathBuf>,
    /// Hidden: run this one scenario in this process.
    pub child: Option<String>,
    /// Hidden: replaces [`CHILD_TIMEOUT`] (milliseconds).
    pub child_timeout: Option<Duration>,
}

/// Parses the arguments after the program name.
///
/// # Errors
/// An unknown flag, a flag without its value, or a missing `--out`.
pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut parsed = Args {
        out: PathBuf::new(),
        only: None,
        prefix: String::new(),
        dark: false,
        compare: None,
        check_manual: None,
        child: None,
        child_timeout: None,
    };
    let mut out = None;
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--out" => out = Some(PathBuf::from(value("--out")?)),
            "--only" => {
                parsed.only = Some(value("--only")?.split(',').map(str::to_owned).collect());
            }
            "--prefix" => parsed.prefix = value("--prefix")?,
            "--dark" => parsed.dark = true,
            "--compare" => {
                let old = PathBuf::from(value("--compare")?);
                let new = PathBuf::from(value("--compare")?);
                let out = PathBuf::from(value("--compare")?);
                parsed.compare = Some([old, new, out]);
            }
            "--check-manual" => {
                parsed.check_manual = Some(PathBuf::from(value("--check-manual")?));
            }
            "--child" => parsed.child = Some(value("--child")?),
            "--child-timeout-ms" => {
                let ms = value("--child-timeout-ms")?;
                let ms = ms
                    .parse()
                    .map_err(|_| format!("--child-timeout-ms needs a number, not {ms}"))?;
                parsed.child_timeout = Some(Duration::from_millis(ms));
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if parsed.compare.is_some() || parsed.check_manual.is_some() {
        return Ok(parsed);
    }
    parsed.out = out.ok_or("--out is required")?;
    Ok(parsed)
}

/// The arguments that make a child process run `name` with this run's
/// settings (`--out`, `--prefix`, and `--dark` when requested).
#[must_use]
pub fn child_args(name: &str, args: &Args) -> Vec<OsString> {
    let mut list: Vec<OsString> = vec![
        "--child".into(),
        name.into(),
        "--out".into(),
        args.out.clone().into(),
        "--prefix".into(),
        args.prefix.clone().into(),
    ];
    if args.dark {
        list.push("--dark".into());
    }
    list
}

/// Runs one child per name (the command comes from `command`), killing any
/// that outlives `timeout`. Prints a `FAIL` line for what the child cannot
/// report itself (a crash, a timeout, a failure to start). Returns those lines
/// and whether any child failed; every name is run either way.
pub fn run_children(
    names: &[&str],
    timeout: Duration,
    mut command: impl FnMut(&str) -> Command,
) -> (bool, Vec<String>) {
    let mut failed = false;
    let mut lines = Vec::new();
    let mut report = |line: String| {
        println!("{line}");
        lines.push(line);
    };
    for name in names {
        match command(name).spawn() {
            Err(e) => {
                report(format!(
                    "FAIL {name}: could not start the scenario process: {e}"
                ));
                failed = true;
            }
            Ok(mut child) => match wait(&mut child, timeout) {
                Ok(Some(status)) if status.success() => {}
                Ok(Some(status)) => {
                    // The child prints its own FAIL line; a crash prints none.
                    if status.code() != Some(1) {
                        report(format!(
                            "FAIL {name}: the scenario process ended with {status}"
                        ));
                    }
                    failed = true;
                }
                Ok(None) => {
                    report(format!(
                        "FAIL {name}: timed out after {}",
                        describe(timeout)
                    ));
                    failed = true;
                }
                Err(e) => {
                    report(format!(
                        "FAIL {name}: could not wait for the scenario process: {e}"
                    ));
                    failed = true;
                }
            },
        }
    }
    (failed, lines)
}

/// `60 s`, or `200 ms` for a timeout under a second.
fn describe(timeout: Duration) -> String {
    if timeout.subsec_nanos() == 0 {
        format!("{} s", timeout.as_secs())
    } else {
        format!("{} ms", timeout.as_millis())
    }
}

/// The exit status, or `None` after killing a child that ran past `timeout`.
fn wait(child: &mut Child, timeout: Duration) -> std::io::Result<Option<std::process::ExitStatus>> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if start.elapsed() >= timeout {
            child.kill()?;
            child.wait()?;
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(list: &[&str]) -> Args {
        parse(list.iter().map(|s| (*s).to_owned())).expect("parses")
    }

    #[test]
    fn dark_flag_reaches_child_args() {
        let dark = child_args("a", &parsed(&["--out", "o", "--prefix", "d-", "--dark"]));
        assert_eq!(
            dark,
            ["--child", "a", "--out", "o", "--prefix", "d-", "--dark"].map(OsString::from)
        );
        let light = child_args("a", &parsed(&["--out", "o"]));
        assert!(!light.contains(&OsString::from("--dark")));
    }

    #[test]
    fn compare_takes_three_folders_and_no_out() {
        let args = parsed(&["--compare", "old", "new", "out"]);
        assert_eq!(args.compare, Some(["old", "new", "out"].map(PathBuf::from)));
        assert!(parse(["--compare", "old", "new"].map(String::from).into_iter()).is_err());
    }

    #[test]
    fn check_manual_needs_no_out() {
        let args = parsed(&["--check-manual", "docs/manual"]);
        assert_eq!(args.check_manual, Some(PathBuf::from("docs/manual")));
    }

    #[test]
    fn check_manual_needs_a_value() {
        let err = parse(["--check-manual".to_owned()].into_iter()).expect_err("no value");
        assert_eq!(err, "--check-manual needs a value");
    }
}
