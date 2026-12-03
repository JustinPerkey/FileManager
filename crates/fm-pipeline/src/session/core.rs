//! The Pipeline's session logic as plain functions, with no UI types.
//!
//! No filesystem work happens with the session lock held. The directory is
//! checked by [`Dir::check`] before the lock is taken, and a run is split:
//! [`Core::begin`] checks the request and marks the step running,
//! [`Job::run`] lists the subdirectories, calls the step's hook and checks the
//! directory again (on a worker thread), and [`Core::finish`] records the
//! result. The hooks default to `crate::Step::hook`; tests swap in fakes. The
//! app's [`StepEnv`] is given to [`Core::with_env`] and reaches every hook.

use std::path::{Path, PathBuf};

use crate::{Issue, Step, StepEnv, StepFn, StepInput, StepOutcome};

use super::types::{
    DirectorySlot, PipelineError, PipelineErrorKind as K, PipelineSession, StepIssue, StepReport,
    StepView,
};

/// Picks the hook for a step.
pub type HookFor = fn(Step) -> StepFn;

/// The chosen directory and, if it cannot be used, why.
pub struct Dir {
    path: PathBuf,
    error: Option<PipelineError>,
    subdirectories: u32,
}

impl Dir {
    /// Checks `path` is a full path to a listable directory and counts its
    /// subdirectories. A problem is kept, not returned. Touches the disk.
    #[must_use]
    pub fn check(path: &Path) -> Dir {
        let (error, subdirectories) = match count_subdirectories(path) {
            Ok(n) => (None, n),
            Err(e) => (Some(e), 0),
        };
        Dir {
            path: path.to_path_buf(),
            error,
            subdirectories,
        }
    }
}

pub type StepResult = Result<StepReport, PipelineError>;

/// What a finished [`Job`] hands back to [`Core::finish`].
pub struct Finished {
    pub result: StepResult,
    /// The directory checked again after the step, or `None` when the step
    /// did not finish normally (the worker panicked).
    pub directory: Option<Dir>,
}

pub struct Core {
    hook_for: HookFor,
    env: StepEnv,
    directory: Option<Dir>,
    /// The last result of each step, indexed like `Step::ALL`.
    results: [Option<StepResult>; Step::ALL.len()],
    running: Option<Step>,
}

impl Default for Core {
    fn default() -> Self {
        Core {
            hook_for: Step::hook,
            env: StepEnv::default(),
            directory: None,
            results: Default::default(),
            running: None,
        }
    }
}

/// A step ready to run, holding everything it needs and no lock.
pub struct Job {
    root: PathBuf,
    hook: StepFn,
    env: StepEnv,
}

fn display(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn index(step: Step) -> usize {
    Step::ALL
        .iter()
        .position(|s| *s == step)
        .expect("every step is in Step::ALL")
}

fn count_subdirectories(path: &Path) -> Result<u32, PipelineError> {
    // A relative path would resolve against the process's working directory,
    // which the user never sees.
    if !path.is_absolute() {
        return Err(PipelineError::new(
            K::NotAbsolute,
            format!("{} is not a full path", path.display()),
        ));
    }
    if !path.is_dir() {
        return Err(PipelineError::new(
            K::NotADirectory,
            format!("{} is not a folder", path.display()),
        ));
    }
    Ok(count(&list(path)?))
}

fn count(subdirectories: &[PathBuf]) -> u32 {
    u32::try_from(subdirectories.len()).unwrap_or(u32::MAX)
}

fn list(path: &Path) -> Result<Vec<PathBuf>, PipelineError> {
    crate::subdirectories(path).map_err(|e| {
        PipelineError::new(
            K::DirectoryUnreadable,
            format!("listing {}: {e}", path.display()),
        )
    })
}

fn issue_view(issue: Issue) -> StepIssue {
    StepIssue {
        subdirectory: issue.subdirectory.map(|p| match p.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => display(&p),
        }),
        message: issue.message,
    }
}

fn report(outcome: StepOutcome) -> StepReport {
    StepReport {
        summary: outcome.summary,
        passed: outcome.issues.is_empty() && outcome.unlisted == 0,
        unlisted: outcome.unlisted,
        report: outcome.report,
        issues: outcome.issues.into_iter().map(issue_view).collect(),
    }
}

impl Job {
    /// Lists the subdirectories and runs the step, then checks the directory
    /// again: the step may have added or removed folders, or the folder may
    /// have gone. May block for a long time.
    #[must_use]
    pub fn run(self) -> Finished {
        let result = self.step();
        Finished {
            result,
            directory: Some(Dir::check(&self.root)),
        }
    }

