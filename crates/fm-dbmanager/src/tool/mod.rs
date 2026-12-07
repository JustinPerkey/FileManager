//! The Database Manager as one tool: the app-wide config, the recent
//! databases, the open database, and the errors the UI shows. No UI types and
//! no SQL: reads and writes go through [`crate::session::Session`].

mod core;
#[cfg(test)]
mod tests;
mod types;

pub use self::core::Core;
#[cfg(test)]
pub(crate) use self::core::STARTER_CONFIG;
pub use self::types::{
    DbConfigView, DbFileSlot, DbmanagerError, DbmanagerErrorKind, DbmanagerSnapshot,
};
