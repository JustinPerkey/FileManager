//! The shared controls every tool view builds from, ported from the Tauri
//! app's React components onto gpui-component.
//!
//! - [`text`]: `h1`, `h2`, `body`, `muted`, `small`, `small_muted`, `mono`,
//!   `mono_small_muted`, `intro`, `tabular`
//! - [`icon`]: [`IconName`], `icon`
//! - [`button`]: `button` -> [`FmButton`] (secondary, primary, quiet, danger;
//!   icon, icon-only, disabled, busy, shortcut)
//! - [`input`]: `text_input`, `text_area` -> [`FmInput`]
//! - [`checkbox`]: [`CheckState`], `checkbox` (with the "Not set" state)
//! - [`select`]: `select` -> [`FmSelect`]
//! - [`tag`](mod@tag): `tag`
//! - [`banner`]: [`Banner`], [`Tone`]
//! - [`disclosure`](mod@disclosure): [`Disclosure`]
//! - [`help`]: `help_tooltip`, [`FocusTip`] (field help)
//! - [`status`]: [`StatusTone`], `status`
//! - [`step_number`](mod@step_number): `step_number`
//! - [`skeleton`](mod@skeleton): `skeleton_bar`
//! - [`middle_path`]: `middle_truncate`, [`MiddlePath`]
//! - [`kbd`]: `kbd`, `chord`, `alternatives`
//! - [`dialog`]: `sync_confirm`, [`ConfirmSpec`] (the one modal: confirmations)
//! - [`menu_button`]: [`MenuButton`], [`MenuItem`]
//! - [`shortcuts_help`]: [`ShortcutsHelp`], [`ShortcutRow`]
//!
//! The rule: no colour literal anywhere here (colours come from
//! [`crate::theme::palette`]), and sizes come from [`crate::theme::tokens`],
//! except the fixed control heights (24, 30 and 32 px).

pub mod banner;
pub mod button;
pub mod checkbox;
pub mod dialog;
pub mod disclosure;
pub mod help;
pub mod icon;
pub mod input;
pub mod kbd;
pub mod menu_button;
pub mod middle_path;
pub mod select;
pub mod shortcuts_help;
pub mod skeleton;
pub mod status;
pub mod step_number;
pub mod tag;
pub mod text;

#[cfg(test)]
mod tests;

pub use banner::{Banner, Tone};
pub use button::{button, FmButton};
pub use checkbox::{checkbox, CheckState, FmCheckbox};
pub use dialog::{sync_confirm, ConfirmButton, ConfirmSpec, ConfirmVariant};
pub use disclosure::Disclosure;
pub use help::{help_tooltip, FocusTip, HELP_MAX_WIDTH};
pub use icon::{icon, IconName};
pub use input::{text_area, text_input, FmInput};
pub use kbd::{alternatives, chord, kbd};
pub use menu_button::{MenuButton, MenuItem};
pub use middle_path::{middle_truncate, MiddlePath};
pub use select::{select, FmSelect};
pub use shortcuts_help::{ShortcutRow, ShortcutsHelp};
pub use skeleton::skeleton_bar;
pub use status::{status, StatusTone};
pub use step_number::step_number;
pub use tag::tag;
pub use text::{body, h1, h2, intro, mono, mono_small_muted, muted, small, small_muted, tabular};
