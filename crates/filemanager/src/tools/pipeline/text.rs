//! The Pipeline's copy, ported verbatim from the Tauri view
//! (`errorMessages.ts`, `steps.ts`, `PipelineView.tsx`). The views import every
//! string from here.

use fm_pipeline::session::{PipelineErrorKind, StepId};

use super::model::{Pending, StepStatus};

/// User-facing copy for an error kind. The error's own `message` is technical
/// detail, shown separately.
#[must_use]
pub fn error_message(kind: PipelineErrorKind) -> &'static str {
    match kind {
        PipelineErrorKind::NoDirectory => "Choose a folder first.",
        PipelineErrorKind::NotAbsolute => {
            "Enter the full path, starting with the drive letter, for example C:\\."
        }
        PipelineErrorKind::NotADirectory => "No folder was found at this path.",
        PipelineErrorKind::DirectoryUnreadable => {
            "The folder's contents could not be listed. Check that it still exists and you can open it."
        }
        PipelineErrorKind::DirectoryChanged => {
            "The chosen folder changed before the step started. Nothing ran."
        }
        PipelineErrorKind::StepInProgress => "A step is still running. Wait for it to finish.",
        PipelineErrorKind::PreviousStepNotPassed => {
            "An earlier step has not passed yet. Run the steps in order. Nothing ran."
        }
        PipelineErrorKind::StepNotImplemented => "This step is not implemented yet.",
        PipelineErrorKind::StepFailed => "The step stopped before it finished. See Details.",
    }
}

/// The banner's sentence when the system refuses to open or show a report.
pub const REPORT_OPEN_FAILED: &str = "The report could not be opened. See Details.";
pub const OPEN_REPORT: &str = "Open report";
pub const SHOW_REPORT: &str = "Show in folder";

/// "Report: <name>", under a step that wrote a report file.
#[must_use]
pub fn report_label(name: &str) -> String {
    format!("Report: {name}")
}

/// Copy for an error nothing is known about (a panicked backend call).
pub const UNEXPECTED: &str = "Something went wrong. See Details.";

/// One step's copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepCopy {
    pub title: &'static str,
    pub description: &'static str,
    /// Shown in a confirmation before the step runs on its own or as part of
    /// Run all; `None` runs without asking.
    pub confirm: Option<&'static str>,
    /// A sentence only Run all's confirmation shows, for a step that asks
    /// nothing when run on its own but leaves a file behind.
    pub run_all_note: Option<&'static str>,
}

/// The copy of `id`.
#[must_use]
pub fn step_copy(id: StepId) -> StepCopy {
    match id {
        StepId::Verify => StepCopy {
            title: "Check required files",
            description: "Checks that every subfolder has the files it needs. Nothing is changed.",
            confirm: None,
            run_all_note: None,
        },
        StepId::RunBatch => StepCopy {
            title: "Run batch files",
            description: "Runs the batch file in each subfolder and reports the ones that fail.",
            confirm: Some("The batch file in each subfolder will be run."),
            run_all_note: None,
        },
        StepId::Schedule => StepCopy {
            title: "Schedule",
            description: "Runs the schedule step for each subfolder.",
            confirm: Some("The schedule step may update files in each subfolder."),
            run_all_note: None,
        },
        StepId::CheckDatabase => StepCopy {
            title: "Check database",
            description: "Checks every row of the database in this folder against the Database Manager's limits and writes every problem to database-check-report.txt. The database is not changed.",
            confirm: None,
            run_all_note: Some("Check database writes database-check-report.txt in the folder."),
        },
        StepId::Tarpack => StepCopy {
            title: "Pack archives",
            description: "Packs each subfolder into a tar archive.",
            confirm: Some("An archive will be written for each subfolder."),
            run_all_note: None,
        },
    }
}

/// Every step, in run order.
pub const STEP_IDS: [StepId; 5] = [
    StepId::Verify,
    StepId::RunBatch,
    StepId::Schedule,
    StepId::CheckDatabase,
    StepId::Tarpack,
];

// Status labels.
pub const STATUS_RUNNING: &str = "Running…";
pub const STATUS_NOT_IMPLEMENTED: &str = "Not implemented";
pub const STATUS_FAILED: &str = "Failed";
pub const STATUS_PASSED: &str = "Passed";
pub const STATUS_WAITING: &str = "Waiting";
pub const STATUS_NOT_RUN: &str = "Not run";

/// "1 problem", "3 problems".
#[must_use]
pub fn problems_label(n: u32) -> String {
    format!("{n} {}", plural(n, "problem", "problems"))
}

/// Under a step's problems when some are not listed:
/// "1 more problem is not listed here." / "{n} more problems are not listed here."
#[must_use]
pub fn not_listed(n: u32) -> String {
    let (noun, verb) = if n == 1 {
        ("problem", "is")
    } else {
        ("problems", "are")
    };
    format!("{n} more {noun} {verb} not listed here.")
}

/// The label of a step status.
#[must_use]
pub fn status_label(status: StepStatus) -> String {
    match status {
        StepStatus::Running => STATUS_RUNNING.to_string(),
        StepStatus::NotImplemented => STATUS_NOT_IMPLEMENTED.to_string(),
        StepStatus::Failed => STATUS_FAILED.to_string(),
        StepStatus::Passed => STATUS_PASSED.to_string(),
        StepStatus::Problems(n) => problems_label(n),
        StepStatus::Waiting => STATUS_WAITING.to_string(),
        StepStatus::NotRun => STATUS_NOT_RUN.to_string(),
    }
}

