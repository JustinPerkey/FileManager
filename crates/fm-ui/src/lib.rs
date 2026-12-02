//! The UI every tool shares: the theme, the widgets, the platform shims
//! (dialogs, open and reveal), background jobs, fonts, icons, the probe the
//! tests and the harness use, and the strings these show.
//!
//! This crate depends on no tool and no domain crate. Tool code, the shell and
//! the harness live in the app (`filemanager`) and import from here.
//!
//! The `test-support` feature turns on the test and harness switches (probe
//! recording, `jobs::WorkerGate`, `platform::fake`). `cfg(test)` is set only
//! for the crate under test, so the app enables the feature for its own tests.

pub mod assets;
pub mod fonts;
pub mod jobs;
pub mod path;
pub mod platform;
pub mod probe;
pub mod text;
pub mod theme;
pub mod widgets;
