//! Doc drift checks: programs CI runs, not crate tests (a crate's tests read
//! only files inside the crate).
//!
//! - `dbmanager-config`: `docs/dbmanager-config.md` contains, byte for byte,
//!   the example config `crates/fm-dbmanager/src/test_data.rs` validates.
//! - `design`: `DESIGN.md`'s front matter equals `fm_ui::theme::tokens`.
//! - `gpui-messages`: the pinned GPUI Windows backend still logs the two
//!   dropped-name messages `fm_ui::platform::path_loss` matches.

mod dbmanager_config;
mod design;
mod gpui_messages;

use std::path::{Path, PathBuf};

pub use dbmanager_config::{check_dbmanager_config, extract_raw_string};
pub use design::check_design;
pub use gpui_messages::{check_gpui_messages, find_package_manifest, missing_messages};

/// Every check, in run order.
pub const CHECKS: [&str; 3] = ["dbmanager-config", "design", "gpui-messages"];

const USAGE: &str = "usage: doc-check [--root <dir>] [dbmanager-config] [design] [gpui-messages]";

/// Read a text file with `\r\n` read as `\n`; a failure names the path.
pub(crate) fn read_text(root: &Path, rel: &str) -> Result<String, String> {
    let path = root.join(rel);
    std::fs::read_to_string(&path)
        .map(|s| s.replace("\r\n", "\n"))
        .map_err(|e| format!("cannot read {}: {e}", path.display()))
}

/// Run one check under `root`: the reasons it fails, empty when it passes.
#[must_use]
pub fn run_check(name: &str, root: &Path) -> Vec<String> {
    match name {
        "dbmanager-config" => check_dbmanager_config(root),
        "design" => check_design(root),
        "gpui-messages" => check_gpui_messages(root),
        other => vec![format!("unknown check {other}")],
    }
}

/// The command line; returns the exit code (0 ok, 1 a check failed, 2 usage).
#[must_use]
pub fn run(args: &[String]) -> u8 {
    let mut root = PathBuf::from(".");
    let mut names: Vec<&str> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--root" {
            let Some(dir) = it.next() else {
                eprintln!("{USAGE}");
                return 2;
            };
            root = PathBuf::from(dir);
        } else if let Some(c) = CHECKS.iter().find(|c| **c == a) {
            names.push(c);
        } else {
            eprintln!("{USAGE}");
            return 2;
        }
    }
    if names.is_empty() {
        names.extend(CHECKS);
    }
    let mut failed = false;
    for name in names {
        let reasons = run_check(name, &root);
        if reasons.is_empty() {
            println!("ok {name}");
        } else {
            failed = true;
            for r in reasons {
                println!("FAIL {name}: {r}");
            }
        }
    }
    u8::from(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_check_is_a_usage_error() {
        assert_eq!(run(&["nope".to_string()]), 2);
        assert_eq!(run(&["--bogus".to_string()]), 2);
        assert_eq!(run(&["--root".to_string()]), 2);
    }

    #[test]
    fn run_check_unknown_name_is_a_reason() {
        let r = run_check("nope", Path::new("."));
        assert_eq!(r, vec!["unknown check nope".to_string()]);
    }

    #[test]
    fn missing_files_fail_with_exit_1() {
        let dir = tempfile::tempdir().expect("temp dir");
        let args = ["--root".to_string(), dir.path().display().to_string()];
        assert_eq!(run(&args), 1);
    }
}