fn plural(n: u32, one: &'static str, many: &'static str) -> &'static str {
    if n == 1 {
        one
    } else {
        many
    }
}

// Why running is not possible.
pub const REASON_RUNNING: &str = "A step is running.";
pub const REASON_NO_FOLDER: &str = "Choose a folder.";
pub const REASON_BAD_FOLDER: &str = "Fix the folder path above first.";

// Announcements.
pub const ALL_PASSED: &str = "All steps passed.";

/// "<title>: <status>." after one step ran.
#[must_use]
pub fn step_outcome(title: &str, status_label: &str) -> String {
    format!("{title}: {status_label}.")
}

/// "Stopped at <title>." when Run all stops.
#[must_use]
pub fn stopped_at(title: &str) -> String {
    format!("Stopped at {title}.")
}

// The view's own strings.
pub const HEADER: &str = "Pipeline";
pub const INTRO: &str = "Choose a folder. Each subfolder is processed by the steps below, in order. Run one step at a time, or run them all.";
pub const LOADING: &str = "Loading";
pub const TRY_AGAIN: &str = "Try again";
pub const DETAILS: &str = "Details";
pub const FOLDER_LABEL: &str = "Folder";
pub const FOLDER_PLACEHOLDER: &str = "C:\\path\\to\\jobs";
pub const BROWSE: &str = "Browse…";
pub const BROWSE_ARIA: &str = "Browse for the folder";
pub const STEPS_LABEL: &str = "Steps";
pub const RUN_NEXT_NONE: &str = "Run next step";
pub const RUN_ALL: &str = "Run all…";
pub const RUNNING_ALL: &str = "Running all…";
pub const RUN: &str = "Run";
pub const RUN_ASKS: &str = "Run…";
pub const RUNNING: &str = "Running…";
pub const CONFIRM_RUN: &str = "Run";
pub const ALL_TITLE: &str = "Run all steps?";

/// "Run next: <title>", with an ellipsis when the step asks first.
#[must_use]
pub fn run_next_label(next: StepId) -> String {
    let copy = step_copy(next);
    let ellipsis = if copy.confirm.is_some() { "…" } else { "" };
    format!("Run next: {}{ellipsis}", copy.title)
}

/// The accessible name of a step's Run button: "Run <title>".
#[must_use]
pub fn run_aria(id: StepId) -> String {
    format!("Run {}", step_copy(id).title)
}

/// The accessible name of a step's list of problems.
#[must_use]
pub fn problems_aria(id: StepId) -> String {
    format!("{} problems", step_copy(id).title)
}

/// "3 subfolders".
#[must_use]
pub fn subfolders(n: u32) -> String {
    format!("{n} {}", plural(n, "subfolder", "subfolders"))
}

/// "Runs after <title> passes." under a locked step.
#[must_use]
pub fn runs_after(previous: StepId) -> String {
    format!("Runs after {} passes.", step_copy(previous).title)
}

/// The confirmation's title for one step.
#[must_use]
pub fn confirm_title(id: StepId) -> String {
    format!("Run {}?", step_copy(id).title)
}

/// A confirmation's text: the `body` sentences, and the `folder`, which the
/// view shows below them in the monospace face (the dialog's extra line).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfirmBody {
    pub body: String,
    pub folder: String,
}

/// The body for one step: its confirm sentence and the folder.
#[must_use]
pub fn confirm_step_body(id: StepId, folder: &str) -> ConfirmBody {
    ConfirmBody {
        body: step_copy(id).confirm.unwrap_or_default().to_string(),
        folder: folder.to_string(),
    }
}

/// The body for Run all: the order, then every step's confirm sentence, else its run-all note.
#[must_use]
pub fn confirm_all_body(folder: &str) -> ConfirmBody {
    let sentences: Vec<&str> = STEP_IDS
        .iter()
        .filter_map(|id| {
            let copy = step_copy(*id);
            copy.confirm.or(copy.run_all_note)
        })
        .collect();
    ConfirmBody {
        body: format!(
            "Every step runs in order, stopping at the first that does not pass. {}",
            sentences.join(" ")
        ),
        folder: folder.to_string(),
    }
}

/// The sidebar item's tooltip.
pub const NAV_TOOLTIP: &str = "Run the five steps over one folder's subfolders";

// Explanatory tooltips: what happens, not the label again.
pub const BROWSE_TOOLTIP: &str = "Choose the folder whose subfolders the steps process";
pub const RUN_NEXT_TOOLTIP: &str = "Run the first step that has not passed yet";
pub const RUN_ALL_TOOLTIP: &str = "Run the steps in order until one does not pass";
pub const OPEN_REPORT_TOOLTIP: &str = "Open the report with its default app";
pub const SHOW_REPORT_TOOLTIP: &str = "Show the report in File Explorer";
pub const RETRY_TOOLTIP: &str = "Load the Pipeline again";
pub const CONFIRM_STEP_TOOLTIP: &str = "Run the step now";
pub const CONFIRM_ALL_TOOLTIP: &str = "Run every step now, in order";
pub const CONFIRM_CANCEL_TOOLTIP: &str = "Close without running anything";

/// A step's Run button tooltip: "Run <title> on every subfolder".
#[must_use]
pub fn run_tooltip(id: StepId) -> String {
    format!("Run {} on every subfolder", step_copy(id).title)
}

/// The confirmation's Run button tooltip.
#[must_use]
pub fn confirm_tooltip(pending: Pending) -> &'static str {
    match pending {
        Pending::Step { .. } => CONFIRM_STEP_TOOLTIP,
        Pending::All => CONFIRM_ALL_TOOLTIP,
    }
}
