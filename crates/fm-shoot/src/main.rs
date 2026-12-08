//! `filemanager-shoot --out <dir> [--only <name>,...] [--prefix <p>] [--dark]`
//! `filemanager-shoot --compare <old-dir> <new-dir> <out-dir>` (side-by-side images)
//! `filemanager-shoot --check-manual <manual-dir>` (the manual's images against the
//! scenarios; needs no window, runs on Linux)
//!
//! Renders the GPUI app's scenarios to PNG (see `fm_shoot`). Needs the
//! the `fm-shoot` crate and, to capture, Windows at 100% display scale. Never part
//! of the release exe.
//!
//! The binary runs each scenario in its own child process (itself, with the
//! hidden `--child <name>` flag), so scenarios share no state and GPUI's
//! one-run-per-process limit does not matter. A child that runs longer than
//! 60 s is killed (`FAIL <name>: timed out after 60 s`) and the rest still
//! run. It prints one line per scenario (`ok <name>` or `FAIL <name>: <reason>`)
//! and exits non-zero if any failed.

use std::path::Path;
use std::process::{Command, ExitCode};

use fm_shoot::cli::{child_args, parse, run_children, Args, CHILD_TIMEOUT};
use fm_shoot::{run_scenario, scenarios};

const USAGE: &str =
    "usage: filemanager-shoot --out <dir> [--only <name>,...] [--prefix <p>] [--dark]\n       filemanager-shoot --compare <old-dir> <new-dir> <out-dir>\n       filemanager-shoot --check-manual <manual-dir>";

fn main() -> ExitCode {
    let args = match parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Some([old, new, out]) = &args.compare {
        return compare(old, new, out);
    }
    if let Some(dir) = &args.check_manual {
        return check_manual(dir);
    }
    if let Some(name) = &args.child {
        return child(name, &args);
    }
    let all = scenarios();
    let names: Vec<&str> = all.iter().map(|s| s.name).collect();
    let selected: Vec<&str> = match &args.only {
        None => names.clone(),
        Some(only) => {
            if let Some(unknown) = only.iter().find(|n| !names.contains(&n.as_str())) {
                eprintln!("unknown scenario {unknown}; known: {}", names.join(", "));
                return ExitCode::from(2);
            }
            names
                .iter()
                .copied()
                .filter(|n| only.iter().any(|o| o == n))
                .collect()
        }
    };
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => {
            eprintln!("cannot find myself: {e}");
            return ExitCode::FAILURE;
        }
    };
    let (failed, _) = run_children(
        &selected,
        args.child_timeout.unwrap_or(CHILD_TIMEOUT),
        |name| {
            let mut cmd = Command::new(&exe);
            cmd.args(child_args(name, &args));
            cmd
        },
    );
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Writes the side-by-side images and prints one line per image.
fn compare(old: &Path, new: &Path, out: &Path) -> ExitCode {
    match fm_shoot::compare::compare(old, new, out) {
        Ok(report) => {
            for line in &report.lines {
                println!("{line}");
            }
            if report.failed {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// Checks the manual's images against the scenario names.
fn check_manual(dir: &Path) -> ExitCode {
    let all = scenarios();
    let names: Vec<&str> = all.iter().map(|s| s.name).collect();
    match fm_shoot::manual::check_dir(dir, &names) {
        Ok(problems) if problems.is_empty() => {
            let manual = dir.join("user-manual.md");
            let count = std::fs::read_to_string(manual)
                .map_or(0, |m| fm_shoot::manual::referenced_images(&m).len());
            println!("ok manual: {count} images");
            ExitCode::SUCCESS
        }
        Ok(problems) => {
            for problem in problems {
                println!("FAIL manual: {problem}");
            }
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// Runs one scenario in this process and prints its line.
fn child(name: &str, args: &Args) -> ExitCode {
    let Some(scenario) = scenarios().into_iter().find(|s| s.name == name) else {
        println!("FAIL {name}: no such scenario");
        return ExitCode::FAILURE;
    };
    match run_scenario(&scenario, &args.out, &args.prefix, args.dark) {
        Ok(_) => {
            println!("ok {name}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            println!("FAIL {name}: {reason}");
            ExitCode::FAILURE
        }
    }
}
