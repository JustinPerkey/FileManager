//! Database Manager domain library. Must never depend on the GPUI stack.

pub mod config;
pub mod db;
pub mod model;
pub mod rules;
pub mod schema;
pub mod session;
pub mod state;
pub mod tool;
pub mod value;

#[cfg(test)]
mod test_data;

pub use config::{
    parse as parse_config, Config, ConfigDiagnostic, ConfigReport, ConfigStatus,
    DiagnosticSeverity, LoadedConfig,
};
pub use db::{Database, OpenError};
pub use model::{resolve, Model, TableView};
pub use rules::{
    validate, AllowedValue, FieldError, FieldIssue, FieldIssueCode, FieldKind, FieldRule,
};
pub use session::{
    check_config, check_database, escape_text, CheckError, CheckReport, Finding, Session,
    SessionError, Violation,
};

pub use state::{RememberedState, MAX_RECENT};
pub use value::DbValue;

/// The extensions treated as `SQLite` databases, without the dot, compared
/// ignoring ASCII case.
pub const DATABASE_EXTENSIONS: [&str; 4] = ["db", "sqlite", "sqlite3", "db3"];