    fn step(&self) -> StepResult {
        // Listed again now: folders may have been added since the directory
        // was chosen.
        let subdirectories = list(&self.root)?;
        let outcome = (self.hook)(StepInput {
            root: &self.root,
            subdirectories: &subdirectories,
            env: &self.env,
        })?;
        Ok(report(outcome))
    }
}

impl Core {
    #[must_use]
    pub fn with_hooks(hook_for: HookFor) -> Core {
        Core {
            hook_for,
            ..Core::default()
        }
    }

    /// Sets what every step hook is told about the app's surroundings.
    #[must_use]
    pub fn with_env(self, env: StepEnv) -> Core {
        Core { env, ..self }
    }

    fn passed(&self, i: usize) -> bool {
        matches!(&self.results[i], Some(Ok(r)) if r.passed)
    }

    /// The first step that has not passed; `None` when every step has.
    fn next_step(&self) -> Option<usize> {
        (0..Step::ALL.len()).find(|&i| !self.passed(i))
    }

    #[must_use]
    pub fn snapshot(&self) -> PipelineSession {
        let usable = self.directory.as_ref().is_some_and(|d| d.error.is_none());
        let next = self.next_step();
        PipelineSession {
            directory: self.directory.as_ref().map(|d| DirectorySlot {
                path: display(&d.path),
                error: d.error.clone(),
                subdirectories: d.subdirectories,
            }),
            steps: Step::ALL
                .iter()
                .zip(&self.results)
                .enumerate()
                .map(|(i, (step, result))| StepView {
                    id: (*step).into(),
                    report: result.as_ref().and_then(|r| r.as_ref().ok()).cloned(),
                    error: result.as_ref().and_then(|r| r.as_ref().err()).cloned(),
                    unlocked: next.is_none_or(|n| i <= n),
                })
                .collect(),
            next_step: next.map(|i| Step::ALL[i].into()),
            running: self.running.map(Into::into),
            can_run: usable && self.running.is_none(),
        }
    }

    fn not_running(&self) -> Result<(), PipelineError> {
        match self.running {
            Some(step) => Err(PipelineError::new(
                K::StepInProgress,
                format!("{step:?} is still running"),
            )),
            None => Ok(()),
        }
    }

    /// Sets or clears (`None`) the directory, already checked with
    /// [`Dir::check`], and forgets every step's result. Refused while a step
    /// runs.
    ///
    /// # Errors
    /// `StepInProgress` while a step runs.
    pub fn set_directory(&mut self, directory: Option<Dir>) -> Result<(), PipelineError> {
        self.not_running()?;
        self.directory = directory;
        self.results = Default::default();
        Ok(())
    }

    /// Marks `step` running and returns the work to do. `expected` is the
    /// display path of the directory the UI showed; if the session holds
    /// another, nothing runs.
    ///
    /// Steps run in order: a step can start only once every step before it
    /// has passed. Starting a step forgets its result and those of every later
    /// step, since they were produced from what this step is about to redo.
    ///
    /// # Errors
    /// A step is running, no usable directory is chosen, the directory
    /// changed, or an earlier step has not passed.
    pub fn begin(&mut self, step: Step, expected: &str) -> Result<Job, PipelineError> {
        self.not_running()?;
        let dir = match &self.directory {
            None => return Err(PipelineError::new(K::NoDirectory, "no folder is chosen")),
            Some(Dir { error: Some(e), .. }) => return Err(e.clone()),
            Some(dir) => dir,
        };
        if display(&dir.path) != expected {
            return Err(PipelineError::new(
                K::DirectoryChanged,
                "the chosen folder changed before the step started",
            ));
        }
        let i = index(step);
        if let Some(blocking) = (0..i).find(|&j| !self.passed(j)) {
            return Err(PipelineError::new(
                K::PreviousStepNotPassed,
                format!(
                    "{:?} cannot start until {:?} has passed",
                    step,
                    Step::ALL[blocking]
                ),
            ));
        }
        let job = Job {
            root: dir.path.clone(),
            hook: (self.hook_for)(step),
            env: self.env.clone(),
        };
        self.running = Some(step);
        for result in &mut self.results[i..] {
            *result = None;
        }
        Ok(job)
    }

    /// Records the result of the step [`Core::begin`] started.
    pub fn finish(&mut self, step: Step, finished: Finished) {
        debug_assert_eq!(self.running, Some(step));
        self.running = None;
        // The directory cannot change while a step runs, so this is the one
        // the job ran over.
        if let Some(dir) = finished.directory {
            self.directory = Some(dir);
        }
        self.results[index(step)] = Some(finished.result);
    }
}
