//! Pipeline domain library: the steps that run, in order, over one directory
//! the user chooses. Depends on nothing from the GPUI stack.
//!
//! Each subdirectory of the chosen directory is one unit of work. The steps,
//! in the order the shell runs them:
//!
//! 1. [`verify::verify`] checks that every subdirectory has its required files;
//! 2. [`batch::run_batch`] runs the batch file in each subdirectory and
//!    reports the ones that failed;
//! 3. [`schedule::schedule`] is the schedule step;
//! 4. [`dbcheck::check_database`] checks the folder's database against the
//!    Database Manager config's limits and writes a report file;
//! 5. [`tarpack::tarpack`] is the tar packing step.
//!
//! Step 4 is real. The other four are stubs that return
//! [`StepError::NotImplemented`] until they are written. Everything around
//! them (choosing the directory, listing its subdirectories, running one step
//! or all of them, and showing the results) is already wired up in the desktop
//! shell.

pub mod batch;
pub mod dbcheck;
pub mod schedule;
pub mod session;
pub mod tarpack;
pub mod verify;

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The steps, in the order they run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Step {
    Verify,
    RunBatch,
    Schedule,
    /// Check the folder's database against the Database Manager config's
    /// limits.
    CheckDatabase,
    Tarpack,
}

impl Step {
    pub const ALL: [Step; 5] = [
        Step::Verify,
        Step::RunBatch,
        Step::Schedule,
        Step::CheckDatabase,
        Step::Tarpack,
    ];

    /// The hook that does this step's work.
    #[must_use]
    pub fn hook(self) -> StepFn {
        match self {
            Step::Verify => verify::verify,
            Step::RunBatch => batch::run_batch,
            Step::Schedule => schedule::schedule,
            Step::CheckDatabase => dbcheck::check_database,
            Step::Tarpack => tarpack::tarpack,
        }
    }
}

/// What the app tells every step about its surroundings. Filled by the app
/// (or a test), never by a hook.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepEnv {
    /// The Database Manager's app-wide config file. `None` when its
    /// location could not be determined.
    pub dbmanager_config: Option<PathBuf>,
}

/// What every step receives.
#[derive(Clone, Copy, Debug)]
pub struct StepInput<'a> {
    /// The directory the user chose. Absolute.
    pub root: &'a Path,
    /// Its immediate subdirectories, sorted, as listed by [`subdirectories`]
    /// just before the step started.
    pub subdirectories: &'a [PathBuf],
    /// The app's environment for this run.
    pub env: &'a StepEnv,
}

/// The signature every step hook has.
pub type StepFn = fn(StepInput<'_>) -> Result<StepOutcome, StepError>;

/// A step that ran to the end. Problems it found are `issues`; an empty list
/// means the step passed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepOutcome {
    /// One line for the UI, for example "12 folders checked".
    pub summary: String,
    pub issues: Vec<Issue>,
    /// Problems found but not in `issues` (the step lists only some). Default 0.
    pub unlisted: u32,
    /// A file this run wrote in the folder that holds its full results.
    /// `None` when it wrote none.
    pub report: Option<PathBuf>,
}

/// One problem a step found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    /// The subdirectory it concerns: one of [`StepInput::subdirectories`],
    /// not a path inside it (the UI shows only its last component). Name a
    /// file inside it in `message`. `None` for the directory as a whole.
    pub subdirectory: Option<PathBuf>,
    pub message: String,
}

/// Why a step could not run to the end. Problems found in the subdirectories
/// are [`Issue`]s in a [`StepOutcome`], not errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepError {
    /// The step has not been written yet.
    NotImplemented,
    /// The step stopped part way. The message says why and how far it got.
    Failed(String),
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StepError::NotImplemented => f.write_str("this step is not implemented yet"),
            StepError::Failed(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for StepError {}

/// The immediate subdirectories of `root`, sorted by path. Files, and
/// symlinks to directories, are skipped.
///
/// # Errors
///
/// If `root` or one of its entries cannot be read.
pub fn subdirectories(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            out.push(entry.path());
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subdirectories_lists_only_directories_sorted() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("b")).unwrap();
        fs::create_dir(dir.path().join("a")).unwrap();
        fs::write(dir.path().join("file.txt"), "x").unwrap();
        assert_eq!(
            subdirectories(dir.path()).unwrap(),
            [dir.path().join("a"), dir.path().join("b")]
        );
    }

    /// `Step::ALL` lists every variant, once. The match stops compiling when a
    /// variant is added; when fixing it, add the variant to the loop's array
    /// too (keep the two in sync), and the assertion then checks `ALL`.
    #[test]
    fn all_lists_every_step() {
        let position = |step: Step| match step {
            Step::Verify
            | Step::RunBatch
            | Step::Schedule
            | Step::CheckDatabase
            | Step::Tarpack => Step::ALL.iter().position(|s| *s == step),
        };
        for step in [
            Step::Verify,
            Step::RunBatch,
            Step::Schedule,
            Step::CheckDatabase,
            Step::Tarpack,
        ] {
            assert!(
                position(step).is_some(),
                "{step:?} is missing from Step::ALL"
            );
        }
        let unique: std::collections::HashSet<Step> = Step::ALL.into_iter().collect();
        assert_eq!(unique.len(), Step::ALL.len());
        assert_eq!(Step::ALL.len(), 5);
    }

    #[test]
    fn the_four_other_steps_are_stubs() {
        let dir = tempfile::tempdir().unwrap();
        let env = StepEnv::default();
        let input = StepInput {
            root: dir.path(),
            subdirectories: &[],
            env: &env,
        };
        for step in Step::ALL {
            if step == Step::CheckDatabase {
                continue;
            }
            assert_eq!((step.hook())(input), Err(StepError::NotImplemented));
        }
    }
}
