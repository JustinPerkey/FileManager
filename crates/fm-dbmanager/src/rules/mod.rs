//! Field kinds and rules, durations, and the pure, authoritative `validate`.
//! `validate` must pass the shared vectors
//! (`examples/dbmanager/validation-cases.json`).

pub mod duration;
mod kinds;
mod validate;

#[cfg(test)]
mod tests;

use crate::config::DurationUnit;
use crate::value::DbValue;

pub use kinds::infer_kind;
pub(crate) use kinds::{kind_of_type, parse_default, type_override_allowed};
pub use validate::validate;

#[cfg_attr(test, derive(serde::Deserialize))]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Integer,
    Real,
    Text,
    Bool,
    Duration,
    Blob,
    Any,
}

/// One value a field may take, with the label the UI shows.
#[cfg_attr(test, derive(serde::Deserialize))]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllowedValue {
    pub value: DbValue,
    pub label: String,
}

/// What a field accepts. Plain data: resolving it from config and schema is
/// done elsewhere.
#[cfg_attr(test, derive(serde::Deserialize))]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldRule {
    pub kind: FieldKind,
    pub nullable: bool,
    /// `Some` iff `kind` is `Duration`.
    pub unit: Option<DurationUnit>,
    /// Integer/real: canonical decimal. Duration: canonical duration text.
    pub min: Option<String>,
    pub max: Option<String>,
    pub min_length: Option<u32>,
    pub max_length: Option<u32>,
    /// Unanchored source, as written in the config.
    pub pattern: Option<String>,
    pub allowed: Option<Vec<AllowedValue>>,
    pub empty_is_null: bool,
}

/// Declaration order is the order `validate` reports issues in.
#[cfg_attr(test, derive(serde::Deserialize))]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FieldIssueCode {
    Required,
    WrongType,
    NotInteger,
    NotReal,
    NotBool,
    NotDuration,
    DurationPrecision,
    BelowMin,
    AboveMax,
    TooShort,
    TooLong,
    PatternMismatch,
    NotAllowed,
    // Database-dependent: never produced by `validate`.
    Unique,
    ReferenceMissing,
    NotEditable,
    UnknownField,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldIssue {
    pub code: FieldIssueCode,
    /// An English sentence for logs and fallback.
    pub message: String,
    /// The violated bound as text, when there is one.
    pub limit: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldError {
    pub column: String,
    pub issues: Vec<FieldIssue>,
}

#[cfg(test)]
pub(crate) fn canonical_integer_for_tests(s: &str) -> Option<i64> {
    validate::canonical_integer(s)
}

#[cfg(test)]
pub(crate) fn parse_real_for_tests(s: &str) -> Option<f64> {
    validate::parse_real(s)
}
