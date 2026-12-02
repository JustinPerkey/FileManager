//! Error type shared by every tool.

use std::path::PathBuf;

/// Result alias using [`FmError`].
pub type Result<T> = std::result::Result<T, FmError>;

/// Errors produced by `fm-core`.
#[derive(Debug, thiserror::Error)]
pub enum FmError {
    /// A tool name did not match `[a-z][a-z0-9-]*`.
    #[error("invalid tool name: {0:?}")]
    InvalidToolName(String),
    /// A state-file name did not match `[a-z][a-z0-9-]*`.
    #[error("invalid state name: {0:?}")]
    InvalidStateName(String),
    /// A filesystem operation failed.
    #[error("{action} {}: {source}", path.display())]
    Io {
        /// What was being attempted.
        action: &'static str,
        /// The path involved.
        path: PathBuf,
        /// The underlying error.
        #[source]
        source: std::io::Error,
    },
    /// JSON could not be parsed or produced.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    /// The system app-data directory could not be determined.
    #[error("could not determine the app data directory")]
    NoAppDataDir,
    /// The machine-wide `ProgramData` directory is unset, empty, or relative.
    #[error("could not determine the ProgramData directory")]
    NoProgramDataDir,
}

impl FmError {
    /// Stable machine-readable discriminator.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            FmError::InvalidToolName(_) => "InvalidToolName",
            FmError::InvalidStateName(_) => "InvalidStateName",
            FmError::Io { .. } => "Io",
            FmError::Json(_) => "Json",
            FmError::NoAppDataDir => "NoAppDataDir",
            FmError::NoProgramDataDir => "NoProgramDataDir",
        }
    }

    pub(crate) fn io(
        action: &'static str,
        path: impl Into<PathBuf>,
        source: std::io::Error,
    ) -> Self {
        FmError::Io {
            action,
            path: path.into(),
            source,
        }
    }
}
