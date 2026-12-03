//! Shared, tool-agnostic library. Must never depend on the GPUI stack.

pub mod atomic;
pub mod dirs;
pub mod error;
pub mod hex;
pub mod store;
pub mod time;
pub mod watch;

pub use atomic::atomic_write;
pub use dirs::{system_config_dir, AppDirs};
pub use error::{FmError, Result};
pub use hex::to_hex;
pub use store::{StateData, Store, StoreWarning};
